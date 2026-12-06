//! Plegado de código por sangría, paréntesis/llaves y etiquetas.
use crate::buffer::Document;

/// Región plegable: la línea `inicio` permanece visible; se ocultan `inicio+1..=fin`.
pub type Region = (usize, usize);

pub fn linea_oculta(plegados: &[Region], linea: usize) -> bool {
    plegados.iter().any(|&(a, b)| linea > a && linea <= b)
}

pub fn lineas_visibles(n: usize, plegados: &[Region]) -> Vec<usize> {
    (0..n).filter(|&l| !linea_oculta(plegados, l)).collect()
}

/// Si `linea` está oculta, devuelve la región plegada más interna que la cubre.
pub fn region_que_cubre(plegados: &[Region], linea: usize) -> Option<Region> {
    plegados
        .iter()
        .copied()
        .filter(|&(a, b)| linea > a && linea <= b)
        .min_by_key(|&(a, b)| b - a)
}

pub fn esta_plegada(plegados: &[Region], inicio: usize) -> bool {
    plegados.iter().any(|&(a, _)| a == inicio)
}

/// Despliega todas las regiones que cubren `linea` (búsqueda, ir a línea, clic en el minimapa).
pub fn desplegar_en(plegados: &mut Vec<Region>, linea: usize) -> bool {
    let n = plegados.len();
    plegados.retain(|&(a, b)| !(linea > a && linea <= b));
    plegados.len() != n
}

pub fn desplegar_todo(plegados: &mut Vec<Region>) {
    plegados.clear();
}

pub fn alternar(plegados: &mut Vec<Region>, regiones: &[Region], linea: usize) {
    if let Some(i) = plegados.iter().position(|&(a, _)| a == linea) {
        plegados.remove(i);
        return;
    }
    if let Some(&r) = regiones.iter().find(|&&(a, _)| a == linea) {
        plegados.push(r);
        compactar(plegados);
        return;
    }
    // si no empieza aquí, pliega la región más pequeña que contiene la línea
    if let Some(r) = regiones
        .iter()
        .copied()
        .filter(|&(a, b)| linea >= a && linea <= b)
        .min_by_key(|&(a, b)| b - a)
    {
        if !esta_plegada(plegados, r.0) {
            plegados.push(r);
            compactar(plegados);
        }
    }
}

pub fn plegar_todo(plegados: &mut Vec<Region>, regiones: &[Region]) {
    plegados.clear();
    plegados.extend_from_slice(regiones);
    compactar(plegados);
}

fn compactar(v: &mut Vec<Region>) {
    v.sort_unstable();
    v.dedup();
}

/// Tras un cambio de texto: mantiene un pliegue si sigue existiendo una región con el mismo inicio.
pub fn sincronizar(plegados: &mut Vec<Region>, regiones: &[Region], n_lineas: usize) {
    let mapa: std::collections::BTreeMap<usize, usize> = regiones.iter().copied().collect();
    plegados.retain_mut(|(a, b)| {
        if *a >= n_lineas.saturating_sub(1) {
            return false;
        }
        if let Some(&fin) = mapa.get(a) {
            *b = fin;
            *a < *b && *b < n_lineas
        } else {
            false
        }
    });
    compactar(plegados);
}

/// Sangría de una línea (espacios y tabuladores; el tab cuenta como `tab` columnas).
fn sangria(linea: &str, tab: usize) -> Option<usize> {
    let mut n = 0usize;
    let mut visto = false;
    for c in linea.chars() {
        match c {
            ' ' => n += 1,
            '\t' => n += tab.max(1),
            '\n' | '\r' => break,
            _ => {
                visto = true;
                break;
            }
        }
    }
    if visto { Some(n) } else { None }
}

fn es_void(tag: &str) -> bool {
    matches!(
        tag,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta"
            | "param" | "source" | "track" | "wbr"
    )
}

fn usa_etiquetas(syntax: &str) -> bool {
    let s = syntax.to_ascii_lowercase();
    s.contains("html") || s.contains("xml") || s.contains("svg") || s.contains("vue") || s.contains("php") || s.contains("markdown") || s.contains("jsx") || s.contains("tsx")
}

/// Regiones plegables del documento, ordenadas por línea de inicio.
pub fn regiones(d: &Document) -> Vec<Region> {
    let n = d.line_count();
    if n < 2 {
        return vec![];
    }
    let tab = d.tab_size.max(1);
    let lineas: Vec<String> = (0..n).map(|i| d.line_string(i)).collect();
    let mut out: Vec<Region> = Vec::new();

    // 1) por sangría
    for i in 0..n {
        let Some(si) = sangria(&lineas[i], tab) else { continue };
        let mut ultimo = i;
        for j in i + 1..n {
            match sangria(&lineas[j], tab) {
                None => {}
                Some(sj) if sj > si => ultimo = j,
                Some(_) => break,
            }
        }
        if ultimo > i {
            out.push((i, ultimo));
        }
    }

    // 2) por llaves, corchetes y paréntesis
    out.extend(regiones_corchetes(&lineas));

    // 3) etiquetas
    if usa_etiquetas(&d.syntax) {
        out.extend(regiones_etiquetas(&lineas));
    }

    // una sola región por línea de inicio: la más larga
    out.sort_unstable();
    let mut mejor: Vec<Region> = Vec::new();
    for (a, b) in out {
        if a >= b || b >= n {
            continue;
        }
        match mejor.last_mut() {
            Some((aa, bb)) if *aa == a => {
                if b > *bb {
                    *bb = b;
                }
            }
            _ => mejor.push((a, b)),
        }
    }
    mejor
}

fn regiones_corchetes(lineas: &[String]) -> Vec<Region> {
    let mut pila: Vec<(char, usize)> = Vec::new();
    let mut out = Vec::new();
    let mut en_cadena: Option<char> = None;
    let mut escape = false;
    for (li, linea) in lineas.iter().enumerate() {
        for c in linea.chars() {
            if let Some(q) = en_cadena {
                if escape {
                    escape = false;
                } else if c == '\\' {
                    escape = true;
                } else if c == q {
                    en_cadena = None;
                }
                continue;
            }
            if c == '"' || c == '\'' || c == '`' {
                en_cadena = Some(c);
                continue;
            }
            match c {
                '{' => pila.push(('}', li)),
                '[' => pila.push((']', li)),
                '(' => pila.push((')', li)),
                '}' | ']' | ')' => {
                    if let Some(idx) = pila.iter().rposition(|(ch, _)| *ch == c) {
                        let (_, ini) = pila.remove(idx);
                        if li > ini + 1 {
                            out.push((ini, li - 1));
                        }
                    }
                }
                _ => {}
            }
        }
        // comentarios // al final no se tratan con precisión aquí si hay // dentro de código
    }
    out
}

fn regiones_etiquetas(lineas: &[String]) -> Vec<Region> {
    let mut pila: Vec<(String, usize)> = Vec::new();
    let mut out = Vec::new();
    for (li, linea) in lineas.iter().enumerate() {
        let chars: Vec<char> = linea.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] != '<' {
                i += 1;
                continue;
            }
            // comentario HTML
            if chars.get(i..i + 4) == Some(&['<', '!', '-', '-']) {
                if let Some(rel) = chars[i + 4..].windows(3).position(|w| w == ['-', '-', '>']) {
                    i += 4 + rel + 3;
                    continue;
                }
                break;
            }
            i += 1;
            if i >= chars.len() {
                break;
            }
            let cierre = chars[i] == '/';
            if cierre {
                i += 1;
            }
            let ini_n = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '-' || chars[i] == ':') {
                i += 1;
            }
            if ini_n == i {
                continue;
            }
            let nombre: String = chars[ini_n..i].iter().collect::<String>().to_ascii_lowercase();
            // avanzar hasta '>'
            let mut auto = false;
            while i < chars.len() && chars[i] != '>' {
                if chars[i] == '/' {
                    auto = true;
                }
                // saltar atributo entre comillas
                if chars[i] == '"' || chars[i] == '\'' {
                    let q = chars[i];
                    i += 1;
                    while i < chars.len() && chars[i] != q {
                        i += 1;
                    }
                }
                i += 1;
            }
            if i < chars.len() && chars[i] == '>' {
                i += 1;
            }
            if auto || es_void(&nombre) {
                continue;
            }
            if cierre {
                if let Some(idx) = pila.iter().rposition(|(n, _)| n == &nombre) {
                    let (_, ini) = pila.remove(idx);
                    if li > ini + 1 {
                        out.push((ini, li - 1));
                    }
                }
            } else {
                pila.push((nombre, li));
            }
        }
    }
    out
}

/// Texto del marcador que se pinta en la línea de inicio plegada.
pub fn marcador(d: &Document, inicio: usize, fin: usize) -> String {
    let n = fin.saturating_sub(inicio);
    let _linea = d.line_string(inicio);
    let ultimo = if fin < d.line_count() { d.line_string(fin).trim().to_string() } else { String::new() };
    let cierre = if ultimo == "}" || ultimo == "]" || ultimo == ")" || ultimo.starts_with("</") {
        format!(" {ultimo}")
    } else {
        String::new()
    };
    format!(" ⋯{n}{cierre} ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buffer::Document;

    fn regs(t: &str, sx: &str) -> Vec<Region> {
        let mut d = Document::new(t);
        d.syntax = sx.into();
        regiones(&d)
    }

    #[test]
    fn plegado_por_llaves_e_indentacion() {
        let t = "fn main() {\n    let x = 1;\n    if true {\n        ok();\n    }\n}\n";
        let r = regs(t, "Rust");
        // main: líneas 0..4 (cierre } visible en 5? line 5 is }\n, line 6 empty)
        // lines: 0 fn, 1 let, 2 if, 3 ok, 4 }, 5 }
        assert!(r.contains(&(0, 4)), "{r:?}");
        assert!(r.contains(&(2, 3)), "{r:?}");
        let mut p = vec![];
        plegar_todo(&mut p, &r);
        assert!(linea_oculta(&p, 1));
        assert!(linea_oculta(&p, 3));
        assert!(!linea_oculta(&p, 0));
        // el cierre de main queda visible
        let d = Document::new(t);
        let vis = lineas_visibles(d.line_count(), &p);
        assert!(vis.contains(&0));
        // al desplegar una línea interior se abren los padres
        let mut p2 = p.clone();
        assert!(desplegar_en(&mut p2, 3));
        assert!(!linea_oculta(&p2, 3));
    }

    #[test]
    fn plegado_por_etiquetas() {
        let t = "<div class=\"a\">\n  <p>hola</p>\n  <span>\n    x\n  </span>\n</div>\n";
        let r = regs(t, "HTML");
        assert!(r.iter().any(|&(a, b)| a == 0 && b >= 4), "{r:?}");
        assert!(r.contains(&(2, 3)) || r.iter().any(|&(a, _)| a == 2), "{r:?}");
    }

    #[test]
    fn sincroniza_tras_insertar_lineas() {
        let t1 = "fn a() {\n    x();\n}\n";
        let mut d = Document::new(t1);
        d.syntax = "Rust".into();
        let r1 = regiones(&d);
        let mut p = vec![];
        alternar(&mut p, &r1, 0);
        assert_eq!(p, vec![(0, 1)]);
        // se añade una línea dentro
        let t2 = "fn a() {\n    x();\n    y();\n}\n";
        d = Document::new(t2);
        d.syntax = "Rust".into();
        let r2 = regiones(&d);
        sincronizar(&mut p, &r2, d.line_count());
        assert_eq!(p, vec![(0, 2)]);
        // se borra el bloque
        d = Document::new("fn a() {}\n");
        d.syntax = "Rust".into();
        let r3 = regiones(&d);
        sincronizar(&mut p, &r3, d.line_count());
        assert!(p.is_empty());
    }

    #[test]
    fn sangria_python() {
        let t = "def f():\n    a = 1\n    if a:\n        return a\n\nb = 2\n";
        let r = regs(t, "Python");
        assert!(r.contains(&(0, 3)), "{r:?}");
        assert!(r.contains(&(2, 3)), "{r:?}");
    }
}

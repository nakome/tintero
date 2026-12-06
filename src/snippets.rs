//! Snippets: integrados y del usuario (datos/snippets.json), con marcadores $1, ${1:texto}, $0.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Snippet {
    pub nombre: String,
    pub disparador: String,
    pub contenido: String,
    /// Lenguajes donde funciona el disparador con Tab (vacío = todos). Se compara sin mayúsculas y por contenido.
    #[serde(default)]
    pub lenguajes: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ArchivoSnippets {
    #[serde(default)]
    pub snippets: Vec<Snippet>,
}

fn s(nombre: &str, disp: &str, langs: &[&str], c: &str) -> Snippet {
    Snippet { nombre: nombre.into(), disparador: disp.into(), contenido: c.into(), lenguajes: langs.iter().map(|x| x.to_string()).collect() }
}

pub const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipisicing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";

pub fn integrados() -> Vec<Snippet> {
    vec![
        s("Lorem ipsum", "lorem", &[], LOREM),
        s("HTML5 documento", "html5", &["html", "php"], "<!DOCTYPE html>\n<html lang=\"${1:es}\">\n<head>\n\t<meta charset=\"UTF-8\">\n\t<meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n\t<title>${2:Documento}</title>\n</head>\n<body>\n\t$0\n</body>\n</html>\n"),
        s("HTML enlace CSS", "link", &["html", "php"], "<link rel=\"stylesheet\" href=\"${1:estilos.css}\">"),
        s("HTML script", "script", &["html", "php"], "<script src=\"${1:app.js}\"></script>"),
        s("HTML div con clase", "div", &["html", "php"], "<div class=\"${1:clase}\">\n\t$0\n</div>"),
        s("HTML tabla", "table", &["html", "php"], "<table>\n\t<thead>\n\t\t<tr><th>${1:Columna}</th></tr>\n\t</thead>\n\t<tbody>\n\t\t<tr><td>$0</td></tr>\n\t</tbody>\n</table>"),
        s("PHP bloque", "php", &["php", "html"], "<?php\n$0\n?>"),
        s("PHP echo", "echo", &["php"], "<?= ${1:\\$variable} ?>"),
        s("PHP función", "fun", &["php"], "function ${1:nombre}(${2:\\$parametro})\n{\n\t$0\n}"),
        s("PHP clase", "class", &["php"], "class ${1:Nombre}\n{\n\tpublic function __construct(${2})\n\t{\n\t\t$0\n\t}\n}"),
        s("PHP foreach", "foreach", &["php"], "foreach (${1:\\$lista} as ${2:\\$valor}) {\n\t$0\n}"),
        s("Rust función", "fn", &["rust"], "fn ${1:nombre}(${2}) ${3:-> ()} {\n\t$0\n}"),
        s("Rust main", "main", &["rust"], "fn main() {\n\t$0\n}"),
        s("Rust struct", "struct", &["rust"], "#[derive(Debug, Clone)]\nstruct ${1:Nombre} {\n\t${2:campo}: ${3:String},\n}"),
        s("Rust impl", "impl", &["rust"], "impl ${1:Tipo} {\n\t$0\n}"),
        s("Rust test", "test", &["rust"], "#[test]\nfn ${1:prueba}() {\n\t$0\n}"),
        s("CSS regla", "regla", &["css", "scss", "less", "html", "php"], "${1:selector} {\n\t${2:propiedad}: ${3:valor};\n}"),
        s("CSS media query", "media", &["css", "scss", "less"], "@media (max-width: ${1:768px}) {\n\t$0\n}"),
        s("CSS flex centrado", "flex", &["css", "scss", "less"], "display: flex;\nalign-items: center;\njustify-content: ${1:center};"),
        s("JavaScript función", "fun", &["javascript", "typescript"], "function ${1:nombre}(${2}) {\n\t$0\n}"),
        s("JavaScript for", "for", &["javascript", "typescript", "php"], "for (let ${1:i} = 0; ${1:i} < ${2:n}; ${1:i}++) {\n\t$0\n}"),
        s("JavaScript console.log", "log", &["javascript", "typescript", "html"], "console.log(${1});"),
        s("Python función", "def", &["python"], "def ${1:nombre}(${2}):\n\t${0:pass}"),
        s("Fecha ISO de ejemplo", "fechaiso", &[], "2026-01-31"),
    ]
}

/// Une integrados y del usuario: los del usuario con el mismo disparador y lenguajes sustituyen al integrado.
pub fn combinar(usuario: &[Snippet]) -> Vec<Snippet> {
    let mut v: Vec<Snippet> = integrados().into_iter().filter(|b| !usuario.iter().any(|u| u.disparador == b.disparador && u.lenguajes == b.lenguajes)).collect();
    v.extend(usuario.iter().cloned());
    v
}

pub fn aplica(sn: &Snippet, syntax: &str) -> bool {
    if sn.lenguajes.is_empty() {
        return true;
    }
    let sy = syntax.to_lowercase();
    sn.lenguajes.iter().any(|l| {
        let l = l.to_lowercase();
        sy == l || sy.starts_with(&l) || (l == "html" && sy.contains("html")) || (l == "javascript" && sy.contains("javascript")) || (l == "css" && sy == "css")
    })
}

pub fn buscar<'a>(lista: &'a [Snippet], disparador: &str, syntax: &str) -> Option<&'a Snippet> {
    lista.iter().find(|s| s.disparador == disparador && aplica(s, syntax) && !s.lenguajes.is_empty()).or_else(|| lista.iter().find(|s| s.disparador == disparador && aplica(s, syntax)))
}

/// Resultado de expandir: texto final y grupos de marcadores (rango en caracteres relativo al inicio), en orden de salto; $0 al final.
#[derive(Debug, Clone, PartialEq)]
pub struct Expansion {
    pub text: String,
    pub stops: Vec<Vec<(usize, usize)>>,
}

/// Expande el contenido: convierte \t a la unidad de sangría, añade la sangría de la línea actual tras cada salto,
/// y resuelve $N / ${N:texto} / $SELECTION.
pub fn expandir(contenido: &str, sangria_linea: &str, unidad: &str, seleccion: &str) -> Expansion {
    let mut out = String::new();
    let mut n_out = 0usize; // caracteres en out
    let mut stops: Vec<(u32, usize, usize)> = Vec::new();
    let chars: Vec<char> = contenido.chars().collect();
    let mut i = 0;
    let push = |out: &mut String, n: &mut usize, t: &str| {
        out.push_str(t);
        *n += t.chars().count();
    };
    // pila de marcadores abiertos ${N: ...}
    let mut open: Vec<(u32, usize)> = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' if i + 1 < chars.len() && matches!(chars[i + 1], '$' | '}' | '\\') => {
                push(&mut out, &mut n_out, &chars[i + 1].to_string());
                i += 2;
            }
            '\t' => {
                push(&mut out, &mut n_out, unidad);
                i += 1;
            }
            '\n' => {
                push(&mut out, &mut n_out, "\n");
                push(&mut out, &mut n_out, sangria_linea);
                i += 1;
            }
            '}' if !open.is_empty() => {
                let (num, st) = open.pop().unwrap();
                stops.push((num, st, n_out));
                i += 1;
            }
            '$' => {
                let rest: String = chars[i + 1..].iter().collect();
                if rest.starts_with("SELECTION") || rest.starts_with("TM_SELECTED_TEXT") {
                    let l = if rest.starts_with("SELECTION") { 9 } else { 16 };
                    push(&mut out, &mut n_out, seleccion);
                    i += 1 + l;
                } else if rest.starts_with('{') {
                    let digits: String = chars[i + 2..].iter().take_while(|c| c.is_ascii_digit()).collect();
                    if digits.is_empty() {
                        push(&mut out, &mut n_out, "$");
                        i += 1;
                        continue;
                    }
                    let num: u32 = digits.parse().unwrap_or(0);
                    let after = i + 2 + digits.len();
                    if chars.get(after) == Some(&'}') {
                        stops.push((num, n_out, n_out));
                        i = after + 1;
                    } else if chars.get(after) == Some(&':') {
                        open.push((num, n_out));
                        i = after + 1;
                    } else {
                        push(&mut out, &mut n_out, "$");
                        i += 1;
                    }
                } else {
                    let digits: String = chars[i + 1..].iter().take_while(|c| c.is_ascii_digit()).collect();
                    if digits.is_empty() {
                        push(&mut out, &mut n_out, "$");
                        i += 1;
                    } else {
                        stops.push((digits.parse().unwrap_or(0), n_out, n_out));
                        i += 1 + digits.len();
                    }
                }
            }
            _ => {
                push(&mut out, &mut n_out, &c.to_string());
                i += 1;
            }
        }
    }
    // ordenar: 1,2,3… y 0 al final; agrupar repetidos (espejo)
    let mut nums: Vec<u32> = stops.iter().map(|s| s.0).collect();
    nums.sort_by_key(|&n| if n == 0 { u32::MAX } else { n });
    nums.dedup();
    let mut groups: Vec<Vec<(usize, usize)>> = nums.iter().map(|&n| {
        // si un marcador repetido tiene texto por defecto, los espejos vacíos lo copian? (se mantiene simple: rangos tal cual)
        let mut g: Vec<(usize, usize)> = stops.iter().filter(|s| s.0 == n).map(|s| (s.1, s.2)).collect();
        g.sort();
        g
    }).collect();
    if !nums.contains(&0) {
        groups.push(vec![(n_out, n_out)]);
    }
    Expansion { text: out, stops: groups }
}

//! Conversión de Markdown y de un subconjunto de HTML a bloques para pintar en egui.
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

#[derive(Clone, Debug, PartialEq)]
pub enum Trozo {
    Texto(String),
    Negrita(Vec<Trozo>),
    Cursiva(Vec<Trozo>),
    Tachado(Vec<Trozo>),
    Codigo(String),
    Enlace { texto: Vec<Trozo>, url: String },
}

impl Trozo {
    pub fn plano(&self) -> String {
        match self {
            Trozo::Texto(s) | Trozo::Codigo(s) => s.clone(),
            Trozo::Negrita(t) | Trozo::Cursiva(t) | Trozo::Tachado(t) => t.iter().map(|x| x.plano()).collect(),
            Trozo::Enlace { texto, .. } => texto.iter().map(|x| x.plano()).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Bloque {
    Encabezado { nivel: u8, texto: Vec<Trozo> },
    Parrafo(Vec<Trozo>),
    Codigo { lang: String, texto: String },
    Lista { ordenada: bool, start: u64, items: Vec<Vec<Bloque>> },
    Cita(Vec<Bloque>),
    Tabla { cabe: Vec<Vec<Trozo>>, filas: Vec<Vec<Vec<Trozo>>> },
    Separador,
    Imagen { alt: String, dest: String },
    HtmlCrudo(String),
}

fn opts() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS
}

/// Parte un documento Markdown en bloques.
pub fn de_markdown(src: &str) -> Vec<Bloque> {
    let p = Parser::new_ext(src, opts());
    de_eventos(p)
}

fn de_eventos<'a>(parser: impl Iterator<Item = Event<'a>>) -> Vec<Bloque> {
    let evs: Vec<Event> = parser.collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < evs.len() {
        if let Some((b, n)) = leer_bloque(&evs, i) {
            out.push(b);
            i = n;
        } else {
            i += 1;
        }
    }
    out
}

fn leer_bloque(evs: &[Event], mut i: usize) -> Option<(Bloque, usize)> {
    match &evs[i] {
        Event::Start(Tag::Heading { level, .. }) => {
            let nivel = *level as u8;
            i += 1;
            let (texto, j) = leer_linea(evs, i, &cierra_heading());
            Some((Bloque::Encabezado { nivel, texto }, j))
        }
        Event::Start(Tag::Paragraph) => {
            i += 1;
            let (texto, j) = leer_linea(evs, i, &matches_end(|e| matches!(e, TagEnd::Paragraph)));
            // una imagen sola en el párrafo se promociona
            if texto.len() == 1 {
                if let Trozo::Enlace { .. } = &texto[0] {}
            }
            Some((Bloque::Parrafo(texto), j))
        }
        Event::Start(Tag::Image { dest_url, title: _, .. }) => {
            let dest = dest_url.to_string();
            i += 1;
            let (texto, j) = leer_linea(evs, i, &matches_end(|e| matches!(e, TagEnd::Image)));
            let alt = texto.iter().map(|t| t.plano()).collect();
            Some((Bloque::Imagen { alt, dest }, j))
        }
        Event::Start(Tag::CodeBlock(kind)) => {
            let lang = match kind {
                CodeBlockKind::Fenced(l) => l.to_string(),
                CodeBlockKind::Indented => String::new(),
            };
            i += 1;
            let mut texto = String::new();
            while i < evs.len() {
                match &evs[i] {
                    Event::Text(t) | Event::Code(t) => texto.push_str(t),
                    Event::End(TagEnd::CodeBlock) => {
                        i += 1;
                        break;
                    }
                    _ => {}
                }
                i += 1;
            }
            if texto.ends_with('\n') {
                texto.pop();
            }
            Some((Bloque::Codigo { lang, texto }, i))
        }
        Event::Start(Tag::List(start)) => {
            let ordenada = start.is_some();
            let start = start.unwrap_or(1);
            i += 1;
            let mut items = Vec::new();
            while i < evs.len() {
                match &evs[i] {
                    Event::Start(Tag::Item) => {
                        i += 1;
                        let mut bloques = Vec::new();
                        while i < evs.len() && !matches!(&evs[i], Event::End(TagEnd::Item) | Event::Start(Tag::Item) | Event::End(TagEnd::List(_))) {
                            if let Some((b, n)) = leer_bloque(evs, i) {
                                bloques.push(b);
                                i = n;
                            } else {
                                // texto suelto dentro del ítem; no se consume el cierre
                                let (t, n) = leer_linea_no_consumir(evs, i, &|e| matches!(e, Event::End(TagEnd::Item) | Event::Start(Tag::Item) | Event::Start(Tag::List(_)) | Event::End(TagEnd::List(_))));
                                if !t.is_empty() {
                                    bloques.push(Bloque::Parrafo(t));
                                }
                                i = n;
                            }
                        }
                        if i < evs.len() && matches!(&evs[i], Event::End(TagEnd::Item)) {
                            i += 1; // End Item
                        }
                        items.push(bloques);
                    }
                    Event::End(TagEnd::List(_)) => {
                        i += 1;
                        break;
                    }
                    _ => i += 1,
                }
            }
            Some((Bloque::Lista { ordenada, start, items }, i))
        }
        Event::Start(Tag::BlockQuote(_)) => {
            i += 1;
            let mut bloques = Vec::new();
            while i < evs.len() && !matches!(&evs[i], Event::End(TagEnd::BlockQuote(_))) {
                if let Some((b, n)) = leer_bloque(evs, i) {
                    bloques.push(b);
                    i = n;
                } else {
                    i += 1;
                }
            }
            if i < evs.len() {
                i += 1;
            }
            Some((Bloque::Cita(bloques), i))
        }
        Event::Start(Tag::Table(_)) => {
            i += 1;
            let mut cabe = Vec::new();
            let mut filas = Vec::new();
            let mut fila_actual: Vec<Vec<Trozo>> = Vec::new();
            let mut en_cabe = false;
            while i < evs.len() {
                match &evs[i] {
                    Event::Start(Tag::TableHead) => {
                        en_cabe = true;
                        i += 1;
                    }
                    Event::End(TagEnd::TableHead) => {
                        en_cabe = false;
                        i += 1;
                    }
                    Event::Start(Tag::TableRow) => {
                        fila_actual.clear();
                        i += 1;
                    }
                    Event::End(TagEnd::TableRow) => {
                        if en_cabe {
                            cabe = fila_actual.clone();
                        } else {
                            filas.push(fila_actual.clone());
                        }
                        fila_actual.clear();
                        i += 1;
                    }
                    Event::Start(Tag::TableCell) => {
                        i += 1;
                        let (t, n) = leer_linea(evs, i, &matches_end(|e| matches!(e, TagEnd::TableCell)));
                        fila_actual.push(t);
                        i = n;
                    }
                    Event::End(TagEnd::Table) => {
                        i += 1;
                        break;
                    }
                    _ => i += 1,
                }
            }
            Some((Bloque::Tabla { cabe, filas }, i))
        }
        Event::Rule => Some((Bloque::Separador, i + 1)),
        Event::Html(s) | Event::InlineHtml(s) => {
            // trozo HTML incrustado: lo intentamos como HTML simple si es un bloque
            Some((Bloque::HtmlCrudo(s.to_string()), i + 1))
        }
        Event::Text(s) if i == 0 || matches!(evs.get(i.saturating_sub(1)), Some(Event::End(_))) => {
            // texto suelto
            Some((Bloque::Parrafo(vec![Trozo::Texto(s.to_string())]), i + 1))
        }
        _ => None,
    }
}

fn cierra_heading() -> impl Fn(&Event) -> bool {
    |e| matches!(e, Event::End(TagEnd::Heading(_)))
}

fn matches_end(f: impl Fn(&TagEnd) -> bool) -> impl Fn(&Event) -> bool {
    move |e| matches!(e, Event::End(t) if f(t))
}


fn leer_linea_no_consumir(evs: &[Event], i: usize, fin: &dyn Fn(&Event) -> bool) -> (Vec<Trozo>, usize) {
    let (t, n) = leer_linea(evs, i, fin);
    // leer_linea consume el evento de fin; lo devolvemos
    if n > i && n <= evs.len() && n > 0 && fin(&evs[n - 1]) {
        (t, n - 1)
    } else {
        (t, n)
    }
}

fn leer_linea(evs: &[Event], mut i: usize, fin: &dyn Fn(&Event) -> bool) -> (Vec<Trozo>, usize) {
    let mut out = Vec::new();
    while i < evs.len() && !fin(&evs[i]) {
        match &evs[i] {
            Event::Text(t) => {
                out.push(Trozo::Texto(t.to_string()));
                i += 1;
            }
            Event::Code(t) => {
                out.push(Trozo::Codigo(t.to_string()));
                i += 1;
            }
            Event::SoftBreak | Event::HardBreak => {
                out.push(Trozo::Texto("\n".into()));
                i += 1;
            }
            Event::Start(Tag::Strong) => {
                i += 1;
                let (inner, n) = leer_linea(evs, i, &matches_end(|e| matches!(e, TagEnd::Strong)));
                out.push(Trozo::Negrita(inner));
                i = n;
            }
            Event::Start(Tag::Emphasis) => {
                i += 1;
                let (inner, n) = leer_linea(evs, i, &matches_end(|e| matches!(e, TagEnd::Emphasis)));
                out.push(Trozo::Cursiva(inner));
                i = n;
            }
            Event::Start(Tag::Strikethrough) => {
                i += 1;
                let (inner, n) = leer_linea(evs, i, &matches_end(|e| matches!(e, TagEnd::Strikethrough)));
                out.push(Trozo::Tachado(inner));
                i = n;
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                let url = dest_url.to_string();
                i += 1;
                let (inner, n) = leer_linea(evs, i, &matches_end(|e| matches!(e, TagEnd::Link)));
                out.push(Trozo::Enlace { texto: inner, url });
                i = n;
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                let dest = dest_url.to_string();
                i += 1;
                let (inner, n) = leer_linea(evs, i, &matches_end(|e| matches!(e, TagEnd::Image)));
                let alt = inner.iter().map(|t| t.plano()).collect::<String>();
                // una imagen en línea se representa como enlace con el destino
                out.push(Trozo::Enlace { texto: vec![Trozo::Texto(if alt.is_empty() { dest.clone() } else { alt })], url: dest });
                i = n;
            }
            Event::Html(s) | Event::InlineHtml(s) => {
                out.push(Trozo::Texto(strip_tags(s)));
                i += 1;
            }
            Event::End(_) => {
                i += 1;
                break;
            }
            _ => i += 1,
        }
    }
    if i < evs.len() && fin(&evs[i]) {
        i += 1;
    }
    (out, i)
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut en = false;
    for c in s.chars() {
        match c {
            '<' => en = true,
            '>' => en = false,
            _ if !en => out.push(c),
            _ => {}
        }
    }
    html_unescape(&out)
}

fn html_unescape(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&nbsp;", " ")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

/// HTML simplificado: se ignoran script/style y se pintan encabezados, listas, tablas, enlaces e imágenes.
pub fn de_html(src: &str) -> Vec<Bloque> {
    // Si parece un documento completo, nos quedamos con el body.
    let lower = src.to_ascii_lowercase();
    let recorte = if let (Some(a), Some(b)) = (find_ci(&lower, "<body"), find_ci(&lower, "</body>")) {
        let ini = src[a..].find('>').map(|x| a + x + 1).unwrap_or(a);
        &src[ini..b]
    } else {
        src
    };
    // quitar script y style
    let limpio = quitar_bloques(recorte, &["script", "style"]);
    // reutilizar el parser de markdown no vale; hacemos un recorredor sencillo y,
    // para el contenido textual con etiquetas de frase, convertimos a un HTML «plano»
    // envuelto de forma que pulldown no interfiere. Recorremos etiquetas de bloque.
    parsear_html(&limpio)
}

fn find_ci(hay: &str, n: &str) -> Option<usize> {
    hay.find(n)
}

fn quitar_bloques(src: &str, tags: &[&str]) -> String {
    let lower = src.to_ascii_lowercase();
    let mut out = String::new();
    let mut i = 0;
    let bytes = src.as_bytes();
    while i < src.len() {
        let mut recortado = false;
        for t in tags {
            let ab = format!("<{t}");
            if lower[i..].starts_with(&ab) {
                let cierra = format!("</{t}>");
                if let Some(rel) = lower[i + ab.len()..].find(&cierra) {
                    i = i + ab.len() + rel + cierra.len();
                    recortado = true;
                    break;
                }
            }
        }
        if recortado {
            continue;
        }
        // copiar un carácter utf-8
        let c = src[i..].chars().next().unwrap();
        out.push(c);
        i += c.len_utf8();
        let _ = bytes;
    }
    out
}

fn parsear_html(src: &str) -> Vec<Bloque> {
    let tokens = tokenizar(src);
    let mut i = 0;
    let mut out = Vec::new();
    while i < tokens.len() {
        if let Some((b, n)) = html_bloque(&tokens, i) {
            out.push(b);
            i = n;
        } else {
            i += 1;
        }
    }
    if out.is_empty() {
        let plano = texto_plano(src);
        if !plano.trim().is_empty() {
            out.push(Bloque::Parrafo(vec![Trozo::Texto(plano)]));
        }
    }
    out
}

#[derive(Clone, Debug)]
enum Tok {
    Abre { nombre: String, attrs: Vec<(String, String)>, autoclose: bool },
    Cierra(String),
    Texto(String),
}

fn tokenizar(src: &str) -> Vec<Tok> {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        if chars[i] == '<' {
            if chars.get(i..i + 4) == Some(&['<', '!', '-', '-']) {
                if let Some(rel) = chars[i + 4..].windows(3).position(|w| w == ['-', '-', '>']) {
                    i += 4 + rel + 3;
                    continue;
                }
            }
            if chars.get(i + 1) == Some(&'!') || chars.get(i + 1) == Some(&'?') {
                while i < chars.len() && chars[i] != '>' {
                    i += 1;
                }
                i += 1;
                continue;
            }
            i += 1;
            let cierra = i < chars.len() && chars[i] == '/';
            if cierra {
                i += 1;
            }
            let ini = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '-' || chars[i] == ':') {
                i += 1;
            }
            let nombre: String = chars[ini..i].iter().collect::<String>().to_ascii_lowercase();
            let mut attrs = Vec::new();
            let mut auto = false;
            while i < chars.len() && chars[i] != '>' {
                if chars[i] == '/' {
                    auto = true;
                    i += 1;
                    continue;
                }
                if chars[i].is_ascii_alphabetic() {
                    let a0 = i;
                    while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '-') {
                        i += 1;
                    }
                    let an: String = chars[a0..i].iter().collect::<String>().to_ascii_lowercase();
                    while i < chars.len() && chars[i].is_whitespace() {
                        i += 1;
                    }
                    let mut val = String::new();
                    if i < chars.len() && chars[i] == '=' {
                        i += 1;
                        while i < chars.len() && chars[i].is_whitespace() {
                            i += 1;
                        }
                        if i < chars.len() && (chars[i] == '"' || chars[i] == '\'') {
                            let q = chars[i];
                            i += 1;
                            let v0 = i;
                            while i < chars.len() && chars[i] != q {
                                i += 1;
                            }
                            val = chars[v0..i].iter().collect();
                            if i < chars.len() {
                                i += 1;
                            }
                        } else {
                            let v0 = i;
                            while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '>' && chars[i] != '/' {
                                i += 1;
                            }
                            val = chars[v0..i].iter().collect();
                        }
                    }
                    attrs.push((an, html_unescape(&val)));
                    continue;
                }
                i += 1;
            }
            if i < chars.len() && chars[i] == '>' {
                i += 1;
            }
            if nombre.is_empty() {
                continue;
            }
            if cierra {
                out.push(Tok::Cierra(nombre));
            } else {
                out.push(Tok::Abre { nombre, attrs, autoclose: auto });
            }
        } else {
            let i0 = i;
            while i < chars.len() && chars[i] != '<' {
                i += 1;
            }
            let t: String = chars[i0..i].iter().collect();
            let t = html_unescape(&t);
            if !t.is_empty() {
                out.push(Tok::Texto(t));
            }
        }
    }
    out
}

fn html_bloque(toks: &[Tok], i: usize) -> Option<(Bloque, usize)> {
    match &toks[i] {
        Tok::Abre { nombre, attrs, autoclose } => match nombre.as_str() {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let nivel = nombre.as_bytes()[1] - b'0';
                let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                Some((Bloque::Encabezado { nivel, texto: linea_de(&inner) }, j))
            }
            "p" | "div" | "section" | "article" | "header" | "footer" | "main" | "span" => {
                let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                // si solo contiene bloques, devolverlos aplanados: el llamador solo toma uno.
                // Para divs con hijos de bloque, los extraemos.
                let hijos = parsear_tokens(&inner);
                if hijos.len() == 1 {
                    Some((hijos.into_iter().next().unwrap(), j))
                } else if hijos.is_empty() {
                    Some((Bloque::Parrafo(linea_de(&inner)), j))
                } else if nombre == "div" || nombre == "section" || nombre == "article" || nombre == "main" || nombre == "header" || nombre == "footer" {
                    // devolvemos el primero y... no, mejor un grupo. Usamos una cita visualmente neutra? 
                    // Concatenamos: el invocador no soporta múltiples. Empaquetamos como cita (sin estilo especial se pinta con margen).
                    Some((Bloque::Cita(hijos), j))
                } else {
                    Some((Bloque::Parrafo(linea_de(&inner)), j))
                }
            }
            "pre" => {
                let (inner, j) = tomar_hasta(toks, i + 1, "pre");
                let texto = texto_de(&inner);
                Some((Bloque::Codigo { lang: String::new(), texto }, j))
            }
            "code" if *autoclose => None,
            "ul" | "ol" => {
                let ordenada = nombre == "ol";
                let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                let mut items = Vec::new();
                let mut k = 0;
                while k < inner.len() {
                    if let Tok::Abre { nombre: n, .. } = &inner[k] {
                        if n == "li" {
                            let (c, n2) = tomar_hasta(&inner, k + 1, "li");
                            let mut bl = parsear_tokens(&c);
                            if bl.is_empty() {
                                bl.push(Bloque::Parrafo(linea_de(&c)));
                            }
                            items.push(bl);
                            k = n2;
                            continue;
                        }
                    }
                    k += 1;
                }
                Some((Bloque::Lista { ordenada, start: 1, items }, j))
            }
            "blockquote" => {
                let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                Some((Bloque::Cita(parsear_tokens(&inner)), j))
            }
            "hr" => Some((Bloque::Separador, i + 1)),
            "br" => Some((Bloque::Parrafo(vec![Trozo::Texto("\n".into())]), i + 1)),
            "img" => {
                let dest = attr(attrs, "src").unwrap_or_default();
                let alt = attr(attrs, "alt").unwrap_or_default();
                Some((Bloque::Imagen { alt, dest }, i + 1))
            }
            "table" => {
                let (inner, j) = tomar_hasta(toks, i + 1, "table");
                let (cabe, filas) = tabla_de(&inner);
                Some((Bloque::Tabla { cabe, filas }, j))
            }
            "a" | "strong" | "b" | "em" | "i" | "code" | "u" | "s" | "del" => {
                // frase suelta a nivel de bloque → párrafo
                let (inner, j) = html_linea(toks, i);
                Some((Bloque::Parrafo(inner), j))
            }
            _ if *autoclose => None,
            _ => {
                let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                let hijos = parsear_tokens(&inner);
                if hijos.is_empty() {
                    let t = linea_de(&inner);
                    if t.iter().all(|x| matches!(x, Trozo::Texto(s) if s.trim().is_empty())) {
                        None
                    } else {
                        Some((Bloque::Parrafo(t), j))
                    }
                } else if hijos.len() == 1 {
                    Some((hijos.into_iter().next().unwrap(), j))
                } else {
                    Some((Bloque::Cita(hijos), j))
                }
            }
        },
        Tok::Texto(s) if !s.trim().is_empty() => Some((Bloque::Parrafo(vec![Trozo::Texto(s.clone())]), i + 1)),
        _ => None,
    }
}

fn parsear_tokens(toks: &[Tok]) -> Vec<Bloque> {
    let mut i = 0;
    let mut out = Vec::new();
    while i < toks.len() {
        if let Some((b, n)) = html_bloque(toks, i) {
            out.push(b);
            i = n;
        } else {
            i += 1;
        }
    }
    out
}

fn tomar_hasta(toks: &[Tok], mut i: usize, nombre: &str) -> (Vec<Tok>, usize) {
    let mut inner = Vec::new();
    let mut prof = 1i32;
    while i < toks.len() {
        match &toks[i] {
            Tok::Abre { nombre: n, autoclose, .. } if n == nombre && !*autoclose => {
                prof += 1;
                inner.push(toks[i].clone());
            }
            Tok::Cierra(n) if n == nombre => {
                prof -= 1;
                if prof == 0 {
                    return (inner, i + 1);
                }
                inner.push(toks[i].clone());
            }
            _ => inner.push(toks[i].clone()),
        }
        i += 1;
    }
    (inner, i)
}

fn linea_de(toks: &[Tok]) -> Vec<Trozo> {
    let (t, _) = html_linea(toks, 0);
    t
}

fn html_linea(toks: &[Tok], mut i: usize) -> (Vec<Trozo>, usize) {
    let mut out = Vec::new();
    while i < toks.len() {
        match &toks[i] {
            Tok::Texto(s) => {
                out.push(Trozo::Texto(s.clone()));
                i += 1;
            }
            Tok::Abre { nombre, attrs, autoclose } => match nombre.as_str() {
                "br" => {
                    out.push(Trozo::Texto("\n".into()));
                    i += 1;
                }
                "img" => {
                    let dest = attr(attrs, "src").unwrap_or_default();
                    let alt = attr(attrs, "alt").unwrap_or_default();
                    out.push(Trozo::Enlace { texto: vec![Trozo::Texto(if alt.is_empty() { dest.clone() } else { alt })], url: dest });
                    i += 1;
                }
                "strong" | "b" => {
                    let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                    out.push(Trozo::Negrita(linea_de(&inner)));
                    i = j;
                }
                "em" | "i" => {
                    let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                    out.push(Trozo::Cursiva(linea_de(&inner)));
                    i = j;
                }
                "s" | "del" | "strike" => {
                    let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                    out.push(Trozo::Tachado(linea_de(&inner)));
                    i = j;
                }
                "code" | "kbd" | "samp" => {
                    let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                    out.push(Trozo::Codigo(texto_de(&inner)));
                    i = j;
                }
                "a" => {
                    let url = attr(attrs, "href").unwrap_or_default();
                    let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                    out.push(Trozo::Enlace { texto: linea_de(&inner), url });
                    i = j;
                }
                _ if *autoclose => i += 1,
                _ => {
                    let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                    out.extend(linea_de(&inner));
                    i = j;
                }
            },
            Tok::Cierra(_) => break,
        }
    }
    (out, i)
}

fn texto_de(toks: &[Tok]) -> String {
    linea_de(toks).iter().map(|t| t.plano()).collect()
}

fn attr(attrs: &[(String, String)], n: &str) -> Option<String> {
    attrs.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone())
}

fn tabla_de(toks: &[Tok]) -> (Vec<Vec<Trozo>>, Vec<Vec<Vec<Trozo>>>) {
    let mut cabe = Vec::new();
    let mut filas = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        match &toks[i] {
            Tok::Abre { nombre, .. } if nombre == "thead" => {
                let (inner, j) = tomar_hasta(toks, i + 1, "thead");
                for fila in filas_de(&inner) {
                    if cabe.is_empty() {
                        cabe = fila;
                    }
                }
                i = j;
            }
            Tok::Abre { nombre, .. } if nombre == "tr" => {
                let (inner, j) = tomar_hasta(toks, i + 1, "tr");
                let es_cabe = inner.iter().any(|t| matches!(t, Tok::Abre { nombre, .. } if nombre == "th"));
                let fila = celdas_de(&inner);
                if es_cabe && cabe.is_empty() {
                    cabe = fila;
                } else {
                    filas.push(fila);
                }
                i = j;
            }
            Tok::Abre { nombre, .. } if nombre == "tbody" || nombre == "tfoot" => {
                let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                filas.extend(filas_de(&inner));
                i = j;
            }
            _ => i += 1,
        }
    }
    (cabe, filas)
}

fn filas_de(toks: &[Tok]) -> Vec<Vec<Vec<Trozo>>> {
    let mut v = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        if let Tok::Abre { nombre, .. } = &toks[i] {
            if nombre == "tr" {
                let (inner, j) = tomar_hasta(toks, i + 1, "tr");
                v.push(celdas_de(&inner));
                i = j;
                continue;
            }
        }
        i += 1;
    }
    v
}

fn celdas_de(toks: &[Tok]) -> Vec<Vec<Trozo>> {
    let mut v = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        if let Tok::Abre { nombre, .. } = &toks[i] {
            if nombre == "td" || nombre == "th" {
                let (inner, j) = tomar_hasta(toks, i + 1, nombre);
                v.push(linea_de(&inner));
                i = j;
                continue;
            }
        }
        i += 1;
    }
    v
}

fn texto_plano(s: &str) -> String {
    strip_tags(s)
}

/// Convierte Markdown a HTML sencillo (para «Abrir en el navegador»).
pub fn markdown_a_html(src: &str, titulo: &str) -> String {
    let mut body = String::new();
    pulldown_cmark::html::push_html(&mut body, Parser::new_ext(src, opts()));
    envoltor_html(titulo, &body)
}

pub fn envoltor_html(titulo: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html lang=\"es\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>\nbody{{font-family:system-ui,Segoe UI,sans-serif;max-width:52rem;margin:1.5rem auto;padding:0 1.2rem;line-height:1.55;color:#222}}\npre,code{{font-family:Consolas,Menlo,monospace}}\npre{{background:#f4f4f6;padding:0.8rem 1rem;overflow:auto;border-radius:6px}}\ncode{{background:#f4f4f6;padding:0.1em 0.3em;border-radius:4px}}\npre code{{background:none;padding:0}}\ntable{{border-collapse:collapse}}\ntd,th{{border:1px solid #ccc;padding:0.3em 0.6em}}\nimg{{max-width:100%}}\nblockquote{{border-left:4px solid #ccc;margin-left:0;padding-left:1rem;color:#555}}\n</style>\n</head>\n<body>\n{}\n</body>\n</html>\n",
        html_escape(titulo),
        body
    )
}

pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// ¿Hay que tratar este documento como vista previa?
pub fn tipo_previa(syntax: &str, nombre: Option<&str>) -> Option<&'static str> {
    let s = syntax.to_ascii_lowercase();
    let n = nombre.unwrap_or("").to_ascii_lowercase();
    if s.contains("markdown") || n.ends_with(".md") || n.ends_with(".markdown") || n.ends_with(".mdown") {
        Some("md")
    } else if s.contains("html") || n.ends_with(".html") || n.ends_with(".htm") {
        Some("html")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_basico() {
        let b = de_markdown("# Título\n\nHola **mundo** y `code`.\n\n- uno\n- dos\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n```rust\nfn x(){}\n```\n\n[web](https://example.com)\n");
        assert!(matches!(&b[0], Bloque::Encabezado { nivel: 1, .. }), "{b:?}");
        assert!(matches!(&b[1], Bloque::Parrafo(t) if t.iter().any(|x| matches!(x, Trozo::Negrita(_)))), "{b:?}");
        assert!(matches!(&b[2], Bloque::Lista { ordenada: false, items, .. } if items.len() == 2), "{b:?}");
        assert!(b.iter().any(|x| matches!(x, Bloque::Tabla { filas, .. } if !filas.is_empty())), "{b:?}");
        assert!(b.iter().any(|x| matches!(x, Bloque::Codigo { lang, .. } if lang == "rust")), "{b:?}");
    }

    #[test]
    fn html_basico() {
        let b = de_html("<html><head><style>x{color:red}</style><title>t</title></head><body><h1>Hola</h1><p>Un <b>texto</b> con <a href=\"https://x\">enlace</a>.</p><ul><li>a</li><li>b</li></ul><table><tr><th>A</th><th>B</th></tr><tr><td>1</td><td>2</td></tr></table><img src=\"foto.png\" alt=\"foto\"></body></html>");
        assert!(b.iter().any(|x| matches!(x, Bloque::Encabezado { nivel: 1, .. })), "{b:?}");
        assert!(b.iter().any(|x| matches!(x, Bloque::Parrafo(t) if t.iter().any(|y| matches!(y, Trozo::Negrita(_))))), "{b:?}");
        assert!(b.iter().any(|x| matches!(x, Bloque::Lista { items, .. } if items.len()==2)), "{b:?}");
        assert!(b.iter().any(|x| matches!(x, Bloque::Tabla { filas, .. } if filas.len()==1)), "{b:?}");
        assert!(b.iter().any(|x| matches!(x, Bloque::Imagen { dest, .. } if dest == "foto.png")), "{b:?}");
        assert!(!format!("{b:?}").contains("color:red"));
    }

    #[test]
    fn markdown_a_html_tiene_titulo() {
        let h = markdown_a_html("# Hola", "Nota");
        assert!(h.contains("<title>Nota</title>"));
        assert!(h.contains("<h1>Hola</h1>"));
    }
}

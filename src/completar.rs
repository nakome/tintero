//! Autocompletado: palabras de los documentos abiertos, palabras clave por lenguaje, snippets
//! y cierre automático de etiquetas HTML.
use crate::buffer::{is_word_char, Document, Sel, Selections};
use crate::snippets::{self, Snippet};

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub texto: String,
    pub etiqueta: String,
    pub detalle: String,
    pub snippet: Option<Snippet>,
}

#[derive(Clone, Debug)]
pub struct Estado {
    pub inicio: usize,
    pub prefijo: String,
    pub items: Vec<Item>,
    pub sel: usize,
}

impl Estado {
    pub fn seleccionar(&mut self, delta: isize) {
        if self.items.is_empty() {
            return;
        }
        let n = self.items.len() as isize;
        let mut i = self.sel as isize + delta;
        if i < 0 {
            i = n - 1;
        } else if i >= n {
            i = 0;
        }
        self.sel = i as usize;
    }
    pub fn actual(&self) -> Option<&Item> {
        self.items.get(self.sel)
    }
}

pub fn familia(syntax: &str) -> &'static str {
    let s = syntax.to_ascii_lowercase();
    if s.contains("php") {
        "php"
    } else if s.contains("css") || s.contains("scss") || s.contains("less") || s.contains("sass") {
        "css"
    } else if s.contains("javascript") || s.contains("typescript") || s == "js" || s.contains("jsx") || s.contains("tsx") {
        "js"
    } else if s.contains("html") || s.contains("xml") || s.contains("vue") || s.contains("svg") {
        "html"
    } else if s.contains("rust") {
        "rust"
    } else {
        "otro"
    }
}

/// Prefijo que se está escribiendo en `pos` (el cursor).
pub fn prefijo_en(d: &Document, pos: usize) -> (usize, String) {
    let pos = pos.min(d.len());
    if en_contexto_etiqueta(d, pos) {
        // incluye '<' o '</' en el arranque, pero el prefijo de filtrado es el nombre
        let mut i = pos;
        while i > 0 {
            let c = d.char_at(i - 1).unwrap_or('\0');
            if is_word_char(c) || c == '-' || c == ':' {
                i -= 1;
            } else {
                break;
            }
        }
        return (i, d.slice(i, pos));
    }
    let mut i = pos;
    while i > 0 && is_word_char(d.char_at(i - 1).unwrap_or('\0')) {
        i -= 1;
    }
    (i, d.slice(i, pos))
}

fn en_contexto_etiqueta(d: &Document, pos: usize) -> bool {
    let mut i = pos;
    while i > 0 {
        let c = d.char_at(i - 1).unwrap_or('\0');
        if c == '<' {
            return true;
        }
        if c == '>' || c == '\n' {
            return false;
        }
        if !is_word_char(c) && c != '/' && c != '-' && c != ':' && !c.is_whitespace() && c != '!' {
            // podría ser un atributo: seguimos hacia la '<' de la etiqueta
            if c == '=' || c == '"' || c == '\'' {
                // estamos en atributos, no en el nombre
                return false;
            }
        }
        i -= 1;
        if pos - i > 80 {
            return false;
        }
    }
    false
}

/// Palabras de longitud ≥ 3 en todos los textos dados.
pub fn palabras_de(textos: &[&str], minimo: usize) -> Vec<String> {
    let mut set = std::collections::BTreeSet::new();
    for t in textos {
        let mut actual = String::new();
        for c in t.chars() {
            if is_word_char(c) {
                actual.push(c);
            } else if !actual.is_empty() {
                if actual.chars().count() >= minimo {
                    set.insert(actual.clone());
                }
                actual.clear();
            }
        }
        if actual.chars().count() >= minimo {
            set.insert(actual);
        }
    }
    set.into_iter().collect()
}

fn coincide(item: &str, prefijo: &str) -> bool {
    if prefijo.is_empty() {
        return true;
    }
    item.to_ascii_lowercase().starts_with(&prefijo.to_ascii_lowercase())
}

pub fn sugerencias(
    d: &Document,
    pos: usize,
    textos_abiertos: &[&str],
    snippets: &[Snippet],
    max: usize,
) -> Estado {
    let (inicio, prefijo) = prefijo_en(d, pos);
    let fam = familia(&d.syntax);
    let mut items: Vec<Item> = Vec::new();
    let mut vistos = std::collections::BTreeSet::new();
    let mut push = |it: Item| {
        if vistos.insert(it.texto.to_ascii_lowercase()) {
            items.push(it);
        }
    };

    // snippets cuyo disparador empieza por el prefijo
    if !prefijo.is_empty() {
        for sn in snippets {
            if !snippets::aplica(sn, &d.syntax) {
                continue;
            }
            if coincide(&sn.disparador, &prefijo) {
                push(Item {
                    texto: sn.disparador.clone(),
                    etiqueta: format!("{}  ({})", sn.nombre, sn.disparador),
                    detalle: "snippet".into(),
                    snippet: Some(sn.clone()),
                });
            }
        }
    }

    // palabras clave / etiquetas / propiedades
    for (palabra, detalle) in catalogo(fam, d, pos) {
        if coincide(&palabra, &prefijo) && palabra != prefijo {
            push(Item { texto: palabra.clone(), etiqueta: palabra, detalle: detalle.into(), snippet: None });
        }
    }

    // palabras de documentos abiertos
    if prefijo.chars().count() >= 1 {
        for w in palabras_de(textos_abiertos, 3) {
            if coincide(&w, &prefijo) && w != prefijo {
                push(Item { texto: w.clone(), etiqueta: w, detalle: "palabra".into(), snippet: None });
            }
        }
    }

    // orden: snippets, luego coincidencia exacta de mayúsculas, luego cortas primero
    items.sort_by(|a, b| {
        let ra = rango(a, &prefijo);
        let rb = rango(b, &prefijo);
        ra.cmp(&rb).then_with(|| a.texto.len().cmp(&b.texto.len())).then_with(|| a.texto.to_ascii_lowercase().cmp(&b.texto.to_ascii_lowercase()))
    });
    if items.len() > max {
        items.truncate(max);
    }
    Estado { inicio, prefijo, items, sel: 0 }
}

fn rango(it: &Item, prefijo: &str) -> u8 {
    if it.snippet.is_some() {
        0
    } else if it.detalle != "palabra" && it.texto.starts_with(prefijo) {
        1
    } else if it.detalle != "palabra" {
        2
    } else if it.texto.starts_with(prefijo) {
        3
    } else {
        4
    }
}

fn catalogo(fam: &str, d: &Document, pos: usize) -> Vec<(String, &'static str)> {
    let mut v = Vec::new();
    match fam {
        "php" => {
            v.extend(PHP_KW.iter().map(|s| (s.to_string(), "PHP")));
            v.extend(PHP_FN.iter().map(|s| (s.to_string(), "función")));
            // en PHP también hay HTML
            if parece_html_php(d, pos) {
                v.extend(HTML_TAGS.iter().map(|s| (s.to_string(), "etiqueta")));
                v.extend(HTML_ATTR.iter().map(|s| (s.to_string(), "atributo")));
            }
        }
        "css" => {
            if en_valor_css(d, pos) {
                v.extend(CSS_VAL.iter().map(|s| (s.to_string(), "valor")));
            } else {
                v.extend(CSS_PROP.iter().map(|s| (s.to_string(), "propiedad")));
                v.extend(CSS_VAL.iter().map(|s| (s.to_string(), "valor")));
            }
        }
        "html" => {
            if en_contexto_etiqueta(d, pos) {
                v.extend(HTML_TAGS.iter().map(|s| (s.to_string(), "etiqueta")));
            } else if en_atributo(d, pos) {
                v.extend(HTML_ATTR.iter().map(|s| (s.to_string(), "atributo")));
            } else {
                v.extend(HTML_TAGS.iter().map(|s| (s.to_string(), "etiqueta")));
                v.extend(HTML_ATTR.iter().map(|s| (s.to_string(), "atributo")));
            }
        }
        "js" => {
            v.extend(JS_KW.iter().map(|s| (s.to_string(), "JS")));
            v.extend(JS_FN.iter().map(|s| (s.to_string(), "función")));
        }
        "rust" => {
            v.extend(RUST_KW.iter().map(|s| (s.to_string(), "Rust")));
            v.extend(RUST_TY.iter().map(|s| (s.to_string(), "tipo")));
        }
        _ => {}
    }
    v
}

fn parece_html_php(d: &Document, pos: usize) -> bool {
    let t = d.slice(0, pos);
    let php = t.rfind("<?");
    let fin = t.rfind("?>");
    match (php, fin) {
        (Some(a), Some(b)) => b > a, // último fue cierre → HTML
        (Some(_), None) => false,
        _ => true,
    }
}

fn en_valor_css(d: &Document, pos: usize) -> bool {
    let l = d.line_of(pos);
    let s = d.line_start(l);
    let linea = d.slice(s, pos);
    match (linea.rfind(':'), linea.rfind(';')) {
        (Some(c), Some(p)) => c > p,
        (Some(_), None) => true,
        _ => false,
    }
}

fn en_atributo(d: &Document, pos: usize) -> bool {
    let mut i = pos;
    let mut visto_espacio = false;
    while i > 0 {
        let c = d.char_at(i - 1).unwrap_or('\0');
        if c == '<' {
            return visto_espacio;
        }
        if c == '>' || c == '\n' {
            return false;
        }
        if c.is_whitespace() {
            visto_espacio = true;
        }
        i -= 1;
        if pos - i > 200 {
            return false;
        }
    }
    false
}

/// Acepta el ítem en todos los cursores que comparten el mismo prefijo. Devuelve las ediciones
/// (inicio, fin, texto) en coordenadas actuales.
pub fn ediciones_aceptar(d: &Document, sels: &Selections, est: &Estado, item: &Item) -> Vec<(usize, usize, String)> {
    let pref = &est.prefijo;
    let n = pref.chars().count();
    let mut eds = Vec::new();
    for s in &sels.v {
        if !s.is_empty() {
            continue;
        }
        if n == 0 {
            eds.push((s.head, s.head, item.texto.clone()));
            continue;
        }
        if s.head >= n && d.slice(s.head - n, s.head) == *pref {
            eds.push((s.head - n, s.head, item.texto.clone()));
        }
    }
    if eds.is_empty() {
        eds.push((est.inicio, est.inicio + n, item.texto.clone()));
    }
    eds
}

/// Tras teclear `>` o `/`, ¿hay que cerrar o completar una etiqueta?
/// Devuelve (texto a insertar en `pos`, desplazamiento del cursor relativo al inicio del insertado).
pub fn auto_cierre_etiqueta(d: &Document, pos: usize, tecleado: &str) -> Option<(String, usize)> {
    if !matches!(familia(&d.syntax), "html" | "php") && !d.syntax.to_ascii_lowercase().contains("xml") && !d.syntax.to_ascii_lowercase().contains("vue") {
        return None;
    }
    if tecleado == ">" {
        return auto_tras_mayor(d, pos);
    }
    if tecleado == "/" {
        return auto_tras_barra(d, pos);
    }
    None
}

fn auto_tras_mayor(d: &Document, pos: usize) -> Option<(String, usize)> {
    // pos está justo después del '>'
    if pos == 0 || d.char_at(pos - 1) != Some('>') {
        return None;
    }
    // no es '/>' ni '-->' ni '?>' ni '=>'
    let prev2 = if pos >= 2 { d.char_at(pos - 2) } else { None };
    if matches!(prev2, Some('/' | '-' | '?' | '=')) {
        return None;
    }
    let tag = nombre_etiqueta_abierta_justo_antes(d, pos - 1)?;
    if es_void(&tag) {
        return None;
    }
    let cierre = format!("</{tag}>");
    Some((cierre, 0))
}

fn auto_tras_barra(d: &Document, pos: usize) -> Option<(String, usize)> {
    // el usuario acaba de escribir '/' y antes hay '<'
    if pos == 0 {
        return None;
    }
    // pos está después de '/'
    if d.char_at(pos - 1) != Some('/') {
        return None;
    }
    if pos < 2 || d.char_at(pos - 2) != Some('<') {
        return None;
    }
    let tag = ultima_etiqueta_sin_cerrar(d, pos.saturating_sub(2))?;
    let t = format!("{tag}>");
    let n = t.chars().count();
    Some((t, n))
}

fn nombre_etiqueta_abierta_justo_antes(d: &Document, pos_mayor: usize) -> Option<String> {
    // busca '<' hacia atrás desde el '>'
    let mut i = pos_mayor;
    while i > 0 {
        i -= 1;
        if d.char_at(i) == Some('<') {
            break;
        }
        if d.char_at(i) == Some('\n') && pos_mayor - i > 400 {
            return None;
        }
    }
    if d.char_at(i) != Some('<') {
        return None;
    }
    let mut j = i + 1;
    if d.char_at(j) == Some('/') {
        return None; // es un cierre
    }
    if d.char_at(j) == Some('!') || d.char_at(j) == Some('?') {
        return None;
    }
    let ini = j;
    while j < pos_mayor {
        let c = d.char_at(j).unwrap_or('\0');
        if is_word_char(c) || c == '-' || c == ':' {
            j += 1;
        } else {
            break;
        }
    }
    if j == ini {
        return None;
    }
    Some(d.slice(ini, j).to_ascii_lowercase())
}

fn ultima_etiqueta_sin_cerrar(d: &Document, antes: usize) -> Option<String> {
    let texto = d.slice(0, antes);
    let mut pila: Vec<String> = Vec::new();
    let chars: Vec<char> = texto.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '<' {
            i += 1;
            continue;
        }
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
        let ini = i;
        while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '-' || chars[i] == ':') {
            i += 1;
        }
        if ini == i {
            continue;
        }
        let nombre: String = chars[ini..i].iter().collect::<String>().to_ascii_lowercase();
        let mut auto = false;
        while i < chars.len() && chars[i] != '>' {
            if chars[i] == '/' {
                auto = true;
            }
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
            if let Some(idx) = pila.iter().rposition(|n| n == &nombre) {
                pila.truncate(idx);
            }
        } else {
            pila.push(nombre);
        }
    }
    pila.pop()
}

fn es_void(tag: &str) -> bool {
    matches!(tag, "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta" | "param" | "source" | "track" | "wbr")
}

const PHP_KW: &[&str] = &[
    "abstract", "and", "array", "as", "break", "callable", "case", "catch", "class", "clone", "const",
    "continue", "declare", "default", "die", "do", "echo", "else", "elseif", "empty", "enddeclare",
    "endfor", "endforeach", "endif", "endswitch", "endwhile", "exit", "extends", "final", "finally",
    "fn", "for", "foreach", "function", "global", "goto", "if", "implements", "include", "include_once",
    "instanceof", "insteadof", "interface", "isset", "list", "match", "namespace", "new", "or", "print",
    "private", "protected", "public", "readonly", "require", "require_once", "return", "static", "switch",
    "throw", "trait", "try", "unset", "use", "var", "while", "xor", "yield", "true", "false", "null",
    "parent", "self", "mixed", "void", "never", "string", "int", "float", "bool", "iterable", "object",
];
const PHP_FN: &[&str] = &[
    "strlen", "strpos", "substr", "str_replace", "explode", "implode", "array_map", "array_filter",
    "array_merge", "array_keys", "array_values", "array_key_exists", "in_array", "count", "sort", "usort",
    "json_encode", "json_decode", "file_get_contents", "fopen", "fwrite", "fclose", "preg_match",
    "preg_replace", "date", "time", "strtotime", "md5", "hash", "password_hash", "htmlspecialchars",
    "htmlentities", "trim", "ltrim", "rtrim", "strtolower", "strtoupper", "ucfirst", "sprintf", "printf",
    "var_dump", "print_r", "header", "session_start", "defined", "define", "is_array", "is_string",
    "is_null", "intval", "floatval", "number_format", "round", "min", "max", "abs", "dirname", "basename",
    "pathinfo", "unlink", "rename", "mkdir", "scandir", "glob", "move_uploaded_file", "filter_var",
];
const CSS_PROP: &[&str] = &[
    "align-content", "align-items", "align-self", "animation", "appearance", "aspect-ratio", "background",
    "background-color", "background-image", "background-position", "background-repeat", "background-size",
    "border", "border-bottom", "border-color", "border-left", "border-radius", "border-right", "border-top",
    "border-width", "bottom", "box-shadow", "box-sizing", "clear", "color", "column-gap", "content",
    "cursor", "display", "filter", "flex", "flex-basis", "flex-direction", "flex-grow", "flex-shrink",
    "flex-wrap", "float", "font", "font-family", "font-size", "font-style", "font-weight", "gap", "grid",
    "grid-template-columns", "grid-template-rows", "height", "justify-content", "left", "letter-spacing",
    "line-height", "list-style", "margin", "margin-bottom", "margin-left", "margin-right", "margin-top",
    "max-height", "max-width", "min-height", "min-width", "object-fit", "opacity", "order", "outline",
    "overflow", "overflow-x", "overflow-y", "padding", "padding-bottom", "padding-left", "padding-right",
    "padding-top", "pointer-events", "position", "right", "row-gap", "text-align", "text-decoration",
    "text-overflow", "text-transform", "top", "transform", "transition", "user-select", "vertical-align",
    "visibility", "white-space", "width", "word-break", "z-index",
];
const CSS_VAL: &[&str] = &[
    "absolute", "auto", "baseline", "block", "bold", "border-box", "both", "bottom", "center", "clamp",
    "column", "contain", "content-box", "cover", "currentColor", "dashed", "deg", "dotted", "em", "end",
    "fixed", "flex", "flex-end", "flex-start", "grid", "hidden", "inherit", "initial", "inline",
    "inline-block", "inline-flex", "italic", "justify", "left", "max-content", "min-content", "none",
    "no-repeat", "nowrap", "pointer", "px", "relative", "rem", "repeat", "right", "row", "solid", "space-around",
    "space-between", "start", "static", "sticky", "stretch", "transparent", "underline", "unset", "uppercase",
    "visible", "vh", "vw", "wrap",
];
const HTML_TAGS: &[&str] = &[
    "a", "abbr", "address", "article", "aside", "audio", "b", "blockquote", "body", "br", "button",
    "canvas", "caption", "code", "col", "colgroup", "data", "datalist", "dd", "details", "dialog", "div",
    "dl", "dt", "em", "embed", "fieldset", "figcaption", "figure", "footer", "form", "h1", "h2", "h3",
    "h4", "h5", "h6", "head", "header", "hr", "html", "i", "iframe", "img", "input", "label", "legend",
    "li", "link", "main", "mark", "meta", "nav", "noscript", "object", "ol", "optgroup", "option",
    "output", "p", "picture", "pre", "progress", "q", "s", "samp", "script", "section", "select", "small",
    "source", "span", "strong", "style", "sub", "summary", "sup", "svg", "table", "tbody", "td",
    "template", "textarea", "tfoot", "th", "thead", "time", "title", "tr", "track", "u", "ul", "var",
    "video", "wbr",
];
const HTML_ATTR: &[&str] = &[
    "accept", "action", "alt", "aria-label", "aria-hidden", "async", "autocomplete", "autofocus",
    "charset", "checked", "class", "cols", "colspan", "content", "contenteditable", "controls", "data-",
    "defer", "disabled", "download", "draggable", "enctype", "for", "height", "hidden", "href", "id",
    "lang", "max", "maxlength", "method", "min", "multiple", "name", "open", "pattern", "placeholder",
    "preload", "readonly", "rel", "required", "role", "rows", "rowspan", "selected", "src", "srcset",
    "step", "style", "tabindex", "target", "title", "type", "value", "width",
];
const JS_KW: &[&str] = &[
    "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "default",
    "delete", "do", "else", "export", "extends", "false", "finally", "for", "function", "if", "import",
    "in", "instanceof", "let", "new", "null", "of", "return", "static", "super", "switch", "this",
    "throw", "true", "try", "typeof", "undefined", "var", "void", "while", "with", "yield",
];
const JS_FN: &[&str] = &[
    "Array", "Boolean", "Date", "Error", "JSON", "Map", "Math", "Number", "Object", "Promise", "RegExp",
    "Set", "String", "Symbol", "WeakMap", "console", "document", "fetch", "isNaN", "parseFloat", "parseInt",
    "setInterval", "setTimeout", "clearInterval", "clearTimeout", "window", "localStorage", "sessionStorage",
    "addEventListener", "querySelector", "querySelectorAll", "getElementById", "JSON.parse", "JSON.stringify",
    "Object.keys", "Object.values", "Object.assign", "Array.from", "Math.random", "Math.floor",
    "Promise.all", "Promise.resolve",
];
const RUST_KW: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe",
    "use", "where", "while",
];
const RUST_TY: &[&str] = &[
    "Vec", "String", "str", "Option", "Result", "Some", "None", "Ok", "Err", "Box", "Rc", "Arc",
    "HashMap", "HashSet", "BTreeMap", "BTreeSet", "VecDeque", "PathBuf", "Path", "Iterator", "From",
    "Into", "Default", "Debug", "Clone", "Copy", "PartialEq", "Eq", "Ord", "PartialOrd", "Drop",
    "println", "eprintln", "format", "vec", "panic", "todo", "unimplemented", "unreachable", "assert",
    "assert_eq", "assert_ne", "dbg", "todo!", "vec!", "println!", "format!", "panic!",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buffer::Document;

    #[test]
    fn sugiere_palabras_y_keywords() {
        let mut d = Document::new("fn calcular_total() {\n    cal\n}\n");
        d.syntax = "Rust".into();
        let pos = d.text().find("cal\n").unwrap() + 3;
        let t = d.text();
        let est = sugerencias(&d, pos, &[&t], &[], 40);
        assert!(est.prefijo == "cal");
        let textos: Vec<_> = est.items.iter().map(|i| i.texto.as_str()).collect();
        assert!(textos.contains(&"calcular_total"), "{textos:?}");
        // también keywords que empiezan por... no hay. 'fn' no. Ok.
        let mut d2 = Document::new("pub fn x() {\n    pri\n}\n");
        d2.syntax = "Rust".into();
        let p2 = d2.text().find("pri").unwrap() + 3;
        let t2 = d2.text();
        let est2 = sugerencias(&d2, p2, &[&t2], &[], 40);
        assert!(est2.items.iter().any(|i| i.texto == "println" || i.texto == "println!"), "{:?}", est2.items);
    }

    #[test]
    fn snippets_entran() {
        let mut d = Document::new("fn");
        d.syntax = "Rust".into();
        let sns = crate::snippets::integrados();
        let est = sugerencias(&d, 2, &["fn"], &sns, 40);
        assert!(est.items.iter().any(|i| i.snippet.is_some() && i.texto == "fn"), "{:?}", est.items.iter().map(|i| &i.etiqueta).collect::<Vec<_>>());
    }

    #[test]
    fn cierra_etiqueta_al_mayor_y_al_slash() {
        let mut d = Document::new("<div class=\"x\">");
        d.syntax = "HTML".into();
        let r = auto_cierre_etiqueta(&d, d.len(), ">").unwrap();
        assert_eq!(r, ("</div>".into(), 0));
        let mut d2 = Document::new("<section><p>hola</");
        d2.syntax = "HTML".into();
        let r2 = auto_cierre_etiqueta(&d2, d2.len(), "/").unwrap();
        assert_eq!(r2.0, "p>");
        // void
        let mut d3 = Document::new("<img src=\"a.png\">");
        d3.syntax = "HTML".into();
        assert!(auto_cierre_etiqueta(&d3, d3.len(), ">").is_none());
        // no en Rust
        let mut d4 = Document::new("if x >");
        d4.syntax = "Rust".into();
        assert!(auto_cierre_etiqueta(&d4, d4.len(), ">").is_none());
        // =>
        let mut d5 = Document::new("fn f() =>");
        d5.syntax = "HTML".into();
        assert!(auto_cierre_etiqueta(&d5, d5.len(), ">").is_none());
    }

    #[test]
    fn multicursor_comparte_prefijo() {
        let d = Document::new("foo_bar\nfoo_");
        let sels = Selections { v: vec![Sel::cursor(3), Sel::cursor(d.len())], primary: 1 };
        let est = Estado { inicio: 8, prefijo: "foo_".into(), items: vec![], sel: 0 };
        let item = Item { texto: "foo_bar".into(), etiqueta: "foo_bar".into(), detalle: "palabra".into(), snippet: None };
        let eds = ediciones_aceptar(&d, &sels, &est, &item);
        // el segundo cursor tiene foo_; el primero está en medio de foo_bar (pos 3) y no comparte el prefijo "foo_"
        assert_eq!(eds, vec![(8, 12, "foo_bar".into())]);
    }
}

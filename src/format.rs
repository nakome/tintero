//! Formateadores: CSS/SCSS/LESS (malva), HTML (markup_fmt), PHP (mago), Rust (rustfmt si está en el PATH),
//! JSON (serde_json). Todos devuelven Err con un mensaje en castellano si el código tiene errores.
use std::borrow::Cow;

#[derive(Clone, Copy, Debug)]
pub struct Opciones {
    pub ancho_tab: usize,
    pub usar_tabs: bool,
    pub ancho_linea: usize,
}

impl Default for Opciones {
    fn default() -> Self {
        Opciones { ancho_tab: 4, usar_tabs: false, ancho_linea: 100 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lenguaje {
    Css,
    Scss,
    Less,
    Html,
    Php,
    Rust,
    Json,
    Xml,
}

/// Elige formateador a partir del nombre de sintaxis (de syntect) o la extensión.
pub fn lenguaje_para(syntax: &str, ext: Option<&str>) -> Option<Lenguaje> {
    let e = ext.unwrap_or("").to_lowercase();
    match e.as_str() {
        "css" => return Some(Lenguaje::Css),
        "scss" => return Some(Lenguaje::Scss),
        "less" => return Some(Lenguaje::Less),
        "html" | "htm" => return Some(Lenguaje::Html),
        "php" | "phtml" => return Some(Lenguaje::Php),
        "rs" => return Some(Lenguaje::Rust),
        "json" => return Some(Lenguaje::Json),
        "xml" | "svg" => return Some(Lenguaje::Xml),
        _ => {}
    }
    let s = syntax.to_lowercase();
    if s == "css" {
        Some(Lenguaje::Css)
    } else if s == "scss" || s == "sass" {
        Some(Lenguaje::Scss)
    } else if s == "less" {
        Some(Lenguaje::Less)
    } else if s.starts_with("html") {
        Some(Lenguaje::Html)
    } else if s.starts_with("php") {
        Some(Lenguaje::Php)
    } else if s == "rust" {
        Some(Lenguaje::Rust)
    } else if s == "json" {
        Some(Lenguaje::Json)
    } else if s == "xml" {
        Some(Lenguaje::Xml)
    } else {
        None
    }
}

pub fn formatear(code: &str, lang: Lenguaje, o: &Opciones) -> Result<String, String> {
    match lang {
        Lenguaje::Css => css(code, malva::Syntax::Css, o),
        Lenguaje::Scss => css(code, malva::Syntax::Scss, o),
        Lenguaje::Less => css(code, malva::Syntax::Less, o),
        Lenguaje::Html => markup(code, markup_fmt::Language::Html, o),
        Lenguaje::Xml => markup(code, markup_fmt::Language::Xml, o),
        Lenguaje::Php => php(code, o),
        Lenguaje::Rust => rust(code, o),
        Lenguaje::Json => json(code, o),
    }
}

pub fn css(code: &str, syntax: malva::Syntax, o: &Opciones) -> Result<String, String> {
    let mut opts = malva::config::FormatOptions::default();
    opts.layout.indent_width = o.ancho_tab;
    opts.layout.use_tabs = o.usar_tabs;
    opts.layout.print_width = o.ancho_linea;
    malva::format_text(code, syntax, &opts).map_err(|e| format!("CSS no válido: {e}"))
}

pub fn markup(code: &str, lang: markup_fmt::Language, o: &Opciones) -> Result<String, String> {
    let mut opts = markup_fmt::config::FormatOptions::default();
    opts.layout.indent_width = o.ancho_tab;
    opts.layout.use_tabs = o.usar_tabs;
    opts.layout.print_width = o.ancho_linea;
    opts.language.style_indent = true;
    opts.language.script_indent = true;
    let o2 = *o;
    markup_fmt::format_text(code, lang, &opts, |src: &str, hints: markup_fmt::Hints| -> Result<Cow<'_, str>, anyhow::Error> {
        // <style> se formatea con malva; <script> y lo demás se deja tal cual.
        match hints.ext {
            "css" | "scss" | "less" => {
                let syn = match hints.ext {
                    "scss" => malva::Syntax::Scss,
                    "less" => malva::Syntax::Less,
                    _ => malva::Syntax::Css,
                };
                let mut op = o2;
                op.ancho_linea = hints.print_width;
                match css(src, syn, &op) {
                    Ok(s) => Ok(Cow::Owned(s)),
                    Err(_) => Ok(Cow::Borrowed(src)),
                }
            }
            "json" => match json(src, &o2) {
                Ok(s) => Ok(Cow::Owned(s)),
                Err(_) => Ok(Cow::Borrowed(src)),
            },
            _ => Ok(Cow::Borrowed(src)),
        }
    })
    .map_err(|e| format!("HTML no válido: {e}"))
}

pub fn php(code: &str, o: &Opciones) -> Result<String, String> {
    use mago_formatter::settings::FormatSettings;
    let arena = mago_allocator::LocalArena::new();
    let settings = FormatSettings { print_width: o.ancho_linea.max(40), tab_width: o.ancho_tab, use_tabs: o.usar_tabs, ..Default::default() };
    let f = mago_formatter::Formatter::new(&arena, mago_php_version::PHPVersion::PHP84, settings);
    let r = f.format_code(Cow::Borrowed(b"codigo.php"), Cow::Owned(code.as_bytes().to_vec()));
    match r {
        Ok(bytes) => Ok(String::from_utf8_lossy(bytes).into_owned()),
        Err(e) => Err(format!("PHP con errores de sintaxis: {e}")),
    }
}

pub fn json(code: &str, o: &Opciones) -> Result<String, String> {
    let v: serde_json::Value = serde_json::from_str(code).map_err(|e| format!("JSON no válido: {e}"))?;
    let ind = if o.usar_tabs { "\t".to_string() } else { " ".repeat(o.ancho_tab) };
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(ind.as_bytes());
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    serde::Serialize::serialize(&v, &mut ser).map_err(|e| e.to_string())?;
    let mut s = String::from_utf8(buf).map_err(|e| e.to_string())?;
    s.push('\n');
    Ok(s)
}

/// rustfmt: se busca en el PATH (viene con rustup). Si no está, se avisa: no hay formateador Rust integrado fiable.
pub fn rust(code: &str, o: &Opciones) -> Result<String, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut cmd = Command::new("rustfmt");
    cmd.args(["--emit", "stdout", "--edition", "2021", "--config"]);
    cmd.arg(format!("hard_tabs={},tab_spaces={},max_width={}", o.usar_tabs, o.ancho_tab, o.ancho_linea.max(40)));
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    crate::util::sin_ventana(&mut cmd);
    let mut child = cmd.spawn().map_err(|_| "No se encontró rustfmt en el PATH. Instala Rust (rustup) para formatear código Rust.".to_string())?;
    {
        let mut stdin = child.stdin.take().ok_or("rustfmt sin entrada")?;
        let c = code.to_string();
        std::thread::spawn(move || {
            let _ = stdin.write_all(c.as_bytes());
        });
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(format!("rustfmt no pudo formatear: {}", err.lines().take(4).collect::<Vec<_>>().join(" ")))
    }
}

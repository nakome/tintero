//! Resaltado de sintaxis con syntect (gramáticas de Sublime Text incluidas en two-face), con caché por línea.
use crate::theme::{parse_color, Tema};
use std::str::FromStr;
use syntect::highlighting::{Color, FontStyle, HighlightState, Highlighter, RangedHighlightIterator, ScopeSelectors, StyleModifier, Theme, ThemeItem, ThemeSettings};
use syntect::parsing::{ParseState, ScopeStack, SyntaxSet};

pub struct Sintaxis {
    pub ss: SyntaxSet,
}

/// Tramo coloreado de una línea: (inicio en caracteres, fin, color RGBA, negrita, cursiva).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tramo {
    pub ini: usize,
    pub fin: usize,
    pub color: [u8; 4],
    pub negrita: bool,
    pub cursiva: bool,
}

impl Default for Sintaxis {
    fn default() -> Self {
        Self::new()
    }
}

impl Sintaxis {
    pub fn new() -> Self {
        Sintaxis { ss: two_face::syntax::extra_newlines() }
    }

    /// Detecta la sintaxis por asociación del usuario, extensión, nombre de archivo o primera línea.
    pub fn detectar(&self, nombre: Option<&str>, primera_linea: &str, asociaciones: &std::collections::BTreeMap<String, String>) -> String {
        if let Some(n) = nombre {
            let lower = n.to_lowercase();
            let ext = std::path::Path::new(&lower).extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_default();
            if let Some(s) = asociaciones.get(&ext) {
                if self.ss.find_syntax_by_name(s).is_some() {
                    return s.clone();
                }
            }
            if let Some(s) = self.ss.find_syntax_by_extension(&ext) {
                return s.name.clone();
            }
            let file = std::path::Path::new(n).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
            if let Some(s) = self.ss.find_syntax_by_extension(&file) {
                return s.name.clone();
            }
        }
        if let Some(s) = self.ss.find_syntax_by_first_line(primera_linea) {
            return s.name.clone();
        }
        "Plain Text".into()
    }

    pub fn nombres(&self) -> Vec<String> {
        let mut v: Vec<String> = self.ss.syntaxes().iter().filter(|s| !s.hidden).map(|s| s.name.clone()).collect();
        v.sort_by_key(|a| a.to_lowercase());
        v.dedup();
        v
    }

    /// Primera extensión conocida de una sintaxis (para los formateadores).
    pub fn extension(&self, nombre: &str) -> Option<String> {
        self.ss.find_syntax_by_name(nombre).and_then(|s| s.file_extensions.first().cloned())
    }
}

fn col(s: &str) -> Color {
    let c = parse_color(s).unwrap_or([200, 200, 200, 255]);
    Color { r: c[0], g: c[1], b: c[2], a: c[3] }
}

/// Construye un tema de syntect a partir de un tema de Tintero.
pub fn tema_syntect(t: &Tema) -> Theme {
    let mut scopes = Vec::new();
    for (scope, color, estilo) in t.reglas() {
        let Ok(sel) = ScopeSelectors::from_str(&scope) else { continue };
        let mut fs = FontStyle::empty();
        if let Some(e) = &estilo {
            if e.contains("bold") || e.contains("negrita") {
                fs |= FontStyle::BOLD;
            }
            if e.contains("italic") || e.contains("cursiva") {
                fs |= FontStyle::ITALIC;
            }
            if e.contains("underline") || e.contains("subrayado") {
                fs |= FontStyle::UNDERLINE;
            }
        }
        scopes.push(ThemeItem { scope: sel, style: StyleModifier { foreground: Some(col(&color)), background: None, font_style: Some(fs) } });
    }
    Theme {
        name: Some(t.nombre.clone()),
        author: None,
        settings: ThemeSettings { foreground: Some(col(&t.ui.texto)), background: Some(col(&t.ui.fondo_editor)), ..Default::default() },
        scopes,
    }
}

/// Caché de resaltado de un documento.
pub struct CacheResaltado {
    pub sintaxis: String,
    pub revision: u64,
    pub tema_gen: u64,
    /// Estado al inicio de cada línea calculada.
    estados: Vec<(ParseState, HighlightState)>,
    pub lineas: Vec<Vec<Tramo>>,
}

impl CacheResaltado {
    pub fn new() -> Self {
        CacheResaltado { sintaxis: String::new(), revision: u64::MAX, tema_gen: u64::MAX, estados: Vec::new(), lineas: Vec::new() }
    }

    pub fn invalidar_desde(&mut self, linea: usize) {
        self.estados.truncate(linea);
        self.lineas.truncate(linea);
    }

    pub fn calculadas(&self) -> usize {
        self.lineas.len()
    }

    /// Calcula hasta la línea `hasta` (exclusiva), con un máximo de `presupuesto` líneas nuevas.
    /// Devuelve true si quedó trabajo pendiente.
    pub fn calcular(&mut self, sx: &Sintaxis, theme: &Theme, rope: &ropey::Rope, hasta: usize, presupuesto: usize) -> bool {
        let total = rope.len_lines();
        let hasta = hasta.min(total);
        if self.lineas.len() >= hasta {
            return false;
        }
        let syntax = sx.ss.find_syntax_by_name(&self.sintaxis).unwrap_or_else(|| sx.ss.find_syntax_plain_text());
        let hl = Highlighter::new(theme);
        let mut n = 0;
        let mut buf = String::new();
        while self.lineas.len() < hasta && n < presupuesto {
            let i = self.lineas.len();
            let (mut ps, mut hs) = if i == 0 {
                (ParseState::new(syntax), HighlightState::new(&hl, ScopeStack::new()))
            } else {
                self.estados[i - 1].clone()
            };
            buf.clear();
            let line = rope.line(i);
            // líneas muy largas: no se resaltan (rendimiento)
            if line.len_bytes() > 20_000 {
                self.lineas.push(vec![]);
                self.estados.push((ps, hs));
                n += 1;
                continue;
            }
            for ch in line.chunks() {
                buf.push_str(ch);
            }
            if !buf.ends_with('\n') {
                buf.push('\n');
            }
            let ops = ps.parse_line(&buf, &sx.ss).unwrap_or_default();
            let mut tramos = Vec::new();
            let mut cpos = 0usize;
            for (style, text, _) in RangedHighlightIterator::new(&mut hs, &ops, &buf, &hl) {
                let nc = text.chars().count();
                let t = text.trim_end_matches('\n');
                let ncs = t.chars().count();
                if ncs > 0 {
                    let fg = style.foreground;
                    tramos.push(Tramo { ini: cpos, fin: cpos + ncs, color: [fg.r, fg.g, fg.b, fg.a], negrita: style.font_style.contains(FontStyle::BOLD), cursiva: style.font_style.contains(FontStyle::ITALIC) });
                }
                cpos += nc;
            }
            self.lineas.push(tramos);
            self.estados.push((ps, hs));
            n += 1;
        }
        self.lineas.len() < hasta
    }
}

impl Default for CacheResaltado {
    fn default() -> Self {
        Self::new()
    }
}

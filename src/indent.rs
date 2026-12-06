//! Detección y conversión de indentación.

/// Detecta (usar_espacios, ancho) a partir del texto. None si no hay indentación clara.
pub fn detect(text: &str) -> Option<(bool, usize)> {
    let mut tabs = 0usize;
    let mut spaces = 0usize;
    let mut widths = [0usize; 9];
    let mut prev = 0usize;
    for line in text.lines().take(5000) {
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with('\t') {
            tabs += 1;
            continue;
        }
        let n = line.chars().take_while(|c| *c == ' ').count();
        // ignora alineaciones de comentarios de bloque " * "
        if line[n..].starts_with('*') {
            continue;
        }
        if n > 0 {
            spaces += 1;
        }
        let diff = n.abs_diff(prev);
        if (2..=8).contains(&diff) {
            widths[diff] += 1;
        }
        prev = n;
    }
    if tabs == 0 && spaces == 0 {
        return None;
    }
    if tabs > spaces {
        return Some((false, 0));
    }
    let best = (2..=8).max_by_key(|&w| (widths[w], if w == 4 { 1 } else { 0 })).unwrap_or(4);
    if widths[best] == 0 {
        return Some((true, 0));
    }
    Some((true, best))
}

/// Convierte la indentación inicial de cada línea a espacios.
pub fn to_spaces(text: &str, tab: usize) -> String {
    let tab = tab.max(1);
    map_leading(text, |lead| {
        let mut col = 0;
        for c in lead.chars() {
            col = if c == '\t' { (col / tab + 1) * tab } else { col + 1 };
        }
        " ".repeat(col)
    })
}

/// Convierte la indentación inicial de cada línea a tabulaciones (los espacios sobrantes se mantienen).
pub fn to_tabs(text: &str, tab: usize) -> String {
    let tab = tab.max(1);
    map_leading(text, |lead| {
        let mut col = 0;
        for c in lead.chars() {
            col = if c == '\t' { (col / tab + 1) * tab } else { col + 1 };
        }
        format!("{}{}", "\t".repeat(col / tab), " ".repeat(col % tab))
    })
}

fn map_leading(text: &str, f: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let n = line.len() - line.trim_start_matches([' ', '\t']).len();
        if line[n..].is_empty() {
            out.push_str(line);
        } else {
            out.push_str(&f(&line[..n]));
            out.push_str(&line[n..]);
        }
    }
    out
}

//! Operaciones de edición y movimiento sobre todas las selecciones (multicursor).
use crate::buffer::{is_word_char, Document, Edit, EditKind, Sel, Selections};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CharClass {
    Space,
    Word,
    Punct,
    Newline,
}

fn class(c: char) -> CharClass {
    if c == '\n' {
        CharClass::Newline
    } else if c.is_whitespace() {
        CharClass::Space
    } else if is_word_char(c) {
        CharClass::Word
    } else {
        CharClass::Punct
    }
}

/// Posición del siguiente límite de palabra hacia la derecha.
pub fn word_right(d: &Document, mut p: usize) -> usize {
    let len = d.len();
    if p >= len {
        return len;
    }
    if d.char_at(p) == Some('\n') {
        return p + 1;
    }
    while p < len && class(d.rope.char(p)) == CharClass::Space {
        p += 1;
    }
    if p < len {
        let c = class(d.rope.char(p));
        if c == CharClass::Newline {
            return p;
        }
        while p < len && class(d.rope.char(p)) == c {
            p += 1;
        }
    }
    p
}

pub fn word_left(d: &Document, mut p: usize) -> usize {
    if p == 0 {
        return 0;
    }
    if d.char_at(p - 1) == Some('\n') {
        return p - 1;
    }
    while p > 0 && class(d.rope.char(p - 1)) == CharClass::Space {
        p -= 1;
    }
    if p > 0 {
        let c = class(d.rope.char(p - 1));
        if c == CharClass::Newline {
            return p;
        }
        while p > 0 && class(d.rope.char(p - 1)) == c {
            p -= 1;
        }
    }
    p
}

/// Rango de la palabra en `p` (o vacío si no hay palabra).
pub fn word_at(d: &Document, p: usize) -> (usize, usize) {
    let len = d.len();
    let mut a = p;
    let mut b = p;
    let w = |i: usize| i < len && is_word_char(d.rope.char(i));
    if !w(p) && !(p > 0 && w(p - 1)) {
        return (p, p);
    }
    while a > 0 && w(a - 1) {
        a -= 1;
    }
    while w(b) {
        b += 1;
    }
    (a, b)
}

fn map_sels(sels: &mut Selections, extend: bool, mut f: impl FnMut(Sel) -> (usize, Option<usize>)) {
    for s in sels.v.iter_mut() {
        let (p, goal) = f(*s);
        if extend {
            s.head = p;
        } else {
            s.anchor = p;
            s.head = p;
        }
        s.goal = goal;
    }
    sels.normalize();
}

pub fn move_left(d: &Document, sels: &mut Selections, extend: bool, word: bool) {
    map_sels(sels, extend, |s| {
        if !extend && !word && !s.is_empty() {
            (s.start(), None)
        } else if word {
            (word_left(d, s.head), None)
        } else {
            (s.head.saturating_sub(1), None)
        }
    });
}

pub fn move_right(d: &Document, sels: &mut Selections, extend: bool, word: bool) {
    let len = d.len();
    map_sels(sels, extend, |s| {
        if !extend && !word && !s.is_empty() {
            (s.end(), None)
        } else if word {
            (word_right(d, s.head), None)
        } else {
            ((s.head + 1).min(len), None)
        }
    });
}

pub fn move_vert(d: &Document, sels: &mut Selections, extend: bool, delta: isize) {
    let last = d.line_count() as isize - 1;
    map_sels(sels, extend, |s| {
        let (line, vcol) = d.pos_to_line_vcol(s.head);
        let goal = s.goal.unwrap_or(vcol);
        let nl = line as isize + delta;
        if nl < 0 {
            (0, Some(goal))
        } else if nl > last {
            (d.len(), Some(goal))
        } else {
            (d.line_vcol_to_pos(nl as usize, goal), Some(goal))
        }
    });
}

/// Inicio de línea "inteligente": primero el primer carácter no blanco, luego la columna 0.
pub fn move_home(d: &Document, sels: &mut Selections, extend: bool) {
    map_sels(sels, extend, |s| {
        let line = d.line_of(s.head);
        let st = d.line_start(line);
        let txt = d.line_string(line);
        let ind = txt.chars().take_while(|c| *c == ' ' || *c == '\t').count();
        if s.head == st + ind {
            (st, None)
        } else {
            (st + ind, None)
        }
    });
}

pub fn move_end(d: &Document, sels: &mut Selections, extend: bool) {
    map_sels(sels, extend, |s| {
        let line = d.line_of(s.head);
        (d.line_start(line) + d.line_len(line), None)
    });
}

pub fn move_doc(d: &Document, sels: &mut Selections, extend: bool, end: bool) {
    let target = if end { d.len() } else { 0 };
    if extend {
        let p = sels.primary();
        sels.set_single(Sel::new(p.anchor, target));
    } else {
        sels.set_single(Sel::cursor(target));
    }
}

pub fn select_all(d: &Document, sels: &mut Selections) {
    sels.set_single(Sel::new(0, d.len()));
}

/// Ctrl+L: amplía cada selección a líneas completas (y una más si ya lo era).
pub fn select_line(d: &Document, sels: &mut Selections) {
    for s in sels.v.iter_mut() {
        let l0 = d.line_of(s.start());
        let mut l1 = d.line_of(s.end());
        let st = d.line_start(l0);
        if s.end() == d.line_start(l1) && s.end() > s.start() && st == s.start() {
            // ya eran líneas completas: añade la siguiente
            l1 = (l1 + 1).min(d.line_count());
        }
        let en = if l1 + 1 < d.line_count() { d.line_start(l1 + 1) } else { d.len() };
        *s = Sel::new(st, en);
    }
    sels.normalize();
}

/// Ctrl+Mayús+L: divide cada selección en una por línea.
pub fn split_into_lines(d: &Document, sels: &mut Selections) {
    let mut out = Vec::new();
    for s in &sels.v {
        let l0 = d.line_of(s.start());
        let l1 = d.line_of(s.end());
        if l0 == l1 {
            out.push(*s);
            continue;
        }
        for l in l0..=l1 {
            let ls = d.line_start(l);
            let le = ls + d.line_len(l);
            let a = s.start().max(ls);
            let b = s.end().min(le);
            if l == l1 && b == ls && a == b {
                continue;
            }
            out.push(Sel::new(a, b));
        }
    }
    sels.v = out;
    sels.primary = sels.v.len().saturating_sub(1);
    sels.normalize();
}

/// Añade un cursor en la línea de arriba/abajo de la principal (Ctrl+Alt+↑/↓).
pub fn add_cursor_vert(d: &Document, sels: &mut Selections, delta: isize) {
    let base = if delta < 0 { *sels.v.first().unwrap() } else { *sels.v.last().unwrap() };
    let (line, vcol) = d.pos_to_line_vcol(base.head);
    let goal = base.goal.unwrap_or(vcol);
    let nl = line as isize + delta;
    if nl < 0 || nl >= d.line_count() as isize {
        return;
    }
    let p = d.line_vcol_to_pos(nl as usize, goal);
    let mut s = Sel::cursor(p);
    s.goal = Some(goal);
    sels.push(s);
}

/// Selección en columna (Alt+arrastrar): una selección por línea entre dos puntos (línea, columna visual).
pub fn column_select(d: &Document, from: (usize, usize), to: (usize, usize)) -> Selections {
    let (l0, l1) = (from.0.min(to.0), from.0.max(to.0));
    let mut v = Vec::new();
    for l in l0..=l1.min(d.line_count() - 1) {
        let a = d.line_vcol_to_pos(l, from.1);
        let b = d.line_vcol_to_pos(l, to.1);
        let (_, avc) = d.pos_to_line_vcol(a);
        // salta líneas demasiado cortas salvo que la selección sea de ancho cero
        if from.1 != to.1 && avc < from.1.min(to.1) {
            continue;
        }
        v.push(Sel::new(a, b));
    }
    if v.is_empty() {
        v.push(Sel::cursor(d.line_vcol_to_pos(to.0, to.1)));
    }
    let n = v.len();
    let mut s = Selections { v, primary: if to.0 >= from.0 { n - 1 } else { 0 } };
    s.normalize();
    s
}

/// Ctrl+D: si la selección está vacía elige la palabra; si no, añade la siguiente aparición.
pub fn add_next_occurrence(d: &Document, sels: &mut Selections) -> bool {
    let p = sels.primary();
    if p.is_empty() {
        for s in sels.v.iter_mut() {
            if s.is_empty() {
                let (a, b) = word_at(d, s.head);
                *s = Sel::new(a, b);
            }
        }
        sels.normalize();
        return true;
    }
    let needle = d.slice(p.start(), p.end());
    if needle.is_empty() {
        return false;
    }
    // como Sublime: la siguiente aparición tras la selección añadida en último lugar,
    // dando la vuelta al final y saltando las que ya están seleccionadas
    let text = d.text();
    let n = needle.chars().count();
    let desde = d.rope.char_to_byte(p.end());
    let mut candidatos: Vec<usize> = text[desde..].match_indices(&needle).map(|(b, _)| b + desde).collect();
    candidatos.extend(text[..desde].match_indices(&needle).map(|(b, _)| b));
    for b in candidatos {
        let a = d.rope.byte_to_char(b);
        let e = a + n;
        if sels.v.iter().any(|s| s.start() < e && a < s.end()) {
            continue;
        }
        sels.push(Sel::new(a, e));
        return true;
    }
    false
}

/// Alt+F3: selecciona todas las apariciones de la selección principal (o de la palabra).
pub fn select_all_occurrences(d: &Document, sels: &mut Selections) {
    let mut p = sels.primary();
    if p.is_empty() {
        let (a, b) = word_at(d, p.head);
        p = Sel::new(a, b);
    }
    let needle = d.slice(p.start(), p.end());
    if needle.is_empty() {
        return;
    }
    let text = d.text();
    let n = needle.chars().count();
    let v: Vec<Sel> = text.match_indices(&needle).map(|(b, _)| {
        let a = d.rope.byte_to_char(b);
        Sel::new(a, a + n)
    }).collect();
    if !v.is_empty() {
        let prim = v.iter().position(|s| s.start() == p.start()).unwrap_or(0);
        sels.v = v;
        sels.primary = prim;
        sels.normalize();
    }
}

fn pair_close(c: char) -> Option<char> {
    match c {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        '\'' => Some('\''),
        '`' => Some('`'),
        _ => None,
    }
}

/// Escribe texto en todos los cursores, con cierre automático de paréntesis y comillas.
pub fn type_text(d: &mut Document, sels: &mut Selections, text: &str, auto_pairs: bool) {
    let mut edits = Vec::new();
    let single: Option<char> = {
        let mut it = text.chars();
        match (it.next(), it.next()) {
            (Some(c), None) => Some(c),
            _ => None,
        }
    };
    // saltar sobre el cierre si ya está escrito
    if auto_pairs {
        if let Some(c) = single {
            if matches!(c, ')' | ']' | '}' | '"' | '\'' | '`') && sels.v.iter().all(|s| s.is_empty() && d.char_at(s.head) == Some(c)) {
                for s in sels.v.iter_mut() {
                    s.anchor += 1;
                    s.head += 1;
                }
                d.break_undo();
                return;
            }
        }
    }
    for s in &sels.v {
        let mut e = Edit::replace(s.start(), s.end(), text);
        if auto_pairs {
            if let Some(c) = single {
                if let Some(close) = pair_close(c) {
                    let next = d.char_at(s.end());
                    let prev = if s.start() > 0 { d.char_at(s.start() - 1) } else { None };
                    let is_quote = c == close;
                    if !s.is_empty() {
                        // envolver la selección
                        let inner = d.slice(s.start(), s.end());
                        let n = inner.chars().count();
                        e = Edit { start: s.start(), end: s.end(), text: format!("{c}{inner}{close}"), sel_anchor: 1, sel_head: 1 + n };
                    } else if next.is_none_or(|n| n.is_whitespace() || ")]};,".contains(n)) && (!is_quote || prev.is_none_or(|p| !is_word_char(p) && p != c)) {
                        e = Edit { start: s.start(), end: s.end(), text: format!("{c}{close}"), sel_anchor: 1, sel_head: 1 };
                    }
                }
            }
        }
        edits.push(e);
    }
    d.apply(sels, edits, EditKind::Typing);
}

pub fn indent_unit(d: &Document) -> String {
    if d.use_spaces {
        " ".repeat(d.tab_size.max(1))
    } else {
        "\t".into()
    }
}

/// Intro con autoindentación (y apertura de bloque entre llaves).
pub fn newline(d: &mut Document, sels: &mut Selections) {
    let unit = indent_unit(d);
    let mut edits = Vec::new();
    for s in &sels.v {
        let line = d.line_of(s.start());
        let txt = d.line_string(line);
        let ind: String = txt.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
        let prev = if s.start() > 0 { d.char_at(s.start() - 1) } else { None };
        let next = d.char_at(s.end());
        let opens = matches!(prev, Some('{') | Some('[') | Some('('));
        let closes = matches!((prev, next), (Some('{'), Some('}')) | (Some('['), Some(']')) | (Some('('), Some(')')));
        // si el cursor está en sangría pura, no la duplica
        let col = s.start() - d.line_start(line);
        let ind = if col < ind.chars().count() { ind.chars().take(col).collect() } else { ind };
        if closes {
            let a = format!("\n{ind}{unit}");
            let n = a.chars().count();
            edits.push(Edit { start: s.start(), end: s.end(), text: format!("{a}\n{ind}"), sel_anchor: n, sel_head: n });
        } else if opens {
            edits.push(Edit::replace(s.start(), s.end(), format!("\n{ind}{unit}")));
        } else {
            edits.push(Edit::replace(s.start(), s.end(), format!("\n{ind}")));
        }
    }
    d.apply(sels, edits, EditKind::Other);
}

pub fn backspace(d: &mut Document, sels: &mut Selections, word: bool) {
    let mut edits = Vec::new();
    for s in &sels.v {
        if !s.is_empty() {
            edits.push(Edit::replace(s.start(), s.end(), ""));
            continue;
        }
        let p = s.head;
        if p == 0 {
            continue;
        }
        if word {
            edits.push(Edit::replace(word_left(d, p), p, ""));
            continue;
        }
        let line = d.line_of(p);
        let st = d.line_start(line);
        let before = d.slice(st, p);
        // en sangría con espacios: borra hasta la tabulación anterior
        if d.use_spaces && !before.is_empty() && before.chars().all(|c| c == ' ') {
            let n = before.chars().count();
            let ts = d.tab_size.max(1);
            let back = if n % ts == 0 { ts } else { n % ts };
            edits.push(Edit::replace(p - back.min(n), p, ""));
            continue;
        }
        let prev = d.char_at(p - 1);
        let next = d.char_at(p);
        if let (Some(a), Some(b)) = (prev, next) {
            if pair_close(a) == Some(b) {
                edits.push(Edit::replace(p - 1, p + 1, ""));
                continue;
            }
        }
        edits.push(Edit::replace(p - 1, p, ""));
    }
    d.apply(sels, edits, EditKind::Delete);
}

pub fn delete_forward(d: &mut Document, sels: &mut Selections, word: bool) {
    let len = d.len();
    let mut edits = Vec::new();
    for s in &sels.v {
        if !s.is_empty() {
            edits.push(Edit::replace(s.start(), s.end(), ""));
        } else if s.head < len {
            let e = if word { word_right(d, s.head) } else { s.head + 1 };
            edits.push(Edit::replace(s.head, e, ""));
        }
    }
    d.apply(sels, edits, EditKind::Delete);
}

fn sel_lines(d: &Document, sels: &Selections) -> Vec<usize> {
    let mut lines = Vec::new();
    for s in &sels.v {
        let l0 = d.line_of(s.start());
        let mut l1 = d.line_of(s.end());
        if l1 > l0 && s.end() == d.line_start(l1) {
            l1 -= 1;
        }
        for l in l0..=l1 {
            if lines.last() != Some(&l) {
                lines.push(l);
            }
        }
    }
    lines.sort();
    lines.dedup();
    lines
}

/// Tab: si hay varias líneas seleccionadas indenta, si no inserta sangría hasta la siguiente tabulación.
pub fn tab(d: &mut Document, sels: &mut Selections) {
    let multi_line = sels.v.iter().any(|s| d.line_of(s.start()) != d.line_of(s.end()));
    if multi_line {
        return indent(d, sels);
    }
    let mut edits = Vec::new();
    for s in &sels.v {
        let txt = if d.use_spaces {
            let (_, vcol) = d.pos_to_line_vcol(s.start());
            let ts = d.tab_size.max(1);
            " ".repeat(ts - vcol % ts)
        } else {
            "\t".to_string()
        };
        edits.push(Edit::replace(s.start(), s.end(), txt));
    }
    d.apply(sels, edits, EditKind::Typing);
}

pub fn indent(d: &mut Document, sels: &mut Selections) {
    let unit = indent_unit(d);
    let lines = sel_lines(d, sels);
    let n = lines.len();
    let edits: Vec<Edit> = lines.iter().filter(|&&l| d.line_len(l) > 0 || n == 1).map(|&l| {
        let p = d.line_start(l);
        Edit { start: p, end: p, text: unit.clone(), sel_anchor: 0, sel_head: 0 }
    }).collect();
    apply_keep(d, sels, edits);
}

pub fn outdent(d: &mut Document, sels: &mut Selections) {
    let ts = d.tab_size.max(1);
    let lines = sel_lines(d, sels);
    let old = sels.clone();
    let mut removed: Vec<(usize, usize)> = Vec::new(); // (inicio línea, n quitados)
    let mut edits = Vec::new();
    for l in lines {
        let st = d.line_start(l);
        let txt = d.line_string(l);
        let n = if txt.starts_with('\t') {
            1
        } else {
            txt.chars().take(ts).take_while(|c| *c == ' ').count()
        };
        if n > 0 {
            removed.push((st, n));
            edits.push(Edit { start: st, end: st + n, text: String::new(), sel_anchor: 0, sel_head: 0 });
        }
    }
    if edits.is_empty() {
        return;
    }
    let mut tmp = Selections { v: edits.iter().map(|e| Sel::cursor(e.start)).collect(), primary: 0 };
    d.apply(&mut tmp, edits, EditKind::Other);
    let map = |p: usize| {
        let mut q = p as isize;
        for &(st, n) in &removed {
            if p >= st + n {
                q -= n as isize;
            } else if p > st {
                q -= (p - st) as isize;
            }
        }
        q.max(0) as usize
    };
    sels.v = old.v.iter().map(|s| Sel::new(map(s.anchor), map(s.head))).collect();
    sels.primary = old.primary;
    sels.clamp(d.len());
}

/// Comentarios de línea o de bloque según el lenguaje.
pub fn comment_tokens(syntax: &str) -> (Option<&'static str>, Option<(&'static str, &'static str)>) {
    let s = syntax.to_lowercase();
    if s.contains("css") || s == "less" || s == "sass" {
        (None, Some(("/*", "*/")))
    } else if s.contains("html") || s.contains("xml") || s.contains("markdown") || s == "svg" {
        (None, Some(("<!--", "-->")))
    } else if s.contains("python") || s.contains("yaml") || s.contains("toml") || s.contains("shell") || s.contains("bash") || s.contains("ruby") || s.contains("perl") || s == "r" || s.contains("makefile") || s.contains("powershell") || s.contains("ini") || s.contains("dockerfile") {
        (Some("#"), None)
    } else if s.contains("sql") || s.contains("lua") || s.contains("haskell") {
        (Some("--"), None)
    } else if s.contains("batch") {
        (Some("REM "), None)
    } else if s.contains("lisp") || s.contains("clojure") || s.contains("assembly") || s.contains("ini") {
        (Some(";"), None)
    } else if s.contains("matlab") || s.contains("latex") || s.contains("tex") || s.contains("erlang") {
        (Some("%"), None)
    } else if s == "plain text" {
        (Some("#"), None)
    } else {
        (Some("//"), Some(("/*", "*/")))
    }
}

/// Ctrl+/: comenta o descomenta las líneas seleccionadas.
pub fn toggle_comment(d: &mut Document, sels: &mut Selections) {
    let (line_tok, block) = comment_tokens(&d.syntax);
    let lines = sel_lines(d, sels);
    if let Some(tok) = line_tok {
        let tokt = tok.trim_end();
        let all_commented = lines.iter().filter(|&&l| !d.line_string(l).trim().is_empty()).all(|&l| d.line_string(l).trim_start().starts_with(tokt));
        let min_ind = lines.iter().filter_map(|&l| {
            let t = d.line_string(l);
            if t.trim().is_empty() { None } else { Some(t.chars().take_while(|c| *c == ' ' || *c == '\t').count()) }
        }).min().unwrap_or(0);
        let mut edits = Vec::new();
        for &l in &lines {
            let t = d.line_string(l);
            let st = d.line_start(l);
            if t.trim().is_empty() && lines.len() > 1 {
                continue;
            }
            if all_commented {
                let ind = t.chars().take_while(|c| *c == ' ' || *c == '\t').count();
                let rest: String = t.chars().skip(ind).collect();
                let mut n = tokt.chars().count();
                if rest[tokt.len()..].starts_with(' ') {
                    n += 1;
                }
                edits.push(Edit { start: st + ind, end: st + ind + n, text: String::new(), sel_anchor: 0, sel_head: 0 });
            } else {
                let ins = if tok.ends_with(' ') { tok.to_string() } else { format!("{tok} ") };
                edits.push(Edit { start: st + min_ind, end: st + min_ind, text: ins, sel_anchor: 0, sel_head: 0 });
            }
        }
        apply_keep(d, sels, edits);
    } else if let Some((a, b)) = block {
        let mut edits = Vec::new();
        for &l in &lines {
            let t = d.line_string(l);
            let st = d.line_start(l);
            let tt = t.trim();
            if tt.is_empty() {
                continue;
            }
            let ind = t.chars().take_while(|c| c.is_whitespace()).count();
            let tn = tt.chars().count();
            if tt.starts_with(a) && tt.ends_with(b) && tn >= a.len() + b.len() {
                let inner: String = tt[a.len()..tt.len() - b.len()].trim().to_string();
                edits.push(Edit { start: st + ind, end: st + ind + tn, text: inner, sel_anchor: 0, sel_head: 0 });
            } else {
                edits.push(Edit { start: st + ind, end: st + ind + tn, text: format!("{a} {tt} {b}"), sel_anchor: 0, sel_head: 0 });
            }
        }
        apply_keep(d, sels, edits);
    }
}

/// Aplica ediciones que no corresponden a selecciones y luego recoloca las selecciones originales.
pub fn apply_keep(d: &mut Document, sels: &mut Selections, edits: Vec<Edit>) {
    if edits.is_empty() {
        return;
    }
    let old = sels.clone();
    let mut tmp = Selections { v: edits.iter().map(|e| Sel::new(e.start, e.end)).collect(), primary: 0 };
    let rev = d.revision;
    d.apply(&mut tmp, edits, EditKind::Other);
    let mut s = old;
    d.transform(&mut s, rev);
    *sels = s;
}

pub fn duplicate_lines(d: &mut Document, sels: &mut Selections) {
    let mut edits = Vec::new();
    for s in &sels.v {
        if s.is_empty() {
            let l = d.line_of(s.head);
            let st = d.line_start(l);
            let txt = d.line_string(l);
            let n = txt.chars().count() + 1;
            let off = s.head - st;
            edits.push(Edit { start: st, end: st, text: format!("{txt}\n"), sel_anchor: n + off, sel_head: n + off });
        } else {
            let t = d.slice(s.start(), s.end());
            let n = t.chars().count();
            edits.push(Edit { start: s.end(), end: s.end(), text: t, sel_anchor: 0, sel_head: n });
        }
    }
    d.apply(sels, edits, EditKind::Other);
}

pub fn delete_lines(d: &mut Document, sels: &mut Selections) {
    let lines = sel_lines(d, sels);
    let mut edits = Vec::new();
    let nl = d.line_count();
    for l in lines {
        let st = d.line_start(l);
        let en = if l + 1 < nl { d.line_start(l + 1) } else { d.len() };
        let st = if l + 1 >= nl && st > 0 { st - 1 } else { st };
        edits.push(Edit::replace(st, en, ""));
    }
    d.apply(sels, edits, EditKind::Other);
}

/// Mueve las líneas seleccionadas una posición arriba o abajo.
pub fn move_lines(d: &mut Document, sels: &mut Selections, up: bool) {
    let lines = sel_lines(d, sels);
    let (Some(&l0), Some(&l1)) = (lines.first(), lines.last()) else { return };
    let nl = d.line_count();
    if (up && l0 == 0) || (!up && l1 + 1 >= nl) {
        return;
    }
    let block: Vec<String> = (l0..=l1).map(|l| d.line_string(l)).collect();
    let old = sels.clone();
    if up {
        let other = d.line_string(l0 - 1);
        let st = d.line_start(l0 - 1);
        let en = d.line_start(l1) + d.line_len(l1);
        let text = format!("{}\n{}", block.join("\n"), other);
        let shift = other.chars().count() + 1;
        let mut tmp = Selections::single(Sel::cursor(st));
        d.apply(&mut tmp, vec![Edit::replace(st, en, text)], EditKind::Other);
        sels.v = old.v.iter().map(|s| Sel::new(s.anchor - shift, s.head - shift)).collect();
    } else {
        let other = d.line_string(l1 + 1);
        let st = d.line_start(l0);
        let en = d.line_start(l1 + 1) + d.line_len(l1 + 1);
        let text = format!("{}\n{}", other, block.join("\n"));
        let shift = other.chars().count() + 1;
        let mut tmp = Selections::single(Sel::cursor(st));
        d.apply(&mut tmp, vec![Edit::replace(st, en, text)], EditKind::Other);
        sels.v = old.v.iter().map(|s| Sel::new(s.anchor + shift, s.head + shift)).collect();
    }
    sels.primary = old.primary;
    sels.clamp(d.len());
}

/// Texto a copiar: las selecciones unidas por saltos; si están vacías, las líneas completas.
pub fn copy_text(d: &Document, sels: &Selections) -> (String, bool) {
    if sels.v.iter().all(|s| s.is_empty()) {
        let mut out = String::new();
        let mut last = usize::MAX;
        for s in &sels.v {
            let l = d.line_of(s.head);
            if l == last {
                continue;
            }
            last = l;
            out.push_str(&d.line_string(l));
            out.push('\n');
        }
        (out, true)
    } else {
        (sels.v.iter().filter(|s| !s.is_empty()).map(|s| d.slice(s.start(), s.end())).collect::<Vec<_>>().join("\n"), false)
    }
}

pub fn cut(d: &mut Document, sels: &mut Selections) -> String {
    let (t, whole) = copy_text(d, sels);
    if whole {
        delete_lines(d, sels);
    } else {
        let edits = sels.v.iter().map(|s| Edit::replace(s.start(), s.end(), "")).collect();
        d.apply(sels, edits, EditKind::Other);
    }
    t
}

/// Pega; si hay tantas líneas como cursores, reparte una por cursor.
pub fn paste(d: &mut Document, sels: &mut Selections, text: &str) {
    let text = crate::util::normalizar_pegado(text);
    let lines: Vec<&str> = text.trim_end_matches('\n').split('\n').collect();
    let edits: Vec<Edit> = if sels.v.len() > 1 && lines.len() == sels.v.len() {
        sels.v.iter().zip(lines).map(|(s, l)| Edit::replace(s.start(), s.end(), l)).collect()
    } else {
        sels.v.iter().map(|s| Edit::replace(s.start(), s.end(), text.as_str())).collect()
    };
    d.apply(sels, edits, EditKind::Other);
}

/// Reemplaza el texto de cada selección con una función (para mayúsculas, ordenar, plugins…).
pub fn transform_selections(d: &mut Document, sels: &mut Selections, f: impl Fn(&str) -> String) {
    let edits: Vec<Edit> = sels.v.iter().filter(|s| !s.is_empty()).map(|s| {
        let t = f(&d.slice(s.start(), s.end()));
        let n = t.chars().count();
        Edit { start: s.start(), end: s.end(), text: t, sel_anchor: 0, sel_head: n }
    }).collect();
    d.apply(sels, edits, EditKind::Other);
}

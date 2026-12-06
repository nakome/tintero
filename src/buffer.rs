//! Documento de texto (ropey) con multiselección, edición en todos los cursores y deshacer/rehacer.
use ropey::Rope;
use std::path::PathBuf;
use std::time::Instant;

/// Una selección: `anchor` es donde empezó, `head` es donde está el cursor (índices de carácter).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sel {
    pub anchor: usize,
    pub head: usize,
    /// Columna visual deseada al moverse arriba/abajo.
    pub goal: Option<usize>,
}

impl Sel {
    pub fn cursor(p: usize) -> Self {
        Sel { anchor: p, head: p, goal: None }
    }
    pub fn new(anchor: usize, head: usize) -> Self {
        Sel { anchor, head, goal: None }
    }
    pub fn start(&self) -> usize {
        self.anchor.min(self.head)
    }
    pub fn end(&self) -> usize {
        self.anchor.max(self.head)
    }
    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }
}

/// Conjunto de selecciones de una vista. Siempre hay al menos una.
#[derive(Clone, Debug, PartialEq)]
pub struct Selections {
    pub v: Vec<Sel>,
    pub primary: usize,
}

impl Default for Selections {
    fn default() -> Self {
        Selections { v: vec![Sel::cursor(0)], primary: 0 }
    }
}

impl Selections {
    pub fn single(s: Sel) -> Self {
        Selections { v: vec![s], primary: 0 }
    }
    pub fn primary(&self) -> Sel {
        self.v[self.primary.min(self.v.len() - 1)]
    }
    pub fn set_single(&mut self, s: Sel) {
        self.v = vec![s];
        self.primary = 0;
    }
    pub fn push(&mut self, s: Sel) {
        self.v.push(s);
        self.primary = self.v.len() - 1;
        self.normalize();
    }
    /// Ordena y fusiona selecciones que se solapan, manteniendo la principal.
    pub fn normalize(&mut self) {
        if self.v.is_empty() {
            self.v.push(Sel::cursor(0));
            self.primary = 0;
            return;
        }
        let prim = self.v[self.primary.min(self.v.len() - 1)];
        let mut v = std::mem::take(&mut self.v);
        v.sort_by_key(|s| (s.start(), s.end()));
        let mut out: Vec<Sel> = Vec::with_capacity(v.len());
        let mut new_prim = 0;
        for s in v {
            if let Some(last) = out.last_mut() {
                let overlap = s.start() < last.end() || (s.start() == last.end() && (s.is_empty() || last.is_empty()));
                if overlap {
                    let st = last.start().min(s.start());
                    let en = last.end().max(s.end());
                    let forward = last.head >= last.anchor;
                    *last = if forward { Sel::new(st, en) } else { Sel::new(en, st) };
                    if s == prim {
                        new_prim = out.len() - 1;
                    }
                    continue;
                }
            }
            if s == prim {
                new_prim = out.len();
            }
            out.push(s);
        }
        self.v = out;
        self.primary = new_prim.min(self.v.len() - 1);
    }
    pub fn clamp(&mut self, len: usize) {
        for s in &mut self.v {
            s.anchor = s.anchor.min(len);
            s.head = s.head.min(len);
        }
        self.normalize();
    }
}

/// Una edición: reemplaza [start, end) por `text`; la selección resultante es relativa al inicio del texto insertado.
#[derive(Clone, Debug)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub sel_anchor: usize,
    pub sel_head: usize,
}

impl Edit {
    /// Reemplazo con el cursor al final del texto insertado.
    pub fn replace(start: usize, end: usize, text: impl Into<String>) -> Self {
        let text = text.into();
        let n = text.chars().count();
        Edit { start, end, text, sel_anchor: n, sel_head: n }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    Typing,
    Delete,
    Other,
}

#[derive(Clone)]
struct UndoEntry {
    rope: Rope,
    sels: Selections,
    /// identificador del contenido en esa instantánea (para saber si se vuelve a lo guardado)
    estado: u64,
}

/// Cambio aplicado: (posición, caracteres borrados, caracteres insertados), para mover selecciones de otras vistas.
pub type Change = (usize, usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf8Bom,
    Latin1,
}

impl Encoding {
    pub fn nombre(&self) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf8Bom => "UTF-8 con BOM",
            Encoding::Latin1 => "Western (Windows 1252)",
        }
    }
}

pub struct Document {
    pub rope: Rope,
    pub path: Option<PathBuf>,
    pub syntax: String,
    pub tab_size: usize,
    pub use_spaces: bool,
    pub crlf: bool,
    pub encoding: Encoding,
    pub revision: u64,
    pub saved_revision: u64,
    /// identificador del contenido actual; deshacer hasta lo guardado lo deja «sin cambios»
    pub estado: u64,
    pub estado_guardado: u64,
    contador_estado: u64,
    undo: Vec<UndoEntry>,
    redo: Vec<UndoEntry>,
    last_kind: Option<(EditKind, Instant, usize)>,
    /// Registro de cambios: (revisión tras el cambio, cambios). Si una vista no encuentra su revisión, recorta.
    pub changes: Vec<(u64, Vec<Change>)>,
    /// Primera línea modificada desde la última vez que el resaltado lo consultó.
    pub dirty_from_line: Option<usize>,
    pub untitled_name: String,
}

impl Document {
    pub fn new(text: &str) -> Self {
        let crlf = text.contains("\r\n");
        let t = if crlf { text.replace("\r\n", "\n") } else { text.to_string() };
        Document {
            rope: Rope::from_str(&t),
            path: None,
            syntax: "Plain Text".into(),
            tab_size: 4,
            use_spaces: true,
            crlf,
            encoding: Encoding::Utf8,
            revision: 0,
            saved_revision: 0,
            estado: 0,
            estado_guardado: 0,
            contador_estado: 0,
            undo: Vec::new(),
            redo: Vec::new(),
            last_kind: None,
            changes: Vec::new(),
            dirty_from_line: None,
            untitled_name: "sin título".into(),
        }
    }

    /// Carga bytes de un archivo: UTF-8 (con o sin BOM) o, si no es válido, Windows-1252/Latin-1.
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let (text, enc) = decode(bytes);
        let mut d = Document::new(&text);
        d.encoding = enc;
        d
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut s = self.rope.to_string();
        if self.crlf {
            s = s.replace('\n', "\r\n");
        }
        encode(&s, self.encoding)
    }

    pub fn is_dirty(&self) -> bool {
        self.estado != self.estado_guardado
    }

    /// Marca el documento como modificado (p. ej. contenido sin guardar restaurado de la sesión).
    pub fn marcar_modificado(&mut self) {
        self.revision += 1;
        self.contador_estado += 1;
        self.estado = self.contador_estado;
    }

    pub fn title(&self) -> String {
        match &self.path {
            Some(p) => p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(),
            None => {
                let first: String = self.rope.line(0).chars().take(40).collect();
                let f = first.trim();
                if f.is_empty() {
                    self.untitled_name.clone()
                } else {
                    f.to_string()
                }
            }
        }
    }

    pub fn len(&self) -> usize {
        self.rope.len_chars()
    }
    pub fn is_empty(&self) -> bool {
        self.rope.len_chars() == 0
    }
    pub fn text(&self) -> String {
        self.rope.to_string()
    }

    /// Longitud de la línea sin el salto final.
    pub fn line_len(&self, line: usize) -> usize {
        line_len(&self.rope, line)
    }
    pub fn line_start(&self, line: usize) -> usize {
        self.rope.line_to_char(line)
    }
    pub fn line_of(&self, pos: usize) -> usize {
        self.rope.char_to_line(pos.min(self.len()))
    }
    pub fn line_count(&self) -> usize {
        self.rope.len_lines()
    }
    pub fn line_string(&self, line: usize) -> String {
        let s = self.line_start(line);
        self.rope.slice(s..s + self.line_len(line)).to_string()
    }
    pub fn slice(&self, a: usize, b: usize) -> String {
        self.rope.slice(a.min(self.len())..b.min(self.len())).to_string()
    }
    pub fn char_at(&self, pos: usize) -> Option<char> {
        if pos < self.len() {
            Some(self.rope.char(pos))
        } else {
            None
        }
    }

    /// (línea, columna visual) de una posición.
    pub fn pos_to_line_vcol(&self, pos: usize) -> (usize, usize) {
        let line = self.line_of(pos);
        let st = self.line_start(line);
        (line, vcol_of(&self.rope, line, pos - st, self.tab_size))
    }
    pub fn line_vcol_to_pos(&self, line: usize, vcol: usize) -> usize {
        let line = line.min(self.line_count() - 1);
        self.line_start(line) + char_at_vcol(&self.rope, line, vcol, self.tab_size)
    }

    pub fn set_text(&mut self, text: &str, sels: &mut Selections) {
        let len = self.len();
        self.apply(sels, vec![Edit::replace(0, len, text)], EditKind::Other);
        sels.set_single(Sel::cursor(0));
    }

    fn snapshot(&mut self, sels: &Selections, kind: EditKind, pos: usize) {
        let now = Instant::now();
        let coalesce = matches!(self.last_kind, Some((k, t, p)) if k == kind && kind != EditKind::Other && now.duration_since(t).as_millis() < 1500 && (p as isize - pos as isize).abs() <= 1);
        if !coalesce {
            self.undo.push(UndoEntry { rope: self.rope.clone(), sels: sels.clone(), estado: self.estado });
            if self.undo.len() > 2000 {
                self.undo.remove(0);
            }
        }
        self.last_kind = Some((kind, now, pos));
        self.redo.clear();
    }

    /// Corta la fusión de pasos de deshacer (p. ej. al mover el cursor).
    pub fn break_undo(&mut self) {
        self.last_kind = None;
    }

    /// Aplica ediciones (una por selección o varias) y deja las selecciones resultantes.
    pub fn apply(&mut self, sels: &mut Selections, mut edits: Vec<Edit>, kind: EditKind) {
        if edits.is_empty() {
            return;
        }
        let len = self.len();
        edits.sort_by_key(|e| (e.start, e.end));
        // recorta solapes
        let mut prev_end = 0usize;
        for e in edits.iter_mut() {
            e.start = e.start.min(len);
            e.end = e.end.min(len).max(e.start);
            if e.start < prev_end {
                e.start = prev_end.min(e.end.max(prev_end));
                if e.end < e.start {
                    e.end = e.start;
                }
            }
            prev_end = e.end;
        }
        if edits.iter().all(|e| e.start == e.end && e.text.is_empty()) {
            return;
        }
        let first = edits[0].start;
        self.snapshot(sels, kind, first);
        let prim_idx = sels.primary.min(edits.len() - 1);
        let mut new_sels = Vec::with_capacity(edits.len());
        let mut delta: isize = 0;
        let mut changes = Vec::with_capacity(edits.len());
        for e in &edits {
            let ns = (e.start as isize + delta) as usize;
            let ins = e.text.chars().count();
            new_sels.push(Sel::new(ns + e.sel_anchor.min(ins), ns + e.sel_head.min(ins)));
            changes.push((ns, e.end - e.start, ins));
            delta += ins as isize - (e.end - e.start) as isize;
        }
        let min_line = self.rope.char_to_line(first);
        for e in edits.iter().rev() {
            if e.end > e.start {
                self.rope.remove(e.start..e.end);
            }
            if !e.text.is_empty() {
                self.rope.insert(e.start, &e.text);
            }
        }
        self.revision += 1;
        self.contador_estado += 1;
        self.estado = self.contador_estado;
        self.changes.push((self.revision, changes));
        if self.changes.len() > 64 {
            self.changes.remove(0);
        }
        self.dirty_from_line = Some(self.dirty_from_line.map_or(min_line, |l| l.min(min_line)));
        sels.v = new_sels;
        sels.primary = prim_idx;
        sels.normalize();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn undo(&mut self, sels: &mut Selections) -> bool {
        if let Some(e) = self.undo.pop() {
            self.redo.push(UndoEntry { rope: self.rope.clone(), sels: sels.clone(), estado: self.estado });
            self.restore(e, sels);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self, sels: &mut Selections) -> bool {
        if let Some(e) = self.redo.pop() {
            self.undo.push(UndoEntry { rope: self.rope.clone(), sels: sels.clone(), estado: self.estado });
            self.restore(e, sels);
            true
        } else {
            false
        }
    }

    fn restore(&mut self, e: UndoEntry, sels: &mut Selections) {
        self.rope = e.rope;
        self.estado = e.estado;
        *sels = e.sels;
        sels.clamp(self.len());
        self.revision += 1;
        self.changes.clear();
        self.dirty_from_line = Some(0);
        self.last_kind = None;
    }

    pub fn mark_saved(&mut self) {
        self.saved_revision = self.revision;
        self.estado_guardado = self.estado;
    }

    /// Lleva las selecciones de otra vista desde la revisión `from` a la actual.
    pub fn transform(&self, sels: &mut Selections, from: u64) {
        if from == self.revision {
            return;
        }
        let idx = self.changes.iter().position(|(r, _)| *r == from + 1);
        match idx {
            Some(i) if self.changes[i..].iter().enumerate().all(|(k, (r, _))| *r == from + 1 + k as u64) => {
                for (_, ch) in &self.changes[i..] {
                    for s in sels.v.iter_mut() {
                        s.anchor = map_pos(s.anchor, ch);
                        s.head = map_pos(s.head, ch);
                    }
                }
                sels.clamp(self.len());
            }
            _ => sels.clamp(self.len()),
        }
    }
}

pub fn map_pos(p: usize, changes: &[Change]) -> usize {
    // los cambios están en coordenadas finales y ordenados
    let mut delta: isize = 0;
    for &(pos, del, ins) in changes {
        let old_pos = (pos as isize - delta) as usize;
        if p < old_pos {
            break;
        }
        if p < old_pos + del {
            return pos + ins;
        }
        delta += ins as isize - del as isize;
    }
    (p as isize + delta).max(0) as usize
}

pub fn line_len(rope: &Rope, line: usize) -> usize {
    if line >= rope.len_lines() {
        return 0;
    }
    let l = rope.line(line);
    let mut n = l.len_chars();
    if n > 0 && l.char(n - 1) == '\n' {
        n -= 1;
    }
    n
}

pub fn vcol_of(rope: &Rope, line: usize, ch: usize, tab: usize) -> usize {
    let tab = tab.max(1);
    let mut col = 0;
    for (i, c) in rope.line(line).chars().enumerate() {
        if i >= ch || c == '\n' {
            break;
        }
        col = if c == '\t' { (col / tab + 1) * tab } else { col + 1 };
    }
    col
}

pub fn char_at_vcol(rope: &Rope, line: usize, vcol: usize, tab: usize) -> usize {
    let tab = tab.max(1);
    let mut col = 0;
    let len = line_len(rope, line);
    for (i, c) in rope.line(line).chars().enumerate() {
        if i >= len {
            return len;
        }
        let next = if c == '\t' { (col / tab + 1) * tab } else { col + 1 };
        if vcol < next {
            return if vcol - col < (next - col + 1) / 2 { i } else { i + 1 };
        }
        col = next;
    }
    len
}

pub fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn decode(bytes: &[u8]) -> (String, Encoding) {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return (String::from_utf8_lossy(rest).into_owned(), Encoding::Utf8Bom);
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => (s.to_string(), Encoding::Utf8),
        Err(_) => (bytes.iter().map(|&b| cp1252(b)).collect(), Encoding::Latin1),
    }
}

const CP1252_80: [u16; 32] = [
    0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A,
    0x0153, 0x9D, 0x017E, 0x0178,
];

fn cp1252(b: u8) -> char {
    if (0x80..0xA0).contains(&b) {
        char::from_u32(CP1252_80[(b - 0x80) as usize] as u32).unwrap_or('?')
    } else {
        b as char
    }
}

fn encode(s: &str, enc: Encoding) -> Vec<u8> {
    match enc {
        Encoding::Utf8 => s.as_bytes().to_vec(),
        Encoding::Utf8Bom => {
            let mut v = vec![0xEF, 0xBB, 0xBF];
            v.extend(s.as_bytes());
            v
        }
        Encoding::Latin1 => s
            .chars()
            .map(|c| {
                let u = c as u32;
                if u < 0x80 || (0xA0..0x100).contains(&u) {
                    u as u8
                } else if let Some(i) = CP1252_80.iter().position(|&x| x as u32 == u) {
                    0x80 + i as u8
                } else {
                    b'?'
                }
            })
            .collect(),
    }
}

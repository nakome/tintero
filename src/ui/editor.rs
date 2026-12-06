//! Widget de edición: números de línea, resaltado, multicursor, selección en columna, minimapa y ajuste de línea.
use super::estilo::{rgba, Paleta};
use super::{DocEntry, View};
use crate::buffer::{char_at_vcol, line_len, vcol_of, Document, Sel, Selections};
use crate::ops;
use crate::snippets::Snippet;
use crate::syntax::Sintaxis;
use eframe::egui::{self, pos2, vec2, Color32, FontId, Key, Rect, Sense, Stroke};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModoArrastre {
    Normal,
    Palabra,
    Linea,
    Columna,
    Minimapa,
    Barra,
}

#[derive(Clone, Debug)]
pub struct Arrastre {
    pub modo: ModoArrastre,
    /// Ancla de la selección (posición) o, en columna, (línea, columna visual).
    pub ancla: usize,
    pub ancla_rango: (usize, usize),
    pub col_ini: (usize, usize),
    pub base: Selections,
    pub y0: f32,
    pub scroll0: f32,
}

pub struct CfgEditor<'a> {
    pub pal: &'a Paleta,
    pub fid: FontId,
    pub cw: f32,
    pub lh: f32,
    pub ajuste: bool,
    pub minimapa: bool,
    pub guias: bool,
    pub linea_actual: bool,
    pub parejas: bool,
    pub sx: &'a Sintaxis,
    pub tema: &'a syntect::highlighting::Theme,
    pub tema_gen: u64,
    pub snippets: &'a [Snippet],
    pub coincidencias: &'a [(usize, usize)],
    pub autocompletado: bool,
    pub plegado: bool,
    pub textos_abiertos: &'a [String],
    pub abrir_completar: bool,
}

#[derive(Default)]
pub struct SalidaEditor {
    pub clic: bool,
    pub snippet: Option<Snippet>,
    pub comando: Option<&'static str>,
    pub escape: bool,
    pub completar_aceptado: bool,
}

/// Calcula los inicios de fila con ajuste de línea (corta por espacios si puede).
pub fn calcular_filas(d: &Document, cols: usize, tab: usize) -> Vec<(u32, u32)> {
    let cols = cols.max(10);
    let tab = tab.max(1);
    let mut v = Vec::with_capacity(d.line_count());
    for l in 0..d.line_count() {
        v.push((l as u32, 0u32));
        let line = d.rope.line(l);
        let mut vcol = 0usize;
        let mut inicio_col = 0usize;
        let mut ultimo_espacio: Option<(usize, usize)> = None; // (char, vcol tras el espacio)
        for (i, c) in line.chars().enumerate() {
            if c == '\n' {
                break;
            }
            let w = if c == '\t' { tab - vcol % tab } else { 1 };
            if vcol + w - inicio_col > cols && i > 0 {
                let (corte, col_corte) = match ultimo_espacio {
                    Some((ch, vc)) if vc > inicio_col => (ch, vc),
                    _ => (i, vcol),
                };
                v.push((l as u32, corte as u32));
                inicio_col = col_corte;
                ultimo_espacio = None;
            }
            vcol += w;
            if c == ' ' || c == '\t' {
                ultimo_espacio = Some((i + 1, vcol));
            }
        }
    }
    v
}

pub struct Mapa<'a> {
    pub d: &'a Document,
    pub filas: Option<&'a [(u32, u32)]>,
}

impl Mapa<'_> {
    pub fn n(&self) -> usize {
        self.filas.map_or(self.d.line_count(), |f| f.len())
    }
    /// (línea, inicio, fin) en caracteres dentro de la línea.
    pub fn fila(&self, r: usize) -> (usize, usize, usize) {
        match self.filas {
            None => (r, 0, self.d.line_len(r)),
            Some(f) => {
                let r = r.min(f.len() - 1);
                let (l, s) = f[r];
                let fin = match f.get(r + 1) {
                    Some(&(l2, s2)) if l2 == l => s2 as usize,
                    _ => self.d.line_len(l as usize),
                };
                (l as usize, s as usize, fin)
            }
        }
    }
    pub fn fila_de_linea(&self, l: usize) -> usize {
        match self.filas {
            None => l,
            Some(f) => f.partition_point(|&(x, _)| (x as usize) < l),
        }
    }
    /// (fila, columna visual relativa a la fila) de una posición.
    pub fn fila_de(&self, pos: usize) -> (usize, usize) {
        let l = self.d.line_of(pos);
        let ch = pos - self.d.line_start(l);
        let tab = self.d.tab_size;
        match self.filas {
            None => (l, vcol_of(&self.d.rope, l, ch, tab)),
            Some(f) => {
                let r = f.partition_point(|&(x, s)| (x as usize, s as usize) <= (l, ch)).saturating_sub(1);
                let (_, s, _) = self.fila(r);
                (r, vcol_of(&self.d.rope, l, ch, tab) - vcol_of(&self.d.rope, l, s, tab))
            }
        }
    }
    pub fn pos_de(&self, r: usize, vrel: usize) -> usize {
        let (l, s, e) = self.fila(r.min(self.n().saturating_sub(1)));
        let tab = self.d.tab_size;
        let base = vcol_of(&self.d.rope, l, s, tab);
        let mut c = char_at_vcol(&self.d.rope, l, base + vrel, tab).clamp(s, e);
        if e < line_len(&self.d.rope, l) && c == e && e > s {
            c = e - 1;
        }
        self.d.line_start(l) + c
    }
}

fn contar_clics(ui: &egui::Ui, id: egui::Id, p: egui::Pos2) -> u32 {
    let ahora = Instant::now();
    let previo: Option<(Instant, egui::Pos2, u32)> = ui.data(|d| d.get_temp(id.with("clics")));
    let n = match previo {
        Some((t, q, n)) if ahora.duration_since(t).as_millis() < 450 && q.distance(p) < 6.0 => n % 3 + 1,
        _ => 1,
    };
    ui.data_mut(|d| d.insert_temp(id.with("clics"), (ahora, p, n)));
    n
}

const ANCHO_MINIMAPA: f32 = 110.0;
const MM_LH: f32 = 2.6;
const MM_CW: f32 = 1.25;

#[allow(clippy::too_many_arguments)]
pub fn editor(ui: &mut egui::Ui, rect: Rect, id: egui::Id, v: &mut View, de: &mut DocEntry, cfg: &CfgEditor, activo: bool) -> SalidaEditor {
    let mut out = SalidaEditor::default();
    let pal = cfg.pal;
    let cw = cfg.cw;
    let lh = cfg.lh;
    // sincroniza con otras vistas del mismo documento
    de.doc.transform(&mut v.sels, v.rev_vista);
    v.rev_vista = de.doc.revision;

    let foco = ui.memory(|m| m.has_focus(id));
    if foco {
        ui.memory_mut(|m| m.set_focus_lock_filter(id, egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true }));
    }

    // ----- geometría -----
    let digitos = ((de.doc.line_count() as f32).log10().floor() as usize + 1).max(2);
    let ancho_gutter = (digitos as f32 + if cfg.plegado { 4.5 } else { 3.0 }) * cw;
    let mm = cfg.minimapa && rect.width() > 420.0;
    let ancho_mm = if mm { ANCHO_MINIMAPA } else { 0.0 };
    let ancho_barra = 10.0;
    let gutter = Rect::from_min_size(rect.min, vec2(ancho_gutter, rect.height()));
    let texto_r = Rect::from_min_max(pos2(gutter.right(), rect.top()), pos2(rect.right() - ancho_mm - ancho_barra, rect.bottom()));
    let mm_r = Rect::from_min_max(pos2(texto_r.right(), rect.top()), pos2(texto_r.right() + ancho_mm, rect.bottom()));
    let barra_r = Rect::from_min_max(pos2(rect.right() - ancho_barra, rect.top()), rect.max);
    let pad_x = cw * 0.6;

    // filas (ajuste de línea)
    let cols_ajuste = (((texto_r.width() - pad_x * 2.0) / cw).floor() as usize).max(10);
    if cfg.ajuste {
        let clave = (de.doc.revision, cols_ajuste, de.doc.tab_size);
        if de.filas.as_ref().map(|f| f.0) != Some(clave) {
            de.filas = Some((clave, calcular_filas(&de.doc, cols_ajuste, de.doc.tab_size)));
        }
    }
    // ----- resaltado -----
    if de.hl.sintaxis != de.doc.syntax || de.hl.tema_gen != cfg.tema_gen {
        de.hl = crate::syntax::CacheResaltado::new();
        de.hl.sintaxis = de.doc.syntax.clone();
        de.hl.tema_gen = cfg.tema_gen;
        de.doc.dirty_from_line = None;
    }
    if let Some(l) = de.doc.dirty_from_line.take() {
        de.hl.invalidar_desde(l);
    }
    if cfg.plegado {
        sincronizar_plegado(de);
    } else if !de.plegados.is_empty() {
        de.plegados.clear();
    }

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, pal.fondo);

    // ----- interacción con el ratón -----
    let resp = ui.interact(Rect::from_min_max(gutter.min, texto_r.max), id, Sense::click_and_drag());
    let resp_mm = if mm { Some(ui.interact(mm_r, id.with("mm"), Sense::click_and_drag())) } else { None };
    let resp_barra = ui.interact(barra_r, id.with("barra"), Sense::click_and_drag());
    if resp.hovered() && resp.hover_pos().is_some_and(|p| texto_r.contains(p)) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
    }

    let mapa_filas_owned = filas_mapa(de, cfg.ajuste, cols_ajuste, cfg.plegado);
    let n_filas = {
        let m = Mapa { d: &de.doc, filas: mapa_filas_owned.as_deref() };
        m.n()
    };
    let alto_vis = texto_r.height();
    let filas_vis = (alto_vis / lh).ceil() as usize + 1;
    let max_scroll = ((n_filas as f32 - 1.0) * lh).max(0.0);

    if let Some(l) = v.scroll_linea_inicial.take() {
        let m = Mapa { d: &de.doc, filas: mapa_filas_owned.as_deref() };
        v.scroll_y = m.fila_de_linea(l.min(de.doc.line_count() - 1)) as f32 * lh;
    }

    // rueda
    let rueda = resp.hovered() || resp_mm.as_ref().is_some_and(|r| r.hovered()) || resp_barra.hovered();
    if rueda {
        let (d, mods) = ui.input(|i| (i.smooth_scroll_delta, i.modifiers));
        if d != egui::Vec2::ZERO && !mods.ctrl {
            if mods.shift && d.x == 0.0 {
                v.scroll_x -= d.y;
            } else {
                v.scroll_y -= d.y;
                v.scroll_x -= d.x;
            }
        }
    }

    let puntero = ui.input(|i| i.pointer.interact_pos());
    let pos_desde = |p: egui::Pos2, d: &Document, sy: f32, sx: f32| -> usize {
        let m = Mapa { d, filas: mapa_filas_owned.as_deref() };
        let r = ((p.y - texto_r.top() + sy) / lh).floor().max(0.0) as usize;
        let vrel = ((p.x - texto_r.left() - pad_x + sx) / cw).round().max(0.0) as usize;
        if r >= m.n() {
            return d.len();
        }
        m.pos_de(r, vrel)
    };
    let linea_vcol = |pos: usize, d: &Document| d.pos_to_line_vcol(pos);

    let (presionado, presionado_medio, mods, suelto) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.button_pressed(egui::PointerButton::Middle), i.modifiers, !i.pointer.any_down()));
    if (presionado || presionado_medio) && resp.contains_pointer() {
        if let Some(p) = puntero {
            out.clic = true;
            ui.memory_mut(|m| m.request_focus(id));
            v.snippet = None;
            de.doc.break_undo();
            let pos = pos_desde(p, &de.doc, v.scroll_y, v.scroll_x);
            let en_gutter = p.x < texto_r.left();
            let mut clic_plegado = false;
            if cfg.plegado && en_gutter && p.x < gutter.left() + cw * 2.2 && !mods.shift && presionado {
                let l = de.doc.line_of(pos);
                let regs = regiones_plegado(de);
                if regs.iter().any(|&(a, _)| a == l) {
                    crate::plegado::alternar(&mut de.plegados, &regs, l);
                    for s in v.sels.v.iter_mut() {
                        let ls = de.doc.line_of(s.head);
                        if crate::plegado::linea_oculta(&de.plegados, ls) {
                            if let Some((a, _)) = crate::plegado::region_que_cubre(&de.plegados, ls) {
                                *s = Sel::cursor(de.doc.line_start(a));
                            }
                        }
                    }
                    v.arrastre = None;
                    clic_plegado = true;
                }
            }
            let n = if presionado_medio { 1 } else { contar_clics(ui, id, p) };
            let mut arr = Arrastre { modo: ModoArrastre::Normal, ancla: pos, ancla_rango: (pos, pos), col_ini: (0, 0), base: v.sels.clone(), y0: p.y, scroll0: v.scroll_y };
            if clic_plegado {
                // el clic fue para plegar: no se inicia una selección de línea
            } else if en_gutter && !mods.shift {
                let l = de.doc.line_of(pos);
                let a = de.doc.line_start(l);
                let b = if l + 1 < de.doc.line_count() { de.doc.line_start(l + 1) } else { de.doc.len() };
                arr.modo = ModoArrastre::Linea;
                arr.ancla_rango = (a, b);
                if mods.ctrl {
                    v.sels.push(Sel::new(a, b));
                } else {
                    v.sels.set_single(Sel::new(a, b));
                }
            } else if presionado_medio || (mods.alt && n == 1) {
                let (l, vc_texto) = linea_vcol(pos, &de.doc);
                // la columna sale de la x del ratón (puede quedar más allá del final de una línea corta)
                let vc_raton = (((p.x - texto_r.left() - pad_x + v.scroll_x) / cw).round().max(0.0)) as usize;
                let vc = if cfg.ajuste { vc_texto } else { vc_raton.max(vc_texto) };
                arr.modo = ModoArrastre::Columna;
                arr.col_ini = (l, vc);
                let nuevas = ops::column_select(&de.doc, (l, vc), (l, vc));
                if mods.ctrl {
                    for s in nuevas.v {
                        v.sels.push(s);
                    }
                } else {
                    v.sels = nuevas;
                }
                arr.base = v.sels.clone();
            } else if n == 2 {
                let (a, b) = ops::word_at(&de.doc, pos);
                arr.modo = ModoArrastre::Palabra;
                arr.ancla_rango = (a, b);
                if mods.ctrl {
                    // sustituye el cursor añadido en el primer clic
                    v.sels.v.retain(|s| !(s.is_empty() && s.head == pos));
                    v.sels.push(Sel::new(a, b));
                } else {
                    v.sels.set_single(Sel::new(a, b));
                }
            } else if n == 3 {
                let l = de.doc.line_of(pos);
                let a = de.doc.line_start(l);
                let b = if l + 1 < de.doc.line_count() { de.doc.line_start(l + 1) } else { de.doc.len() };
                arr.modo = ModoArrastre::Linea;
                arr.ancla_rango = (a, b);
                if mods.ctrl {
                    v.sels.v.retain(|s| !(s.start() <= pos && s.end() >= pos));
                    v.sels.push(Sel::new(a, b));
                } else {
                    v.sels.set_single(Sel::new(a, b));
                }
            } else if mods.shift {
                let p0 = v.sels.primary();
                v.sels.set_single(Sel::new(p0.anchor, pos));
                arr.ancla = p0.anchor;
                arr.ancla_rango = (p0.anchor, p0.anchor);
            } else if mods.ctrl {
                // Ctrl+clic: añade (o quita si ya había un cursor justo ahí)
                if v.sels.v.len() > 1 && v.sels.v.iter().any(|s| s.is_empty() && s.head == pos) {
                    v.sels.v.retain(|s| !(s.is_empty() && s.head == pos));
                    v.sels.primary = v.sels.v.len() - 1;
                } else {
                    v.sels.push(Sel::cursor(pos));
                }
                arr.base = v.sels.clone();
            } else {
                v.sels.set_single(Sel::cursor(pos));
            }
            if !clic_plegado {
                arr.base = if arr.modo == ModoArrastre::Columna { arr.base } else { v.sels.clone() };
                v.arrastre = Some(arr);
            }
        }
    }
    // minimapa y barra
    if let Some(rm) = &resp_mm {
        if presionado && rm.contains_pointer() {
            v.arrastre = Some(Arrastre { modo: ModoArrastre::Minimapa, ancla: 0, ancla_rango: (0, 0), col_ini: (0, 0), base: v.sels.clone(), y0: puntero.map_or(0.0, |p| p.y), scroll0: v.scroll_y });
        }
    }
    if presionado && resp_barra.contains_pointer() {
        v.arrastre = Some(Arrastre { modo: ModoArrastre::Barra, ancla: 0, ancla_rango: (0, 0), col_ini: (0, 0), base: v.sels.clone(), y0: puntero.map_or(0.0, |p| p.y), scroll0: v.scroll_y });
        ui.memory_mut(|m| m.request_focus(id));
        out.clic = true;
    }

    // (si la pulsación y la suelta llegan en el mismo fotograma, el clic se aplica igualmente)
    if suelto && !presionado {
        v.arrastre = None;
    }
    let vis_fold: Option<Vec<usize>> = if cfg.plegado && !de.plegados.is_empty() {
        Some(crate::plegado::lineas_visibles(de.doc.line_count(), &de.plegados))
    } else {
        None
    };
    let total_lineas = vis_fold.as_ref().map(|v| v.len()).unwrap_or_else(|| de.doc.line_count());
    let mm_vis_lineas = (mm_r.height() / MM_LH).floor() as usize;
    let primera_linea_vis = {
        let m = Mapa { d: &de.doc, filas: mapa_filas_owned.as_deref() };
        let ldoc = m.fila((v.scroll_y / lh).floor() as usize).0;
        if let Some(vis) = &vis_fold {
            vis.iter().position(|&x| x >= ldoc).unwrap_or(vis.len().saturating_sub(1))
        } else {
            ldoc
        }
    };
    let lineas_vis = (alto_vis / lh) as usize;
    let mm_primera = if total_lineas <= mm_vis_lineas {
        0.0
    } else {
        let frac = primera_linea_vis as f32 / (total_lineas.saturating_sub(lineas_vis)).max(1) as f32;
        (frac.clamp(0.0, 1.0) * (total_lineas - mm_vis_lineas) as f32).floor()
    };

    if let (Some(arr), Some(p)) = (v.arrastre.clone(), puntero) {
        match arr.modo {
            ModoArrastre::Minimapa => {
                let idx = (mm_primera + (p.y - mm_r.top()) / MM_LH).max(0.0) as usize;
                let linea = if let Some(vis) = &vis_fold {
                    vis.get(idx.min(vis.len().saturating_sub(1))).copied().unwrap_or(0)
                } else {
                    idx.min(de.doc.line_count().saturating_sub(1))
                };
                let m = Mapa { d: &de.doc, filas: mapa_filas_owned.as_deref() };
                let fila = m.fila_de_linea(linea);
                v.scroll_y = (fila as f32 - (alto_vis / lh) / 2.0) * lh;
            }
            ModoArrastre::Barra => {
                let total = (n_filas as f32 * lh).max(1.0);
                let pista = barra_r.height().max(1.0);
                if presionado {
                    // clic en la pista: salta ahí
                    let frac = (p.y - barra_r.top()) / pista;
                    v.scroll_y = frac * total - alto_vis / 2.0;
                    if let Some(a) = &mut v.arrastre {
                        a.scroll0 = v.scroll_y;
                        a.y0 = p.y;
                    }
                } else {
                    v.scroll_y = arr.scroll0 + (p.y - arr.y0) * total / pista;
                }
            }
            _ if resp.dragged() || resp.is_pointer_button_down_on() || presionado_medio || ui.input(|i| i.pointer.button_down(egui::PointerButton::Middle)) => {
                // desplazamiento automático al salir por arriba/abajo
                if p.y < texto_r.top() {
                    v.scroll_y -= (texto_r.top() - p.y).min(80.0) * 0.5;
                } else if p.y > texto_r.bottom() {
                    v.scroll_y += (p.y - texto_r.bottom()).min(80.0) * 0.5;
                }
                if !cfg.ajuste {
                    if p.x > texto_r.right() {
                        v.scroll_x += (p.x - texto_r.right()).min(60.0) * 0.5;
                    } else if p.x < texto_r.left() && arr.modo != ModoArrastre::Linea {
                        v.scroll_x -= (texto_r.left() - p.x).min(60.0) * 0.5;
                    }
                }
                let pp = pos2(p.x.max(texto_r.left()), p.y);
                let pos = pos_desde(pp, &de.doc, v.scroll_y, v.scroll_x);
                let mut nuevas = arr.base.clone();
                match arr.modo {
                    ModoArrastre::Columna => {
                        let (l, _) = linea_vcol(pos, &de.doc);
                        let vc = (((pp.x - texto_r.left() - pad_x + v.scroll_x) / cw).round().max(0.0)) as usize;
                        let fila_l = if (pp.y - texto_r.top() + v.scroll_y) / lh >= n_filas as f32 { de.doc.line_count() - 1 } else { l };
                        let col = ops::column_select(&de.doc, arr.col_ini, (fila_l, vc));
                        // conserva las selecciones previas (Ctrl+Alt) que no sean de esta columna
                        let previas: Vec<Sel> = if mods.ctrl { arr.base.v.iter().filter(|s| !(de.doc.line_of(s.head) == arr.col_ini.0)).copied().collect() } else { vec![] };
                        nuevas = col;
                        for s in previas {
                            nuevas.push(s);
                        }
                    }
                    ModoArrastre::Palabra | ModoArrastre::Linea => {
                        let (a0, b0) = arr.ancla_rango;
                        let (a, b) = if arr.modo == ModoArrastre::Palabra {
                            ops::word_at(&de.doc, pos)
                        } else {
                            let l = de.doc.line_of(pos);
                            (de.doc.line_start(l), if l + 1 < de.doc.line_count() { de.doc.line_start(l + 1) } else { de.doc.len() })
                        };
                        let s = if a < a0 { Sel::new(b0, a) } else { Sel::new(a0, b.max(b0)) };
                        let i = nuevas.primary;
                        if let Some(x) = nuevas.v.get_mut(i) {
                            *x = s;
                        }
                        nuevas.normalize();
                    }
                    _ => {
                        let i = nuevas.primary;
                        if let Some(x) = nuevas.v.get_mut(i) {
                            x.head = pos;
                        }
                        nuevas.normalize();
                    }
                }
                v.sels = nuevas;
            }
            _ => {}
        }
    }

    // menú contextual
    resp.context_menu(|ui| {
        ui.set_min_width(200.0);
        for (t, c, a) in [
            ("Cortar", "editar.cortar", "Ctrl+X"),
            ("Copiar", "editar.copiar", "Ctrl+C"),
            ("Pegar", "editar.pegar", "Ctrl+V"),
            ("Seleccionar todo", "seleccion.todo", "Ctrl+A"),
            ("Comentar/descomentar", "editar.comentar", "Ctrl+/"),
            ("Formatear código", "editar.formatear", "Alt+Mayús+F"),
            ("Duplicar línea", "editar.duplicar", "Ctrl+Mayús+D"),
            ("Plegar", "editar.plegar", "Ctrl+Mayús+["),
            ("Desplegar", "editar.desplegar", "Ctrl+Mayús+]"),
            ("Plegar todo", "editar.plegar_todo", "Ctrl+K, Ctrl+0"),
            ("Desplegar todo", "editar.desplegar_todo", "Ctrl+K, Ctrl+J"),
        ] {
            if ui.add(egui::Button::new(t).shortcut_text(a)).clicked() {
                out.comando = Some(c);
                ui.close();
            }
        }
    });

    // ----- teclado -----
    if foco && activo {
        teclado(ui, v, de, cfg, filas_vis, &mut out);
    }

    // recalcula el mapa tras editar
    if cfg.plegado {
        sincronizar_plegado(de);
    }
    if cfg.ajuste {
        let clave = (de.doc.revision, cols_ajuste, de.doc.tab_size);
        if de.filas.as_ref().map(|f| f.0) != Some(clave) {
            de.filas = Some((clave, calcular_filas(&de.doc, cols_ajuste, de.doc.tab_size)));
        }
    }
    let filas_owned = filas_mapa(de, cfg.ajuste, cols_ajuste, cfg.plegado);
    let mapa = Mapa { d: &de.doc, filas: filas_owned.as_deref() };
    let n_filas = mapa.n();
    let max_scroll = max_scroll.max(((n_filas as f32 - 1.0) * lh).max(0.0));

    // revelar el cursor
    if v.revelar {
        v.revelar = false;
        let (r, vc) = mapa.fila_de(v.sels.primary().head);
        let y = r as f32 * lh;
        if y < v.scroll_y {
            v.scroll_y = y;
        } else if y + lh > v.scroll_y + alto_vis {
            v.scroll_y = y + lh - alto_vis;
        }
        if !cfg.ajuste {
            let x = vc as f32 * cw;
            let ancho = texto_r.width() - pad_x * 2.0;
            if x < v.scroll_x {
                v.scroll_x = (x - cw * 4.0).max(0.0);
            } else if x > v.scroll_x + ancho - cw * 2.0 {
                v.scroll_x = x - ancho + cw * 6.0;
            }
        }
    }
    v.scroll_y = v.scroll_y.clamp(0.0, max_scroll);
    if cfg.ajuste {
        v.scroll_x = 0.0;
    }
    v.scroll_x = v.scroll_x.max(0.0);

    // ----- resaltado de las líneas visibles y del minimapa -----
    let fila0 = (v.scroll_y / lh).floor() as usize;
    let ultima_linea = mapa.fila((fila0 + filas_vis).min(n_filas.saturating_sub(1))).0 + 1;
    let hasta = if mm { ultima_linea.max(mm_primera as usize + mm_vis_lineas) } else { ultima_linea };
    let pendiente = de.hl.calcular(cfg.sx, cfg.tema, &de.doc.rope, hasta.min(200_000), 4000);
    if pendiente {
        ui.ctx().request_repaint();
    }

    // ----- pintado -----
    let painter = ui.painter_at(rect);
    let painter_txt = ui.painter_at(texto_r);
    let y_de = |r: usize| texto_r.top() + r as f32 * lh - v.scroll_y;
    let x_de = |vc: usize| texto_r.left() + pad_x + vc as f32 * cw - v.scroll_x;
    let lineas_cursor: Vec<usize> = v.sels.v.iter().map(|s| de.doc.line_of(s.head)).collect();

    // gutter
    painter.rect_filled(gutter, 0.0, pal.fondo);
    // línea actual
    for r in fila0..(fila0 + filas_vis).min(n_filas) {
        let (l, s, _) = mapa.fila(r);
        if l >= de.doc.line_count() { continue; }
        let y = y_de(r);
        let en_cursor = lineas_cursor.contains(&l);
        if en_cursor {
            if cfg.linea_actual && v.sels.v.iter().any(|x| x.is_empty() && de.doc.line_of(x.head) == l) {
                painter_txt.rect_filled(Rect::from_min_size(pos2(texto_r.left(), y), vec2(texto_r.width(), lh)), 0.0, pal.linea_actual);
            }
            painter.rect_filled(Rect::from_min_size(pos2(gutter.left(), y), vec2(gutter.width(), lh)), 0.0, pal.fondo_numero_actual);
        }
        if s == 0 {
            let col = if en_cursor { pal.numero_actual } else { pal.numeros };
            painter.text(pos2(gutter.right() - cw * 1.6, y + lh / 2.0), egui::Align2::RIGHT_CENTER, format!("{}", l + 1), cfg.fid.clone(), col);
            if cfg.plegado {
                let regs = de.plegado_gen.as_ref().map(|g| &g.2);
                if regs.is_some_and(|r| r.iter().any(|&(a, _)| a == l)) {
                    let plegado = crate::plegado::esta_plegada(&de.plegados, l);
                    let flecha = if plegado { "▸" } else { "▾" };
                    painter.text(pos2(gutter.left() + cw * 1.1, y + lh / 2.0), egui::Align2::CENTER_CENTER, flecha, cfg.fid.clone(), pal.numeros);
                }
            }
        }
    }

    // guías de sangría
    if cfg.guias {
        let ts = de.doc.tab_size.max(1);
        for r in fila0..(fila0 + filas_vis).min(n_filas) {
            let (l, s, _) = mapa.fila(r);
            if s != 0 {
                continue;
            }
            let txt = de.doc.rope.line(l);
            let mut vc = 0;
            let mut vacia = true;
            for c in txt.chars() {
                match c {
                    ' ' => vc += 1,
                    '\t' => vc = (vc / ts + 1) * ts,
                    '\n' => break,
                    _ => {
                        vacia = false;
                        break;
                    }
                }
            }
            if vacia {
                continue;
            }
            let mut g = ts;
            while g < vc + 1 && g <= vc {
                let x = x_de(g - ts).round() + 0.5;
                if g - ts > 0 {
                    painter_txt.line_segment([pos2(x, y_de(r)), pos2(x, y_de(r) + lh)], Stroke::new(1.0, pal.guias));
                }
                g += ts;
            }
        }
    }

    // coincidencias de búsqueda
    if !cfg.coincidencias.is_empty() {
        let ini = de.doc.line_start(mapa.fila(fila0).0);
        let fin_l = mapa.fila((fila0 + filas_vis).min(n_filas.saturating_sub(1))).0;
        let fin = de.doc.line_start(fin_l) + de.doc.line_len(fin_l);
        let k = cfg.coincidencias.partition_point(|m| m.1 < ini);
        for &(a, b) in cfg.coincidencias[k..].iter().take_while(|m| m.0 <= fin) {
            pintar_rango(&painter_txt, &mapa, a, b, fila0, filas_vis, &y_de, &x_de, lh, cw, |r| {
                painter_txt.rect(r, 2.0, pal.coincidencia, Stroke::new(1.0, pal.acento.gamma_multiply(0.7)), egui::StrokeKind::Inside);
            });
        }
    }

    // selecciones
    for s in &v.sels.v {
        if s.is_empty() {
            continue;
        }
        pintar_rango(&painter_txt, &mapa, s.start(), s.end(), fila0, filas_vis, &y_de, &x_de, lh, cw, |r| {
            painter_txt.rect(r, 2.0, pal.seleccion, Stroke::new(1.0, pal.borde_seleccion), egui::StrokeKind::Inside);
        });
    }

    // texto
    let tab = de.doc.tab_size.max(1);
    for r in fila0..(fila0 + filas_vis).min(n_filas) {
        let (l, s, e) = mapa.fila(r);
        if l >= de.doc.line_count() { continue; }
        if s == e {
            continue;
        }
        let tramos = de.hl.lineas.get(l);
        let base_vc = vcol_of(&de.doc.rope, l, s, tab);
        let linea = de.doc.rope.line(l);
        let mut job = egui::text::LayoutJob::default();
        let mut vc = base_vc;
        let mut actual = String::new();
        let mut color_actual = pal.texto;
        let mut cursiva_actual = false;
        let mut ti = 0usize;
        // salta la parte izquierda invisible para líneas largas
        let vc_min = (v.scroll_x / cw).floor() as usize + base_vc;
        let vc_max = vc_min + (texto_r.width() / cw) as usize + 4;
        let mut x_inicio: Option<usize> = None;
        for (i, ch) in linea.chars().enumerate().skip(s).take(e - s) {
            let w = if ch == '\t' { tab - vc % tab } else { 1 };
            if vc + w <= vc_min.saturating_sub(1) && !cfg.ajuste {
                vc += w;
                continue;
            }
            if vc > vc_max && !cfg.ajuste {
                break;
            }
            if x_inicio.is_none() {
                x_inicio = Some(vc - base_vc);
            }
            let (col, cur) = match tramos {
                Some(t) if !t.is_empty() => {
                    while ti < t.len() && t[ti].fin <= i {
                        ti += 1;
                    }
                    match t.get(ti) {
                        Some(tr) if tr.ini <= i => (rgba(tr.color), tr.cursiva),
                        _ => (pal.texto, false),
                    }
                }
                _ => (pal.texto, false),
            };
            if (col != color_actual || cur != cursiva_actual) && !actual.is_empty() {
                job.append(&actual, 0.0, egui::TextFormat { font_id: cfg.fid.clone(), color: color_actual, italics: cursiva_actual, ..Default::default() });
                actual.clear();
            }
            color_actual = col;
            cursiva_actual = cur;
            if ch == '\t' {
                for _ in 0..w {
                    actual.push(' ');
                }
            } else {
                actual.push(ch);
            }
            vc += w;
        }
        if !actual.is_empty() {
            job.append(&actual, 0.0, egui::TextFormat { font_id: cfg.fid.clone(), color: color_actual, italics: cursiva_actual, ..Default::default() });
        }
        if let Some(x0) = x_inicio {
            let galley = ui.ctx().fonts_mut(|f| f.layout_job(job));
            let y = y_de(r) + (lh - galley.size().y) / 2.0;
            painter_txt.galley(pos2(x_de(x0), y), galley, pal.texto);
        }
        if cfg.plegado && s == 0 {
            if let Some((_, fin)) = de.plegados.iter().find(|&&(a, _)| a == l).copied() {
                let marca = crate::plegado::marcador(&de.doc, l, fin);
                let vc_fin = vcol_of(&de.doc.rope, l, de.doc.line_len(l), tab);
                let galley = ui.ctx().fonts_mut(|f| f.layout(marca, cfg.fid.clone(), pal.acento, 1000.0));
                let y = y_de(r) + (lh - galley.size().y) / 2.0;
                let rmarca = Rect::from_min_size(pos2(x_de(vc_fin) + cw * 0.4, y_de(r) + 1.0), vec2(galley.size().x + 4.0, lh - 2.0));
                painter_txt.rect_filled(rmarca, 3.0, pal.seleccion);
                painter_txt.rect_stroke(rmarca, 3.0, Stroke::new(1.0, pal.borde), egui::StrokeKind::Inside);
                painter_txt.galley(pos2(rmarca.left() + 2.0, y), galley, pal.acento);
            }
        }
    }

    // cursores
    let grosor = if activo { 2.0 } else { 1.0 };
    let col_cursor = if activo && foco { pal.cursor } else { pal.cursor.gamma_multiply(0.5) };
    for s in &v.sels.v {
        let (r, vc) = mapa.fila_de(s.head);
        if r < fila0 || r > fila0 + filas_vis {
            continue;
        }
        let x = x_de(vc).round();
        painter_txt.rect_filled(Rect::from_min_size(pos2(x - grosor / 2.0, y_de(r) + 1.0), vec2(grosor, lh - 2.0)), 0.0, col_cursor);
    }

    // minimapa
    if mm {
        painter.rect_filled(mm_r, 0.0, pal.fondo);
        // (el teclado puede haber cambiado el número de líneas en este mismo fotograma)
        let vis_fold: Option<Vec<usize>> = if cfg.plegado && !de.plegados.is_empty() {
            Some(crate::plegado::lineas_visibles(de.doc.line_count(), &de.plegados))
        } else {
            None
        };
        let total_lineas = vis_fold.as_ref().map(|v| v.len()).unwrap_or_else(|| de.doc.line_count());
        let ini = (mm_primera as usize).min(total_lineas.saturating_sub(1));
        for idx in ini..(ini + mm_vis_lineas).min(total_lineas) {
            let l = vis_fold.as_ref().map(|v| v.get(idx).copied().unwrap_or(0)).unwrap_or(idx);
            if l >= de.doc.line_count() { continue; }
            let y = mm_r.top() + (idx - ini) as f32 * MM_LH;
            let linea = de.doc.rope.line(l);
            let tramos = de.hl.lineas.get(l);
            let mut vc = 0usize;
            let mut ti = 0usize;
            let mut run: Option<(usize, Color32)> = None;
            let max_vc = ((ANCHO_MINIMAPA - 6.0) / MM_CW) as usize;
            let fin_run = |run: &mut Option<(usize, Color32)>, vc: usize| {
                if let Some((a, c)) = run.take() {
                    painter.rect_filled(Rect::from_min_size(pos2(mm_r.left() + 4.0 + a as f32 * MM_CW, y), vec2((vc - a) as f32 * MM_CW, MM_LH * 0.7)), 0.0, c.gamma_multiply(0.75));
                }
            };
            for (i, ch) in linea.chars().enumerate() {
                if ch == '\n' || vc > max_vc {
                    break;
                }
                let w = if ch == '\t' { tab - vc % tab } else { 1 };
                if ch.is_whitespace() {
                    fin_run(&mut run, vc);
                } else {
                    let col = match tramos {
                        Some(t) if !t.is_empty() => {
                            while ti < t.len() && t[ti].fin <= i {
                                ti += 1;
                            }
                            t.get(ti).filter(|tr| tr.ini <= i).map(|tr| rgba(tr.color)).unwrap_or(pal.texto)
                        }
                        _ => pal.texto,
                    };
                    match run {
                        Some((_, c)) if c == col => {}
                        _ => {
                            fin_run(&mut run, vc);
                            run = Some((vc, col));
                        }
                    }
                }
                vc += w;
            }
            fin_run(&mut run, vc);
        }
        // vista actual
        let y0 = mm_r.top() + (primera_linea_vis as f32 - mm_primera) * MM_LH;
        let vista = Rect::from_min_size(pos2(mm_r.left(), y0), vec2(mm_r.width(), (lineas_vis.max(1)) as f32 * MM_LH));
        let hover = resp_mm.as_ref().is_some_and(|r| r.hovered());
        if hover || v.arrastre.as_ref().is_some_and(|a| a.modo == ModoArrastre::Minimapa) || true {
            painter.rect_filled(vista, 0.0, if hover { pal.minimapa_vista.gamma_multiply(1.6) } else { pal.minimapa_vista });
        }
    }

    // barra de desplazamiento fina
    let total = (n_filas as f32 * lh + alto_vis - lh).max(alto_vis);
    if total > alto_vis + 1.0 {
        let h = (alto_vis / total * barra_r.height()).max(24.0);
        let y = barra_r.top() + v.scroll_y / (total - alto_vis).max(1.0) * (barra_r.height() - h);
        let activa_b = resp_barra.hovered() || v.arrastre.as_ref().is_some_and(|a| a.modo == ModoArrastre::Barra);
        let col = if activa_b { pal.texto.gamma_multiply(0.45) } else { pal.texto.gamma_multiply(0.18) };
        painter.rect_filled(Rect::from_min_size(pos2(barra_r.left() + 3.0, y), vec2(barra_r.width() - 5.0, h)), 3.0, col);
    }
    // popup de autocompletado
    if let Some(est) = v.completar.as_ref() {
        if !est.items.is_empty() && activo && foco {
            pintar_completar(ui, &mapa, v, est, &texto_r, &cfg.fid, lh, cw, pad_x, pal);
        }
    }
    let _ = &painter;
    out
}

#[allow(clippy::too_many_arguments)]
fn pintar_rango(_p: &egui::Painter, mapa: &Mapa, a: usize, b: usize, fila0: usize, filas_vis: usize, y_de: &dyn Fn(usize) -> f32, x_de: &dyn Fn(usize) -> f32, lh: f32, cw: f32, mut f: impl FnMut(Rect)) {
    let (ra, ca) = mapa.fila_de(a);
    let (rb, cb) = mapa.fila_de(b);
    for r in ra.max(fila0)..=rb.min(fila0 + filas_vis) {
        if r >= mapa.n() {
            break;
        }
        let (l, s, e) = mapa.fila(r);
        let x0 = if r == ra { ca } else { 0 };
        let x1 = if r == rb {
            cb
        } else {
            let tab = mapa.d.tab_size;
            vcol_of(&mapa.d.rope, l, e, tab) - vcol_of(&mapa.d.rope, l, s, tab) + 1
        };
        if x1 <= x0 && r == rb && r != ra {
            continue;
        }
        let x1 = x1.max(x0);
        let w = ((x1 - x0) as f32 * cw).max(if r == rb && r == ra { 0.0 } else { cw * 0.5 });
        f(Rect::from_min_size(egui::pos2(x_de(x0), y_de(r)), egui::vec2(w, lh)));
    }
}

fn teclado(ui: &mut egui::Ui, v: &mut View, de: &mut DocEntry, cfg: &CfgEditor, filas_vis: usize, out: &mut SalidaEditor) {
    if cfg.abrir_completar && cfg.autocompletado {
        refrescar_completar(v, &de.doc, cfg);
    }
    let eventos = ui.input(|i| i.events.clone());
    let mut cambio = false;
    for ev in eventos {
        let d = &mut de.doc;
        match ev {
            egui::Event::Text(t) => {
                if t.chars().any(|c| c.is_control()) {
                    continue;
                }
                ops::type_text(d, &mut v.sels, &t, cfg.parejas);
                if (t == ">" || t == "/") && v.sels.v.iter().all(|s| s.is_empty()) {
                    if let Some((ins, cur)) = crate::completar::auto_cierre_etiqueta(d, v.sels.primary().head, &t) {
                        let mut eds = Vec::new();
                        for s in &v.sels.v {
                            eds.push(crate::buffer::Edit { start: s.head, end: s.head, text: ins.clone(), sel_anchor: cur, sel_head: cur });
                        }
                        d.apply(&mut v.sels, eds, crate::buffer::EditKind::Typing);
                    }
                }
                cambio = true;
                if cfg.autocompletado {
                    refrescar_completar(v, d, cfg);
                }
            }
            egui::Event::Paste(t) => {
                ops::paste(d, &mut v.sels, &t);
                cambio = true;
            }
            egui::Event::Copy => {
                let (t, _) = ops::copy_text(d, &v.sels);
                crate::util::copiar(ui.ctx(), &t);
            }
            egui::Event::Cut => {
                let t = ops::cut(d, &mut v.sels);
                crate::util::copiar(ui.ctx(), &t);
                cambio = true;
            }
            egui::Event::Key { key, pressed: true, modifiers: m, .. } => {
                let ctrl = m.ctrl || m.command;
                let mut movido = true;
                if ctrl && !m.shift && !m.alt && key == Key::Space && cfg.autocompletado {
                    refrescar_completar(v, d, cfg);
                    if v.completar.as_ref().is_some_and(|e| e.items.is_empty()) {
                        v.completar = None;
                    }
                    movido = false;
                    continue;
                }
                if v.completar.as_ref().is_some_and(|e| !e.items.is_empty()) {
                    match key {
                        Key::ArrowUp if !ctrl && !m.alt => {
                            v.completar.as_mut().unwrap().seleccionar(-1);
                            continue;
                        }
                        Key::ArrowDown if !ctrl && !m.alt => {
                            v.completar.as_mut().unwrap().seleccionar(1);
                            continue;
                        }
                        Key::Tab if !ctrl => {
                            aceptar_completar(v, d, cfg, out);
                            cambio = true;
                            movido = false;
                            continue;
                        }
                        Key::Enter if !m.alt && !ctrl => {
                            aceptar_completar(v, d, cfg, out);
                            cambio = true;
                            movido = false;
                            continue;
                        }
                        Key::Escape => {
                            v.completar = None;
                            movido = false;
                            continue;
                        }
                        _ => {}
                    }
                }
                match key {
                    Key::ArrowLeft => { v.completar = None; ops::move_left(d, &mut v.sels, m.shift, ctrl); }
                    Key::ArrowRight => { v.completar = None; ops::move_right(d, &mut v.sels, m.shift, ctrl); }
                    Key::ArrowUp if ctrl && !m.alt && !m.shift => {
                        v.scroll_y -= cfg.lh;
                        movido = false;
                    }
                    Key::ArrowDown if ctrl && !m.alt && !m.shift => {
                        v.scroll_y += cfg.lh;
                        movido = false;
                    }
                    Key::ArrowUp if !m.alt => ops::move_vert(d, &mut v.sels, m.shift, -1),
                    Key::ArrowDown if !m.alt => ops::move_vert(d, &mut v.sels, m.shift, 1),
                    Key::Home if ctrl => ops::move_doc(d, &mut v.sels, m.shift, false),
                    Key::End if ctrl => ops::move_doc(d, &mut v.sels, m.shift, true),
                    Key::Home => ops::move_home(d, &mut v.sels, m.shift),
                    Key::End => ops::move_end(d, &mut v.sels, m.shift),
                    Key::PageUp => {
                        ops::move_vert(d, &mut v.sels, m.shift, -(filas_vis as isize - 2));
                        v.scroll_y -= (filas_vis as f32 - 2.0) * cfg.lh;
                    }
                    Key::PageDown => {
                        ops::move_vert(d, &mut v.sels, m.shift, filas_vis as isize - 2);
                        v.scroll_y += (filas_vis as f32 - 2.0) * cfg.lh;
                    }
                    Key::Enter if !m.alt => {
                        if ctrl {
                            if m.shift {
                                for x in v.sels.v.iter_mut() {
                                    let l = d.line_of(x.head);
                                    *x = Sel::cursor(d.line_start(l));
                                }
                                v.sels.normalize();
                                let edits = v.sels.v.iter().map(|x| crate::buffer::Edit { start: x.head, end: x.head, text: "\n".into(), sel_anchor: 0, sel_head: 0 }).collect();
                                d.apply(&mut v.sels, edits, crate::buffer::EditKind::Other);
                            } else {
                                ops::move_end(d, &mut v.sels, false);
                                ops::newline(d, &mut v.sels);
                            }
                        } else {
                            ops::newline(d, &mut v.sels);
                        }
                        v.snippet = None;
                        cambio = true;
                        movido = false;
                    }
                    Key::Tab if !ctrl => {
                        movido = false;
                        // saltar al siguiente campo del snippet
                        if let Some(mut s) = v.snippet.take() {
                            let mut grupos = Vec::new();
                            for mut g in s.grupos.drain(..) {
                                d.transform(&mut g, s.rev);
                                grupos.push(g);
                            }
                            s.grupos = grupos;
                            s.rev = d.revision;
                            if m.shift {
                                if s.siguiente >= 2 {
                                    s.siguiente -= 1;
                                    v.sels = s.grupos[s.siguiente - 1].clone();
                                }
                                v.snippet = Some(s);
                            } else if s.siguiente < s.grupos.len() {
                                v.sels = s.grupos[s.siguiente].clone();
                                s.siguiente += 1;
                                if s.siguiente < s.grupos.len() {
                                    v.snippet = Some(s);
                                }
                            }
                            v.revelar = true;
                            continue;
                        }
                        if m.shift {
                            ops::outdent(d, &mut v.sels);
                            cambio = true;
                            continue;
                        }
                        // disparador de snippet antes del cursor
                        if v.sels.v.iter().all(|s| s.is_empty()) {
                            let p = v.sels.primary().head;
                            let (a, _) = ops::word_at(d, p);
                            let palabra = d.slice(a, p);
                            if !palabra.is_empty() {
                                if let Some(sn) = crate::snippets::buscar(cfg.snippets, &palabra, &d.syntax) {
                                    let ok = v.sels.v.iter().all(|s| s.head >= palabra.chars().count() && d.slice(s.head - palabra.chars().count(), s.head) == palabra);
                                    if ok {
                                        out.snippet = Some(sn.clone());
                                        break;
                                    }
                                }
                            }
                        }
                        ops::tab(d, &mut v.sels);
                        cambio = true;
                    }
                    Key::Backspace => {
                        ops::backspace(d, &mut v.sels, ctrl);
                        cambio = true;
                        movido = false;
                        if cfg.autocompletado && v.completar.is_some() {
                            refrescar_completar(v, d, cfg);
                        }
                    }
                    Key::Delete if !m.shift => {
                        ops::delete_forward(d, &mut v.sels, ctrl);
                        cambio = true;
                        movido = false;
                        if cfg.autocompletado && v.completar.is_some() {
                            refrescar_completar(v, d, cfg);
                        }
                    }
                    Key::Escape => {
                        movido = false;
                        out.escape = true;
                        if v.snippet.is_some() {
                            v.snippet = None;
                        } else if v.sels.v.len() > 1 {
                            let p = v.sels.primary();
                            v.sels.set_single(p);
                        } else {
                            let p = v.sels.primary();
                            v.sels.set_single(Sel::cursor(p.head));
                        }
                    }
                    _ => movido = false,
                }
                if movido {
                    d.break_undo();
                    v.revelar = true;
                }
            }
            _ => {}
        }
    }
    if cambio {
        v.revelar = true;
        v.rev_vista = de.doc.revision;
    }
}


fn sincronizar_plegado(de: &mut DocEntry) {
    let regs = regiones_plegado(de);
    crate::plegado::sincronizar(&mut de.plegados, &regs, de.doc.line_count());
}

fn regiones_plegado(de: &mut DocEntry) -> Vec<(usize, usize)> {
    if let Some((rev, ref sx, ref r)) = de.plegado_gen {
        if rev == de.doc.revision && *sx == de.doc.syntax {
            return r.clone();
        }
    }
    let r = crate::plegado::regiones(&de.doc);
    de.plegado_gen = Some((de.doc.revision, de.doc.syntax.clone(), r.clone()));
    r
}

fn filas_mapa(de: &DocEntry, ajuste: bool, cols: usize, plegado: bool) -> Option<Vec<(u32, u32)>> {
    let hay = plegado && !de.plegados.is_empty();
    if !ajuste && !hay {
        return None;
    }
    let mut f = if ajuste {
        de.filas.as_ref().map(|x| x.1.clone()).unwrap_or_else(|| calcular_filas(&de.doc, cols, de.doc.tab_size))
    } else {
        (0..de.doc.line_count()).map(|l| (l as u32, 0)).collect()
    };
    if hay {
        f.retain(|&(l, _)| !crate::plegado::linea_oculta(&de.plegados, l as usize));
    }
    Some(f)
}


fn refrescar_completar(v: &mut View, d: &crate::buffer::Document, cfg: &CfgEditor) {
    if !v.sels.v.iter().all(|s| s.is_empty()) {
        v.completar = None;
        return;
    }
    let pos = v.sels.primary().head;
    let mut refs: Vec<&str> = cfg.textos_abiertos.iter().map(|s| s.as_str()).collect();
    let t = d.text();
    if refs.is_empty() {
        refs.push(&t);
    }
    let est = crate::completar::sugerencias(d, pos, &refs, cfg.snippets, 30);
    if est.items.is_empty() {
        v.completar = None;
    } else {
        v.completar = Some(est);
    }
}

fn aceptar_completar(v: &mut View, d: &mut crate::buffer::Document, cfg: &CfgEditor, out: &mut SalidaEditor) {
    let Some(est) = v.completar.take() else { return };
    let Some(item) = est.actual().cloned() else { return };
    if let Some(sn) = item.snippet {
        out.snippet = Some(sn);
        out.completar_aceptado = true;
        return;
    }
    let eds = crate::completar::ediciones_aceptar(d, &v.sels, &est, &item);
    let edits: Vec<crate::buffer::Edit> = eds.into_iter().map(|(a, b, t)| crate::buffer::Edit::replace(a, b, t)).collect();
    if !edits.is_empty() {
        d.apply(&mut v.sels, edits, crate::buffer::EditKind::Other);
    }
    out.completar_aceptado = true;
    let _ = cfg;
}

fn pintar_completar(ui: &mut egui::Ui, mapa: &Mapa, v: &View, est: &crate::completar::Estado, texto_r: &Rect, fid: &FontId, lh: f32, cw: f32, pad_x: f32, pal: &super::estilo::Paleta) {
    let pos = v.sels.primary().head;
    let (r, vc) = mapa.fila_de(pos);
    let y_cursor = texto_r.top() + r as f32 * lh - v.scroll_y;
    let x = texto_r.left() + pad_x + vc as f32 * cw - v.scroll_x;
    let n = est.items.len().min(12);
    let fila_h = (lh * 1.05).max(18.0);
    let ancho = 340.0_f32.min(texto_r.width().max(160.0));
    let alto = n as f32 * fila_h + 6.0;
    let mut top = y_cursor + lh + 2.0;
    if top + alto > texto_r.bottom() && y_cursor - alto - 2.0 > texto_r.top() {
        top = y_cursor - alto - 2.0;
    }
    let mut left = x.max(texto_r.left());
    if left + ancho > texto_r.right() {
        left = (texto_r.right() - ancho).max(texto_r.left());
    }
    let rect = Rect::from_min_size(pos2(left, top), vec2(ancho, alto));
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, pal.panel);
    painter.rect_stroke(rect, 4.0, Stroke::new(1.0, pal.borde), egui::StrokeKind::Inside);
    let ini = if est.sel >= 12 { est.sel - 11 } else { 0 };
    for (i, it) in est.items.iter().enumerate().skip(ini).take(12) {
        let k = i - ini;
        let y = rect.top() + 3.0 + k as f32 * fila_h;
        let fila = Rect::from_min_size(pos2(rect.left() + 2.0, y), vec2(rect.width() - 4.0, fila_h));
        if i == est.sel {
            painter.rect_filled(fila, 3.0, pal.seleccion);
        }
        painter.text(pos2(fila.left() + 6.0, fila.center().y), egui::Align2::LEFT_CENTER, &it.etiqueta, fid.clone(), pal.texto);
        painter.text(pos2(fila.right() - 6.0, fila.center().y), egui::Align2::RIGHT_CENTER, &it.detalle, FontId::proportional((fid.size * 0.85).max(10.0)), pal.numeros);
    }
}

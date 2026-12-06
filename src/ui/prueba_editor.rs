//! Prueba de estrés del widget del editor sin ventana: miles de fotogramas con teclas,
//! textos, pegados y clics aleatorios (con y sin ajuste de línea). Ningún pánico permitido.
use super::editor::{self, CfgEditor};
use super::*;
use eframe::egui::{pos2, vec2, Event, Key, Modifiers, PointerButton, Rect};

struct Azar(u64);
impl Azar {
    fn n(&mut self, max: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % max.max(1) as u64) as usize
    }
}

const TEXTOS: &[&str] = &["a", "ñ", "{", "}", "(", "\"", "'", " ", "\t", "hola", "💡", "漢字", "<div>", "fn", "x", "é"];
const TECLAS: &[Key] = &[Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown, Key::Home, Key::End, Key::PageUp, Key::PageDown, Key::Backspace, Key::Delete, Key::Enter, Key::Tab, Key::Escape];

fn evento(az: &mut Azar, area: Rect) -> Vec<Event> {
    let mods = |az: &mut Azar| Modifiers { alt: az.n(8) == 0, ctrl: az.n(4) == 0, shift: az.n(3) == 0, mac_cmd: false, command: false };
    match az.n(10) {
        0..=3 => vec![Event::Text(TEXTOS[az.n(TEXTOS.len())].to_string())],
        4..=6 => {
            let key = TECLAS[az.n(TECLAS.len())];
            let mut m = mods(az);
            m.command = m.ctrl;
            vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: m }, Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers: m }]
        }
        7 => vec![match az.n(4) {
            0 => Event::Paste("uno\ndos\n\ttres ñ\n".into()),
            1 => Event::Paste("💡".into()),
            2 => Event::Cut,
            _ => Event::Copy,
        }],
        8 => {
            let p = pos2(area.left() + az.n(area.width() as usize) as f32, area.top() + az.n(area.height() as usize) as f32);
            let m = mods(az);
            vec![
                Event::PointerMoved(p),
                Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: m },
                Event::PointerMoved(p + vec2(az.n(200) as f32 - 100.0, az.n(200) as f32 - 100.0)),
                Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: m },
            ]
        }
        _ => vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Line, delta: vec2(0.0, az.n(20) as f32 - 10.0), modifiers: Modifiers::NONE, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown }],
    }
}

fn estresar(texto: &str, ajuste: bool, semilla: u64, fotogramas: usize) -> u64 {
    let ctx = egui::Context::default();
    let sx = crate::syntax::Sintaxis::new();
    let tema = crate::theme::adaptativo();
    let pal = Paleta::de(&tema);
    let tema_st = crate::syntax::tema_syntect(&tema);
    let snippets = crate::snippets::combinar(&[]);
    let mut doc = Document::new(texto);
    doc.syntax = "PHP".into();
    let mut hl = CacheResaltado::new();
    hl.sintaxis = doc.syntax.clone();
    let mut de = DocEntry { doc, hl, disco_mtime: None, filas: None, stats: None, plegados: vec![], plegado_gen: None };
    let mut v = View { doc: 1, sels: Selections::default(), rev_vista: 0, scroll_y: 0.0, scroll_x: 0.0, revelar: false, snippet: None, arrastre: None, scroll_linea_inicial: None, completar: None };
    let mut az = Azar(semilla);
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(700.0, 400.0));
    let id = egui::Id::new(("editor", 0));
    for f in 0..fotogramas {
        let mut raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 500.0))), ..Default::default() };
        raw.time = Some(f as f64 * 0.05);
        if f > 0 {
            for _ in 0..1 + az.n(3) {
                raw.events.extend(evento(&mut az, area));
            }
        }
        // a veces, deshacer/rehacer o un cambio desde «otra vista» del mismo documento
        match az.n(40) {
            0 => {
                de.doc.undo(&mut v.sels);
            }
            1 => {
                de.doc.redo(&mut v.sels);
            }
            2 => {
                let mut otra = Selections::single(Sel::cursor(az.n(de.doc.len() + 1)));
                crate::ops::type_text(&mut de.doc, &mut otra, "Z\n", false);
            }
            3 | 4 => crate::ops::select_all(&de.doc, &mut v.sels),
            5 => {
                crate::ops::add_next_occurrence(&de.doc, &mut v.sels);
            }
            6 => crate::ops::split_into_lines(&de.doc, &mut v.sels),
            _ => {}
        }
        let mut salida = ctx.run_ui(raw, |ui| {
            ctx.memory_mut(|m| m.request_focus(id));
            let fid = egui::FontId::monospace(14.0);
            let (cw, lh) = ui.ctx().fonts_mut(|f| (f.glyph_width(&fid, 'M'), f.row_height(&fid)));
            let cfg = CfgEditor { pal: &pal, fid, cw, lh: (lh * 1.25).round(), ajuste, minimapa: true, guias: true, linea_actual: true, parejas: true, sx: &sx, tema: &tema_st, tema_gen: 0, snippets: &snippets, coincidencias: &[], autocompletado: true, plegado: true, textos_abiertos: &[], abrir_completar: false };
            de.doc.transform(&mut v.sels, v.rev_vista);
            v.rev_vista = de.doc.revision;
            let _ = editor::editor(ui, area, id, &mut v, &mut de, &cfg, true);
        });
        salida.textures_delta.clear();
        // invariantes
        let n = de.doc.len();
        assert!(v.sels.v.iter().all(|s| s.anchor <= n && s.head <= n), "selección fuera del documento (fotograma {f})");
        assert!(!v.sels.v.is_empty());
    }
    de.doc.revision
}

/// Fallo real encontrado en la prueba de interfaz: seleccionar todo en «nuevo\n» y escribir
/// dejaba el minimapa leyendo una línea que ya no existía.
#[test]
fn seleccionar_todo_y_escribir_no_rompe_el_minimapa() {
    let ctx = egui::Context::default();
    let sx = crate::syntax::Sintaxis::new();
    let tema = crate::theme::adaptativo();
    let pal = Paleta::de(&tema);
    let tema_st = crate::syntax::tema_syntect(&tema);
    let mut de = DocEntry { doc: Document::new("nuevo\n"), hl: CacheResaltado::new(), disco_mtime: None, filas: None, stats: None, plegados: vec![], plegado_gen: None };
    let mut v = View { doc: 1, sels: Selections::default(), rev_vista: 0, scroll_y: 0.0, scroll_x: 0.0, revelar: false, snippet: None, arrastre: None, scroll_linea_inicial: None, completar: None };
    let id = egui::Id::new(("editor", 0));
    let ctrl = Modifiers { ctrl: true, command: true, ..Default::default() };
    let pasos: Vec<Vec<Event>> = vec![
        vec![],
        vec![Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: ctrl }],
        vec![Event::Text("pera".into())],
        vec![],
    ];
    for (f, ev) in pasos.into_iter().enumerate() {
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 500.0))), events: ev, time: Some(f as f64 * 0.1), ..Default::default() };
        let mut salida = ctx.run_ui(raw, |ui| {
            ctx.memory_mut(|m| m.request_focus(id));
            let fid = egui::FontId::monospace(14.0);
            let snippets = [];
            let cfg = CfgEditor { pal: &pal, fid, cw: 8.0, lh: 18.0, ajuste: false, minimapa: true, guias: true, linea_actual: true, parejas: true, sx: &sx, tema: &tema_st, tema_gen: 0, snippets: &snippets, coincidencias: &[], autocompletado: true, plegado: true, textos_abiertos: &[], abrir_completar: false };
            // Ctrl+A llega como comando global en la app; aquí se simula igual
            if ui.input(|i| i.events.iter().any(|e| matches!(e, Event::Key { key: Key::A, pressed: true, modifiers, .. } if modifiers.ctrl))) {
                crate::ops::select_all(&de.doc, &mut v.sels);
            }
            let _ = editor::editor(ui, Rect::from_min_size(pos2(0.0, 0.0), vec2(700.0, 400.0)), id, &mut v, &mut de, &cfg, true);
        });
        salida.textures_delta.clear();
    }
    assert_eq!(de.doc.text(), "pera");
}

#[test]
fn editor_estres_sin_ajuste() {
    for (i, t) in ["", "nuevo\n", "<?php\nfunction a() {\n\treturn 1;\n}\n", "x"].iter().enumerate() {
        let rev = estresar(t, false, 0x9E3779B97F4A7C15 ^ i as u64, 4000);
        assert!(rev > 300, "el teclado debe llegar al editor (revisión {rev})");
    }
}

#[test]
fn editor_estres_con_ajuste() {
    let largo = format!("{}\n{}\nfin", "palabra ".repeat(200), "ñandú💡\t漢字 ".repeat(80));
    for (i, t) in ["", "nuevo\n", largo.as_str()].iter().enumerate() {
        let rev = estresar(t, true, 0xD1B54A32D192ED03 ^ i as u64, 4000);
        assert!(rev > 300, "el teclado debe llegar al editor (revisión {rev})");
    }
}

/// Portapapeles del sistema: el editor pega lo que llega en Event::Paste (Ctrl+V, Mayús+Insert,
/// Editar → Pegar) normalizando CRLF/CR, reparte líneas entre cursores, y al copiar/cortar
/// entrega el texto a egui como OutputCommand::CopyText (que eframe pasa a arboard).
#[test]
fn portapapeles_del_sistema_en_el_editor() {
    let ctx = egui::Context::default();
    let sx = crate::syntax::Sintaxis::new();
    let tema = crate::theme::adaptativo();
    let pal = Paleta::de(&tema);
    let tema_st = crate::syntax::tema_syntect(&tema);
    let mut de = DocEntry { doc: Document::new("uno\ndos\ntres\n"), hl: CacheResaltado::new(), disco_mtime: None, filas: None, stats: None, plegados: vec![], plegado_gen: None };
    let mut v = View { doc: 1, sels: Selections::default(), rev_vista: 0, scroll_y: 0.0, scroll_x: 0.0, revelar: false, snippet: None, arrastre: None, scroll_linea_inicial: None, completar: None };
    let id = egui::Id::new(("editor", 0));
    let mut fotograma = |ev: Vec<Event>, de: &mut DocEntry, v: &mut View, f: usize| -> Vec<String> {
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 500.0))), events: ev, time: Some(f as f64 * 0.1), ..Default::default() };
        let salida = ctx.run_ui(raw, |ui| {
            ctx.memory_mut(|m| m.request_focus(id));
            let fid = egui::FontId::monospace(14.0);
            let snippets = [];
            let cfg = CfgEditor { pal: &pal, fid, cw: 8.0, lh: 18.0, ajuste: false, minimapa: true, guias: true, linea_actual: true, parejas: true, sx: &sx, tema: &tema_st, tema_gen: 0, snippets: &snippets, coincidencias: &[], autocompletado: true, plegado: true, textos_abiertos: &[], abrir_completar: false };
            de.doc.transform(&mut v.sels, v.rev_vista);
            v.rev_vista = de.doc.revision;
            let _ = editor::editor(ui, Rect::from_min_size(pos2(0.0, 0.0), vec2(700.0, 400.0)), id, v, de, &cfg, true);
        });
        let mut salida = salida;
        salida.textures_delta.clear();
        salida.platform_output.commands.iter().filter_map(|c| if let egui::OutputCommand::CopyText(t) = c { Some(t.clone()) } else { None }).collect()
    };
    fotograma(vec![], &mut de, &mut v, 0);
    // 1) pegar texto de otro programa (Windows: CRLF) en un cursor
    v.sels = Selections::single(Sel::cursor(0));
    fotograma(vec![Event::Paste("de fuera\r\nlínea 2\r\n".into())], &mut de, &mut v, 1);
    assert_eq!(de.doc.text(), "de fuera\nlínea 2\nuno\ndos\ntres\n");
    // 2) CR suelto (Mac antiguo)
    v.sels = Selections::single(Sel::cursor(0));
    fotograma(vec![Event::Paste("a\rb\r".into())], &mut de, &mut v, 2);
    assert!(de.doc.text().starts_with("a\nb\nde fuera"), "{:?}", de.doc.text());
    // 3) multicursor: tantas líneas como cursores → una por cursor
    de.doc = Document::new("x\ny\nz\n");
    v.rev_vista = de.doc.revision;
    v.sels = Selections { v: vec![Sel::cursor(0), Sel::cursor(2), Sel::cursor(4)], primary: 0 };
    fotograma(vec![Event::Paste("1\r\n2\r\n3\r\n".into())], &mut de, &mut v, 3);
    assert_eq!(de.doc.text(), "1x\n2y\n3z\n");
    // 4) copiar: dos selecciones → texto al portapapeles del sistema (LF aquí, CRLF en Windows)
    v.sels = Selections { v: vec![Sel::new(0, 2), Sel::new(3, 5)], primary: 0 };
    let copiado = fotograma(vec![Event::Copy], &mut de, &mut v, 4);
    let nl = if cfg!(windows) { "\r\n" } else { "\n" };
    assert_eq!(copiado, vec![format!("1x{nl}2y")]);
    // 5) cortar: sale al portapapeles y desaparece del documento
    v.sels = Selections::single(Sel::new(6, 8));
    let cortado = fotograma(vec![Event::Cut], &mut de, &mut v, 5);
    assert_eq!(cortado, vec!["3z".to_string()]);
    assert_eq!(de.doc.text(), "1x\n2y\n\n");
}

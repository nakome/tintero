//! Selector de temas: lo elegido se guarda en ajustes.json y se mantiene al reabrir el
//! selector y al reabrir Tintero; la previsualización con flechas nunca se guarda.
//! Fallo real (informe de usuario): al reabrir «UI: Seleccionar tema» la lista empezaba en
//! «Auto» y lo previsualizaba al instante, así que el tema oscuro elegido «desaparecía».
use super::*;
use eframe::egui::{pos2, vec2, Event, Key, Modifiers, Rect};

struct T {
    _dir: tempfile::TempDir,
    datos: PathBuf,
    ctx: egui::Context,
    app: App,
    f: usize,
}

impl T {
    fn nueva() -> T {
        let dir = tempfile::tempdir().unwrap();
        let datos = dir.path().join("datos");
        let ctx = egui::Context::default();
        let app = App::crear(&ctx, datos.clone(), vec![]);
        T { _dir: dir, datos, ctx, app, f: 0 }
    }
    fn reabrir_tintero(&mut self) {
        self.app = App::crear(&self.ctx, self.datos.clone(), vec![]);
    }
    /// Un fotograma de la paleta con estas teclas.
    fn fotograma(&mut self, teclas: &[Key]) {
        let events = teclas.iter().flat_map(|&k| [Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }, Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }]).collect();
        self.f += 1;
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 700.0))), events, time: Some(self.f as f64 * 0.1), ..Default::default() };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(raw, |ui| app.paleta_ui(ui.ctx()));
        out.textures_delta.clear();
    }
    fn guardado(&self) -> String {
        let a: Ajustes = config::leer_json(&self.datos.join("ajustes.json")).unwrap();
        a.tema
    }
    fn mostrado(&self) -> String {
        self.app.tema.nombre.clone()
    }
    fn abrir_selector(&mut self) {
        let ctx = self.ctx.clone();
        self.app.ejecutar(&ctx, "tema.seleccionar");
        self.fotograma(&[]);
        self.fotograma(&[]);
    }
}

#[test]
fn tema_elegido_se_mantiene_al_reabrir_selector_y_tintero() {
    let mut t = T::nueva();
    // Windows en modo claro: «Auto» sería «Claro»
    t.app.tema_oscuro_sistema = Some(false);
    let ctx = t.ctx.clone();
    t.app.aplicar_tema(&ctx);
    assert_eq!(t.mostrado(), "Claro");
    // elegir un tema oscuro con el selector: abrir, bajar hasta «Oscuro por defecto», Intro
    t.abrir_selector();
    assert_eq!(t.mostrado(), "Claro", "abrir el selector no cambia el tema");
    let lista = t.app.elementos_paleta(&ModoPaleta::Temas);
    let destino = lista.iter().position(|e| e.0 == "Oscuro por defecto").unwrap();
    let actual = t.app.paleta.as_ref().unwrap().sel;
    assert_eq!(lista[actual].0, "Auto");
    for _ in actual..destino {
        t.fotograma(&[Key::ArrowDown]);
    }
    assert_eq!(t.mostrado(), "Oscuro por defecto", "previsualización");
    assert_eq!(t.guardado(), "Auto", "la previsualización no se guarda");
    t.fotograma(&[Key::Enter]);
    assert!(t.app.paleta.is_none());
    assert_eq!(t.guardado(), "Oscuro por defecto");
    assert_eq!(t.mostrado(), "Oscuro por defecto");
    // reabrir el selector: empieza en el tema elegido y no lo cambia (el fallo del informe)
    t.abrir_selector();
    let sel = t.app.paleta.as_ref().unwrap().sel;
    assert_eq!(t.app.elementos_paleta(&ModoPaleta::Temas)[sel].0, "Oscuro por defecto");
    assert_eq!(t.mostrado(), "Oscuro por defecto");
    t.fotograma(&[Key::Escape]);
    assert_eq!(t.mostrado(), "Oscuro por defecto");
    assert_eq!(t.guardado(), "Oscuro por defecto");
    // reabrir Tintero
    t.reabrir_tintero();
    t.app.tema_oscuro_sistema = Some(false);
    let ctx = t.ctx.clone();
    t.app.aplicar_tema(&ctx);
    assert_eq!(t.app.ajustes.tema, "Oscuro por defecto");
    assert_eq!(t.mostrado(), "Oscuro por defecto");
    assert!(t.app.tema.oscuro && t.ctx.global_style().visuals.dark_mode && t.app.pal.panel.r() < 90, "colores oscuros aplicados");
}

#[test]
fn previsualizar_y_cancelar_no_guarda_nada() {
    let mut t = T::nueva();
    let ctx = t.ctx.clone();
    t.app.ejecutar(&ctx, "tema:Medianoche");
    assert_eq!(t.guardado(), "Medianoche");
    t.abrir_selector();
    t.fotograma(&[Key::ArrowUp]);
    let previsto = t.mostrado();
    assert_ne!(previsto, "Medianoche");
    // otro cambio de ajustes mientras se previsualiza no guarda el tema previsualizado
    t.app.ejecutar(&ctx, "ver.minimapa");
    assert_eq!(t.guardado(), "Medianoche");
    // Esc: vuelve al guardado
    t.fotograma(&[Key::Escape]);
    assert_eq!(t.mostrado(), "Medianoche");
    // cerrar el selector abriendo otra paleta también quita la previsualización
    t.abrir_selector();
    t.fotograma(&[Key::ArrowUp]);
    assert_ne!(t.mostrado(), "Medianoche");
    t.app.abrir_paleta(ModoPaleta::Comandos, "");
    let app = &mut t.app;
    let mut out = t.ctx.run_ui(egui::RawInput::default(), |ui| { let c = ui.ctx().clone(); app.frame(&c, ui) });
    out.textures_delta.clear();
    assert_eq!(t.mostrado(), "Medianoche");
    t.reabrir_tintero();
    assert_eq!(t.mostrado(), "Medianoche");
}

/// Fallo real (Windows en modo claro): con un tema oscuro guardado, al reabrir Tintero el
/// primer fotograma informa de que el sistema es claro y egui cambiaba solo a su estilo
/// claro por defecto. El menú «Archivo» salía con colores que no eran del tema.
#[test]
fn tema_oscuro_guardado_con_windows_claro_tras_reiniciar() {
    for (tema, sistema) in [("Adaptativo", egui::Theme::Light), ("Oscuro por defecto", egui::Theme::Light), ("Medianoche", egui::Theme::Light), ("Sandbox", egui::Theme::Light), ("Claro", egui::Theme::Dark), ("Adaptativo", egui::Theme::Dark)] {
        let mut t = T::nueva();
        let ctx = t.ctx.clone();
        t.app.ejecutar(&ctx, &format!("tema:{tema}"));
        // «cerrar y abrir»: contexto nuevo, como al arrancar el programa
        t.ctx = egui::Context::default();
        t.reabrir_tintero();
        let oscuro = t.app.tema.oscuro;
        let panel = t.app.pal.panel;
        let mut pos_archivo = None;
        for f in 0..4 {
            let mut raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 700.0))), time: Some(f as f64 * 0.1), system_theme: Some(sistema), ..Default::default() };
            if f == 2 {
                // clic en «Archivo»
                let p = pos_archivo.unwrap_or(pos2(20.0, 10.0));
                raw.events = vec![Event::PointerMoved(p), Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }, Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }];
            }
            let app = &mut t.app;
            let mut out = t.ctx.run_ui(raw, |ui| {
                let c = ui.ctx().clone();
                app.frame(&c, ui);
            });
            out.textures_delta.clear();
            if pos_archivo.is_none() {
                pos_archivo = Some(pos2(20.0, 10.0));
            }
        }
        let v = t.ctx.global_style().visuals.clone();
        assert_eq!(v.dark_mode, oscuro, "{tema} con sistema {sistema:?}: el estilo de egui debe seguir al tema de Tintero");
        assert_eq!(v.window_fill, panel, "{tema} con sistema {sistema:?}: fondo de los menús");
        assert_eq!(t.app.tema.nombre, tema);
        assert!(egui::Popup::is_any_open(&t.ctx), "{tema}: el menú Archivo debe quedar abierto");
    }
}

/// «Auto» sigue al sistema aunque Tintero fije el modo de egui, también si cambia en marcha.
#[test]
fn auto_sigue_al_sistema() {
    let mut t = T::nueva();
    let ctx = t.ctx.clone();
    t.app.ejecutar(&ctx, "tema:Auto");
    for (f, (sistema, esperado, oscuro)) in [(egui::Theme::Light, "Claro", false), (egui::Theme::Light, "Claro", false), (egui::Theme::Dark, "Adaptativo", true), (egui::Theme::Dark, "Adaptativo", true), (egui::Theme::Light, "Claro", false), (egui::Theme::Light, "Claro", false)].into_iter().enumerate() {
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 700.0))), time: Some(f as f64 * 0.1), system_theme: Some(sistema), ..Default::default() };
        let app = &mut t.app;
        let mut out = t.ctx.run_ui(raw, |ui| {
            let c = ui.ctx().clone();
            app.frame(&c, ui);
        });
        out.textures_delta.clear();
        if f % 2 == 1 {
            assert_eq!(t.app.tema.nombre, esperado);
            assert_eq!(t.ctx.global_style().visuals.dark_mode, oscuro);
        }
    }
}

/// Un tema claro incompleto (como Aurora, sin "fondo_panel") debe completar con colores claros.
#[test]
fn tema_claro_incompleto_completa_con_claro() {
    let t = crate::theme::Tema::desde_json(r##"{"nombre":"X","oscuro":false,"ui":{"fondo_editor":"#ffffff"}}"##).unwrap();
    assert_eq!(t.ui.fondo_panel, crate::theme::claro().ui.fondo_panel);
    assert_eq!(t.ui.fondo_editor, "#ffffff");
    assert_eq!(t.sintaxis.cadena, crate::theme::claro().sintaxis.cadena);
    let o = crate::theme::Tema::desde_json(r##"{"nombre":"Y","ui":{"cursor":"#ff0000"}}"##).unwrap();
    assert!(o.oscuro);
    assert_eq!(o.ui.fondo_panel, crate::theme::adaptativo().ui.fondo_panel);
    let aurora = crate::theme::Tema::desde_json(include_str!("../../ejemplos/tema-aurora.json")).unwrap();
    assert!(!aurora.oscuro);
    let lum = |c: &str| { let x = crate::theme::parse_color(c).unwrap(); x[0] as u32 + x[1] as u32 + x[2] as u32 };
    assert!(lum(&aurora.ui.fondo_panel) > 500, "panel de Aurora claro: {}", aurora.ui.fondo_panel);
}

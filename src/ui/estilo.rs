//! Colores del tema activo convertidos a egui, fuentes y estilo de la interfaz.
use crate::theme::{parse_color, Tema};
use eframe::egui::{self, Color32};
use std::sync::Arc;

#[derive(Clone)]
pub struct Paleta {
    pub fondo: Color32,
    pub texto: Color32,
    pub cursor: Color32,
    pub seleccion: Color32,
    pub borde_seleccion: Color32,
    pub linea_actual: Color32,
    pub numeros: Color32,
    pub numero_actual: Color32,
    pub fondo_numero_actual: Color32,
    pub lateral: Color32,
    pub texto_lateral: Color32,
    pub pestanas: Color32,
    pub pestana_activa: Color32,
    pub texto_pestana: Color32,
    pub texto_pestana_activa: Color32,
    pub estado: Color32,
    pub texto_estado: Color32,
    pub panel: Color32,
    pub borde: Color32,
    pub acento: Color32,
    pub minimapa_vista: Color32,
    pub guias: Color32,
    pub coincidencia: Color32,
    pub git_mod: Color32,
    pub git_otro: Color32,
    pub fondo_terminal: Color32,
    pub texto_terminal: Color32,
    pub oscuro: bool,
}

pub fn c(s: &str) -> Color32 {
    let v = parse_color(s).unwrap_or([255, 0, 255, 255]);
    Color32::from_rgba_unmultiplied(v[0], v[1], v[2], v[3])
}

pub fn rgba(v: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(v[0], v[1], v[2], v[3])
}

impl Paleta {
    pub fn de(t: &Tema) -> Self {
        let u = &t.ui;
        Paleta {
            fondo: c(&u.fondo_editor),
            texto: c(&u.texto),
            cursor: c(&u.cursor),
            seleccion: c(&u.seleccion),
            borde_seleccion: c(&u.borde_seleccion),
            linea_actual: c(&u.linea_actual),
            numeros: c(&u.numeros),
            numero_actual: c(&u.numero_actual),
            fondo_numero_actual: c(&u.fondo_numero_actual),
            lateral: c(&u.fondo_barra_lateral),
            texto_lateral: c(&u.texto_barra_lateral),
            pestanas: c(&u.fondo_pestanas),
            pestana_activa: c(&u.pestana_activa),
            texto_pestana: c(&u.texto_pestana),
            texto_pestana_activa: c(&u.texto_pestana_activa),
            estado: c(&u.fondo_barra_estado),
            texto_estado: c(&u.texto_barra_estado),
            panel: c(&u.fondo_panel),
            borde: c(&u.borde),
            acento: c(&u.acento),
            minimapa_vista: c(&u.minimapa_vista),
            guias: c(&u.guias_sangria),
            coincidencia: c(&u.coincidencia),
            git_mod: c(&u.git_modificado),
            git_otro: c(&u.git_otro),
            fondo_terminal: c(&u.fondo_terminal),
            texto_terminal: c(&u.texto_terminal),
            oscuro: t.oscuro,
        }
    }
}

pub fn aplicar_visuals(ctx: &egui::Context, p: &Paleta) {
    let mut v = if p.oscuro { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.panel;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.fondo;
    v.faint_bg_color = p.linea_actual;
    v.override_text_color = Some(p.texto_lateral);
    v.selection.bg_fill = p.seleccion;
    v.selection.stroke = egui::Stroke::new(1.0, p.texto);
    v.hyperlink_color = p.acento;
    v.window_stroke = egui::Stroke::new(1.0, p.borde);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, p.borde);
    v.widgets.noninteractive.bg_fill = p.panel;
    v.widgets.inactive.weak_bg_fill = p.pestanas;
    v.widgets.inactive.bg_fill = p.pestanas;
    v.widgets.hovered.weak_bg_fill = p.linea_actual;
    v.widgets.hovered.bg_fill = p.linea_actual;
    v.widgets.active.weak_bg_fill = p.seleccion;
    v.widgets.open.weak_bg_fill = p.seleccion;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = 3.into();
    }
    v.window_corner_radius = 6.into();
    v.menu_corner_radius = 5.into();
    v.popup_shadow = egui::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(90) };
    // egui guarda un estilo para el modo claro y otro para el oscuro, y por defecto cambia
    // solo al del sistema. Si solo se cambiaba el estilo «actual», al arrancar con Windows en
    // modo claro y un tema oscuro guardado, egui pasaba en el primer fotograma a su estilo
    // claro sin personalizar (menús de otro color). Se fija el modo según el tema de Tintero
    // y se ponen los mismos colores en los dos estilos.
    ctx.set_theme(if p.oscuro { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|s| s.visuals = v.clone());
}

/// Fuentes: monoespaciada del editor (Consolas en Windows si existe) y Segoe UI para la interfaz.
pub fn fuentes(ctx: &egui::Context, fuente_editor: &str) {
    let mut f = egui::FontDefinitions::default();
    let win = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    let fdir = std::path::Path::new(&win).join("Fonts");
    let mono_archivo = match fuente_editor.to_lowercase().as_str() {
        "cascadia mono" | "cascadia" => "CascadiaMono.ttf",
        "cascadia code" => "CascadiaCode.ttf",
        "courier new" | "courier" => "cour.ttf",
        "lucida console" => "lucon.ttf",
        _ => "consola.ttf",
    };
    let mut cargar = |nombre: &str, archivo: &str| -> bool {
        if let Ok(b) = std::fs::read(fdir.join(archivo)) {
            f.font_data.insert(nombre.into(), Arc::new(egui::FontData::from_owned(b)));
            true
        } else {
            false
        }
    };
    let mono = cargar("mono", mono_archivo) || cargar("mono", "consola.ttf");
    let ui = cargar("segoe", "segoeui.ttf");
    let sim = cargar("simbolos", "seguisym.ttf");
    if mono {
        f.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "mono".into());
    }
    if ui {
        f.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "segoe".into());
    }
    if sim {
        f.families.entry(egui::FontFamily::Proportional).or_default().push("simbolos".into());
        f.families.entry(egui::FontFamily::Monospace).or_default().push("simbolos".into());
    }
    ctx.set_fonts(f);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.button_padding = egui::vec2(8.0, 3.0);
        s.spacing.menu_margin = egui::Margin::same(6);
        s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.5));
        s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.5));
        s.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(11.5));
        s.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(13.0));
        s.interaction.tooltip_delay = 0.35;
    });
}

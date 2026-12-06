//! Menú, grupos con pestañas, barra de estado, búsqueda, paleta y diálogos.
use super::editor::{self, CfgEditor};
use super::*;
use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Rect, RichText, Sense, Stroke};

const ALTO_PESTANAS: f32 = 30.0;

pub fn item(ui: &mut egui::Ui, t: &str, atajo: &str) -> bool {
    let r = ui.add(egui::Button::new(t).shortcut_text(atajo));
    if r.clicked() {
        ui.close();
        true
    } else {
        false
    }
}

pub fn check(ui: &mut egui::Ui, on: bool, t: &str) -> bool {
    // la marca se dibuja a mano: no depende de que la fuente tenga «✔»
    let r = ui.add(egui::Button::new(format!("      {t}")));
    if on {
        let c = pos2(r.rect.left() + 12.0, r.rect.center().y);
        let col = ui.visuals().text_color();
        let st = Stroke::new(1.6, col);
        ui.painter().line_segment([c + vec2(-4.0, 0.0), c + vec2(-1.0, 3.5)], st);
        ui.painter().line_segment([c + vec2(-1.0, 3.5), c + vec2(5.0, -4.0)], st);
    }
    if r.clicked() {
        ui.close();
        true
    } else {
        false
    }
}

/// Grupos de sintaxis como los submenús de Sublime.
const GRUPOS_SINTAXIS: &[(&str, &[&str])] = &[
    ("ASP", &["ASP", "HTML (ASP)"]),
    ("C++", &["C", "C++", "Objective-C", "Objective-C++"]),
    ("HTML", &["HTML", "HTML (Erlang)", "HTML (Tcl)"]),
    ("Java", &["Java", "Java Properties", "Java Server Page (JSP)", "JavaDoc"]),
    ("JavaScript", &["JavaScript", "JSON", "JavaScript (Babel)", "Regular Expressions (Javascript)", "TypeScript", "TypeScriptReact", "JSX"]),
    ("LaTeX", &["LaTeX", "LaTeX Log", "TeX", "BibTeX"]),
    ("Markdown", &["Markdown", "MultiMarkdown"]),
    ("PHP", &["PHP", "PHP Source"]),
    ("Python", &["Python", "Regular Expressions (Python)"]),
    ("Rails", &["Ruby on Rails", "HTML (Rails)", "JavaScript (Rails)", "SQL (Rails)", "Ruby Haml"]),
    ("ShellScript", &["Bourne Again Shell (bash)", "Shell-Unix-Generic", "commands-builtin-shell-bash", "Fish", "PowerShell"]),
    ("Haskell", &["Haskell", "Literate Haskell"]),
];

pub enum AccionPestana {
    Activar(usize),
    Anterior,
    Siguiente,
    Nueva,
    Cerrar(ViewId),
    CerrarOtras(ViewId),
    CerrarDerecha(usize),
    MoverA(ViewId, usize),
    Clonar(ViewId),
}

pub fn icono_rama(p: &egui::Painter, r: Rect, col: Color32) {
    let st = Stroke::new(1.3, col);
    let x0 = r.left() + 3.5;
    let x1 = r.right() - 2.5;
    let top = r.top() + 3.0;
    let bot = r.bottom() - 3.0;
    p.line_segment([pos2(x0, top + 2.0), pos2(x0, bot - 2.0)], st);
    p.circle_stroke(pos2(x0, top + 1.0), 1.8, st);
    p.circle_stroke(pos2(x0, bot - 1.0), 1.8, st);
    p.circle_stroke(pos2(x1, top + 3.0), 1.8, st);
    p.add(egui::Shape::line(vec![pos2(x1, top + 5.0), pos2(x1, top + 7.0), pos2(x0 + 1.0, bot - 4.0)], st));
}

impl App {
    pub fn menu_superior(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut cmd: Option<String> = None;
        egui::Panel::top("menu").frame(egui::Frame::new().fill(self.pal.pestanas).inner_margin(egui::Margin::symmetric(6, 2))).show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("Archivo", |ui| {
                    for (t, c, a) in [("Nuevo archivo", "archivo.nuevo", "Ctrl+N"), ("Abrir archivo…", "archivo.abrir", "Ctrl+O"), ("Abrir carpeta…", "archivo.abrir_carpeta", "")] {
                        if item(ui, t, a) { cmd = Some(c.into()) }
                    }
                    ui.menu_button("Abrir reciente", |ui| {
                        let rec = self.recientes.clone();
                        if rec.is_empty() {
                            ui.label("(vacío)");
                        }
                        for r in rec {
                            if ui.button(&r).clicked() {
                                cmd = Some(format!("abrir:{r}"));
                                ui.close();
                            }
                        }
                    });
                    ui.separator();
                    for (t, c, a) in [("Guardar", "archivo.guardar", "Ctrl+S"), ("Guardar como…", "archivo.guardar_como", "Ctrl+Mayús+S"), ("Guardar todo", "archivo.guardar_todo", "")] {
                        if item(ui, t, a) { cmd = Some(c.into()) }
                    }
                    ui.separator();
                    for (t, c, a) in [("Reabrir pestaña cerrada", "archivo.reabrir", "Ctrl+Mayús+T"), ("Cerrar pestaña", "archivo.cerrar", "Ctrl+W"), ("Cerrar todas", "archivo.cerrar_todo", "")] {
                        if item(ui, t, a) { cmd = Some(c.into()) }
                    }
                    ui.separator();
                    if item(ui, "Salir", "") { cmd = Some("archivo.salir".into()) }
                });
                ui.menu_button("Editar", |ui| {
                    for (t, c, a) in [("Deshacer", "editar.deshacer", "Ctrl+Z"), ("Rehacer", "editar.rehacer", "Ctrl+Y")] {
                        if item(ui, t, a) { cmd = Some(c.into()) }
                    }
                    ui.separator();
                    for (t, c, a) in [("Cortar", "editar.cortar", "Ctrl+X"), ("Copiar", "editar.copiar", "Ctrl+C"), ("Pegar", "editar.pegar", "Ctrl+V")] {
                        if item(ui, t, a) { cmd = Some(c.into()) }
                    }
                    ui.separator();
                    ui.menu_button("Línea", |ui| {
                        for (t, c, a) in [("Indentar", "editar.indentar", "Ctrl+]"), ("Desindentar", "editar.desindentar", "Ctrl+["), ("Subir", "editar.subir_linea", "Ctrl+Mayús+↑"), ("Bajar", "editar.bajar_linea", "Ctrl+Mayús+↓"), ("Duplicar", "editar.duplicar", "Ctrl+Mayús+D"), ("Borrar", "editar.borrar_linea", "Ctrl+Mayús+K")] {
                            if item(ui, t, a) { cmd = Some(c.into()) }
                        }
                    });
                    if item(ui, "Comentar/descomentar", "Ctrl+/") { cmd = Some("editar.comentar".into()) }
                    ui.menu_button("Mayúsculas/minúsculas", |ui| {
                        if item(ui, "MAYÚSCULAS", "Ctrl+K, Ctrl+U") { cmd = Some("editar.mayusculas".into()) }
                        if item(ui, "minúsculas", "Ctrl+K, Ctrl+L") { cmd = Some("editar.minusculas".into()) }
                    });
                    ui.separator();
                    if item(ui, "Formatear código", "Alt+Mayús+F") { cmd = Some("editar.formatear".into()) }
                    ui.separator();
                    if item(ui, "Autocompletar", "Ctrl+Espacio") { cmd = Some("editar.completar".into()) }
                    ui.menu_button("Plegado", |ui| {
                        for (t, c, a) in [
                            ("Plegar", "editar.plegar", "Ctrl+Mayús+[  o  Ctrl+Mayús+,"),
                            ("Desplegar", "editar.desplegar", "Ctrl+Mayús+]  o  Ctrl+Mayús+."),
                            ("Plegar todo", "editar.plegar_todo", "Ctrl+K, Ctrl+0"),
                            ("Desplegar todo", "editar.desplegar_todo", "Ctrl+K, Ctrl+J"),
                        ] {
                            if item(ui, t, a) { cmd = Some(c.into()) }
                        }
                    });
                });
                ui.menu_button("Selección", |ui| {
                    for (t, c, a) in [
                        ("Seleccionar todo", "seleccion.todo", "Ctrl+A"),
                        ("Ampliar a línea", "seleccion.linea", "Ctrl+L"),
                        ("Añadir siguiente aparición", "seleccion.siguiente", "Ctrl+D"),
                        ("Todas las apariciones", "seleccion.todas", "Alt+F3"),
                        ("Dividir en líneas", "seleccion.dividir", "Ctrl+Mayús+L"),
                        ("Añadir cursor arriba", "seleccion.cursor_arriba", "Ctrl+Alt+↑"),
                        ("Añadir cursor abajo", "seleccion.cursor_abajo", "Ctrl+Alt+↓"),
                    ] {
                        if item(ui, t, a) { cmd = Some(c.into()) }
                    }
                });
                ui.menu_button("Buscar", |ui| {
                    for (t, c, a) in [("Buscar…", "buscar.buscar", "Ctrl+F"), ("Reemplazar…", "buscar.reemplazar", "Ctrl+H"), ("Siguiente", "buscar.siguiente", "F3"), ("Anterior", "buscar.anterior", "Mayús+F3"), ("Ir a línea…", "buscar.ir_linea", "Ctrl+G"), ("Ir a archivo…", "buscar.ir_archivo", "Ctrl+P")] {
                        if item(ui, t, a) { cmd = Some(c.into()) }
                    }
                });
                ui.menu_button("Ver", |ui| {
                    if check(ui, self.barra_lateral, "Barra lateral  (Ctrl+K, Ctrl+B)") { cmd = Some("ver.barra_lateral".into()) }
                    if check(ui, self.terminal_visible, "Terminal  (Ctrl+`)") { cmd = Some("ver.terminal".into()) }
                    if check(ui, self.ajustes.minimapa, "Minimapa") { cmd = Some("ver.minimapa".into()) }
                    if check(ui, self.ajustes.ajuste_linea, "Ajuste de línea  (Alt+Z)") { cmd = Some("ver.ajuste_linea".into()) }
                    if check(ui, self.vista_previa, "Vista previa HTML y Markdown  (Ctrl+Mayús+V)") { cmd = Some("ver.vista_previa".into()) }
                    if item(ui, "Abrir la vista previa en el navegador", "") { cmd = Some("ver.abrir_navegador".into()) }
                    if check(ui, self.ajustes.autocompletado, "Autocompletado") { cmd = Some("ver.autocompletado".into()) }
                    ui.separator();
                    ui.menu_button("Disposición", |ui| {
                        for (t, d, a) in [
                            ("Única", Disposicion::Unica, "Alt+Mayús+1"),
                            ("Columnas: 2", Disposicion::Columnas(2), "Alt+Mayús+2"),
                            ("Columnas: 3", Disposicion::Columnas(3), "Alt+Mayús+3"),
                            ("Columnas: 4", Disposicion::Columnas(4), "Alt+Mayús+4"),
                            ("Filas: 2", Disposicion::Filas(2), "Alt+Mayús+8"),
                            ("Filas: 3", Disposicion::Filas(3), "Alt+Mayús+9"),
                            ("Rejilla: 4", Disposicion::Rejilla4, "Alt+Mayús+5"),
                        ] {
                            let marca = if self.disposicion == d { "• " } else { "   " };
                            if ui.add(egui::Button::new(format!("{marca}{t}")).shortcut_text(a)).clicked() {
                                cmd = Some(format!("ver.layout.{}", d.id()));
                                ui.close();
                            }
                        }
                    });
                    ui.menu_button("Sintaxis", |ui| {
                        if let Some(c) = self.menu_sintaxis(ui) {
                            cmd = Some(c);
                        }
                    });
                    ui.menu_button("Indentación", |ui| {
                        if let Some(c) = self.menu_indentacion(ui) {
                            cmd = Some(c);
                        }
                    });
                    ui.separator();
                    for (t, c, a) in [("Aumentar letra", "ver.zoom_mas", "Ctrl++"), ("Reducir letra", "ver.zoom_menos", "Ctrl+-"), ("Pantalla completa", "ver.pantalla_completa", "F11")] {
                        if item(ui, t, a) { cmd = Some(c.into()) }
                    }
                });
                ui.menu_button("Herramientas", |ui| {
                    if item(ui, "Paleta de comandos…", "Ctrl+Mayús+P") { cmd = Some("paleta".into()) }
                    if item(ui, "Snippets…", "") { cmd = Some("paleta:Snippet: ".into()) }
                    if item(ui, "Gestor de temas y plugins…", "") { cmd = Some("gestor.abrir".into()) }
                    ui.menu_button("Plugins", |ui| {
                        for (pi, p) in self.plugins.iter().enumerate() {
                            ui.menu_button(&p.manifiesto.nombre, |ui| {
                                for (ci, c) in p.comandos.iter().enumerate() {
                                    let at = c.atajo.as_deref().unwrap_or("");
                                    if ui.add(egui::Button::new(&c.titulo).shortcut_text(at)).clicked() {
                                        cmd = Some(format!("plugin:{pi}:{ci}"));
                                        ui.close();
                                    }
                                }
                            });
                        }
                        ui.separator();
                        for (t, c) in [("Gestor de temas y plugins…", "gestor.abrir"), ("Crear plugin nuevo…", "plugins.nuevo"), ("Recargar plugins", "plugins.recargar"), ("Registro de plugins", "plugins.registro")] {
                            if item(ui, t, "") { cmd = Some(c.into()) }
                        }
                    });
                    if item(ui, "Formatear código", "Alt+Mayús+F") { cmd = Some("editar.formatear".into()) }
                    if item(ui, "Terminal nuevo", "") { cmd = Some("ver.terminal_nuevo".into()) }
                });
                ui.menu_button("Preferencias", |ui| {
                    for (t, c) in [("Ajustes (ajustes.json)", "prefs.ajustes"), ("Snippets del usuario (snippets.json)", "prefs.snippets")] {
                        if item(ui, t, "") { cmd = Some(c.into()) }
                    }
                    ui.separator();
                    for (t, c) in [("Seleccionar tema…", "tema.seleccionar"), ("Crear tema nuevo…", "tema.nuevo"), ("Gestor de temas y plugins…", "gestor.abrir")] {
                        if item(ui, t, "") { cmd = Some(c.into()) }
                    }
                    ui.separator();
                    if item(ui, "Abrir carpeta de datos", "") { cmd = Some("prefs.datos".into()) }
                });
                ui.menu_button("Ayuda", |ui| {
                    if item(ui, "Atajos de teclado", "") { cmd = Some("ayuda.atajos".into()) }
                    if item(ui, "Acerca de Tintero", "") { cmd = Some("ayuda.acerca".into()) }
                });
            });
        });
        if let Some(c) = cmd {
            self.ejecutar_ext(&ctx, &c);
        }
    }

    /// Ejecuta también los ids especiales de la interfaz.
    pub fn ejecutar_ext(&mut self, ctx: &egui::Context, c: &str) {
        if let Some(r) = c.strip_prefix("abrir:") {
            let p = PathBuf::from(r);
            self.abrir_archivo(&p);
        } else if let Some(t) = c.strip_prefix("paleta:") {
            self.abrir_paleta(ModoPaleta::Comandos, t);
        } else {
            self.ejecutar(ctx, c);
        }
    }

    pub fn menu_sintaxis(&mut self, ui: &mut egui::Ui) -> Option<String> {
        let mut out = None;
        let actual = self.vista_activa_id().and_then(|v| self.vistas.get(&v)).and_then(|v| self.docs.get(&v.doc)).map(|d| d.doc.syntax.clone()).unwrap_or_default();
        let nombres = self.sx.nombres();
        let alto = ui.ctx().content_rect().height() * 0.75;
        egui::ScrollArea::vertical().max_height(alto).show(ui, |ui| {
            ui.set_min_width(230.0);
            ui.menu_button("Abrir todos con la extensión actual como…", |ui| {
                egui::ScrollArea::vertical().max_height(alto).show(ui, |ui| {
                    for n in &nombres {
                        if ui.button(n).clicked() {
                            out = Some(format!("asociar:{n}"));
                            ui.close();
                        }
                    }
                });
            });
            ui.separator();
            let mut usados: HashSet<&str> = HashSet::new();
            let mut entradas: Vec<(String, Option<Vec<String>>)> = Vec::new();
            for (g, miembros) in GRUPOS_SINTAXIS {
                let presentes: Vec<String> = miembros.iter().filter(|m| nombres.iter().any(|n| n == *m)).map(|m| m.to_string()).collect();
                if presentes.len() >= 2 {
                    for m in *miembros {
                        usados.insert(m);
                    }
                    entradas.push((g.to_string(), Some(presentes)));
                }
            }
            for n in &nombres {
                if !usados.contains(n.as_str()) {
                    entradas.push((n.clone(), None));
                }
            }
            entradas.sort_by_key(|e| e.0.to_lowercase());
            for (n, sub) in entradas {
                match sub {
                    Some(miembros) => {
                        let marca = if miembros.contains(&actual) { "• " } else { "   " };
                        ui.menu_button(format!("{marca}{n}"), |ui| {
                            for m in miembros {
                                let mk = if m == actual { "• " } else { "   " };
                                if ui.button(format!("{mk}{m}")).clicked() {
                                    out = Some(format!("sintaxis:{m}"));
                                    ui.close();
                                }
                            }
                        });
                    }
                    None => {
                        let mk = if n == actual { "• " } else { "   " };
                        if ui.button(format!("{mk}{n}")).clicked() {
                            out = Some(format!("sintaxis:{n}"));
                            ui.close();
                        }
                    }
                }
            }
        });
        out
    }

    pub fn menu_indentacion(&mut self, ui: &mut egui::Ui) -> Option<String> {
        let mut out = None;
        let (esp, ts) = self.vista_activa_id().and_then(|v| self.vistas.get(&v)).and_then(|v| self.docs.get(&v.doc)).map(|d| (d.doc.use_spaces, d.doc.tab_size)).unwrap_or((true, 4));
        ui.set_min_width(240.0);
        if check(ui, esp, "Indentar con espacios") {
            out = Some("indent.espacios".into());
        }
        ui.separator();
        for w in 1..=8 {
            if check(ui, ts == w, &format!("Ancho de tab: {w}")) {
                out = Some(format!("indent.ancho.{w}"));
            }
        }
        ui.separator();
        if item(ui, "Detectar desde el archivo", "") {
            out = Some("indent.detectar".into());
        }
        ui.separator();
        if item(ui, "Convertir indentación a espacios", "") {
            out = Some("indent.a_espacios".into());
        }
        if item(ui, "Convertir indentación a tabulaciones", "") {
            out = Some("indent.a_tabs".into());
        }
        out
    }

    // ---------------- barra de estado ----------------

    pub fn barra_estado(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut cmd: Option<String> = None;
        let pal = self.pal.clone();
        egui::Panel::bottom("estado").exact_size(25.0).frame(egui::Frame::new().fill(pal.estado).inner_margin(egui::Margin::symmetric(8, 0))).show(ui, |ui| {
            ui.style_mut().visuals.override_text_color = Some(pal.texto_estado);
            ui.style_mut().spacing.item_spacing.x = 4.0;
            ui.horizontal_centered(|ui| {
                let (r, resp) = ui.allocate_exact_size(vec2(20.0, 16.0), Sense::click());
                let col = if resp.hovered() { pal.texto_pestana_activa } else { pal.texto_estado };
                let p = ui.painter();
                let caja = Rect::from_center_size(r.center(), vec2(15.0, 12.0));
                p.rect_stroke(caja, 2.0, Stroke::new(1.2, col), egui::StrokeKind::Inside);
                let lado = Rect::from_min_size(caja.min, vec2(5.0, caja.height()));
                if self.barra_lateral {
                    p.rect_filled(lado.shrink(1.5), 0.0, col);
                } else {
                    p.line_segment([pos2(lado.right(), caja.top()), pos2(lado.right(), caja.bottom())], Stroke::new(1.0, col));
                }
                let resp = resp.on_hover_text("Mostrar/ocultar barra lateral (Ctrl+K, Ctrl+B) — Clic derecho para cambiar de panel");
                if resp.clicked() {
                    cmd = Some("ver.barra_lateral".into());
                }
                if resp.secondary_clicked() {
                    self.barra_lateral = true;
                    self.panel_lateral = if self.panel_lateral == PanelLateral::Carpetas { PanelLateral::Abiertos } else { PanelLateral::Carpetas };
                    let n = if self.panel_lateral == PanelLateral::Carpetas { "Carpetas" } else { "Archivos abiertos" };
                    self.mensaje(format!("Barra lateral: {n}"));
                }
                ui.add_space(6.0);
                let info = self.activa().map(|(v, d)| {
                    let rev = d.doc.revision;
                    let palabras = match d.stats {
                        Some((r, n)) if r == rev => n,
                        _ => {
                            let mut n = 0usize;
                            let mut en = false;
                            for ch in d.doc.rope.chunks() {
                                for c in ch.chars() {
                                    let w = !c.is_whitespace();
                                    if w && !en {
                                        n += 1;
                                    }
                                    en = w;
                                }
                            }
                            d.stats = Some((rev, n));
                            n
                        }
                    };
                    let p = v.sels.primary();
                    let (l, vc) = d.doc.pos_to_line_vcol(p.head);
                    let sel: usize = v.sels.v.iter().map(|s| s.end() - s.start()).sum();
                    (d.doc.line_count(), palabras, d.doc.len(), l + 1, vc + 1, sel, v.sels.v.len(), d.doc.tab_size, d.doc.syntax.clone(), d.doc.encoding.nombre(), d.doc.crlf)
                });
                if let Some((lin, pal_n, car, l, c, sel, nsel, ts, syn, enc, crlf)) = info {
                    let mut t = format!("Total líneas: {lin} | Palabras: {pal_n} | Caracteres: {car} | Línea {l}, Col {c}");
                    if nsel > 1 {
                        t.push_str(&format!(" | {nsel} selecciones"));
                    }
                    if sel > 0 {
                        t.push_str(&format!(" ({sel} seleccionados)"));
                    }
                    ui.label(RichText::new(t).size(12.5));
                    if let Some((m, tm)) = &self.mensaje {
                        if tm.elapsed().as_secs() < 6 {
                            ui.add_space(12.0);
                            ui.label(RichText::new(m).size(12.5).color(pal.acento));
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let r = ui.add(egui::Button::new(RichText::new(&syn).size(12.5)).frame(false));
                        egui::Popup::menu(&r).show(|ui| {
                            if let Some(c) = self.menu_sintaxis(ui) {
                                cmd = Some(c);
                            }
                        });
                        ui.add_space(10.0);
                        let r = ui.add(egui::Button::new(RichText::new(format!("Tab Size: {ts}")).size(12.5)).frame(false));
                        egui::Popup::menu(&r).show(|ui| {
                            if let Some(c) = self.menu_indentacion(ui) {
                                cmd = Some(c);
                            }
                        });
                        ui.add_space(10.0);
                        ui.label(RichText::new(format!("{enc}{}", if crlf { " · CRLF" } else { "" })).size(11.5).color(pal.texto_estado.gamma_multiply(0.7)));
                        let g = self.git.lock().unwrap().clone();
                        if let Some(rama) = &g.rama {
                            ui.add_space(10.0);
                            let n = g.archivos.len();
                            if n > 0 {
                                let (r, _) = ui.allocate_exact_size(vec2(8.0 + 7.0 * n.to_string().len() as f32, 15.0), Sense::hover());
                                ui.painter().rect_filled(r, 7.0, pal.texto_estado.gamma_multiply(0.35));
                                ui.painter().text(r.center(), Align2::CENTER_CENTER, n.to_string(), FontId::proportional(10.5), pal.texto_pestana_activa);
                            }
                            ui.label(RichText::new(rama).size(12.5));
                            let (r, _) = ui.allocate_exact_size(vec2(12.0, 16.0), Sense::hover());
                            icono_rama(ui.painter(), r, pal.texto_estado);
                        }
                    });
                }
            });
        });
        if let Some(c) = cmd {
            self.ejecutar_ext(&ctx, &c);
        }
    }

    // ---------------- búsqueda ----------------

    pub fn barra_busqueda(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal.clone();
        let mut accion: Option<&str> = None;
        egui::Panel::bottom("buscar").frame(egui::Frame::new().fill(pal.panel).inner_margin(egui::Margin::symmetric(8, 5)).stroke(Stroke::new(1.0, pal.borde))).show(ui, |ui| {
            let b = &mut self.busqueda;
            ui.horizontal(|ui| {
                for (on, t, tip) in [(&mut b.regex, ".*", "Expresión regular"), (&mut b.mayus, "Aa", "Distinguir mayúsculas"), (&mut b.palabra, "\" \"", "Palabra completa")] {
                    if ui.selectable_label(*on, RichText::new(t).monospace()).on_hover_text(tip).clicked() {
                        *on = !*on;
                    }
                }
                ui.label("Buscar:");
                let r = ui.add(egui::TextEdit::singleline(&mut b.texto).desired_width((ui.available_width() - 330.0).max(120.0)).id(egui::Id::new("campo_buscar")).hint_text("texto o regex"));
                if b.enfocar {
                    r.request_focus();
                    b.enfocar = false;
                    // como en Sublime: el texto anterior queda seleccionado para reescribirlo
                    let id = egui::Id::new("campo_buscar");
                    if let Some(mut st) = egui::TextEdit::load_state(ui.ctx(), id) {
                        st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(b.texto.chars().count()))));
                        st.store(ui.ctx(), id);
                    }
                }
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (r.has_focus() || r.lost_focus()) && enter {
                    accion = Some(if ui.input(|i| i.modifiers.alt) { "todo" } else if ui.input(|i| i.modifiers.shift) { "anterior" } else { "siguiente" });
                    r.request_focus();
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    accion = Some("cerrar");
                }
                if ui.button("Buscar").clicked() {
                    accion = Some("siguiente");
                }
                if ui.button("Anterior").clicked() {
                    accion = Some("anterior");
                }
                if ui.button("Buscar todo").on_hover_text("Selecciona todas (Alt+Intro)").clicked() {
                    accion = Some("todo");
                }
                if ui.button("×").clicked() {
                    accion = Some("cerrar");
                }
            });
            if b.reemplazar {
                ui.horizontal(|ui| {
                    ui.add_space(96.0);
                    ui.label("Cambiar:");
                    ui.add(egui::TextEdit::singleline(&mut b.reemplazo).desired_width((ui.available_width() - 330.0).max(120.0)).hint_text(if b.regex { "usa $1, $2… para grupos" } else { "" }));
                    if ui.button("Reemplazar").clicked() {
                        accion = Some("reemplazar");
                    }
                    if ui.button("Reemplazar todo").clicked() {
                        accion = Some("reemplazar_todo");
                    }
                });
            }
        });
        let n = self.coincidencias().len();
        if let Some(e) = self.busqueda.error.clone() {
            self.mensaje(format!("Regex: {e}"));
        } else if !self.busqueda.texto.is_empty() && self.mensaje.as_ref().is_none_or(|m| m.1.elapsed().as_secs() > 6 || m.0.ends_with("coincidencias")) {
            self.mensaje = Some((format!("{n} coincidencias"), Instant::now()));
        }
        match accion {
            Some("siguiente") => self.buscar_siguiente(false),
            Some("anterior") => self.buscar_siguiente(true),
            Some("todo") => self.buscar_todo(),
            Some("reemplazar") => self.reemplazar(false),
            Some("reemplazar_todo") => self.reemplazar(true),
            Some("cerrar") => {
                self.busqueda.visible = false;
                self.enfocar_editor = true;
            }
            _ => {}
        }
    }

    // ---------------- grupos y pestañas ----------------

    pub fn grupos_ui(&mut self, ui: &mut egui::Ui, area: Rect) {
        let ctx = ui.ctx().clone();
        let rects = self.disposicion.rects(area);
        let coincid = if self.busqueda.visible { self.coincidencias() } else { vec![] };
        let textos_abiertos: Vec<String> = self.docs.values().map(|d| d.doc.text()).collect();
        let mut acciones: Vec<(usize, AccionPestana)> = Vec::new();
        for (gi, r) in rects.iter().enumerate() {
            if gi >= self.grupos.len() {
                break;
            }
            let barra = Rect::from_min_size(r.min, vec2(r.width(), ALTO_PESTANAS));
            let cuerpo = Rect::from_min_max(pos2(r.left(), barra.bottom()), r.max);
            self.barra_pestanas(ui, gi, barra, &mut acciones);
            let vid = self.grupos[gi].vistas.get(self.grupos[gi].activa).copied();
            let id = egui::Id::new(("editor", gi));
            match vid {
                Some(vid) => {
                    let activo = gi == self.grupo_activo;
                    let did = self.vistas[&vid].doc;
                    let cfg = CfgEditor {
                        pal: &self.pal,
                        fid: FontId::monospace(self.ajustes.tamano_fuente),
                        cw: self.char_w,
                        lh: self.line_h,
                        ajuste: self.ajustes.ajuste_linea,
                        minimapa: self.ajustes.minimapa,
                        guias: self.ajustes.guias_sangria,
                        linea_actual: self.ajustes.resaltar_linea_actual,
                        parejas: self.ajustes.cerrar_parejas,
                        sx: &self.sx,
                        tema: &self.tema_st,
                        tema_gen: self.tema_gen,
                        snippets: &self.snippets,
                        coincidencias: if activo { &coincid } else { &[] },
                        autocompletado: self.ajustes.autocompletado,
                        plegado: self.ajustes.plegado,
                        textos_abiertos: &textos_abiertos,
                        abrir_completar: activo && self.pedir_completar,
                    };
                    let v = self.vistas.get_mut(&vid).unwrap();
                    let de = self.docs.get_mut(&did).unwrap();
                    let out = editor::editor(ui, cuerpo, id, v, de, &cfg, activo);
                    if out.clic && self.grupo_activo != gi {
                        self.grupo_activo = gi;
                    }
                    if let Some(sn) = out.snippet {
                        self.grupo_activo = gi;
                        self.insertar_snippet(&sn, true);
                    }
                    if let Some(c) = out.comando {
                        self.grupo_activo = gi;
                        self.ejecutar(&ctx, c);
                    }
                    if out.escape && self.busqueda.visible {
                        self.busqueda.visible = false;
                    }
                }
                None => {
                    let p = ui.painter_at(cuerpo);
                    p.rect_filled(cuerpo, 0.0, self.pal.fondo);
                    let resp = ui.interact(cuerpo, id, Sense::click());
                    if resp.clicked() {
                        self.grupo_activo = gi;
                        resp.request_focus();
                    }
                    if resp.double_clicked() {
                        self.grupo_activo = gi;
                        self.nuevo_archivo();
                    }
                    p.text(cuerpo.center(), Align2::CENTER_CENTER, "Doble clic: archivo nuevo · Ctrl+O: abrir", FontId::proportional(13.0), self.pal.numeros);
                }
            }
        }
        // separadores entre grupos
        for r in &rects {
            if r.left() > area.left() + 1.0 {
                ui.painter().line_segment([pos2(r.left(), r.top()), pos2(r.left(), r.bottom())], Stroke::new(2.0, self.pal.borde));
            }
            if r.top() > area.top() + 1.0 {
                ui.painter().line_segment([pos2(r.left(), r.top()), pos2(r.right(), r.top())], Stroke::new(2.0, self.pal.borde));
            }
        }
        // soltar una pestaña arrastrada en otro grupo
        if let Some(p) = egui::DragAndDrop::payload::<(usize, ViewId)>(&ctx) {
            let (og, vid) = *p;
            if let Some(pos) = ctx.pointer_hover_pos() {
                if let Some(gi) = rects.iter().position(|r| r.contains(pos)) {
                    if gi != og {
                        ui.painter().rect_stroke(rects[gi].shrink(2.0), 4.0, Stroke::new(2.0, self.pal.acento), egui::StrokeKind::Inside);
                    }
                    if ctx.input(|i| i.pointer.any_released()) && gi < self.grupos.len() && gi != og {
                        acciones.push((og, AccionPestana::MoverA(vid, gi)));
                    }
                }
            }
            if ctx.input(|i| i.pointer.any_released()) {
                egui::DragAndDrop::clear_payload(&ctx);
            }
        }
        self.pedir_completar = false;
        for (g, a) in acciones {
            self.accion_pestana(g, a);
        }
    }

    fn barra_pestanas(&mut self, ui: &mut egui::Ui, gi: usize, r: Rect, acciones: &mut Vec<(usize, AccionPestana)>) {
        let pal = self.pal.clone();
        let p = ui.painter_at(r);
        p.rect_filled(r, 0.0, pal.pestanas);
        let activo_g = gi == self.grupo_activo;
        let mut x = r.left() + 4.0;
        for (t, a, tip) in [("‹", AccionPestana::Anterior, "Pestaña anterior"), ("›", AccionPestana::Siguiente, "Pestaña siguiente")] {
            let br = Rect::from_min_size(pos2(x, r.top() + 5.0), vec2(16.0, r.height() - 10.0));
            let resp = ui.interact(br, egui::Id::new(("flecha", gi, t)), Sense::click()).on_hover_text(tip);
            let col = if resp.hovered() { pal.texto_pestana_activa } else { pal.texto_pestana };
            p.text(br.center(), Align2::CENTER_CENTER, t, FontId::proportional(18.0), col);
            if resp.clicked() {
                acciones.push((gi, a));
            }
            x += 17.0;
        }
        let derecha = r.right() - 48.0;
        let mas = Rect::from_min_size(pos2(derecha + 4.0, r.top() + 5.0), vec2(20.0, r.height() - 10.0));
        let resp_mas = ui.interact(mas, egui::Id::new(("mas", gi)), Sense::click()).on_hover_text("Nueva pestaña");
        p.text(mas.center(), Align2::CENTER_CENTER, "+", FontId::proportional(18.0), if resp_mas.hovered() { pal.texto_pestana_activa } else { pal.texto_pestana });
        if resp_mas.clicked() {
            acciones.push((gi, AccionPestana::Nueva));
        }
        let lista = Rect::from_min_size(pos2(derecha + 25.0, r.top() + 5.0), vec2(20.0, r.height() - 10.0));
        let resp_lista = ui.interact(lista, egui::Id::new(("lista", gi)), Sense::click()).on_hover_text("Lista de pestañas");
        let cl = if resp_lista.hovered() { pal.texto_pestana_activa } else { pal.texto_pestana };
        let c = lista.center();
        p.add(egui::Shape::convex_polygon(vec![pos2(c.x - 4.5, c.y - 2.5), pos2(c.x + 4.5, c.y - 2.5), pos2(c.x, c.y + 3.0)], cl, Stroke::NONE));
        let vistas = self.grupos[gi].vistas.clone();
        egui::Popup::menu(&resp_lista).show(|ui| {
            for (i, vid) in vistas.iter().enumerate() {
                let t = self.vistas.get(vid).and_then(|v| self.docs.get(&v.doc)).map(|d| format!("{}{}", d.doc.title(), if d.doc.is_dirty() { " •" } else { "" })).unwrap_or_default();
                if ui.button(t).clicked() {
                    acciones.push((gi, AccionPestana::Activar(i)));
                    ui.close();
                }
            }
        });

        let zona = Rect::from_min_max(pos2(x + 4.0, r.top()), pos2(derecha, r.bottom()));
        let fid = FontId::proportional(13.0);
        let anchos: Vec<f32> = vistas.iter().map(|vid| {
            let t = self.vistas.get(vid).and_then(|v| self.docs.get(&v.doc)).map(|d| d.doc.title()).unwrap_or_default();
            let w = ui.ctx().fonts_mut(|f| f.layout_no_wrap(t, fid.clone(), Color32::WHITE).size().x);
            (w + 46.0).clamp(90.0, 230.0)
        }).collect();
        let total: f32 = anchos.iter().sum();
        let gr = &mut self.grupos[gi];
        let ini_activa: f32 = anchos.iter().take(gr.activa).sum();
        let w_activa = anchos.get(gr.activa).copied().unwrap_or(0.0);
        if ini_activa < gr.desplaz_pestanas {
            gr.desplaz_pestanas = ini_activa;
        } else if ini_activa + w_activa > gr.desplaz_pestanas + zona.width() {
            gr.desplaz_pestanas = ini_activa + w_activa - zona.width();
        }
        gr.desplaz_pestanas = gr.desplaz_pestanas.clamp(0.0, (total - zona.width()).max(0.0));
        let desplaz = gr.desplaz_pestanas;
        let activa = gr.activa;
        let pp = ui.painter_at(zona);
        let mut tx = zona.left() - desplaz;
        for (i, vid) in vistas.iter().enumerate() {
            let w = anchos[i];
            let tr = Rect::from_min_size(pos2(tx, r.top() + 4.0), vec2(w - 2.0, r.height() - 4.0));
            tx += w;
            if tr.right() < zona.left() || tr.left() > zona.right() {
                continue;
            }
            let Some((titulo, sucio, ruta)) = self.vistas.get(vid).and_then(|v| self.docs.get(&v.doc)).map(|d| (d.doc.title(), d.doc.is_dirty(), d.doc.path.clone())) else { continue };
            let resp = ui.interact(tr.intersect(zona), egui::Id::new(("pestana", gi, *vid)), Sense::click_and_drag());
            let es_activa = i == activa;
            let fondo = if es_activa { pal.pestana_activa } else if resp.hovered() { pal.pestana_activa.gamma_multiply(0.55) } else { pal.pestanas };
            let radio = egui::CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 };
            pp.rect_filled(tr, radio, fondo);
            if es_activa && activo_g {
                pp.rect_filled(Rect::from_min_size(tr.min, vec2(tr.width(), 2.0)), radio, pal.acento.gamma_multiply(0.8));
            }
            let col = if es_activa { pal.texto_pestana_activa } else { pal.texto_pestana };
            let galley = ui.ctx().fonts_mut(|f| f.layout_no_wrap(titulo.clone(), fid.clone(), col));
            let tw = galley.size().x.min(tr.width() - 34.0);
            let tpos = pos2(tr.left() + (tr.width() - 22.0 - tw) / 2.0, tr.center().y - galley.size().y / 2.0);
            pp.with_clip_rect(Rect::from_min_max(tr.min, pos2(tr.right() - 22.0, tr.bottom())).intersect(zona)).galley(tpos, galley, col);
            let cr = Rect::from_center_size(pos2(tr.right() - 13.0, tr.center().y), vec2(16.0, 16.0));
            let rc = ui.interact(cr.intersect(zona), egui::Id::new(("cerrar", gi, *vid)), Sense::click());
            if rc.hovered() {
                pp.rect_filled(cr, 3.0, pal.texto_pestana.gamma_multiply(0.25));
            }
            if sucio && !rc.hovered() {
                pp.circle_filled(cr.center(), 3.8, col);
            } else if es_activa || resp.hovered() || rc.hovered() {
                let s = 3.6;
                let c = cr.center();
                let st = Stroke::new(1.3, col);
                pp.line_segment([c + vec2(-s, -s), c + vec2(s, s)], st);
                pp.line_segment([c + vec2(-s, s), c + vec2(s, -s)], st);
            }
            if rc.clicked() {
                acciones.push((gi, AccionPestana::Cerrar(*vid)));
            } else if resp.clicked() {
                acciones.push((gi, AccionPestana::Activar(i)));
            }
            if resp.middle_clicked() {
                acciones.push((gi, AccionPestana::Cerrar(*vid)));
            }
            if resp.drag_started() {
                egui::DragAndDrop::set_payload(ui.ctx(), (gi, *vid));
            }
            let resp = if let Some(rr) = &ruta { resp.on_hover_text(rr.to_string_lossy()) } else { resp };
            let n_grupos = self.grupos.len();
            resp.context_menu(|ui| {
                if ui.button("Cerrar").clicked() {
                    acciones.push((gi, AccionPestana::Cerrar(*vid)));
                    ui.close();
                }
                if ui.button("Cerrar las demás").clicked() {
                    acciones.push((gi, AccionPestana::CerrarOtras(*vid)));
                    ui.close();
                }
                if ui.button("Cerrar las de la derecha").clicked() {
                    acciones.push((gi, AccionPestana::CerrarDerecha(i)));
                    ui.close();
                }
                ui.separator();
                for dg in 0..n_grupos {
                    if dg != gi && ui.button(format!("Mover al grupo {}", dg + 1)).clicked() {
                        acciones.push((gi, AccionPestana::MoverA(*vid, dg)));
                        ui.close();
                    }
                }
                if ui.button("Abrir también en otro grupo").clicked() {
                    acciones.push((gi, AccionPestana::Clonar(*vid)));
                    ui.close();
                }
                if let Some(rr) = &ruta {
                    ui.separator();
                    if ui.button("Copiar ruta").clicked() {
                        ui.ctx().copy_text(rr.to_string_lossy().to_string());
                        ui.close();
                    }
                }
            });
        }
        if ui.rect_contains_pointer(zona) {
            let d = ui.input(|i| i.smooth_scroll_delta);
            if d.y != 0.0 || d.x != 0.0 {
                self.grupos[gi].desplaz_pestanas -= d.y + d.x;
            }
        }
        p.line_segment([pos2(r.left(), r.bottom() - 0.5), pos2(r.right(), r.bottom() - 0.5)], Stroke::new(1.0, pal.borde));
    }

    fn accion_pestana(&mut self, g: usize, a: AccionPestana) {
        if g >= self.grupos.len() {
            return;
        }
        match a {
            AccionPestana::Activar(i) => {
                self.grupos[g].activa = i.min(self.grupos[g].vistas.len().saturating_sub(1));
                self.grupo_activo = g;
                self.enfocar_editor = true;
            }
            AccionPestana::Anterior | AccionPestana::Siguiente => {
                let gr = &mut self.grupos[g];
                let n = gr.vistas.len();
                if n > 0 {
                    gr.activa = if matches!(a, AccionPestana::Siguiente) { (gr.activa + 1).min(n - 1) } else { gr.activa.saturating_sub(1) };
                }
                self.grupo_activo = g;
                self.enfocar_editor = true;
            }
            AccionPestana::Nueva => {
                self.grupo_activo = g;
                self.nuevo_archivo();
            }
            AccionPestana::Cerrar(v) => self.cerrar_vista(g, v, false),
            AccionPestana::CerrarOtras(v) => {
                for x in self.grupos[g].vistas.clone() {
                    if x != v {
                        self.cerrar_vista(g, x, false);
                    }
                }
            }
            AccionPestana::CerrarDerecha(i) => {
                for x in self.grupos[g].vistas.clone().into_iter().skip(i + 1) {
                    self.cerrar_vista(g, x, false);
                }
            }
            AccionPestana::MoverA(v, dg) => {
                if let Some(i) = self.grupos[g].vistas.iter().position(|x| *x == v) {
                    self.grupos[g].activa = i;
                    self.grupo_activo = g;
                    self.mover_a_grupo(dg, false);
                }
            }
            AccionPestana::Clonar(v) => {
                if let Some(i) = self.grupos[g].vistas.iter().position(|x| *x == v) {
                    self.grupos[g].activa = i;
                    self.grupo_activo = g;
                    if self.grupos.len() == 1 {
                        self.cambiar_disposicion(Disposicion::Columnas(2));
                    }
                    let dest = if g + 1 < self.grupos.len() { g + 1 } else { 0 };
                    self.mover_a_grupo(dest, true);
                }
            }
        }
    }
}

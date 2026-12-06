//! Comandos, atajos de teclado y bucle principal de cada fotograma.
use super::*;
use crate::ops;
use eframe::egui::{Key, Modifiers};

pub struct Atajo {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub tecla: Key,
}

/// (id, título en la paleta, atajo visible, ¿solo con el editor enfocado?)
pub const COMANDOS: &[(&str, &str, &str, bool)] = &[
    ("archivo.nuevo", "Archivo: Nuevo", "Ctrl+N", false),
    ("archivo.abrir", "Archivo: Abrir…", "Ctrl+O", false),
    ("archivo.abrir_carpeta", "Archivo: Abrir carpeta…", "", false),
    ("archivo.guardar", "Archivo: Guardar", "Ctrl+S", false),
    ("archivo.guardar_como", "Archivo: Guardar como…", "Ctrl+Mayús+S", false),
    ("archivo.guardar_todo", "Archivo: Guardar todo", "", false),
    ("archivo.cerrar", "Archivo: Cerrar pestaña", "Ctrl+W", false),
    ("archivo.cerrar_todo", "Archivo: Cerrar todas las pestañas", "", false),
    ("archivo.reabrir", "Archivo: Reabrir pestaña cerrada", "Ctrl+Mayús+T", false),
    ("archivo.salir", "Archivo: Salir", "", false),
    ("editar.deshacer", "Editar: Deshacer", "Ctrl+Z", true),
    ("editar.rehacer", "Editar: Rehacer", "Ctrl+Y", true),
    ("editar.cortar", "Editar: Cortar", "Ctrl+X", true),
    ("editar.copiar", "Editar: Copiar", "Ctrl+C", true),
    ("editar.pegar", "Editar: Pegar", "Ctrl+V", true),
    ("editar.duplicar", "Editar: Duplicar línea", "Ctrl+Mayús+D", true),
    ("editar.borrar_linea", "Editar: Borrar línea", "Ctrl+Mayús+K", true),
    ("editar.subir_linea", "Editar: Subir línea", "Ctrl+Mayús+↑", true),
    ("editar.bajar_linea", "Editar: Bajar línea", "Ctrl+Mayús+↓", true),
    ("editar.comentar", "Editar: Comentar/descomentar", "Ctrl+/", true),
    ("editar.indentar", "Editar: Indentar", "Ctrl+]", true),
    ("editar.desindentar", "Editar: Desindentar", "Ctrl+[", true),
    ("editar.formatear", "Editar: Formatear código", "Alt+Mayús+F", false),
    ("editar.completar", "Editar: Autocompletar", "Ctrl+Espacio", true),
    ("editar.plegar", "Editar: Plegar", "Ctrl+Mayús+[", true),
    ("editar.desplegar", "Editar: Desplegar", "Ctrl+Mayús+]", true),
    ("editar.plegar_todo", "Editar: Plegar todo", "Ctrl+K, Ctrl+0", true),
    ("editar.desplegar_todo", "Editar: Desplegar todo", "Ctrl+K, Ctrl+J", true),
    ("editar.mayusculas", "Editar: Convertir a mayúsculas", "Ctrl+K, Ctrl+U", true),
    ("editar.minusculas", "Editar: Convertir a minúsculas", "Ctrl+K, Ctrl+L", true),
    ("seleccion.todo", "Selección: Seleccionar todo", "Ctrl+A", true),
    ("seleccion.linea", "Selección: Ampliar a línea", "Ctrl+L", true),
    ("seleccion.siguiente", "Selección: Añadir siguiente aparición", "Ctrl+D", true),
    ("seleccion.todas", "Selección: Seleccionar todas las apariciones", "Alt+F3", true),
    ("seleccion.dividir", "Selección: Dividir en líneas", "Ctrl+Mayús+L", true),
    ("seleccion.cursor_arriba", "Selección: Añadir cursor arriba", "Ctrl+Alt+↑", true),
    ("seleccion.cursor_abajo", "Selección: Añadir cursor abajo", "Ctrl+Alt+↓", true),
    ("buscar.buscar", "Buscar: Buscar…", "Ctrl+F", false),
    ("buscar.reemplazar", "Buscar: Reemplazar…", "Ctrl+H", false),
    ("buscar.siguiente", "Buscar: Siguiente", "F3", false),
    ("buscar.anterior", "Buscar: Anterior", "Mayús+F3", false),
    ("buscar.ir_linea", "Ir a línea…", "Ctrl+G", false),
    ("buscar.ir_archivo", "Ir a archivo del proyecto…", "Ctrl+P", false),
    ("ver.barra_lateral", "Ver: Mostrar/ocultar barra lateral", "Ctrl+K, Ctrl+B", false),
    ("ver.panel_carpetas", "Ver: Barra lateral → Carpetas", "", false),
    ("ver.panel_abiertos", "Ver: Barra lateral → Archivos abiertos", "", false),
    ("ver.terminal", "Ver: Mostrar/ocultar terminal", "Ctrl+`", false),
    ("ver.terminal_nuevo", "Terminal: Reiniciar", "", false),
    ("ver.minimapa", "Ver: Mostrar/ocultar minimapa", "", false),
    ("ver.ajuste_linea", "Ver: Ajuste de línea", "Alt+Z", false),
    ("ver.vista_previa", "Ver: Vista previa HTML y Markdown", "Ctrl+Mayús+V", false),
    ("ver.autocompletado", "Ver: Activar/desactivar autocompletado", "", false),
    ("ver.abrir_navegador", "Ver: Abrir la vista previa en el navegador", "", false),
    ("ver.zoom_mas", "Ver: Aumentar letra", "Ctrl++", false),
    ("ver.zoom_menos", "Ver: Reducir letra", "Ctrl+-", false),
    ("ver.pantalla_completa", "Ver: Pantalla completa", "F11", false),
    ("ver.layout.single", "Disposición: Única", "Alt+Mayús+1", false),
    ("ver.layout.cols2", "Disposición: 2 columnas", "Alt+Mayús+2", false),
    ("ver.layout.cols3", "Disposición: 3 columnas", "Alt+Mayús+3", false),
    ("ver.layout.cols4", "Disposición: 4 columnas", "Alt+Mayús+4", false),
    ("ver.layout.rows2", "Disposición: 2 filas", "Alt+Mayús+8", false),
    ("ver.layout.rows3", "Disposición: 3 filas", "Alt+Mayús+9", false),
    ("ver.layout.grid4", "Disposición: Rejilla 4", "Alt+Mayús+5", false),
    ("ver.grupo.1", "Grupo: Ir al grupo 1", "Ctrl+1", false),
    ("ver.grupo.2", "Grupo: Ir al grupo 2", "Ctrl+2", false),
    ("ver.grupo.3", "Grupo: Ir al grupo 3", "Ctrl+3", false),
    ("ver.grupo.4", "Grupo: Ir al grupo 4", "Ctrl+4", false),
    ("ver.mover.1", "Grupo: Mover pestaña al grupo 1", "Ctrl+Mayús+1", false),
    ("ver.mover.2", "Grupo: Mover pestaña al grupo 2", "Ctrl+Mayús+2", false),
    ("ver.mover.3", "Grupo: Mover pestaña al grupo 3", "Ctrl+Mayús+3", false),
    ("ver.mover.4", "Grupo: Mover pestaña al grupo 4", "Ctrl+Mayús+4", false),
    ("ver.pestana_sig", "Pestaña siguiente", "Ctrl+Tab", false),
    ("ver.pestana_ant", "Pestaña anterior", "Ctrl+Mayús+Tab", false),
    ("ver.sintaxis", "Sintaxis: Elegir lenguaje…", "", false),
    ("indent.espacios", "Indentación: Indentar con espacios (activar/desactivar)", "", false),
    ("indent.detectar", "Indentación: Detectar desde el archivo", "", false),
    ("indent.a_espacios", "Indentación: Convertir a espacios", "", false),
    ("indent.a_tabs", "Indentación: Convertir a tabulaciones", "", false),
    ("indent.ancho.2", "Indentación: Ancho de tab 2", "", false),
    ("indent.ancho.4", "Indentación: Ancho de tab 4", "", false),
    ("indent.ancho.8", "Indentación: Ancho de tab 8", "", false),
    ("tema.seleccionar", "UI: Seleccionar tema", "", false),
    ("tema.nuevo", "UI: Crear tema nuevo (copia del actual)", "", false),
    ("prefs.ajustes", "Preferencias: Ajustes (ajustes.json)", "", false),
    ("prefs.snippets", "Preferencias: Snippets del usuario (snippets.json)", "", false),
    ("prefs.datos", "Preferencias: Abrir carpeta de datos", "", false),
    ("plugins.recargar", "Plugins: Recargar", "", false),
    ("plugins.nuevo", "Plugins: Crear plugin nuevo…", "", false),
    ("plugins.registro", "Plugins: Ver registro", "", false),
    ("plugins.carpeta", "Plugins: Abrir carpeta de plugins en la barra lateral", "", false),
    ("ayuda.atajos", "Ayuda: Atajos de teclado", "", false),
    ("ayuda.acerca", "Ayuda: Acerca de Tintero", "", false),
];

fn a(ctrl: bool, shift: bool, alt: bool, tecla: Key) -> Atajo {
    Atajo { ctrl, shift, alt, tecla }
}

/// Atajos directos (los de dos pasos Ctrl+K se tratan aparte).
pub fn atajos() -> Vec<(Atajo, &'static str)> {
    use Key::*;
    vec![
        (a(true, false, false, N), "archivo.nuevo"),
        (a(true, false, false, O), "archivo.abrir"),
        (a(true, false, false, S), "archivo.guardar"),
        (a(true, true, false, S), "archivo.guardar_como"),
        (a(true, false, false, W), "archivo.cerrar"),
        (a(true, false, false, F4), "archivo.cerrar"),
        (a(true, true, false, T), "archivo.reabrir"),
        (a(true, false, false, Z), "editar.deshacer"),
        (a(true, true, false, Z), "editar.rehacer"),
        (a(true, false, false, Y), "editar.rehacer"),
        (a(true, true, false, D), "editar.duplicar"),
        (a(true, true, false, K), "editar.borrar_linea"),
        (a(true, true, false, ArrowUp), "editar.subir_linea"),
        (a(true, true, false, ArrowDown), "editar.bajar_linea"),
        (a(true, false, false, Slash), "editar.comentar"),
        (a(true, true, false, Num7), "editar.comentar"),
        (a(true, false, false, CloseBracket), "editar.indentar"),
        (a(true, false, false, OpenBracket), "editar.desindentar"),
        (a(false, true, true, F), "editar.formatear"),
        (a(true, false, false, A), "seleccion.todo"),
        (a(true, false, false, L), "seleccion.linea"),
        (a(true, false, false, D), "seleccion.siguiente"),
        (a(false, false, true, F3), "seleccion.todas"),
        (a(true, true, false, L), "seleccion.dividir"),
        (a(true, false, true, ArrowUp), "seleccion.cursor_arriba"),
        (a(true, false, true, ArrowDown), "seleccion.cursor_abajo"),
        (a(true, false, false, F), "buscar.buscar"),
        (a(true, false, false, H), "buscar.reemplazar"),
        (a(false, false, false, F3), "buscar.siguiente"),
        (a(false, true, false, F3), "buscar.anterior"),
        (a(true, false, false, G), "buscar.ir_linea"),
        (a(true, false, false, P), "buscar.ir_archivo"),
        (a(true, true, false, P), "paleta"),
        (a(false, false, false, F1), "paleta"),
        (a(true, false, false, Backtick), "ver.terminal"),
        (a(true, true, false, Backtick), "ver.terminal"),
        (a(false, false, true, Z), "ver.ajuste_linea"),
        (a(true, false, false, Plus), "ver.zoom_mas"),
        (a(true, false, false, Equals), "ver.zoom_mas"),
        (a(true, true, false, Equals), "ver.zoom_mas"),
        (a(true, false, false, Minus), "ver.zoom_menos"),
        (a(false, false, false, F11), "ver.pantalla_completa"),
        (a(false, true, true, Num1), "ver.layout.single"),
        (a(false, true, true, Num2), "ver.layout.cols2"),
        (a(false, true, true, Num3), "ver.layout.cols3"),
        (a(false, true, true, Num4), "ver.layout.cols4"),
        (a(false, true, true, Num8), "ver.layout.rows2"),
        (a(false, true, true, Num9), "ver.layout.rows3"),
        (a(false, true, true, Num5), "ver.layout.grid4"),
        (a(true, false, false, Num1), "ver.grupo.1"),
        (a(true, false, false, Num2), "ver.grupo.2"),
        (a(true, false, false, Num3), "ver.grupo.3"),
        (a(true, false, false, Num4), "ver.grupo.4"),
        (a(true, true, false, Num1), "ver.mover.1"),
        (a(true, true, false, Num2), "ver.mover.2"),
        (a(true, true, false, Num3), "ver.mover.3"),
        (a(true, true, false, Num4), "ver.mover.4"),
        (a(true, false, false, Tab), "ver.pestana_sig"),
        (a(true, true, false, Tab), "ver.pestana_ant"),
        (a(true, false, false, PageDown), "ver.pestana_sig"),
        (a(true, false, false, PageUp), "ver.pestana_ant"),
        (a(true, true, false, V), "ver.vista_previa"),
        (a(true, true, false, OpenBracket), "editar.plegar"),
        (a(true, true, false, CloseBracket), "editar.desplegar"),
        (a(true, true, false, Comma), "editar.plegar"),
        (a(true, true, false, Period), "editar.desplegar"),
        (a(true, false, false, Space), "editar.completar"),
    ]
}

pub fn editor_scope(id: &str) -> bool {
    COMANDOS.iter().find(|c| c.0 == id).map(|c| c.3).unwrap_or(false)
}

impl App {
    /// Procesa los atajos globales. Devuelve los ids a ejecutar.
    fn atajos_fotograma(&mut self, ctx: &egui::Context, editor_enfocado: bool, terminal_enfocado: bool) -> Vec<String> {
        let mut out = Vec::new();
        let eventos = ctx.input(|i| i.events.clone());
        let tabla = atajos();
        for ev in eventos {
            let egui::Event::Key { key, physical_key, pressed: true, modifiers, .. } = ev else { continue };
            let ctrl = modifiers.ctrl || modifiers.command;
            // acorde Ctrl+K, …
            if let Some(t) = self.acorde {
                if t.elapsed().as_secs_f32() < 2.0 && ctrl {
                    let id = match key {
                        Key::B => Some("ver.barra_lateral"),
                        Key::U => Some("editar.mayusculas"),
                        Key::L => Some("editar.minusculas"),
                        Key::Num0 | Key::Minus => Some("editar.plegar_todo"),
                        Key::J => Some("editar.desplegar_todo"),
                        Key::OpenBracket => Some("editar.plegar"),
                        Key::CloseBracket => Some("editar.desplegar"),
                        _ => None,
                    };
                    if let Some(id) = id {
                        self.acorde = None;
                        ctx.input_mut(|i| i.consume_key(modifiers, key));
                        out.push(id.to_string());
                        continue;
                    }
                }
                if !matches!(key, Key::K) {
                    self.acorde = None;
                }
            }
            if ctrl && !modifiers.shift && !modifiers.alt && key == Key::K && !terminal_enfocado {
                self.acorde = Some(Instant::now());
                ctx.input_mut(|i| i.consume_key(modifiers, key));
                continue;
            }
            // en el terminal, solo unos pocos atajos globales
            if terminal_enfocado && !(ctrl && matches!(key, Key::Backtick) || physical_key == Some(Key::Backtick) && ctrl || (ctrl && modifiers.shift && key == Key::P) || key == Key::F11) {
                continue;
            }
            // primero por la tecla lógica; si nada coincide, por la física
            // (con Mayús, «1» llega como «!» según la distribución del teclado)
            let mods_ok = |at: &Atajo| at.ctrl == ctrl && at.shift == modifiers.shift && at.alt == modifiers.alt;
            let elegido = tabla
                .iter()
                .find(|(at, id)| at.tecla == key && mods_ok(at) && !(editor_scope(id) && !editor_enfocado))
                .or_else(|| tabla.iter().find(|(at, id)| physical_key == Some(at.tecla) && physical_key != Some(key) && mods_ok(at) && !(editor_scope(id) && !editor_enfocado)));
            if let Some((_, id)) = elegido {
                ctx.input_mut(|i| i.consume_key(modifiers, key));
                out.push(id.to_string());
                continue;
            }
            // atajos de plugins (no se aplican si ya coincidió uno integrado)
            if !terminal_enfocado {
                let plug = self.atajos_plugins_efectivos();
                if let Some((_, id)) = plug.iter().find(|(at, _)| at.tecla == key && at.ctrl == ctrl && at.shift == modifiers.shift && at.alt == modifiers.alt)
                    .or_else(|| plug.iter().find(|(at, _)| physical_key == Some(at.tecla) && physical_key != Some(key) && at.ctrl == ctrl && at.shift == modifiers.shift && at.alt == modifiers.alt))
                {
                    ctx.input_mut(|i| i.consume_key(modifiers, key));
                    out.push(id.clone());
                }
            }
        }
        if !out.is_empty() {
            // un atajo como Alt+Mayús+2 también genera el texto «@»: no debe escribirse
            ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Text(_))));
        }
        out
    }

    pub fn ejecutar(&mut self, ctx: &egui::Context, id: &str) {
        let g = self.grupo_activo;
        match id {
            "paleta" => self.abrir_paleta(ModoPaleta::Comandos, ""),
            "archivo.nuevo" => self.nuevo_archivo(),
            "archivo.abrir" => {
                let mut d = rfd::FileDialog::new().set_title("Abrir archivo");
                if let Some(c) = self.carpetas.first() {
                    d = d.set_directory(c);
                }
                if let Some(v) = d.pick_files() {
                    for p in v {
                        self.abrir_archivo(&p);
                    }
                }
            }
            "archivo.abrir_carpeta" => {
                if let Some(p) = rfd::FileDialog::new().set_title("Abrir carpeta").pick_folder() {
                    let p = std::fs::canonicalize(&p).map(limpiar_ruta).unwrap_or(p);
                    self.anadir_carpeta(p);
                }
            }
            "archivo.guardar" => {
                if let Some(v) = self.vista_activa_id() {
                    self.guardar_vista(v, false);
                }
            }
            "archivo.guardar_como" => {
                if let Some(v) = self.vista_activa_id() {
                    self.guardar_vista(v, true);
                }
            }
            "archivo.guardar_todo" => {
                let ids: Vec<DocId> = self.docs.iter().filter(|(_, d)| d.doc.is_dirty() && d.doc.path.is_some()).map(|(k, _)| *k).collect();
                for d in ids {
                    let p = self.docs[&d].doc.path.clone().unwrap();
                    self.guardar_doc_en(d, &p);
                }
            }
            "archivo.cerrar" => {
                if let Some(v) = self.vista_activa_id() {
                    self.cerrar_vista(g, v, false);
                }
            }
            "archivo.cerrar_todo" => {
                for gi in 0..self.grupos.len() {
                    for v in self.grupos[gi].vistas.clone() {
                        self.cerrar_vista(gi, v, false);
                    }
                }
            }
            "archivo.reabrir" => {
                if let Some(p) = self.cerrados.pop() {
                    self.abrir_archivo(&p);
                }
            }
            "archivo.salir" => {
                self.salir = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            "editar.deshacer" | "editar.rehacer" => {
                if let Some((v, d)) = self.activa() {
                    let ok = if id == "editar.deshacer" { d.doc.undo(&mut v.sels) } else { d.doc.redo(&mut v.sels) };
                    v.rev_vista = d.doc.revision;
                    v.revelar = ok;
                    v.snippet = None;
                }
            }
            "editar.duplicar" => self.editar(ops::duplicate_lines),
            "editar.borrar_linea" => self.editar(ops::delete_lines),
            "editar.subir_linea" => self.editar(|d, s| ops::move_lines(d, s, true)),
            "editar.bajar_linea" => self.editar(|d, s| ops::move_lines(d, s, false)),
            "editar.comentar" => self.editar(ops::toggle_comment),
            "editar.indentar" => self.editar(ops::indent),
            "editar.desindentar" => self.editar(ops::outdent),
            "editar.mayusculas" => self.editar(|d, s| ops::transform_selections(d, s, |t| t.to_uppercase())),
            "editar.minusculas" => self.editar(|d, s| ops::transform_selections(d, s, |t| t.to_lowercase())),
            "editar.formatear" => {
                if let Some(v) = self.vista_activa_id() {
                    let d = self.vistas[&v].doc;
                    self.formatear_doc(d, false);
                    if let Some(v) = self.vistas.get_mut(&v) {
                        v.revelar = true;
                    }
                }
            }
            "seleccion.todo" => self.mover(|d, s| ops::select_all(d, s)),
            "seleccion.linea" => self.mover(|d, s| ops::select_line(d, s)),
            "seleccion.siguiente" => self.mover(|d, s| {
                ops::add_next_occurrence(d, s);
            }),
            "seleccion.todas" => self.mover(|d, s| ops::select_all_occurrences(d, s)),
            "seleccion.dividir" => self.mover(|d, s| ops::split_into_lines(d, s)),
            "seleccion.cursor_arriba" => self.mover(|d, s| ops::add_cursor_vert(d, s, -1)),
            "seleccion.cursor_abajo" => self.mover(|d, s| ops::add_cursor_vert(d, s, 1)),
            "buscar.buscar" | "buscar.reemplazar" => {
                self.busqueda.visible = true;
                self.busqueda.reemplazar = id == "buscar.reemplazar";
                self.busqueda.enfocar = true;
                // la selección actual (si es de una línea) pasa a ser el texto buscado
                if let Some((v, d)) = self.activa() {
                    let p = v.sels.primary();
                    if !p.is_empty() {
                        let t = d.doc.slice(p.start(), p.end());
                        if !t.contains('\n') {
                            self.busqueda.texto = t;
                        }
                    }
                }
            }
            "buscar.siguiente" => self.buscar_siguiente(false),
            "buscar.anterior" => self.buscar_siguiente(true),
            "buscar.ir_linea" => self.abrir_paleta(ModoPaleta::IrALinea, ""),
            "buscar.ir_archivo" => self.abrir_paleta(ModoPaleta::Archivos, ""),
            "ver.barra_lateral" => self.barra_lateral = !self.barra_lateral,
            "ver.panel_carpetas" => {
                self.barra_lateral = true;
                self.panel_lateral = PanelLateral::Carpetas;
            }
            "ver.panel_abiertos" => {
                self.barra_lateral = true;
                self.panel_lateral = PanelLateral::Abiertos;
            }
            "ver.terminal" => {
                self.terminal_visible = !self.terminal_visible;
                self.enfocar_terminal = self.terminal_visible;
                if !self.terminal_visible {
                    self.enfocar_editor = true;
                }
            }
            "ver.terminal_nuevo" => {
                self.terminal = None;
                self.terminal_error = None;
                self.terminal_visible = true;
                self.enfocar_terminal = true;
            }
            "ver.minimapa" => {
                self.ajustes.minimapa = !self.ajustes.minimapa;
                self.guardar_ajustes();
            }
            "ver.ajuste_linea" => {
                self.ajustes.ajuste_linea = !self.ajustes.ajuste_linea;
                self.guardar_ajustes();
                let estado = if self.ajustes.ajuste_linea { "activado" } else { "desactivado" };
                self.mensaje(format!("Ajuste de línea {estado}"));
            }
            "ver.vista_previa" => {
                self.vista_previa = !self.vista_previa;
                if !self.vista_previa {
                    self.servidor_previa = None;
                }
            }
            "ver.autocompletado" => {
                self.ajustes.autocompletado = !self.ajustes.autocompletado;
                self.guardar_ajustes();
                let e = if self.ajustes.autocompletado { "activado" } else { "desactivado" };
                self.mensaje(format!("Autocompletado {e}"));
            }
            "ver.abrir_navegador" => self.abrir_previa_de_activo(),
            "editar.completar" => self.pedir_completar = true,
            "editar.plegar" => self.plegar_activo(false, false),
            "editar.desplegar" => self.plegar_activo(true, false),
            "editar.plegar_todo" => self.plegar_activo(false, true),
            "editar.desplegar_todo" => self.plegar_activo(true, true),
            "ver.zoom_mas" | "ver.zoom_menos" => {
                let d = if id == "ver.zoom_mas" { 1.0 } else { -1.0 };
                self.ajustes.tamano_fuente = (self.ajustes.tamano_fuente + d).clamp(8.0, 40.0);
                self.guardar_ajustes();
            }
            "ver.pantalla_completa" => {
                self.pantalla_completa = !self.pantalla_completa;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.pantalla_completa));
            }
            "ver.sintaxis" => self.abrir_paleta(ModoPaleta::Sintaxis, ""),
            "ver.pestana_sig" | "ver.pestana_ant" => {
                let gr = &mut self.grupos[g];
                if !gr.vistas.is_empty() {
                    let n = gr.vistas.len();
                    gr.activa = if id == "ver.pestana_sig" { (gr.activa + 1) % n } else { (gr.activa + n - 1) % n };
                }
                self.enfocar_editor = true;
            }
            "indent.espacios" => {
                if let Some((_, d)) = self.activa() {
                    d.doc.use_spaces = !d.doc.use_spaces;
                }
            }
            "indent.detectar" => {
                if let Some((_, d)) = self.activa() {
                    match crate::indent::detect(&d.doc.text()) {
                        Some((esp, w)) => {
                            d.doc.use_spaces = esp;
                            if w > 0 {
                                d.doc.tab_size = w;
                            }
                            let m = if esp { format!("Indentación detectada: espacios ({})", d.doc.tab_size) } else { "Indentación detectada: tabulaciones".into() };
                            self.mensaje(m);
                        }
                        None => self.mensaje("No se pudo detectar la indentación"),
                    }
                }
            }
            "indent.a_espacios" | "indent.a_tabs" => {
                if let Some((v, d)) = self.activa() {
                    let t = d.doc.text();
                    let n = if id == "indent.a_espacios" { crate::indent::to_spaces(&t, d.doc.tab_size) } else { crate::indent::to_tabs(&t, d.doc.tab_size) };
                    d.doc.use_spaces = id == "indent.a_espacios";
                    if n != t {
                        let head = v.sels.primary().head;
                        let len = d.doc.len();
                        d.doc.apply(&mut v.sels, vec![crate::buffer::Edit::replace(0, len, n)], crate::buffer::EditKind::Other);
                        let line = d.doc.line_of(head.min(d.doc.len()));
                        v.sels = Selections::single(Sel::cursor(d.doc.line_start(line)));
                        v.rev_vista = d.doc.revision;
                    }
                }
            }
            x if x.starts_with("indent.ancho.") => {
                let w: usize = x[13..].parse().unwrap_or(4);
                if let Some((_, d)) = self.activa() {
                    d.doc.tab_size = w;
                    d.filas = None;
                }
            }
            x if x.starts_with("ver.layout.") => {
                self.cambiar_disposicion(Disposicion::desde(&x[11..]));
            }
            x if x.starts_with("ver.grupo.") => {
                let n: usize = x[10..].parse().unwrap_or(1);
                if n <= self.grupos.len() {
                    self.grupo_activo = n - 1;
                    self.enfocar_editor = true;
                }
            }
            x if x.starts_with("ver.mover.") => {
                let n: usize = x[10..].parse().unwrap_or(1);
                if n > self.grupos.len() {
                    // como Sublime: si el grupo no existe, se amplía la disposición
                    self.cambiar_disposicion(match n {
                        2 => Disposicion::Columnas(2),
                        3 => Disposicion::Columnas(3),
                        _ => Disposicion::Rejilla4,
                    });
                }
                self.mover_a_grupo(n - 1, false);
            }
            "tema.seleccionar" => {
                self.abrir_paleta(ModoPaleta::Temas, "");
                // la lista empieza en el tema actual: así abrir el menú no previsualiza otro
                // (antes empezaba en «Auto» y lo aplicaba nada más abrir)
                let sel = self.indice_tema_actual();
                if let Some(p) = &mut self.paleta {
                    p.tema_previo = Some(self.ajustes.tema.clone());
                    p.sel = sel;
                }
            }
            "tema.nuevo" => self.dialogos.push(Dialogo::Entrada { titulo: "Crear tema".into(), etiqueta: "Nombre del tema nuevo:".into(), valor: "Mi tema".into(), accion: AccionEntrada::NuevoTema, enfocar: true }),
            "prefs.ajustes" => {
                let p = self.datos.ajustes();
                if !p.exists() {
                    self.guardar_ajustes();
                }
                self.abrir_archivo(&p);
            }
            "prefs.snippets" => {
                let p = self.datos.snippets();
                self.abrir_archivo(&p);
            }
            "prefs.datos" => abrir_en_sistema(&self.datos.raiz),
            "plugins.recargar" => {
                self.cargar_plugins();
                let n = self.plugins.len();
                let e = self.errores_plugins.len();
                self.mensaje(if e == 0 { format!("{n} plugins cargados") } else { format!("{n} plugins cargados, {e} con errores (ver registro)") });
            }
            "plugins.nuevo" => self.dialogos.push(Dialogo::Entrada { titulo: "Crear plugin".into(), etiqueta: "Nombre de la carpeta del plugin:".into(), valor: "mi-plugin".into(), accion: AccionEntrada::NuevoPlugin, enfocar: true }),
            "plugins.registro" => {
                let mut t = String::from("Registro de plugins\n===================\n\n");
                t.push_str(&format!("Carpeta: {}\n\n", self.datos.plugins().display()));
                for p in &self.plugins {
                    t.push_str(&format!("✔ {} ({}) v{} — {} comandos\n", p.manifiesto.nombre, p.id, p.manifiesto.version, p.comandos.len()));
                }
                for e in &self.errores_plugins {
                    t.push_str(&format!("✘ {e}\n"));
                }
                t.push_str("\nMensajes:\n");
                for l in &self.registro_plugins {
                    t.push_str(l);
                    t.push('\n');
                }
                self.abrir_texto("Registro de plugins", &t, "Plain Text");
            }
            "plugins.carpeta" => {
                let p = self.datos.plugins();
                self.anadir_carpeta(p);
            }
            "ayuda.atajos" => self.abrir_texto("Atajos de Tintero", &texto_atajos(), "Markdown"),
            "ayuda.acerca" => self.dialogos.push(Dialogo::Acerca),
            "gestor.abrir" => self.gestor_abierto = true,
            "gestor.instalar_carpeta" => self.instalar_desde(ctx, true),
            "gestor.instalar_archivo" => self.instalar_desde(ctx, false),
            "editar.copiar" | "editar.cortar" => {
                let cortar = id == "editar.cortar";
                if let Some((v, d)) = self.activa() {
                    let t = if cortar { ops::cut(&mut d.doc, &mut v.sels) } else { ops::copy_text(&d.doc, &v.sels).0 };
                    v.rev_vista = d.doc.revision;
                    crate::util::copiar(ctx, &t);
                }
            }
            "editar.pegar" => {
                self.enfocar_editor = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
            }
            x if x.starts_with("snippet:") => {
                let i: usize = x[8..].parse().unwrap_or(0);
                if let Some(sn) = self.snippets.get(i).cloned() {
                    self.insertar_snippet(&sn, false);
                }
            }
            x if x.starts_with("plugin:") => {
                let mut p = x[7..].splitn(2, ':');
                let pi: usize = p.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                let ci: usize = p.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                self.ejecutar_plugin(pi, ci);
            }
            x if x.starts_with("sintaxis:") => {
                let n = x[9..].to_string();
                if let Some((_, d)) = self.activa() {
                    d.doc.syntax = n;
                }
                self.disparar_evento("al_cambiar_lenguaje");
            }
            x if x.starts_with("asociar:") => {
                let n = x[8..].to_string();
                let ext = self.activa().and_then(|(_, d)| d.doc.path.as_ref().and_then(|p| p.extension()).map(|e| e.to_string_lossy().to_lowercase()));
                match ext {
                    Some(e) => {
                        self.ajustes.asociaciones.insert(e.clone(), n.clone());
                        self.guardar_ajustes();
                        let ids: Vec<DocId> = self.docs.keys().copied().collect();
                        for id in ids {
                            let de = self.docs.get_mut(&id).unwrap();
                            if de.doc.path.as_ref().and_then(|p| p.extension()).map(|x| x.to_string_lossy().to_lowercase()).as_deref() == Some(e.as_str()) {
                                de.doc.syntax = n.clone();
                            }
                        }
                        self.mensaje(format!("Los archivos .{e} se abrirán como {n}"));
                    }
                    None => self.mensaje("El archivo actual no tiene extensión"),
                }
            }
            x if x.starts_with("tema:") => {
                self.tema_preview = None;
                self.ajustes.tema = x[5..].to_string();
                self.guardar_ajustes();
                self.aplicar_tema(ctx);
            }
            _ => self.mensaje(format!("Comando desconocido: {id}")),
        }
    }

    /// Edición sobre la vista activa.
    pub fn editar(&mut self, f: impl FnOnce(&mut crate::buffer::Document, &mut Selections)) {
        if let Some((v, d)) = self.activa() {
            f(&mut d.doc, &mut v.sels);
            v.rev_vista = d.doc.revision;
            v.revelar = true;
        }
    }

    pub fn mover(&mut self, f: impl FnOnce(&crate::buffer::Document, &mut Selections)) {
        if let Some((v, d)) = self.activa() {
            f(&d.doc, &mut v.sels);
            d.doc.break_undo();
            v.revelar = true;
        }
    }

    pub fn abrir_texto(&mut self, titulo: &str, texto: &str, sintaxis: &str) {
        let mut d = Document::new(texto);
        d.syntax = sintaxis.into();
        d.untitled_name = titulo.into();
        let id = self.nuevo_doc(d);
        self.nueva_vista(id, self.grupo_activo);
    }

    pub fn abrir_paleta(&mut self, modo: ModoPaleta, texto: &str) {
        self.paleta = Some(Paleta_ { modo, texto: texto.into(), sel: 0, enfocar: true, tema_previo: None });
        if self.archivos_proyecto.as_ref().is_none_or(|(t, _)| t.elapsed().as_secs() > 10) {
            self.archivos_proyecto = Some((Instant::now(), listar_proyecto(&self.carpetas, &self.ajustes.archivos_ocultos)));
        }
    }

    /// Inserta un snippet en todos los cursores; `quitar_disparador` borra la palabra escrita antes.
    pub fn insertar_snippet(&mut self, sn: &Snippet, quitar_disparador: bool) {
        let disp_len = sn.disparador.chars().count();
        let Some((v, d)) = self.activa() else { return };
        let unidad = ops::indent_unit(&d.doc);
        let mut edits = Vec::new();
        let mut paradas: Vec<Vec<(usize, usize)>> = Vec::new();
        let mut delta: isize = 0;
        for s in v.sels.v.clone() {
            let start = if quitar_disparador { s.head - disp_len } else { s.start() };
            let end = if quitar_disparador { s.head } else { s.end() };
            let line = d.doc.line_of(start);
            let sang: String = d.doc.line_string(line).chars().take_while(|c| *c == ' ' || *c == '\t').collect();
            let selt = if quitar_disparador { String::new() } else { d.doc.slice(s.start(), s.end()) };
            let e = crate::snippets::expandir(&sn.contenido, &sang, &unidad, &selt);
            let base = (start as isize + delta) as usize;
            for (gi, g) in e.stops.iter().enumerate() {
                if paradas.len() <= gi {
                    paradas.push(vec![]);
                }
                for &(a, b) in g {
                    paradas[gi].push((base + a, base + b));
                }
            }
            let n = e.text.chars().count();
            delta += n as isize - (end - start) as isize;
            let (a0, b0) = e.stops.first().and_then(|g| g.first()).copied().unwrap_or((n, n));
            edits.push(crate::buffer::Edit { start, end, text: e.text, sel_anchor: a0, sel_head: b0 });
        }
        d.doc.apply(&mut v.sels, edits, crate::buffer::EditKind::Other);
        let grupos: Vec<Selections> = paradas.into_iter().map(|g| {
            let mut s = Selections { v: g.into_iter().map(|(a, b)| Sel::new(a, b)).collect(), primary: 0 };
            s.normalize();
            s
        }).collect();
        if let Some(first) = grupos.first() {
            v.sels = first.clone();
        }
        v.snippet = if grupos.len() > 1 { Some(SesionSnippet { grupos, siguiente: 1, rev: d.doc.revision }) } else { None };
        v.rev_vista = d.doc.revision;
        v.revelar = true;
    }

    pub fn ejecutar_plugin(&mut self, pi: usize, ci: usize) {
        self.ejecutar_plugin_con(pi, ci, vec![]);
    }

    pub fn ejecutar_plugin_con(&mut self, pi: usize, ci: usize, respuestas: Vec<String>) {
        let Some(p) = self.plugins.get(pi) else { return };
        let Some(cmd) = p.comandos.get(ci).cloned() else { return };
        let por_sel = cmd.modo.as_deref() == Some("por_seleccion");
        let vid = self.vista_activa_id();
        let Some(vid) = vid else { return };
        let did = self.vistas[&vid].doc;
        {
            let v = self.vistas.get_mut(&vid).unwrap();
            let d = self.docs.get_mut(&did).unwrap();
            d.doc.transform(&mut v.sels, v.rev_vista);
            v.rev_vista = d.doc.revision;
        }
        let (sels, texto, lenguaje, archivo) = {
            let d = &self.docs[&did].doc;
            let v = &self.vistas[&vid];
            (v.sels.clone(), d.text(), d.syntax.clone(), d.path.as_ref().and_then(|p| p.file_name()).map(|f| f.to_string_lossy().to_string()).unwrap_or_default())
        };
        let textos: Vec<String> = sels.v.iter().map(|s| self.docs[&did].doc.slice(s.start(), s.end())).collect();
        let (lin, col) = self.docs[&did].doc.pos_to_line_vcol(sels.primary().head);
        let base = crate::plugins::Contexto {
            seleccion: textos[sels.primary].clone(),
            selecciones: textos.clone(),
            texto: texto.clone(),
            lenguaje,
            archivo,
            linea: lin as i64 + 1,
            columna: col as i64 + 1,
            posicion: sels.primary().head as i64,
            respuestas: respuestas.clone(),
            ..Default::default()
        };
        let mut resultados = Vec::new();
        let p = &self.plugins[pi];
        if por_sel {
            for t in &textos {
                let mut c = base.clone();
                c.seleccion = t.clone();
                resultados.push(p.ejecutar(&cmd.funcion, c));
            }
        } else {
            resultados.push(p.ejecutar(&cmd.funcion, base));
        }
        let mut edits = Vec::new();
        let mut nuevo_texto = None;
        let mut msg = None;
        let mut cursor_out: Option<crate::plugins::Contexto> = None;
        for (i, r) in resultados.into_iter().enumerate() {
            match r {
                Err(e) => {
                    self.registro_plugins.push(format!("[error] {e}"));
                    self.mensaje(format!("Plugin detenido: {e}"));
                    return;
                }
                Ok(o) => {
                    if o.peticion.is_some() {
                        self.aplicar_salida_plugin(vid, o, "", pi, Some(ci));
                        return;
                    }
                    for l in &o.registro {
                        self.registro_plugins.push(format!("[{}] {l}", p.id));
                    }
                    cursor_out = Some(o.clone());
                    if o.mensaje.is_some() {
                        msg = o.mensaje.clone();
                    }
                    if let Some(t) = o.nuevo_texto {
                        nuevo_texto = Some(t);
                    }
                    let targets: Vec<usize> = if por_sel { vec![i] } else { (0..sels.v.len()).collect() };
                    if let Some(ns) = &o.nuevas_selecciones {
                        for (k, &si) in targets.iter().enumerate() {
                            if let Some(t) = ns.get(if por_sel { 0 } else { k }) {
                                let s = sels.v[si];
                                let n = t.chars().count();
                                edits.push(crate::buffer::Edit { start: s.start(), end: s.end(), text: t.clone(), sel_anchor: 0, sel_head: n });
                            }
                        }
                    } else if let Some(t) = &o.nueva_seleccion {
                        let si = if por_sel { i } else { sels.primary };
                        let s = sels.v[si];
                        let n = t.chars().count();
                        edits.push(crate::buffer::Edit { start: s.start(), end: s.end(), text: t.clone(), sel_anchor: 0, sel_head: n });
                    } else if let Some(t) = &o.insertar {
                        for &si in &targets {
                            let s = sels.v[si];
                            edits.push(crate::buffer::Edit::replace(s.start(), s.end(), t.clone()));
                        }
                    }
                }
            }
        }
        let v = self.vistas.get_mut(&vid).unwrap();
        let d = self.docs.get_mut(&did).unwrap();
        if let Some(t) = nuevo_texto {
            if t != texto {
                let len = d.doc.len();
                let head = v.sels.primary().head;
                d.doc.apply(&mut v.sels, vec![crate::buffer::Edit::replace(0, len, t)], crate::buffer::EditKind::Other);
                v.sels = Selections::single(Sel::cursor(head.min(d.doc.len())));
            }
        } else if !edits.is_empty() {
            if edits.len() < sels.v.len() {
                // mantiene las selecciones no tocadas
                let mut s = sels.clone();
                ops::apply_keep(&mut d.doc, &mut s, edits);
                v.sels = s;
            } else {
                d.doc.apply(&mut v.sels, edits, crate::buffer::EditKind::Other);
            }
        }
        v.rev_vista = d.doc.revision;
        v.revelar = true;
        if let Some(o) = cursor_out {
            // cursor / selecciones sin volver a tocar el texto
            let sin_texto = crate::plugins::Contexto {
                nuevo_texto: None,
                nueva_seleccion: None,
                nuevas_selecciones: None,
                insertar: None,
                mensaje: o.mensaje.clone(),
                registro: vec![],
                ir_a: o.ir_a,
                seleccionar: o.seleccionar,
                anadir_cursores: o.anadir_cursores,
                ..Default::default()
            };
            drop(v);
            drop(d);
            self.aplicar_salida_plugin(vid, sin_texto, "", pi, Some(ci));
        } else if let Some(m) = msg {
            self.mensaje(m);
        }
    }

    // ---------------- búsqueda ----------------

    pub fn coincidencias(&mut self) -> Vec<(usize, usize)> {
        let Some(vid) = self.vista_activa_id() else { return vec![] };
        let did = self.vistas[&vid].doc;
        let b = &self.busqueda;
        if b.texto.is_empty() {
            return vec![];
        }
        let clave = format!("{}\u{1}{}{}{}", b.texto, b.mayus as u8, b.regex as u8, b.palabra as u8);
        let de = &self.docs[&did];
        if let Some((d, r, k, v)) = &b.cache {
            if *d == did && *r == de.doc.revision && *k == clave {
                return v.clone();
            }
        }
        let (res, err) = buscar_en(&de.doc, &b.texto, b.mayus, b.regex, b.palabra);
        self.busqueda.error = err;
        self.busqueda.cache = Some((did, de.doc.revision, clave, res.clone()));
        res
    }

    pub fn buscar_siguiente(&mut self, atras: bool) {
        if self.busqueda.texto.is_empty() {
            self.busqueda.visible = true;
            self.busqueda.enfocar = true;
            return;
        }
        let m = self.coincidencias();
        if m.is_empty() {
            self.mensaje("Sin coincidencias");
            return;
        }
        if let Some((v, _)) = self.activa() {
            let p = v.sels.primary();
            let sig = if atras {
                m.iter().rev().find(|x| x.0 < p.start()).or(m.last())
            } else {
                m.iter().find(|x| x.0 >= p.end() && !(x.0 == p.start() && x.1 == p.end())).or(m.first())
            };
            if let Some(&(a, b)) = sig {
                v.sels = Selections::single(Sel::new(a, b));
                v.revelar = true;
                let did = v.doc;
                if let Some(de) = self.docs.get_mut(&did) {
                    crate::plegado::desplegar_en(&mut de.plegados, de.doc.line_of(a));
                }
            }
        }
    }

    pub fn buscar_todo(&mut self) {
        let m = self.coincidencias();
        if m.is_empty() {
            return;
        }
        if let Some((v, d)) = self.activa() {
            for &(a, _) in &m {
                crate::plegado::desplegar_en(&mut d.plegados, d.doc.line_of(a));
            }
            v.sels = Selections { v: m.iter().map(|&(a, b)| Sel::new(a, b)).collect(), primary: 0 };
            v.revelar = true;
        }
        self.enfocar_editor = true;
    }

    pub fn reemplazar(&mut self, todo: bool) {
        let m = self.coincidencias();
        let (re, txt) = (self.busqueda.regex, self.busqueda.reemplazo.clone());
        let patron = self.patron_regex();
        let Some((v, d)) = self.activa() else { return };
        let calc = |orig: &str| -> String {
            if re {
                if let Some(r) = &patron {
                    return r.replace(orig, txt.as_str()).into_owned();
                }
            }
            txt.clone()
        };
        if todo {
            let edits: Vec<crate::buffer::Edit> = m.iter().map(|&(a, b)| crate::buffer::Edit::replace(a, b, calc(&d.doc.slice(a, b)))).collect();
            let n = edits.len();
            let mut s = v.sels.clone();
            ops::apply_keep(&mut d.doc, &mut s, edits);
            v.sels = s;
            v.rev_vista = d.doc.revision;
            self.mensaje(format!("{n} reemplazos"));
        } else {
            let p = v.sels.primary();
            if m.iter().any(|&(a, b)| a == p.start() && b == p.end()) {
                let t = calc(&d.doc.slice(p.start(), p.end()));
                d.doc.apply(&mut v.sels, vec![crate::buffer::Edit::replace(p.start(), p.end(), t)], crate::buffer::EditKind::Other);
                v.rev_vista = d.doc.revision;
            }
            self.buscar_siguiente(false);
        }
    }

    fn patron_regex(&self) -> Option<regex::Regex> {
        let b = &self.busqueda;
        let mut p = if b.regex { b.texto.clone() } else { regex::escape(&b.texto) };
        if b.palabra {
            p = format!(r"\b(?:{p})\b");
        }
        regex::RegexBuilder::new(&p).case_insensitive(!b.mayus).multi_line(true).build().ok()
    }

    // ---------------- fotograma ----------------

    pub fn frame(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        // tema del sistema (Auto)
        let st = ctx.system_theme().map(|t| t == egui::Theme::Dark);
        if st.is_some() && st != self.tema_oscuro_sistema {
            self.tema_oscuro_sistema = st;
            if self.ajustes.tema == "Auto" {
                self.aplicar_tema(ctx);
            }
        }
        // si el selector de temas se cerró por otro camino, se quita la previsualización
        if self.tema_preview.is_some() && !self.paleta.as_ref().is_some_and(|p| p.modo == ModoPaleta::Temas) {
            self.tema_preview = None;
            self.aplicar_tema(ctx);
        }
        self.vigilar(ctx);
        self.avisar_hooks_de_vista();
        self.refrescar_git();
        if let Some(t) = &mut self.terminal {
            if t.bombear() {
                ctx.request_repaint();
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(if self.terminal.is_some() && self.terminal_visible { 60 } else { 500 }));

        // archivos soltados
        let soltados: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        for p in soltados {
            self.abrir_archivo(&p);
        }

        // medidas de la fuente del editor
        let fid = egui::FontId::monospace(self.ajustes.tamano_fuente);
        let (cw, lh) = ctx.fonts_mut(|f| (f.glyph_width(&fid, 'M'), f.row_height(&fid)));
        self.char_w = cw;
        self.line_h = (lh * 1.25).round();

        let editor_id = egui::Id::new(("editor", self.grupo_activo));
        let enfocado = ctx.memory(|m| m.focused());
        let editor_enfocado = enfocado == Some(editor_id) || enfocado.is_none();
        let terminal_enfocado = enfocado == Some(egui::Id::new("terminal"));
        if self.paleta.is_none() && self.dialogos.is_empty() {
            let cmds = self.atajos_fotograma(ctx, editor_enfocado, terminal_enfocado);
            for c in cmds {
                if c == "paleta" && self.paleta.is_some() {
                    self.paleta = None;
                    continue;
                }
                self.ejecutar(ctx, &c);
            }
        } else if self.paleta.is_some() && ctx.input_mut(|i| i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::P)) {
            self.cerrar_paleta(ctx);
        }

        self.menu_superior(ui);
        self.barra_estado(ui);
        if self.busqueda.visible {
            self.barra_busqueda(ui);
        }
        if self.terminal_visible {
            self.panel_terminal(ui);
        }
        if self.barra_lateral {
            self.panel_lateral_ui(ui);
        }
        if self.vista_previa {
            self.panel_previa_ui(ui);
        }
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let r = ui.available_rect_before_wrap();
            self.grupos_ui(ui, r);
        });
        if self.paleta.is_some() {
            self.paleta_ui(ctx);
        }
        self.dialogos_ui(ctx);

        if self.enfocar_editor && self.paleta.is_none() && self.dialogos.is_empty() {
            self.enfocar_editor = false;
            let id = egui::Id::new(("editor", self.grupo_activo));
            ctx.memory_mut(|m| m.request_focus(id));
        }

        // título de la ventana
        let titulo = {
            let base = self.vista_activa_id().and_then(|v| self.vistas.get(&v)).and_then(|v| self.docs.get(&v.doc)).map(|d| {
                let p = d.doc.path.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|| d.doc.title());
                format!("{}{}", p, if d.doc.is_dirty() { " •" } else { "" })
            });
            let carpeta = self.carpetas.first().and_then(|c| c.file_name()).map(|f| format!(" ({})", f.to_string_lossy())).unwrap_or_default();
            match base {
                Some(b) => format!("{b}{carpeta} - Tintero"),
                None => "Tintero".into(),
            }
        };
        if titulo != self.titulo {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(titulo.clone()));
            self.titulo = titulo;
        }

        // cierre: se guarda la sesión con lo no guardado (como «hot exit»)
        if ctx.input(|i| i.viewport().close_requested()) {
            self.guardar_sesion(ctx);
        }
        // guardado periódico de la sesión
        // (cada 3 s, solo si ha cambiado; protege lo no guardado ante un cierre inesperado)
        if self.sesion_ultima.0.elapsed().as_secs() >= 3 {
            let s = serde_json::to_string(&self.sesion_actual(ctx)).unwrap_or_default();
            if s != self.sesion_ultima.1 {
                self.guardar_sesion(ctx);
                self.sesion_ultima.1 = s;
            }
            self.sesion_ultima.0 = Instant::now();
        }
    }


    pub fn abrir_previa_de_activo(&mut self) {
        let Some(vid) = self.vista_activa_id() else {
            self.mensaje("No hay un archivo abierto");
            return;
        };
        let did = self.vistas[&vid].doc;
        let de = &self.docs[&did];
        let texto = de.doc.text();
        let nombre = de.doc.title();
        let ruta = de.doc.path.clone();
        let md = crate::marcado::tipo_previa(&de.doc.syntax, Some(&nombre)) == Some("md");
        if crate::marcado::tipo_previa(&de.doc.syntax, Some(&nombre)).is_none() {
            self.mensaje("La vista previa en el navegador es para Markdown y HTML");
            return;
        }
        self.vista_previa = true;
        self.abrir_previa_navegador(&texto, &nombre, md, ruta.as_deref());
    }

    pub fn plegar_activo(&mut self, desplegar: bool, todo: bool) {
        let Some(vid) = self.vista_activa_id() else { return };
        let did = self.vistas[&vid].doc;
        let de = self.docs.get_mut(&did).unwrap();
        if todo {
            if desplegar {
                crate::plegado::desplegar_todo(&mut de.plegados);
            } else {
                let r = crate::plegado::regiones(&de.doc);
                de.plegado_gen = Some((de.doc.revision, de.doc.syntax.clone(), r.clone()));
                crate::plegado::plegar_todo(&mut de.plegados, &r);
            }
        } else {
            let r = crate::plegado::regiones(&de.doc);
            de.plegado_gen = Some((de.doc.revision, de.doc.syntax.clone(), r.clone()));
            let linea = {
                let v = &self.vistas[&vid];
                de.doc.line_of(v.sels.primary().head)
            };
            if desplegar {
                if crate::plegado::esta_plegada(&de.plegados, linea) {
                    crate::plegado::alternar(&mut de.plegados, &r, linea);
                } else if crate::plegado::linea_oculta(&de.plegados, linea) {
                    crate::plegado::desplegar_en(&mut de.plegados, linea);
                } else {
                    // despliega el bloque que empieza aquí, o el padre si ya está abierto
                    crate::plegado::alternar(&mut de.plegados, &r, linea);
                    // si no estaba plegado, alternar lo pliega: lo deshacemos y desplegamos el padre
                    if crate::plegado::esta_plegada(&de.plegados, linea) {
                        crate::plegado::alternar(&mut de.plegados, &r, linea);
                    }
                }
            } else {
                crate::plegado::alternar(&mut de.plegados, &r, linea);
            }
        }
        if let Some(v) = self.vistas.get_mut(&vid) {
            v.revelar = true;
        }
    }

    pub fn desplegar_pos(&mut self, pos: usize) {
        let Some(vid) = self.vista_activa_id() else { return };
        let did = self.vistas[&vid].doc;
        let de = self.docs.get_mut(&did).unwrap();
        let l = de.doc.line_of(pos);
        crate::plegado::desplegar_en(&mut de.plegados, l);
    }

    /// Atajos de plugins que no chocan con los integrados (ni, por defecto, con AltGr).
    pub fn atajos_plugins_efectivos(&self) -> Vec<(crate::atajo::Atajo, String)> {
        let integrados: Vec<(crate::atajo::Atajo, &str)> = atajos()
            .into_iter()
            .map(|(a, id)| (crate::atajo::Atajo { ctrl: a.ctrl, shift: a.shift, alt: a.alt, tecla: a.tecla }, id))
            .collect();
        let mut out = Vec::new();
        let mut usados = std::collections::HashSet::new();
        for (pi, p) in self.plugins.iter().enumerate() {
            for (ci, c) in p.comandos.iter().enumerate() {
                let clave = format!("{}.{}", p.id, c.funcion);
                let raw = self.ajustes.atajos_plugins.get(&clave).cloned().or_else(|| c.atajo.clone());
                let Some(raw) = raw else { continue };
                if raw.trim().is_empty() {
                    continue;
                }
                let Ok(at) = crate::atajo::parsear(&raw) else { continue };
                let choca = integrados.iter().any(|(a, _)| a == &at) || usados.contains(&(at.ctrl, at.shift, at.alt, format!("{:?}", at.tecla)));
                let altgr_bloqueado = at.choca_con_altgr() && !self.ajustes.atajos_plugins.contains_key(&clave);
                if choca || altgr_bloqueado {
                    continue;
                }
                usados.insert((at.ctrl, at.shift, at.alt, format!("{:?}", at.tecla)));
                out.push((at, format!("plugin:{pi}:{ci}")));
            }
        }
        out
    }

    pub fn refrescar_avisos_atajos(&mut self) {
        let integrados: Vec<(crate::atajo::Atajo, &str)> = atajos()
            .into_iter()
            .map(|(a, id)| (crate::atajo::Atajo { ctrl: a.ctrl, shift: a.shift, alt: a.alt, tecla: a.tecla }, id))
            .collect();
        let mut avisos = Vec::new();
        let mut lista = Vec::new();
        for p in &self.plugins {
            for c in &p.comandos {
                let clave = format!("{}.{}", p.id, c.funcion);
                let raw = self.ajustes.atajos_plugins.get(&clave).cloned().or_else(|| c.atajo.clone());
                let Some(raw) = raw else { continue };
                if raw.trim().is_empty() { continue; }
                match crate::atajo::parsear(&raw) {
                    Ok(at) => {
                        avisos.extend(crate::atajo::avisos(&at, &p.id, &c.titulo, &integrados));
                        lista.push((p.id.clone(), c.titulo.clone(), at));
                    }
                    Err(e) => avisos.push(format!("{}: atajo de «{}»: {e}", p.id, c.titulo)),
                }
            }
        }
        avisos.extend(crate::atajo::avisos_entre_plugins(&lista));
        self.avisos_atajos = avisos;
    }

    pub fn disparar_evento(&mut self, ev: &str) -> bool {
        let ids: Vec<usize> = (0..self.plugins.len()).collect();
        let mut ok = true;
        for pi in ids {
            let Some(f) = self.plugins[pi].funcion_evento(ev) else { continue };
            if !self.ejecutar_evento(pi, &f, ev) {
                ok = false;
                if ev == "antes_de_guardar" {
                    break;
                }
            }
        }
        ok
    }

    fn ejecutar_evento(&mut self, pi: usize, funcion: &str, ev: &str) -> bool {
        let vid = self.vista_activa_id();
        let Some(vid) = vid else { return true };
        let ctx = self.contexto_plugin(vid);
        let r = self.plugins[pi].ejecutar(funcion, ctx);
        match r {
            Err(e) => {
                self.registro_plugins.push(format!("[error] {e}"));
                if ev == "antes_de_guardar" {
                    self.mensaje(format!("Plugin detenido antes de guardar: {e}"));
                    return false;
                }
                true
            }
            Ok(o) => {
                self.aplicar_salida_plugin(vid, o, ev, pi, None);
                true
            }
        }
    }

    fn avisar_hooks_de_vista(&mut self) {
        let actual = self.vista_activa_id().and_then(|vid| {
            let g = self.grupo_activo;
            let i = self.grupos.get(g)?.activa;
            let v = self.vistas.get(&vid)?;
            let sx = self.docs.get(&v.doc)?.doc.syntax.clone();
            Some((g, i, vid, sx))
        });
        let Some((g, i, vid, sx)) = actual else { return };
        let prev = self.pestana_hook.replace((g, i, vid));
        if prev.is_some() && prev != Some((g, i, vid)) {
            self.disparar_evento("al_cambiar_pestaña");
        }
        let prev_l = self.lenguaje_hook.replace((vid, sx.clone()));
        if prev_l.as_ref().is_some_and(|(v, s)| *v == vid && *s != sx) {
            self.disparar_evento("al_cambiar_lenguaje");
        }
    }

    fn contexto_plugin(&self, vid: ViewId) -> crate::plugins::Contexto {
        let v = &self.vistas[&vid];
        let d = &self.docs[&v.doc].doc;
        let sels = v.sels.clone();
        let textos: Vec<String> = sels.v.iter().map(|s| d.slice(s.start(), s.end())).collect();
        let (lin, col) = d.pos_to_line_vcol(sels.primary().head);
        crate::plugins::Contexto {
            seleccion: textos.get(sels.primary).cloned().unwrap_or_default(),
            selecciones: textos,
            texto: d.text(),
            lenguaje: d.syntax.clone(),
            archivo: d.path.as_ref().and_then(|p| p.file_name()).map(|f| f.to_string_lossy().to_string()).unwrap_or_default(),
            linea: lin as i64 + 1,
            columna: col as i64 + 1,
            posicion: sels.primary().head as i64,
            ..Default::default()
        }
    }

    fn aplicar_salida_plugin(&mut self, vid: ViewId, o: crate::plugins::Contexto, ev: &str, pi: usize, ci: Option<usize>) -> bool {
        let p_id = self.plugins.get(pi).map(|p| p.id.clone()).unwrap_or_default();
        for l in &o.registro {
            self.registro_plugins.push(format!("[{p_id}] {l}"));
        }
        if let Some(pet) = o.peticion {
            self.peticion_plugin = Some(PeticionPlugin { plugin: pi, comando: ci, evento: if ev.is_empty() { None } else { Some(ev.into()) }, respuestas: o.respuestas });
            match pet {
                crate::plugins::Peticion::Texto { titulo, etiqueta, valor } => {
                    self.dialogos.push(Dialogo::Entrada { titulo, etiqueta, valor, accion: AccionEntrada::PluginPregunta, enfocar: true });
                }
                crate::plugins::Peticion::Lista { titulo, opciones } => {
                    self.dialogos.push(Dialogo::ListaPlugin { titulo, opciones, sel: 0 });
                }
            }
            return false;
        }
        let did = self.vistas[&vid].doc;
        let permitir_texto = ev.is_empty() || ev == "antes_de_guardar" || ev == "al_abrir";
        let v = self.vistas.get_mut(&vid).unwrap();
        let d = self.docs.get_mut(&did).unwrap();
        let texto_antes = d.doc.text();
        if permitir_texto {
            if let Some(t) = &o.nuevo_texto {
                if t != &texto_antes {
                    let len = d.doc.len();
                    let head = v.sels.primary().head;
                    d.doc.apply(&mut v.sels, vec![crate::buffer::Edit::replace(0, len, t.clone())], crate::buffer::EditKind::Other);
                    v.sels = Selections::single(Sel::cursor(head.min(d.doc.len())));
                }
            }
        }
        // cursor / selecciones
        let line_start = |l: usize| d.doc.line_start(l);
        let line_len = |l: usize| d.doc.line_len(l);
        let nlin = d.doc.line_count();
        let pos = |l: i64, c: i64| crate::plugins::pos_linea_col(nlin, line_start, line_len, l, c);
        if let Some((l1, c1, l2, c2)) = o.seleccionar {
            v.sels.set_single(Sel::new(pos(l1, c1), pos(l2, c2)));
        } else if let Some((l, c)) = o.ir_a {
            v.sels.set_single(Sel::cursor(pos(l, c)));
        }
        for (l, c) in &o.anadir_cursores {
            v.sels.push(Sel::cursor(pos(*l, *c)));
        }
        v.rev_vista = d.doc.revision;
        v.revelar = true;
        if let Some(m) = o.mensaje {
            self.mensaje(m);
        }
        true
    }

    pub fn continuar_plugin_con(&mut self, respuesta: String) {
        let Some(mut pet) = self.peticion_plugin.take() else { return };
        pet.respuestas.push(respuesta);
        let vid = self.vista_activa_id();
        let Some(vid) = vid else { return };
        if let Some(ci) = pet.comando {
            // reejecuta el comando con las respuestas ya dadas
            self.ejecutar_plugin_con(pet.plugin, ci, pet.respuestas);
        } else if let Some(ev) = pet.evento {
            if let Some(f) = self.plugins.get(pet.plugin).and_then(|p| p.funcion_evento(&ev)) {
                let mut ctx = self.contexto_plugin(vid);
                ctx.respuestas = pet.respuestas;
                match self.plugins[pet.plugin].ejecutar(&f, ctx) {
                    Ok(o) => { self.aplicar_salida_plugin(vid, o, &ev, pet.plugin, None); }
                    Err(e) => self.mensaje(format!("Plugin detenido: {e}")),
                }
            }
        }
    }

    pub fn cerrar_paleta(&mut self, ctx: &egui::Context) {
        if self.paleta.take().is_some() && self.tema_preview.take().is_some() {
            // Esc o clic fuera: se vuelve al tema guardado
            self.aplicar_tema(ctx);
        }
        self.enfocar_editor = true;
    }
}

/// Busca coincidencias; devuelve (rangos en caracteres, error de regex).
pub fn buscar_en(d: &crate::buffer::Document, q: &str, mayus: bool, re: bool, palabra: bool) -> (Vec<(usize, usize)>, Option<String>) {
    let mut p = if re { q.to_string() } else { regex::escape(q) };
    if palabra {
        p = format!(r"\b(?:{p})\b");
    }
    let r = match regex::RegexBuilder::new(&p).case_insensitive(!mayus).multi_line(true).build() {
        Ok(r) => r,
        Err(e) => return (vec![], Some(e.to_string().lines().last().unwrap_or("regex no válida").to_string())),
    };
    let t = d.text();
    let mut v = Vec::new();
    for m in r.find_iter(&t).take(100_000) {
        if m.start() == m.end() {
            continue;
        }
        v.push((d.rope.byte_to_char(m.start()), d.rope.byte_to_char(m.end())));
    }
    (v, None)
}

pub fn abrir_en_sistema(p: &Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(p).spawn();
    #[cfg(not(windows))]
    let _ = std::process::Command::new("xdg-open").arg(p).spawn();
}

pub fn abrir_url(url: &str) {
    #[cfg(windows)]
    let _ = std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

pub fn listar_proyecto(carpetas: &[PathBuf], ocultos: &[String]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut pila: Vec<(PathBuf, usize)> = carpetas.iter().map(|c| (c.clone(), 0)).collect();
    while let Some((d, prof)) = pila.pop() {
        if prof > 12 || out.len() > 20_000 {
            break;
        }
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if ocultos.iter().any(|o| o == &n) {
                continue;
            }
            let p = e.path();
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                pila.push((p, prof + 1));
            } else {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

pub fn texto_atajos() -> String {
    let mut t = String::from("# Atajos de teclado de Tintero\n\n");
    for (_, titulo, atajo, _) in COMANDOS {
        if !atajo.is_empty() {
            t.push_str(&format!("- {atajo:<18} {titulo}\n"));
        }
    }
    t.push_str("\n## En el editor\n\n- Ctrl+clic            Añadir cursor\n- Alt+arrastrar        Selección en columna\n- Botón central+arrastrar  Selección en columna\n- Doble clic          Seleccionar palabra (triple: línea)\n- Tab tras un disparador  Expandir snippet (p. ej. lorem, html5, php, fn)\n- Tab / Mayús+Tab     Saltar entre los campos del snippet\n- Esc                 Volver a un solo cursor\n- Ctrl+Retroceso/Supr Borrar palabra\n- Ctrl+↑/↓            Desplazar sin mover el cursor\n- Ctrl+Mayús+P        Paleta de comandos (escribe «Snippet:» para ver los snippets)\n");
    t
}

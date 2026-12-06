//! Paleta de comandos, diálogos y gestor de temas y plugins.
use super::comandos::COMANDOS;
use super::*;
use eframe::egui::{pos2, vec2, Align2, FontId, RichText, Sense, Stroke};

impl App {
    pub fn elementos_paleta(&self, modo: &ModoPaleta) -> Vec<(String, String, String)> {
        // (título, id, texto a la derecha)
        let mut v = Vec::new();
        match modo {
            ModoPaleta::Comandos => {
                for (id, t, a, _) in COMANDOS {
                    v.push((t.to_string(), id.to_string(), a.to_string()));
                }
                v.push(("Gestor de temas y plugins".into(), "gestor.abrir".into(), String::new()));
                v.push(("Gestor: Instalar tema o plugin desde carpeta…".into(), "gestor.instalar_carpeta".into(), String::new()));
                v.push(("Gestor: Instalar tema o plugin desde archivo (.json/.zip)…".into(), "gestor.instalar_archivo".into(), String::new()));
                for (i, s) in self.snippets.iter().enumerate() {
                    v.push((format!("Snippet: {}", s.nombre), format!("snippet:{i}"), format!("{},tab", s.disparador)));
                }
                for (pi, p) in self.plugins.iter().enumerate() {
                    for (ci, c) in p.comandos.iter().enumerate() {
                        let at = c.atajo.clone().unwrap_or_default();
                        let der = if at.is_empty() { p.manifiesto.nombre.clone() } else { format!("{} · {}", p.manifiesto.nombre, at) };
                        v.push((format!("Plugin: {}", c.titulo), format!("plugin:{pi}:{ci}"), der));
                    }
                }
                for n in self.sx.nombres() {
                    v.push((format!("Sintaxis: {n}"), format!("sintaxis:{n}"), String::new()));
                }
            }
            ModoPaleta::Sintaxis => {
                for n in self.sx.nombres() {
                    v.push((n.clone(), format!("sintaxis:{n}"), String::new()));
                }
            }
            ModoPaleta::Temas => {
                v.push(("Auto".into(), "tema:Auto".into(), "sigue el modo claro/oscuro de Windows".into()));
                for t in &self.temas {
                    if self.ajustes.temas_desactivados.contains(&t.nombre) && self.ajustes.tema != t.nombre {
                        continue;
                    }
                    v.push((t.nombre.clone(), format!("tema:{}", t.nombre), if t.oscuro { "oscuro".into() } else { "claro".into() }));
                }
            }
            ModoPaleta::IrALinea => {}
            ModoPaleta::Archivos => {
                if let Some((_, lista)) = &self.archivos_proyecto {
                    for p in lista.iter().take(20_000) {
                        let rel = self.carpetas.iter().find_map(|c| p.strip_prefix(c).ok().map(|r| r.to_string_lossy().to_string())).unwrap_or_else(|| p.to_string_lossy().to_string());
                        v.push((rel, format!("abrir:{}", p.to_string_lossy()), String::new()));
                    }
                }
            }
        }
        v
    }

    /// Posición del tema guardado en la lista del selector de temas (0 = «Auto»).
    pub fn indice_tema_actual(&self) -> usize {
        let id = format!("tema:{}", self.ajustes.tema);
        self.elementos_paleta(&ModoPaleta::Temas).iter().position(|e| e.1 == id).unwrap_or(0)
    }

    pub fn paleta_ui(&mut self, ctx: &egui::Context) {
        let Some(modo) = self.paleta.as_ref().map(|p| p.modo.clone()) else { return };
        let todos = self.elementos_paleta(&modo);
        let pal = self.pal.clone();
        let screen = ctx.content_rect();
        let ancho = (screen.width() * 0.5).clamp(420.0, 720.0);
        let mut elegir: Option<String> = None;
        let mut cerrar = false;
        let mut previsualizar: Option<String> = None;
        let (texto, sel_actual, tema_guardado) = {
            let p = self.paleta.as_ref().unwrap();
            (p.texto.clone(), p.sel, p.tema_previo.clone().map(|t| format!("tema:{t}")))
        };
        let mut filtrados: Vec<(i32, usize)> = if modo == ModoPaleta::IrALinea {
            vec![]
        } else {
            todos.iter().enumerate().filter_map(|(i, (t, _, d))| {
                let s = crate::util::fuzzy(&texto, t).or_else(|| crate::util::fuzzy(&texto, &format!("{t} {d}")).map(|x| x - 50))?;
                Some((s, i))
            }).collect()
        };
        if !texto.is_empty() {
            filtrados.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        }
        filtrados.truncate(400);
        let n = filtrados.len();
        let mut sel = sel_actual.min(n.saturating_sub(1));
        let (arriba, abajo, intro, esc) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            )
        });
        if arriba && sel > 0 {
            sel -= 1;
        }
        if abajo && sel + 1 < n {
            sel += 1;
        }
        if esc {
            cerrar = true;
        }
        if intro {
            if modo == ModoPaleta::IrALinea {
                elegir = Some(format!("linea:{texto}"));
            } else if let Some(&(_, i)) = filtrados.get(sel) {
                elegir = Some(todos[i].1.clone());
            }
        }
        let cambio_sel = arriba || abajo;
        let area = egui::Area::new(egui::Id::new("paleta")).order(egui::Order::Foreground).fixed_pos(pos2(screen.center().x - ancho / 2.0, screen.top() + 44.0)).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).fill(pal.panel).stroke(Stroke::new(1.0, pal.borde)).inner_margin(8).corner_radius(6).show(ui, |ui| {
                ui.set_width(ancho);
                let p = self.paleta.as_mut().unwrap();
                let pista = match modo {
                    ModoPaleta::Comandos => "Escribe un comando… (prueba «Snippet:» o «Plugin:»)",
                    ModoPaleta::Sintaxis => "Elige el lenguaje",
                    ModoPaleta::Temas => "UI: Seleccionar tema",
                    ModoPaleta::IrALinea => "Número de línea (y opcionalmente :columna)",
                    ModoPaleta::Archivos => "Nombre del archivo del proyecto",
                };
                let r = ui.add(egui::TextEdit::singleline(&mut p.texto).desired_width(ancho).hint_text(pista).id(egui::Id::new("campo_paleta")));
                if p.enfocar {
                    r.request_focus();
                    p.enfocar = false;
                }
                if r.changed() {
                    sel = 0;
                }
                if modo == ModoPaleta::IrALinea {
                    ui.label(RichText::new("Intro para ir a la línea").small());
                    return;
                }
                if modo == ModoPaleta::Temas {
                    ui.label(RichText::new("Las flechas previsualizan el tema; Intro lo aplica; Esc lo deja como estaba.").small().color(pal.texto_lateral.gamma_multiply(0.7)));
                }
                ui.add_space(4.0);
                egui::ScrollArea::vertical().max_height(380.0).min_scrolled_height((n.max(1) as f32 * 26.0).min(380.0)).auto_shrink([false, true]).show(ui, |ui| {
                    for (k, &(_, i)) in filtrados.iter().enumerate() {
                        let (t, id, d) = &todos[i];
                        let (rr, resp) = ui.allocate_exact_size(vec2(ancho, 26.0), Sense::click());
                        let es = k == sel;
                        if es {
                            ui.painter().rect_filled(rr, 4.0, pal.seleccion);
                            if cambio_sel {
                                ui.scroll_to_rect(rr, None);
                            }
                        } else if resp.hovered() {
                            ui.painter().rect_filled(rr, 4.0, pal.linea_actual);
                        }
                        let color_t = if es { pal.texto_pestana_activa } else { pal.texto_lateral };
                        let x_texto = if modo == ModoPaleta::Temas { 28.0 } else { 8.0 };
                        let actual = modo == ModoPaleta::Temas && tema_guardado.as_deref() == Some(id.as_str());
                        if actual {
                            // marca del tema en uso (dibujada a mano)
                            let c = pos2(rr.left() + 14.0, rr.center().y);
                            let st = Stroke::new(1.8, pal.acento);
                            ui.painter().line_segment([c + vec2(-4.5, 0.0), c + vec2(-1.0, 4.0)], st);
                            ui.painter().line_segment([c + vec2(-1.0, 4.0), c + vec2(5.5, -4.5)], st);
                        }
                        ui.painter().text(pos2(rr.left() + x_texto, rr.center().y), Align2::LEFT_CENTER, t, FontId::proportional(13.5), color_t);
                        let d = if actual { if d.is_empty() { "en uso".to_string() } else { format!("en uso · {d}") } } else { d.clone() };
                        if !d.is_empty() {
                            ui.painter().text(pos2(rr.right() - 10.0, rr.center().y), Align2::RIGHT_CENTER, d, FontId::proportional(12.0), pal.texto_lateral.gamma_multiply(0.6));
                        }
                        if resp.clicked() {
                            elegir = Some(id.clone());
                        }
                        if es && modo == ModoPaleta::Temas {
                            previsualizar = Some(id.clone());
                        }
                    }
                    if filtrados.is_empty() {
                        ui.label(RichText::new("Sin resultados").color(pal.numeros));
                    }
                });
            });
        });
        if let Some(p) = self.paleta.as_mut() {
            p.sel = sel;
        }
        if ctx.input(|i| i.pointer.any_pressed()) && ctx.pointer_interact_pos().is_some_and(|p| !area.response.rect.contains(p)) {
            cerrar = true;
        }
        if let Some(t) = previsualizar {
            let nombre = t[5..].to_string();
            let mostrado = self.tema_preview.clone().unwrap_or_else(|| self.ajustes.tema.clone());
            if nombre != mostrado && elegir.is_none() && !cerrar {
                // solo previsualiza: ajustes.tema no cambia hasta pulsar Intro o hacer clic
                self.tema_preview = if nombre == self.ajustes.tema { None } else { Some(nombre) };
                self.aplicar_tema(ctx);
            }
        }
        if let Some(e) = elegir {
            self.paleta = None;
            self.enfocar_editor = true;
            if self.tema_preview.take().is_some() && !e.starts_with("tema:") {
                self.aplicar_tema(ctx);
            }
            if let Some(l) = e.strip_prefix("linea:") {
                let mut it = l.trim().split(':');
                let linea: usize = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
                let col: usize = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(1);
                if linea > 0 {
                    if let Some((v, d)) = self.activa() {
                        let l = (linea - 1).min(d.doc.line_count() - 1);
                        let p = d.doc.line_vcol_to_pos(l, col.saturating_sub(1));
                        crate::plegado::desplegar_en(&mut d.plegados, l);
                        v.sels = Selections::single(Sel::cursor(p));
                        v.revelar = true;
                    }
                }
            } else {
                self.ejecutar_ext(ctx, &e);
            }
        } else if cerrar {
            self.cerrar_paleta(ctx);
        }
    }

    pub fn dialogos_ui(&mut self, ctx: &egui::Context) {
        // el diálogo modal va primero: así un diálogo abierto desde el gestor no recibe
        // la misma pulsación de Intro que lo abrió
        self.dialogo_modal(ctx);
        if self.gestor_abierto {
            self.gestor_ui(ctx);
        }
    }

    fn dialogo_modal(&mut self, ctx: &egui::Context) {
        let pal = self.pal.clone();
        let raiz = self.datos.raiz.clone();
        let Some(d) = self.dialogos.last_mut() else { return };
        let mut cerrar = false;
        let mut accion: Option<(String, Option<String>)> = None;
        let modal = egui::Modal::new(egui::Id::new("dialogo")).frame(egui::Frame::popup(&ctx.global_style()).inner_margin(18).corner_radius(8));
        let r = modal.show(ctx, |ui| {
            ui.set_max_width(480.0);
            match d {
                Dialogo::Info { titulo, texto } => {
                    ui.heading(titulo.as_str());
                    ui.add_space(6.0);
                    ui.label(texto.as_str());
                    ui.add_space(10.0);
                    if ui.button("Aceptar").clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        cerrar = true;
                    }
                }
                Dialogo::Acerca => {
                    ui.heading("Tintero 1.1");
                    ui.label("Editor de código portable, inspirado en los editores clásicos de programador.");
                    ui.add_space(4.0);
                    ui.label("Hecho en Rust con egui. Resaltado: syntect (gramáticas tmLanguage/sublime-syntax) · CSS: malva · HTML: markup_fmt · PHP: Mago · Plugins: Rhai.");
                    ui.label(format!("Datos: {}", raiz.display()));
                    ui.add_space(10.0);
                    if ui.button("Cerrar").clicked() {
                        cerrar = true;
                    }
                }
                Dialogo::CerrarSinGuardar { vista, grupo } => {
                    let (v, g) = (*vista, *grupo);
                    ui.heading("¿Guardar los cambios?");
                    ui.label("Este archivo tiene cambios sin guardar.");
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Guardar").clicked() {
                            accion = Some((format!("guardar_cerrar:{g}:{v}"), None));
                        }
                        if ui.button("No guardar").clicked() {
                            accion = Some((format!("descartar:{g}:{v}"), None));
                        }
                        if ui.button("Cancelar").clicked() {
                            cerrar = true;
                        }
                    });
                }
                Dialogo::Confirmar { titulo, texto, accion: acc } => {
                    ui.heading(titulo.as_str());
                    ui.label(texto.as_str());
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button(RichText::new("Eliminar").color(pal.git_mod)).clicked() {
                            accion = Some((acc.clone(), None));
                        }
                        if ui.button("Cancelar").clicked() {
                            cerrar = true;
                        }
                    });
                }
                Dialogo::Entrada { titulo, etiqueta, valor, accion: acc, enfocar } => {
                    ui.heading(titulo.as_str());
                    ui.label(etiqueta.as_str());
                    let r = ui.add(egui::TextEdit::singleline(valor).desired_width(400.0));
                    if *enfocar {
                        r.request_focus();
                        *enfocar = false;
                    }
                    ui.add_space(8.0);
                    let intro = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    ui.horizontal(|ui| {
                        if ui.button("Aceptar").clicked() || intro {
                            let tag = match acc {
                                AccionEntrada::NuevoArchivo(p) => format!("nuevo_archivo:{}", p.to_string_lossy()),
                                AccionEntrada::NuevaCarpeta(p) => format!("nueva_carpeta:{}", p.to_string_lossy()),
                                AccionEntrada::Renombrar(p) => format!("renombrar:{}", p.to_string_lossy()),
                                AccionEntrada::NuevoTema => "nuevo_tema:".into(),
                                AccionEntrada::NuevoPlugin => "nuevo_plugin:".into(),
                                AccionEntrada::PluginPregunta => "plugin_respuesta:".into(),
                            };
                            accion = Some((tag, Some(valor.clone())));
                        }
                        if ui.button("Cancelar").clicked() {
                            cerrar = true;
                        }
                    });
                }
                Dialogo::ListaPlugin { titulo, opciones, sel } => {
                    ui.heading(titulo.as_str());
                    ui.add_space(6.0);
                    let n = opciones.len();
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) && *sel + 1 < n { *sel += 1; }
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) && *sel > 0 { *sel -= 1; }
                    for (i, o) in opciones.iter().enumerate() {
                        let marca = if i == *sel { "• " } else { "   " };
                        if ui.selectable_label(i == *sel, format!("{marca}{o}")).clicked() {
                            *sel = i;
                            accion = Some(("plugin_respuesta:".into(), Some(o.clone())));
                        }
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Aceptar").clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            let v = opciones.get(*sel).cloned().unwrap_or_default();
                            accion = Some(("plugin_respuesta:".into(), Some(v)));
                        }
                        if ui.button("Cancelar").clicked() {
                            cerrar = true;
                        }
                    });
                }
            }
        });
        if r.should_close() {
            cerrar = true;
        }
        if cerrar || accion.is_some() {
            self.dialogos.pop();
            self.enfocar_editor = true;
        }
        if let Some((a, valor)) = accion {
            self.accion_dialogo(ctx, &a, valor);
        }
    }

    pub fn accion_dialogo(&mut self, ctx: &egui::Context, a: &str, valor: Option<String>) {
        let (tag, resto) = a.split_once(':').unwrap_or((a, ""));
        let valor = valor.unwrap_or_default().trim().to_string();
        match tag {
            "plugin_respuesta" => {
                self.continuar_plugin_con(valor);
            }
            "guardar_cerrar" | "descartar" => {
                let mut it = resto.split(':');
                let g: usize = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
                let v: ViewId = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
                if tag == "descartar" || self.guardar_vista(v, false) {
                    self.cerrar_vista(g, v, true);
                }
            }
            "nuevo_archivo" | "nueva_carpeta" => {
                if valor.is_empty() || valor.contains("..") {
                    return;
                }
                let p = PathBuf::from(resto).join(&valor);
                let r = if tag == "nuevo_archivo" {
                    if let Some(par) = p.parent() {
                        let _ = std::fs::create_dir_all(par);
                    }
                    std::fs::OpenOptions::new().write(true).create_new(true).open(&p).map(|_| ())
                } else {
                    std::fs::create_dir_all(&p)
                };
                match r {
                    Ok(()) => {
                        self.cache_dirs.clear();
                        self.expandidas.insert(PathBuf::from(resto));
                        if tag == "nuevo_archivo" {
                            self.abrir_archivo(&p);
                        }
                    }
                    Err(e) => self.mensaje(format!("No se pudo crear: {e}")),
                }
            }
            "renombrar" => {
                let ant = PathBuf::from(resto);
                if valor.is_empty() || valor.contains('/') || valor.contains('\\') {
                    return;
                }
                let nueva = ant.with_file_name(&valor);
                match std::fs::rename(&ant, &nueva) {
                    Ok(()) => {
                        for d in self.docs.values_mut() {
                            if let Some(p) = &d.doc.path {
                                if let Ok(rel) = p.strip_prefix(&ant) {
                                    d.doc.path = Some(if rel.as_os_str().is_empty() { nueva.clone() } else { nueva.join(rel) });
                                }
                            }
                        }
                        self.cache_dirs.clear();
                        self.mensaje(format!("Renombrado a {valor}"));
                    }
                    Err(e) => self.mensaje(format!("No se pudo renombrar: {e}")),
                }
            }
            "nuevo_tema" => {
                if valor.is_empty() {
                    return;
                }
                let mut t = self.tema.clone();
                t.nombre = valor.clone();
                t.descripcion = format!("Copia de «{}»", self.tema.nombre);
                let ruta = self.datos.temas().join(format!("{}.json", crate::gestor::slug(&valor)));
                if ruta.exists() {
                    self.mensaje("Ya existe un tema con ese nombre de archivo");
                    return;
                }
                match crate::config::escribir_json(&ruta, &t) {
                    Ok(()) => {
                        self.cargar_temas();
                        self.ajustes.tema = valor;
                        self.guardar_ajustes();
                        self.aplicar_tema(ctx);
                        self.abrir_archivo(&ruta);
                        self.mensaje("Tema creado: edita el JSON y guarda; se recarga solo");
                    }
                    Err(e) => self.mensaje(format!("No se pudo crear el tema: {e}")),
                }
            }
            "nuevo_plugin" => {
                let id = crate::gestor::slug(&valor);
                if id.is_empty() {
                    return;
                }
                let dir = self.datos.plugins().join(&id);
                if dir.exists() {
                    self.mensaje("Ya existe un plugin con ese nombre");
                    return;
                }
                let man = crate::plugins::Manifiesto {
                    nombre: valor.clone(),
                    descripcion: "Mi plugin".into(),
                    version: "0.1".into(),
                    autor: String::new(),
                    script: "plugin.rhai".into(),
                    comandos: vec![crate::plugins::ComandoPlugin { titulo: format!("{valor}: Saludar"), funcion: "saludar".into(), modo: Some("por_seleccion".into()), atajo: None }],
                    ..Default::default()
                };
                let script = "// Plugin de ejemplo. Lee datos/plugins/LEEME-plugins.txt para ver toda la API.\n// Este comando se ejecuta una vez por cada selección.\nfn saludar() {\n    let s = seleccion();\n    if s == \"\" {\n        insertar(\"¡Hola desde mi plugin!\");\n    } else {\n        reemplazar_seleccion(\"«\" + s + \"»\");\n    }\n}\n";
                let r = std::fs::create_dir_all(&dir).map_err(|e| e.to_string()).and_then(|_| crate::config::escribir_json(&dir.join("plugin.json"), &man)).and_then(|_| std::fs::write(dir.join("plugin.rhai"), script).map_err(|e| e.to_string()));
                match r {
                    Ok(()) => {
                        self.cargar_plugins();
                        self.abrir_archivo(&dir.join("plugin.rhai"));
                        self.mensaje("Plugin creado; al guardar se recarga solo");
                    }
                    Err(e) => self.mensaje(format!("No se pudo crear el plugin: {e}")),
                }
            }
            "eliminar_plugin" => match crate::gestor::eliminar_plugin(&self.datos.plugins(), resto) {
                Ok(()) => {
                    crate::gestor::alternar(&mut self.ajustes.plugins_desactivados, resto, true);
                    self.guardar_ajustes();
                    self.cargar_plugins();
                    self.mensaje(format!("Plugin «{resto}» eliminado"));
                }
                Err(e) => self.mensaje(format!("No se pudo eliminar: {e}")),
            },
            "eliminar_tema" => match crate::gestor::eliminar_tema(&self.datos.temas(), resto) {
                Ok(_) => {
                    crate::gestor::alternar(&mut self.ajustes.temas_desactivados, resto, true);
                    if self.ajustes.tema == resto {
                        self.ajustes.tema = "Auto".into();
                    }
                    self.guardar_ajustes();
                    self.cargar_temas();
                    self.aplicar_tema(ctx);
                    self.mensaje(format!("Tema «{resto}» eliminado"));
                }
                Err(e) => self.mensaje(format!("No se pudo eliminar: {e}")),
            },
            _ => {}
        }
        self.marcar_mtimes_config();
    }

    /// Pide una carpeta o un archivo (.json / .zip) y lo instala.
    pub fn instalar_desde(&mut self, ctx: &egui::Context, carpeta: bool) {
        let ruta = if carpeta {
            rfd::FileDialog::new().set_title("Instalar tema o plugin desde carpeta").pick_folder()
        } else {
            rfd::FileDialog::new().set_title("Instalar tema o plugin").add_filter("Tema, plugin o paquete", &["json", "zip"]).pick_file()
        };
        if let Some(r) = ruta {
            self.instalar_ruta(ctx, &r);
        }
    }

    pub fn instalar_ruta(&mut self, ctx: &egui::Context, r: &std::path::Path) {
        match crate::gestor::instalar(r, &self.datos.temas(), &self.datos.plugins()) {
            Ok(v) => {
                for i in &v {
                    match i {
                        crate::gestor::Instalado::Tema { nombre, .. } => {
                            crate::gestor::alternar(&mut self.ajustes.temas_desactivados, nombre, true);
                        }
                        crate::gestor::Instalado::Plugin { id, .. } => {
                            crate::gestor::alternar(&mut self.ajustes.plugins_desactivados, id, true);
                        }
                    }
                }
                self.guardar_ajustes();
                self.cargar_temas();
                self.cargar_plugins();
                self.aplicar_tema(ctx);
                self.marcar_mtimes_config();
                let lista: Vec<String> = v.iter().map(|i| i.describir()).collect();
                self.dialogos.push(Dialogo::Info { titulo: "Instalado".into(), texto: format!("Se instaló: {}", lista.join(", ")) });
            }
            Err(e) => self.dialogos.push(Dialogo::Info { titulo: "No se pudo instalar".into(), texto: e }),
        }
    }

    pub fn gestor_ui(&mut self, ctx: &egui::Context) {
        let pal = self.pal.clone();
        let mut abierto = true;
        let mut acc: Vec<String> = Vec::new();
        let temas_usr: Vec<String> = crate::gestor::temas_usuario(&self.datos.temas()).into_iter().map(|t| t.0).collect();
        let plugins = crate::gestor::plugins_instalados(&self.datos.plugins());
        let screen = ctx.content_rect();
        egui::Window::new("Gestor de temas y plugins")
            .id(egui::Id::new("gestor"))
            .open(&mut abierto)
            .collapsible(false)
            .resizable(true)
            .default_size(vec2(680.0, 520.0))
            .min_size(vec2(520.0, 400.0))
            .default_pos(pos2(screen.center().x - 320.0, screen.top() + 70.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Instalar desde carpeta…").clicked() {
                        acc.push("instalar_carpeta".into());
                    }
                    if ui.button("Instalar desde .zip / .json…").clicked() {
                        acc.push("instalar_archivo".into());
                    }
                    if ui.button("Abrir carpeta de datos").clicked() {
                        acc.push("abrir_datos".into());
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("o pega una ruta:");
                    let mut ruta = ui.ctx().data(|d| d.get_temp::<String>(egui::Id::new("gestor_ruta"))).unwrap_or_default();
                    let r = ui.add(egui::TextEdit::singleline(&mut ruta).desired_width((ui.available_width() - 80.0).max(120.0)).hint_text("C:\\ruta\\al\\tema.json, carpeta o paquete.zip").id(egui::Id::new("gestor_campo_ruta")));
                    let intro = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if (ui.button("Instalar").clicked() || intro) && !ruta.trim().is_empty() {
                        acc.push(format!("instalar_ruta:{}", ruta.trim().trim_matches('"')));
                        ruta.clear();
                    }
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("gestor_ruta"), ruta));
                });
                ui.label(RichText::new("Los paquetes .zip se validan: manifiesto JSON correcto, sin rutas absolutas ni «..». El estado (activo/desactivado) se guarda en ajustes.json.").small().color(pal.texto_lateral.gamma_multiply(0.7)));
                ui.separator();
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.heading("Temas");
                    let fila = |ui: &mut egui::Ui, f: &mut dyn FnMut(&mut egui::Ui, f32)| {
                        egui::Frame::new().inner_margin(egui::Margin::symmetric(4, 4)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let w = (ui.available_width() - 210.0).max(160.0);
                                f(ui, w);
                            });
                        });
                        ui.separator();
                    };
                    for t in &self.temas {
                        let usuario = temas_usr.contains(&t.nombre);
                        let actual = self.nombre_tema_efectivo() == t.nombre;
                        fila(ui, &mut |ui, w| {
                            let mut activo = !self.ajustes.temas_desactivados.contains(&t.nombre);
                            if ui.checkbox(&mut activo, "").on_hover_text("Activo: aparece en «UI: Seleccionar tema»").changed() {
                                acc.push(format!("tema_activo:{}:{}", activo as u8, t.nombre));
                            }
                            ui.allocate_ui_with_layout(vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                                ui.set_width(w);
                                ui.label(RichText::new(format!("{}{}", t.nombre, if actual { "  (en uso)" } else { "" })).strong());
                                let d = if usuario { format!("{} · archivo en datos/temas", t.descripcion) } else { format!("{} · integrado", t.descripcion) };
                                ui.label(RichText::new(d).small());
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if usuario && ui.button(RichText::new("Eliminar").color(pal.git_mod)).clicked() {
                                    acc.push(format!("tema_eliminar:{}", t.nombre));
                                }
                                if usuario && ui.button("Editar").clicked() {
                                    acc.push(format!("tema_editar:{}", t.nombre));
                                }
                                if ui.button("Usar").clicked() {
                                    acc.push(format!("tema_usar:{}", t.nombre));
                                }
                            });
                        });
                    }
                    ui.add_space(10.0);
                    ui.heading("Plugins");
                    if plugins.is_empty() {
                        ui.label("No hay plugins instalados.");
                    }
                    for (id, m) in &plugins {
                        fila(ui, &mut |ui, w| {
                            let mut activo = !self.ajustes.plugins_desactivados.contains(id);
                            if ui.checkbox(&mut activo, "").on_hover_text("Activo: sus comandos aparecen en la paleta y el menú").changed() {
                                acc.push(format!("plugin_activo:{}:{id}", activo as u8));
                            }
                            ui.allocate_ui_with_layout(vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                                ui.set_width(w);
                                match m {
                                    Ok(m) => {
                                        ui.label(RichText::new(format!("{}  v{}", m.nombre, m.version)).strong());
                                        let mut d = m.descripcion.clone();
                                        if !m.autor.is_empty() {
                                            d.push_str(&format!(" · {}", m.autor));
                                        }
                                        let n = m.comandos.len();
                                        d.push_str(&format!(" · {n} {} · carpeta «{id}»", if n == 1 { "comando" } else { "comandos" }));
                                        ui.label(RichText::new(d).small());
                                        if let Some(e) = self.errores_plugins.iter().find(|e| e.contains(id.as_str())) {
                                            ui.label(RichText::new(e).small().color(pal.git_mod));
                                        }
                                    }
                                    Err(e) => {
                                        ui.label(RichText::new(id).strong());
                                        ui.label(RichText::new(format!("plugin.json no válido: {e}")).small().color(pal.git_mod));
                                    }
                                }
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button(RichText::new("Eliminar").color(pal.git_mod)).clicked() {
                                    acc.push(format!("plugin_eliminar:{id}"));
                                }
                                if ui.button("Abrir").on_hover_text("Abre el script para editarlo").clicked() {
                                    acc.push(format!("plugin_abrir:{id}"));
                                }
                            });
                        });
                    }
                });
            });
        if !abierto {
            self.gestor_abierto = false;
            self.enfocar_editor = true;
        }
        for a in acc {
            let (t, r) = a.split_once(':').unwrap_or((a.as_str(), ""));
            match t {
                "instalar_carpeta" => self.instalar_desde(ctx, true),
                "instalar_archivo" => self.instalar_desde(ctx, false),
                "instalar_ruta" => self.instalar_ruta(ctx, std::path::Path::new(r)),
                "abrir_datos" => super::comandos::abrir_en_sistema(&self.datos.raiz),
                "tema_activo" | "plugin_activo" => {
                    let (on, id) = r.split_once(':').unwrap_or(("1", r));
                    let on = on == "1";
                    if t == "tema_activo" {
                        crate::gestor::alternar(&mut self.ajustes.temas_desactivados, id, on);
                    } else {
                        crate::gestor::alternar(&mut self.ajustes.plugins_desactivados, id, on);
                        self.cargar_plugins();
                    }
                    self.guardar_ajustes();
                    self.mensaje(format!("«{id}» {}", if on { "activado" } else { "desactivado" }));
                }
                "tema_usar" => {
                    crate::gestor::alternar(&mut self.ajustes.temas_desactivados, r, true);
                    self.ajustes.tema = r.to_string();
                    self.guardar_ajustes();
                    self.aplicar_tema(ctx);
                }
                "tema_editar" => {
                    if let Some((_, p)) = crate::gestor::temas_usuario(&self.datos.temas()).into_iter().find(|x| x.0 == r) {
                        self.abrir_archivo(&p);
                    }
                }
                "tema_eliminar" => self.dialogos.push(Dialogo::Confirmar { titulo: "Eliminar tema".into(), texto: format!("¿Eliminar el tema «{r}»? Se borrará su archivo JSON de datos/temas."), accion: format!("eliminar_tema:{r}") }),
                "plugin_abrir" => {
                    let dir = self.datos.plugins().join(r);
                    let script = crate::config::leer_json::<Option<crate::plugins::Manifiesto>>(&dir.join("plugin.json")).ok().flatten().map(|m| m.script).unwrap_or_else(|| "plugin.rhai".into());
                    if crate::gestor::ruta_segura(&script).is_some() {
                        self.abrir_archivo(&dir.join(script));
                    }
                }
                "plugin_eliminar" => self.dialogos.push(Dialogo::Confirmar { titulo: "Eliminar plugin".into(), texto: format!("¿Eliminar el plugin «{r}»? Se borrará su carpeta de datos/plugins."), accion: format!("eliminar_plugin:{r}") }),
                _ => {}
            }
        }
        self.marcar_mtimes_config();
    }
}

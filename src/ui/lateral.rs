//! Barra lateral: CARPETAS (árbol con estado git) y ARCHIVOS ABIERTOS.
use super::*;
use crate::git::EstadoGit;
use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke};

const ALTO_FILA: f32 = 22.0;

fn icono_carpeta(p: &egui::Painter, r: Rect, abierta: bool, col: Color32) {
    let b = Rect::from_center_size(r.center(), vec2(13.0, 10.0));
    let pest = Rect::from_min_size(b.min - vec2(0.0, 1.5), vec2(5.5, 3.0));
    p.rect_filled(pest, 1.0, col);
    if abierta {
        p.rect_stroke(b, 1.5, Stroke::new(1.2, col), egui::StrokeKind::Inside);
    } else {
        p.rect_filled(b, 1.5, col);
    }
}

fn icono_archivo(p: &egui::Painter, r: Rect, col: Color32) {
    let b = Rect::from_center_size(r.center(), vec2(9.0, 12.0));
    p.rect_stroke(b, 1.0, Stroke::new(1.1, col), egui::StrokeKind::Inside);
    for k in 0..3 {
        let y = b.top() + 3.5 + k as f32 * 2.5;
        p.line_segment([pos2(b.left() + 2.0, y), pos2(b.right() - 2.0, y)], Stroke::new(0.8, col));
    }
}

enum AccionLateral {
    Abrir(PathBuf),
    Alternar(PathBuf),
    NuevoArchivo(PathBuf),
    NuevaCarpeta(PathBuf),
    Renombrar(PathBuf),
    QuitarCarpeta(PathBuf),
    Revelar(PathBuf),
    ActivarVista(usize, ViewId),
    CerrarVista(usize, ViewId),
}

impl App {
    fn listar_dir(&mut self, d: &Path) -> Vec<(PathBuf, bool)> {
        if let Some((t, v)) = self.cache_dirs.get(d) {
            if t.elapsed().as_secs() < 3 {
                return v.clone();
            }
        }
        let mut v: Vec<(PathBuf, bool)> = std::fs::read_dir(d)
            .map(|rd| {
                rd.flatten()
                    .filter(|e| {
                        let n = e.file_name().to_string_lossy().to_string();
                        !self.ajustes.archivos_ocultos.iter().any(|o| o == &n)
                    })
                    .map(|e| (e.path(), e.file_type().map(|t| t.is_dir()).unwrap_or(false)))
                    .collect()
            })
            .unwrap_or_default();
        v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.file_name().map(|x| x.to_string_lossy().to_lowercase()).cmp(&b.0.file_name().map(|x| x.to_string_lossy().to_lowercase()))));
        self.cache_dirs.insert(d.to_path_buf(), (Instant::now(), v.clone()));
        v
    }

    pub fn panel_lateral_ui(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal.clone();
        let mut acciones: Vec<AccionLateral> = Vec::new();
        let r = egui::Panel::left("lateral")
            .resizable(true)
            .default_size(self.ancho_lateral)
            .size_range(140.0..=600.0)
            .frame(egui::Frame::new().fill(pal.lateral))
            .show(ui, |ui| {
                ui.style_mut().visuals.override_text_color = Some(pal.texto_lateral);
                let titulo = if self.panel_lateral == PanelLateral::Carpetas { "CARPETAS" } else { "ARCHIVOS ABIERTOS" };
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    let r = ui.add(egui::Label::new(egui::RichText::new(titulo).size(11.0).strong().color(pal.texto_lateral.gamma_multiply(0.75))).sense(Sense::click()));
                    if r.on_hover_text("Clic para cambiar de panel").clicked() {
                        self.panel_lateral = if self.panel_lateral == PanelLateral::Carpetas { PanelLateral::Abiertos } else { PanelLateral::Carpetas };
                    }
                });
                ui.add_space(4.0);
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    if self.panel_lateral == PanelLateral::Abiertos {
                        self.lista_abiertos(ui, &mut acciones);
                        return;
                    }
                    if self.carpetas.is_empty() {
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.label("No hay carpetas abiertas.");
                                if ui.button("Abrir carpeta…").clicked() {
                                    if let Some(c) = rfd::FileDialog::new().pick_folder() {
                                        acciones.push(AccionLateral::Revelar(c));
                                    }
                                }
                            });
                        });
                        return;
                    }
                    let git = self.git.lock().unwrap().clone();
                    for c in self.carpetas.clone() {
                        self.nodo(ui, &c, true, 0, &git, &mut acciones);
                    }
                });
            });
        self.ancho_lateral = r.response.rect.width();
        let ctx = ui.ctx().clone();
        for a in acciones {
            match a {
                AccionLateral::Abrir(p) => {
                    self.abrir_archivo(&p);
                }
                AccionLateral::Alternar(p) => {
                    if !self.expandidas.remove(&p) {
                        self.expandidas.insert(p);
                    }
                }
                AccionLateral::NuevoArchivo(d) => self.dialogos.push(Dialogo::Entrada { titulo: "Archivo nuevo".into(), etiqueta: format!("Nombre del archivo en {}:", d.display()), valor: String::new(), accion: AccionEntrada::NuevoArchivo(d), enfocar: true }),
                AccionLateral::NuevaCarpeta(d) => self.dialogos.push(Dialogo::Entrada { titulo: "Carpeta nueva".into(), etiqueta: format!("Nombre de la carpeta en {}:", d.display()), valor: String::new(), accion: AccionEntrada::NuevaCarpeta(d), enfocar: true }),
                AccionLateral::Renombrar(p) => {
                    let n = p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
                    self.dialogos.push(Dialogo::Entrada { titulo: "Renombrar".into(), etiqueta: "Nombre nuevo:".into(), valor: n, accion: AccionEntrada::Renombrar(p), enfocar: true });
                }
                AccionLateral::QuitarCarpeta(p) => {
                    self.carpetas.retain(|c| c != &p);
                    self.git_ultima = None;
                    self.archivos_proyecto = None;
                }
                AccionLateral::Revelar(c) => self.anadir_carpeta(c),
                AccionLateral::ActivarVista(g, v) => {
                    if let Some(i) = self.grupos.get(g).and_then(|gr| gr.vistas.iter().position(|x| *x == v)) {
                        self.grupos[g].activa = i;
                        self.grupo_activo = g;
                        self.enfocar_editor = true;
                    }
                }
                AccionLateral::CerrarVista(g, v) => self.cerrar_vista(g, v, false),
            }
        }
        let _ = ctx;
    }

    fn lista_abiertos(&mut self, ui: &mut egui::Ui, acciones: &mut Vec<AccionLateral>) {
        let pal = self.pal.clone();
        let ancho = ui.available_width();
        for (gi, g) in self.grupos.iter().enumerate() {
            if self.grupos.len() > 1 {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(egui::RichText::new(format!("GRUPO {}", gi + 1)).size(10.5).color(pal.texto_lateral.gamma_multiply(0.6)));
                });
            }
            for (i, vid) in g.vistas.iter().enumerate() {
                let Some(d) = self.vistas.get(vid).and_then(|v| self.docs.get(&v.doc)) else { continue };
                let (r, resp) = ui.allocate_exact_size(vec2(ancho, ALTO_FILA), Sense::click());
                let activa = gi == self.grupo_activo && i == g.activa;
                if activa {
                    ui.painter().rect_filled(r, 0.0, pal.seleccion.gamma_multiply(0.8));
                } else if resp.hovered() {
                    ui.painter().rect_filled(r, 0.0, pal.linea_actual);
                }
                let cr = Rect::from_center_size(pos2(r.left() + 16.0, r.center().y), vec2(12.0, 12.0));
                let rc = ui.interact(cr, egui::Id::new(("lat_cerrar", gi, *vid)), Sense::click());
                if d.doc.is_dirty() && !rc.hovered() {
                    ui.painter().circle_filled(cr.center(), 3.5, pal.texto_lateral);
                } else if resp.hovered() || rc.hovered() {
                    let c = cr.center();
                    let st = Stroke::new(1.2, pal.texto_lateral);
                    ui.painter().line_segment([c + vec2(-3.0, -3.0), c + vec2(3.0, 3.0)], st);
                    ui.painter().line_segment([c + vec2(-3.0, 3.0), c + vec2(3.0, -3.0)], st);
                }
                ui.painter().text(pos2(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, d.doc.title(), FontId::proportional(13.0), if activa { pal.texto_pestana_activa } else { pal.texto_lateral });
                if rc.clicked() {
                    acciones.push(AccionLateral::CerrarVista(gi, *vid));
                } else if resp.clicked() {
                    acciones.push(AccionLateral::ActivarVista(gi, *vid));
                }
            }
        }
    }

    fn nodo(&mut self, ui: &mut egui::Ui, p: &Path, es_dir: bool, prof: usize, git: &crate::git::InfoGit, acciones: &mut Vec<AccionLateral>) {
        let pal = self.pal.clone();
        let ancho = ui.available_width().max(160.0);
        let (r, resp) = ui.allocate_exact_size(vec2(ancho, ALTO_FILA), Sense::click());
        let abierta = es_dir && (prof == 0 || self.expandidas.contains(p)) && !(prof == 0 && self.expandidas.contains(&p.join(".__plegada")));
        let activa = !es_dir && self.vista_activa_id().and_then(|v| self.vistas.get(&v)).and_then(|v| self.docs.get(&v.doc)).and_then(|d| d.doc.path.as_ref()).is_some_and(|x| x == p);
        if activa {
            ui.painter().rect_filled(r, 0.0, pal.seleccion.gamma_multiply(0.8));
        } else if resp.hovered() {
            ui.painter().rect_filled(r, 0.0, pal.linea_actual);
        }
        let x0 = r.left() + 8.0 + prof as f32 * 14.0;
        let pintor = ui.painter();
        let col_icono = pal.texto_lateral.gamma_multiply(0.8);
        if es_dir {
            let c = pos2(x0 + 5.0, r.center().y);
            let tri = if abierta { vec![c + vec2(-3.5, -2.0), c + vec2(3.5, -2.0), c + vec2(0.0, 2.5)] } else { vec![c + vec2(-2.0, -3.5), c + vec2(2.5, 0.0), c + vec2(-2.0, 3.5)] };
            pintor.add(egui::Shape::convex_polygon(tri, col_icono, Stroke::NONE));
            icono_carpeta(pintor, Rect::from_center_size(pos2(x0 + 20.0, r.center().y), vec2(14.0, 14.0)), abierta, col_icono);
        } else {
            icono_archivo(pintor, Rect::from_center_size(pos2(x0 + 20.0, r.center().y), vec2(14.0, 14.0)), col_icono);
        }
        let nombre = if prof == 0 { p.file_name().map(|x| x.to_string_lossy().to_uppercase()).unwrap_or_else(|| p.to_string_lossy().to_string()) } else { p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default() };
        let estado = git.estado(p);
        let col_txt = if activa { pal.texto_pestana_activa } else { pal.texto_lateral };
        let fid = FontId::proportional(if prof == 0 { 12.0 } else { 13.0 });
        let g = pintor.text(pos2(x0 + 32.0, r.center().y), Align2::LEFT_CENTER, &nombre, fid, col_txt);
        if let Some(e) = estado {
            let col = if e == EstadoGit::Modificado { pal.git_mod } else { pal.git_otro };
            pintor.circle_filled(pos2((g.right() + 9.0).min(r.right() - 8.0), r.center().y), 3.2, col);
        }
        if resp.clicked() || (es_dir && resp.double_clicked()) {
            if es_dir {
                if prof == 0 {
                    let marca = p.join(".__plegada");
                    acciones.push(AccionLateral::Alternar(marca));
                } else {
                    acciones.push(AccionLateral::Alternar(p.to_path_buf()));
                }
            } else {
                acciones.push(AccionLateral::Abrir(p.to_path_buf()));
            }
        }
        let resp = resp.on_hover_text(p.to_string_lossy());
        resp.context_menu(|ui| {
            let dir = if es_dir { p.to_path_buf() } else { p.parent().map(|x| x.to_path_buf()).unwrap_or_default() };
            if ui.button("Archivo nuevo…").clicked() {
                acciones.push(AccionLateral::NuevoArchivo(dir.clone()));
                ui.close();
            }
            if ui.button("Carpeta nueva…").clicked() {
                acciones.push(AccionLateral::NuevaCarpeta(dir.clone()));
                ui.close();
            }
            if prof > 0 && ui.button("Renombrar…").clicked() {
                acciones.push(AccionLateral::Renombrar(p.to_path_buf()));
                ui.close();
            }
            ui.separator();
            if ui.button("Copiar ruta").clicked() {
                ui.ctx().copy_text(p.to_string_lossy().to_string());
                ui.close();
            }
            if ui.button("Abrir en el explorador").clicked() {
                super::comandos::abrir_en_sistema(&dir);
                ui.close();
            }
            if prof == 0 {
                ui.separator();
                if ui.button("Quitar carpeta del proyecto").clicked() {
                    acciones.push(AccionLateral::QuitarCarpeta(p.to_path_buf()));
                    ui.close();
                }
            }
        });
        if abierta {
            for (h, d) in self.listar_dir(p) {
                self.nodo(ui, &h, d, prof + 1, git, acciones);
            }
        }
    }
}

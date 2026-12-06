//! Panel de vista previa de Markdown y HTML.
use super::*;
use crate::marcado::{self, Bloque, Trozo};
use eframe::egui::{self, pos2, vec2, Align, Color32, FontId, RichText, Sense, Stroke};

impl App {
    pub fn panel_previa_ui(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal.clone();
        let r = egui::Panel::right("vista_previa")
            .resizable(true)
            .default_size(self.ancho_previa)
            .size_range(180.0..=800.0)
            .frame(egui::Frame::new().fill(pal.panel).inner_margin(egui::Margin::same(8)))
            .show(ui, |ui| {
                self.pintar_previa(ui);
            });
        let w = r.response.rect.width();
        if w > 80.0 {
            self.ancho_previa = w;
        }
    }

    fn pintar_previa(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal.clone();
        let (texto, syntax, ruta, nombre) = {
            let Some(vid) = self.vista_activa_id() else {
                ui.label(RichText::new("Abre un archivo Markdown o HTML para ver la vista previa.").color(pal.numeros));
                return;
            };
            let v = &self.vistas[&vid];
            let de = &self.docs[&v.doc];
            (de.doc.text(), de.doc.syntax.clone(), de.doc.path.clone(), de.doc.title())
        };
        let tipo = marcado::tipo_previa(&syntax, Some(&nombre));
        ui.horizontal(|ui| {
            ui.label(RichText::new("Vista previa").strong().color(pal.texto));
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if ui.add(egui::Button::new("Cerrar").frame(false)).clicked() {
                    self.vista_previa = false;
                    self.servidor_previa = None;
                }
            });
        });
        ui.separator();
        match tipo {
            None => {
                ui.label(RichText::new("La vista previa en vivo está disponible para Markdown (.md) y HTML (.html).").color(pal.numeros));
                return;
            }
            Some("md") => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Markdown").color(pal.numeros).small());
                    if ui.button("Abrir en el navegador").clicked() {
                        self.abrir_previa_navegador(&texto, &nombre, true, ruta.as_deref());
                    }
                });
                let bloques = marcado::de_markdown(&texto);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    self.pintar_bloques(ui, &bloques, ruta.as_deref(), &pal);
                });
            }
            Some(_) => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("HTML (vista simplificada)").color(pal.numeros).small());
                    if ui.button("Abrir en el navegador").clicked() {
                        self.abrir_previa_navegador(&texto, &nombre, false, ruta.as_deref());
                    }
                });
                ui.label(RichText::new("Esta vista muestra la estructura (encabezados, listas, tablas, enlaces e imágenes locales). El CSS y el JavaScript se ven con «Abrir en el navegador», que recarga solo al escribir.").small().color(pal.numeros));
                let bloques = marcado::de_html(&texto);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    self.pintar_bloques(ui, &bloques, ruta.as_deref(), &pal);
                });
            }
        }
        if let Some(srv) = &self.servidor_previa {
            let url = srv.url();
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Servidor local: {url}")).small().color(pal.numeros));
                if ui.small_button("Detener").clicked() {
                    self.servidor_previa = None;
                }
            });
        }
        // actualizar el servidor si está en marcha
        if self.servidor_previa.is_some() {
            let html = if tipo == Some("md") {
                marcado::markdown_a_html(&texto, &nombre)
            } else {
                if texto.to_ascii_lowercase().contains("<html") { texto.clone() } else { marcado::envoltor_html(&nombre, &texto) }
            };
            let raiz = ruta.as_ref().and_then(|p| p.parent()).map(|p| p.to_path_buf());
            self.servidor_previa.as_ref().unwrap().actualizar(html, raiz);
        }
    }

    pub fn abrir_previa_navegador(&mut self, texto: &str, nombre: &str, markdown: bool, ruta: Option<&Path>) {
        let html = if markdown {
            marcado::markdown_a_html(texto, nombre)
        } else if texto.to_ascii_lowercase().contains("<html") {
            texto.to_string()
        } else {
            marcado::envoltor_html(nombre, texto)
        };
        let raiz = ruta.and_then(|p| p.parent()).map(|p| p.to_path_buf());
        match &self.servidor_previa {
            Some(s) => s.actualizar(html, raiz),
            None => match crate::previa::ServidorPrevia::arrancar(html, raiz) {
                Ok(s) => self.servidor_previa = Some(s),
                Err(e) => {
                    self.mensaje(format!("No se pudo abrir el servidor local: {e}"));
                    return;
                }
            },
        }
        if let Some(s) = &self.servidor_previa {
            crate::ui::comandos::abrir_url(&s.url());
        }
    }

    fn pintar_bloques(&mut self, ui: &mut egui::Ui, bloques: &[Bloque], base: Option<&Path>, pal: &Paleta) {
        for b in bloques {
            self.pintar_bloque(ui, b, base, pal, 0);
        }
    }

    fn pintar_bloque(&mut self, ui: &mut egui::Ui, b: &Bloque, base: Option<&Path>, pal: &Paleta, profundidad: u32) {
        match b {
            Bloque::Encabezado { nivel, texto } => {
                let tam = match nivel { 1 => 26.0, 2 => 22.0, 3 => 18.0, 4 => 16.0, _ => 14.5 };
                ui.add_space(if *nivel <= 2 { 10.0 } else { 6.0 });
                linea_rica(ui, texto, FontId::proportional(tam), pal, true);
                if *nivel <= 2 {
                    ui.add_space(2.0);
                    let w = ui.available_width();
                    let y = ui.cursor().top();
                    ui.painter().line_segment([pos2(ui.max_rect().left(), y), pos2(ui.max_rect().left() + w, y)], Stroke::new(1.0, pal.borde));
                    ui.add_space(4.0);
                }
            }
            Bloque::Parrafo(t) => {
                linea_rica(ui, t, FontId::proportional(14.5), pal, false);
                ui.add_space(6.0);
            }
            Bloque::Codigo { lang, texto } => {
                if !lang.is_empty() {
                    ui.label(RichText::new(lang).small().color(pal.numeros).monospace());
                }
                let mut job = egui::text::LayoutJob::default();
                job.append(texto, 0.0, egui::TextFormat { font_id: FontId::monospace(13.0), color: pal.texto, ..Default::default() });
                let galley = ui.fonts_mut(|f| f.layout_job(job));
                let w = ui.available_width();
                let (r, _) = ui.allocate_exact_size(vec2(w, galley.size().y + 12.0), Sense::hover());
                ui.painter().rect_filled(r, 4.0, pal.fondo);
                ui.painter().galley(r.min + vec2(8.0, 6.0), galley, pal.texto);
                ui.add_space(8.0);
            }
            Bloque::Lista { ordenada, start, items } => {
                for (i, it) in items.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let marca = if *ordenada { format!("{}.", *start as usize + i) } else { "•".into() };
                        ui.label(RichText::new(marca).color(pal.acento).strong());
                        ui.vertical(|ui| {
                            for b in it {
                                self.pintar_bloque(ui, b, base, pal, profundidad + 1);
                            }
                        });
                    });
                }
                ui.add_space(4.0);
            }
            Bloque::Cita(hijos) => {
                let w = ui.available_width();
                ui.horizontal(|ui| {
                    let resp = ui.allocate_exact_size(vec2(4.0, 8.0), Sense::hover());
                    let _ = resp;
                    ui.vertical(|ui| {
                        ui.set_max_width(w - 16.0);
                        for h in hijos {
                            self.pintar_bloque(ui, h, base, pal, profundidad + 1);
                        }
                    });
                });
                ui.add_space(4.0);
            }
            Bloque::Tabla { cabe, filas } => {
                egui::Grid::new(("tabla_previa", ui.id(), profundidad, cabe.len(), filas.len())).striped(true).show(ui, |ui| {
                    for c in cabe {
                        linea_rica(ui, c, FontId::proportional(13.5), pal, true);
                    }
                    if !cabe.is_empty() {
                        ui.end_row();
                    }
                    for fila in filas {
                        for c in fila {
                            linea_rica(ui, c, FontId::proportional(13.5), pal, false);
                        }
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
            }
            Bloque::Separador => {
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
            }
            Bloque::Imagen { alt, dest } => {
                if let Some(p) = crate::previa::resolver_imagen(base, dest) {
                    mostrar_imagen(ui, &p, pal);
                } else {
                    ui.label(RichText::new(if alt.is_empty() { format!("[imagen: {dest}]") } else { format!("[{alt}]") }).italics().color(pal.numeros));
                }
                ui.add_space(6.0);
            }
            Bloque::HtmlCrudo(s) => {
                let t = s.trim();
                if !t.is_empty() {
                    ui.label(RichText::new(t).small().color(pal.numeros));
                }
            }
        }
    }
}

fn mostrar_imagen(ui: &mut egui::Ui, ruta: &Path, pal: &Paleta) {
    let id = format!("img:{}", ruta.display());
    let tex = ui.ctx().memory_mut(|m| m.data.get_temp::<egui::TextureHandle>(egui::Id::new(&id)));
    let tex = match tex {
        Some(t) => Some(t),
        None => crate::previa::cargar_imagen(ruta).map(|img| {
            let t = ui.ctx().load_texture(&id, img, Default::default());
            ui.ctx().memory_mut(|m| m.data.insert_temp(egui::Id::new(&id), t.clone()));
            t
        }),
    };
    if let Some(tex) = tex {
        let max_w = ui.available_width().min(640.0);
        let size = tex.size_vec2();
        let esc = if size.x > max_w { max_w / size.x } else { 1.0 };
        ui.image((tex.id(), size * esc));
    } else {
        ui.label(RichText::new(format!("No se pudo cargar {}", ruta.display())).color(pal.numeros));
    }
}

fn linea_rica(ui: &mut egui::Ui, trozos: &[Trozo], fid: FontId, pal: &Paleta, negrita: bool) {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = ui.available_width();
    append_trozos(&mut job, trozos, &fid, pal.texto, pal.acento, negrita);
    if job.sections.is_empty() {
        job.append(" ", 0.0, egui::TextFormat { font_id: fid, color: pal.texto, ..Default::default() });
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let (resp, painter) = ui.allocate_painter(galley.size(), Sense::click());
    // clics en enlaces: recorremos de forma sencilla abriendo si el texto contiene http o la galley se pulsa y hay un único enlace
    if resp.clicked() {
        if let Some(url) = primer_enlace(trozos) {
            crate::ui::comandos::abrir_url(&url);
        }
    }
    painter.galley(resp.rect.min, galley, pal.texto);
}

fn primer_enlace(t: &[Trozo]) -> Option<String> {
    for x in t {
        match x {
            Trozo::Enlace { url, .. } => return Some(url.clone()),
            Trozo::Negrita(i) | Trozo::Cursiva(i) | Trozo::Tachado(i) => {
                if let Some(u) = primer_enlace(i) {
                    return Some(u);
                }
            }
            _ => {}
        }
    }
    None
}

fn append_trozos(job: &mut egui::text::LayoutJob, trozos: &[Trozo], fid: &FontId, color: Color32, acento: Color32, negrita: bool) {
    for t in trozos {
        match t {
            Trozo::Texto(s) => job.append(s, 0.0, fmt(fid, color, negrita, false, false, false)),
            Trozo::Negrita(i) => append_trozos(job, i, fid, color, acento, true),
            Trozo::Cursiva(i) => {
                for x in i {
                    match x {
                        Trozo::Texto(s) => job.append(s, 0.0, fmt(fid, color, negrita, true, false, false)),
                        _ => append_trozos(job, std::slice::from_ref(x), fid, color, acento, negrita),
                    }
                }
            }
            Trozo::Tachado(i) => append_trozos(job, i, fid, color, acento, negrita),
            Trozo::Codigo(s) => job.append(s, 0.0, egui::TextFormat { font_id: FontId::monospace(fid.size * 0.95), color, background: Color32::from_gray(40).gamma_multiply(0.15), ..Default::default() }),
            Trozo::Enlace { texto, .. } => {
                let plano: String = texto.iter().map(|x| x.plano()).collect();
                job.append(&plano, 0.0, egui::TextFormat { font_id: fid.clone(), color: acento, underline: Stroke::new(1.0, acento), ..Default::default() });
            }
        }
    }
}

fn fmt(fid: &FontId, color: Color32, bold: bool, italic: bool, _strike: bool, mono: bool) -> egui::TextFormat {
    egui::TextFormat {
        font_id: if mono { FontId::monospace(fid.size) } else { fid.clone() },
        color,
        italics: italic,
        extra_letter_spacing: if bold { 0.2 } else { 0.0 },
        ..Default::default()
    }
}

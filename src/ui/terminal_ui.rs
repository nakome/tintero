//! Panel del terminal integrado (ConPTY + vt100).
use super::*;
use eframe::egui::{pos2, vec2, Color32, FontId, Rect, Sense, Stroke};

fn color_vt(c: vt100::Color, defecto: Color32) -> Color32 {
    match c {
        vt100::Color::Default => defecto,
        vt100::Color::Idx(i) => {
            let [r, g, b] = crate::terminal::color_ansi(i);
            Color32::from_rgb(r, g, b)
        }
        vt100::Color::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
    }
}

impl App {
    pub fn panel_terminal(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal.clone();
        let r = egui::Panel::bottom("terminal")
            .resizable(true)
            .default_size(self.alto_terminal)
            .size_range(80.0..=900.0)
            .frame(egui::Frame::new().fill(pal.fondo_terminal).stroke(Stroke::new(1.0, pal.borde)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    let prog = self.terminal.as_ref().map(|t| t.programa.clone()).unwrap_or_default();
                    let nombre = std::path::Path::new(&prog).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or(prog);
                    ui.label(egui::RichText::new(format!("TERMINAL  {nombre}")).size(11.0).color(pal.texto_terminal.gamma_multiply(0.7)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("×").on_hover_text("Ocultar (Ctrl+`)").clicked() {
                            self.terminal_visible = false;
                            self.enfocar_editor = true;
                        }
                        if ui.small_button("Reiniciar").on_hover_text("Cierra el proceso y abre uno nuevo").clicked() {
                            self.terminal = None;
                            self.terminal_error = None;
                        }
                    });
                });
                let rect = ui.available_rect_before_wrap();
                // se reserva todo el espacio para que el panel no encoja al contenido
                ui.allocate_rect(rect, Sense::hover());
                self.dibujar_terminal(ui, rect);
            });
        self.alto_terminal = r.response.rect.height();
    }

    fn dibujar_terminal(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let pal = self.pal.clone();
        let fid = FontId::monospace((self.ajustes.tamano_fuente - 1.0).max(9.0));
        let (cw, lh) = ui.ctx().fonts_mut(|f| (f.glyph_width(&fid, 'M'), f.row_height(&fid)));
        let lh = lh.ceil();
        let area = rect.shrink2(vec2(6.0, 2.0));
        let cols = ((area.width() / cw).floor() as u16).max(10);
        let filas = ((area.height() / lh).floor() as u16).max(2);
        if self.terminal.is_none() && self.terminal_error.is_none() {
            let prog = crate::terminal::shell_por_defecto(&self.ajustes.terminal);
            let cwd = self.carpetas.first().cloned().or_else(|| self.vista_activa_id().and_then(|v| self.vistas.get(&v)).and_then(|v| self.docs.get(&v.doc)).and_then(|d| d.doc.path.as_ref()).and_then(|p| p.parent().map(|x| x.to_path_buf())));
            match crate::terminal::Terminal::abrir(&prog, cwd.as_deref(), filas, cols) {
                Ok(t) => {
                    self.terminal = Some(t);
                    self.enfocar_terminal = true;
                }
                Err(e) => self.terminal_error = Some(e),
            }
        }
        let id = egui::Id::new("terminal");
        let resp = ui.interact(rect, id, Sense::click());
        if resp.clicked() || std::mem::take(&mut self.enfocar_terminal) {
            resp.request_focus();
        }
        let enfocado = resp.has_focus();
        if enfocado {
            ui.memory_mut(|m| m.set_focus_lock_filter(id, egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true }));
        }
        let p = ui.painter_at(rect);
        if let Some(e) = &self.terminal_error {
            p.text(area.min, egui::Align2::LEFT_TOP, format!("{e}\nConfigura «terminal» en ajustes.json y pulsa Reiniciar."), fid, pal.git_mod);
            return;
        }
        let Some(t) = self.terminal.as_mut() else { return };
        t.redimensionar(filas, cols);
        // scroll con la rueda
        if resp.hovered() {
            let dy = ui.input(|i| i.smooth_scroll_delta.y);
            if dy != 0.0 {
                let s = t.parser.screen().scrollback() as i64;
                let n = (s + (dy / lh).round() as i64 * 3).max(0) as usize;
                t.parser.screen_mut().set_scrollback(n);
            }
        }
        // teclado
        if enfocado {
            let eventos = ui.input(|i| i.events.clone());
            let app_cursor = t.parser.screen().application_cursor();
            let mut salida: Vec<u8> = Vec::new();
            for ev in eventos {
                match ev {
                    egui::Event::Text(s) => salida.extend_from_slice(s.as_bytes()),
                    egui::Event::Paste(s) => salida.extend_from_slice(crate::util::normalizar_pegado(&s).replace('\n', "\r").as_bytes()),
                    egui::Event::Copy => {
                        // con Ctrl+C: interrumpir (como en una consola)
                        salida.push(3);
                    }
                    egui::Event::Cut => salida.push(0x18),
                    egui::Event::Key { key, pressed: true, modifiers, .. } => {
                        use egui::Key as K;
                        let flecha = |c: char| if app_cursor { format!("\x1bO{c}") } else { format!("\x1b[{c}") };
                        let s: Option<String> = match key {
                            K::Enter => Some("\r".into()),
                            K::Backspace => Some("\x7f".into()),
                            K::Tab => Some(if modifiers.shift { "\x1b[Z".into() } else { "\t".into() }),
                            K::Escape => Some("\x1b".into()),
                            K::ArrowUp => Some(flecha('A')),
                            K::ArrowDown => Some(flecha('B')),
                            K::ArrowRight => Some(flecha('C')),
                            K::ArrowLeft => Some(flecha('D')),
                            K::Home => Some("\x1b[H".into()),
                            K::End => Some("\x1b[F".into()),
                            K::Delete => Some("\x1b[3~".into()),
                            K::Insert => Some("\x1b[2~".into()),
                            K::PageUp => Some("\x1b[5~".into()),
                            K::PageDown => Some("\x1b[6~".into()),
                            _ if modifiers.ctrl && !modifiers.alt => {
                                let n = key.name();
                                if n.len() == 1 {
                                    let c = n.chars().next().unwrap().to_ascii_uppercase();
                                    if c.is_ascii_uppercase() && c != 'V' {
                                        Some(((c as u8 - b'A' + 1) as char).to_string())
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            }
                            _ => None,
                        };
                        if let Some(s) = s {
                            salida.extend_from_slice(s.as_bytes());
                        }
                    }
                    _ => {}
                }
            }
            if !salida.is_empty() {
                t.parser.screen_mut().set_scrollback(0);
                t.escribir(&salida);
            }
        }
        // pintar la rejilla
        let pantalla = t.parser.screen();
        let (cf, cc) = pantalla.cursor_position();
        let (nf, nc) = pantalla.size();
        for f in 0..nf {
            let y = area.top() + f as f32 * lh;
            let mut c = 0u16;
            while c < nc {
                let Some(celda) = pantalla.cell(f, c) else { c += 1; continue };
                let mut fg = color_vt(celda.fgcolor(), pal.texto_terminal);
                let mut bg = color_vt(celda.bgcolor(), Color32::TRANSPARENT);
                if celda.inverse() {
                    std::mem::swap(&mut fg, &mut bg);
                    if fg == Color32::TRANSPARENT {
                        fg = pal.fondo_terminal;
                    }
                    if bg == Color32::TRANSPARENT {
                        bg = pal.texto_terminal;
                    }
                }
                if celda.bold() && matches!(celda.fgcolor(), vt100::Color::Idx(0..=7)) {
                    if let vt100::Color::Idx(i) = celda.fgcolor() {
                        let [r, g, b] = crate::terminal::color_ansi(i + 8);
                        fg = Color32::from_rgb(r, g, b);
                    }
                }
                let x = area.left() + c as f32 * cw;
                let w = if celda.is_wide() { 2.0 } else { 1.0 };
                if bg != Color32::TRANSPARENT {
                    p.rect_filled(Rect::from_min_size(pos2(x, y), vec2(cw * w, lh)), 0.0, bg);
                }
                let s = celda.contents();
                if !s.is_empty() && s != " " {
                    p.text(pos2(x, y), egui::Align2::LEFT_TOP, s, fid.clone(), fg);
                }
                c += if celda.is_wide() { 2 } else { 1 };
            }
        }
        if !pantalla.hide_cursor() && pantalla.scrollback() == 0 {
            let r = Rect::from_min_size(pos2(area.left() + cc as f32 * cw, area.top() + cf as f32 * lh), vec2(cw, lh));
            if enfocado {
                p.rect_filled(r, 0.0, pal.cursor.gamma_multiply(0.7));
            } else {
                p.rect_stroke(r, 0.0, Stroke::new(1.0, pal.cursor), egui::StrokeKind::Inside);
            }
        }
        if !t.vivo {
            p.text(pos2(area.left(), area.bottom() - lh), egui::Align2::LEFT_TOP, "[proceso terminado — pulsa Reiniciar]", fid, pal.git_mod);
        }
    }
}

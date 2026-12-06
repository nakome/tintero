//! Prueba del portapapeles del sistema con el mismo código que usa Tintero (egui-winit + arboard).
//!   portapapeles leer [archivo]       → escribe el texto del portapapeles (en el archivo, o por pantalla)
//!   portapapeles escribir <texto>     → lo pone en el portapapeles ("\n" se convierte en salto de línea)
use egui_winit::clipboard::Clipboard;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // SAFETY: sin display handle (None): arboard usa la conexión por defecto.
    let mut c = unsafe { Clipboard::new(None) };
    match args.first().map(|s| s.as_str()) {
        Some("leer") => {
            let t = c.get().unwrap_or_default();
            let info = format!("{} caracteres, CRLF={}\n{}", t.chars().count(), t.contains("\r\n"), t);
            match args.get(1) {
                Some(f) => std::fs::write(f, info).unwrap(),
                None => println!("{info}"),
            }
        }
        Some("escribir") => {
            let t = args.get(1).cloned().unwrap_or_default().replace("\\n", "\n");
            c.set_text(t);
            // en X11 el texto lo sirve este proceso: se queda un rato vivo
            if cfg!(unix) {
                std::thread::sleep(std::time::Duration::from_secs(30));
            }
        }
        _ => eprintln!("uso: portapapeles leer [archivo] | escribir <texto>"),
    }
}

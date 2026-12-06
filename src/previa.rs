//! Vista previa en vivo de Markdown y HTML, y un servidor local de recarga en 127.0.0.1.
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

pub struct EstadoPrevia {
    pub html: String,
    pub revision: u64,
    /// Carpeta desde la que se sirven imágenes y recursos locales (la del archivo abierto).
    pub raiz: Option<PathBuf>,
}

pub struct ServidorPrevia {
    pub puerto: u16,
    estado: Arc<Mutex<EstadoPrevia>>,
    revision: Arc<AtomicU64>,
    parar: Arc<AtomicBool>,
    hilo: Option<JoinHandle<()>>,
}

impl ServidorPrevia {
    pub fn arrancar(html: String, raiz: Option<PathBuf>) -> Result<Self, String> {
        let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0))).map_err(|e| format!("no se pudo abrir el puerto local: {e}"))?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let puerto = listener.local_addr().map_err(|e| e.to_string())?.port();
        let estado = Arc::new(Mutex::new(EstadoPrevia { html, revision: 1, raiz }));
        let revision = Arc::new(AtomicU64::new(1));
        let parar = Arc::new(AtomicBool::new(false));
        let est = estado.clone();
        let rev = revision.clone();
        let stop = parar.clone();
        let hilo = std::thread::Builder::new()
            .name("tintero-previa".into())
            .spawn(move || bucle(listener, est, rev, stop))
            .map_err(|e| e.to_string())?;
        Ok(ServidorPrevia { puerto, estado, revision, parar, hilo: Some(hilo) })
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/", self.puerto)
    }

    pub fn actualizar(&self, html: String, raiz: Option<PathBuf>) {
        let mut g = self.estado.lock().unwrap();
        if g.html != html || g.raiz != raiz {
            g.html = html;
            g.raiz = raiz;
            g.revision = g.revision.saturating_add(1);
            self.revision.store(g.revision, Ordering::Relaxed);
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Relaxed)
    }
}

impl Drop for ServidorPrevia {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], self.puerto)), Duration::from_millis(200));
        if let Some(h) = self.hilo.take() {
            let _ = h.join();
        }
    }
}

fn bucle(listener: TcpListener, estado: Arc<Mutex<EstadoPrevia>>, _rev: Arc<AtomicU64>, parar: Arc<AtomicBool>) {
    while !parar.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((mut s, addr)) => {
                if !addr.ip().is_loopback() {
                    let _ = s.shutdown(std::net::Shutdown::Both);
                    continue;
                }
                let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
                atender(&mut s, &estado);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(40));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(80)),
        }
    }
}

fn atender(s: &mut TcpStream, estado: &Arc<Mutex<EstadoPrevia>>) {
    let mut buf = [0u8; 4096];
    let n = match s.read(&mut buf) {
        Ok(n) => n,
        Err(_) => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let linea = req.lines().next().unwrap_or("");
    let ruta = linea.split_whitespace().nth(1).unwrap_or("/");
    let ruta = ruta.split('?').next().unwrap_or(ruta);
    if ruta == "/revision" {
        let r = estado.lock().unwrap().revision;
        responder(s, "text/plain; charset=utf-8", r.to_string().as_bytes());
        return;
    }
    if ruta == "/" || ruta == "/index.html" {
        let (mut html, rev) = {
            let g = estado.lock().unwrap();
            (g.html.clone(), g.revision)
        };
        inyectar_recarga(&mut html, rev);
        responder(s, "text/html; charset=utf-8", html.as_bytes());
        return;
    }
    // recurso local: solo dentro de la carpeta del archivo
    let rel = percent_decode(ruta.trim_start_matches('/'));
    if rel.contains("..") || Path::new(&rel).is_absolute() {
        responder_err(s, 400, "ruta no permitida");
        return;
    }
    let raiz = estado.lock().unwrap().raiz.clone();
    let Some(raiz) = raiz else {
        responder_err(s, 404, "no encontrado");
        return;
    };
    let candidato = raiz.join(&rel);
    let ok = std::fs::canonicalize(&candidato).ok().and_then(|c| std::fs::canonicalize(&raiz).ok().map(|r| (c, r))).is_some_and(|(c, r)| c.starts_with(&r));
    if !ok {
        responder_err(s, 404, "no encontrado");
        return;
    }
    match std::fs::read(&candidato) {
        Ok(b) => responder(s, tipo_mime(&rel), &b),
        Err(_) => responder_err(s, 404, "no encontrado"),
    }
}

fn inyectar_recarga(html: &mut String, _rev: u64) {
    const JS: &str = r#"<script>(function(){let t=0;async function c(){try{const r=await fetch("/revision");const n=await r.text();if(t&&n!==t) location.reload();t=n;}catch(e){}}c();setInterval(c,400);})();</script>"#;
    if let Some(i) = html.to_ascii_lowercase().rfind("</body>") {
        html.insert_str(i, JS);
    } else {
        html.push_str(JS);
    }
}

fn responder(s: &mut TcpStream, tipo: &str, cuerpo: &[u8]) {
    let h = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        cuerpo.len()
    );
    let _ = s.write_all(h.as_bytes());
    let _ = s.write_all(cuerpo);
}

fn responder_err(s: &mut TcpStream, code: u16, msg: &str) {
    let body = msg.as_bytes();
    let h = format!("HTTP/1.1 {code} X\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    let _ = s.write_all(h.as_bytes());
    let _ = s.write_all(body);
}

fn tipo_mime(nombre: &str) -> &'static str {
    match Path::new(nombre).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "txt" | "md" => "text/plain; charset=utf-8",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        _ => "application/octet-stream",
    }
}

fn percent_decode(s: &str) -> String {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or(""), 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Carga una imagen local (png, jpeg, gif, webp) para la vista previa nativa.
pub fn cargar_imagen(ruta: &Path) -> Option<eframe::egui::ColorImage> {
    let bytes = std::fs::read(ruta).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let rgba = img.into_raw();
    Some(eframe::egui::ColorImage::from_rgba_unmultiplied(size, &rgba))
}

/// Resuelve una ruta de imagen relativa al archivo abierto. No sale de la carpeta del archivo
/// ni acepta rutas absolutas ajenas (salvo que estén dentro de esa carpeta).
pub fn resolver_imagen(base: Option<&Path>, dest: &str) -> Option<PathBuf> {
    if dest.starts_with("http://") || dest.starts_with("https://") || dest.starts_with("data:") {
        return None;
    }
    let p = Path::new(dest);
    let candidato = if p.is_absolute() {
        p.to_path_buf()
    } else {
        base.and_then(|b| b.parent()).unwrap_or(Path::new(".")).join(p)
    };
    let c = std::fs::canonicalize(&candidato).ok()?;
    if let Some(b) = base.and_then(|b| b.parent()).and_then(|p| std::fs::canonicalize(p).ok()) {
        if !c.starts_with(&b) {
            return None;
        }
    }
    if c.is_file() { Some(c) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servidor_local_recarga_y_no_sale_de_la_carpeta() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("ok.txt"), "hola").unwrap();
        let html = "<html><body><p>v1</p></body></html>".to_string();
        let srv = ServidorPrevia::arrancar(html, Some(dir.path().to_path_buf())).unwrap();
        let url = srv.url();
        assert!(url.starts_with("http://127.0.0.1:"));
        // espera a que acepte
        std::thread::sleep(Duration::from_millis(80));
        let cuerpo = leer(&format!("{url}")).unwrap();
        assert!(cuerpo.contains("v1"), "{cuerpo}");
        assert!(cuerpo.contains("/revision"), "{cuerpo}");
        let r1 = leer(&format!("{url}revision")).unwrap();
        srv.actualizar("<html><body><p>v2</p></body></html>".into(), Some(dir.path().to_path_buf()));
        let r2 = leer(&format!("{url}revision")).unwrap();
        assert_ne!(r1, r2);
        let cuerpo2 = leer(&url).unwrap();
        assert!(cuerpo2.contains("v2"));
        let ok = leer(&format!("{url}ok.txt")).unwrap();
        assert_eq!(ok, "hola");
        // path traversal
        let mal = intentar(&format!("{url}../Cargo.toml"));
        let texto = match &mal { Ok(t) | Err(t) => t.clone() };
        assert!(mal.is_err() || texto.contains("no encontrado") || texto.contains("no permit") || texto.contains("400"), "{mal:?}");
        drop(srv);
    }

    fn leer(url: &str) -> Result<String, String> {
        intentar(url)
    }
    fn intentar(url: &str) -> Result<String, String> {
        let u = url.strip_prefix("http://").unwrap();
        let (host, path) = u.split_once('/').unwrap_or((u, ""));
        let (h, p) = host.split_once(':').unwrap();
        let port: u16 = p.parse().unwrap();
        let mut s = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_secs(1)).map_err(|e| e.to_string())?;
        s.set_read_timeout(Some(Duration::from_secs(2))).ok();
        let req = format!("GET /{path} HTTP/1.1\r\nHost: {h}\r\nConnection: close\r\n\r\n");
        s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
        let mut buf = Vec::new();
        s.read_to_end(&mut buf).ok();
        let t = String::from_utf8_lossy(&buf);
        let c = t.split("\r\n\r\n").nth(1).unwrap_or(&t).to_string();
        if t.starts_with("HTTP/1.1 200") { Ok(c) } else { Err(t.into()) }
    }
}

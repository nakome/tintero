//! Terminal integrado: PowerShell/cmd mediante ConPTY (portable-pty) y emulación VT con vt100.
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};
use std::io::{Read, Write};
use std::sync::mpsc::{channel, Receiver};

pub struct Terminal {
    pub parser: vt100::Parser,
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    rx: Receiver<Vec<u8>>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    pub vivo: bool,
    pub filas: u16,
    pub cols: u16,
    pub programa: String,
}

pub fn shell_por_defecto(preferido: &str) -> String {
    if !preferido.trim().is_empty() {
        return preferido.trim().to_string();
    }
    #[cfg(windows)]
    {
        let sys = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        let ps = format!("{sys}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe");
        if std::path::Path::new(&ps).exists() {
            return ps;
        }
        std::env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".into())
    }
    #[cfg(not(windows))]
    {
        std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".into())
    }
}

impl Terminal {
    pub fn abrir(programa: &str, cwd: Option<&std::path::Path>, filas: u16, cols: u16) -> Result<Terminal, String> {
        let pty = native_pty_system();
        let par = pty.openpty(PtySize { rows: filas, cols, pixel_width: 0, pixel_height: 0 }).map_err(|e| format!("No se pudo abrir el terminal: {e}"))?;
        let mut partes = programa.split_whitespace();
        let exe = partes.next().unwrap_or("cmd.exe");
        let mut cmd = CommandBuilder::new(exe);
        for a in partes {
            cmd.arg(a);
        }
        if exe.to_lowercase().ends_with("powershell.exe") {
            cmd.arg("-NoLogo");
        }
        if let Some(d) = cwd {
            cmd.cwd(d);
        } else if let Ok(d) = std::env::current_dir() {
            cmd.cwd(d);
        }
        cmd.env("TERM", "xterm-256color");
        let child = par.slave.spawn_command(cmd).map_err(|e| format!("No se pudo iniciar {exe}: {e}"))?;
        drop(par.slave);
        let mut reader = par.master.try_clone_reader().map_err(|e| e.to_string())?;
        let writer = par.master.take_writer().map_err(|e| e.to_string())?;
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        Ok(Terminal { parser: vt100::Parser::new(filas, cols, 2000), master: par.master, writer, rx, child, vivo: true, filas, cols, programa: programa.to_string() })
    }

    /// Procesa la salida pendiente. Devuelve true si llegó algo.
    pub fn bombear(&mut self) -> bool {
        let mut algo = false;
        while let Ok(b) = self.rx.try_recv() {
            self.parser.process(&b);
            self.responder_consultas(&b);
            algo = true;
        }
        if let Ok(Some(_)) = self.child.try_wait() {
            self.vivo = false;
        }
        algo
    }

    /// ConPTY (Windows) pregunta la posición del cursor (ESC[6n) al arrancar y no muestra
    /// nada hasta recibir respuesta; también se responde a la identificación (ESC[c).
    fn responder_consultas(&mut self, b: &[u8]) {
        let buscar = |pat: &[u8]| b.windows(pat.len()).filter(|w| *w == pat).count();
        for _ in 0..buscar(b"\x1b[6n") {
            let (f, c) = self.parser.screen().cursor_position();
            let r = format!("\x1b[{};{}R", f + 1, c + 1);
            self.escribir(r.as_bytes());
        }
        for _ in 0..(buscar(b"\x1b[c") + buscar(b"\x1b[0c")) {
            self.escribir(b"\x1b[?1;2c");
        }
    }

    pub fn escribir(&mut self, b: &[u8]) {
        let _ = self.writer.write_all(b);
        let _ = self.writer.flush();
    }

    pub fn redimensionar(&mut self, filas: u16, cols: u16) {
        let filas = filas.max(2);
        let cols = cols.max(10);
        if filas == self.filas && cols == self.cols {
            return;
        }
        self.filas = filas;
        self.cols = cols;
        let _ = self.master.resize(PtySize { rows: filas, cols, pixel_width: 0, pixel_height: 0 });
        self.parser.screen_mut().set_size(filas, cols);
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

/// Paleta de 16 colores ANSI + cubo 256.
pub fn color_ansi(i: u8) -> [u8; 3] {
    const B: [[u8; 3]; 16] = [
        [0x1d, 0x1f, 0x21], [0xcc, 0x66, 0x66], [0x99, 0xc7, 0x94], [0xfa, 0xc8, 0x63], [0x66, 0x99, 0xcc], [0xc6, 0x95, 0xc6], [0x5f, 0xb4, 0xb4], [0xc0, 0xc5, 0xce],
        [0x65, 0x73, 0x7e], [0xec, 0x5f, 0x66], [0xa8, 0xd8, 0xa2], [0xfd, 0xd8, 0x8a], [0x8a, 0xb6, 0xe6], [0xd8, 0xb0, 0xd8], [0x8a, 0xd4, 0xd4], [0xff, 0xff, 0xff],
    ];
    if i < 16 {
        B[i as usize]
    } else if i < 232 {
        let n = i - 16;
        let f = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
        [f(n / 36), f((n / 6) % 6), f(n % 6)]
    } else {
        let g = 8 + (i - 232) * 10;
        [g, g, g]
    }
}

//! Utilidades varias.
use std::process::Command;

/// En Windows evita que se abra una consola al lanzar procesos auxiliares (git, rustfmt).
pub fn sin_ventana(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

/// Coincidencia difusa: todas las letras del patrón en orden. Devuelve puntuación (mayor = mejor).
/// Minúsculas y sin tildes, para buscar «lineas» y encontrar «líneas».
pub fn plegar(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            c => c,
        })
        .collect()
}

pub fn fuzzy(patron: &str, texto: &str) -> Option<i32> {
    if patron.is_empty() {
        return Some(0);
    }
    let tl = plegar(texto);
    let pl = plegar(patron);
    let t: Vec<char> = tl.chars().collect();
    let p: Vec<char> = pl.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some(i) = tl.find(&pl) {
        return Some(1000 - i as i32);
    }
    let mut score = 0;
    let mut ti = 0;
    let mut last = None;
    for pc in p {
        let mut found = false;
        while ti < t.len() {
            if t[ti] == pc {
                score += if last == Some(ti.wrapping_sub(1)) { 8 } else { 1 };
                if ti == 0 || !t[ti - 1].is_alphanumeric() {
                    score += 5;
                }
                last = Some(ti);
                ti += 1;
                found = true;
                break;
            }
            ti += 1;
        }
        if !found {
            return None;
        }
    }
    Some(score)
}

/// Texto pegado desde el portapapeles del sistema → saltos de línea internos ("\n").
/// Acepta CRLF (Windows), CR suelto (Mac antiguo) y LF.
pub fn normalizar_pegado(t: &str) -> String {
    t.replace("\r\n", "\n").replace('\r', "\n")
}

/// Texto que se copia al portapapeles del sistema: en Windows con CRLF, para que el
/// Bloc de notas y otros programas vean las líneas; en el resto, con LF.
pub fn para_portapapeles(t: &str, windows: bool) -> String {
    let n = normalizar_pegado(t);
    if windows { n.replace('\n', "\r\n") } else { n }
}

/// Copia texto al portapapeles del sistema (egui lo entrega a arboard al final del fotograma).
pub fn copiar(ctx: &eframe::egui::Context, t: &str) {
    ctx.copy_text(para_portapapeles(t, cfg!(windows)));
}

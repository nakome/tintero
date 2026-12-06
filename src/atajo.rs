//! Análisis de atajos de teclado (incluye los de plugins) y detección de conflictos.
use eframe::egui::Key;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Atajo {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub tecla: Key,
}

impl Atajo {
    pub fn nuevo(ctrl: bool, shift: bool, alt: bool, tecla: Key) -> Self {
        Atajo { ctrl, shift, alt, tecla }
    }

    /// Ctrl+Alt (sin ser solo flechas) choca con AltGr en teclados españoles.
    pub fn choca_con_altgr(&self) -> bool {
        self.ctrl
            && self.alt
            && !matches!(self.tecla, Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight)
    }

    pub fn texto(&self) -> String {
        let mut p: Vec<String> = Vec::new();
        if self.ctrl {
            p.push("Ctrl".into());
        }
        if self.shift {
            p.push("Mayús".into());
        }
        if self.alt {
            p.push("Alt".into());
        }
        p.push(nombre_tecla(self.tecla));
        p.join("+")
    }
}

/// Interpreta un atajo escrito por el usuario o en plugin.json.
/// Acepta «Ctrl+Mayús+J», «ctrl+shift+j», «Alt+F3», «F5», «Ctrl+Mayús+[», etc.
pub fn parsear(s: &str) -> Result<Atajo, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("atajo vacío".into());
    }
    let partes: Vec<&str> = s.split('+').map(|p| p.trim()).filter(|p| !p.is_empty()).collect();
    if partes.is_empty() {
        return Err("atajo vacío".into());
    }
    let mut ctrl = false;
    let mut shift = false;
    let mut alt = false;
    let mut tecla: Option<Key> = None;
    for p in &partes {
        match normaliza(p).as_str() {
            "ctrl" | "control" | "cmd" | "command" | "meta" | "super" => ctrl = true,
            "mayus" | "mayús" | "mayusculas" | "mayúsculas" | "shift" => shift = true,
            "alt" | "option" | "opcion" | "opción" => alt = true,
            "altgr" | "altgraph" => {
                ctrl = true;
                alt = true;
            }
            otro => {
                if tecla.is_some() {
                    return Err(format!("atajo no válido: «{s}»"));
                }
                tecla = Some(parsear_tecla(otro).ok_or_else(|| format!("tecla no reconocida: «{p}»"))?);
            }
        }
    }
    let tecla = tecla.ok_or_else(|| format!("falta la tecla en «{s}»"))?;
    Ok(Atajo { ctrl, shift, alt, tecla })
}

fn normaliza(s: &str) -> String {
    s.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect::<String>().replace('ú', "u").replace('é', "e").replace('ó', "o").replace('á', "a").replace('í', "i")
}

fn parsear_tecla(s: &str) -> Option<Key> {
    let n = normaliza(s);
    if n.len() == 1 {
        let c = n.chars().next().unwrap();
        if c.is_ascii_alphabetic() {
            return letra(c);
        }
        if c.is_ascii_digit() {
            return digito(c);
        }
        return match c {
            '+' => Some(Key::Plus),
            '-' => Some(Key::Minus),
            '=' => Some(Key::Equals),
            ',' => Some(Key::Comma),
            '.' => Some(Key::Period),
            '[' => Some(Key::OpenBracket),
            ']' => Some(Key::CloseBracket),
            '/' => Some(Key::Slash),
            '\\' => Some(Key::Backslash),
            '`' => Some(Key::Backtick),
            ';' => Some(Key::Semicolon),
            '\'' => Some(Key::Quote),
            _ => None,
        };
    }
    if let Some(rest) = n.strip_prefix('f') {
        if let Ok(i) = rest.parse::<u8>() {
            return funcion(i);
        }
    }
    match n.as_str() {
        "plus" | "mas" | "más" => Some(Key::Plus),
        "minus" | "menos" => Some(Key::Minus),
        "equals" | "igual" => Some(Key::Equals),
        "comma" | "coma" => Some(Key::Comma),
        "period" | "punto" => Some(Key::Period),
        "openbracket" | "corcheteizq" | "corcheteabierto" | "corchete_izq" => Some(Key::OpenBracket),
        "closebracket" | "corcheteder" | "corchetecerrado" | "corchete_der" => Some(Key::CloseBracket),
        "slash" | "barra" => Some(Key::Slash),
        "backslash" | "contrabarra" => Some(Key::Backslash),
        "backtick" => Some(Key::Backtick),
        "tab" | "tabulador" => Some(Key::Tab),
        "enter" | "intro" | "return" => Some(Key::Enter),
        "space" | "espacio" | "spacebar" => Some(Key::Space),
        "escape" | "esc" => Some(Key::Escape),
        "backspace" | "retroceso" => Some(Key::Backspace),
        "delete" | "supr" | "suprimir" => Some(Key::Delete),
        "home" | "inicio" => Some(Key::Home),
        "end" | "fin" => Some(Key::End),
        "pageup" | "repag" | "repág" | "repagina" => Some(Key::PageUp),
        "pagedown" | "avpag" | "avpág" | "avpagina" => Some(Key::PageDown),
        "arrowup" | "arriba" | "up" | "↑" => Some(Key::ArrowUp),
        "arrowdown" | "abajo" | "down" | "↓" => Some(Key::ArrowDown),
        "arrowleft" | "izquierda" | "left" | "←" => Some(Key::ArrowLeft),
        "arrowright" | "derecha" | "right" | "→" => Some(Key::ArrowRight),
        "num0" | "numpad0" => Some(Key::Num0),
        "num1" | "numpad1" => Some(Key::Num1),
        "num2" | "numpad2" => Some(Key::Num2),
        "num3" | "numpad3" => Some(Key::Num3),
        "num4" | "numpad4" => Some(Key::Num4),
        "num5" | "numpad5" => Some(Key::Num5),
        "num6" | "numpad6" => Some(Key::Num6),
        "num7" | "numpad7" => Some(Key::Num7),
        "num8" | "numpad8" => Some(Key::Num8),
        "num9" | "numpad9" => Some(Key::Num9),
        _ => None,
    }
}

fn letra(c: char) -> Option<Key> {
    Some(match c {
        'a' => Key::A, 'b' => Key::B, 'c' => Key::C, 'd' => Key::D, 'e' => Key::E,
        'f' => Key::F, 'g' => Key::G, 'h' => Key::H, 'i' => Key::I, 'j' => Key::J,
        'k' => Key::K, 'l' => Key::L, 'm' => Key::M, 'n' => Key::N, 'o' => Key::O,
        'p' => Key::P, 'q' => Key::Q, 'r' => Key::R, 's' => Key::S, 't' => Key::T,
        'u' => Key::U, 'v' => Key::V, 'w' => Key::W, 'x' => Key::X, 'y' => Key::Y,
        'z' => Key::Z, _ => return None,
    })
}

fn digito(c: char) -> Option<Key> {
    Some(match c {
        '0' => Key::Num0, '1' => Key::Num1, '2' => Key::Num2, '3' => Key::Num3, '4' => Key::Num4,
        '5' => Key::Num5, '6' => Key::Num6, '7' => Key::Num7, '8' => Key::Num8, '9' => Key::Num9,
        _ => return None,
    })
}

fn funcion(i: u8) -> Option<Key> {
    Some(match i {
        1 => Key::F1, 2 => Key::F2, 3 => Key::F3, 4 => Key::F4, 5 => Key::F5, 6 => Key::F6,
        7 => Key::F7, 8 => Key::F8, 9 => Key::F9, 10 => Key::F10, 11 => Key::F11, 12 => Key::F12,
        13 => Key::F13, 14 => Key::F14, 15 => Key::F15, 16 => Key::F16, 17 => Key::F17, 18 => Key::F18,
        19 => Key::F19, 20 => Key::F20, _ => return None,
    })
}

fn nombre_tecla(k: Key) -> String {
    match k {
        Key::ArrowUp => "↑".into(),
        Key::ArrowDown => "↓".into(),
        Key::ArrowLeft => "←".into(),
        Key::ArrowRight => "→".into(),
        Key::OpenBracket => "[".into(),
        Key::CloseBracket => "]".into(),
        Key::Plus => "+".into(),
        Key::Minus => "-".into(),
        Key::Equals => "=".into(),
        Key::Comma => ",".into(),
        Key::Period => ".".into(),
        Key::Slash => "/".into(),
        Key::Backslash => "\\".into(),
        Key::Backtick => "`".into(),
        Key::Tab => "Tab".into(),
        Key::Enter => "Intro".into(),
        Key::Space => "Espacio".into(),
        Key::Escape => "Esc".into(),
        Key::Backspace => "Retroceso".into(),
        Key::Delete => "Supr".into(),
        Key::Home => "Inicio".into(),
        Key::End => "Fin".into(),
        Key::PageUp => "RePág".into(),
        Key::PageDown => "AvPág".into(),
        Key::A => "A".into(), Key::B => "B".into(), Key::C => "C".into(), Key::D => "D".into(),
        Key::E => "E".into(), Key::F => "F".into(), Key::G => "G".into(), Key::H => "H".into(),
        Key::I => "I".into(), Key::J => "J".into(), Key::K => "K".into(), Key::L => "L".into(),
        Key::M => "M".into(), Key::N => "N".into(), Key::O => "O".into(), Key::P => "P".into(),
        Key::Q => "Q".into(), Key::R => "R".into(), Key::S => "S".into(), Key::T => "T".into(),
        Key::U => "U".into(), Key::V => "V".into(), Key::W => "W".into(), Key::X => "X".into(),
        Key::Y => "Y".into(), Key::Z => "Z".into(),
        Key::Num0 => "0".into(), Key::Num1 => "1".into(), Key::Num2 => "2".into(), Key::Num3 => "3".into(),
        Key::Num4 => "4".into(), Key::Num5 => "5".into(), Key::Num6 => "6".into(), Key::Num7 => "7".into(),
        Key::Num8 => "8".into(), Key::Num9 => "9".into(),
        Key::F1 => "F1".into(), Key::F2 => "F2".into(), Key::F3 => "F3".into(), Key::F4 => "F4".into(),
        Key::F5 => "F5".into(), Key::F6 => "F6".into(), Key::F7 => "F7".into(), Key::F8 => "F8".into(),
        Key::F9 => "F9".into(), Key::F10 => "F10".into(), Key::F11 => "F11".into(), Key::F12 => "F12".into(),
        other => {
            let s = format!("{other:?}");
            s.strip_prefix("Num").unwrap_or(&s).to_string()
        }
    }
}

/// Avisos por un atajo de plugin: conflicto con un atajo integrado o con AltGr.
pub fn avisos(atajo: &Atajo, id_plugin: &str, titulo: &str, integrados: &[(Atajo, &str)]) -> Vec<String> {
    let mut v = Vec::new();
    if atajo.choca_con_altgr() {
        v.push(format!(
            "{id_plugin}: el atajo {} de «{titulo}» usa Ctrl+Alt, que en teclados españoles es AltGr y puede impedir escribir @, #, [, ] u otros signos.",
            atajo.texto()
        ));
    }
    for (a, id) in integrados {
        if a == atajo {
            v.push(format!(
                "{id_plugin}: el atajo {} de «{titulo}» coincide con el comando integrado «{id}». Se usará el atajo integrado.",
                atajo.texto()
            ));
        }
    }
    v
}

/// Recorre los atajos de plugins y devuelve avisos de conflicto entre ellos (el primero se queda).
pub fn avisos_entre_plugins(lista: &[(String, String, Atajo)]) -> Vec<String> {
    let mut visto: BTreeMap<String, String> = BTreeMap::new();
    let mut v = Vec::new();
    for (id, titulo, at) in lista {
        let k = format!("{}-{}-{}-{:?}", at.ctrl, at.shift, at.alt, at.tecla);
        if let Some(prev) = visto.get(&k) {
            v.push(format!("Los plugins «{prev}» y «{id}: {titulo}» comparten el atajo {}. Se usará el primero.", at.texto()));
        } else {
            visto.insert(k, format!("{id}: {titulo}"));
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_formas_habituales() {
        let a = parsear("Ctrl+Mayús+J").unwrap();
        assert!(a.ctrl && a.shift && !a.alt && a.tecla == Key::J);
        assert_eq!(a.texto(), "Ctrl+Mayús+J");
        assert_eq!(parsear("ctrl+shift+j").unwrap(), a);
        let b = parsear("Alt+F3").unwrap();
        assert!(b.alt && !b.ctrl && b.tecla == Key::F3);
        assert_eq!(parsear("Ctrl+Mayús+[").unwrap().tecla, Key::OpenBracket);
        assert_eq!(parsear("Ctrl+Mayús+]").unwrap().tecla, Key::CloseBracket);
        assert_eq!(parsear("Ctrl+Espacio").unwrap().tecla, Key::Space);
        assert_eq!(parsear("F5").unwrap().tecla, Key::F5);
        assert!(parsear("").is_err());
        assert!(parsear("Ctrl+").is_err());
        assert!(parsear("Ctrl+Foo").is_err());
    }

    #[test]
    fn altgr_y_conflictos() {
        let a = parsear("Ctrl+Alt+J").unwrap();
        assert!(a.choca_con_altgr());
        let flecha = parsear("Ctrl+Alt+Arriba").unwrap();
        assert!(!flecha.choca_con_altgr());
        let integrados = vec![(parsear("Ctrl+S").unwrap(), "archivo.guardar")];
        let avisos = avisos(&parsear("Ctrl+S").unwrap(), "demo", "Guardar dos veces", &integrados);
        assert!(avisos.iter().any(|x| x.contains("archivo.guardar")));
        let entre = avisos_entre_plugins(&[
            ("a".into(), "Uno".into(), parsear("Ctrl+Mayús+J").unwrap()),
            ("b".into(), "Dos".into(), parsear("Ctrl+Mayús+J").unwrap()),
        ]);
        assert_eq!(entre.len(), 1);
    }
}

//! Gestor de temas y plugins: instalar desde carpeta, .json o .zip; activar/desactivar; eliminar.
//! Los zip se validan: no se aceptan rutas absolutas ni con «..» (path traversal).
use crate::plugins::{Manifiesto, Plugin};
use crate::theme::Tema;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

const MAX_TOTAL: u64 = 20 * 1024 * 1024;
const MAX_ARCHIVOS: usize = 500;

#[derive(Debug, Clone, PartialEq)]
pub enum Instalado {
    Tema { nombre: String, archivo: PathBuf },
    Plugin { id: String, nombre: String, carpeta: PathBuf },
}

impl Instalado {
    pub fn describir(&self) -> String {
        match self {
            Instalado::Tema { nombre, .. } => format!("tema «{nombre}»"),
            Instalado::Plugin { nombre, .. } => format!("plugin «{nombre}»"),
        }
    }
}

/// Nombre de archivo/carpeta seguro a partir de un nombre libre.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.trim().to_lowercase().chars() {
        let c = match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() { "sin-nombre".into() } else { out }
}

/// Ruta relativa segura (sin raíz, sin «..», sin unidades de Windows).
pub fn ruta_segura(nombre: &str) -> Option<PathBuf> {
    let n = nombre.replace('\\', "/");
    if n.starts_with('/') || n.contains(':') {
        return None;
    }
    let p = Path::new(&n);
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::Normal(x) => out.push(x),
            Component::CurDir => {}
            _ => return None,
        }
    }
    if out.as_os_str().is_empty() { None } else { Some(out) }
}

fn validar_tema(t: &Tema) -> Result<(), String> {
    if t.nombre.trim().is_empty() {
        return Err("el tema no tiene nombre".into());
    }
    let malos = t.validar();
    if !malos.is_empty() {
        return Err(format!("colores no válidos en el tema «{}»: {}", t.nombre, malos.join(", ")));
    }
    Ok(())
}

fn guardar_tema(t: &Tema, dir_temas: &Path) -> Result<Instalado, String> {
    validar_tema(t)?;
    std::fs::create_dir_all(dir_temas).map_err(|e| e.to_string())?;
    let archivo = dir_temas.join(format!("{}.json", slug(&t.nombre)));
    crate::config::escribir_json(&archivo, t)?;
    Ok(Instalado::Tema { nombre: t.nombre.clone(), archivo })
}

fn leer_tema(bytes: &[u8]) -> Option<Tema> {
    let b = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let v: serde_json::Value = serde_json::from_slice(b).ok()?;
    // un tema debe tener "nombre" y al menos "ui" o "sintaxis"
    if v.get("nombre").is_none() || (v.get("ui").is_none() && v.get("sintaxis").is_none()) {
        return None;
    }
    Tema::desde_valor(v).ok()
}

/// Instala desde un .json (tema), una carpeta o un .zip (tema(s) o plugin, se detecta solo).
pub fn instalar(origen: &Path, dir_temas: &Path, dir_plugins: &Path) -> Result<Vec<Instalado>, String> {
    let ext = origen.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if origen.is_dir() {
        if origen.join("plugin.json").exists() {
            return Ok(vec![instalar_plugin_carpeta(origen, dir_plugins)?]);
        }
        let mut res = Vec::new();
        let rd = std::fs::read_dir(origen).map_err(|e| e.to_string())?;
        let mut hijos: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        hijos.sort();
        for p in hijos {
            if p.is_dir() && p.join("plugin.json").exists() {
                res.push(instalar_plugin_carpeta(&p, dir_plugins)?);
            } else if p.extension().is_some_and(|e| e == "json") {
                if let Some(t) = std::fs::read(&p).ok().and_then(|b| leer_tema(&b)) {
                    res.push(guardar_tema(&t, dir_temas)?);
                }
            }
        }
        if res.is_empty() {
            return Err("la carpeta no contiene ningún plugin (plugin.json) ni tema (.json)".into());
        }
        return Ok(res);
    }
    match ext.as_str() {
        "json" => {
            let b = std::fs::read(origen).map_err(|e| e.to_string())?;
            if origen.file_name().is_some_and(|f| f == "plugin.json") {
                let carpeta = origen.parent().ok_or("ruta no válida")?;
                return Ok(vec![instalar_plugin_carpeta(carpeta, dir_plugins)?]);
            }
            let t = leer_tema(&b).ok_or("el JSON no es un tema válido (necesita \"nombre\" y \"ui\" o \"sintaxis\")")?;
            Ok(vec![guardar_tema(&t, dir_temas)?])
        }
        "zip" => instalar_zip(origen, dir_temas, dir_plugins),
        _ => Err("formato no admitido: usa una carpeta, un .json o un .zip".into()),
    }
}

fn instalar_plugin_carpeta(origen: &Path, dir_plugins: &Path) -> Result<Instalado, String> {
    let man: Manifiesto = crate::config::leer_json::<Option<Manifiesto>>(&origen.join("plugin.json"))?.ok_or("falta plugin.json")?;
    if ruta_segura(&man.script).is_none() {
        return Err("el script del plugin debe estar dentro de su carpeta".into());
    }
    // reúne archivos (sin enlaces ni rutas raras)
    let mut archivos: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    let mut total = 0u64;
    let mut pila = vec![(origen.to_path_buf(), PathBuf::new(), 0usize)];
    while let Some((d, rel, prof)) = pila.pop() {
        if prof > 4 {
            continue;
        }
        for e in std::fs::read_dir(&d).map_err(|e| e.to_string())?.flatten() {
            let ft = e.file_type().map_err(|e| e.to_string())?;
            let r = rel.join(e.file_name());
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                pila.push((e.path(), r, prof + 1));
            } else if ft.is_file() {
                let b = std::fs::read(e.path()).map_err(|e| e.to_string())?;
                total += b.len() as u64;
                if total > MAX_TOTAL || archivos.len() >= MAX_ARCHIVOS {
                    return Err("el plugin es demasiado grande".into());
                }
                archivos.push((r, b));
            }
        }
    }
    let id = slug(&origen.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_else(|| man.nombre.clone()));
    escribir_plugin(&id, &man, archivos, dir_plugins)
}

fn escribir_plugin(id: &str, man: &Manifiesto, archivos: Vec<(PathBuf, Vec<u8>)>, dir_plugins: &Path) -> Result<Instalado, String> {
    if !archivos.iter().any(|(r, _)| r == &PathBuf::from(&man.script)) {
        return Err(format!("falta el script {}", man.script));
    }
    // se escribe en una carpeta temporal, se valida (compila y carga en la sandbox) y luego se mueve
    std::fs::create_dir_all(dir_plugins).map_err(|e| e.to_string())?;
    let tmp = dir_plugins.join(format!(".instalando-{id}"));
    let _ = std::fs::remove_dir_all(&tmp);
    for (r, b) in &archivos {
        let destino = tmp.join(r);
        if !destino.starts_with(&tmp) {
            return Err("ruta no válida en el plugin".into());
        }
        if let Some(p) = destino.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        std::fs::write(&destino, b).map_err(|e| e.to_string())?;
    }
    if let Err(e) = Plugin::cargar(&tmp) {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(format!("el plugin no se pudo cargar: {e}"));
    }
    let final_ = dir_plugins.join(id);
    let _ = std::fs::remove_dir_all(&final_);
    std::fs::rename(&tmp, &final_).map_err(|e| e.to_string())?;
    Ok(Instalado::Plugin { id: id.to_string(), nombre: man.nombre.clone(), carpeta: final_ })
}

fn instalar_zip(origen: &Path, dir_temas: &Path, dir_plugins: &Path) -> Result<Vec<Instalado>, String> {
    let f = std::fs::File::open(origen).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| format!("zip no válido: {e}"))?;
    if z.len() > MAX_ARCHIVOS {
        return Err("el zip tiene demasiados archivos".into());
    }
    // lee y valida todas las entradas primero
    let mut entradas: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    let mut total = 0u64;
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        let nombre = e.name().to_string();
        if e.is_dir() {
            if ruta_segura(&nombre).is_none() && nombre != "/" {
                return Err(format!("ruta peligrosa en el zip: {nombre}"));
            }
            continue;
        }
        let rel = ruta_segura(&nombre).ok_or_else(|| format!("ruta peligrosa en el zip: {nombre}"))?;
        if e.is_symlink() {
            return Err(format!("el zip contiene un enlace simbólico: {nombre}"));
        }
        total += e.size();
        if total > MAX_TOTAL {
            return Err("el zip es demasiado grande (más de 20 MB descomprimido)".into());
        }
        let mut b = Vec::new();
        (&mut e).take(MAX_TOTAL + 1).read_to_end(&mut b).map_err(|e| e.to_string())?;
        if b.len() as u64 > MAX_TOTAL {
            return Err("el zip es demasiado grande".into());
        }
        entradas.push((rel, b));
    }
    let mut res = Vec::new();
    // plugins: cada plugin.json marca una carpeta raíz
    let raices: Vec<PathBuf> = entradas.iter().filter(|(r, _)| r.file_name().is_some_and(|f| f == "plugin.json")).map(|(r, _)| r.parent().map(|p| p.to_path_buf()).unwrap_or_default()).collect();
    for raiz in &raices {
        let man_b = &entradas.iter().find(|(r, _)| r == &raiz.join("plugin.json")).unwrap().1;
        let man: Manifiesto = serde_json::from_slice(man_b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(man_b)).map_err(|e| format!("plugin.json no válido: {e}"))?;
        if ruta_segura(&man.script).is_none() {
            return Err("el script del plugin debe estar dentro de su carpeta".into());
        }
        let archivos: Vec<(PathBuf, Vec<u8>)> = entradas.iter().filter_map(|(r, b)| r.strip_prefix(raiz).ok().map(|x| (x.to_path_buf(), b.clone()))).collect();
        let base = raiz.file_name().map(|f| f.to_string_lossy().to_string()).or_else(|| origen.file_stem().map(|s| s.to_string_lossy().to_string())).unwrap_or_else(|| man.nombre.clone());
        res.push(escribir_plugin(&slug(&base), &man, archivos, dir_plugins)?);
    }
    // temas: .json que no pertenecen a un plugin
    for (r, b) in &entradas {
        if raices.iter().any(|raiz| r.starts_with(raiz) && !raiz.as_os_str().is_empty()) || (raices.iter().any(|x| x.as_os_str().is_empty())) {
            continue;
        }
        if r.extension().is_some_and(|e| e == "json") {
            if let Some(t) = leer_tema(b) {
                res.push(guardar_tema(&t, dir_temas)?);
            }
        }
    }
    if res.is_empty() {
        return Err("el zip no contiene ningún plugin (plugin.json) ni tema (.json)".into());
    }
    Ok(res)
}

/// Elimina un plugin instalado (solo dentro de la carpeta de plugins).
pub fn eliminar_plugin(dir_plugins: &Path, id: &str) -> Result<(), String> {
    let rel = ruta_segura(id).ok_or("nombre no válido")?;
    if rel.components().count() != 1 {
        return Err("nombre no válido".into());
    }
    let d = dir_plugins.join(rel);
    if !d.join("plugin.json").exists() {
        return Err("no existe ese plugin".into());
    }
    std::fs::remove_dir_all(&d).map_err(|e| e.to_string())
}

/// Elimina el archivo de un tema del usuario (los temas integrados no se pueden borrar).
pub fn eliminar_tema(dir_temas: &Path, nombre: &str) -> Result<PathBuf, String> {
    let rd = std::fs::read_dir(dir_temas).map_err(|e| e.to_string())?;
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "json") {
            if let Some(t) = std::fs::read(&p).ok().and_then(|b| leer_tema(&b)) {
                if t.nombre == nombre {
                    std::fs::remove_file(&p).map_err(|e| e.to_string())?;
                    return Ok(p);
                }
            }
        }
    }
    Err("ese tema no está en la carpeta de temas (los integrados no se pueden borrar)".into())
}

/// Temas del usuario en la carpeta: (nombre, archivo).
pub fn temas_usuario(dir_temas: &Path) -> Vec<(String, PathBuf)> {
    let mut v = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir_temas) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "json") {
                if let Some(t) = std::fs::read(&p).ok().and_then(|b| leer_tema(&b)) {
                    v.push((t.nombre, p));
                }
            }
        }
    }
    v.sort();
    v
}

/// Plugins instalados (activos o no): (id, manifiesto o error).
pub fn plugins_instalados(dir_plugins: &Path) -> Vec<(String, Result<Manifiesto, String>)> {
    let mut v = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir_plugins) {
        for e in rd.flatten() {
            let p = e.path();
            let id = e.file_name().to_string_lossy().to_string();
            if id.starts_with('.') || !p.join("plugin.json").exists() {
                continue;
            }
            let m = crate::config::leer_json::<Option<Manifiesto>>(&p.join("plugin.json")).and_then(|m| m.ok_or_else(|| "falta plugin.json".into()));
            v.push((id, m));
        }
    }
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

/// Activa o desactiva un elemento en una lista de desactivados; devuelve true si cambió.
pub fn alternar(lista: &mut Vec<String>, id: &str, activo: bool) -> bool {
    let esta = lista.iter().any(|x| x == id);
    if activo && esta {
        lista.retain(|x| x != id);
        true
    } else if !activo && !esta {
        lista.push(id.to_string());
        true
    } else {
        false
    }
}

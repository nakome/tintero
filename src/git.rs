//! Estado de git (rama y archivos cambiados) con `git status --porcelain`, en segundo plano.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstadoGit {
    /// modificado o sin seguimiento (punto rojo)
    Modificado,
    /// añadido, renombrado, borrado… (punto azul)
    Otro,
}

#[derive(Clone, Debug, Default)]
pub struct InfoGit {
    pub raiz: Option<PathBuf>,
    pub rama: Option<String>,
    pub archivos: HashMap<PathBuf, EstadoGit>,
}

impl InfoGit {
    /// Estado de un archivo o carpeta (las carpetas heredan el de su contenido).
    pub fn estado(&self, ruta: &Path) -> Option<EstadoGit> {
        if let Some(e) = self.archivos.get(ruta) {
            return Some(*e);
        }
        let mut res = None;
        for (p, e) in &self.archivos {
            if p.starts_with(ruta) {
                if *e == EstadoGit::Modificado {
                    return Some(EstadoGit::Modificado);
                }
                res = Some(*e);
            }
        }
        res
    }
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let mut c = Command::new("git");
    c.args(args).current_dir(dir);
    crate::util::sin_ventana(&mut c);
    let o = c.output().ok()?;
    if !o.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Interpreta la salida de `git status --porcelain=v1 -z`.
pub fn parse_porcelain(raiz: &Path, salida: &str) -> HashMap<PathBuf, EstadoGit> {
    let mut m = HashMap::new();
    let mut partes = salida.split('\0').filter(|s| !s.is_empty());
    while let Some(e) = partes.next() {
        if e.len() < 4 {
            continue;
        }
        let (xy, ruta) = e.split_at(3);
        let x = xy.as_bytes()[0];
        let y = xy.as_bytes()[1];
        if x == b'R' || x == b'C' {
            partes.next(); // ruta original
        }
        let est = if xy.starts_with("??") || x == b'M' || y == b'M' { EstadoGit::Modificado } else { EstadoGit::Otro };
        let p = raiz.join(ruta.trim_end_matches('/'));
        let p = PathBuf::from(p.to_string_lossy().replace('/', std::path::MAIN_SEPARATOR_STR));
        m.insert(p, est);
    }
    m
}

pub fn consultar(dir: &Path) -> InfoGit {
    let Some(raiz) = git(dir, &["rev-parse", "--show-toplevel"]) else { return InfoGit::default() };
    let raiz = PathBuf::from(raiz.trim().replace('/', std::path::MAIN_SEPARATOR_STR));
    let rama = git(dir, &["rev-parse", "--abbrev-ref", "HEAD"]).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let archivos = git(dir, &["status", "--porcelain=v1", "-z", "--untracked-files=all"]).map(|s| parse_porcelain(&raiz, &s)).unwrap_or_default();
    InfoGit { raiz: Some(raiz), rama, archivos }
}

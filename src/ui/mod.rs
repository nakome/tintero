//! Interfaz de Tintero (egui/eframe).
mod comandos;
mod dialogos;
mod editor;
pub mod estilo;
mod lateral;
mod paneles;
mod previa_ui;
#[cfg(test)]
mod prueba_editor;
#[cfg(test)]
mod prueba_plugins;
#[cfg(test)]
mod prueba_temas;
#[cfg(test)]
mod prueba_v11;
mod terminal_ui;

use crate::buffer::{Document, Sel, Selections};
use crate::config::{self, Ajustes, Datos, GrupoSesion, PestanaSesion, Sesion};
use crate::git::InfoGit;
use crate::plugins::Plugin;
use crate::snippets::{self, Snippet};
use crate::syntax::{CacheResaltado, Sintaxis};
use crate::theme::{self, Tema};
use eframe::egui;
use estilo::Paleta;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime};

pub type DocId = u64;
pub type ViewId = u64;

pub struct DocEntry {
    pub doc: Document,
    pub hl: CacheResaltado,
    pub disco_mtime: Option<SystemTime>,
    /// (revisión, columnas, tab) → inicios de fila (línea, carácter) con ajuste de línea.
    pub filas: Option<((u64, usize, usize), Vec<(u32, u32)>)>,
    pub stats: Option<(u64, usize)>,
    pub plegados: Vec<(usize, usize)>,
    /// caché de regiones plegables: (revisión, sintaxis)
    pub plegado_gen: Option<(u64, String, Vec<(usize, usize)>)>,
}

#[derive(Clone)]
pub struct SesionSnippet {
    pub grupos: Vec<Selections>,
    pub siguiente: usize,
    pub rev: u64,
}

pub struct View {
    pub doc: DocId,
    pub sels: Selections,
    pub rev_vista: u64,
    pub scroll_y: f32,
    pub scroll_x: f32,
    pub revelar: bool,
    pub snippet: Option<SesionSnippet>,
    /// Arrastre: (inicio de la selección en columna (fila, vcol) si es con Alt, selecciones previas para Ctrl).
    pub arrastre: Option<editor::Arrastre>,
    pub scroll_linea_inicial: Option<usize>,
    pub completar: Option<crate::completar::Estado>,
}

#[derive(Default, Clone)]
pub struct Grupo {
    pub vistas: Vec<ViewId>,
    pub activa: usize,
    pub desplaz_pestanas: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Disposicion {
    Unica,
    Columnas(usize),
    Filas(usize),
    Rejilla4,
}

impl Disposicion {
    pub fn grupos(&self) -> usize {
        match self {
            Disposicion::Unica => 1,
            Disposicion::Columnas(n) | Disposicion::Filas(n) => *n,
            Disposicion::Rejilla4 => 4,
        }
    }
    pub fn id(&self) -> String {
        match self {
            Disposicion::Unica => "single".into(),
            Disposicion::Columnas(n) => format!("cols{n}"),
            Disposicion::Filas(n) => format!("rows{n}"),
            Disposicion::Rejilla4 => "grid4".into(),
        }
    }
    pub fn desde(s: &str) -> Self {
        match s {
            "cols2" => Disposicion::Columnas(2),
            "cols3" => Disposicion::Columnas(3),
            "cols4" => Disposicion::Columnas(4),
            "rows2" => Disposicion::Filas(2),
            "rows3" => Disposicion::Filas(3),
            "grid4" => Disposicion::Rejilla4,
            _ => Disposicion::Unica,
        }
    }
    pub fn rects(&self, r: egui::Rect) -> Vec<egui::Rect> {
        match *self {
            Disposicion::Unica => vec![r],
            Disposicion::Columnas(n) => (0..n).map(|i| {
                let w = r.width() / n as f32;
                egui::Rect::from_min_size(egui::pos2(r.left() + w * i as f32, r.top()), egui::vec2(w, r.height()))
            }).collect(),
            Disposicion::Filas(n) => (0..n).map(|i| {
                let h = r.height() / n as f32;
                egui::Rect::from_min_size(egui::pos2(r.left(), r.top() + h * i as f32), egui::vec2(r.width(), h))
            }).collect(),
            Disposicion::Rejilla4 => {
                let w = r.width() / 2.0;
                let h = r.height() / 2.0;
                (0..4).map(|i| egui::Rect::from_min_size(egui::pos2(r.left() + w * (i % 2) as f32, r.top() + h * (i / 2) as f32), egui::vec2(w, h))).collect()
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PanelLateral {
    Carpetas,
    Abiertos,
}

#[derive(Clone, PartialEq)]
pub enum ModoPaleta {
    Comandos,
    Sintaxis,
    Temas,
    IrALinea,
    Archivos,
}

pub struct Paleta_ {
    pub modo: ModoPaleta,
    pub texto: String,
    pub sel: usize,
    pub enfocar: bool,
    pub tema_previo: Option<String>,
}

#[derive(Default)]
pub struct Busqueda {
    pub visible: bool,
    pub reemplazar: bool,
    pub texto: String,
    pub reemplazo: String,
    pub mayus: bool,
    pub regex: bool,
    pub palabra: bool,
    pub enfocar: bool,
    pub error: Option<String>,
    /// caché: (doc, revisión, clave) → coincidencias (inicio, fin) en caracteres
    pub cache: Option<(DocId, u64, String, Vec<(usize, usize)>)>,
}

pub enum Dialogo {
    CerrarSinGuardar { vista: ViewId, grupo: usize },
    Info { titulo: String, texto: String },
    Entrada { titulo: String, etiqueta: String, valor: String, accion: AccionEntrada, enfocar: bool },
    Acerca,
    Confirmar { titulo: String, texto: String, accion: String },
    ListaPlugin { titulo: String, opciones: Vec<String>, sel: usize },
}

#[derive(Clone)]
pub enum AccionEntrada {
    NuevoArchivo(PathBuf),
    NuevaCarpeta(PathBuf),
    Renombrar(PathBuf),
    NuevoTema,
    NuevoPlugin,
    PluginPregunta,
}

pub struct PeticionPlugin {
    pub plugin: usize,
    pub comando: Option<usize>,
    pub evento: Option<String>,
    pub respuestas: Vec<String>,
}

pub struct App {
    pub datos: Datos,
    pub ajustes: Ajustes,
    pub sx: Arc<Sintaxis>,
    pub temas: Vec<Tema>,
    pub tema: Tema,
    pub tema_st: syntect::highlighting::Theme,
    pub tema_gen: u64,
    pub pal: Paleta,
    pub tema_oscuro_sistema: Option<bool>,
    pub docs: HashMap<DocId, DocEntry>,
    pub vistas: HashMap<ViewId, View>,
    pub grupos: Vec<Grupo>,
    pub disposicion: Disposicion,
    pub grupo_activo: usize,
    pub siguiente_id: u64,
    pub barra_lateral: bool,
    pub panel_lateral: PanelLateral,
    pub ancho_lateral: f32,
    pub carpetas: Vec<PathBuf>,
    pub expandidas: HashSet<PathBuf>,
    pub cache_dirs: HashMap<PathBuf, (Instant, Vec<(PathBuf, bool)>)>,
    pub git: Arc<Mutex<InfoGit>>,
    pub git_consultando: Arc<Mutex<bool>>,
    pub git_ultima: Option<Instant>,
    pub terminal: Option<crate::terminal::Terminal>,
    pub terminal_visible: bool,
    pub alto_terminal: f32,
    pub terminal_error: Option<String>,
    pub enfocar_terminal: bool,
    pub paleta: Option<Paleta_>,
    pub busqueda: Busqueda,
    pub mensaje: Option<(String, Instant)>,
    pub dialogos: Vec<Dialogo>,
    pub acorde: Option<Instant>,
    pub plugins: Vec<Plugin>,
    pub errores_plugins: Vec<String>,
    pub registro_plugins: Vec<String>,
    pub snippets: Vec<Snippet>,
    pub enfocar_editor: bool,
    pub cerrados: Vec<PathBuf>,
    pub recientes: Vec<String>,
    pub vigilancia: Instant,
    pub mtimes_config: HashMap<PathBuf, SystemTime>,
    pub char_w: f32,
    pub line_h: f32,
    pub ventana_inicial: Option<[f32; 4]>,
    pub titulo: String,
    pub pantalla_completa: bool,
    pub salir: bool,
    pub archivos_proyecto: Option<(Instant, Vec<PathBuf>)>,
    pub error_datos: Option<String>,
    pub gestor_abierto: bool,
    pub sesion_ultima: (Instant, String),
    /// Tema que se está previsualizando en el selector (no se guarda; Esc lo quita).
    pub tema_preview: Option<String>,
    pub vista_previa: bool,
    pub ancho_previa: f32,
    pub servidor_previa: Option<crate::previa::ServidorPrevia>,
    /// (grupo, índice de pestaña) la última vez que se avisó al cambiar de pestaña.
    pub pestana_hook: Option<(usize, usize, u64)>,
    pub lenguaje_hook: Option<(u64, String)>,
    pub avisos_atajos: Vec<String>,
    pub peticion_plugin: Option<PeticionPlugin>,
    pub pedir_completar: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, archivos: Vec<PathBuf>) -> Self {
        Self::crear(&cc.egui_ctx, config::carpeta_datos(), archivos)
    }

    /// Crea la aplicación sobre un contexto de egui y una carpeta de datos (también sin ventana, para pruebas).
    pub fn crear(egui_ctx: &egui::Context, carpeta_datos: PathBuf, archivos: Vec<PathBuf>) -> Self {
        let datos = Datos::new(carpeta_datos);
        let error_datos = datos.preparar().err();
        let (ajustes, err_aj) = match config::leer_json::<Ajustes>(&datos.ajustes()) {
            Ok(a) => (a, None),
            Err(e) => (Ajustes::default(), Some(e)),
        };
        let sesion: Sesion = config::leer_json(&datos.sesion()).unwrap_or_default();
        estilo::fuentes(egui_ctx, &ajustes.fuente);
        let sx = Arc::new(Sintaxis::new());
        let tema = theme::adaptativo();
        let mut app = App {
            tema_st: crate::syntax::tema_syntect(&tema),
            pal: Paleta::de(&tema),
            tema,
            tema_gen: 0,
            temas: vec![],
            tema_oscuro_sistema: None,
            datos,
            ajustes,
            sx,
            docs: HashMap::new(),
            vistas: HashMap::new(),
            grupos: vec![],
            disposicion: Disposicion::desde(&sesion.disposicion),
            grupo_activo: 0,
            siguiente_id: 1,
            barra_lateral: sesion.barra_lateral,
            panel_lateral: if sesion.panel_lateral == "abiertos" { PanelLateral::Abiertos } else { PanelLateral::Carpetas },
            ancho_lateral: sesion.ancho_barra_lateral.clamp(140.0, 600.0),
            carpetas: sesion.carpetas.iter().map(PathBuf::from).filter(|p| p.is_dir()).collect(),
            expandidas: HashSet::new(),
            cache_dirs: HashMap::new(),
            git: Arc::new(Mutex::new(InfoGit::default())),
            git_consultando: Arc::new(Mutex::new(false)),
            git_ultima: None,
            terminal: None,
            terminal_visible: false,
            alto_terminal: sesion.alto_terminal.clamp(80.0, 900.0),
            terminal_error: None,
            enfocar_terminal: false,
            paleta: None,
            busqueda: Busqueda::default(),
            mensaje: None,
            dialogos: vec![],
            acorde: None,
            plugins: vec![],
            errores_plugins: vec![],
            registro_plugins: vec![],
            snippets: vec![],
            enfocar_editor: true,
            cerrados: vec![],
            recientes: sesion.recientes.clone(),
            vigilancia: Instant::now(),
            mtimes_config: HashMap::new(),
            char_w: 8.0,
            line_h: 18.0,
            ventana_inicial: sesion.ventana,
            titulo: String::new(),
            pantalla_completa: false,
            salir: false,
            archivos_proyecto: None,
            error_datos,
            gestor_abierto: false,
            sesion_ultima: (Instant::now(), String::new()),
            tema_preview: None,
            vista_previa: sesion.vista_previa,
            ancho_previa: if sesion.ancho_vista_previa > 80.0 { sesion.ancho_vista_previa } else { 380.0 },
            servidor_previa: None,
            pestana_hook: None,
            lenguaje_hook: None,
            avisos_atajos: vec![],
            peticion_plugin: None,
            pedir_completar: false,
        };
        for c in app.carpetas.clone() {
            app.expandidas.insert(c);
        }
        app.cargar_temas();
        app.cargar_snippets();
        app.cargar_plugins();
        app.restaurar_sesion(&sesion);
        for a in archivos {
            app.abrir_archivo(&a);
        }
        if let Some(e) = err_aj {
            app.dialogos.push(Dialogo::Info { titulo: "ajustes.json no válido".into(), texto: format!("Se usan los ajustes por defecto hasta que lo corrijas.\n\n{e}") });
        }
        if let Some(e) = app.error_datos.clone() {
            app.dialogos.push(Dialogo::Info { titulo: "Carpeta de datos".into(), texto: format!("No se pudieron preparar los datos junto al programa. Los cambios no se guardarán.\n\n{e}") });
        }
        if egui_ctx.system_theme().is_some() {
            app.tema_oscuro_sistema = egui_ctx.system_theme().map(|t| t == egui::Theme::Dark);
        }
        app.aplicar_tema(egui_ctx);
        app.marcar_mtimes_config();
        if sesion.terminal {
            app.terminal_visible = true;
        }
        app
    }

    pub fn id(&mut self) -> u64 {
        self.siguiente_id += 1;
        self.siguiente_id
    }

    pub fn mensaje(&mut self, m: impl Into<String>) {
        self.mensaje = Some((m.into(), Instant::now()));
    }

    // ---------------- temas, snippets, plugins ----------------

    pub fn cargar_temas(&mut self) {
        let mut v = theme::integrados();
        if let Ok(rd) = std::fs::read_dir(self.datos.temas()) {
            let mut archivos: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
            archivos.sort();
            for p in archivos {
                match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|s| Tema::desde_json(&s)) {
                    Ok(t) => {
                        if let Some(i) = v.iter().position(|x| x.nombre == t.nombre) {
                            v[i] = t;
                        } else {
                            v.push(t);
                        }
                    }
                    Err(e) => self.mensaje(format!("Tema {} no válido: {e}", p.display())),
                }
            }
        }
        self.temas = v;
    }

    pub fn nombre_tema_efectivo(&self) -> String {
        let elegido = self.tema_preview.as_ref().unwrap_or(&self.ajustes.tema);
        if elegido == "Auto" {
            if self.tema_oscuro_sistema == Some(false) { "Claro".into() } else { "Adaptativo".into() }
        } else {
            elegido.clone()
        }
    }

    pub fn aplicar_tema(&mut self, ctx: &egui::Context) {
        let nombre = self.nombre_tema_efectivo();
        let t = self.temas.iter().find(|t| t.nombre == nombre).cloned().unwrap_or_else(theme::adaptativo);
        self.tema_st = crate::syntax::tema_syntect(&t);
        self.pal = Paleta::de(&t);
        self.tema = t;
        self.tema_gen += 1;
        estilo::aplicar_visuals(ctx, &self.pal);
    }

    pub fn cargar_snippets(&mut self) {
        match config::leer_json::<snippets::ArchivoSnippets>(&self.datos.snippets()) {
            Ok(a) => self.snippets = snippets::combinar(&a.snippets),
            Err(e) => {
                self.snippets = snippets::combinar(&[]);
                self.mensaje(format!("snippets.json no válido: {e}"));
            }
        }
    }

    pub fn cargar_plugins(&mut self) {
        let (p, e) = crate::plugins::cargar_todos(&self.datos.plugins(), &self.ajustes.plugins_desactivados);
        self.plugins = p;
        self.errores_plugins = e.clone();
        self.refrescar_avisos_atajos();
        for a in &self.avisos_atajos {
            self.registro_plugins.push(format!("[atajo] {a}"));
        }
        for x in e {
            self.registro_plugins.push(format!("[error] {x}"));
        }
    }

    pub fn marcar_mtimes_config(&mut self) {
        self.mtimes_config = self.mtimes_actuales();
    }

    fn mtimes_actuales(&self) -> HashMap<PathBuf, SystemTime> {
        let mut m = HashMap::new();
        let mut add = |p: PathBuf| {
            if let Ok(t) = std::fs::metadata(&p).and_then(|m| m.modified()) {
                m.insert(p, t);
            }
        };
        add(self.datos.ajustes());
        add(self.datos.snippets());
        if let Ok(rd) = std::fs::read_dir(self.datos.temas()) {
            for e in rd.flatten() {
                add(e.path());
            }
        }
        // plugins: plugin.json y scripts de cada carpeta (se recargan al guardarlos)
        if let Ok(rd) = std::fs::read_dir(self.datos.plugins()) {
            for e in rd.flatten() {
                let d = e.path();
                add(d.clone());
                if let Ok(rd2) = std::fs::read_dir(&d) {
                    for f in rd2.flatten() {
                        let p = f.path();
                        if p.extension().is_some_and(|x| x == "json" || x == "rhai") {
                            add(p);
                        }
                    }
                }
            }
        }
        m
    }

    /// Recarga ajustes/snippets/temas si cambiaron en disco, y archivos abiertos modificados por fuera.
    pub fn vigilar(&mut self, ctx: &egui::Context) {
        if self.vigilancia.elapsed().as_millis() < 1000 {
            return;
        }
        self.vigilancia = Instant::now();
        let nuevos = self.mtimes_actuales();
        if nuevos != self.mtimes_config {
            let cambio_ajustes = nuevos.get(&self.datos.ajustes()) != self.mtimes_config.get(&self.datos.ajustes());
            let cambio_snip = nuevos.get(&self.datos.snippets()) != self.mtimes_config.get(&self.datos.snippets());
            let previos = std::mem::replace(&mut self.mtimes_config, nuevos);
            if cambio_ajustes {
                match config::leer_json::<Ajustes>(&self.datos.ajustes()) {
                    Ok(a) => {
                        let fuente = a.fuente != self.ajustes.fuente;
                        self.ajustes = a;
                        if fuente {
                            estilo::fuentes(ctx, &self.ajustes.fuente);
                        }
                        self.mensaje("Ajustes recargados");
                    }
                    Err(e) => self.mensaje(format!("ajustes.json no válido: {e}")),
                }
            }
            if cambio_snip {
                self.cargar_snippets();
            }
            let pd = self.datos.plugins();
            let cambio_plugins = nuevos_keys_cambiados(&self.mtimes_config, &previos, &pd);
            if cambio_plugins {
                self.cargar_plugins();
                if self.errores_plugins.is_empty() {
                    self.mensaje("Plugins recargados");
                } else {
                    self.mensaje(format!("Plugins recargados con errores: {}", self.errores_plugins.join(" · ")));
                }
            }
            self.cargar_temas();
            self.aplicar_tema(ctx);
        }
        // archivos cambiados por otro programa: se recargan si no tienen cambios sin guardar
        let ids: Vec<DocId> = self.docs.keys().copied().collect();
        for id in ids {
            let de = self.docs.get_mut(&id).unwrap();
            let Some(p) = de.doc.path.clone() else { continue };
            let Ok(mt) = std::fs::metadata(&p).and_then(|m| m.modified()) else { continue };
            if de.disco_mtime.is_some_and(|t| t != mt) && !de.doc.is_dirty() {
                if let Ok(b) = std::fs::read(&p) {
                    let nuevo = Document::from_bytes(&b);
                    let texto = nuevo.text();
                    if texto != de.doc.text() {
                        let mut s = Selections::default();
                        de.doc.set_text(&texto, &mut s);
                        de.doc.mark_saved();
                        let n = p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                        self.mensaje(format!("{n} cambió en disco y se ha recargado"));
                    }
                }
                if let Some(de) = self.docs.get_mut(&id) {
                    de.disco_mtime = Some(mt);
                }
            }
        }
    }

    // ---------------- documentos y vistas ----------------

    pub fn nuevo_doc(&mut self, doc: Document) -> DocId {
        let id = self.id();
        let mut hl = CacheResaltado::new();
        hl.sintaxis = doc.syntax.clone();
        self.docs.insert(id, DocEntry { doc, hl, disco_mtime: None, filas: None, stats: None, plegados: vec![], plegado_gen: None });
        id
    }

    pub fn nueva_vista(&mut self, doc: DocId, grupo: usize) -> ViewId {
        let id = self.id();
        let rev = self.docs.get(&doc).map(|d| d.doc.revision).unwrap_or(0);
        self.vistas.insert(id, View { doc, sels: Selections::default(), rev_vista: rev, scroll_y: 0.0, scroll_x: 0.0, revelar: false, snippet: None, arrastre: None, scroll_linea_inicial: None, completar: None });
        let g = grupo.min(self.grupos.len() - 1);
        let gr = &mut self.grupos[g];
        let pos = if gr.vistas.is_empty() { 0 } else { (gr.activa + 1).min(gr.vistas.len()) };
        gr.vistas.insert(pos, id);
        gr.activa = pos;
        id
    }

    pub fn vista_activa_id(&self) -> Option<ViewId> {
        let g = self.grupos.get(self.grupo_activo)?;
        g.vistas.get(g.activa).copied()
    }

    /// (vista, documento) activos.
    pub fn activa(&mut self) -> Option<(&mut View, &mut DocEntry)> {
        let vid = self.vista_activa_id()?;
        let v = self.vistas.get_mut(&vid)?;
        let d = self.docs.get_mut(&v.doc)?;
        d.doc.transform(&mut v.sels, v.rev_vista);
        v.rev_vista = d.doc.revision;
        Some((v, d))
    }

    pub fn nuevo_archivo(&mut self) {
        let mut d = Document::new("");
        d.tab_size = self.ajustes.ancho_tab;
        d.use_spaces = self.ajustes.usar_espacios;
        let n = self.docs.values().filter(|d| d.doc.path.is_none()).count();
        d.untitled_name = if n == 0 { "sin título".into() } else { format!("sin título {}", n + 1) };
        let id = self.nuevo_doc(d);
        self.nueva_vista(id, self.grupo_activo);
        self.enfocar_editor = true;
    }

    pub fn configurar_doc(&self, d: &mut Document, nombre: Option<&str>) {
        let primera = d.line_string(0);
        d.syntax = self.sx.detectar(nombre, &primera, &self.ajustes.asociaciones);
        d.tab_size = self.ajustes.ancho_tab;
        d.use_spaces = self.ajustes.usar_espacios;
        if self.ajustes.detectar_indentacion {
            if let Some((esp, w)) = crate::indent::detect(&d.text()) {
                d.use_spaces = esp;
                if w > 0 {
                    d.tab_size = w;
                }
            }
        }
    }

    pub fn abrir_archivo(&mut self, p: &Path) -> bool {
        let p = std::fs::canonicalize(p).map(limpiar_ruta).unwrap_or_else(|_| p.to_path_buf());
        if p.is_dir() {
            self.anadir_carpeta(p);
            return true;
        }
        // ya abierto: activar
        if let Some((&did, _)) = self.docs.iter().find(|(_, d)| d.doc.path.as_deref() == Some(p.as_path())) {
            let g = self.grupo_activo;
            if let Some(i) = self.grupos[g].vistas.iter().position(|v| self.vistas.get(v).is_some_and(|v| v.doc == did)) {
                self.grupos[g].activa = i;
            } else if let Some((gi, i)) = self.grupos.iter().enumerate().find_map(|(gi, gr)| gr.vistas.iter().position(|v| self.vistas.get(v).is_some_and(|v| v.doc == did)).map(|i| (gi, i))) {
                self.grupo_activo = gi;
                self.grupos[gi].activa = i;
            }
            self.enfocar_editor = true;
            return true;
        }
        match std::fs::read(&p) {
            Ok(b) => {
                if b.len() > 64 * 1024 * 1024 {
                    self.dialogos.push(Dialogo::Info { titulo: "Archivo demasiado grande".into(), texto: format!("{} ocupa más de 64 MB.", p.display()) });
                    return false;
                }
                if b.iter().take(8000).filter(|&&c| c == 0).count() > 0 {
                    self.mensaje(format!("{} parece binario; se abre como texto", p.display()));
                }
                let mut d = Document::from_bytes(&b);
                d.path = Some(p.clone());
                let nombre = p.to_string_lossy().to_string();
                self.configurar_doc(&mut d, Some(&nombre));
                // si la pestaña activa es un «sin título» vacío, se reutiliza
                let reutilizar = self.vista_activa_id().and_then(|v| self.vistas.get(&v)).and_then(|v| self.docs.get(&v.doc).map(|d| (v.doc, d))).filter(|(_, d)| d.doc.path.is_none() && d.doc.is_empty() && !d.doc.is_dirty()).map(|(id, _)| id);
                let id = self.nuevo_doc(d);
                self.docs.get_mut(&id).unwrap().disco_mtime = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
                if let (Some(old), Some(vid)) = (reutilizar, self.vista_activa_id()) {
                    if self.vistas.values().filter(|v| v.doc == old).count() == 1 {
                        self.vistas.get_mut(&vid).unwrap().doc = id;
                        self.vistas.get_mut(&vid).unwrap().sels = Selections::default();
                        self.vistas.get_mut(&vid).unwrap().rev_vista = 0;
                        self.docs.remove(&old);
                    } else {
                        self.nueva_vista(id, self.grupo_activo);
                    }
                } else {
                    self.nueva_vista(id, self.grupo_activo);
                }
                let s = p.to_string_lossy().to_string();
                self.recientes.retain(|r| r != &s);
                self.recientes.insert(0, s);
                self.recientes.truncate(15);
                self.enfocar_editor = true;
                self.disparar_evento("al_abrir");
                true
            }
            Err(e) => {
                self.dialogos.push(Dialogo::Info { titulo: "No se pudo abrir".into(), texto: format!("{}\n\n{e}", p.display()) });
                false
            }
        }
    }

    pub fn anadir_carpeta(&mut self, p: PathBuf) {
        if !self.carpetas.contains(&p) {
            self.carpetas.push(p.clone());
        }
        self.expandidas.insert(p);
        self.barra_lateral = true;
        self.panel_lateral = PanelLateral::Carpetas;
        self.git_ultima = None;
        self.archivos_proyecto = None;
    }

    pub fn guardar_vista(&mut self, vid: ViewId, como: bool) -> bool {
        let Some(did) = self.vistas.get(&vid).map(|v| v.doc) else { return false };
        let ruta = {
            let de = &self.docs[&did];
            if como || de.doc.path.is_none() {
                let mut dlg = rfd::FileDialog::new().set_title("Guardar como");
                if let Some(p) = &de.doc.path {
                    if let Some(d) = p.parent() {
                        dlg = dlg.set_directory(d);
                    }
                    if let Some(n) = p.file_name() {
                        dlg = dlg.set_file_name(n.to_string_lossy());
                    }
                } else {
                    if let Some(c) = self.carpetas.first() {
                        dlg = dlg.set_directory(c);
                    }
                    let ext = self.sx.extension(&de.doc.syntax).unwrap_or_else(|| "txt".into());
                    dlg = dlg.set_file_name(format!("{}.{}", de.doc.title().chars().filter(|c| c.is_alphanumeric() || " _-".contains(*c)).take(30).collect::<String>().trim(), ext));
                }
                match dlg.save_file() {
                    Some(p) => p,
                    None => return false,
                }
            } else {
                de.doc.path.clone().unwrap()
            }
        };
        self.guardar_doc_en(did, &ruta)
    }

    pub fn guardar_doc_en(&mut self, did: DocId, ruta: &Path) -> bool {
        // preparación opcional al guardar
        if self.ajustes.formatear_al_guardar {
            self.formatear_doc(did, true);
        }
        let recortar = self.ajustes.recortar_espacios_al_guardar;
        let salto = self.ajustes.salto_final_al_guardar;
        let nombre_ruta = ruta.to_string_lossy().to_string();
        let asociaciones = self.ajustes.asociaciones.clone();
        let sx = self.sx.clone();
        {
            let de = self.docs.get_mut(&did).unwrap();
            if recortar || salto {
                let t = de.doc.text();
                let mut n: String = if recortar { t.split('\n').map(|l| l.trim_end_matches([' ', '\t'])).collect::<Vec<_>>().join("\n") } else { t.clone() };
                if salto && !n.ends_with('\n') && !n.is_empty() {
                    n.push('\n');
                }
                if n != t {
                    let len = de.doc.len();
                    let mut s = Selections::default();
                    de.doc.apply(&mut s, vec![crate::buffer::Edit::replace(0, len, n)], crate::buffer::EditKind::Other);
                }
            }
        }
        if !self.disparar_evento("antes_de_guardar") {
            return false;
        }
        let de = self.docs.get_mut(&did).unwrap();
        let bytes = de.doc.to_bytes();
        drop(de);
        match std::fs::write(ruta, bytes) {
            Ok(()) => {
                let n = ruta.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                {
                    let de = self.docs.get_mut(&did).unwrap();
                    let era_nuevo = de.doc.path.as_deref() != Some(ruta);
                    de.doc.path = Some(ruta.to_path_buf());
                    de.doc.mark_saved();
                    de.disco_mtime = std::fs::metadata(ruta).and_then(|m| m.modified()).ok();
                    if era_nuevo {
                        let primera = de.doc.line_string(0);
                        de.doc.syntax = sx.detectar(Some(&nombre_ruta), &primera, &asociaciones);
                    }
                }
                self.mensaje(format!("Guardado {n}"));
                self.disparar_evento("al_guardar");
                self.git_ultima = None;
                self.cache_dirs.clear();
                // si es un archivo de configuración, se recarga ya
                self.vigilancia = Instant::now() - std::time::Duration::from_secs(5);
                if ruta.starts_with(self.datos.plugins()) {
                    self.cargar_plugins();
                    self.mensaje(format!("Guardado {n}; plugins recargados"));
                }
                true
            }
            Err(e) => {
                self.dialogos.push(Dialogo::Info { titulo: "No se pudo guardar".into(), texto: format!("{}\n\n{e}", ruta.display()) });
                false
            }
        }
    }

    pub fn cerrar_vista(&mut self, g: usize, vid: ViewId, forzar: bool) {
        let Some(v) = self.vistas.get(&vid) else { return };
        let did = v.doc;
        let otras = self.vistas.values().filter(|x| x.doc == did).count();
        if !forzar && otras == 1 && self.docs.get(&did).is_some_and(|d| d.doc.is_dirty()) {
            self.dialogos.push(Dialogo::CerrarSinGuardar { vista: vid, grupo: g });
            return;
        }
        if let Some(gr) = self.grupos.get_mut(g) {
            if let Some(i) = gr.vistas.iter().position(|x| *x == vid) {
                gr.vistas.remove(i);
                if gr.activa >= i && gr.activa > 0 {
                    gr.activa -= 1;
                }
            }
        }
        self.vistas.remove(&vid);
        if otras == 1 {
            if let Some(de) = self.docs.remove(&did) {
                if let Some(p) = de.doc.path {
                    self.cerrados.push(p);
                }
            }
        }
        self.enfocar_editor = true;
    }

    pub fn cambiar_disposicion(&mut self, d: Disposicion) {
        let n = d.grupos();
        while self.grupos.len() < n {
            self.grupos.push(Grupo::default());
        }
        if self.grupos.len() > n {
            let sobrantes: Vec<Grupo> = self.grupos.drain(n..).collect();
            for g in sobrantes {
                self.grupos[n - 1].vistas.extend(g.vistas);
            }
        }
        self.disposicion = d;
        self.grupo_activo = self.grupo_activo.min(n - 1);
    }

    /// Mueve la vista activa a otro grupo (o la duplica si `clonar`).
    pub fn mover_a_grupo(&mut self, destino: usize, clonar: bool) {
        if destino >= self.grupos.len() {
            return;
        }
        let Some(vid) = self.vista_activa_id() else { return };
        let g = self.grupo_activo;
        if clonar {
            let (did, sels) = {
                let v = &self.vistas[&vid];
                (v.doc, v.sels.clone())
            };
            let nv = self.nueva_vista(did, destino);
            self.vistas.get_mut(&nv).unwrap().sels = sels;
        } else {
            if g == destino {
                return;
            }
            let gr = &mut self.grupos[g];
            gr.vistas.retain(|x| *x != vid);
            gr.activa = gr.activa.min(gr.vistas.len().saturating_sub(1));
            let dg = &mut self.grupos[destino];
            dg.vistas.push(vid);
            dg.activa = dg.vistas.len() - 1;
        }
        self.grupo_activo = destino;
        self.enfocar_editor = true;
    }

    // ---------------- sesión ----------------

    pub fn restaurar_sesion(&mut self, s: &Sesion) {
        self.cambiar_disposicion(self.disposicion);
        for (gi, gs) in s.grupos.iter().enumerate().take(self.grupos.len()) {
            for p in &gs.pestanas {
                let mut d = match (&p.ruta, &p.contenido) {
                    (_, Some(c)) => {
                        // se parte del archivo en disco (codificación, saltos de línea) si existe
                        let disco = p.ruta.as_ref().and_then(|r| std::fs::read(r).ok()).map(|b| Document::from_bytes(&b));
                        let mut d = match disco {
                            Some(mut d) => {
                                if d.text() != *c {
                                    d.rope = ropey::Rope::from_str(c);
                                    d.marcar_modificado();
                                }
                                d
                            }
                            None => {
                                let mut d = Document::new(c);
                                d.marcar_modificado();
                                d
                            }
                        };
                        if let Some(r) = &p.ruta {
                            d.path = Some(PathBuf::from(r));
                        }
                        d
                    }
                    (Some(r), None) => match std::fs::read(r) {
                        Ok(b) => {
                            let mut d = Document::from_bytes(&b);
                            d.path = Some(PathBuf::from(r));
                            d
                        }
                        Err(_) => continue,
                    },
                    (None, None) => Document::new(""),
                };
                let nombre = p.ruta.clone();
                self.configurar_doc(&mut d, nombre.as_deref());
                if let Some(sy) = &p.sintaxis {
                    if self.sx.ss.find_syntax_by_name(sy).is_some() {
                        d.syntax = sy.clone();
                    }
                }
                let mtime = d.path.as_ref().and_then(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
                let len = d.len();
                // documento ya abierto en otro grupo: compartirlo
                let existente = d.path.as_ref().and_then(|pp| self.docs.iter().find(|(_, x)| x.doc.path.as_ref() == Some(pp)).map(|(k, _)| *k));
                let did = match existente {
                    Some(k) => k,
                    None => {
                        let k = self.nuevo_doc(d);
                        self.docs.get_mut(&k).unwrap().disco_mtime = mtime;
                        k
                    }
                };
                let vid = self.nueva_vista(did, gi);
                let v = self.vistas.get_mut(&vid).unwrap();
                v.sels = Selections::single(Sel::cursor(p.cursor.min(len)));
                v.scroll_linea_inicial = Some(p.scroll_linea);
            }
            self.grupos[gi].activa = gs.activa.min(self.grupos[gi].vistas.len().saturating_sub(1));
        }
        self.grupo_activo = s.grupo_activo.min(self.grupos.len() - 1);
        if self.grupos.iter().all(|g| g.vistas.is_empty()) {
            self.nuevo_archivo();
        }
    }

    pub fn sesion_actual(&self, ctx: &egui::Context) -> Sesion {
        let grupos = self.grupos.iter().map(|g| GrupoSesion {
            activa: g.activa,
            pestanas: g.vistas.iter().filter_map(|vid| {
                let v = self.vistas.get(vid)?;
                let de = self.docs.get(&v.doc)?;
                let contenido = if de.doc.is_dirty() || (de.doc.path.is_none() && !de.doc.is_empty()) { Some(de.doc.text()) } else { None };
                if de.doc.path.is_none() && contenido.is_none() {
                    return None;
                }
                Some(PestanaSesion {
                    ruta: de.doc.path.as_ref().map(|p| p.to_string_lossy().to_string()),
                    contenido,
                    sintaxis: Some(de.doc.syntax.clone()),
                    cursor: v.sels.primary().head,
                    scroll_linea: (v.scroll_y / self.line_h.max(1.0)) as usize,
                })
            }).collect(),
        }).collect();
        let ventana = ctx.input(|i| i.viewport().outer_rect).map(|r| [r.left(), r.top(), r.width(), r.height()]);
        Sesion {
            disposicion: self.disposicion.id(),
            grupos,
            grupo_activo: self.grupo_activo,
            carpetas: self.carpetas.iter().map(|p| p.to_string_lossy().to_string()).collect(),
            barra_lateral: self.barra_lateral,
            panel_lateral: if self.panel_lateral == PanelLateral::Abiertos { "abiertos".into() } else { "carpetas".into() },
            ancho_barra_lateral: self.ancho_lateral,
            terminal: self.terminal_visible,
            alto_terminal: self.alto_terminal,
            ventana: ventana.or(self.ventana_inicial),
            recientes: self.recientes.clone(),
            vista_previa: self.vista_previa,
            ancho_vista_previa: self.ancho_previa,
        }
    }

    pub fn guardar_sesion(&self, ctx: &egui::Context) {
        if self.error_datos.is_some() {
            return;
        }
        let _ = config::escribir_json(&self.datos.sesion(), &self.sesion_actual(ctx));
    }

    pub fn guardar_ajustes(&mut self) {
        if let Err(e) = config::escribir_json(&self.datos.ajustes(), &self.ajustes) {
            self.mensaje(format!("No se pudieron guardar los ajustes: {e}"));
        }
        self.marcar_mtimes_config();
    }

    // ---------------- git ----------------

    pub fn refrescar_git(&mut self) {
        let Some(dir) = self.carpetas.first().cloned().or_else(|| self.vista_activa_id().and_then(|v| self.vistas.get(&v)).and_then(|v| self.docs.get(&v.doc)).and_then(|d| d.doc.path.as_ref().and_then(|p| p.parent().map(|x| x.to_path_buf())))) else { return };
        if self.git_ultima.is_some_and(|t| t.elapsed().as_secs() < 4) {
            return;
        }
        if *self.git_consultando.lock().unwrap() {
            return;
        }
        self.git_ultima = Some(Instant::now());
        *self.git_consultando.lock().unwrap() = true;
        let g = self.git.clone();
        let c = self.git_consultando.clone();
        std::thread::spawn(move || {
            let info = crate::git::consultar(&dir);
            *g.lock().unwrap() = info;
            *c.lock().unwrap() = false;
        });
    }

    pub fn formatear_doc(&mut self, did: DocId, silencioso: bool) {
        let opciones_base = self.ajustes.ancho_linea_formato;
        let Some(de) = self.docs.get_mut(&did) else { return };
        let ext = de.doc.path.as_ref().and_then(|p| p.extension()).map(|e| e.to_string_lossy().to_string());
        let Some(lang) = crate::format::lenguaje_para(&de.doc.syntax, ext.as_deref()) else {
            if !silencioso {
                let s = de.doc.syntax.clone();
                self.mensaje(format!("No hay formateador para {s} (disponibles: PHP, HTML, CSS/SCSS/LESS, Rust, JSON, XML)"));
            }
            return;
        };
        let o = crate::format::Opciones { ancho_tab: de.doc.tab_size, usar_tabs: !de.doc.use_spaces, ancho_linea: opciones_base };
        let t = de.doc.text();
        match crate::format::formatear(&t, lang, &o) {
            Ok(n) => {
                if n != t {
                    let len = de.doc.len();
                    let mut s = Selections::default();
                    de.doc.apply(&mut s, vec![crate::buffer::Edit::replace(0, len, n)], crate::buffer::EditKind::Other);
                    // las vistas mantienen la línea aproximada
                    for v in self.vistas.values_mut().filter(|v| v.doc == did) {
                        let l = v.sels.primary().head;
                        let len = self.docs[&did].doc.len();
                        v.sels = Selections::single(Sel::cursor(l.min(len)));
                        v.rev_vista = self.docs[&did].doc.revision;
                    }
                    if !silencioso {
                        self.mensaje(format!("Formateado ({lang:?})"));
                    }
                } else if !silencioso {
                    self.mensaje("El código ya estaba formateado");
                }
            }
            Err(e) => {
                if !silencioso {
                    self.mensaje(e);
                }
            }
        }
    }
}

/// ¿Cambió algún archivo bajo `dir` entre dos instantáneas de fechas?
fn nuevos_keys_cambiados(a: &HashMap<PathBuf, SystemTime>, b: &HashMap<PathBuf, SystemTime>, dir: &Path) -> bool {
    a.iter().filter(|(k, _)| k.starts_with(dir)).any(|(k, t)| b.get(k) != Some(t)) || b.keys().filter(|k| k.starts_with(dir)).any(|k| !a.contains_key(k))
}

pub fn limpiar_ruta(p: PathBuf) -> PathBuf {
    // canonicalize en Windows devuelve \\?\C:\…
    let s = p.to_string_lossy().to_string();
    if let Some(r) = s.strip_prefix(r"\\?\") {
        if !r.starts_with("UNC") {
            return PathBuf::from(r);
        }
    }
    p
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Red de seguridad: si un fallo interno interrumpe el fotograma, se guarda la sesión
        // (incluido lo no guardado) y el editor sigue funcionando en lugar de cerrarse.
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.frame(&ctx, ui)));
        if r.is_err() {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.guardar_sesion(&ctx)));
            self.mensaje(format!("Error interno (anotado en {}); tu trabajo se ha guardado en la sesión", self.datos.raiz.join("errores.log").display()));
            ctx.request_repaint();
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {}

    /// Para pruebas: TINTERO_TEMA_SISTEMA=claro|oscuro simula el modo de color del sistema
    /// (en Linux sin escritorio winit no lo informa).
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        match std::env::var("TINTERO_TEMA_SISTEMA").as_deref() {
            Ok("claro") => raw_input.system_theme = Some(egui::Theme::Light),
            Ok("oscuro") => raw_input.system_theme = Some(egui::Theme::Dark),
            _ => {}
        }
    }
}

pub fn run(archivos: Vec<PathBuf>) {
    let datos = Datos::new(config::carpeta_datos());
    // los fallos internos se anotan en datos/errores.log
    let log = datos.raiz.join("errores.log");
    let previo = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let bt = std::backtrace::Backtrace::force_capture();
        let ahora = jiff::Zoned::now().strftime("%Y-%m-%d %H:%M:%S").to_string();
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log) {
            use std::io::Write;
            let _ = writeln!(f, "[{ahora}] Tintero {}: {info}\n{bt}\n", env!("CARGO_PKG_VERSION"));
        }
        previo(info);
    }));
    let ses: Sesion = config::leer_json(&datos.sesion()).unwrap_or_default();
    let icono = crate::icono::icono_rgba(64);
    let mut vp = egui::ViewportBuilder::default()
        .with_title("Tintero")
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([520.0, 320.0])
        .with_drag_and_drop(true)
        .with_icon(egui::IconData { rgba: icono, width: 64, height: 64 });
    if let Some([x, y, w, h]) = ses.ventana {
        if w > 300.0 && h > 200.0 && x > -2000.0 && y > -200.0 {
            vp = vp.with_position([x, y]).with_inner_size([w, h - 30.0]);
        }
    }
    let opts = eframe::NativeOptions { viewport: vp, ..Default::default() };
    let _ = eframe::run_native("Tintero", opts, Box::new(move |cc| Ok(Box::new(App::new(cc, archivos)))));
}

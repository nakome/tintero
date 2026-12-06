//! Datos portables en JSON junto al ejecutable: datos/ajustes.json, sesion.json, snippets.json, temas/, plugins/.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Carpeta de datos: «datos» junto al .exe (o la variable TINTERO_DATOS si existe).
pub fn carpeta_datos() -> PathBuf {
    if let Ok(p) = std::env::var("TINTERO_DATOS") {
        return PathBuf::from(p);
    }
    std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("datos"))).unwrap_or_else(|| PathBuf::from("datos"))
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Ajustes {
    /// "Auto", "Adaptativo", "Oscuro por defecto", "Claro" o el nombre de un tema de datos/temas (p. ej. "Sandbox").
    pub tema: String,
    pub tamano_fuente: f32,
    pub fuente: String,
    pub ancho_tab: usize,
    pub usar_espacios: bool,
    pub detectar_indentacion: bool,
    pub ajuste_linea: bool,
    pub minimapa: bool,
    pub cerrar_parejas: bool,
    pub guias_sangria: bool,
    pub resaltar_linea_actual: bool,
    pub ancho_linea_formato: usize,
    pub formatear_al_guardar: bool,
    pub recortar_espacios_al_guardar: bool,
    pub salto_final_al_guardar: bool,
    /// Programa del terminal integrado (vacío = PowerShell en Windows, $SHELL en Linux).
    pub terminal: String,
    /// Extensión → sintaxis ("php" → "PHP"), de «Abrir todos con la extensión actual como…».
    pub asociaciones: BTreeMap<String, String>,
    pub archivos_ocultos: Vec<String>,
    pub plugins_desactivados: Vec<String>,
    /// Temas ocultos en el selector (nombre del tema).
    pub temas_desactivados: Vec<String>,
    /// Autocompletado al escribir (palabras, palabras clave y snippets).
    pub autocompletado: bool,
    /// Mostrar flechas de plegado en el margen.
    pub plegado: bool,
    /// Atajos de plugins que el usuario ha cambiado: "id.funcion" → "Ctrl+Mayús+J" (vacío = desactivado).
    pub atajos_plugins: BTreeMap<String, String>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes {
            tema: "Auto".into(),
            tamano_fuente: 14.0,
            fuente: "Consolas".into(),
            ancho_tab: 4,
            usar_espacios: true,
            detectar_indentacion: true,
            ajuste_linea: false,
            minimapa: true,
            cerrar_parejas: true,
            guias_sangria: true,
            resaltar_linea_actual: true,
            ancho_linea_formato: 100,
            formatear_al_guardar: false,
            recortar_espacios_al_guardar: false,
            salto_final_al_guardar: false,
            terminal: String::new(),
            asociaciones: BTreeMap::new(),
            archivos_ocultos: vec![".git".into(), "node_modules".into(), "target".into(), ".DS_Store".into(), "Thumbs.db".into()],
            plugins_desactivados: vec![],
            temas_desactivados: vec![],
            autocompletado: true,
            plegado: true,
            atajos_plugins: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct PestanaSesion {
    #[serde(default)]
    pub ruta: Option<String>,
    /// Contenido sin guardar (archivos nuevos o modificados), para no perder nada al cerrar.
    #[serde(default)]
    pub contenido: Option<String>,
    #[serde(default)]
    pub sintaxis: Option<String>,
    #[serde(default)]
    pub cursor: usize,
    #[serde(default)]
    pub scroll_linea: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct GrupoSesion {
    #[serde(default)]
    pub pestanas: Vec<PestanaSesion>,
    #[serde(default)]
    pub activa: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Sesion {
    /// "single", "cols2", "cols3", "cols4", "rows2", "rows3", "grid4"
    pub disposicion: String,
    pub grupos: Vec<GrupoSesion>,
    pub grupo_activo: usize,
    pub carpetas: Vec<String>,
    pub barra_lateral: bool,
    pub panel_lateral: String,
    pub ancho_barra_lateral: f32,
    pub terminal: bool,
    pub alto_terminal: f32,
    pub ventana: Option<[f32; 4]>,
    pub recientes: Vec<String>,
    pub vista_previa: bool,
    pub ancho_vista_previa: f32,
}

impl Default for Sesion {
    fn default() -> Self {
        Sesion {
            disposicion: "single".into(),
            grupos: vec![],
            grupo_activo: 0,
            carpetas: vec![],
            barra_lateral: true,
            panel_lateral: "carpetas".into(),
            ancho_barra_lateral: 240.0,
            terminal: false,
            alto_terminal: 220.0,
            ventana: None,
            recientes: vec![],
            vista_previa: false,
            ancho_vista_previa: 380.0,
        }
    }
}

/// Lee un JSON; si no existe devuelve el valor por defecto. Si está roto, devuelve el error para avisar.
pub fn leer_json<T: DeserializeOwned + Default>(ruta: &Path) -> Result<T, String> {
    match std::fs::read(ruta) {
        Ok(b) => {
            let b = b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&b);
            serde_json::from_slice(b).map_err(|e| format!("{}: {e}", ruta.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(format!("{}: {e}", ruta.display())),
    }
}

/// Escribe JSON con sangría de forma atómica (archivo temporal + renombrar).
pub fn escribir_json<T: Serialize>(ruta: &Path, v: &T) -> Result<(), String> {
    if let Some(p) = ruta.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let s = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    let tmp = ruta.with_extension("json.tmp");
    std::fs::write(&tmp, s.as_bytes()).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, ruta).map_err(|e| format!("{}: {e}", ruta.display()))
}

pub struct Datos {
    pub raiz: PathBuf,
}

impl Datos {
    pub fn new(raiz: PathBuf) -> Self {
        Datos { raiz }
    }
    pub fn ajustes(&self) -> PathBuf {
        self.raiz.join("ajustes.json")
    }
    pub fn sesion(&self) -> PathBuf {
        self.raiz.join("sesion.json")
    }
    pub fn snippets(&self) -> PathBuf {
        self.raiz.join("snippets.json")
    }
    pub fn temas(&self) -> PathBuf {
        self.raiz.join("temas")
    }
    pub fn plugins(&self) -> PathBuf {
        self.raiz.join("plugins")
    }

    /// Crea la estructura la primera vez: ajustes, snippets de ejemplo, temas y plugins de muestra.
    pub fn preparar(&self) -> Result<(), String> {
        std::fs::create_dir_all(&self.raiz).map_err(|e| format!("No se puede crear {}: {e}", self.raiz.display()))?;
        if !self.ajustes().exists() {
            escribir_json(&self.ajustes(), &Ajustes::default())?;
        }
        if !self.snippets().exists() {
            let ej = crate::snippets::ArchivoSnippets {
                snippets: vec![
                    crate::snippets::Snippet { nombre: "Mi firma".into(), disparador: "firma".into(), contenido: "// ${1:Tu nombre} - ${2:2026}\n$0".into(), lenguajes: vec![] },
                    crate::snippets::Snippet { nombre: "PHP conexión PDO".into(), disparador: "pdo".into(), contenido: "\\$pdo = new PDO('mysql:host=${1:localhost};dbname=${2:basedatos};charset=utf8mb4', '${3:usuario}', '${4:clave}', [\n\tPDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,\n]);\n$0".into(), lenguajes: vec!["php".into()] },
                ],
            };
            escribir_json(&self.snippets(), &ej)?;
        }
        let temas = self.temas();
        if !temas.exists() {
            // primera vez: se copian los temas de ejemplo (luego el usuario puede borrarlos)
            std::fs::create_dir_all(&temas).map_err(|e| e.to_string())?;
            escribir_json(&temas.join("sandbox.json"), &crate::theme::sandbox())?;
            escribir_json(&temas.join("medianoche.json"), &crate::theme::medianoche())?;
        }
        let plantilla = temas.join("LEEME-temas.txt");
        if !plantilla.exists() {
            let _ = std::fs::write(&plantilla, LEEME_TEMAS);
        }
        crate::plugins::instalar_muestras(&self.plugins())?;
        Ok(())
    }
}

pub const LEEME_TEMAS: &str = "Temas de Tintero\r\n================\r\n\r\nCada archivo .json de esta carpeta es un tema. Sandbox y Medianoche son ejemplos: puedes editarlos,\r\ncopiarlos o borrarlos. Copia uno, cambia \"nombre\" y los colores, y elige el tema en la paleta\r\n(Ctrl+Mayús+P) con «UI: Seleccionar tema». Los cambios se recargan solos al guardar.\r\nTambién puedes instalar, ocultar o borrar temas desde Preferencias > Gestor de temas y plugins.\r\n\r\nColores: \"#rrggbb\" o \"#rrggbbaa\" (con transparencia).\r\n\"oscuro\": true/false (para los controles de la interfaz).\r\n\"ui\": fondo_editor, texto, cursor, seleccion, borde_seleccion, linea_actual, numeros, numero_actual,\r\n  fondo_numero_actual, fondo_barra_lateral, texto_barra_lateral, fondo_pestanas, pestana_activa, texto_pestana,\r\n  texto_pestana_activa, fondo_barra_estado, texto_barra_estado, fondo_panel, borde, acento, minimapa_vista,\r\n  guias_sangria, coincidencia, git_modificado, git_otro, fondo_terminal, texto_terminal.\r\n\"sintaxis\": comentario, cadena, numero, constante, palabra_clave, operador, almacenamiento, tipo, funcion,\r\n  variable, etiqueta, atributo, propiedad, puntuacion, invalido.\r\n\"reglas_extra\": lista de {\"scope\": \"markup.heading\", \"color\": \"#ffcc00\", \"estilo\": \"bold italic underline\"}\r\n  para afinar scopes de TextMate concretos.\r\nLas claves que falten toman el valor del tema Claro si \"oscuro\" es false, o del Adaptativo si es oscuro.\r\n";

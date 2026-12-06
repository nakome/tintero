//! Plugins en Rhai dentro de una caja de arena (sandbox): sin archivos, red ni procesos;
//! con límite de operaciones, tiempo, memoria de cadenas/listas y profundidad de llamadas.
use rhai::{Array, CallFnOptions, Dynamic, Engine, EvalAltResult, Scope, AST};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ComandoPlugin {
    pub titulo: String,
    pub funcion: String,
    /// "una_vez" (por defecto) o "por_seleccion".
    #[serde(default)]
    pub modo: Option<String>,
    /// Atajo sugerido, p. ej. "Ctrl+Mayús+J". El usuario puede cambiarlo en ajustes.json.
    #[serde(default)]
    pub atajo: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct EventosPlugin {
    #[serde(default)]
    pub al_abrir: Option<String>,
    #[serde(default)]
    pub al_guardar: Option<String>,
    #[serde(default)]
    pub antes_de_guardar: Option<String>,
    #[serde(default, rename = "al_cambiar_pestaña", alias = "al_cambiar_pestana")]
    pub al_cambiar_pestana: Option<String>,
    #[serde(default)]
    pub al_cambiar_lenguaje: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Manifiesto {
    pub nombre: String,
    #[serde(default)]
    pub descripcion: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub autor: String,
    #[serde(default = "script_defecto")]
    pub script: String,
    #[serde(default)]
    pub comandos: Vec<ComandoPlugin>,
    #[serde(default)]
    pub eventos: EventosPlugin,
}

impl Default for Manifiesto {
    fn default() -> Self {
        Manifiesto {
            nombre: String::new(),
            descripcion: String::new(),
            version: String::new(),
            autor: String::new(),
            script: script_defecto(),
            comandos: vec![],
            eventos: EventosPlugin::default(),
        }
    }
}

fn script_defecto() -> String {
    "plugin.rhai".into()
}

#[derive(Clone, Debug, PartialEq)]
pub enum Peticion {
    Texto { titulo: String, etiqueta: String, valor: String },
    Lista { titulo: String, opciones: Vec<String> },
}

/// Entrada y salida de una ejecución.
#[derive(Default, Clone, Debug)]
pub struct Contexto {
    pub seleccion: String,
    pub selecciones: Vec<String>,
    pub texto: String,
    pub lenguaje: String,
    pub archivo: String,
    pub linea: i64,
    pub columna: i64,
    pub posicion: i64,
    /// Respuestas ya dadas a pedir_texto/elegir en esta ejecución (reentrada).
    pub respuestas: Vec<String>,
    // salidas
    pub nueva_seleccion: Option<String>,
    pub nuevas_selecciones: Option<Vec<String>>,
    pub nuevo_texto: Option<String>,
    pub insertar: Option<String>,
    pub mensaje: Option<String>,
    pub registrados: Vec<(String, String, Option<String>)>,
    pub registro: Vec<String>,
    pub ir_a: Option<(i64, i64)>,
    pub seleccionar: Option<(i64, i64, i64, i64)>,
    pub anadir_cursores: Vec<(i64, i64)>,
    pub peticion: Option<Peticion>,
    pub preguntas_hechas: usize,
    pub estado_sucio: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Limites {
    pub operaciones: u64,
    pub tiempo: Duration,
    pub tam_cadena: usize,
    pub tam_lista: usize,
}

impl Default for Limites {
    fn default() -> Self {
        Limites { operaciones: 20_000_000, tiempo: Duration::from_millis(2000), tam_cadena: 32 * 1024 * 1024, tam_lista: 1_000_000 }
    }
}

pub const ESTADO_MAX_BYTES: usize = 64 * 1024;
pub const ESTADO_MAX_CLAVES: usize = 256;
pub const ESTADO_MAX_VALOR: usize = 4096;

pub struct Plugin {
    pub carpeta: PathBuf,
    pub id: String,
    pub manifiesto: Manifiesto,
    pub comandos: Vec<ComandoPlugin>,
    engine: Engine,
    ast: AST,
    ctx: Arc<Mutex<Contexto>>,
    limite_hasta: Arc<Mutex<Option<Instant>>>,
    limites: Limites,
    estado: Arc<Mutex<BTreeMap<String, String>>>,
    pub estado_ruta: Option<PathBuf>,
}

fn motor(
    ctx: Arc<Mutex<Contexto>>,
    hasta: Arc<Mutex<Option<Instant>>>,
    lim: Limites,
    estado: Arc<Mutex<BTreeMap<String, String>>>,
) -> Engine {
    let mut e = Engine::new();
    e.set_module_resolver(rhai::module_resolvers::DummyModuleResolver::new());
    e.disable_symbol("eval");
    e.set_max_operations(lim.operaciones);
    e.set_max_string_size(lim.tam_cadena);
    e.set_max_array_size(lim.tam_lista);
    e.set_max_map_size(lim.tam_lista);
    e.set_max_call_levels(64);
    e.set_max_expr_depths(128, 64);
    e.on_progress(move |_| {
        if let Some(t) = *hasta.lock().unwrap() {
            if Instant::now() > t {
                return Some(Dynamic::from("tiempo agotado"));
            }
        }
        None
    });
    {
        let c = ctx.clone();
        e.on_print(move |s| c.lock().unwrap().registro.push(s.to_string()));
        let c = ctx.clone();
        e.on_debug(move |s, _, _| c.lock().unwrap().registro.push(s.to_string()));
    }
    let c = ctx.clone();
    e.register_fn("seleccion", move || c.lock().unwrap().seleccion.clone());
    let c = ctx.clone();
    e.register_fn("selecciones", move || -> Array { c.lock().unwrap().selecciones.iter().map(|s| Dynamic::from(s.clone())).collect() });
    let c = ctx.clone();
    e.register_fn("texto", move || c.lock().unwrap().texto.clone());
    let c = ctx.clone();
    e.register_fn("lenguaje", move || c.lock().unwrap().lenguaje.clone());
    let c = ctx.clone();
    e.register_fn("nombre_archivo", move || c.lock().unwrap().archivo.clone());
    let c = ctx.clone();
    e.register_fn("linea", move || c.lock().unwrap().linea);
    let c = ctx.clone();
    e.register_fn("columna", move || c.lock().unwrap().columna);
    let c = ctx.clone();
    e.register_fn("posicion", move || c.lock().unwrap().posicion);
    let c = ctx.clone();
    e.register_fn("reemplazar_seleccion", move |s: &str| c.lock().unwrap().nueva_seleccion = Some(s.to_string()));
    let c = ctx.clone();
    e.register_fn("reemplazar_selecciones", move |a: Array| {
        c.lock().unwrap().nuevas_selecciones = Some(a.into_iter().map(|d| d.to_string()).collect());
    });
    let c = ctx.clone();
    e.register_fn("reemplazar_texto", move |s: &str| c.lock().unwrap().nuevo_texto = Some(s.to_string()));
    let c = ctx.clone();
    e.register_fn("insertar", move |s: &str| c.lock().unwrap().insertar = Some(s.to_string()));
    let c = ctx.clone();
    e.register_fn("mensaje", move |s: &str| c.lock().unwrap().mensaje = Some(s.to_string()));
    let c = ctx.clone();
    e.register_fn("ir_a", move |l: i64, col: i64| c.lock().unwrap().ir_a = Some((l, col)));
    let c = ctx.clone();
    e.register_fn("seleccionar", move |l1: i64, c1: i64, l2: i64, c2: i64| c.lock().unwrap().seleccionar = Some((l1, c1, l2, c2)));
    let c = ctx.clone();
    e.register_fn("anadir_cursor", move |l: i64, col: i64| c.lock().unwrap().anadir_cursores.push((l, col)));
    let c = ctx.clone();
    e.register_fn("registrar_comando", move |t: &str, f: &str| c.lock().unwrap().registrados.push((t.to_string(), f.to_string(), None)));
    let c = ctx.clone();
    e.register_fn("registrar_comando", move |t: &str, f: &str, atajo: &str| {
        let a = if atajo.trim().is_empty() { None } else { Some(atajo.to_string()) };
        c.lock().unwrap().registrados.push((t.to_string(), f.to_string(), a));
    });
    e.register_fn("fecha", || {
        let n = jiff::Zoned::now();
        format!("{:04}-{:02}-{:02}", n.year(), n.month(), n.day())
    });
    e.register_fn("hora", || {
        let n = jiff::Zoned::now();
        format!("{:02}:{:02}", n.hour(), n.minute())
    });

    // estado persistente
    let es = estado.clone();
    e.register_fn("estado_leer", move |k: &str| -> String { es.lock().unwrap().get(k).cloned().unwrap_or_default() });
    let es = estado.clone();
    let c2 = ctx.clone();
    e.register_fn("estado_escribir", move |k: &str, v: &str| -> Result<(), Box<EvalAltResult>> {
        comprobar_estado_escritura(&es.lock().unwrap(), k, v)?;
        es.lock().unwrap().insert(k.to_string(), v.to_string());
        c2.lock().unwrap().estado_sucio = true;
        Ok(())
    });
    let es = estado.clone();
    let c2 = ctx.clone();
    e.register_fn("estado_borrar", move |k: &str| {
        es.lock().unwrap().remove(k);
        c2.lock().unwrap().estado_sucio = true;
    });
    let es = estado.clone();
    e.register_fn("estado_claves", move || -> Array { es.lock().unwrap().keys().map(|k| Dynamic::from(k.clone())).collect() });

    // diálogo: si no hay respuesta preparada, se interrumpe con esperando_entrada
    let c = ctx.clone();
    e.register_fn("pedir_texto", move |titulo: &str, etiqueta: &str, valor: &str| -> Result<String, Box<EvalAltResult>> {
        pedir(&c, Peticion::Texto { titulo: titulo.into(), etiqueta: etiqueta.into(), valor: valor.into() })
    });
    let c = ctx.clone();
    e.register_fn("elegir", move |titulo: &str, opciones: Array| -> Result<String, Box<EvalAltResult>> {
        let ops: Vec<String> = opciones.into_iter().map(|d| d.to_string()).collect();
        if ops.is_empty() {
            return Err("elegir: la lista está vacía".into());
        }
        pedir(&c, Peticion::Lista { titulo: titulo.into(), opciones: ops })
    });
    e
}

fn pedir(ctx: &Arc<Mutex<Contexto>>, pet: Peticion) -> Result<String, Box<EvalAltResult>> {
    let mut c = ctx.lock().unwrap();
    let i = c.preguntas_hechas;
    c.preguntas_hechas += 1;
    if let Some(r) = c.respuestas.get(i).cloned() {
        return Ok(r);
    }
    c.peticion = Some(pet);
    Err("esperando_entrada".into())
}

fn comprobar_estado_escritura(est: &BTreeMap<String, String>, k: &str, v: &str) -> Result<(), Box<EvalAltResult>> {
    if k.len() > 256 {
        return Err("estado: la clave es demasiado larga (máx. 256)".into());
    }
    if v.len() > ESTADO_MAX_VALOR {
        return Err(format!("estado: el valor de «{k}» supera {ESTADO_MAX_VALOR} bytes").into());
    }
    if !est.contains_key(k) && est.len() >= ESTADO_MAX_CLAVES {
        return Err(format!("estado: no se pueden guardar más de {ESTADO_MAX_CLAVES} claves").into());
    }
    let mut total = k.len() + v.len();
    for (kk, vv) in est {
        if kk != k {
            total += kk.len() + vv.len();
        }
    }
    if total > ESTADO_MAX_BYTES {
        return Err("estado: se ha superado el límite de 64 KiB".into());
    }
    Ok(())
}

fn ruta_estado_de(carpeta: &Path, id: &str) -> PathBuf {
    let datos = carpeta.parent().and_then(|p| p.parent()).unwrap_or(carpeta);
    datos.join("plugins_estado").join(format!("{id}.json"))
}

impl Plugin {
    pub fn cargar(carpeta: &Path) -> Result<Plugin, String> {
        Self::cargar_con(carpeta, Limites::default())
    }

    pub fn cargar_con(carpeta: &Path, limites: Limites) -> Result<Plugin, String> {
        let man: Manifiesto = crate::config::leer_json::<Option<Manifiesto>>(&carpeta.join("plugin.json"))?.ok_or("falta plugin.json")?;
        let ruta_script = carpeta.join(&man.script);
        if man.script.contains("..") || Path::new(&man.script).is_absolute() {
            return Err("el script debe estar dentro de la carpeta del plugin".into());
        }
        let src = std::fs::read_to_string(&ruta_script).map_err(|e| format!("{}: {e}", ruta_script.display()))?;
        let mut p = Self::desde_codigo(carpeta, man, &src, limites)?;
        p.estado_ruta = Some(ruta_estado_de(carpeta, &p.id));
        p.cargar_estado();
        Ok(p)
    }

    pub fn desde_codigo(carpeta: &Path, man: Manifiesto, src: &str, limites: Limites) -> Result<Plugin, String> {
        let ctx = Arc::new(Mutex::new(Contexto::default()));
        let hasta = Arc::new(Mutex::new(None));
        let estado = Arc::new(Mutex::new(BTreeMap::new()));
        let engine = motor(ctx.clone(), hasta.clone(), limites, estado.clone());
        let ast = engine.compile(src).map_err(|e| format!("{}: error de sintaxis: {e}", man.nombre))?;
        *hasta.lock().unwrap() = Some(Instant::now() + limites.tiempo);
        let r = engine.run_ast(&ast);
        *hasta.lock().unwrap() = None;
        r.map_err(|e| format!("{}: {}", man.nombre, traducir_error(&e)))?;
        let mut comandos = man.comandos.clone();
        for (t, f, a) in std::mem::take(&mut ctx.lock().unwrap().registrados) {
            comandos.push(ComandoPlugin { titulo: t, funcion: f, modo: None, atajo: a });
        }
        let id = carpeta.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_else(|| man.nombre.clone());
        Ok(Plugin { carpeta: carpeta.to_path_buf(), id, manifiesto: man, comandos, engine, ast, ctx, limite_hasta: hasta, limites, estado, estado_ruta: None })
    }

    pub fn tiene_fn(&self, nombre: &str) -> bool {
        self.ast.iter_functions().any(|f| f.name == nombre)
    }

    /// Función a llamar para un evento: la declarada en plugin.json, o el nombre reservado si existe.
    pub fn funcion_evento(&self, ev: &str) -> Option<String> {
        let decl = match ev {
            "al_abrir" => self.manifiesto.eventos.al_abrir.clone(),
            "al_guardar" => self.manifiesto.eventos.al_guardar.clone(),
            "antes_de_guardar" => self.manifiesto.eventos.antes_de_guardar.clone(),
            "al_cambiar_pestaña" | "al_cambiar_pestana" => self.manifiesto.eventos.al_cambiar_pestana.clone(),
            "al_cambiar_lenguaje" => self.manifiesto.eventos.al_cambiar_lenguaje.clone(),
            _ => None,
        };
        if let Some(f) = decl {
            if !f.is_empty() {
                return Some(f);
            }
        }
        if self.tiene_fn(ev) {
            Some(ev.into())
        } else {
            None
        }
    }

    pub fn cargar_estado(&self) {
        let Some(r) = &self.estado_ruta else { return };
        if let Ok(m) = crate::config::leer_json::<BTreeMap<String, String>>(r) {
            *self.estado.lock().unwrap() = m;
        }
    }

    pub fn guardar_estado(&self) -> Result<(), String> {
        let Some(r) = &self.estado_ruta else { return Ok(()) };
        let est = self.estado.lock().unwrap().clone();
        crate::config::escribir_json(r, &est)
    }

    /// Ejecuta la función con el contexto de entrada; devuelve el contexto con las salidas.
    pub fn ejecutar(&self, funcion: &str, mut entrada: Contexto) -> Result<Contexto, String> {
        entrada.preguntas_hechas = 0;
        *self.ctx.lock().unwrap() = entrada;
        *self.limite_hasta.lock().unwrap() = Some(Instant::now() + self.limites.tiempo);
        let mut scope = Scope::new();
        let r = self.engine.call_fn_with_options::<Dynamic>(CallFnOptions::new().eval_ast(false), &mut scope, &self.ast, funcion, ());
        *self.limite_hasta.lock().unwrap() = None;
        let out = std::mem::take(&mut *self.ctx.lock().unwrap());
        match r {
            Err(e) if out.peticion.is_some() || e.to_string().contains("esperando_entrada") => Ok(out),
            Err(e) => Err(format!("{} → {funcion}: {}", self.manifiesto.nombre, traducir_error(&e))),
            Ok(_) => {
                if out.estado_sucio {
                    if let Err(err) = self.guardar_estado() {
                        let mut o = out;
                        if o.mensaje.is_none() {
                            o.mensaje = Some(format!("No se pudo guardar el estado del plugin: {err}"));
                        }
                        return Ok(o);
                    }
                }
                Ok(out)
            }
        }
    }
}

fn traducir_error(e: &rhai::EvalAltResult) -> String {
    use rhai::EvalAltResult as E;
    match e {
        E::ErrorInFunctionCall(_, _, inner, _) | E::ErrorInModule(_, inner, _) => traducir_error(inner),
        E::ErrorTooManyOperations(_) => "demasiadas operaciones (posible bucle infinito); se ha detenido".into(),
        E::ErrorTerminated(_, _) => "tiempo agotado; se ha detenido".into(),
        E::ErrorDataTooLarge(what, _) => format!("datos demasiado grandes ({what})"),
        E::ErrorStackOverflow(_) => "demasiadas llamadas anidadas".into(),
        E::ErrorFunctionNotFound(f, _) => format!("función no encontrada: {f}"),
        E::ErrorModuleNotFound(m, _) => format!("los plugins no pueden importar módulos ({m})"),
        _ => e.to_string(),
    }
}

/// Carga todos los plugins de datos/plugins (cada uno en su carpeta). Devuelve plugins y errores.
pub fn cargar_todos(dir: &Path, desactivados: &[String]) -> (Vec<Plugin>, Vec<String>) {
    let mut ok = Vec::new();
    let mut errores = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return (ok, errores) };
    let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.join("plugin.json").exists() && !p.file_name().is_some_and(|f| f.to_string_lossy().starts_with('.'))).collect();
    dirs.sort();
    for d in dirs {
        let id = d.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
        if desactivados.contains(&id) {
            continue;
        }
        match Plugin::cargar(&d) {
            Ok(p) => ok.push(p),
            Err(e) => errores.push(e),
        }
    }
    (ok, errores)
}

const MUESTRAS: &[(&str, &str, &str)] = &[
    ("ordenar-lineas", include_str!("../plugins_muestra/ordenar-lineas/plugin.json"), include_str!("../plugins_muestra/ordenar-lineas/plugin.rhai")),
    ("mayusculas", include_str!("../plugins_muestra/mayusculas/plugin.json"), include_str!("../plugins_muestra/mayusculas/plugin.rhai")),
    ("insertar-fecha", include_str!("../plugins_muestra/insertar-fecha/plugin.json"), include_str!("../plugins_muestra/insertar-fecha/plugin.rhai")),
    ("contar-seleccion", include_str!("../plugins_muestra/contar-seleccion/plugin.json"), include_str!("../plugins_muestra/contar-seleccion/plugin.rhai")),
];

pub const LEEME_PLUGINS: &str = include_str!("../plugins_muestra/LEEME-plugins.txt");

/// Copia los plugins de ejemplo si la carpeta de plugins no existe todavía.
pub fn instalar_muestras(dir: &Path) -> Result<(), String> {
    if dir.exists() {
        return Ok(());
    }
    for (n, json, rhai) in MUESTRAS {
        let d = dir.join(n);
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        std::fs::write(d.join("plugin.json"), json).map_err(|e| e.to_string())?;
        std::fs::write(d.join("plugin.rhai"), rhai).map_err(|e| e.to_string())?;
    }
    let _ = std::fs::write(dir.join("LEEME-plugins.txt"), LEEME_PLUGINS.replace('\n', "\r\n"));
    Ok(())
}

/// Convierte (línea, columna) 1-based a un desplazamiento de carácter.
pub fn pos_linea_col(doc_lineas: usize, line_start: impl Fn(usize) -> usize, line_len: impl Fn(usize) -> usize, linea: i64, col: i64) -> usize {
    if doc_lineas == 0 {
        return 0;
    }
    let l = (linea.max(1) as usize - 1).min(doc_lineas - 1);
    let c = (col.max(1) as usize - 1).min(line_len(l));
    line_start(l) + c
}

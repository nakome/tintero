//! Temas en JSON: colores de la interfaz y del resaltado de sintaxis.
use serde::{Deserialize, Serialize};

/// Colores de la interfaz ("#rrggbb" o "#rrggbbaa").
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ColoresUi {
    pub fondo_editor: String,
    pub texto: String,
    pub cursor: String,
    pub seleccion: String,
    pub borde_seleccion: String,
    pub linea_actual: String,
    pub numeros: String,
    pub numero_actual: String,
    pub fondo_numero_actual: String,
    pub fondo_barra_lateral: String,
    pub texto_barra_lateral: String,
    pub fondo_pestanas: String,
    pub pestana_activa: String,
    pub texto_pestana: String,
    pub texto_pestana_activa: String,
    pub fondo_barra_estado: String,
    pub texto_barra_estado: String,
    pub fondo_panel: String,
    pub borde: String,
    pub acento: String,
    pub minimapa_vista: String,
    pub guias_sangria: String,
    pub coincidencia: String,
    pub git_modificado: String,
    pub git_otro: String,
    pub fondo_terminal: String,
    pub texto_terminal: String,
}

/// Colores de sintaxis por categoría (se traducen a scopes de TextMate).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ColoresSintaxis {
    pub comentario: String,
    pub cadena: String,
    pub numero: String,
    pub constante: String,
    pub palabra_clave: String,
    pub operador: String,
    pub almacenamiento: String,
    pub tipo: String,
    pub funcion: String,
    pub variable: String,
    pub etiqueta: String,
    pub atributo: String,
    pub propiedad: String,
    pub puntuacion: String,
    pub invalido: String,
}

/// Regla extra por scope de TextMate, p. ej. {"scope": "markup.heading", "color": "#ff0000", "estilo": "bold"}.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ReglaScope {
    pub scope: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub estilo: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Tema {
    pub nombre: String,
    #[serde(default = "si")]
    pub oscuro: bool,
    #[serde(default)]
    pub descripcion: String,
    #[serde(default)]
    pub ui: ColoresUi,
    #[serde(default)]
    pub sintaxis: ColoresSintaxis,
    #[serde(default)]
    pub reglas_extra: Vec<ReglaScope>,
}

fn si() -> bool {
    true
}

macro_rules! cols {
    ($t:ident { $($k:ident : $v:expr),* $(,)? }) => { $t { $($k: $v.to_string()),* } };
}

impl Default for ColoresUi {
    fn default() -> Self {
        adaptativo().ui
    }
}
impl Default for ColoresSintaxis {
    fn default() -> Self {
        adaptativo().sintaxis
    }
}

/// Paleta inspirada en el esquema oscuro clásico (fondo pizarra, cursor naranja).
pub fn adaptativo() -> Tema {
    Tema {
        nombre: "Adaptativo".into(),
        oscuro: true,
        descripcion: "Gris pizarra con cursor naranja; la interfaz toma los colores del editor.".into(),
        ui: cols!(ColoresUi {
            fondo_editor: "#303841", texto: "#d8dee9", cursor: "#f9ae58", seleccion: "#4f5b66", borde_seleccion: "#65737e",
            linea_actual: "#343d46", numeros: "#65737e", numero_actual: "#d8dee9", fondo_numero_actual: "#3a434d",
            fondo_barra_lateral: "#2b323a", texto_barra_lateral: "#c0c5ce", fondo_pestanas: "#262c33", pestana_activa: "#303841",
            texto_pestana: "#8f99a3", texto_pestana_activa: "#e6eaf0", fondo_barra_estado: "#262c33", texto_barra_estado: "#a7adba",
            fondo_panel: "#2b323a", borde: "#1f2429", acento: "#f9ae58", minimapa_vista: "#ffffff22", guias_sangria: "#3f4954",
            coincidencia: "#f9ae5855", git_modificado: "#ec5f66", git_otro: "#6699cc", fondo_terminal: "#262c33", texto_terminal: "#d8dee9",
        }),
        sintaxis: cols!(ColoresSintaxis {
            comentario: "#a7adba", cadena: "#99c794", numero: "#f9ae58", constante: "#f97b58", palabra_clave: "#c695c6",
            operador: "#f97b58", almacenamiento: "#c695c6", tipo: "#fac863", funcion: "#5fb4b4", variable: "#d8dee9",
            etiqueta: "#ec5f66", atributo: "#c695c6", propiedad: "#6699cc", puntuacion: "#5fb4b4", invalido: "#ec5f66",
        }),
        reglas_extra: vec![],
    }
}

pub fn oscuro() -> Tema {
    Tema {
        nombre: "Oscuro por defecto".into(),
        oscuro: true,
        descripcion: "Fondo casi negro de alto contraste, colores vivos.".into(),
        ui: cols!(ColoresUi {
            fondo_editor: "#1e1f22", texto: "#e8e8e3", cursor: "#f8f8f0", seleccion: "#3e4451", borde_seleccion: "#565f6e",
            linea_actual: "#26272b", numeros: "#5c6370", numero_actual: "#e8e8e3", fondo_numero_actual: "#2c2d31",
            fondo_barra_lateral: "#18191b", texto_barra_lateral: "#b9bbbe", fondo_pestanas: "#141517", pestana_activa: "#1e1f22",
            texto_pestana: "#80848e", texto_pestana_activa: "#f2f3f5", fondo_barra_estado: "#141517", texto_barra_estado: "#9a9ea6",
            fondo_panel: "#18191b", borde: "#0e0f10", acento: "#66d9ef", minimapa_vista: "#ffffff1c", guias_sangria: "#33353a",
            coincidencia: "#e6db7450", git_modificado: "#f92672", git_otro: "#66d9ef", fondo_terminal: "#141517", texto_terminal: "#e8e8e3",
        }),
        sintaxis: cols!(ColoresSintaxis {
            comentario: "#75715e", cadena: "#e6db74", numero: "#ae81ff", constante: "#ae81ff", palabra_clave: "#f92672",
            operador: "#f92672", almacenamiento: "#66d9ef", tipo: "#66d9ef", funcion: "#a6e22e", variable: "#f8f8f2",
            etiqueta: "#f92672", atributo: "#a6e22e", propiedad: "#66d9ef", puntuacion: "#f8f8f2", invalido: "#f44747",
        }),
        reglas_extra: vec![],
    }
}

pub fn claro() -> Tema {
    Tema {
        nombre: "Claro".into(),
        oscuro: false,
        descripcion: "Fondo claro para trabajar de día.".into(),
        ui: cols!(ColoresUi {
            fondo_editor: "#fbfbfb", texto: "#333b44", cursor: "#e8793a", seleccion: "#cfe0f3", borde_seleccion: "#a9c4e2",
            linea_actual: "#f0f2f4", numeros: "#a0a7b0", numero_actual: "#333b44", fondo_numero_actual: "#e8ebee",
            fondo_barra_lateral: "#eceef1", texto_barra_lateral: "#3b434c", fondo_pestanas: "#dfe2e6", pestana_activa: "#fbfbfb",
            texto_pestana: "#6b737c", texto_pestana_activa: "#1f252b", fondo_barra_estado: "#dfe2e6", texto_barra_estado: "#4a525b",
            fondo_panel: "#eceef1", borde: "#c9ced4", acento: "#e8793a", minimapa_vista: "#00000018", guias_sangria: "#e2e5e9",
            coincidencia: "#f5c06a66", git_modificado: "#d64545", git_otro: "#3a7bd5", fondo_terminal: "#f4f5f7", texto_terminal: "#24292e",
        }),
        sintaxis: cols!(ColoresSintaxis {
            comentario: "#8a929b", cadena: "#4f8a3a", numero: "#c6650f", constante: "#c6650f", palabra_clave: "#9b4dba",
            operador: "#c84a2c", almacenamiento: "#9b4dba", tipo: "#b07d00", funcion: "#1f7f85", variable: "#333b44",
            etiqueta: "#c43c44", atributo: "#9b4dba", propiedad: "#2f6db3", puntuacion: "#4a6a8a", invalido: "#d03030",
        }),
        reglas_extra: vec![],
    }
}

/// Tema de ejemplo original: tonos de arena y terracota sobre fondo oscuro cálido.
pub fn sandbox() -> Tema {
    Tema {
        nombre: "Sandbox".into(),
        oscuro: true,
        descripcion: "Tema de ejemplo: arena, terracota y verde salvia. Cópialo para crear el tuyo.".into(),
        ui: cols!(ColoresUi {
            fondo_editor: "#2a2520", texto: "#e9dcc3", cursor: "#f2b84b", seleccion: "#5a4a38", borde_seleccion: "#7a6448",
            linea_actual: "#322b25", numeros: "#7d6d5a", numero_actual: "#f0e2c6", fondo_numero_actual: "#3a322a",
            fondo_barra_lateral: "#241f1b", texto_barra_lateral: "#d6c6a8", fondo_pestanas: "#1f1b17", pestana_activa: "#2a2520",
            texto_pestana: "#9a8a74", texto_pestana_activa: "#f4e8cf", fondo_barra_estado: "#1f1b17", texto_barra_estado: "#bba98c",
            fondo_panel: "#241f1b", borde: "#17130f", acento: "#e07a4f", minimapa_vista: "#f2b84b26", guias_sangria: "#40372e",
            coincidencia: "#f2b84b44", git_modificado: "#e06c5a", git_otro: "#8fb3c9", fondo_terminal: "#1f1b17", texto_terminal: "#e9dcc3",
        }),
        sintaxis: cols!(ColoresSintaxis {
            comentario: "#8f7f69", cadena: "#a9c47f", numero: "#f2b84b", constante: "#e9a35a", palabra_clave: "#e07a4f",
            operador: "#d9946c", almacenamiento: "#e07a4f", tipo: "#e8c87a", funcion: "#8fc7b5", variable: "#e9dcc3",
            etiqueta: "#e06c5a", atributo: "#d9b36c", propiedad: "#8fb3c9", puntuacion: "#bfa98a", invalido: "#ff6b5a",
        }),
        reglas_extra: vec![ReglaScope { scope: "markup.heading".into(), color: Some("#f2b84b".into()), estilo: Some("bold".into()) }],
    }
}

/// Segundo tema de ejemplo (se instala como archivo en datos/temas la primera vez).
pub fn medianoche() -> Tema {
    Tema {
        nombre: "Medianoche".into(),
        oscuro: true,
        descripcion: "Tema de ejemplo: azul noche con acentos violeta y menta.".into(),
        ui: cols!(ColoresUi {
            fondo_editor: "#161b2e", texto: "#cdd6f4", cursor: "#f5c2e7", seleccion: "#313a5c", borde_seleccion: "#45507a",
            linea_actual: "#1d2340", numeros: "#4f5a85", numero_actual: "#cdd6f4", fondo_numero_actual: "#232a4a",
            fondo_barra_lateral: "#121628", texto_barra_lateral: "#b4bde0", fondo_pestanas: "#0f1322", pestana_activa: "#161b2e",
            texto_pestana: "#6c7499", texto_pestana_activa: "#e6e9f8", fondo_barra_estado: "#0f1322", texto_barra_estado: "#9aa3c8",
            fondo_panel: "#121628", borde: "#0a0d18", acento: "#b4a0ff", minimapa_vista: "#b4a0ff22", guias_sangria: "#262d4d",
            coincidencia: "#b4a0ff44", git_modificado: "#f38ba8", git_otro: "#89b4fa", fondo_terminal: "#0f1322", texto_terminal: "#cdd6f4",
        }),
        sintaxis: cols!(ColoresSintaxis {
            comentario: "#5f6a96", cadena: "#a6e3a1", numero: "#fab387", constante: "#fab387", palabra_clave: "#cba6f7",
            operador: "#89dceb", almacenamiento: "#cba6f7", tipo: "#f9e2af", funcion: "#89b4fa", variable: "#cdd6f4",
            etiqueta: "#f38ba8", atributo: "#f9e2af", propiedad: "#94e2d5", puntuacion: "#9399b2", invalido: "#ff5370",
        }),
        reglas_extra: vec![],
    }
}

/// Temas integrados en el programa (no se pueden borrar). Sandbox y Medianoche son
/// temas de ejemplo que se copian como archivos a datos/temas (se pueden borrar).
impl Tema {
    /// Lee un tema desde JSON. Las claves de "ui" y "sintaxis" que falten se toman del tema
    /// Claro si "oscuro" es false, o del Adaptativo si es oscuro (antes siempre del Adaptativo,
    /// y un tema claro incompleto acababa con menús oscuros y texto oscuro).
    pub fn desde_valor(mut v: serde_json::Value) -> Result<Tema, String> {
        let oscuro = v.get("oscuro").and_then(|o| o.as_bool()).unwrap_or(true);
        let base = if oscuro { adaptativo() } else { claro() };
        if let Some(obj) = v.as_object_mut() {
            for (clave, defecto) in [("ui", serde_json::to_value(&base.ui).unwrap()), ("sintaxis", serde_json::to_value(&base.sintaxis).unwrap())] {
                let mut m = defecto.as_object().cloned().unwrap_or_default();
                if let Some(dado) = obj.get(clave).and_then(|x| x.as_object()) {
                    for (k, val) in dado {
                        m.insert(k.clone(), val.clone());
                    }
                }
                obj.insert(clave.into(), serde_json::Value::Object(m));
            }
        }
        serde_json::from_value(v).map_err(|e| e.to_string())
    }

    pub fn desde_json(s: &str) -> Result<Tema, String> {
        let s = s.strip_prefix('\u{feff}').unwrap_or(s);
        Self::desde_valor(serde_json::from_str(s).map_err(|e| e.to_string())?)
    }
}

pub fn integrados() -> Vec<Tema> {
    vec![adaptativo(), oscuro(), claro()]
}

/// Convierte "#rgb", "#rrggbb" o "#rrggbbaa" en RGBA.
pub fn parse_color(s: &str) -> Option<[u8; 4]> {
    let h = s.trim().trim_start_matches('#');
    let p = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    match h.len() {
        3 => {
            let v: Vec<u8> = h.chars().filter_map(|c| c.to_digit(16).map(|d| (d * 17) as u8)).collect();
            if v.len() == 3 { Some([v[0], v[1], v[2], 255]) } else { None }
        }
        6 => Some([p(0)?, p(2)?, p(4)?, 255]),
        8 => Some([p(0)?, p(2)?, p(4)?, p(6)?]),
        _ => None,
    }
}

impl Tema {
    /// Pares (scope de TextMate, color, estilo) para el resaltado.
    pub fn reglas(&self) -> Vec<(String, String, Option<String>)> {
        let s = &self.sintaxis;
        let mut v: Vec<(String, String, Option<String>)> = vec![
            ("comment, punctuation.definition.comment".into(), s.comentario.clone(), Some("italic".into())),
            ("string, punctuation.definition.string".into(), s.cadena.clone(), None),
            ("constant.numeric".into(), s.numero.clone(), None),
            ("constant.language, constant.character, constant.other, support.constant".into(), s.constante.clone(), None),
            ("keyword, keyword.control".into(), s.palabra_clave.clone(), None),
            ("keyword.operator".into(), s.operador.clone(), None),
            ("storage, storage.modifier".into(), s.almacenamiento.clone(), None),
            ("storage.type, entity.name.type, entity.name.class, support.type, support.class, entity.other.inherited-class".into(), s.tipo.clone(), None),
            ("entity.name.function, support.function, meta.function-call variable.function, variable.function".into(), s.funcion.clone(), None),
            ("variable, variable.other, variable.parameter".into(), s.variable.clone(), None),
            ("entity.name.tag, meta.tag.sgml".into(), s.etiqueta.clone(), None),
            ("entity.other.attribute-name".into(), s.atributo.clone(), None),
            ("support.type.property-name, meta.property-name, variable.other.member, variable.other.property, entity.name.tag.yaml, meta.mapping.key string".into(), s.propiedad.clone(), None),
            ("punctuation, meta.brace".into(), s.puntuacion.clone(), None),
            ("punctuation.definition.string".into(), s.cadena.clone(), None),
            ("punctuation.definition.comment".into(), s.comentario.clone(), None),
            ("variable.other.php, variable.other.readwrite, punctuation.definition.variable".into(), s.variable.clone(), None),
            ("markup.heading".into(), s.funcion.clone(), Some("bold".into())),
            ("markup.bold".into(), s.constante.clone(), Some("bold".into())),
            ("markup.italic".into(), s.palabra_clave.clone(), Some("italic".into())),
            ("invalid".into(), s.invalido.clone(), None),
        ];
        for r in &self.reglas_extra {
            v.push((r.scope.clone(), r.color.clone().unwrap_or_else(|| self.ui.texto.clone()), r.estilo.clone()));
        }
        v
    }

    /// Comprueba que todos los colores se pueden leer; devuelve la lista de claves erróneas.
    pub fn validar(&self) -> Vec<String> {
        let ui = serde_json::to_value(&self.ui).unwrap_or_default();
        let sx = serde_json::to_value(&self.sintaxis).unwrap_or_default();
        let mut malos = Vec::new();
        for (pre, v) in [("ui", ui), ("sintaxis", sx)] {
            if let Some(m) = v.as_object() {
                for (k, c) in m {
                    if parse_color(c.as_str().unwrap_or("")).is_none() {
                        malos.push(format!("{pre}.{k}"));
                    }
                }
            }
        }
        malos
    }
}

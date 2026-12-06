# Guía para crear temas de Tintero

Esta guía está sacada del código de Tintero (`src/theme.rs` y `src/gestor.rs`).

## Qué es un tema

Un tema es **un archivo `.json`** dentro de `datos\temas\`. Define dos grupos de colores:

- los de la **interfaz** (`"ui"`): fondo del editor, pestañas, barra lateral, barra de estado, terminal…
- los del **resaltado de sintaxis** (`"sintaxis"`): comentarios, cadenas, palabras clave…

Los temas **no llevan código**: son solo colores.

Para elegir un tema, usa «UI: Seleccionar tema» en la paleta (`Ctrl+Mayús+P`) o **Preferencias → Seleccionar tema…**. La lista muestra una vista previa al moverte por ella.

- **Integrados**: «Auto» (sigue el modo claro u oscuro de Windows), «Adaptativo», «Oscuro por defecto» y «Claro». No se pueden borrar.
- **De muestra**: «Sandbox» y «Medianoche» se crean como archivos la primera vez. Puedes editarlos o borrarlos.

Si guardas un tema mientras lo editas en Tintero, se recarga solo.

## Formato

```json
{
  "nombre": "Mi tema",
  "oscuro": true,
  "descripcion": "Tema de ejemplo",
  "ui": {
    "fondo_editor": "#1e2430",
    "texto": "#d8dee9",
    "cursor": "#ffb86c",
    "seleccion": "#3b4252"
  },
  "sintaxis": {
    "comentario": "#7b8496",
    "cadena": "#a3be8c",
    "palabra_clave": "#b48ead"
  },
  "reglas_extra": [
    { "scope": "markup.heading", "color": "#ffcc00", "estilo": "bold" }
  ]
}
```

| Campo | Obligatorio | Por defecto | Qué es |
|---|---|---|---|
| `nombre` | **sí** | — | Nombre que sale en el selector. Si instalas desde el gestor, también da nombre al archivo: `Mi tema` → `mi-tema.json`. |
| `oscuro` | no | `true` | `true` o `false`. Indica a los controles de la interfaz (botones, menús, casillas) si el tema es oscuro o claro. |
| `descripcion` | no | `""` | Se muestra en el gestor. |
| `ui` | no* | colores de Adaptativo (o de Claro si `oscuro` es `false`) | Colores de la interfaz (tabla de abajo). |
| `sintaxis` | no* | colores de Adaptativo (o de Claro si `oscuro` es `false`) | Colores del resaltado (tabla de abajo). |
| `reglas_extra` | no | `[]` | Reglas para scopes concretos de TextMate. |

\* Para que el gestor lo reconozca como tema, el archivo tiene que tener `nombre` y **al menos uno** de `ui` o `sintaxis`.

**Las claves que falten se completan solas:** con los colores del tema **Claro** si `"oscuro": false`, o con los del **Adaptativo** si el tema es oscuro. Por eso puedes crear un tema con solo dos o tres colores.

**Colores:** `"#rrggbb"`, o `"#rrggbbaa"` si quieres transparencia (por ejemplo `"#ffffff22"`). Si algún color no se puede leer, el gestor **rechaza el tema** e indica qué claves están mal.

### Colores de la interfaz (`"ui"`)

| Clave | Dónde se ve | Adaptativo |
|---|---|---|
| `fondo_editor` | Fondo del área de texto | `#303841` |
| `texto` | Texto normal | `#d8dee9` |
| `cursor` | Cursor | `#f9ae58` |
| `seleccion` | Fondo de la selección | `#4f5b66` |
| `borde_seleccion` | Borde de la selección | `#65737e` |
| `linea_actual` | Fondo de la línea del cursor | `#343d46` |
| `numeros` | Números de línea | `#65737e` |
| `numero_actual` | Número de la línea actual | `#d8dee9` |
| `fondo_numero_actual` | Fondo del número de la línea actual | `#3a434d` |
| `fondo_barra_lateral` | Barra lateral (CARPETAS) | `#2b323a` |
| `texto_barra_lateral` | Texto de la barra lateral | `#c0c5ce` |
| `fondo_pestanas` | Fondo de la barra de pestañas | `#262c33` |
| `pestana_activa` | Pestaña activa | `#303841` |
| `texto_pestana` | Texto de las pestañas | `#8f99a3` |
| `texto_pestana_activa` | Texto de la pestaña activa | `#e6eaf0` |
| `fondo_barra_estado` | Barra de estado | `#262c33` |
| `texto_barra_estado` | Texto de la barra de estado | `#a7adba` |
| `fondo_panel` | Paneles, paleta y diálogos | `#2b323a` |
| `borde` | Bordes y separadores | `#1f2429` |
| `acento` | Color de acento (marcas, elementos activos) | `#f9ae58` |
| `minimapa_vista` | Zona visible en el minimapa | `#ffffff22` |
| `guias_sangria` | Guías de sangría | `#3f4954` |
| `coincidencia` | Resultados de búsqueda y coincidencias | `#f9ae5855` |
| `git_modificado` | Punto de git: modificado o sin seguimiento | `#ec5f66` |
| `git_otro` | Punto de git: otros cambios | `#6699cc` |
| `fondo_terminal` | Fondo del terminal | `#262c33` |
| `texto_terminal` | Texto del terminal | `#d8dee9` |

### Colores de sintaxis (`"sintaxis"`)

Cada clave colorea un grupo de scopes de TextMate:

| Clave | Scopes de TextMate | Adaptativo |
|---|---|---|
| `comentario` | `comment` (en cursiva) | `#a7adba` |
| `cadena` | `string` | `#99c794` |
| `numero` | `constant.numeric` | `#f9ae58` |
| `constante` | `constant.language`, `constant.character`, `support.constant`… (y negrita de Markdown) | `#f97b58` |
| `palabra_clave` | `keyword`, `keyword.control` (y cursiva de Markdown) | `#c695c6` |
| `operador` | `keyword.operator` | `#f97b58` |
| `almacenamiento` | `storage`, `storage.modifier` | `#c695c6` |
| `tipo` | `storage.type`, `entity.name.type`, `entity.name.class`, `support.class`… | `#fac863` |
| `funcion` | `entity.name.function`, `support.function`, `variable.function` (y títulos de Markdown, en negrita) | `#5fb4b4` |
| `variable` | `variable`, `variable.parameter`, variables de PHP | `#d8dee9` |
| `etiqueta` | `entity.name.tag` (etiquetas HTML/XML) | `#ec5f66` |
| `atributo` | `entity.other.attribute-name` | `#c695c6` |
| `propiedad` | `support.type.property-name`, `variable.other.member`, claves YAML/JSON… | `#6699cc` |
| `puntuacion` | `punctuation`, `meta.brace` | `#5fb4b4` |
| `invalido` | `invalid` | `#ec5f66` |

### Reglas extra (`"reglas_extra"`)

Sirven para afinar scopes concretos. Se aplican **después** de las de `"sintaxis"`, así que tienen prioridad.

```json
"reglas_extra": [
  { "scope": "markup.heading", "color": "#ffcc00", "estilo": "bold" },
  { "scope": "comment.line.double-slash", "estilo": "italic underline" }
]
```

- `scope`: un selector de TextMate. Puedes poner varios separados por comas.
- `color`: opcional. Si falta, se usa `ui.texto`.
- `estilo`: opcional. Admite `bold`/`negrita`, `italic`/`cursiva` y `underline`/`subrayado`, que se pueden combinar.

## Instalar, ocultar y borrar temas

Se hace desde el **Gestor de temas y plugins** (Preferencias o Herramientas → «Gestor de temas y plugins…»):

- **Instalar**: elige el archivo `.json`, una carpeta con temas `.json` o un `.zip`. Un zip puede llevar temas y plugins juntos. El tema se valida y se guarda como `datos\temas\<nombre>.json`. Si ya había uno con el mismo nombre, lo sustituye.
- **Activo**: si desmarcas la casilla, el tema se oculta del selector. Se guarda en `ajustes.json` como `"temas_desactivados": ["Nombre"]`.
- **Usar**: aplica el tema. **Editar**: abre su JSON en una pestaña.
- **Eliminar**: pide confirmación y borra el archivo. Los temas integrados no se pueden borrar.

También puedes copiar el `.json` a `datos\temas\` a mano, o usar «Crear tema nuevo…», que crea una copia del tema actual para que la edites.

## Ejemplo completo

`ejemplos\tema-aurora.json` es un tema claro completo («Aurora»). Instálalo desde el gestor o ábrelo para usarlo como plantilla.

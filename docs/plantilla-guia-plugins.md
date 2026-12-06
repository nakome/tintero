# Guía para crear plugins de Tintero

Versión de Tintero: 1.1 · Lenguaje de los plugins: **Rhai 1.27**

Esta guía está sacada directamente del código de Tintero (`src/plugins.rs`, `src/gestor.rs` y `src/ui/comandos.rs`). Todo lo que aparece aquí existe y está probado. Lo que no aparece, no existe. Cuando algo no se puede hacer, la guía lo dice.

## Resumen rápido

- **¿Tiene Tintero una API para plugins?** Sí. El editor añade a Rhai funciones para:
    - Leer el documento: texto, selecciones, lenguaje, nombre del archivo, fecha y hora, y la posición del cursor (`linea`, `columna`, `posicion`).
    - Cambiar el documento: `reemplazar_seleccion`, `reemplazar_selecciones`, `reemplazar_texto`, `insertar`.
    - Mover el cursor y crear selecciones: `ir_a`, `seleccionar`, `anadir_cursor`.
    - Mostrar un mensaje, registrar comandos y, si lo necesitas, pedir un texto o una opción al usuario (`pedir_texto`, `elegir`).
    - Guardar un estado pequeño y persistente por plugin (`estado_leer`, `estado_escribir`, `estado_borrar`, `estado_claves`).

    Para depurar tienes además `print` y `debug`.
- Además puedes usar toda la biblioteca estándar de Rhai: cadenas, listas, mapas, matemáticas, funciones anónimas, `switch`, etc.
- **¿Cómo se usa un plugin?** Cada plugin puede añadir **comandos**. Aparecen en la paleta (`Ctrl+Mayús+P`) como «Plugin: …» y en el menú **Herramientas → Plugins**. Al elegir uno, Tintero llama a una función de tu script.
- **¿Hay eventos o ganchos?** **Sí**, en Tintero 1.1: `al_abrir`, `antes_de_guardar`, `al_guardar`, `al_cambiar_pestaña` y `al_cambiar_lenguaje`. Se declaran en `plugin.json` (`eventos`) o, si no hay declaración, Tintero llama a una función con ese nombre si existe en el script. No hay evento «al escribir» ni temporizadores.
- **¿Se pueden asignar atajos de teclado a un plugin?** **Sí.** Cada comando puede llevar un `atajo` en `plugin.json` (o al registrarlo con `registrar_comando`). El usuario puede cambiarlo en `datos\ajustes.json`, en `atajos_plugins`. Si el atajo choca con uno integrado, gana el integrado. Los atajos `Ctrl+Alt+letra` se ignoran por defecto porque en teclados españoles `Ctrl+Alt` es AltGr (impediría escribir `@`, `#`, `[`, `]`…), salvo que el usuario los ponga explícitamente en `atajos_plugins`.
- **¿Qué no puede hacer un plugin?** No puede leer ni escribir archivos por su cuenta, no tiene acceso a internet ni a la red y no puede ejecutar programas. Tampoco puede abrir o cerrar pestañas, cambiar el tema, tocar el terminal o rediseñar la interfaz. Solo ve el documento activo. El estado persistente es un almacén de clave/valor limitado, no un acceso al disco.

---

## 1. ¿Qué es Rhai?

[Rhai](https://rhai.rs/book/) es un lenguaje de scripts pequeño, pensado para ir dentro de programas escritos en Rust. Se parece a JavaScript y a Rust:

```rust
// variables
let nombre = "mundo";
let n = 3;

// funciones
fn saludo(quien) {
    "Hola, " + quien
}

// condiciones y bucles
if n > 2 { print("grande"); } else { print("pequeño"); }
for i in 0..n { print(i); }        // 0, 1, 2

// cadenas con plantilla (comillas invertidas)
let t = `Hay ${n} elementos`;

// listas y mapas
let lista = [1, 2, 3];
lista.push(4);
let mapa = #{ uno: 1, dos: 2 };
```

Es un lenguaje dinámico: no hace falta declarar tipos. No necesitas instalar nada, porque Rhai va dentro de `Tintero.exe`.

Algunas cosas de Rhai que conviene saber (comprobadas en Tintero):

| Código | Resultado | Nota |
|---|---|---|
| `let a = " a "; a.trim();` | `a` pasa a valer `"a"` | `trim()` **cambia la variable** y no devuelve nada. |
| `let b = "aXa"; b.replace("X", "-");` | `b` pasa a valer `"a-a"` | `replace()` también cambia la variable. |
| `"hola".sub_string(1, 2)` | `"ol"` | Los argumentos son (inicio, **longitud**), en caracteres. |
| `"hola".index_of("z")` | `-1` | Devuelve -1 si no lo encuentra. |
| `"ñandú".len()` | `5` | Cuenta caracteres, no bytes. |
| `7 / 2` | `3` | Entre enteros, la división es entera. |
| `"a,b".split(",")` | `["a", "b"]` | |
| `"Hola".to_upper()` | `"HOLA"` | `to_upper()` y `to_lower()` devuelven una cadena nueva. |
| `parse_int("42") + 1` | `43` | Con un texto que no es un número da error. Compruébalo antes. |

---

## 2. Dónde viven los plugins y cómo es su carpeta

Los plugins están en la carpeta de datos de Tintero:

```
Tintero\
├── Tintero.exe
└── datos\
    ├── ajustes.json            ← aquí se guarda qué plugins están desactivados
    └── plugins\
        ├── LEEME-plugins.txt
        ├── mayusculas\         ← un plugin = una carpeta
        │   ├── plugin.json     ← el manifiesto (obligatorio)
        │   └── plugin.rhai     ← el código
        └── mi-plugin\
            ├── plugin.json
            └── plugin.rhai
```

- Si existe la variable de entorno `TINTERO_DATOS`, se usa esa carpeta en lugar de `datos\`.
- El **identificador** del plugin es el nombre de su carpeta, por ejemplo `mayusculas`. Es lo que se guarda en `ajustes.json` al desactivarlo.
- Las carpetas que empiezan por punto, como `.instalando-…`, se ignoran.
- Un plugin puede tener más archivos, pero **el script solo puede ser uno**. Rhai no puede incluir ni importar otros archivos (lo explica la sección 8).

### Un plugin en un .zip

Para compartir un plugin, comprime **su carpeta**, de forma que la carpeta quede dentro del zip:

```
comentar-bloque.zip
└── comentar-bloque/
    ├── plugin.json
    └── plugin.rhai
```

Un mismo zip puede llevar **varios plugins** (una carpeta para cada uno) y también **temas** (archivos `.json` sueltos). El gestor lo instala todo de una vez.

---

## 3. El manifiesto `plugin.json`, campo a campo

```json
{
  "nombre": "Comentar bloque",
  "descripcion": "Pone o quita un comentario de bloque en cada selección.",
  "version": "1.0",
  "autor": "Tu nombre",
  "script": "plugin.rhai",
  "comandos": [
    { "titulo": "Comentar/descomentar bloque", "funcion": "alternar", "modo": "por_seleccion", "atajo": "Ctrl+Mayús+J" }
  ],
  "eventos": {
    "antes_de_guardar": "antes_de_guardar"
  }
}
```

`atajo` y `eventos` son opcionales. El ejemplo de arriba los incluye para que se vea la forma; un plugin puede no llevar ninguno de los dos.

| Campo | Tipo | ¿Obligatorio? | Por defecto | Para qué sirve |
|---|---|---|---|---|
| `nombre` | texto | **sí** | — | Nombre que se ve en el gestor, en el menú Herramientas → Plugins y en la paleta, a la derecha de cada comando. |
| `descripcion` | texto | no | `""` | Se muestra en el gestor. |
| `version` | texto | no | `""` | Se muestra en el gestor y en el registro de plugins. |
| `autor` | texto | no | `""` | Se muestra en el gestor. |
| `script` | texto | no | `"plugin.rhai"` | Archivo con el código, **relativo a la carpeta del plugin**. Si es una ruta absoluta o lleva `..`, el plugin no se carga. |
| `comandos` | lista | no | `[]` | Los comandos del plugin (ver abajo). También se pueden añadir desde el código con `registrar_comando`. |
| `eventos` | objeto | no | `{}` | Ganchos del plugin (sección 6). Claves: `al_abrir`, `antes_de_guardar`, `al_guardar`, `al_cambiar_pestaña` (también se acepta `al_cambiar_pestana`) y `al_cambiar_lenguaje`. El valor es el nombre de la función a llamar. |

Cada elemento de `comandos`:

| Campo | Tipo | ¿Obligatorio? | Por defecto | Para qué sirve |
|---|---|---|---|---|
| `titulo` | texto | **sí** | — | Texto del comando. En la paleta sale como «Plugin: *titulo*». |
| `funcion` | texto | **sí** | — | Nombre de la función de Rhai que se ejecuta. **No lleva argumentos.** |
| `modo` | texto | no | `"una_vez"` | `"una_vez"`: se llama a la función **una vez**. `"por_seleccion"`: se llama **una vez por cada selección** (multicursor). Cualquier otro valor cuenta como `"una_vez"`. |
| `atajo` | texto | no | — | Atajo sugerido, por ejemplo `"Ctrl+Mayús+J"`. El usuario puede cambiarlo (sección 7). |

Ten en cuenta:

- Los campos que Tintero no conoce se ignoran.
- El archivo puede llevar BOM UTF-8.
- **Al cargar no se comprueba que `funcion` exista.** Si te equivocas en el nombre, lo verás al usar el comando: «función no encontrada: …».
- Si `plugin.json` no es un JSON válido, el plugin no se carga y el error aparece en la barra de estado y en el registro de plugins.

---

## 4. Cómo se ejecuta un plugin

1. **Al cargar el plugin**, Tintero compila el script y ejecuta **una vez** el código de nivel superior (el que está fuera de las funciones). Esto pasa al arrancar Tintero, al guardar un archivo del plugin y con «Plugins: Recargar». Ese código sirve sobre todo para llamar a `registrar_comando(...)`. Tiene los mismos límites de la sandbox: si tarda demasiado o falla, el plugin no se carga.
2. **Al elegir un comando**, Tintero prepara una «foto» del documento activo:
    - el texto completo
    - el texto de cada selección
    - el lenguaje
    - el nombre del archivo
    - la línea y la columna del cursor principal (empiezan en 1) y la posición en caracteres (empieza en 0)

    Después llama a la función del comando, sin argumentos. Si el script llama a `pedir_texto` o `elegir` y aún no hay respuesta, Tintero muestra el diálogo, interrumpe la función y, cuando el usuario responde, **vuelve a ejecutarla desde el principio** con las respuestas ya dadas. Por eso esas llamadas deben ir en el mismo orden cada vez.
3. Lo que la función pide con `reemplazar_…`, `insertar`, `ir_a`, `seleccionar`, `anadir_cursor` o `mensaje` **no se aplica en el momento**. Se apunta y Tintero lo aplica **cuando la función termina**, todo junto, como **un solo paso de deshacer** (`Ctrl+Z`).
4. Si la función **falla**, **no se cambia nada** en el documento. Esto incluye superar un límite o usar `throw`, y también un fallo en cualquiera de las selecciones en modo `por_seleccion`. El error aparece en la barra de estado como «Plugin detenido: …».

**Las variables de Rhai no se conservan entre una ejecución y la siguiente**, y en Rhai **las funciones no ven las variables ni las constantes de nivel superior**: `let X = 5; fn f() { X }` da «Variable not found: X». Si necesitas un valor fijo, escribe una función que lo devuelva, por ejemplo `fn prefijo() { "// " }`. Para recordar algo de una vez para otra (una nota, un recuento, una preferencia del plugin) usa el estado persistente de la sección 5.6: se guarda en `datos\plugins_estado\<id>.json` y sobrevive al cerrar Tintero.

**Recarga automática.** Si editas `plugin.json` o el script dentro de `datos\plugins\` y guardas, Tintero recarga los plugins solo. En la barra de estado verás «Plugins recargados» o «Plugins recargados con errores: …».

---

## 5. Referencia completa de la API

Estas son **todas** las funciones que Tintero añade a Rhai (además de `print` y `debug`, que escriben en el registro). No hay más.

### 5.1 Leer el documento

#### `seleccion() -> String`
Devuelve el texto de la selección.
- En modo `"una_vez"`, es la **selección principal**.
- En modo `"por_seleccion"`, es la selección que se está procesando en esa llamada.
- Si solo hay un cursor sin texto seleccionado, devuelve `""`.

```rust
fn f() {
    if seleccion() == "" { mensaje("Selecciona algo primero"); return; }
    reemplazar_seleccion(seleccion().to_upper());
}
```

#### `selecciones() -> Array`
Lista con el texto de **todas** las selecciones, **en el orden en que aparecen en el documento**. Siempre tiene al menos un elemento. Los cursores sin texto seleccionado salen como `""`.

```rust
fn f() {
    let n = selecciones().len();
    mensaje(`Hay ${n} cursores`);
}
```

#### `texto() -> String`
Todo el texto del documento. Los saltos de línea siempre llegan como `"\n"`, aunque el archivo use CRLF en disco. Tintero los vuelve a convertir al guardar.

```rust
fn f() { mensaje(`El archivo tiene ${texto().split("\n").len()} líneas`); }
```

#### `lenguaje() -> String`
Nombre de la sintaxis del documento, el mismo que ves en la barra de estado. Por ejemplo `"PHP"`, `"Rust"`, `"CSS"`, `"HTML"`, `"JavaScript"`, `"Python"`, `"Markdown"`, `"JSON"` o `"Plain Text"`. En el apéndice A tienes los nombres más habituales.

```rust
fn f() { if lenguaje() == "PHP" { insertar("<?php echo $x; ?>"); } else { insertar("x"); } }
```

#### `nombre_archivo() -> String`
Nombre del archivo **sin la carpeta**, por ejemplo `"index.php"`. Si el documento aún no se ha guardado, devuelve `""`. **No hay forma de saber la ruta completa ni de leer otros archivos.**

```rust
fn f() { let n = nombre_archivo(); insertar(if n == "" { "(sin guardar)" } else { n }); }
```

#### `fecha() -> String` y `hora() -> String`
Fecha actual `"AAAA-MM-DD"` y hora actual `"HH:MM"`, en la hora local del equipo.

```rust
fn f() { insertar(fecha() + " " + hora()); }   // 2026-11-23 10:15
```

#### `linea() -> Integer` y `columna() -> Integer`
Línea y columna del **cursor principal**. Las dos empiezan en **1**: la primera línea es 1 y el primer carácter de la línea es la columna 1. Si hay varias selecciones, se usa la principal.

```rust
fn f() { mensaje(`Estás en ${linea()}:${columna()}`); }
```

#### `posicion() -> Integer`
Posición del cursor principal en caracteres desde el principio del documento, empezando en **0**. Es la misma cuenta que usa el editor por dentro (el carácter de después de `\n` es el primero de la línea siguiente).

```rust
fn f() { mensaje(`Carácter ${posicion()} de ${texto().len()}`); }
```

### 5.2 Cambiar el documento

#### `reemplazar_seleccion(t: String)`
Cambia el texto de la selección por `t`.
- En modo `"una_vez"`, cambia solo la **selección principal**.
- En `"por_seleccion"`, cambia la selección de esa llamada.

Al terminar, el texto nuevo **queda seleccionado**, así que puedes aplicar otro comando encima.

```rust
fn f() { reemplazar_seleccion("«" + seleccion() + "»"); }
```

#### `reemplazar_selecciones(lista: Array)`
Cambia **cada** selección por el elemento de la lista que está en su misma posición: el elemento 0 va a la primera selección del documento, el 1 a la segunda, y así. Los valores que no son texto se convierten con `to_string()`, de modo que `[1, true]` da `"1"` y `"true"`.
- Si la lista es **más corta** que el número de selecciones, las que sobran no se tocan.
- Si es **más larga**, los elementos de más se ignoran.
- En modo `"por_seleccion"` solo se usa el elemento 0.

```rust
fn f() {
    let out = [];
    for (s, i) in selecciones() { out.push(`${i + 1}. ${s}`); }
    reemplazar_selecciones(out);
}
```

#### `reemplazar_texto(t: String)`
Cambia **todo el documento** por `t`. Las selecciones se pierden y queda un cursor en la posición que tenía el cursor principal, o al final si el texto nuevo es más corto. Si `t` es igual al texto actual, no se hace nada.

```rust
fn f() { reemplazar_texto(texto().to_upper()); }
```

#### `insertar(t: String)`
Escribe `t` **en cada cursor**. Si hay texto seleccionado, lo sustituye, igual que al teclear. El cursor queda detrás del texto insertado.
- En `"una_vez"` escribe en **todos** los cursores.
- En `"por_seleccion"`, solo en el de esa llamada.

```rust
fn f() { insertar(fecha()); }
```

#### ¿Qué pasa si llamo a varias?
Cada función guarda **un solo valor**. Si la llamas dos veces, **se queda la última**. Al terminar, Tintero aplica **una sola** de las cuatro, con esta prioridad:

1. `reemplazar_texto` (si se llamó, se ignoran las otras tres)
2. `reemplazar_selecciones`
3. `reemplazar_seleccion`
4. `insertar`

Por ejemplo, `reemplazar_seleccion("S"); insertar("I");` aplica solo `"S"`.

Si también llamas a `ir_a`, `seleccionar` o `anadir_cursor`, Tintero aplica primero el cambio de texto y después la nueva posición del cursor.

Desde un plugin **no se puede** cambiar otro documento que no sea el activo, ni quitar selecciones una a una (sí puedes dejar una sola con `ir_a` o `seleccionar`).

#### `ir_a(linea, columna)`
Coloca el cursor principal en esa línea y columna (las dos empiezan en 1) y deja una sola selección. Si la línea o la columna se salen del documento, Tintero las ajusta al final de la línea o del archivo.

```rust
fn f() { ir_a(1, 1); }
```

#### `seleccionar(linea1, col1, linea2, col2)`
Deja una sola selección desde `(linea1, col1)` hasta `(linea2, col2)`, las dos en base 1. El cursor (la cabeza) queda en el segundo punto.

```rust
fn f() { seleccionar(1, 1, 1, 5); }   // los 4 primeros caracteres de la línea 1
```

#### `anadir_cursor(linea, columna)`
Añade un cursor más, sin quitar los que ya hay. Puedes llamarla varias veces. Si también llamas a `ir_a` o `seleccionar`, primero se aplica esa selección única y después se añaden los cursores extra.

```rust
fn f() {
    ir_a(1, 1);
    anadir_cursor(2, 1);
}
```

### 5.3 Mensajes y comandos

#### `mensaje(t: String)`
Muestra `t` en la barra de estado cuando el comando termina. Si la llamas varias veces, se ve la última.

```rust
fn f() { mensaje("¡Hecho!"); }
```

#### `registrar_comando(titulo: String, funcion: String)`
Añade un comando, igual que si estuviera en `"comandos"` de `plugin.json`, pero desde el código. **Solo sirve en el código de nivel superior**, que se ejecuta al cargar el plugin. Dentro de un comando no tiene efecto. Los comandos registrados así siempre usan el modo `"una_vez"`.

```rust
registrar_comando("Insertar hora (HH:MM)", "solo_hora");
fn solo_hora() { insertar(hora()); }
```

Hay una segunda forma con atajo: `registrar_comando(titulo, funcion, atajo)`. Si `atajo` es `""`, queda sin atajo.

```rust
registrar_comando("Insertar hora (HH:MM)", "solo_hora", "Ctrl+Mayús+H");
fn solo_hora() { insertar(hora()); }
```

#### `pedir_texto(titulo, etiqueta, valor) -> String`
Abre un cuadro de diálogo con un campo de texto. `titulo` es el de la ventana, `etiqueta` la del campo y `valor` el texto inicial. La función **parece** que se queda esperando, pero por dentro Tintero interrumpe el script, muestra el diálogo y, cuando el usuario acepta o cancela, **vuelve a ejecutar el comando desde el principio** y esta llamada ya devuelve lo escrito (o `""` si cancela). Por eso no debes hacer cambios en el documento *antes* de pedir el texto: se perderían al reiniciar la función. Si pides varias cosas, llama a `pedir_texto` / `elegir` siempre en el mismo orden.

```rust
fn preguntar() {
    let n = pedir_texto("Nombre", "¿Cómo te llamas?", "");
    if n == "" { return; }
    insertar(n);
}
```

#### `elegir(titulo, opciones) -> String`
Abre una lista para que el usuario elija una opción. `opciones` es una lista de textos. Devuelve el texto de la opción elegida, o `""` si cancela. El mecanismo es el mismo que el de `pedir_texto`: el script se reinicia con la respuesta ya dada. Si la lista está vacía, la función falla con «elegir: la lista está vacía».

```rust
fn listar() {
    let cual = elegir("Elige", ["uno", "dos", "tres"]);
    if cual == "" { return; }
    insertar(cual);
}
```

Estas dos funciones están pensadas para **comandos**. En un gancho (`antes_de_guardar`, `al_guardar`…) el editor no espera a que el usuario responda antes de seguir (por ejemplo, el guardado no se pausa), así que no es un buen sitio para pedir datos.

### 5.4 Depuración

#### `print(x)` y `debug(x)`
Escriben `x` en el **Registro de plugins** (**Herramientas → Plugins → Registro de plugins**, o «Plugins: Ver registro» en la paleta). Cada línea va precedida del identificador del plugin, por ejemplo `[limpiar-espacios] …`. `print` acepta cualquier valor: listas y mapas se muestran con su contenido.

```rust
fn f() { print(selecciones()); }   // [mi-plugin] ["hola", ""]
```

### 5.5 Estado persistente

Cada plugin tiene un almacén pequeño de clave/valor, independiente de los demás, que se guarda en `datos\plugins_estado\<id>.json`. El `<id>` es el nombre de la carpeta del plugin. Las claves y los valores son texto. Esto no es acceso al disco: no puedes elegir la ruta ni leer otros archivos.

| Función | Qué hace |
|---|---|
| `estado_leer(clave)` | Devuelve el valor, o `""` si no existe. |
| `estado_escribir(clave, valor)` | Guarda el valor. Si se supera un límite, la función falla y el comando no aplica cambios. |
| `estado_borrar(clave)` | Quita la clave (no pasa nada si no existía). |
| `estado_claves()` | Lista con todas las claves, en orden. |

Límites del estado (además de los de la sandbox):

| Límite | Valor |
|---|---|
| Tamaño total del almacén | 64 KiB |
| Número de claves | 256 |
| Tamaño de un valor | 4096 bytes |
| Longitud de una clave | 256 caracteres |

```rust
fn f() {
    let n = parse_int(if estado_leer("veces") == "" { "0" } else { estado_leer("veces") });
    estado_escribir("veces", `${n + 1}`);
    mensaje(`Este comando se ha usado ${n + 1} veces`);
}
```

### 5.6 Tabla resumen

| Función | Devuelve | Qué hace |
|---|---|---|
| `seleccion()` | texto | Texto de la selección principal, o de la actual en `por_seleccion` |
| `selecciones()` | lista | Texto de todas las selecciones, en orden |
| `texto()` | texto | Todo el documento (saltos `\n`) |
| `lenguaje()` | texto | Nombre de la sintaxis (`"PHP"`, `"Rust"`…) |
| `nombre_archivo()` | texto | Nombre del archivo sin ruta (`""` si no está guardado) |
| `fecha()` | texto | `"AAAA-MM-DD"` (hora local) |
| `hora()` | texto | `"HH:MM"` (hora local) |
| `linea()` | entero | Línea del cursor principal (empieza en 1) |
| `columna()` | entero | Columna del cursor principal (empieza en 1) |
| `posicion()` | entero | Posición en caracteres desde el inicio (empieza en 0) |
| `reemplazar_seleccion(t)` | — | Cambia la selección principal o la actual |
| `reemplazar_selecciones(lista)` | — | Cambia cada selección por su elemento |
| `reemplazar_texto(t)` | — | Cambia todo el documento |
| `insertar(t)` | — | Escribe en cada cursor |
| `ir_a(linea, columna)` | — | Deja un cursor en esa posición (base 1) |
| `seleccionar(l1, c1, l2, c2)` | — | Deja una selección (base 1) |
| `anadir_cursor(linea, columna)` | — | Añade un cursor más |
| `mensaje(t)` | — | Texto en la barra de estado |
| `registrar_comando(titulo, funcion)` | — | Añade un comando (solo al cargar) |
| `registrar_comando(titulo, funcion, atajo)` | — | Igual, con atajo sugerido |
| `pedir_texto(titulo, etiqueta, valor)` | texto | Pide un texto al usuario (reinicia el comando) |
| `elegir(titulo, opciones)` | texto | Pide una opción de una lista (reinicia el comando) |
| `estado_leer(clave)` | texto | Valor guardado, o `""` |
| `estado_escribir(clave, valor)` | — | Guarda un valor (con límites) |
| `estado_borrar(clave)` | — | Quita una clave |
| `estado_claves()` | lista | Todas las claves |
| `print(x)` / `debug(x)` | — | Escribe en el Registro de plugins |

Rhai también incluye `timestamp()` para medir tiempos (`let t = timestamp(); … t.elapsed`), y el resto de su biblioteca estándar: https://rhai.rs/book/

---

## 6. Eventos y ganchos

En Tintero 1.1 un plugin puede reaccionar a unos cuantos momentos del editor, además de a sus comandos. Se declaran en `plugin.json`:

```json
"eventos": {
  "al_abrir": "al_abrir",
  "antes_de_guardar": "antes_de_guardar",
  "al_guardar": "al_guardar",
  "al_cambiar_pestaña": "al_cambiar_pestaña",
  "al_cambiar_lenguaje": "al_cambiar_lenguaje"
}
```

El valor es el nombre de la función. Si omites un evento en el manifiesto pero el script define una función con el nombre reservado (`al_abrir`, `antes_de_guardar`, `al_guardar`, `al_cambiar_pestaña` o `al_cambiar_lenguaje`), Tintero también la llama. También se acepta la clave `al_cambiar_pestana` (sin ñ).

| Evento | Cuándo se llama | ¿Puede cambiar el texto? |
|---|---|---|
| `al_abrir` | Después de abrir un archivo del disco (no al restaurar la sesión ni al crear un documento nuevo en memoria). | Sí |
| `antes_de_guardar` | Justo antes de escribir el archivo, después de los ajustes «formatear / recortar espacios / salto final al guardar». | Sí. Si la función **falla**, **se cancela el guardado** y se avisa en la barra de estado. |
| `al_guardar` | Después de un guardado correcto. | No: un `reemplazar_texto` o un `insertar` se ignoran. Sí puede dejar un mensaje o actualizar el estado. |
| `al_cambiar_pestaña` | Al pasar a otra pestaña, a partir del segundo cambio (no se dispara al arrancar). | No el texto (igual que `al_guardar`). |
| `al_cambiar_lenguaje` | Cuando cambia la sintaxis del documento activo (menú de la barra de estado o un comando de asociación). No se dispara la primera vez que Tintero ve el documento. | No el texto. |

No existen `al_escribir`, temporizadores ni ganchos al pulsar una tecla. Los cambios de texto de un gancho, igual que los de un comando, se deshacen con un solo `Ctrl+Z`.

Los ajustes de Tintero en `ajustes.json` siguen estando, y se aplican **antes** de `antes_de_guardar`:

- `"formatear_al_guardar": true`
- `"recortar_espacios_al_guardar": true`
- `"salto_final_al_guardar": true`

---

## 7. Dónde aparecen los comandos (y los atajos)

- **Paleta de comandos** (`Ctrl+Mayús+P` o `F1`): «Plugin: *titulo*», con el nombre del plugin a la derecha. La búsqueda es difusa: con escribir unas letras del título, por ejemplo `plcab`, suele bastar. Si el comando tiene atajo, aparece al lado.
- **Menú Herramientas → Plugins → *nombre del plugin* → *comando***.

**Atajos de teclado.** Un comando puede llevar `"atajo"` en `plugin.json`, o registrarse con `registrar_comando(titulo, funcion, atajo)`. El formato acepta español e inglés, por ejemplo `Ctrl+Mayús+N`, `Ctrl+Shift+N`, `Ctrl+K, Ctrl+0` (acordes de dos pulsaciones) o `Ctrl+Espacio`.

El usuario puede **cambiar o quitar** el atajo en `datos\ajustes.json`, en el objeto `atajos_plugins`. La clave es `"id_del_plugin.funcion"`, el valor es el atajo (o `""` para dejarlo sin tecla):

```json
"atajos_plugins": {
  "notas-de-archivo.editar_nota": "Ctrl+Mayús+N",
  "ir-a-simbolo.ir_a_simbolo": ""
}
```

Reglas de conflicto:

- Si el atajo coincide con uno **integrado** de Tintero, **gana el integrado**. El de plugin se ignora y queda un aviso en el registro de plugins.
- Si el atajo es `Ctrl+Alt` más una letra u otra tecla que no sea una flecha, en teclados españoles es **AltGr** (sirve para escribir `@`, `#`, `[`, `]`, `{`, `}`…). Tintero lo **ignora por defecto** y lo avisa, para no romper la escritura. Solo se acepta si el usuario lo pone de forma explícita en `atajos_plugins`.
- `Ctrl+Alt+↑` y `Ctrl+Alt+↓` son atajos integrados (añadir cursor) y no se consideran AltGr.

Los atajos del propio editor siguen siendo fijos; lo configurable son los de los plugins.

---

## 8. La sandbox: qué puede y qué no puede hacer un plugin

### Puede

- Leer el texto del documento activo, sus selecciones, su lenguaje y el nombre del archivo.
- Leer la fecha y la hora.
- Hacer cálculos y procesar texto con todo Rhai: cadenas, listas, mapas, números, funciones anónimas, `Fn`/`call`, `switch`, bucles…
- Devolver **un** cambio para el documento activo (sección 5.2), un mensaje para la barra de estado y líneas para el registro.
- Añadir comandos a la paleta y al menú.

### No puede

| Qué | Por qué |
|---|---|
| Leer o escribir archivos | Rhai no trae funciones de archivos y Tintero no añade ninguna; `open(...)` da «función no encontrada». |
| Acceder a internet o a la red | No hay ninguna función de red. |
| Ejecutar programas o comandos del sistema | No hay ninguna función para hacerlo; tampoco puede usar el terminal de Tintero. |
| `import` de módulos u otros scripts | Tintero desactiva la carga de módulos: «los plugins no pueden importar módulos (…)». |
| `eval` | Está desactivado: «reserved keyword 'eval' is disabled». |
| Tocar la interfaz | No hay funciones para abrir o cerrar pestañas, cambiar de grupo, tema o disposición, ni usar el terminal. Sí puede mostrar un cuadro de texto o una lista con `pedir_texto` y `elegir` (sección 5.3). |
| Ver otros documentos abiertos | Solo ve el documento activo. |
| Leer o escribir rutas del disco | El estado persistente (sección 5.5) es un almacén de clave/valor con límites, no un acceso a archivos. |

### Límites

Si un plugin supera un límite, **se detiene**, el documento **no cambia** y el editor **no se queda colgado**. Los límites se aplican igual al cargar el plugin y en cada comando.

| Límite | Valor | Mensaje |
|---|---|---|
| Operaciones por ejecución | 20 000 000 | «demasiadas operaciones (posible bucle infinito); se ha detenido» |
| Tiempo por ejecución | 2 segundos | «tiempo agotado; se ha detenido» |
| Tamaño de una cadena | 32 MiB | «datos demasiado grandes (Length of string)» |
| Elementos de una lista o un mapa | 1 000 000 | «datos demasiado grandes (…)» |
| Llamadas anidadas (recursión) | 64 | «demasiadas llamadas anidadas» |
| Profundidad de expresiones | 128 (64 dentro de funciones) | error de sintaxis al cargar |

Gana el primer límite que se alcance. Un `loop {}` vacío suele cortarse por operaciones. Un bucle que va llenando una lista puede cortarse antes por tiempo.

El estado persistente tiene sus propios límites (64 KiB en total, 256 claves, 4096 bytes por valor), descritos en la sección 5.5. Si se superan, la función falla y el documento no cambia.

---

## 9. Instalar, activar, desactivar y borrar plugins

Todo esto se hace desde el **Gestor de temas y plugins**. Puedes abrirlo de tres formas:

- **Herramientas → Gestor de temas y plugins…**
- **Preferencias → Gestor de temas y plugins…**
- En la paleta, «Gestor de temas y plugins»

### Instalar

- **«Instalar desde carpeta…»**: elige la carpeta del plugin, la que tiene `plugin.json`. También puedes elegir una carpeta que contenga varias carpetas de plugin y temas `.json`.
- **«Instalar desde .zip / .json…»**: elige el `.zip`. También funciona eligiendo directamente el `plugin.json` de una carpeta.
- **«o pega una ruta:»**: escribe o pega la ruta de la carpeta o del zip y pulsa **Instalar**.

En la paleta tienes los mismos comandos: «Gestor: Instalar tema o plugin desde carpeta…» y «Gestor: Instalar tema o plugin desde archivo (.json/.zip)…».

Antes de copiar nada, el gestor **comprueba** el plugin:

- `plugin.json` tiene que ser válido y el script tiene que estar dentro de la carpeta.
- En los zip se rechazan las rutas absolutas, las rutas con `..` o con unidad (`C:`) y los enlaces simbólicos. Si aparece una sola, **no se instala nada**.
- Máximo **20 MB** descomprimidos y **500 archivos**. En las carpetas, como mucho 4 niveles de subcarpetas; los enlaces se saltan.
- El plugin se copia primero a una carpeta temporal, `datos\plugins\.instalando-…`, y **se carga en la sandbox**. Si tiene un error de sintaxis, falla al cargar o supera un límite, se borra y **no se instala**. El gestor te enseña el error.

Más detalles:

- La carpeta de destino es `datos\plugins\<nombre-de-la-carpeta>`, en minúsculas, sin tildes y con guiones. Si el zip no tiene carpeta, se usa el nombre del zip.
- **Instalar otra vez un plugin con el mismo identificador lo sustituye.** Sirve para actualizarlo.
- Un plugin recién instalado queda **activo**.

También puedes instalar a mano: copia la carpeta del plugin dentro de `datos\plugins\` y usa «Plugins: Recargar».

### Activar y desactivar

En el gestor, cada plugin tiene la casilla **Activo**. Los desactivados no se cargan ni aparecen en la paleta o el menú, pero su carpeta sigue ahí. El estado se guarda en `datos\ajustes.json`:

```json
"plugins_desactivados": ["mayusculas", "ordenar-lineas"]
```

### Ver el código

El botón **Abrir** del gestor abre el script del plugin en una pestaña. Al guardar los cambios, el plugin se recarga.

### Borrar

El botón **Eliminar** pide confirmación («¿Eliminar el plugin «…»? Se borrará su carpeta de datos/plugins.») y después borra la carpeta del plugin. Solo se pueden borrar carpetas que estén dentro de `datos\plugins\`. **No se puede deshacer.**

---

## 10. Crear un plugin paso a paso

1. **Herramientas → Plugins → Crear plugin nuevo…** (o «Plugins: Crear plugin nuevo…» en la paleta).
2. Escribe el nombre de la carpeta, por ejemplo `mi-plugin`. Tintero crea `datos\plugins\mi-plugin\` con un `plugin.json` y un `plugin.rhai` de ejemplo, y abre el script.
3. Edita el código y guarda con `Ctrl+S`. El plugin se recarga solo.
4. Pruébalo: `Ctrl+Mayús+P`, escribe «Plugin:» y elige tu comando.
5. Si algo falla, mira la barra de estado y el **Registro de plugins** (sección 11).
6. Para compartirlo, comprime la carpeta `mi-plugin` en un `.zip`.

El script de ejemplo que crea Tintero:

```rust
// Este comando se ejecuta una vez por cada selección.
fn saludar() {
    let s = seleccion();
    if s == "" {
        insertar("¡Hola desde mi plugin!");
    } else {
        reemplazar_seleccion("«" + s + "»");
    }
}
```

---

## 11. Depuración y errores

- **Registro de plugins** (Herramientas → Plugins → Registro de plugins): enseña la carpeta de plugins, los plugins cargados con su versión y número de comandos, los errores de carga, lo que han escrito `print` y `debug`, y los errores al ejecutar.
- **Barra de estado**: al cargar, «Plugins recargados con errores: …»; al ejecutar, «Plugin detenido: *nombre* → *función*: *error*».
- **Lanzar tu propio error**: `throw "mensaje";` detiene el comando sin cambiar nada y enseña «Runtime error: mensaje (line …, position …)».

Errores reales que puedes ver:

| Mensaje | Causa |
|---|---|
| `Mi plugin: error de sintaxis: …` | El script no compila; se indica la línea y la posición. |
| `función no encontrada: nombre` | El campo `funcion` del manifiesto no coincide con ninguna función del script, o llamas a una función que no existe (p. ej. `open`). |
| `Variable not found: X (line …)` | Usas dentro de una función una variable de nivel superior (sección 4). |
| `Error parsing integer number 'x': …` | `parse_int` con un texto que no es un número. |
| `los plugins no pueden importar módulos (…)` | Has usado `import`. |
| `reserved keyword 'eval' is disabled` | Has usado `eval`. |
| `demasiadas operaciones…` / `tiempo agotado…` / `datos demasiado grandes…` / `demasiadas llamadas anidadas` | Se ha superado un límite de la sandbox (sección 8). |
| `el script debe estar dentro de la carpeta del plugin` | `"script"` en `plugin.json` es una ruta absoluta o lleva `..`. |
| `falta plugin.json` | La carpeta no tiene manifiesto. |

Un consejo: escribe la lógica en funciones que reciban y devuelvan texto, como `fn procesar(t) { … }`, y deja la llamada a la API en una función pequeña. Así puedes probarla con `print(procesar("ejemplo"))`.

---

## 12. Plugins de ejemplo completos

Los siguientes están en la carpeta `ejemplos\` de Tintero como `.zip`, listos para instalar con el gestor. Están **probados con el motor real de Tintero**: una prueba automática instala cada zip con el gestor, lo carga en la sandbox y ejecuta cada comando (o gancho) sobre documentos de prueba con `App::ejecutar_plugin`, el mismo código que usa la paleta. Después comprueba el resultado exacto y, cuando el plugin cambia el texto, que un solo `Ctrl+Z` deja el documento como estaba (`src/ui/prueba_plugins.rs` y `src/ui/prueba_v11.rs`).

{{EJEMPLOS}}

### Otros ejemplos incluidos

Tintero instala de serie cuatro plugins de muestra en `datos\plugins\`:

- **Ordenar líneas**: ordena, invierte o quita líneas duplicadas. Usa `Fn(...)` y `call(...)`.
- **Mayúsculas y minúsculas**: convierte en modo `por_seleccion`.
- **Insertar fecha**: usa `fecha()` y `hora()`, y registra un comando con `registrar_comando`.
- **Contar selección**: solo muestra un mensaje.

En `ejemplos\numerar-lineas.zip` tienes otro más: **Numerar líneas**.

---

## Apéndice A. Nombres de lenguaje frecuentes para `lenguaje()`

`Plain Text`, `PHP`, `HTML`, `CSS`, `SCSS`, `Sass`, `Less`, `JavaScript`, `TypeScript`, `TypeScriptReact`, `JSON`, `XML`, `YAML`, `TOML`, `INI`, `Markdown`, `Rust`, `C`, `C++`, `C#`, `Java`, `Kotlin`, `Go`, `Python`, `Ruby`, `Perl`, `Lua`, `SQL`, `Bourne Again Shell (bash)`, `Batch File`, `Makefile`, `Dockerfile`, `Vue Component`, `Svelte`, `Dart`, `Swift`, `Haskell`, `R`, `LaTeX`.

La lista completa está en el menú del nombre de sintaxis de la barra de estado.

## Apéndice B. Plantilla mínima

`plugin.json`:
```json
{
  "nombre": "Mi plugin",
  "comandos": [ { "titulo": "Hacer algo", "funcion": "hacer" } ]
}
```

`plugin.rhai`:
```rust
fn hacer() {
    let s = seleccion();
    if s == "" { mensaje("Selecciona texto"); return; }
    reemplazar_seleccion(s.to_upper());
}
```

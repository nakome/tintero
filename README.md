# Tintero

Editor de código **portable** para Windows, escrito en Rust. Ligero y al estilo de los editores clásicos de programador: pestañas, varios paneles, multicursor, minimapa, paleta de comandos, snippets, terminal integrado, temas y plugins. Es un único `Tintero.exe`: no se instala y no toca el registro de Windows.

## Características

- **Pestañas y paneles**: disposiciones de 1 a 4 columnas, filas y rejilla; el mismo archivo puede estar abierto en varios grupos.
- **Edición**: multicursor, selección en columna, minimapa, buscar y reemplazar, ir a línea o archivo, indentación configurable y plegado de código (por sangría, llaves y etiquetas).
- **Paleta de comandos** (`Ctrl+Mayús+P`) y **snippets** con disparador + `Tab` (HTML, PHP, Rust, CSS, JavaScript, Python…). Puedes añadir los tuyos.
- **Resaltado de sintaxis** para PHP, HTML, CSS/SCSS/LESS, JavaScript/TypeScript, Rust, JSON, Markdown, Python, SQL, XML, YAML, TOML, C/C++, C#, Java, Go, Bash/PowerShell y muchos más.
- **Formateo** (`Alt+Mayús+F`): CSS/SCSS/LESS, HTML/XML, PHP (también mezclado con HTML), JSON y Rust (con `rustfmt`). Si el código tiene errores de sintaxis, no se toca.
- **Autocompletado** con palabras del documento, funciones de PHP, CSS, HTML, JavaScript y Rust, y snippets.
- **Vista previa en vivo** de Markdown y HTML, con opción de abrirla en el navegador mediante un servidor local solo en `127.0.0.1`.
- **Terminal integrado** (PowerShell real mediante ConPTY) abierto en la carpeta del proyecto.
- **Git**: rama actual y marcas de archivos modificados en la barra lateral.
- **Temas** en JSON (Auto según el modo claro/oscuro de Windows) y **plugins** en [Rhai](https://rhai.rs) con una caja de arena: sin acceso a archivos, red ni procesos, con límites de tiempo y memoria.
- **Gestor de temas y plugins** con validación antes de instalar desde carpeta, `.zip` o `.json`.
- Recupera lo que no habías guardado al volver a abrirlo. Soporta UTF-8 y Windows-1252, y finales de línea CRLF o LF.

## Tecnología

Rust (edición 2021) · [egui/eframe](https://github.com/emilk/egui) (interfaz) · ropey (texto) · syntect + two-face (sintaxis) · rhai (plugins) · portable-pty + vt100 (terminal) · malva, markup_fmt y mago-formatter (formateo).

## Compilar

Necesitas [Rust](https://rustup.rs) estable. En Windows:

```
cargo build --release
```

El ejecutable queda en `target/release/Tintero.exe`. El `build.rs` dibuja el icono en código y, para incrustarlo en el `.exe` junto con el manifiesto, usa `zig rc`, así que hace falta [Zig](https://ziglang.org) en el `PATH`.

Pruebas: `cargo test`.

## Uso

1. Copia la carpeta con `Tintero.exe` donde quieras (sirve también un pendrive).
2. Ejecútalo. La primera vez, SmartScreen puede avisar porque no está firmado: «Más información» → «Ejecutar de todas formas».
3. **Archivo → Abrir carpeta…** para ver tu proyecto en la barra lateral, o arrastra archivos a la ventana. También desde la consola: `Tintero.exe C:\proyecto C:\proyecto\index.php`.

Los datos se guardan como JSON en la carpeta `datos` junto al programa: `ajustes.json`, `sesion.json`, `snippets.json`, `temas/` y `plugins/`.

### Atajos principales

| Atajo | Acción |
|---|---|
| `Ctrl+Mayús+P` | Paleta de comandos |
| `Ctrl+P` / `Ctrl+G` | Ir a archivo / ir a línea |
| `Ctrl+F` / `Ctrl+H` | Buscar / reemplazar |
| `Ctrl+D` | Añadir la siguiente aparición al multicursor |
| `Ctrl+/` | Comentar |
| `Alt+Mayús+F` | Formatear |
| `Ctrl+Mayús+V` | Vista previa HTML/Markdown |
| ``Ctrl+` `` | Terminal |

La lista completa está en **Ayuda → Atajos de teclado** y en [`LEEME.txt`](LEEME.txt).

## Plugins y temas

Un plugin es una carpeta con `plugin.json` y `plugin.rhai`. En [`plugins_muestra/`](plugins_muestra) y [`ejemplos/`](ejemplos) hay ejemplos listos para instalar desde el gestor. Guías:

- [Guía de plugins](docs/GUIA-PLUGINS.md)
- [Guía de temas](docs/GUIA-TEMAS.md)

## Limitaciones

- El autocompletado no es un servidor de lenguaje (LSP): no hay tipos, ir a la definición ni diagnósticos. No hay depurador.
- La vista previa HTML es simplificada (sin CSS ni JavaScript reales); para verla como en un navegador usa «Abrir en el navegador».
- La búsqueda es dentro del archivo actual (no hay «buscar en carpetas»).

## Autor

**Moncho Varela** · [github.com/nakome](https://github.com/nakome)

## Licencia

[MIT](LICENSE).
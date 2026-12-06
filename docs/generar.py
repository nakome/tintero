# Genera GUIA-PLUGINS.md metiendo el código real de ejemplos/plugins/*
import os, json
raiz = os.path.dirname(os.path.abspath(__file__))
ej = os.path.join(raiz, '..', 'ejemplos', 'plugins')
info = {
 'comentar-bloque': ('Comentar bloque', 'Pone o quita un comentario en cada selección y elige el tipo según `lenguaje()`: `/* */` en CSS, PHP, Rust o JavaScript; `<!-- -->` en HTML, XML o Markdown; `#` línea a línea en Python, YAML, TOML o bash; `--` en SQL o Lua.', '`seleccion()`, `lenguaje()`, `reemplazar_seleccion()`, `mensaje()`, modo `por_seleccion` y `switch` con varias opciones.', 'Selecciona `a { color: red; }` en un archivo CSS y ejecuta «Plugin: Comentar/descomentar bloque»: queda `/* a { color: red; } */`. Ejecútalo otra vez y vuelve como estaba. Con dos selecciones en HTML, cada una recibe su `<!-- … -->`.'),
 'convertir-casos': ('Convertir nombres', 'Convierte nombres de variables entre `snake_case`, `camelCase`, `PascalCase`, `kebab-case` y `CONSTANTE`. Funciona con varias selecciones a la vez y con letras acentuadas.', 'modo `por_seleccion`, funciones auxiliares, `map` con función anónima y `switch` que devuelve un valor. El manifiesto **no lleva** `"script"`, así que se usa `plugin.rhai` por defecto.', '`miVariableLarga` → «Nombres: a snake_case» → `mi_variable_larga`; `mi variable larga` → PascalCase → `MiVariableLarga`; `añoNuevo` → `año_nuevo`.'),
 'cabecera-archivo': ('Cabecera de archivo', 'Añade al principio del archivo un comentario con el nombre, el lenguaje y la fecha. En PHP lo pone después de `<?php`. Un segundo comando, registrado desde el código, actualiza la línea «Modificado:».', '`texto()`, `reemplazar_texto()`, `nombre_archivo()`, `lenguaje()`, `fecha()`, `hora()` y `registrar_comando()`.', 'En `main.rs` queda `// Archivo: main.rs`, `// Lenguaje: Rust`, `// Creado: 2026-11-23` y `// Modificado: 2026-11-23 10:15`, seguido del código. Si ya hay cabecera, avisa y no la duplica.'),
 'secuencia-cursores': ('Secuencias en los cursores', 'Con varios cursores (`Ctrl+clic`, `Ctrl+D` o selección en columna con `Alt+arrastrar`), escribe 1, 2, 3…, 01, 02, 03… o a, b, c… (y después aa, ab…). Si la primera selección es un número, por ejemplo `10`, empieza a contar desde ahí.', 'modo `una_vez` con `selecciones()` y `reemplazar_selecciones()`, `parse_int()` y plantillas `${…}`.', 'Pon tres cursores al principio de tres líneas `x` y ejecuta «Secuencia: 1, 2, 3…»: queda `1x`, `2x`, `3x`.'),
 'limpiar-espacios': ('Limpiar espacios', 'Quita los espacios y tabuladores del final de cada línea, deja como mucho una línea en blanco seguida y termina el archivo con un solo salto de línea. Escribe un resumen en el registro.', '`texto()`, `reemplazar_texto()`, `mensaje()`, `print()` y `nombre_archivo()`.', '`"a␣␣\\n\\n\\n\\nb⇥\\n\\n\\n"` → `"a\\n\\nb\\n"`, con el mensaje «Limpio: 2 líneas recortadas, 4 líneas en blanco quitadas». Si no hay nada que limpiar, no cambia el documento.'),
    'notas-de-archivo': ('Notas de archivo', 'Guarda una nota por archivo en el estado persistente del plugin y la muestra al abrirlo. El comando «Editar nota de este archivo» pide el texto (atajo Ctrl+Mayús+N).', '`al_abrir`, `pedir_texto()`, `estado_leer()`, `estado_escribir()`, `nombre_archivo()` y un atajo en `plugin.json`.', 'Abres `main.rs`, escribes una nota «revisar tipos» y queda en `datos\\plugins_estado\\notas-de-archivo.json`. Al volver a abrir el archivo, el plugin la recuerda.'),
    'sello-al-guardar': ('Sello al guardar', 'En el gancho `antes_de_guardar` añade o actualiza una línea «Guardado: fecha hora». El comentario se adapta al lenguaje: `//` en Rust o JavaScript, `#` en Python y `<!-- -->` en HTML. En PHP lo pone después de `<?php`.', 'el evento `antes_de_guardar`, `texto()`, `reemplazar_texto()`, `lenguaje()`, `fecha()` y `hora()`.', 'Guardas `fn main() {}` en un `main.rs` y el archivo queda con `// Guardado: 2026-11-25 10:15` encima del código. Un segundo guardado actualiza esa misma línea, no la duplica.'),
    'ir-a-simbolo': ('Ir a símbolo', 'Lista las funciones del archivo (`fn`, `function`, `def`, `func`…) en un cuadro de elección y salta a la línea de la que elijas. Atajo Ctrl+Mayús+I.', '`elegir()`, `ir_a()`, recorrer `texto()` por líneas y un atajo en `plugin.json`.', 'En un archivo con `fn alfa()` y `fn beta()` eliges «3: beta» y el cursor queda en la línea de `beta`.'),
}
partes = []
for i, (d, (titulo, que, usa, prueba)) in enumerate(info.items(), 1):
    man = open(os.path.join(ej, d, 'plugin.json'), encoding='utf-8').read().strip()
    src = open(os.path.join(ej, d, 'plugin.rhai'), encoding='utf-8').read().rstrip()
    man_obj = json.loads(man)
    cmds = [c['titulo'] for c in man_obj.get('comandos', [])]
    evs = man_obj.get('eventos') or {}
    lista_cmd = ', '.join('«Plugin: ' + c + '»' for c in cmds)
    if 'registrar_comando' in src:
        lista_cmd = (lista_cmd + ' y los que registra el script') if lista_cmd else 'los que registra el script'
    if evs:
        ev_txt = ', '.join(f'`{k}`' for k in evs)
        lista_cmd = (lista_cmd + f'; eventos: {ev_txt}') if lista_cmd else f'ninguno (solo eventos: {ev_txt})'
    if not lista_cmd:
        lista_cmd = 'ninguno'
    partes.append(f"""### 12.{i} {titulo} (`ejemplos\\{d}.zip`)

**Qué hace:** {que}

**Qué enseña:** {usa}

**Comandos:** {lista_cmd}.

**Ejemplo comprobado:** {prueba}

`{d}/plugin.json`:
```json
{man}
```

`{d}/plugin.rhai`:
```rust
{src}
```
""")
s = open(os.path.join(raiz, 'plantilla-guia-plugins.md'), encoding='utf-8').read().replace('{{EJEMPLOS}}', '\n'.join(partes))
open(os.path.join(raiz, 'GUIA-PLUGINS.md'), 'w', encoding='utf-8').write(s)
print(len(s))

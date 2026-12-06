// Plugin de ejemplo para instalar desde el Gestor (Herramientas > Gestor de temas y plugins).
// Numera las líneas de cada selección; sin selección, todo el archivo.

fn sobre_todo(f) {
    let sels = selecciones();
    let hay = false;
    for s in sels { if s != "" { hay = true; } }
    if !hay { reemplazar_texto(call(f, texto())); return; }
    let nuevas = [];
    for s in sels { nuevas.push(call(f, s)); }
    reemplazar_selecciones(nuevas);
}

fn numerar_texto(t) {
    let lineas = t.split("\n");
    let r = "";
    let n = 1;
    for (l, i) in lineas {
        if i > 0 { r += "\n"; }
        if l == "" && i == lineas.len() - 1 { continue; }
        r += `${n}. ${l}`;
        n += 1;
    }
    r
}

fn quitar_texto(t) {
    let lineas = t.split("\n");
    let r = "";
    for (l, i) in lineas {
        if i > 0 { r += "\n"; }
        let p = l.index_of(". ");
        let num = if p > 0 { l.sub_string(0, p) } else { "" };
        let es_num = num != "";
        for c in num.chars() { if !("0123456789".contains(c)) { es_num = false; } }
        r += if es_num { l.sub_string(p + 2) } else { l };
    }
    r
}

fn numerar() { sobre_todo(Fn("numerar_texto")); }
fn quitar() { sobre_todo(Fn("quitar_texto")); }

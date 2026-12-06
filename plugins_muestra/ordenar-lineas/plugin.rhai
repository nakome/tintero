// Plugin de ejemplo: trabaja con todas las selecciones a la vez (modo "una_vez", el de por defecto).
// Si no hay nada seleccionado, se aplica a todo el archivo.

fn aplicar(f) {
    let sels = selecciones();
    let hay = false;
    for s in sels { if s != "" { hay = true; } }
    if !hay {
        reemplazar_texto(call(f, texto()));
        mensaje("Aplicado a todo el archivo");
        return;
    }
    let nuevas = [];
    for s in sels { nuevas.push(call(f, s)); }
    reemplazar_selecciones(nuevas);
}

fn lineas_az(t) {
    let fin = t.ends_with("\n");
    let l = t.split("\n");
    if fin { l.pop(); }
    l.sort(|a, b| if a.to_lower() < b.to_lower() { -1 } else if a.to_lower() > b.to_lower() { 1 } else { 0 });
    let r = l.reduce(|acc, x, i| if i == 0 { x } else { acc + "\n" + x }, "");
    if fin { r + "\n" } else { r }
}

fn lineas_za(t) {
    let fin = t.ends_with("\n");
    let l = lineas_az(t).split("\n");
    if fin { l.pop(); }
    l.reverse();
    let r = l.reduce(|acc, x, i| if i == 0 { x } else { acc + "\n" + x }, "");
    if fin { r + "\n" } else { r }
}

fn lineas_invertidas(t) {
    let fin = t.ends_with("\n");
    let l = t.split("\n");
    if fin { l.pop(); }
    l.reverse();
    let r = l.reduce(|acc, x, i| if i == 0 { x } else { acc + "\n" + x }, "");
    if fin { r + "\n" } else { r }
}

fn sin_duplicadas(t) {
    let fin = t.ends_with("\n");
    let l = t.split("\n");
    if fin { l.pop(); }
    let vistas = #{};
    let out = [];
    for x in l {
        if !(x in vistas) { vistas[x] = true; out.push(x); }
    }
    let r = out.reduce(|acc, x, i| if i == 0 { x } else { acc + "\n" + x }, "");
    if fin { r + "\n" } else { r }
}

fn ordenar_az() { aplicar(Fn("lineas_az")); }
fn ordenar_za() { aplicar(Fn("lineas_za")); }
fn invertir() { aplicar(Fn("lineas_invertidas")); }
fn quitar_duplicadas() { aplicar(Fn("sin_duplicadas")); }

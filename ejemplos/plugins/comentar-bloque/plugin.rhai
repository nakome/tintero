// Comentar bloque: usa lenguaje() para elegir el tipo de comentario.
// Modo "por_seleccion": esta función se llama una vez por cada selección.

// Devuelve [apertura, cierre]. Si el cierre es "", se comenta línea a línea.
fn marcas(leng) {
    switch leng {
        "HTML" | "XML" | "Markdown" => ["<!-- ", " -->"],
        "Python" | "Ruby" | "YAML" | "TOML" | "Bourne Again Shell (bash)" | "Perl" | "R" | "Makefile" => ["# ", ""],
        "SQL" | "Lua" | "Haskell" => ["-- ", ""],
        "Batch File" => ["REM ", ""],
        _ => ["/* ", " */"]
    }
}

fn alternar() {
    let s = seleccion();
    if s == "" {
        mensaje("Selecciona el texto que quieres comentar");
        return;
    }
    let m = marcas(lenguaje());
    let abre = m[0];
    let cierra = m[1];
    if cierra != "" {
        // comentario de bloque: /* ... */ o <!-- ... -->
        if s.starts_with(abre) && s.ends_with(cierra) && s.len() >= abre.len() + cierra.len() {
            reemplazar_seleccion(s.sub_string(abre.len(), s.len() - abre.len() - cierra.len()));
        } else {
            reemplazar_seleccion(abre + s + cierra);
        }
        return;
    }
    // comentario de línea: si todas las líneas ya lo tienen, se quita; si no, se pone
    let lineas = s.split("\n");
    let todas = true;
    for l in lineas {
        if l != "" && !l.starts_with(abre) { todas = false; }
    }
    let out = [];
    for l in lineas {
        if l == "" { out.push(l); }
        else if todas { out.push(l.sub_string(abre.len())); }
        else { out.push(abre + l); }
    }
    reemplazar_seleccion(unir(out, "\n"));
}

fn unir(lista, sep) {
    let r = "";
    for (x, i) in lista {
        if i > 0 { r += sep; }
        r += x;
    }
    r
}

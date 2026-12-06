// Cabecera de archivo: lee nombre_archivo(), lenguaje(), fecha() y hora(),
// y cambia todo el texto con reemplazar_texto(). Se deshace con un solo Ctrl+Z.

// Este comando no está en plugin.json: se registra desde el código al cargar el plugin.
registrar_comando("Cabecera: actualizar fecha de modificación", "actualizar");

fn prefijo(leng) {
    switch leng {
        "Python" | "Ruby" | "YAML" | "TOML" | "Bourne Again Shell (bash)" | "Perl" | "R" => "# ",
        "SQL" | "Lua" => "-- ",
        "Batch File" => "REM ",
        _ => "// "
    }
}

fn insertar_cabecera() {
    let nombre = nombre_archivo();
    if nombre == "" { nombre = "(sin guardar)"; }
    let p = prefijo(lenguaje());
    let t = texto();
    if t.contains(p + "Modificado: ") {
        mensaje("Este archivo ya tiene cabecera; usa «Cabecera: actualizar fecha de modificación»");
        return;
    }
    let cab = p + "Archivo: " + nombre + "\n"
        + p + "Lenguaje: " + lenguaje() + "\n"
        + p + "Creado: " + fecha() + "\n"
        + p + "Modificado: " + fecha() + " " + hora() + "\n\n";
    // en PHP la cabecera va después de "<?php"
    if lenguaje() == "PHP" && t.starts_with("<?php\n") {
        reemplazar_texto("<?php\n" + cab + t.sub_string(6));
    } else {
        reemplazar_texto(cab + t);
    }
    mensaje("Cabecera añadida");
}

fn actualizar() {
    let p = prefijo(lenguaje());
    let lineas = texto().split("\n");
    let cambiado = false;
    for i in 0..lineas.len() {
        if i > 20 { break; }
        if lineas[i].starts_with(p + "Modificado: ") {
            lineas[i] = p + "Modificado: " + fecha() + " " + hora();
            cambiado = true;
            break;
        }
    }
    if !cambiado { mensaje("No hay línea «Modificado:» en las primeras 20 líneas"); return; }
    let r = "";
    for (l, i) in lineas { if i > 0 { r += "\n"; } r += l; }
    reemplazar_texto(r);
    mensaje("Fecha de modificación actualizada");
}

// Nota persistente por nombre de archivo. Se guarda en datos/plugins_estado/notas-de-archivo.json.
fn clave() {
    let n = nombre_archivo();
    if n == "" { "sin-titulo" } else { n }
}

fn al_abrir() {
    let n = estado_leer(clave());
    if n != "" {
        mensaje("Nota: " + n);
    }
}

fn editar_nota() {
    let actual = estado_leer(clave());
    let n = pedir_texto("Nota de " + clave(), "Texto de la nota (vacío para borrarla):", actual);
    if n == "" {
        estado_borrar(clave());
        mensaje("Nota borrada");
    } else {
        estado_escribir(clave(), n);
        mensaje("Nota guardada");
    }
}

// fecha() devuelve "AAAA-MM-DD" y hora() "HH:MM" (hora local). No hay acceso a archivos ni a internet.
fn iso() { insertar(fecha()); }
fn es() {
    let p = fecha().split("-");
    insertar(p[2] + "/" + p[1] + "/" + p[0]);
}
fn completa() { insertar(fecha() + " " + hora()); }

// También se pueden registrar comandos desde el script al cargarlo:
registrar_comando("Insertar hora (HH:MM)", "solo_hora");
fn solo_hora() { insertar(hora()); }

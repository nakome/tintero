// Limpiar espacios: trabaja sobre todo el archivo con texto() y reemplazar_texto().
// Usa print() para dejar detalles en Herramientas → Plugins → Registro de plugins.

fn sin_finales(l) {
    // quita espacios y tabuladores del final (trim() quitaría también los del principio)
    let fin = l.len();
    while fin > 0 {
        let c = l.sub_string(fin - 1, 1);
        if c != " " && c != "\t" { break; }
        fin -= 1;
    }
    l.sub_string(0, fin)
}

fn procesar(colapsar) {
    let lineas = texto().split("\n");
    let out = [];
    let tocadas = 0;
    let quitadas = 0;
    let blancas = 0;
    for l in lineas {
        let n = sin_finales(l);
        if n != l { tocadas += 1; }
        if colapsar && n == "" {
            blancas += 1;
            if blancas > 1 { quitadas += 1; continue; }
        } else {
            blancas = 0;
        }
        out.push(n);
    }
    if colapsar {
        // exactamente un salto de línea al final
        while out.len() > 1 && out[out.len() - 1] == "" && out[out.len() - 2] == "" { out.pop(); quitadas += 1; }
        if out.len() > 0 && out[out.len() - 1] != "" { out.push(""); }
    }
    let r = "";
    for (l, i) in out { if i > 0 { r += "\n"; } r += l; }
    print(`${nombre_archivo()}: ${tocadas} líneas con espacios finales, ${quitadas} líneas en blanco sobrantes`);
    if r == texto() {
        mensaje("No había nada que limpiar");
    } else {
        reemplazar_texto(r);
        mensaje(`Limpio: ${tocadas} líneas recortadas, ${quitadas} líneas en blanco quitadas`);
    }
}

fn limpiar() { procesar(true); }
fn solo_finales() { procesar(false); }

fn contar() {
    let car = 0; let pal = 0; let lin = 0; let n = 0;
    for s in selecciones() {
        if s == "" { continue; }
        n += 1;
        car += s.len();
        lin += s.split("\n").len();
        let en_palabra = false;
        for c in s.chars() {
            let blanco = c == ' ' || c == '\t' || c == '\n' || c == '\r';
            if !blanco && !en_palabra { pal += 1; }
            en_palabra = !blanco;
        }
    }
    if n == 0 {
        let t = texto();
        mensaje(`Sin selección. Archivo: ${t.len()} caracteres`);
    } else {
        mensaje(`${n} selección(es): ${car} caracteres, ${pal} palabras, ${lin} líneas`);
    }
}

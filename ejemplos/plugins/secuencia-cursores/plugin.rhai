// Secuencias: modo "una_vez" (por defecto). La función se llama una sola vez,
// lee todas las selecciones con selecciones() y devuelve un texto para cada una
// con reemplazar_selecciones(lista). El elemento 0 va a la primera selección del documento.
//
// Si la primera selección es un número (p. ej. "10"), la secuencia empieza ahí.

fn inicio() {
    let s = selecciones()[0];
    if s == "" { return 1; }
    for c in s.chars() { if !("0123456789".contains(c)) { return 1; } }
    parse_int(s)
}

fn numeros() {
    let n = selecciones().len();
    let a = inicio();
    let out = [];
    for i in 0..n { out.push(`${a + i}`); }
    reemplazar_selecciones(out);
    mensaje(`${n} cursor(es) numerados desde ${a}`);
}

fn con_ceros() {
    let n = selecciones().len();
    let a = inicio();
    let ancho = `${a + n - 1}`.len();
    if ancho < 2 { ancho = 2; }
    let out = [];
    for i in 0..n {
        let t = `${a + i}`;
        while t.len() < ancho { t = "0" + t; }
        out.push(t);
    }
    reemplazar_selecciones(out);
}

fn letras() {
    let abc = "abcdefghijklmnopqrstuvwxyz";
    let out = [];
    for i in 0..selecciones().len() {
        // a..z, luego aa, ab…
        let k = i;
        let t = "";
        loop {
            t = abc.sub_string(k % 26, 1) + t;
            k = k / 26 - 1;
            if k < 0 { break; }
        }
        out.push(t);
    }
    reemplazar_selecciones(out);
}

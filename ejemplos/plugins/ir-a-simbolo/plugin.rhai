fn empieza(s, p) {
    s.len() >= p.len() && s.sub_string(0, p.len()) == p
}

fn indice(s, sub) {
    let n = s.len();
    let m = sub.len();
    if m == 0 { return 0; }
    let i = 0;
    while i + m <= n {
        if s.sub_string(i, m) == sub { return i; }
        i += 1;
    }
    return -1;
}

fn recortar(s) {
    let a = 0;
    let b = s.len();
    while a < b && (s.sub_string(a, 1) == " " || s.sub_string(a, 1) == "\t") { a += 1; }
    while b > a && (s.sub_string(b - 1, 1) == " " || s.sub_string(b - 1, 1) == "\t") { b -= 1; }
    s.sub_string(a, b - a)
}

fn nombres() {
    let lineas = texto().split("\n");
    let out = [];
    let i = 1;
    for l in lineas {
        let s = recortar("" + l);
        let nombre = "";
        if empieza(s, "fn ") || empieza(s, "pub fn ") || empieza(s, "async fn ") || empieza(s, "pub async fn ") {
            let p = indice(s, "fn ");
            nombre = recortar(s.sub_string(p + 3));
        } else if empieza(s, "function ") || empieza(s, "async function ") {
            let p = indice(s, "function ");
            nombre = recortar(s.sub_string(p + 9));
        } else if empieza(s, "def ") {
            nombre = recortar(s.sub_string(4));
        } else if empieza(s, "func ") {
            nombre = recortar(s.sub_string(5));
        } else if indice(s, " function ") >= 0 && (empieza(s, "public") || empieza(s, "private") || empieza(s, "protected") || empieza(s, "static") || empieza(s, "function")) {
            let p = indice(s, "function ");
            nombre = recortar(s.sub_string(p + 9));
        }
        if nombre != "" {
            let corte = indice(nombre, "(");
            if corte > 0 { nombre = nombre.sub_string(0, corte); }
            out.push(`${i}: ${nombre}`);
        }
        i += 1;
    }
    out
}

fn ir_a_simbolo() {
    let lista = nombres();
    if lista.len() == 0 {
        mensaje("No he encontrado funciones en este archivo");
        return;
    }
    let elec = elegir("Ir a símbolo", lista);
    let p = indice(elec, ":");
    if p <= 0 { return; }
    let n = parse_int(elec.sub_string(0, p));
    ir_a(n, 1);
}

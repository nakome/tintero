// Convertir nombres: parte el texto en palabras y las vuelve a unir con otro estilo.
// "miVariableLarga", "mi_variable_larga", "Mi variable larga" → ["mi", "variable", "larga"]

fn es_mayus(c) { let s = c.to_string(); s != s.to_lower() }
fn es_minus(c) { let s = c.to_string(); s != s.to_upper() }
fn es_digito(c) { "0123456789".contains(c) }

fn palabras(t) {
    let lista = [];
    let actual = "";
    let previo = ' ';
    for c in t.chars() {
        let alnum = es_mayus(c) || es_minus(c) || es_digito(c);
        if !alnum {
            if actual != "" { lista.push(actual); actual = ""; }
        } else {
            // frontera "aB": empieza palabra nueva
            if es_mayus(c) && (es_minus(previo) || es_digito(previo)) && actual != "" {
                lista.push(actual);
                actual = "";
            }
            actual += c.to_string().to_lower();
        }
        previo = c;
    }
    if actual != "" { lista.push(actual); }
    lista
}

fn capital(p) {
    if p == "" { return p; }
    p.sub_string(0, 1).to_upper() + p.sub_string(1)
}

fn unir(lista, sep) {
    let r = "";
    for (x, i) in lista { if i > 0 { r += sep; } r += x; }
    r
}

fn convertir(estilo) {
    let s = seleccion();
    if s == "" { mensaje("Selecciona un nombre primero"); return; }
    let p = palabras(s);
    let r = switch estilo {
        "snake" => unir(p, "_"),
        "kebab" => unir(p, "-"),
        "constante" => unir(p, "_").to_upper(),
        "pascal" => unir(p.map(|x| capital(x)), ""),
        "camel" => {
            let c = p.map(|x| capital(x));
            if c.len() > 0 { c[0] = p[0]; }
            unir(c, "")
        }
    };
    reemplazar_seleccion(r);
}

fn a_snake() { convertir("snake"); }
fn a_camel() { convertir("camel"); }
fn a_pascal() { convertir("pascal"); }
fn a_kebab() { convertir("kebab"); }
fn a_constante() { convertir("constante"); }

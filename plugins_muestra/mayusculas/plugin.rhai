// Modo "por_seleccion": el editor llama a la función una vez por cada selección.
fn comprobar() {
    if seleccion() == "" { mensaje("Selecciona texto primero"); return false; }
    true
}
fn mayus() { if comprobar() { reemplazar_seleccion(seleccion().to_upper()); } }
fn minus() { if comprobar() { reemplazar_seleccion(seleccion().to_lower()); } }
fn titulo() {
    if !comprobar() { return; }
    let out = "";
    let inicio = true;
    for c in seleccion().chars() {
        let es_letra = c.to_string().to_upper() != c.to_string().to_lower();
        if es_letra && inicio { out += c.to_string().to_upper(); } else { out += c.to_string().to_lower(); }
        inicio = !es_letra && !("0123456789".contains(c));
    }
    reemplazar_seleccion(out);
}
fn invertir() {
    if !comprobar() { return; }
    let out = "";
    for c in seleccion().chars() {
        let s = c.to_string();
        if s == s.to_upper() { out += s.to_lower(); } else { out += s.to_upper(); }
    }
    reemplazar_seleccion(out);
}

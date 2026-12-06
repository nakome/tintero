fn prefijo() {
    let l = lenguaje();
    if l == "HTML" || l == "XML" || l == "Markdown" {
        "<!-- Guardado: "
    } else if l == "Python" || l == "YAML" || l == "TOML" || l == "Bash" || l == "Shell" {
        "# Guardado: "
    } else {
        "// Guardado: "
    }
}

fn sufijo() {
    let l = lenguaje();
    if l == "HTML" || l == "XML" || l == "Markdown" { " -->" } else { "" }
}

fn antes_de_guardar() {
    let t = texto();
    let linea = prefijo() + fecha() + " " + hora() + sufijo();
    let marcas = ["// Guardado: ", "# Guardado: ", "<!-- Guardado: "];
    let lineas = t.split("\n");
    let encontrado = false;
    for i in 0..lineas.len() {
        let es = false;
        for m in marcas {
            if lineas[i].starts_with(m) { es = true; }
        }
        if es {
            lineas[i] = linea;
            encontrado = true;
            break;
        }
    }
    let n = if encontrado {
        let s = "";
        let i = 0;
        for x in lineas {
            if i > 0 { s += "\n"; }
            s += x;
            i += 1;
        }
        s
    } else if t.starts_with("<?php") {
        let p = t.index_of("\n");
        if p < 0 { t + "\n" + linea } else { t.sub_string(0, p + 1) + linea + "\n" + t.sub_string(p + 1) }
    } else if t == "" {
        linea + "\n"
    } else {
        linea + "\n" + t
    };
    if n != t {
        reemplazar_texto(n);
        print("Sello al guardar: " + linea);
    }
}

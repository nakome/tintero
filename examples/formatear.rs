//! Prueba manual de los formateadores: cargo run --example formatear -- archivo...
fn main() {
    for a in std::env::args().skip(1) {
        let p = std::path::Path::new(&a);
        let ext = p.extension().map(|e| e.to_string_lossy().to_string());
        let code = std::fs::read_to_string(p).unwrap();
        let Some(l) = tintero::format::lenguaje_para("", ext.as_deref()) else { println!("== {a}: sin formateador"); continue };
        let o = tintero::format::Opciones { ancho_tab: 4, usar_tabs: false, ancho_linea: 100 };
        match tintero::format::formatear(&code, l, &o) {
            Ok(r) => {
                // idempotencia: formatear dos veces debe dar lo mismo
                let r2 = tintero::format::formatear(&r, l, &o).unwrap_or_default();
                println!("== {a}: OK ({} → {} líneas){}\n{}", code.lines().count(), r.lines().count(), if r2 == r { " [idempotente]" } else { " [NO idempotente]" }, r);
            }
            Err(e) => println!("== {a}: ERROR: {e}"),
        }
    }
}

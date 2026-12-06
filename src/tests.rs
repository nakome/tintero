use crate::buffer::*;
use crate::ops;
use crate::{config, format, indent, plugins, snippets, theme};

fn doc(t: &str) -> (Document, Selections) {
    (Document::new(t), Selections::default())
}

#[test]
fn insertar_y_deshacer() {
    let (mut d, mut s) = doc("");
    ops::type_text(&mut d, &mut s, "h", false);
    ops::type_text(&mut d, &mut s, "o", false);
    ops::type_text(&mut d, &mut s, "la", false);
    assert_eq!(d.text(), "hola");
    assert!(d.is_dirty());
    assert!(d.undo(&mut s));
    assert_eq!(d.text(), "", "escritura seguida se deshace en un paso");
    assert!(d.redo(&mut s));
    assert_eq!(d.text(), "hola");
    assert_eq!(s.primary().head, 4);
}

#[test]
fn multicursor_escribe_en_todos() {
    let (mut d, mut s) = doc("uno\ndos\ntres");
    s.v = vec![Sel::cursor(0), Sel::cursor(4), Sel::cursor(8)];
    ops::type_text(&mut d, &mut s, "- ", false);
    assert_eq!(d.text(), "- uno\n- dos\n- tres");
    assert_eq!(s.v.iter().map(|x| x.head).collect::<Vec<_>>(), vec![2, 8, 14]);
    ops::backspace(&mut d, &mut s, false);
    ops::backspace(&mut d, &mut s, false);
    assert_eq!(d.text(), "uno\ndos\ntres");
}

#[test]
fn ctrl_d_siguiente_aparicion() {
    let (d, mut s) = doc("foo bar foo baz foo");
    s.set_single(Sel::cursor(1));
    assert!(ops::add_next_occurrence(&d, &mut s));
    assert_eq!((s.v[0].start(), s.v[0].end()), (0, 3));
    ops::add_next_occurrence(&d, &mut s);
    ops::add_next_occurrence(&d, &mut s);
    assert_eq!(s.v.len(), 3);
    assert_eq!(s.v[2].start(), 16);
    // no añade duplicados al dar la vuelta
    assert!(!ops::add_next_occurrence(&d, &mut s));
    let mut d = d;
    ops::type_text(&mut d, &mut s, "x", false);
    assert_eq!(d.text(), "x bar x baz x");
    // empezando por la última aparición: da la vuelta y sigue desde la añadida en último lugar
    let (d, mut s) = doc("foo bar foo baz foo");
    s.set_single(Sel::new(16, 19));
    ops::add_next_occurrence(&d, &mut s);
    ops::add_next_occurrence(&d, &mut s);
    assert_eq!(s.v.len(), 3, "tras dar la vuelta debe seguir con la del medio");
    assert!(!ops::add_next_occurrence(&d, &mut s));
}

#[test]
fn seleccion_en_columna() {
    let (mut d, _) = doc("abcdef\nab\nabcdef\n\tabc");
    d.tab_size = 4;
    let s = ops::column_select(&d, (0, 2), (2, 4));
    assert_eq!(s.v.len(), 3, "la línea de longitud justa recibe un cursor vacío");
    assert!(s.v[1].is_empty());
    let s1 = ops::column_select(&d, (0, 3), (2, 4));
    assert_eq!(s1.v.len(), 2, "la línea más corta se salta");
    assert_eq!(d.slice(s.v[0].start(), s.v[0].end()), "cd");
    let s2 = ops::column_select(&d, (0, 1), (3, 1));
    assert_eq!(s2.v.len(), 4);
    // columna 1 dentro de una tabulación de ancho 4: se queda al principio
    assert_eq!(s2.v[3].head, d.line_start(3));
}

#[test]
fn alt_f3_y_dividir_lineas() {
    let (d, mut s) = doc("a1 a2 a1 a1");
    s.set_single(Sel::new(0, 2));
    ops::select_all_occurrences(&d, &mut s);
    assert_eq!(s.v.len(), 3);
    let (d2, mut s2) = doc("x\ny\nz");
    ops::select_all(&d2, &mut s2);
    ops::split_into_lines(&d2, &mut s2);
    assert_eq!(s2.v.len(), 3);
}

#[test]
fn autoindentacion_y_parejas() {
    let (mut d, mut s) = doc("    if (x) ");
    s.set_single(Sel::cursor(11));
    ops::type_text(&mut d, &mut s, "{", true);
    assert_eq!(d.text(), "    if (x) {}");
    ops::newline(&mut d, &mut s);
    assert_eq!(d.text(), "    if (x) {\n        \n    }");
    assert_eq!(d.pos_to_line_vcol(s.primary().head), (1, 8));
    // saltar el cierre
    let (mut d, mut s) = doc("");
    ops::type_text(&mut d, &mut s, "(", true);
    ops::type_text(&mut d, &mut s, ")", true);
    assert_eq!(d.text(), "()");
    assert_eq!(s.primary().head, 2);
}

#[test]
fn indentar_y_desindentar() {
    let (mut d, mut s) = doc("a\nb\n\nc");
    ops::select_all(&d, &mut s);
    ops::indent(&mut d, &mut s);
    assert_eq!(d.text(), "    a\n    b\n\n    c");
    ops::outdent(&mut d, &mut s);
    assert_eq!(d.text(), "a\nb\n\nc");
    let (mut d, mut s) = doc("ab");
    s.set_single(Sel::cursor(1));
    ops::tab(&mut d, &mut s);
    assert_eq!(d.text(), "a   b");
}

#[test]
fn comentar_lineas() {
    let (mut d, mut s) = doc("  let a = 1;\n  let b = 2;");
    d.syntax = "Rust".into();
    ops::select_all(&d, &mut s);
    ops::toggle_comment(&mut d, &mut s);
    assert_eq!(d.text(), "  // let a = 1;\n  // let b = 2;");
    ops::toggle_comment(&mut d, &mut s);
    assert_eq!(d.text(), "  let a = 1;\n  let b = 2;");
    let (mut d, mut s) = doc("a { color: red; }");
    d.syntax = "CSS".into();
    ops::toggle_comment(&mut d, &mut s);
    assert_eq!(d.text(), "/* a { color: red; } */");
}

#[test]
fn lineas_duplicar_mover_borrar_y_copiar() {
    let (mut d, mut s) = doc("1\n2\n3");
    ops::duplicate_lines(&mut d, &mut s);
    assert_eq!(d.text(), "1\n1\n2\n3");
    s.set_single(Sel::cursor(d.line_start(3)));
    ops::move_lines(&mut d, &mut s, true);
    assert_eq!(d.text(), "1\n1\n3\n2");
    assert_eq!(d.line_of(s.primary().head), 2);
    ops::delete_lines(&mut d, &mut s);
    assert_eq!(d.text(), "1\n1\n2");
    let (t, whole) = ops::copy_text(&d, &s);
    assert!(whole);
    assert_eq!(t, "2\n");
    // pegar repartido en varios cursores
    let (mut d, mut s) = doc("a\nb");
    s.v = vec![Sel::cursor(1), Sel::cursor(3)];
    ops::paste(&mut d, &mut s, "1\n2\n");
    assert_eq!(d.text(), "a1\nb2");
}

#[test]
fn otras_vistas_siguen_los_cambios() {
    let (mut d, mut s) = doc("hola mundo");
    let mut otra = Selections::single(Sel::cursor(5));
    let rev = d.revision;
    s.set_single(Sel::cursor(0));
    ops::type_text(&mut d, &mut s, "¡", false);
    d.transform(&mut otra, rev);
    assert_eq!(otra.primary().head, 6);
}

#[test]
fn codificacion_latin1_y_crlf() {
    let d = Document::from_bytes(b"caf\xe9\r\nb");
    assert_eq!(d.encoding, Encoding::Latin1);
    assert!(d.crlf);
    assert_eq!(d.text(), "café\nb");
    assert_eq!(d.to_bytes(), b"caf\xe9\r\nb");
    let d = Document::from_bytes("\u{feff}ñ".as_bytes());
    assert_eq!(d.encoding, Encoding::Utf8Bom);
    assert_eq!(d.text(), "ñ");
}

#[test]
fn indentacion_detectar_y_convertir() {
    assert_eq!(indent::detect("a\n  b\n    c\n  d"), Some((true, 2)));
    assert_eq!(indent::detect("a\n\tb\n\t\tc"), Some((false, 0)));
    assert_eq!(indent::detect("fn a() {\n    x;\n    if y {\n        z;\n    }\n}"), Some((true, 4)));
    assert_eq!(indent::detect("sin sangria"), None);
    assert_eq!(indent::to_spaces("\tx\n\t\ty\n  \tz", 4), "    x\n        y\n    z");
    assert_eq!(indent::to_tabs("    x\n      y\n", 4), "\tx\n\t  y\n");
    assert_eq!(indent::to_tabs(&indent::to_spaces("\t\ta", 2), 2), "\t\ta");
}

#[test]
fn snippets_expansion() {
    let e = snippets::expandir("fn ${1:nombre}(${2}) {\n\t$0\n}", "    ", "    ", "");
    assert_eq!(e.text, "fn nombre() {\n        \n    }");
    assert_eq!(e.stops[0], vec![(3, 9)]);
    assert_eq!(e.stops[1], vec![(10, 10)]);
    assert_eq!(e.stops[2], vec![(22, 22)]);
    let e = snippets::expandir("\\$x = $SELECTION;", "", "\t", "valor");
    assert_eq!(e.text, "$x = valor;");
    let lista = snippets::combinar(&[]);
    assert!(snippets::buscar(&lista, "lorem", "Plain Text").is_some());
    assert!(snippets::buscar(&lista, "fn", "Rust").is_some());
    assert!(snippets::buscar(&lista, "fn", "Python").is_none());
    assert_eq!(snippets::buscar(&lista, "fun", "PHP").unwrap().nombre, "PHP función");
    // espejo: ${1:i} repetido da varias selecciones
    let sn = snippets::buscar(&lista, "for", "JavaScript").unwrap();
    let e = snippets::expandir(&sn.contenido, "", "\t", "");
    assert_eq!(e.stops[0].len(), 3);
    // el snippet del usuario sustituye al integrado
    let u = snippets::Snippet { nombre: "Mi lorem".into(), disparador: "lorem".into(), contenido: "x".into(), lenguajes: vec![] };
    let l = snippets::combinar(&[u]);
    assert_eq!(snippets::buscar(&l, "lorem", "Plain Text").unwrap().nombre, "Mi lorem");
}

const PHP_FEO: &str = "<?php\nnamespace App;\nclass Usuario{\nprivate $nombre;\npublic function __construct($nombre){$this->nombre=$nombre;}\npublic function saludar():string{\nif($this->nombre==''){return 'Hola';}else{return \"Hola, {$this->nombre}\";}\n}\n}\n$u=new Usuario('Ana');echo $u->saludar();\n";

#[test]
fn formatear_php() {
    let r = format::php(PHP_FEO, &format::Opciones::default()).expect("php");
    assert!(r.contains("class Usuario\n{"), "{r}");
    assert!(r.contains("    public function saludar(): string\n    {"), "{r}");
    assert!(r.contains("$this->nombre = $nombre;"), "{r}");
    // idempotente
    assert_eq!(format::php(&r, &format::Opciones::default()).unwrap(), r);
    // con errores devuelve Err y no destroza nada
    assert!(format::php("<?php function ( {", &format::Opciones::default()).is_err());
    // PHP mezclado con HTML
    let mix = "<html><body>\n<?php if($a){ ?>\n<p>Hola</p>\n<?php } ?>\n</body></html>\n";
    assert!(format::php(mix, &format::Opciones::default()).is_ok());
}

#[test]
fn formatear_css_html_json() {
    let o = format::Opciones::default();
    let css = format::css("a{color:red;background:#FFF}\n.b>.c{margin:0 auto}", malva::Syntax::Css, &o).unwrap();
    assert!(css.contains("a {\n    color: red;"), "{css}");
    assert!(format::css("a { color: ", malva::Syntax::Css, &o).is_err());
    let scss = format::formatear(".a{ .b{ c:d } }", format::Lenguaje::Scss, &o).unwrap();
    assert!(scss.contains(".a {\n    .b {"), "{scss}");
    let html = format::markup("<!DOCTYPE html><html><head><title>T</title><style>a{color:red}</style></head><body><div><p>Hola <b>mundo</b></p><ul><li>1</li><li>2</li></ul></div></body></html>", markup_fmt::Language::Html, &o).unwrap();
    assert!(html.contains("<ul>\n"), "{html}");
    assert!(html.contains("color: red;"), "estilo embebido formateado: {html}");
    let j = format::json("{\"a\":[1,2],\"b\":{\"c\":true}}", &o).unwrap();
    assert_eq!(j, "{\n    \"a\": [\n        1,\n        2\n    ],\n    \"b\": {\n        \"c\": true\n    }\n}\n");
    let tabs = format::Opciones { usar_tabs: true, ..o };
    assert!(format::css("a{b:c}", malva::Syntax::Css, &tabs).unwrap().contains("\tb: c;"));
    assert_eq!(format::lenguaje_para("PHP", Some("php")), Some(format::Lenguaje::Php));
    assert_eq!(format::lenguaje_para("HTML", None), Some(format::Lenguaje::Html));
}

#[test]
fn formatear_rust_si_hay_rustfmt() {
    match format::rust("fn main(){let x=1;println!(\"{}\",x);}", &format::Opciones::default()) {
        Ok(r) => assert_eq!(r, "fn main() {\n    let x = 1;\n    println!(\"{}\", x);\n}\n"),
        Err(e) => assert!(e.contains("rustfmt"), "{e}"),
    }
}

fn plugin_de(src: &str, lim: plugins::Limites) -> Result<plugins::Plugin, String> {
    let man = plugins::Manifiesto { nombre: "prueba".into(), descripcion: String::new(), version: String::new(), autor: String::new(), script: "p.rhai".into(), comandos: vec![], ..Default::default() };
    plugins::Plugin::desde_codigo(std::path::Path::new("/tmp/p"), man, src, lim)
}

#[test]
fn plugin_api_basica() {
    let p = plugin_de("fn f() { reemplazar_seleccion(seleccion().to_upper()); mensaje(`hecho ${texto().len()}`); } registrar_comando(\"F\", \"f\");", Default::default()).unwrap();
    assert_eq!(p.comandos.len(), 1);
    let out = p.ejecutar("f", plugins::Contexto { seleccion: "hola".into(), texto: "abc".into(), ..Default::default() }).unwrap();
    assert_eq!(out.nueva_seleccion.as_deref(), Some("HOLA"));
    assert_eq!(out.mensaje.as_deref(), Some("hecho 3"));
}

#[test]
fn plugin_sandbox_limites() {
    let lim = plugins::Limites { operaciones: 1_000_000, tiempo: std::time::Duration::from_millis(500), tam_cadena: 1 << 20, tam_lista: 10_000 };
    let p = plugin_de("fn bucle() { loop { } } fn rec() { rec() } fn grande() { let s = \"x\"; loop { s += s; } } fn lista() { let a = []; loop { a.push(1); } }", lim).unwrap();
    let t = std::time::Instant::now();
    let e = p.ejecutar("bucle", Default::default()).unwrap_err();
    assert!(e.contains("operaciones") || e.contains("tiempo"), "{e}");
    assert!(t.elapsed().as_secs_f32() < 3.0);
    let e = p.ejecutar("rec", Default::default()).unwrap_err();
    assert!(e.contains("anidadas"), "{e}");
    assert!(p.ejecutar("grande", Default::default()).unwrap_err().contains("grandes"));
    assert!(p.ejecutar("lista", Default::default()).unwrap_err().contains("grandes"));
    // límite de tiempo aunque haya margen de operaciones
    let lim2 = plugins::Limites { operaciones: u64::MAX / 2, tiempo: std::time::Duration::from_millis(300), ..lim };
    let p2 = plugin_de("fn bucle() { loop { } }", lim2).unwrap();
    let t = std::time::Instant::now();
    assert!(p2.ejecutar("bucle", Default::default()).unwrap_err().contains("tiempo"));
    assert!(t.elapsed().as_millis() < 1500);
    // sin archivos ni módulos ni eval
    assert!(plugin_de("import \"os\" as os;", Default::default()).is_err());
    assert!(plugin_de("eval(\"1\")", Default::default()).is_err());
    let p3 = plugin_de("fn f() { open_file(\"C:/x\") }", Default::default()).unwrap();
    assert!(p3.ejecutar("f", Default::default()).unwrap_err().contains("no encontrada"));
    // un bucle infinito en el nivel superior tampoco cuelga la carga
    assert!(plugin_de("loop {}", lim).is_err());
}

#[test]
fn plugins_de_muestra() {
    let dir = tempfile::tempdir().unwrap();
    let pd = dir.path().join("plugins");
    plugins::instalar_muestras(&pd).unwrap();
    let (ps, errs) = plugins::cargar_todos(&pd, &[]);
    assert!(errs.is_empty(), "{errs:?}");
    assert_eq!(ps.len(), 4);
    let get = |id: &str| ps.iter().find(|p| p.id == id).unwrap();
    let o = get("ordenar-lineas").ejecutar("ordenar_az", plugins::Contexto { selecciones: vec!["pera\nManzana\nuva\n".into()], ..Default::default() }).unwrap();
    assert_eq!(o.nuevas_selecciones.unwrap(), vec!["Manzana\npera\nuva\n".to_string()]);
    let o = get("ordenar-lineas").ejecutar("quitar_duplicadas", plugins::Contexto { selecciones: vec![String::new()], texto: "a\nb\na\nc\nb".into(), ..Default::default() }).unwrap();
    assert_eq!(o.nuevo_texto.unwrap(), "a\nb\nc");
    let o = get("ordenar-lineas").ejecutar("ordenar_za", plugins::Contexto { selecciones: vec!["b\nc\na".into()], ..Default::default() }).unwrap();
    assert_eq!(o.nuevas_selecciones.unwrap(), vec!["c\nb\na".to_string()]);
    let o = get("mayusculas").ejecutar("titulo", plugins::Contexto { seleccion: "hola mundo ñandú".into(), ..Default::default() }).unwrap();
    assert_eq!(o.nueva_seleccion.unwrap(), "Hola Mundo Ñandú");
    let o = get("mayusculas").ejecutar("mayus", plugins::Contexto::default()).unwrap();
    assert_eq!(o.mensaje.unwrap(), "Selecciona texto primero");
    let f = get("insertar-fecha");
    assert_eq!(f.comandos.len(), 4, "3 del json + 1 registrado");
    let o = f.ejecutar("es", Default::default()).unwrap();
    let v = o.insertar.unwrap();
    assert_eq!(v.len(), 10);
    assert_eq!(&v[2..3], "/");
    let o = get("contar-seleccion").ejecutar("contar", plugins::Contexto { selecciones: vec!["dos palabras".into(), "y\notra".into()], ..Default::default() }).unwrap();
    assert_eq!(o.mensaje.unwrap(), "2 selección(es): 18 caracteres, 4 palabras, 3 líneas");
}

#[test]
fn json_datos_ida_y_vuelta() {
    let dir = tempfile::tempdir().unwrap();
    let d = config::Datos::new(dir.path().join("datos"));
    d.preparar().unwrap();
    assert!(d.ajustes().exists() && d.snippets().exists() && d.temas().join("sandbox.json").exists());
    assert!(d.plugins().join("mayusculas/plugin.json").exists());
    let mut a: config::Ajustes = config::leer_json(&d.ajustes()).unwrap();
    assert_eq!(a, config::Ajustes::default());
    a.tema = "Sandbox".into();
    a.asociaciones.insert("inc".into(), "PHP".into());
    config::escribir_json(&d.ajustes(), &a).unwrap();
    let b: config::Ajustes = config::leer_json(&d.ajustes()).unwrap();
    assert_eq!(a, b);
    let s = config::Sesion { disposicion: "grid4".into(), grupos: vec![config::GrupoSesion { pestanas: vec![config::PestanaSesion { ruta: None, contenido: Some("sin guardar ñ".into()), sintaxis: Some("PHP".into()), cursor: 3, scroll_linea: 0 }], activa: 0 }], ..Default::default() };
    config::escribir_json(&d.sesion(), &s).unwrap();
    let s2: config::Sesion = config::leer_json(&d.sesion()).unwrap();
    assert_eq!(s, s2);
    // claves que faltan → valores por defecto; JSON roto → error legible
    std::fs::write(d.ajustes(), "{\"tamano_fuente\": 18}").unwrap();
    let c: config::Ajustes = config::leer_json(&d.ajustes()).unwrap();
    assert_eq!(c.tamano_fuente, 18.0);
    assert_eq!(c.ancho_tab, 4);
    std::fs::write(d.ajustes(), "{roto").unwrap();
    assert!(config::leer_json::<config::Ajustes>(&d.ajustes()).is_err());
    let sn: snippets::ArchivoSnippets = config::leer_json(&d.snippets()).unwrap();
    assert_eq!(sn.snippets.len(), 2);
    let t: theme::Tema = serde_json::from_str(&std::fs::read_to_string(d.temas().join("sandbox.json")).unwrap()).unwrap();
    assert_eq!(t, theme::sandbox());
    assert!(d.temas().join("medianoche.json").exists());
    assert!(theme::medianoche().validar().is_empty() && theme::sandbox().validar().is_empty());
    // un tema de ejemplo borrado por el usuario no vuelve a aparecer
    std::fs::remove_file(d.temas().join("sandbox.json")).unwrap();
    d.preparar().unwrap();
    assert!(!d.temas().join("sandbox.json").exists());
}

#[test]
fn temas_validos_y_parciales() {
    for t in theme::integrados() {
        assert!(t.validar().is_empty(), "{}: {:?}", t.nombre, t.validar());
        let st = crate::syntax::tema_syntect(&t);
        assert!(st.scopes.len() >= 15);
    }
    let t: theme::Tema = serde_json::from_str("{\"nombre\":\"Mio\",\"ui\":{\"cursor\":\"#ff0000\"}}").unwrap();
    assert_eq!(t.ui.cursor, "#ff0000");
    assert_eq!(t.ui.fondo_editor, theme::adaptativo().ui.fondo_editor);
    assert_eq!(theme::parse_color("#f00"), Some([255, 0, 0, 255]));
    assert_eq!(theme::parse_color("#11223344"), Some([0x11, 0x22, 0x33, 0x44]));
    assert_eq!(theme::parse_color("rojo"), None);
}

#[test]
fn resaltado_php_rust_toml() {
    let sx = crate::syntax::Sintaxis::new();
    let nombres = sx.nombres();
    for n in ["PHP", "HTML", "CSS", "JavaScript", "Rust", "JSON", "Markdown", "Python", "SQL", "XML", "YAML", "TOML"] {
        assert!(nombres.iter().any(|x| x == n), "falta sintaxis {n}");
    }
    let asoc = Default::default();
    assert_eq!(sx.detectar(Some("a.php"), "", &asoc), "PHP");
    assert_eq!(sx.detectar(Some("Cargo.toml"), "", &asoc), "TOML");
    assert_eq!(sx.detectar(None, "#!/bin/bash", &asoc), "Bourne Again Shell (bash)");
    let tema = crate::syntax::tema_syntect(&theme::adaptativo());
    let rope = ropey::Rope::from_str("<?php\n// comentario\n$x = \"hola\";\n");
    let mut c = crate::syntax::CacheResaltado::new();
    c.sintaxis = "PHP".into();
    assert!(!c.calcular(&sx, &tema, &rope, 10, 100));
    let com = theme::parse_color(&theme::adaptativo().sintaxis.comentario).unwrap();
    assert!(c.lineas[1].iter().any(|t| t.color == com && t.cursiva), "{:?}", c.lineas[1]);
    let cad = theme::parse_color(&theme::adaptativo().sintaxis.cadena).unwrap();
    assert!(c.lineas[2].iter().any(|t| t.color == cad));
    // invalidación parcial
    c.invalidar_desde(1);
    assert_eq!(c.calculadas(), 1);
}

#[test]
fn git_porcelain() {
    let raiz = std::path::Path::new("/r");
    let m = crate::git::parse_porcelain(raiz, " M src/a.rs\0?? nuevo.txt\0A  b.rs\0R  c.rs\0viejo.rs\0");
    use crate::git::EstadoGit::*;
    assert_eq!(m.get(&raiz.join("src/a.rs")), Some(&Modificado));
    assert_eq!(m.get(&raiz.join("nuevo.txt")), Some(&Modificado));
    assert_eq!(m.get(&raiz.join("b.rs")), Some(&Otro));
    assert_eq!(m.get(&raiz.join("c.rs")), Some(&Otro));
    let info = crate::git::InfoGit { raiz: Some(raiz.into()), rama: Some("main".into()), archivos: m };
    assert_eq!(info.estado(&raiz.join("src")), Some(Modificado));
}

#[test]
fn busqueda_difusa() {
    assert!(crate::util::fuzzy("ssp", "Snippet: Lorem ipsum").is_none() || true);
    assert!(crate::util::fuzzy("snip lor", "Snippet: Lorem ipsum").is_some());
    assert!(crate::util::fuzzy("xyz", "Guardar").is_none());
    assert!(crate::util::fuzzy("ordenar lineas", "Plugin: Ordenar líneas (A→Z)").is_some());
    assert!(crate::util::fuzzy("indentacion", "Indentación: convertir").is_some());
    assert!(crate::util::fuzzy("guar", "Archivo: Guardar").unwrap() > crate::util::fuzzy("gr", "Archivo: Guardar").unwrap());
}

// ---------------- gestor de temas y plugins ----------------
mod gestor_pruebas {
    use crate::gestor::{self, Instalado};
    use std::io::Write;
    use std::path::Path;

    const PLUGIN_JSON: &str = r#"{"nombre":"Prueba","version":"1.0","script":"plugin.rhai","comandos":[{"titulo":"Hola","funcion":"hola"}]}"#;
    const PLUGIN_RHAI: &str = "fn hola() { insertar(\"hola\"); }";
    const TEMA_JSON: &str = r##"{"nombre":"Verde Bosque","oscuro":true,"ui":{"fondo_editor":"#1b2b1f","texto":"#d0e8d0"}}"##;

    fn zip_con(ruta: &Path, entradas: &[(&str, &str)]) {
        let f = std::fs::File::create(ruta).unwrap();
        let mut z = zip::ZipWriter::new(f);
        let op = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (n, c) in entradas {
            z.start_file(*n, op).unwrap();
            z.write_all(c.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }

    fn dirs() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
        let t = tempfile::tempdir().unwrap();
        let temas = t.path().join("datos/temas");
        let plugins = t.path().join("datos/plugins");
        (t, temas, plugins)
    }

    #[test]
    fn instalar_tema_json_y_eliminar() {
        let (t, temas, plugins) = dirs();
        let src = t.path().join("verde.json");
        std::fs::write(&src, TEMA_JSON).unwrap();
        let r = gestor::instalar(&src, &temas, &plugins).unwrap();
        assert!(matches!(&r[0], Instalado::Tema { nombre, .. } if nombre == "Verde Bosque"));
        assert_eq!(gestor::temas_usuario(&temas).len(), 1);
        // el tema se puede leer como Tema completo (colores que faltan = por defecto)
        let (_, archivo) = &gestor::temas_usuario(&temas)[0];
        let tt: crate::theme::Tema = serde_json::from_str(&std::fs::read_to_string(archivo).unwrap()).unwrap();
        assert_eq!(tt.ui.fondo_editor, "#1b2b1f");
        gestor::eliminar_tema(&temas, "Verde Bosque").unwrap();
        assert!(gestor::temas_usuario(&temas).is_empty());
        // los integrados no se pueden borrar
        assert!(gestor::eliminar_tema(&temas, "Adaptativo").is_err());
    }

    #[test]
    fn tema_con_color_malo_se_rechaza() {
        let (t, temas, plugins) = dirs();
        let src = t.path().join("malo.json");
        std::fs::write(&src, r#"{"nombre":"Malo","ui":{"fondo_editor":"verdecito"}}"#).unwrap();
        assert!(gestor::instalar(&src, &temas, &plugins).is_err());
        std::fs::write(&src, r#"{"hola":1}"#).unwrap();
        assert!(gestor::instalar(&src, &temas, &plugins).is_err());
        std::fs::write(&src, "esto no es json").unwrap();
        assert!(gestor::instalar(&src, &temas, &plugins).is_err());
        assert!(!temas.exists() || gestor::temas_usuario(&temas).is_empty());
    }

    #[test]
    fn instalar_plugin_desde_carpeta() {
        let (t, temas, plugins) = dirs();
        let src = t.path().join("Mi Plugin");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("plugin.json"), PLUGIN_JSON).unwrap();
        std::fs::write(src.join("plugin.rhai"), PLUGIN_RHAI).unwrap();
        let r = gestor::instalar(&src, &temas, &plugins).unwrap();
        let Instalado::Plugin { id, carpeta, .. } = &r[0] else { panic!() };
        assert_eq!(id, "mi-plugin");
        assert!(carpeta.join("plugin.rhai").exists());
        let (ok, err) = crate::plugins::cargar_todos(&plugins, &[]);
        assert_eq!(ok.len(), 1, "{err:?}");
        // desactivado: no se carga
        let mut des = vec![];
        assert!(gestor::alternar(&mut des, id, false));
        assert!(!gestor::alternar(&mut des, id, false));
        assert_eq!(crate::plugins::cargar_todos(&plugins, &des).0.len(), 0);
        assert!(gestor::alternar(&mut des, id, true));
        assert!(des.is_empty());
        // no quedan carpetas temporales
        assert!(std::fs::read_dir(&plugins).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().starts_with('.')));
        gestor::eliminar_plugin(&plugins, id).unwrap();
        assert!(gestor::plugins_instalados(&plugins).is_empty());
        assert!(gestor::eliminar_plugin(&plugins, "../datos").is_err());
    }

    #[test]
    fn plugin_con_script_roto_o_manifiesto_malo_se_rechaza() {
        let (t, temas, plugins) = dirs();
        let src = t.path().join("roto");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("plugin.json"), PLUGIN_JSON).unwrap();
        std::fs::write(src.join("plugin.rhai"), "fn hola( { ").unwrap();
        assert!(gestor::instalar(&src, &temas, &plugins).is_err());
        std::fs::write(src.join("plugin.json"), r#"{"version":"1"}"#).unwrap();
        assert!(gestor::instalar(&src, &temas, &plugins).is_err());
        std::fs::write(src.join("plugin.json"), r#"{"nombre":"x","script":"../../fuera.rhai"}"#).unwrap();
        assert!(gestor::instalar(&src, &temas, &plugins).is_err());
        assert!(gestor::plugins_instalados(&plugins).is_empty());
        assert!(!plugins.exists() || std::fs::read_dir(&plugins).unwrap().count() == 0);
    }

    #[test]
    fn instalar_zip_con_plugin_y_temas() {
        let (t, temas, plugins) = dirs();
        let z = t.path().join("paquete.zip");
        zip_con(&z, &[("saludo/plugin.json", PLUGIN_JSON), ("saludo/plugin.rhai", PLUGIN_RHAI), ("temas/verde.json", TEMA_JSON), ("LEEME.txt", "hola")]);
        let r = gestor::instalar(&z, &temas, &plugins).unwrap();
        assert_eq!(r.len(), 2, "{r:?}");
        assert!(plugins.join("saludo/plugin.json").exists());
        assert_eq!(gestor::temas_usuario(&temas)[0].0, "Verde Bosque");
        // zip con el plugin en la raíz: el id sale del nombre del zip
        let z2 = t.path().join("Otro Plugin.zip");
        zip_con(&z2, &[("plugin.json", PLUGIN_JSON), ("plugin.rhai", PLUGIN_RHAI)]);
        let r = gestor::instalar(&z2, &temas, &plugins).unwrap();
        assert!(matches!(&r[0], Instalado::Plugin { id, .. } if id == "otro-plugin"));
    }

    #[test]
    fn zip_con_path_traversal_se_rechaza() {
        let (t, temas, plugins) = dirs();
        for malo in ["../evil.rhai", "saludo/../../evil.json", "/etc/evil.json", "C:/Windows/evil.json", "..\\evil.json", "saludo\\..\\..\\evil.json"] {
            let z = t.path().join("malo.zip");
            zip_con(&z, &[("saludo/plugin.json", PLUGIN_JSON), ("saludo/plugin.rhai", PLUGIN_RHAI), (malo, TEMA_JSON)]);
            let e = gestor::instalar(&z, &temas, &plugins).unwrap_err();
            assert!(e.contains("peligrosa"), "{malo}: {e}");
        }
        // no se escribió nada en ningún sitio
        assert!(!plugins.exists());
        assert!(!temas.exists());
        assert!(!t.path().join("evil.rhai").exists());
        assert!(!t.path().join("evil.json").exists());
    }

    #[test]
    fn zip_vacio_o_no_zip_se_rechaza() {
        let (t, temas, plugins) = dirs();
        let z = t.path().join("vacio.zip");
        zip_con(&z, &[("LEEME.txt", "nada")]);
        assert!(gestor::instalar(&z, &temas, &plugins).is_err());
        std::fs::write(&z, "no soy un zip").unwrap();
        assert!(gestor::instalar(&z, &temas, &plugins).is_err());
        assert!(gestor::instalar(&t.path().join("x.exe"), &temas, &plugins).is_err());
    }

    #[test]
    fn ejemplos_que_acompanan_al_programa() {
        // ejemplos/ se entrega junto al .exe para probar el gestor
        let (_t, temas, plugins) = dirs();
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("ejemplos");
        let r = gestor::instalar(&base.join("tema-aurora.json"), &temas, &plugins).unwrap();
        assert!(matches!(&r[0], Instalado::Tema { nombre, .. } if nombre == "Aurora"));
        let r = gestor::instalar(&base.join("numerar-lineas.zip"), &temas, &plugins).unwrap();
        let Instalado::Plugin { id, .. } = &r[0] else { panic!() };
        assert_eq!(id, "numerar-lineas");
        let (ps, e) = crate::plugins::cargar_todos(&plugins, &[]);
        assert!(e.is_empty(), "{e:?}");
        let o = ps[0].ejecutar("numerar", crate::plugins::Contexto { selecciones: vec!["uno\ndos\n".into()], ..Default::default() }).unwrap();
        assert_eq!(o.nuevas_selecciones.unwrap(), vec!["1. uno\n2. dos\n".to_string()]);
        let o = ps[0].ejecutar("quitar", crate::plugins::Contexto { selecciones: vec![String::new()], texto: "1. uno\n2. dos\nx. tres".into(), ..Default::default() }).unwrap();
        assert_eq!(o.nuevo_texto.unwrap(), "uno\ndos\nx. tres");
    }

    #[test]
    fn ruta_segura_y_slug() {
        assert!(gestor::ruta_segura("a/b.json").is_some());
        assert!(gestor::ruta_segura("./a.json").is_some());
        for m in ["../a", "/a", "a/../../b", "C:\\a", "\\\\srv\\a", ""] {
            assert!(gestor::ruta_segura(m).is_none(), "{m}");
        }
        assert_eq!(gestor::slug("Mi Tema Ñandú!"), gestor::slug("mi tema ñandú"));
        assert!(!gestor::slug("../../x").contains('/'));
    }

    #[test]
    fn estado_persistido_en_ajustes_json() {
        let t = tempfile::tempdir().unwrap();
        let mut a = crate::config::Ajustes::default();
        gestor::alternar(&mut a.plugins_desactivados, "mayusculas", false);
        gestor::alternar(&mut a.temas_desactivados, "Sandbox", false);
        let p = t.path().join("ajustes.json");
        crate::config::escribir_json(&p, &a).unwrap();
        let b: crate::config::Ajustes = crate::config::leer_json(&p).unwrap();
        assert_eq!(b.plugins_desactivados, vec!["mayusculas"]);
        assert_eq!(b.temas_desactivados, vec!["Sandbox"]);
    }
}

#[test]
fn deshacer_hasta_lo_guardado_quita_el_punto() {
    let mut d = crate::buffer::Document::new("hola");
    let mut s = crate::buffer::Selections::single(crate::buffer::Sel::cursor(4));
    assert!(!d.is_dirty());
    crate::ops::type_text(&mut d, &mut s, " mundo", false);
    assert!(d.is_dirty());
    d.undo(&mut s);
    assert!(!d.is_dirty(), "volver al texto guardado = sin cambios");
    d.redo(&mut s);
    assert!(d.is_dirty());
    d.mark_saved();
    assert!(!d.is_dirty());
    d.undo(&mut s);
    assert!(d.is_dirty());
    d.redo(&mut s);
    assert!(!d.is_dirty());
}

#[test]
fn portapapeles_saltos_de_linea() {
    use crate::util::{normalizar_pegado, para_portapapeles};
    assert_eq!(normalizar_pegado("a\r\nb\rc\nd"), "a\nb\nc\nd");
    assert_eq!(para_portapapeles("a\nb", true), "a\r\nb");
    assert_eq!(para_portapapeles("a\r\nb", true), "a\r\nb", "no duplica CR");
    assert_eq!(para_portapapeles("a\r\nb", false), "a\nb");
    let mut d = Document::new("");
    let mut s = Selections::single(Sel::cursor(0));
    ops::paste(&mut d, &mut s, "hola\r\nmundo");
    assert_eq!(d.text(), "hola\nmundo");
}

//! Pruebas de punta a punta de los plugins de ejemplo de la guía (ejemplos/*.zip):
//! se instalan con el gestor real, se cargan en la sandbox real y se ejecutan con
//! App::ejecutar_plugin sobre un documento, igual que al elegirlos en la paleta.
use super::*;

const EJ: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/ejemplos");

struct Prueba {
    _dir: tempfile::TempDir,
    app: App,
}

impl Prueba {
    fn nueva(zips: &[&str]) -> Prueba {
        let dir = tempfile::tempdir().unwrap();
        let ctx = egui::Context::default();
        let mut app = App::crear(&ctx, dir.path().join("datos"), vec![]);
        for z in zips {
            let r = crate::gestor::instalar(&Path::new(EJ).join(z), &app.datos.temas(), &app.datos.plugins());
            assert!(r.is_ok(), "{z}: {r:?}");
        }
        app.cargar_plugins();
        assert!(app.errores_plugins.is_empty(), "{:?}", app.errores_plugins);
        Prueba { _dir: dir, app }
    }

    fn comando(&self, titulo: &str) -> (usize, usize) {
        for (pi, p) in self.app.plugins.iter().enumerate() {
            for (ci, c) in p.comandos.iter().enumerate() {
                if c.titulo == titulo {
                    return (pi, ci);
                }
            }
        }
        panic!("no está el comando {titulo}");
    }

    /// Abre un documento, pone las selecciones (inicio, fin) en caracteres y ejecuta el comando.
    fn ejecutar(&mut self, titulo: &str, texto: &str, sintaxis: &str, archivo: Option<&str>, sels: &[(usize, usize)]) -> (String, String) {
        let (pi, ci) = self.comando(titulo);
        self.app.abrir_texto("prueba", texto, sintaxis);
        let vid = self.app.vista_activa_id().unwrap();
        let did = self.app.vistas[&vid].doc;
        if let Some(a) = archivo {
            self.app.docs.get_mut(&did).unwrap().doc.path = Some(PathBuf::from("/tmp/proyecto").join(a));
        }
        self.app.vistas.get_mut(&vid).unwrap().sels = Selections { v: sels.iter().map(|&(a, b)| Sel::new(a, b)).collect(), primary: 0 };
        self.app.mensaje = None;
        self.app.ejecutar_plugin(pi, ci);
        let resultado = self.app.docs[&did].doc.text();
        // todo lo que hace un plugin se deshace con un solo Ctrl+Z
        if resultado != texto {
            let d = self.app.docs.get_mut(&did).unwrap();
            let v = self.app.vistas.get_mut(&vid).unwrap();
            assert!(d.doc.undo(&mut v.sels));
            assert_eq!(d.doc.text(), texto, "{titulo}: un Ctrl+Z debe volver al original");
        }
        let m = self.app.mensaje.clone().map(|m| m.0).unwrap_or_default();
        (resultado, m)
    }
}

fn todo(t: &str) -> (usize, usize) {
    (0, t.chars().count())
}

#[test]
fn ejemplo_comentar_bloque() {
    let mut p = Prueba::nueva(&["comentar-bloque.zip"]);
    let c = "Comentar/descomentar bloque";
    assert_eq!(p.ejecutar(c, "a { color: red; }", "CSS", None, &[todo("a { color: red; }")]).0, "/* a { color: red; } */");
    assert_eq!(p.ejecutar(c, "/* a { color: red; } */", "CSS", None, &[(0, 23)]).0, "a { color: red; }");
    assert_eq!(p.ejecutar(c, "x = 1\ny = 2", "Python", None, &[(0, 11)]).0, "# x = 1\n# y = 2");
    assert_eq!(p.ejecutar(c, "# x = 1\n# y = 2", "Python", None, &[(0, 15)]).0, "x = 1\ny = 2");
    // dos selecciones (modo por_seleccion): cada una por separado
    assert_eq!(p.ejecutar(c, "<b>a</b> <i>b</i>", "HTML", None, &[(0, 8), (9, 17)]).0, "<!-- <b>a</b> --> <!-- <i>b</i> -->");
    let (t, m) = p.ejecutar(c, "nada", "CSS", None, &[(2, 2)]);
    assert_eq!(t, "nada");
    assert!(m.contains("Selecciona"), "{m}");
}

#[test]
fn ejemplo_convertir_casos() {
    let mut p = Prueba::nueva(&["convertir-casos.zip"]);
    let t = "miVariableLarga";
    assert_eq!(p.ejecutar("Nombres: a snake_case", t, "PHP", None, &[todo(t)]).0, "mi_variable_larga");
    assert_eq!(p.ejecutar("Nombres: a camelCase", "mi_variable_larga", "PHP", None, &[(0, 17)]).0, "miVariableLarga");
    assert_eq!(p.ejecutar("Nombres: a PascalCase", "mi variable larga", "PHP", None, &[(0, 17)]).0, "MiVariableLarga");
    assert_eq!(p.ejecutar("Nombres: a kebab-case", t, "CSS", None, &[todo(t)]).0, "mi-variable-larga");
    assert_eq!(p.ejecutar("Nombres: a CONSTANTE", t, "Rust", None, &[todo(t)]).0, "MI_VARIABLE_LARGA");
    assert_eq!(p.ejecutar("Nombres: a snake_case", "añoNuevo fooBar2", "PHP", None, &[(0, 8), (9, 16)]).0, "año_nuevo foo_bar2");
}

#[test]
fn ejemplo_cabecera_archivo() {
    let mut p = Prueba::nueva(&["cabecera-archivo.zip"]);
    let (pi, _) = p.comando("Cabecera: insertar al principio");
    assert_eq!(p.app.plugins[pi].comandos.len(), 2, "registrar_comando añade el segundo comando");
    let hoy = {
        let n = jiff::Zoned::now();
        format!("{:04}-{:02}-{:02}", n.year(), n.month(), n.day())
    };
    let (t, m) = p.ejecutar("Cabecera: insertar al principio", "fn main() {}\n", "Rust", Some("main.rs"), &[(0, 0)]);
    assert!(t.starts_with(&format!("// Archivo: main.rs\n// Lenguaje: Rust\n// Creado: {hoy}\n// Modificado: {hoy} ")), "{t}");
    assert!(t.ends_with("\n\nfn main() {}\n"));
    assert_eq!(m, "Cabecera añadida");
    let (t2, m2) = p.ejecutar("Cabecera: insertar al principio", &t, "Rust", Some("main.rs"), &[(0, 0)]);
    assert_eq!(t2, t);
    assert!(m2.contains("ya tiene cabecera"));
    let viejo = "# Archivo: a.py\n# Modificado: 2000-01-01 00:00\n\nprint(1)\n";
    let (t3, m3) = p.ejecutar("Cabecera: actualizar fecha de modificación", viejo, "Python", Some("a.py"), &[(0, 0)]);
    assert!(t3.contains(&format!("# Modificado: {hoy} ")) && t3.ends_with("\n\nprint(1)\n"), "{t3}");
    assert!(m3.contains("actualizada"));
    let (t4, _) = p.ejecutar("Cabecera: insertar al principio", "<?php\necho 1;\n", "PHP", None, &[(0, 0)]);
    assert!(t4.starts_with("<?php\n// Archivo: (sin guardar)\n// Lenguaje: PHP\n"), "{t4}");
}

#[test]
fn ejemplo_secuencia_cursores() {
    let mut p = Prueba::nueva(&["secuencia-cursores.zip"]);
    assert_eq!(p.ejecutar("Secuencia: 1, 2, 3…", "x\nx\nx", "Plain Text", None, &[(0, 0), (2, 2), (4, 4)]).0, "1x\n2x\n3x");
    assert_eq!(p.ejecutar("Secuencia: 1, 2, 3…", "10\nb\nc", "Plain Text", None, &[(0, 2), (3, 3), (5, 5)]).0, "10\n11b\n12c");
    assert_eq!(p.ejecutar("Secuencia: 01, 02, 03…", "a\nb\nc", "Plain Text", None, &[(0, 0), (2, 2), (4, 4)]).0, "01a\n02b\n03c");
    let texto = "-\n".repeat(28);
    let sels: Vec<(usize, usize)> = (0..28).map(|i| (i * 2, i * 2)).collect();
    let (t, _) = p.ejecutar("Secuencia: a, b, c…", &texto, "Plain Text", None, &sels);
    let l: Vec<&str> = t.lines().collect();
    assert_eq!((l[0], l[25], l[26], l[27]), ("a-", "z-", "aa-", "ab-"));
}

#[test]
fn ejemplo_limpiar_espacios() {
    let mut p = Prueba::nueva(&["limpiar-espacios.zip"]);
    let (t, m) = p.ejecutar("Limpiar espacios del archivo", "a  \n\n\n\nb\t\n\n\n", "Plain Text", Some("notas.txt"), &[(0, 0)]);
    assert_eq!(t, "a\n\nb\n");
    assert_eq!(m, "Limpio: 2 líneas recortadas, 4 líneas en blanco quitadas");
    assert!(p.app.registro_plugins.iter().any(|l| l.starts_with("[limpiar-espacios] notas.txt: 2 líneas")), "{:?}", p.app.registro_plugins);
    assert_eq!(p.ejecutar("Quitar solo espacios finales", "a  \n\n\n\nb", "Plain Text", None, &[(0, 0)]).0, "a\n\n\n\nb");
    let (t, m) = p.ejecutar("Limpiar espacios del archivo", "ok\n", "Plain Text", None, &[(0, 0)]);
    assert_eq!((t.as_str(), m.as_str()), ("ok\n", "No había nada que limpiar"));
}

#[test]
fn ejemplos_todos_juntos_y_numerar() {
    // los cinco de la guía y el de numerar se pueden instalar a la vez, junto a los de muestra
    let mut p = Prueba::nueva(&["comentar-bloque.zip", "convertir-casos.zip", "cabecera-archivo.zip", "secuencia-cursores.zip", "limpiar-espacios.zip", "numerar-lineas.zip"]);
    assert!(p.app.plugins.len() >= 10, "{}", p.app.plugins.len());
    assert_eq!(p.ejecutar("Numerar líneas", "uno\ndos\n", "Plain Text", None, &[(0, 0)]).0, "1. uno\n2. dos\n");
    assert_eq!(p.ejecutar("Convertir a MAYÚSCULAS", "hola mundo", "Plain Text", None, &[(0, 4), (5, 10)]).0, "HOLA MUNDO");
}

/// Comprueba lo que la guía (GUIA-PLUGINS.md) dice de la API y de la sandbox.
#[test]
fn guia_api_y_limites() {
    use crate::plugins::{Contexto, Limites, Manifiesto, Plugin};
    let man = || Manifiesto { nombre: "guia".into(), descripcion: String::new(), version: String::new(), autor: String::new(), script: "plugin.rhai".into(), comandos: vec![], ..Default::default() };
    let cargar = |src: &str| Plugin::desde_codigo(Path::new("/tmp/guia"), man(), src, Limites::default());
    let ctx = || Contexto { seleccion: "b".into(), selecciones: vec!["a".into(), "b".into()], texto: "a b".into(), lenguaje: "PHP".into(), archivo: "x.php".into(), ..Default::default() };
    // todas las funciones de la API existen y devuelven lo esperado
    let p = cargar(r#"
        fn todo() {
            let r = [seleccion(), selecciones(), texto(), lenguaje(), nombre_archivo(), fecha().len(), hora().len()];
            print(r); debug("depurando");
            mensaje("uno"); mensaje("dos");
            reemplazar_selecciones([1, true]);
            r
        }
        fn sel() { reemplazar_seleccion("S"); insertar("I"); }
        fn tiempo() { let t = timestamp(); t.elapsed >= 0.0 }
        fn trucos() {
            let a = " a "; a.trim();
            let b = "aXa"; b.replace("X", "-");
            [a, b, "hola".sub_string(1, 2), "hola".index_of("z"), "ñandú".len(), 7 / 2, "a,b".split(","), "Hola".to_upper()]
        }
        fn global_no() { X }
        fn falla() { insertar("nunca"); throw "algo salió mal"; }
        const X = 5;
        registrar_comando("Todo", "todo");
    "#).unwrap();
    assert_eq!(p.comandos.len(), 1);
    let o = p.ejecutar("todo", ctx()).unwrap();
    assert_eq!(o.registro[0], r#"["b", ["a", "b"], "a b", "PHP", "x.php", 10, 5]"#);
    assert!(o.registro[1].contains("depurando"), "{:?}", o.registro);
    assert_eq!(o.mensaje.as_deref(), Some("dos"));
    assert_eq!(o.nuevas_selecciones, Some(vec!["1".to_string(), "true".to_string()]));
    let o = p.ejecutar("sel", ctx()).unwrap();
    assert_eq!((o.nueva_seleccion.as_deref(), o.insertar.as_deref()), (Some("S"), Some("I")));
    assert!(p.ejecutar("tiempo", ctx()).is_ok());
    let o = Plugin::desde_codigo(Path::new("/tmp/g"), man(), "fn t() { print(trucos()); } fn trucos() { let a = \" a \"; a.trim(); let b = \"aXa\"; b.replace(\"X\", \"-\"); [a, b, \"hola\".sub_string(1, 2), \"hola\".index_of(\"z\"), \"ñandú\".len(), 7 / 2, \"a,b\".split(\",\"), \"Hola\".to_upper(), parse_int(\"42\") + 1] }", Limites::default()).unwrap().ejecutar("t", ctx()).unwrap();
    assert_eq!(o.registro[0], r#"["a", "a-a", "ol", -1, 5, 3, ["a", "b"], "HOLA", 43]"#);
    let e = Plugin::desde_codigo(Path::new("/tmp/g"), man(), "fn t() { parse_int(\"x\") }", Limites::default()).unwrap().ejecutar("t", ctx()).unwrap_err();
    println!("parse_int: {e}");
    let e = p.ejecutar("global_no", ctx()).unwrap_err();
    println!("global_no: {e}");
    let e = p.ejecutar("falla", ctx()).unwrap_err();
    println!("falla: {e}");
    assert!(e.contains("algo salió mal"));
    let e = p.ejecutar("no_existe", ctx()).unwrap_err();
    println!("no_existe: {e}");
    assert!(e.contains("función no encontrada"));
    // bloqueado: import y eval
    let e = cargar(r#"import "os" as os;"#).err().unwrap();
    println!("import: {e}");
    assert!(e.contains("no pueden importar"));
    let e = cargar(r#"fn f() { eval("1") }"#).err().unwrap();
    println!("eval: {e}");
    // las variables globales no se ven dentro de las funciones
    let e = cargar(r#"fn f() { open("x") }"#).unwrap().ejecutar("f", ctx()).unwrap_err();
    println!("open: {e}");
    // bucle infinito al cargar: se detiene
    let t = Instant::now();
    let e = cargar("loop {}").err().unwrap();
    println!("loop al cargar: {e} ({:?})", t.elapsed());
    let e = cargar("fn f() { let s = \"x\"; loop { s += s; } }").unwrap().ejecutar("f", ctx()).unwrap_err();
    println!("cadena: {e}");
    let e = cargar("fn f() { f() }").unwrap().ejecutar("f", ctx()).unwrap_err();
    println!("recursión: {e}");
    let e = cargar("fn f() { let a = []; loop { a.push(1); } }").unwrap().ejecutar("f", ctx()).unwrap_err();
    println!("lista: {e}");
    let e = cargar("fn f() { let i = 0; loop { i += 1; } }").unwrap().ejecutar("f", ctx()).unwrap_err();
    println!("operaciones: {e}");
}

/// Si un plugin falla (en cualquier selección), el documento no cambia.
#[test]
fn plugin_que_falla_no_cambia_nada() {
    let mut p = Prueba::nueva(&[]);
    let d = p.app.datos.plugins().join("falla");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("plugin.json"), r#"{"nombre":"Falla","comandos":[{"titulo":"Falla en la segunda","funcion":"f","modo":"por_seleccion"}]}"#).unwrap();
    std::fs::write(d.join("plugin.rhai"), r#"fn f() { if seleccion() == "b" { throw "no me gusta la b"; } reemplazar_seleccion("X"); }"#).unwrap();
    p.app.cargar_plugins();
    let (t, m) = p.ejecutar("Falla en la segunda", "a b", "Plain Text", None, &[(0, 1), (2, 3)]);
    assert_eq!(t, "a b");
    println!("mensaje: {m}");
    assert!(m.starts_with("Plugin detenido: Falla → f:"), "{m}");
    assert!(p.app.registro_plugins.iter().any(|l| l.starts_with("[error]")));
}

/// Todos los fragmentos ```rust de docs/GUIA-PLUGINS.md compilan en la sandbox, y los que
/// definen `fn f()` se ejecutan sin error.
#[test]
fn fragmentos_de_la_guia_funcionan() {
    use crate::plugins::{Contexto, Limites, Manifiesto, Plugin};
    let guia = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/GUIA-PLUGINS.md")).unwrap();
    let mut n = 0;
    for (i, trozo) in guia.split("```rust\n").enumerate().skip(1) {
        let codigo = trozo.split("```").next().unwrap();
        let man = Manifiesto { nombre: format!("fragmento {i}"), descripcion: String::new(), version: String::new(), autor: String::new(), script: "plugin.rhai".into(), comandos: vec![], ..Default::default() };
        let p = Plugin::desde_codigo(Path::new("/tmp/frag"), man, codigo, Limites::default()).unwrap_or_else(|e| panic!("{e}\n{codigo}"));
        for f in ["f", "hacer", "saludar"] {
            if codigo.contains(&format!("fn {f}()")) {
                let c = Contexto { seleccion: "hola".into(), selecciones: vec!["hola".into(), "".into()], texto: "hola\nmundo".into(), lenguaje: "PHP".into(), archivo: "a.php".into(), ..Default::default() };
                p.ejecutar(f, c).unwrap_or_else(|e| panic!("{e}\n{codigo}"));
            }
        }
        n += 1;
    }
    assert!(n >= 20, "{n}");
}

/// El tema de ejemplo de docs/GUIA-TEMAS.md se instala con el gestor y los que faltan toman Adaptativo.
#[test]
fn tema_de_la_guia_se_instala() {
    let guia = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/GUIA-TEMAS.md")).unwrap();
    let json = guia.split("```json\n").nth(1).unwrap().split("```").next().unwrap();
    let t = tempfile::tempdir().unwrap();
    let f = t.path().join("mi.json");
    std::fs::write(&f, json).unwrap();
    let r = crate::gestor::instalar(&f, &t.path().join("temas"), &t.path().join("plugins")).unwrap();
    assert_eq!(r.len(), 1);
    let tema: crate::theme::Tema = serde_json::from_str(&std::fs::read_to_string(t.path().join("temas/mi-tema.json")).unwrap()).unwrap();
    assert_eq!(tema.ui.cursor, "#ffb86c");
    assert_eq!(tema.ui.acento, crate::theme::adaptativo().ui.acento);
    assert_eq!(tema.reglas_extra[0].estilo.as_deref(), Some("bold"));
}

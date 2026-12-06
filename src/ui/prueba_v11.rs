//! Pruebas de los cuatro apartados de Tintero 1.1: plugins (eventos, estado, atajos, cursor, diálogos),
//! vista previa, autocompletado y plegado.
use super::*;
use crate::plugins::{Contexto, Limites, Manifiesto, Plugin};

fn app_tmp() -> (tempfile::TempDir, App, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let app = App::crear(&ctx, dir.path().join("datos"), vec![]);
    (dir, app, ctx)
}

fn instala(app: &mut App, id: &str, json: &str, rhai: &str) {
    let d = app.datos.plugins().join(id);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("plugin.json"), json).unwrap();
    std::fs::write(d.join("plugin.rhai"), rhai).unwrap();
    app.cargar_plugins();
    assert!(app.errores_plugins.is_empty(), "{:?}", app.errores_plugins);
}

fn run_frames(ctx: &egui::Context, app: &mut App, n: usize) {
    for i in 0..n {
        let mut raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 800.0))), ..Default::default() };
        raw.time = Some(i as f64 * 0.05);
        let mut out = ctx.run_ui(raw, |ui| {
            let c = ui.ctx().clone();
            app.frame(&c, ui);
        });
        out.textures_delta.clear();
    }
}

#[test]
fn hooks_antes_de_guardar_y_estado_y_cursor() {
    let (_t, mut app, _ctx) = app_tmp();
    instala(
        &mut app,
        "sello",
        r#"{"nombre":"Sello","eventos":{"antes_de_guardar":"antes"},"comandos":[{"titulo":"Ir al final","funcion":"final"}]}"#,
        r#"
            fn antes() {
                let t = texto();
                if !t.contains("SELLO") {
                    reemplazar_texto(t + "\nSELLO " + fecha());
                }
                estado_escribir("veces", "" + (if estado_leer("veces") == "" { 0 } else { parse_int(estado_leer("veces")) } + 1));
            }
            fn final() {
                let n = texto().len();
                ir_a(9999, 1);
                mensaje("fin");
            }
        "#,
    );
    app.abrir_texto("a.rs", "fn main() {}\n", "Rust");
    let vid = app.vista_activa_id().unwrap();
    let did = app.vistas[&vid].doc;
    let ruta = _t.path().join("a.rs");
    assert!(app.guardar_doc_en(did, &ruta));
    let t = app.docs[&did].doc.text();
    assert!(t.contains("SELLO "), "{t}");
    // un solo paso de deshacer quita el sello (y no hay más cambios de guardado)
    {
        let d = app.docs.get_mut(&did).unwrap();
        let v = app.vistas.get_mut(&vid).unwrap();
        assert!(d.doc.undo(&mut v.sels));
        assert_eq!(d.doc.text(), "fn main() {}\n");
    }
    // estado persistente
    let (pi, _) = comando(&app, "Ir al final");
    let est = app.plugins[pi].ejecutar("antes", Contexto { texto: "fn main() {}\n".into(), ..Default::default() }).unwrap();
    let _ = est;
    // recargar y leer
    app.cargar_plugins();
    let p = app.plugins.iter().find(|p| p.id == "sello").unwrap();
    // el estado se guardó en la primera ejecución al guardar
    p.cargar_estado();
    let out = p.ejecutar("final", Contexto { texto: "a\nb\nc".into(), linea: 1, columna: 1, ..Default::default() }).unwrap();
    // "veces" al menos 1
    let veces = {
        // via a tiny read
        let st = std::fs::read_to_string(app.datos.raiz.join("plugins_estado/sello.json")).unwrap_or_default();
        st
    };
    assert!(veces.contains("veces"), "{veces}");
    assert!(out.ir_a.is_some());
}

fn comando(app: &App, titulo: &str) -> (usize, usize) {
    for (pi, p) in app.plugins.iter().enumerate() {
        for (ci, c) in p.comandos.iter().enumerate() {
            if c.titulo == titulo {
                return (pi, ci);
            }
        }
    }
    panic!("no está {titulo}");
}

#[test]
fn atajo_de_plugin_y_conflicto_con_integrado_y_altgr() {
    let (_t, mut app, _ctx) = app_tmp();
    instala(
        &mut app,
        "atajosdemo",
        r#"{"nombre":"A","comandos":[
            {"titulo":"Bien","funcion":"f","atajo":"Ctrl+Mayús+J"},
            {"titulo":"Choque","funcion":"g","atajo":"Ctrl+S"},
            {"titulo":"AltGr","funcion":"h","atajo":"Ctrl+Alt+2"}
        ]}"#,
        "fn f() { mensaje(\"ok\"); } fn g() {} fn h() {}",
    );
    assert!(app.avisos_atajos.iter().any(|a| a.contains("Ctrl+S") || a.contains("archivo.guardar")), "{:?}", app.avisos_atajos);
    assert!(app.avisos_atajos.iter().any(|a| a.contains("AltGr") || a.contains("Ctrl+Alt")), "{:?}", app.avisos_atajos);
    let efe = app.atajos_plugins_efectivos();
    let textos: Vec<_> = efe.iter().map(|(a, id)| (a.texto(), id.clone())).collect();
    assert!(textos.iter().any(|(t, _)| t.contains("Ctrl+Mayús+J")), "{textos:?}");
    assert!(!textos.iter().any(|(t, _)| t == "Ctrl+S" || t.ends_with("+S") && t.starts_with("Ctrl+") && !t.contains("Mayús")), "{textos:?}");
}

#[test]
fn pedir_texto_reanuda_y_un_deshacer() {
    let (_t, mut app, _ctx) = app_tmp();
    instala(
        &mut app,
        "pregunta",
        r#"{"nombre":"P","comandos":[{"titulo":"Preguntar","funcion":"f"}]}"#,
        r#"fn f() { let n = pedir_texto("Nombre", "¿Cómo te llamas?", "Ana"); insertar("Hola " + n); }"#,
    );
    app.abrir_texto("x", "", "Plain Text");
    let (pi, ci) = comando(&app, "Preguntar");
    app.ejecutar_plugin(pi, ci);
    assert!(app.peticion_plugin.is_some());
    assert!(app.dialogos.iter().any(|d| matches!(d, Dialogo::Entrada { .. })));
    // aún no se ha escrito nada
    let vid = app.vista_activa_id().unwrap();
    let did = app.vistas[&vid].doc;
    assert_eq!(app.docs[&did].doc.text(), "");
    app.dialogos.clear();
    app.continuar_plugin_con("Ana".into());
    assert_eq!(app.docs[&did].doc.text(), "Hola Ana");
    let v = app.vistas.get_mut(&vid).unwrap();
    let d = app.docs.get_mut(&did).unwrap();
    assert!(d.doc.undo(&mut v.sels));
    assert_eq!(d.doc.text(), "");
}

#[test]
fn cursor_y_seleccion_api() {
    let p = Plugin::desde_codigo(
        Path::new("/tmp/cur"),
        Manifiesto { nombre: "c".into(), ..Default::default() },
        "fn f() { seleccionar(2, 1, 2, 5); anadir_cursor(3, 1); ir_a(1, 1); }",
        Limites::default(),
    )
    .unwrap();
    // ir_a se aplica después de seleccionar en el motor (solo rellena el contexto);
    // ambos campos quedan en la salida: ir_a pisa en la UI. Aquí comprobamos la salida cruda.
    let out = p.ejecutar("f", Contexto { texto: "aaa\nbbbb\ncccc".into(), ..Default::default() }).unwrap();
    assert_eq!(out.seleccionar, Some((2, 1, 2, 5)));
    assert_eq!(out.anadir_cursores, vec![(3, 1)]);
    assert_eq!(out.ir_a, Some((1, 1)));
}

#[test]
fn autocompletado_y_cierre_html_en_el_documento() {
    let (_t, mut app, ctx) = app_tmp();
    app.abrir_texto("a.html", "<div", "HTML");
    let vid = app.vista_activa_id().unwrap();
    let did = app.vistas[&vid].doc;
    // escribe '>'
    {
        let v = app.vistas.get_mut(&vid).unwrap();
        let d = app.docs.get_mut(&did).unwrap();
        v.sels = Selections::single(Sel::cursor(d.doc.len()));
        crate::ops::type_text(&mut d.doc, &mut v.sels, ">", true);
        if let Some((ins, cur)) = crate::completar::auto_cierre_etiqueta(&d.doc, v.sels.primary().head, ">") {
            let h = v.sels.primary().head;
            d.doc.apply(&mut v.sels, vec![crate::buffer::Edit { start: h, end: h, text: ins, sel_anchor: cur, sel_head: cur }], crate::buffer::EditKind::Typing);
        }
    }
    assert_eq!(app.docs[&did].doc.text(), "<div></div>");
    // autocompletado de palabra + keyword
    app.abrir_texto("b.rs", "fn calcular_total() {\n    cal\n}\n", "Rust");
    let vid = app.vista_activa_id().unwrap();
    let did = app.vistas[&vid].doc;
    let d = &app.docs[&did].doc;
    let pos = d.text().find("cal\n").unwrap() + 3;
    let t = d.text();
    let est = crate::completar::sugerencias(d, pos, &[&t], &app.snippets, 20);
    assert!(est.items.iter().any(|i| i.texto == "calcular_total"), "{:?}", est.items);
    let _ = ctx;
}

#[test]
fn plegado_todo_y_la_busqueda_despliega() {
    let (_t, mut app, _ctx) = app_tmp();
    let src = "fn a() {\n    uno();\n    dos();\n}\n\nfn b() {\n    tres();\n}\n";
    app.abrir_texto("a.rs", src, "Rust");
    app.plegar_activo(false, true);
    let vid = app.vista_activa_id().unwrap();
    let did = app.vistas[&vid].doc;
    let p = &app.docs[&did].plegados;
    assert!(!p.is_empty(), "{p:?}");
    assert!(crate::plegado::linea_oculta(p, 1), "{p:?}");
    // ir a una línea oculta (buscar) la despliega
    app.busqueda.texto = "dos".into();
    app.busqueda.visible = true;
    app.buscar_siguiente(false);
    let p = &app.docs[&did].plegados;
    let pos = app.vistas[&vid].sels.primary().head;
    assert!(!crate::plegado::linea_oculta(p, app.docs[&did].doc.line_of(pos)), "sigue oculta {p:?}");
}

#[test]
fn vista_previa_markdown_y_html() {
    let md = crate::marcado::de_markdown("# Hola\n\nPárrafo con **negrita** y una [web](https://example.com).\n\n- a\n- b\n");
    assert!(md.iter().any(|b| matches!(b, crate::marcado::Bloque::Encabezado { nivel: 1, .. })));
    let html = crate::marcado::de_html("<h1>Hola</h1><p>x</p>");
    assert!(html.iter().any(|b| matches!(b, crate::marcado::Bloque::Encabezado { nivel: 1, .. })));
    let (_t, mut app, ctx) = app_tmp();
    app.abrir_texto("n.md", "# Hola\n", "Markdown");
    assert!(!app.vista_previa);
    app.ejecutar(&ctx, "ver.vista_previa");
    assert!(app.vista_previa);
    app.ejecutar(&ctx, "ver.vista_previa");
    assert!(!app.vista_previa);
    run_frames(&ctx, &mut app, 2);
}

#[test]
fn autocompletado_se_puede_desactivar() {
    let (_t, mut app, ctx) = app_tmp();
    assert!(app.ajustes.autocompletado);
    app.ejecutar(&ctx, "ver.autocompletado");
    assert!(!app.ajustes.autocompletado);
}

#[test]
fn ejemplos_nuevos_de_la_guia() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut app = App::crear(&ctx, dir.path().join("datos"), vec![]);
    let ej = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/ejemplos"));
    for z in ["notas-de-archivo.zip", "sello-al-guardar.zip", "ir-a-simbolo.zip"] {
        let r = crate::gestor::instalar(&ej.join(z), &app.datos.temas(), &app.datos.plugins());
        assert!(r.is_ok(), "{z}: {r:?}");
    }
    app.cargar_plugins();
    assert!(app.errores_plugins.is_empty(), "{:?}", app.errores_plugins);

    // sello al guardar
    app.abrir_texto("main.rs", "fn main() {}
", "Rust");
    let vid = app.vista_activa_id().unwrap();
    let did = app.vistas[&vid].doc;
    let ruta = dir.path().join("main.rs");
    assert!(app.guardar_doc_en(did, &ruta));
    let t = app.docs[&did].doc.text();
    assert!(t.contains("Guardado:"), "{t}");
    assert!(t.contains("fn main()"), "{t}");

    // ir a símbolo, con la respuesta ya preparada
    app.abrir_texto("lib.rs", "fn alfa() {}

fn beta() {}
", "Rust");
    let (pi, ci) = comando(&app, "Ir a símbolo…");
    app.ejecutar_plugin_con(pi, ci, vec!["3: beta".into()]);
    let vid = app.vista_activa_id().unwrap();
    let lin = app.docs[&app.vistas[&vid].doc].doc.line_of(app.vistas[&vid].sels.primary().head);
    assert_eq!(lin, 2, "debería estar en beta (línea 3, índice 2)");

    // notas: pide texto, se reanuda y queda guardado el estado
    let (pi, ci) = comando(&app, "Editar nota de este archivo");
    app.ejecutar_plugin(pi, ci);
    assert!(app.peticion_plugin.is_some());
    app.dialogos.clear();
    app.continuar_plugin_con("revisar tipos".into());
    let st = std::fs::read_to_string(app.datos.raiz.join("plugins_estado/notas-de-archivo.json")).unwrap();
    assert!(st.contains("revisar tipos"), "{st}");
}

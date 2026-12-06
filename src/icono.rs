//! Icono de Tintero (un tintero con pluma) dibujado en código; lo usan la ventana y build.rs.
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

fn color(r: u8, g: u8, b: u8) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8(r, g, b, 255));
    p.anti_alias = true;
    p
}

fn redondeado(x: f32, y: f32, w: f32, h: f32, r: f32) -> tiny_skia::Path {
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish().unwrap()
}

pub fn icono(size: u32) -> Pixmap {
    let mut pm = Pixmap::new(size, size).unwrap();
    let s = size as f32 / 256.0;
    let t = Transform::from_scale(s, s);
    // fondo: cuadrado redondeado pizarra
    pm.fill_path(&redondeado(8.0, 8.0, 240.0, 240.0, 48.0), &color(0x30, 0x38, 0x41), FillRule::Winding, t, None);
    // cuerpo del tintero
    let mut pb = PathBuilder::new();
    pb.move_to(62.0, 120.0);
    pb.quad_to(60.0, 104.0, 84.0, 100.0);
    pb.line_to(172.0, 100.0);
    pb.quad_to(196.0, 104.0, 194.0, 120.0);
    pb.line_to(200.0, 196.0);
    pb.quad_to(200.0, 214.0, 182.0, 214.0);
    pb.line_to(74.0, 214.0);
    pb.quad_to(56.0, 214.0, 56.0, 196.0);
    pb.close();
    let cuerpo = pb.finish().unwrap();
    pm.fill_path(&cuerpo, &color(0x1d, 0x24, 0x2c), FillRule::Winding, t, None);
    let mut st = Stroke::default();
    st.width = 7.0;
    pm.stroke_path(&cuerpo, &color(0x5f, 0xb3, 0xb3), &st, t, None);
    // tinta
    if let Some(r) = Rect::from_xywh(70.0, 150.0, 116.0, 50.0) {
        let mut pb = PathBuilder::new();
        pb.push_rect(r);
        let mut p = color(0x66, 0x99, 0xcc);
        p.set_color(Color::from_rgba8(0x66, 0x99, 0xcc, 200));
        pm.fill_path(&pb.finish().unwrap(), &p, FillRule::Winding, t, None);
    }
    // cuello
    pm.fill_path(&redondeado(98.0, 78.0, 60.0, 26.0, 6.0), &color(0x5f, 0xb3, 0xb3), FillRule::Winding, t, None);
    // pluma (naranja, como el cursor)
    let mut pb = PathBuilder::new();
    pb.move_to(128.0, 128.0);
    pb.quad_to(150.0, 70.0, 214.0, 30.0);
    pb.quad_to(196.0, 92.0, 136.0, 132.0);
    pb.close();
    pm.fill_path(&pb.finish().unwrap(), &color(0xf9, 0xae, 0x58), FillRule::Winding, t, None);
    let mut pb = PathBuilder::new();
    pb.move_to(130.0, 130.0);
    pb.line_to(200.0, 46.0);
    let mut st2 = Stroke::default();
    st2.width = 3.0;
    pm.stroke_path(&pb.finish().unwrap(), &color(0xc6, 0x6e, 0x2a), &st2, t, None);
    pm
}

/// RGBA sin premultiplicar (para la ventana).
#[allow(dead_code)]
pub fn icono_rgba(size: u32) -> Vec<u8> {
    icono(size).pixels().iter().flat_map(|p| {
        let c = p.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    }).collect()
}

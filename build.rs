// Genera el icono (dibujado en código) y lo incrusta en el .exe junto con el manifiesto y la versión.
#[path = "src/icono.rs"]
mod icono;
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/icono.rs");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    // .ico con entradas PNG
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 128, 256];
    let pngs: Vec<Vec<u8>> = sizes.iter().map(|&s| icono::icono(s).encode_png().unwrap()).collect();
    let mut ico = vec![0u8, 0, 1, 0];
    ico.extend((sizes.len() as u16).to_le_bytes());
    let mut off = 6 + 16 * sizes.len() as u32;
    for (i, &s) in sizes.iter().enumerate() {
        let b = if s >= 256 { 0u8 } else { s as u8 };
        ico.extend([b, b, 0, 0]);
        ico.extend(1u16.to_le_bytes());
        ico.extend(32u16.to_le_bytes());
        ico.extend((pngs[i].len() as u32).to_le_bytes());
        ico.extend(off.to_le_bytes());
        off += pngs[i].len() as u32;
    }
    for p in &pngs {
        ico.extend(p);
    }
    let ico_path = out.join("app.ico");
    fs::write(&ico_path, &ico).unwrap();
    fs::write(out.join("app_256.png"), &pngs[sizes.len() - 1]).unwrap();

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/app.manifest");
    let fwd = |p: &PathBuf| p.to_string_lossy().replace('\\', "/");
    let ver = env::var("CARGO_PKG_VERSION").unwrap();
    let v: Vec<&str> = ver.split('.').collect();
    let rc = format!(
        r#"1 ICON "{ico}"
1 24 "{man}"
1 VERSIONINFO
FILEVERSION {a},{b},{c},0
PRODUCTVERSION {a},{b},{c},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "0C0A04B0"
    BEGIN
      VALUE "CompanyName", "Tintero"
      VALUE "FileDescription", "Tintero: editor de código portable"
      VALUE "FileVersion", "{ver}"
      VALUE "InternalName", "Tintero"
      VALUE "OriginalFilename", "Tintero.exe"
      VALUE "ProductName", "Tintero"
      VALUE "ProductVersion", "{ver}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0C0A, 1200
  END
END
"#,
        ico = fwd(&ico_path),
        man = fwd(&manifest),
        a = v[0],
        b = v[1],
        c = v[2],
        ver = ver
    );
    let rc_path = out.join("app.rc");
    // UTF-8 con BOM para que zig rc lea bien las tildes
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend(rc.as_bytes());
    fs::write(&rc_path, bytes).unwrap();
    let obj = out.join("app_res.obj");
    // El icono y la versión se incrustan con «zig rc». Si zig no está instalado (p. ej. al
    // compilar directamente en Windows), el programa se compila igual, solo que sin icono.
    let st = Command::new("zig")
        .args(["rc", "/:output-format", "coff", "/:target", "x64", "/:auto-includes", "none", "/fo"])
        .arg(&obj)
        .arg("--")
        .arg(&rc_path)
        .status();
    match st {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg-bins={}", obj.display()),
        _ => println!("cargo:warning=zig no disponible: Tintero.exe se compila sin icono ni datos de versión"),
    }
}

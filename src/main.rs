#![cfg_attr(windows, windows_subsystem = "windows")]
fn main() {
    let archivos: Vec<std::path::PathBuf> = std::env::args_os().skip(1).map(std::path::PathBuf::from).collect();
    tintero::ui::run(archivos);
}

//! Prueba sin ventana del terminal integrado (ConPTY): abre el shell, escribe una orden y muestra la pantalla.
fn main() {
    let dir = std::env::args().nth(1).map(std::path::PathBuf::from).unwrap_or_else(|| std::env::temp_dir());
    let prog = tintero::terminal::shell_por_defecto("");
    println!("shell: {prog}");
    let mut t = tintero::terminal::Terminal::abrir(&prog, Some(&dir), 24, 100).expect("abrir");
    let espera = |t: &mut tintero::terminal::Terminal, ms: u64| {
        let fin = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        while std::time::Instant::now() < fin {
            t.bombear();
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    };
    espera(&mut t, 4000);
    println!("--- pantalla tras arrancar ---\n{}", t.parser.screen().contents());
    t.escribir(b"echo hola-desde-tintero > prueba_terminal.txt\r");
    espera(&mut t, 3000);
    println!("--- pantalla tras la orden ---\n{}", t.parser.screen().contents());
    println!("archivo creado: {}", dir.join("prueba_terminal.txt").exists());
}

//! gh.rs · hablar con GitHub sin que un 410 o un 403 se confundan con otra cosa (CLI de la librería).
//!
//! Par Rust de `equipo/habilidades/gh.py` como programa: es una librería y se
//! importa desde otros scripts (`taller_cargo::gh`); aquí solo quedan
//! `--autoprueba` y `--help`, como el original.

use std::process::ExitCode;
use taller_cargo::gh;

const DOCTEST: &str = r#"Hablar con GitHub sin que un 410 o un 403 se confundan con otra cosa.

Cada error de este proyecto costó tiempo por lo mismo: la API devolvía un mensaje claro y el turno
seguía adelante como si fuera un fallo de red. Aquí los casos están separados y con su salida.
"#;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--autoprueba") {
        return ExitCode::from(gh::autoprueba() as u8);
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{DOCTEST}");
        println!();
        return ExitCode::from(0);
    }
    print!("{DOCTEST}");
    println!();
    println!("gh.py es una librería: se importa desde otros scripts. Usa --autoprueba o --help.");
    ExitCode::from(2)
}

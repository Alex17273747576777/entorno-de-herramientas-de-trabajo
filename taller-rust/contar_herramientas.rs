//! contar_herramientas.rs · la cifra de herramientas sale de un archivo, no de la memoria.
//!
//! Regla de conteo (la misma de la casa): una HERRAMIENTA es un `.py` (aquí, un fichero
//! fuente) con bloque `if __name__ == "__main__"`; lo demás son MÓDULOS que ella usa.
//!
//! Qué hace : recorre una carpeta (recursiva) y cuenta programas y módulos, con su lista.
//! Qué no hace: no decide si un programa sirve; cuenta lo que hay y si no hay nada lo dice.
//!
//! Uso: contar_herramientas [CARPETA]

use std::fs;
use std::path::{Path, PathBuf};

/// Devuelve (programas, modulos) con las rutas relativas ordenadas.
pub fn contar(carpeta: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut programas = Vec::new();
    let mut modulos = Vec::new();
    recorre(carpeta, carpeta, &mut programas, &mut modulos);
    programas.sort();
    modulos.sort();
    (programas, modulos)
}

fn recorre(base: &Path, actual: &Path, programas: &mut Vec<PathBuf>, modulos: &mut Vec<PathBuf>) {
    let Ok(entradas) = fs::read_dir(actual) else { return };
    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        if ruta.is_dir() {
            let nombre = ruta.file_name().map(|n| n.to_owned()).unwrap_or_default();
            if nombre != std::ffi::OsStr::new(".git") && nombre != std::ffi::OsStr::new("__pycache__") {
                recorre(base, &ruta, programas, modulos);
            }
        } else if ruta.extension().map(|e| e == "py").unwrap_or(false) {
            let texto = fs::read_to_string(&ruta).unwrap_or_default();
            let rel = ruta.strip_prefix(base).unwrap_or(&ruta).to_path_buf();
            if texto.contains("__main__") {
                programas.push(rel);
            } else {
                modulos.push(rel);
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let carpeta = Path::new(if args.len() > 1 { args[1].as_str() } else { "." });
    let (programas, modulos) = contar(carpeta);
    println!(
        "herramientas (programas): {} · módulos: {} · ficheros: {} · carpeta: {}",
        programas.len(),
        modulos.len(),
        programas.len() + modulos.len(),
        carpeta.display()
    );
    for p in &programas {
        println!("  · {}", p.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distingue_programa_de_modulo() {
        let dir = std::env::temp_dir().join(format!("ch-rust-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("uno.py"), "if __name__ == \"__main__\":\n    pass\n").unwrap();
        fs::write(dir.join("dos.py"), "X = 1\n").unwrap();
        let (p, m) = contar(&dir);
        assert_eq!(p.len(), 1, "uno.py es programa");
        assert_eq!(m.len(), 1, "dos.py es módulo");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn un_programa_sin_main_deja_de_contarse() {
        let dir = std::env::temp_dir().join(format!("ch-rust2-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("uno.py"), "X = 1\n").unwrap();
        let (p, _) = contar(&dir);
        assert_eq!(p.len(), 0, "sin __main__ no es programa");
        let _ = fs::remove_dir_all(&dir);
    }
}

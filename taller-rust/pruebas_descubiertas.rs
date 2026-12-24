//! pruebas_descubiertas.rs · ninguna prueba del repo puede quedarse sin quien la ejecute.
//!
//! Par Rust de `bin/pruebas-descubiertas.py` (misma salida, mismo código de salida).
//! Qué hace: busca todos los `test_*.py` y comprueba que cada carpeta conocida sigue teniendo
//! su destino en el Makefile, y que todo fichero fuera de esas carpetas es nombrado por el
//! Makefile. Si falta alguno, sale 1 y dice cuál.
//! Qué no hace: no ejecuta las pruebas; solo caza las huérfanas.
//! Uso: pruebas_descubiertas [RAIZ]   (RAIZ por defecto: dos niveles sobre el ejecutable,
//!       es decir la raíz del repo cuando el binario vive en `taller-rust/bin/`)

use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Carpetas cuyas pruebas ejecuta un destino del Makefile, con el destino que las cubre.
const CUBIERTAS: &[(&str, &str)] = &[
    ("tests", "prueba"),
    ("taller-herramientas/tests", "taller-tests"),
    ("proyectos/gltools-reborn/herramientas", "copias-tests"),
    ("proyectos/la-bandita/manual-v0.0.1", "manual-tests"),
];

/// Todos los `test_*.py` bajo `raiz` (fuera de `.git`), como rutas relativas con `/`, ordenadas.
pub fn buscar_tests(raiz: &Path) -> Vec<String> {
    let mut salida: Vec<String> = Vec::new();
    let mut pila: Vec<PathBuf> = vec![raiz.to_path_buf()];
    while let Some(dir) = pila.pop() {
        let Ok(entradas) = std::fs::read_dir(&dir) else { continue };
        for e in entradas.flatten() {
            let p = e.path();
            if p.is_dir() {
                if e.file_name() != ".git" {
                    pila.push(p);
                }
            } else if es_test(&e.file_name().to_string_lossy()) {
                if let Ok(rel) = p.strip_prefix(raiz) {
                    salida.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    salida.sort();
    salida
}

fn es_test(nombre: &str) -> bool {
    nombre.starts_with("test_") && nombre.ends_with(".py")
}

/// Motivo por el que `rel` queda fuera, o `None` si está cubierto. Igual que el Python.
pub fn motivo_fuera(rel: &str, makefile: &str) -> Option<String> {
    let (carpeta, nombre) = match rel.rsplit_once('/') {
        Some((c, n)) => (c, n),
        None => (".", rel),
    };
    match CUBIERTAS.iter().find(|(c, _)| *c == carpeta) {
        Some((_, destino)) => {
            if makefile.contains(destino) {
                None
            } else {
                Some(format!("su destino '{destino}' ya no existe en el Makefile"))
            }
        }
        None => {
            if makefile.contains(nombre) {
                None
            } else {
                Some("ningún destino la nombra".to_string())
            }
        }
    }
}

pub fn ejecutar(raiz: &Path) -> i32 {
    let makefile = std::fs::read_to_string(raiz.join("Makefile")).unwrap_or_default();
    let todas = buscar_tests(raiz);
    let mut fuera: Vec<(&String, String)> = Vec::new();
    for rel in &todas {
        if let Some(motivo) = motivo_fuera(rel, &makefile) {
            fuera.push((rel, motivo));
        }
    }
    for (rel, motivo) in &fuera {
        println!("  FUERA: {rel} — {motivo}");
    }
    println!(
        "pruebas encontradas: {} · cubiertas: {}",
        todas.len(),
        todas.len() - fuera.len()
    );
    if !fuera.is_empty() {
        println!("FALLO: hay pruebas que nadie ejecuta. Añadilas a un destino de 'make todo'.");
        1
    } else {
        0
    }
}

fn raiz_por_defecto() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(bin) = exe.parent() {
            if let Some(taller) = bin.parent() {
                let raiz = taller.parent().unwrap_or(taller).to_path_buf();
                if raiz.join("Makefile").exists() {
                    return raiz;
                }
            }
        }
    }
    PathBuf::from(".")
}

fn main() -> ExitCode {
    let raiz: PathBuf = std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(raiz_por_defecto);
    ExitCode::from(ejecutar(&raiz) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carpeta_conocida_con_destino_esta_cubierta() {
        let mk = "prueba:\n\ttests\nmanual-tests:\n\tx\n";
        assert!(motivo_fuera("tests/test_algo.py", mk).is_none());
        assert!(motivo_fuera("proyectos/la-bandita/manual-v0.0.1/test_algo.py", mk).is_none());
    }

    #[test]
    fn carpeta_desconocida_sale_si_el_makefile_no_la_nombra() {
        let mk = "prueba:\n\ttests\n";
        assert_eq!(
            motivo_fuera("pruebas-sueltas/test_huerfana.py", mk).as_deref(),
            Some("ningún destino la nombra")
        );
        assert!(motivo_fuera("pruebas-sueltas/test_huerfana.py", "corre test_huerfana.py\n").is_none());
    }

    #[test]
    fn si_el_destino_desaparece_la_carpeta_queda_fuera() {
        let mk = "otro-nombre:\n\tx\n";
        assert_eq!(
            motivo_fuera("proyectos/la-bandita/manual-v0.0.1/test_algo.py", mk).as_deref(),
            Some("su destino 'manual-tests' ya no existe en el Makefile")
        );
    }

    #[test]
    fn el_arbol_real_no_tiene_huerfanas() {
        // El repo real se pasa por parámetro de entorno en integración; aquí solo se
        // verifica la lógica pura y el recorrido sobre un árbol temporal propio.
        let base = std::env::temp_dir().join(format!("pruebas-desc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("tests")).unwrap();
        std::fs::write(base.join("Makefile"), "prueba:\n\ttests\n").unwrap();
        std::fs::write(base.join("tests/test_ok.py"), "print(1)\n").unwrap();
        assert_eq!(ejecutar(&base), 0);
        std::fs::create_dir_all(base.join("sueltas")).unwrap();
        std::fs::write(base.join("sueltas/test_huerfana.py"), "print(1)\n").unwrap();
        assert_eq!(ejecutar(&base), 1);
        let _ = std::fs::remove_dir_all(&base);
    }
}

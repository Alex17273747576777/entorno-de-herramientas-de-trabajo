//! duplicados.rs · encuentra ficheros idénticos por contenido (SHA-256) y cuánto ocupan de más.
//!
//! Qué hace : recorre una carpeta, agrupa por tamaño y hashea solo los grupos con más de un
//!            fichero (no gasta tiempo en lo único), y lista los grupos de duplicados con
//!            el espacio recuperable. Con --borrar elimina los repetidos conservando uno.
//! Qué no hace: no compara por nombre ni por fecha (solo contenido), no sigue enlaces
//!            simbólicos y sin --borrar no borra nada.
//! Uso: duplicados RUTA [--minimo BYTES] [--json SALIDA] [--borrar]

mod comun;

use comun::{recorrer, sha256, Json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Grupo {
    pub hash: String,
    pub bytes: u64,
    pub rutas: Vec<PathBuf>,
}

fn recorre_f(raiz: &Path) -> Vec<PathBuf> {
    recorrer(raiz, &|p: &Path| {
        p.file_name().map(|n| n == ".git" || n == "target").unwrap_or(false)
    })
    .into_iter()
    .filter(|p| p.is_file())
    .collect()
}

/// Grupos de ficheros con contenido idéntico (más de uno), de tamaño >= mínimo.
pub fn duplicados(raiz: &Path, minimo: u64) -> Vec<Grupo> {
    let mut por_tam: BTreeMap<u64, Vec<PathBuf>> = BTreeMap::new();
    for f in recorre_f(raiz) {
        if let Ok(m) = std::fs::metadata(&f) {
            por_tam.entry(m.len()).or_default().push(f);
        }
    }
    let mut salida = Vec::new();
    for (tam, grupo) in por_tam {
        if grupo.len() < 2 || tam < minimo {
            continue;
        }
        let mut por_hash: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
        for f in grupo {
            if let Ok(d) = std::fs::read(&f) {
                por_hash.entry(sha256(&d)).or_default().push(f);
            }
        }
        for (hash, rutas) in por_hash {
            if rutas.len() > 1 {
                salida.push(Grupo { hash, bytes: tam, rutas });
            }
        }
    }
    salida
}

/// Borra los repetidos conservando el primero de cada grupo. (borrados, bytes liberados)
pub fn borrar_duplicados(grupos: &[Grupo]) -> (usize, u64) {
    let mut borrados = 0;
    let mut liberados = 0;
    for g in grupos {
        for r in g.rutas.iter().skip(1) {
            if std::fs::remove_file(r).is_ok() {
                borrados += 1;
                liberados += g.bytes;
            }
        }
    }
    (borrados, liberados)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut raiz: Option<String> = None;
    let mut minimo = 1u64;
    let mut salida: Option<String> = None;
    let mut borrar = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--minimo" => minimo = argv.next().and_then(|v| v.parse().ok()).unwrap_or(1),
            "--json" => salida = argv.next(),
            "--borrar" => borrar = true,
            otro => raiz = Some(otro.to_string()),
        }
    }
    let Some(ruta) = raiz else {
        println!("uso: duplicados RUTA [--minimo BYTES] [--json SALIDA] [--borrar]");
        return ExitCode::from(2);
    };
    let raiz = Path::new(&ruta);
    if !raiz.is_dir() {
        println!("no es una carpeta: {ruta}");
        return ExitCode::from(2);
    }
    let total_ficheros = recorre_f(raiz).len();
    let grupos = duplicados(raiz, minimo);
    let desperdicio: u64 = grupos.iter().map(|g| g.bytes * (g.rutas.len() as u64 - 1)).sum();
    println!(
        "  {total_ficheros} ficheros · {} grupos de duplicados · {} bytes recuperables",
        grupos.len(),
        desperdicio
    );
    for g in &grupos {
        println!("  [{}] {} B × {}  ({} sobran)", &g.hash[..12], g.bytes, g.rutas.len(), g.rutas.len() - 1);
        for r in &g.rutas {
            println!("     {}", r.display());
        }
    }
    if borrar {
        let (n, liberados) = borrar_duplicados(&grupos);
        println!("  borrados: {n} · liberados: {liberados} bytes");
    }
    if let Some(ruta) = salida {
        let doc = Json::obj(vec![
            ("total_ficheros", Json::int(total_ficheros as i64)),
            ("bytes_recuperables", Json::int(desperdicio as i64)),
            (
                "grupos",
                Json::Arr(
                    grupos
                        .iter()
                        .map(|g| {
                            Json::obj(vec![
                                ("hash", Json::str(g.hash.clone())),
                                ("bytes", Json::int(g.bytes as i64)),
                                ("rutas", Json::Arr(g.rutas.iter().map(|r| Json::str(r.display().to_string())).collect())),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]);
        match std::fs::write(&ruta, doc.to_pretty()) {
            Ok(_) => println!("  JSON: {ruta}"),
            Err(e) => {
                eprintln!("no se pudo escribir {ruta}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arbol(nombre: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        base
    }

    #[test]
    fn encuentra_los_identicos_y_no_los_distintos() {
        let base = arbol("dup-test");
        std::fs::write(base.join("a.txt"), "mismo contenido").unwrap();
        std::fs::write(base.join("b.txt"), "mismo contenido").unwrap();
        std::fs::write(base.join("c.txt"), "otra cosa distinta").unwrap();
        std::fs::write(base.join("d.txt"), "mismo contenidX").unwrap(); // mismo tamaño, distinto
        let g = duplicados(&base, 1);
        assert_eq!(g.len(), 1, "{g:?}");
        assert_eq!(g[0].rutas.len(), 2);
        assert_eq!(g[0].bytes, "mismo contenido".len() as u64);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn el_minimo_filtra() {
        let base = arbol("dup-test2");
        std::fs::write(base.join("a.txt"), "x").unwrap();
        std::fs::write(base.join("b.txt"), "x").unwrap();
        assert_eq!(duplicados(&base, 1).len(), 1);
        assert_eq!(duplicados(&base, 2).len(), 0, "por debajo del mínimo no se lista");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn borrar_conserva_uno_y_libera() {
        let base = arbol("dup-test3");
        for n in ["a.txt", "b.txt", "c.txt"] {
            std::fs::write(base.join(n), "igual").unwrap();
        }
        let g = duplicados(&base, 1);
        assert_eq!(g.len(), 1);
        let (n, liberados) = borrar_duplicados(&g);
        assert_eq!(n, 2);
        assert_eq!(liberados, 2 * "igual".len() as u64);
        assert!(base.join("a.txt").exists(), "el primero se conserva");
        assert!(!base.join("b.txt").exists());
        assert!(duplicados(&base, 1).is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn una_carpeta_vacia_no_tiene_grupos() {
        let base = arbol("dup-test4");
        assert!(duplicados(&base, 1).is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }
}

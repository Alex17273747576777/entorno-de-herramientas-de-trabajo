//! permisos.rs · audita (y si se pide corrige) los permisos abiertos de un árbol.
//!
//! Qué hace : recorre una carpeta y señala todo lo que puede leer o escribir alguien
//!            que no sea su dueño (bits de grupo/mundo). Con --corregir aplica 600 a
//!            los ficheros y 700 a los directorios señalados.
//! Qué no hace: no toca nada sin --corregir, no sigue enlaces simbólicos y no cambia
//!            el dueño.
//! Uso: permisos RUTA [--json] [--salida F] [--corregir]

mod comun;

use comun::{permisos, Json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Hallazgo {
    pub ruta: String,
    pub modo: u32,
    pub tipo: &'static str, // «directorio» o «fichero»
}

fn recorre(dir: &Path, salida: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entradas: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entradas.sort();
    for p in entradas {
        if p.is_dir() {
            salida.push(p.clone());
            recorre(&p, salida);
        } else if p.is_file() {
            salida.push(p);
        }
    }
}

/// Lo que puede leer/escribir alguien que no es el dueño (bits 0o077).
pub fn escanear(raiz: &Path) -> Vec<Hallazgo> {
    let mut rutas = vec![raiz.to_path_buf()];
    recorre(raiz, &mut rutas);
    rutas
        .into_iter()
        .filter_map(|p| {
            let m = permisos(&p);
            if m & 0o077 == 0 {
                return None;
            }
            Some(Hallazgo {
                tipo: if p.is_dir() { "directorio" } else { "fichero" },
                ruta: p.display().to_string(),
                modo: m,
            })
        })
        .collect()
}

/// Aplica 700 a directorios y 600 a ficheros. Devuelve cuántos se corrigieron.
pub fn corregir(hallazgos: &[Hallazgo]) -> usize {
    let mut n = 0;
    for h in hallazgos {
        let modo = if h.tipo == "directorio" { 0o700 } else { 0o600 };
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if fs::set_permissions(&h.ruta, fs::Permissions::from_mode(modo)).is_ok() {
                n += 1;
            }
        }
    }
    n
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ruta: Option<String> = None;
    let mut como_json = false;
    let mut salida: Option<String> = None;
    let mut con_correccion = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--json" => como_json = true,
            "--salida" => salida = argv.next(),
            "--corregir" => con_correccion = true,
            otro => ruta = Some(otro.to_string()),
        }
    }
    let Some(ruta) = ruta else {
        println!("uso: permisos RUTA [--json] [--salida F] [--corregir]");
        return ExitCode::from(2);
    };
    let raiz = Path::new(&ruta);
    if !raiz.is_dir() {
        println!("no es una carpeta: {ruta}");
        return ExitCode::from(2);
    }
    let hallazgos = escanear(raiz);
    let corregidos = if con_correccion { corregir(&hallazgos) } else { 0 };
    if como_json {
        let doc = Json::obj(vec![
            ("raiz", Json::str(ruta.clone())),
            ("abiertos", Json::int(hallazgos.len() as i64)),
            ("corregidos", Json::int(corregidos as i64)),
            (
                "hallazgos",
                Json::Arr(
                    hallazgos
                        .iter()
                        .map(|h| {
                            Json::obj(vec![
                                ("ruta", Json::str(h.ruta.clone())),
                                ("modo", Json::str(format!("{:o}", h.modo))),
                                ("tipo", Json::str(h.tipo)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]);
        match &salida {
            Some(r) => {
                if fs::write(r, doc.to_pretty()).is_ok() {
                    println!("  JSON: {r}");
                }
            }
            None => println!("{}", doc.to_pretty()),
        }
    } else {
        println!("  {ruta}: {} con permisos abiertos", hallazgos.len());
        for h in &hallazgos {
            println!("  {:o}  {:<12} {}", h.modo, h.tipo, h.ruta);
        }
        if con_correccion {
            println!("  corregidos: {corregidos} (directorios 700 · ficheros 600)");
        }
    }
    ExitCode::from(if hallazgos.is_empty() { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arbol(nombre: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&base, fs::Permissions::from_mode(0o700)).unwrap();
        }
        base
    }

    fn pon_modo(p: &Path, modo: u32) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(p, fs::Permissions::from_mode(modo)).unwrap();
        }
    }

    #[test]
    fn detecta_ficheros_y_directorios_abiertos() {
        let base = arbol("permisos-test");
        fs::write(base.join("abierto.txt"), "x").unwrap();
        pon_modo(&base.join("abierto.txt"), 0o644);
        fs::write(base.join("cerrado.txt"), "x").unwrap();
        pon_modo(&base.join("cerrado.txt"), 0o600);
        fs::create_dir_all(base.join("dir-abierto")).unwrap();
        pon_modo(&base.join("dir-abierto"), 0o755);
        fs::create_dir_all(base.join("dir-cerrado")).unwrap();
        pon_modo(&base.join("dir-cerrado"), 0o700);
        let h = escanear(&base);
        let rutas: Vec<&str> = h.iter().map(|x| x.ruta.as_str()).collect();
        assert!(rutas.iter().any(|r| r.ends_with("abierto.txt")), "{rutas:?}");
        assert!(rutas.iter().any(|r| r.ends_with("dir-abierto")), "{rutas:?}");
        assert!(!rutas.iter().any(|r| r.ends_with("cerrado.txt")), "{rutas:?}");
        assert!(!rutas.iter().any(|r| r.ends_with("dir-cerrado")), "{rutas:?}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn corregir_deja_600_y_700() {
        let base = arbol("permisos-test2");
        fs::write(base.join("f.txt"), "x").unwrap();
        pon_modo(&base.join("f.txt"), 0o666);
        fs::create_dir_all(base.join("d")).unwrap();
        pon_modo(&base.join("d"), 0o777);
        let h = escanear(&base);
        assert_eq!(h.len(), 2, "{h:?}");
        assert_eq!(corregir(&h), 2);
        assert!(escanear(&base).is_empty(), "ya no queda nada abierto");
        assert_eq!(permisos(&base.join("f.txt")) & 0o777, 0o600);
        assert_eq!(permisos(&base.join("d")) & 0o777, 0o700);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn sin_correccion_no_toca_nada() {
        let base = arbol("permisos-test3");
        fs::write(base.join("f.txt"), "x").unwrap();
        pon_modo(&base.join("f.txt"), 0o644);
        let h = escanear(&base);
        assert_eq!(h.len(), 1);
        assert_eq!(permisos(&base.join("f.txt")) & 0o777, 0o644);
        let _ = fs::remove_dir_all(&base);
    }
}

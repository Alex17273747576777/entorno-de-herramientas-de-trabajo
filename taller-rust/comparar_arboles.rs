//! comparar_arboles.rs · compara dos carpetas locales fichero a fichero por contenido.
//!
//! Qué hace : recorre las dos carpetas, calcula el SHA-256 de cada fichero relativo y
//!            clasifica: igual · modificado · solo en A · solo en B. Resume cuántos y
//!            cuántos bytes ocupan, y con --detalle lista cada ruta.
//! Qué no hace: no sigue enlaces simbólicos, no borra ni copia nada y no compara
//!            permisos ni fechas: solo el contenido y la presencia.
//! Uso: comparar_arboles CARPETA_A CARPETA_B [--detalle] [--json SALIDA]

mod comun;

use comun::{recorrer, sha256, Json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub const IGNORAR: [&str; 2] = [".git", "target"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    Igual,
    Modificado,
    SoloA,
    SoloB,
}

impl Estado {
    pub fn nombre(&self) -> &'static str {
        match self {
            Estado::Igual => "igual",
            Estado::Modificado => "modificado",
            Estado::SoloA => "solo en A",
            Estado::SoloB => "solo en B",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fila {
    pub ruta: String,
    pub estado: Estado,
    pub bytes_a: Option<u64>,
    pub bytes_b: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resumen {
    pub iguales: usize,
    pub modificados: usize,
    pub solo_a: usize,
    pub solo_b: usize,
    pub bytes_modificados: u64,
}

impl Resumen {
    pub fn hay_diferencias(&self) -> bool {
        self.modificados + self.solo_a + self.solo_b > 0
    }
}

fn ficheros(raiz: &Path) -> BTreeMap<String, (PathBuf, u64)> {
    let mut salida = BTreeMap::new();
    for p in recorrer(raiz, &|p: &Path| {
        p.file_name()
            .map(|n| IGNORAR.contains(&n.to_string_lossy().as_ref()))
            .unwrap_or(false)
    }) {
        if !p.is_file() {
            continue;
        }
        let rel = p.strip_prefix(raiz).unwrap_or(&p).to_string_lossy().to_string();
        let tam = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        salida.insert(rel, (p, tam));
    }
    salida
}

/// Compara dos árboles por ruta relativa y contenido. El orden de las filas es el de las rutas.
pub fn compara(a: &Path, b: &Path) -> Vec<Fila> {
    let fa = ficheros(a);
    let fb = ficheros(b);
    let mut rutas: Vec<&String> = fa.keys().chain(fb.keys()).collect();
    rutas.sort();
    rutas.dedup();
    rutas
        .into_iter()
        .map(|r| match (fa.get(r), fb.get(r)) {
            (Some((pa, ta)), Some((pb, tb))) => {
                // el tamaño distinto ya decide sin gastar tiempo en hashear
                let igual = ta == tb
                    && std::fs::read(pa).map(|d| sha256(&d)).unwrap_or_default()
                        == std::fs::read(pb).map(|d| sha256(&d)).unwrap_or_default();
                Fila {
                    ruta: r.clone(),
                    estado: if igual { Estado::Igual } else { Estado::Modificado },
                    bytes_a: Some(*ta),
                    bytes_b: Some(*tb),
                }
            }
            (Some((_, ta)), None) => Fila { ruta: r.clone(), estado: Estado::SoloA, bytes_a: Some(*ta), bytes_b: None },
            (None, Some((_, tb))) => Fila { ruta: r.clone(), estado: Estado::SoloB, bytes_a: None, bytes_b: Some(*tb) },
            (None, None) => unreachable!("la ruta viene de alguno de los dos árboles"),
        })
        .collect()
}

pub fn resume(filas: &[Fila]) -> Resumen {
    let mut r = Resumen::default();
    for f in filas {
        match f.estado {
            Estado::Igual => r.iguales += 1,
            Estado::Modificado => {
                r.modificados += 1;
                r.bytes_modificados += f.bytes_a.unwrap_or(0).max(f.bytes_b.unwrap_or(0));
            }
            Estado::SoloA => r.solo_a += 1,
            Estado::SoloB => r.solo_b += 1,
        }
    }
    r
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut carpetas: Vec<String> = Vec::new();
    let mut detalle = false;
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--detalle" | "-d" => detalle = true,
            "--json" => salida = argv.next(),
            otro => carpetas.push(otro.to_string()),
        }
    }
    let (Some(a), Some(b)) = (carpetas.first(), carpetas.get(1)) else {
        println!("uso: comparar_arboles CARPETA_A CARPETA_B [--detalle] [--json SALIDA]");
        return ExitCode::from(2);
    };
    let (pa, pb) = (Path::new(a), Path::new(b));
    if !pa.is_dir() || !pb.is_dir() {
        println!("las dos rutas deben ser carpetas: {a} · {b}");
        return ExitCode::from(2);
    }
    let filas = compara(pa, pb);
    let r = resume(&filas);
    println!(
        "  {a} ↔ {b}: {} iguales · {} modificados · {} solo en A · {} solo en B",
        r.iguales, r.modificados, r.solo_a, r.solo_b
    );
    if r.hay_diferencias() {
        println!("  {} bytes en lo modificado", r.bytes_modificados);
    }
    if detalle {
        for f in filas.iter().filter(|f| f.estado != Estado::Igual) {
            println!("  {:12} {}", f.estado.nombre(), f.ruta);
        }
    }
    if let Some(ruta) = salida {
        let doc = Json::obj(vec![
            (
                "resumen",
                Json::obj(vec![
                    ("iguales", Json::int(r.iguales as i64)),
                    ("modificados", Json::int(r.modificados as i64)),
                    ("solo_a", Json::int(r.solo_a as i64)),
                    ("solo_b", Json::int(r.solo_b as i64)),
                    ("bytes_modificados", Json::int(r.bytes_modificados as i64)),
                ]),
            ),
            (
                "ficheros",
                Json::Arr(
                    filas
                        .iter()
                        .map(|f| {
                            Json::obj(vec![
                                ("ruta", Json::str(f.ruta.clone())),
                                ("estado", Json::str(f.estado.nombre())),
                                ("bytes_a", f.bytes_a.map(|b| Json::int(b as i64)).unwrap_or(Json::Null)),
                                ("bytes_b", f.bytes_b.map(|b| Json::int(b as i64)).unwrap_or(Json::Null)),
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
    ExitCode::from(if r.hay_diferencias() { 1 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arbol(nombre: &str) -> std::path::PathBuf {
        let base = std::env::temp_dir().join(format!("{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        base
    }

    fn escribe(base: &Path, rel: &str, texto: &str) {
        let p = base.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, texto).unwrap();
    }

    #[test]
    fn dos_arboles_identicos() {
        let a = arbol("cmpar-a");
        let b = arbol("cmpar-b");
        for base in [&a, &b] {
            escribe(base, "uno.txt", "hola");
            escribe(base, "sub/dos.txt", "mundo");
        }
        let f = compara(&a, &b);
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(f.iter().all(|x| x.estado == Estado::Igual));
        assert!(!resume(&f).hay_diferencias());
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    #[test]
    fn clasifica_modificado_y_los_dos_solos() {
        let a = arbol("cmpar-c");
        let b = arbol("cmpar-d");
        escribe(&a, "igual.txt", "mismo");
        escribe(&b, "igual.txt", "mismo");
        escribe(&a, "cambia.txt", "antes");
        escribe(&b, "cambia.txt", "después");
        escribe(&a, "solo-a.txt", "a");
        escribe(&b, "solo-b.txt", "b");
        let f = compara(&a, &b);
        let estado = |r: &str| f.iter().find(|x| x.ruta == r).map(|x| x.estado);
        assert_eq!(estado("igual.txt"), Some(Estado::Igual));
        assert_eq!(estado("cambia.txt"), Some(Estado::Modificado));
        assert_eq!(estado("solo-a.txt"), Some(Estado::SoloA));
        assert_eq!(estado("solo-b.txt"), Some(Estado::SoloB));
        let r = resume(&f);
        assert_eq!((r.iguales, r.modificados, r.solo_a, r.solo_b), (1, 1, 1, 1));
        assert_eq!(r.bytes_modificados, "después".len() as u64);
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    #[test]
    fn mismo_tamano_distinto_contenido_es_modificado() {
        let a = arbol("cmpar-e");
        let b = arbol("cmpar-f");
        escribe(&a, "x.txt", "abcd");
        escribe(&b, "x.txt", "abce");
        let f = compara(&a, &b);
        assert_eq!(f[0].estado, Estado::Modificado, "el tamaño no basta: se hashea");
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    #[test]
    fn git_y_target_se_ignoran() {
        let a = arbol("cmpar-g");
        let b = arbol("cmpar-h");
        escribe(&a, "real.txt", "x");
        escribe(&b, "real.txt", "x");
        escribe(&a, ".git/config", "no cuenta");
        escribe(&a, "target/debug/bin", "no cuenta");
        let f = compara(&a, &b);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].ruta, "real.txt");
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    #[test]
    fn dos_carpetas_vacias_no_tienen_filas() {
        let a = arbol("cmpar-i");
        let b = arbol("cmpar-j");
        assert!(compara(&a, &b).is_empty());
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }
}

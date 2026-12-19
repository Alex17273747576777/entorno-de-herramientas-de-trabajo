//! entropia.rs · mide la entropía de Shannon de cada fichero: cuánta información por byte.
//!
//! Qué hace : cuenta la frecuencia de cada byte y calcula H = -Σ p·log2(p) (0 a 8 bits),
//!            clasifica el fichero (repetitivo, texto, mixto, comprimido/cifrado) y resume.
//! Qué no hace: no adivina el formato (eso es `manifiesto`) ni decide si un fichero es
//!            bueno; solo mide cuánto se parece a datos comprimidos o cifrados.
//! Uso: entropia RUTA... [--max-bytes N] [--minimo-bytes N] [--json SALIDA]

mod comun;

use comun::{recorrer, Json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Entropía de Shannon en bits por byte (0 a 8).
pub fn entropia(datos: &[u8]) -> f64 {
    if datos.is_empty() {
        return 0.0;
    }
    let mut cuenta = [0usize; 256];
    for b in datos {
        cuenta[*b as usize] += 1;
    }
    let n = datos.len() as f64;
    -cuenta
        .iter()
        .filter(|c| **c > 0)
        .map(|c| {
            let p = *c as f64 / n;
            p * p.log2()
        })
        .sum::<f64>()
}

pub fn clase(h: f64) -> &'static str {
    if h < 1.0 {
        "repetitivo"
    } else if h < 3.5 {
        "texto"
    } else if h < 6.0 {
        "mixto"
    } else {
        "comprimido/cifrado"
    }
}

fn ficheros(rutas: &[String]) -> Vec<PathBuf> {
    let mut v = Vec::new();
    for r in rutas {
        let p = Path::new(r);
        if p.is_dir() {
            v.extend(
                recorrer(p, &|x: &Path| x.file_name().map(|n| n == ".git" || n == "target").unwrap_or(false))
                    .into_iter()
                    .filter(|x| x.is_file()),
            );
        } else if p.is_file() {
            v.push(p.to_path_buf());
        }
    }
    v.sort();
    v.dedup();
    v
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut rutas: Vec<String> = Vec::new();
    let mut max_bytes: u64 = 8 * 1024 * 1024;
    let mut minimo_bytes: u64 = 1;
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--max-bytes" => max_bytes = argv.next().and_then(|v| v.parse().ok()).unwrap_or(max_bytes),
            "--minimo-bytes" => minimo_bytes = argv.next().and_then(|v| v.parse().ok()).unwrap_or(minimo_bytes),
            "--json" => salida = argv.next(),
            otro => rutas.push(otro.to_string()),
        }
    }
    if rutas.is_empty() {
        println!("uso: entropia RUTA... [--max-bytes N] [--minimo-bytes N] [--json SALIDA]");
        return ExitCode::from(2);
    }
    let mut filas: Vec<(String, u64, f64)> = Vec::new();
    for f in ficheros(&rutas) {
        let Ok(m) = std::fs::metadata(&f) else { continue };
        if m.len() < minimo_bytes || m.len() > max_bytes {
            continue;
        }
        let Ok(datos) = std::fs::read(&f) else { continue };
        filas.push((f.display().to_string(), datos.len() as u64, entropia(&datos)));
    }
    let mut por_clase: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, _, h) in &filas {
        *por_clase.entry(clase(*h)).or_insert(0) += 1;
    }
    for (ruta, bytes, h) in &filas {
        println!("  {h:5.2} bits  {:18} {ruta} ({bytes} B)", clase(*h));
    }
    let resumen: Vec<String> = por_clase.iter().map(|(c, n)| format!("{c}:{n}")).collect();
    println!("\n  {} ficheros · {}", filas.len(), resumen.join(" · "));
    if let Some(ruta) = salida {
        let doc = Json::obj(vec![
            (
                "ficheros",
                Json::Arr(
                    filas
                        .iter()
                        .map(|(r, b, h)| {
                            Json::obj(vec![
                                ("ruta", Json::str(r.clone())),
                                ("bytes", Json::int(*b as i64)),
                                ("entropia", Json::Num(format!("{h:.4}"))),
                                ("clase", Json::str(clase(*h))),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "por_clase",
                Json::Obj(por_clase.iter().map(|(c, n)| (c.to_string(), Json::int(*n as i64))).collect()),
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

    #[test]
    fn un_solo_byte_repetido_da_cero() {
        assert!((entropia(b"aaaaaaaa") - 0.0).abs() < 1e-9);
        assert_eq!(entropia(b""), 0.0);
    }

    #[test]
    fn dos_simbolos_equiprobables_dan_un_bit() {
        assert!((entropia(b"abababab") - 1.0).abs() < 1e-9);
    }

    #[test]
    fn los_256_bytes_dan_ocho_bits() {
        let datos: Vec<u8> = (0..=255).collect();
        assert!((entropia(&datos) - 8.0).abs() < 1e-9);
    }

    #[test]
    fn la_clase_usa_los_umbrales() {
        assert_eq!(clase(0.2), "repetitivo");
        assert_eq!(clase(2.0), "texto");
        assert_eq!(clase(4.5), "mixto");
        assert_eq!(clase(7.9), "comprimido/cifrado");
    }

    #[test]
    fn el_recorrido_junta_ficheros_y_carpetas() {
        let base = std::env::temp_dir().join(format!("entropia-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("sub")).unwrap();
        std::fs::write(base.join("a.txt"), "hola").unwrap();
        std::fs::write(base.join("sub/b.txt"), "mundo").unwrap();
        let v = ficheros(&[base.display().to_string()]);
        assert_eq!(v.len(), 2);
        let _ = std::fs::remove_dir_all(&base);
    }
}

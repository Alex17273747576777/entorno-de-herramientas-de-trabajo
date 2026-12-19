//! buscar.rs · busca texto en ficheros (o en una carpeta entera) con número de línea.
//!
//! Qué hace : busca un texto literal en uno o varios ficheros o en un árbol completo,
//!            muestra fichero, línea y texto, opcionalmente con contexto, sin distinguir
//!            mayúsculas, o solo el recuento. Ignora binarios y lo que no sea UTF-8.
//! Qué no hace: no interpreta expresiones regulares (es búsqueda literal) ni modifica nada.
//! Uso: buscar PATRON RUTA... [--ignorar-mayusculas] [--contexto N] [--contar] [--json SALIDA]

mod comun;

use comun::{recorrer, Json};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Coincidencia {
    pub fichero: String,
    pub linea: usize,
    pub texto: String,
}

fn normaliza(s: &str, ignorar: bool) -> String {
    if ignorar {
        s.to_lowercase()
    } else {
        s.to_string()
    }
}

/// Líneas (1-based) que contienen el patrón.
pub fn busca_texto(texto: &str, patron: &str, ignorar: bool) -> Vec<(usize, String)> {
    let p = normaliza(patron, ignorar);
    if p.is_empty() {
        return Vec::new();
    }
    texto
        .lines()
        .enumerate()
        .filter(|(_, l)| normaliza(l, ignorar).contains(&p))
        .map(|(i, l)| (i + 1, l.to_string()))
        .collect()
}

pub fn busca_fichero(ruta: &Path, patron: &str, ignorar: bool) -> Vec<Coincidencia> {
    let Ok(bytes) = std::fs::read(ruta) else { return Vec::new() };
    if bytes.contains(&0) {
        return Vec::new(); // binario
    }
    let Ok(texto) = String::from_utf8(bytes) else { return Vec::new() };
    busca_texto(&texto, patron, ignorar)
        .into_iter()
        .map(|(linea, texto)| Coincidencia { fichero: ruta.display().to_string(), linea, texto })
        .collect()
}

/// Líneas de contexto alrededor de una coincidencia: (número, texto, es_coincidencia).
pub fn con_contexto(texto: &str, linea: usize, contexto: usize) -> Vec<(usize, String, bool)> {
    let lineas: Vec<&str> = texto.lines().collect();
    let ini = linea.saturating_sub(contexto).max(1);
    let fin = (linea + contexto).min(lineas.len());
    (ini..=fin)
        .map(|n| (n, lineas[n - 1].to_string(), n == linea))
        .collect()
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
    let mut patron: Option<String> = None;
    let mut rutas: Vec<String> = Vec::new();
    let mut ignorar = false;
    let mut contexto = 0usize;
    let mut contar = false;
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--ignorar-mayusculas" | "-i" => ignorar = true,
            "--contexto" | "-C" => contexto = argv.next().and_then(|v| v.parse().ok()).unwrap_or(0),
            "--contar" | "-c" => contar = true,
            "--json" => salida = argv.next(),
            otro => {
                if patron.is_none() {
                    patron = Some(otro.to_string());
                } else {
                    rutas.push(otro.to_string());
                }
            }
        }
    }
    let (Some(patron), false) = (patron, rutas.is_empty()) else {
        println!("uso: buscar PATRON RUTA... [--ignorar-mayusculas] [--contexto N] [--contar] [--json SALIDA]");
        return ExitCode::from(2);
    };
    let mut todas = Vec::new();
    let mut por_fichero: Vec<(String, usize)> = Vec::new();
    for f in ficheros(&rutas) {
        let c = busca_fichero(&f, &patron, ignorar);
        if !c.is_empty() {
            por_fichero.push((f.display().to_string(), c.len()));
            todas.extend(c);
        }
    }
    if contar {
        for (f, n) in &por_fichero {
            println!("  {n:5} {f}");
        }
        println!("  {} coincidencias en {} ficheros", todas.len(), por_fichero.len());
    } else {
        for c in &todas {
            if contexto > 0 {
                if let Ok(texto) = std::fs::read_to_string(&c.fichero) {
                    for (n, l, es) in con_contexto(&texto, c.linea, contexto) {
                        println!("  {}:{n}{} {l}", c.fichero, if es { ":" } else { "-" });
                    }
                    println!("  --");
                }
            } else {
                println!("  {}:{} {}", c.fichero, c.linea, c.texto);
            }
        }
    }
    if let Some(ruta) = salida {
        let doc = Json::obj(vec![
            ("patron", Json::str(patron.clone())),
            (
                "coincidencias",
                Json::Arr(
                    todas
                        .iter()
                        .map(|c| {
                            Json::obj(vec![
                                ("fichero", Json::str(c.fichero.clone())),
                                ("linea", Json::int(c.linea as i64)),
                                ("texto", Json::str(c.texto.clone())),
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
    ExitCode::from(if todas.is_empty() { 1 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encuentra_lineas_con_su_numero() {
        let t = "uno\nEL dos\ntres dos\n";
        let v = busca_texto(t, "dos", false);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].0, 2);
        assert_eq!(v[1].0, 3);
    }

    #[test]
    fn sin_distinguir_mayusculas() {
        assert_eq!(busca_texto("Hola", "hola", false).len(), 0);
        assert_eq!(busca_texto("Hola", "hola", true).len(), 1);
    }

    #[test]
    fn un_patron_vacio_no_coincide() {
        assert!(busca_texto("cualquier cosa", "", false).is_empty());
    }

    #[test]
    fn busca_en_fichero_e_ignora_binarios() {
        let base = std::env::temp_dir().join(format!("buscar-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join("a.txt"), "aguja\npaja\n").unwrap();
        std::fs::write(base.join("b.bin"), [0u8, b'a', b'g']).unwrap();
        let c = busca_fichero(&base.join("a.txt"), "aguja", false);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].linea, 1);
        assert_eq!(c[0].fichero, base.join("a.txt").display().to_string());
        assert!(busca_fichero(&base.join("b.bin"), "ag", false).is_empty(), "un binario no se busca");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn el_contexto_rodea_la_linea() {
        let t = "1\n2\n3\n4\n5\n";
        let c = con_contexto(t, 3, 1);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0].0, 2);
        assert!(c[1].2, "la línea central es la coincidencia");
        assert_eq!(c[2].0, 4);
        // en el borde no se sale del texto
        assert_eq!(con_contexto(t, 1, 2).len(), 3);
    }
}

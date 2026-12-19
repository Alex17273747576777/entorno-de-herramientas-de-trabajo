//! jsonl.rs · lee, valida, deduplica y convierte JSONL (una línea, un objeto).
//!
//! Qué hace : lee uno o varios ficheros JSONL, dice cuántas líneas son válidas y cuáles
//!            no (con su número), une las claves vistas, puede deduplicar por un campo
//!            (conservando la ÚLTIMA aparición, que es la más reciente) y puede volcar
//!            todo como un array JSON.
//! Qué no hace: no interpreta el contenido de cada objeto ni ordena por fecha;
//!            no reescribe los ficheros de entrada.
//! Uso: jsonl FICHERO... [--dedup CLAVE] [--a-json] [--salida FICHERO]

mod comun;

use comun::Json;
use std::collections::BTreeSet;
use std::process::ExitCode;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Lectura {
    pub registros: Vec<(usize, Json)>,
    pub invalidas: Vec<(usize, String)>,
    pub claves: BTreeSet<String>,
}

/// Parsea todas las líneas que sean objetos JSON; las demás se declaran.
pub fn leer(texto: &str) -> Lectura {
    let mut l = Lectura::default();
    for (i, linea) in texto.lines().enumerate() {
        if linea.trim().is_empty() {
            continue;
        }
        match Json::parse(linea.trim()) {
            Some(v @ Json::Obj(_)) => {
                if let Json::Obj(pares) = &v {
                    for (k, _) in pares {
                        l.claves.insert(k.clone());
                    }
                }
                l.registros.push((i + 1, v));
            }
            Some(_) => l.invalidas.push((i + 1, "no es un objeto JSON".into())),
            None => l.invalidas.push((i + 1, "JSON inválido".into())),
        }
    }
    l
}

/// Deduplica por el campo indicado conservando la última aparición (la más reciente).
/// Si un registro no tiene el campo, se conserva tal cual.
pub fn dedup(registros: &[(usize, Json)], clave: &str) -> Vec<(usize, Json)> {
    let mut salida: Vec<(usize, Json)> = Vec::new();
    for (n, r) in registros {
        match r.get(clave) {
            Some(v) => {
                if let Some(pos) = salida.iter().position(|(_, x)| x.get(clave) == Some(v)) {
                    salida.remove(pos);
                }
                salida.push((*n, r.clone()));
            }
            None => salida.push((*n, r.clone())),
        }
    }
    salida
}

pub fn a_array(registros: &[(usize, Json)]) -> Json {
    Json::Arr(registros.iter().map(|(_, r)| r.clone()).collect())
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ficheros: Vec<String> = Vec::new();
    let mut clave: Option<String> = None;
    let mut como_array = false;
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--dedup" => clave = argv.next(),
            "--a-json" => como_array = true,
            "--salida" => {
                salida = argv.next();
                como_array = true;
            }
            otro => ficheros.push(otro.to_string()),
        }
    }
    if ficheros.is_empty() {
        println!("uso: jsonl FICHERO... [--dedup CLAVE] [--a-json] [--salida FICHERO]");
        return ExitCode::from(2);
    }
    let mut total_registros = Vec::new();
    let mut claves: BTreeSet<String> = BTreeSet::new();
    let mut invalidas_totales = 0;
    for f in &ficheros {
        let texto = match std::fs::read_to_string(f) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("no se pudo leer {f}: {e}");
                return ExitCode::from(2);
            }
        };
        let l = leer(&texto);
        for (n, m) in &l.invalidas {
            eprintln!("  {f}:{n}: {m}");
        }
        invalidas_totales += l.invalidas.len();
        claves.extend(l.claves);
        total_registros.extend(l.registros);
        eprintln!("  {f}: {} válidas · {} inválidas", total_registros.len(), l.invalidas.len());
    }
    if let Some(c) = &clave {
        let antes = total_registros.len();
        total_registros = dedup(&total_registros, c);
        eprintln!("  dedup por «{c}»: {antes} → {} (se conserva la última)", total_registros.len());
    }
    let claves_txt: Vec<&str> = claves.iter().map(String::as_str).collect();
    eprintln!("  claves vistas: {}", claves_txt.join(", "));
    if como_array {
        let doc = a_array(&total_registros);
        match salida {
            Some(r) => {
                if let Err(e) = std::fs::write(&r, doc.to_pretty()) {
                    eprintln!("no se pudo escribir {r}: {e}");
                    return ExitCode::from(2);
                }
                println!("  JSON: {r}");
            }
            None => println!("{}", doc.to_pretty()),
        }
    }
    ExitCode::from(if invalidas_totales > 0 { 1 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separa_validas_de_invalidas_con_su_numero() {
        let t = "{\"a\": 1}\n\nno es json\n[1, 2]\n{\"b\": 2}\n";
        let l = leer(t);
        assert_eq!(l.registros.len(), 2);
        assert_eq!(l.registros[0].0, 1);
        assert_eq!(l.registros[1].0, 5);
        assert_eq!(l.invalidas.len(), 2);
        assert_eq!(l.invalidas[0].0, 3);
        assert!(l.invalidas[0].1.contains("inválido"));
        assert_eq!(l.invalidas[1].0, 4);
        assert!(l.invalidas[1].1.contains("objeto"));
    }

    #[test]
    fn las_claves_se_unen_sin_repetir() {
        let l = leer("{\"a\": 1, \"b\": 2}\n{\"b\": 3, \"c\": 4}\n");
        let claves: Vec<&str> = l.claves.iter().map(String::as_str).collect();
        assert_eq!(claves, vec!["a", "b", "c"]);
    }

    #[test]
    fn dedup_conserva_la_ultima() {
        let l = leer("{\"id\": 1, \"v\": \"viejo\"}\n{\"id\": 2, \"v\": \"otro\"}\n{\"id\": 1, \"v\": \"nuevo\"}\n");
        let d = dedup(&l.registros, "id");
        assert_eq!(d.len(), 2);
        let uno = d.iter().find(|(_, r)| r.get("id").and_then(Json::as_i64) == Some(1)).unwrap();
        assert_eq!(uno.1.get("v").and_then(Json::as_str), Some("nuevo"));
    }

    #[test]
    fn dedup_respeta_lo_que_no_tiene_la_clave() {
        let l = leer("{\"id\": 1}\n{\"sin\": 2}\n");
        let d = dedup(&l.registros, "id");
        assert_eq!(d.len(), 2);
    }

    #[test]
    fn el_array_conserva_el_orden() {
        let l = leer("{\"a\": 1}\n{\"b\": 2}\n");
        match a_array(&l.registros) {
            Json::Arr(a) => {
                assert_eq!(a.len(), 2);
                assert_eq!(a[0].get("a").and_then(Json::as_i64), Some(1));
                assert_eq!(a[1].get("b").and_then(Json::as_i64), Some(2));
            }
            _ => panic!("no es array"),
        }
    }
}

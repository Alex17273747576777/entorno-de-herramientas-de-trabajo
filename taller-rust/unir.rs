//! unir.rs · junta varios documentos JSON en uno.
//!
//! Qué hace : si todos son arrays, los concatena en orden; si todos son objetos, fusiona
//!            sus claves (con la política elegida ante conflicto) y cuenta las colisiones.
//!            Acepta también JSONL, tomando una entrada por línea.
//! Qué no hace: no mezcla arrays con objetos (lo rechaza), ni ordena ni deduplica valores.
//! Uso: unir FICHERO... [--json SALIDA] [--gana ultimo|primero]

mod comun;

use comun::Json;
use std::process::ExitCode;

/// Una entrada por línea si no es un JSON único; si lo es, ese valor.
fn valores_de(texto: &str) -> Result<Vec<Json>, String> {
    if let Some(v) = Json::parse(texto.trim()) {
        return Ok(match v {
            Json::Arr(a) => a,
            otro => vec![otro],
        });
    }
    let mut v = Vec::new();
    for (i, l) in texto.lines().enumerate() {
        if l.trim().is_empty() {
            continue;
        }
        match Json::parse(l.trim()) {
            Some(x) => v.push(x),
            None => return Err(format!("línea {}: no es JSON", i + 1)),
        }
    }
    Ok(v)
}

/// (documento unido, conflictos). `gana_ultimo` decide qué valor se conserva.
pub fn unir(partes: &[Json], gana_ultimo: bool) -> Result<(Json, usize), String> {
    if partes.is_empty() {
        return Ok((Json::Arr(Vec::new()), 0));
    }
    let todos_array = partes.iter().all(|p| matches!(p, Json::Arr(_)));
    let todos_obj = partes.iter().all(|p| matches!(p, Json::Obj(_)));
    if todos_array {
        let mut salida = Vec::new();
        for p in partes {
            if let Json::Arr(a) = p {
                salida.extend(a.clone());
            }
        }
        return Ok((Json::Arr(salida), 0));
    }
    if todos_obj {
        let mut pares: Vec<(String, Json)> = Vec::new();
        let mut conflictos = 0;
        for p in partes {
            if let Json::Obj(o) = p {
                for (k, v) in o {
                    if let Some(pos) = pares.iter().position(|(x, _)| x == k) {
                        conflictos += 1;
                        if gana_ultimo {
                            pares[pos].1 = v.clone();
                        }
                    } else {
                        pares.push((k.clone(), v.clone()));
                    }
                }
            }
        }
        return Ok((Json::Obj(pares), conflictos));
    }
    Err("no se pueden unir arrays con objetos".into())
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ficheros: Vec<String> = Vec::new();
    let mut salida: Option<String> = None;
    let mut gana_ultimo = true;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--json" => salida = argv.next(),
            "--gana" => gana_ultimo = argv.next().as_deref() != Some("primero"),
            otro => ficheros.push(otro.to_string()),
        }
    }
    if ficheros.is_empty() {
        println!("uso: unir FICHERO... [--json SALIDA] [--gana ultimo|primero]");
        return ExitCode::from(2);
    }
    let mut partes = Vec::new();
    for f in &ficheros {
        let texto = match std::fs::read_to_string(f) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("no se pudo leer {f}: {e}");
                return ExitCode::from(2);
            }
        };
        match valores_de(&texto) {
            Ok(v) => partes.extend(v),
            Err(e) => {
                eprintln!("{f}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    match unir(&partes, gana_ultimo) {
        Ok((doc, conflictos)) => {
            if conflictos > 0 {
                eprintln!("  {conflictos} clave(s) en conflicto; se conserva el valor del {}", if gana_ultimo { "último" } else { "primero" });
            }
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
            ExitCode::from(0)
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(s: &str) -> Json {
        Json::parse(s).unwrap()
    }

    #[test]
    fn los_arrays_se_concatenan() {
        let (d, c) = unir(&[j("[1, 2]"), j("[3]")], true).unwrap();
        assert_eq!(d, j("[1, 2, 3]"));
        assert_eq!(c, 0);
    }

    #[test]
    fn los_objetos_se_fusionan_y_cuentan_conflictos() {
        let (d, c) = unir(&[j(r#"{"a": 1, "b": 2}"#), j(r#"{"b": 9, "c": 3}"#)], true).unwrap();
        assert_eq!(d.get("b").and_then(Json::as_i64), Some(9), "gana el último");
        assert_eq!(d.get("a").and_then(Json::as_i64), Some(1));
        assert_eq!(c, 1);
        let (d2, _) = unir(&[j(r#"{"b": 2}"#), j(r#"{"b": 9}"#)], false).unwrap();
        assert_eq!(d2.get("b").and_then(Json::as_i64), Some(2), "gana el primero");
    }

    #[test]
    fn no_se_mezclan_arrays_con_objetos() {
        assert!(unir(&[j("[1]"), j(r#"{"a": 1}"#)], true).is_err());
    }

    #[test]
    fn acepta_jsonl_y_rechaza_lineas_malas() {
        let v = valores_de("{\"a\": 1}\n{\"b\": 2}\n").unwrap();
        assert_eq!(v.len(), 2);
        assert!(valores_de("{\"a\": 1}\nbasura\n").is_err());
    }

    #[test]
    fn un_documento_unico_no_se_parte() {
        let v = valores_de(r#"{"a": [1, 2]}"#).unwrap();
        assert_eq!(v.len(), 1);
        assert!(matches!(v[0], Json::Obj(_)));
    }

    #[test]
    fn sin_partes_no_hay_nada() {
        let (d, c) = unir(&[], true).unwrap();
        assert_eq!(d, Json::Arr(Vec::new()));
        assert_eq!(c, 0);
    }
}

//! csv.rs · lee CSV de verdad (RFC 4180) y lo convierte a JSON.
//!
//! Qué hace : parsea campos entrecomillados (comas dentro, `""` escapadas y saltos de
//!            línea dentro de comillas), separador configurable, y convierte a JSON:
//!            objetos con la cabecera como claves, o arrays si no hay cabecera.
//!            Declara las filas con más o menos columnas de las esperadas.
//! Qué no hace: no adivina tipos (todo sale como texto) ni reescribe el CSV original.
//! Uso: csv FICHERO.csv [--separador X] [--sin-cabecera] [--json SALIDA]

mod comun;

use comun::Json;
use std::process::ExitCode;

/// Filas y campos, con comillas, `""` escapadas y saltos dentro de comillas.
pub fn parse(texto: &str, sep: char) -> Vec<Vec<String>> {
    let mut filas: Vec<Vec<String>> = Vec::new();
    let mut fila: Vec<String> = Vec::new();
    let mut campo = String::new();
    let mut en_comillas = false;
    let mut cs = texto.chars().peekable();
    while let Some(c) = cs.next() {
        if en_comillas {
            if c == '"' {
                if cs.peek() == Some(&'"') {
                    campo.push('"');
                    cs.next();
                } else {
                    en_comillas = false;
                }
            } else {
                campo.push(c);
            }
        } else if c == '"' && campo.is_empty() {
            en_comillas = true;
        } else if c == sep {
            fila.push(std::mem::take(&mut campo));
        } else if c == '\r' {
            // se ignora fuera de comillas: el \n cierra la fila
        } else if c == '\n' {
            fila.push(std::mem::take(&mut campo));
            filas.push(std::mem::take(&mut fila));
        } else {
            campo.push(c);
        }
    }
    if !campo.is_empty() || !fila.is_empty() {
        fila.push(campo);
        filas.push(fila);
    }
    filas
}

/// (documento JSON, filas con columnas de más o de menos)
pub fn a_json(filas: &[Vec<String>], con_cabecera: bool) -> (Json, usize) {
    if filas.is_empty() {
        return (Json::Arr(Vec::new()), 0);
    }
    let mut desalineadas = 0;
    if !con_cabecera {
        return (Json::Arr(filas.iter().map(|f| Json::Arr(f.iter().cloned().map(Json::str).collect())).collect()), 0);
    }
    let cabecera = &filas[0];
    let mut objetos = Vec::new();
    for fila in &filas[1..] {
        if fila.len() != cabecera.len() {
            desalineadas += 1;
        }
        let mut pares = Vec::new();
        for (i, col) in cabecera.iter().enumerate() {
            pares.push((col.clone(), Json::str(fila.get(i).cloned().unwrap_or_default())));
        }
        for i in cabecera.len()..fila.len() {
            pares.push((format!("col_{}", i + 1), Json::str(fila[i].clone())));
        }
        objetos.push(Json::Obj(pares));
    }
    (Json::Arr(objetos), desalineadas)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ruta: Option<String> = None;
    let mut separador = ',';
    let mut con_cabecera = true;
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--separador" => separador = argv.next().and_then(|v| v.chars().next()).unwrap_or(','),
            "--sin-cabecera" => con_cabecera = false,
            "--json" => salida = argv.next(),
            otro => ruta = Some(otro.to_string()),
        }
    }
    let Some(ruta) = ruta else {
        println!("uso: csv FICHERO.csv [--separador X] [--sin-cabecera] [--json SALIDA]");
        return ExitCode::from(2);
    };
    let texto = match std::fs::read_to_string(&ruta) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("no se pudo leer {ruta}: {e}");
            return ExitCode::from(2);
        }
    };
    let filas = parse(&texto, separador);
    let (doc, desalineadas) = a_json(&filas, con_cabecera);
    let n = match &doc {
        Json::Arr(a) => a.len(),
        _ => 0,
    };
    eprintln!("  {ruta}: {} filas leídas · {n} registros · {desalineadas} fila(s) con columnas distintas", filas.len());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_lo_simple() {
        assert_eq!(parse("a,b\n1,2\n", ','), vec![vec!["a", "b"], vec!["1", "2"]]);
        assert_eq!(parse("", ','), Vec::<Vec<String>>::new());
        // sin salto final también vale
        assert_eq!(parse("a,b", ','), vec![vec!["a", "b"]]);
        // CRLF
        assert_eq!(parse("a,b\r\n1,2\r\n", ','), vec![vec!["a", "b"], vec!["1", "2"]]);
    }

    #[test]
    fn respeta_comillas_comas_y_escapes() {
        assert_eq!(parse(r#"a,"b,c",d"#, ','), vec![vec!["a", "b,c", "d"]]);
        assert_eq!(parse(r#""di ""hola""",x"#, ','), vec![vec![r#"di "hola""#, "x"]]);
    }

    #[test]
    fn admite_saltos_dentro_de_comillas() {
        let f = parse("\"a\nb\",c\n", ',');
        assert_eq!(f, vec![vec!["a\nb", "c"]]);
    }

    #[test]
    fn el_separador_es_configurable() {
        assert_eq!(parse("a;b;c\n", ';'), vec![vec!["a", "b", "c"]]);
    }

    #[test]
    fn a_json_usa_la_cabecera() {
        let filas = parse("nombre,edad\nAna,30\nLuis,\n", ',');
        let (doc, desalineadas) = a_json(&filas, true);
        assert_eq!(desalineadas, 0);
        match doc {
            Json::Arr(a) => {
                assert_eq!(a.len(), 2);
                assert_eq!(a[0].get("nombre").and_then(Json::as_str), Some("Ana"));
                assert_eq!(a[1].get("edad").and_then(Json::as_str), Some(""));
            }
            _ => panic!("no es array"),
        }
    }

    #[test]
    fn a_json_declara_filas_desalineadas_y_no_pierde_columnas() {
        let filas = parse("a,b\n1,2,x\n", ',');
        let (doc, desalineadas) = a_json(&filas, true);
        assert_eq!(desalineadas, 1);
        match doc {
            Json::Arr(a) => {
                assert_eq!(a[0].get("a").and_then(Json::as_str), Some("1"));
                assert_eq!(a[0].get("col_3").and_then(Json::as_str), Some("x"), "la columna sobrante no se pierde");
            }
            _ => panic!("no es array"),
        }
    }

    #[test]
    fn sin_cabecera_salen_arrays() {
        let filas = parse("1,2\n3,4\n", ',');
        let (doc, _) = a_json(&filas, false);
        match doc {
            Json::Arr(a) => {
                assert_eq!(a.len(), 2);
                match &a[1] {
                    Json::Arr(f) => assert_eq!(f[0].as_str(), Some("3")),
                    _ => panic!("no es fila"),
                }
            }
            _ => panic!("no es array"),
        }
    }
}

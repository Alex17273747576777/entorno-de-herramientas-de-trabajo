//! ordenar.rs · ordena líneas de texto o registros JSONL por una clave.
//!
//! Qué hace : ordena líneas (alfabético o numérico, con las no numéricas al final) o
//!            registros JSONL por el campo indicado; puede invertir y quitar repetidos.
//!            El orden es estable: lo que empata conserva su orden de entrada.
//! Qué no hace: no interpreta fechas ni ordena objetos por varias claves a la vez.
//! Uso: ordenar FICHERO [--numerico] [--clave CAMPO] [--reverso] [--unico] [--salida F]

mod comun;

use comun::Json;
use std::process::ExitCode;

pub fn ordena_lineas(texto: &str, numerico: bool, reverso: bool, unico: bool) -> Vec<String> {
    let mut lineas: Vec<String> = texto.lines().map(str::to_string).collect();
    if numerico {
        lineas.sort_by(|a, b| match (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
            (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
            (Ok(_), Err(_)) => std::cmp::Ordering::Less,
            (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
            (Err(_), Err(_)) => a.cmp(b),
        });
    } else {
        lineas.sort();
    }
    if reverso {
        lineas.reverse();
    }
    if unico {
        lineas.dedup();
    }
    lineas
}

fn clave_de(v: &Json, clave: &str) -> (u8, f64, String) {
    // (tipo: 0 número, 1 texto, 2 ausente, número, texto) para ordenar números por valor
    match v.get(clave) {
        Some(Json::Num(n)) => (0, n.parse().unwrap_or(0.0), n.clone()),
        Some(Json::Str(s)) => (1, 0.0, s.clone()),
        Some(Json::Bool(b)) => (1, 0.0, b.to_string()),
        Some(otro) => (1, 0.0, otro.to_pretty()),
        None => (2, 0.0, String::new()),
    }
}

pub fn ordena_json(texto: &str, clave: &str, reverso: bool, unico: bool) -> Result<Vec<Json>, String> {
    let mut v: Vec<Json> = Vec::new();
    for (i, l) in texto.lines().enumerate() {
        if l.trim().is_empty() {
            continue;
        }
        match Json::parse(l.trim()) {
            Some(x) => v.push(x),
            None => return Err(format!("línea {}: no es JSON", i + 1)),
        }
    }
    v.sort_by(|a, b| clave_de(a, clave).partial_cmp(&clave_de(b, clave)).unwrap_or(std::cmp::Ordering::Equal));
    if reverso {
        v.reverse();
    }
    if unico {
        v.dedup_by(|a, b| clave_de(a, clave) == clave_de(b, clave));
    }
    Ok(v)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut fichero: Option<String> = None;
    let mut numerico = false;
    let mut clave: Option<String> = None;
    let mut reverso = false;
    let mut unico = false;
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--numerico" => numerico = true,
            "--clave" => clave = argv.next(),
            "--reverso" => reverso = true,
            "--unico" => unico = true,
            "--salida" => salida = argv.next(),
            otro => fichero = Some(otro.to_string()),
        }
    }
    let Some(f) = fichero else {
        println!("uso: ordenar FICHERO [--numerico] [--clave CAMPO] [--reverso] [--unico] [--salida F]");
        return ExitCode::from(2);
    };
    let texto = match std::fs::read_to_string(&f) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("no se pudo leer {f}: {e}");
            return ExitCode::from(2);
        }
    };
    let resultado = match &clave {
        Some(c) => match ordena_json(&texto, c, reverso, unico) {
            Ok(v) => v.iter().map(|x| x.to_pretty().replace('\n', " ")).collect::<Vec<_>>().join("\n") + "\n",
            Err(e) => {
                eprintln!("{f}: {e}");
                return ExitCode::from(2);
            }
        },
        None => ordena_lineas(&texto, numerico, reverso, unico).join("\n") + "\n",
    };
    match salida {
        Some(r) => {
            if let Err(e) = std::fs::write(&r, &resultado) {
                eprintln!("no se pudo escribir {r}: {e}");
                return ExitCode::from(2);
            }
            println!("  escrito: {r}");
        }
        None => print!("{resultado}"),
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordena_lineas_alfabetico() {
        assert_eq!(ordena_lineas("zeta\nalfa\nmedia\n", false, false, false), vec!["alfa", "media", "zeta"]);
    }

    #[test]
    fn ordena_lineas_numerico_y_deja_las_no_numericas_al_final() {
        assert_eq!(ordena_lineas("10\n2\nabc\n1\n", true, false, false), vec!["1", "2", "10", "abc"]);
    }

    #[test]
    fn el_orden_es_estable_en_los_empates() {
        let v = ordena_lineas("b\na\nb\n", false, false, false);
        assert_eq!(v, vec!["a", "b", "b"]);
    }

    #[test]
    fn reverso_y_unico() {
        assert_eq!(ordena_lineas("a\nb\nc\n", false, true, false), vec!["c", "b", "a"]);
        assert_eq!(ordena_lineas("b\na\nb\n", false, false, true), vec!["a", "b"]);
    }

    #[test]
    fn ordena_json_por_clave() {
        let t = "{\"n\": 3}\n{\"n\": 1}\n{\"n\": 2}\n";
        let v = ordena_json(t, "n", false, false).unwrap();
        let ns: Vec<i64> = v.iter().map(|x| x.get("n").and_then(Json::as_i64).unwrap()).collect();
        assert_eq!(ns, vec![1, 2, 3]);
    }

    #[test]
    fn json_con_clave_ausente_va_al_final_y_unico() {
        let t = "{\"n\": 2}\n{\"x\": 1}\n{\"n\": 1}\n{\"n\": 1}\n";
        let v = ordena_json(t, "n", false, true).unwrap();
        assert_eq!(v.len(), 3, "los dos n=1 se quedan en uno");
        assert_eq!(v[0].get("n").and_then(Json::as_i64), Some(1));
        assert_eq!(v[1].get("n").and_then(Json::as_i64), Some(2));
        assert!(v[2].get("n").is_none());
    }

    #[test]
    fn una_linea_invalida_aborta() {
        assert!(ordena_json("{\"a\": 1}\nbasura\n", "a", false, false).is_err());
    }
}

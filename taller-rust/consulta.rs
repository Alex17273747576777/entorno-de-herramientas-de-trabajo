//! consulta.rs · saca un valor de un JSON por su ruta, como `a.b[0].c`.
//!
//! Qué hace : navega un JSON por una ruta con puntos y corchetes (`datos.items[2].nombre`),
//!            imprime el valor (escalar en llano, contenedor en JSON), lista las claves o
//!            índices de un nodo, o comprueba si la ruta existe (código 0/1).
//! Qué no hace: no evalúa expresiones, filtros ni comodines; no modifica el JSON.
//! Uso: consulta FICHERO.json RUTA [--lista] [--existe] [--json]

mod comun;

use comun::Json;
use std::process::ExitCode;

fn tokens(ruta: &str) -> Vec<String> {
    ruta.replace('[', ".").replace(']', "").split('.').filter(|t| !t.is_empty()).map(str::to_string).collect()
}

pub fn busca<'a>(v: &'a Json, ruta: &str) -> Option<&'a Json> {
    let mut actual = v;
    for t in tokens(ruta) {
        actual = match actual {
            Json::Obj(pares) => &pares.iter().find(|(k, _)| *k == t)?.1,
            Json::Arr(a) => a.get(t.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(actual)
}

pub fn lista(v: &Json) -> Vec<String> {
    match v {
        Json::Obj(pares) => pares.iter().map(|(k, _)| k.clone()).collect(),
        Json::Arr(a) => (0..a.len()).map(|i| i.to_string()).collect(),
        otro => vec![plano(otro)],
    }
}

fn plano(v: &Json) -> String {
    match v {
        Json::Str(s) => s.clone(),
        Json::Num(n) => n.clone(),
        Json::Bool(b) => b.to_string(),
        Json::Null => "null".into(),
        otro => otro.to_pretty(),
    }
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut fichero: Option<String> = None;
    let mut ruta: Option<String> = None;
    let mut listar = false;
    let mut existe = false;
    let mut como_json = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--lista" => listar = true,
            "--existe" => existe = true,
            "--json" => como_json = true,
            otro => {
                if fichero.is_none() {
                    fichero = Some(otro.to_string());
                } else {
                    ruta = Some(otro.to_string());
                }
            }
        }
    }
    let (Some(f), Some(r)) = (fichero, ruta) else {
        println!("uso: consulta FICHERO.json RUTA [--lista] [--existe] [--json]");
        return ExitCode::from(2);
    };
    let doc = match std::fs::read_to_string(&f).ok().and_then(|t| Json::parse(&t)) {
        Some(v) => v,
        None => {
            eprintln!("{f}: no es JSON válido");
            return ExitCode::from(2);
        }
    };
    let encontrado = busca(&doc, &r);
    if existe {
        return ExitCode::from(if encontrado.is_some() { 0 } else { 1 });
    }
    let Some(v) = encontrado else {
        eprintln!("ruta no encontrada: {r}");
        return ExitCode::from(1);
    };
    if listar {
        for x in lista(v) {
            println!("{x}");
        }
    } else if como_json {
        println!("{}", v.to_pretty());
    } else {
        println!("{}", plano(v));
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> Json {
        Json::parse(r#"{"a": {"b": [10, {"c": "hola"}]}, "n": 3, "z": null}"#).unwrap()
    }

    #[test]
    fn navega_objetos_y_arrays() {
        assert_eq!(busca(&doc(), "a.b[0]").and_then(Json::as_i64), Some(10));
        assert_eq!(busca(&doc(), "a.b.1.c").and_then(Json::as_str), Some("hola"));
        assert_eq!(busca(&doc(), "a.b[1].c").and_then(Json::as_str), Some("hola"));
        assert_eq!(busca(&doc(), "n").and_then(Json::as_i64), Some(3));
    }

    #[test]
    fn una_ruta_que_no_existe_es_none() {
        assert!(busca(&doc(), "a.zzz").is_none());
        assert!(busca(&doc(), "a.b[9]").is_none());
        assert!(busca(&doc(), "n.mas").is_none(), "un escalar no se recorre");
        assert!(busca(&doc(), "a.b[x]").is_none(), "un índice no numérico no vale");
    }

    #[test]
    fn la_ruta_vacia_devuelve_la_raiz() {
        assert_eq!(busca(&doc(), ""), Some(&doc()));
    }

    #[test]
    fn lista_claves_o_indices() {
        assert_eq!(lista(&doc()), vec!["a", "n", "z"]);
        assert_eq!(lista(busca(&doc(), "a.b").unwrap()), vec!["0", "1"]);
        assert_eq!(lista(busca(&doc(), "n").unwrap()), vec!["3"]);
    }

    #[test]
    fn los_escalares_salen_en_llano() {
        assert_eq!(plano(busca(&doc(), "n").unwrap()), "3");
        assert_eq!(plano(busca(&doc(), "z").unwrap()), "null");
        assert_eq!(plano(busca(&doc(), "a.b[1].c").unwrap()), "hola");
    }
}

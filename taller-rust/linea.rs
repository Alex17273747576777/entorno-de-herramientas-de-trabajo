//! linea.rs · saca líneas concretas de un fichero (por rango) y las numera si se pide.
//!
//! Qué hace : lee un fichero y entrega las líneas indicadas: todas, un rango `N..M`,
//!            o desde/hasta por opción. Puede numerarlas y emitir JSON.
//! Qué no hace: no modifica el fichero ni interpreta su contenido.
//! Uso: linea FICHERO [N..M | --desde N] [--hasta M] [--numerar] [--json]

mod comun;

use comun::Json;
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Fila {
    pub numero: usize, // 1-based
    pub texto: String,
}

/// Líneas del rango pedido, 1-based e inclusivo; se recorta al tamaño real.
pub fn rango(texto: &str, desde: usize, hasta: usize) -> Vec<Fila> {
    texto
        .lines()
        .enumerate()
        .map(|(i, l)| Fila { numero: i + 1, texto: l.to_string() })
        .filter(|f| f.numero >= desde.max(1) && f.numero <= hasta)
        .collect()
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut fichero: Option<String> = None;
    let mut desde: usize = 1;
    let mut hasta: usize = usize::MAX;
    let mut numerar = false;
    let mut como_json = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--desde" => desde = argv.next().and_then(|v| v.parse().ok()).unwrap_or(1),
            "--hasta" => hasta = argv.next().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX),
            "--numerar" => numerar = true,
            "--json" => como_json = true,
            otro => match otro.split_once("..") {
                Some((n, m)) if n.parse::<usize>().is_ok() && m.parse::<usize>().is_ok() => {
                    desde = n.parse().unwrap_or(1);
                    hasta = m.parse().unwrap_or(usize::MAX);
                }
                _ => fichero = Some(otro.to_string()),
            },
        }
    }
    let Some(f) = fichero else {
        println!("uso: linea FICHERO [N..M | --desde N] [--hasta M] [--numerar] [--json]");
        return ExitCode::from(2);
    };
    let texto = match std::fs::read_to_string(&f) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("no se pudo leer {f}: {e}");
            return ExitCode::from(2);
        }
    };
    let filas = rango(&texto, desde, hasta);
    if como_json {
        let doc = Json::Arr(
            filas
                .iter()
                .map(|x| Json::obj(vec![("numero", Json::int(x.numero as i64)), ("texto", Json::str(x.texto.clone()))]))
                .collect(),
        );
        println!("{}", doc.to_pretty());
    } else {
        for x in &filas {
            if numerar {
                println!("{:5}  {}", x.numero, x.texto);
            } else {
                println!("{}", x.texto);
            }
        }
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_el_texto_por_defecto() {
        let f = rango("a\nb\nc\n", 1, usize::MAX);
        assert_eq!(f.len(), 3);
        assert_eq!(f[0].numero, 1);
        assert_eq!(f[2].texto, "c");
    }

    #[test]
    fn un_rango_concreto_es_inclusivo() {
        let f = rango("a\nb\nc\nd\n", 2, 3);
        assert_eq!(f.iter().map(|x| x.texto.as_str()).collect::<Vec<_>>(), vec!["b", "c"]);
    }

    #[test]
    fn fuera_de_rango_se_recorta() {
        assert!(rango("a\nb\n", 5, 10).is_empty());
        assert_eq!(rango("a\nb\n", 1, 99).len(), 2);
        // desde 0 se trata como 1
        assert_eq!(rango("a\nb\n", 0, 1).len(), 1);
    }

    #[test]
    fn el_vacio_no_da_lineas() {
        assert!(rango("", 1, 10).is_empty());
    }
}

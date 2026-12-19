//! contar.rs · cuenta lo que un texto tiene, distinguiendo caracteres de bytes.
//!
//! Qué hace : por fichero y en total, cuenta líneas, palabras, caracteres (no bytes),
//!            bytes, párrafos y líneas no vacías. UTF-8 de verdad: «á» es 1 carácter y 2 bytes.
//! Qué no hace: no mide longitud de publicación ni aplica topes (eso es `medir_pieza`);
//!            solo cuenta.
//! Uso: contar FICHERO... [--json SALIDA]

mod comun;

use comun::Json;
use std::process::ExitCode;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Cuenta {
    pub lineas: usize,
    pub lineas_no_vacias: usize,
    pub palabras: usize,
    pub caracteres: usize,
    pub bytes: usize,
    pub parrafos: usize,
}

impl Cuenta {
    pub fn suma(&self, otra: &Cuenta) -> Cuenta {
        Cuenta {
            lineas: self.lineas + otra.lineas,
            lineas_no_vacias: self.lineas_no_vacias + otra.lineas_no_vacias,
            palabras: self.palabras + otra.palabras,
            caracteres: self.caracteres + otra.caracteres,
            bytes: self.bytes + otra.bytes,
            parrafos: self.parrafos + otra.parrafos,
        }
    }
}

pub fn cuenta(texto: &str) -> Cuenta {
    let lineas: Vec<&str> = texto.lines().collect();
    let mut parrafos = 0;
    let mut en_parrafo = false;
    for l in &lineas {
        if l.trim().is_empty() {
            en_parrafo = false;
        } else if !en_parrafo {
            parrafos += 1;
            en_parrafo = true;
        }
    }
    Cuenta {
        lineas: lineas.len(),
        lineas_no_vacias: lineas.iter().filter(|l| !l.trim().is_empty()).count(),
        palabras: texto.split_whitespace().count(),
        caracteres: texto.chars().count(),
        bytes: texto.as_bytes().len(),
        parrafos,
    }
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ficheros: Vec<String> = Vec::new();
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--json" => salida = argv.next(),
            otro => ficheros.push(otro.to_string()),
        }
    }
    if ficheros.is_empty() {
        println!("uso: contar FICHERO... [--json SALIDA]");
        return ExitCode::from(2);
    }
    let mut filas: Vec<(String, Cuenta)> = Vec::new();
    let mut total = Cuenta::default();
    for f in &ficheros {
        let texto = match std::fs::read(f) {
            Ok(b) => String::from_utf8_lossy(&b).to_string(),
            Err(e) => {
                eprintln!("no se pudo leer {f}: {e}");
                return ExitCode::from(2);
            }
        };
        let c = cuenta(&texto);
        total = total.suma(&c);
        println!(
            "  {:6} líneas ({:6} no vacías) · {:7} palabras · {:8} caracteres · {:8} bytes · {:4} párrafos  {f}",
            c.lineas, c.lineas_no_vacias, c.palabras, c.caracteres, c.bytes, c.parrafos
        );
        filas.push((f.clone(), c));
    }
    println!(
        "  TOTAL: {} líneas · {} palabras · {} caracteres · {} bytes · {} párrafos",
        total.lineas, total.palabras, total.caracteres, total.bytes, total.parrafos
    );
    if let Some(ruta) = salida {
        let doc = Json::obj(vec![
            (
                "ficheros",
                Json::Obj(
                    filas
                        .iter()
                        .map(|(f, c)| {
                            (
                                f.clone(),
                                Json::obj(vec![
                                    ("lineas", Json::int(c.lineas as i64)),
                                    ("lineas_no_vacias", Json::int(c.lineas_no_vacias as i64)),
                                    ("palabras", Json::int(c.palabras as i64)),
                                    ("caracteres", Json::int(c.caracteres as i64)),
                                    ("bytes", Json::int(c.bytes as i64)),
                                    ("parrafos", Json::int(c.parrafos as i64)),
                                ]),
                            )
                        })
                        .collect(),
                ),
            ),
            ("total", Json::int(total.caracteres as i64)),
        ]);
        if let Err(e) = std::fs::write(&ruta, doc.to_pretty()) {
            eprintln!("no se pudo escribir {ruta}: {e}");
            return ExitCode::from(2);
        }
        println!("  JSON: {ruta}");
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuenta_lo_simple() {
        let c = cuenta("uno dos\ntres\n");
        assert_eq!(c.lineas, 2);
        assert_eq!(c.palabras, 3);
        assert_eq!(c.parrafos, 1);
        assert_eq!(c.lineas_no_vacias, 2);
    }

    #[test]
    fn caracteres_no_son_bytes() {
        let c = cuenta("áéíóú ñ 中文");
        assert_eq!(c.caracteres, 10, "letras y espacios cuentan 1");
        assert!(c.bytes > c.caracteres, "{} vs {}", c.bytes, c.caracteres);
    }

    #[test]
    fn los_parrafos_se_separan_por_lineas_vacias() {
        let c = cuenta("a\nb\n\nc\n\n\n d\n");
        assert_eq!(c.parrafos, 3, "a+b es un párrafo, c otro y d otro");
    }

    #[test]
    fn el_vacio_es_cero() {
        let c = cuenta("");
        assert_eq!(c, Cuenta::default());
    }

    #[test]
    fn la_suma_acumula() {
        let a = cuenta("uno\n");
        let b = cuenta("dos tres\n");
        let t = a.suma(&b);
        assert_eq!(t.lineas, 2);
        assert_eq!(t.palabras, 3);
    }
}

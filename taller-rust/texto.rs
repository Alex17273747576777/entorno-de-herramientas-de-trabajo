//! texto.rs · normaliza ficheros de texto: BOM, CRLF, espacios finales y saltos de más.
//!
//! Qué hace : quita el BOM, convierte CRLF en LF, elimina espacios y tabulaciones al final
//!            de cada línea, colapsa 3+ saltos de línea seguidos en 2 (un solo párrafo) y
//!            garantiza exactamente un salto final. Informa qué cambiaría y, con --aplicar,
//!            lo escribe.
//! Qué no hace: no toca el contenido de las líneas (ni acentos ni indentación inicial).
//! Uso: texto FICHERO... [--aplicar] [--json SALIDA]

mod comun;

use comun::Json;
use std::process::ExitCode;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cambio {
    pub bom: bool,
    pub crlf: usize,
    pub espacios_finales: usize,
    pub lineas_en_blanco: usize,
    pub salto_final: bool,
}

impl Cambio {
    pub fn hay(&self) -> bool {
        self.bom || self.crlf > 0 || self.espacios_finales > 0 || self.lineas_en_blanco > 0 || self.salto_final
    }
}

/// (texto normalizado, cambios contados).
pub fn normaliza(entrada: &str) -> (String, Cambio) {
    let mut c = Cambio {
        bom: entrada.starts_with('\u{feff}'),
        ..Default::default()
    };
    let mut t = entrada.strip_prefix('\u{feff}').unwrap_or(entrada).to_string();
    c.crlf = t.matches("\r\n").count();
    t = t.replace("\r\n", "\n").replace('\r', "\n");
    let lineas: Vec<&str> = t.split('\n').collect();
    let mut sin_espacios: Vec<String> = Vec::with_capacity(lineas.len());
    for l in &lineas {
        let limpia = l.trim_end();
        if limpia.len() != l.len() {
            c.espacios_finales += 1;
        }
        sin_espacios.push(limpia.to_string());
    }
    let mut salida = String::new();
    let mut vacias = 0;
    for l in &sin_espacios {
        if l.is_empty() {
            vacias += 1;
            continue;
        }
        if vacias > 0 {
            // un párrafo: como mucho una línea en blanco entre bloques
            let deja = if vacias > 1 { c.lineas_en_blanco += vacias - 1; 1 } else { 1 };
            salida.push_str(&"\n".repeat(deja));
            vacias = 0;
        }
        if !salida.is_empty() && !salida.ends_with('\n') {
            salida.push('\n');
        }
        salida.push_str(l);
        salida.push('\n');
    }
    let final_ok = salida == t;
    let quedan = sin_espacios.iter().rev().take_while(|l| l.is_empty()).count();
    if quedan > 1 {
        c.lineas_en_blanco += quedan - 1;
    }
    c.salto_final = !t.ends_with('\n') || t.ends_with("\n\n");
    if !final_ok {
        while salida.ends_with("\n\n") {
            salida.pop();
        }
    }
    (salida, c)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ficheros: Vec<String> = Vec::new();
    let mut aplicar = false;
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--aplicar" => aplicar = true,
            "--json" => salida = argv.next(),
            otro => ficheros.push(otro.to_string()),
        }
    }
    if ficheros.is_empty() {
        println!("uso: texto FICHERO... [--aplicar] [--json SALIDA]");
        return ExitCode::from(2);
    }
    let mut informe: Vec<(String, Cambio)> = Vec::new();
    let mut cambiados = 0;
    for f in &ficheros {
        let texto = match std::fs::read_to_string(f) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("no se pudo leer {f}: {e}");
                return ExitCode::from(2);
            }
        };
        let (nuevo, c) = normaliza(&texto);
        if c.hay() {
            cambiados += 1;
            println!(
                "  {f}: BOM {} · CRLF {} · espacios finales {} · líneas en blanco {} · salto final {}",
                c.bom as usize, c.crlf, c.espacios_finales, c.lineas_en_blanco, c.salto_final as usize
            );
            if aplicar {
                if let Err(e) = std::fs::write(f, &nuevo) {
                    eprintln!("no se pudo escribir {f}: {e}");
                    return ExitCode::from(2);
                }
            }
        }
        informe.push((f.clone(), c));
    }
    println!("  {} ficheros · {cambiados} con cambios{}", ficheros.len(), if aplicar { " (aplicados)" } else { " (usa --aplicar)" });
    if let Some(ruta) = salida {
        let doc = Json::Obj(
            informe
                .iter()
                .map(|(f, c)| {
                    (
                        f.clone(),
                        Json::obj(vec![
                            ("bom", Json::Bool(c.bom)),
                            ("crlf", Json::int(c.crlf as i64)),
                            ("espacios_finales", Json::int(c.espacios_finales as i64)),
                            ("lineas_en_blanco", Json::int(c.lineas_en_blanco as i64)),
                            ("salto_final", Json::Bool(c.salto_final)),
                        ]),
                    )
                })
                .collect(),
        );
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
    fn un_texto_limpio_no_cambia() {
        let t = "hola\n\nmundo\n";
        let (n, c) = normaliza(t);
        assert_eq!(n, t);
        assert!(!c.hay(), "{c:?}");
    }

    #[test]
    fn quita_bom_y_crlf() {
        let (n, c) = normaliza("\u{feff}hola\r\nmundo\r\n");
        assert_eq!(n, "hola\nmundo\n");
        assert!(c.bom);
        assert_eq!(c.crlf, 2);
    }

    #[test]
    fn quita_espacios_finales_sin_tocar_la_indentacion() {
        let (n, c) = normaliza("  sangrado  \nlinea\t\n");
        assert_eq!(n, "  sangrado\nlinea\n");
        assert_eq!(c.espacios_finales, 2);
    }

    #[test]
    fn colapsa_saltos_de_mas() {
        let (n, c) = normaliza("a\n\n\n\nb\n");
        assert_eq!(n, "a\n\nb\n");
        assert!(c.lineas_en_blanco >= 2, "{c:?}");
    }

    #[test]
    fn garantiza_un_solo_salto_final() {
        let (n, c) = normaliza("hola");
        assert_eq!(n, "hola\n");
        assert!(c.salto_final);
        let (n, _) = normaliza("hola\n\n\n");
        assert_eq!(n, "hola\n");
    }

    #[test]
    fn el_contenido_de_las_lineas_se_respeta() {
        let (n, _) = normaliza("  áéíóú ñ 中文 \n");
        assert_eq!(n, "  áéíóú ñ 中文\n");
    }
}

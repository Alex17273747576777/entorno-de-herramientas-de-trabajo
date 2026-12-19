//! plantilla.rs · rellena una plantilla de texto con datos JSON.
//!
//! Qué hace : sustituye cada `{{clave}}` (o `{{a.b}}` para objetos anidados) por el valor
//!            correspondiente del JSON, convierte números y booleanos a texto y deja
//!            intacto lo que no encuentra, declarándolo y saliendo con 1.
//! Qué no hace: no ejecuta código ni evalúa expresiones; no escapa HTML.
//! Uso: plantilla PLANTILLA.md DATOS.json [--salida FICHERO]

mod comun;

use comun::Json;
use std::process::ExitCode;

fn valor(v: &Json) -> String {
    match v {
        Json::Str(s) => s.clone(),
        Json::Num(n) => n.clone(),
        Json::Bool(b) => b.to_string(),
        Json::Null => String::new(),
        otro => otro.to_pretty(),
    }
}

fn busca<'a>(raiz: &'a Json, ruta: &str) -> Option<&'a Json> {
    let mut actual = raiz;
    for parte in ruta.split('.') {
        actual = actual.get(parte)?;
    }
    Some(actual)
}

/// (texto relleno, claves no encontradas)
pub fn rellena(plantilla: &str, datos: &Json) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut faltan: Vec<String> = Vec::new();
    let mut resto = plantilla;
    while let Some(i) = resto.find("{{") {
        let Some(j) = resto[i..].find("}}") else { break };
        out.push_str(&resto[..i]);
        let clave = resto[i + 2..i + j].trim();
        match busca(datos, clave) {
            Some(v) => out.push_str(&valor(v)),
            None => {
                out.push_str(&resto[i..i + j + 2]);
                if !faltan.contains(&clave.to_string()) {
                    faltan.push(clave.to_string());
                }
            }
        }
        resto = &resto[i + j + 2..];
    }
    out.push_str(resto);
    (out, faltan)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut plantilla: Option<String> = None;
    let mut datos: Option<String> = None;
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--salida" => salida = argv.next(),
            otro => {
                if plantilla.is_none() {
                    plantilla = Some(otro.to_string());
                } else {
                    datos = Some(otro.to_string());
                }
            }
        }
    }
    let (Some(p), Some(d)) = (plantilla, datos) else {
        println!("uso: plantilla PLANTILLA.md DATOS.json [--salida FICHERO]");
        return ExitCode::from(2);
    };
    let texto = match std::fs::read_to_string(&p) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("no se pudo leer {p}: {e}");
            return ExitCode::from(2);
        }
    };
    let datos_json = match std::fs::read_to_string(&d).ok().and_then(|t| Json::parse(&t)) {
        Some(v) => v,
        None => {
            eprintln!("{d}: no es JSON válido");
            return ExitCode::from(2);
        }
    };
    let (relleno, faltan) = rellena(&texto, &datos_json);
    for f in &faltan {
        eprintln!("  aviso: clave sin valor: {{{{{f}}}}}");
    }
    match salida {
        Some(r) => {
            if let Err(e) = std::fs::write(&r, &relleno) {
                eprintln!("no se pudo escribir {r}: {e}");
                return ExitCode::from(2);
            }
            println!("  escrito: {r}");
        }
        None => print!("{relleno}"),
    }
    ExitCode::from(if faltan.is_empty() { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn datos() -> Json {
        Json::parse(r#"{"nombre": "Marea", "n": 3, "ok": true, "sub": {"x": "anidado"}, "nulo": null}"#).unwrap()
    }

    #[test]
    fn sustituye_claves_simples_y_tipos() {
        let (t, faltan) = rellena("hola {{nombre}}, {{n}} y {{ok}}", &datos());
        assert_eq!(t, "hola Marea, 3 y true");
        assert!(faltan.is_empty());
    }

    #[test]
    fn sustituye_anidadas_y_null() {
        let (t, _) = rellena("{{sub.x}}[{{nulo}}]", &datos());
        assert_eq!(t, "anidado[]");
    }

    #[test]
    fn lo_que_falta_se_queda_y_se_declara() {
        let (t, faltan) = rellena("a {{no_existe}} b", &datos());
        assert_eq!(t, "a {{no_existe}} b");
        assert_eq!(faltan, vec!["no_existe"]);
        // una clave repetida solo se declara una vez
        let (_, faltan) = rellena("{{x}} {{x}}", &datos());
        assert_eq!(faltan, vec!["x"]);
    }

    #[test]
    fn sin_marcas_no_cambia_nada() {
        let (t, faltan) = rellena("texto normal", &datos());
        assert_eq!(t, "texto normal");
        assert!(faltan.is_empty());
    }

    #[test]
    fn una_marca_sin_cierre_se_deja_tal_cual() {
        let (t, _) = rellena("inicio {{sin cierre", &datos());
        assert_eq!(t, "inicio {{sin cierre");
    }

    #[test]
    fn los_espacios_dentro_de_la_marca_se_ignoran() {
        let (t, _) = rellena("{{ nombre }}", &datos());
        assert_eq!(t, "Marea");
    }
}

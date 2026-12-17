//! clasificar_arbol.rs · clasifica los índices descubiertos en el árbol de tres ramas.
//!
//! 1 · ACTUALES      : vivo hoy y útil ya (índice/listado abierto, o repo de la casa).
//! 2 · ANTERIORES    : muerto o retirado hoy (se conserva como historia, no se borra).
//! 3 · BETA/POTENCIA : vivo pero en fase temprana (preview/beta/alpha en su URL o nombre).
//!
//! Entrada : $ARBOL_ENTRADA o _informes/ojo-indices.jsonl (JSONL)
//! Salida  : $ARBOL_SALIDA o _trabajo/arbol-clasificado.json (+ resumen por pantalla)
//! No hace: no descarga contenido ni decide calidad; solo estado y fase, medidos.

mod comun;

use comun::Json;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const MARCAS_BETA: [&str; 6] = ["preview", "beta", "alpha", "dev", "nightly", "canary"];

pub fn rama(url: &str, codigo: i64) -> &'static str {
    if codigo != 200 {
        return "anteriores";
    }
    let u = url.to_lowercase();
    if MARCAS_BETA.iter().any(|m| u.contains(m)) {
        "beta-potencial"
    } else {
        "actuales"
    }
}

pub fn arbol_de(lineas: &str) -> Json {
    let mut actuales = Vec::new();
    let mut anteriores = Vec::new();
    let mut beta = Vec::new();
    for linea in lineas.lines() {
        let l = linea.trim();
        if !l.starts_with('{') {
            continue;
        }
        let Some(v) = Json::parse(l) else { continue };
        let url = v.get("url").and_then(Json::as_str).unwrap_or("").to_string();
        let fuente = v.get("fuente").and_then(Json::as_str).unwrap_or("").to_string();
        let codigo = v.get("codigo").and_then(Json::as_i64).unwrap_or(0);
        let fila = Json::obj(vec![
            ("url", Json::str(url.clone())),
            ("fuente", Json::str(fuente)),
            ("codigo", Json::int(codigo)),
        ]);
        match rama(&url, codigo) {
            "anteriores" => anteriores.push(fila),
            "beta-potencial" => beta.push(fila),
            _ => actuales.push(fila),
        }
    }
    Json::obj(vec![
        ("actuales", Json::Arr(actuales)),
        ("anteriores", Json::Arr(anteriores)),
        ("beta-potencial", Json::Arr(beta)),
    ])
}

fn main() -> ExitCode {
    let entrada = PathBuf::from(std::env::var("ARBOL_ENTRADA").unwrap_or_else(|_| "_informes/ojo-indices.jsonl".into()));
    let salida = PathBuf::from(std::env::var("ARBOL_SALIDA").unwrap_or_else(|_| "_trabajo/arbol-clasificado.json".into()));
    if !entrada.exists() {
        println!(
            "falta la entrada: {}\n  (generarla con ojo_indices, o indicar otra con ARBOL_ENTRADA)",
            entrada.display()
        );
        return ExitCode::from(2);
    }
    let Ok(texto) = fs::read_to_string(&entrada) else {
        println!("no se pudo leer: {}", entrada.display());
        return ExitCode::from(2);
    };
    let arbol = arbol_de(&texto);
    if let Some(dir) = salida.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Err(e) = fs::write(&salida, arbol.to_pretty()) {
        println!("no se pudo escribir {}: {e}", salida.display());
        return ExitCode::from(2);
    }
    if let Json::Obj(pares) = &arbol {
        for (k, v) in pares {
            let n = if let Json::Arr(a) = v { a.len() } else { 0 };
            println!("{k:14} {n:4}");
        }
        println!("muertos (rama anteriores):");
        if let Some(Json::Arr(anteriores)) = arbol.get("anteriores") {
            for e in anteriores.iter().take(20) {
                let url = e.get("url").and_then(Json::as_str).unwrap_or("");
                let codigo = e.get("codigo").and_then(Json::as_i64).unwrap_or(0);
                let recorte: String = url.chars().take(90).collect();
                println!("   ✗ {recorte} {codigo}");
            }
        }
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_tres_ramas_se_distinguen() {
        assert_eq!(rama("https://github.com/x", 200), "actuales");
        assert_eq!(rama("https://muerto.org/x", 404), "anteriores");
        assert_eq!(rama("https://proyecto-beta.dev/x", 200), "beta-potencial");
        assert_eq!(rama("https://preview.algo.org", 200), "beta-potencial");
    }

    #[test]
    fn el_jsonl_se_clasifica_y_conserva_campos() {
        let entrada = "{\"url\": \"https://a.org\", \"fuente\": \"ojo\", \"codigo\": 200}\n\
                       {\"url\": \"https://b.org\", \"fuente\": \"ojo\", \"codigo\": 500}\n\
                       basura que no es json\n\
                       {\"url\": \"https://c-beta.org\", \"fuente\": \"vigia\", \"codigo\": 200}\n";
        let arbol = arbol_de(entrada);
        if let Some(Json::Arr(a)) = arbol.get("actuales") {
            assert_eq!(a.len(), 1);
        } else {
            panic!("sin rama actuales");
        }
        if let Some(Json::Arr(a)) = arbol.get("anteriores") {
            assert_eq!(a.len(), 1);
            assert_eq!(a[0].get("codigo").and_then(Json::as_i64), Some(500));
        } else {
            panic!("sin rama anteriores");
        }
        if let Some(Json::Arr(a)) = arbol.get("beta-potencial") {
            assert_eq!(a.len(), 1);
            assert_eq!(a[0].get("fuente").and_then(Json::as_str), Some("vigia"));
        } else {
            panic!("sin rama beta");
        }
    }
}

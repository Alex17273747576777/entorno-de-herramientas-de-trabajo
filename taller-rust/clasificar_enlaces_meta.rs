//! clasificar_enlaces_meta.rs · categoriza enlaces por riesgo frente a las políticas de Meta.
//!
//! Qué hace : extrae todas las URLs de una carpeta (o fichero), las clasifica por dominio en
//!            SEGURO / REVISAR / ALTO RIESGO y, con --vivo, comprueba en paralelo que respondan.
//! Qué no hace: no es el veredicto de Facebook. Es una clasificación heurística basada en la
//!            política de propiedad intelectual de Meta leída el 2026-12-15 más las prácticas
//!            habituales. No descarga contenido.
//!
//! Uso: clasificar_enlaces_meta RUTA [--vivo] [--json]

mod comun;

use comun::{clasifica, Json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// `{u.rstrip(".,;:`") for u in re.findall(r"https?://[^\s)\]>\"'`]+", texto)}`
pub fn extrae(texto: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let mut i = 0;
    while i < texto.len() {
        let resto = &texto[i..];
        let inicio = if resto.starts_with("https://") {
            Some(i + 8)
        } else if resto.starts_with("http://") {
            Some(i + 7)
        } else {
            None
        };
        if let Some(mut j) = inicio {
            let desde = j;
            while j < texto.len() {
                let c = texto[j..].chars().next().unwrap();
                if c.is_whitespace() || matches!(c, ')' | ']' | '>' | '"' | '\'' | '`') {
                    break;
                }
                j += c.len_utf8();
            }
            let u = texto[i..j].trim_end_matches(['.', ',', ';', ':', '`']).to_string();
            if j > desde && !v.contains(&u) {
                v.push(u);
            }
            i = j;
        } else {
            i += texto[i..].chars().next().unwrap().len_utf8();
        }
    }
    v.sort();
    v
}

fn vivo(url: &str) -> String {
    let r = Command::new("curl")
        .args(["-s", "-o", "/dev/null", "-w", "%{http_code}", "--max-time", "12", "-L", "-A", "Mozilla/5.0 Marea", url])
        .output();
    match r {
        Ok(o) => {
            let t = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if t.is_empty() { "000".into() } else { t }
        }
        Err(_) => "000".into(),
    }
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ruta: Option<PathBuf> = None;
    let mut con_vivo = false;
    let mut como_json = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--vivo" => con_vivo = true,
            "--json" => como_json = true,
            otro => ruta = Some(PathBuf::from(otro)),
        }
    }
    let Some(ruta) = ruta else {
        println!("uso: clasificar_enlaces_meta RUTA [--vivo] [--json]");
        return ExitCode::from(2);
    };
    let mut ficheros: Vec<PathBuf> = if ruta.is_dir() {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&ruta)
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().map(|x| x == "md").unwrap_or(false))
                    .collect()
            })
            .unwrap_or_default();
        v.sort();
        v
    } else {
        vec![ruta.clone()]
    };
    ficheros.retain(|f| !f.file_name().map(|n| n.to_string_lossy().contains("comentario")).unwrap_or(false));
    let mut informe: Vec<(String, Json)> = Vec::new();
    for f in &ficheros {
        let Ok(texto) = std::fs::read_to_string(f) else { continue };
        let urls = extrae(&texto);
        let mut filas = Vec::new();
        let mut cuenta: BTreeMap<&'static str, usize> = BTreeMap::new();
        for u in &urls {
            let (cat, motivo) = clasifica(u);
            *cuenta.entry(cat).or_insert(0) += 1;
            let mut fila = Json::obj(vec![
                ("url", Json::str(u.clone())),
                ("categoria", Json::str(cat)),
                ("motivo", Json::str(motivo)),
            ]);
            if con_vivo {
                let http = vivo(u);
                if let Json::Obj(p) = &mut fila {
                    p.push(("http".into(), Json::str(http)));
                }
            }
            filas.push(fila);
        }
        let nombre = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let resumen: Vec<String> = cuenta.iter().map(|(k, v)| format!("{k}:{v}")).collect();
        println!("  {nombre:40} {:3} URLs  {}", urls.len(), resumen.join("  "));
        for fila in &filas {
            if fila.get("categoria").and_then(Json::as_str) == Some("ALTO RIESGO") {
                let u = fila.get("url").and_then(Json::as_str).unwrap_or("");
                let motivo = fila.get("motivo").and_then(Json::as_str).unwrap_or("");
                let http = fila.get("http").and_then(Json::as_str).map(|h| format!(" · HTTP {h}")).unwrap_or_default();
                let recorte: String = u.chars().take(80).collect();
                println!("       ⚠ {recorte} · {motivo}{http}");
            }
        }
        informe.push((nombre, Json::Arr(filas)));
    }
    if como_json {
        let salida = Path::new("_informes").join("enlaces-meta.json");
        if let Some(dir) = salida.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let doc = Json::Obj(informe);
        if std::fs::write(&salida, doc.to_pretty()).is_ok() {
            println!("  JSON: {}", salida.display());
        }
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extrae_recorta_la_puntuacion_final_y_deduplica() {
        let t = "mira https://a.org/x. y (https://b.org/y), otra https://a.org/x.";
        let v = extrae(t);
        assert_eq!(v, vec!["https://a.org/x", "https://b.org/y"]);
    }

    #[test]
    fn extrae_respeta_comillas_y_parentesis() {
        let t = "[enlace](https://c.org/z) y \"https://d.org/w\" y `https://e.org/v`";
        let v = extrae(t);
        assert!(v.contains(&"https://c.org/z".to_string()));
        assert!(v.contains(&"https://d.org/w".to_string()));
        assert!(v.contains(&"https://e.org/v".to_string()));
    }

    #[test]
    fn extrae_ignora_lo_que_no_es_url() {
        assert!(extrae("sin enlaces, solo texto").is_empty());
        assert!(extrae("http no es una url").is_empty());
    }

    #[test]
    fn casos_de_borde_no_panican() {
        assert!(extrae("").is_empty());
        assert!(extrae("http://").is_empty(), "un esquema suelto no es una URL");
        assert!(extrae("https://").is_empty());
        let enorme = "https://a.org/x ".repeat(10_000);
        assert_eq!(extrae(&enorme).len(), 1, "se deduplica");
    }

}

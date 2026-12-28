//! buscar_v2.rs · segunda pasada del buscador, con segmentos de ruta exactos.
//!
//! Par Rust de `entorno/buscar-v2.py`: la primera versión buscaba subcadenas y
//! contaba «ai/» dentro de «reikai/», inflando el conteo de Reikai a 1681
//! archivos cuando tiene cero. Aquí se compara por segmentos completos.
//! Desviaciones declaradas frente al Python:
//! - El token se lee de `$MEDIR_TOKENS` si está fijado, si no de la primera
//!   línea de `/home/user/.gh-tokens` (como el original), y si ese fichero no
//!   existe, del almacén local de la casa. La salida va a `$MEDIR_WORK_DIR` si
//!   está fijado, si no a `/opt/work`, y se crea si falta (el original truena).
//! - Una rama por defecto ausente vale `main` y una entrada de árbol sin
//!   `path`/`type` se salta, en vez de `KeyError`; un fallo de transporte o de
//!   JSON vale como error 0 en vez de traceback.
//! Uso: buscar_v2   (sin argumentos, como el original)

use std::path::PathBuf;
use std::process::ExitCode;
use taller_cargo::comun::Json;

pub const OBJETIVOS: [(&str, &[&str], &[&str]); 7] = [
    ("feed", &["feed", "feeds"], &[]),
    (
        "sugerencias",
        &["suggest", "suggestion", "suggestions", "recommend", "recommendations", "similar", "discover"],
        &[],
    ),
    (
        "IA",
        &["ai", "llm", "embeddings", "onnx", "inference"],
        &[".onnx", "tensor"],
    ),
    ("sync", &["sync", "backup", "backups", "restore", "webdav"], &[]),
    (
        "velocidad",
        &["cache", "caching", "prefetch", "performance", "benchmark"],
        &[],
    ),
    ("lector", &["reader", "viewer", "pager"], &[]),
    (
        "extensiones",
        &["extension", "extensions", "source", "sources"],
        &[],
    ),
];

pub const REPOS: [&str; 9] = [
    "salmanbappi/AniZen",
    "Harrys-HQ/ShinKu",
    "Kototoro-app/Kototoro",
    "Noirero/Miyorare",
    "HuzaifaKhalid1311/DropSauce",
    "unseensnick/Reikai",
    "PineappleTwilight/houri",
    "ifritraen/kisara",
    "komikku-app/komikku",
];

pub fn resolver_token() -> Option<String> {
    if let Ok(ruta) = std::env::var("MEDIR_TOKENS") {
        if !ruta.is_empty() {
            if let Ok(texto) = std::fs::read_to_string(&ruta) {
                return Some(texto.lines().next().unwrap_or("").trim().to_string());
            }
            return None;
        }
    }
    if let Ok(texto) = std::fs::read_to_string("/home/user/.gh-tokens") {
        return Some(texto.lines().next().unwrap_or("").trim().to_string());
    }
    let home = std::env::var_os("HOME")?;
    let ruta = PathBuf::from(home).join(".config/sesion/tokens.json");
    let texto = std::fs::read_to_string(ruta).ok()?;
    let datos = Json::parse(&texto)?;
    for clave in ["github_fino", "github_clasico"] {
        if let Some(Json::Str(s)) = datos.get(clave) {
            if !s.is_empty() {
                return Some(s.clone());
            }
        }
    }
    None
}

pub fn salida_json() -> PathBuf {
    match std::env::var("MEDIR_WORK_DIR") {
        Ok(d) if !d.is_empty() => PathBuf::from(d).join("funciones-v2.json"),
        _ => PathBuf::from("/opt/work/funciones-v2.json"),
    }
}

pub fn api_github(token: &str, ruta: &str) -> Result<Json, i64> {
    // gh::get espera la ruta con la `/` inicial (o la URL completa).
    let ruta = if ruta.starts_with('/') {
        ruta.to_string()
    } else {
        format!("/{ruta}")
    };
    taller_cargo::gh::get(token, &ruta)
        .map_err(|e| if e.estado == 0 { 0 } else { e.estado as i64 })
}

/// Conteos por objetivo y muestras `.kt` de todos los objetivos, como en el original.
pub fn contar(rutas: &[String]) -> (Vec<(String, usize)>, Vec<(String, Vec<String>)>) {
    let segmentos: Vec<(String, Vec<String>)> = rutas
        .iter()
        .map(|r| {
            (
                r.clone(),
                r.to_lowercase().split('/').map(|s| s.to_string()).collect(),
            )
        })
        .collect();
    let mut conteo: Vec<(String, usize)> = Vec::new();
    let mut muestras: Vec<(String, Vec<String>)> = Vec::new();
    for (etiqueta, exactos, sufijos) in OBJETIVOS {
        let hits: Vec<&String> = segmentos
            .iter()
            .filter(|(r, segs)| {
                exactos.iter().any(|e| segs.iter().any(|s| s == e))
                    || sufijos.iter().any(|suf| r.to_lowercase().ends_with(suf))
            })
            .map(|(r, _)| r)
            .filter(|h| {
                let baja = h.to_lowercase();
                !baja.contains("/test")
                    && !baja.ends_with(".webp")
                    && !baja.ends_with(".png")
                    && !baja.ends_with(".jpg")
            })
            .collect();
        conteo.push((etiqueta.to_string(), hits.len()));
        let muestra: Vec<String> = hits
            .iter()
            .filter(|h| h.ends_with(".kt"))
            .take(5)
            .map(|h| (*h).clone())
            .collect();
        muestras.push((etiqueta.to_string(), muestra));
    }
    (conteo, muestras)
}

pub fn dumps2(v: &Json) -> String {
    fn escribe(v: &Json, out: &mut String, nivel: usize) {
        match v {
            Json::Arr(a) => {
                if a.is_empty() {
                    out.push_str("[]");
                    return;
                }
                out.push_str("[\n");
                for (i, e) in a.iter().enumerate() {
                    out.push_str(&" ".repeat((nivel + 1) * 2));
                    escribe(e, out, nivel + 1);
                    if i + 1 < a.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&" ".repeat(nivel * 2));
                out.push(']');
            }
            Json::Obj(o) => {
                if o.is_empty() {
                    out.push_str("{}");
                    return;
                }
                out.push_str("{\n");
                for (i, (k, val)) in o.iter().enumerate() {
                    out.push_str(&" ".repeat((nivel + 1) * 2));
                    out.push_str(&taller_cargo::censo::a_compacto(&Json::str(k.clone())));
                    out.push_str(": ");
                    escribe(val, out, nivel + 1);
                    if i + 1 < o.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&" ".repeat(nivel * 2));
                out.push('}');
            }
            otro => out.push_str(&taller_cargo::censo::a_compacto(otro)),
        }
    }
    let mut s = String::new();
    escribe(v, &mut s, 0);
    s
}

fn main() -> ExitCode {
    let Some(token) = resolver_token() else {
        eprintln!("error: no se pudo leer el token (/home/user/.gh-tokens)");
        return ExitCode::from(1);
    };
    let api = |ruta: &str| api_github(&token, ruta);
    let mut resumen: Vec<(String, Json)> = Vec::new();
    for repo in REPOS {
        let d = match api(&format!("repos/{repo}")) {
            Ok(v) => v,
            Err(code) => {
                println!("{repo}: error {code}");
                continue;
            }
        };
        let rama = match d.get("default_branch") {
            Some(Json::Str(s)) => s.clone(),
            _ => "main".to_string(),
        };
        let rutas: Vec<String> = match api(&format!(
            "repos/{repo}/git/trees/{rama}?recursive=1"
        )) {
            Ok(arbol) => match arbol.get("tree") {
                Some(Json::Arr(entradas)) => entradas
                    .iter()
                    .filter(|e| matches!(e.get("type"), Some(Json::Str(t)) if t == "blob"))
                    .filter_map(|e| match e.get("path") {
                        Some(Json::Str(s)) => Some(s.clone()),
                        _ => None,
                    })
                    .collect(),
                _ => Vec::new(),
            },
            Err(_) => Vec::new(),
        };
        let (conteo, muestras) = contar(&rutas);
        println!("\n=== {repo} ===");
        for (k, v) in &conteo {
            println!("  {:<14}{:>5}", k, v);
        }
        if let Some((_, muestra_ia)) = muestras.iter().find(|(k, _)| k == "IA") {
            for m in muestra_ia {
                println!("      IA · {m}");
            }
        }
        let conteo_json = Json::Obj(
            conteo
                .iter()
                .map(|(k, v)| (k.clone(), Json::int(*v as i64)))
                .collect(),
        );
        let muestras_json = Json::Obj(
            muestras
                .iter()
                .map(|(k, v)| {
                    (
                        k.clone(),
                        Json::Arr(v.iter().map(|m| Json::str(m.clone())).collect()),
                    )
                })
                .collect(),
        );
        resumen.push((
            repo.to_string(),
            Json::obj(vec![
                ("conteo", conteo_json),
                ("muestras", muestras_json),
            ]),
        ));
    }
    let salida = salida_json();
    if let Some(padre) = salida.parent() {
        let _ = std::fs::create_dir_all(padre);
    }
    let doc = Json::Obj(resumen.clone());
    if let Err(e) = std::fs::write(&salida, dumps2(&doc)) {
        eprintln!("error: no se pudo escribir {}: {}", salida.to_string_lossy(), e);
        return ExitCode::from(1);
    }
    println!();
    print!("  {:<32}", "repo");
    for (k, _, _) in OBJETIVOS {
        print!("{k:>13}");
    }
    println!();
    println!("  {}", "-".repeat(32 + 13 * OBJETIVOS.len()));
    for (repo, valor) in &resumen {
        print!("  {:<32}", repo);
        if let Some(conteo) = valor.get("conteo") {
            for (k, _, _) in OBJETIVOS {
                let n = conteo.get(k).and_then(|v| v.as_i64()).unwrap_or(0);
                print!("{n:>13}");
            }
        }
        println!();
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_segmentos_son_exactos() {
        let rutas: Vec<String> = [
            "app/ai/Model.kt",
            "reikai/aiello/x.kt",
            "src/feed/a.kt",
            "x/test/y.kt",
            "img/pic.png",
            "a/model.onnx",
            "b/TensorFlow.kt",
            "lector/reader/Reader.kt",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let (conteo, muestras) = contar(&rutas);
        let de = |k: &str| conteo.iter().find(|(n, _)| n == k).unwrap().1;
        assert_eq!(de("IA"), 2); // ai/Model.kt y model.onnx; aiello no cuenta
        assert_eq!(de("feed"), 1);
        assert_eq!(de("lector"), 1); // Reader.kt: segmento 'lector' no, 'reader' sí (minúsculas)
        let ia = &muestras.iter().find(|(k, _)| k == "IA").unwrap().1;
        assert_eq!(ia, &vec!["app/ai/Model.kt".to_string()]);
        // Las muestras .kt se rellenan para TODOS los objetivos, no solo IA
        // (paridad con el original; cazado en la pasada en vivo del 2026-12-28).
        let de_m = |k: &str| &muestras.iter().find(|(n, _)| n == k).unwrap().1;
        assert_eq!(de_m("feed"), &vec!["src/feed/a.kt".to_string()]);
        assert_eq!(de_m("lector"), &vec!["lector/reader/Reader.kt".to_string()]);
        assert!(de_m("sync").is_empty());
    }
}

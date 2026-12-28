//! medir_velocidad.rs · indicios de velocidad de Reikai frente a Komikku, medidos sin emulador.
//!
//! Par Rust de `entorno/medir-velocidad.py`: tests de UI reales (androidTest),
//! uso de WebView en el lector, cachés/prefetch declarados y nº de `.kt`.
//! Es una medición indirecta y se presenta como tal. No es un tiempo en ms.
//! Desviaciones declaradas frente al Python:
//! - El token se lee de `$MEDIR_TOKENS` si está fijado, si no de la primera
//!   línea de `/home/user/.gh-tokens` (como el original), y si ese fichero no
//!   existe, del almacén local de la casa. La salida va a `$MEDIR_WORK_DIR` si
//!   está fijado, si no a `/opt/work`, y se crea si falta (el original truena).
//! - Un campo ausente en la ficha vale `null`/0 en vez de `KeyError`, y un
//!   fallo de transporte o de JSON vale como error 0 en vez de traceback.
//! Uso: medir_velocidad   (sin argumentos, como el original)

use std::path::PathBuf;
use std::process::ExitCode;
use taller_cargo::comun::Json;

pub const REPOS: [&str; 4] = [
    "unseensnick/Reikai",
    "komikku-app/komikku",
    "null2264/yokai",
    "PineappleTwilight/houri",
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
        Ok(d) if !d.is_empty() => PathBuf::from(d).join("medicion-velocidad.json"),
        _ => PathBuf::from("/opt/work/medicion-velocidad.json"),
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

pub fn medir_repo<F: Fn(&str) -> Result<Json, i64>>(api: &F, repo: &str) -> Result<Json, i64> {
    let d = api(&format!("repos/{repo}"))?;
    let rama = match d.get("default_branch") {
        Some(Json::Str(s)) => s.clone(),
        _ => "main".to_string(),
    };
    let rutas: Vec<String> = match api(&format!("repos/{repo}/git/trees/{rama}?recursive=1")) {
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
    let bajas: Vec<String> = rutas.iter().map(|r| r.to_lowercase()).collect();
    let ui_tests: Vec<&String> = bajas
        .iter()
        .filter(|r| r.contains("androidtest") && r.ends_with(".kt"))
        .collect();
    let tests_lector = ui_tests
        .iter()
        .filter(|r| {
            r.contains("reader") || r.contains("viewport") || r.contains("pager") || r.contains("zoom")
        })
        .count();
    let webview = bajas.iter().filter(|r| r.contains("webview") && r.ends_with(".kt")).count();
    let prefetch = bajas.iter().filter(|r| r.contains("prefetch") || r.contains("preload")).count();
    let caches = rutas.iter().filter(|r| r.contains("/cache/") && r.ends_with(".kt")).count();
    let archivos_kt = bajas.iter().filter(|r| r.ends_with(".kt")).count();
    Ok(Json::Obj(vec![
        ("repo".to_string(), Json::str(repo.to_string())),
        (
            "estrellas".to_string(),
            d.get("stargazers_count").cloned().unwrap_or(Json::Null),
        ),
        ("archivos_kt".to_string(), Json::int(archivos_kt as i64)),
        ("tests_ui".to_string(), Json::int(ui_tests.len() as i64)),
        ("tests_de_lector".to_string(), Json::int(tests_lector as i64)),
        ("archivos_webview".to_string(), Json::int(webview as i64)),
        ("prefetch".to_string(), Json::int(prefetch as i64)),
        ("caches".to_string(), Json::int(caches as i64)),
    ]))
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
    let mut filas: Vec<Json> = Vec::new();
    for repo in REPOS {
        match medir_repo(&api, repo) {
            Ok(fila) => filas.push(fila),
            Err(code) => println!("{repo}: error {code}"),
        }
    }
    let cab = format!(
        "  {:<30}{:>7}{:>8}{:>9}{:>13}{:>9}{:>10}{:>8}",
        "repo", "★", ".kt", "testsUI", "testsLector", "webview", "prefetch", "cachés"
    );
    println!("{cab}");
    println!("  {}", "-".repeat(cab.chars().count() - 2));
    for f in &filas {
        let num = |k: &str| f.get(k).and_then(|v| v.as_i64()).unwrap_or(0);
        println!(
            "  {:<30}{:>7}{:>8}{:>9}{:>13}{:>9}{:>10}{:>8}",
            f.get("repo").and_then(|v| v.as_str()).unwrap_or(""),
            taller_cargo::censo::display_py(f.get("estrellas").unwrap_or(&Json::Null)),
            num("archivos_kt"),
            num("tests_ui"),
            num("tests_de_lector"),
            num("archivos_webview"),
            num("prefetch"),
            num("caches")
        );
    }
    let salida = salida_json();
    if let Some(padre) = salida.parent() {
        let _ = std::fs::create_dir_all(padre);
    }
    if let Err(e) = std::fs::write(&salida, dumps2(&Json::Arr(filas))) {
        eprintln!("error: no se pudo escribir {}: {}", salida.to_string_lossy(), e);
        return ExitCode::from(1);
    }
    println!("\n  Medición indirecta: tests de lector y prefetch/caché son indicios de");
    println!("  velocidad, NO un tiempo en milisegundos. Sin emulador no hay ms.");
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn api_fixture(ruta: &str) -> Result<Json, i64> {
        match ruta {
            "repos/a/b" => Ok(Json::obj(vec![
                ("stargazers_count", Json::int(5)),
                ("default_branch", Json::str("main")),
            ])),
            "repos/a/b/git/trees/main?recursive=1" => Ok(Json::obj(vec![(
                "tree",
                Json::Arr(vec![
                    Json::obj(vec![("path", Json::str("app/src/androidTest/ReaderTest.kt")), ("type", Json::str("blob"))]),
                    Json::obj(vec![("path", Json::str("app/src/main/Reader.kt")), ("type", Json::str("blob"))]),
                    Json::obj(vec![("path", Json::str("app/src/main/WebViewHost.kt")), ("type", Json::str("blob"))]),
                    Json::obj(vec![("path", Json::str("app/src/main/cache/PageCache.kt")), ("type", Json::str("blob"))]),
                    Json::obj(vec![("path", Json::str("app/src/main/Prefetch.kt")), ("type", Json::str("blob"))]),
                    Json::obj(vec![("path", Json::str("README.md")), ("type", Json::str("blob"))]),
                    Json::obj(vec![("path", Json::str("dir")), ("type", Json::str("tree"))]),
                ]),
            )])),
            _ => Err(404),
        }
    }

    #[test]
    fn cuenta_los_indicios() {
        let f = medir_repo(&api_fixture, "a/b").unwrap();
        assert_eq!(f.get("archivos_kt"), Some(&Json::int(5)));
        assert_eq!(f.get("tests_ui"), Some(&Json::int(1)));
        assert_eq!(f.get("tests_de_lector"), Some(&Json::int(1)));
        assert_eq!(f.get("archivos_webview"), Some(&Json::int(1)));
        assert_eq!(f.get("prefetch"), Some(&Json::int(1)));
        assert_eq!(f.get("caches"), Some(&Json::int(1)));
        assert_eq!(medir_repo(&api_fixture, "no/existe"), Err(404));
    }
}

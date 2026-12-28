//! medir.rs · mide los repositorios candidatos con la API de GitHub.
//!
//! Par Rust de `entorno/medir.py` (sobre `taller_cargo::gh`): estrellas,
//! licencia, número de archivos, último push y releases de una lista fija de
//! candidatos; no interpreta ni recomienda. Escribe el JSON en `/opt/work`.
//! Desviaciones declaradas frente al Python:
//! - El token se lee de `$MEDIR_TOKENS` si está fijado, si no de la primera
//!   línea de `/home/user/.gh-tokens` (como el original), y si ese fichero no
//!   existe, del almacén local de la casa (`github_fino`/`github_clasico`).
//!   El original truena al abrir el primer fichero en este entorno.
//! - La carpeta de salida es `$MEDIR_WORK_DIR` si está fijada, si no
//!   `/opt/work`, y se crea si falta (el original truena al escribir).
//! - Un campo ausente en la ficha vale `null`/vacío en vez de `KeyError`, y un
//!   fallo de transporte o de JSON vale como error 0 en vez de traceback.
//! Uso: medir   (sin argumentos, como el original; la lista va embebida)

use std::path::PathBuf;
use std::process::ExitCode;
use taller_cargo::comun::Json;

pub const REPOS: [&str; 17] = [
    "komikku-app/komikku",
    "PineappleTwilight/houri",
    "unseensnick/Reikai",
    "null2264/yokai",
    "salmanbappi/AniZen",
    "Harrys-HQ/ShinKu",
    "HuzaifaKhalid1311/DropSauce",
    "Noirero/Miyorare",
    "Kototoro-app/Kototoro",
    "ivucicev/DropSync",
    "Arthurpendragon9876/DeepSync",
    "ifritraen/kisara",
    "Kotatsu-Redo/Kotatsu-Redo",
    "rokku-app/rokku",
    "Wammy-app/Wammy",
    "AppFuton/Futon",
    "mihonapp/mihon",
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
    // Repliegue al almacén local de la casa (lo que tokens.leer leía).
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
        Ok(d) if !d.is_empty() => PathBuf::from(d).join("medicion-candidatos.json"),
        _ => PathBuf::from("/opt/work/medicion-candidatos.json"),
    }
}

/// La API de GitHub como la ve este script: Ok(Json) o Err(código HTTP; 0 si
/// no hubo respuesta utilizable).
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

pub enum ResultadoRepo {
    Error(i64),
    Fila(Json),
}

pub fn medir_repo<F: Fn(&str) -> Result<Json, i64>>(api: &F, r: &str) -> ResultadoRepo {
    let d = match api(&format!("repos/{r}")) {
        Ok(v) => v,
        Err(code) => return ResultadoRepo::Error(code),
    };
    let rama = match d.get("default_branch") {
        Some(Json::Str(s)) => s.clone(),
        _ => "main".to_string(),
    };
    let n_archivos = match api(&format!("repos/{r}/git/trees/{rama}?recursive=1")) {
        Ok(arbol) => match arbol.get("tree") {
            Some(Json::Arr(a)) => a.len(),
            _ => 0,
        },
        Err(_) => 0,
    };
    let n_rel = match api(&format!("repos/{r}/releases?per_page=1")) {
        Ok(Json::Arr(a)) => a.len(),
        _ => 0,
    };
    let lic = {
        let spdx = d.get("license").and_then(|lic| match lic {
            Json::Obj(_) => lic.get("spdx_id"),
            _ => None,
        });
        match spdx {
            Some(v) if taller_cargo::censo::verdadero(v) => v.clone(),
            _ => Json::str("—"),
        }
    };
    let push = match d.get("pushed_at") {
        Some(Json::Str(s)) => s.chars().take(10).collect::<String>(),
        _ => String::new(),
    };
    let fila = Json::Obj(vec![
        ("repo".to_string(), Json::str(r.to_string())),
        (
            "estrellas".to_string(),
            d.get("stargazers_count").cloned().unwrap_or(Json::Null),
        ),
        ("licencia".to_string(), lic),
        ("archivos".to_string(), Json::int(n_archivos as i64)),
        ("push".to_string(), Json::str(push)),
        ("releases".to_string(), Json::int(n_rel as i64)),
        (
            "lenguaje".to_string(),
            d.get("language").cloned().unwrap_or(Json::Null),
        ),
    ]);
    ResultadoRepo::Fila(fila)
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
    println!(
        "  {:<34}{:>10} {:<14}{:>9} {:<12}{:>5}",
        "repo", "estrellas", "licencia", "archivos", "push", "rel"
    );
    println!("  {}", "-".repeat(86));
    let api = |ruta: &str| api_github(&token, ruta);
    let mut filas: Vec<Json> = Vec::new();
    for r in REPOS {
        match medir_repo(&api, r) {
            ResultadoRepo::Error(code) => {
                println!("  {:<34}{:>10}  error {}", r, "—", code);
            }
            ResultadoRepo::Fila(fila) => {
                let estrellas = taller_cargo::censo::display_py(fila.get("estrellas").unwrap_or(&Json::Null));
                let lic = taller_cargo::censo::display_py(fila.get("licencia").unwrap_or(&Json::Null));
                let n = fila.get("archivos").and_then(|v| v.as_i64()).unwrap_or(0);
                let push = fila
                    .get("push")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let nrel = fila.get("releases").and_then(|v| v.as_i64()).unwrap_or(0);
                println!(
                    "  {:<34}{:>10} {:<14}{:>9} {:<12}{:>5}",
                    r, estrellas, lic, n, push, nrel
                );
                filas.push(fila);
            }
        }
    }
    let salida = salida_json();
    if let Some(padre) = salida.parent() {
        let _ = std::fs::create_dir_all(padre);
    }
    if let Err(e) = std::fs::write(&salida, dumps2(&Json::Arr(filas.clone()))) {
        eprintln!("error: no se pudo escribir {}: {}", salida.to_string_lossy(), e);
        return ExitCode::from(1);
    }
    println!("\n  guardado en {} ({} repos)", salida.to_string_lossy(), filas.len());
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn api_fixture(ruta: &str) -> Result<Json, i64> {
        match ruta {
            "repos/a/b" => Ok(Json::obj(vec![
                ("stargazers_count", Json::int(42)),
                ("license", Json::obj(vec![("spdx_id", Json::str("MIT"))])),
                ("pushed_at", Json::str("2026-12-20T10:00:00Z")),
                ("language", Json::Null),
                ("default_branch", Json::str("main")),
            ])),
            "repos/a/b/git/trees/main?recursive=1" => Ok(Json::obj(vec![(
                "tree",
                Json::Arr(vec![Json::int(1), Json::int(2), Json::int(3)]),
            )])),
            "repos/a/b/releases?per_page=1" => Ok(Json::Arr(vec![Json::int(9)])),
            _ => Err(404),
        }
    }

    #[test]
    fn mide_y_detecta_el_error() {
        match medir_repo(&api_fixture, "a/b") {
            ResultadoRepo::Fila(f) => {
                assert_eq!(f.get("estrellas"), Some(&Json::int(42)));
                assert_eq!(f.get("licencia"), Some(&Json::str("MIT")));
                assert_eq!(f.get("archivos"), Some(&Json::int(3)));
                assert_eq!(f.get("push"), Some(&Json::str("2026-12-20")));
                assert_eq!(f.get("releases"), Some(&Json::int(1)));
                assert_eq!(f.get("lenguaje"), Some(&Json::Null));
            }
            ResultadoRepo::Error(c) => panic!("esperaba fila, error {c}"),
        }
        match medir_repo(&api_fixture, "no/existe") {
            ResultadoRepo::Error(404) => {}
            _ => panic!("esperaba error 404"),
        }
    }
}

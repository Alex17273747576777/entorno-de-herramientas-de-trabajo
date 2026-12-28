//! anotaciones.rs — por qué un job quedó `cancelled`, leído donde GitHub sí lo escribe.
//!
//! Par Rust de `kit/anotaciones.py` (sobre `taller_cargo::gh`): clasifica las
//! anotaciones del check-run en capacidad/plataforma/concurrencia con su arreglo
//! sugerido, e informa de un run o busca las causas en los últimos runs.
//! Desviaciones declaradas frente al Python:
//! - El token se lee del almacén local (`github_fino`); el original importa
//!   `tokens` desde el kit, donde ya no vive. Sin token, la API responde 401
//!   (el original tronaría con `TypeError` al concatenar `None`).
//! - Campos ausentes en las respuestas (`name`, `steps`, `jobs`…) se muestran
//!   como `None`/0/vacíos en vez de `KeyError`, y un fallo de transporte al
//!   leer anotaciones se declara «no legibles: HTTP 0» (el Python solo
//!   capturaba `HTTPError`); los errores del resto de lecturas salen con
//!   mensaje y código 1 en vez de traceback. `--buscar` con un número no
//!   entero sale 2 en vez de tronar con `ValueError`.
//! Uso:
//!     anotaciones <owner/repo> <run_id> [--json]
//!     anotaciones --buscar <owner/repo> [n_runs]

use std::path::PathBuf;
use std::process::ExitCode;
use taller_cargo::comun::Json;
use taller_cargo::gh::{self, ErrorGitHub};

const AYUDA: &str = r#"anotaciones.py — por qué un job quedó `cancelled`, leído donde GitHub sí lo escribe.

Motivo de existir (G29): `steps: []` no identifica una causa. Un job puede quedar cancelado por
tres motivos distintos y con tres arreglos distintos:

  (a) concurrencia   — otro run del mismo `concurrency.group` lo sustituye. Correcto, no se toca.
  (b) plataforma     — el runner pedido no existe o no está soportado. Se cambia la etiqueta.
  (c) capacidad      — el runner no se pudo adquirir. `continue-on-error` o reintento.

El discriminante es la anotación del check-run. Los logs del job piden permiso de administración
y devuelven 401; las anotaciones se leen con el token fino.

Uso:
    python3 anotaciones.py <owner/repo> <run_id> [--json]
    python3 anotaciones.py --buscar <owner/repo> [n_runs]
"#;

pub const API: &str = "https://api.github.com";

pub fn leer_token() -> String {
    let Some(home) = std::env::var_os("HOME") else {
        return String::new();
    };
    let ruta = PathBuf::from(home).join(".config/sesion/tokens.json");
    let Ok(texto) = std::fs::read_to_string(ruta) else {
        return String::new();
    };
    match Json::parse(&texto).and_then(|d| d.get("github_fino").cloned()) {
        Some(Json::Str(s)) => s,
        _ => String::new(),
    }
}

pub fn clasificar(mensaje: &str) -> (&'static str, &'static str) {
    let m = mensaje.to_lowercase();
    if m.contains("capacity constraints") {
        ("(c) capacidad", "restricción de capacidad de macOS arm64: continue-on-error o esperar")
    } else if m.contains("not acquired by runner") {
        ("(c) capacidad", "runner no adquirido: reintento o continue-on-error")
    } else if m.contains("is not supported") || m.contains("not supported") {
        ("(b) plataforma", "el runner pedido no existe: cambiar de etiqueta")
    } else if m.contains("cancel") {
        ("(a) concurrencia", "otro run del mismo grupo: no requiere arreglo")
    } else {
        ("(?)", "revisar a mano")
    }
}

fn texto_campo(r: &Json, clave: &str) -> String {
    match r.get(clave) {
        Some(v) => taller_cargo::censo::display_py(v),
        None => "None".to_string(),
    }
}

pub fn jobs_del_run<F: Fn(&str) -> Result<Json, ErrorGitHub>>(
    obtener: &F,
    repo: &str,
    run_id: &str,
) -> Result<Vec<Json>, ErrorGitHub> {
    let v = obtener(&format!(
        "{API}/repos/{repo}/actions/runs/{run_id}/jobs?per_page=100"
    ))?;
    match v.get("jobs") {
        Some(Json::Arr(a)) => Ok(a.clone()),
        _ => Err(ErrorGitHub {
            estado: 0,
            mensaje: "sin jobs en la respuesta".to_string(),
            contexto: format!("GET {API}/repos/{repo}/actions/runs/{run_id}/jobs?per_page=100"),
        }),
    }
}

pub fn anotaciones_de<F: Fn(&str) -> Result<Json, ErrorGitHub>>(
    obtener: &F,
    check_run_url: &str,
) -> Vec<Json> {
    match obtener(&format!("{check_run_url}/annotations")) {
        Ok(Json::Arr(a)) => a,
        Ok(_) => Vec::new(),
        Err(e) => vec![Json::obj(vec![
            ("annotation_level", Json::str("error")),
            (
                "message",
                Json::str(format!("(anotaciones no legibles: HTTP {})", e.estado)),
            ),
        ])],
    }
}

fn etiquetas_de(job: &Json) -> Vec<String> {
    match job.get("labels") {
        Some(Json::Arr(labels)) => labels
            .iter()
            .map(|l| match l {
                Json::Obj(_) => texto_campo(l, "name"),
                otro => taller_cargo::censo::display_py(otro),
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub fn informe_con<F: Fn(&str) -> Result<Json, ErrorGitHub>>(
    obtener: &F,
    repo: &str,
    run_id: &str,
) -> Result<Vec<String>, ErrorGitHub> {
    let run = obtener(&format!("{API}/repos/{repo}/actions/runs/{run_id}"))?;
    let conclusion_txt = match run.get("conclusion") {
        Some(v) if taller_cargo::censo::verdadero(v) => taller_cargo::censo::display_py(v),
        _ => "en curso".to_string(),
    };
    let head_sha = texto_campo(&run, "head_sha");
    let mut lineas: Vec<String> = vec![
        format!(
            "run    : {run_id} · {} · {conclusion_txt} · {}",
            texto_campo(&run, "name"),
            head_sha.chars().take(7).collect::<String>()
        ),
        format!(
            "evento : {} · rama {} · intento {}",
            texto_campo(&run, "event"),
            texto_campo(&run, "head_branch"),
            texto_campo(&run, "run_attempt")
        ),
        "concurr: se lee del YAML del workflow; si otro run del mismo grupo existe, aparece abajo"
            .to_string(),
        String::new(),
    ];
    let mut cancelados = 0usize;
    for job in jobs_del_run(obtener, repo, run_id)? {
        if texto_campo(&job, "conclusion") != "cancelled" {
            continue;
        }
        cancelados += 1;
        let etiquetas_vec = etiquetas_de(&job);
        let etiquetas = if etiquetas_vec.is_empty() {
            "(sin etiqueta)".to_string()
        } else {
            etiquetas_vec.join(",")
        };
        let runner = match job.get("runner_name") {
            Some(v) if taller_cargo::censo::verdadero(v) => taller_cargo::censo::display_py(v),
            _ => String::new(),
        };
        let pasos = match job.get("steps") {
            Some(Json::Arr(a)) => a.len(),
            _ => 0,
        };
        lineas.push(format!("job    : {}", texto_campo(&job, "name")));
        lineas.push(format!(
            "  etiqueta : {etiquetas} · runner='{runner}' · pasos={pasos}"
        ));
        lineas.push(format!(
            "  creado   : {}  terminado: {}",
            texto_campo(&job, "created_at"),
            texto_campo(&job, "completed_at")
        ));
        let an = anotaciones_de(obtener, &texto_campo(&job, "check_run_url"));
        if an.is_empty() {
            lineas.push("  anotación: (ninguna) → comprobar si otro run del grupo lo sustituyó".to_string());
            continue;
        }
        for a in &an {
            let mensaje = match a.get("message") {
                Some(v) => taller_cargo::censo::display_py(v),
                None => String::new(),
            };
            let (cat, arreglo) = clasificar(&mensaje);
            lineas.push(format!(
                "  anotación [{}]: {}",
                texto_campo(a, "annotation_level"),
                texto_campo(a, "message")
            ));
            lineas.push(format!("  categoría : {cat} → {arreglo}"));
        }
        lineas.push(String::new());
    }
    if cancelados == 0 {
        lineas.push("  ningún job cancelado en este run.".to_string());
    }
    Ok(lineas)
}

pub fn buscar_con<F: Fn(&str) -> Result<Json, ErrorGitHub>>(
    obtener: &F,
    repo: &str,
    n: i64,
) -> Result<Vec<String>, ErrorGitHub> {
    let runs_v = obtener(&format!("{API}/repos/{repo}/actions/runs?per_page={n}"))?;
    let runs = match runs_v.get("workflow_runs") {
        Some(Json::Arr(a)) => a.clone(),
        _ => {
            return Err(ErrorGitHub {
                estado: 0,
                mensaje: "sin workflow_runs en la respuesta".to_string(),
                contexto: format!("GET {API}/repos/{repo}/actions/runs?per_page={n}"),
            })
        }
    };
    // (etiquetas, categoría, mensaje[:70]) en orden de primera aparición
    let mut causas: Vec<((Vec<String>, String, String), usize)> = Vec::new();
    for r in &runs {
        let conclusion = match r.get("conclusion") {
            Some(Json::Str(s)) => s.as_str(),
            _ => continue,
        };
        if conclusion != "cancelled" && conclusion != "failure" {
            continue;
        }
        let run_id = taller_cargo::censo::display_py(r.get("id").unwrap_or(&Json::Null));
        for job in jobs_del_run(obtener, repo, &run_id)? {
            if texto_campo(&job, "conclusion") != "cancelled" {
                continue;
            }
            for a in anotaciones_de(obtener, &texto_campo(&job, "check_run_url")) {
                let mensaje = match a.get("message") {
                    Some(v) => taller_cargo::censo::display_py(v),
                    None => String::new(),
                };
                let (cat, _) = clasificar(&mensaje);
                let clave = (
                    etiquetas_de(&job),
                    cat.to_string(),
                    mensaje.chars().take(70).collect::<String>(),
                );
                if let Some(pos) = causas.iter().position(|(k, _)| *k == clave) {
                    causas[pos].1 += 1;
                } else {
                    causas.push((clave, 1));
                }
            }
        }
    }
    let total: usize = causas.iter().map(|(_, n)| *n).sum();
    let mut lineas = vec![
        format!("runs examinados: {} · jobs cancelados con causa: {}", runs.len(), total),
        String::new(),
    ];
    let mut ordenadas = causas.clone();
    ordenadas.sort_by(|a, b| b.1.cmp(&a.1));
    for ((etiquetas, cat, msg), n_veces) in &ordenadas {
        let etiquetas_txt = if etiquetas.is_empty() {
            "(sin etiqueta)".to_string()
        } else {
            etiquetas.join(",")
        };
        lineas.push(format!(
            "  {n_veces:>2}×  {:<16} {:<14} {}",
            etiquetas_txt, cat, msg
        ));
    }
    if causas.is_empty() {
        lineas.push("  ninguna cancelación con anotación: revisar concurrencia".to_string());
    }
    Ok(lineas)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let token = leer_token();
    let obtener = |ruta: &str| gh::get(&token, ruta);
    if args.len() >= 2 && args[0] == "--buscar" {
        let n: i64 = match args.get(2) {
            Some(v) => match v.parse::<i64>() {
                Ok(n) => n,
                Err(_) => {
                    eprintln!("error: --buscar espera un número de runs: {v}");
                    return ExitCode::from(2);
                }
            },
            None => 30,
        };
        return match buscar_con(&obtener, &args[1], n) {
            Ok(lineas) => {
                for l in lineas {
                    println!("{l}");
                }
                ExitCode::from(0)
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        };
    }
    if args.len() < 2 {
        print!("{AYUDA}");
        println!();
        return ExitCode::from(2);
    }
    match informe_con(&obtener, &args[0], &args[1]) {
        Ok(lineas) => {
            for l in lineas {
                println!("{l}");
            }
            ExitCode::from(0)
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obtener_fixture(ruta: &str) -> Result<Json, ErrorGitHub> {
        if ruta.ends_with("/actions/runs/123") {
            Ok(Json::obj(vec![
                ("name", Json::str("nightly")),
                ("conclusion", Json::Null),
                ("head_sha", Json::str("abcdef123456")),
                ("event", Json::str("schedule")),
                ("head_branch", Json::str("main")),
                ("run_attempt", Json::int(2)),
            ]))
        } else if ruta.contains("/jobs?") {
            Ok(Json::obj(vec![(
                "jobs",
                Json::Arr(vec![
                    Json::obj(vec![
                        ("name", Json::str("build")),
                        ("conclusion", Json::str("success")),
                    ]),
                    Json::obj(vec![
                        ("name", Json::str("macos")),
                        ("conclusion", Json::str("cancelled")),
                        (
                            "labels",
                            Json::Arr(vec![
                                Json::str("self-hosted"),
                                Json::obj(vec![("name", Json::str("macos-arm64"))]),
                            ]),
                        ),
                        ("runner_name", Json::Null),
                        ("steps", Json::Arr(vec![Json::int(1)])),
                        ("created_at", Json::str("t1")),
                        ("completed_at", Json::str("t2")),
                        (
                            "check_run_url",
                            Json::str("https://api.github.com/repos/o/r/check-runs/9"),
                        ),
                    ]),
                ]),
            )]))
        } else if ruta.ends_with("/check-runs/9/annotations") {
            Ok(Json::Arr(vec![Json::obj(vec![
                ("annotation_level", Json::str("failure")),
                (
                    "message",
                    Json::str("The configuration 'macos-latest' is not supported"),
                ),
            ])]))
        } else {
            Err(ErrorGitHub {
                estado: 404,
                mensaje: "Not Found".to_string(),
                contexto: format!("GET {ruta}"),
            })
        }
    }

    #[test]
    fn clasifica_las_tres_causas() {
        assert_eq!(clasificar("capacity constraints").0, "(c) capacidad");
        assert_eq!(clasificar("job was not acquired by runner").0, "(c) capacidad");
        assert_eq!(clasificar("runner is not supported").0, "(b) plataforma");
        assert_eq!(clasificar("cancelled by concurrency").0, "(a) concurrencia");
        assert_eq!(clasificar("otra cosa").0, "(?)");
    }

    #[test]
    fn informe_detecta_el_cancelado() {
        let lineas = informe_con(&obtener_fixture, "o/r", "123").unwrap();
        assert!(lineas[0].contains("nightly · en curso · abcdef1"));
        assert!(lineas.iter().any(|l| l.contains("job    : macos")));
        assert!(lineas.iter().any(|l| l.contains("categoría : (b) plataforma")));
        assert!(lineas.iter().any(|l| l.contains("runner=''"
        )));
    }

    #[test]
    fn buscar_agrupa_causas() {
        // runs?per_page=30 y jobs por run, con la misma anotación dos veces
        let obtener = |ruta: &str| -> Result<Json, ErrorGitHub> {
            if ruta.contains("/actions/runs?") {
                Ok(Json::obj(vec![(
                    "workflow_runs",
                    Json::Arr(vec![Json::obj(vec![
                        ("id", Json::int(123)),
                        ("conclusion", Json::str("cancelled")),
                    ])]),
                )]))
            } else {
                obtener_fixture(ruta)
            }
        };
        let lineas = buscar_con(&obtener, "o/r", 30).unwrap();
        assert!(lineas[0].contains("runs examinados: 1 · jobs cancelados con causa: 1"));
        assert!(lineas.iter().any(|l| l.contains("(b) plataforma")));
        let _ = obtener_fixture;
    }
}

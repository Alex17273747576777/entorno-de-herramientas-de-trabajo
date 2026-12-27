//! cierre.rs · de «tengo código sin compilar» a «issues verificados», en un comando.
//!
//! Par Rust de `equipo/habilidades/cierre.py` (sobre `taller_cargo::gh` y
//! `taller_cargo::verificar_issues`): 1 guardián previo, 2 commit y push,
//! 3 asegurar el workflow en la rama por defecto, 4 disparar/esperar/contar
//! tests reales del artefacto, 5 verificar y publicar issues, 6 acta.
//! Sin token en argumentos: se lee del almacén local de la casa.
//! Desviaciones declaradas frente al Python:
//! - La ayuda y los errores de uso son propios (el texto de argparse difiere).
//! - El token se lee de `~/.config/sesion/tokens.json` directamente: el
//!   original importa `tokens.py` desde el kit, donde ya no está, y hoy truena
//!   al arrancar sin `PYTHONPATH`. Es el mismo almacén que `tokens.leer` leía.
//! - El guardián se invoca por su CLI (`bin/guard` si existe junto al binario,
//!   si no `python3 guard.py`) y se parsea su salida estable; el original lo
//!   importa como librería. Un repo inexistente sale 1 con mensaje en vez de
//!   traceback; en un repo que no es git, el guardián binario puede devolver
//!   hallazgos donde la librería Python tronaría.
//! - Los fallos de API/red en los pasos 3-5 salen con mensaje y código 1 en
//!   vez de traceback (y sin acta final, como en el crash); el run sin id
//!   sigue saliendo 0 y sin acta, igual que el `SystemExit(0)` original.
//! - Los `.md` de issues se leen con sustitución UTF-8 (el Python tronaría).
//! Uso: cierre --repo <clon> --rama <rama> [--workflow N] [--test-filter F]
//!             [--issues <carpeta>] [--repo-gh OWNER/REPO] [--push] [--mensaje M]
//!             [--esperar SEGUNDOS]

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use taller_cargo::comun::Json;
use taller_cargo::gh::{self, ErrorGitHub};
use taller_cargo::verificar_issues;

const LINEA_USO: &str = "usage: cierre [-h] --repo REPO --rama RAMA [--workflow WORKFLOW] [--test-filter TEST_FILTER] [--issues ISSUES] [--repo-gh REPO_GH] [--push] [--mensaje MENSAJE] [--esperar ESPERAR]";
const USO: &str = "usage: cierre [-h] --repo REPO --rama RAMA [--workflow WORKFLOW] [--test-filter TEST_FILTER] [--issues ISSUES] [--repo-gh REPO_GH] [--push] [--mensaje MENSAJE] [--esperar ESPERAR]\n\nCierre de un ciclo de trabajo: de «tengo código sin compilar» a «issues verificados», en un comando.\n\noptions:\n  --repo REPO         clon local\n  --rama RAMA         rama de trabajo\n  --workflow WORKFLOW id numérico del workflow de tests\n  --test-filter F     filtro de tests para el dispatch\n  --issues ISSUES     carpeta con los .md de los issues\n  --repo-gh REPO_GH   owner/nombre en GitHub\n  --push              hacer push (si no, solo comprueba)\n  --mensaje MENSAJE   mensaje del commit\n  --esperar SEGUNDOS  espera máxima del run (defecto: 3000)\n";

#[derive(Debug, Clone, PartialEq)]
pub struct Opciones {
    pub repo: String,
    pub rama: String,
    pub workflow: Option<String>,
    pub test_filter: String,
    pub issues: Option<String>,
    pub repo_gh: String,
    pub push: bool,
    pub mensaje: String,
    pub esperar: i64,
}

#[derive(Debug, PartialEq)]
pub enum Parseo {
    Ayuda,
    Uso(String),
    Ok(Opciones),
}

pub fn parsear(args: &[String]) -> Parseo {
    let mut repo: Option<String> = None;
    let mut rama: Option<String> = None;
    let mut workflow: Option<String> = None;
    let mut test_filter = String::new();
    let mut issues: Option<String> = None;
    let mut repo_gh = String::new();
    let mut push = false;
    let mut mensaje = String::new();
    let mut esperar: i64 = 3000;
    let mut i = 0;
    while i < args.len() {
        let tok = &args[i];
        if tok == "--help" || tok == "-h" {
            return Parseo::Ayuda;
        }
        let (nombre, inline): (&str, Option<String>) = match tok.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n, Some(v.to_string())),
            _ => (tok.as_str(), None),
        };
        let tomar = |nombre: &str, i: &mut usize| -> Result<String, Parseo> {
            if let Some(v) = &inline {
                return Ok(v.clone());
            }
            if *i + 1 >= args.len() {
                return Err(Parseo::Uso(format!(
                    "cierre: error: argument {nombre}: expected one argument"
                )));
            }
            *i += 1;
            Ok(args[*i].clone())
        };
        match nombre {
            "--push" if inline.is_none() => push = true,
            "--repo" => match tomar("--repo", &mut i) {
                Ok(v) => repo = Some(v),
                Err(e) => return e,
            },
            "--rama" => match tomar("--rama", &mut i) {
                Ok(v) => rama = Some(v),
                Err(e) => return e,
            },
            "--workflow" => match tomar("--workflow", &mut i) {
                Ok(v) => workflow = Some(v),
                Err(e) => return e,
            },
            "--test-filter" => match tomar("--test-filter", &mut i) {
                Ok(v) => test_filter = v,
                Err(e) => return e,
            },
            "--issues" => match tomar("--issues", &mut i) {
                Ok(v) => issues = Some(v),
                Err(e) => return e,
            },
            "--repo-gh" => match tomar("--repo-gh", &mut i) {
                Ok(v) => repo_gh = v,
                Err(e) => return e,
            },
            "--mensaje" => match tomar("--mensaje", &mut i) {
                Ok(v) => mensaje = v,
                Err(e) => return e,
            },
            "--esperar" => match tomar("--esperar", &mut i) {
                Ok(v) => match v.parse::<i64>() {
                    Ok(n) => esperar = n,
                    Err(_) => {
                        return Parseo::Uso(format!(
                            "cierre: error: argument --esperar: invalid int value: '{v}'"
                        ))
                    }
                },
                Err(e) => return e,
            },
            _ => {
                return Parseo::Uso(format!(
                    "cierre: error: unrecognized arguments: {tok}"
                ))
            }
        }
        i += 1;
    }
    if repo.is_none() || rama.is_none() {
        let faltan = [
            if repo.is_none() { Some("--repo") } else { None },
            if rama.is_none() { Some("--rama") } else { None },
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
        return Parseo::Uso(format!(
            "cierre: error: the following arguments are required: {faltan}"
        ));
    }
    Parseo::Ok(Opciones {
        repo: repo.unwrap(),
        rama: rama.unwrap(),
        workflow,
        test_filter,
        issues,
        repo_gh,
        push,
        mensaje,
        esperar,
    })
}

/// `json.dumps(v, indent=2, ensure_ascii=False)` de Python.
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

fn civil_utc(secs: i64) -> (i64, u32, u32, u64, u64, u64) {
    let dias = secs.div_euclid(86_400);
    let dia_secs = secs.rem_euclid(86_400);
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let anio = if m <= 2 { y + 1 } else { y };
    (anio, m, d, (dia_secs / 3600) as u64, ((dia_secs % 3600) / 60) as u64, (dia_secs % 60) as u64)
}

/// `datetime.now(timezone.utc).isoformat(timespec="seconds")`.
pub fn ahora_iso_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (a, m, d, hh, mm, ss) = civil_utc(secs);
    format!("{a:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}+00:00")
}

pub fn leer_clave(clave: &str) -> Option<String> {
    let home = std::env::var_os("HOME")?;
    let ruta = PathBuf::from(home).join(".config/sesion/tokens.json");
    let texto = std::fs::read_to_string(ruta).ok()?;
    match Json::parse(&texto)?.get(clave)? {
        Json::Str(s) => Some(s.clone()),
        _ => None,
    }
}

fn token_efectivo() -> Option<String> {
    leer_clave("github_fino")
        .filter(|s| !s.is_empty())
        .or_else(|| leer_clave("github_clasico").filter(|s| !s.is_empty()))
}

#[derive(Debug, Clone)]
pub struct Ctx {
    pub kit: PathBuf,
    pub exe_dir: PathBuf,
}

impl Ctx {
    pub fn por_defecto() -> Ctx {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|p| p.to_path_buf()))
            .unwrap_or_default();
        Ctx {
            kit: resolver_kit(&exe_dir),
            exe_dir,
        }
    }
    pub fn registro(&self) -> PathBuf {
        match self.kit.parent() {
            Some(p) => p.join("registro"),
            None => PathBuf::from("registro"),
        }
    }
}

fn normalizar(ruta: &Path) -> PathBuf {
    use std::path::Component;
    let mut partes: Vec<std::ffi::OsString> = Vec::new();
    let mut absoluta = false;
    for c in ruta.components() {
        match c {
            Component::RootDir => absoluta = true,
            Component::CurDir => {}
            Component::ParentDir => {
                let ultimo_es_normal = partes.last().map(|p| p != "..").unwrap_or(false);
                if ultimo_es_normal {
                    partes.pop();
                } else if !absoluta {
                    partes.push("..".into());
                }
            }
            Component::Normal(n) => partes.push(n.to_os_string()),
            Component::Prefix(p) => partes.push(p.as_os_str().to_os_string()),
        }
    }
    let mut out = PathBuf::new();
    if absoluta {
        out.push("/");
    }
    for p in partes {
        out.push(p);
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

pub fn resolver_kit(exe_dir: &Path) -> PathBuf {
    if let Ok(env) = std::env::var("CIERRE_KIT") {
        if !env.is_empty() {
            return PathBuf::from(env);
        }
    }
    if exe_dir.join("cierre.py").exists() {
        return exe_dir.to_path_buf();
    }
    let candidato = normalizar(&exe_dir.join("../../equipo/habilidades"));
    if candidato.join("cierre.py").exists() {
        return candidato;
    }
    let relativo = PathBuf::from("equipo/habilidades");
    if relativo.join("cierre.py").exists() {
        return relativo;
    }
    candidato
}

#[derive(Debug, Clone, PartialEq)]
pub struct HallazgoGuardia {
    pub grave: bool,
    pub regla: String,
    pub fichero: String,
    pub linea: Option<u64>,
    pub mensaje: String,
}

/// Parsea la salida del guardián (binario o `.py`: mismo formato probado).
pub fn parsear_guardian(salida: &str) -> Vec<HallazgoGuardia> {
    let lineas: Vec<&str> = salida.lines().collect();
    let mut hallazgos = Vec::new();
    let mut i = 0;
    while i < lineas.len() {
        let linea_txt = lineas[i];
        let grave = if linea_txt.starts_with("BLOQUEA  [") {
            Some(true)
        } else if linea_txt.starts_with("aviso    [") {
            Some(false)
        } else {
            None
        };
        if let Some(grave) = grave {
            if let Some(ini) = linea_txt.find('[') {
                if let Some(fin) = linea_txt[ini..].find(']') {
                    let regla = linea_txt[ini + 1..ini + fin].to_string();
                    let resto = &linea_txt[ini + fin + 1..];
                    let sitio = resto.strip_prefix(' ').unwrap_or(resto);
                    let mensaje = if i + 1 < lineas.len() {
                        lineas[i + 1]
                            .strip_prefix("          ")
                            .unwrap_or_else(|| lineas[i + 1].trim_start())
                            .to_string()
                    } else {
                        String::new()
                    };
                    let (fichero, linea_num) = match sitio.rfind(':') {
                        Some(pos)
                            if pos + 1 < sitio.len()
                                && sitio[pos + 1..].bytes().all(|b| b.is_ascii_digit()) =>
                        {
                            (
                                sitio[..pos].to_string(),
                                sitio[pos + 1..].parse::<u64>().ok(),
                            )
                        }
                        _ => (sitio.to_string(), None),
                    };
                    hallazgos.push(HallazgoGuardia {
                        grave,
                        regla,
                        fichero,
                        linea: linea_num,
                        mensaje,
                    });
                    i += 2;
                    continue;
                }
            }
        }
        i += 1;
    }
    hallazgos
}

fn guardian(ctx: &Ctx, repo: &Path) -> Result<Vec<HallazgoGuardia>, String> {
    if !repo.is_dir() {
        return Err(format!("el repo no existe: {}", repo.to_string_lossy()));
    }
    let bin_guard = ctx.exe_dir.join("guard");
    let salida = if bin_guard.is_file() {
        std::process::Command::new(&bin_guard)
            .arg(repo)
            .stdin(std::process::Stdio::null())
            .output()
    } else {
        std::process::Command::new("python3")
            .arg(ctx.kit.join("guard.py"))
            .arg(repo)
            .stdin(std::process::Stdio::null())
            .output()
    };
    let salida = salida.map_err(|e| e.to_string())?;
    let codigo = salida.status.code().unwrap_or(-1);
    let texto = String::from_utf8_lossy(&salida.stdout).to_string();
    let texto_err = String::from_utf8_lossy(&salida.stderr).to_string();
    if codigo > 1 {
        return Err(texto_err.trim().to_string());
    }
    if codigo == 1 && texto.trim().is_empty() && !texto_err.trim().is_empty() {
        return Err(texto_err.trim().to_string());
    }
    Ok(parsear_guardian(&texto))
}

fn sh(args: &[String], cwd: &Path) -> (i32, String, String) {
    let salida = std::process::Command::new(&args[0])
        .args(&args[1..])
        .current_dir(cwd)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(std::process::Stdio::null())
        .output();
    match salida {
        Ok(o) => (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        ),
        Err(_) => (-1, String::new(), String::new()),
    }
}

fn paso(n: i32, texto: &str) {
    println!("\n[{n}] {texto}");
}

fn obj_fijar(pares: &mut Vec<(String, Json)>, clave: &str, valor: Json) {
    if let Some(pos) = pares.iter().position(|(k, _)| k == clave) {
        pares[pos].1 = valor;
    } else {
        pares.push((clave.to_string(), valor));
    }
}

fn pasos_de(acta: &mut Vec<(String, Json)>) -> &mut Vec<(String, Json)> {
    let pos = acta.iter().position(|(k, _)| k == "pasos").unwrap_or(acta.len());
    if pos == acta.len() {
        acta.push(("pasos".to_string(), Json::Obj(Vec::new())));
    }
    match &mut acta[pos].1 {
        Json::Obj(pares) => pares,
        otro => {
            *otro = Json::Obj(Vec::new());
            match otro {
                Json::Obj(pares) => pares,
                _ => unreachable!(),
            }
        }
    }
}

fn texto_campo(r: &Json, clave: &str) -> String {
    match r.get(clave) {
        Some(v) => taller_cargo::censo::display_py(v),
        None => "None".to_string(),
    }
}

/// Un workflow nuevo solo se registra si vive en la rama por defecto. Se
/// cambia, se registra, y se devuelve cuál era la original.
pub fn asegurar_workflow<
    F: Fn(&str) -> Result<Json, ErrorGitHub>,
    P: Fn(&str, &Json) -> Result<Json, ErrorGitHub>,
>(
    obtener: &F,
    parchear: &P,
    repo_gh: &str,
    workflow_id: &str,
    rama: &str,
    dormir: &dyn Fn(u64),
) -> Result<(bool, String), ErrorGitHub> {
    let d = obtener(&format!("/repos/{repo_gh}"))?;
    let original = match d.get("default_branch") {
        Some(Json::Str(s)) => s.clone(),
        _ => {
            return Err(ErrorGitHub {
                estado: 0,
                mensaje: "sin rama por defecto en la respuesta".to_string(),
                contexto: format!("GET /repos/{repo_gh}"),
            })
        }
    };
    let lista_workflows = |obtener: &F| -> Result<Vec<Json>, ErrorGitHub> {
        let v = obtener(&format!("/repos/{repo_gh}/actions/workflows?per_page=100"))?;
        match v.get("workflows") {
            Some(Json::Arr(a)) => Ok(a.clone()),
            _ => Err(ErrorGitHub {
                estado: 0,
                mensaje: "sin workflows en la respuesta".to_string(),
                contexto: format!("GET /repos/{repo_gh}/actions/workflows?per_page=100"),
            }),
        }
    };
    let esta = |workflows: &[Json]| -> bool {
        workflows.iter().any(|w| match w.get("id") {
            Some(v) => taller_cargo::censo::display_py(v) == workflow_id,
            None => false,
        })
    };
    let workflows = match lista_workflows(obtener) {
        Ok(w) => w,
        Err(ErrorGitHub { .. }) => return Ok((false, original)),
    };
    if esta(&workflows) {
        return Ok((true, original));
    }
    println!("      no está registrado; rama por defecto temporal -> {rama}");
    parchear(
        repo_gh,
        &Json::obj(vec![("default_branch", Json::str(rama.to_string()))]),
    )?;
    for _ in 0..12 {
        dormir(20);
        let workflows = lista_workflows(obtener)?;
        if esta(&workflows) {
            return Ok((true, original));
        }
    }
    Ok((false, original))
}

fn dormir_real(segundos: u64) {
    std::thread::sleep(std::time::Duration::from_secs(segundos));
}

pub fn ejecutar(ctx: &Ctx, o: &Opciones) -> i32 {
    let token = token_efectivo();
    let quiere_issues = o.issues.as_deref().map(|s| !s.is_empty()).unwrap_or(false);
    if token.is_none() && (o.push || quiere_issues) {
        println!("No hay token guardado. Ejecuta antes: echo '<texto pegado>' | python3 tokens.py --recoger");
        return 2;
    }
    let token_str: String = token.clone().unwrap_or_default();
    let cuando = ahora_iso_utc();
    let mut acta: Vec<(String, Json)> = vec![
        ("cuando".to_string(), Json::str(cuando.clone())),
        ("rama".to_string(), Json::str(o.rama.clone())),
        ("pasos".to_string(), Json::Obj(Vec::new())),
    ];
    let repo = PathBuf::from(&o.repo);

    // 1. guardián
    paso(1, "Guardián previo");
    let hallazgos = match guardian(ctx, &repo) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let graves: Vec<&HallazgoGuardia> = hallazgos.iter().filter(|h| h.grave).collect();
    for h in &hallazgos {
        let marca = if h.grave { "BLOQUEA" } else { "aviso  " };
        let sitio = match h.linea {
            Some(l) => format!("{}:{l}", h.fichero),
            None => h.fichero.clone(),
        };
        println!("      {marca} [{}] {}\n              {}", h.regla, sitio, h.mensaje);
    }
    obj_fijar(
        pasos_de(&mut acta),
        "guardian",
        Json::obj(vec![
            ("graves", Json::int(graves.len() as i64)),
            (
                "avisos",
                Json::int((hallazgos.len() - graves.len()) as i64),
            ),
        ]),
    );
    if !graves.is_empty() {
        println!("      Hay hallazgos graves: no se sigue. Un push con un token dentro no se deshace solo.");
        let registro = ctx.registro();
        let _ = std::fs::create_dir_all(&registro);
        let _ = std::fs::write(registro.join("ultimo-cierre.json"), dumps2(&Json::Obj(acta)));
        return 1;
    }

    // 2. commit y push
    paso(2, "Commit y push");
    let (_, salida_status, _) = sh(
        &["git".to_string(), "status".to_string(), "--porcelain".to_string()],
        &repo,
    );
    if !salida_status.trim().is_empty() {
        sh(&["git".to_string(), "add".to_string(), "-A".to_string()], &repo);
        let msg = if o.mensaje.is_empty() {
            "chore: cierre de ciclo".to_string()
        } else {
            o.mensaje.clone()
        };
        sh(
            &[
                "git".to_string(),
                "-c".to_string(),
                "user.email=bot@local".to_string(),
                "-c".to_string(),
                "user.name=bot".to_string(),
                "commit".to_string(),
                "-q".to_string(),
                "-m".to_string(),
                msg,
            ],
            &repo,
        );
        println!("      commit hecho");
    } else {
        println!("      nada que commitear");
    }
    let (_, salida_sha, _) = sh(
        &[
            "git".to_string(),
            "rev-parse".to_string(),
            "--short".to_string(),
            "HEAD".to_string(),
        ],
        &repo,
    );
    let sha = salida_sha.trim().to_string();
    if o.push {
        let (_, salida_url, _) = sh(
            &[
                "git".to_string(),
                "remote".to_string(),
                "get-url".to_string(),
                "origin".to_string(),
            ],
            &repo,
        );
        let url = salida_url.trim().to_string();
        let empuje = if !token_str.is_empty() && url.contains("github.com") {
            url.replace(
                "https://github.com/",
                &format!("https://x-access-token:{token_str}@github.com/"),
            )
        } else {
            url.clone()
        };
        let refspec = format!("HEAD:{}", o.rama);
        let mut r = sh(
            &[
                "git".to_string(),
                "push".to_string(),
                "-q".to_string(),
                empuje,
                refspec.clone(),
            ],
            &repo,
        );
        if r.0 != 0 && r.2.contains("403") {
            println!("      403 en origin (patrón conocido): probando el remoto 'fork'");
            r = sh(
                &[
                    "git".to_string(),
                    "push".to_string(),
                    "-q".to_string(),
                    "fork".to_string(),
                    refspec,
                ],
                &repo,
            );
        }
        if r.0 == 0 {
            println!("      push ok");
        } else {
            println!("      push FALLO: {}", r.2.chars().take(200).collect::<String>());
        }
        obj_fijar(pasos_de(&mut acta), "push", Json::Bool(r.0 == 0));
    }
    obj_fijar(&mut acta, "sha", Json::str(sha.clone()));

    // 3-4. workflow: registrar, disparar, esperar, contar
    let workflow_id = o.workflow.clone().unwrap_or_default();
    if !workflow_id.is_empty() && !o.repo_gh.is_empty() && token.is_some() {
        paso(3, &format!("Asegurar workflow {workflow_id}"));
        let obtener = |ruta: &str| gh::get(&token_str, ruta);
        let parchear = |repo_gh: &str, campos: &Json| gh::patch_repo(&token_str, repo_gh, campos);
        let asegurado = asegurar_workflow(
            &obtener,
            &parchear,
            &o.repo_gh,
            &workflow_id,
            &o.rama,
            &dormir_real,
        );
        let (listo, original) = match asegurado {
            Ok(v) => v,
            Err(e) => {
                eprintln!("error: {e}");
                return 1;
            }
        };
        obj_fijar(
            &mut acta,
            "rama_por_defecto_original",
            Json::str(original.clone()),
        );
        if listo {
            paso(4, "Disparar y esperar el run");
            let entradas = if o.test_filter.is_empty() {
                None
            } else {
                Some(Json::obj(vec![(
                    "test_filter",
                    Json::str(o.test_filter.clone()),
                )]))
            };
            if let Err(e) = gh::dispatch(&token_str, &o.repo_gh, &workflow_id, &o.rama, entradas.as_ref()) {
                eprintln!("error: {e}");
                return 1;
            }
            let workflow_num: i64 = workflow_id.parse().unwrap_or(i64::MIN);
            let mut run_encontrado: Option<Json> = None;
            for _intento in 0..15 {
                dormir_real(10);
                let runs_v = match gh::get(
                    &token_str,
                    &format!("/repos/{}/actions/runs?per_page=10", o.repo_gh),
                ) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return 1;
                    }
                };
                let runs = match runs_v.get("workflow_runs") {
                    Some(Json::Arr(a)) => a.clone(),
                    _ => {
                        eprintln!("error: sin workflow_runs en la respuesta");
                        return 1;
                    }
                };
                if let Some(r) = runs.iter().find(|r| match r.get("head_sha") {
                    Some(Json::Str(s)) => s.starts_with(&sha),
                    _ => false,
                }) {
                    run_encontrado = Some(r.clone());
                    break;
                }
                let num_id = |r: &Json| -> i64 {
                    match r.get("workflow_id") {
                        Some(Json::Num(n)) => n.parse::<f64>().map(|x| x as i64).unwrap_or(0),
                        Some(Json::Str(s)) => s.trim().parse::<i64>().unwrap_or(0),
                        _ => 0,
                    }
                };
                if let Some(r) = runs.iter().find(|r| num_id(r) == workflow_num) {
                    run_encontrado = Some(r.clone());
                    println!("      aviso: ningún run con el sha {sha}; se sigue el más reciente del workflow");
                    break;
                }
            }
            let run = match run_encontrado {
                Some(r) => r,
                None => {
                    println!("      no apareció ningún run del workflow");
                    obj_fijar(
                        pasos_de(&mut acta),
                        "run",
                        Json::obj(vec![(
                            "error",
                            Json::str("run no encontrado tras el disparo"),
                        )]),
                    );
                    Json::obj(vec![("id", Json::Null)])
                }
            };
            let id_presente = run.get("id").map(taller_cargo::censo::verdadero).unwrap_or(false);
            if id_presente {
                let head_sha = texto_campo(&run, "head_sha");
                println!(
                    "      run {} sobre {}",
                    taller_cargo::censo::display_py(run.get("id").unwrap()),
                    head_sha.chars().take(7).collect::<String>()
                );
            }
            if !id_presente {
                // SystemExit(0) en el original: sale sin acta y sin restaurar.
                return 0;
            }
            let run_id: i64 = match run.get("id") {
                Some(Json::Num(n)) => n.parse::<f64>().map(|x| x as i64).unwrap_or(0),
                Some(Json::Str(s)) => s.trim().parse::<i64>().unwrap_or(0),
                _ => 0,
            };
            let obtener_run = |ruta: &str| gh::get(&token_str, ruta);
            let final_run = match gh::esperar_run(
                &obtener_run,
                &o.repo_gh,
                run_id,
                20,
                o.esperar.max(0) as u64,
                &dormir_real,
            ) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("error: {e}");
                    return 1;
                }
            };
            println!(
                "      {} / {}",
                texto_campo(&final_run, "status"),
                texto_campo(&final_run, "conclusion")
            );
            obj_fijar(
                pasos_de(&mut acta),
                "run",
                Json::obj(vec![
                    (
                        "id",
                        run.get("id").cloned().unwrap_or(Json::Null),
                    ),
                    (
                        "conclusion",
                        final_run.get("conclusion").cloned().unwrap_or(Json::Null),
                    ),
                ]),
            );
            let conclusion_txt = match final_run.get("conclusion") {
                Some(Json::Str(s)) => s.clone(),
                _ => String::new(),
            };
            if conclusion_txt == "success" {
                let descargar = |ruta: &str| gh::descargar(&token_str, ruta);
                let rec = match gh::recuento_tests(&obtener, &descargar, &o.repo_gh, run_id) {
                    Ok(r) => r,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return 1;
                    }
                };
                println!(
                    "      {} suites, {} tests, {} fallos, {} omitidos (artefacto {})",
                    texto_campo(&rec, "suites"),
                    texto_campo(&rec, "tests"),
                    texto_campo(&rec, "fallos"),
                    texto_campo(&rec, "omitidos"),
                    texto_campo(&rec, "artefacto")
                );
                obj_fijar(pasos_de(&mut acta), "tests", rec);
            }
        } else {
            println!("      no se pudo registrar el workflow");
            obj_fijar(
                pasos_de(&mut acta),
                "run",
                Json::obj(vec![("error", Json::str("workflow no registrado"))]),
            );
        }
        // restaurar SIEMPRE la rama por defecto antes de tocar issues
        match gh::patch_repo(
            &token_str,
            &o.repo_gh,
            &Json::obj(vec![(
                "default_branch",
                Json::str(original.clone()),
            )]),
        ) {
            Ok(_) => println!("      rama por defecto restaurada a {original}"),
            Err(e) => {
                println!("      OJO: no se pudo restaurar la rama por defecto ({e}). Hazlo a mano.")
            }
        }
    }

    // 5. issues
    if quiere_issues && !o.repo_gh.is_empty() && token.is_some() {
        paso(5, "Verificar y publicar issues");
        let carpeta = PathBuf::from(o.issues.clone().unwrap_or_default());
        let mut publicados: Vec<Json> = Vec::new();
        let mut ficheros: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&carpeta) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().map(|x| x == "md").unwrap_or(false) {
                    ficheros.push(p);
                }
            }
        }
        ficheros.sort();
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let comprobar = |run_id: &str| -> Option<bool> {
            match gh::get(
                &token_str,
                &format!("/repos/{}/actions/runs/{run_id}", o.repo_gh),
            ) {
                Ok(run) => Some(matches!(
                    run.get("conclusion"),
                    Some(Json::Str(s)) if s == "success"
                )),
                Err(_) => None,
            }
        };
        for f in &ficheros {
            let nombre = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let datos = std::fs::read(f).unwrap_or_default();
            let cuerpo = String::from_utf8_lossy(&datos).to_string();
            let r = verificar_issues::verificar(
                &cuerpo,
                &repo,
                &home,
                token.as_deref(),
                Some(&o.repo_gh),
                &comprobar,
            );
            if r.run_fallo > 0 || r.ruta_fallo > 0 || r.cifras_sin_respaldo > 0 {
                println!("      REV {nombre}: no se publica con datos sin verificar");
                for d in &r.detalles {
                    println!("          {d}");
                }
                continue;
            }
            let primera = cuerpo.lines().next().unwrap_or("");
            let titulo = primera.trim_start_matches(['#', ' ']).trim().to_string();
            match gh::crear_issue(&token_str, &o.repo_gh, &titulo, &cuerpo, &[]) {
                Ok(issue) => {
                    let numero = issue.get("number").cloned().unwrap_or(Json::Null);
                    println!(
                        "      #{} {}",
                        taller_cargo::censo::display_py(&numero),
                        titulo.chars().take(60).collect::<String>()
                    );
                    publicados.push(Json::obj(vec![
                        ("numero", numero),
                        ("titulo", Json::str(titulo.clone())),
                    ]));
                }
                Err(e) => println!("      fallo al crear {nombre}: {e}"),
            }
        }
        obj_fijar(
            pasos_de(&mut acta),
            "issues",
            Json::Arr(publicados),
        );
    }

    // 6. acta
    paso(6, "Acta");
    let registro = ctx.registro();
    let _ = std::fs::create_dir_all(&registro);
    let fecha10: String = cuando.chars().take(10).collect();
    let destino = registro.join(format!("cierre-{fecha10}.json"));
    let _ = std::fs::write(&destino, format!("{}\n", dumps2(&Json::Obj(acta))));
    println!("      {}", destino.to_string_lossy());
    0
}

pub fn autoprueba(ctx: &Ctx) -> i32 {
    let exe = std::env::current_exe().unwrap_or_default();
    let correr_self = |args: &[&str]| -> Option<(i32, String, String)> {
        let salida = std::process::Command::new(&exe)
            .args(args)
            .stdin(std::process::Stdio::null())
            .output()
            .ok()?;
        Some((
            salida.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&salida.stdout).to_string(),
            String::from_utf8_lossy(&salida.stderr).to_string(),
        ))
    };
    let mut fallos = 0;
    match correr_self(&[]) {
        Some((rc, _, err)) => {
            if rc != 2 {
                println!("  FALLO: sin argumentos devuelve {rc}, se esperaba 2");
                fallos += 1;
            }
            if err.contains("Traceback") {
                println!("  FALLO: sin argumentos lanza un traceback");
                fallos += 1;
            }
        }
        None => {
            println!("  FALLO: sin argumentos devuelve -1, se esperaba 2");
            fallos += 1;
        }
    }
    let _ = ctx;
    match correr_self(&["--help"]) {
        Some((rc, out, _)) => {
            if rc != 0 || !out.contains("--repo") {
                println!("  FALLO: --help no lista --repo");
                fallos += 1;
            }
        }
        None => {
            println!("  FALLO: --help no lista --repo");
            fallos += 1;
        }
    }
    match correr_self(&["--repo", "/ruta/inexistente", "--rama", "x"]) {
        Some((rc, _, _)) => {
            if rc == 0 {
                println!("  FALLO: aceptó como éxito un repo inexistente");
                fallos += 1;
            }
        }
        None => {
            println!("  FALLO: aceptó como éxito un repo inexistente");
            fallos += 1;
        }
    }
    println!("  autoprueba cierre: 4 comprobaciones, {fallos} fallos");
    if fallos == 0 {
        0
    } else {
        1
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--autoprueba") {
        let ctx = Ctx::por_defecto();
        return ExitCode::from(autoprueba(&ctx) as u8);
    }
    let resto: Vec<String> = args.into_iter().skip(1).collect();
    let o = match parsear(&resto) {
        Parseo::Ayuda => {
            print!("{USO}");
            return ExitCode::from(0);
        }
        Parseo::Uso(m) => {
            eprintln!("{LINEA_USO}");
            eprintln!("{m}");
            return ExitCode::from(2);
        }
        Parseo::Ok(o) => o,
    };
    let ctx = Ctx::por_defecto();
    ExitCode::from(ejecutar(&ctx, &o) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn parsea_obligatorios_y_defectos() {
        let args: Vec<String> = ["--repo", "r", "--rama", "x"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        match parsear(&args) {
            Parseo::Ok(o) => {
                assert_eq!(o.esperar, 3000);
                assert!(o.test_filter.is_empty());
            }
            otro => panic!("esperaba Ok: {otro:?}"),
        }
        assert!(matches!(parsear(&[]), Parseo::Uso(_)));
        assert_eq!(parsear(&["--help".to_string()]), Parseo::Ayuda);
    }

    #[test]
    fn parsea_la_salida_del_guardian() {
        let salida = "BLOQUEA  [CREDENCIAL] tokens.json:12\n          token dentro\naviso    [ESTILO] src/a.kt\n          mensaje de aviso\n\n1 graves, 1 avisos.\n";
        let hallazgos = parsear_guardian(salida);
        assert_eq!(hallazgos.len(), 2);
        assert!(hallazgos[0].grave);
        assert_eq!(hallazgos[0].regla, "CREDENCIAL");
        assert_eq!(hallazgos[0].fichero, "tokens.json");
        assert_eq!(hallazgos[0].linea, Some(12));
        assert_eq!(hallazgos[0].mensaje, "token dentro");
        assert!(!hallazgos[1].grave);
        assert_eq!(hallazgos[1].linea, None);
    }

    #[test]
    fn asegurar_registra_tras_parchear() {
        let llamadas: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let obtener = |ruta: &str| -> Result<Json, ErrorGitHub> {
            llamadas.borrow_mut().push(ruta.to_string());
            if ruta.ends_with("/actions/workflows?per_page=100") {
                let n = llamadas.borrow().iter().filter(|r| r.contains("workflows?")).count();
                if n <= 1 {
                    Ok(Json::obj(vec![("workflows", Json::Arr(vec![]))]))
                } else {
                    Ok(Json::obj(vec![(
                        "workflows",
                        Json::Arr(vec![Json::obj(vec![("id", Json::int(438))])]),
                    )]))
                }
            } else {
                Ok(Json::obj(vec![(
                    "default_branch",
                    Json::str("main"),
                )]))
            }
        };
        let parcheos: RefCell<Vec<Json>> = RefCell::new(Vec::new());
        let parchear = |_repo: &str, campos: &Json| -> Result<Json, ErrorGitHub> {
            parcheos.borrow_mut().push(campos.clone());
            Ok(Json::Null)
        };
        let (listo, original) =
            asegurar_workflow(&obtener, &parchear, "o/r", "438", "perf/x", &|_| {}).unwrap();
        assert!(listo);
        assert_eq!(original, "main");
        assert_eq!(parcheos.borrow().len(), 1);
        assert_eq!(
            parcheos.borrow()[0].get("default_branch"),
            Some(&Json::str("perf/x"))
        );
    }

    #[test]
    fn asegurar_ya_registrado_no_parchea() {
        let obtener = |ruta: &str| -> Result<Json, ErrorGitHub> {
            if ruta.contains("workflows?") {
                Ok(Json::obj(vec![(
                    "workflows",
                    Json::Arr(vec![Json::obj(vec![("id", Json::int(438))])]),
                )]))
            } else {
                Ok(Json::obj(vec![(
                    "default_branch",
                    Json::str("dev"),
                )]))
            }
        };
        let parchear = |_repo: &str, _campos: &Json| -> Result<Json, ErrorGitHub> {
            panic!("no debió parchear")
        };
        let (listo, original) =
            asegurar_workflow(&obtener, &parchear, "o/r", "438", "perf/x", &|_| {}).unwrap();
        assert!(listo);
        assert_eq!(original, "dev");
    }

    #[test]
    fn dumps2_iguala_a_python() {
        let v = Json::obj(vec![
            ("cuando", Json::str("2026-12-27T00:00:00+00:00")),
            (
                "pasos",
                Json::obj(vec![("push", Json::Bool(true)), ("nada", Json::Null)]),
            ),
            ("lista", Json::Arr(vec![Json::int(1), Json::str("á")])),
            ("vacia", Json::Arr(vec![])),
        ]);
        let esperado = "{\n  \"cuando\": \"2026-12-27T00:00:00+00:00\",\n  \"pasos\": {\n    \"push\": true,\n    \"nada\": null\n  },\n  \"lista\": [\n    1,\n    \"á\"\n  ],\n  \"vacia\": []\n}";
        assert_eq!(dumps2(&v), esperado);
    }
}

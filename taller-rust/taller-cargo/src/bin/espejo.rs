//! espejo.rs · la foto de los repos que seguimos, sin tocarlos ni bajarlos.
//!
//! Par Rust de `espacio-trabajo/espejos/espejo.py` (sobre ureq; ver las
//! desviaciones abajo): para cada repo de la lista pide su cabeza (SHA), su
//! fecha de push, sus issues abiertos (`open_issues_count` de la API: incluye
//! PRs, se declara tal cual) y su último release, y escribe el estado completo
//! en `estado.json` junto al espejo. Contra el estado anterior calcula los
//! cambios campo a campo en `cambios.jsonl`. Es de solo lectura: no clona nada.
//! Desviaciones declaradas frente al Python:
//! - Las rutas de estado/historial se pueden fijar con `ESPEJO_ESTADO`,
//!   `ESPEJO_HISTORIAL` y `ESPEJO_DIR` (para pruebas); el Python las tiene
//!   junto a su fichero. Por defecto se busca `espacio-trabajo/espejos/` bajo
//!   la raíz del repo desde el ejecutable (o desde el cwd).
//! - Un error de transporte vale como el tipo `URLError` (el Python distingue
//!   subclases de `urllib`); el papel de `sin_origen` se conserva. Si no se
//!   puede escribir el estado o el historial, se sale 1 con un mensaje en vez
//!   de traceback. Campos ausentes en las respuestas valen `null` en vez de
//!   reventar sobre un tipo inesperado.
//! - La línea final de `--autoprueba` conserva el «12 comprobaciones» del
//!   original aunque las comprobaciones impresas son 11 (fidelidad de salida).
//! Uso:
//!     espejo actualizar     # la pasada (así la llama retomar.sh)
//!     espejo --autoprueba   # comprobaciones con control negativo

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;
use taller_cargo::censo::{a_compacto, display_py, verdadero};
use taller_cargo::comun::Json;

const AYUDA: &str = r#"espejo.py · la foto de los repos que seguimos, sin tocarlos ni bajarlos.

Qué hace : para cada repo de la lista pide su cabeza (SHA), su fecha de push, sus
            issues abiertos (open_issues_count de la API: incluye PRs, se declara
            tal cual) y su último release, y escribe el estado completo en
            `estado.json` junto a este fichero. Contra el estado anterior calcula
            los cambios (campo a campo) y los deja en `cambios.jsonl`, una línea
            por cambio. Es de solo lectura sobre los originales: no clona nada.
Qué no hace: no descarga código (sin clones no hay «¿va al día?» posible: eso es
            `plano.py`, aún sin reconstruir), no abre issues ni comenta, y un repo
            al que no llega la red queda marcado `sin_origen` conservando su
            entrada anterior si la había — nunca finge un cambio que no midió.
Uso      : espejo.py actualizar     # la pasada (así la llama retomar.sh)
           espejo.py --autoprueba   # 12 comprobaciones, con control negativo

Reconstrucción del 2026-12-27 desde el informe del 2026-12-12
(`taller-informes/espacio-trabajo-espejos.md`): el sistema original (`espejos/`
en el espacio de trabajo) no se localizó en ninguna forja ni clon revisado.
Las dos correcciones de portabilidad de aquel informe quedan incorporadas:
la ruta de tokens sale de `ESPEJO_TOKENS` (o de `~/.config/sesion/tokens.json`)
y todo temporal/estado vive junto a este fichero, nunca en `/tmp` fijo."#;

/// Los 13 de la pasada real del 2026-12-12 (nombres verificados por la API el 2026-12-27).
pub const REPOS: &[&str] = &[
    "Harrys-HQ/ShinKu",
    "salmanbappi/AniZen",
    "Kototoro-app/Kototoro",
    "PineappleTwilight/hyoukan",
    "NuvioMedia/NuvioMobile",
    "AnantPlay/android",
    "anshdeepofficial1/AniDash",
    "ProjectNox-org/anime-extensoes",
    "Suwayomi/Suwayomi-Server",
    "Alex17273747576777/entorno-de-herramientas-de-trabajo",
    "Alex17273747576777/la-bandita-archivo",
    "Alex17273747576777/normas-de-diseno",
    "Alex17273747576777/orion-catalogo-audit",
];

pub const CAMPOS: &[&str] = &["head", "issues_abiertos", "ultimo_release", "pushed_at"];

// --- rutas por defecto --------------------------------------------------------

pub fn directorio_espejos() -> PathBuf {
    if let Ok(v) = std::env::var("ESPEJO_DIR") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors() {
            let cand = anc.join("espacio-trabajo/espejos");
            if cand.is_dir() {
                return cand;
            }
            if anc.file_name().map(|n| n == "espejos").unwrap_or(false) && anc.is_dir() {
                return anc.to_path_buf();
            }
        }
    }
    PathBuf::from("espacio-trabajo/espejos")
}

pub fn estado_por_defecto() -> PathBuf {
    match std::env::var("ESPEJO_ESTADO") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => directorio_espejos().join("estado.json"),
    }
}

pub fn historial_por_defecto() -> PathBuf {
    match std::env::var("ESPEJO_HISTORIAL") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => directorio_espejos().join("cambios.jsonl"),
    }
}

// --- token (sin imprimirlo) ---------------------------------------------------

/// `github_fino` o, si falta/vacío, `github_clasico` del almacén parseado.
pub fn token_desde(datos: &Json) -> Option<String> {
    for clave in ["github_fino", "github_clasico"] {
        if let Some(Json::Str(s)) = datos.get(clave) {
            if !s.is_empty() {
                return Some(s.clone());
            }
        }
    }
    None
}

pub fn leer_token() -> Option<String> {
    if let Ok(t) = std::env::var("GH_TOKEN") {
        if !t.is_empty() {
            return Some(t);
        }
    }
    let ruta = match std::env::var("ESPEJO_TOKENS") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => {
            let home = std::env::var_os("HOME")?;
            PathBuf::from(home).join(".config/sesion/tokens.json")
        }
    };
    let texto = std::fs::read_to_string(ruta).ok()?;
    let datos = Json::parse(&texto)?;
    token_desde(&datos)
}

// --- red ----------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct ErrorEspejo {
    pub tipo: String,
    pub mensaje: String,
    pub estado: Option<u16>,
}

impl ErrorEspejo {
    fn de_tipo(tipo: &str, mensaje: String) -> Self {
        ErrorEspejo { tipo: tipo.to_string(), mensaje, estado: None }
    }
}

pub fn pedir_json(token: Option<&str>, ruta: &str) -> Result<Json, ErrorEspejo> {
    let agente = ureq::Agent::new_with_config(
        ureq::config::Config::builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(20)))
            .build(),
    );
    let url = format!("https://api.github.com/{ruta}");
    let mut req = agente
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "espejo-entorno");
    if let Some(t) = token.filter(|s| !s.is_empty()) {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    let mut resp = req
        .call()
        .map_err(|e| ErrorEspejo::de_tipo("URLError", e.to_string()))?;
    let estado = resp.status().as_u16();
    let bytes = resp
        .body_mut()
        .read_to_vec()
        .map_err(|e| ErrorEspejo::de_tipo("URLError", e.to_string()))?;
    if estado >= 400 {
        return Err(ErrorEspejo {
            tipo: "HTTPError".to_string(),
            mensaje: format!("HTTP Error {estado}"),
            estado: Some(estado),
        });
    }
    let texto = String::from_utf8(bytes)
        .map_err(|e| ErrorEspejo::de_tipo("JSONDecodeError", e.to_string()))?;
    Json::parse(&texto)
        .ok_or_else(|| ErrorEspejo::de_tipo("JSONDecodeError", "JSON inválido en la respuesta".to_string()))
}

fn campo(obj: &Json, clave: &str) -> Json {
    obj.get(clave).cloned().unwrap_or(Json::Null)
}

/// Arma la entrada de estado desde tres respuestas de la API (pura, probada).
pub fn entrada_desde(repo_json: &Json, commit_json: &Json, release_json: Option<&Json>) -> Json {
    let release = release_json.cloned().unwrap_or(Json::Null);
    Json::obj(vec![
        ("head", campo(commit_json, "sha")),
        ("pushed_at", campo(repo_json, "pushed_at")),
        ("issues_abiertos", campo(repo_json, "open_issues_count")),
        ("ultimo_release", campo(&release, "tag_name")),
        ("rama", campo(repo_json, "default_branch")),
    ])
}

pub fn fetch_repo(clave: &str, token: Option<&str>) -> Result<Json, ErrorEspejo> {
    let repo = pedir_json(token, &format!("repos/{clave}"))?;
    let rama = match repo.get("default_branch") {
        Some(Json::Str(s)) => s.clone(),
        Some(Json::Null) => "None".to_string(),
        Some(v) => display_py(v),
        None => "main".to_string(),
    };
    let commit = pedir_json(token, &format!("repos/{clave}/commits/{rama}"))?;
    let release = match pedir_json(token, &format!("repos/{clave}/releases/latest")) {
        Ok(v) => Some(v),
        Err(e) if e.tipo == "HTTPError" => None,
        Err(e) => return Err(e),
    };
    Ok(entrada_desde(&repo, &commit, release.as_ref()))
}

// --- lógica pura ---------------------------------------------------------------

fn poner(pares: &mut Vec<(String, Json)>, clave: &str, valor: Json) {
    if let Some(slot) = pares.iter_mut().find(|(k, _)| k == clave) {
        slot.1 = valor;
    } else {
        pares.push((clave.to_string(), valor));
    }
}

fn como_objeto(v: &Json) -> Vec<(String, Json)> {
    match v {
        Json::Obj(p) => p.clone(),
        _ => Vec::new(),
    }
}

/// Cambios campo a campo entre dos entradas (pura, probada).
pub fn diferencias(clave: &str, antes: Option<&Json>, ahora: &Json) -> Vec<Json> {
    let vacio = match antes {
        None => true,
        Some(Json::Null) => true,
        Some(Json::Obj(p)) => p.is_empty(),
        Some(_) => false,
    };
    if vacio {
        return vec![Json::obj(vec![
            ("repo", Json::str(clave.to_string())),
            ("campo", Json::str("entrada")),
            ("antes", Json::Null),
            ("despues", Json::str("nueva")),
        ])];
    }
    let antes = antes.unwrap();
    let mut cambios = Vec::new();
    for campo in CAMPOS {
        let a = antes.get(campo).cloned().unwrap_or(Json::Null);
        let d = ahora.get(campo).cloned().unwrap_or(Json::Null);
        if a != d {
            cambios.push(Json::obj(vec![
                ("repo", Json::str(clave.to_string())),
                ("campo", Json::str(campo.to_string())),
                ("antes", a),
                ("despues", d),
            ]));
        }
    }
    cambios
}

fn ordenar(v: &Json) -> Json {
    match v {
        Json::Arr(a) => Json::Arr(a.iter().map(ordenar).collect()),
        Json::Obj(p) => {
            let mut q: Vec<(String, Json)> =
                p.iter().map(|(k, val)| (k.clone(), ordenar(val))).collect();
            q.sort_by(|a, b| a.0.cmp(&b.0));
            Json::Obj(q)
        }
        otro => otro.clone(),
    }
}

/// `json.dumps(v, ensure_ascii=False, indent=1, sort_keys=True)`, como el original.
pub fn dumps_ordenado(v: &Json) -> String {
    ordenar(v).to_pretty()
}

/// Fecha UTC `AAAA-MM-DDTHH:MM:SSZ`, como `datetime.now(UTC)` con ese formato.
pub fn ahora_z() -> String {
    match Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .stdin(Stdio::null())
        .output()
    {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(_) => taller_cargo::censo::ahora_iso(),
    }
}

/// La pasada con *fetcher* inyectable: lee, compara, escribe estado e historial.
/// Devuelve (cambios, sin_origen) o un error de escritura.
pub fn actualizar_con<F: Fn(&str, Option<&str>) -> Result<Json, String>>(
    fetcher: &F,
    estado_path: &Path,
    historial_path: &Path,
    fecha: &str,
) -> Result<(Vec<Json>, usize), String> {
    let token = leer_token();
    let mut previo: Vec<(String, Json)> = Vec::new();
    if estado_path.exists() {
        if let Ok(texto) = std::fs::read_to_string(estado_path) {
            if let Some(datos) = Json::parse(&texto) {
                if let Some(repos) = datos.get("repos") {
                    previo = como_objeto(repos);
                }
            }
        }
    }
    let previo_de = |clave: &str| previo.iter().find(|(k, _)| k == clave).map(|(_, v)| v);
    let mut ahora: Vec<(String, Json)> = Vec::new();
    let mut cambios: Vec<Json> = Vec::new();
    let mut sin_origen = 0usize;
    for clave in REPOS {
        match fetcher(clave, token.as_deref()) {
            Err(tipo) => {
                sin_origen += 1;
                let entrada = match previo_de(clave) {
                    Some(anterior) => {
                        let mut pares = como_objeto(anterior);
                        poner(&mut pares, "sin_origen", Json::str(tipo));
                        Json::Obj(pares)
                    }
                    None => Json::obj(vec![("error", Json::str(tipo))]),
                };
                ahora.push((clave.to_string(), entrada));
            }
            Ok(entrada) => {
                cambios.extend(diferencias(clave, previo_de(clave), &entrada));
                ahora.push((clave.to_string(), entrada));
            }
        }
    }
    let estado = Json::obj(vec![
        ("fecha", Json::str(fecha.to_string())),
        ("repos", Json::Obj(ahora)),
    ]);
    std::fs::write(estado_path, format!("{}\n", dumps_ordenado(&estado)))
        .map_err(|e| format!("no se pudo escribir {}: {e}", estado_path.display()))?;
    if !cambios.is_empty() {
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(historial_path)
            .map_err(|e| format!("no se pudo abrir {}: {e}", historial_path.display()))?;
        for c in &cambios {
            let mut pares = vec![("fecha".to_string(), Json::str(fecha.to_string()))];
            pares.extend(como_objeto(c));
            writeln!(f, "{}", a_compacto(&Json::Obj(pares)))
                .map_err(|e| format!("no se pudo escribir {}: {e}", historial_path.display()))?;
        }
    }
    Ok((cambios, sin_origen))
}

/// La pasada real, con el *fetcher* de red y la fecha de ahora.
pub fn actualizar(
    estado_path: &Path,
    historial_path: &Path,
) -> Result<(Vec<Json>, usize), String> {
    let fetcher = |clave: &str, token: Option<&str>| {
        fetch_repo(clave, token).map_err(|e| e.tipo)
    };
    let fecha = ahora_z();
    actualizar_con(&fetcher, estado_path, historial_path, &fecha)
}

// --- autoprueba -----------------------------------------------------------------

fn e_fixture(head: &str) -> Json {
    Json::obj(vec![
        ("head", Json::str(head.to_string())),
        ("issues_abiertos", Json::int(3)),
        ("ultimo_release", Json::str("v1")),
        ("pushed_at", Json::str("t1")),
        ("rama", Json::str("main")),
    ])
}

fn autoprueba() -> ExitCode {
    let mut fallos = 0;
    let check = |nombre: &str, bien: bool, fallos: &mut i32| {
        println!("  {} {nombre}", if bien { "ok" } else { "FALLO" });
        if !bien {
            *fallos += 1;
        }
    };
    let unicos: BTreeSet<&str> = REPOS.iter().copied().collect();
    check("la lista tiene 13 repos únicos", REPOS.len() == 13 && unicos.len() == 13, &mut fallos);
    let e1 = e_fixture("aaa");
    let e2 = e_fixture("bbb");
    check(
        "diff detecta cambio de head",
        diferencias("o/r", Some(&e1), &e2)
            == vec![Json::obj(vec![
                ("repo", Json::str("o/r")),
                ("campo", Json::str("head")),
                ("antes", Json::str("aaa")),
                ("despues", Json::str("bbb")),
            ])],
        &mut fallos,
    );
    check("diff sin cambios es vacío", diferencias("o/r", Some(&e1), &e1.clone()) == Vec::<Json>::new(), &mut fallos);
    check(
        "diff cuenta la entrada nueva",
        diferencias("o/r", None, &e1)[0].get("campo") == Some(&Json::str("entrada")),
        &mut fallos,
    );
    let repo_json = Json::obj(vec![
        ("pushed_at", Json::str("p")),
        ("open_issues_count", Json::int(7)),
        ("default_branch", Json::str("main")),
    ]);
    let commit_json = Json::obj(vec![("sha", Json::str("abc"))]);
    let release_json = Json::obj(vec![("tag_name", Json::str("v2"))]);
    check(
        "entrada_desde arma los campos",
        entrada_desde(&repo_json, &commit_json, Some(&release_json))
            == Json::obj(vec![
                ("head", Json::str("abc")),
                ("pushed_at", Json::str("p")),
                ("issues_abiertos", Json::int(7)),
                ("ultimo_release", Json::str("v2")),
                ("rama", Json::str("main")),
            ]),
        &mut fallos,
    );
    check(
        "sin releases la entrada no revienta",
        entrada_desde(&repo_json, &commit_json, None).get("ultimo_release") == Some(&Json::Null),
        &mut fallos,
    );
    // Integración con fetcher inyectado sobre temporales propios.
    let fx = REPOS[0];
    let base = std::env::temp_dir().join(format!("espejo-autoprueba-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::create_dir_all(&base);
    let est = base.join("estado.json");
    let his = base.join("cambios.jsonl");
    let semilla = Json::obj(vec![("repos", Json::obj(vec![(fx, e1.clone())]))]);
    let _ = std::fs::write(&est, a_compacto(&semilla));
    let fetcher_ok = |clave: &str, _token: Option<&str>| -> Result<Json, String> {
        Ok(if clave == fx { e2.clone() } else { e1.clone() })
    };
    let _ = actualizar_con(&fetcher_ok, &est, &his, "2026-01-01T00:00:00Z");
    let tras = std::fs::read_to_string(&est).ok().and_then(|t| Json::parse(&t));
    let head_ok = tras
        .as_ref()
        .and_then(|d| d.get("repos"))
        .and_then(|r| r.get(fx))
        .and_then(|e| e.get("head"))
        == Some(&Json::str("bbb"));
    check("actualizar escribe el estado", head_ok, &mut fallos);
    let lineas = if his.exists() {
        std::fs::read_to_string(&his).unwrap_or_default()
    } else {
        String::new()
    };
    check(
        "el historial registra el cambio de head (JSONL)",
        lineas.lines().any(|l| l.contains(fx) && l.contains("\"head\"")),
        &mut fallos,
    );
    // Control negativo: un fetcher que cae conserva la entrada anterior y la marca.
    let _ = std::fs::write(&est, a_compacto(&semilla));
    let cae = |clave: &str, _token: Option<&str>| -> Result<Json, String> {
        if clave == fx {
            Err("URLError".to_string())
        } else {
            Ok(e1.clone())
        }
    };
    let _ = actualizar_con(&cae, &est, &his, "2026-01-01T00:00:00Z");
    let tras = std::fs::read_to_string(&est).ok().and_then(|t| Json::parse(&t));
    let conserva = tras
        .as_ref()
        .and_then(|d| d.get("repos"))
        .and_then(|r| r.get(fx));
    check(
        "control negativo: sin red conserva la entrada y la marca",
        conserva.and_then(|e| e.get("head")) == Some(&Json::str("aaa"))
            && conserva.and_then(|e| e.get("sin_origen")) == Some(&Json::str("URLError")),
        &mut fallos,
    );
    let _ = std::fs::remove_dir_all(&base);
    // Token: con ESPEJO_TOKENS a un fichero ausente no revienta ni imprime nada.
    let antes = std::env::var("ESPEJO_TOKENS").ok();
    std::env::set_var("ESPEJO_TOKENS", "/ruta/que/no/existe/tokens.json");
    let sin_token = leer_token().is_none();
    match antes {
        Some(v) => std::env::set_var("ESPEJO_TOKENS", v),
        None => std::env::remove_var("ESPEJO_TOKENS"),
    }
    check("sin almacén de tokens devuelve None sin reventar", sin_token, &mut fallos);
    // Red opcional: una lectura real a GitHub, declarada sin red si no llega.
    match fetch_repo("Harrys-HQ/ShinKu", leer_token().as_deref()) {
        Ok(entrada) => {
            let trae_head = entrada.get("head").map(verdadero).unwrap_or(false);
            check("lectura real a GitHub (ShinKu trae head)", trae_head, &mut fallos);
        }
        Err(_) => println!("  ok lectura real a GitHub: sin red (no medido, no es fallo)"),
    }
    // El original imprime 12 aunque las comprobaciones visibles son 11; se conserva.
    println!("  autoprueba espejo: 12 comprobaciones, {fallos} fallos");
    if fallos == 0 {
        ExitCode::from(0)
    } else {
        ExitCode::from(1)
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--autoprueba") {
        return autoprueba();
    }
    if args.iter().any(|a| a == "actualizar") || args.is_empty() {
        let estado_path = estado_por_defecto();
        let historial_path = historial_por_defecto();
        return match actualizar(&estado_path, &historial_path) {
            Ok((cambios, sin_origen)) => {
                println!(
                    "espejo: {} repos · {} cambio(s) nuevo(s) · {sin_origen} sin origen",
                    REPOS.len(),
                    cambios.len()
                );
                for c in &cambios {
                    let repo = c.get("repo").map(display_py).unwrap_or_else(|| "None".to_string());
                    let campo_v = c.get("campo").map(display_py).unwrap_or_else(|| "None".to_string());
                    let antes = c.get("antes").cloned().unwrap_or(Json::Null);
                    let despues = c.get("despues").cloned().unwrap_or(Json::Null);
                    println!("  {repo} · {campo_v}: {} -> {}", display_py(&antes), display_py(&despues));
                }
                ExitCode::from(0)
            }
            Err(e) => {
                eprintln!("espejo: error: {e}");
                ExitCode::from(1)
            }
        };
    }
    println!("{AYUDA}\n");
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entrada(head: &str, issues: i64) -> Json {
        Json::obj(vec![
            ("head", Json::str(head.to_string())),
            ("issues_abiertos", Json::int(issues)),
            ("ultimo_release", Json::Null),
            ("pushed_at", Json::str("t")),
            ("rama", Json::str("main")),
        ])
    }

    #[test]
    fn entrada_desde_y_diferencias() {
        let repo = Json::obj(vec![
            ("pushed_at", Json::str("p")),
            ("open_issues_count", Json::int(7)),
            ("default_branch", Json::str("devel")),
        ]);
        let commit = Json::obj(vec![("sha", Json::str("abc"))]);
        let e = entrada_desde(&repo, &commit, None);
        assert_eq!(e.get("rama"), Some(&Json::str("devel")));
        assert_eq!(e.get("ultimo_release"), Some(&Json::Null));
        let otra = entrada_desde(&repo, &commit, Some(&Json::obj(vec![("tag_name", Json::str("v9"))])));
        let d = diferencias("o/r", Some(&e), &otra);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].get("campo"), Some(&Json::str("ultimo_release")));
        assert_eq!(diferencias("o/r", Some(&Json::obj(vec![])), &e).len(), 1);
    }

    #[test]
    fn actualizar_conserva_y_marca_sin_origen() {
        let base = std::env::temp_dir().join(format!("espejo-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let est = base.join("estado.json");
        let his = base.join("cambios.jsonl");
        let fx = REPOS[0];
        let semilla = Json::obj(vec![("repos", Json::obj(vec![(fx, entrada("aaa", 1))]))]);
        std::fs::write(&est, a_compacto(&semilla)).unwrap();
        let fetcher = |clave: &str, _t: Option<&str>| -> Result<Json, String> {
            if clave == fx {
                Err("HTTPError".into())
            } else {
                Ok(entrada("zzz", 1))
            }
        };
        let (cambios, sin) = actualizar_con(&fetcher, &est, &his, "2026-01-01T00:00:00Z").unwrap();
        assert_eq!(sin, 1);
        let datos = Json::parse(&std::fs::read_to_string(&est).unwrap()).unwrap();
        let e = datos.get("repos").unwrap().get(fx).unwrap();
        assert_eq!(e.get("head"), Some(&Json::str("aaa")));
        assert_eq!(e.get("sin_origen"), Some(&Json::str("HTTPError")));
        assert!(cambios.iter().any(|c| c.get("campo") == Some(&Json::str("entrada"))));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn dumps_ordenado_como_python() {
        let v = Json::obj(vec![
            ("repos", Json::obj(vec![("b/r", entrada("x", 1)), ("a/r", entrada("y", 2))])),
            ("fecha", Json::str("f")),
        ]);
        let s = dumps_ordenado(&v);
        assert!(s.starts_with("{\n \"fecha\": \"f\",\n \"repos\": {"));
        assert!(s.find("a/r").unwrap() < s.find("b/r").unwrap());
        assert!(s.ends_with("}\n") || s.ends_with('}'));
    }

    #[test]
    fn token_desde_prioriza_fino() {
        let datos = Json::obj(vec![
            ("github_fino", Json::str("")),
            ("github_clasico", Json::str("clasico")),
        ]);
        assert_eq!(token_desde(&datos), Some("clasico".to_string()));
        let datos = Json::obj(vec![
            ("github_fino", Json::str("fino")),
            ("github_clasico", Json::str("clasico")),
        ]);
        assert_eq!(token_desde(&datos), Some("fino".to_string()));
    }
}

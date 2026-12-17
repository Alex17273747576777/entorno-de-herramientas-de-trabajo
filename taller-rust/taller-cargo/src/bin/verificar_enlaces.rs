//! verificar_enlaces.rs · verifica hoy todos los enlaces de las fichas de la guía maestra.
//!
//! Qué hace:
//!   · Los `owner/repo` se miden con la API de GitHub (vivo / archivado / borrado / error).
//!   · Las URLs https se miden con HEAD (y GET si HEAD no contesta), salvo las de
//!     github.com, que se resuelven con el resultado del repo para no gastar cuota.
//!   · Escribe un informe JSON y lista los enlaces muertos o dudosos.
//! Qué no hace: no modifica ningún repo; solo mide.
//!
//! Uso: verificar_enlaces [CARPETA_DE_FICHAS] [--salida INFORME.json]
//!   por defecto: la-bandita-archivo/guia-maestra/datos/apps → _informes/enlaces.json

#[path = "../../../comun.rs"]
mod comun;

use comun::Json;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::time::Duration;

// ---------------- HTTP inyectable (para pruebas con mocks) ----------------

#[derive(Debug, Clone, PartialEq)]
pub enum FalloHttp {
    Codigo(u16),
    Otro(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Medida {
    Codigo(u16),
    SinMedir(u16),
    Error(String),
}

impl Medida {
    fn a_json(&self) -> Json {
        match self {
            Medida::Codigo(c) => Json::int(*c as i64),
            Medida::SinMedir(c) => Json::str(format!("sin-medir {c}")),
            Medida::Error(e) => Json::str(e.clone()),
        }
    }
}

pub trait FuenteHttp {
    fn pedir(&self, url: &str, metodo: &str) -> Result<u16, FalloHttp>;
}

/// Código HTTP con dos intentos. Un 403/429/451 no es «muerto»: es «no me dejó mirar».
pub fn http_con(url: &str, fuente: &dyn FuenteHttp, esperar: &dyn Fn()) -> Medida {
    let mut ultimo = Medida::Error("error".into());
    for _ in 0..2 {
        for metodo in ["HEAD", "GET"] {
            match fuente.pedir(url, metodo) {
                Ok(codigo) => return Medida::Codigo(codigo),
                Err(FalloHttp::Codigo(c)) if [403, 429, 451].contains(&c) => {
                    return Medida::SinMedir(c);
                }
                Err(FalloHttp::Codigo(c)) if metodo == "HEAD" && c >= 400 => continue,
                Err(FalloHttp::Codigo(c)) => return Medida::Codigo(c),
                Err(FalloHttp::Otro(e)) => ultimo = Medida::Error(format!("error {e}")),
            }
        }
        esperar();
    }
    ultimo
}

pub fn http(url: &str, fuente: &dyn FuenteHttp) -> Medida {
    http_con(url, fuente, &|| std::thread::sleep(Duration::from_secs(1)))
}

// ---------------- cliente real con ureq ----------------

struct ClienteUreq;

impl FuenteHttp for ClienteUreq {
    fn pedir(&self, url: &str, metodo: &str) -> Result<u16, FalloHttp> {
        let r = if metodo == "HEAD" { ureq::head(url) } else { ureq::get(url) };
        match r.header("User-Agent", "Mozilla/5.0 Marea").call() {
            Ok(resp) => Ok(resp.status().as_u16()),
            Err(ureq::Error::StatusCode(c)) => Err(FalloHttp::Codigo(c)),
            Err(e) => Err(FalloHttp::Otro(e.to_string().chars().take(40).collect())),
        }
    }
}

// ---------------- API de GitHub ----------------

#[derive(Debug, Clone)]
pub enum ApiError {
    Codigo(u16),
    Otro(String),
}

pub fn token() -> String {
    Command::new("gh")
        .args(["auth", "token"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

pub fn api_json(url: &str, token: &str) -> Result<Json, ApiError> {
    let resp = ureq::get(url)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "Marea-AntiGem")
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(c) => ApiError::Codigo(c),
            otro => ApiError::Otro(otro.to_string().chars().take(40).collect()),
        })?;
    let mut resp = resp;
    let texto = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| ApiError::Otro(e.to_string().chars().take(40).collect()))?;
    Json::parse(&texto).ok_or_else(|| ApiError::Otro("JSON inválido".into()))
}

// ---------------- lógica pura ----------------

fn recorre(o: &Json, urls: &mut BTreeSet<String>) {
    match o {
        Json::Obj(pares) => {
            for (_, v) in pares {
                recorre(v, urls);
            }
        }
        Json::Arr(v) => {
            for e in v {
                recorre(e, urls);
            }
        }
        Json::Str(s) if s.starts_with("http") => {
            urls.insert(s.clone());
        }
        _ => {}
    }
}

/// De las fichas sale el conjunto de repos y el de URLs citadas.
pub fn recolectar(fichas: &[Json]) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut repos = BTreeSet::new();
    let mut urls = BTreeSet::new();
    for d in fichas {
        if let Some(r) = d.get("repo").and_then(Json::as_str) {
            repos.insert(r.to_string());
        }
        recorre(d, &mut urls);
    }
    (repos, urls)
}

/// Si la URL es de github.com y su repo ya se midió, se hereda el resultado (sin gastar cuota).
pub fn clasificar_github(url: &str, repos: &BTreeMap<String, String>) -> Option<String> {
    let partes: Vec<&str> = url.split("github.com/").nth(1)?.split('/').collect();
    if partes.len() >= 2 {
        let clave = format!("{}/{}", partes[0], partes[1]);
        if let Some(v) = repos.get(&clave) {
            return Some(v.clone());
        }
    }
    None
}

pub fn medida_repo(d: Result<Json, ApiError>) -> String {
    match d {
        Ok(v) => {
            let archivado = matches!(v.get("archived"), Some(Json::Bool(true)));
            if archivado { "archivado".into() } else { "vivo".into() }
        }
        Err(ApiError::Codigo(404)) => "borrado".into(),
        Err(ApiError::Codigo(c)) => format!("error {c}"),
        Err(ApiError::Otro(e)) => format!("error {e}"),
    }
}

fn es_buena(v: &Json) -> bool {
    match v {
        Json::Str(s) => s == "vivo" || s.starts_with("sin-medir"),
        Json::Num(n) => matches!(n.as_str(), "200" | "301" | "302"),
        _ => false,
    }
}

fn texto_medida(v: &Json) -> String {
    match v {
        Json::Str(s) => s.clone(),
        Json::Num(n) => n.clone(),
        otro => otro.to_pretty(),
    }
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut carpeta = PathBuf::from("la-bandita-archivo/guia-maestra/datos/apps");
    let mut salida = PathBuf::from("_informes/enlaces.json");
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--salida" => {
                if let Some(v) = argv.next() {
                    salida = PathBuf::from(v);
                }
            }
            otro => carpeta = PathBuf::from(otro),
        }
    }
    let mut ficheros: Vec<PathBuf> = match fs::read_dir(&carpeta) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().map(|x| x == "json").unwrap_or(false))
            .collect(),
        Err(e) => {
            println!("no se pudo leer {}: {e}", carpeta.display());
            return ExitCode::from(2);
        }
    };
    ficheros.sort();
    let fichas: Vec<Json> = ficheros
        .iter()
        .filter_map(|f| fs::read_to_string(f).ok())
        .filter_map(|t| Json::parse(&t))
        .collect();
    let (repos, urls) = recolectar(&fichas);
    println!("{} fichas · {} repos · {} URLs", fichas.len(), repos.len(), urls.len());

    let tok = token();
    let mut medidos_repos: BTreeMap<String, String> = BTreeMap::new();
    for r in &repos {
        let medida = medida_repo(api_json(&format!("https://api.github.com/repos/{r}"), &tok));
        println!("repo {r} {medida}");
        medidos_repos.insert(r.clone(), medida);
    }
    let mut informe_urls: BTreeMap<String, Json> = BTreeMap::new();
    for u in &urls {
        if let Some(v) = clasificar_github(u, &medidos_repos) {
            informe_urls.insert(u.clone(), Json::str(v));
            continue;
        }
        let m = http(u, &ClienteUreq);
        println!("url {} {}", u.chars().take(70).collect::<String>(), match &m {
            Medida::Codigo(c) => c.to_string(),
            Medida::SinMedir(c) => format!("sin-medir {c}"),
            Medida::Error(e) => e.clone(),
        });
        informe_urls.insert(u.clone(), m.a_json());
    }

    let informe = Json::obj(vec![
        ("fecha", Json::str("2026-12-13")),
        ("fichas", Json::int(fichas.len() as i64)),
        ("repos", Json::Obj(medidos_repos.iter().map(|(k, v)| (k.clone(), Json::str(v.clone()))).collect())),
        ("urls", Json::Obj(informe_urls.into_iter().collect())),
    ]);
    if let Some(dir) = salida.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(&salida, informe.to_pretty());
    println!("INFORME en {}", salida.display());

    let mut todos: Vec<(String, Json)> = Vec::new();
    if let Some(Json::Obj(p)) = informe.get("repos") {
        todos.extend(p.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    if let Some(Json::Obj(p)) = informe.get("urls") {
        todos.extend(p.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    let malos: Vec<&(String, Json)> = todos.iter().filter(|(_, v)| !es_buena(v)).collect();
    let sin_medir: Vec<&(String, Json)> = todos
        .iter()
        .filter(|(_, v)| matches!(v, Json::Str(s) if s.starts_with("sin-medir")))
        .collect();
    println!("muertos o dudosos: {} · sin medir (403/429/451): {}", malos.len(), sin_medir.len());
    for (k, v) in malos.iter().take(40) {
        println!("  ✗ {k} → {}", texto_medida(v));
    }
    for (k, v) in sin_medir.iter().take(10) {
        println!("  ~ {k} → {} (no se pudo mirar, no es que no exista)", texto_medida(v));
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Mock(Vec<(&'static str, &'static str, Result<u16, FalloHttp>)>);

    impl FuenteHttp for Mock {
        fn pedir(&self, url: &str, metodo: &str) -> Result<u16, FalloHttp> {
            for (u, m, r) in &self.0 {
                if *u == url && *m == metodo {
                    return r.clone();
                }
            }
            Err(FalloHttp::Otro("sin respuesta".into()))
        }
    }

    #[test]
    fn recoge_repos_y_urls_anidadas() {
        let ficha = Json::parse(r#"{"repo":"a/b","datos":{"web":"https://x.org","otra":["http://y.net/z",42]}}"#).unwrap();
        let (repos, urls) = recolectar(&[ficha]);
        assert!(repos.contains("a/b"));
        assert!(urls.contains("https://x.org"));
        assert!(urls.contains("http://y.net/z"));
        assert_eq!(urls.len(), 2);
    }

    #[test]
    fn hereda_el_resultado_del_repo_de_github() {
        let mut repos = BTreeMap::new();
        repos.insert("a/b".to_string(), "archivado".to_string());
        assert_eq!(clasificar_github("https://github.com/a/b/releases", &repos), Some("archivado".into()));
        assert_eq!(clasificar_github("https://github.com/c/d", &repos), None);
        assert_eq!(clasificar_github("https://otro.org/a/b", &repos), None);
    }

    #[test]
    fn head_que_falla_reintenta_con_get() {
        let mock = Mock(vec![
            ("u", "HEAD", Err(FalloHttp::Codigo(405))),
            ("u", "GET", Ok(200)),
        ]);
        assert_eq!(http_con("u", &mock, &|| {}), Medida::Codigo(200));
    }

    #[test]
    fn un_403_no_es_muerto_sino_sin_medir() {
        let mock = Mock(vec![("u", "HEAD", Err(FalloHttp::Codigo(403)))]);
        assert_eq!(http_con("u", &mock, &|| {}), Medida::SinMedir(403));
    }

    #[test]
    fn si_todo_falla_devuelve_el_ultimo_error() {
        let mock = Mock(vec![
            ("u", "HEAD", Err(FalloHttp::Otro("timeout".into()))),
            ("u", "GET", Err(FalloHttp::Otro("timeout".into()))),
        ]);
        assert_eq!(http_con("u", &mock, &|| {}), Medida::Error("error timeout".into()));
    }

    #[test]
    fn las_medidas_se_clasifican_bien() {
        assert!(es_buena(&Json::str("vivo")));
        assert!(es_buena(&Json::int(200)));
        assert!(es_buena(&Json::int(302)));
        assert!(es_buena(&Json::str("sin-medir 429")));
        assert!(!es_buena(&Json::str("archivado")));
        assert!(!es_buena(&Json::int(404)));
        assert!(!es_buena(&Json::str("error 500")));
    }
}

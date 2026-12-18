//! consultar_forja.rs · lo que hacemos con GitHub, para GitLab y Codeberg.
//!
//! Qué hace:
//!   · buscar proyectos (por texto) en GitLab o Codeberg;
//!   · leer la ficha de un proyecto (estrellas, licencia, último empuje);
//!   · bajar un fichero y dar su sha256 (verificación de integridad);
//!   · dejar un registro fechado en _trabajo/forjas.log.
//! Qué no hace: no escribe en las forjas (solo lee); no imprime tokens.
//!
//! Uso:
//!   consultar_forja --forja gitlab|codeberg --buscar antigem
//!   consultar_forja --forja codeberg --ficha forgejo/forgejo
//!   consultar_forja --forja gitlab --fichero gitlab-org/gitlab README.md [--rama main]
//! Tokens opcionales (más cuota): GITLAB_TOKEN · CODEBERG_TOKEN.

use taller_cargo::comun;
use comun::{sha256, Json};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Forja {
    GitLab,
    Codeberg,
}

impl Forja {
    fn api(&self) -> &'static str {
        match self {
            Forja::GitLab => "https://gitlab.com/api/v4",
            Forja::Codeberg => "https://codeberg.org/api/v1",
        }
    }

    fn nombre(&self) -> &'static str {
        match self {
            Forja::GitLab => "gitlab",
            Forja::Codeberg => "codeberg",
        }
    }

    fn token_var(&self) -> &'static str {
        match self {
            Forja::GitLab => "GITLAB_TOKEN",
            Forja::Codeberg => "CODEBERG_TOKEN",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum FalloHttp {
    Codigo(u16),
    Otro(String),
}

pub trait Transporte {
    /// (cuerpo, content-type) de un GET.
    fn get(&self, url: &str, forja: Forja) -> Result<(Vec<u8>, String), FalloHttp>;
}

pub struct ClienteHttp;

impl Transporte for ClienteHttp {
    fn get(&self, url: &str, forja: Forja) -> Result<(Vec<u8>, String), FalloHttp> {
        let mut req = ureq::get(url)
            .header("User-Agent", "LaBandita-Taller/1.0")
            .header("Accept", "application/json");
        if let Ok(tok) = std::env::var(forja.token_var()) {
            if !tok.is_empty() {
                req = match forja {
                    Forja::GitLab => req.header("PRIVATE-TOKEN", &tok),
                    Forja::Codeberg => req.header("Authorization", &format!("token {tok}")),
                };
            }
        }
        match req.call() {
            Ok(mut r) => {
                let tipo = r.headers().get("content-type").map(|h| h.to_str().unwrap_or("")).unwrap_or("").to_string();
                let cuerpo = r.body_mut().read_to_vec().map_err(|e| FalloHttp::Otro(e.to_string()))?;
                Ok((cuerpo, tipo))
            }
            Err(ureq::Error::StatusCode(c)) => Err(FalloHttp::Codigo(c)),
            Err(e) => Err(FalloHttp::Otro(e.to_string())),
        }
    }
}

/// Codifica como `urllib.parse.quote(s, safe)`: no toca ASCII alfanumérico ni `-._~`.
pub fn codifica(s: &str, safe: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        let c = b as char;
        if c.is_ascii_alphanumeric() || "-._~".contains(c) || safe.contains(c) {
            out.push(c);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn url_busqueda(forja: Forja, texto: &str) -> String {
    let q = codifica(texto, "");
    match forja {
        Forja::GitLab => format!("{}/projects?search={q}&order_by=star_count&sort=desc&per_page=8", forja.api()),
        Forja::Codeberg => format!("{}/repos/search?q={q}&limit=8", forja.api()),
    }
}

pub fn url_ficha(forja: Forja, ruta: &str) -> String {
    match forja {
        Forja::GitLab => format!("{}/projects/{}", forja.api(), codifica(ruta, "")),
        Forja::Codeberg => format!("{}/repos/{ruta}", forja.api()),
    }
}

pub fn url_fichero(forja: Forja, ruta: &str, archivo: &str, rama: &str) -> String {
    match forja {
        Forja::GitLab => format!(
            "{}/projects/{}/repository/files/{}/raw?ref={rama}",
            forja.api(),
            codifica(ruta, ""),
            codifica(archivo, "")
        ),
        Forja::Codeberg => format!("https://codeberg.org/{ruta}/raw/branch/{rama}/{archivo}"),
    }
}

fn linea_log(ahora: &str, linea: &str) -> String {
    format!("{ahora} {linea}\n")
}

fn anota(linea: &str) {
    let ruta = std::env::var("FORJAS_LOG").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("_trabajo/forjas.log"));
    if let Some(dir) = ruta.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&ruta) {
        use std::io::Write;
        let ahora = chrono::Utc::now().to_rfc3339();
        let _ = f.write_all(linea_log(&ahora, linea).as_bytes());
    }
}

fn como_json(cuerpo: &[u8], tipo: &str) -> Option<Json> {
    if !tipo.contains("json") {
        return None;
    }
    Json::parse(&String::from_utf8_lossy(cuerpo))
}

pub fn resumen_busqueda(forja: Forja, texto: &str, r: &Json) -> (Vec<String>, String) {
    let lista: Vec<&Json> = match r {
        Json::Arr(v) => v.iter().collect(),
        Json::Obj(_) => match r.get("data") {
            Some(Json::Arr(v)) => v.iter().collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    let mut lineas = vec![format!("  {} · búsqueda «{texto}»: {} resultados", forja.nombre(), lista.len())];
    for x in lista.iter().take(8) {
        let nombre = x
            .get("path_with_namespace")
            .or_else(|| x.get("full_name"))
            .and_then(Json::as_str)
            .unwrap_or("?");
        let estrellas = x
            .get("star_count")
            .or_else(|| x.get("stars_count"))
            .and_then(Json::as_i64)
            .map(|n| n.to_string())
            .unwrap_or_else(|| "?".into());
        lineas.push(format!("    {nombre} · ★{estrellas}"));
    }
    (lineas, format!("buscar forja={} texto={texto:?} resultados={}", forja.nombre(), lista.len()))
}

pub fn resumen_ficha(forja: Forja, ruta: &str, d: &Json) -> (String, String) {
    let (estrellas, licencia, ultimo) = match forja {
        Forja::GitLab => (
            d.get("star_count").and_then(Json::as_i64).map(|n| n.to_string()).unwrap_or_else(|| "?".into()),
            d.get("license").and_then(|l| l.get("name")).and_then(Json::as_str).unwrap_or("").to_string(),
            d.get("last_activity_at").and_then(Json::as_str).unwrap_or("").to_string(),
        ),
        Forja::Codeberg => (
            d.get("stars_count").and_then(Json::as_i64).map(|n| n.to_string()).unwrap_or_else(|| "?".into()),
            d.get("license").and_then(Json::as_str).unwrap_or("").to_string(),
            d.get("updated_at").and_then(Json::as_str).unwrap_or("").to_string(),
        ),
    };
    let fecha: String = ultimo.chars().take(10).collect();
    let resumen = format!(
        "  {} · {ruta} · ★{estrellas} · licencia {} · último {fecha}",
        forja.nombre(),
        if licencia.is_empty() { "sin declarar" } else { &licencia }
    );
    (resumen, format!("ficha forja={} ruta={ruta} estrellas={estrellas} licencia={}", forja.nombre(), if licencia.is_empty() { "None" } else { &licencia }))
}

pub fn resumen_fichero(forja: Forja, ruta: &str, archivo: &str, rama: &str, datos: &[u8]) -> (String, String) {
    let huella = sha256(datos);
    let corto: String = huella.chars().take(16).collect();
    (
        format!("  {} · {ruta}/{archivo} ({rama}) · {} bytes · sha256 {corto}…", forja.nombre(), datos.len()),
        format!("fichero forja={} ruta={ruta} archivo={archivo} bytes={} sha256={huella}", forja.nombre(), datos.len()),
    )
}

fn nombre_rama(tr: &dyn Transporte, forja: Forja, ruta: &str) -> String {
    let url = url_ficha(forja, ruta);
    let Ok((cuerpo, tipo)) = tr.get(&url, forja) else { return "main".into() };
    como_json(&cuerpo, &tipo)
        .and_then(|j| j.get("default_branch").and_then(Json::as_str).map(str::to_string))
        .unwrap_or_else(|| "main".into())
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut forja: Option<Forja> = None;
    let mut buscar: Option<String> = None;
    let mut ficha: Option<String> = None;
    let mut fichero: Option<(String, String)> = None;
    let mut rama = String::new();
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--forja" => {
                forja = match argv.next().as_deref() {
                    Some("gitlab") => Some(Forja::GitLab),
                    Some("codeberg") => Some(Forja::Codeberg),
                    _ => None,
                }
            }
            "--buscar" => buscar = argv.next(),
            "--ficha" => ficha = argv.next(),
            "--fichero" => {
                let r = argv.next();
                let f = argv.next();
                fichero = r.zip(f);
            }
            "--rama" => rama = argv.next().unwrap_or_default(),
            _ => {}
        }
    }
    let Some(forja) = forja else {
        println!("uso: consultar_forja --forja gitlab|codeberg (--buscar T | --ficha RUTA | --fichero OWNER/REPO RUTA) [--rama R]");
        return ExitCode::from(2);
    };
    let tr = ClienteHttp;
    let codigo = if let Some(texto) = buscar {
        let url = url_busqueda(forja, &texto);
        match tr.get(&url, forja) {
            Ok((cuerpo, tipo)) => match como_json(&cuerpo, &tipo) {
                Some(j) => {
                    let (lineas, log) = resumen_busqueda(forja, &texto, &j);
                    for l in lineas {
                        println!("{l}");
                    }
                    anota(&log);
                    0
                }
                None => {
                    println!("  {}: la respuesta no es JSON ({} bytes); se declara y no se inventa", forja.nombre(), cuerpo.len());
                    anota(&format!("buscar forja={} texto={texto:?} resultado=no-json", forja.nombre()));
                    1
                }
            },
            Err(FalloHttp::Codigo(c)) => {
                println!("  {}: HTTP {c} · no medido (límite o error de la forja); no se inventa", forja.nombre());
                anota(&format!("error forja={} url={url} codigo={c}", forja.nombre()));
                2
            }
            Err(FalloHttp::Otro(e)) => {
                println!("  {}: {e}", forja.nombre());
                2
            }
        }
    } else if let Some(ruta) = ficha {
        let url = url_ficha(forja, &ruta);
        match tr.get(&url, forja) {
            Ok((cuerpo, tipo)) => match como_json(&cuerpo, &tipo) {
                Some(j) => {
                    let (resumen, log) = resumen_ficha(forja, &ruta, &j);
                    println!("{resumen}");
                    anota(&log);
                    0
                }
                None => {
                    println!("  {}: la ficha no es JSON; no se inventa", forja.nombre());
                    1
                }
            },
            Err(FalloHttp::Codigo(c)) => {
                println!("  {}: HTTP {c} · no medido; no se inventa", forja.nombre());
                anota(&format!("error forja={} url={url} codigo={c}", forja.nombre()));
                2
            }
            Err(FalloHttp::Otro(e)) => {
                println!("  {}: {e}", forja.nombre());
                2
            }
        }
    } else if let Some((ruta, archivo)) = fichero {
        let rama = if rama.is_empty() { nombre_rama(&tr, forja, &ruta) } else { rama };
        let url = url_fichero(forja, &ruta, &archivo, &rama);
        match tr.get(&url, forja) {
            Ok((cuerpo, tipo)) => {
                if tipo.contains("json") && Json::parse(&String::from_utf8_lossy(&cuerpo)).is_some() {
                    println!("  no se pudo leer el fichero (respuesta JSON): {}", String::from_utf8_lossy(&cuerpo).chars().take(120).collect::<String>());
                    1
                } else {
                    let (resumen, log) = resumen_fichero(forja, &ruta, &archivo, &rama, &cuerpo);
                    println!("{resumen}");
                    anota(&log);
                    0
                }
            }
            Err(FalloHttp::Codigo(c)) => {
                println!("  {}: HTTP {c} · no medido; no se inventa", forja.nombre());
                2
            }
            Err(FalloHttp::Otro(e)) => {
                println!("  {}: {e}", forja.nombre());
                2
            }
        }
    } else {
        println!("usa --buscar, --ficha o --fichero");
        2
    };
    ExitCode::from(codigo as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_urls_se_codifican_como_python() {
        assert_eq!(codifica("forgejo/forgejo", ""), "forgejo%2Fforgejo");
        assert_eq!(codifica("README.md", ""), "README.md");
        assert_eq!(codifica("a b", ""), "a%20b");
        let u = url_busqueda(Forja::GitLab, "antigem");
        assert!(u.contains("search=antigem") && u.contains("per_page=8"), "{u}");
        let u = url_busqueda(Forja::Codeberg, "antigem");
        assert!(u.contains("limit=8"), "{u}");
    }

    #[test]
    fn la_ficha_lee_las_estrellas_y_la_licencia() {
        let gl = Json::parse(r#"{"star_count": 42, "license": {"name": "MIT"}, "last_activity_at": "2026-12-17T10:00:00Z"}"#).unwrap();
        let (resumen, log) = resumen_ficha(Forja::GitLab, "a/b", &gl);
        assert!(resumen.contains("★42") && resumen.contains("MIT") && resumen.contains("2026-12-17"), "{resumen}");
        assert!(log.contains("estrellas=42"), "{log}");
        let cb = Json::parse(r#"{"stars_count": 7, "license": "GPL-3.0", "updated_at": "2026-12-16T00:00:00Z"}"#).unwrap();
        let (resumen, _) = resumen_ficha(Forja::Codeberg, "c/d", &cb);
        assert!(resumen.contains("★7") && resumen.contains("GPL-3.0"), "{resumen}");
    }

    #[test]
    fn la_busqueda_lista_los_repos() {
        let gl = Json::parse(r#"[{"path_with_namespace": "x/y", "star_count": 5}, {"path_with_namespace": "z/w", "star_count": 1}]"#).unwrap();
        let (lineas, log) = resumen_busqueda(Forja::GitLab, "test", &gl);
        assert!(lineas[0].contains("2 resultados"), "{lineas:?}");
        assert!(lineas.iter().any(|l| l.contains("x/y · ★5")), "{lineas:?}");
        assert!(log.contains("resultados=2"), "{log}");
        // Codeberg envuelve la lista en «data»
        let cb = Json::parse(r#"{"data": [{"full_name": "a/b", "stars_count": 9}]}"#).unwrap();
        let (lineas, _) = resumen_busqueda(Forja::Codeberg, "t", &cb);
        assert!(lineas.iter().any(|l| l.contains("a/b · ★9")), "{lineas:?}");
    }

    #[test]
    fn el_fichero_se_mide_con_sha256() {
        let (resumen, log) = resumen_fichero(Forja::Codeberg, "a/b", "README.md", "main", b"hola");
        assert!(resumen.contains("4 bytes"), "{resumen}");
        assert!(log.contains(&sha256(b"hola")), "{log}");
    }

    #[test]
    fn el_log_lleva_fecha_y_linea() {
        let l = linea_log("2026-12-18T10:00:00Z", "buscar forja=gitlab");
        assert!(l.starts_with("2026-12-18T10:00:00Z "));
        assert!(l.ends_with('\n'));
    }
}

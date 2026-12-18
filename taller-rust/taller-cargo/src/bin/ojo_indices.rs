//! ojo_indices.rs · rastreo amplio y acotado de los índices de FMHY y sus derivados.
//!
//! Qué hace:
//!   1. Toma las semillas de la sección «► Indexes» del wiki local (edit/docs/misc.md).
//!   2. Las rastrea a profundidad limitada (por defecto 2), con un tope total de URLs.
//!   3. Clasifica cada enlace por fuente (github, gitlab, codeberg, f-droid, appteka, fmhy, otro).
//!   4. Mide cada URL (HEAD y, si falla, GET) y guarda el estado en JSONL reanudable.
//!   5. Escribe `_informes/indices-<fecha>.json` con vivos/muertos por fuente.
//!
//! Qué NO hace: no descarga contenido, no instala nada y no escribe fuera de `_informes/`.
//! Reanudable: si se corta, al relanzarlo continúa desde el último enlace guardado.
//!
//! Uso: ojo_indices [CARPETA] [--profundidad N] [--tope N] [--wiki RUTA] [--estado RUTA] [--informe RUTA]

#[path = "../../../comun.rs"]
mod comun;

use comun::Json;
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

const PROFUNDIDAD_DEFECTO: usize = 2;
const TOPE_DEFECTO: usize = 1500;
const USER_AGENT: &str = "Mozilla/5.0 (Marea; buscador de indices)";

fn wiki_path() -> PathBuf {
    let raiz = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    raiz.join("edit/docs/misc.md")
}

fn estado_path() -> PathBuf {
    let raiz = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    raiz.join("_informes/ojo-indices.jsonl")
}

fn informe_path() -> PathBuf {
    let raiz = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    raiz.join(format!("_informes/indices-{}.json", chrono::Local::now().date_naive()))
}

/// URLs dentro de la sección «► Indexes» del wiki.
fn semillas(wiki: &Path) -> Vec<String> {
    let Ok(texto) = fs::read_to_string(wiki) else { return Vec::new() };
    let m = regex::Regex::new(r"(?sm)^# ► Indexes(.*?)^# ►").unwrap();
    let bloque = m.captures(&texto).and_then(|c| c.get(1)).map(|m| m.as_str()).unwrap_or(&texto);
    regex::Regex::new(r"\((https?://[^)\s]+)\)").unwrap()
        .captures_iter(bloque)
        .map(|c| c.get(1).unwrap().as_str().to_string())
        .collect()
}

/// Clasificación por fuente conocida.
fn fuente(url: &str) -> &'static str {
    if url.contains("github.com") { "github" }
    else if url.contains("gitlab.com") { "gitlab" }
    else if url.contains("codeberg.org") { "codeberg" }
    else if url.contains("f-droid.org") { "f-droid" }
    else if url.contains("appteka.store") { "appteka" }
    else if url.contains("fmhy.net") { "fmhy" }
    else { "otro" }
}

fn medir(url: &str) -> (String, String, Vec<u8>) {
    for metodo in ["HEAD", "GET"] {
        let r = if metodo == "HEAD" {
            ureq::head(url).header("User-Agent", USER_AGENT).call()
        } else {
            ureq::get(url).header("User-Agent", USER_AGENT).call()
        };
        match r {
            Ok(resp) => {
                let codigo = resp.status().as_u16().to_string();
                let tipo = resp.headers().get("content-type").map(|h| h.to_str().unwrap_or("")).unwrap_or("").to_string();
                if metodo == "HEAD" {
                    return (codigo, tipo, Vec::new());
                }
                let cuerpo = resp.into_body().read_to_vec().unwrap_or_default();
                return (codigo, tipo, cuerpo);
            }
            Err(ureq::Error::StatusCode(c)) => {
                if metodo == "HEAD" && c >= 400 { continue; }
                return (c.to_string(), String::new(), Vec::new());
            }
            Err(_) => return ("error".into(), String::new(), Vec::new()),
        }
    }
    ("error".into(), String::new(), Vec::new())
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let mut profundidad = PROFUNDIDAD_DEFECTO;
    let mut tope = TOPE_DEFECTO;
    let mut wiki = wiki_path();
    let mut estado = estado_path();
    let mut informe = informe_path();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--profundidad" => profundidad = args.next().and_then(|v| v.parse().ok()).unwrap_or(PROFUNDIDAD_DEFECTO),
            "--tope" => tope = args.next().and_then(|v| v.parse().ok()).unwrap_or(TOPE_DEFECTO),
            "--wiki" => wiki = PathBuf::from(args.next().unwrap_or_default()),
            "--estado" => estado = PathBuf::from(args.next().unwrap_or_default()),
            "--informe" => informe = PathBuf::from(args.next().unwrap_or_default()),
            "-h" | "--ayuda" => {
                println!("uso: ojo_indices [--profundidad N] [--tope N] [--wiki RUTA] [--estado RUTA] [--informe RUTA]");
                return ExitCode::from(0);
            }
            otro => {
                println!("opción desconocida: {otro}");
                return ExitCode::from(2);
            }
        }
    }
    if let Some(dir) = estado.parent() { let _ = fs::create_dir_all(dir); }
    if let Some(dir) = informe.parent() { let _ = fs::create_dir_all(dir); }

    // Reanudación: cargar ya vistos
    let mut ya_vistos: HashSet<String> = HashSet::new();
    if estado.exists() {
        for linea in fs::read_to_string(&estado).unwrap_or_default().lines() {
            if let Some(v) = Json::parse(linea) {
                if let Some(u) = v.get("url").and_then(Json::as_str) {
                    ya_vistos.insert(u.to_string());
                }
            }
        }
    }

    let semillas = semillas(&wiki);
    let mut cola: VecDeque<(String, usize)> = semillas.into_iter().map(|u| (u, 0)).collect();
    let mut vistos: HashSet<String> = ya_vistos.clone();
    let mut vistos_ahora = 0;

    let estado_f = estado.clone();
    let mut estado_fh = fs::OpenOptions::new().create(true).append(true).open(&estado_f).unwrap();
    use std::io::Write;

    while let Some((url, prof)) = cola.pop_front() {
        if vistos_ahora >= tope || !url.starts_with("http") { break; }
        if vistos.contains(&url) { continue; }
        vistos.insert(url.clone());
        let (codigo, tipo, cuerpo) = medir(&url);
        let registro = Json::obj(vec![
            ("url", Json::str(url.clone())),
            ("prof", Json::int(prof as i64)),
            ("fuente", Json::str(fuente(&url))),
            ("codigo", Json::str(codigo.clone())),
            ("tipo", Json::str(&tipo)),
            ("hora", Json::str(chrono::Local::now().to_rfc3339())),
        ]);
        writeln!(estado_fh, "{}", registro.to_pretty()).unwrap();
        estado_fh.flush().unwrap();
        let etiqueta = if codigo == "200" { "OK".to_string() } else { format!("[{}]", codigo) };
        print!("{} {}", etiqueta, &url[..100.min(url.len())]);
        println!();
        if prof < profundidad && tipo.contains("html") {
            let texto = String::from_utf8_lossy(&cuerpo);
            for enlace in regex::Regex::new(r#"href=["'](https?://[^"']+)["']"#).unwrap().captures_iter(&texto).map(|c| c.get(1).unwrap().as_str().to_string()) {
                if !vistos.contains(&enlace) {
                    cola.push_back((enlace, prof + 1));
                }
            }
        }
        sleep(Duration::from_millis(250));
        vistos_ahora += 1;
        if vistos_ahora % 50 == 0 { estado_fh.flush().unwrap(); }
    }
    estado_fh.flush().unwrap();

    // Informe final
    let mut por_fuente: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new(); // total, vivos, muertos
    if estado.exists() {
        for linea in fs::read_to_string(&estado).unwrap_or_default().lines() {
            if let Some(v) = Json::parse(linea) {
                let f = v.get("fuente").and_then(Json::as_str).unwrap_or("otro");
                let c = v.get("codigo").and_then(Json::as_str).unwrap_or("error");
                let e = por_fuente.entry(f.to_string()).or_insert((0, 0, 0));
                e.0 += 1;
                if c == "200" { e.1 += 1; }
                else if c != "error" { e.2 += 1; }
            }
        }
    }
    let informe_doc = Json::obj(vec![
        ("fecha", Json::str(chrono::Local::now().date_naive().to_string())),
        ("por_fuente", Json::Obj(
            por_fuente.into_iter().map(|(k, (t, v, m))| (k, Json::obj(vec![
                ("total", Json::int(t as i64)),
                ("vivos", Json::int(v as i64)),
                ("muertos", Json::int(m as i64)),
            ]))).collect()
        )),
        ("total", Json::int(vistos.len() as i64)),
    ]);
    if let Some(dir) = informe.parent() { let _ = fs::create_dir_all(dir); }
    fs::write(&informe, informe_doc.to_pretty()).unwrap();
    println!("INFORME: {}", informe.display());
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semillas_extrae_solo_del_bloque_correcto() {
        let tmp = std::env::temp_dir().join(format!("ojo-test-{}", std::process::id()));
        fs::create_dir_all(&tmp).unwrap();
        let wiki = tmp.join("misc.md");
        fs::write(&wiki, "# ► Indexes\n\n- (https://a.org)\n- (https://b.org)\n\n# ► Otros\n\n- (https://c.org)\n").unwrap();
        let s = semillas(&wiki);
        assert_eq!(s, vec!["https://a.org", "https://b.org"]);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn fuente_clasifica_conocidas() {
        assert_eq!(fuente("https://github.com/a/b"), "github");
        assert_eq!(fuente("https://gitlab.com/a/b"), "gitlab");
        assert_eq!(fuente("https://codeberg.org/a/b"), "codeberg");
        assert_eq!(fuente("https://f-droid.org/a"), "f-droid");
        assert_eq!(fuente("https://appteka.store/a"), "appteka");
        assert_eq!(fuente("https://fmhy.net/a"), "fmhy");
        assert_eq!(fuente("https://otro.org/a"), "otro");
    }

    #[test]
    fn jsonl_se_reanuda_sin_duplicados() {
        let tmp = std::env::temp_dir().join(format!("ojo-test-{}", std::process::id()));
        fs::create_dir_all(&tmp).unwrap();
        let estado = tmp.join("estado.jsonl");
        fs::write(&estado, "{\"url\": \"https://a.org\", \"prof\": 0}\n{\"url\": \"https://b.org\", \"prof\": 1}\n").unwrap();
        let mut ya = HashSet::new();
        for linea in fs::read_to_string(&estado).unwrap().lines() {
            if let Some(v) = Json::parse(linea) {
                if let Some(u) = v.get("url").and_then(Json::as_str) { ya.insert(u.to_string()); }
            }
        }
        assert!(ya.contains("https://a.org") && ya.contains("https://b.org") && ya.len() == 2);
        let _ = fs::remove_dir_all(&tmp);
    }
}
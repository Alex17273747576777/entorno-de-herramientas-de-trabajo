//! empujar_carpeta.rs · sube una carpeta local a un repositorio por la API de git, con lectura de vuelta.
//!
//! Qué hace : crea commits con el contenido de una carpeta local, bajo una ruta del
//!            repositorio (en lotes si se pide), y actualiza la rama. Después LEE DE
//!            VUELTA y compara tamaños (regla B1: no se declara subido nada que no se lea).
//!            Con --podar retira del remoto, SOLO bajo --destino, lo que ya no está en local.
//! Qué no hace: no toca el original del ZIP ni imprime el token; no poda la raíz del
//!            repositorio (sería borrarlo todo).
//!
//! Uso: empujar_carpeta --repo OWNER/REPO --carpeta RUTA [--destino sub/dir]
//!                      [--mensaje "..."] [--lote N] [--podar]
//!
//! Deuda declarada: el cliente de API se repite en varios binarios de taller-cargo;
//! consolidarlo en `src/lib.rs` es la siguiente refactorización estructural.

#[path = "../../../comun.rs"]
mod comun;

use comun::Json;
#[cfg(test)]
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

pub const EXCLUIR: [&str; 3] = ["__pycache__", ".git", ".pytest_cache"];

#[derive(Debug, Clone, PartialEq)]
pub enum FalloApi {
    Codigo(u16),
    Otro(String),
}

pub trait Api {
    fn pide(&self, metodo: &str, ruta: &str, datos: Option<&Json>) -> Result<Json, FalloApi>;
}

pub struct ClienteApi {
    pub repo: String,
    pub token: String,
}

impl Api for ClienteApi {
    fn pide(&self, metodo: &str, ruta: &str, datos: Option<&Json>) -> Result<Json, FalloApi> {
        let url = format!("https://api.github.com/repos/{}/{}", self.repo, ruta);
        let autorizacion = format!("Bearer {}", self.token);
        let r = match metodo {
            "POST" | "PATCH" => {
                let req = if metodo == "POST" { ureq::post(&url) } else { ureq::patch(&url) };
                let req = req
                    .header("Authorization", &autorizacion)
                    .header("Accept", "application/vnd.github+json")
                    .header("User-Agent", "Marea-AntiGem");
                match datos {
                    Some(d) => req.header("Content-Type", "application/json").send(d.to_pretty()),
                    None => req.send_empty(),
                }
            }
            _ => ureq::get(&url)
                .header("Authorization", &autorizacion)
                .header("Accept", "application/vnd.github+json")
                .header("User-Agent", "Marea-AntiGem")
                .call(),
        };
        match r {
            Ok(mut resp) => {
                let t = resp.body_mut().read_to_string().map_err(|e| FalloApi::Otro(e.to_string()))?;
                Json::parse(&t).ok_or(FalloApi::Otro("JSON inválido".into()))
            }
            Err(ureq::Error::StatusCode(c)) => Err(FalloApi::Codigo(c)),
            Err(e) => Err(FalloApi::Otro(e.to_string())),
        }
    }
}

/// Solo ficheros de texto legibles y no excluidos, ordenados.
pub fn ficheros(carpeta: &Path) -> Vec<PathBuf> {
    fn recorre(dir: &Path, salida: &mut Vec<PathBuf>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                if !EXCLUIR.contains(&p.file_name().unwrap_or_default().to_string_lossy().as_ref()) {
                    recorre(&p, salida);
                }
            } else if p.is_file() {
                let ext = p.extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_default();
                if ext != "pyc" && ext != "log" {
                    salida.push(p);
                }
            }
        }
    }
    let mut v = Vec::new();
    recorre(carpeta, &mut v);
    v.sort();
    v
}

fn texto(v: &Json, ruta: &[&str]) -> Option<String> {
    let mut actual = v;
    for r in ruta {
        actual = actual.get(r)?;
    }
    actual.as_str().map(str::to_string)
}

fn rama(api: &dyn Api) -> Result<Json, FalloApi> {
    api.pide("GET", "git/ref/heads/main", None).or_else(|_| api.pide("GET", "git/ref/heads/master", None))
}

fn una_vez(
    api: &dyn Api,
    carpeta: &Path,
    destino: &str,
    mensaje: &str,
    lote: usize,
    podar: bool,
) -> Result<String, String> {
    let lista = ficheros(carpeta);
    let tam = if lote > 0 { lote } else { lista.len() };
    if lista.is_empty() || tam == 0 {
        return Err("no hay ficheros que subir".into());
    }
    let mut hechas: Vec<String> = Vec::new();
    let mut ultimo = String::new();
    for (i, trozo) in lista.chunks(tam).enumerate() {
        let r = rama(api).map_err(|e| format!("{e:?}"))?;
        let base_sha = texto(&r, &["object", "sha"]).ok_or("la referencia no trae sha")?;
        let rama_nombre = texto(&r, &["ref"]).and_then(|s| s.rsplit("heads/").next().map(str::to_string)).unwrap_or_else(|| "main".into());
        let commit_base = api.pide("GET", &format!("git/commits/{base_sha}"), None).map_err(|e| format!("{e:?}"))?;
        let base_tree = texto(&commit_base, &["tree", "sha"]).ok_or("el commit base no trae árbol")?;
        let mut entradas = Vec::new();
        for f in trozo {
            let contenido = fs::read_to_string(f).map_err(|e| format!("no se pudo leer {}: {e}", f.display()))?;
            let blob = api
                .pide("POST", "git/blobs", Some(&Json::obj(vec![("content", Json::str(contenido)), ("encoding", Json::str("utf-8"))])))
                .map_err(|e| format!("{e:?}"))?;
            let sha = texto(&blob, &["sha"]).ok_or("el blob no trae sha")?;
            let rel = f.strip_prefix(carpeta).unwrap_or(f).to_string_lossy().to_string();
            let ruta = if destino.trim_matches('/').is_empty() { rel } else { format!("{}/{}", destino.trim_matches('/'), rel) };
            println!("  blob {ruta}");
            entradas.push((
                ruta.clone(),
                Json::obj(vec![
                    ("path", Json::str(ruta.clone())),
                    ("mode", Json::str(if f.extension().map(|x| x == "sh").unwrap_or(false) || f.file_name().map(|n| n.to_string_lossy().ends_with(".py")).unwrap_or(false) { "100755" } else { "100644" })),
                    ("type", Json::str("blob")),
                    ("sha", Json::str(sha)),
                ]),
            ));
        }
        let rutas: Vec<String> = entradas.iter().map(|(r, _)| r.clone()).collect();
        let arbol = api
            .pide(
                "POST",
                "git/trees",
                Some(&Json::obj(vec![
                    ("base_tree", Json::str(base_tree)),
                    ("tree", Json::Arr(entradas.into_iter().map(|(_, e)| e).collect())),
                ])),
            )
            .map_err(|e| format!("{e:?}"))?;
        let arbol_sha = texto(&arbol, &["sha"]).ok_or("el árbol no trae sha")?;
        let mensaje_lote = if i == 0 { mensaje.to_string() } else { format!("{mensaje} ({}/{})", i * tam + trozo.len(), lista.len()) };
        let commit = api
            .pide(
                "POST",
                "git/commits",
                Some(&Json::obj(vec![
                    ("message", Json::str(mensaje_lote)),
                    ("tree", Json::str(arbol_sha)),
                    ("parents", Json::Arr(vec![Json::str(base_sha)])),
                ])),
            )
            .map_err(|e| format!("{e:?}"))?;
        let commit_sha = texto(&commit, &["sha"]).ok_or("el commit no trae sha")?;
        api.pide(
            "PATCH",
            &format!("git/refs/heads/{rama_nombre}"),
            Some(&Json::obj(vec![("sha", Json::str(commit_sha.clone())), ("force", Json::Bool(false))])),
        )
        .map_err(|e| format!("{e:?}"))?;
        println!("  lote {}: {} ficheros · commit {}", i + 1, rutas.len(), commit_sha.chars().take(8).collect::<String>());
        hechas.extend(rutas);
        ultimo = commit_sha;
    }
    // lectura de vuelta (B1)
    for ruta in &hechas {
        let remoto = api.pide("GET", &format!("contents/{ruta}"), None).map_err(|e| format!("{e:?}"))?;
        let tam_remoto = remoto.get("size").and_then(Json::as_i64).unwrap_or(-1);
        let rel = ruta.strip_prefix(destino.trim_matches('/')).unwrap_or(ruta).trim_start_matches('/');
        let local = fs::read(carpeta.join(rel)).map_err(|e| e.to_string())?;
        if tam_remoto != local.len() as i64 {
            return Err(format!("FALLO: {ruta} no coincide tras subir ({tam_remoto} B remoto vs {} B local)", local.len()));
        }
    }
    println!("LEÍDO DE VUELTA: {} ficheros OK · último commit {ultimo}", hechas.len());

    if podar {
        if destino.trim_matches('/').is_empty() {
            return Err("FALLO: --podar exige --destino (no se poda la raíz del repositorio)".into());
        }
        let r = rama(api).map_err(|e| format!("{e:?}"))?;
        let base_sha = texto(&r, &["object", "sha"]).ok_or("la referencia no trae sha")?;
        let rama_nombre = texto(&r, &["ref"]).and_then(|s| s.rsplit("heads/").next().map(str::to_string)).unwrap_or_else(|| "main".into());
        let commit_base = api.pide("GET", &format!("git/commits/{base_sha}"), None).map_err(|e| format!("{e:?}"))?;
        let base_tree = texto(&commit_base, &["tree", "sha"]).ok_or("sin árbol base")?;
        let arbol = api.pide("GET", &format!("git/trees/{base_tree}?recursive=1"), None).map_err(|e| format!("{e:?}"))?;
        let pref = format!("{}/", destino.trim_matches('/'));
        let locales: std::collections::BTreeSet<String> = lista
            .iter()
            .map(|f| format!("{pref}{}", f.strip_prefix(carpeta).unwrap_or(f).to_string_lossy()))
            .collect();
        let mut sobran = Vec::new();
        if let Some(Json::Arr(entradas)) = arbol.get("tree") {
            for e in entradas {
                if e.get("type").and_then(Json::as_str) != Some("blob") {
                    continue;
                }
                let p = e.get("path").and_then(Json::as_str).unwrap_or("");
                if p.starts_with(&pref) && !locales.contains(p) {
                    sobran.push(p.to_string());
                }
            }
        }
        if sobran.is_empty() {
            println!("PODA: nada que retirar (remoto y local coinciden bajo la ruta)");
        } else {
            let entradas: Vec<Json> = sobran
                .iter()
                .map(|p| Json::obj(vec![("path", Json::str(p.clone())), ("mode", Json::str("100644")), ("type", Json::str("blob")), ("sha", Json::Null)]))
                .collect();
            let arbol2 = api
                .pide("POST", "git/trees", Some(&Json::obj(vec![("base_tree", Json::str(base_tree)), ("tree", Json::Arr(entradas))])))
                .map_err(|e| format!("{e:?}"))?;
            let arbol2_sha = texto(&arbol2, &["sha"]).ok_or("sin sha")?;
            let c2 = api
                .pide(
                    "POST",
                    "git/commits",
                    Some(&Json::obj(vec![
                        ("message", Json::str(format!("poda: {} ficheros fuera de lugar en {pref}", sobran.len()))),
                        ("tree", Json::str(arbol2_sha)),
                        ("parents", Json::Arr(vec![Json::str(base_sha)])),
                    ])),
                )
                .map_err(|e| format!("{e:?}"))?;
            let c2_sha = texto(&c2, &["sha"]).ok_or("sin sha")?;
            api.pide(
                "PATCH",
                &format!("git/refs/heads/{rama_nombre}"),
                Some(&Json::obj(vec![("sha", Json::str(c2_sha.clone())), ("force", Json::Bool(false))])),
            )
            .map_err(|e| format!("{e:?}"))?;
            println!("PODA: {} ficheros retirados del remoto · commit {}", sobran.len(), c2_sha.chars().take(8).collect::<String>());
            for p in sobran.iter().take(10) {
                println!("  - {p}");
            }
        }
    }
    Ok(ultimo)
}

pub fn empujar(api: &dyn Api, carpeta: &Path, destino: &str, mensaje: &str, lote: usize, podar: bool) -> Result<String, String> {
    match una_vez(api, carpeta, destino, mensaje, lote, podar) {
        Err(e) if e.contains("422") => {
            println!("  aviso: 422 (la rama cambió mientras se preparaba); se reintenta una vez, sin forzar");
            una_vez(api, carpeta, destino, mensaje, lote, podar)
        }
        otro => otro,
    }
}

fn token() -> String {
    Command::new("gh")
        .args(["auth", "token"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut repo = String::new();
    let mut carpeta = String::new();
    let mut destino = String::new();
    let mut mensaje = "taller: herramientas verificadas del entorno local".to_string();
    let mut lote = 0usize;
    let mut podar = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--repo" => repo = argv.next().unwrap_or_default(),
            "--carpeta" => carpeta = argv.next().unwrap_or_default(),
            "--destino" => destino = argv.next().unwrap_or_default(),
            "--mensaje" => mensaje = argv.next().unwrap_or(mensaje),
            "--lote" => lote = argv.next().and_then(|v| v.parse().ok()).unwrap_or(0),
            "--podar" => podar = true,
            _ => {}
        }
    }
    if repo.is_empty() || carpeta.is_empty() {
        println!("uso: empujar_carpeta --repo OWNER/REPO --carpeta RUTA [--destino DIR] [--mensaje M] [--lote N] [--podar]");
        return ExitCode::from(2);
    }
    let tok = token();
    if tok.is_empty() {
        println!("no hay token: ejecuta gh auth login");
        return ExitCode::from(2);
    }
    let cliente = ClienteApi { repo, token: tok };
    match empujar(&cliente, Path::new(&carpeta), &destino, &mensaje, lote, podar) {
        Ok(_) => ExitCode::from(0),
        Err(e) => {
            println!("{e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
struct Mock {
    respuestas: RefCell<Vec<(String, String, Result<Json, FalloApi>)>>,
    llamadas: RefCell<Vec<String>>,
}

#[cfg(test)]
impl Api for Mock {
    fn pide(&self, metodo: &str, ruta: &str, _datos: Option<&Json>) -> Result<Json, FalloApi> {
        self.llamadas.borrow_mut().push(format!("{metodo} {ruta}"));
        let mut r = self.respuestas.borrow_mut();
        if r.is_empty() {
            return Err(FalloApi::Otro("sin respuesta preparada".into()));
        }
        let (m, ru, v) = r.remove(0);
        if m == metodo && ru == ruta { v } else { Err(FalloApi::Otro(format!("inesperada {metodo} {ruta} (esperaba {m} {ru})"))) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arbol(nombre: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        base
    }

    fn ref_y_commit() -> Vec<(String, String, Result<Json, FalloApi>)> {
        vec![
            ("GET".into(), "git/ref/heads/main".into(), Ok(Json::obj(vec![
                ("object", Json::obj(vec![("sha", Json::str("base1"))])),
                ("ref", Json::str("refs/heads/main")),
            ]))),
            ("GET".into(), "git/commits/base1".into(), Ok(Json::obj(vec![("tree", Json::obj(vec![("sha", Json::str("t0"))]))]))),
        ]
    }

    #[test]
    fn los_ficheros_excluyen_caches_y_binarios() {
        let base = arbol("ec-test");
        fs::write(base.join("a.txt"), "x").unwrap();
        fs::write(base.join("b.log"), "x").unwrap();
        fs::write(base.join("c.pyc"), "x").unwrap();
        fs::create_dir_all(base.join("__pycache__")).unwrap();
        fs::write(base.join("__pycache__/d.py"), "x").unwrap();
        let f = ficheros(&base);
        assert_eq!(f.len(), 1);
        assert!(f[0].ends_with("a.txt"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn el_lote_parte_en_varios_commits() {
        let base = arbol("ec-test2");
        for i in 0..3 {
            fs::write(base.join(format!("f{i}.txt")), "hola").unwrap();
        }
        let mut respuestas = Vec::new();
        // 2 lotes (2 + 1): cada uno repite ref, commit base, blob(s), árbol, commit, patch
        for n in [2, 1] {
            respuestas.extend(ref_y_commit());
            for _ in 0..n {
                respuestas.push(("POST".into(), "git/blobs".into(), Ok(Json::obj(vec![("sha", Json::str("b"))]))));
            }
            respuestas.push(("POST".into(), "git/trees".into(), Ok(Json::obj(vec![("sha", Json::str("t"))]))));
            respuestas.push(("POST".into(), "git/commits".into(), Ok(Json::obj(vec![("sha", Json::str("c"))]))));
            respuestas.push(("PATCH".into(), "git/refs/heads/main".into(), Ok(Json::obj(vec![]))));
        }
        for f in ["f0.txt", "f1.txt", "f2.txt"] {
            respuestas.push(("GET".into(), format!("contents/{f}"), Ok(Json::obj(vec![("size", Json::int(4))]))));
        }
        let mock = Mock { respuestas: RefCell::new(respuestas), llamadas: RefCell::new(Vec::new()) };
        let _ = empujar(&mock, &base, "", "m", 2, false).unwrap();
        let commits = mock.llamadas.borrow().iter().filter(|l| l.starts_with("POST git/commits")).count();
        assert_eq!(commits, 2, "3 ficheros con lote 2 = 2 commits");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn podar_la_raiz_se_rechaza() {
        let base = arbol("ec-test3");
        fs::write(base.join("a.txt"), "hola").unwrap();
        let mut respuestas = ref_y_commit();
        respuestas.push(("POST".into(), "git/blobs".into(), Ok(Json::obj(vec![("sha", Json::str("b"))]))));
        respuestas.push(("POST".into(), "git/trees".into(), Ok(Json::obj(vec![("sha", Json::str("t"))]))));
        respuestas.push(("POST".into(), "git/commits".into(), Ok(Json::obj(vec![("sha", Json::str("c"))]))));
        respuestas.push(("PATCH".into(), "git/refs/heads/main".into(), Ok(Json::obj(vec![]))));
        respuestas.push(("GET".into(), "contents/a.txt".into(), Ok(Json::obj(vec![("size", Json::int(4))]))));
        let mock = Mock { respuestas: RefCell::new(respuestas), llamadas: RefCell::new(Vec::new()) };
        let e = empujar(&mock, &base, "", "m", 0, true).unwrap_err();
        assert!(e.contains("--podar exige --destino"), "{e}");
        let _ = fs::remove_dir_all(&base);
    }
}
//! comparar.rs · compara una carpeta local con su carpeta en el repositorio remoto, y sincroniza.
//!
//! Qué hace:
//!   · Descarga el árbol remoto (API de git, solo lectura) y calcula el sha de blob de cada
//!     fichero local igual que git (sha1 de "blob <n>\0" + datos): la comparación es exacta,
//!     no por tamaño.
//!   · Informa en detalle por fichero: = igual · M modificado · A solo local · D solo remoto.
//!   · --sincronizar subir : empuja los A/M con empujar_por_api (un solo commit).
//!   · --sincronizar bajar : trae los D (y los M solo con --forzar, porque pisarían trabajo local).
//!   · --todos : lo hace para cada repo de repos.txt que tenga carpeta local.
//!
//! Qué no hace: no borra ficheros remotos jamás; no pisa cambios locales sin --forzar;
//! no imprime el token.
//!
//! Uso: comparar --repo OWNER/REPO --carpeta DIR [--destino SUB] [--detalle] [--json]
//!               [--sincronizar subir|bajar] [--forzar]

#[path = "../../../comun.rs"]
mod comun;

use comun::{sha1, Json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

pub const EXCLUIR: [&str; 4] = ["__pycache__", ".git", ".pytest_cache", ".sync"];
pub const SUFIJOS_FUERA: [&str; 2] = [".pyc", ".log"];

#[derive(Debug, Clone, PartialEq)]
pub enum FalloApi {
    Codigo(u16),
    Otro(String),
}

impl std::fmt::Display for FalloApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FalloApi::Codigo(c) => write!(f, "la API devolvió {c}"),
            FalloApi::Otro(e) => write!(f, "error de la API: {e}"),
        }
    }
}

pub trait ApiRemota {
    fn json(&self, ruta: &str) -> Result<Json, FalloApi>;
    fn crudo(&self, url: &str) -> Result<Vec<u8>, FalloApi>;
}

pub struct ClienteReal {
    pub repo: String,
    pub token: String,
}

impl ClienteReal {
    fn peticion(&self, url: &str, aceptar: &str) -> Result<Vec<u8>, FalloApi> {
        let mut resp = ureq::get(url)
            .header("Authorization", &format!("Bearer {}", self.token))
            .header("Accept", aceptar)
            .header("User-Agent", "Marea-AntiGem")
            .call()
            .map_err(|e| match e {
                ureq::Error::StatusCode(c) => FalloApi::Codigo(c),
                otro => FalloApi::Otro(otro.to_string()),
            })?;
        resp.body_mut().read_to_vec().map_err(|e| FalloApi::Otro(e.to_string()))
    }
}

impl ApiRemota for ClienteReal {
    fn json(&self, ruta: &str) -> Result<Json, FalloApi> {
        let url = format!("https://api.github.com/repos/{}/{}", self.repo, ruta);
        let datos = self.peticion(&url, "application/vnd.github+json")?;
        Json::parse(&String::from_utf8_lossy(&datos)).ok_or(FalloApi::Otro("JSON inválido".into()))
    }

    fn crudo(&self, url: &str) -> Result<Vec<u8>, FalloApi> {
        self.peticion(url, "application/vnd.github.raw")
    }
}

/// sha de blob de git: sha1("blob <n>\0" + datos).
pub fn sha_blob(datos: &[u8]) -> String {
    let mut v = format!("blob {}\0", datos.len()).into_bytes();
    v.extend_from_slice(datos);
    sha1(&v)
}

fn recorre(dir: &Path, salida: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            recorre(&p, salida);
        } else if p.is_file() {
            salida.push(p);
        }
    }
}

/// Reglas de un .gitignore: (patrón, es_negación), en orden.
pub fn reglas_ignore(texto: &str) -> Vec<(String, bool)> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| match l.strip_prefix('!') {
            Some(resto) => (resto.to_string(), true),
            None => (l.to_string(), false),
        })
        .collect()
}

/// Glob sencillo de gitignore: `*` no cruza `/`, `**` sí, `?` un carácter.
fn glob(patron: &str, texto: &str) -> bool {
    fn rec(p: &[char], t: &[char]) -> bool {
        if p.is_empty() {
            return t.is_empty();
        }
        match p[0] {
            '*' => {
                if p.get(1) == Some(&'*') {
                    (0..=t.len()).any(|i| rec(&p[2..], &t[i..]))
                } else {
                    for i in 0..=t.len() {
                        if t[..i].contains(&'/') {
                            break;
                        }
                        if rec(&p[1..], &t[i..]) {
                            return true;
                        }
                    }
                    false
                }
            }
            '?' => !t.is_empty() && t[0] != '/' && rec(&p[1..], &t[1..]),
            c => !t.is_empty() && t[0] == c && rec(&p[1..], &t[1..]),
        }
    }
    let p: Vec<char> = patron.chars().collect();
    let t: Vec<char> = texto.chars().collect();
    rec(&p, &t)
}

fn coincide(rel: &str, patron: &str) -> bool {
    let p = patron.trim_start_matches('/');
    let es_dir = p.ends_with('/');
    let p = p.trim_end_matches('/');
    if p.contains('/') {
        // anclado a la raíz: se compara con cada prefijo de la ruta
        let comps: Vec<&str> = rel.split('/').collect();
        (1..=comps.len()).any(|k| {
            let pref = comps[..k].join("/");
            glob(p, &pref) && (es_dir || k == comps.len())
        })
    } else {
        // sin barra: casa con cualquier componente de la ruta
        rel.split('/').any(|comp| glob(p, comp))
    }
}

/// ¿La ruta relativa queda fuera según las reglas? (la última regla que casa decide)
pub fn excluido(rel: &str, reglas: &[(String, bool)]) -> bool {
    let mut fuera = false;
    for (patron, negada) in reglas {
        if coincide(rel, patron) {
            fuera = !negada;
        }
    }
    fuera
}

/// Ficheros de la carpeta con su sha de blob, excluyendo cachés y lo que diga el .gitignore.
pub fn ficheros_locales(carpeta: &Path) -> BTreeMap<String, String> {
    ficheros_locales_con(carpeta, true)
}

pub fn ficheros_locales_con(carpeta: &Path, usar_ignore: bool) -> BTreeMap<String, String> {
    let reglas = if usar_ignore {
        fs::read_to_string(carpeta.join(".gitignore")).map(|t| reglas_ignore(&t)).unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut todos = Vec::new();
    recorre(carpeta, &mut todos);
    todos.sort();
    let mut salida = BTreeMap::new();
    for f in todos {
        if f.components().any(|c| EXCLUIR.contains(&c.as_os_str().to_string_lossy().as_ref())) {
            continue;
        }
        let ext = f.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
        if SUFIJOS_FUERA.contains(&ext.as_str()) {
            continue;
        }
        let rel = f.strip_prefix(carpeta).unwrap_or(&f).to_string_lossy().to_string();
        if excluido(&rel, &reglas) {
            continue;
        }
        let Ok(d) = fs::read(&f) else { continue };
        salida.insert(rel, sha_blob(&d));
    }
    salida
}

pub fn rama(api: &dyn ApiRemota) -> Result<String, FalloApi> {
    match api.json("git/ref/heads/main") {
        Ok(_) => Ok("main".into()),
        Err(_) => match api.json("git/ref/heads/master") {
            Ok(_) => Ok("master".into()),
            Err(e) => Err(e),
        },
    }
}

pub fn arbol_remoto(api: &dyn ApiRemota, rama: &str, destino: &str) -> Result<BTreeMap<String, String>, FalloApi> {
    let refj = api.json(&format!("git/ref/heads/{rama}"))?;
    let cabeza = refj
        .get("object")
        .and_then(|o| o.get("sha"))
        .and_then(Json::as_str)
        .ok_or_else(|| FalloApi::Otro("la referencia no trae sha".into()))?;
    let arbol = api.json(&format!("git/trees/{cabeza}?recursive=1"))?;
    let pref = destino.trim_matches('/');
    let mut salida = BTreeMap::new();
    if let Some(Json::Arr(entradas)) = arbol.get("tree") {
        for e in entradas {
            if e.get("type").and_then(Json::as_str) != Some("blob") {
                continue;
            }
            let ruta = e.get("path").and_then(Json::as_str).unwrap_or("");
            let mut r = ruta.to_string();
            if !pref.is_empty() {
                let p = format!("{pref}/");
                if !r.starts_with(&p) {
                    continue;
                }
                r = r[p.len()..].to_string();
            }
            if let Some(sha) = e.get("sha").and_then(Json::as_str) {
                salida.insert(r, sha.to_string());
            }
        }
    }
    Ok(salida)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Diferencia {
    pub iguales: Vec<String>,
    pub modificados: Vec<String>,
    pub anadidos: Vec<String>,
    pub borrados: Vec<String>,
}

impl Diferencia {
    pub fn hay_cambios(&self) -> bool {
        !(self.modificados.is_empty() && self.anadidos.is_empty() && self.borrados.is_empty())
    }
}

pub fn comparar(api: &dyn ApiRemota, carpeta: &Path, destino: &str) -> Result<(String, Diferencia), String> {
    comparar_con(api, carpeta, destino, true)
}

pub fn comparar_con(
    api: &dyn ApiRemota,
    carpeta: &Path,
    destino: &str,
    usar_ignore: bool,
) -> Result<(String, Diferencia), String> {
    let rama = rama(api).map_err(|e| e.to_string())?;
    let remoto = arbol_remoto(api, &rama, destino).map_err(|e| e.to_string())?;
    let local = ficheros_locales_con(carpeta, usar_ignore);
    let mut d = Diferencia::default();
    for (k, v) in &local {
        match remoto.get(k) {
            Some(r) if r == v => d.iguales.push(k.clone()),
            Some(_) => d.modificados.push(k.clone()),
            None => d.anadidos.push(k.clone()),
        }
    }
    for k in remoto.keys() {
        if !local.contains_key(k) {
            d.borrados.push(k.clone());
        }
    }
    Ok((rama, d))
}

pub fn imprime(repo: &str, d: &Diferencia, detalle: bool) {
    let estado = if d.hay_cambios() { "CON DIFERENCIAS" } else { "EN LÍNEA" };
    println!(
        "  {repo:44} = {:4}  M {:3}  A {:3}  D {:3}  → {estado}",
        d.iguales.len(),
        d.modificados.len(),
        d.anadidos.len(),
        d.borrados.len()
    );
    if detalle {
        for k in &d.modificados {
            println!("     M {k}");
        }
        for k in &d.anadidos {
            println!("     A {k}");
        }
        for k in &d.borrados {
            println!("     D {k}");
        }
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
    let mut repo: Option<String> = None;
    let mut carpeta: Option<PathBuf> = None;
    let mut destino = String::new();
    let mut todos = false;
    let mut detalle = false;
    let mut como_json = false;
    let mut sincronizar: Option<String> = None;
    let mut forzar = false;
    let mut owner = "Alex17273747576777".to_string();
    let mut sin_ignore = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--repo" => repo = argv.next(),
            "--carpeta" => carpeta = argv.next().map(PathBuf::from),
            "--destino" => destino = argv.next().unwrap_or_default(),
            "--owner" => owner = argv.next().unwrap_or(owner),
            "--todos" => todos = true,
            "--detalle" => detalle = true,
            "--json" => como_json = true,
            "--forzar" => forzar = true,
            "--sin-ignore" => sin_ignore = true,
            "--sincronizar" => sincronizar = argv.next(),
            _ => {}
        }
    }
    let tok = token();
    let trabajos: Vec<(String, PathBuf, String)> = if todos {
        fs::read_to_string("repos.txt")
            .unwrap_or_default()
            .split_whitespace()
            .filter(|l| Path::new(l).is_dir())
            .map(|l| (format!("{owner}/{l}"), PathBuf::from(l), String::new()))
            .collect()
    } else if let (Some(r), Some(c)) = (repo, carpeta) {
        vec![(r, c, destino)]
    } else {
        println!("usa --todos o --repo + --carpeta");
        return ExitCode::from(2);
    };
    let cliente = ClienteReal { repo: String::new(), token: tok };
    let mut resultados = Vec::new();
    for (r, c, dest) in trabajos {
        let api = ClienteReal { repo: r.clone(), token: cliente.token.clone() };
        let (rama, d) = match comparar_con(&api, &c, &dest, !sin_ignore) {
            Ok(x) => x,
            Err(e) => {
                println!("  {r}: {e}");
                continue;
            }
        };
        imprime(&r, &d, detalle);
        if sincronizar.as_deref() == Some("subir") && !(d.modificados.is_empty() && d.anadidos.is_empty()) {
            let empujador = std::env::current_exe().ok().map(|p| p.with_file_name("empujar_por_api")).unwrap_or_default();
            let mut cmd = Command::new(&empujador);
            let n = d.modificados.len() + d.anadidos.len();
            cmd.args(["--repo", &r, "--raiz"]).arg(&c).args(["--mensaje", &format!("taller: subida automática de {n} fichero(s) locales")]);
            if !dest.is_empty() {
                cmd.args(["--rama", &rama]);
            }
            cmd.args(&d.modificados).args(&d.anadidos);
            let salida = cmd.output();
            let texto = salida
                .map(|o| String::from_utf8_lossy(&o.stdout).lines().last().unwrap_or("").to_string())
                .unwrap_or_else(|_| "sin salida".into());
            println!("     {texto}");
            if !dest.is_empty() {
                println!("     aviso: --destino no se usa al subir (rutas relativas a la raíz)");
            }
        } else if sincronizar.as_deref() == Some("bajar") {
            if !d.modificados.is_empty() && !forzar {
                println!("     {} modificado(s) NO se bajan sin --forzar (pisarían trabajo local)", d.modificados.len());
            }
            let mut bajables = d.borrados.clone();
            if forzar {
                bajables.extend(d.modificados.clone());
            }
            for k in &bajables {
                let url = format!(
                    "https://api.github.com/repos/{r}/contents/{}{k}?ref={rama}",
                    if dest.is_empty() { String::new() } else { format!("{dest}/") }
                );
                if let Ok(bytes) = api.crudo(&url) {
                    let destino_local = c.join(k);
                    if let Some(dir) = destino_local.parent() {
                        let _ = fs::create_dir_all(dir);
                    }
                    let _ = fs::write(&destino_local, bytes);
                }
            }
            if !bajables.is_empty() {
                println!("     bajados {} fichero(s)", bajables.len());
            }
        }
        resultados.push((r, rama, d));
    }
    if como_json {
        let ruta = Path::new("_trabajo").join("comparacion.json");
        if let Some(dir) = ruta.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let doc = Json::Arr(
            resultados
                .iter()
                .map(|(r, rama, d)| {
                    Json::obj(vec![
                        ("repo", Json::str(r.clone())),
                        ("rama", Json::str(rama.clone())),
                        ("iguales", Json::Arr(d.iguales.iter().cloned().map(Json::str).collect())),
                        ("modificados", Json::Arr(d.modificados.iter().cloned().map(Json::str).collect())),
                        ("añadidos", Json::Arr(d.anadidos.iter().cloned().map(Json::str).collect())),
                        ("borrados", Json::Arr(d.borrados.iter().cloned().map(Json::str).collect())),
                    ])
                })
                .collect(),
        );
        if fs::write(&ruta, doc.to_pretty()).is_ok() {
            println!("  JSON: {}", ruta.display());
        }
    }
    ExitCode::from(0)
}

#[cfg(test)]
struct Mock {
    respuestas: std::cell::RefCell<Vec<(String, Result<Json, FalloApi>)>>,
}

#[cfg(test)]
impl ApiRemota for Mock {
    fn json(&self, ruta: &str) -> Result<Json, FalloApi> {
        let mut r = self.respuestas.borrow_mut();
        if r.is_empty() {
            return Err(FalloApi::Otro("sin respuesta preparada".into()));
        }
        let (esperada, v) = r.remove(0);
        if esperada == ruta { v } else { Err(FalloApi::Otro(format!("inesperada {ruta} (esperaba {esperada})"))) }
    }

    fn crudo(&self, _url: &str) -> Result<Vec<u8>, FalloApi> {
        Err(FalloApi::Otro("no usado en las pruebas".into()))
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

    #[test]
    fn el_blob_vacio_coincide_con_git() {
        // id de blob vacío de git, conocido
        assert_eq!(sha_blob(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
    }

    #[test]
    fn los_ficheros_locales_excluyen_cachés_y_logs() {
        let base = arbol("comparar-test");
        fs::write(base.join("a.txt"), "hola").unwrap();
        fs::write(base.join("b.log"), "log").unwrap();
        fs::write(base.join("c.pyc"), "x").unwrap();
        fs::create_dir_all(base.join("__pycache__")).unwrap();
        fs::write(base.join("__pycache__/d.py"), "x").unwrap();
        let f = ficheros_locales(&base);
        assert!(f.contains_key("a.txt"));
        assert!(!f.contains_key("b.log"));
        assert!(!f.contains_key("c.pyc"));
        assert!(!f.keys().any(|k| k.contains("__pycache__")));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn comparar_clasifica_igual_modificado_anadido_y_borrado() {
        let base = arbol("comparar-test2");
        fs::write(base.join("igual.txt"), "uno").unwrap();
        fs::write(base.join("cambia.txt"), "dos").unwrap();
        fs::write(base.join("solo-local.txt"), "tres").unwrap();
        let local = ficheros_locales(&base);
        let arbol_remoto = Json::obj(vec![(
            "tree",
            Json::Arr(vec![
                Json::obj(vec![("type", Json::str("blob")), ("path", Json::str("igual.txt")), ("sha", Json::str(local["igual.txt"].clone()))]),
                Json::obj(vec![("type", Json::str("blob")), ("path", Json::str("cambia.txt")), ("sha", Json::str("otro"))]),
                Json::obj(vec![("type", Json::str("blob")), ("path", Json::str("solo-remoto.txt")), ("sha", Json::str("zzz"))]),
                Json::obj(vec![("type", Json::str("tree")), ("path", Json::str("dir")), ("sha", Json::str("no-cuenta"))]),
            ]),
        )]);
        let mock = Mock {
            respuestas: std::cell::RefCell::new(vec![
                ("git/ref/heads/main".into(), Ok(Json::obj(vec![("object", Json::obj(vec![("sha", Json::str("abc"))]))]))),
                ("git/ref/heads/main".into(), Ok(Json::obj(vec![("object", Json::obj(vec![("sha", Json::str("abc"))]))]))),
                ("git/trees/abc?recursive=1".into(), Ok(arbol_remoto)),
            ]),
        };
        let (rama, d) = comparar(&mock, &base, "").unwrap();
        assert_eq!(rama, "main");
        assert_eq!(d.iguales, vec!["igual.txt".to_string()]);
        assert_eq!(d.modificados, vec!["cambia.txt".to_string()]);
        assert_eq!(d.anadidos, vec!["solo-local.txt".to_string()]);
        assert_eq!(d.borrados, vec!["solo-remoto.txt".to_string()]);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn el_gitignore_excluye_target_y_reincluye_lo_negado() {
        let base = arbol("comparar-ignore");
        fs::create_dir_all(base.join("target/debug")).unwrap();
        fs::write(base.join("target/debug/x.bin"), "binario").unwrap();
        fs::write(base.join("a.tmp"), "temporal").unwrap();
        fs::write(base.join("importante.tmp"), "se conserva").unwrap();
        fs::write(base.join(".gitignore"), "target/\n*.tmp\n!importante.tmp\n").unwrap();
        let f = ficheros_locales(&base);
        assert!(!f.keys().any(|k| k.starts_with("target/")), "{:?}", f.keys().collect::<Vec<_>>());
        assert!(!f.contains_key("a.tmp"));
        assert!(f.contains_key("importante.tmp"));
        assert!(f.contains_key(".gitignore"));
        let sin = ficheros_locales_con(&base, false);
        assert!(sin.keys().any(|k| k.starts_with("target/")));
        assert!(sin.contains_key("a.tmp"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn el_patron_anclado_casa_solo_su_ruta() {
        let reglas = reglas_ignore("taller-rust/taller-cargo/target/\n");
        assert!(excluido("taller-rust/taller-cargo/target/debug/x", &reglas));
        assert!(!excluido("taller-rust/otro/target/x", &reglas));
        assert!(!excluido("taller-rust/taller-cargo/src/lib.rs", &reglas));
    }

    #[test]
    fn el_arbol_remoto_quita_el_prefijo_destino() {
        let arbol_json = Json::obj(vec![(
            "tree",
            Json::Arr(vec![
                Json::obj(vec![("type", Json::str("blob")), ("path", Json::str("sub/a.txt")), ("sha", Json::str("1"))]),
                Json::obj(vec![("type", Json::str("blob")), ("path", Json::str("fuera.txt")), ("sha", Json::str("2"))]),
            ]),
        )]);
        let mock = Mock {
            respuestas: std::cell::RefCell::new(vec![
                ("git/ref/heads/main".into(), Ok(Json::obj(vec![("object", Json::obj(vec![("sha", Json::str("s"))]))]))),
                ("git/trees/s?recursive=1".into(), Ok(arbol_json)),
            ]),
        };
        let a = arbol_remoto(&mock, "main", "sub").unwrap();
        assert_eq!(a.len(), 1);
        assert_eq!(a["a.txt"], "1");
    }
}

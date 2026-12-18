//! empujar_por_api.rs · sube ficheros concretos a cualquier repositorio por la API de git.
//!
//! Qué hace : crea UN commit con los ficheros indicados (conservando el árbol remoto) y
//!            actualiza la rama. Después LEE DE VUELTA y compara tamaños (regla B1).
//!            Reintenta una vez si la rama cambió mientras se preparaba el commit (422),
//!            sin forzar nunca el ref.
//! Qué no hace: no borra nada del remoto, no imprime el token, no toca ficheros que no
//!            se le indican.
//!
//! Uso:
//!   empujar_por_api --repo OWNER/REPO --raiz CLON --mensaje "..." RUTA1 [RUTA2 ...]
//!   (las rutas son relativas a --raiz y se suben a la misma ruta del repositorio)

#[path = "../../../comun.rs"]
mod comun;

use comun::Json;
#[cfg(test)]
use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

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

#[derive(Debug, PartialEq)]
pub enum ErrorEmpuje {
    Api(FalloApi),
    Mensaje(String),
}

impl std::fmt::Display for ErrorEmpuje {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorEmpuje::Api(FalloApi::Codigo(c)) => write!(f, "la API devolvió {c}"),
            ErrorEmpuje::Api(FalloApi::Otro(e)) => write!(f, "error de la API: {e}"),
            ErrorEmpuje::Mensaje(m) => write!(f, "{m}"),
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

fn texto(v: &Json, ruta: &[&str]) -> Option<String> {
    let mut actual = v;
    for r in ruta {
        actual = actual.get(r)?;
    }
    actual.as_str().map(str::to_string)
}

fn intento(
    api: &dyn Api,
    raiz: &Path,
    ficheros: &[String],
    mensaje: &str,
    rama: Option<&str>,
) -> Result<String, ErrorEmpuje> {
    let (ref_json, rama_nombre) = match rama {
        Some(r) => (
            api.pide("GET", &format!("git/ref/heads/{r}"), None).map_err(ErrorEmpuje::Api)?,
            r.to_string(),
        ),
        None => match api.pide("GET", "git/ref/heads/main", None) {
            Ok(v) => (v, "main".to_string()),
            Err(_) => (
                api.pide("GET", "git/ref/heads/master", None).map_err(ErrorEmpuje::Api)?,
                "master".to_string(),
            ),
        },
    };
    let base = texto(&ref_json, &["object", "sha"])
        .ok_or_else(|| ErrorEmpuje::Mensaje("la referencia no trae sha".into()))?;
    let commit_base = api.pide("GET", &format!("git/commits/{base}"), None).map_err(ErrorEmpuje::Api)?;
    let base_tree = texto(&commit_base, &["tree", "sha"])
        .ok_or_else(|| ErrorEmpuje::Mensaje("el commit base no trae árbol".into()))?;

    let mut entradas = Vec::new();
    for f in ficheros {
        let local = raiz.join(f);
        if !local.is_file() {
            return Err(ErrorEmpuje::Mensaje(format!("no existe: {}", local.display())));
        }
        let contenido = fs::read_to_string(&local)
            .map_err(|e| ErrorEmpuje::Mensaje(format!("no se pudo leer {}: {e}", local.display())))?;
        let blob = api
            .pide(
                "POST",
                "git/blobs",
                Some(&Json::obj(vec![("content", Json::str(contenido)), ("encoding", Json::str("utf-8"))])),
            )
            .map_err(ErrorEmpuje::Api)?;
        let sha = texto(&blob, &["sha"]).ok_or_else(|| ErrorEmpuje::Mensaje("el blob no trae sha".into()))?;
        entradas.push(Json::obj(vec![
            ("path", Json::str(f.clone())),
            ("mode", Json::str(if f.ends_with(".sh") || f.ends_with(".py") { "100755" } else { "100644" })),
            ("type", Json::str("blob")),
            ("sha", Json::str(sha)),
        ]));
        println!("  blob {f}");
    }
    let arbol = api
        .pide(
            "POST",
            "git/trees",
            Some(&Json::obj(vec![("base_tree", Json::str(base_tree)), ("tree", Json::Arr(entradas))])),
        )
        .map_err(ErrorEmpuje::Api)?;
    let arbol_sha = texto(&arbol, &["sha"]).ok_or_else(|| ErrorEmpuje::Mensaje("el árbol no trae sha".into()))?;
    let commit = api
        .pide(
            "POST",
            "git/commits",
            Some(&Json::obj(vec![
                ("message", Json::str(mensaje)),
                ("tree", Json::str(arbol_sha)),
                ("parents", Json::Arr(vec![Json::str(base)])),
            ])),
        )
        .map_err(ErrorEmpuje::Api)?;
    let commit_sha = texto(&commit, &["sha"]).ok_or_else(|| ErrorEmpuje::Mensaje("el commit no trae sha".into()))?;
    api.pide(
        "PATCH",
        &format!("git/refs/heads/{rama_nombre}"),
        Some(&Json::obj(vec![("sha", Json::str(commit_sha.clone())), ("force", Json::Bool(false))])),
    )
    .map_err(ErrorEmpuje::Api)?;
    Ok(commit_sha)
}

pub fn empujar(
    api: &dyn Api,
    raiz: &Path,
    ficheros: &[String],
    mensaje: &str,
    rama: Option<&str>,
) -> Result<String, ErrorEmpuje> {
    let sha = match intento(api, raiz, ficheros, mensaje, rama) {
        Ok(s) => s,
        Err(ErrorEmpuje::Api(FalloApi::Codigo(422))) => {
            println!("  aviso: 422 (la rama cambió); se reintenta una vez, sin forzar");
            intento(api, raiz, ficheros, mensaje, rama)?
        }
        Err(e) => return Err(e),
    };
    // lectura de vuelta (B1)
    for f in ficheros {
        let remoto = api.pide("GET", &format!("contents/{f}"), None).map_err(ErrorEmpuje::Api)?;
        let tam = remoto.get("size").and_then(Json::as_i64).unwrap_or(-1);
        let local = fs::read(raiz.join(f)).map_err(|e| ErrorEmpuje::Mensaje(e.to_string()))?;
        if tam != local.len() as i64 {
            return Err(ErrorEmpuje::Mensaje(format!(
                "FALLO: {f} remoto {tam} B != local {} B",
                local.len()
            )));
        }
    }
    println!("LEÍDO DE VUELTA: {} ficheros OK · commit {sha}", ficheros.len());
    Ok(sha)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut repo = String::new();
    let mut raiz = String::new();
    let mut rama: Option<String> = None;
    let mut mensaje = "taller: actualización verificada".to_string();
    let mut ficheros = Vec::new();
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--repo" => repo = argv.next().unwrap_or_default(),
            "--raiz" => raiz = argv.next().unwrap_or_default(),
            "--rama" => rama = argv.next(),
            "--mensaje" => mensaje = argv.next().unwrap_or(mensaje),
            otro => ficheros.push(otro.to_string()),
        }
    }
    if repo.is_empty() || raiz.is_empty() || ficheros.is_empty() {
        println!("uso: empujar_por_api --repo OWNER/REPO --raiz CLON --mensaje \"...\" RUTA1 [RUTA2 ...]");
        return ExitCode::from(2);
    }
    let tok = token();
    if tok.is_empty() {
        println!("no hay token: ejecuta gh auth login");
        return ExitCode::from(2);
    }
    let cliente = ClienteApi { repo, token: tok };
    match empujar(&cliente, Path::new(&raiz), &ficheros, &mensaje, rama.as_deref()) {
        Ok(_) => ExitCode::from(0),
        Err(e) => {
            println!("{e}");
            ExitCode::from(1)
        }
    }
}

/// Mock que devuelve respuestas en orden y anota cada llamada.
#[cfg(test)]
struct Mock {
    respuestas: RefCell<Vec<(String, String, Result<Json, FalloApi>)>>,
    llamadas: RefCell<Vec<String>>,
}

#[cfg(test)]
impl Mock {
    fn nuevo(respuestas: Vec<(&str, &str, Result<Json, FalloApi>)>) -> Mock {
        Mock {
            respuestas: RefCell::new(respuestas.into_iter().map(|(m, r, v)| (m.into(), r.into(), v)).collect()),
            llamadas: RefCell::new(Vec::new()),
        }
    }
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
        if m == metodo && ru == ruta {
            v
        } else {
            Err(FalloApi::Otro(format!("inesperada: {metodo} {ruta} (esperaba {m} {ru})")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arbol(nombre: &str) -> std::path::PathBuf {
        let base = std::env::temp_dir().join(format!("{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        base
    }

    fn ref_json() -> Json {
        Json::obj(vec![("object", Json::obj(vec![("sha", Json::str("base1"))])), ("ref", Json::str("refs/heads/main"))])
    }

    #[test]
    fn el_flujo_feliz_sigue_el_orden_de_la_api() {
        let base = arbol("empujar-test");
        fs::write(base.join("a.py"), "print(1)\n").unwrap();
        let n = fs::read_to_string(base.join("a.py")).unwrap().len();
        let mock = Mock::nuevo(vec![
            ("GET", "git/ref/heads/main", Ok(ref_json())),
            ("GET", "git/commits/base1", Ok(Json::obj(vec![("tree", Json::obj(vec![("sha", Json::str("tree0"))]))]))),
            ("POST", "git/blobs", Ok(Json::obj(vec![("sha", Json::str("blob1"))]))),
            ("POST", "git/trees", Ok(Json::obj(vec![("sha", Json::str("tree1"))]))),
            ("POST", "git/commits", Ok(Json::obj(vec![("sha", Json::str("commit1"))]))),
            ("PATCH", "git/refs/heads/main", Ok(Json::obj(vec![]))),
            ("GET", "contents/a.py", Ok(Json::obj(vec![("size", Json::int(n as i64))]))),
        ]);
        let sha = empujar(&mock, &base, &["a.py".to_string()], "mensaje", None).unwrap();
        assert_eq!(sha, "commit1");
        let llamadas = mock.llamadas.borrow().clone();
        assert_eq!(llamadas.len(), 7);
        assert_eq!(llamadas[0], "GET git/ref/heads/main");
        assert_eq!(llamadas[5], "PATCH git/refs/heads/main");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn un_422_se_reintenta_una_vez() {
        let base = arbol("empujar-test2");
        fs::write(base.join("a.txt"), "hola").unwrap();
        let mut respuestas = vec![
            ("GET", "git/ref/heads/main", Ok(ref_json())),
            ("GET", "git/commits/base1", Ok(Json::obj(vec![("tree", Json::obj(vec![("sha", Json::str("t0"))]))]))),
            ("POST", "git/blobs", Ok(Json::obj(vec![("sha", Json::str("b1"))]))),
            ("POST", "git/trees", Ok(Json::obj(vec![("sha", Json::str("t1"))]))),
            ("POST", "git/commits", Ok(Json::obj(vec![("sha", Json::str("c1"))]))),
            ("PATCH", "git/refs/heads/main", Err(FalloApi::Codigo(422))),
        ];
        // segundo intento completo
        respuestas.extend(vec![
            ("GET", "git/ref/heads/main", Ok(ref_json())),
            ("GET", "git/commits/base1", Ok(Json::obj(vec![("tree", Json::obj(vec![("sha", Json::str("t0"))]))]))),
            ("POST", "git/blobs", Ok(Json::obj(vec![("sha", Json::str("b2"))]))),
            ("POST", "git/trees", Ok(Json::obj(vec![("sha", Json::str("t2"))]))),
            ("POST", "git/commits", Ok(Json::obj(vec![("sha", Json::str("c2"))]))),
            ("PATCH", "git/refs/heads/main", Ok(Json::obj(vec![]))),
            ("GET", "contents/a.txt", Ok(Json::obj(vec![("size", Json::int(4))]))),
        ]);
        let mock = Mock::nuevo(respuestas);
        let sha = empujar(&mock, &base, &["a.txt".to_string()], "m", None).unwrap();
        assert_eq!(sha, "c2", "el sha debe ser el del segundo intento");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn un_fichero_que_no_existe_aborta() {
        let base = arbol("empujar-test3");
        let mock = Mock::nuevo(vec![
            ("GET", "git/ref/heads/main", Ok(ref_json())),
            ("GET", "git/commits/base1", Ok(Json::obj(vec![("tree", Json::obj(vec![("sha", Json::str("t0"))]))]))),
        ]);
        let e = empujar(&mock, &base, &["no-existe.txt".to_string()], "m", None).unwrap_err();
        assert!(format!("{e}").contains("no existe"), "{e}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn la_lectura_de_vuelta_detecta_tamano_distinto() {
        let base = arbol("empujar-test4");
        fs::write(base.join("a.txt"), "hola").unwrap();
        let mock = Mock::nuevo(vec![
            ("GET", "git/ref/heads/main", Ok(ref_json())),
            ("GET", "git/commits/base1", Ok(Json::obj(vec![("tree", Json::obj(vec![("sha", Json::str("t0"))]))]))),
            ("POST", "git/blobs", Ok(Json::obj(vec![("sha", Json::str("b1"))]))),
            ("POST", "git/trees", Ok(Json::obj(vec![("sha", Json::str("t1"))]))),
            ("POST", "git/commits", Ok(Json::obj(vec![("sha", Json::str("c1"))]))),
            ("PATCH", "git/refs/heads/main", Ok(Json::obj(vec![]))),
            ("GET", "contents/a.txt", Ok(Json::obj(vec![("size", Json::int(999))]))),
        ]);
        let e = empujar(&mock, &base, &["a.txt".to_string()], "m", None).unwrap_err();
        assert!(format!("{e}").contains("FALLO"), "{e}");
        let _ = fs::remove_dir_all(&base);
    }
}

//! censo_ecosistema.rs · censo de recursos del ecosistema por la API de GitHub.
//!
//! Par Rust de `taller-herramientas/censo-ecosistema.py` (sobre el motor
//! compartido `taller_cargo::censo`; ver allí las desviaciones generales).
//! Qué hace: para cada repositorio de una lista lee su ficha con `gh api`
//! (estrellas, forks, licencia, rama principal, último push, README), con
//! `--forks` recorre sus forks paginados con tope, y con `--clonar` clona en un
//! temporal para contar ficheros, líneas y dependencias declaradas. Escribe el
//! JSON íntegro y, con `--csv`, una tabla plana. No modifica nada fuera de su
//! carpeta de salida (y del temporal de clonación, que se borra al terminar).
//! Desviaciones declaradas frente al Python:
//! - La ayuda y los errores de uso son propios (el texto de argparse difiere).
//! - Sin `gh` en el PATH sale 2 con «falta gh», igual; pero un `repos` ilegible
//!   o una salida no escribible salen con mensaje y código 2/1 en vez de
//!   traceback, y una respuesta de `gh` que no es JSON vale como error de API.
//! - El temporal de clonación es `$TMPDIR/censo-clon` si el `/data/.../usr/tmp`
//!   del original no existe (p. ej. en CI).
//! Uso: censo_ecosistema --repos lista.txt --json censo.json [--csv censo.csv] [--forks] [--max-forks N] [--clonar]

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use taller_cargo::censo::{self, verdadero};
use taller_cargo::comun::Json;

const USO: &str = "usage: censo_ecosistema [-h] --repos REPOS --json JSON [--csv CSV] [--forks] [--max-forks MAX_FORKS] [--clonar]\n\ncenso de recursos del ecosistema por la API de GitHub\n\noptions:\n  --repos REPOS       fichero con un OWNER/REPO por línea\n  --json JSON         JSON de salida\n  --csv CSV           CSV de salida (opcional)\n  --forks             listar los forks de cada recurso\n  --max-forks N       tope de forks por recurso (defecto: 100)\n  --clonar            clonar cada recurso para medirlo\n";
const LINEA_USO: &str = "usage: censo_ecosistema [-h] --repos REPOS --json JSON [--csv CSV] [--forks] [--max-forks MAX_FORKS] [--clonar]";

#[derive(Debug, Clone, PartialEq)]
pub struct Opciones {
    pub repos: String,
    pub json: String,
    pub csv: Option<String>,
    pub forks: bool,
    pub max_forks: i64,
    pub clonar: bool,
}

#[derive(Debug, PartialEq)]
pub enum Parseo {
    Ayuda,
    Uso(String),
    Ok(Opciones),
}

pub fn parsear(args: &[String]) -> Parseo {
    let mut repos: Option<String> = None;
    let mut salida_json: Option<String> = None;
    let mut csv: Option<String> = None;
    let mut forks = false;
    let mut clonar = false;
    let mut max_forks: i64 = 100;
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
        let tomar_valor = |nombre: &str, i: &mut usize| -> Result<String, Parseo> {
            if let Some(v) = &inline {
                return Ok(v.clone());
            }
            if *i + 1 >= args.len() {
                return Err(Parseo::Uso(format!(
                    "censo_ecosistema: error: argument {nombre}: expected one argument"
                )));
            }
            *i += 1;
            Ok(args[*i].clone())
        };
        match nombre {
            "--repos" => match tomar_valor("--repos", &mut i) {
                Ok(v) => repos = Some(v),
                Err(e) => return e,
            },
            "--json" => match tomar_valor("--json", &mut i) {
                Ok(v) => salida_json = Some(v),
                Err(e) => return e,
            },
            "--csv" => match tomar_valor("--csv", &mut i) {
                Ok(v) => csv = Some(v),
                Err(e) => return e,
            },
            "--max-forks" => match tomar_valor("--max-forks", &mut i) {
                Ok(v) => match v.parse::<i64>() {
                    Ok(n) => max_forks = n,
                    Err(_) => {
                        return Parseo::Uso(format!(
                            "censo_ecosistema: error: argument --max-forks: invalid int value: '{v}'"
                        ))
                    }
                },
                Err(e) => return e,
            },
            "--forks" if inline.is_none() => forks = true,
            "--clonar" if inline.is_none() => clonar = true,
            _ => {
                return Parseo::Uso(format!(
                    "censo_ecosistema: error: unrecognized arguments: {tok}"
                ))
            }
        }
        i += 1;
    }
    if repos.is_none() || salida_json.is_none() {
        let faltan = [
            if repos.is_none() { Some("--repos") } else { None },
            if salida_json.is_none() { Some("--json") } else { None },
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
        return Parseo::Uso(format!(
            "censo_ecosistema: error: the following arguments are required: {faltan}"
        ));
    }
    let (repos, json) = (repos.unwrap(), salida_json.unwrap());
    Parseo::Ok(Opciones {
        repos,
        json,
        csv,
        forks,
        max_forks,
        clonar,
    })
}

fn campo_o_null(d: &Json, clave: &str) -> Json {
    d.get(clave).cloned().unwrap_or(Json::Null)
}

fn licencia_de(d: &Json) -> Json {
    let spdx = d.get("license").and_then(|lic| match lic {
        Json::Obj(_) => lic.get("spdx_id"),
        _ => None,
    });
    match spdx {
        Some(v) if verdadero(v) => v.clone(),
        _ => Json::str("sin licencia declarada"),
    }
}

fn primeros10(d: &Json, clave: &str) -> String {
    match d.get(clave) {
        Some(Json::Str(s)) => s.chars().take(10).collect(),
        _ => String::new(),
    }
}

fn valor_o_vacio(d: &Json, clave: &str) -> Json {
    match d.get(clave) {
        Some(v) if verdadero(v) => v.clone(),
        _ => Json::Str(String::new()),
    }
}

pub fn ficha<F: Fn(&str) -> Option<Json>>(gh: &F, repo: &str) -> Json {
    let Some(d) = gh(&format!("repos/{repo}")) else {
        return Json::obj(vec![
            ("recurso", Json::str(repo.to_string())),
            ("url", Json::str(format!("https://github.com/{repo}"))),
            ("estado", Json::str("no existe o no accesible (404)")),
        ]);
    };
    let archivado = campo_o_null(&d, "archived");
    let documentacion = if verdadero(&campo_o_null(&d, "size")) {
        "README presente"
    } else {
        "repositorio vacío"
    };
    Json::Obj(vec![
        ("recurso".to_string(), campo_o_null(&d, "full_name")),
        ("url".to_string(), campo_o_null(&d, "html_url")),
        ("plataforma".to_string(), Json::str("GitHub")),
        ("rama_principal".to_string(), campo_o_null(&d, "default_branch")),
        ("estrellas".to_string(), campo_o_null(&d, "stargazers_count")),
        ("forks_declarados".to_string(), campo_o_null(&d, "forks_count")),
        ("issues_abiertos".to_string(), campo_o_null(&d, "open_issues_count")),
        ("licencia".to_string(), licencia_de(&d)),
        ("archivado".to_string(), archivado.clone()),
        ("ultimo_push".to_string(), Json::str(primeros10(&d, "pushed_at"))),
        ("creado".to_string(), Json::str(primeros10(&d, "created_at"))),
        ("descripcion".to_string(), valor_o_vacio(&d, "description")),
        ("homepage".to_string(), valor_o_vacio(&d, "homepage")),
        ("es_fork".to_string(), campo_o_null(&d, "fork")),
        ("documentacion".to_string(), Json::str(documentacion)),
        ("calidad_codigo".to_string(), Json::str("no medido (requiere clonar)")),
        (
            "dependencias_externas".to_string(),
            Json::str("no medido (requiere clonar)"),
        ),
        (
            "estado".to_string(),
            Json::str(if verdadero(&archivado) { "archivado" } else { "activo" }),
        ),
    ])
}

pub fn forks<F: Fn(&str) -> Option<Json>>(gh: &F, repo: &str, max_forks: i64) -> Vec<Json> {
    if max_forks <= 0 {
        return Vec::new();
    }
    let max = max_forks as usize;
    let mut salida: Vec<Json> = Vec::new();
    let mut pagina: u64 = 1;
    while salida.len() < max {
        let ruta = format!("repos/{repo}/forks?per_page=100&sort=stargazers&page={pagina}");
        let Some(Json::Arr(pagina_forks)) = gh(&ruta) else {
            break;
        };
        if pagina_forks.is_empty() {
            break;
        }
        for f in &pagina_forks {
            salida.push(Json::Obj(vec![
                ("recurso".to_string(), campo_o_null(f, "full_name")),
                ("url".to_string(), campo_o_null(f, "html_url")),
                ("rama_principal".to_string(), campo_o_null(f, "default_branch")),
                ("estrellas".to_string(), campo_o_null(f, "stargazers_count")),
                ("licencia".to_string(), licencia_de(f)),
                ("archivado".to_string(), campo_o_null(f, "archived")),
                ("ultimo_push".to_string(), Json::str(primeros10(f, "pushed_at"))),
            ]));
        }
        if pagina_forks.len() < 100 {
            break;
        }
        pagina += 1;
    }
    salida.truncate(max);
    salida
}

fn extension_de(nombre: &str) -> String {
    match nombre.rfind('.') {
        Some(i) if i > 0 && i + 1 < nombre.len() => nombre[i..].to_lowercase(),
        _ => "(sin extensión)".to_string(),
    }
}

fn ficheros_bajo(raiz: &Path) -> Vec<PathBuf> {
    fn rec(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let ruta = e.path();
            let ft = e.file_type();
            let es_dir = ft.map(|t| t.is_dir()).unwrap_or(false);
            if es_dir {
                let nombre = e.file_name().to_string_lossy().to_string();
                if nombre != ".git" {
                    rec(&ruta, out);
                }
            } else if ruta.is_file() {
                out.push(ruta);
            }
        }
    }
    let mut out = Vec::new();
    rec(raiz, &mut out);
    out
}

fn contar_lineas(datos: &[u8]) -> usize {
    let saltos = datos.iter().filter(|b| **b == b'\n').count();
    if !datos.is_empty() && datos[datos.len() - 1] != b'\n' {
        saltos + 1
    } else {
        saltos
    }
}

pub fn clonar_y_medir(repo: &str) -> Vec<(String, Json)> {
    let base_tmp = if Path::new("/data/user/0/ai.antialp/files/usr/tmp").is_dir() {
        PathBuf::from("/data/user/0/ai.antialp/files/usr/tmp")
    } else {
        std::env::temp_dir()
    };
    let tmp = base_tmp.join("censo-clon");
    if tmp.exists() {
        let _ = std::fs::remove_dir_all(&tmp);
    }
    let clon = std::process::Command::new("git")
        .args([
            "clone",
            "--depth",
            "1",
            "-q",
            &format!("https://github.com/{repo}.git"),
            &tmp.to_string_lossy(),
        ])
        .stdin(std::process::Stdio::null())
        .output();
    let clon_ok = clon.map(|o| o.status.success()).unwrap_or(false);
    if !clon_ok {
        return vec![
            (
                "calidad_codigo".to_string(),
                Json::str("no se pudo clonar"),
            ),
            (
                "dependencias_externas".to_string(),
                Json::str("no medido"),
            ),
        ];
    }
    let ficheros = ficheros_bajo(&tmp);
    let mut por_ext: Vec<(String, usize)> = Vec::new();
    let mut lineas: usize = 0;
    for p in &ficheros {
        let nombre = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let ext = extension_de(&nombre);
        if let Some(pos) = por_ext.iter().position(|(k, _)| *k == ext) {
            por_ext[pos].1 += 1;
        } else {
            por_ext.push((ext, 1));
        }
        if let Ok(datos) = std::fs::read(p) {
            lineas += contar_lineas(&datos);
        }
    }
    let mut deps: usize = 0;
    for nombre_deps in ["build.gradle.kts", "build.gradle", "package.json", "Cargo.toml", "pubspec.yaml"] {
        for f in ficheros.iter().filter(|p| {
            p.file_name().map(|n| n.to_string_lossy()) == Some(nombre_deps.into())
        }) {
            let Ok(texto) = std::fs::read_to_string(f) else { continue };
            let texto = String::from_utf8_lossy(texto.as_bytes());
            for l in texto.lines() {
                let t = l.trim();
                if t.starts_with("implementation(")
                    || t.starts_with("api(")
                    || t.starts_with("compile(")
                    || t.starts_with('"')
                    || t.starts_with("dependencies")
                {
                    deps += 1;
                }
            }
        }
    }
    let total: usize = por_ext.iter().map(|(_, v)| *v).sum();
    let mut ordenadas = por_ext.clone();
    ordenadas.sort_by(|a, b| b.1.cmp(&a.1));
    let extensiones: Vec<String> = ordenadas
        .iter()
        .take(6)
        .map(|(k, v)| format!("{k}:{v}"))
        .collect();
    let resumen = vec![
        (
            "calidad_codigo".to_string(),
            Json::str(format!(
                "{total} ficheros · {lineas} líneas · extensiones: {}",
                extensiones.join(", ")
            )),
        ),
        (
            "dependencias_externas".to_string(),
            Json::str(if deps > 0 {
                format!("~{deps} declaraciones en ficheros de build")
            } else {
                "no encontradas".to_string()
            }),
        ),
    ];
    let _ = std::fs::remove_dir_all(&tmp);
    resumen
}

fn obj_fijar(pares: &mut Vec<(String, Json)>, clave: &str, valor: Json) {
    if let Some(pos) = pares.iter().position(|(k, _)| k == clave) {
        pares[pos].1 = valor;
    } else {
        pares.push((clave.to_string(), valor));
    }
}

fn csv_campo(valor: Option<&Json>) -> String {
    match valor {
        None | Some(Json::Null) => String::new(),
        Some(Json::Str(s)) => s.clone(),
        Some(Json::Num(n)) => n.clone(),
        Some(Json::Bool(b)) => if *b { "True" } else { "False" }.to_string(),
        Some(otro) => censo::display_py(otro),
    }
}

fn csv_linea(campos: &[String]) -> String {
    let escapados: Vec<String> = campos
        .iter()
        .map(|c| {
            if c.contains(',') || c.contains('"') || c.contains('\n') || c.contains('\r') {
                format!("\"{}\"", c.replace('"', "\"\""))
            } else {
                c.clone()
            }
        })
        .collect();
    format!("{}\r\n", escapados.join(","))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let o = match parsear(&args) {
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
    if !censo::gh_disponible() {
        eprintln!("falta gh");
        return ExitCode::from(2);
    }
    let texto_repos = match std::fs::read_to_string(&o.repos) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: no se pudo leer {}: {}", o.repos, e);
            return ExitCode::from(2);
        }
    };
    let lista: Vec<String> = texto_repos
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    let mut registros: Vec<Json> = Vec::new();
    for repo in &lista {
        let mut registro = ficha(&censo::gh_api, repo);
        let estado_txt = match registro.get("estado") {
            Some(Json::Str(s)) => s.clone(),
            _ => String::new(),
        };
        let es_404 = estado_txt.contains("404");
        if o.forks && registro.get("estado").is_some() && !es_404 {
            let lista_forks = forks(&censo::gh_api, repo, o.max_forks);
            let n_forks = lista_forks.len();
            if let Json::Obj(pares) = &mut registro {
                obj_fijar(pares, "forks_listados", Json::Arr(lista_forks));
                obj_fijar(pares, "forks_tope", Json::int(o.max_forks));
            }
            let _ = n_forks;
        }
        if o.clonar && !es_404 {
            let campos = clonar_y_medir(repo);
            if let Json::Obj(pares) = &mut registro {
                for (k, v) in campos {
                    obj_fijar(pares, &k, v);
                }
            }
        }
        let estado50: String = estado_txt.chars().take(40).collect();
        let estrellas = match registro.get("estrellas") {
            Some(v) => censo::display_py(v),
            None => "?".to_string(),
        };
        let n_forks_txt = if o.forks {
            match registro.get("forks_listados") {
                Some(Json::Arr(a)) => a.len().to_string(),
                _ => "0".to_string(),
            }
        } else {
            "-".to_string()
        };
        println!(
            "  {:<40} {} · ★{} · forks {}",
            repo, estado50, estrellas, n_forks_txt
        );
        registros.push(registro);
    }
    let doc = Json::Obj(vec![
        ("fecha".to_string(), Json::str("2026-12-22")),
        ("fuente".to_string(), Json::str("API de GitHub")),
        ("repositorios".to_string(), Json::Arr(registros.clone())),
        (
            "tope_de_forks".to_string(),
            Json::int(if o.forks { o.max_forks } else { 0 }),
        ),
    ]);
    if let Err(e) = std::fs::write(&o.json, format!("{}\n", doc.to_pretty())) {
        eprintln!("error: no se pudo escribir {}: {}", o.json, e);
        return ExitCode::from(1);
    }
    if let Some(ruta_csv) = &o.csv {
        let mut salida = csv_linea(&[
            "recurso".into(),
            "url".into(),
            "rama_principal".into(),
            "estrellas".into(),
            "forks_declarados".into(),
            "licencia".into(),
            "ultimo_push".into(),
            "estado".into(),
            "calidad_codigo".into(),
            "dependencias_externas".into(),
        ]);
        for r in &registros {
            salida.push_str(&csv_linea(&[
                csv_campo(r.get("recurso")),
                csv_campo(r.get("url")),
                csv_campo(r.get("rama_principal")),
                csv_campo(r.get("estrellas")),
                csv_campo(r.get("forks_declarados")),
                csv_campo(r.get("licencia")),
                csv_campo(r.get("ultimo_push")),
                csv_campo(r.get("estado")),
                csv_campo(r.get("calidad_codigo")),
                csv_campo(r.get("dependencias_externas")),
            ]));
        }
        if let Err(e) = std::fs::write(ruta_csv, salida) {
            eprintln!("error: no se pudo escribir {}: {}", ruta_csv, e);
            return ExitCode::from(1);
        }
    }
    println!(
        "escrito {}{} · {} recursos",
        o.json,
        o.csv.as_ref().map(|c| format!(" y {c}")).unwrap_or_default(),
        registros.len()
    );
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn api_fixture(ruta: &str) -> Option<Json> {
        match ruta {
            "repos/a/b" => Some(Json::obj(vec![
                ("full_name", Json::str("a/b")),
                ("html_url", Json::str("https://github.com/a/b")),
                ("default_branch", Json::str("main")),
                ("stargazers_count", Json::int(42)),
                ("forks_count", Json::int(3)),
                ("open_issues_count", Json::int(0)),
                ("license", Json::obj(vec![("spdx_id", Json::str("MIT"))])),
                ("archived", Json::Bool(false)),
                ("pushed_at", Json::str("2026-12-20T10:00:00Z")),
                ("created_at", Json::str("2020-01-01T00:00:00Z")),
                ("description", Json::Null),
                ("homepage", Json::Null),
                ("fork", Json::Bool(false)),
                ("size", Json::int(10)),
            ])),
            _ => None,
        }
    }

    #[test]
    fn ficha_activa_y_404() {
        let f = ficha(&api_fixture, "a/b");
        assert_eq!(f.get("estado"), Some(&Json::str("activo")));
        assert_eq!(f.get("licencia"), Some(&Json::str("MIT")));
        assert_eq!(f.get("ultimo_push"), Some(&Json::str("2026-12-20")));
        assert_eq!(f.get("documentacion"), Some(&Json::str("README presente")));
        assert_eq!(f.get("descripcion"), Some(&Json::Str(String::new())));
        let f404 = ficha(&api_fixture, "no/existe");
        assert_eq!(
            f404.get("estado"),
            Some(&Json::str("no existe o no accesible (404)"))
        );
        assert_eq!(f404.get("estrellas"), None);
    }

    #[test]
    fn forks_pagina_y_topa() {
        let llamadas: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
        let gh = |ruta: &str| -> Option<Json> {
            llamadas.borrow_mut().push(ruta.to_string());
            if ruta.ends_with("page=1") {
                let pagina: Vec<Json> = (0..100)
                    .map(|i| {
                        Json::obj(vec![
                            ("full_name", Json::str(format!("x/f{i}"))),
                            ("stargazers_count", Json::int(i)),
                        ])
                    })
                    .collect();
                Some(Json::Arr(pagina))
            } else {
                Some(Json::Arr(vec![Json::obj(vec![(
                    "full_name",
                    Json::str("x/ultimo"),
                )])]))
            }
        };
        let salida = forks(&gh, "a/b", 150);
        assert_eq!(salida.len(), 101);
        assert_eq!(forks(&gh, "a/b", 0).len(), 0);
        assert!(llamadas.borrow().iter().any(|r| r.contains("page=2")));
    }

    #[test]
    fn extensiones_como_python() {
        assert_eq!(extension_de("a.KT"), ".kt");
        assert_eq!(extension_de(".gitignore"), "(sin extensión)");
        assert_eq!(extension_de("sinpunto"), "(sin extensión)");
        assert_eq!(extension_de("a.tar.gz"), ".gz");
        assert_eq!(extension_de("a."), "(sin extensión)");
    }

    #[test]
    fn parseo_y_obligatorios() {
        let args: Vec<String> = ["--repos=r.txt", "--json", "c.json", "--forks", "--max-forks", "5"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        match parsear(&args) {
            Parseo::Ok(o) => {
                assert_eq!(o.repos, "r.txt");
                assert_eq!(o.max_forks, 5);
                assert!(o.forks);
            }
            otro => panic!("esperaba Ok: {otro:?}"),
        }
        assert!(matches!(parsear(&[]), Parseo::Uso(_)));
        assert_eq!(parsear(&["--help".to_string()]), Parseo::Ayuda);
    }
}

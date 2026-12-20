//! historial.rs · mide el historial de un repo git: commits, autores y ficheros movidos.
//!
//! Qué hace : ejecuta `git log --numstat` y agrega commits por autor, líneas añadidas y
//!            borradas por fichero (top), y totales. Lee de un repo real o de un log ya
//!            guardado (--log), que es lo que permite probarlo sin git.
//! Qué no hace: no reescribe el historial ni mide calidad de los commits; solo cuenta.
//! Uso: historial [REPO] [--max N] [--log FICHERO] [--json SALIDA]

mod comun;

use comun::Json;
use std::collections::BTreeMap;
use std::process::{Command, ExitCode};

#[derive(Debug, Clone, PartialEq)]
pub struct Commit {
    pub hash: String,
    pub autor: String,
    pub fecha: String,
    pub asunto: String,
    pub ficheros: Vec<(String, i64, i64)>, // (ruta, añadidas, borradas)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resumen {
    pub commits: usize,
    pub autores: Vec<(String, usize)>,
    pub top_ficheros: Vec<(String, i64, i64, i64)>, // (ruta, añadidas, borradas, total)
    pub total_anadidos: i64,
    pub total_borrados: i64,
}

/// Parsea `git log --numstat --format=C|%H|%an|%ad|%s --date=short`.
pub fn analiza(log: &str) -> Vec<Commit> {
    let mut commits: Vec<Commit> = Vec::new();
    for linea in log.lines() {
        if let Some(resto) = linea.strip_prefix("C|") {
            let partes: Vec<&str> = resto.splitn(4, '|').collect();
            if partes.len() == 4 {
                commits.push(Commit {
                    hash: partes[0].to_string(),
                    autor: partes[1].to_string(),
                    fecha: partes[2].to_string(),
                    asunto: partes[3].to_string(),
                    ficheros: Vec::new(),
                });
            }
            continue;
        }
        if let Some(c) = commits.last_mut() {
            let campos: Vec<&str> = linea.splitn(3, '\t').collect();
            if campos.len() == 3 {
                let n = |s: &str| s.parse::<i64>().unwrap_or(0); // «-» (binario) cuenta 0
                c.ficheros.push((campos[2].to_string(), n(campos[0]), n(campos[1])));
            }
        }
    }
    commits
}

pub fn resume(commits: &[Commit]) -> Resumen {
    let mut autores: BTreeMap<String, usize> = BTreeMap::new();
    let mut ficheros: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let (mut ta, mut tb) = (0, 0);
    for c in commits {
        *autores.entry(c.autor.clone()).or_insert(0) += 1;
        for (f, a, b) in &c.ficheros {
            let e = ficheros.entry(f.clone()).or_insert((0, 0));
            e.0 += a;
            e.1 += b;
            ta += a;
            tb += b;
        }
    }
    let mut autores: Vec<(String, usize)> = autores.into_iter().collect();
    autores.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut top: Vec<(String, i64, i64, i64)> = ficheros.into_iter().map(|(f, (a, b))| (f, a, b, a + b)).collect();
    top.sort_by(|a, b| b.3.cmp(&a.3).then(a.0.cmp(&b.0)));
    top.truncate(10);
    Resumen { commits: commits.len(), autores, top_ficheros: top, total_anadidos: ta, total_borrados: tb }
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut repo = ".".to_string();
    let mut max = 200usize;
    let mut log: Option<String> = None;
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--max" => max = argv.next().and_then(|v| v.parse().ok()).unwrap_or(200),
            "--log" => log = argv.next(),
            "--json" => salida = argv.next(),
            otro => repo = otro.to_string(),
        }
    }
    let texto = match log {
        Some(f) => match std::fs::read_to_string(&f) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("no se pudo leer {f}: {e}");
                return ExitCode::from(2);
            }
        },
        None => {
            let o = Command::new("git")
                .args(["-C", &repo, "log", "--numstat", "--format=C|%H|%an|%ad|%s", "--date=short", "-n", &max.to_string()])
                .output();
            match o {
                Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
                Ok(o) => {
                    eprintln!("git log falló: {}", String::from_utf8_lossy(&o.stderr).trim());
                    return ExitCode::from(2);
                }
                Err(e) => {
                    eprintln!("no se pudo ejecutar git: {e}");
                    return ExitCode::from(2);
                }
            }
        }
    };
    let commits = analiza(&texto);
    let r = resume(&commits);
    println!("  {} commits · +{} / -{} líneas", r.commits, r.total_anadidos, r.total_borrados);
    println!("  autores:");
    for (a, n) in r.autores.iter().take(10) {
        println!("    {n:4}  {a}");
    }
    println!("  ficheros con más movimiento:");
    for (f, a, b, t) in &r.top_ficheros {
        println!("    {t:6}  (+{a} -{b})  {f}");
    }
    if let Some(ruta) = salida {
        let doc = Json::obj(vec![
            ("commits", Json::int(r.commits as i64)),
            ("total_anadidos", Json::int(r.total_anadidos)),
            ("total_borrados", Json::int(r.total_borrados)),
            (
                "autores",
                Json::Obj(r.autores.iter().map(|(a, n)| (a.clone(), Json::int(*n as i64))).collect()),
            ),
            (
                "top_ficheros",
                Json::Arr(
                    r.top_ficheros
                        .iter()
                        .map(|(f, a, b, t)| {
                            Json::obj(vec![
                                ("ruta", Json::str(f.clone())),
                                ("anadidas", Json::int(*a)),
                                ("borradas", Json::int(*b)),
                                ("total", Json::int(*t)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]);
        match std::fs::write(&ruta, doc.to_pretty()) {
            Ok(_) => println!("  JSON: {ruta}"),
            Err(e) => {
                eprintln!("no se pudo escribir {ruta}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "C|abc123|Ana|2026-12-01|primer commit\n\
                       10\t2\tsrc/a.rs\n\
                       -\t-\tlogo.png\n\
                       \n\
                       C|def456|Luis|2026-12-02|segundo\n\
                       5\t0\tsrc/a.rs\n\
                       3\t3\tREADME.md\n";

    #[test]
    fn parsea_commits_y_numstat() {
        let c = analiza(LOG);
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].hash, "abc123");
        assert_eq!(c[0].autor, "Ana");
        assert_eq!(c[0].ficheros.len(), 2);
        assert_eq!(c[0].ficheros[0], ("src/a.rs".into(), 10, 2));
        // un binario («-») cuenta 0, no se pierde la entrada
        assert_eq!(c[0].ficheros[1], ("logo.png".into(), 0, 0));
    }

    #[test]
    fn agrega_por_autor_y_fichero() {
        let r = resume(&analiza(LOG));
        assert_eq!(r.commits, 2);
        assert_eq!(r.autores[0], ("Ana".to_string(), 1));
        assert_eq!(r.autores.len(), 2);
        let a = r.top_ficheros.iter().find(|(f, _, _, _)| f == "src/a.rs").unwrap();
        assert_eq!((a.1, a.2, a.3), (15, 2, 17));
        assert_eq!(r.total_anadidos, 18);
        assert_eq!(r.total_borrados, 5);
    }

    #[test]
    fn el_top_se_ordena_por_movimiento() {
        let r = resume(&analiza(LOG));
        assert_eq!(r.top_ficheros[0].0, "src/a.rs");
    }

    #[test]
    fn un_log_vacio_no_inventa() {
        let r = resume(&analiza(""));
        assert_eq!(r, Resumen::default());
    }

    #[test]
    fn una_linea_suelta_no_rompe() {
        let c = analiza("10\t2\tsin-commit.rs\n");
        assert!(c.is_empty(), "una numstat sin commit se descarta");
    }
}

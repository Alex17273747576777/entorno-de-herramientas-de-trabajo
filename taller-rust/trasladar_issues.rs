//! trasladar_issues.rs · traslada issues de un repo propio (clon/espejo) a su original.
//!
//! Qué hace : lee una copia JSON de los issues de un repo local (`gh issue list --json ...`),
//!            adapta las referencias al repo original, detecta duplicados por título y crea
//!            cada issue en el original. Con --borrar elimina el local SOLO tras crear el nuevo,
//!            y guarda el mapa de traslado.
//! Qué no hace: no borra nada antes de que exista el sustituto; sin --borrar no toca el repo
//!            local; no decide por ti si un issue sigue vigente.
//! Límite : empareja duplicados por palabras del título; dos issues sobre lo mismo con títulos
//!            muy distintos pueden escaparse (revisar el listado antes de --borrar).
//!
//! Uso: trasladar_issues --local OWNER/REPO --original OWNER/REPO --json COPIA.json
//!                      [--nota "texto"] [--borrar] [--ensayo]

mod comun;

use comun::Json;
use std::collections::BTreeSet;
use std::io::Write;
use std::process::{Command, ExitCode, Stdio};

const VACIAS: &[&str] = &[
    "the", "a", "an", "and", "or", "of", "in", "to", "for", "on", "is", "are", "was", "were", "with", "by",
    "from", "at", "as", "it", "its", "this", "that", "these", "those", "no", "not", "never", "only", "one",
    "two", "three", "de", "la", "el", "los", "las", "y", "o", "en", "para", "por", "que", "con", "sin", "al",
    "lo", "su", "sus", "más", "como", "es", "son", "tu", "se", "un", "una", "del",
];

fn sin_acentos(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

pub fn palabras(titulo: &str) -> BTreeSet<String> {
    sin_acentos(&titulo.to_lowercase())
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4 && !VACIAS.contains(w))
        .map(str::to_string)
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Candidato {
    pub numero: i64,
    pub titulo: String,
    pub estado: String,
}

/// Números de los originales que parecen el mismo issue (misma regla que la versión Python).
pub fn duplicado(titulo: &str, originales: &[Candidato]) -> Vec<i64> {
    let mio = palabras(titulo);
    if mio.is_empty() {
        return Vec::new();
    }
    originales
        .iter()
        .filter(|o| {
            let suyo = palabras(&o.titulo);
            if suyo.is_empty() {
                return false;
            }
            let comunes = mio.intersection(&suyo).count();
            comunes >= 3 || (comunes as f64) / (mio.len() as f64) >= 0.6
        })
        .map(|o| o.numero)
        .collect()
}

/// Cuerpo adaptado al original: la nota delante y las referencias al repo local cambiadas.
pub fn adaptar(cuerpo: &str, local: &str, original: &str, nota: &str) -> String {
    let n = if nota.is_empty() {
        format!("> Trasladado desde una revisión en `{local}`. Si el hallazgo ya está resuelto aquí, ciérrese citando el commit.\n\n")
    } else {
        format!("{nota}\n\n")
    };
    format!("{n}{}", cuerpo.replace(local, original))
}

fn gh(args: &[&str], entrada: Option<&str>) -> Result<String, String> {
    let mut cmd = Command::new("gh");
    cmd.args(args);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    if entrada.is_some() {
        cmd.stdin(Stdio::piped());
    }
    let mut hijo = cmd.spawn().map_err(|e| e.to_string())?;
    if let Some(t) = entrada {
        if let Some(mut h) = hijo.stdin.take() {
            let _ = h.write_all(t.as_bytes());
        }
    }
    let o = hijo.wait_with_output().map_err(|e| e.to_string())?;
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr).chars().take(120).collect());
    }
    Ok(String::from_utf8_lossy(&o.stdout).to_string())
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut local = String::new();
    let mut original = String::new();
    let mut copia = String::new();
    let mut nota = String::new();
    let mut borrar = false;
    let mut ensayo = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--local" => local = argv.next().unwrap_or_default(),
            "--original" => original = argv.next().unwrap_or_default(),
            "--json" => copia = argv.next().unwrap_or_default(),
            "--nota" => nota = argv.next().unwrap_or_default(),
            "--borrar" => borrar = true,
            "--ensayo" => ensayo = true,
            _ => {}
        }
    }
    if local.is_empty() || original.is_empty() || copia.is_empty() {
        println!("uso: trasladar_issues --local OWNER/REPO --original OWNER/REPO --json COPIA.json [--nota T] [--borrar] [--ensayo]");
        return ExitCode::from(2);
    }
    let items = match std::fs::read_to_string(&copia).ok().and_then(|t| Json::parse(&t)) {
        Some(Json::Arr(a)) => a,
        _ => {
            println!("no se pudo leer la copia JSON: {copia}");
            return ExitCode::from(2);
        }
    };
    let listado = match gh(&["issue", "list", "-R", &original, "--state", "all", "--limit", "500", "--json", "number,title,state"], None) {
        Ok(t) => t,
        Err(e) => {
            println!("no se pudo leer {original}: {e}");
            return ExitCode::from(2);
        }
    };
    let originales: Vec<Candidato> = match Json::parse(&listado) {
        Some(Json::Arr(a)) => a
            .iter()
            .map(|o| Candidato {
                numero: o.get("number").and_then(Json::as_i64).unwrap_or(0),
                titulo: o.get("title").and_then(Json::as_str).unwrap_or("").to_string(),
                estado: o.get("state").and_then(Json::as_str).unwrap_or("").to_string(),
            })
            .collect(),
        _ => Vec::new(),
    };
    let mut ordenados: Vec<(i64, String, String)> = items
        .iter()
        .map(|it| {
            (
                it.get("number").and_then(Json::as_i64).unwrap_or(0),
                it.get("title").and_then(Json::as_str).unwrap_or("").to_string(),
                it.get("body").and_then(Json::as_str).unwrap_or("").to_string(),
            )
        })
        .collect();
    ordenados.sort_by_key(|x| x.0);

    let mut mapa: Vec<Json> = Vec::new();
    for (numero, titulo, cuerpo) in ordenados {
        let dups = duplicado(&titulo, &originales);
        if !dups.is_empty() {
            let nums: Vec<String> = dups.iter().take(3).map(|n| format!("#{n}")).collect();
            println!("  #{numero} omitido: posible duplicado en {} · {}", nums.join(", "), titulo.chars().take(60).collect::<String>());
            mapa.push(Json::obj(vec![
                ("local", Json::int(numero)),
                ("nueva", Json::Null),
                ("duplicado", Json::Arr(dups.into_iter().map(Json::int).collect())),
            ]));
            continue;
        }
        let cuerpo = adaptar(&cuerpo, &local, &original, &nota);
        if ensayo {
            println!("  #{numero} [ensayo] se crearía: {}", titulo.chars().take(60).collect::<String>());
            mapa.push(Json::obj(vec![("local", Json::int(numero)), ("nueva", Json::Null), ("ensayo", Json::Bool(true))]));
            continue;
        }
        match gh(&["issue", "create", "-R", &original, "--title", &titulo, "--body-file", "-"], Some(&cuerpo)) {
            Ok(salida) => {
                let nueva = salida.trim().lines().last().unwrap_or("").to_string();
                println!("  #{numero} → {nueva}");
                mapa.push(Json::obj(vec![("local", Json::int(numero)), ("nueva", Json::str(nueva))]));
                if borrar {
                    match gh(&["issue", "delete", &numero.to_string(), "-R", &local, "--yes"], None) {
                        Ok(_) => println!("     local #{numero} borrado"),
                        Err(e) => println!("     local #{numero} NO borrado: {e}"),
                    }
                }
            }
            Err(e) => {
                println!("  #{numero} FALLÓ: {e}");
                mapa.push(Json::obj(vec![("local", Json::int(numero)), ("nueva", Json::Null), ("error", Json::str(e))]));
            }
        }
    }
    let salida = std::path::Path::new(&copia).with_file_name(format!(
        "{}-traslado.json",
        std::path::Path::new(&copia).file_stem().unwrap_or_default().to_string_lossy()
    ));
    if std::fs::write(&salida, Json::Arr(mapa).to_pretty()).is_ok() {
        println!("mapa guardado en {}", salida.display());
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_palabras_se_normalizan() {
        let p = palabras("El editor de MPV y el reproductor no usan el mismo fichero");
        assert!(p.contains("editor"), "{p:?}");
        assert!(p.contains("reproductor"));
        assert!(p.contains("fichero"));
        // vacías y cortas fuera
        assert!(!p.contains("el"));
        assert!(!p.contains("no"));
    }

    #[test]
    fn los_acentos_no_separan_palabras() {
        assert_eq!(palabras("Misión técnica"), palabras("mision tecnica"));
        assert!(palabras("Misión").contains("mision"));
    }

    #[test]
    fn un_titulo_parecido_es_duplicado() {
        let orig = vec![
            Candidato { numero: 2, titulo: "Files saved by the editor never reach the MPV player".into(), estado: "OPEN".into() },
            Candidato { numero: 9, titulo: "Otra cosa completamente distinta del catálogo".into(), estado: "OPEN".into() },
        ];
        let d = duplicado("El editor de ficheros nunca llega al reproductor MPV", &orig);
        assert!(d.is_empty() || d == vec![2], "{d:?}");
        let d = duplicado("Files saved by the editor never reach the MPV player, again", &orig);
        assert_eq!(d, vec![2]);
    }

    #[test]
    fn un_titulo_sin_relacion_no_es_duplicado() {
        let orig = vec![Candidato { numero: 2, titulo: "Files saved by the editor never reach the MPV player".into(), estado: "OPEN".into() }];
        assert!(duplicado("Configuración del SDK de Android", &orig).is_empty());
    }

    #[test]
    fn el_cuerpo_se_adapta_al_original() {
        let r = adaptar("Ver https://github.com/Alex17273747576777/kisara/x", "Alex17273747576777/kisara", "ifritraen/kisara", "");
        // el cuerpo se adapta; la nota sí nombra el repo local, como en la versión Python
        assert!(r.contains("ifritraen/kisara/x"), "{r}");
        assert!(r.starts_with("> Trasladado desde una revisión en `Alex17273747576777/kisara`"), "{r}");
        let r2 = adaptar("cuerpo", "a/b", "c/d", "Nota propia");
        assert!(r2.starts_with("Nota propia\n\n"));
    }
}

//! censo_robusto.rs · motor del censo: registro, reintentos y checkpoints (CLI).
//!
//! Par Rust de `taller-herramientas/censo_robusto.py` (sobre el motor compartido
//! `taller_cargo::censo`, ver allí las desviaciones declaradas).
//! Qué hace: ejecuta el comando extra tras `--` con reintentos y timeout,
//! deja el registro JSONL y el checkpoint, y opcionalmente el SHA-256 de un
//! fichero. Sin comando, avisa y sale 2.
//! Uso: censo_robusto [--log F] [--nivel N] [--checkpoint F] [--hash F] [-- comando args...]
//! (La ayuda y los errores de uso son propios, no el texto de argparse.)

use std::path::PathBuf;
use std::process::ExitCode;
use taller_cargo::censo::{self, Checkpoint, Registro};
use taller_cargo::comun::Json;

const USO: &str = "usage: censo_robusto [-h] [--log LOG] [--nivel {DEBUG,INFO,WARN,ERROR}] [--checkpoint CHECKPOINT] [--hash HASH] [extra ...]\n\nmotor del censo: registro, reintentos y checkpoints\n\noptions:\n  --log LOG           log JSONL (defecto: censo.log.jsonl)\n  --nivel NIVEL       nivel mínimo del registro (defecto: INFO)\n  --checkpoint F      checkpoint JSON (defecto: censo.checkpoint.json)\n  --hash FICHERO      calcular el SHA-256 de este fichero al terminar\n  extra               comando a ejecutar (tras --, estilo REMAINDER)\n";

const LINEA_USO: &str = "usage: censo_robusto [-h] [--log LOG] [--nivel {DEBUG,INFO,WARN,ERROR}] [--checkpoint CHECKPOINT] [--hash HASH] [extra ...]";

#[derive(Debug, Clone, PartialEq)]
pub struct Opciones {
    pub log: String,
    pub nivel: String,
    pub checkpoint: String,
    pub hash: Option<String>,
    pub extra: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub enum Parseo {
    Ayuda,
    Uso(String),
    Ok(Opciones),
}

fn valor_tras(args: &[String], i: &mut usize, nombre: &str) -> Result<String, Parseo> {
    if *i + 1 >= args.len() {
        return Err(Parseo::Uso(format!(
            "censo_robusto: error: argument {nombre}: expected one argument"
        )));
    }
    *i += 1;
    Ok(args[*i].clone())
}

pub fn parsear(args: &[String]) -> Parseo {
    let mut o = Opciones {
        log: "censo.log.jsonl".to_string(),
        nivel: "INFO".to_string(),
        checkpoint: "censo.checkpoint.json".to_string(),
        hash: None,
        extra: Vec::new(),
    };
    let mut i = 0;
    while i < args.len() {
        let tok = &args[i];
        if tok == "--" {
            o.extra = args[i + 1..].to_vec();
            break;
        }
        if tok == "--help" || tok == "-h" {
            return Parseo::Ayuda;
        }
        let (nombre, inline): (&str, Option<String>) = match tok.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n, Some(v.to_string())),
            _ => (tok.as_str(), None),
        };
        match nombre {
            "--log" | "--nivel" | "--checkpoint" | "--hash" => {
                let valor = match inline {
                    Some(v) => v,
                    None => match valor_tras(args, &mut i, nombre) {
                        Ok(v) => v,
                        Err(e) => return e,
                    },
                };
                match nombre {
                    "--log" => o.log = valor,
                    "--nivel" => o.nivel = valor,
                    "--checkpoint" => o.checkpoint = valor,
                    _ => o.hash = Some(valor),
                }
            }
            _ => {
                if tok.starts_with('-') && tok.len() > 1 {
                    return Parseo::Uso(format!(
                        "censo_robusto: error: unrecognized arguments: {tok}"
                    ));
                }
                // Primer posicional: todo lo demás es el comando (REMAINDER).
                o.extra = args[i..].to_vec();
                break;
            }
        }
        i += 1;
    }
    if !censo::NIVELES.contains(&o.nivel.as_str()) {
        return Parseo::Uso(format!(
            "censo_robusto: error: argument --nivel: invalid choice: '{}' (choose from 'DEBUG', 'INFO', 'WARN', 'ERROR')",
            o.nivel
        ));
    }
    Parseo::Ok(o)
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
    let registro = match Registro::nuevo(PathBuf::from(&o.log).as_path(), &o.nivel) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("censo_robusto: error: {e}");
            return ExitCode::from(1);
        }
    };
    registro.info("inicio", &[("pid", Json::int(std::process::id() as i64))]);
    if !o.extra.is_empty() {
        let (codigo, _) = censo::ejecuta(&o.extra, &registro, censo::MAX_REINTENTOS, 120.0, &|s: f64| {
            std::thread::sleep(std::time::Duration::from_secs_f64(s.max(0.0)));
        });
        let estado = Json::obj(vec![
            (
                "comando",
                Json::Arr(o.extra.iter().map(|c| Json::str(c.clone())).collect()),
            ),
            ("codigo", Json::int(codigo as i64)),
            ("run_id", Json::str(registro.run_id.clone())),
        ]);
        if let Err(e) = Checkpoint::nuevo(PathBuf::from(&o.checkpoint).as_path()).guarda(&estado) {
            eprintln!("censo_robusto: error: no se pudo guardar el checkpoint: {e}");
            return ExitCode::from(1);
        }
        if let Some(hash) = &o.hash {
            let ruta_hash = PathBuf::from(hash);
            if ruta_hash.exists() {
                if let Some(sha) = censo::sha256_de(&ruta_hash) {
                    registro.info(
                        "hash",
                        &[("fichero", Json::str(hash.clone())), ("sha256", Json::str(sha))],
                    );
                }
            }
        }
        return ExitCode::from(if codigo == 0 { 0 } else { 1 });
    }
    registro.warn(
        "sin_comando",
        &[("nota", Json::str("usa: censo_robusto.py --log X -- comando args"))],
    );
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parsea_banderas_y_resto() {
        match parsear(&args(&["--log", "x.jsonl", "--nivel=WARN", "--", "echo", "hola"])) {
            Parseo::Ok(o) => {
                assert_eq!(o.log, "x.jsonl");
                assert_eq!(o.nivel, "WARN");
                assert_eq!(o.extra, vec!["echo".to_string(), "hola".to_string()]);
            }
            otro => panic!("esperaba Ok: {otro:?}"),
        }
    }

    #[test]
    fn el_primer_posicional_abre_el_resto() {
        match parsear(&args(&["echo", "--nivel", "WARN"])) {
            Parseo::Ok(o) => assert_eq!(o.extra, vec!["echo", "--nivel", "WARN"]),
            otro => panic!("esperaba Ok: {otro:?}"),
        }
        match parsear(&args(&[])) {
            Parseo::Ok(o) => {
                assert!(o.extra.is_empty());
                assert_eq!(o.log, "censo.log.jsonl");
            }
            otro => panic!("esperaba Ok: {otro:?}"),
        }
    }

    #[test]
    fn nivel_invalido_y_desconocido_son_uso() {
        assert!(matches!(parsear(&args(&["--nivel", "MALO"])), Parseo::Uso(_)));
        assert!(matches!(parsear(&args(&["--basura"])), Parseo::Uso(_)));
        assert!(matches!(parsear(&args(&["--log"])), Parseo::Uso(_)));
        assert_eq!(parsear(&args(&["--help"])), Parseo::Ayuda);
    }
}

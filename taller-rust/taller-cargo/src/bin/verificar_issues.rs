//! verificar_issues.rs · verificar issues antes de darlos por publicados (CLI).
//!
//! Par Rust de `equipo/habilidades/verificar_issues.py` (sobre el módulo
//! compartido `taller_cargo::verificar_issues` y el cliente `taller_cargo::gh`).
//! Uso posicional, como el original: verificar_issues [carpeta] [repo_local] [token] [repo]
//! Sin carpeta se usa `issues/`; sin repo local, el directorio actual.

use std::path::PathBuf;
use std::process::ExitCode;
use taller_cargo::comun::Json;
use taller_cargo::gh;
use taller_cargo::verificar_issues::{autoprueba, verificar, Resultado};

fn home_real() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--autoprueba") {
        return ExitCode::from(autoprueba() as u8);
    }
    let carpeta = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("issues"));
    let repo_local = args
        .get(2)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let token: Option<String> = args.get(3).cloned();
    let repo: Option<String> = args.get(4).cloned();
    let home = home_real();

    let comprobar = |run_id: &str| -> Option<bool> {
        let token_real = token.as_deref().unwrap_or("");
        let repo_real = repo.as_deref().unwrap_or("None");
        match gh::get(token_real, &format!("/repos/{repo_real}/actions/runs/{run_id}")) {
            Ok(run) => Some(matches!(
                run.get("conclusion"),
                Some(Json::Str(s)) if s == "success"
            )),
            Err(_) => None,
        }
    };

    let mut ficheros: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&carpeta) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "md").unwrap_or(false) {
                ficheros.push(p);
            }
        }
    }
    ficheros.sort();

    let mut total = Resultado::default();
    let mut salida = 0;
    for f in &ficheros {
        let datos = std::fs::read(f).unwrap_or_default();
        let cuerpo = String::from_utf8_lossy(&datos).to_string();
        let r = verificar(
            &cuerpo,
            &repo_local,
            &home,
            token.as_deref(),
            repo.as_deref(),
            &comprobar,
        );
        total.issues += 1;
        total.run_ok += r.run_ok;
        total.run_fallo += r.run_fallo;
        total.ruta_ok += r.ruta_ok;
        total.ruta_fallo += r.ruta_fallo;
        total.cifras_sin_respaldo += r.cifras_sin_respaldo;
        let nombre = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let estado = if r.run_fallo == 0 && r.ruta_fallo == 0 && r.cifras_sin_respaldo == 0 {
            "OK "
        } else {
            "REV"
        };
        println!(
            "{estado} {nombre}: runs {}✓/{}✗ · rutas {}✓/{}✗",
            r.run_ok, r.run_fallo, r.ruta_ok, r.ruta_fallo
        );
        for d in &r.detalles {
            println!("      {d}");
        }
        if r.run_fallo > 0 || r.ruta_fallo > 0 || r.cifras_sin_respaldo > 0 {
            salida = 1;
        }
    }
    println!(
        "\n{} issues · runs {}✓/{}✗ · rutas {}✓/{}✗ · tablas sin respaldo {}",
        total.issues,
        total.run_ok,
        total.run_fallo,
        total.ruta_ok,
        total.ruta_fallo,
        total.cifras_sin_respaldo
    );
    ExitCode::from(salida as u8)
}

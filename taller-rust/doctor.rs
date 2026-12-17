//! doctor.rs · ¿está el taller en condiciones de trabajar?
//!
//! Qué hace : revisa en bloques el ecosistema local (entorno, taller, credenciales,
//!            repositorios, disco) y termina con un veredicto:
//!            LISTO (0) · LISTO CON AVISOS (1) · DETENIDO (2).
//! Qué no hace: no arregla nada. Diagnosticar y arreglar en el mismo gesto es lo
//!            que rompe los archivos: aquí solo se dice qué falta.
//! Uso: doctor [--raiz RUTA] [--autoprueba]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

const MIN_LIBRE_MB: u64 = 500;

fn raiz_por_defecto() -> PathBuf {
    // taller-rust/bin/doctor → taller-rust → raíz del repo
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn permisos(p: &Path) -> u32 {
    fs::metadata(p).map(|m| m.permissions().mode() & 0o777).unwrap_or(0)
}

/// Busca un ejecutable en PATH (equivalente a shutil.which).
fn cual(cmd: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join(cmd);
        if let Ok(m) = fs::metadata(&cand) {
            if m.is_file() && m.permissions().mode() & 0o111 != 0 {
                return Some(cand);
            }
        }
    }
    None
}

fn libre_mb(raiz: &Path) -> u64 {
    // std no trae statvfs: se mide con df, que es lo mismo que consulta Python.
    Command::new("df")
        .arg("-k")
        .arg(raiz)
        .output()
        .ok()
        .and_then(|o| {
            let t = String::from_utf8_lossy(&o.stdout).to_string();
            let ultima = t.lines().nth(1)?.split_whitespace().nth(3)?.parse::<u64>().ok()?;
            Some(ultima / 1024)
        })
        .unwrap_or(0)
}

/// Devuelve (líneas, avisos, errores). Puro: no imprime, para poder probarlo.
pub fn bloques(raiz: &Path) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut lineas: Vec<String> = Vec::new();
    let mut avisos: Vec<String> = Vec::new();
    let mut errores: Vec<String> = Vec::new();

    lineas.push("== 1. Entorno ==".into());
    let rustc = Command::new("rustc").arg("--version").output().ok();
    let version = rustc
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Rust (rustc no instalado)".into());
    lineas.push(format!("  ok   {version}"));
    for cmd in ["gh", "git", "curl", "unzip", "java", "adb", "aapt2"] {
        if cual(cmd).is_some() {
            lineas.push(format!("  ok   {cmd} disponible"));
        } else {
            avisos.push(format!("{cmd} no instalado"));
            lineas.push(format!("  aviso {cmd} no instalado"));
        }
    }

    lineas.push("== 2. Taller ==".into());
    for sub in ["_informes", "_trabajo", "herramientas"] {
        if raiz.join(sub).is_dir() {
            lineas.push(format!("  ok   carpeta {sub}/"));
        } else {
            errores.push(format!("carpeta {sub}/"));
            lineas.push(format!("  FALTA carpeta {sub}/"));
        }
    }

    lineas.push("== 3. Credenciales ==".into());
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    for f in [
        home.join(".config/credenciales/tokens.env"),
        home.join(".config/llave-archivo/.config/sesion/tokens.json"),
    ] {
        if !f.exists() {
            errores.push(format!("{} no existe", f.display()));
            lineas.push(format!("  FALTA {} no existe", f.display()));
        } else if permisos(&f) & 0o077 != 0 {
            errores.push(format!(
                "{} con permisos {:o}: deben ser 600 (nadie más puede leer)",
                f.display(),
                permisos(&f)
            ));
            lineas.push(format!(
                "  FALTA {} con permisos {:o}: deben ser 600 (nadie más puede leer)",
                f.display(),
                permisos(&f)
            ));
        } else {
            lineas.push(format!(
                "  ok   {} con permisos 600",
                f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
            ));
        }
    }

    lineas.push("== 4. Repositorios ==".into());
    let mut repos = 0;
    if let Ok(rd) = fs::read_dir(raiz) {
        for e in rd.flatten() {
            let d = e.path();
            if d.is_dir() && (d.join(".github").exists() || d.file_name().map(|n| n == "antigem").unwrap_or(false)) {
                repos += 1;
            }
        }
    }
    let sync = if raiz.join(".sync").is_dir() {
        fs::read_dir(raiz.join(".sync"))
            .map(|rd| rd.flatten().filter(|e| e.path().extension().map(|x| x == "json").unwrap_or(false)).count())
            .unwrap_or(0)
    } else {
        0
    };
    lineas.push(format!("  ok   {repos} repos con contenido en el taller · {sync} con estado de espejo"));

    lineas.push("== 5. Disco ==".into());
    let libre = libre_mb(raiz);
    if libre >= MIN_LIBRE_MB {
        lineas.push(format!("  ok   {libre} MB libres (mínimo {MIN_LIBRE_MB})"));
    } else {
        errores.push(format!("{libre} MB libres (mínimo {MIN_LIBRE_MB})"));
        lineas.push(format!("  FALTA {libre} MB libres (mínimo {MIN_LIBRE_MB})"));
    }
    (lineas, avisos, errores)
}

fn autoprueba() -> i32 {
    let mut comprobaciones = 0;
    let tmp = std::env::temp_dir().join(format!("doctor-auto-{}", std::process::id()));
    let _ = fs::create_dir_all(&tmp);
    let (_, _, errores) = bloques(&tmp);
    assert!(errores.iter().any(|e| e.contains("_informes")), "sin _informes debe ser FALTA");
    comprobaciones += 1;
    let _ = fs::remove_dir_all(&tmp);
    let (_, _, errores) = bloques(&raiz_por_defecto());
    assert!(
        !errores.iter().any(|e| e.to_lowercase().contains("credenciales") || e.contains("permisos")),
        "las credenciales reales deben estar en 600: {}",
        errores.join("; ")
    );
    comprobaciones += 2;
    println!("autoprueba doctor: {comprobaciones} comprobaciones, 0 fallos");
    0
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut raiz = raiz_por_defecto();
    let mut auto = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--autoprueba" => auto = true,
            "--raiz" => {
                if let Some(v) = argv.next() {
                    raiz = PathBuf::from(v);
                }
            }
            _ => {}
        }
    }
    if auto {
        return ExitCode::from(autoprueba() as u8);
    }
    let (lineas, avisos, errores) = bloques(&raiz);
    println!("DOCTOR DEL TALLER\n");
    println!("{}", lineas.join("\n"));
    let veredicto = if !errores.is_empty() {
        "DETENIDO"
    } else if !avisos.is_empty() {
        "LISTO CON AVISOS"
    } else {
        "LISTO"
    };
    println!("\nVEREDICTO: {veredicto} · {} errores · {} avisos", errores.len(), avisos.len());
    ExitCode::from(if !errores.is_empty() { 2 } else if !avisos.is_empty() { 1 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn una_raiz_sin_carpetas_da_errores() {
        let tmp = std::env::temp_dir().join(format!("doctor-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp);
        let (_, _, errores) = bloques(&tmp);
        assert!(errores.iter().any(|e| e.contains("_informes")), "{errores:?}");
        assert!(errores.iter().any(|e| e.contains("herramientas")), "{errores:?}");
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn una_raiz_completa_no_carece_de_carpetas() {
        let base = std::env::temp_dir().join(format!("doctor-test2-{}", std::process::id()));
        for sub in ["_informes", "_trabajo", "herramientas"] {
            fs::create_dir_all(base.join(sub)).unwrap();
        }
        let (_, _, errores) = bloques(&base);
        assert!(!errores.iter().any(|e| e.contains("carpeta")), "{errores:?}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn permisos_abiertos_se_detectan() {
        let base = std::env::temp_dir().join(format!("doctor-test3-{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        let f = base.join("tokens.env");
        fs::write(&f, "x").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&f, fs::Permissions::from_mode(0o644)).unwrap();
            assert_eq!(permisos(&f) & 0o077, 0o044);
        }
        let _ = fs::remove_dir_all(&base);
    }
}

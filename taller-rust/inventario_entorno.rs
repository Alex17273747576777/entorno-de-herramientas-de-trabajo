//! inventario_entorno.rs · el inventario del entorno se genera, nunca se recuerda.
//!
//! Qué hace : sondea los comandos y paquetes Python disponibles AHORA y escribe
//!            INVENTARIO-ENTORNO.md con fecha, ruta y versión de cada uno.
//! Por qué  : la información «de memoria» envejece y se vuelve falsa; la generada
//!            en el momento no. Para actualizarla: volver a ejecutar este programa.
//! Qué no hace: no instala nada y no opina; solo mide lo que hay.
//! Uso: inventario_entorno [--autoprueba] [--salida FICHERO.md]

mod comun;

use comun::{corre, cual};
use std::path::PathBuf;
use std::process::ExitCode;

const COMANDOS: &[(&str, &[&str])] = &[
    ("python", &["--version"]),
    ("pip", &["--version"]),
    ("git", &["--version"]),
    ("gh", &["--version"]),
    ("curl", &["--version"]),
    ("unzip", &["-v"]),
    ("java", &["--version"]),
    ("javac", &["--version"]),
    ("adb", &["--version"]),
    ("aapt2", &["version"]),
    ("sqlite3", &["--version"]),
    ("jq", &["--version"]),
    ("fd", &["--version"]),
    ("rg", &["--version"]),
    ("ffmpeg", &["-version"]),
    ("yt-dlp", &["--version"]),
    ("codex", &["--version"]),
    ("opencode", &["--version"]),
    ("rustc", &["--version"]),
    ("cargo", &["--version"]),
    ("shellcheck", &["--version"]),
    ("flake8", &["--version"]),
    ("pytest", &["--version"]),
    ("node", &["--version"]),
    ("npm", &["--version"]),
];
const PAQUETES: &[&str] = &[
    "jsonschema", "mcp", "pytest", "tzdata", "numpy", "scipy", "pillow", "cryptography", "bcrypt",
    "yt-dlp", "yt_dlp",
];

/// (ruta, primera línea de versión) o (None, None) si no existe.
fn version(cmd: &str) -> (Option<PathBuf>, Option<String>) {
    let Some(ruta) = cual(cmd) else { return (None, None) };
    let args = COMANDOS.iter().find(|(c, _)| *c == cmd).map(|(_, a)| *a).unwrap_or(&[]);
    let (_, salida) = corre(cmd, args);
    (Some(ruta), Some(salida.first().cloned().unwrap_or_else(|| "?".into())))
}

fn paquete(nombre: &str) -> Option<String> {
    let codigo = format!("import importlib.metadata as m; print(m.version('{nombre}'))");
    let (bien, salida) = corre("python", &["-c", &codigo]);
    if bien {
        salida.first().filter(|s| !s.trim().is_empty()).map(|s| s.trim().to_string())
    } else {
        None
    }
}

pub fn generar() -> String {
    let hoy = corre("date", &["+%F"]).1.first().cloned().unwrap_or_else(|| "?".into());
    let mut filas = Vec::new();
    for (cmd, _) in COMANDOS {
        let (ruta, ver) = version(cmd);
        let hay = if ruta.is_some() { "✓" } else { "✗" };
        let r = ruta.map(|p| p.display().to_string()).unwrap_or_else(|| "no instalado".into());
        let r: String = r.chars().take(52).collect();
        let v: String = ver.unwrap_or_else(|| "·".into()).chars().take(60).collect();
        filas.push((cmd.to_string(), hay, r, v));
    }
    let mut lineas = vec![
        format!("# Inventario del entorno · generado el {hoy}"),
        String::new(),
        "> Generado por `taller-rust/inventario_entorno.rs`. **No editar a mano**: se regenera.".to_string(),
        String::new(),
        "## Comandos".to_string(),
        String::new(),
        "| comando | hay | ruta | versión |".to_string(),
        "|---|---|---|---|".to_string(),
    ];
    for (c, e, r, v) in &filas {
        lineas.push(format!("| {c} | {e} | `{r}` | {v} |"));
    }
    lineas.extend(["".to_string(), "## Paquetes de Python".to_string(), "".to_string(), "| paquete | versión |".to_string(), "|---|---|".to_string()]);
    for p in PAQUETES {
        let v = paquete(p).unwrap_or_else(|| "no instalado".into());
        lineas.push(format!("| {p} | {v} |"));
    }
    let faltan: Vec<&str> = filas.iter().filter(|(_, e, _, _)| *e == "✗").map(|(c, _, _, _)| c.as_str()).collect();
    let resumen = if faltan.is_empty() {
        format!("**Resumen:** {} de {} comandos presentes · ninguno falta", filas.len(), filas.len())
    } else {
        format!("**Resumen:** {} de {} comandos presentes · faltan: {}", filas.len() - faltan.len(), filas.len(), faltan.join(", "))
    };
    lineas.extend([String::new(), resumen, String::new()]);
    lineas.join("\n")
}

fn autoprueba() -> i32 {
    let mut comprobaciones = 0;
    let (ruta, _) = version("python");
    assert!(ruta.is_some(), "python debe existir en este entorno");
    comprobaciones += 1;
    let (ruta_no, ver_no) = version("comando_que_no_existe_xyz");
    assert!(ruta_no.is_none() && ver_no.is_none(), "un comando inexistente debe dar None, no una versión inventada");
    comprobaciones += 1;
    let ok = paquete("jsonschema").is_some();
    let texto = generar();
    assert!(texto.contains("| python | ✓ |") && texto.contains("# Inventario del entorno"), "el inventario debe listar python");
    assert!(!texto.contains("comando_que_no_existe_xyz"), "lo que no existe no se inventa");
    comprobaciones += 2;
    println!("autoprueba inventario: {comprobaciones}/4 · jsonschema instalado: {}", if ok { "True" } else { "False" });
    0
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut auto = false;
    let mut salida = PathBuf::from("INVENTARIO-ENTORNO.md");
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--autoprueba" => auto = true,
            "--salida" => {
                if let Some(v) = argv.next() {
                    salida = PathBuf::from(v);
                }
            }
            _ => {}
        }
    }
    if auto {
        return ExitCode::from(autoprueba() as u8);
    }
    match std::fs::write(&salida, generar()) {
        Ok(_) => {
            println!("inventario escrito en {}", salida.display());
            ExitCode::from(0)
        }
        Err(e) => {
            println!("no se pudo escribir {}: {e}", salida.display());
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_comando_real_tiene_ruta_y_version() {
        let (ruta, ver) = version("git");
        assert!(ruta.is_some(), "git debe existir en este entorno");
        assert!(ver.is_some());
    }

    #[test]
    fn un_comando_inexistente_no_inventa_nada() {
        let (ruta, ver) = version("comando_que_no_existe_xyz");
        assert_eq!(ruta, None);
        assert_eq!(ver, None);
    }

    #[test]
    fn el_inventario_se_genera_con_su_formato() {
        let t = generar();
        assert!(t.starts_with("# Inventario del entorno · generado el "), "{}", &t[..60.min(t.len())]);
        assert!(t.contains("| comando | hay | ruta | versión |"));
        assert!(t.contains("| git | ✓ |"));
        assert!(t.contains("## Paquetes de Python"));
        assert!(t.contains("**Resumen:**"));
    }

    #[test]
    fn un_paquete_inexistente_no_se_inventa() {
        assert_eq!(paquete("paquete-que-no-existe-xyz-123"), None);
    }
}

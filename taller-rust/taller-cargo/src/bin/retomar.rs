//! retomar.rs · lo primero que se ejecuta al volver de una pausa o un apagón.
//!
//! Qué hace (en orden, siempre):
//!   1. Verifica el entorno con el portero (lo reutiliza: no lo reimplementa).
//!   2. Verifica EN PARALELO todas las publicaciones con el validador del molde.
//!   3. Con --tareas: relanza desacoplado lo que falte (toolchain si no hay java; espejo si
//!      su estado tiene más de 24 h), porque en este entorno los procesos no sobreviven.
//!   4. Deja un checkpoint fechado en ~/.taller-checkpoint.json.
//!
//! Qué no hace: no inventa resultados; lo que falta se dice y se queda como pendiente.
//!
//! Uso: retomar [--tareas]

use taller_cargo::comun;
use comun::Json;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{Duration, SystemTime};

/// Topes por tipo de pieza: META 0–48000; PRIVADA y pública 50000–84000.
pub fn topes(nombre: &str) -> (usize, usize) {
    if nombre.contains("META") {
        (0, 48000)
    } else {
        (50000, 84000)
    }
}

/// Horas completas entre `mtime` y `ahora` (0 si no hay fecha).
pub fn edad_horas(mtime: Option<SystemTime>, ahora: SystemTime) -> u64 {
    match mtime.and_then(|m| ahora.duration_since(m).ok()) {
        Some(d) => d.as_secs() / 3600,
        None => 0,
    }
}

pub fn checkpoint_json(ahora: &str, entorno: &str, publicaciones: &[String]) -> Json {
    Json::obj(vec![
        ("fecha", Json::str(ahora.to_string())),
        ("entorno", Json::str(entorno.to_string())),
        ("publicaciones", Json::Arr(publicaciones.iter().cloned().map(Json::str).collect())),
    ])
}

fn binario(nombre: &str) -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(nombre)))
        .unwrap_or_else(|| PathBuf::from(nombre))
}

fn espera_real(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// Valida cada publicación en paralelo (hasta `trabajadores` a la vez) y devuelve una línea
/// ordenada por fichero: «nombre: VERDE» o «nombre: ROJO: …».
pub fn valida_publicaciones(dir: &Path, validador: &Path, trabajadores: usize) -> Vec<String> {
    let mut ficheros: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().map(|x| x == "md").unwrap_or(false))
            .filter(|p| !p.file_name().map(|n| n.to_string_lossy().contains("comentario")).unwrap_or(false))
            .collect(),
        Err(_) => return Vec::new(),
    };
    ficheros.sort();
    let mut salida: Vec<String> = Vec::new();
    for trozo in ficheros.chunks(trabajadores.max(1)) {
        let manejos: Vec<_> = trozo
            .iter()
            .map(|f| {
                let f = f.clone();
                let validador = validador.to_path_buf();
                std::thread::spawn(move || {
                    let nombre = f.file_name().unwrap_or_default().to_string_lossy().to_string();
                    let (min, max) = topes(&nombre);
                    let r = Command::new(&validador)
                        .arg(&f)
                        .args(["--minimo", &min.to_string(), "--maximo", &max.to_string()])
                        .output();
                    let texto = match r {
                        Ok(o) => format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)),
                        Err(e) => return format!("{nombre}: ERROR {e}"),
                    };
                    let linea = texto
                        .lines()
                        .find(|l| l.contains("VERDE") || l.contains("ROJO"))
                        .unwrap_or("SIN RESULTADO")
                        .trim()
                        .to_string();
                    format!("{nombre}: {linea}")
                })
            })
            .collect();
        for m in manejos {
            if let Ok(l) = m.join() {
                salida.push(l);
            }
        }
    }
    salida.sort();
    salida
}

fn anota_tareas(java: bool, estado_espejo: &Path) {
    if !java {
        println!("  java no está: relanzo la toolchain desacoplada");
        let _ = Command::new("sh")
            .arg("-c")
            .arg("setsid nohup bash -c 'pkg install -y zig ripgrep' > /dev/null 2>&1 &")
            .spawn();
    } else {
        println!("  java presente: nada que relanzar de la toolchain");
    }
    if estado_espejo.is_file() {
        let edad = edad_horas(std::fs::metadata(estado_espejo).and_then(|m| m.modified()).ok(), SystemTime::now());
        println!("  espejo: última lectura hace {edad} h");
        if edad >= 24 {
            println!("  → más de 24 h: relanzo el espejo desacoplado");
            let base = estado_espejo.parent().and_then(|p| p.parent()).unwrap_or(Path::new("."));
            let _ = Command::new("sh")
                .arg("-c")
                .arg(format!(
                    "cd '{}' && ESPEJO_TOKENS=\"$HOME/.config/llave-archivo/.config/sesion/tokens.json\" setsid nohup python3 espejos/espejo.py actualizar > \"$HOME/espejo-reanudado.log\" 2>&1 &",
                    base.display()
                ))
                .spawn();
        }
    }
}

fn main() -> ExitCode {
    let con_tareas = std::env::args().any(|a| a == "--tareas");
    let ahora = chrono::Utc::now().to_rfc3339();
    let taller = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let trabajo = taller.join("_trabajo");
    let _ = std::fs::create_dir_all(&trabajo);

    // 1 · entorno con el portero ya migrado
    println!("== 1 · entorno ({ahora}) ==");
    let portero = binario("portero-taller");
    let entorno = match Command::new(&portero).output() {
        Ok(o) => {
            let mut texto = String::from_utf8_lossy(&o.stdout).to_string();
            texto.push_str(&String::from_utf8_lossy(&o.stderr));
            let _ = std::fs::write(trabajo.join("portero-ultimo.log"), &texto);
            if o.status.success() { "LISTO".to_string() } else { "CON FALLOS".to_string() }
        }
        Err(e) => {
            println!("  no se pudo ejecutar el portero ({}): {e}", portero.display());
            "CON FALLOS".to_string()
        }
    };
    println!("  → {entorno}");

    // 2 · publicaciones en paralelo con el validador ya migrado
    println!("== 2 · publicaciones, en paralelo ==");
    let guia = PathBuf::from(std::env::var("GUIA_DIR").unwrap_or_else(|_| {
        format!("{}/projects/guia-bandita", std::env::var("HOME").unwrap_or_default())
    }));
    let mut publicaciones = Vec::new();
    if guia.join("publicaciones").is_dir() {
        let validador = binario("validar_publicacion");
        publicaciones = valida_publicaciones(&guia.join("publicaciones"), &validador, 6);
        let texto = publicaciones.join("\n") + "\n";
        let _ = std::fs::write(trabajo.join("publicaciones-ultimo.txt"), &texto);
        for l in &publicaciones {
            println!("  {l}");
        }
    } else {
        println!("  (no hay carpeta de publicaciones)");
    }

    // 3 · tareas de fondo
    println!("== 3 · tareas de fondo ==");
    if con_tareas {
        let java = comun::cual("java").is_some();
        let estado_espejo = PathBuf::from(
            std::env::var("ESPEJO_ESTADO")
                .unwrap_or_else(|_| format!("{}/projects/audit/espacio-trabajo/espejos/estado.json", std::env::var("HOME").unwrap_or_default())),
        );
        anota_tareas(java, &estado_espejo);
    } else {
        println!("  (omitido: usa --tareas para relanzar lo que falte)");
    }

    // 4 · checkpoint
    let ckpt = PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".taller-checkpoint.json");
    let doc = checkpoint_json(&ahora, &entorno, &publicaciones);
    let _ = std::fs::write(&ckpt, doc.to_pretty());
    println!("== 4 · checkpoint escrito en {} ==", ckpt.display());
    espera_real(0);
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    #[test]
    fn los_topes_dependen_del_sufijo() {
        assert_eq!(topes("01-empezar-aqui-META.md"), (0, 48000));
        assert_eq!(topes("01-empezar-aqui-PRIVADA.md"), (50000, 84000));
        assert_eq!(topes("01-empezar-aqui.md"), (50000, 84000));
    }

    #[test]
    fn la_edad_se_mide_en_horas() {
        let ahora = UNIX_EPOCH + Duration::from_secs(100_000);
        assert_eq!(edad_horas(Some(UNIX_EPOCH + Duration::from_secs(10_000)), ahora), 25);
        assert_eq!(edad_horas(None, ahora), 0);
        // fecha futura: 0, no un número negativo desbordado
        assert_eq!(edad_horas(Some(ahora + Duration::from_secs(50)), ahora), 0);
    }

    #[test]
    fn el_checkpoint_tiene_sus_tres_campos() {
        let d = checkpoint_json("2026-12-18T10:00:00Z", "LISTO", &["a.md: VERDE".to_string()]);
        assert_eq!(d.get("fecha").and_then(Json::as_str), Some("2026-12-18T10:00:00Z"));
        assert_eq!(d.get("entorno").and_then(Json::as_str), Some("LISTO"));
        match d.get("publicaciones") {
            Some(Json::Arr(a)) => assert_eq!(a.len(), 1),
            _ => panic!("sin publicaciones"),
        }
    }

    #[test]
    fn la_validacion_en_paralelo_reutiliza_el_binario() {
        let base = std::env::temp_dir().join(format!("retomar-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        for n in ["a.md", "b-PRIVADA.md", "c-META.md"] {
            std::fs::write(base.join(n), "x").unwrap();
        }
        // un validador falso que dice VERDE y anota sus argumentos
        let falso = base.join("validador-falso.sh");
        std::fs::write(&falso, "#!/bin/sh\necho \"VERDE con $*\"\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&falso, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let r = valida_publicaciones(&base, &falso, 3);
        assert_eq!(r.len(), 3);
        assert!(r.iter().all(|l| l.contains("VERDE")), "{r:?}");
        let meta = r.iter().find(|l| l.starts_with("c-META")).unwrap();
        assert!(meta.contains("--minimo 0 --maximo 48000"), "{meta}");
        let privada = r.iter().find(|l| l.starts_with("b-PRIVADA")).unwrap_or(r.iter().find(|l| l.starts_with("b-PRIVADA")).unwrap());
        assert!(privada.contains("--minimo 50000 --maximo 84000"), "{privada}");
        let _ = std::fs::remove_dir_all(&base);
    }
}

//! habilidades.rs · maestro de habilidades: ninguna herramienta sin prueba, ninguna regla sin dueño.
//!
//! Par Rust de `equipo/habilidades/habilidades.py` (misma salida y mismo código
//! de salida sobre el alcance declarado abajo).
//! Qué hace: inventaría las 11 habilidades del mapa y demuestra su estado
//! ejecutando — MEDIDA (su script responde a `--autoprueba`), DECLARADA (hay
//! script pero sin autoprueba), PAPEL (solo documento) o ROTA (la autoprueba
//! falla). Con `--rapido` no ejecuta nada y las marca MEDIDA «no ejecutada»;
//! con `--json` imprime el inventario y sale 0 siempre, como el Python.
//! Qué no hace: no sustituye a los scripts del kit —los ejecuta igual que el
//! Python (`python3` en el PATH sobre `equipo/habilidades/*.py`, cwd en el kit),
//! incluido `habilidades.py` para H-N10. La carpeta del kit se resuelve desde
//! el ejecutable (`taller-rust/bin/../../equipo/habilidades`) o desde el entorno
//! `HABILIDADES_KIT`; el Python usa el directorio del propio script.
//! Desviación declarada: si la autoprueba de un script pasa el límite de 120 s,
//! se le mata y la habilidad queda ROTA con lo que hubiera salido; el Python
//! levantaría `TimeoutExpired` y tronaría. Sin `python3` en el PATH, toda
//! autoprueba ejecutada queda ROTA con «(sin salida)» (el Python tronaría al
//! lanzar el subproceso).
//! Uso: habilidades [--rapido] [--json] | --autoprueba | --help

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

/// La docstring del Python, tal cual: `--help` la imprime y sale 0.
const AYUDA: &str = r#"MAESTRO DE HABILIDADES · ninguna herramienta sin prueba, ninguna regla sin dueño.

Nace de dos fallos propios:
  · `test_guard.py` decía «OK» sin ejecutar nada: una herramienta sin autoprueba miente.
  · HABILIDADES-NUEVAS.md declaraba 8 habilidades y solo una tenía código que las hiciera cumplir.
    Una regla que solo vive en un documento no se aplica sola: se olvida.

Este maestro obliga a que cada habilidad esté en uno de tres estados, y lo demuestra ejecutando:
  MEDIDA   hay script y su --autoprueba pasa            (la mejor)
  DECLARADA hay script pero sin autoprueba              (avisada, no bloquea)
  PAPEL    solo está escrita en el documento            (deuda visible)

Uso:
    python3 habilidades.py               # inventario + ejecuta todas las autopruebas
    python3 habilidades.py --json        # inventario en JSON
    python3 habilidades.py --autoprueba  # se prueba a sí mismo
"#;

/// Mapa: habilidad -> script que la hace cumplir. Si no hay script, es PAPEL.
pub const MAPA: &[(&str, Option<&str>)] = &[
    ("H-N01 taller en /var/tmp", Some("escanear.py")),
    ("H-N02 tres lecturas antes de decir «sincronizado»", Some("espejar.py")),
    ("H-N05 no hay push sin comprobación por API", Some("espejar.py")),
    ("H-N06 el criterio es «las capturas son distintas»", None),
    ("H-N07 ningún verde falso", Some("verificar.py")),
    ("H-N08 escanear antes de empezar", Some("escanear.py")),
    ("H-N09 el SDK nunca dentro de /home/user", Some("escanear.py")),
    ("H-N10 herramienta repetida = script en el kit", Some("habilidades.py")),
    ("H-N11 toda herramienta responde a --autoprueba", Some("gh.py")),
    ("H-N12 toda cifra de un issue lleva su run", Some("verificar_issues.py")),
    ("H-N13 el cierre no exige token para lo comprobable", Some("cierre.py")),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Fila {
    pub habilidad: String,
    pub estado: String,
    pub detalle: String,
}

/// Los scripts del kit por su stem, fuera `tokens` y `__init__` (como el Python).
pub fn scripts(kit: &Path) -> BTreeMap<String, PathBuf> {
    let mut mapa = BTreeMap::new();
    if let Ok(rd) = std::fs::read_dir(kit) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "py").unwrap_or(false) {
                if let Some(stem) = p.file_stem().map(|s| s.to_string_lossy().to_string()) {
                    if stem != "tokens" && stem != "__init__" {
                        mapa.insert(stem, p);
                    }
                }
            }
        }
    }
    mapa
}

pub fn tiene_autoprueba(ruta: &Path) -> bool {
    match std::fs::read(ruta) {
        Ok(b) => String::from_utf8_lossy(&b).contains("--autoprueba"),
        Err(_) => false,
    }
}

/// Corre un hijo capturando stdout+stderr concatenados, con límite de tiempo.
/// Devuelve (código, salida); código -1 si no arrancó o pasó el límite.
fn correr(python: &str, programa: &Path, args: &[&str], cwd: &Path, timeout_s: u64) -> (i32, String) {
    let mut cmd = Command::new(python);
    cmd.arg(programa)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .current_dir(cwd);
    let mut hijo = match cmd.spawn() {
        Ok(h) => h,
        Err(_) => return (-1, String::new()),
    };
    let mut so = hijo.stdout.take();
    let mut se = hijo.stderr.take();
    let th_out = std::thread::spawn(move || {
        let mut b = Vec::new();
        if let Some(s) = so.as_mut() {
            let _ = s.read_to_end(&mut b);
        }
        b
    });
    let th_err = std::thread::spawn(move || {
        let mut b = Vec::new();
        if let Some(s) = se.as_mut() {
            let _ = s.read_to_end(&mut b);
        }
        b
    });
    let inicio = Instant::now();
    let estado = loop {
        match hijo.try_wait() {
            Ok(Some(e)) => break Some(e),
            Ok(None) => {
                if inicio.elapsed() > Duration::from_secs(timeout_s) {
                    let _ = hijo.kill();
                    let _ = hijo.wait();
                    break None;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => break None,
        }
    };
    let out = th_out.join().unwrap_or_default();
    let err = th_err.join().unwrap_or_default();
    let mut salida = String::from_utf8_lossy(&out).to_string();
    salida.push_str(&String::from_utf8_lossy(&err));
    let codigo = match estado {
        Some(e) => match e.code() {
            Some(c) => c,
            None => {
                #[cfg(unix)]
                {
                    use std::os::unix::process::ExitStatusExt;
                    match e.signal() {
                        Some(s) => -s,
                        None => -1,
                    }
                }
                #[cfg(not(unix))]
                {
                    -1
                }
            }
        },
        None => -1,
    };
    (codigo, salida)
}

/// Como el Python: última línea de la salida recortada, o «(sin salida)».
pub fn ejecutar_autoprueba(kit: &Path, python: &str, ruta: &Path) -> (bool, String) {
    let (cod, salida) = correr(python, ruta, &["--autoprueba"], kit, 120);
    let ultima = salida.trim().lines().last().unwrap_or("(sin salida)");
    (cod == 0, ultima.to_string())
}

pub fn inventario(kit: &Path, python: &str, ejecutar: bool) -> Vec<Fila> {
    let dispo = scripts(kit);
    let mut filas = Vec::new();
    for (habilidad, script) in MAPA {
        let Some(script) = script else {
            filas.push(Fila {
                habilidad: (*habilidad).to_string(),
                estado: "PAPEL".to_string(),
                detalle: "sin script".to_string(),
            });
            continue;
        };
        let stem = script.replace(".py", "");
        let Some(ruta) = dispo.get(&stem) else {
            filas.push(Fila {
                habilidad: (*habilidad).to_string(),
                estado: "PAPEL".to_string(),
                detalle: format!("falta {script}"),
            });
            continue;
        };
        if !tiene_autoprueba(ruta) {
            filas.push(Fila {
                habilidad: (*habilidad).to_string(),
                estado: "DECLARADA".to_string(),
                detalle: format!("{script} sin autoprueba"),
            });
            continue;
        }
        if ejecutar {
            let (ok, detalle) = ejecutar_autoprueba(kit, python, ruta);
            filas.push(Fila {
                habilidad: (*habilidad).to_string(),
                estado: if ok { "MEDIDA" } else { "ROTA" }.to_string(),
                detalle,
            });
        } else {
            filas.push(Fila {
                habilidad: (*habilidad).to_string(),
                estado: "MEDIDA".to_string(),
                detalle: "no ejecutada".to_string(),
            });
        }
    }
    filas
}

/// Los primeros `n` caracteres (los puntos de código del Python al cortar `[:n]`).
pub fn recortar(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn imprimir(filas: &[Fila]) -> i32 {
    let mut conteo: BTreeMap<&str, usize> = BTreeMap::new();
    println!("=== INVENTARIO DE HABILIDADES");
    for f in filas {
        *conteo.entry(f.estado.as_str()).or_insert(0) += 1;
        let marca = match f.estado.as_str() {
            "MEDIDA" => "OK  ",
            "DECLARADA" => "AVISO",
            "PAPEL" => "PAPEL",
            "ROTA" => "ROTA ",
            otro => otro,
        };
        println!(
            "  [{marca}] {:<52} {}",
            recortar(&f.habilidad, 52),
            recortar(&f.detalle, 46)
        );
    }
    let partes: Vec<String> = conteo.iter().map(|(k, v)| format!("{k} {v}")).collect();
    println!("\n  {} habilidades · {}", filas.len(), partes.join(" · "));
    if conteo.contains_key("ROTA") || conteo.contains_key("PAPEL") {
        1
    } else {
        0
    }
}

pub fn autoprueba(kit: &Path, python: &str) -> i32 {
    let mut fallos = 0;
    let filas = inventario(kit, python, false);
    if filas.is_empty() {
        println!("  FALLO: inventario vacío");
        fallos += 1;
    }
    if !tiene_autoprueba(&kit.join("escanear.py")) {
        println!("  FALLO: no ve la autoprueba de escanear.py");
        fallos += 1;
    }
    if !filas.iter().any(|f| f.estado == "PAPEL") {
        println!("  FALLO: no marca ninguna habilidad como PAPEL (H-N06 debería serlo)");
        fallos += 1;
    }
    let del_mapa: Vec<&str> = MAPA.iter().map(|(h, _)| *h).collect();
    let del_inv: Vec<&str> = filas.iter().map(|f| f.habilidad.as_str()).collect();
    if del_mapa != del_inv {
        println!("  FALLO: el mapa y el inventario no coinciden");
        fallos += 1;
    }
    println!("  autoprueba habilidades: 4 comprobaciones, {fallos} fallos");
    if fallos == 0 {
        0
    } else {
        1
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// `json.dumps(filas, indent=2, ensure_ascii=False)` del Python.
pub fn a_json(filas: &[Fila]) -> String {
    if filas.is_empty() {
        return "[]".to_string();
    }
    let mut s = String::from("[");
    for (i, f) in filas.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "\n  {{\n    \"habilidad\": \"{}\",\n    \"estado\": \"{}\",\n    \"detalle\": \"{}\"\n  }}",
            escape_json(&f.habilidad),
            escape_json(&f.estado),
            escape_json(&f.detalle)
        ));
    }
    s.push_str("\n]");
    s
}

pub fn kit_por_defecto() -> PathBuf {
    if let Ok(env) = std::env::var("HABILIDADES_KIT") {
        if !env.is_empty() {
            return PathBuf::from(env);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(bin) = exe.parent() {
            if let Some(taller) = bin.parent() {
                let candidato = taller
                    .parent()
                    .unwrap_or(taller)
                    .join("equipo")
                    .join("habilidades");
                if candidato.is_dir() {
                    return candidato;
                }
            }
        }
    }
    let relativo = PathBuf::from("equipo/habilidades");
    if relativo.is_dir() {
        return relativo;
    }
    relativo
    // Nota: el python no se resuelve aquí; se usa `python3` del PATH.
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().to_string())
        .collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{AYUDA}");
        println!();
        return ExitCode::from(0);
    }
    let kit = kit_por_defecto();
    let python = "python3";
    if args.iter().any(|a| a == "--autoprueba") {
        return ExitCode::from(autoprueba(&kit, python) as u8);
    }
    let filas = inventario(&kit, python, !args.iter().any(|a| a == "--rapido"));
    if args.iter().any(|a| a == "--json") {
        println!("{}", a_json(&filas));
        return ExitCode::from(0);
    }
    ExitCode::from(imprimir(&filas) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kit_falso(tag: &str, ficheros: &[(&str, &str)]) -> PathBuf {
        let base = std::env::temp_dir().join(format!("habilidades-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        for (nombre, contenido) in ficheros {
            std::fs::write(base.join(nombre), contenido).unwrap();
        }
        base
    }

    const CON_AUTO: &str = "import sys\nif '--autoprueba' in sys.argv:\n    print('autoprueba ok')\n";
    const SIN_AUTO: &str = "print('sin autoprueba')\n";

    #[test]
    fn el_mapa_tiene_las_once_y_el_papel() {
        assert_eq!(MAPA.len(), 11);
        let kit = kit_falso("mapa", &[("escanear.py", CON_AUTO)]);
        let filas = inventario(&kit, "python3", false);
        assert_eq!(filas.len(), 11);
        let papel = filas.iter().find(|f| f.habilidad.starts_with("H-N06")).unwrap();
        assert_eq!(papel.estado, "PAPEL");
        assert_eq!(papel.detalle, "sin script");
        let falta = filas.iter().find(|f| f.habilidad.starts_with("H-N13")).unwrap();
        assert_eq!(falta.estado, "PAPEL");
        assert_eq!(falta.detalle, "falta cierre.py");
        let _ = std::fs::remove_dir_all(&kit);
    }

    #[test]
    fn declarada_cuando_el_script_no_tiene_autoprueba() {
        let kit = kit_falso("declarada", &[("escanear.py", SIN_AUTO), ("verificar.py", SIN_AUTO)]);
        let filas = inventario(&kit, "python3", false);
        let h07 = filas.iter().find(|f| f.habilidad.starts_with("H-N07")).unwrap();
        assert_eq!(h07.estado, "DECLARADA");
        assert_eq!(h07.detalle, "verificar.py sin autoprueba");
        let _ = std::fs::remove_dir_all(&kit);
    }

    #[test]
    fn ejecutando_marca_medida_y_rota() {
        let mal = "import sys\nif '--autoprueba' in sys.argv:\n    print('fallo a proposito')\n    sys.exit(3)\n";
        let kit = kit_falso(
            "ejecuta",
            &[
                ("escanear.py", CON_AUTO),
                ("espejar.py", mal),
                ("verificar.py", CON_AUTO),
                ("habilidades.py", CON_AUTO),
                ("gh.py", CON_AUTO),
                ("verificar_issues.py", CON_AUTO),
                ("cierre.py", CON_AUTO),
            ],
        );
        let filas = inventario(&kit, "python3", true);
        let h01 = filas.iter().find(|f| f.habilidad.starts_with("H-N01")).unwrap();
        assert_eq!(h01.estado, "MEDIDA");
        assert_eq!(h01.detalle, "autoprueba ok");
        let h02 = filas.iter().find(|f| f.habilidad.starts_with("H-N02")).unwrap();
        assert_eq!(h02.estado, "ROTA");
        assert_eq!(h02.detalle, "fallo a proposito");
        let vacio = "import sys\nif '--autoprueba' in sys.argv:\n    pass\n";
        std::fs::write(kit.join("verificar.py"), vacio).unwrap();
        let (ok, detalle) = ejecutar_autoprueba(&kit, "python3", &kit.join("verificar.py"));
        assert!(ok);
        assert_eq!(detalle, "(sin salida)");
        let _ = std::fs::remove_dir_all(&kit);
    }

    #[test]
    fn imprimir_devuelve_1_si_hay_papel_o_rota() {
        let sana = vec![Fila {
            habilidad: "H-X".to_string(),
            estado: "MEDIDA".to_string(),
            detalle: "ok".to_string(),
        }];
        assert_eq!(imprimir(&sana), 0);
        let mut con_papel = sana.clone();
        con_papel.push(Fila {
            habilidad: "H-Y".to_string(),
            estado: "PAPEL".to_string(),
            detalle: "sin script".to_string(),
        });
        assert_eq!(imprimir(&con_papel), 1);
    }

    #[test]
    fn recortar_y_json_como_el_python() {
        assert_eq!(recortar("abcdef", 3), "abc");
        assert_eq!(recortar("entia«x»", 6), "entia«");
        let filas = vec![Fila {
            habilidad: "H-N01 taller en /var/tmp".to_string(),
            estado: "MEDIDA".to_string(),
            detalle: "no ejecutada".to_string(),
        }];
        let esperado = "[\n  {\n    \"habilidad\": \"H-N01 taller en /var/tmp\",\n    \"estado\": \"MEDIDA\",\n    \"detalle\": \"no ejecutada\"\n  }\n]";
        assert_eq!(a_json(&filas), esperado);
    }

    #[test]
    fn autoprueba_del_kit_falso() {
        let kit = kit_falso("auto", &[("escanear.py", CON_AUTO)]);
        assert_eq!(autoprueba(&kit, "python3"), 0);
        std::fs::write(kit.join("escanear.py"), SIN_AUTO).unwrap();
        assert_eq!(autoprueba(&kit, "python3"), 1);
        let _ = std::fs::remove_dir_all(&kit);
    }
}

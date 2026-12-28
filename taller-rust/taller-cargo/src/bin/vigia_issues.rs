//! vigia_issues.rs · lo que se movió en los issues abiertos entre pasada y pasada.
//!
//! Par Rust de `espacio-trabajo/espejos/vigia_issues.py`: lee el historial
//! `cambios.jsonl` del espejo y enseña, en orden, los cambios del campo
//! `issues_abiertos` de cada repo: cuántos subieron, cuántos bajaron y en qué
//! repo. No abre la API: si no hay historial, lo dice y sigue. No distingue PR
//! de issue: la API cuenta ambos en `open_issues_count` y aquí se declara tal cual.
//! Desviaciones declaradas frente al Python:
//! - El historial por defecto se puede fijar con `VIGIA_HISTORIAL` y se busca
//!   `espacio-trabajo/espejos/cambios.jsonl` bajo la raíz del repo desde el
//!   ejecutable (o desde el cwd); el Python lo tiene junto a su fichero.
//! - Un historial ilegible (incluido UTF-8 inválido) se trata como vacío; el
//!   Python tronaría al leerlo. `--estado` aparece en el uso del original pero
//!   su parser nunca lo aceptó: aquí tampoco (sale el texto de ayuda, código 2).
//! Uso: vigia_issues [--historial RUTA] [--ultimos N]
//!      vigia_issues --autoprueba
//! Códigos: 0 siempre que pudo leer (con o sin movimientos) · 2 uso

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use taller_cargo::censo::{a_compacto, display_py};
use taller_cargo::comun::Json;

const AYUDA: &str = r#"vigia_issues.py · lo que se movió en los issues abiertos entre pasada y pasada.

Qué hace : lee el historial `cambios.jsonl` del espejo y enseña, en orden, los
            cambios del campo `issues_abiertos` de cada repo: cuántos subieron,
            cuántos bajaron y en qué repo. Es el resumen para ojos humanos de lo
            que `espejo.py actualizar` ya dejó registrado.
Qué no hace: no abre la API ni cuenta issues a mano: si no hay historial, lo
            dice y sigue. No distingue PR de issue: la API cuenta ambos en
            `open_issues_count` y aquí se declara tal cual.
Uso      : vigia_issues.py [--historial RUTA] [--estado RUTA] [--ultimos N]
           vigia_issues.py --autoprueba
Códigos  : 0 siempre que pudo leer (con o sin movimientos) · 2 uso

Reconstruido el 2026-12-27 desde el informe del 2026-12-12, que nombraba
`vigia_issues.py` como pieza del sistema de espejos sin conservar su código."#;

/// Las entradas del historial que tocan `issues_abiertos`, en orden.
pub fn movimientos_texto(texto: &str) -> Vec<Json> {
    let mut out = Vec::new();
    for linea in texto.lines() {
        if linea.trim().is_empty() {
            continue;
        }
        let Some(reg) = Json::parse(linea) else { continue };
        if reg.get("campo") == Some(&Json::str("issues_abiertos")) {
            out.push(reg);
        }
    }
    out
}

/// Los movimientos de un historial; vacío si no se puede leer.
pub fn movimientos(historial: &Path) -> Vec<Json> {
    match std::fs::read_to_string(historial) {
        Ok(texto) => movimientos_texto(&texto),
        Err(_) => Vec::new(),
    }
}

/// Entero al estilo Python: los `bool` cuentan como 1/0 (en Python
/// `isinstance(True, int)` es verdad) y los `Num` deben ser enteros exactos.
fn entero_py(v: &Json) -> Option<i64> {
    match v {
        Json::Bool(b) => Some(if *b { 1 } else { 0 }),
        Json::Num(_) => v.as_i64(),
        _ => None,
    }
}

/// (subidas, bajadas) entre los movimientos dados.
pub fn resumen(movs: &[Json]) -> (usize, usize) {
    let mut subidas = 0usize;
    let mut bajadas = 0usize;
    for m in movs {
        let antes = m.get("antes");
        let despues = m.get("despues");
        if let (Some(a), Some(d)) = (antes.and_then(entero_py), despues.and_then(entero_py)) {
            if d > a {
                subidas += 1;
            } else if d < a {
                bajadas += 1;
            }
        }
    }
    (subidas, bajadas)
}

/// Recorte `--ultimos` con la semántica de rebanadas del original:
/// `movs[-n:]` si `n` no es cero (con `n` negativo, desde la posición `-n`).
pub fn ultimos(movs: &[Json], ultimos: Option<i64>) -> Vec<Json> {
    match ultimos {
        None => movs.to_vec(),
        Some(0) => Vec::new(),
        Some(n) if n > 0 => {
            let desde = movs.len().saturating_sub(n as usize);
            movs[desde..].to_vec()
        }
        Some(n) => {
            let desde = n.unsigned_abs() as usize;
            if desde >= movs.len() {
                Vec::new()
            } else {
                movs[desde..].to_vec()
            }
        }
    }
}

fn historial_por_defecto() -> PathBuf {
    if let Ok(v) = std::env::var("VIGIA_HISTORIAL") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors() {
            let cand = anc.join("espacio-trabajo/espejos/cambios.jsonl");
            if cand.parent().map(|p| p.is_dir()).unwrap_or(false) {
                return cand;
            }
            if anc.file_name().map(|n| n == "espejos").unwrap_or(false) && anc.is_dir() {
                return anc.join("cambios.jsonl");
            }
        }
    }
    PathBuf::from("espacio-trabajo/espejos/cambios.jsonl")
}

/// `int()` de Python sobre un argumento: signo opcional y guiones bajos
/// simples entre dígitos; `None` si no parsea.
pub fn entero_cli(s: &str) -> Option<i64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let digitos = t.strip_prefix(['+', '-']).unwrap_or(t);
    if digitos.is_empty()
        || digitos.starts_with('_')
        || digitos.ends_with('_')
        || digitos.contains("__")
        || !digitos.chars().all(|c| c.is_ascii_digit() || c == '_')
    {
        return None;
    }
    t.replace('_', "").parse::<i64>().ok()
}

fn campo(m: &Json, clave: &str) -> Json {
    m.get(clave).cloned().unwrap_or(Json::Null)
}

fn cuerpo_principal(movs: &[Json]) -> Vec<String> {
    if movs.is_empty() {
        return vec!["vigia: sin movimientos de issues en el historial".to_string()];
    }
    let (subidas, bajadas) = resumen(movs);
    let mut lineas: Vec<String> = movs
        .iter()
        .map(|m| {
            format!(
                "  {}: issues {} -> {}",
                display_py(&campo(m, "repo")),
                display_py(&campo(m, "antes")),
                display_py(&campo(m, "despues"))
            )
        })
        .collect();
    lineas.push(format!(
        "vigia: {} movimiento(s) · {subidas} subida(s) · {bajadas} bajada(s)",
        movs.len()
    ));
    lineas
}

fn autoprueba() -> ExitCode {
    let mut fallos = 0;
    let check = |nombre: &str, bien: bool, fallos: &mut i32| {
        println!("  {} {nombre}", if bien { "ok" } else { "FALLO" });
        if !bien {
            *fallos += 1;
        }
    };
    let base = std::env::temp_dir().join(format!("vigia-autoprueba-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::create_dir_all(&base);
    let his = base.join("cambios.jsonl");
    check("sin historial no hay movimientos ni revienta", movimientos(&his) == Vec::<Json>::new(), &mut fallos);
    let filas = vec![
        Json::obj(vec![
            ("repo", Json::str("o/r")),
            ("campo", Json::str("head")),
            ("antes", Json::str("a")),
            ("despues", Json::str("b")),
        ]),
        Json::obj(vec![
            ("repo", Json::str("o/r")),
            ("campo", Json::str("issues_abiertos")),
            ("antes", Json::int(3)),
            ("despues", Json::int(9)),
        ]),
        Json::obj(vec![
            ("repo", Json::str("p/q")),
            ("campo", Json::str("issues_abiertos")),
            ("antes", Json::int(5)),
            ("despues", Json::int(2)),
        ]),
        Json::obj(vec![
            ("repo", Json::str("p/q")),
            ("campo", Json::str("issues_abiertos")),
            ("antes", Json::Null),
            ("despues", Json::int(4)),
        ]),
    ];
    let mut texto: Vec<String> = filas.iter().map(a_compacto).collect();
    texto.push("no-json".to_string());
    let _ = std::fs::write(&his, format!("{}\n", texto.join("\n")));
    let movs = movimientos(&his);
    check("filtra solo issues_abiertos y tolera lineas rotas", movs.len() == 3, &mut fallos);
    check("resumen cuenta subidas y bajadas", resumen(&movs) == (1, 1), &mut fallos);
    check("resumen sin movimientos es 0/0", resumen(&[]) == (0, 0), &mut fallos);
    let _ = std::fs::remove_dir_all(&base);
    println!("  autoprueba vigia: 4 comprobaciones, {fallos} fallos");
    if fallos == 0 {
        ExitCode::from(0)
    } else {
        ExitCode::from(1)
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--autoprueba") {
        return autoprueba();
    }
    let mut historial = historial_por_defecto();
    let mut n_ultimos: Option<i64> = None;
    let mut i = 0usize;
    while i < args.len() {
        if args[i] == "--historial" && i + 1 < args.len() {
            historial = PathBuf::from(&args[i + 1]);
            i += 2;
        } else if args[i] == "--ultimos" && i + 1 < args.len() {
            match entero_cli(&args[i + 1]) {
                Some(n) => n_ultimos = Some(n),
                None => {
                    println!("{AYUDA}\n");
                    return ExitCode::from(2);
                }
            }
            i += 2;
        } else {
            println!("{AYUDA}\n");
            return ExitCode::from(2);
        }
    }
    let movs = ultimos(&movimientos(&historial), n_ultimos);
    for linea in cuerpo_principal(&movs) {
        println!("{linea}");
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mov(antes: Json, despues: Json) -> Json {
        Json::obj(vec![
            ("repo", Json::str("o/r")),
            ("campo", Json::str("issues_abiertos")),
            ("antes", antes),
            ("despues", despues),
        ])
    }

    #[test]
    fn filtra_y_cuenta() {
        let texto = "{\"repo\":\"o/r\",\"campo\":\"head\",\"antes\":\"a\",\"despues\":\"b\"}\n\
            {\"repo\":\"o/r\",\"campo\":\"issues_abiertos\",\"antes\":3,\"despues\":9}\n\
            \nno-json\n\
            {\"repo\":\"p/q\",\"campo\":\"issues_abiertos\",\"antes\":null,\"despues\":4}\n";
        let movs = movimientos_texto(texto);
        assert_eq!(movs.len(), 2);
        assert_eq!(resumen(&movs), (1, 0));
    }

    #[test]
    fn ultimos_con_rebanadas_de_python() {
        let movs: Vec<Json> = (0..5).map(|n| mov(Json::int(n), Json::int(n + 1))).collect();
        assert_eq!(ultimos(&movs, Some(2)).len(), 2);
        assert!(ultimos(&movs, Some(0)).is_empty());
        assert_eq!(ultimos(&movs, None).len(), 5);
        // n negativo: movs[-n:] desde esa posición (semántica del original)
        assert_eq!(ultimos(&movs, Some(-2)).len(), 3);
        assert!(ultimos(&movs, Some(-9)).is_empty());
        assert_eq!(ultimos(&movs, Some(99)).len(), 5);
    }

    #[test]
    fn entero_cli_como_python() {
        assert_eq!(entero_cli("3"), Some(3));
        assert_eq!(entero_cli("+3"), Some(3));
        assert_eq!(entero_cli("-2"), Some(-2));
        assert_eq!(entero_cli("1_0"), Some(10));
        assert_eq!(entero_cli("abc"), None);
        assert_eq!(entero_cli("1.5"), None);
        assert_eq!(entero_cli("_1"), None);
    }

    #[test]
    fn resumen_con_bool_como_python() {
        // En Python isinstance(True, int) es verdad: True cuenta como 1.
        let movs = vec![mov(Json::Bool(true), Json::int(2))];
        assert_eq!(resumen(&movs), (1, 0));
    }
}

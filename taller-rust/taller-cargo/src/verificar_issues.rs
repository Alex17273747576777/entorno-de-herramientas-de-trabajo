//! verificar_issues.rs · verificar un issue antes de darlo por publicado.
//!
//! Par Rust de `equipo/habilidades/verificar_issues.py` (sobre el alcance
//! declarado abajo). Un issue con una cifra inventada o una ruta que ya no
//! existe es peor que ninguno: aquí se comprueba lo que es comprobable por
//! máquina (runs de Actions en `success` vía `gh`, rutas citadas que existen
//! con su línea dentro del fichero, tablas de cifras con run que las respalde)
//! y lo que no, se marca para revisión a mano en `detalles`.
//! Desviaciones declaradas frente al Python:
//! - Un run consultado que no trae `conclusion` cuenta como «no success»
//!   (el Python compara contra el dict igual, pero tronaría si la respuesta
//!   no fuera un objeto; aquí también cuenta como no success).
//! - `repo_local` inexistente resuelve a None (el Python tronaría al lanzar
//!   `git ls-files` con ese cwd), y las rutas con escapes siguen al primero
//!   que el recorrido encuentra, igual que `rglob` allá.
//! - Los `\d` de los regex son ASCII (el Python acepta dígitos Unicode en
//!   `str`); en los issues reales las cifras son ASCII.
//! - Al leer los `.md` en el CLI, un fichero con UTF-8 inválido se decodifica
//!   con sustitución (el Python tronaría con `UnicodeDecodeError`).

use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resultado {
    pub issues: i64,
    pub run_ok: i64,
    pub run_fallo: i64,
    pub ruta_ok: i64,
    pub ruta_fallo: i64,
    pub cifras_sin_respaldo: i64,
    pub detalles: Vec<String>,
}

/// Los runs citados: `/actions/runs/(\d+)`, en orden de aparición.
pub fn buscar_runs(cuerpo: &str) -> Vec<String> {
    let bytes = cuerpo.as_bytes();
    let patron = b"/actions/runs/";
    let mut salida = Vec::new();
    let mut i = 0;
    while i + patron.len() <= bytes.len() {
        if &bytes[i..i + patron.len()] == patron {
            let inicio = i + patron.len();
            let mut j = inicio;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j > inicio {
                salida.push(String::from_utf8_lossy(&bytes[inicio..j]).to_string());
            }
            i = if j > inicio { j } else { i + patron.len() };
            continue;
        }
        i += 1;
    }
    salida
}

const EXTENSIONES: [&str; 6] = ["kt", "kts", "yml", "yaml", "gradle", "xml"];

fn es_char_ruta(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'/'
}

/// Las rutas citadas: `` `([A-Za-z0-9_./]+\.(kt|kts|yml|yaml|gradle|xml))(?::(\d+))?` ``.
pub fn buscar_rutas(cuerpo: &str) -> Vec<(String, Option<String>)> {
    let bytes = cuerpo.as_bytes();
    let mut salida = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'`' {
            i += 1;
            continue;
        }
        let inicio = i + 1;
        let mut j = inicio;
        while j < bytes.len() && es_char_ruta(bytes[j]) {
            j += 1;
        }
        let corrida = &bytes[inicio..j];
        let mut consumido: Option<usize> = None;
        if let Some(punto_rel) = corrida.iter().rposition(|b| *b == b'.') {
            if punto_rel > 0 {
                let ext = String::from_utf8_lossy(&corrida[punto_rel + 1..]).to_string();
                if EXTENSIONES.contains(&ext.as_str()) {
                    let mut k = j;
                    let mut linea: Option<String> = None;
                    let mut valido = true;
                    if k < bytes.len() && bytes[k] == b':' {
                        let ds = k + 1;
                        let mut de = ds;
                        while de < bytes.len() && bytes[de].is_ascii_digit() {
                            de += 1;
                        }
                        if de > ds {
                            linea = Some(String::from_utf8_lossy(&bytes[ds..de]).to_string());
                            k = de;
                        } else {
                            valido = false;
                        }
                    }
                    if valido && k < bytes.len() && bytes[k] == b'`' {
                        salida.push((
                            String::from_utf8_lossy(corrida).to_string(),
                            linea,
                        ));
                        consumido = Some(k + 1);
                    }
                }
            }
        }
        i = consumido.unwrap_or(inicio);
    }
    salida
}

/// `\|\s*\d`: pipe, espacios y un dígito en alguna parte del cuerpo.
pub fn tiene_cifra_en_tabla(cuerpo: &str) -> bool {
    let chars: Vec<char> = cuerpo.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if *c == '|' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && chars[j].is_ascii_digit() {
                return true;
            }
        }
    }
    false
}

/// Acepta ruta completa o solo el nombre del fichero, que es como se cita al
/// escribir a mano. Si el nombre aparece en más de un sitio, se acepta el
/// primero del recorrido.
pub fn resolver(repo_local: &Path, ruta: &str, home: &Path) -> Option<PathBuf> {
    let directo = repo_local.join(ruta);
    if directo.exists() {
        return Some(directo);
    }
    let alterno = home.join(ruta);
    if alterno.exists() {
        return Some(alterno);
    }
    if ruta.contains('/') {
        return None;
    }
    let mut salida: Vec<String> = Vec::new();
    if let Ok(o) = Command::new("git")
        .args(["ls-files", &format!("*/{ruta}"), ruta])
        .current_dir(repo_local)
        .stdin(std::process::Stdio::null())
        .output()
    {
        if o.status.success() {
            salida = String::from_utf8_lossy(&o.stdout)
                .split_whitespace()
                .map(|s| s.to_string())
                .collect();
        }
    }
    if salida.is_empty() {
        return buscar_por_nombre(repo_local, ruta);
    }
    Some(repo_local.join(&salida[0]))
}

fn buscar_por_nombre(raiz: &Path, nombre: &str) -> Option<PathBuf> {
    fn rec(dir: &Path, nombre: &str) -> Option<PathBuf> {
        let rd = std::fs::read_dir(dir).ok()?;
        for e in rd.flatten() {
            let ruta = e.path();
            let es_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if es_dir {
                if e.file_name().to_string_lossy() == ".git" {
                    continue;
                }
                if let Some(hallado) = rec(&ruta, nombre) {
                    return Some(hallado);
                }
            } else if e.file_name().to_string_lossy() == nombre && ruta.is_file() {
                return Some(ruta);
            }
        }
        None
    }
    rec(raiz, nombre)
}

/// Como `len(texto.splitlines())` de Python, con todos sus cortes de línea.
pub fn contar_lineas(texto: &str) -> usize {
    if texto.is_empty() {
        return 0;
    }
    let es_corte = |c: char| {
        matches!(
            c,
            '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    };
    let mut cortes = 0usize;
    let mut chars = texto.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            cortes += 1;
        } else if es_corte(c) {
            cortes += 1;
        }
    }
    let ultima = texto.chars().last().unwrap();
    if es_corte(ultima) {
        cortes
    } else {
        cortes + 1
    }
}

pub fn comprobar_fichero(
    repo_local: &Path,
    home: &Path,
    ruta: &str,
    linea: Option<&str>,
) -> (bool, String) {
    let Some(p) = resolver(repo_local, ruta, home) else {
        return (false, format!("no existe: {ruta}"));
    };
    if let Some(linea) = linea {
        let datos = match std::fs::read(&p) {
            Ok(d) => d,
            Err(_) => {
                return (
                    true,
                    format!("{ruta} (ilegible, no se comprueba la línea)"),
                )
            }
        };
        let texto = String::from_utf8_lossy(&datos);
        let total = contar_lineas(&texto) as u128;
        let pedida: u128 = linea.parse().unwrap_or(u128::MAX);
        if pedida > total {
            return (
                false,
                format!("{ruta}:{linea} se sale del fichero ({total} líneas)"),
            );
        }
    }
    (true, "ok".to_string())
}

/// `comprobar(run_id)` devuelve Some(true) si está en success, Some(false) si
/// se pudo consultar y no lo está, y None si no se pudo consultar.
pub fn verificar<F: Fn(&str) -> Option<bool>>(
    cuerpo: &str,
    repo_local: &Path,
    home: &Path,
    token: Option<&str>,
    repo: Option<&str>,
    comprobar: &F,
) -> Resultado {
    let mut r = Resultado {
        issues: 1,
        ..Default::default()
    };
    let token_efectivo = token.filter(|t| !t.is_empty());
    for run_id in buscar_runs(cuerpo) {
        if token_efectivo.is_none() {
            r.detalles.push(format!("run {run_id}: sin token, no verificado"));
            continue;
        }
        let _ = repo; // el cierre lo liga en su clausura `comprobar`
        match comprobar(&run_id) {
            Some(true) => r.run_ok += 1,
            Some(false) => {
                r.run_fallo += 1;
                r.detalles.push(format!("run {run_id}: NO está en success"));
            }
            None => r.detalles.push(format!("run {run_id}: no se pudo consultar")),
        }
    }
    for (ruta, linea) in buscar_rutas(cuerpo) {
        let (ok, msg) = comprobar_fichero(repo_local, home, &ruta, linea.as_deref());
        if ok {
            r.ruta_ok += 1;
        } else {
            r.ruta_fallo += 1;
            r.detalles.push(msg);
        }
    }
    // Toda tabla con cifras debe venir acompañada de un run en el mismo documento.
    if tiene_cifra_en_tabla(cuerpo) && buscar_runs(cuerpo).is_empty() {
        r.cifras_sin_respaldo += 1;
        r.detalles
            .push("hay una tabla de cifras sin ningún enlace a run: no se puede verificar".to_string());
    }
    r
}

pub fn autoprueba() -> i32 {
    let mut fallos = 0;
    let base = std::env::temp_dir().join(format!("verificar-issues-auto-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    std::fs::write(base.join("Real.kt"), "linea1\nlinea2\nlinea3\n").unwrap();
    let sin_run = |_id: &str| -> Option<bool> { None };

    // 1. tabla de cifras y SIN run: marca cifra sin respaldo
    let r = verificar("| tests | 142 |\n| fallos | 0 |", &base, &base, None, None, &sin_run);
    if r.cifras_sin_respaldo != 1 {
        println!("  FALLO: no detectó la tabla de cifras sin run (dio {})", r.cifras_sin_respaldo);
        fallos += 1;
    }
    // 2. con run: ya no marca, y avisa de que sin token no se verifica
    let r = verificar(
        "| tests | 142 |\nhttps://github.com/o/r/actions/runs/123456",
        &base,
        &base,
        None,
        None,
        &sin_run,
    );
    if r.cifras_sin_respaldo != 0 {
        println!("  FALLO: marcó cifras sin respaldo aunque había un run");
        fallos += 1;
    }
    if !r.detalles.iter().any(|d| d.contains("sin token")) {
        println!("  FALLO: no avisó de que el run no se pudo verificar sin token");
        fallos += 1;
    }
    // 3. ruta viva y ruta inventada
    let r = verificar("`Real.kt:2`", &base, &base, None, None, &sin_run);
    if r.ruta_ok != 1 || r.ruta_fallo != 0 {
        println!("  FALLO: ruta válida mal contada ({} ok / {} fallo)", r.ruta_ok, r.ruta_fallo);
        fallos += 1;
    }
    let r = verificar("`NoExiste.kt:9`", &base, &base, None, None, &sin_run);
    if r.ruta_fallo != 1 {
        println!("  FALLO: ruta inventada no detectada como fallo");
        fallos += 1;
    }
    // 4. una cifra suelta en prosa no dispara el aviso
    let r = verificar("El build tardó 29 minutos.", &base, &base, None, None, &sin_run);
    if r.cifras_sin_respaldo != 0 {
        println!("  FALLO: confundió prosa con tabla de cifras");
        fallos += 1;
    }
    let _ = std::fs::remove_dir_all(&base);
    println!("  autoprueba verificar_issues: 4 comprobaciones, {fallos} fallos");
    if fallos == 0 {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autoprueba_pasa() {
        assert_eq!(autoprueba(), 0);
    }

    #[test]
    fn encuentra_runs_y_rutas() {
        assert_eq!(
            buscar_runs("ver https://github.com/a/b/actions/runs/123 y /actions/runs/45x"),
            vec!["123".to_string(), "45".to_string()]
        );
        assert_eq!(
            buscar_rutas("ver `app/Real.kt:12` y `b.yml`"),
            vec![
                ("app/Real.kt".to_string(), Some("12".to_string())),
                ("b.yml".to_string(), None),
            ]
        );
        assert!(buscar_rutas("`noes.md`").is_empty());
        assert!(buscar_rutas("`.kt`").is_empty());
        assert!(buscar_rutas("`a.kt:`").is_empty());
    }

    #[test]
    fn cuenta_lineas_como_python() {
        assert_eq!(contar_lineas(""), 0);
        assert_eq!(contar_lineas("a"), 1);
        assert_eq!(contar_lineas("a\n"), 1);
        assert_eq!(contar_lineas("a\nb"), 2);
        assert_eq!(contar_lineas("a\r\nb\rc\n"), 3);
        assert_eq!(contar_lineas("\n\n"), 2);
    }

    #[test]
    fn la_tabla_sin_run_se_marca() {
        let base = std::env::temp_dir();
        let sin = |_: &str| -> Option<bool> { None };
        let r = verificar("| n | 5 |", &base, &base, None, None, &sin);
        assert_eq!(r.cifras_sin_respaldo, 1);
        let r2 = verificar("prosa con 5 numeros", &base, &base, None, None, &sin);
        assert_eq!(r2.cifras_sin_respaldo, 0);
    }
}

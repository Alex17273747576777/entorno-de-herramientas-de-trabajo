//! verificar.rs · un cero no es un éxito.
//!
//! Par Rust de `equipo/habilidades/verificar.py` (misma salida, mismo código de salida).
//! Qué hace: V1 exige que la salida de un test-runner declare pruebas ejecutadas
//! (> 0); sin esa declaración es un verde falso. El modo `pytest` ejecuta
//! `python3 -m pytest ARGS -q` y aplica V1; el modo `salida` exige que stdin
//! contenga el texto buscado.
//! Qué no hace: V2-V4 quedan solo enunciadas, igual que en el Python: este
//! fichero no parsea JSON, ni comprueba HTTP, ni lee ficheros subidos.
//! Uso: verificar --autoprueba
//!      verificar pytest test_guard.py
//!      verificar salida _ "texto esperado"   (stdin = salida a comprobar)

use std::io::Read;
use std::process::{Command, ExitCode};

// El docstring del Python, con su «\n» final incluido: Python hace print(__doc__),
// es decir el texto más un salto extra; aquí println! aporta ese segundo salto.
const AYUDA: &str = "VERIFICACIÓN DE VERDAD · un cero no es un éxito.\n\nNace de un caso concreto: `python3 test_guard.py` devolvía **código 0 y no ejecutaba ni una\nprueba**, porque el fichero usa fixtures de pytest y no tenía entrada `__main__`. Durante turnos\nenteros ese fichero «pasó». Era un verde falso: lo peor que hay, porque parece que has verificado.\n\nReglas que aplica, todas nacidas de un fallo real:\n  V1  Un test-runner debe EJECUTAR algo. Cero pruebas ejecutadas ≠ éxito.\n  V2  Un JSON que se parsea puede ser un error disfrazado (`status: none` era una URL mal formada).\n  V3  Un 200 no prueba el contenido: hay que mirar el cuerpo (JitPack devolvía POM y 404 en el .aar).\n  V4  Un fichero subido no está subido hasta que se lee de vuelta con el tamaño esperado.\n\nUso:\n    python3 verificar.py --autoprueba\n    python3 verificar.py pytest test_guard.py       # ejecuta y exige pruebas > 0\n    python3 verificar.py salida \"texto esperado\"    # exige que la salida lo contenga\n";

fn empieza_en(chars: &[char], desde: usize, palabra: &str) -> bool {
    palabra
        .chars()
        .enumerate()
        .all(|(k, c)| chars.get(desde + k) == Some(&c))
}

/// `BUILD (SUCCESSFUL|FAILED)`: la primera aparición manda, sea SUCCESSFUL o FAILED.
fn buscar_gradle(texto: &str) -> Option<&'static str> {
    let mut desde = 0;
    while let Some(pos) = texto[desde..].find("BUILD ") {
        let inicio = desde + pos;
        let resto = &texto[inicio + "BUILD ".len()..];
        if resto.starts_with("SUCCESSFUL") {
            return Some("SUCCESSFUL");
        }
        if resto.starts_with("FAILED") {
            return Some("FAILED");
        }
        desde = inicio + 1;
    }
    None
}

/// `(\d+) passed`: dígitos ASCII, un solo espacio y «passed» (sin \b, como el regex).
fn buscar_pytest(chars: &[char]) -> Option<String> {
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let inicio = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        if chars.get(i) == Some(&' ') && empieza_en(chars, i + 1, "passed") {
            return Some(chars[inicio..i].iter().collect());
        }
    }
    None
}

/// `(\d+)\s+(?:tests?|pruebas?|comprobaciones)`: la primera aparición manda.
fn buscar_generica(chars: &[char]) -> Option<String> {
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let inicio = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        let tras_digitos = i;
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i == tras_digitos {
            continue;
        }
        if empieza_en(chars, i, "tests")
            || empieza_en(chars, i, "test")
            || empieza_en(chars, i, "pruebas")
            || empieza_en(chars, i, "prueba")
            || empieza_en(chars, i, "comprobaciones")
        {
            return Some(chars[inicio..tras_digitos].iter().collect());
        }
        // Sin coincidencia aquí, la búsqueda sigue desde el primer no-blanco:
        // puede ser el dígito de la siguiente aparición («3 gatos y 5 tests»).
    }
    None
}

/// El entero que Python imprimiría con f'{n}': sin ceros a la izquierda.
/// Se compara como texto para no desbordar con conteos enormes.
fn normaliza(digitos: &str) -> String {
    let sin_ceros = digitos.trim_start_matches('0');
    if sin_ceros.is_empty() {
        "0".to_string()
    } else {
        sin_ceros.to_string()
    }
}

fn alcanza_minimo(normalizado: &str, minimo: u64) -> bool {
    let minimo = minimo.to_string();
    normalizado.len() > minimo.len()
        || (normalizado.len() == minimo.len() && normalizado >= minimo.as_str())
}

/// V1: la salida debe declarar que se ejecutaron pruebas. Sin eso, no hay éxito.
/// Orden del Python: Gradle primero; luego pytest; luego la genérica. Si un
/// patrón encuentra un conteo menor que el mínimo, se devuelve ese fallo sin
/// mirar los patrones siguientes.
pub fn exigir_pruebas(texto: &str) -> (bool, String) {
    exigir_pruebas_con_minimo(texto, 1)
}

pub fn exigir_pruebas_con_minimo(texto: &str, minimo: u64) -> (bool, String) {
    if let Some(cual) = buscar_gradle(texto) {
        return (true, format!("gradle declara BUILD {cual}"));
    }
    let chars: Vec<char> = texto.chars().collect();
    for digitos in [buscar_pytest(&chars), buscar_generica(&chars)]
        .into_iter()
        .flatten()
    {
        let n = normaliza(&digitos);
        if alcanza_minimo(&n, minimo) {
            return (true, format!("{n} pruebas ejecutadas"));
        }
        return (false, format!("solo {n} pruebas (mínimo {minimo})"));
    }
    (false, "CERO pruebas declaradas: verde falso".to_string())
}

/// Como `subprocess.run(cmd, capture_output=True, text=True)`: código y stdout+stderr.
/// Si el comando ni siquiera arranca, el Python lanzaría una excepción; aquí se
/// devuelve 127 con salida vacía para que el llamador lo declare fallo sin abortar.
pub fn ejecutar(cmd: &[String]) -> (i32, String) {
    if cmd.is_empty() {
        return (127, String::new());
    }
    match Command::new(&cmd[0]).args(&cmd[1..]).output() {
        Ok(salida) => {
            let cod = match salida.status.code() {
                Some(c) => c,
                None => {
                    #[cfg(unix)]
                    {
                        use std::os::unix::process::ExitStatusExt;
                        -salida.status.signal().unwrap_or(1)
                    }
                    #[cfg(not(unix))]
                    {
                        1
                    }
                }
            };
            (
                cod,
                format!(
                    "{}{}",
                    String::from_utf8_lossy(&salida.stdout),
                    String::from_utf8_lossy(&salida.stderr)
                ),
            )
        }
        Err(_) => (127, String::new()),
    }
}

fn ultima_linea(salida: &str) -> String {
    let recortado = salida.trim_matches(|c: char| c.is_whitespace());
    if recortado.is_empty() {
        return "(sin salida)".to_string();
    }
    // Como splitlines() de Python: corta también en \r, \v, \f, \x1c-\x1e, \x85 y U+2028/29.
    let es_corte = |c: char| {
        matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}')
    };
    let chars: Vec<char> = recortado.chars().collect();
    let mut ultima = 0;
    let mut i = 0;
    while i < chars.len() {
        if es_corte(chars[i]) {
            // \r\n es un solo corte para splitlines().
            i += if chars[i] == '\r' && chars.get(i + 1) == Some(&'\n') { 2 } else { 1 };
            ultima = i;
        } else {
            i += 1;
        }
    }
    chars[ultima..].iter().collect()
}

/// El repr de un str en Python: comillas simples salvo que contenga una y no una doble.
pub fn repr_de_python(s: &str) -> String {
    let comilla = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut salida = String::new();
    salida.push(comilla);
    for c in s.chars() {
        match c {
            '\\' => salida.push_str("\\\\"),
            '\n' => salida.push_str("\\n"),
            '\r' => salida.push_str("\\r"),
            '\t' => salida.push_str("\\t"),
            c if c == comilla => {
                salida.push('\\');
                salida.push(c);
            }
            c if c.is_control() => {
                let n = c as u32;
                if n <= 0xff {
                    salida.push_str(&format!("\\x{n:02x}"));
                } else if n <= 0xffff {
                    salida.push_str(&format!("\\u{n:04x}"));
                } else {
                    salida.push_str(&format!("\\U{n:08x}"));
                }
            }
            c => salida.push(c),
        }
    }
    salida.push(comilla);
    salida
}

pub fn autoprueba() -> i32 {
    let mut fallos = 0;

    // V1 · el caso que originó la herramienta: salida vacía NO es éxito
    let (ok, _motivo) = exigir_pruebas("");
    if ok {
        println!("  FALLO V1: aceptó una salida vacía como éxito");
        fallos += 1;
    }
    let (ok, motivo) = exigir_pruebas("9 passed in 0.28s");
    if !ok || !motivo.contains('9') {
        println!("  FALLO V1: no reconoció \"9 passed\" ({motivo})");
        fallos += 1;
    }
    let (ok, _motivo) = exigir_pruebas("BUILD SUCCESSFUL in 29m 4s");
    if !ok {
        println!("  FALLO V1: no reconoció BUILD SUCCESSFUL");
        fallos += 1;
    }

    // caso real, ejecutado de verdad: pytest sobre las pruebas del guardián
    let cmd_real: Vec<String> = ["python3", "-m", "pytest", "test_guard.py", "-q"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let (_cod, salida) = ejecutar(&cmd_real);
    let (ok, motivo) = exigir_pruebas(&salida);
    if !ok {
        println!("  FALLO V1 real: pytest del guardián -> {motivo}");
        fallos += 1;
    }

    // y el antipatrón, fabricado aquí mismo: un fichero sin __main__ que devuelve 0 sin ejecutar nada
    let base = std::env::temp_dir().join(format!("verificar-autoprueba-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::create_dir_all(&base);
    let falso = base.join("test_sin_main.py");
    let _ = std::fs::write(&falso, "def test_algo():\n    assert True\n");
    let cmd_falso: Vec<String> = vec![
        "python3".to_string(),
        falso.to_string_lossy().into_owned(),
    ];
    let (cod, salida) = ejecutar(&cmd_falso);
    let _ = std::fs::remove_dir_all(&base);
    let (ok, _motivo) = exigir_pruebas(&salida);
    if cod != 0 {
        println!("  FALLO V1 antipatrón: el fichero sin __main__ no devolvió 0 ({cod})");
        fallos += 1;
    }
    if ok {
        println!("  FALLO V1 antipatrón: aceptó como éxito un fichero que no ejecutó nada");
        fallos += 1;
    }

    println!("  autoprueba verificar: 4 comprobaciones, {fallos} fallos");
    if fallos == 0 { 0 } else { 1 }
}

pub fn principal(argv: &[String]) -> i32 {
    if argv.is_empty() || argv.iter().any(|a| a == "--help") {
        println!("{AYUDA}");
        return 0;
    }
    if argv[0] == "--autoprueba" {
        return autoprueba();
    }
    if argv[0] == "pytest" {
        let mut cmd: Vec<String> = ["python3", "-m", "pytest"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        cmd.extend(argv[1..].iter().cloned());
        cmd.push("-q".to_string());
        let (cod, salida) = ejecutar(&cmd);
        let (ok, motivo) = exigir_pruebas(&salida);
        println!("{}", ultima_linea(&salida));
        println!("  veredicto: {} · {motivo}", if ok { "OK" } else { "VERDE FALSO" });
        return if ok && cod == 0 { 0 } else { 1 };
    }
    if argv[0] == "salida" && argv.len() >= 3 {
        let mut bytes = Vec::new();
        let _ = std::io::stdin().lock().read_to_end(&mut bytes);
        let contenido = String::from_utf8_lossy(&bytes).into_owned();
        let ok = contenido.contains(&argv[2]);
        println!(
            "  veredicto: {} · buscado: {}",
            if ok { "OK" } else { "FALTA" },
            repr_de_python(&argv[2])
        );
        return if ok { 0 } else { 1 };
    }
    println!("{AYUDA}");
    2
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    ExitCode::from(principal(&argv) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vacia_es_verde_falso() {
        assert_eq!(
            exigir_pruebas(""),
            (false, "CERO pruebas declaradas: verde falso".to_string())
        );
        assert_eq!(
            exigir_pruebas("todo ok, sin conteo"),
            (false, "CERO pruebas declaradas: verde falso".to_string())
        );
        assert_eq!(exigir_pruebas("sin numero passed").0, false);
    }

    #[test]
    fn pytest_se_reconoce_con_su_numero() {
        assert_eq!(
            exigir_pruebas("9 passed in 0.28s"),
            (true, "9 pruebas ejecutadas".to_string())
        );
        assert_eq!(
            exigir_pruebas("0 passed"),
            (false, "solo 0 pruebas (mínimo 1)".to_string())
        );
        // f'{int(...)}': los ceros a la izquierda desaparecen en el mensaje.
        assert_eq!(exigir_pruebas("007 passed").1, "7 pruebas ejecutadas");
        // Conteos que desbordan un u64: Python usa enteros sin límite.
        let enorme = "999999999999999999999999999 passed";
        assert_eq!(
            exigir_pruebas(enorme).1,
            "999999999999999999999999999 pruebas ejecutadas"
        );
        // El regex no lleva \b: «9 passedx» también casa.
        assert!(exigir_pruebas("9 passedx").0);
        // Y el espacio es exactamente uno: «9  passed» no casa ningún patrón.
        assert!(!exigir_pruebas("9  passed").0);
        // La primera aparición del patrón manda.
        assert_eq!(exigir_pruebas("2 passed y luego 99 passed").1, "2 pruebas ejecutadas");
    }

    #[test]
    fn gradle_manda_sobre_todo_y_acepta_failed() {
        assert_eq!(
            exigir_pruebas("BUILD SUCCESSFUL in 29m 4s"),
            (true, "gradle declara BUILD SUCCESSFUL".to_string())
        );
        // V1 solo mira que Gradle declare; el código de salida lo juzga el llamador.
        assert_eq!(
            exigir_pruebas("BUILD FAILED"),
            (true, "gradle declara BUILD FAILED".to_string())
        );
        // Gradle se busca antes que el conteo de pytest, aunque pytest dé falso.
        assert_eq!(
            exigir_pruebas("0 passed\nBUILD FAILED"),
            (true, "gradle declara BUILD FAILED".to_string())
        );
        // La primera declaración de Gradle manda.
        assert_eq!(
            exigir_pruebas("BUILD FAILED\nBUILD SUCCESSFUL").1,
            "gradle declara BUILD FAILED"
        );
    }

    #[test]
    fn la_generica_cubre_sus_tres_firmas() {
        for (texto, n) in [
            ("3 tests", "3"),
            ("1 test", "1"),
            ("4 pruebas", "4"),
            ("1 prueba", "1"),
            ("12 comprobaciones", "12"),
            ("7\tpruebas", "7"),
            ("3  tests", "3"),
        ] {
            assert_eq!(
                exigir_pruebas(texto),
                (true, format!("{n} pruebas ejecutadas")),
                "{texto}"
            );
        }
        assert_eq!(
            exigir_pruebas("0 tests"),
            (false, "solo 0 pruebas (mínimo 1)".to_string())
        );
        // Un número sin firma no cuenta, pero la búsqueda sigue hasta el que sí.
        assert_eq!(exigir_pruebas("3 gatos y 5 tests").1, "5 pruebas ejecutadas");
    }

    #[test]
    fn pytest_manda_sobre_la_generica_por_patron_no_por_posicion() {
        // Aunque «99 tests» aparezca antes, manda la primera aparición de pytest.
        assert_eq!(
            exigir_pruebas("99 tests y 2 passed").1,
            "2 pruebas ejecutadas"
        );
        assert_eq!(
            exigir_pruebas("2 passed y 99 tests").1,
            "2 pruebas ejecutadas"
        );
    }

    #[test]
    fn un_conteo_bajo_el_minimo_corta_y_no_mira_otros_patrones() {
        assert_eq!(
            exigir_pruebas_con_minimo("2 passed y 99 tests", 5),
            (false, "solo 2 pruebas (mínimo 5)".to_string())
        );
        assert_eq!(
            exigir_pruebas_con_minimo("3 tests", 5),
            (false, "solo 3 pruebas (mínimo 5)".to_string())
        );
        assert!(exigir_pruebas_con_minimo("5 tests", 5).0);
    }

    #[test]
    fn la_ultima_linea_es_la_del_final_tras_recortar() {
        assert_eq!(ultima_linea(""), "(sin salida)");
        assert_eq!(ultima_linea("  \n\n "), "(sin salida)");
        assert_eq!(ultima_linea("\n9 passed in 0.28s\n"), "9 passed in 0.28s");
        assert_eq!(ultima_linea("primera\nsegunda\n"), "segunda");
        assert_eq!(ultima_linea(" sola "), "sola");
    }

    #[test]
    fn el_repr_copia_al_de_python() {
        assert_eq!(repr_de_python("texto"), "'texto'");
        assert_eq!(repr_de_python("it's"), "\"it's\"");
        assert_eq!(repr_de_python("di \"hola\""), "'di \"hola\"'");
        assert_eq!(repr_de_python("con\\salto\n"), "'con\\\\salto\\n'");
    }

    #[test]
    fn la_ayuda_manda_y_lo_desconocido_sale_2() {
        let vacio: Vec<String> = Vec::new();
        assert_eq!(principal(&vacio), 0);
        assert_eq!(principal(&["--help".to_string()]), 0);
        // --help en cualquier posición gana a los demás modos, como el Python.
        assert_eq!(
            principal(&["pytest".to_string(), "--help".to_string()]),
            0
        );
        assert_eq!(
            principal(&["--autoprueba".to_string(), "--help".to_string()]),
            0
        );
        assert_eq!(principal(&["desconocido".to_string()]), 2);
        // La ayuda conserva la indentación del docstring y su salto final:
        // println! añade el segundo, como hace print(__doc__) en Python.
        assert!(AYUDA.contains("\n  V1  Un test-runner"));
        assert!(AYUDA.contains("\n    python3 verificar.py --autoprueba\n"));
        assert!(AYUDA.ends_with("contenga\n"));
        // Quirk del Python replicado: `salida` exige al menos 3 argumentos.
        assert_eq!(principal(&["salida".to_string(), "texto".to_string()]), 2);
    }
}

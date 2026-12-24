//! localizar_riesgo.rs — señala los puntos calientes CON línea, para poder reproducirlos.
//!
//! No juzga: enseña dónde está y qué comando abre el fichero en esa línea.
//! Uso: localizar_riesgo <repo> [--todas]

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const AYUDA: &str = "localizar_riesgo.py — señala los puntos calientes CON línea, para poder reproducirlos.\n\nNo juzga: enseña dónde está y qué comando abre el fichero en esa línea.\nUso: python3 localizar_riesgo.py <repo> [--todas]\n";

struct Patron {
    nombre: &'static str,
    coincide: fn(&str) -> bool,
}

const PATRONES: &[Patron] = &[
    Patron { nombre: "GlobalScope.launch", coincide: coincide_globalscope_launch },
    Patron { nombre: "runBlocking", coincide: coincide_runblocking },
    Patron { nombre: "memoryCachePolicy(DISABLED)", coincide: coincide_memory_cache_policy },
    Patron { nombre: "Thread.sleep", coincide: coincide_thread_sleep },
    Patron { nombre: "printStackTrace", coincide: coincide_print_stack_trace },
    Patron { nombre: "TODO(", coincide: coincide_todo },
    Patron { nombre: "System.currentTimeMillis", coincide: coincide_system_current_time_millis },
];

const EXCLUIR: &[&str] = &["ReaderPageImageView.kt"];

fn es_palabra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Espacio según `str.isspace()` de Python (Rust ya cubre White_Space Unicode;
/// Python añade además los separadores de información U+001C..U+001F).
fn es_espacio_python(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{1c}'..='\u{1f}')
}

fn hay_limite_antes(s: &str, pos: usize) -> bool {
    match s[..pos].chars().next_back() {
        Some(c) => !es_palabra(c),
        None => true,
    }
}

fn hay_limite_despues(s: &str, pos: usize) -> bool {
    match s[pos..].chars().next() {
        Some(c) => !es_palabra(c),
        None => true,
    }
}

fn tras_literal_salta_espacios(s: &str, desde: usize) -> Option<char> {
    for c in s[desde..].chars() {
        if es_espacio_python(c) {
            continue;
        }
        return Some(c);
    }
    None
}

fn contiene_con_limite_antes(s: &str, literal: &str) -> bool {
    s.match_indices(literal).any(|(pos, _)| hay_limite_antes(s, pos))
}

// \bGlobalScope\.launch\b
fn coincide_globalscope_launch(s: &str) -> bool {
    let literal = "GlobalScope.launch";
    s.match_indices(literal).any(|(pos, _)| {
        let fin = pos + literal.len();
        hay_limite_antes(s, pos) && hay_limite_despues(s, fin)
    })
}

// \brunBlocking\s*[({]
fn coincide_runblocking(s: &str) -> bool {
    let literal = "runBlocking";
    for (pos, _) in s.match_indices(literal) {
        if !hay_limite_antes(s, pos) {
            continue;
        }
        let fin = pos + literal.len();
        if matches!(tras_literal_salta_espacios(s, fin), Some('(') | Some('{')) {
            return true;
        }
    }
    false
}

// memoryCachePolicy\(CachePolicy\.DISABLED\)
fn coincide_memory_cache_policy(s: &str) -> bool {
    s.contains("memoryCachePolicy(CachePolicy.DISABLED)")
}

// \bThread\.sleep\s*\(
fn coincide_thread_sleep(s: &str) -> bool {
    let literal = "Thread.sleep";
    for (pos, _) in s.match_indices(literal) {
        if !hay_limite_antes(s, pos) {
            continue;
        }
        let fin = pos + literal.len();
        if matches!(tras_literal_salta_espacios(s, fin), Some('(')) {
            return true;
        }
    }
    false
}

// \bprintStackTrace\(\)
fn coincide_print_stack_trace(s: &str) -> bool {
    contiene_con_limite_antes(s, "printStackTrace()")
}

// (?<!["\w])TODO\(
fn coincide_todo(s: &str) -> bool {
    for (pos, _) in s.match_indices("TODO(") {
        let permitido = match s[..pos].chars().next_back() {
            Some(c) => c != '"' && !es_palabra(c),
            None => true,
        };
        if permitido {
            return true;
        }
    }
    false
}

// \bSystem\.currentTimeMillis\(\)
fn coincide_system_current_time_millis(s: &str) -> bool {
    contiene_con_limite_antes(s, "System.currentTimeMillis()")
}

fn recoge_kt(dir: &Path, salida: &mut Vec<PathBuf>) {
    let entradas = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        let tipo = match entrada.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };
        if tipo.is_dir() {
            recoge_kt(&ruta, salida);
        } else {
            let es_fichero = tipo.is_file() || (tipo.is_symlink() && ruta.is_file());
            if !es_fichero {
                continue;
            }
            if let Some(nombre) = ruta.file_name() {
                if nombre.to_string_lossy().ends_with(".kt") {
                    salida.push(ruta);
                }
            }
        }
    }
}

fn ruta_excluida_por_carpeta(ruta: &Path) -> bool {
    ruta.components().any(|c| {
        let parte = c.as_os_str();
        parte == OsStr::new("build") || parte == OsStr::new(".git")
    })
}

fn nombre_excluido(ruta: &Path) -> bool {
    match ruta.file_name() {
        Some(nombre) => {
            let nombre = nombre.to_string_lossy();
            EXCLUIR.iter().any(|x| nombre.contains(x))
        }
        None => false,
    }
}

/// Orders paths component-wise, as Python's `sorted(Path.rglob(...))`.
fn ordena_ficheros(ficheros: &mut [PathBuf]) {
    ficheros.sort_by(|a, b| {
        let ca: Vec<&OsStr> = a.components().map(|c| c.as_os_str()).collect();
        let cb: Vec<&OsStr> = b.components().map(|c| c.as_os_str()).collect();
        ca.cmp(&cb)
    });
}

fn resuelve_raiz(p: &Path) -> PathBuf {
    match fs::canonicalize(p) {
        Ok(r) => r,
        Err(_) => {
            if p.is_absolute() {
                p.to_path_buf()
            } else {
                std::env::current_dir().unwrap_or_default().join(p)
            }
        }
    }
}

/// Decodifica UTF-8 ignorando las secuencias inválidas, como `errors='ignore'`.
fn decodifica_utf8_ignorando(bytes: &[u8]) -> String {
    let mut salida = String::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match std::str::from_utf8(&bytes[i..]) {
            Ok(s) => {
                salida.push_str(s);
                break;
            }
            Err(e) => {
                let valido = e.valid_up_to();
                if valido > 0 {
                    if let Ok(s) = std::str::from_utf8(&bytes[i..i + valido]) {
                        salida.push_str(s);
                    }
                    i += valido;
                }
                match e.error_len() {
                    Some(n) => i += n,
                    None => break,
                }
            }
        }
    }
    salida
}

/// Traducción universal de saltos de línea de `read_text()`: CRLF y CR -> LF.
fn normaliza_saltos(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    let mut chars = texto.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            salida.push('\n');
        } else {
            salida.push(c);
        }
    }
    salida
}

fn es_salto_de_linea_python(c: char) -> bool {
    matches!(
        c,
        '\n' | '\u{0b}'
            | '\u{0c}'
            | '\u{1c}'
            | '\u{1d}'
            | '\u{1e}'
            | '\u{85}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

/// Como `str.splitlines()` de Python sobre texto ya normalizado.
fn parte_lineas(s: &str) -> Vec<&str> {
    let mut res = Vec::new();
    let mut inicio = 0usize;
    for (i, c) in s.char_indices() {
        if es_salto_de_linea_python(c) {
            res.push(&s[inicio..i]);
            inicio = i + c.len_utf8();
        }
    }
    if inicio < s.len() {
        res.push(&s[inicio..]);
    }
    res
}

fn recorta(linea: &str) -> String {
    linea
        .trim_matches(es_espacio_python)
        .chars()
        .take(110)
        .collect()
}

struct Hallazgo {
    rel: String,
    linea: usize,
    texto: String,
}

fn busca_patron(raiz: &Path, ficheros: &[PathBuf], matcher: fn(&str) -> bool) -> Vec<Hallazgo> {
    let mut hits = Vec::new();
    for f in ficheros {
        let bytes = match fs::read(f) {
            Ok(b) => b,
            Err(_) => continue,
        };
        let crudo = decodifica_utf8_ignorando(&bytes);
        let normalizado = normaliza_saltos(&crudo);
        let rel = f.strip_prefix(raiz).unwrap_or(f).to_string_lossy().into_owned();
        for (i, linea) in parte_lineas(&normalizado).iter().enumerate() {
            if matcher(linea) {
                hits.push(Hallazgo {
                    rel: rel.clone(),
                    linea: i + 1,
                    texto: recorta(linea),
                });
            }
        }
    }
    hits
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        print!("{AYUDA}\n");
        return ExitCode::from(2);
    }
    let raiz = resuelve_raiz(Path::new(&args[0]));
    let todas = args.iter().any(|a| a == "--todas");

    let mut ficheros = Vec::new();
    recoge_kt(&raiz, &mut ficheros);
    ficheros.retain(|f| !ruta_excluida_por_carpeta(f) && !nombre_excluido(f));
    ordena_ficheros(&mut ficheros);

    let mut total = 0usize;
    for patron in PATRONES {
        let hits = busca_patron(&raiz, &ficheros, patron.coincide);
        if hits.is_empty() {
            continue;
        }
        println!("\n### {} — {} uso(s)", patron.nombre, hits.len());
        total += hits.len();
        let limite = if todas { hits.len() } else { hits.len().min(8) };
        for h in &hits[..limite] {
            println!("  {}:{}", h.rel, h.linea);
            println!("    {}", h.texto);
        }
        if !todas && hits.len() > 8 {
            println!("  … y {} más (--todas)", hits.len() - 8);
        }
    }
    println!("\nTOTAL marcas: {total}");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matcher_globalscope_launch() {
        assert!(coincide_globalscope_launch("GlobalScope.launch {"));
        assert!(coincide_globalscope_launch("\tGlobalScope.launch(Dispatchers.IO)"));
        assert!(coincide_globalscope_launch("\"GlobalScope.launch\""));
        assert!(!coincide_globalscope_launch("GlobalScope.launchX"));
        assert!(!coincide_globalscope_launch("XGlobalScope.launch"));
        assert!(!coincide_globalscope_launch("globalScope.launch"));
    }

    #[test]
    fn matcher_runblocking() {
        assert!(coincide_runblocking("runBlocking {"));
        assert!(coincide_runblocking("runBlocking("));
        assert!(coincide_runblocking("val x = runBlocking   {"));
        assert!(coincide_runblocking("runBlocking\t("));
        assert!(!coincide_runblocking("runBlocking"));
        assert!(!coincide_runblocking("runBlocking sin parentesis"));
        assert!(!coincide_runblocking("runBlockingX {"));
        assert!(!coincide_runblocking("xrunBlocking {"));
    }

    #[test]
    fn matcher_memory_cache_policy() {
        assert!(coincide_memory_cache_policy(
            "MemoryCachePolicy().memoryCachePolicy(CachePolicy.DISABLED)"
        ));
        assert!(!coincide_memory_cache_policy(
            "memoryCachePolicy(CachePolicy.ENABLED)"
        ));
        assert!(!coincide_memory_cache_policy(
            "memoryCachePolicy (CachePolicy.DISABLED)"
        ));
    }

    #[test]
    fn matcher_thread_sleep() {
        assert!(coincide_thread_sleep("Thread.sleep(1000)"));
        assert!(coincide_thread_sleep("Thread.sleep \t (1000)"));
        assert!(coincide_thread_sleep("  x; Thread.sleep("));
        assert!(!coincide_thread_sleep("Thread.sleep"));
        assert!(!coincide_thread_sleep("Thread.sleep 100"));
        assert!(!coincide_thread_sleep("xThread.sleep(1)"));
        assert!(!coincide_thread_sleep("Thread.sleepy("));
    }

    #[test]
    fn matcher_print_stack_trace() {
        assert!(coincide_print_stack_trace("e.printStackTrace()"));
        assert!(coincide_print_stack_trace("printStackTrace()"));
        assert!(coincide_print_stack_trace("printStackTrace()x"));
        assert!(!coincide_print_stack_trace("xprintStackTrace()"));
        assert!(!coincide_print_stack_trace("printStackTrace( )"));
        assert!(!coincide_print_stack_trace("printStackTrace"));
    }

    #[test]
    fn matcher_todo() {
        assert!(coincide_todo("TODO()"));
        assert!(coincide_todo("    TODO(arreglar esto)"));
        assert!(coincide_todo("'TODO(x)"));
        assert!(coincide_todo("x: TODO(y)"));
        assert!(!coincide_todo("\"TODO(falso)\""));
        assert!(!coincide_todo("xTODO(x)"));
        assert!(!coincide_todo("_TODO(x)"));
        assert!(!coincide_todo("9TODO(x)"));
        assert!(!coincide_todo("TODO sin parentesis"));
    }

    #[test]
    fn matcher_system_current_time_millis() {
        assert!(coincide_system_current_time_millis("System.currentTimeMillis()"));
        assert!(coincide_system_current_time_millis(
            "val t = System.currentTimeMillis()"
        ));
        assert!(coincide_system_current_time_millis(
            "System.currentTimeMillis()x"
        ));
        assert!(!coincide_system_current_time_millis(
            "xSystem.currentTimeMillis()"
        ));
        assert!(!coincide_system_current_time_millis(
            "System.currentTimeMillis ( )"
        ));
        assert!(!coincide_system_current_time_millis("System.currentTimeMillis"));
    }

    #[test]
    fn recorta_strip_y_110_caracteres() {
        let larga = format!("   {}   ", "á".repeat(120));
        let r = recorta(&larga);
        assert_eq!(r.chars().count(), 110);
        assert_eq!(recorta("  \t hola \u{a0}"), "hola");
    }

    #[test]
    fn lineas_como_python() {
        assert_eq!(parte_lineas(""), Vec::<&str>::new());
        assert_eq!(parte_lineas("a\n"), vec!["a"]);
        assert_eq!(parte_lineas("a\n\n"), vec!["a", ""]);
        assert_eq!(normaliza_saltos("a\r\nb\rc"), "a\nb\nc");
    }
}

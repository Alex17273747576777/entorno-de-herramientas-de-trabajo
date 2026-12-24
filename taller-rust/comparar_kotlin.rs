//! comparar_kotlin.rs · comparación paralela de repos Kotlin (base contra forks).
//!
//! Par Rust de `habilidades/comparar.py` (misma salida y códigos). Cuenta marcas de riesgo
//! por usos reales (`GlobalScope.launch`, no la palabra suelta), ficheros .kt, líneas,
//! compileSdk, tests por módulo y subsistemas por nombre de fichero.
//! Uso: comparar_kotlin <base> <fork> [<fork2> ...]   |   comparar_kotlin --autoprueba

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub const DOC: &str = "COMPARACIÓN PARALELA · una base (Komikku) contra uno o varios forks.\n\nCorregido respecto de la primera versión: `\\bGlobalScope\\b` capturaba también los comentarios\n(«…memory leaks when GlobalScope is used») y daba 13 donde hay 6, además de falsear la atribución.\nAhora cuenta USOS (`GlobalScope.launch`), que es lo que produce el fallo.\n\nUso:\n    python3 comparar.py <base> <fork> [<fork2> ...]\n    python3 comparar.py --autoprueba";

pub const MARCAS: [&str; 8] = [
    "memoryCachePolicy(DISABLED)",
    "runBlocking(",
    "GlobalScope.launch",
    "TODO(",
    "FIXME",
    "println(",
    "printStackTrace",
    "Thread.sleep(",
];
pub const SUBSISTEMAS: [&str; 6] = ["anime", "novel", "player", "translation", "ocr", "torrent"];

fn es_palabra(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

fn borde_antes(t: &[char], i: usize) -> bool {
    i == 0 || !es_palabra(t[i - 1])
}
fn borde_despues(t: &[char], j: usize) -> bool {
    j >= t.len() || !es_palabra(t[j])
}

/// Ocurrencias no solapadas de un literal.
fn conteo_literal(texto: &str, lit: &str) -> usize {
    texto.matches(lit).count()
}

/// Ocurrencias de `lit` con borde de palabra antes y/o después.
fn conteo_bordeado(texto: &str, lit: &str, antes: bool, despues: bool) -> usize {
    let t: Vec<char> = texto.chars().collect();
    let l: Vec<char> = lit.chars().collect();
    if l.is_empty() || t.len() < l.len() {
        return 0;
    }
    let mut n = 0;
    let mut i = 0;
    while i + l.len() <= t.len() {
        if t[i..i + l.len()] == l[..]
            && (!antes || borde_antes(&t, i))
            && (!despues || borde_despues(&t, i + l.len()))
        {
            n += 1;
            i += l.len();
        } else {
            i += 1;
        }
    }
    n
}

/// `\b<lit>\s*[({]` o `\b<lit>\s*\(` según `extra`: caracteres que deben seguir tras los espacios.
fn conteo_con_apertura(texto: &str, lit: &str, extra: &[char]) -> usize {
    let t: Vec<char> = texto.chars().collect();
    let l: Vec<char> = lit.chars().collect();
    if t.len() < l.len() {
        return 0;
    }
    let mut n = 0;
    let mut i = 0;
    while i + l.len() <= t.len() {
        if t[i..i + l.len()] == l[..] && borde_antes(&t, i) {
            let mut j = i + l.len();
            while j < t.len() && t[j].is_whitespace() {
                j += 1;
            }
            if j < t.len() && extra.contains(&t[j]) {
                n += 1;
                i = j;
                continue;
            }
        }
        i += 1;
    }
    n
}

/// `(?<!["\w])TODO\(` : el carácter anterior no es comilla ni palabra.
fn conteo_todo(texto: &str) -> usize {
    let t: Vec<char> = texto.chars().collect();
    let l: Vec<char> = "TODO(".chars().collect();
    let mut n = 0;
    if t.len() < l.len() {
        return 0;
    }
    for i in 0..=t.len() - l.len() {
        if t[i..i + l.len()] == l[..] {
            let ok = i == 0 || (t[i - 1] != '"' && !es_palabra(t[i - 1]));
            if ok {
                n += 1;
            }
        }
    }
    n
}

pub fn conteo_marca(nombre: &str, texto: &str) -> usize {
    match nombre {
        "memoryCachePolicy(DISABLED)" => conteo_literal(texto, "memoryCachePolicy(CachePolicy.DISABLED)"),
        "runBlocking(" => conteo_con_apertura(texto, "runBlocking", &['(', '{']),
        "GlobalScope.launch" => conteo_bordeado(texto, "GlobalScope.launch", true, true),
        "TODO(" => conteo_todo(texto),
        "FIXME" => conteo_bordeado(texto, "FIXME", true, true),
        "println(" => conteo_bordeado(texto, "println(", true, false),
        "printStackTrace" => conteo_literal(texto, "printStackTrace"),
        "Thread.sleep(" => conteo_con_apertura(texto, "Thread.sleep", &['(']),
        _ => 0,
    }
}

pub struct Datos {
    pub kt: usize,
    pub lineas: usize,
    pub conteo: [usize; 8],
    pub tests: BTreeMap<String, usize>,
    pub subs: [usize; 6],
}

fn leer_normalizado(p: &Path) -> Option<String> {
    let b = std::fs::read(p).ok()?;
    let s = String::from_utf8_lossy(&b).into_owned();
    Some(s.replace("\r\n", "\n").replace('\r', "\n"))
}

fn a_ficheros_kt(raiz: &Path) -> Vec<PathBuf> {
    let mut salida = Vec::new();
    let mut pila = vec![raiz.to_path_buf()];
    while let Some(d) = pila.pop() {
        let Ok(es) = std::fs::read_dir(&d) else { continue };
        for e in es.flatten() {
            let p = e.path();
            if p.is_dir() {
                if e.file_name() != ".git" {
                    pila.push(p);
                }
            } else if p.extension().map(|x| x == "kt").unwrap_or(false) {
                salida.push(p);
            }
        }
    }
    salida.sort();
    salida
}

fn tiene_componente(p: &Path, nombre: &str) -> bool {
    p.components().any(|c| c.as_os_str() == nombre)
}

pub fn recorrer(raiz: &Path) -> Datos {
    let mut d = Datos { kt: 0, lineas: 0, conteo: [0; 8], tests: BTreeMap::new(), subs: [0; 6] };
    for f in a_ficheros_kt(raiz) {
        if tiene_componente(&f, "build") || tiene_componente(&f, ".git") {
            continue;
        }
        d.kt += 1;
        let Some(texto) = leer_normalizado(&f) else { continue };
        d.lineas += texto.matches('\n').count();
        for (i, m) in MARCAS.iter().enumerate() {
            d.conteo[i] += conteo_marca(m, &texto);
        }
        if tiene_componente(&f, "src") && tiene_componente(&f, "test") {
            let modulo = f.strip_prefix(raiz).unwrap_or(&f)
                .components().next().map(|c| c.as_os_str().to_string_lossy().into_owned())
                .unwrap_or_default();
            *d.tests.entry(modulo).or_insert(0) += 1;
        }
        let bajo = f.to_string_lossy().to_lowercase();
        for (i, s) in SUBSISTEMAS.iter().enumerate() {
            if bajo.contains(s) {
                d.subs[i] += 1;
            }
        }
    }
    d
}

pub fn extrae_sdk_toml(texto: &str) -> Option<String> {
    let clave = "android-sdk-compile";
    let pos = texto.find(clave)?;
    let resto = texto[pos + clave.len()..].trim_start();
    let resto = resto.strip_prefix('=')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let fin = resto.find('"')?;
    Some(resto[..fin].to_string())
}

pub fn extrae_sdk_config(texto: &str) -> Option<String> {
    let clave = "COMPILE_SDK";
    let pos = texto.find(clave)?;
    let resto = texto[pos + clave.len()..].trim_start();
    let resto = resto.strip_prefix('=')?.trim_start();
    let token: String = resto.chars().take_while(|c| !c.is_whitespace()).collect();
    let limpio = token.trim_end_matches(';');
    if limpio.is_empty() { None } else { Some(limpio.to_string()) }
}

pub fn compile_sdk(raiz: &Path) -> String {
    let dir = raiz.join("gradle");
    if let Ok(es) = std::fs::read_dir(&dir) {
        let mut tomls: Vec<PathBuf> = es.flatten().map(|e| e.path())
            .filter(|p| p.extension().map(|x| x == "toml").unwrap_or(false)
                && p.file_name().map(|n| n.to_string_lossy().ends_with(".versions.toml")).unwrap_or(false))
            .collect();
        tomls.sort();
        for t in tomls {
            if let Some(s) = leer_normalizado(&t).and_then(|x| extrae_sdk_toml(&x)) {
                return s;
            }
        }
    }
    for f in a_ficheros_kt(raiz) {
        if f.file_name().map(|n| n != "AndroidConfig.kt").unwrap_or(true) || tiene_componente(&f, "build") {
            continue;
        }
        if let Some(s) = leer_normalizado(&f).and_then(|x| extrae_sdk_config(&x)) {
            return s;
        }
    }
    "?".to_string()
}

pub fn comparar(base: &Path, forks: &[PathBuf]) -> i32 {
    let rutas: Vec<PathBuf> = std::iter::once(base.to_path_buf()).chain(forks.iter().cloned()).collect();
    let datos: Vec<Datos> = rutas.iter().map(|r| recorrer(r)).collect();
    let nombres: Vec<String> = std::iter::once("base".to_string())
        .chain(forks.iter().map(|f| f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()))
        .collect();
    let ancho = (10usize).max(nombres.iter().map(|n| n.chars().count()).max().unwrap_or(0)) + 2;
    let fila_txt = |etiqueta: &str, valores: Vec<String>| {
        let mut s = format!("{etiqueta:<28}");
        for v in valores { s.push_str(&format!("{v:>ancho$}")); }
        println!("{s}");
    };
    fila_txt("", nombres.clone());
    fila_txt("ficheros .kt", datos.iter().map(|d| d.kt.to_string()).collect());
    fila_txt("líneas", datos.iter().map(|d| d.lineas.to_string()).collect());
    fila_txt("compileSdk", rutas.iter().map(|r| compile_sdk(r)).collect());
    println!();
    for (i, m) in MARCAS.iter().enumerate() {
        let fila: Vec<usize> = datos.iter().map(|d| d.conteo[i]).collect();
        let marca = if fila[1..].iter().any(|v| *v as i64 - fila[0] as i64 > 0) { "  <--" } else { "" };
        let mut s = format!("{m:<28}");
        for v in &fila { s.push_str(&format!("{v:>ancho$}")); }
        println!("{s}{marca}");
    }
    println!();
    println!("subsistemas (ficheros cuyo nombre los menciona):");
    for (i, s) in SUBSISTEMAS.iter().enumerate() {
        let mut linea = format!("  {s:<12}");
        for d in &datos { linea.push_str(&format!("{:>ancho$}", d.subs[i])); }
        println!("{linea}");
    }
    println!();
    let mut cab = format!("  {:<16}", "módulo");
    for n in &nombres { cab.push_str(&format!("{n:>ancho$}")); }
    println!("{cab}");
    let modulos: std::collections::BTreeSet<String> = datos.iter().flat_map(|d| d.tests.keys().cloned()).collect();
    for m in &modulos {
        let mut linea = format!("  {m:<16}");
        for d in &datos { linea.push_str(&format!("{:>ancho$}", d.tests.get(m).copied().unwrap_or(0))); }
        println!("{linea}");
    }
    let mut tot = format!("  {:<16}", "TOTAL tests");
    for d in &datos { let v: usize = d.tests.values().sum(); tot.push_str(&format!("{v:>ancho$}")); }
    println!("{tot}");

    let peores: Vec<&str> = MARCAS.iter().enumerate()
        .filter(|(i, _)| datos[1..].iter().any(|d| d.conteo[*i] > datos[0].conteo[*i]))
        .map(|(_, m)| *m).collect();
    if !peores.is_empty() {
        println!("\n  ATENCIÓN: algún fork tiene MÁS marcas de riesgo que la base en: {}", peores.join(", "));
    }
    if peores.is_empty() { 0 } else { 1 }
}

pub fn autoprueba() -> i32 {
    let tmp = std::env::temp_dir().join(format!("comparar-auto-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let a = tmp.join("base");
    let b = tmp.join("fork");
    std::fs::create_dir_all(a.join("app/src/main")).unwrap();
    std::fs::create_dir_all(b.join("app/src/main")).unwrap();
    std::fs::write(a.join("app/src/main/A.kt"), "fun a() { println(\"x\") }\n").unwrap();
    std::fs::write(b.join("app/src/main/B.kt"),
        "/** cuidado: memory leaks when GlobalScope is used */\nfun b() { println(\"y\") }\nfun c() { GlobalScope.launch { } }\n").unwrap();
    std::fs::create_dir_all(a.join("gradle")).unwrap();
    std::fs::write(a.join("gradle/mihon.versions.toml"), "android-sdk-compile = \"36\"").unwrap();
    std::fs::write(b.join("app/AndroidConfig.kt"), "const val COMPILE_SDK = 37").unwrap();
    let mut fallos = 0;
    let cb = recorrer(&b);
    let gs = cb.conteo[MARCAS.iter().position(|m| *m == "GlobalScope.launch").unwrap()];
    if gs != 1 {
        println!("  FALLO: GlobalScope mal contado ({gs}, esperado 1)"); fallos += 1;
    }
    let (sa, sb) = (compile_sdk(&a), compile_sdk(&b));
    if sa != "36" || sb != "37" {
        println!("  FALLO: compileSdk ({sa}, {sb})"); fallos += 1;
    }
    if comparar(&a, &[b.clone()]) != 1 {
        println!("  FALLO: no marca el riesgo"); fallos += 1;
    }
    println!("\n  autoprueba comparar: 3 comprobaciones, {fallos} fallos");
    let _ = std::fs::remove_dir_all(&tmp);
    if fallos == 0 { 0 } else { 1 }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--autoprueba") {
        return ExitCode::from(autoprueba() as u8);
    }
    if args.len() < 2 {
        println!("{DOC}");
        return ExitCode::from(2);
    }
    let base = PathBuf::from(&args[0]);
    let forks: Vec<PathBuf> = args[1..].iter().map(PathBuf::from).collect();
    ExitCode::from(comparar(&base, &forks) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_comentario_no_cuenta_como_uso() {
        let t = "/** cuidado: memory leaks when GlobalScope is used */\nfun c() { GlobalScope.launch { } }\n";
        assert_eq!(conteo_marca("GlobalScope.launch", t), 1);
    }
    #[test]
    fn bordes_de_palabra() {
        assert_eq!(conteo_marca("FIXME", "FIXME xFIXME FIXME2 FIXME"), 2);
        assert_eq!(conteo_marca("println(", "println( myprintln( println (fun"), 1);
    }
    #[test]
    fn todo_excluye_comilla_y_palabra() {
        assert_eq!(conteo_marca("TODO(", "TODO(x \"TODO(y) ATODO(z) TODO("), 2);
    }
    #[test]
    fn aperturas_tras_espacios() {
        assert_eq!(conteo_marca("runBlocking(", "runBlocking { runBlocking\n( runBlocking"), 2);
        assert_eq!(conteo_marca("Thread.sleep(", "Thread.sleep(100) Thread.sleep (200) xThread.sleep("), 2);
    }
    #[test]
    fn literales_sin_borde() {
        assert_eq!(conteo_marca("printStackTrace", "e.printStackTrace() printStackTraceX"), 2);
        assert_eq!(conteo_marca("memoryCachePolicy(DISABLED)", "memoryCachePolicy(CachePolicy.DISABLED)"), 1);
    }
    #[test]
    fn sdks() {
        assert_eq!(extrae_sdk_toml("android-sdk-compile = \"36\"").as_deref(), Some("36"));
        assert_eq!(extrae_sdk_config("const val COMPILE_SDK = 37;").as_deref(), Some("37"));
        assert_eq!(extrae_sdk_config("const val COMPILE_SDK = 37\n").as_deref(), Some("37"));
    }
}

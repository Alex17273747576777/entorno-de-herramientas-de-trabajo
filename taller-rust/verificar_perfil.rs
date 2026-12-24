//! verificar_perfil.rs — ¿el baseline-prof.txt versionado apunta a clases que aún existen?
//!
//! Contrasta las clases referenciadas por los `baseline-prof.txt` de un repo
//! (filas de perfil Android) con las clases Kotlin realmente declaradas en el
//! árbol, y avisa de los ficheros `.kt` cuya carpeta no coincide con su
//! `package`. Sale 0 si puede medir, 2 si no hay ningún perfil.
//! Uso: verificar_perfil <repo> [--ejemplos N] [--autoprueba]

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

// Docstring exacto del Python: se imprime tal cual cuando no hay argumentos
// (allí `print(__doc__)` añade además el salto final).
const AYUDA: &str = "verificar_perfil.py — ¿el baseline-prof.txt versionado apunta a clases que aún existen?\n\nCuidado aprendido a golpes: este medidor dio «100 % peso muerto» también en Komikku, que es imposible.\nEl fallo estaba en el propio medidor — comparaba `tachiyomi/core/preference/Preference` (ruta con\nbarras) contra FQN con puntos. Un medidor con ese defecto siempre encuentra el desastre que busca.\nPor eso lleva autoprueba: un caso donde SÍ debe coincidir y otro donde NO.\n\nUso:  python3 verificar_perfil.py <repo> [--ejemplos N] [--autoprueba]\n";

const MODIFICADORES: &[&str] = &[
    "public", "internal", "private", "protected", "abstract", "open", "sealed", "data", "enum",
    "annotation", "inner", "value", "inline", "expect", "actual", "external",
];

const PALABRAS_CLAVE: &[&str] = &["class", "interface", "object", "typealias"];

// PROPIOS = re.compile(r"^(eu\.kanade|tachiyomi|com\.shinku|xyz\.nulldev)")
// `re.match` ancla al principio, pero no hay límite de palabra detrás.
const PREFIJOS_PROPIOS: &[&str] = &["eu.kanade", "tachiyomi", "com.shinku", "xyz.nulldev"];

/// Espacio según `str.isspace()`/`re \s` de Python (Rust cubre White_Space
/// Unicode; Python añade además U+001C..U+001F).
fn es_espacio_python(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{1c}'..='\u{1f}')
}

/// `\w` de Python: alfanumérico Unicode o `_`.
fn es_palabra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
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

/// `read_text(errors="ignore")`; None si hay error de E/S (el `OSError` del Python).
fn lee_texto(ruta: &Path) -> Option<String> {
    let bytes = fs::read(ruta).ok()?;
    Some(normaliza_saltos(&decodifica_utf8_ignorando(&bytes)))
}

fn salta_espacios(chars: &[char], mut pos: usize) -> usize {
    while pos < chars.len() && es_espacio_python(chars[pos]) {
        pos += 1;
    }
    pos
}

fn empieza_en(chars: &[char], pos: usize, literal: &str) -> bool {
    literal
        .chars()
        .enumerate()
        .all(|(i, c)| chars.get(pos + i) == Some(&c))
}

/// Posiciones donde `^` ancla con `re.M`: el 0 y justo tras cada `\n`
/// (el texto ya viene con saltos normalizados, como tras `read_text()`).
fn anclas(chars: &[char]) -> Vec<usize> {
    let mut v = vec![0usize];
    for (i, &c) in chars.iter().enumerate() {
        if c == '\n' {
            v.push(i + 1);
        }
    }
    v
}

// REGLA = re.compile(r"^[HPS]*L([^;]+);->") sobre `linea.strip()`.
// Las reglas reales NO empiezan por L: empiezan por banderas H/P/S y luego L.
fn clase_de_linea_perfil(linea: &str) -> Option<String> {
    let chars: Vec<char> = linea.chars().collect();
    let mut pos = 0usize;
    while pos < chars.len() && matches!(chars[pos], 'H' | 'P' | 'S') {
        pos += 1;
    }
    if pos >= chars.len() || chars[pos] != 'L' {
        return None;
    }
    pos += 1;
    let inicio = pos;
    while pos < chars.len() && chars[pos] != ';' {
        pos += 1;
    }
    if pos == inicio {
        return None; // [^;]+ exige al menos un carácter
    }
    if chars.get(pos + 1) != Some(&'-') || chars.get(pos + 2) != Some(&'>') {
        return None;
    }
    // m.group(1).split("$")[0].replace("/", ".") — las internas colapsan a la externa.
    let fqn: String = chars[inicio..pos]
        .iter()
        .take_while(|&&c| c != '$')
        .map(|&c| if c == '/' { '.' } else { c })
        .collect();
    if fqn.is_empty() {
        None
    } else {
        Some(fqn)
    }
}

fn clases_del_perfil_texto(texto: &str) -> BTreeSet<String> {
    let normalizado = normaliza_saltos(texto);
    let mut vistas = BTreeSet::new();
    for linea in parte_lineas(&normalizado) {
        let limpia = linea.trim_matches(es_espacio_python);
        if let Some(fqn) = clase_de_linea_perfil(limpia) {
            vistas.insert(fqn);
        }
    }
    vistas
}

fn clases_del_perfil(ruta: &Path) -> BTreeSet<String> {
    match lee_texto(ruta) {
        Some(texto) => clases_del_perfil_texto(&texto),
        None => BTreeSet::new(),
    }
}

fn es_propio(clase: &str) -> bool {
    PREFIJOS_PROPIOS.iter().any(|p| clase.starts_with(p))
}

// Intento en un ancla `^` de: ^\s*package\s+([\w.]+)
fn intenta_package(chars: &[char], ancla: usize) -> Option<String> {
    let mut pos = salta_espacios(chars, ancla);
    if !empieza_en(chars, pos, "package") {
        return None;
    }
    pos += "package".len();
    match chars.get(pos) {
        Some(&c) if es_espacio_python(c) => {}
        _ => return None, // \s+ exige al menos un espacio
    }
    pos = salta_espacios(chars, pos);
    let inicio = pos;
    while pos < chars.len() && (es_palabra(chars[pos]) || chars[pos] == '.') {
        pos += 1;
    }
    if pos == inicio {
        None
    } else {
        Some(chars[inicio..pos].iter().collect())
    }
}

fn busca_package(texto: &str) -> Option<String> {
    let normalizado = normaliza_saltos(texto);
    let chars: Vec<char> = normalizado.chars().collect();
    for ancla in anclas(&chars) {
        if let Some(pkg) = intenta_package(&chars, ancla) {
            return Some(pkg);
        }
    }
    None
}

// Intento en un ancla `^` de:
//   ^\s*(?:@\w+\s*)*
//   (?:(?:public|…|external)\s+)*
//   (?:class|interface|object|typealias)\s+([A-Za-z_]\w*)
// Los conjuntos de tokens son disjuntos y cada `\s`/`\s+` voraz solo puede
// retroceder hasta dejar un espacio ante un token que no lo admite, así que
// la lectura voraz de tokens equivale a la del motor regex con backtracking.
fn intenta_clase(chars: &[char], ancla: usize) -> Option<(String, usize)> {
    let mut pos = salta_espacios(chars, ancla);
    while pos < chars.len() && chars[pos] == '@' {
        pos += 1;
        let inicio = pos;
        while pos < chars.len() && es_palabra(chars[pos]) {
            pos += 1;
        }
        if pos == inicio {
            return None; // @\w+ exige la palabra
        }
        pos = salta_espacios(chars, pos);
    }
    loop {
        let mut hallado = None;
        for m in MODIFICADORES {
            let largo = m.chars().count();
            if empieza_en(chars, pos, m) {
                match chars.get(pos + largo) {
                    Some(&c) if es_espacio_python(c) => {
                        hallado = Some(largo);
                        break;
                    }
                    _ => {}
                }
            }
        }
        match hallado {
            Some(largo) => pos = salta_espacios(chars, pos + largo),
            None => break,
        }
    }
    let mut largo_kw = None;
    for kw in PALABRAS_CLAVE {
        let largo = kw.chars().count();
        if empieza_en(chars, pos, kw) {
            match chars.get(pos + largo) {
                Some(&c) if es_espacio_python(c) => {
                    largo_kw = Some(largo);
                    break;
                }
                _ => {}
            }
        }
    }
    let largo = largo_kw?;
    pos = salta_espacios(chars, pos + largo);
    match chars.get(pos) {
        Some(&c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return None,
    }
    let inicio = pos;
    pos += 1;
    while pos < chars.len() && es_palabra(chars[pos]) {
        pos += 1;
    }
    Some((chars[inicio..pos].iter().collect(), pos))
}

/// Nombres declarados, como el `re.finditer(patron, texto, re.M)` del Python:
/// escaneo sin solapes desde el fin de cada coincidencia.
fn nombres_de_clases(texto: &str) -> Vec<String> {
    let normalizado = normaliza_saltos(texto);
    let chars: Vec<char> = normalizado.chars().collect();
    let mut nombres = Vec::new();
    let mut desde = 0usize;
    for ancla in anclas(&chars) {
        if ancla < desde {
            continue;
        }
        if let Some((nombre, fin)) = intenta_clase(&chars, ancla) {
            nombres.push(nombre);
            desde = fin;
        }
    }
    nombres
}

struct Entrada {
    ruta: PathBuf,
    es_dir: bool,
}

/// `os.scandir` en el orden del sistema; ante OSError, vacío (como el glob).
fn entradas(dir: &Path) -> Vec<Entrada> {
    match fs::read_dir(dir) {
        Ok(it) => it
            .flatten()
            .map(|e| {
                let es_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
                Entrada { ruta: e.path(), es_dir }
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn es_nombre_kt(ruta: &Path) -> bool {
    match ruta.file_name() {
        Some(n) => n.to_string_lossy().ends_with(".kt"),
        None => false,
    }
}

fn hijos_kt(dir: &Path) -> Vec<PathBuf> {
    entradas(dir)
        .into_iter()
        .filter(|e| es_nombre_kt(&e.ruta))
        .map(|e| e.ruta)
        .collect()
}

/// Recorrido equivalente al `raiz.rglob("*.kt")` de pathlib en Python 3.14:
/// primero los hijos directos que coinciden y luego una pila LIFO de
/// directorios (sin seguir enlaces a directorios); al sacar cada directorio
/// de la pila se emiten sus hijos `.kt` y se apilan sus subdirectorios en el
/// orden de `scandir`.
fn rglob_kt(raiz: &Path) -> Vec<PathBuf> {
    let mut salida = hijos_kt(raiz);
    let mut pila: Vec<PathBuf> = vec![raiz.to_path_buf()];
    while let Some(dir) = pila.pop() {
        for entrada in entradas(&dir) {
            if entrada.es_dir {
                salida.extend(hijos_kt(&entrada.ruta));
                pila.push(entrada.ruta);
            }
        }
    }
    salida
}

/// Equivalente a `raiz.rglob("baseline-prof.txt")` (mismo recorrido).
fn rglob_baseline(raiz: &Path) -> Vec<PathBuf> {
    let mut salida = Vec::new();
    let nombre = OsStr::new("baseline-prof.txt");
    let candidato = raiz.join(nombre);
    if fs::symlink_metadata(&candidato).is_ok() {
        salida.push(candidato);
    }
    let mut pila: Vec<PathBuf> = vec![raiz.to_path_buf()];
    while let Some(dir) = pila.pop() {
        for entrada in entradas(&dir) {
            if entrada.es_dir {
                let candidato = entrada.ruta.join(nombre);
                if fs::symlink_metadata(&candidato).is_ok() {
                    salida.push(candidato);
                }
                pila.push(entrada.ruta);
            }
        }
    }
    salida
}

fn ruta_tiene_componente(ruta: &Path, nombre: &str) -> bool {
    ruta.components()
        .any(|c| c.as_os_str() == OsStr::new(nombre))
}

fn excluida_kt(ruta: &Path) -> bool {
    ruta_tiene_componente(ruta, "build") || ruta_tiene_componente(ruta, ".git")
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

fn relativo(raiz: &Path, ruta: &Path) -> String {
    ruta.strip_prefix(raiz)
        .unwrap_or(ruta)
        .to_string_lossy()
        .into_owned()
}

fn clases_del_arbol(raiz: &Path) -> BTreeSet<String> {
    let mut fuentes = BTreeSet::new();
    for f in rglob_kt(raiz) {
        if excluida_kt(&f) {
            continue;
        }
        // except OSError: continue
        let Some(texto) = lee_texto(&f) else { continue };
        let pkg = busca_package(&texto).unwrap_or_default();
        for nombre in nombres_de_clases(&texto) {
            if pkg.is_empty() {
                fuentes.insert(nombre);
            } else {
                fuentes.insert(format!("{pkg}.{nombre}"));
            }
        }
    }
    fuentes
}

/// Ficheros cuya carpeta no termina en su propio `package`.
fn desajustes_ruta_paquete(raiz: &Path) -> Vec<(String, String)> {
    let mut fuera = Vec::new();
    for f in rglob_kt(raiz) {
        if excluida_kt(&f) {
            continue;
        }
        let Some(t) = lee_texto(&f) else { continue };
        let Some(pkg) = busca_package(&t) else { continue };
        let padre = f
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
            .replace('\\', "/");
        if !padre.ends_with(&pkg.replace('.', "/")) {
            fuera.push((relativo(raiz, &f), pkg));
        }
    }
    fuera
}

// SHA-256 (FIPS 180-4) en std puro.
const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256_hex(datos: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = datos.to_vec();
    let bits = (datos.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for bloque in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                bloque[i * 4],
                bloque[i * 4 + 1],
                bloque[i * 4 + 2],
                bloque[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K256[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut salida = String::with_capacity(64);
    for v in h {
        salida.push_str(&format!("{v:08x}"));
    }
    salida
}

/// Como `lista[:ejemplos]` de Python (también con cero o negativos).
fn cuantos_mostrar(total: usize, ejemplos: i64) -> usize {
    let t = total as i64;
    if ejemplos >= 0 {
        t.min(ejemplos).max(0) as usize
    } else {
        t.saturating_add(ejemplos).max(0) as usize
    }
}

/// `str(Path(rel).parent)` en Python da "." si no hay carpeta.
fn padre_python(rel: &str) -> String {
    match rel.rfind('/') {
        Some(0) => "/".to_string(),
        Some(i) => rel[..i].to_string(),
        None => ".".to_string(),
    }
}

/// `str(Path(rel).parent).rsplit("/src/", 1)[-1].replace("/", ".")`
fn carpeta_de_rel(rel: &str) -> String {
    let padre = padre_python(rel);
    let resto = match padre.rfind("/src/") {
        Some(i) => &padre[i + "/src/".len()..],
        None => &padre[..],
    };
    resto.replace('/', ".")
}

fn medir(raiz: &Path, ejemplos: i64) -> i32 {
    let perfiles: Vec<PathBuf> = rglob_baseline(raiz)
        .into_iter()
        .filter(|p| !ruta_tiene_componente(p, "build"))
        .collect();
    if perfiles.is_empty() {
        println!("  no hay baseline-prof.txt");
        return 2;
    }
    let arbol = clases_del_arbol(raiz);
    println!("  clases propias declaradas en el árbol: {}", arbol.len());
    let desajustes = desajustes_ruta_paquete(raiz);
    println!(
        "  ficheros .kt cuya carpeta NO coincide con su package: {}",
        desajustes.len()
    );
    let mostrados = cuantos_mostrar(desajustes.len(), ejemplos);
    for (rel, pkg) in desajustes.iter().take(mostrados) {
        println!("    {rel}");
        println!("      package {pkg}   <-- carpeta dice {}", carpeta_de_rel(rel));
    }
    if (desajustes.len() as i64) > ejemplos {
        println!(
            "    … y {} más",
            (desajustes.len() as i64).saturating_sub(ejemplos)
        );
    }
    for perfil in &perfiles {
        let refs = clases_del_perfil(perfil);
        let propias: BTreeSet<String> = refs.iter().filter(|c| es_propio(c)).cloned().collect();
        let viven: BTreeSet<String> = propias.intersection(&arbol).cloned().collect();
        let muertas: BTreeSet<String> = propias.difference(&arbol).cloned().collect();
        println!("\n=== {}", relativo(raiz, perfil));
        println!("  clases referenciadas (totales) : {}", refs.len());
        println!("  del propio producto            : {}", propias.len());
        if propias.is_empty() {
            println!("  que EXISTEN en el árbol        : {}", viven.len());
            println!("  que NO existen (peso muerto)   : {}", muertas.len());
        } else {
            println!(
                "  que EXISTEN en el árbol        : {}  ({:.0} %)",
                viven.len(),
                100.0 * viven.len() as f64 / propias.len() as f64
            );
            println!(
                "  que NO existen (peso muerto)   : {}  ({:.0} %)",
                muertas.len(),
                100.0 * muertas.len() as f64 / propias.len() as f64
            );
        }
        if !muertas.is_empty() {
            println!("  ejemplos de clases muertas:");
            let mostrados = cuantos_mostrar(muertas.len(), ejemplos);
            for c in muertas.iter().take(mostrados) {
                println!("    {c}");
            }
        }
        let hash = fs::read(perfil)
            .map(|b| sha256_hex(&b))
            .unwrap_or_default();
        println!("  sha256: {}", &hash[..hash.len().min(16)]);
    }
    0
}

/// `repr` de un conjunto de cadenas en Python (solo se ve si la autoprueba falla).
fn formato_conjunto(conjunto: &BTreeSet<String>) -> String {
    if conjunto.is_empty() {
        "set()".to_string()
    } else {
        let partes: Vec<String> = conjunto.iter().map(|c| format!("'{c}'")).collect();
        format!("{{{}}}", partes.join(", "))
    }
}

fn dir_temporal_autoprueba() -> Option<PathBuf> {
    let base = std::env::temp_dir();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for intento in 0..100u32 {
        let ruta = base.join(format!(
            "verificar_perfil-autoprueba-{}-{nanos}-{intento}",
            std::process::id()
        ));
        match fs::create_dir(&ruta) {
            Ok(()) => return Some(ruta),
            Err(_) => continue,
        }
    }
    None
}

fn autoprueba() -> i32 {
    let mut fallos = 0;
    let Some(tmp) = dir_temporal_autoprueba() else {
        eprintln!("  FALLO: no se pudo crear el directorio temporal");
        println!("\n  autoprueba verificar_perfil: 3 comprobaciones, 1 fallos");
        return 1;
    };
    let raiz = tmp.clone();
    let dir_kt = raiz.join("app/src/main/kotlin/tachiyomi/core/preference");
    let _ = fs::create_dir_all(&dir_kt);
    let _ = fs::write(
        dir_kt.join("Preference.kt"),
        "package tachiyomi.core.preference\n\ninternal class Preference<T>(val key: String)\n",
    );
    let perfil = raiz.join("app/src/main/baseline-prof.txt");
    let _ = fs::write(
        &perfil,
        "HSPLtachiyomi/core/preference/Preference;-><init>(Ljava/lang/String;)V\n\
         HSPLtachiyomi/core/preference/Preference$Companion;->get()V\n\
         HSPLtachiyomi/core/preference/Fantasma;->get()V\n",
    );
    let refs = clases_del_perfil(&perfil);
    let esperadas: BTreeSet<String> = [
        "tachiyomi.core.preference.Preference",
        "tachiyomi.core.preference.Fantasma",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    if refs != esperadas {
        println!("  FALLO: lectura del perfil -> {}", formato_conjunto(&refs));
        fallos += 1;
    }
    let arbol = clases_del_arbol(&raiz);
    if !arbol.contains("tachiyomi.core.preference.Preference") {
        println!("  FALLO: lectura del árbol -> {}", formato_conjunto(&arbol));
        fallos += 1;
    }
    let propias: BTreeSet<String> = refs.iter().filter(|c| es_propio(c)).cloned().collect();
    let viven: BTreeSet<String> = propias.intersection(&arbol).cloned().collect();
    if viven.len() != 1 || propias.difference(&arbol).count() != 1 {
        println!(
            "  FALLO: 1 viva y 1 muerta esperadas, salió {}",
            formato_conjunto(&viven)
        );
        fallos += 1;
    }
    let _ = fs::remove_dir_all(&tmp);
    println!("\n  autoprueba verificar_perfil: 3 comprobaciones, {fallos} fallos");
    if fallos == 0 {
        0
    } else {
        1
    }
}

/// Como `int()` de Python para ASCII (signo, espacios y guiones bajos entre
/// dígitos), con saturación si el número no cabe en un `i64`.
fn parsea_entero_python(texto: &str) -> Option<i64> {
    let t = texto.trim_matches(es_espacio_python);
    if t.is_empty() {
        return None;
    }
    let (negativo, cuerpo) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    if cuerpo.is_empty()
        || !cuerpo.starts_with(|c: char| c.is_ascii_digit())
        || !cuerpo.ends_with(|c: char| c.is_ascii_digit())
        || cuerpo.contains("__")
        || !cuerpo.chars().all(|c| c.is_ascii_digit() || c == '_')
    {
        return None;
    }
    let tope: u64 = if negativo {
        9_223_372_036_854_775_808
    } else {
        9_223_372_036_854_775_807
    };
    let mut valor: u64 = 0;
    for c in cuerpo.chars().filter(|&c| c != '_') {
        let d = c.to_digit(10)? as u64;
        valor = valor
            .saturating_mul(10)
            .saturating_add(d)
            .min(tope);
    }
    if negativo {
        if valor == 9_223_372_036_854_775_808 {
            Some(i64::MIN)
        } else {
            Some(-(valor as i64))
        }
    } else {
        Some(valor as i64)
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--autoprueba") {
        return ExitCode::from(autoprueba() as u8);
    }
    if args.is_empty() {
        print!("{AYUDA}\n");
        return ExitCode::from(2);
    }
    let mut ejemplos: i64 = 8;
    if let Some(pos) = args.iter().position(|a| a == "--ejemplos") {
        match args.get(pos + 1) {
            None => {
                eprintln!("IndexError: list index out of range");
                return ExitCode::from(1);
            }
            Some(v) => match parsea_entero_python(v) {
                Some(n) => ejemplos = n,
                None => {
                    eprintln!("ValueError: invalid literal for int() with base 10: '{v}'");
                    return ExitCode::from(1);
                }
            },
        }
    }
    let raiz = resuelve_raiz(Path::new(&args[0]));
    ExitCode::from(medir(&raiz, ejemplos) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conjunto(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn regla_de_perfil_con_banderas_y_sin_ellas() {
        assert_eq!(
            clase_de_linea_perfil("HSPLtachiyomi/core/preference/Preference;-><init>(X)V"),
            Some("tachiyomi.core.preference.Preference".to_string())
        );
        assert_eq!(
            clase_de_linea_perfil("Ltachiyomi/core/Foo;->get()V"),
            Some("tachiyomi.core.Foo".to_string())
        );
        assert_eq!(
            clase_de_linea_perfil("HLtachiyomi/core/Foo;->get()V"),
            Some("tachiyomi.core.Foo".to_string())
        );
    }

    #[test]
    fn las_internas_colapsan_a_la_externa() {
        assert_eq!(
            clase_de_linea_perfil("HSPLtachiyomi/core/preference/Preference$Companion;->get()V"),
            Some("tachiyomi.core.preference.Preference".to_string())
        );
        assert_eq!(
            clase_de_linea_perfil("HSPLtachiyomi/core/preference/Preference$A$B;->get()V"),
            Some("tachiyomi.core.preference.Preference".to_string())
        );
    }

    #[test]
    fn lineas_basura_no_son_reglas() {
        assert_eq!(clase_de_linea_perfil("basura sin regla"), None);
        assert_eq!(clase_de_linea_perfil("XSPLfoo/Bar;->get()V"), None);
        assert_eq!(clase_de_linea_perfil("HSPLfoo/Bar"), None);
        assert_eq!(clase_de_linea_perfil("HSPLfoo/Bar;get()V"), None);
        assert_eq!(clase_de_linea_perfil("HSPL;->get()V"), None);
        assert_eq!(clase_de_linea_perfil("HSPL$Foo;->get()V"), None);
        assert_eq!(clase_de_linea_perfil(""), None);
        assert_eq!(clase_de_linea_perfil("HSP"), None);
    }

    #[test]
    fn el_perfil_se_lee_con_strip_y_sin_duplicar() {
        let texto = "  HSPLtachiyomi/core/Foo;->a()V  \nHSPLtachiyomi/core/Foo;->b()V\n\
                     basura\nPLtachiyomi/core/Bar;->c()V\n";
        assert_eq!(
            clases_del_perfil_texto(texto),
            conjunto(&["tachiyomi.core.Foo", "tachiyomi.core.Bar"])
        );
    }

    #[test]
    fn propios_es_solo_prefijo() {
        assert!(es_propio("tachiyomi.core.preference.Preference"));
        assert!(es_propio("tachiyomiXotra"));
        assert!(es_propio("eu.kanade.tachiyomi.ui.Main"));
        assert!(es_propio("com.shinku.app.Main"));
        assert!(es_propio("xyz.nulldev.ts.Main"));
        assert!(!es_propio("com.example.Foo"));
        assert!(!es_propio("xtachiyomi.core.Foo"));
        assert!(!es_propio("eu.kanad.Foo"));
    }

    #[test]
    fn paquete_por_fichero() {
        assert_eq!(
            busca_package("package tachiyomi.core.preference\nclass X"),
            Some("tachiyomi.core.preference".to_string())
        );
        assert_eq!(
            busca_package("// comentario\n  package eu.kanade.domain\nclass X"),
            Some("eu.kanade.domain".to_string())
        );
        assert_eq!(busca_package("class X\n"), None);
        assert_eq!(busca_package("packagex eu.kanade\nclass X"), None);
        // [\w.]+ es voraz, también con el punto final.
        assert_eq!(
            busca_package("package a.b.\nclass X"),
            Some("a.b.".to_string())
        );
    }

    #[test]
    fn declaraciones_de_clase() {
        assert_eq!(nombres_de_clases("internal class Preference<T>(val k: String)"), vec!["Preference"]);
        assert_eq!(nombres_de_clases("public data class Foo"), vec!["Foo"]);
        assert_eq!(nombres_de_clases("sealed interface Bar"), vec!["Bar"]);
        assert_eq!(nombres_de_clases("object Singleton"), vec!["Singleton"]);
        assert_eq!(nombres_de_clases("typealias Alias = String"), vec!["Alias"]);
        assert_eq!(nombres_de_clases("enum class Color { RED }"), vec!["Color"]);
        assert_eq!(nombres_de_clases("annotation class Nota"), vec!["Nota"]);
        assert_eq!(
            nombres_de_clases("@Suppress data class ConAnotacion"),
            vec!["ConAnotacion"]
        );
        // La regex del Python no consume argumentos entre paréntesis:
        // una anotación con `(...)` deja la declaración sin enlazar.
        assert_eq!(
            nombres_de_clases("@Suppress(\"x\") data class ConParentesis"),
            Vec::<String>::new()
        );
        assert_eq!(nombres_de_clases("@Foo@Bar class Doble"), vec!["Doble"]);
        assert_eq!(nombres_de_clases("open\nclass EnDosLineas"), vec!["EnDosLineas"]);
        assert_eq!(nombres_de_clases("class\nSalto"), vec!["Salto"]);
        assert_eq!(
            nombres_de_clases("class A\nclass B\n"),
            vec!["A", "B"]
        );
        // Solo cuentan las que empiezan la línea (con espacios delante, sí).
        assert_eq!(nombres_de_clases("val x = 1; class Tarde"), Vec::<String>::new());
        assert_eq!(nombres_de_clases("    class Local"), vec!["Local"]);
        assert_eq!(nombres_de_clases("class A class B"), vec!["A"]);
        // Sin nombre válido o con la palabra pegada, no hay declaración.
        assert_eq!(nombres_de_clases("class"), Vec::<String>::new());
        assert_eq!(nombres_de_clases("class 9Mal"), Vec::<String>::new());
        assert_eq!(nombres_de_clases("publicx class Mal"), Vec::<String>::new());
        assert_eq!(nombres_de_clases("classes Mal"), Vec::<String>::new());
        assert_eq!(nombres_de_clases("data SinClase"), Vec::<String>::new());
    }

    #[test]
    fn sha256_vectores_conocidos() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let largo = vec![b'a'; 1000];
        assert_eq!(
            sha256_hex(&largo),
            "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
        );
    }

    #[test]
    fn recorte_de_ejemplos_como_python() {
        assert_eq!(cuantos_mostrar(5, 8), 5);
        assert_eq!(cuantos_mostrar(5, 2), 2);
        assert_eq!(cuantos_mostrar(5, 0), 0);
        assert_eq!(cuantos_mostrar(5, -1), 4);
        assert_eq!(cuantos_mostrar(5, -9), 0);
    }

    #[test]
    fn carpeta_desde_la_ruta_relativa() {
        assert_eq!(
            carpeta_de_rel("app/src/main/kotlin/tachiyomi/core/Foo.kt"),
            "main.kotlin.tachiyomi.core"
        );
        assert_eq!(carpeta_de_rel("src/Foo.kt"), "src");
        assert_eq!(carpeta_de_rel("Foo.kt"), ".");
        assert_eq!(carpeta_de_rel("a/b/Foo.kt"), "a.b");
    }

    #[test]
    fn entero_como_python() {
        assert_eq!(parsea_entero_python("3"), Some(3));
        assert_eq!(parsea_entero_python(" -2 "), Some(-2));
        assert_eq!(parsea_entero_python("+1_0"), Some(10));
        assert_eq!(parsea_entero_python("1__0"), None);
        assert_eq!(parsea_entero_python("_1"), None);
        assert_eq!(parsea_entero_python("x"), None);
        assert_eq!(parsea_entero_python(""), None);
        assert_eq!(parsea_entero_python("99999999999999999999"), Some(i64::MAX));
    }

    fn dir_temporal(etiqueta: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let ruta = std::env::temp_dir().join(format!(
            "verificar_perfil-test-{etiqueta}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&ruta).unwrap();
        ruta
    }

    fn escribe(ruta: &Path, texto: &str) {
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, texto).unwrap();
    }

    #[test]
    fn arbol_y_desajustes_con_build_y_git_excluidos() {
        let raiz = dir_temporal("arbol");
        escribe(
            &raiz.join("app/src/main/kotlin/tachiyomi/core/preference/Preference.kt"),
            "package tachiyomi.core.preference\n\ninternal class Preference<T>(val key: String)\n",
        );
        // Carpeta equivocada: el FQN es el del `package`, no el de la ruta.
        escribe(
            &raiz.join("app/src/main/kotlin/eu/kanade/carpeta_rara/Raro.kt"),
            "package eu.kanade.domain\n\nclass Raro\n",
        );
        // En build/ y en .git no cuentan.
        escribe(
            &raiz.join("app/build/generated/Fantasma.kt"),
            "package tachiyomi.core.preference\n\nclass Fantasma\n",
        );
        escribe(
            &raiz.join(".git/Oculto.kt"),
            "package tachiyomi.core.preference\n\nclass Oculto\n",
        );
        assert_eq!(
            clases_del_arbol(&raiz),
            conjunto(&[
                "tachiyomi.core.preference.Preference",
                "eu.kanade.domain.Raro",
            ])
        );
        assert_eq!(
            desajustes_ruta_paquete(&raiz),
            vec![(
                "app/src/main/kotlin/eu/kanade/carpeta_rara/Raro.kt".to_string(),
                "eu.kanade.domain".to_string()
            )]
        );
        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn autoprueba_interna_cuadra() {
        assert_eq!(autoprueba(), 0);
    }
}

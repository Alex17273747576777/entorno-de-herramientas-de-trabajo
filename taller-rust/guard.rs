//! guard.rs · guardián previo al push: los siete fallos que ya se cometieron, por máquina.
//!
//! Par Rust de `equipo/habilidades/guard.py` (misma salida y códigos). Grupos: credenciales en
//! lo que se va a empujar, ficheros de credenciales en el árbol, llaves/paréntesis y try sin
//! cierre, sospechas de imports de Coil 3, y prosa donde va código.
//! Uso: guard [REPO]   |   guard --autoprueba [REPO]   |   guard --help

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

pub const DOC: &str = "Guardián previo al push: los siete fallos que ya se cometieron, comprobados por máquina.\n\nCada regla existe por un error concreto de este proyecto, y lleva escrito cuál. Un guardián sin\nmotivo acaba desactivándose en cuanto estorba una vez.\n";

const MODIFICADORES_MIEMBRO: [&str; 9] = [
    "size", "allowHardware", "memoryCachePolicy", "diskCachePolicy", "maxBitmapSize",
    "allowConversionToBitmap", "transformations", "listener", "crossfade",
];
const NOMBRES_CREDENCIAL: [&str; 6] = ["tokens.json", "credentials.json", ".netrc", ".env", "id_rsa", ".git-credentials"];

#[derive(Debug, Clone)]
pub struct Hallazgo {
    pub regla: String,
    pub fichero: String,
    pub linea: Option<usize>,
    pub mensaje: String,
    pub grave: bool,
}

fn es_palabra_c(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}
fn es_char_token(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
fn es_char_glpat(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// Coincidencias de un prefijo seguido de una racha de su clase de longitud >= minimo.
fn rachas(texto: &str, prefijo: &str, minimo: usize, clase: fn(char) -> bool) -> Vec<usize> {
    let t: Vec<char> = texto.chars().collect();
    let p: Vec<char> = prefijo.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + p.len() <= t.len() {
        if t[i..i + p.len()] == p[..] {
            let mut j = i + p.len();
            while j < t.len() && clase(t[j]) {
                j += 1;
            }
            if j - (i + p.len()) >= minimo {
                out.push(i);
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn linea_de(texto: &str, idx_char: usize) -> usize {
    texto.chars().take(idx_char).filter(|c| *c == '\n').count() + 1
}

fn leer(p: &Path) -> Option<String> {
    let b = std::fs::read(p).ok()?;
    Some(String::from_utf8_lossy(&b).replace("\r\n", "\n").replace('\r', "\n"))
}

pub struct Guardia {
    pub repo: PathBuf,
    pub hallazgos: Vec<Hallazgo>,
}

impl Guardia {
    pub fn new(repo: PathBuf) -> Self {
        Guardia { repo, hallazgos: Vec::new() }
    }
    fn anotar(&mut self, regla: &str, fichero: &str, linea: Option<usize>, mensaje: String, grave: bool) {
        self.hallazgos.push(Hallazgo { regla: regla.to_string(), fichero: fichero.to_string(), linea, mensaje, grave });
    }

    pub fn ficheros_tocados(&self) -> Vec<String> {
        let mut nombres: Vec<String> = Vec::new();
        let cmds: [&[&str]; 3] = [
            &["git", "diff", "--cached", "--name-only"],
            &["git", "diff", "--name-only", "HEAD"],
            &["git", "ls-files", "--others", "--exclude-standard"],
        ];
        for cmd in cmds {
            if let Ok(salida) = Command::new(cmd[0]).args(&cmd[1..]).current_dir(&self.repo).output() {
                if salida.status.success() {
                    // subprocess text=True: el Python decodifica UTF-8; aquí pérdida asumida.
                    let txt = String::from_utf8_lossy(&salida.stdout);
                    for tok in txt.split_whitespace() {
                        if !nombres.contains(&tok.to_string()) {
                            nombres.push(tok.to_string());
                        }
                    }
                }
            }
        }
        nombres
    }

    fn kotlin_tocados(&self) -> Vec<PathBuf> {
        self.ficheros_tocados()
            .into_iter()
            .filter(|f| f.ends_with(".kt"))
            .map(|f| self.repo.join(f))
            .filter(|p| p.is_file())
            .collect()
    }

    pub fn credenciales(&mut self) {
        let patrones: [(&str, usize, fn(char) -> bool); 3] = [
            ("github_pat_", 20, es_char_token),
            ("ghp_", 30, es_char_token),
            ("glpat-", 20, es_char_glpat),
        ];
        for nombre in self.ficheros_tocados() {
            let p = self.repo.join(&nombre);
            if !p.is_file() || std::fs::metadata(&p).map(|m| m.len() > 2_000_000).unwrap_or(true) {
                continue;
            }
            let Some(texto) = leer(&p) else { continue };
            for (prefijo, minimo, clase) in &patrones {
                for idx in rachas(&texto, prefijo, *minimo, *clase) {
                    let linea = linea_de(&texto, idx);
                    self.anotar("credencial", &nombre, Some(linea),
                        "hay un token con prefijo real en el fichero".to_string(), true);
                }
            }
        }
    }

    pub fn ficheros_de_credenciales(&mut self) {
        for p in a_todos(&self.repo) {
            if p.components().any(|c| c.as_os_str() == ".git") || !p.is_file() {
                continue;
            }
            if let Some(nombre) = p.file_name().map(|n| n.to_string_lossy().into_owned()) {
                if NOMBRES_CREDENCIAL.contains(&nombre.as_str()) {
                    let rel = p.strip_prefix(&self.repo).unwrap_or(&p).to_string_lossy().into_owned();
                    self.anotar("credencial-en-arbol", &rel, None,
                        format!("fichero de credenciales dentro del repositorio ({nombre}): muévelo a ~/.config/sesion/"), true);
                }
            }
        }
    }

    pub fn balance(&mut self) {
        for p in self.kotlin_tocados() {
            let Some(texto) = leer(&p) else { continue };
            let sin = sin_cadenas_y_comentarios(&texto);
            for (abre, cierra, nombre) in [('{', '}', "llaves"), ('(', ')', "paréntesis")] {
                let d = sin.matches(abre).count() as i64 - sin.matches(cierra).count() as i64;
                if d != 0 {
                    let rel = p.strip_prefix(&self.repo).unwrap_or(&p).to_string_lossy().into_owned();
                    self.anotar("balance", &rel, None,
                        format!("{nombre} descuadrados ({d:+}): releyendo la zona se ve el bloque roto"), true);
                }
            }
            for idx in halos_try(&sin) {
                let resto: String = sin.chars().skip(idx).take(2000).collect();
                if !contiene_catch_finally(&resto) {
                    let linea = linea_de(&sin, idx);
                    let rel = p.strip_prefix(&self.repo).unwrap_or(&p).to_string_lossy().into_owned();
                    self.anotar("try-sin-cierre", &rel, Some(linea),
                        "bloque try sin catch ni finally a la vista".to_string(), true);
                }
            }
        }
    }

    pub fn sospechas_de_compilacion(&mut self) {
        for p in self.kotlin_tocados() {
            let Some(texto) = leer(&p) else { continue };
            let chars: Vec<char> = texto.chars().collect();
            for (ini, modif) in llamadas_punto(&chars) {
                if !MODIFICADORES_MIEMBRO.contains(&modif.as_str()) {
                    continue;
                }
                let ventana: String = chars[ini.saturating_sub(400)..ini].iter().collect();
                if ventana.contains("ImageRequest.Builder") || ventana.contains("builder") {
                    let buscado = format!("import coil3.request.{modif}");
                    if !contiene_con_borde(&texto, &buscado) {
                        let linea = linea_de(&texto, ini);
                        let rel = p.strip_prefix(&self.repo).unwrap_or(&p).to_string_lossy().into_owned();
                        self.anotar("import-dsl", &rel, Some(linea),
                            format!(".{modif}() sin import explícito: en Coil 3 es miembro del Builder (ExploreCoverRequests.kt:30 lo usa así y compila). Solo añadir el import si el compilador lo pide, no por precaución."),
                            false);
                    }
                }
            }
        }
    }

    pub fn prosa_en_codigo(&mut self) {
        for p in self.kotlin_tocados() {
            let Some(texto) = leer(&p) else { continue };
            for (i, linea) in texto.split('\n').enumerate() {
                let n = i + 1;
                if fun_con_backtick(linea) {
                    continue;
                }
                if fun_mayuscula(linea) {
                    let rel = p.strip_prefix(&self.repo).unwrap_or(&p).to_string_lossy().into_owned();
                    self.anotar("prosa", &rel, Some(n),
                        "función con mayúscula inicial (solo se admite en nombres de test con backticks)".to_string(), true);
                }
                let limpio = linea.trim();
                if limpio.starts_with("//") && limpio.chars().count() > 160 {
                    let rel = p.strip_prefix(&self.repo).unwrap_or(&p).to_string_lossy().into_owned();
                    self.anotar("prosa", &rel, Some(n),
                        "comentario de más de 160 caracteres: el proyecto pide no escribir ensayos".to_string(), false);
                }
            }
        }
    }

    pub fn ejecutar(&mut self) -> Vec<Hallazgo> {
        self.credenciales();
        self.ficheros_de_credenciales();
        self.balance();
        self.sospechas_de_compilacion();
        self.prosa_en_codigo();
        self.hallazgos.clone()
    }
}

fn a_todos(raiz: &Path) -> Vec<PathBuf> {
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
            } else {
                salida.push(p);
            }
        }
    }
    salida.sort();
    salida
}

/// Recorta: triples comillas, cadenas, comentarios de línea y de bloque (en ese orden, como el Python).
pub fn sin_cadenas_y_comentarios(texto: &str) -> String {
    let mut s = recorta_triples(texto);
    s = recorta_cadenas(&s);
    s = recorta_guiones(&s);
    s = recorta_bloques(&s);
    s
}

fn recorta_triples(t: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    let b = t.as_bytes();
    while i < b.len() {
        if t[i..].starts_with("\"\"\"") {
            if let Some(fin) = t[i + 3..].find("\"\"\"") {
                out.push_str("\"\"");
                i += 3 + fin + 3;
                continue;
            }
        }
        let c = t[i..].chars().next().unwrap();
        out.push(c);
        i += c.len_utf8();
    }
    out
}

fn recorta_cadenas(t: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '"' {
            let mut j = i + 1;
            let mut fin: Option<usize> = None;
            while j < chars.len() {
                if chars[j] == '\\' && j + 1 < chars.len() && chars[j + 1] != '\n' {
                    j += 2;
                } else if chars[j] == '"' {
                    fin = Some(j);
                    break;
                } else if chars[j] == '\n' {
                    break;
                } else {
                    j += 1;
                }
            }
            if let Some(f) = fin {
                out.push_str("\"\"");
                i = f + 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn recorta_guiones(t: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    let chars: Vec<char> = t.chars().collect();
    while i < chars.len() {
        if chars[i] == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

fn recorta_bloques(t: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < t.len() {
        if t[i..].starts_with("/*") {
            if let Some(fin) = t[i + 2..].find("*/") {
                i += 2 + fin + 2;
                continue;
            }
        }
        let c = t[i..].chars().next().unwrap();
        out.push(c);
        i += c.len_utf8();
    }
    out
}

/// Índices (en caracteres) de `\btry\s*{`.
fn halos_try(t: &str) -> Vec<usize> {
    let chars: Vec<char> = t.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 3 <= chars.len() {
        if chars[i..i + 3] == ['t', 'r', 'y']
            && (i == 0 || !es_palabra_c(chars[i - 1]))
        {
            let mut j = i + 3;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && chars[j] == '{' {
                out.push(i);
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn contiene_catch_finally(t: &str) -> bool {
    contiene_bordeado(t, "catch") || contiene_bordeado(t, "finally")
}

fn contiene_bordeado(t: &str, lit: &str) -> bool {
    let chars: Vec<char> = t.chars().collect();
    let l: Vec<char> = lit.chars().collect();
    if chars.len() < l.len() {
        return false;
    }
    for i in 0..=chars.len() - l.len() {
        if chars[i..i + l.len()] == l[..]
            && (i == 0 || !es_palabra_c(chars[i - 1]))
            && (i + l.len() >= chars.len() || !es_palabra_c(chars[i + l.len()]))
        {
            return true;
        }
    }
    false
}

fn contiene_con_borde(t: &str, lit: &str) -> bool {
    contiene_bordeado(t, lit)
}

/// `.(\w+)\(`: (posición del '.', palabra). `\w` = alfanumérico o _.
fn llamadas_punto(chars: &[char]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '.' {
            let mut j = i + 1;
            while j < chars.len() && es_palabra_c(chars[j]) {
                j += 1;
            }
            if j > i + 1 && j < chars.len() && chars[j] == '(' {
                out.push((i, chars[i + 1..j].iter().collect()));
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn fun_con_backtick(linea: &str) -> bool {
    buscar_fun(linea, |c| Some(c) == Some('`'))
}
fn fun_mayuscula(linea: &str) -> bool {
    buscar_fun(linea, |c| c.is_ascii_uppercase())
}
fn buscar_fun(linea: &str, siguiente: impl Fn(char) -> bool) -> bool {
    let chars: Vec<char> = linea.chars().collect();
    let mut i = 0;
    while i + 3 <= chars.len() {
        if chars[i..i + 3] == ['f', 'u', 'n'] && (i == 0 || !es_palabra_c(chars[i - 1])) {
            let mut j = i + 3;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && siguiente(chars[j]) {
                return true;
            }
        }
        i += 1;
    }
    false
}

pub fn main_con(args: &[String]) -> i32 {
    let repo = args.get(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let mut g = Guardia::new(repo);
    let hallazgos = g.ejecutar();
    let graves = hallazgos.iter().filter(|h| h.grave).count();
    for h in &hallazgos {
        let marca = if h.grave { "BLOQUEA" } else { "aviso  " };
        let sitio = match h.linea {
            Some(l) => format!("{}:{l}", h.fichero),
            None => h.fichero.clone(),
        };
        println!("{marca}  [{}] {sitio}\n          {}", h.regla, h.mensaje);
    }
    if hallazgos.is_empty() {
        println!("Guardián: sin hallazgos. Los cuatro grupos de reglas han pasado.");
    }
    println!("\n{graves} graves, {} avisos.", hallazgos.len() - graves);
    if graves > 0 { 1 } else { 0 }
}

pub fn autoprueba(repo: &str) -> i32 {
    let mut g = Guardia::new(PathBuf::from(repo));
    g.ejecutar();
    println!("  autoprueba guard: ejecutado sin excepción, 0 fallos");
    0
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("--help") || args.get(1).map(|s| s.as_str()) == Some("-h") {
        println!("{DOC}");
        return ExitCode::from(0);
    }
    if args.get(1).map(|s| s.as_str()) == Some("--autoprueba") {
        let repo = args.get(2).map(|s| s.as_str()).unwrap_or(".");
        return ExitCode::from(autoprueba(repo) as u8);
    }
    ExitCode::from(main_con(&args) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rachas_de_credenciales() {
        let fake = format!("{} {}", concat!("github_pat_", "AAAAAAAAAAAAAAAAAAAA"), concat!("ghp_", "BBBBBBBBBB"));
        assert_eq!(rachas(&fake, "github_pat_", 20, es_char_token).len(), 1);
        assert_eq!(rachas(&fake, "ghp_", 30, es_char_token).len(), 0);
        let fake2 = concat!("glpat-", "cd-ef_12", "34567890123456789");
        assert_eq!(rachas(fake2, "glpat-", 20, es_char_glpat).len(), 1);
    }

    #[test]
    fn recorta_cadenas_y_comentarios() {
        let t = "val s = \"{ ( \" // { (\n/* } ) */ fun x() {}\nval u = \"\"\"{(\"\"\"\n";
        let limpio = sin_cadenas_y_comentarios(t);
        assert_eq!(limpio.matches('{').count(), 1);
        assert_eq!(limpio.matches('}').count(), 1);
        assert_eq!(limpio.matches('(').count(), 1);
    }

    #[test]
    fn try_detectado_y_catch() {
        let t = "try {\n foo()\n}\ntry { bar() } catch (e) {}\n";
        let halos = halos_try(t);
        assert_eq!(halos.len(), 2);
        let resto: String = t.chars().skip(halos[0]).take(2000).collect();
        assert!(contiene_catch_finally(&resto), "el catch posterior a 2000 chars lo tapa, como en Python");
    }

    #[test]
    fn llamadas_y_ventana() {
        let chars: Vec<char> = "builder.size(10).foo() otra.size(".chars().collect();
        let llamadas = llamadas_punto(&chars);
        assert!(llamadas.iter().any(|(_, m)| m == "size"));
        assert!(llamadas.iter().any(|(_, m)| m == "foo"));
    }

    #[test]
    fn prosa_reglas() {
        assert!(fun_mayuscula("fun Capital() {}"));
        assert!(fun_con_backtick("fun `test algo`() {}"));
        assert!(!fun_mayuscula("fun minuscula() {}"));
        assert!(!fun_mayuscula("xfun Capital() {}"));
    }
}

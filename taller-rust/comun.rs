//! comun.rs · cimientos compartidos del taller Rust.
//!
//! Qué aporta:
//!   · `Json`: parser/escritor mínimo de JSON (solo std), con la misma salida que
//!     `json.dumps(..., ensure_ascii=False, indent=1)` de Python.
//!   · `clasifica`: el clasificador de riesgo de enlaces frente a las políticas de Meta,
//!     portado de `clasificar_enlaces_meta.py` (mismas listas y mismo orden).
//!
//! Qué no hace: no valida JSON por esquema ni decide si un sitio es bueno; mide.
//! Este fichero es una biblioteca: no se compila solo (el Makefile lo excluye).

#![allow(dead_code)]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

// ---------------- JSON ----------------

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn parse(s: &str) -> Option<Json> {
        let mut p = Parser { cs: s.chars().collect(), i: 0 };
        p.ws();
        let v = p.valor()?;
        p.ws();
        (p.i == p.cs.len()).then_some(v)
    }

    pub fn get(&self, clave: &str) -> Option<&Json> {
        match self {
            Json::Obj(pares) => pares.iter().find(|(k, _)| k == clave).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Num(n) => n.parse().ok(),
            _ => None,
        }
    }

    pub fn obj(pares: Vec<(&str, Json)>) -> Json {
        Json::Obj(pares.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }

    pub fn str(s: impl Into<String>) -> Json {
        Json::Str(s.into())
    }

    pub fn int(n: i64) -> Json {
        Json::Num(n.to_string())
    }

    /// Igual que `json.dumps(x, ensure_ascii=False, indent=1)`.
    pub fn to_pretty(&self) -> String {
        let mut salida = String::new();
        self.escribe(&mut salida, 0);
        salida
    }

    fn escribe(&self, out: &mut String, nivel: usize) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(n) => out.push_str(n),
            Json::Str(s) => out.push_str(&comillas(s)),
            Json::Arr(v) => {
                if v.is_empty() {
                    out.push_str("[]");
                    return;
                }
                out.push_str("[\n");
                for (k, e) in v.iter().enumerate() {
                    out.push_str(&" ".repeat(nivel + 1));
                    e.escribe(out, nivel + 1);
                    if k + 1 < v.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&" ".repeat(nivel));
                out.push(']');
            }
            Json::Obj(pares) => {
                if pares.is_empty() {
                    out.push_str("{}");
                    return;
                }
                out.push_str("{\n");
                for (k, (clave, valor)) in pares.iter().enumerate() {
                    out.push_str(&" ".repeat(nivel + 1));
                    out.push_str(&comillas(clave));
                    out.push_str(": ");
                    valor.escribe(out, nivel + 1);
                    if k + 1 < pares.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&" ".repeat(nivel));
                out.push('}');
            }
        }
    }
}

fn comillas(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct Parser {
    cs: Vec<char>,
    i: usize,
}

impl Parser {
    fn ws(&mut self) {
        while self.i < self.cs.len() && self.cs[self.i].is_whitespace() {
            self.i += 1;
        }
    }

    fn valor(&mut self) -> Option<Json> {
        match *self.cs.get(self.i)? {
            '{' => self.objeto(),
            '[' => self.array(),
            '"' => self.cadena().map(Json::Str),
            't' => self.literal("true", Json::Bool(true)),
            'f' => self.literal("false", Json::Bool(false)),
            'n' => self.literal("null", Json::Null),
            c if c == '-' || c.is_ascii_digit() => self.numero(),
            _ => None,
        }
    }

    fn literal(&mut self, txt: &str, v: Json) -> Option<Json> {
        for c in txt.chars() {
            if self.cs.get(self.i) != Some(&c) {
                return None;
            }
            self.i += 1;
        }
        Some(v)
    }

    fn numero(&mut self) -> Option<Json> {
        let ini = self.i;
        while self.i < self.cs.len()
            && matches!(self.cs[self.i], '-' | '+' | '.' | 'e' | 'E' | '0'..='9')
        {
            self.i += 1;
        }
        let texto: String = self.cs[ini..self.i].iter().collect();
        texto.parse::<f64>().ok()?;
        Some(Json::Num(texto))
    }

    fn cadena(&mut self) -> Option<String> {
        if self.cs.get(self.i) != Some(&'"') {
            return None;
        }
        self.i += 1;
        let mut out = String::new();
        while let Some(&c) = self.cs.get(self.i) {
            self.i += 1;
            match c {
                '"' => return Some(out),
                '\\' => {
                    let e = *self.cs.get(self.i)?;
                    self.i += 1;
                    match e {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'b' => out.push('\u{08}'),
                        'f' => out.push('\u{0c}'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => {
                            let mut hex = String::new();
                            for _ in 0..4 {
                                hex.push(*self.cs.get(self.i)?);
                                self.i += 1;
                            }
                            let n = u32::from_str_radix(&hex, 16).ok()?;
                            if (0xD800..0xDC00).contains(&n) {
                                // par subrogado
                                if self.cs.get(self.i) != Some(&'\\') {
                                    return None;
                                }
                                self.i += 1;
                                if self.cs.get(self.i) != Some(&'u') {
                                    return None;
                                }
                                self.i += 1;
                                let mut hex2 = String::new();
                                for _ in 0..4 {
                                    hex2.push(*self.cs.get(self.i)?);
                                    self.i += 1;
                                }
                                let n2 = u32::from_str_radix(&hex2, 16).ok()?;
                                let cp = 0x10000 + ((n - 0xD800) << 10) + (n2 - 0xDC00);
                                out.push(char::from_u32(cp)?);
                            } else {
                                out.push(char::from_u32(n)?);
                            }
                        }
                        _ => return None,
                    }
                }
                c => out.push(c),
            }
        }
        None
    }

    fn array(&mut self) -> Option<Json> {
        self.i += 1; // [
        let mut v = Vec::new();
        self.ws();
        if self.cs.get(self.i) == Some(&']') {
            self.i += 1;
            return Some(Json::Arr(v));
        }
        loop {
            self.ws();
            v.push(self.valor()?);
            self.ws();
            match self.cs.get(self.i)? {
                ',' => self.i += 1,
                ']' => {
                    self.i += 1;
                    return Some(Json::Arr(v));
                }
                _ => return None,
            }
        }
    }

    fn objeto(&mut self) -> Option<Json> {
        self.i += 1; // {
        let mut pares = Vec::new();
        self.ws();
        if self.cs.get(self.i) == Some(&'}') {
            self.i += 1;
            return Some(Json::Obj(pares));
        }
        loop {
            self.ws();
            let clave = self.cadena()?;
            self.ws();
            if self.cs.get(self.i) != Some(&':') {
                return None;
            }
            self.i += 1;
            self.ws();
            let valor = self.valor()?;
            pares.push((clave, valor));
            self.ws();
            match self.cs.get(self.i)? {
                ',' => self.i += 1,
                '}' => {
                    self.i += 1;
                    return Some(Json::Obj(pares));
                }
                _ => return None,
            }
        }
    }
}

// ---------------- utilidades del sistema ----------------

/// Busca un ejecutable en PATH (equivalente a `shutil.which`).
pub fn cual(cmd: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join(cmd);
        if let Ok(m) = std::fs::metadata(&cand) {
            if m.is_file() && permisos(&cand) & 0o111 != 0 {
                return Some(cand);
            }
        }
    }
    None
}

/// Permisos en octal (los tres bits de siempre), 0 si no se puede leer.
pub fn permisos(p: &Path) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(p).map(|m| m.permissions().mode() & 0o777).unwrap_or(0)
    }
    #[cfg(not(unix))]
    {
        let _ = p;
        0
    }
}

/// KB libres en la ruta (std no trae statvfs: se mide con `df -k`).
pub fn libre_kb(p: &Path) -> u64 {
    Command::new("df")
        .arg("-k")
        .arg(p)
        .output()
        .ok()
        .and_then(|o| {
            let t = String::from_utf8_lossy(&o.stdout).to_string();
            t.lines().nth(1)?.split_whitespace().nth(3)?.parse().ok()
        })
        .unwrap_or(0)
}

/// Ejecuta un comando y devuelve (éxito, primera línea de su salida).
pub fn corre(cmd: &str, args: &[&str]) -> (bool, Vec<String>) {
    match Command::new(cmd).args(args).output() {
        Ok(r) => {
            let mut texto = String::from_utf8_lossy(&r.stdout).to_string();
            texto.push_str(&String::from_utf8_lossy(&r.stderr));
            let lineas: Vec<String> = texto.lines().take(1).map(str::to_string).collect();
            (r.status.success(), lineas)
        }
        Err(e) => {
            let msg = if e.kind() == std::io::ErrorKind::NotFound {
                format!("[Errno 2] No such file or directory: '{cmd}'")
            } else {
                e.to_string()
            };
            (false, vec![msg.chars().take(60).collect()])
        }
    }
}

// ---------------- clasificador Meta ----------------

pub const SEGURO: &[&str] = &[
    "github.com", "gitlab.com", "codeberg.org", "f-droid.org", "wikidata.org", "musicbrainz.org",
    "developer.mozilla.org", "python.org", "nodejs.org", "kotlinlang.org", "docs.gradle.org",
    "developer.android.com", "api.github.com", "raw.githubusercontent.com", "fsf.org",
    "creativecommons.org", "gnu.org", "go.dev", "rust-lang.org", "jetbrains.com", "antigem.github.io",
];
pub const REVISAR: &[&str] = &[
    "reddit.com", "discord.gg", "discord.com", "youtube.com", "archive.org", "itch.io",
    "theuselessweb.com", "boredbutton.com", "cloudhiker.net", "wiby.me", "ooh.directory",
    "indieblog.page", "kagi.com", "trackawesomelist.com", "libhunt.com", "bestofjs.org",
    "ossinsight.io", "sr.ht", "opensustain.tech", "git.news", "disroot.org", "riseup.net",
    "tchncs.de", "systemli.org", "nolog.cz", "start.me", "hypestat.com", "cutestat.com",
    "saasdiscovery.com", "nosignups.net", "forumdirectory.com", "theindex.fyi", "ibiblio.org",
    "deletedcity.net", "geocities.restorativland.org", "404pagefound.com", "href.cool",
    "nationalarchives.gov.uk", "archive-it.org", "onemillionscreenshots.com",
    "singleservingsites.cool", "clone-wars", "meta.miraheze.org", "wikistats.wmcloud.org",
    "awesomelists.calvinjeng.io", "wispydocs.pages.dev", "justindex.cc", "projectjust.xyz",
];
pub const ALTO: &[&str] = &[
    "fmhy.net", "rentry.org", "rentry.co", "privateers.wiki", "theindex.moe", "everythingmoe.com",
    "wotaku.wiki", "ripped.guide", "cs.rin.ru", "pgames", "thewiki.moe", "unapothecary.neocities.org",
    "mw.rat.bz",
];
pub const ACORTADOR: &[&str] = &["bit.ly", "tinyurl.com", "t.co", "goo.gl", "cutt.ly", "is.gd"];

fn casa(host: &str, lista: &[&str]) -> bool {
    lista.iter().any(|a| host == *a || host.ends_with(&format!(".{a}")))
}

fn host_de(url: &str) -> String {
    let resto = match url.find("://") {
        Some(p) => &url[p + 3..],
        None => url,
    };
    let autoridad = resto.split(['/', '?', '#']).next().unwrap_or("");
    let sin_usuario = autoridad.rsplit('@').next().unwrap_or(autoridad);
    let host = match sin_usuario.rfind(':') {
        Some(p) if !sin_usuario.contains(']') => &sin_usuario[..p],
        _ => sin_usuario,
    };
    host.to_lowercase()
}

fn esquema(url: &str) -> &str {
    url.split("://").next().unwrap_or("")
}

fn es_descarga(url: &str) -> bool {
    let bajo = url.to_lowercase();
    for ext in ["apk", "exe", "msi", "zip", "rar", "7z", "torrent", "dmg", "iso"] {
        let marca = format!(".{ext}");
        let mut desde = 0;
        while let Some(p) = bajo[desde..].find(&marca) {
            let fin = desde + p + marca.len();
            if fin == bajo.len() || bajo[fin..].starts_with('?') {
                return true;
            }
            desde = fin;
        }
    }
    false
}

/// La categoría de riesgo de una URL y su motivo (mismas reglas y orden que Python).
pub fn clasifica(url: &str) -> (&'static str, &'static str) {
    let host = host_de(url);
    if es_descarga(url) {
        return ("ALTO RIESGO", "descarga directa de binario");
    }
    if casa(&host, ACORTADOR) {
        return ("REVISAR", "acortador (destino oculto)");
    }
    if esquema(url) != "https" {
        return ("REVISAR", "sin cifrar (http)");
    }
    if casa(&host, ALTO) {
        return ("ALTO RIESGO", "agregador de contenido no autorizado");
    }
    if casa(&host, SEGURO) {
        return ("SEGURO", "fuente oficial");
    }
    if casa(&host, REVISAR) {
        return ("REVISAR", "comunidad / archivo / contenido mixto");
    }
    ("REVISAR", "dominio desconocido: comprobar")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_ida_y_vuelta() {
        let t = r#"{"url":"https://a.b/x","fuente":"ojo","codigo":200}"#;
        let v = Json::parse(t).unwrap();
        assert_eq!(v.get("codigo").unwrap().as_i64(), Some(200));
        assert_eq!(v.get("url").unwrap().as_str(), Some("https://a.b/x"));
        assert_eq!(v.to_pretty(), "{\n \"url\": \"https://a.b/x\",\n \"fuente\": \"ojo\",\n \"codigo\": 200\n}");
    }

    #[test]
    fn json_escapa_y_conserva_acentos() {
        let v = Json::obj(vec![("t", Json::str("canción \"x\"\n"))]);
        assert_eq!(v.to_pretty(), "{\n \"t\": \"canción \\\"x\\\"\\n\"\n}");
    }

    #[test]
    fn json_lista_vacia_y_anidada() {
        let v = Json::Arr(vec![]);
        assert_eq!(v.to_pretty(), "[]");
        let anidado = Json::Obj(vec![("a".into(), Json::Arr(vec![Json::int(1)]))]);
        assert_eq!(anidado.to_pretty(), "{\n \"a\": [\n  1\n ]\n}");
    }

    #[test]
    fn clasifica_como_python() {
        assert_eq!(clasifica("https://github.com/x/y").0, "SEGURO");
        assert_eq!(clasifica("https://fmhy.net/x").0, "ALTO RIESGO");
        assert_eq!(clasifica("http://ejemplo.org").0, "REVISAR");
        assert_eq!(clasifica("https://desconocido.zz").0, "REVISAR");
        assert_eq!(clasifica("https://x.com/app.apk").0, "ALTO RIESGO");
        assert_eq!(clasifica("https://bit.ly/abc").0, "REVISAR");
        // subdominios cuentan, igual que en Python
        assert_eq!(clasifica("https://api.github.com/repos").0, "SEGURO");
        assert_eq!(clasifica("https://raw.githubusercontent.com/a/b").0, "SEGURO");
    }
}

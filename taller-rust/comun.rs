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

/// SHA-256 (FIPS 180-4), en hex: std no trae hashing y medio taller lo necesita.
pub fn sha256(datos: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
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
    for bloque in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([bloque[i * 4], bloque[i * 4 + 1], bloque[i * 4 + 2], bloque[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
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
        for (i, v) in [a, b, c, d, e, f, g, hh].iter().enumerate() {
            h[i] = h[i].wrapping_add(*v);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// SHA-1, en hex: lo necesita `comparar` para reproducir el id de blob de git.
pub fn sha1(datos: &[u8]) -> String {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let mut msg = datos.to_vec();
    let bits = (datos.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for bloque in msg.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([bloque[i * 4], bloque[i * 4 + 1], bloque[i * 4 + 2], bloque[i * 4 + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let t = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        for (i, v) in [a, b, c, d, e].iter().enumerate() {
            h[i] = h[i].wrapping_add(*v);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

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

/// Recorre un árbol en profundidad (entradas ordenadas) devolviendo directorios y ficheros.
/// `saltar` decide qué entradas no se visitan (ni ellas ni su contenido).
pub fn recorrer(dir: &Path, saltar: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
    fn rec(dir: &Path, saltar: &dyn Fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut entradas: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        entradas.sort();
        for p in entradas {
            if saltar(&p) {
                continue;
            }
            out.push(p.clone());
            if p.is_dir() {
                rec(&p, saltar, out);
            }
        }
    }
    let mut salida = Vec::new();
    rec(dir, saltar, &mut salida);
    salida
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
    fn sha256_con_vectores_conocidos() {
        assert_eq!(
            sha256(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn sha1_con_vectores_conocidos() {
        assert_eq!(sha1(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(sha1(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }

    #[test]
    fn el_recorrido_es_recursivo_y_respeta_lo_que_se_salta() {
        let base = std::env::temp_dir().join(format!("comun-rec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("a/b")).unwrap();
        std::fs::create_dir_all(base.join("no")).unwrap();
        std::fs::write(base.join("a/uno.txt"), "x").unwrap();
        std::fs::write(base.join("a/b/dos.txt"), "x").unwrap();
        std::fs::write(base.join("no/tres.txt"), "x").unwrap();
        let v = recorrer(&base, &|p: &Path| p.file_name().map(|n| n == "no").unwrap_or(false));
        let nombres: Vec<String> = v.iter().map(|p| p.file_name().unwrap().to_string_lossy().to_string()).collect();
        assert!(nombres.contains(&"uno.txt".to_string()), "{nombres:?}");
        assert!(nombres.contains(&"dos.txt".to_string()), "{nombres:?}");
        assert!(!nombres.contains(&"tres.txt".to_string()), "{nombres:?}");
        let _ = std::fs::remove_dir_all(&base);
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

//! clasificar_enlaces.rs · la categoría de riesgo de cada URL, igual que la versión Python.
//!
//! Categorías:
//!   SEGURO     fuente oficial del proyecto o del dato
//!   REVISAR    comunidad, foro, archivo, dominio desconocido o http:// sin cifrar
//!   ALTO       agregadores de contenido no autorizado, descargas directas y acortadores
//!
//! Qué hace : extrae las URLs de un fichero y cuenta por categoría, listando las de riesgo alto.
//! Qué no hace: no descarga nada (no se conecta) y no decide si un sitio es bueno.
//! Uso: clasificar_enlaces FICHERO

use std::collections::BTreeMap;
use std::fs;

pub const SEGURO: &[&str] = &["github.com", "gitlab.com", "codeberg.org", "f-droid.org", "wikidata.org",
    "musicbrainz.org", "developer.mozilla.org", "python.org", "nodejs.org", "kotlinlang.org",
    "docs.gradle.org", "developer.android.com", "api.github.com", "raw.githubusercontent.com",
    "fsf.org", "creativecommons.org", "gnu.org", "go.dev", "rust-lang.org", "jetbrains.com"];
pub const REVISAR: &[&str] = &["reddit.com", "discord.gg", "discord.com", "youtube.com", "archive.org",
    "itch.io", "theuselessweb.com", "boredbutton.com", "cloudhiker.net", "wiby.me", "ooh.directory",
    "indieblog.page", "kagi.com", "trackawesomelist.com", "libhunt.com", "bestofjs.org",
    "ossinsight.io", "sr.ht", "opensustain.tech", "git.news", "disroot.org", "riseup.net", "tchncs.de",
    "systemli.org", "nolog.cz", "theindex.fyi", "forumdirectory.com", "ibiblio.org", "deletedcity.net",
    "href.cool", "nationalarchives.gov.uk", "archive-it.org"];
pub const ALTO: &[&str] = &["fmhy.net", "rentry.org", "rentry.co", "privateers.wiki", "theindex.moe",
    "everythingmoe.com", "wotaku.wiki", "ripped.guide", "cs.rin.ru", "thewiki.moe"];
const ACORTADOR: &[&str] = &["bit.ly", "tinyurl.com", "t.co", "goo.gl", "cutt.ly", "is.gd"];

fn casa(host: &str, lista: &[&str]) -> bool {
    lista.iter().any(|a| host == *a || host.ends_with(&format!(".{a}")))
}

/// Devuelve (categoria, motivo).
pub fn clasifica(url: &str) -> (&'static str, &'static str) {
    let bajo = url.to_lowercase();
    if [".apk", ".exe", ".msi", ".zip", ".rar", ".7z", ".torrent", ".dmg", ".iso"]
        .iter()
        .any(|e| bajo.contains(e))
    {
        return ("ALTO RIESGO", "descarga directa de binario");
    }
    let host = bajo
        .split("://")
        .nth(1)
        .unwrap_or(&bajo)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .trim_start_matches("www.");
    if casa(host, ACORTADOR) {
        return ("REVISAR", "acortador (destino oculto)");
    }
    if !bajo.starts_with("https://") {
        return ("REVISAR", "sin cifrar (http)");
    }
    if casa(host, ALTO) {
        return ("ALTO RIESGO", "agregador de contenido no autorizado");
    }
    if casa(host, SEGURO) {
        return ("SEGURO", "fuente oficial");
    }
    if casa(host, REVISAR) {
        return ("REVISAR", "comunidad / archivo / contenido mixto");
    }
    ("REVISAR", "dominio desconocido: comprobar")
}

/// Extrae URLs de un texto (sin regex: a mano, para depender solo de std).
pub fn extrae(texto: &str) -> Vec<String> {
    let mut salida = Vec::new();
    let bytes = texto.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let resto = &texto[i..];
        if resto.starts_with("http://") || resto.starts_with("https://") {
            let fin = resto
                .char_indices()
                .find(|(_, c)| c.is_whitespace() || matches!(c, ')' | ']' | '>' | '"' | '\'' | '`' | '<'))
                .map(|(j, _)| j)
                .unwrap_or(resto.len());
            let url = resto[..fin].trim_end_matches(['.', ',', ';', ':']);
            if url.len() > 8 {
                salida.push(url.to_string());
            }
            i += fin.max(1);
        } else {
            i += texto[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        }
    }
    salida.sort();
    salida.dedup();
    salida
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ruta = if args.len() > 1 { args[1].as_str() } else { "" };
    if ruta.is_empty() {
        eprintln!("uso: clasificar_enlaces FICHERO");
        std::process::exit(2);
    }
    let texto = match fs::read_to_string(ruta) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("no se pudo leer {ruta}: {e}");
            std::process::exit(2);
        }
    };
    let urls = extrae(&texto);
    let mut cuenta: BTreeMap<&str, usize> = BTreeMap::new();
    let mut alto = Vec::new();
    for u in &urls {
        let (c, motivo) = clasifica(u);
        *cuenta.entry(c).or_default() += 1;
        if c == "ALTO RIESGO" {
            alto.push(format!("{u} · {motivo}"));
        }
    }
    println!("{} URLs · {:?}", urls.len(), cuenta);
    for a in alto.iter().take(10) {
        println!("  ⚠ {a}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clasifica_los_tres_casos() {
        assert_eq!(clasifica("https://github.com/antigem/antigem").0, "SEGURO");
        assert_eq!(clasifica("https://fmhy.net/x").0, "ALTO RIESGO");
        assert_eq!(clasifica("http://ejemplo.org").0, "REVISAR");
        assert_eq!(clasifica("https://algo.apk").0, "ALTO RIESGO");
        assert_eq!(clasifica("https://desconocido.example").0, "REVISAR");
    }

    #[test]
    fn extrae_y_limpia() {
        let t = "mira https://a.org/x, y (https://b.org/y) y `https://c.org`.";
        let u = extrae(t);
        assert!(u.contains(&"https://a.org/x".to_string()), "{u:?}");
        assert!(u.contains(&"https://b.org/y".to_string()), "{u:?}");
        assert!(u.contains(&"https://c.org".to_string()), "{u:?}");
    }
}

//! secretos.rs · busca credenciales filtradas en un árbol, sin imprimirlas jamás.
//!
//! Qué hace : recorre los ficheros de texto y marca líneas con forma de secreto
//!            (claves privadas, tokens de GitHub/Slack, claves de AWS y asignaciones
//!            del tipo `token = ...`). Muestra fichero, línea, tipo y una MÁSCARA.
//! Qué no hace: no valida si el secreto es real (no se conecta), no borra ni cambia
//!            nada, y nunca enseña el valor completo.
//! Uso: secretos RUTA [--json SALIDA] [--max-bytes N]

mod comun;

use comun::{recorrer, Json};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Hallazgo {
    pub ruta: String,
    pub linea: usize,
    pub tipo: &'static str,
    pub mascara: String,
}

const CLAVES: &[&str] = &[
    "api_key", "api-key", "apikey", "token", "secret", "password", "passwd", "contraseña", "contrasena",
    "auth",
];

fn es_clave_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.' || c == '/' || c == '+' || c == '='
}

fn mascara(v: &str) -> String {
    let visibles: String = v.chars().take(4).collect();
    format!("{visibles}…")
}

fn caza(linea: &str) -> Option<(&'static str, String)> {
    let bajo = linea.to_lowercase();
    // 1 · clave privada
    if linea.contains("BEGIN") && linea.contains("PRIVATE KEY-----") {
        return Some(("clave privada", "-----…-----".to_string()));
    }
    // 2 · tokens de GitHub (ghp_/gho_/ghs_/github_pat_)
    for pref in ["ghp_", "gho_", "ghs_", "github_pat_"] {
        if let Some(p) = linea.find(pref) {
            let valor: String = linea[p..].chars().take_while(|c| es_clave_char(*c)).collect();
            if valor.chars().count() >= 20 {
                return Some(("token de GitHub", mascara(&valor)));
            }
        }
    }
    // 3 · Slack
    for pref in ["xoxb-", "xoxp-", "xoxa-"] {
        if let Some(p) = linea.find(pref) {
            let valor: String = linea[p..].chars().take_while(|c| es_clave_char(*c)).collect();
            return Some(("token de Slack", mascara(&valor)));
        }
    }
    // 4 · AWS (AKIA + 16 mayúsculas/dígitos)
    if let Some(p) = linea.find("AKIA") {
        let tras = &linea[p + 4..];
        let clave: String = tras.chars().take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit()).collect();
        if clave.chars().count() == 16 {
            return Some(("clave de AWS", mascara(&format!("AKIA{clave}"))));
        }
    }
    // 5 · asignación genérica: clave = valor largo
    for clave in CLAVES {
        let mut desde = 0;
        while let Some(pos) = bajo[desde..].find(clave) {
            let i = desde + pos;
            let j = i + clave.len();
            let antes = bajo[..i].chars().next_back().map(|c| !c.is_alphanumeric() && c != '_').unwrap_or(true);
            let despues = bajo[j..].chars().next().map(|c| !c.is_alphanumeric() && c != '_').unwrap_or(true);
            desde = j.max(i + 1);
            if !(antes && despues) {
                continue;
            }
            let resto = &linea[j..];
            let tras = resto.trim_start();
            if !(tras.starts_with(':') || tras.starts_with('=')) {
                continue;
            }
            let valor_txt = tras[1..].trim_start().trim_start_matches(['"', '\'']);
            let valor: String = valor_txt.chars().take_while(|c| es_clave_char(*c)).collect();
            let es_relleno = valor.to_lowercase().chars().all(|c| c == 'x' || c == '*' || c == '-')
                || valor.starts_with('<')
                || valor.starts_with('$')
                || valor.starts_with("{{");
            if valor.chars().count() >= 12 && !es_relleno {
                return Some(("posible secreto", mascara(&valor)));
            }
        }
    }
    None
}

fn textos(raiz: &Path, max_bytes: u64) -> Vec<PathBuf> {
    recorrer(raiz, &|p: &Path| p.file_name().map(|n| n == ".git" || n == "target").unwrap_or(false))
        .into_iter()
        .filter(|p| p.is_file())
        .filter(|p| std::fs::metadata(p).map(|m| m.len() <= max_bytes).unwrap_or(false))
        .collect()
}

pub fn escanear(raiz: &Path, max_bytes: u64) -> Vec<Hallazgo> {
    let mut salida = Vec::new();
    for f in textos(raiz, max_bytes) {
        let Ok(bytes) = std::fs::read(&f) else { continue };
        if bytes.contains(&0) {
            continue; // binario
        }
        let Ok(texto) = String::from_utf8(bytes) else { continue };
        for (i, linea) in texto.lines().enumerate() {
            if let Some((tipo, m)) = caza(linea) {
                salida.push(Hallazgo { ruta: f.display().to_string(), linea: i + 1, tipo, mascara: m });
            }
        }
    }
    salida
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut raiz: Option<String> = None;
    let mut salida: Option<String> = None;
    let mut max_bytes: u64 = 2 * 1024 * 1024;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--json" => salida = argv.next(),
            "--max-bytes" => max_bytes = argv.next().and_then(|v| v.parse().ok()).unwrap_or(max_bytes),
            otro => raiz = Some(otro.to_string()),
        }
    }
    let Some(ruta) = raiz else {
        println!("uso: secretos RUTA [--json SALIDA] [--max-bytes N]");
        return ExitCode::from(2);
    };
    let raiz = Path::new(&ruta);
    if !raiz.is_dir() {
        println!("no es una carpeta: {ruta}");
        return ExitCode::from(2);
    }
    let hallazgos = escanear(raiz, max_bytes);
    println!("  {} hallazgo(s) en {ruta}", hallazgos.len());
    for h in &hallazgos {
        println!("  {}:{}  {:18} {}", h.ruta, h.linea, h.tipo, h.mascara);
    }
    if let Some(salida) = salida {
        let doc = Json::Arr(
            hallazgos
                .iter()
                .map(|h| {
                    Json::obj(vec![
                        ("ruta", Json::str(h.ruta.clone())),
                        ("linea", Json::int(h.linea as i64)),
                        ("tipo", Json::str(h.tipo)),
                        ("mascara", Json::str(h.mascara.clone())),
                    ])
                })
                .collect(),
        );
        match std::fs::write(&salida, doc.to_pretty()) {
            Ok(_) => println!("  JSON: {salida}"),
            Err(e) => {
                eprintln!("no se pudo escribir {salida}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    ExitCode::from(if hallazgos.is_empty() { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arbol(nombre: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        base
    }

    #[test]
    fn caza_los_tokens_conocidos() {
        assert_eq!(caza("const token = 'ghp_abcdefghijklmnopqrstuvwxyz1234'").unwrap().0, "token de GitHub");
        assert_eq!(caza("AKIAIOSFODNN7EXAMPLE").unwrap().0, "clave de AWS");
        assert_eq!(caza("-----BEGIN OPENSSH PRIVATE KEY-----").unwrap().0, "clave privada");
        assert_eq!(caza("xoxb-1234567890-abcdef").unwrap().0, "token de Slack");
    }

    #[test]
    fn una_frase_normal_no_es_un_secreto() {
        assert!(caza("El token se guarda en un fichero con permisos 600.").is_none());
        assert!(caza("token: <tu-token-aqui>").is_none(), "un marcador no es un secreto");
        assert!(caza("password = xxxxxxxxxxxx").is_none(), "el relleno no es un secreto");
        assert!(caza("## Tokens opcionales (más cuota): GITLAB_TOKEN · CODEBERG_TOKEN").is_none());
    }

    #[test]
    fn la_asignacion_larga_se_marca() {
        let (tipo, m) = caza("api_key = \"AbCdEf123456GhIjKl\"").unwrap();
        assert_eq!(tipo, "posible secreto");
        assert!(m.ends_with('…'));
    }

    #[test]
    fn la_mascara_nunca_muestra_el_secreto_entero() {
        let valor = "ghp_abcdefghijklmnopqrstuvwxyz1234";
        let (_, m) = caza(&format!("token {valor}")).unwrap();
        assert!(!m.contains(valor), "{m}");
        assert_eq!(m, "ghp_…");
    }

    #[test]
    fn el_escaneo_recorre_y_encuentra_sin_imprimir() {
        let base = arbol("secretos-test");
        std::fs::write(base.join("a.txt"), "normal\nAKIAIOSFODNN7EXAMPLE\n").unwrap();
        std::fs::write(base.join("b.bin"), [0u8, 1, 2, 3]).unwrap();
        let h = escanear(&base, 1024 * 1024);
        assert_eq!(h.len(), 1, "{h:?}");
        assert_eq!(h[0].tipo, "clave de AWS");
        assert!(!h[0].mascara.contains("IOSFODNN7EXAMPLE"), "la máscara no revela");
        let _ = std::fs::remove_dir_all(&base);
    }
}

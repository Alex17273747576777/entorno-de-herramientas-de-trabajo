//! indice.rs · genera (o inserta) el índice de un documento Markdown.
//!
//! Qué hace : lee los encabezados `#…######` fuera de bloques de código, calcula su ancla
//!            estilo GitHub (minúsculas, sin signos, espacios a guiones, duplicadas con -1)
//!            y escribe el índice como lista anidada. Con --insertar lo coloca entre los
//!            marcadores `<!-- indice -->` y `<!-- /indice -->` (o tras el primer título).
//! Qué no hace: no toca el resto del documento ni renumera secciones.
//! Uso: indice FICHERO.md [--max-nivel N] [--insertar] [--json SALIDA]

mod comun;

use comun::Json;
use std::collections::BTreeMap;
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Encabezado {
    pub nivel: usize,
    pub titulo: String,
    pub ancla: String,
}

/// Encabezados fuera de bloques de código, con anclas únicas.
pub fn encabezados(texto: &str, max_nivel: usize) -> Vec<Encabezado> {
    let mut salida = Vec::new();
    let mut usados: BTreeMap<String, usize> = BTreeMap::new();
    let mut en_codigo = false;
    for linea in texto.lines() {
        let t = linea.trim_start();
        if t.starts_with("```") {
            en_codigo = !en_codigo;
            continue;
        }
        if en_codigo {
            continue;
        }
        let nivel = linea.chars().take_while(|c| *c == '#').count();
        if nivel == 0 || nivel > 6 || nivel > max_nivel {
            continue;
        }
        let resto = linea[nivel..].trim();
        if resto.is_empty() {
            continue;
        }
        let mut base = String::new();
        for c in resto.to_lowercase().chars() {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                base.push(c);
            } else if c == ' ' {
                base.push('-');
            }
        }
        let base = base.trim_matches('-').to_string();
        let n = usados.entry(base.clone()).or_insert(0);
        let ancla = if *n == 0 { base.clone() } else { format!("{base}-{n}") };
        *n += 1;
        salida.push(Encabezado { nivel, titulo: resto.to_string(), ancla });
    }
    salida
}

pub fn indice_md(encabezados: &[Encabezado]) -> String {
    let Some(min) = encabezados.iter().map(|e| e.nivel).min() else { return String::new() };
    let mut out = String::new();
    for e in encabezados {
        out.push_str(&"  ".repeat(e.nivel - min));
        out.push_str(&format!("- [{}](#{})\n", e.titulo, e.ancla));
    }
    out
}

/// Inserta el índice entre marcadores (o tras el primer título). Si no hay marcadores, los crea.
pub fn insertar(texto: &str, indice: &str) -> String {
    if let (Some(ini), Some(fin)) = (texto.find("<!-- indice -->"), texto.find("<!-- /indice -->")) {
        let mut out = String::new();
        out.push_str(&texto[..ini + "<!-- indice -->".len()]);
        out.push_str("\n\n");
        out.push_str(indice);
        out.push_str("\n");
        out.push_str(&texto[fin..]);
        return out;
    }
    // tras el primer encabezado
    let mut pos = None;
    let mut off = 0;
    for l in texto.lines() {
        if l.trim_start().starts_with('#') {
            pos = Some(off + l.len());
            break;
        }
        off += l.len() + 1;
    }
    match pos {
        Some(p) => format!("{}\n\n<!-- indice -->\n\n{indice}\n<!-- /indice -->{}", &texto[..p], &texto[p..]),
        None => format!("<!-- indice -->\n\n{indice}\n<!-- /indice -->\n\n{texto}"),
    }
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ruta: Option<String> = None;
    let mut max_nivel = 3usize;
    let mut con_insertar = false;
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--max-nivel" => max_nivel = argv.next().and_then(|v| v.parse().ok()).unwrap_or(3),
            "--insertar" => con_insertar = true,
            "--json" => salida = argv.next(),
            otro => ruta = Some(otro.to_string()),
        }
    }
    let Some(f) = ruta else {
        println!("uso: indice FICHERO.md [--max-nivel N] [--insertar] [--json SALIDA]");
        return ExitCode::from(2);
    };
    let texto = match std::fs::read_to_string(&f) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("no se pudo leer {f}: {e}");
            return ExitCode::from(2);
        }
    };
    let enc = encabezados(&texto, max_nivel);
    let indice = indice_md(&enc);
    if con_insertar {
        if let Err(e) = std::fs::write(&f, insertar(&texto, &indice)) {
            eprintln!("no se pudo escribir {f}: {e}");
            return ExitCode::from(2);
        }
        println!("  índice insertado en {f} ({} entradas)", enc.len());
    } else {
        print!("{indice}");
    }
    if let Some(r) = salida {
        let doc = Json::Arr(
            enc.iter()
                .map(|e| {
                    Json::obj(vec![
                        ("nivel", Json::int(e.nivel as i64)),
                        ("titulo", Json::str(e.titulo.clone())),
                        ("ancla", Json::str(e.ancla.clone())),
                    ])
                })
                .collect(),
        );
        if let Err(e) = std::fs::write(&r, doc.to_pretty()) {
            eprintln!("no se pudo escribir {r}: {e}");
            return ExitCode::from(2);
        }
        println!("  JSON: {r}");
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saca_encabezados_y_anclas() {
        let e = encabezados("# Uno\n\n## Dos palabras\n\n### ⚡ En una página\n", 3);
        assert_eq!(e.len(), 3);
        assert_eq!(e[0].ancla, "uno");
        assert_eq!(e[1].ancla, "dos-palabras");
        assert_eq!(e[2].ancla, "en-una-página", "el emoji se cae y el acento se queda");
    }

    #[test]
    fn no_cuenta_dentro_de_codigo() {
        let t = "# Real\n```\n# falso\n```\n## Otra\n";
        let e = encabezados(t, 6);
        assert_eq!(e.len(), 2);
        assert!(e.iter().all(|x| !x.titulo.contains("falso")));
    }

    #[test]
    fn los_repetidos_se_numeran() {
        let e = encabezados("# A\n# A\n# A\n", 6);
        let anclas: Vec<&str> = e.iter().map(|x| x.ancla.as_str()).collect();
        assert_eq!(anclas, vec!["a", "a-1", "a-2"]);
    }

    #[test]
    fn el_nivel_maximo_filtra() {
        let e = encabezados("# a\n## b\n### c\n#### d\n", 2);
        assert_eq!(e.len(), 2);
    }

    #[test]
    fn el_indice_es_una_lista_anidada() {
        let e = encabezados("# A\n## B\n### C\n", 3);
        assert_eq!(indice_md(&e), "- [A](#a)\n  - [B](#b)\n    - [C](#c)\n");
    }

    #[test]
    fn insertar_entre_marcadores() {
        let t = "# T\n\n<!-- indice -->\nviejo\n<!-- /indice -->\n\nresto\n";
        let r = insertar(t, "- [T](#t)\n");
        assert!(r.contains("- [T](#t)"), "{r}");
        assert!(!r.contains("viejo"), "{r}");
        assert!(r.contains("resto"));
    }

    #[test]
    fn insertar_sin_marcadores_los_crea_tras_el_primer_titulo() {
        let t = "# Título\n\ncuerpo\n";
        let r = insertar(t, "- [Título](#título)\n");
        assert!(r.starts_with("# Título\n\n<!-- indice -->"), "{r}");
        assert!(r.ends_with("cuerpo\n"));
    }
}

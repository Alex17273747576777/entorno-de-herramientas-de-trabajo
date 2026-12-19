//! recortar_meta.rs · deja las versiones Meta por debajo del corte medido de la plataforma.
//!
//! Medido el 2026-12-15: Meta cortó la publicación 01-META en el carácter 49.166 de 50.148.
//! Con margen se usa un tope de 48.000.
//!
//! Qué hace : quita PARTES ENTERAS del cuerpo (desde la última hacia atrás) hasta caber,
//!            conserva siempre el cierre (firma, meme, notas y secciones obligatorias) y deja
//!            una nota declarando qué partes se omitieron.
//! Qué no hace: no corta a mitad de frase, no toca las versiones públicas ni privadas.
//!
//! Uso: recortar_meta [PIEZA-META.md ...]   (sin argumentos: la carpeta de publicaciones)

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const CAP_POR_DEFECTO: usize = 48000;
const CLAVES_CIERRE: [&str; 8] = [
    "Compartir sin enlaces",
    "Preguntas frecuentes",
    "🔗 Enlaces",
    "Cómo se verificó",
    "Lo que se probó",
    "Veredicto",
    "Huecos declarados",
    "Actualización",
];

fn es_inicio_cierre(linea: &str) -> bool {
    linea.starts_with("## ") && CLAVES_CIERRE.iter().any(|k| linea.contains(k))
}

/// `^# La Bandita \d+ · `: la parte empieza con su cabecera numerada.
fn es_parte(linea: &str) -> bool {
    let Some(resto) = linea.strip_prefix("# La Bandita ") else { return false };
    let nd = resto.chars().take_while(|c| c.is_ascii_digit()).count();
    nd > 0 && resto[nd..].starts_with(" · ")
}

/// Líneas que cumplen el predicado, con su desplazamiento en bytes dentro de `texto`.
fn lineas_que(texto: &str, pred: impl Fn(&str) -> bool) -> Vec<(usize, &str)> {
    let mut salida = Vec::new();
    let mut off = 0;
    for linea in texto.split('\n') {
        if pred(linea) {
            salida.push((off, linea));
        }
        off += linea.len() + 1;
    }
    salida
}

fn n_chars(s: &str) -> usize {
    s.chars().count()
}

pub fn recortar(texto: &str, cap: usize) -> (String, Vec<String>) {
    if n_chars(texto) <= cap {
        return (texto.to_string(), Vec::new());
    }
    let inicio_cierre = lineas_que(texto, es_inicio_cierre).first().map(|(i, _)| *i);
    let Some(inicio) = inicio_cierre else {
        return (texto.to_string(), Vec::new());
    };
    let mut cuerpo = texto[..inicio].to_string();
    let cierre = texto[inicio..].to_string();
    let mut quitadas: Vec<String> = Vec::new();
    while n_chars(&cuerpo) + n_chars(&cierre) > cap {
        let partes = lineas_que(&cuerpo, es_parte);
        if partes.len() > 1 {
            let (ini, linea) = partes.last().unwrap();
            quitadas.push(linea.chars().take(60).collect());
            cuerpo = cuerpo[..*ini].trim_end().to_string();
        } else {
            // respaldo: piezas con encabezados «## …» (no «# La Bandita»).
            // NUNCA se toca lo anterior a la primera parte: la cabecera (mapa, en una página) se queda.
            let primera_parte = cuerpo.find("\n# La Bandita").map(|p| p as isize).unwrap_or(-1);
            let secciones: Vec<(usize, &str)> = lineas_que(&cuerpo, |l| l.starts_with("## "))
                .into_iter()
                .filter(|(i, _)| primera_parte == -1 || (*i as isize) > primera_parte)
                .collect();
            if secciones.len() <= 1 {
                break;
            }
            let (ini, linea) = secciones.last().unwrap();
            quitadas.push(linea.chars().take(60).collect());
            cuerpo = cuerpo[..*ini].trim_end().to_string();
        }
        if cuerpo.ends_with("---") {
            cuerpo = cuerpo[..cuerpo.len() - 3].trim_end().to_string();
        }
    }
    if n_chars(&cuerpo) + n_chars(&cierre) > cap {
        // último recurso: corta en un borde de párrafo (nunca a mitad de frase)
        let n_cierre = n_chars(&cierre);
        if cap > n_cierre + 1 {
            let limite = cap - n_cierre - 1;
            if limite > 0 && limite < n_chars(&cuerpo) {
                let prefix: String = cuerpo.chars().take(limite).collect();
                if let Some(corte) = prefix.rfind("\n\n") {
                    if corte > 0 {
                        let quitado = "…".to_string() + cuerpo[corte..].trim();
                        quitadas.push(quitado.chars().take(51).collect());
                        cuerpo = cuerpo[..corte].trim_end().to_string();
                    }
                }
            }
        }
    }
    let nota = if quitadas.is_empty() {
        String::new()
    } else {
        format!(
            "\n\n**Nota de recorte para Meta (15-dic):** esta versión se recortó al límite medido de la \
             plataforma (~49.166 caracteres; Meta cortó la entrada ahí). Se omitieron partes del cuerpo: {}. \
             El cierre completo (firma, meme, notas) se conserva. La versión íntegra está en la pública \
             y en la privada.\n",
            quitadas
                .iter()
                .map(|q| q.trim().trim_end_matches(['.', ':']).to_string())
                .collect::<Vec<_>>()
                .join(" · ")
        )
    };
    (format!("{cuerpo}\n\n{}{nota}", cierre.trim_end()), quitadas)
}

fn main() -> ExitCode {
    let cap: usize = std::env::var("META_CAP").ok().and_then(|v| v.parse().ok()).unwrap_or(CAP_POR_DEFECTO);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ficheros: Vec<PathBuf> = if args.is_empty() {
        let dir = PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("projects/guia-bandita/publicaciones");
        let mut v: Vec<PathBuf> = match fs::read_dir(&dir) {
            Ok(rd) => rd
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.file_name().map(|n| n.to_string_lossy().ends_with("-META.md")).unwrap_or(false))
                .collect(),
            Err(e) => {
                println!("no se pudo leer {}: {e}", dir.display());
                return ExitCode::from(1);
            }
        };
        v.sort();
        v
    } else {
        args.iter().map(PathBuf::from).collect()
    };
    for f in ficheros {
        let Ok(t) = fs::read_to_string(&f) else { continue };
        let (nuevo, quitadas) = recortar(&t, cap);
        let nombre = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if !quitadas.is_empty() {
            let _ = fs::write(&f, &nuevo);
            println!(
                "  {nombre:44} {:6} → {:6}  (omitidas {} partes)",
                n_chars(&t),
                n_chars(&nuevo),
                quitadas.len()
            );
        } else {
            println!("  {nombre:44} {:6}  ya cabe", n_chars(&t));
        }
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieza(partes: usize, relleno: usize) -> String {
        let mut t = String::from("# La Bandita 01 · Empieza aquí\n\n## ⚡ En una página\n\nCorta cabecera.\n\n");
        for i in 1..=partes {
            t.push_str(&format!("# La Bandita {i:02} · Parte {i}\n\n{} {i}.\n\n", "f".repeat(relleno)));
        }
        t.push_str("## 🔗 Enlaces\n\n- https://ejemplo.org\n\n---\n\nLa Bandita informa a partir de fuentes fechadas.\n\nRemate propio del cierre.\n");
        t
    }

    #[test]
    fn lo_que_cabe_no_se_toca() {
        let t = pieza(2, 10);
        let (nuevo, quitadas) = recortar(&t, 48000);
        assert_eq!(nuevo, t);
        assert!(quitadas.is_empty());
    }

    #[test]
    fn quita_desde_el_final_y_conserva_el_cierre() {
        let t = pieza(10, 1000); // ~10k
        let (nuevo, quitadas) = recortar(&t, 6000);
        assert!(!quitadas.is_empty());
        assert!(n_chars(&nuevo) <= 6000, "{} > 6000", n_chars(&nuevo));
        assert!(nuevo.contains("La Bandita informa a partir de fuentes fechadas."));
        assert!(nuevo.contains("## 🔗 Enlaces"));
        assert!(nuevo.contains("Nota de recorte para Meta"));
        // la cabecera nunca se quita
        assert!(nuevo.contains("## ⚡ En una página"));
    }

    #[test]
    fn sin_cierre_no_recorta_a_ciegas() {
        let t = format!("# La Bandita 01 · X\n\n{}", "y".repeat(10000));
        let (nuevo, quitadas) = recortar(&t, 1000);
        assert_eq!(nuevo, t);
        assert!(quitadas.is_empty());
    }

    #[test]
    fn el_ultimo_recurso_corta_en_parrafo() {
        // una sola parte gigante: no se puede quitar una parte entera, cae al borde de párrafo
        let mut t = String::from("# La Bandita 01 · X\n\n## ⚡ En una página\n\n");
        t.push_str(&"z".repeat(2000));
        t.push_str("\n\n## 🔗 Enlaces\n\n- https://ejemplo.org\n");
        let (nuevo, quitadas) = recortar(&t, 1500);
        assert!(!quitadas.is_empty());
        assert!(n_chars(&nuevo) <= 1500, "{} > 1500", n_chars(&nuevo));
        assert!(nuevo.contains("## 🔗 Enlaces"));
    }

    #[test]
    fn casos_de_borde_no_panican() {
        assert_eq!(recortar("", 48000), (String::new(), Vec::new()));
        let mut t = String::from("# La Bandita 01 · X\n\n## ⚡ En una página\n\n");
        t.push_str(&"é".repeat(60_000));
        t.push_str("\n\n## 🔗 Enlaces\n\n- https://x.org\n");
        let (nuevo, _) = recortar(&t, 48000);
        assert!(nuevo.chars().count() < t.chars().count());
        assert!(nuevo.contains("## 🔗 Enlaces"), "el cierre se conserva");
    }

}

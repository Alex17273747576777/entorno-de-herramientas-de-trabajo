//! tabla.rs · convierte una lista de objetos JSON en una tabla Markdown limpia.
//!
//! Qué hace : acepta un array de objetos (o JSONL), reúne todas las claves como columnas
//!            (en orden de aparición), y escribe una tabla Markdown con celdas escapadas
//!            (un `|` no rompe la tabla y un salto de línea se vuelve `<br>`), valores
//!            anidados en JSON compacto y columnas alineadas a lo ancho del contenido.
//! Qué no hace: no ordena filas ni decide qué columnas sobran; no reescribe la entrada.
//! Uso: tabla FICHERO.json [--alinear izquierda|centro|derecha] [--salida FICHERO.md]

mod comun;

use comun::Json;
use std::process::ExitCode;

/// Una entrada por línea si no es un array; si lo es, sus elementos.
pub fn registros(texto: &str) -> Vec<Json> {
    if let Some(Json::Arr(a)) = Json::parse(texto.trim()) {
        return a;
    }
    texto.lines().filter_map(|l| Json::parse(l.trim())).collect()
}

fn compacto(v: &Json) -> String {
    match v {
        Json::Null => "null".into(),
        Json::Bool(b) => b.to_string(),
        Json::Num(n) => n.clone(),
        Json::Str(s) => s.clone(),
        Json::Arr(a) => format!("[{}]", a.iter().map(compacto).collect::<Vec<_>>().join(", ")),
        Json::Obj(p) => format!("{{{}}}", p.iter().map(|(k, v)| format!("\"{k}\": {}", compacto(v))).collect::<Vec<_>>().join(", ")),
    }
}

fn celda(v: Option<&Json>) -> String {
    let t = v.map(compacto).unwrap_or_default();
    t.replace('|', "\\|").replace(['\r', '\n'], "<br>")
}

fn ancho(s: &str) -> usize {
    s.chars().count()
}

/// Tabla Markdown; vacía si no hay registros.
pub fn tabla(registros: &[Json], alinear: &str) -> String {
    if registros.is_empty() {
        return String::new();
    }
    let mut columnas: Vec<String> = Vec::new();
    for r in registros {
        if let Json::Obj(pares) = r {
            for (k, _) in pares {
                if !columnas.contains(k) {
                    columnas.push(k.clone());
                }
            }
        }
    }
    if columnas.is_empty() {
        return String::new();
    }
    let filas: Vec<Vec<String>> = registros
        .iter()
        .map(|r| {
            columnas
                .iter()
                .map(|c| celda(r.get(c)))
                .collect()
        })
        .collect();
    let mut anchos: Vec<usize> = columnas.iter().map(|c| ancho(c)).collect();
    for f in &filas {
        for (i, c) in f.iter().enumerate() {
            anchos[i] = anchos[i].max(ancho(c));
        }
    }
    let rellena = |s: &str, w: usize| -> String {
        let falta = w.saturating_sub(ancho(s));
        match alinear {
            "derecha" => format!("{}{s}", " ".repeat(falta)),
            "centro" => format!("{}{s}{}", " ".repeat(falta / 2), " ".repeat(falta - falta / 2)),
            _ => format!("{s}{}", " ".repeat(falta)),
        }
    };
    let separador = |w: usize| -> String {
        match alinear {
            "derecha" => format!("{}:", "-".repeat(w.max(3))),
            "centro" => format!(":{}:", "-".repeat(w.max(3))),
            _ => format!(":{}", "-".repeat(w.max(3))),
        }
    };
    let mut out = String::new();
    out.push_str(&format!(
        "| {} |\n",
        columnas.iter().enumerate().map(|(i, c)| rellena(c, anchos[i])).collect::<Vec<_>>().join(" | ")
    ));
    out.push_str(&format!(
        "|{}|\n",
        anchos
            .iter()
            .map(|w| {
                if alinear == "izquierda" {
                    format!(":{}", "-".repeat((*w).max(3)))
                } else {
                    separador(*w)
                }
            })
            .collect::<Vec<_>>()
            .join("|")
    ));
    for f in &filas {
        out.push_str(&format!(
            "| {} |\n",
            f.iter().enumerate().map(|(i, c)| rellena(c, anchos[i])).collect::<Vec<_>>().join(" | ")
        ));
    }
    out
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ruta: Option<String> = None;
    let mut alinear = "izquierda".to_string();
    let mut salida: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--alinear" => alinear = argv.next().unwrap_or(alinear),
            "--salida" => salida = argv.next(),
            otro => ruta = Some(otro.to_string()),
        }
    }
    if !["izquierda", "centro", "derecha"].contains(&alinear.as_str()) {
        eprintln!("--alinear acepta izquierda, centro o derecha");
        return ExitCode::from(2);
    }
    let Some(ruta) = ruta else {
        println!("uso: tabla FICHERO.json [--alinear izquierda|centro|derecha] [--salida FICHERO.md]");
        return ExitCode::from(2);
    };
    let texto = match std::fs::read_to_string(&ruta) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("no se pudo leer {ruta}: {e}");
            return ExitCode::from(2);
        }
    };
    let md = tabla(&registros(&texto), &alinear);
    if md.is_empty() {
        eprintln!("  {ruta}: sin registros de objetos; no hay tabla");
        return ExitCode::from(1);
    }
    match salida {
        Some(r) => {
            if let Err(e) = std::fs::write(&r, &md) {
                eprintln!("no se pudo escribir {r}: {e}");
                return ExitCode::from(2);
            }
            println!("  tabla: {r}");
        }
        None => print!("{md}"),
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_columnas_de_todos_los_objetos() {
        let r = registros(r#"[{"a": 1}, {"b": 2, "a": 3}]"#);
        let t = tabla(&r, "izquierda");
        assert!(t.contains("| a"), "{t}");
        assert!(t.contains("| b"), "{t}");
        assert_eq!(t.lines().count(), 4, "cabecera + separador + 2 filas");
    }

    #[test]
    fn las_celdas_faltantes_van_vacias() {
        let r = registros(r#"[{"a": 1, "b": 2}, {"a": 3}]"#);
        let t = tabla(&r, "izquierda");
        let ultima = t.lines().last().unwrap();
        assert!(ultima.contains("| 3 |"), "{ultima}");
        assert!(ultima.trim_end().ends_with('|'), "{ultima}");
    }

    #[test]
    fn las_celdas_se_escapan() {
        let r = registros(r#"[{"x": "a|b", "y": "linea1\nlinea2"}]"#);
        let t = tabla(&r, "izquierda");
        assert!(t.contains("a\\|b"), "{t}");
        assert!(t.contains("linea1<br>linea2"), "{t}");
        // cada fila tiene el mismo número de separadores que la cabecera
        // solo cuentan las barras no escapadas: «a\|b» es contenido, no columna
        let barras = |l: &str| {
            l.match_indices('|')
                .filter(|(i, _)| *i == 0 || !l[..*i].ends_with('\\'))
                .count()
        };
        let lineas: Vec<&str> = t.lines().collect();
        assert!(lineas.iter().all(|l| barras(l) == barras(lineas[0])), "{t}");
    }

    #[test]
    fn los_anidados_van_en_json_compacto() {
        let r = registros(r#"[{"a": {"b": [1, 2]}}]"#);
        let t = tabla(&r, "izquierda");
        assert!(t.contains(r#"{"b": [1, 2]}"#), "{t}");
        assert!(!t.contains('\n') || t.lines().count() == 3, "sin saltos dentro de celda: {t}");
    }

    #[test]
    fn acepta_jsonl_y_alinea() {
        let r = registros("{\"n\": 1}\n{\"n\": 22}\n");
        assert_eq!(r.len(), 2);
        let t = tabla(&r, "derecha");
        assert!(t.contains("| 22 |"), "{t}");
        // la columna n tiene ancho 2 y la cabecera se rellena
        assert!(t.contains("|  n |"), "{t}");
    }

    #[test]
    fn sin_registros_no_hay_tabla() {
        assert_eq!(tabla(&registros("[]"), "izquierda"), "");
        assert_eq!(tabla(&[], "izquierda"), "");
    }

    #[test]
    fn el_centro_y_la_derecha_cambian_el_separador() {
        let r = registros(r#"[{"a": 1}]"#);
        assert!(tabla(&r, "centro").contains("|:---:|"), "{}", tabla(&r, "centro"));
        assert!(tabla(&r, "derecha").contains("|----:|") || tabla(&r, "derecha").contains("|---:|"), "{}", tabla(&r, "derecha"));
    }
}

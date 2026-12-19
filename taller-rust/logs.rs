//! logs.rs · consolida varios registros en una sola línea de tiempo, medida.
//!
//! Qué hace : lee uno o varios logs, detecta el NIVEL de cada línea (FATAL/ERROR/WARN/INFO/
//!            DEBUG/TRACE), extrae su hora si la lleva, los ordena cronológicamente,
//!            agrupa las líneas idénticas (con su número de repeticiones) y resume
//!            cuántas hay por fichero y nivel. Filtra por nivel o por texto.
//! Qué no hace: no interpreta el contenido ni decide si un error es grave; no reescribe
//!            los logs originales (solo lee).
//! Uso: logs FICHERO... [--nivel N] [--filtrar TEXTO] [--resumen] [--top N] [--json SALIDA]

mod comun;

use comun::Json;
use std::collections::BTreeMap;
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Entrada {
    pub fichero: String,
    pub linea: usize,
    pub nivel: String,
    pub hora: Option<String>,
    pub texto: String,
}

const NIVELES: &[(&str, &str)] = &[
    ("fatal", "FATAL"),
    ("error", "ERROR"),
    ("warn", "WARN"),
    ("warning", "WARN"),
    ("info", "INFO"),
    ("debug", "DEBUG"),
    ("trace", "TRACE"),
];

fn es_palabra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn contiene_palabra(texto: &str, palabra: &str) -> bool {
    let bajo = texto.to_lowercase();
    let mut desde = 0;
    while let Some(pos) = bajo[desde..].find(palabra) {
        let i = desde + pos;
        let j = i + palabra.len();
        let antes = bajo[..i].chars().next_back().map(|c| !es_palabra(c)).unwrap_or(true);
        let despues = bajo[j..].chars().next().map(|c| !es_palabra(c)).unwrap_or(true);
        if antes && despues {
            return true;
        }
        desde = j.max(i + 1);
    }
    false
}

/// El nivel más grave que aparezca como palabra; «INFO» si no hay ninguno.
pub fn nivel_de(linea: &str) -> &'static str {
    for (clave, nivel) in NIVELES {
        if contiene_palabra(linea, clave) {
            return nivel;
        }
    }
    "INFO"
}

/// La primera marca de fecha-hora `YYYY-MM-DD[ T]HH:MM:SS`, tal cual.
pub fn hora_de(linea: &str) -> Option<String> {
    let cs: Vec<char> = linea.chars().collect();
    let es = |i: usize, f: fn(char) -> bool| cs.get(i).map(|c| f(*c)).unwrap_or(false);
    for i in 0..cs.len() {
        let cuatro_dig = (0..4).all(|k| es(i + k, |c| c.is_ascii_digit()));
        if !cuatro_dig || !es(i + 4, |c| c == '-' || c == '/') || !es(i + 5, |c| c.is_ascii_digit()) || !es(i + 6, |c| c.is_ascii_digit()) {
            continue;
        }
        if !es(i + 7, |c| c == '-' || c == '/') || !es(i + 8, |c| c.is_ascii_digit()) || !es(i + 9, |c| c.is_ascii_digit()) {
            continue;
        }
        if !matches!(cs.get(i + 10), Some('T') | Some(' ')) {
            continue;
        }
        let hh = (11..13).all(|k| es(i + k, |c| c.is_ascii_digit()));
        let mm = (14..16).all(|k| es(i + k, |c| c.is_ascii_digit()));
        let ss = (17..19).all(|k| es(i + k, |c| c.is_ascii_digit()))
            && cs.get(i + 13) == Some(&':')
            && cs.get(i + 16) == Some(&':');
        if hh && mm && ss {
            return Some(cs[i..i + 19].iter().collect());
        }
    }
    None
}

pub fn leer(nombre: &str, texto: &str) -> Vec<Entrada> {
    texto
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| Entrada {
            fichero: nombre.to_string(),
            linea: i + 1,
            nivel: nivel_de(l).to_string(),
            hora: hora_de(l),
            texto: l.to_string(),
        })
        .collect()
}

/// Orden cronológico (las líneas sin hora van detrás, en su orden) y agrupación de idénticas.
pub fn consolidar(entradas: &[Entrada]) -> Vec<(Entrada, usize)> {
    let mut v = entradas.to_vec();
    // primero las que tienen hora (cronológico); las que no, detrás y en su orden
    v.sort_by(|a, b| a.hora.is_none().cmp(&b.hora.is_none()).then(a.hora.cmp(&b.hora)).then(a.fichero.cmp(&b.fichero)).then(a.linea.cmp(&b.linea)));
    let mut salida: Vec<(Entrada, usize)> = Vec::new();
    for e in v {
        match salida.iter_mut().find(|(x, _)| x.texto == e.texto) {
            Some((_, n)) => *n += 1,
            None => salida.push((e, 1)),
        }
    }
    salida
}

/// fichero → nivel → cuántas líneas.
pub fn resumen(entradas: &[Entrada]) -> BTreeMap<String, BTreeMap<String, usize>> {
    let mut r: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for e in entradas {
        *r.entry(e.fichero.clone()).or_default().entry(e.nivel.clone()).or_insert(0) += 1;
    }
    r
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ficheros: Vec<String> = Vec::new();
    let mut nivel: Option<String> = None;
    let mut filtrar: Option<String> = None;
    let mut solo_resumen = false;
    let mut top = 50usize;
    let mut salida_json: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--nivel" => nivel = argv.next().map(|v| v.to_uppercase()),
            "--filtrar" => filtrar = argv.next(),
            "--resumen" => solo_resumen = true,
            "--top" => top = argv.next().and_then(|v| v.parse().ok()).unwrap_or(50),
            "--json" => salida_json = argv.next(),
            otro => ficheros.push(otro.to_string()),
        }
    }
    if ficheros.is_empty() {
        println!("uso: logs FICHERO... [--nivel N] [--filtrar TEXTO] [--resumen] [--top N] [--json SALIDA]");
        return ExitCode::from(2);
    }
    let mut entradas = Vec::new();
    for f in &ficheros {
        match std::fs::read(f) {
            Ok(b) => entradas.extend(leer(f, &String::from_utf8_lossy(&b))),
            Err(e) => {
                eprintln!("no se pudo leer {f}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    let total = entradas.len();
    let consolidadas = consolidar(&entradas);
    let filtradas: Vec<(Entrada, usize)> = consolidadas
        .into_iter()
        .filter(|(e, _)| nivel.as_deref().map(|n| e.nivel == n).unwrap_or(true))
        .filter(|(e, _)| {
            filtrar
                .as_deref()
                .map(|f| e.texto.to_lowercase().contains(&f.to_lowercase()))
                .unwrap_or(true)
        })
        .collect();
    let res = resumen(&entradas);
    if !solo_resumen {
        for (e, n) in filtradas.iter().take(top) {
            let veces = if *n > 1 { format!(" (×{n})") } else { String::new() };
            let hora = e.hora.clone().unwrap_or_else(|| "·".into());
            println!("  [{:5}] {} {}:{}{veces}", e.nivel, hora, e.fichero, e.linea);
            println!("         {}", e.texto.trim());
        }
        if filtradas.len() > top {
            println!("  … y {} más (usa --top)", filtradas.len() - top);
        }
    }
    println!("\n  resumen: {total} líneas leídas · {} únicas · {} tras el filtro", consolidadas_len(&entradas), filtradas.len());
    for (f, por_nivel) in &res {
        let detalle: Vec<String> = por_nivel.iter().map(|(n, c)| format!("{n}:{c}")).collect();
        println!("  {f:40} {}", detalle.join(" "));
    }
    if let Some(ruta) = salida_json {
        let doc = Json::obj(vec![
            ("total_lineas", Json::int(total as i64)),
            (
                "resumen",
                Json::Obj(
                    res.into_iter()
                        .map(|(f, ns)| {
                            (
                                f,
                                Json::Obj(ns.into_iter().map(|(n, c)| (n, Json::int(c as i64))).collect()),
                            )
                        })
                        .collect(),
                ),
            ),
            (
                "lineas",
                Json::Arr(
                    filtradas
                        .iter()
                        .map(|(e, n)| {
                            Json::obj(vec![
                                ("fichero", Json::str(e.fichero.clone())),
                                ("linea", Json::int(e.linea as i64)),
                                ("nivel", Json::str(e.nivel.clone())),
                                ("hora", e.hora.clone().map(Json::str).unwrap_or(Json::Null)),
                                ("repeticiones", Json::int(*n as i64)),
                                ("texto", Json::str(e.texto.clone())),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]);
        match std::fs::write(&ruta, doc.to_pretty()) {
            Ok(_) => println!("  JSON: {ruta}"),
            Err(e) => {
                eprintln!("no se pudo escribir {ruta}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    ExitCode::from(0)
}

fn consolidadas_len(entradas: &[Entrada]) -> usize {
    consolidar(entradas).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_nivel_se_detecta_por_palabra() {
        assert_eq!(nivel_de("2026-01-01 ERROR: no se pudo"), "ERROR");
        assert_eq!(nivel_de("warning: algo raro"), "WARN");
        assert_eq!(nivel_de("Fatal: muere"), "FATAL");
        assert_eq!(nivel_de("todo info normal"), "INFO");
        // una palabra que contiene «error» no cuenta
        assert_eq!(nivel_de("errors are not the word error"), "ERROR");
        assert_eq!(nivel_de("terrorífico"), "INFO");
    }

    #[test]
    fn la_hora_se_extrae_si_esta() {
        assert_eq!(hora_de("2026-12-18T10:11:12 algo"), Some("2026-12-18T10:11:12".into()));
        assert_eq!(hora_de("[2026-12-18 10:11:12] algo"), Some("2026-12-18 10:11:12".into()));
        // formato real de los logs del taller
        assert_eq!(hora_de("2026/12/17 10:20:17 [API ERROR]"), Some("2026/12/17 10:20:17".into()));
        assert_eq!(hora_de("sin hora"), None);
        assert_eq!(hora_de("2026-12-18 casi"), None);
    }

    #[test]
    fn se_ordena_por_hora_y_se_agrupa_lo_igual() {
        let e = vec![
            Entrada { fichero: "b".into(), linea: 1, nivel: "INFO".into(), hora: Some("2026-01-01T00:00:02".into()), texto: "dos".into() },
            Entrada { fichero: "a".into(), linea: 1, nivel: "INFO".into(), hora: Some("2026-01-01T00:00:01".into()), texto: "uno".into() },
            Entrada { fichero: "c".into(), linea: 1, nivel: "ERROR".into(), hora: Some("2026-01-01T00:00:03".into()), texto: "uno".into() },
            Entrada { fichero: "d".into(), linea: 1, nivel: "INFO".into(), hora: None, texto: "sin hora".into() },
        ];
        let c = consolidar(&e);
        assert_eq!(c.len(), 3, "{c:?}");
        assert_eq!(c[0].0.texto, "uno");
        assert_eq!(c[0].1, 2, "la misma línea en dos ficheros se agrupa");
        assert_eq!(c[1].0.texto, "dos");
        assert_eq!(c[2].0.texto, "sin hora", "las líneas sin hora van al final");
    }

    #[test]
    fn el_resumen_cuenta_por_fichero_y_nivel() {
        let e = leer("x.log", "ERROR uno\nINFO dos\nINFO tres\n");
        let r = resumen(&e);
        assert_eq!(r["x.log"]["INFO"], 2);
        assert_eq!(r["x.log"]["ERROR"], 1);
    }

    #[test]
    fn las_lineas_vacias_no_cuentan() {
        let e = leer("x.log", "uno\n\n   \ndos\n");
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].linea, 4);
    }
}

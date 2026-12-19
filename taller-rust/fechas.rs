//! fechas.rs · aritmética de fechas ISO (YYYY-MM-DD) sin dependencias.
//!
//! Qué hace : valida una fecha, calcula su día de la semana, suma o resta días y mide la
//!            diferencia entre dos fechas. Usa el algoritmo de días civiles (Hinnant),
//!            que trata bien bisiestos y siglos.
//! Qué no hace: no maneja horas, zonas horarias ni otros formatos de fecha.
//! Uso: fechas FECHA [--dias N | --entre OTRA] [--json]

mod comun;

use comun::Json;
use std::process::ExitCode;

fn bisiesto(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn dias_del_mes(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if bisiesto(y) { 29 } else { 28 },
        _ => 0,
    }
}

/// Días desde 1970-01-01; None si la fecha no es válida.
pub fn a_dias(fecha: &str) -> Option<i64> {
    let partes: Vec<&str> = fecha.trim().split('-').collect();
    if partes.len() != 3 {
        return None;
    }
    let y: i64 = partes[0].parse().ok()?;
    let m: u32 = partes[1].parse().ok()?;
    let d: u32 = partes[2].parse().ok()?;
    if !(1..=12).contains(&m) || d < 1 || d > dias_del_mes(y, m) {
        return None;
    }
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = if y2 >= 0 { y2 } else { y2 - 399 } / 400;
    let yoe = y2 - era * 400;
    let mp = ((m as i64 + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

pub fn de_dias(z: i64) -> String {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn suma(fecha: &str, dias: i64) -> Option<String> {
    Some(de_dias(a_dias(fecha)? + dias))
}

pub fn diferencia(a: &str, b: &str) -> Option<i64> {
    Some(a_dias(b)? - a_dias(a)?)
}

pub fn dia_semana(fecha: &str) -> Option<&'static str> {
    let d = a_dias(fecha)?;
    // 1970-01-01 fue jueves
    let nombres = ["jueves", "viernes", "sábado", "domingo", "lunes", "martes", "miércoles"];
    Some(nombres[((d % 7 + 7) % 7) as usize])
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut fecha: Option<String> = None;
    let mut dias: Option<i64> = None;
    let mut entre: Option<String> = None;
    let mut como_json = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--dias" => dias = argv.next().and_then(|v| v.parse().ok()),
            "--entre" => entre = argv.next(),
            "--json" => como_json = true,
            otro => fecha = Some(otro.to_string()),
        }
    }
    let Some(f) = fecha else {
        println!("uso: fechas FECHA [--dias N | --entre OTRA] [--json]");
        return ExitCode::from(2);
    };
    let Some(iso) = a_dias(&f).map(|_| de_dias(a_dias(&f).unwrap())) else {
        println!("fecha inválida: {f} (formato YYYY-MM-DD)");
        return ExitCode::from(2);
    };
    let mut campos = vec![
        ("fecha", Json::str(iso.clone())),
        ("dia_semana", Json::str(dia_semana(&f).unwrap_or(""))),
        ("dias_epoca", Json::int(a_dias(&f).unwrap_or(0))),
    ];
    let mut lineas = vec![format!("  {} · {}", iso, dia_semana(&f).unwrap_or(""))];
    if let Some(n) = dias {
        let r = suma(&f, n).unwrap();
        lineas.push(format!("  {iso} {}{n} días = {r}", if n >= 0 { "+" } else { "" }));
        campos.push(("suma", Json::str(r)));
    }
    if let Some(o) = &entre {
        match diferencia(&f, o) {
            Some(d) => {
                lineas.push(format!("  de {iso} a {o}: {d} días"));
                campos.push(("diferencia_dias", Json::int(d)));
            }
            None => {
                println!("fecha inválida: {o}");
                return ExitCode::from(2);
            }
        }
    }
    if como_json {
        println!("{}", Json::obj(campos).to_pretty());
    } else {
        for l in lineas {
            println!("{l}");
        }
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_epoca_es_cero() {
        assert_eq!(a_dias("1970-01-01"), Some(0));
        assert_eq!(de_dias(0), "1970-01-01");
    }

    #[test]
    fn ida_y_vuelta_en_fechas_conocidas() {
        for f in ["2000-02-29", "2024-02-29", "2026-12-18", "1999-12-31", "2100-03-01"] {
            let d = a_dias(f).unwrap();
            assert_eq!(de_dias(d), f, "{f}");
        }
    }

    #[test]
    fn bisiestos_y_siglos() {
        assert!(a_dias("2024-02-29").is_some());
        assert!(a_dias("2023-02-29").is_none());
        assert!(a_dias("2000-02-29").is_some(), "2000 es bisiesto");
        assert!(a_dias("1900-02-29").is_none(), "1900 no lo es");
    }

    #[test]
    fn las_fechas_invalidas_se_rechazan() {
        assert_eq!(a_dias("2026-02-30"), None);
        assert_eq!(a_dias("2026-13-01"), None);
        assert_eq!(a_dias("2026-00-01"), None);
        assert_eq!(a_dias("2026-01-00"), None);
        assert_eq!(a_dias("hola"), None);
    }

    #[test]
    fn sumar_cruza_meses_y_anos() {
        assert_eq!(suma("2024-02-28", 1), Some("2024-02-29".into()));
        assert_eq!(suma("2024-02-29", 1), Some("2024-03-01".into()));
        assert_eq!(suma("2026-12-31", 1), Some("2027-01-01".into()));
        assert_eq!(suma("2026-01-01", -1), Some("2025-12-31".into()));
        assert_eq!(suma("2026-12-18", 30), Some("2027-01-17".into()));
    }

    #[test]
    fn la_diferencia_es_simetrica() {
        assert_eq!(diferencia("2026-12-01", "2026-12-18"), Some(17));
        assert_eq!(diferencia("2026-12-18", "2026-12-01"), Some(-17));
        assert_eq!(diferencia("2024-01-01", "2025-01-01"), Some(366));
    }

    #[test]
    fn el_dia_de_la_semana_cuadra() {
        assert_eq!(dia_semana("1970-01-01"), Some("jueves"));
        let f = "2026-12-18";
        let d = dia_semana(f).unwrap();
        // una semana después, el mismo día
        assert_eq!(dia_semana(&suma(f, 7).unwrap()).unwrap(), d);
        // y un día después, el siguiente
        let siguiente = ["jueves", "viernes", "sábado", "domingo", "lunes", "martes", "miércoles"];
        let i = siguiente.iter().position(|x| *x == dia_semana(&suma(f, 1).unwrap()).unwrap()).unwrap();
        let j = siguiente.iter().position(|x| *x == d).unwrap();
        assert_eq!((j + 1) % 7, i);
    }
}

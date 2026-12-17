//! hora_mundial.rs · hora y fecha exactas, y desde dónde se trabaja.
//!
//! Qué hace:
//!   · Muestra la hora local, la UTC y varias zonas del mundo con su desplazamiento.
//!   · Detecta la zona del sistema (persist.sys.timezone o $TZ).
//!   · Contrasta el reloj del teléfono con la cabecera `Date` de servidores HTTP conocidos
//!     y avisa si hay deriva de más de 120 s.
//! Qué no hace: no cambia el reloj del sistema (eso sería tocar configuración del dueño);
//!   solo mide y avisa.
//! Uso: hora_mundial [--json] [--comprobar]
//!      --comprobar: 0 si el reloj es fiable, 1 si hay deriva, 2 si no se pudo verificar.

#[path = "../../../comun.rs"]
mod comun;

use chrono::{DateTime, Local, Utc};
use chrono_tz::Tz;
use comun::Json;
use std::process::{Command, ExitCode};

const ZONAS: [&str; 8] = [
    "America/Santo_Domingo",
    "UTC",
    "Europe/Madrid",
    "America/Mexico_City",
    "America/New_York",
    "America/Los_Angeles",
    "Asia/Tokyo",
    "America/Argentina/Buenos_Aires",
];
const FUENTES: [&str; 2] = ["https://www.google.com", "https://api.github.com"];
const TOLERANCIA_S: f64 = 120.0;

fn zona_sistema() -> String {
    if let Ok(o) = Command::new("getprop").arg("persist.sys.timezone").output() {
        let t = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if !t.is_empty() {
            return t;
        }
    }
    if let Ok(tz) = std::env::var("TZ") {
        if !tz.is_empty() {
            return tz;
        }
    }
    Local::now().offset().to_string()
}

/// Cabecera `Date` de un servidor, en UTC. `None` si no hay red o no responde.
fn hora_externa(url: &str) -> Option<DateTime<Utc>> {
    let resp = ureq::head(url).header("User-Agent", "Marea-Hora").call().ok()?;
    let fecha = resp.headers().get("date")?.to_str().ok()?;
    DateTime::parse_from_rfc2822(fecha).ok().map(|d| d.with_timezone(&Utc))
}

fn redondear1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// Como Python: 12.0 se escribe «12.0», y 1.2 se queda «1.2».
fn num1(x: f64) -> String {
    let r = redondear1(x);
    if r.fract() == 0.0 {
        format!("{r:.1}")
    } else {
        format!("{r}")
    }
}

pub fn informe() -> Json {
    let ahora = Utc::now();
    let mut zonas = Vec::new();
    for z in ZONAS {
        match z.parse::<Tz>() {
            Ok(tz) => zonas.push((z.to_string(), Json::str(ahora.with_timezone(&tz).format("%Y-%m-%d %H:%M:%S %Z").to_string()))),
            Err(_) => continue,
        }
    }
    let mut fuentes = Vec::new();
    let mut deriva_max: Option<f64> = None;
    for f in FUENTES {
        if let Some(h) = hora_externa(f) {
            let deriva = redondear1((ahora - h).num_milliseconds() as f64 / 1000.0);
            deriva_max = Some(deriva_max.map_or(deriva.abs(), |m: f64| m.max(deriva.abs())));
            fuentes.push((
                f.to_string(),
                Json::obj(vec![
                    ("hora", Json::str(h.to_rfc3339())),
                    ("deriva_s", Json::Num(num1(deriva))),
                ]),
            ));
        }
    }
    let estado = match deriva_max {
        None => "SIN VERIFICAR (sin red)",
        Some(d) if d <= TOLERANCIA_S => "FIABLE",
        Some(_) => "DERIVA",
    };
    let zona = zona_sistema();
    let local = zona
        .parse::<Tz>()
        .map(|tz| ahora.with_timezone(&tz).format("%Y-%m-%d %H:%M:%S %Z").to_string())
        .unwrap_or_else(|_| Local::now().format("%Y-%m-%d %H:%M:%S %Z").to_string());
    Json::obj(vec![
        ("local", Json::str(local)),
        ("utc", Json::str(ahora.format("%Y-%m-%d %H:%M:%S UTC").to_string())),
        ("zona_sistema", Json::str(zona)),
        ("zonas", Json::Obj(zonas)),
        ("fuentes", Json::Obj(fuentes)),
        ("deriva_max_s", deriva_max.map_or(Json::Null, |d| Json::Num(num1(d)))),
        ("estado", Json::str(estado)),
    ])
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let como_json = args.iter().any(|a| a == "--json");
    let comprobar = args.iter().any(|a| a == "--comprobar");
    let d = informe();
    if como_json {
        println!("{}", d.to_pretty());
    } else {
        let campo = |k: &str| d.get(k).and_then(Json::as_str).unwrap_or("").to_string();
        println!("  local : {}", campo("local"));
        println!("  UTC   : {}", campo("utc"));
        println!("  zona  : {}", campo("zona_sistema"));
        if let Some(Json::Obj(zs)) = d.get("zonas") {
            for (z, v) in zs {
                println!("  {z:34} {}", v.as_str().unwrap_or(""));
            }
        }
        if let Some(Json::Obj(fs)) = d.get("fuentes") {
            for (f, v) in fs {
                let deriva = v.get("deriva_s").and_then(|x| match x {
                    Json::Num(n) => n.parse::<f64>().ok(),
                    _ => None,
                }).unwrap_or(0.0);
                println!("  fuente {f:22} deriva {deriva:+.1} s");
            }
        }
        let estado = campo("estado");
        let deriva = match d.get("deriva_max_s") {
            Some(Json::Num(n)) => format!(" (deriva máx {n} s)"),
            _ => String::new(),
        };
        println!("  ESTADO DEL RELOJ: {estado}{deriva}");
    }
    let estado = d.get("estado").and_then(Json::as_str).unwrap_or("");
    if comprobar {
        return ExitCode::from(if estado == "FIABLE" { 0 } else if estado == "DERIVA" { 1 } else { 2 });
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn todas_las_zonas_del_listado_existen() {
        for z in ZONAS {
            assert!(z.parse::<Tz>().is_ok(), "zona inválida: {z}");
        }
    }

    #[test]
    fn la_fecha_http_se_lee() {
        let d = DateTime::parse_from_rfc2822("Thu, 17 Dec 2026 12:00:00 GMT").unwrap().with_timezone(&Utc);
        assert_eq!(d.format("%Y-%m-%d %H:%M:%S").to_string(), "2026-12-17 12:00:00");
    }

    #[test]
    fn la_deriva_se_redondea_a_un_decimal() {
        assert_eq!(redondear1(1.24), 1.2);
        assert_eq!(redondear1(1.25), 1.3);
        assert_eq!(redondear1(-3.06), -3.1);
    }

    #[test]
    fn el_informe_tiene_todas_las_claves() {
        let d = informe();
        for k in ["local", "utc", "zona_sistema", "zonas", "fuentes", "deriva_max_s", "estado"] {
            assert!(d.get(k).is_some(), "falta {k}");
        }
        let zonas = match d.get("zonas") {
            Some(Json::Arr(_)) => 0,
            Some(Json::Obj(o)) => o.len(),
            _ => 0,
        };
        assert_eq!(zonas, ZONAS.len());
        let json = d.to_pretty();
        assert!(json.contains("\"estado\""));
    }

    #[test]
    fn una_zona_concreta_formatea_bien() {
        let tz: Tz = "America/Santo_Domingo".parse().unwrap();
        let t = Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap().with_timezone(&tz);
        assert_eq!(t.format("%Y-%m-%d %H:%M:%S %Z").to_string(), "2026-01-01 08:00:00 AST");
    }
}

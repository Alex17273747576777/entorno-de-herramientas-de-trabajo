//! escenarios.rs · calculadora de escenarios de ingresos de las publicaciones.
//!
//! Qué hace : proyecta mes a mes, con los parámetros que se le den, cuántas canciones
//!            siguen ingresando, cuánto ingresan, cuánto cuestan y la caja acumulada;
//!            resume a 12, 24 y 36 meses y mide la sensibilidad de la tarifa (±20 %).
//! Qué NO hace: no pronostica. La tarifa por canción es un supuesto del usuario, no una
//!            medición: el programa hace la aritmética del supuesto y la declara.
//!
//! Uso: escenarios [--canciones-por-mes N] [--tarifa N] [--permanencia MESES]
//!                  [--coste-por-cancion N] [--costes-fijos N] [--json SALIDA]
//!   --permanencia 0 (por defecto) = una canción ingresa para siempre.

mod comun;

use comun::Json;
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Parametros {
    pub canciones_por_mes: u64,
    pub tarifa: f64,
    pub permanencia: u64,
    pub coste_por_cancion: f64,
    pub costes_fijos: f64,
}

impl Default for Parametros {
    fn default() -> Self {
        // El supuesto tal como lo planteó el dueño: 4 canciones/mes, 1.000–1.500 por canción.
        Parametros { canciones_por_mes: 4, tarifa: 1250.0, permanencia: 0, coste_por_cancion: 0.0, costes_fijos: 0.0 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mes {
    pub mes: u64,
    pub canciones_activas: f64,
    pub ingreso: f64,
    pub costes: f64,
    pub caja_acumulada: f64,
}

/// Meses 1..=meses. Una cohorte de `k` nace con `canciones_por_mes` y decae linealmente si
/// hay permanencia; con permanencia 0 ingresa siempre.
pub fn proyeccion(p: &Parametros, meses: u64) -> Vec<Mes> {
    let mut salida = Vec::with_capacity(meses as usize);
    let mut caja = 0.0;
    for m in 1..=meses {
        let mut activas = 0.0;
        for k in 1..=m {
            let edad = (m - k) as f64;
            let factor = if p.permanencia == 0 {
                1.0
            } else {
                (1.0 - edad / p.permanencia as f64).max(0.0)
            };
            activas += p.canciones_por_mes as f64 * factor;
        }
        let ingreso = p.tarifa * activas;
        let costes = p.costes_fijos + p.coste_por_cancion * p.canciones_por_mes as f64;
        caja += ingreso - costes;
        salida.push(Mes { mes: m, canciones_activas: activas, ingreso, costes, caja_acumulada: caja });
    }
    salida
}

/// Miles con punto de millar, como en el resto del taller.
pub fn miles(x: f64) -> String {
    let entero = x.round() as i64;
    let s = entero.abs().to_string();
    let mut con = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.chars().count() - i) % 3 == 0 {
            con.push('.');
        }
        con.push(c);
    }
    if entero < 0 { format!("-{con}") } else { con }
}

fn resumen_json(m: u64, v: &[Mes], etiqueta: &str) -> Json {
    let x = &v[(m - 1) as usize];
    Json::obj(vec![
        ("escenario", Json::str(etiqueta)),
        ("mes", Json::int(m as i64)),
        ("canciones_activas", Json::Num(format!("{:.1}", x.canciones_activas))),
        ("ingreso_mensual", Json::Num(format!("{:.0}", x.ingreso))),
        ("costes_acumulados", Json::Num(format!("{:.0}", v.iter().take(m as usize).map(|y| y.costes).sum::<f64>()))),
        ("caja_acumulada", Json::Num(format!("{:.0}", x.caja_acumulada))),
    ])
}

fn main() -> ExitCode {
    let mut p = Parametros::default();
    let mut salida_json: Option<String> = None;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let v = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--canciones-por-mes" => p.canciones_por_mes = v.parse().unwrap_or(p.canciones_por_mes),
            "--tarifa" => p.tarifa = v.parse().unwrap_or(p.tarifa),
            "--permanencia" => p.permanencia = v.parse().unwrap_or(p.permanencia),
            "--coste-por-cancion" => p.coste_por_cancion = v.parse().unwrap_or(p.coste_por_cancion),
            "--costes-fijos" => p.costes_fijos = v.parse().unwrap_or(p.costes_fijos),
            "--json" => salida_json = Some(v),
            otro => {
                eprintln!("opción desconocida: {otro}");
                return ExitCode::from(2);
            }
        }
        i += 2;
    }
    let v = proyeccion(&p, 36);
    println!("  ESCENARIO (no es un pronóstico): {} canciones/mes · tarifa {} · permanencia {} · coste/canción {} · fijos {}",
        p.canciones_por_mes, miles(p.tarifa), if p.permanencia == 0 { "indefinida".to_string() } else { format!("{} meses", p.permanencia) },
        miles(p.coste_por_cancion), miles(p.costes_fijos));
    println!("  {:>4} {:>10} {:>14} {:>14} {:>16}", "mes", "activas", "ingreso/mes", "costes/mes", "caja acumulada");
    for m in [12u64, 24, 36] {
        let x = &v[(m - 1) as usize];
        println!("  {m:>4} {:>10.1} {:>14} {:>14} {:>16}", x.canciones_activas, miles(x.ingreso), miles(x.costes), miles(x.caja_acumulada));
    }
    let caja36 = v[35].caja_acumulada;
    let mut p20 = p.clone();
    p20.tarifa *= 1.2;
    let v20 = proyeccion(&p20, 36);
    let caja20 = v20[35].caja_acumulada;
    println!("  sensibilidad a 36 meses: tarifa +20 % → caja {} ({} %)", miles(caja20), format!("{:+.1}", (caja20 / caja36 - 1.0) * 100.0));
    println!("  aviso: la tarifa es un SUPUESTO, no una medición; el resultado es su aritmética.");
    if let Some(ruta) = salida_json {
        let doc = Json::Arr(vec![
            resumen_json(12, &v, "base"),
            resumen_json(24, &v, "base"),
            resumen_json(36, &v, "base"),
            resumen_json(36, &v20, "tarifa +20 %"),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Parametros {
        Parametros { canciones_por_mes: 4, tarifa: 1000.0, permanencia: 0, coste_por_cancion: 0.0, costes_fijos: 0.0 }
    }

    fn aprox(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "{a} != {b}");
    }

    #[test]
    fn reproduce_las_cifras_del_documento() {
        let v = proyeccion(&params(), 36);
        aprox(v[11].ingreso, 48_000.0);
        aprox(v[11].caja_acumulada, 312_000.0);
        aprox(v[23].caja_acumulada, 1_200_000.0);
        aprox(v[35].ingreso, 144_000.0);
        aprox(v[35].caja_acumulada, 2_664_000.0);
    }

    #[test]
    fn con_permanencia_el_ingreso_se_estabiliza() {
        let mut p = params();
        p.permanencia = 12;
        let v = proyeccion(&p, 24);
        // decaimiento lineal: 12 cohortes con factores 1/12..1 → 4 × 6,5 = 26 activas
        aprox(v[11].canciones_activas, 26.0);
        aprox(v[23].canciones_activas, 26.0); // régimen estable, no 96
        aprox(v[23].ingreso, 26_000.0);
    }

    #[test]
    fn los_costes_se_restan() {
        let mut p = params();
        p.coste_por_cancion = 100.0;
        p.costes_fijos = 1_000.0;
        let v = proyeccion(&p, 12);
        // 12 meses × (400 de licencia + 1.000 fijos) = 16.800
        aprox(v[11].caja_acumulada, 312_000.0 - 16_800.0);
    }

    #[test]
    fn la_sensibilidad_de_la_tarifa_es_lineal() {
        let base = proyeccion(&params(), 36)[35].caja_acumulada;
        let mut p = params();
        p.tarifa *= 1.2;
        let mas = proyeccion(&p, 36)[35].caja_acumulada;
        aprox(mas, base * 1.2);
    }

    #[test]
    fn el_formato_de_miles_es_el_del_taller() {
        assert_eq!(miles(0.0), "0");
        assert_eq!(miles(999.0), "999");
        assert_eq!(miles(1_000.0), "1.000");
        assert_eq!(miles(2_664_000.0), "2.664.000");
        assert_eq!(miles(-1_500.0), "-1.500");
    }
}

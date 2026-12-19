//! rango.rs · valida números contra rangos declarados (útil para configuraciones).
//!
//! Qué hace : lee una especificación de rangos (`edad=0..120, pct=0..100`) y valores
//!            (por CLI `clave=valor` o de un JSON), y dice qué claves se salen del rango,
//!            cuáles faltan y cuáles no son números. Sale 1 si hay algún fallo.
//! Qué no hace: no valida tipos que no sean números ni reescribe la configuración.
//! Uso: rango --espec "edad=0..120,pct=0..100" [DATOS.json] [edad=30 pct=99]

mod comun;

use comun::Json;
use std::collections::BTreeMap;
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Rango {
    pub clave: String,
    pub min: f64,
    pub max: f64,
}

pub fn parsea_espec(spec: &str) -> Result<Vec<Rango>, String> {
    let mut salida = Vec::new();
    for trozo in spec.split(',') {
        let trozo = trozo.trim();
        if trozo.is_empty() {
            continue;
        }
        let (clave, rango) = trozo.split_once('=').ok_or_else(|| format!("falta «=» en «{trozo}»"))?;
        let (min, max) = rango.split_once("..").ok_or_else(|| format!("falta «..» en «{trozo}»"))?;
        let min: f64 = min.trim().parse().map_err(|_| format!("mínimo no numérico en «{trozo}»"))?;
        let max: f64 = max.trim().parse().map_err(|_| format!("máximo no numérico en «{trozo}»"))?;
        if min > max {
            return Err(format!("rango invertido en «{trozo}»"));
        }
        salida.push(Rango { clave: clave.trim().to_string(), min, max });
    }
    Ok(salida)
}

fn a_texto(v: &Json) -> String {
    match v {
        Json::Str(s) => s.clone(),
        Json::Num(n) => n.clone(),
        Json::Bool(b) => b.to_string(),
        Json::Null => String::new(),
        otro => otro.to_pretty(),
    }
}

/// (fallos, avisos). Cada fallo: «clave: motivo».
pub fn valida(valores: &BTreeMap<String, String>, rangos: &[Rango]) -> (Vec<String>, Vec<String>) {
    let mut fallos = Vec::new();
    let mut avisos = Vec::new();
    for r in rangos {
        match valores.get(&r.clave) {
            None => fallos.push(format!("{}: falta (rango {}..{})", r.clave, r.min, r.max)),
            Some(v) => match v.trim().parse::<f64>() {
                Ok(n) if n >= r.min && n <= r.max => avisos.push(format!("{}: {n} dentro de {}..{}", r.clave, r.min, r.max)),
                Ok(n) => fallos.push(format!("{}: {n} fuera del rango {}..{}", r.clave, r.min, r.max)),
                Err(_) => fallos.push(format!("{}: «{v}» no es un número", r.clave)),
            },
        }
    }
    for k in valores.keys() {
        if !rangos.iter().any(|r| &r.clave == k) {
            avisos.push(format!("{k}: sin rango declarado"));
        }
    }
    (fallos, avisos)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut spec: Option<String> = None;
    let mut json: Option<String> = None;
    let mut pares: Vec<String> = Vec::new();
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--espec" => spec = argv.next(),
            "--json" => json = argv.next(),
            otro => pares.push(otro.to_string()),
        }
    }
    let Some(spec) = spec else {
        println!("uso: rango --espec \"edad=0..120,pct=0..100\" [DATOS.json] [edad=30 pct=99]");
        return ExitCode::from(2);
    };
    let rangos = match parsea_espec(&spec) {
        Ok(r) => r,
        Err(e) => {
            println!("espec inválida: {e}");
            return ExitCode::from(2);
        }
    };
    let mut valores: BTreeMap<String, String> = BTreeMap::new();
    if let Some(j) = &json {
        match std::fs::read_to_string(j).ok().and_then(|t| Json::parse(&t)) {
            Some(Json::Obj(o)) => {
                for (k, v) in o {
                    valores.insert(k, a_texto(&v));
                }
            }
            _ => {
                println!("{j}: no es un objeto JSON");
                return ExitCode::from(2);
            }
        }
    }
    for p in &pares {
        match p.split_once('=') {
            Some((k, v)) => {
                valores.insert(k.to_string(), v.to_string());
            }
            None => {
                println!("valor inválido (usa clave=valor): {p}");
                return ExitCode::from(2);
            }
        }
    }
    let (fallos, avisos) = valida(&valores, &rangos);
    for a in &avisos {
        println!("  ok    {a}");
    }
    for f in &fallos {
        println!("  FALLO {f}");
    }
    println!("  {} clave(s) · {} fallo(s) · {} aviso(s)", valores.len(), fallos.len(), avisos.len());
    ExitCode::from(if fallos.is_empty() { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valores(pares: &[(&str, &str)]) -> BTreeMap<String, String> {
        pares.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn la_espec_se_parsea() {
        let r = parsea_espec("edad=0..120, pct=0..100").unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].clave, "edad");
        assert_eq!((r[0].min, r[0].max), (0.0, 120.0));
    }

    #[test]
    fn la_espec_invalida_se_rechaza() {
        assert!(parsea_espec("edad").is_err());
        assert!(parsea_espec("edad=0-10").is_err());
        assert!(parsea_espec("edad=a..10").is_err());
        assert!(parsea_espec("edad=10..0").is_err(), "rango invertido");
    }

    #[test]
    fn lo_que_esta_dentro_no_falla() {
        let r = parsea_espec("edad=0..120").unwrap();
        let (fallos, _) = valida(&valores(&[("edad", "30")]), &r);
        assert!(fallos.is_empty(), "{fallos:?}");
    }

    #[test]
    fn lo_que_se_sale_se_declara_con_su_rango() {
        let r = parsea_espec("pct=0..100").unwrap();
        let (fallos, _) = valida(&valores(&[("pct", "101")]), &r);
        assert_eq!(fallos.len(), 1);
        assert!(fallos[0].contains("fuera del rango 0..100"), "{fallos:?}");
    }

    #[test]
    fn faltantes_y_no_numericos() {
        let r = parsea_espec("a=0..10,b=0..10").unwrap();
        let (fallos, _) = valida(&valores(&[("a", "hola")]), &r);
        assert_eq!(fallos.len(), 2, "{fallos:?}");
        assert!(fallos.iter().any(|f| f.contains("no es un número")));
        assert!(fallos.iter().any(|f| f.starts_with("b: falta")));
    }

    #[test]
    fn las_claves_sin_rango_se_avisan() {
        let r = parsea_espec("a=0..10").unwrap();
        let (_, avisos) = valida(&valores(&[("a", "5"), ("z", "1")]), &r);
        assert!(avisos.iter().any(|x| x.contains("z: sin rango")), "{avisos:?}");
    }
}

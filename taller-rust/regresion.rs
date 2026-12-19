//! regresion.rs · compara dos informes de ejecución y dice qué empeoró.
//!
//! Qué hace : lee el informe JSON de una pasada anterior (base) y el de la actual, tarea
//!            por tarea, y clasifica: REGRESIÓN (empeoró), MEJORA, NUEVA o DESAPARECIDA.
//!            Cuenta además los tiempos (ms) de cada tarea para ver desvíos.
//! Qué no hace: no ejecuta las pruebas (eso es de `orquestar`); solo compara sus informes.
//! Uso: regresion BASE.json ACTUAL.json [--json SALIDA.json]
//!      Sale 1 si hay al menos una regresión.

mod comun;

use comun::Json;
use std::collections::BTreeMap;
use std::process::ExitCode;

/// Cuánto pesa cada estado: mayor = peor.
pub fn rango(estado: &str) -> i64 {
    match estado {
        "OK" => 0,
        "PEND" => 1,
        "OMITIDA" => 2,
        "FALLÓ" => 3,
        _ => 4,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cambio {
    pub tarea: String,
    pub antes: String,
    pub ahora: String,
    pub ms_antes: i64,
    pub ms_ahora: i64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Comparacion {
    pub regresiones: Vec<Cambio>,
    pub mejoras: Vec<Cambio>,
    pub nuevas: Vec<String>,
    pub desaparecidas: Vec<String>,
}

fn tareas_de(v: &Json) -> BTreeMap<String, (String, i64)> {
    let mut m = BTreeMap::new();
    if let Some(Json::Obj(pares)) = v.get("tareas") {
        for (k, t) in pares {
            let estado = t.get("estado").and_then(Json::as_str).unwrap_or("PEND").to_string();
            let ms = t.get("ms").and_then(Json::as_i64).unwrap_or(0);
            m.insert(k.clone(), (estado, ms));
        }
    }
    m
}

pub fn comparar(base: &Json, actual: &Json) -> Comparacion {
    let b = tareas_de(base);
    let a = tareas_de(actual);
    let mut c = Comparacion::default();
    for (k, (estado_a, ms_a)) in &a {
        match b.get(k) {
            None => c.nuevas.push(k.clone()),
            Some((estado_b, ms_b)) => {
                let cambio = Cambio {
                    tarea: k.clone(),
                    antes: estado_b.clone(),
                    ahora: estado_a.clone(),
                    ms_antes: *ms_b,
                    ms_ahora: *ms_a,
                };
                if rango(estado_a) > rango(estado_b) {
                    c.regresiones.push(cambio);
                } else if rango(estado_a) < rango(estado_b) {
                    c.mejoras.push(cambio);
                }
            }
        }
    }
    for k in b.keys() {
        if !a.contains_key(k) {
            c.desaparecidas.push(k.clone());
        }
    }
    c
}

impl Comparacion {
    pub fn a_json(&self) -> Json {
        let cambio = |c: &Cambio| {
            Json::obj(vec![
                ("tarea", Json::str(c.tarea.clone())),
                ("antes", Json::str(c.antes.clone())),
                ("ahora", Json::str(c.ahora.clone())),
                ("ms_antes", Json::int(c.ms_antes)),
                ("ms_ahora", Json::int(c.ms_ahora)),
            ])
        };
        Json::obj(vec![
            ("regresiones", Json::Arr(self.regresiones.iter().map(cambio).collect())),
            ("mejoras", Json::Arr(self.mejoras.iter().map(cambio).collect())),
            ("nuevas", Json::Arr(self.nuevas.iter().cloned().map(Json::str).collect())),
            ("desaparecidas", Json::Arr(self.desaparecidas.iter().cloned().map(Json::str).collect())),
        ])
    }
}

fn leer(ruta: &str) -> Result<Json, String> {
    let t = std::fs::read_to_string(ruta).map_err(|e| format!("{ruta}: {e}"))?;
    Json::parse(&t).ok_or_else(|| format!("{ruta}: no es JSON válido"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let con_json = args.iter().position(|a| a == "--json");
    let rutas: Vec<String> = args.iter().filter(|a| !a.starts_with("--")).cloned().collect();
    if rutas.len() < 2 {
        println!("uso: regresion BASE.json ACTUAL.json [--json SALIDA.json]");
        return ExitCode::from(2);
    }
    let (base, actual) = match (leer(&rutas[0]), leer(&rutas[1])) {
        (Ok(b), Ok(a)) => (b, a),
        (Err(e), _) | (_, Err(e)) => {
            println!("{e}");
            return ExitCode::from(2);
        }
    };
    let c = comparar(&base, &actual);
    println!("  regresiones: {} · mejoras: {} · nuevas: {} · desaparecidas: {}", c.regresiones.len(), c.mejoras.len(), c.nuevas.len(), c.desaparecidas.len());
    for x in &c.regresiones {
        println!("  ✗ {} : {} → {} ({} → {} ms)", x.tarea, x.antes, x.ahora, x.ms_antes, x.ms_ahora);
    }
    for x in &c.mejoras {
        println!("  ✓ {} : {} → {} ({} → {} ms)", x.tarea, x.antes, x.ahora, x.ms_antes, x.ms_ahora);
    }
    for n in &c.nuevas {
        println!("  + nueva: {n}");
    }
    for n in &c.desaparecidas {
        println!("  - desaparecida: {n}");
    }
    if let Some(i) = con_json {
        if let Some(ruta) = args.get(i + 1) {
            if let Err(e) = std::fs::write(ruta, c.a_json().to_pretty()) {
                eprintln!("no se pudo escribir {ruta}: {e}");
                return ExitCode::from(2);
            }
            println!("  JSON: {ruta}");
        }
    }
    ExitCode::from(if c.regresiones.is_empty() { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn informe(tareas: &[(&str, &str, i64)]) -> Json {
        Json::obj(vec![(
            "tareas",
            Json::Obj(
                tareas
                    .iter()
                    .map(|(n, e, ms)| (n.to_string(), Json::obj(vec![("estado", Json::str(*e)), ("ms", Json::int(*ms))])))
                    .collect(),
            ),
        )])
    }

    #[test]
    fn detecta_regresiones_y_mejoras() {
        let base = informe(&[("raiz", "OK", 100), ("cargo", "FALLÓ", 20), ("pylint", "OK", 5)]);
        let actual = informe(&[("raiz", "FALLÓ", 300), ("cargo", "OK", 10), ("pylint", "OK", 5)]);
        let c = comparar(&base, &actual);
        assert_eq!(c.regresiones.len(), 1);
        assert_eq!(c.regresiones[0].tarea, "raiz");
        assert_eq!(c.regresiones[0].antes, "OK");
        assert_eq!(c.regresiones[0].ahora, "FALLÓ");
        assert_eq!(c.regresiones[0].ms_ahora, 300);
        assert_eq!(c.mejoras.len(), 1);
        assert_eq!(c.mejoras[0].tarea, "cargo");
    }

    #[test]
    fn detecta_nuevas_y_desaparecidas() {
        let base = informe(&[("a", "OK", 1)]);
        let actual = informe(&[("b", "OK", 1)]);
        let c = comparar(&base, &actual);
        assert_eq!(c.nuevas, vec!["b"]);
        assert_eq!(c.desaparecidas, vec!["a"]);
    }

    #[test]
    fn dos_informes_iguales_no_cambian_nada() {
        let i = informe(&[("a", "OK", 1), ("b", "FALLÓ", 2)]);
        let c = comparar(&i, &i);
        assert!(c.regresiones.is_empty() && c.mejoras.is_empty() && c.nuevas.is_empty() && c.desaparecidas.is_empty());
    }

    #[test]
    fn omitida_es_peor_que_ok_y_mejor_que_fallo() {
        assert!(rango("FALLÓ") > rango("OMITIDA"));
        assert!(rango("OMITIDA") > rango("PEND"));
        assert!(rango("PEND") > rango("OK"));
        let c = comparar(&informe(&[("t", "PEND", 0)]), &informe(&[("t", "OMITIDA", 0)]));
        assert_eq!(c.regresiones.len(), 1);
    }

    #[test]
    fn los_campos_que_faltan_se_toleran() {
        let base = Json::parse(r#"{"tareas": {"a": {}}}"#).unwrap();
        let actual = Json::parse(r#"{"tareas": {"a": {"estado": "OK"}}}"#).unwrap();
        let c = comparar(&base, &actual);
        assert_eq!(c.mejoras.len(), 1, "PEND por defecto → OK es mejora");
    }
}

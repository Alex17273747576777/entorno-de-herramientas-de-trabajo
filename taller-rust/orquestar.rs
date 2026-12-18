//! orquestar.rs · motor de ejecución de procesos con dependencias, paralelismo y métricas.
//!
//! Qué hace : lee un plan JSON de tareas (nombre, comando, de qué depende, reintentos),
//!            valida el grafo (nombres únicos, dependencias existentes, sin ciclos),
//!            ejecuta en paralelo hasta N tareas listas a la vez, reintenta las que
//!            fallen y produce un informe con estado, intentos y milisegundos de cada una.
//!            Un fallo definitivo marca como OMITIDAS las tareas que dependían de ella.
//! Qué no hace: no adivina prioridades ni reescribe comandos; ejecuta lo que el plan dice
//!            y mide. No lanza tareas dependientes antes de que su dependencia acabe bien.
//!
//! Formato del plan:
//!   {"tareas": [
//!     {"nombre": "compilar", "comando": "rustc -O x.rs -o x"},
//!     {"nombre": "probar", "comando": "./x --test", "depende": ["compilar"], "reintentos": 1}
//!   ]}
//!
//! Uso: orquestar PLAN.json [--trabajadores N] [--json INFORME.json]

mod comun;

use comun::Json;
use std::collections::BTreeMap;
use std::process::{Command, ExitCode};
use std::time::Instant;

#[derive(Debug, Clone, PartialEq)]
pub struct Tarea {
    pub nombre: String,
    pub comando: String,
    pub depende: Vec<String>,
    pub reintentos: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Estado {
    Pendiente,
    Hecho,
    Fallido,
    Omitido,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub estado: Estado,
    pub intentos: usize,
    pub ms: u128,
}

/// Comprueba nombres únicos, dependencias existentes y ausencia de ciclos.
pub fn validar(tareas: &[Tarea]) -> Result<(), String> {
    let mut nombres = BTreeMap::new();
    for t in tareas {
        if nombres.insert(t.nombre.clone(), ()).is_some() {
            return Err(format!("nombre repetido: {}", t.nombre));
        }
    }
    for t in tareas {
        for d in &t.depende {
            if !nombres.contains_key(d) {
                return Err(format!("{} depende de {} que no existe", t.nombre, d));
            }
        }
    }
    // Kahn: si sobran nodos, hay ciclo
    let mut grados: BTreeMap<&str, usize> = tareas.iter().map(|t| (t.nombre.as_str(), t.depende.len())).collect();
    let mut listos: Vec<&str> = grados.iter().filter(|(_, g)| **g == 0).map(|(n, _)| *n).collect();
    let mut vistos = 0;
    while let Some(n) = listos.pop() {
        vistos += 1;
        for t in tareas {
            if t.depende.iter().any(|d| d == n) {
                let g = grados.get_mut(t.nombre.as_str()).unwrap();
                *g -= 1;
                if *g == 0 {
                    listos.push(t.nombre.as_str());
                }
            }
        }
    }
    if vistos != tareas.len() {
        return Err("hay un ciclo en las dependencias".into());
    }
    Ok(())
}

/// Planificador secuencial y determinista (el paralelismo real vive en `main`).
/// `runner` devuelve (éxito, milisegundos). Sirve para probar el orden, los reintentos
/// y la propagación de fallos sin depender del reloj ni del sistema.
pub fn ejecutar<F>(tareas: &[Tarea], runner: &F) -> BTreeMap<String, Resultado>
where
    F: Fn(&Tarea) -> (bool, u128),
{
    let mut est: BTreeMap<String, Resultado> = tareas
        .iter()
        .map(|t| (t.nombre.clone(), Resultado { estado: Estado::Pendiente, intentos: 0, ms: 0 }))
        .collect();
    loop {
        let mut avanzo = false;
        for t in tareas {
            if est[&t.nombre].estado != Estado::Pendiente {
                continue;
            }
            let deps: Vec<Estado> = t.depende.iter().map(|d| est[d].estado).collect();
            if deps.iter().any(|e| *e == Estado::Fallido || *e == Estado::Omitido) {
                est.get_mut(&t.nombre).unwrap().estado = Estado::Omitido;
                avanzo = true;
                continue;
            }
            if !deps.iter().all(|e| *e == Estado::Hecho) {
                continue;
            }
            let (ok, ms) = runner(t);
            let r = est.get_mut(&t.nombre).unwrap();
            r.intentos += 1;
            r.ms += ms;
            if ok {
                r.estado = Estado::Hecho;
            } else if r.intentos > t.reintentos {
                r.estado = Estado::Fallido;
            }
            avanzo = true;
        }
        if !avanzo || est.values().all(|r| r.estado != Estado::Pendiente) {
            break;
        }
    }
    est
}

fn leer_plan(texto: &str) -> Result<Vec<Tarea>, String> {
    let doc = Json::parse(texto).ok_or("el plan no es JSON válido")?;
    let Some(Json::Arr(lista)) = doc.get("tareas") else {
        return Err("el plan necesita «tareas»: una lista".into());
    };
    let mut tareas = Vec::new();
    for t in lista {
        let nombre = t.get("nombre").and_then(Json::as_str).ok_or("tarea sin «nombre»")?.to_string();
        let comando = t.get("comando").and_then(Json::as_str).ok_or("tarea sin «comando»")?.to_string();
        let depende = match t.get("depende") {
            Some(Json::Arr(v)) => v.iter().filter_map(Json::as_str).map(str::to_string).collect(),
            _ => Vec::new(),
        };
        let reintentos = t.get("reintentos").and_then(Json::as_i64).unwrap_or(0).max(0) as usize;
        tareas.push(Tarea { nombre, comando, depende, reintentos });
    }
    Ok(tareas)
}

fn corre(t: &Tarea) -> (bool, u128) {
    let inicio = Instant::now();
    let ok = Command::new("sh").arg("-c").arg(&t.comando).status().map(|s| s.success()).unwrap_or(false);
    (ok, inicio.elapsed().as_millis())
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut plan = None;
    let mut trabajadores = 4usize;
    let mut salida_json: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--trabajadores" => trabajadores = argv.next().and_then(|v| v.parse().ok()).unwrap_or(4).max(1),
            "--json" => salida_json = Some(argv.next().unwrap_or_else(|| "orquestar-informe.json".into())),
            otro => plan = Some(otro.to_string()),
        }
    }
    let Some(ruta) = plan else {
        println!("uso: orquestar PLAN.json [--trabajadores N] [--json INFORME.json]");
        return ExitCode::from(2);
    };
    let Ok(texto) = std::fs::read_to_string(&ruta) else {
        println!("no existe: {ruta}");
        return ExitCode::from(2);
    };
    let tareas = match leer_plan(&texto) {
        Ok(t) => t,
        Err(e) => {
            println!("plan inválido: {e}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = validar(&tareas) {
        println!("plan inválido: {e}");
        return ExitCode::from(2);
    }
    let mut resultados: BTreeMap<String, Resultado> = tareas
        .iter()
        .map(|t| (t.nombre.clone(), Resultado { estado: Estado::Pendiente, intentos: 0, ms: 0 }))
        .collect();
    let reintentos_de = |n: &str| tareas.iter().find(|t| t.nombre == n).map(|t| t.reintentos).unwrap_or(0);
    loop {
        // 1) propagar omisiones desde los fallos (en cascada)
        let mut cambio = true;
        while cambio {
            cambio = false;
            for t in &tareas {
                if resultados[&t.nombre].estado != Estado::Pendiente {
                    continue;
                }
                if t.depende.iter().any(|d| matches!(resultados[d].estado, Estado::Fallido | Estado::Omitido)) {
                    resultados.get_mut(&t.nombre).unwrap().estado = Estado::Omitido;
                    cambio = true;
                }
            }
        }
        // 2) lote de tareas listas, como máximo «trabajadores» a la vez
        let lote: Vec<Tarea> = tareas
            .iter()
            .filter(|t| resultados[&t.nombre].estado == Estado::Pendiente)
            .filter(|t| t.depende.iter().all(|d| resultados[d].estado == Estado::Hecho))
            .take(trabajadores)
            .cloned()
            .collect();
        if lote.is_empty() {
            break;
        }
        // 3) ejecutar el lote en paralelo y recoger sus métricas
        let mut hilos = Vec::new();
        for t in lote {
            hilos.push(std::thread::spawn(move || {
                let (ok, ms) = corre(&t);
                (t.nombre, ok, ms)
            }));
        }
        for h in hilos {
            if let Ok((nombre, ok, ms)) = h.join() {
                let r = resultados.get_mut(&nombre).unwrap();
                r.intentos += 1;
                r.ms += ms;
                if ok {
                    r.estado = Estado::Hecho;
                } else if r.intentos > reintentos_de(&nombre) {
                    r.estado = Estado::Fallido;
                }
            }
        }
    }

    println!("\n  {:<28} {:<8} {:>4} {:>8}", "tarea", "estado", "inte", "ms");
    for (nombre, r) in &resultados {
        println!(
            "  {nombre:<28} {:<8} {:>4} {:>8}",
            match r.estado { Estado::Hecho => "OK", Estado::Fallido => "FALLÓ", Estado::Omitido => "OMITIDA", Estado::Pendiente => "PEND" },
            r.intentos,
            r.ms
        );
    }
    let fallos = resultados.values().filter(|r| r.estado == Estado::Fallido).count();
    let omitidas = resultados.values().filter(|r| r.estado == Estado::Omitido).count();
    let total_ms: u128 = resultados.values().map(|r| r.ms).sum();
    println!("  {} tarea(s) · {fallos} fallo(s) · {omitidas} omitida(s) · {total_ms} ms sumados", resultados.len());

    if let Some(ruta) = salida_json {
        let informe = Json::obj(vec![
            ("trabajadores", Json::int(trabajadores as i64)),
            (
                "tareas",
                Json::Obj(
                    resultados
                        .iter()
                        .map(|(k, r)| {
                            (
                                k.clone(),
                                Json::obj(vec![
                                    ("estado", Json::str(match r.estado { Estado::Hecho => "OK", Estado::Fallido => "FALLÓ", Estado::Omitido => "OMITIDA", Estado::Pendiente => "PEND" })),
                                    ("intentos", Json::int(r.intentos as i64)),
                                    ("ms", Json::int(r.ms as i64)),
                                ]),
                            )
                        })
                        .collect(),
                ),
            ),
        ]);
        if std::fs::write(&ruta, informe.to_pretty()).is_ok() {
            println!("  informe: {ruta}");
        }
    }
    ExitCode::from(if fallos > 0 { 1 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(nombre: &str, comando: &str, depende: &[&str], reintentos: usize) -> Tarea {
        Tarea {
            nombre: nombre.into(),
            comando: comando.into(),
            depende: depende.iter().map(|d| d.to_string()).collect(),
            reintentos,
        }
    }

    fn plan_de(nombres: &[&str]) -> Vec<Tarea> {
        nombres.iter().map(|n| t(n, "true", &[], 0)).collect()
    }

    #[test]
    fn un_plan_simple_es_valido() {
        assert!(validar(&plan_de(&["a", "b"])).is_ok());
    }

    #[test]
    fn un_ciclo_se_rechaza() {
        let p = vec![t("a", "true", &["b"], 0), t("b", "true", &["a"], 0)];
        assert!(validar(&p).unwrap_err().contains("ciclo"));
    }

    #[test]
    fn una_dependencia_inexistente_se_rechaza() {
        let p = vec![t("a", "true", &["fantasma"], 0)];
        assert!(validar(&p).unwrap_err().contains("no existe"));
    }

    #[test]
    fn un_nombre_repetido_se_rechaza() {
        let p = vec![t("a", "true", &[], 0), t("a", "false", &[], 0)];
        assert!(validar(&p).unwrap_err().contains("repetido"));
    }

    #[test]
    fn el_orden_respeta_las_dependencias() {
        let p = vec![t("c", "true", &["b"], 0), t("b", "true", &["a"], 0), t("a", "true", &[], 0)];
        let ejecutadas = std::cell::RefCell::new(Vec::new());
        let r = ejecutar(&p, &|x: &Tarea| {
            ejecutadas.borrow_mut().push(x.nombre.clone());
            (true, 1)
        });
        assert_eq!(*ejecutadas.borrow(), vec!["a", "b", "c"]);
        assert!(r.values().all(|x| x.estado == Estado::Hecho));
    }

    #[test]
    fn un_fallo_propaga_omision() {
        let p = vec![t("a", "false", &[], 0), t("b", "true", &["a"], 0), t("c", "true", &[], 0)];
        let r = ejecutar(&p, &|x: &Tarea| (x.comando == "true", 1));
        assert_eq!(r["a"].estado, Estado::Fallido);
        assert_eq!(r["b"].estado, Estado::Omitido);
        assert_eq!(r["c"].estado, Estado::Hecho);
    }

    #[test]
    fn los_reintentos_se_cuentan() {
        let p = vec![t("a", "false", &[], 2)];
        let veces = std::cell::Cell::new(0);
        let r = ejecutar(&p, &|_: &Tarea| {
            veces.set(veces.get() + 1);
            (veces.get() >= 3, 1)
        });
        assert_eq!(r["a"].estado, Estado::Hecho);
        assert_eq!(r["a"].intentos, 3);
    }

    #[test]
    fn el_plan_json_se_lee() {
        let plan = r#"{"tareas": [
            {"nombre": "compilar", "comando": "rustc x.rs"},
            {"nombre": "probar", "comando": "./x", "depende": ["compilar"], "reintentos": 1}
        ]}"#;
        let t = leer_plan(plan).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!(t[1].depende, vec!["compilar"]);
        assert_eq!(t[1].reintentos, 1);
    }

    #[test]
    fn un_plan_sin_tareas_es_invalido() {
        assert!(leer_plan("{}").is_err());
        assert!(leer_plan("no json").is_err());
        assert!(leer_plan(r#"{"tareas": [{"comando": "x"}]}"#).is_err());
    }
}

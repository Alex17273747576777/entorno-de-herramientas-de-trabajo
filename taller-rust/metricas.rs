//! metricas.rs · el informe de métricas del taller, generado y no recordado.
//!
//! Qué hace : recorre el taller y mide lo que de verdad hay: herramientas Rust por proyecto,
//!            pruebas declaradas (`#[test]`), líneas de Rust y de Python restante, y con
//!            --ejecutar corre las suites reales (raíz y Cargo) y agrega sus resultados
//!            (suites, pasadas, fallidas). Escribe la foto en JSON si se pide.
//! Qué no hace: no inventa cifras «de memoria» ni arregla nada; mide y declara.
//! Uso: metricas [--raiz RUTA] [--ejecutar] [--json SALIDA.json]

mod comun;

use comun::{corre, recorrer, Json};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Entrada {
    pub ruta: String,
    pub lineas: usize,
    pub pruebas: usize,
    pub proyecto: &'static str, // «raiz» o «cargo»
}

fn es_rs(p: &Path) -> bool {
    p.extension().map(|e| e == "rs").unwrap_or(false)
}

fn es_py(p: &Path) -> bool {
    p.extension().map(|e| e == "py").unwrap_or(false)
}

/// Cuenta líneas y `#[test]` declarados en un fuente.
pub fn mide_fuente(texto: &str) -> (usize, usize) {
    let lineas = texto.lines().count();
    let pruebas = texto.lines().filter(|l| l.trim().starts_with("#[test]")).count();
    (lineas, pruebas)
}

fn recorre_rs(dir: &Path, proyecto: &'static str, saltar: &dyn Fn(&Path) -> bool, salida: &mut Vec<Entrada>) {
    for p in recorrer(dir, saltar) {
        if !p.is_file() || !es_rs(&p) {
            continue;
        }
        if let Ok(t) = std::fs::read_to_string(&p) {
            let (lineas, pruebas) = mide_fuente(&t);
            salida.push(Entrada {
                ruta: p.display().to_string(),
                lineas,
                pruebas,
                proyecto,
            });
        }
    }
}

pub fn inventario(raiz: &Path) -> Vec<Entrada> {
    let mut salida = Vec::new();
    let taller = raiz.join("taller-rust");
    // la primera pasada no entra en taller-cargo: se cuenta aparte, sin duplicar
    recorre_rs(&taller, "raiz", &|p: &Path| p.file_name().map(|n| n == "target" || n == "taller-cargo" || n == "red-async").unwrap_or(false), &mut salida);
    recorre_rs(&taller.join("taller-cargo"), "cargo", &|p: &Path| p.file_name().map(|n| n == "target").unwrap_or(false), &mut salida);
    recorre_rs(&taller.join("red-async"), "cargo", &|p: &Path| p.file_name().map(|n| n == "target").unwrap_or(false), &mut salida);
    salida.sort_by(|a, b| a.ruta.cmp(&b.ruta));
    salida
}

pub fn inventario_python(raiz: &Path) -> usize {
    recorrer(raiz, &|p: &Path| p.file_name().map(|n| n == ".git" || n == "target").unwrap_or(false))
        .iter()
        .filter(|p| p.is_file() && es_py(p))
        .count()
}

/// (suites, pasadas, fallidas) a partir de las líneas «test result: ok. N passed; M failed».
pub fn resume_salida(texto: &str) -> (usize, usize, usize) {
    let (mut suites, mut pasadas, mut fallidas) = (0, 0, 0);
    for linea in texto.lines() {
        if !linea.contains("test result:") {
            continue;
        }
        suites += 1;
        let palabras: Vec<&str> = linea.split_whitespace().collect();
        for par in palabras.windows(2) {
            if par[1].starts_with("passed") {
                pasadas += par[0].parse().unwrap_or(0);
            } else if par[1].starts_with("failed") {
                fallidas += par[0].parse().unwrap_or(0);
            }
        }
    }
    (suites, pasadas, fallidas)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut raiz = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut ejecutar = false;
    let mut salida_json: Option<String> = None;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--raiz" => raiz = PathBuf::from(argv.next().unwrap_or_default()),
            "--ejecutar" => ejecutar = true,
            "--json" => salida_json = argv.next(),
            _ => {}
        }
    }
    let hoy = corre("date", &["+%F"]).1.first().cloned().unwrap_or_else(|| "?".into());
    let entradas = inventario(&raiz);
    let (mut raiz_n, mut cargo_n, mut raiz_p, mut cargo_p, mut lineas_r, mut lineas_c) = (0, 0, 0, 0, 0, 0);
    for e in &entradas {
        let es_biblioteca = e.ruta.ends_with("comun.rs") || e.ruta.ends_with("lib.rs");
        if e.proyecto == "raiz" {
            if !es_biblioteca {
                raiz_n += 1;
            }
            raiz_p += e.pruebas;
            lineas_r += e.lineas;
        } else {
            if !es_biblioteca {
                cargo_n += 1;
            }
            cargo_p += e.pruebas;
            lineas_c += e.lineas;
        }
    }
    let python = inventario_python(&raiz);

    println!("  MÉTRICAS DEL TALLER · {hoy}");
    println!("  herramientas Rust : {raiz_n} raíz + {cargo_n} cargo = {}", raiz_n + cargo_n);
    println!("  pruebas declaradas: {} ({raiz_p} raíz + {cargo_p} cargo)", raiz_p + cargo_p);
    println!("  líneas Rust       : {} ({} raíz + {} cargo)", lineas_r + lineas_c, lineas_r, lineas_c);
    println!("  ficheros Python   : {python} (restantes en el árbol)");

    let (mut suites, mut pasadas, mut fallidas) = (0usize, 0usize, 0usize);
    if ejecutar {
        println!("\n  ejecutando las suites reales…");
        let (_, salida) = corre("make", &["-C", &raiz.join("taller-rust").display().to_string(), "pruebas"]);
        let (s, p, f) = resume_salida(&salida.join("\n"));
        suites += s;
        pasadas += p;
        fallidas += f;
        let cargo_dir = raiz.join("taller-rust/taller-cargo");
        let (_, salida) = corre("cargo", &["test", "--locked", "--manifest-path", &cargo_dir.join("Cargo.toml").display().to_string()]);
        let (s, p, f) = resume_salida(&salida.join("\n"));
        suites += s;
        pasadas += p;
        fallidas += f;
        println!("  suites ejecutadas : {suites} · pasadas: {pasadas} · fallidas: {fallidas}");
    }

    if let Some(ruta) = salida_json {
        let doc = Json::obj(vec![
            ("fecha", Json::str(hoy)),
            ("herramientas_raiz", Json::int(raiz_n as i64)),
            ("herramientas_cargo", Json::int(cargo_n as i64)),
            ("pruebas_declaradas_raiz", Json::int(raiz_p as i64)),
            ("pruebas_declaradas_cargo", Json::int(cargo_p as i64)),
            ("lineas_raiz", Json::int(lineas_r as i64)),
            ("lineas_cargo", Json::int(lineas_c as i64)),
            ("ficheros_python", Json::int(python as i64)),
            ("suites_ejecutadas", Json::int(suites as i64)),
            ("pruebas_pasadas", Json::int(pasadas as i64)),
            ("pruebas_fallidas", Json::int(fallidas as i64)),
        ]);
        match std::fs::write(&ruta, doc.to_pretty()) {
            Ok(_) => println!("  JSON: {ruta}"),
            Err(e) => {
                eprintln!("no se pudo escribir {ruta}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    ExitCode::from(if fallidas > 0 { 1 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mide_lineas_y_pruebas_de_un_fuente() {
        let t = "fn a() {}\n\n#[test]\nfn t1() {}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t2() {}\n}\n";
        let (lineas, pruebas) = mide_fuente(t);
        assert_eq!(lineas, 10);
        assert_eq!(pruebas, 2);
    }

    #[test]
    fn el_inventario_encuentra_lo_real() {
        let base = std::env::temp_dir().join(format!("metricas-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("taller-rust/taller-cargo/src/bin")).unwrap();
        std::fs::write(base.join("taller-rust/a.rs"), "#[test]\nfn t() {}\n").unwrap();
        std::fs::write(base.join("taller-rust/taller-cargo/src/bin/b.rs"), "fn main() {}\n").unwrap();
        std::fs::write(base.join("taller-rust/taller-cargo/src/nota.md"), "# no").unwrap();
        let e = inventario(&base);
        assert_eq!(e.len(), 2, "{e:?}");
        assert!(e.iter().any(|x| x.proyecto == "raiz" && x.pruebas == 1));
        assert!(e.iter().any(|x| x.proyecto == "cargo" && x.pruebas == 0));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn cuenta_python_restante() {
        let base = std::env::temp_dir().join(format!("metricas-test2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("lib")).unwrap();
        std::fs::write(base.join("lib/a.py"), "x = 1\n").unwrap();
        std::fs::write(base.join("lib/b.rs"), "fn x() {}\n").unwrap();
        assert_eq!(inventario_python(&base), 1);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn la_salida_de_pruebas_se_agrega() {
        let t = "test result: ok. 7 passed; 0 failed; 0 ignored; finished in 0.1s\n\
                 test result: ok. 14 passed; 0 failed; 0 ignored; finished in 0.3s\n\
                 test result: FAILED. 2 passed; 1 failed; 0 ignored; finished in 0.1s\n";
        let (suites, pasadas, fallidas) = resume_salida(t);
        assert_eq!(suites, 3);
        assert_eq!(pasadas, 23);
        assert_eq!(fallidas, 1);
        // y una línea normal no cuenta
        assert_eq!(resume_salida("hola mundo"), (0, 0, 0));
    }
}

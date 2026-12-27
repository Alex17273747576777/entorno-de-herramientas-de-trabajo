//! generar_mega_censo.rs · compone el informe legible del censo desde su JSON.
//!
//! Par Rust de `taller-herramientas/generar-mega-censo.py` (sobre el motor
//! compartido `taller_cargo::censo`). Lee el `censo.json` de la carpeta del
//! mega-censo, completa `documentacion` (tamaño del README vía `gh api`),
//! `calidad_codigo` y `dependencias_externas` (tablas medidas de la pasada
//! original, embebidas abajo), reescribe el censo y genera el `INFORME.md`.
//! Qué no hace: no censura nada nuevo: trabaja sobre el JSON ya generado por
//! `censo_ecosistema`, y acepta cualquier argumento sin usarlo, como el original.
//! Desviaciones declaradas frente al Python:
//! - La carpeta por defecto es la misma (`~/projects/.../taller-informes/
//!   mega-censo-2026-12-22` vía `$HOME`); `MEGA_CENSO_RAIZ` la puede fijar
//!   (el Python no tiene ese ajuste; sirve para pruebas y CI).
//! - Un censo ilegible o sin `repositorios` sale con mensaje y código 1 en vez
//!   de traceback; un tamaño de README no numérico cuenta como «sin README»
//!   (el Python tronaría en `int(...)`), y un campo ausente en una fila del
//!   informe se muestra como `None` en vez de `KeyError`.
//! Uso: generar_mega_censo   (sin argumentos, como el original)

use std::path::PathBuf;
use std::process::ExitCode;
use taller_cargo::comun::Json;

pub const CALIDAD: [(&str, &str); 5] = [
    (
        "Harrys-HQ/ShinKu",
        "12 módulos · 1.562 .kt · 213.115 líneas · 407 @Test · 56 vuln. medias · 35 posibles secretos",
    ),
    (
        "Kototoro-app/Kototoro",
        "16 módulos · 5.139 .kt · 826.973 líneas · 7.340 @Test · 315 vuln. medias · 108 posibles secretos",
    ),
    (
        "salmanbappi/AniZen",
        "21 módulos · 1.601 .kt · 203.629 líneas · 154 @Test · 130 vuln. medias · 29 posibles secretos",
    ),
    (
        "hazptr/neiro",
        "1.210 .kt · 154.643 líneas · 17 vuln. medias · 5 posibles secretos",
    ),
    (
        "miyomiorg/Miyomi",
        "370 .ts/.tsx · 51.779 líneas · 3 vuln. medias · 26 posibles secretos",
    ),
];

pub const DEPS: [(&str, &str); 5] = [
    ("Harrys-HQ/ShinKu", "76 declaradas (Gradle)"),
    ("Kototoro-app/Kototoro", "153 declaradas (Gradle)"),
    ("salmanbappi/AniZen", "35 declaradas (Gradle)"),
    ("hazptr/neiro", "120 declaradas (Gradle)"),
    ("miyomiorg/Miyomi", "92 npm"),
];

/// `f"{n:,}"` de Python: grupos de tres con coma.
pub fn con_miles(n: i64) -> String {
    let negativo = n < 0;
    let digitos = n.unsigned_abs().to_string();
    let bytes = digitos.as_bytes();
    let mut out = String::new();
    if negativo {
        out.push('-');
    }
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*b as char);
    }
    out
}

pub fn readme<F: Fn(&[&str]) -> Option<(i32, String)>>(repo: &str, ejecutar: &F) -> String {
    let ruta = format!("repos/{repo}/readme");
    let args = ["api", ruta.as_str(), "--jq", ".size"];
    match ejecutar(&args) {
        Some((0, salida)) => {
            let limpio: String = salida.trim().chars().filter(|c| *c != '_').collect();
            match limpio.parse::<i64>() {
                Ok(n) => format!("README presente ({} bytes)", con_miles(n)),
                Err(_) => "sin README".to_string(),
            }
        }
        _ => "sin README".to_string(),
    }
}

fn es_404(r: &Json) -> bool {
    match r.get("estado") {
        Some(Json::Str(s)) => s.contains("404"),
        _ => false,
    }
}

fn obj_fijar(pares: &mut Vec<(String, Json)>, clave: &str, valor: Json) {
    if let Some(pos) = pares.iter().position(|(k, _)| k == clave) {
        pares[pos].1 = valor;
    } else {
        pares.push((clave.to_string(), valor));
    }
}

pub fn procesar<F: Fn(&[&str]) -> Option<(i32, String)>>(registros: Vec<Json>, ejecutar: &F) -> Vec<Json> {
    let mut salida = Vec::new();
    for registro in registros {
        if es_404(&registro) {
            salida.push(registro);
            continue;
        }
        let recurso = registro.get("recurso").cloned().unwrap_or(Json::Null);
        let recurso_txt = taller_cargo::censo::display_py(&recurso);
        let documentacion = readme(&recurso_txt, ejecutar);
        let clave = match &recurso {
            Json::Str(s) => s.as_str(),
            _ => "",
        };
        let calidad = CALIDAD
            .iter()
            .find(|(k, _)| *k == clave)
            .map(|(_, v)| *v)
            .unwrap_or("no medido en esta app (requiere clonar)");
        let deps = DEPS
            .iter()
            .find(|(k, _)| *k == clave)
            .map(|(_, v)| *v)
            .unwrap_or("no medido");
        match registro {
            Json::Obj(mut pares) => {
                obj_fijar(pares.as_mut(), "documentacion", Json::str(documentacion));
                obj_fijar(pares.as_mut(), "calidad_codigo", Json::str(calidad));
                obj_fijar(pares.as_mut(), "dependencias_externas", Json::str(deps));
                salida.push(Json::Obj(pares));
            }
            otro => salida.push(otro),
        }
    }
    salida
}

fn texto_campo(r: &Json, clave: &str) -> String {
    match r.get(clave) {
        Some(v) => taller_cargo::censo::display_py(v),
        None => "None".to_string(),
    }
}

fn estrellas_num(f: &Json) -> f64 {
    match f.get("estrellas") {
        Some(Json::Num(n)) => n.parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

pub fn informe_md(registros: &[Json]) -> String {
    let mut lineas: Vec<String> = vec![
        "# Mega-censo del ecosistema · muestra validada (2026-12-22)".to_string(),
        String::new(),
        "**Qué es:** la primera pasada del censo de recursos de Miyomi con el árbol de forks, sobre una muestra de 15 recursos del linaje. Los datos completos están en `censo.json` y `censo.csv`; aquí va el resumen legible.".to_string(),
        "**Método:** API de GitHub con `gh` (fichero `taller-herramientas/censo-ecosistema.py`). Forks ordenados por estrellas y **topados a 50 por recurso**; un fork más allá del tope no se lista (declarado).".to_string(),
        String::new(),
        "## 1 · Recursos censados".to_string(),
        String::new(),
        "| Recurso | URL | Rama | ★ | Forks (decl./listados) | Licencia | Último push | Estado | Documentación |".to_string(),
        "|---|---|---|---:|---:|---|---|---|---|".to_string(),
    ];
    for r in registros {
        if es_404(r) {
            lineas.push(format!(
                "| {} | {} | — | — | — | — | — | {} | — |",
                texto_campo(r, "recurso"),
                texto_campo(r, "url"),
                texto_campo(r, "estado")
            ));
            continue;
        }
        let n = match r.get("forks_listados") {
            Some(Json::Arr(a)) => a.len(),
            _ => 0,
        };
        lineas.push(format!(
            "| {} | {} | {} | {} | {}/{} | {} | {} | {} | {} |",
            texto_campo(r, "recurso"),
            texto_campo(r, "url"),
            texto_campo(r, "rama_principal"),
            texto_campo(r, "estrellas"),
            texto_campo(r, "forks_declarados"),
            n,
            texto_campo(r, "licencia"),
            texto_campo(r, "ultimo_push"),
            texto_campo(r, "estado"),
            texto_campo(r, "documentacion")
        ));
    }
    lineas.extend([
        String::new(),
        "## 2 · Calidad de código y dependencias (lo medido antes)".to_string(),
        String::new(),
        "| Recurso | Calidad (análisis estático) | Dependencias |".to_string(),
        "|---|---|---|".to_string(),
    ]);
    for r in registros {
        if es_404(r) {
            continue;
        }
        lineas.push(format!(
            "| {} | {} | {} |",
            texto_campo(r, "recurso"),
            texto_campo(r, "calidad_codigo"),
            texto_campo(r, "dependencias_externas")
        ));
    }
    lineas.extend([
        String::new(),
        "## 3 · Forks: rama y estrellas (los tres primeros de cada recurso)".to_string(),
        String::new(),
    ]);
    for r in registros {
        if es_404(r) {
            continue;
        }
        let forks_listados = match r.get("forks_listados") {
            Some(Json::Arr(a)) => a,
            _ => continue,
        };
        if forks_listados.is_empty() {
            continue;
        }
        let mut top: Vec<Json> = forks_listados.clone();
        top.sort_by(|a, b| {
            estrellas_num(b)
                .partial_cmp(&estrellas_num(a))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        lineas.push(format!(
            "- **{}** ({} listados de {} declarados):",
            texto_campo(r, "recurso"),
            forks_listados.len(),
            texto_campo(r, "forks_declarados")
        ));
        for f in top.iter().take(3) {
            lineas.push(format!(
                "  - {} · rama `{}` · ★{} · {} · push {}",
                texto_campo(f, "recurso"),
                texto_campo(f, "rama_principal"),
                texto_campo(f, "estrellas"),
                texto_campo(f, "licencia"),
                texto_campo(f, "ultimo_push")
            ));
        }
    }
    lineas.extend([
        String::new(),
        "## 4 · Correcciones y hallazgos de esta pasada".to_string(),
        String::new(),
        "- **Hyoukan se llamaba Houri**: lo confirman la descripción del repositorio y su README («Formerly known as Houri»). Hay que corregir el nombre anterior en la base de datos y revisar enlaces y metadatos.".to_string(),
        "- **El repositorio de Kotatsu es `KotatsuApp/Kotatsu`**, no el que supuse: la primera consulta dio 404 y se corrigió con el catálogo. Y **está archivado** (★9.013), lo que explica que sus herederos (Usagi, Kototoro…) sigan vivos.".to_string(),
        "- **Nessuki** (churchesyt) existe (★1) y su descripción dice «basado en AniZen», pero GitHub **no lo marca como fork** (`fork=false`): es un derivado declarado, no un fork formal.".to_string(),
        "- **Nessu** (churchesyt) existe (★2) y **sí es fork** de `komikku-app/komikku`, como indicaba el usuario.".to_string(),
        "- **Usagi** es fork de Kotatsu (`UsagiApp/Usagi`, ★323).".to_string(),
        String::new(),
        "## 5 · Lo que este censo NO cubre todavía".to_string(),
        String::new(),
        "- Los **186 apps y 67 extensiones** completos del catálogo: esta pasada es una muestra de 15.".to_string(),
        "- **Todos los forks**: el tope de 50 por recurso deja fuera derivados de Mihon, Komikku, Kavita, etc.".to_string(),
        "- **GitLab y Codeberg**: el script es de GitHub; esas plataformas se consultan con `consultar_forja` en la siguiente fase.".to_string(),
        "- **Calidad de código y dependencias de los no clonados**: requieren clonar cada uno (`--clonar` lo hace, uno a uno).".to_string(),
        String::new(),
        "## 6 · Rutina semanal propuesta (la del usuario, con sus comandos)".to_string(),
        String::new(),
        "1. **Recopilación:** bajar `https://miyomi.app/api/apps` y `.../extensions` a JSON fechado; comparar con el anterior.".to_string(),
        "2. **Escaneo:** `python3 taller-herramientas/censo-ecosistema.py --repos lista.txt --json censo.json --csv censo.csv --forks --max-forks 50`.".to_string(),
        "3. **Clasificación:** revisar `censo.csv` (URL, rama, ★, forks, licencia, último push, estado).".to_string(),
        "4. **Marcado:** anotar en el informe los que pidan actualización, issue o retirada, con justificación.".to_string(),
        "5. **Reporte:** este mismo documento, regenerado con el nuevo JSON.".to_string(),
        "6. **Envío a Mikio:** compartirlo con las prioridades ordenadas.".to_string(),
        String::new(),
        "## 7 · Huecos declarados".to_string(),
        String::new(),
        "- No se clonaron los 15 recursos en esta pasada: la calidad de código de los no auditados es «no medido».".to_string(),
        "- El campo de documentación mide el README por la API, no su calidad.".to_string(),
        "- Los forks se topan a 50; los datos completos de cada página quedan en GitHub.".to_string(),
        "- No se han abierto issues en Miyomi: eso va después de acordar el mega-censo con Mikio.".to_string(),
    ]);
    format!("{}\n", lineas.join("\n"))
}

fn raiz_por_defecto() -> PathBuf {
    if let Ok(v) = std::env::var("MEGA_CENSO_RAIZ") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join("projects/entorno-de-herramientas-de-trabajo/taller-informes/mega-censo-2026-12-22")
}

fn main() -> ExitCode {
    let raiz = raiz_por_defecto();
    let censo_path = raiz.join("censo.json");
    let texto = match std::fs::read_to_string(&censo_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: no se pudo leer {}: {}", censo_path.to_string_lossy(), e);
            return ExitCode::from(1);
        }
    };
    let mut doc = match Json::parse(&texto) {
        Some(d) => d,
        None => {
            eprintln!("error: JSON inválido en {}", censo_path.to_string_lossy());
            return ExitCode::from(1);
        }
    };
    let registros = match doc.get("repositorios") {
        Some(Json::Arr(a)) => a.clone(),
        _ => {
            eprintln!("error: no hay «repositorios» en {}", censo_path.to_string_lossy());
            return ExitCode::from(1);
        }
    };
    let ejecutar_gh = |args: &[&str]| -> Option<(i32, String)> {
        let salida = std::process::Command::new("gh")
            .args(args)
            .stdin(std::process::Stdio::null())
            .output()
            .ok()?;
        Some((
            salida.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&salida.stdout).to_string(),
        ))
    };
    let procesados = procesar(registros, &ejecutar_gh);
    // Reescribe el censo con los campos completados, como el original.
    if let Json::Obj(pares) = &mut doc {
        obj_fijar(pares, "repositorios", Json::Arr(procesados.clone()));
    }
    if let Err(e) = std::fs::write(&censo_path, format!("{}\n", doc.to_pretty())) {
        eprintln!("error: no se pudo escribir {}: {}", censo_path.to_string_lossy(), e);
        return ExitCode::from(1);
    }
    let salida = raiz.join("INFORME.md");
    let informe = informe_md(&procesados);
    if let Err(e) = std::fs::write(&salida, &informe) {
        eprintln!("error: no se pudo escribir {}: {}", salida.to_string_lossy(), e);
        return ExitCode::from(1);
    }
    let bytes = std::fs::metadata(&salida).map(|m| m.len()).unwrap_or(informe.len() as u64);
    println!("escrito {} · {} bytes", salida.to_string_lossy(), bytes);
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn con_miles_agrupa() {
        assert_eq!(con_miles(0), "0");
        assert_eq!(con_miles(999), "999");
        assert_eq!(con_miles(1000), "1,000");
        assert_eq!(con_miles(1234567), "1,234,567");
        assert_eq!(con_miles(-12345), "-12,345");
    }

    #[test]
    fn readme_usa_el_tamano_de_gh() {
        let gh = |args: &[&str]| -> Option<(i32, String)> {
            assert_eq!(args[0], "api");
            assert!(args[1].contains("/readme"));
            Some((0, "12345\n".to_string()))
        };
        assert_eq!(readme("a/b", &gh), "README presente (12,345 bytes)");
        let gh_falla = |_args: &[&str]| -> Option<(i32, String)> { Some((1, String::new())) };
        assert_eq!(readme("a/b", &gh_falla), "sin README");
    }

    fn registro(recurso: &str, estado: &str) -> Json {
        Json::obj(vec![
            ("recurso", Json::str(recurso)),
            ("url", Json::str(format!("https://github.com/{recurso}"))),
            ("rama_principal", Json::str("main")),
            ("estrellas", Json::int(7)),
            ("forks_declarados", Json::int(2)),
            ("licencia", Json::str("MIT")),
            ("ultimo_push", Json::str("2026-12-20")),
            ("estado", Json::str(estado)),
            ("documentacion", Json::str("repositorio vacío")),
            ("calidad_codigo", Json::str("x")),
            ("dependencias_externas", Json::str("y")),
            (
                "forks_listados",
                Json::Arr(vec![
                    Json::obj(vec![
                        ("recurso", Json::str("x/f1")),
                        ("rama_principal", Json::str("dev")),
                        ("estrellas", Json::int(1)),
                        ("licencia", Json::str("MIT")),
                        ("ultimo_push", Json::str("2026-01-01")),
                    ]),
                    Json::obj(vec![
                        ("recurso", Json::str("x/f2")),
                        ("rama_principal", Json::str("main")),
                        ("estrellas", Json::int(9)),
                        ("licencia", Json::str("Apache-2.0")),
                        ("ultimo_push", Json::str("2026-02-02")),
                    ]),
                ]),
            ),
        ])
    }

    #[test]
    fn procesa_y_compone_el_informe() {
        let gh = |_args: &[&str]| -> Option<(i32, String)> { Some((0, "42".to_string())) };
        let registros = vec![
            registro("Harrys-HQ/ShinKu", "activo"),
            Json::obj(vec![
                ("recurso", Json::str("no/existe")),
                ("url", Json::str("https://github.com/no/existe")),
                ("estado", Json::str("no existe o no accesible (404)")),
            ]),
        ];
        let procesados = procesar(registros, &gh);
        assert_eq!(
            procesados[0].get("documentacion"),
            Some(&Json::str("README presente (42 bytes)"))
        );
        assert_eq!(
            procesados[0].get("calidad_codigo"),
            Some(&Json::str(CALIDAD[0].1))
        );
        let informe = informe_md(&procesados);
        assert!(informe.contains("| no/existe | https://github.com/no/existe | — | — | — | — | — | no existe o no accesible (404) | — |"));
        // El fork con más estrellas (x/f2, 9) va primero en la sección 3.
        let pos_f2 = informe.find("x/f2").unwrap();
        let pos_f1 = informe.find("x/f1").unwrap();
        assert!(pos_f2 < pos_f1);
        assert!(informe.contains("- **Harrys-HQ/ShinKu** (2 listados de 2 declarados):"));
        assert!(informe.ends_with("con Mikio.\n") && !informe.ends_with("con Mikio.\n\n"));
    }
}

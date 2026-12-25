//! generar_censo_appteka_md.rs · genera el censo filtrado de Appteka en Markdown a partir de
//!                              la cosecha de Orion, el enriquecimiento puntual de GitHub y la
//!                              información de repos ya auditada.
//!
//! Qué hace : lee `$TMPDIR/appteka-filtrado.json` e `$TMPDIR/info-repos.json` (obligatorios) y
//!            `$TMPDIR/enriquecido.json` (opcional, `{}` si falta), construye la tabla sin
//!            duplicados, ordenada por actividad y fecha decreciente, y escribe el Markdown en
//!            `$HOME/projects/entorno-de-herramientas-de-trabajo/taller-informes/appteka-oss-filtrado-<hoy>.md`.
//!            Imprime las mismas dos líneas que el Python original. Sin argumentos.
//! Qué no hace: no descarga ni enriquece nada; solo lee esos tres JSON y escribe el informe.
//!
//! Dependencias de entorno (paridad con `generar-censo-appteka-md.py`):
//!   · `TMPDIR`: obligatoria, igual que `os.environ["TMPDIR"]` en Python (sin ella, error).
//!     Apuntar `TMPDIR` a una carpeta fixture es el override de pruebas; el defecto es el mismo.
//!   · `HOME`: obligatoria, igual que `os.environ["HOME"]` en Python; manda sobre la ruta de salida.
//!   · Fecha de hoy: `datetime.date.today()` en Python (fecha local). Aquí se consulta
//!     `date +%Y-%m-%d` (misma fecha local; necesita `date` en `PATH`). Si `date` no está en
//!     `PATH`, se cae a la fecha UTC de `SystemTime`, que solo puede diferir en torno a medianoche.
//!   · La fecha de tienda (`time`) se convierte en UTC, igual que el Python (`datetime.UTC`).
//!
//! Paridad: textos, ordenaciones (con la clave invertida del Python), deduplicación,
//! conteos y el orden de `Counter.most_common` (descendente, empates por primera aparición)
//! replicados byte a byte. Las únicas desviaciones son ante entradas que en Python hacen
//! excepción (JSON con otra forma, fechas no ISO): aquí se sale con error o `sin dato`.

mod comun;

use comun::Json;
use std::collections::HashSet;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

const CATEGORIAS: [&str; 5] = ["Comics", "Books & Reference", "TV", "Entertainment", "Video Players & Editors"];

// ---------------- fechas civiles (mismo algoritmo que fechas.rs) ----------------

fn bisiesto(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn dias_del_mes(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if bisiesto(y) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Días desde 1970-01-01; None si la fecha no es válida.
fn a_dias(fecha: &str) -> Option<i64> {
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

fn de_dias(z: i64) -> String {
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

/// Fecha local de hoy (`date +%Y-%m-%d`); sin `date` en PATH, fecha UTC (ver cabecera).
fn hoy_iso() -> Result<String, String> {
    match Command::new("date").arg("+%Y-%m-%d").output() {
        Ok(sal) if sal.status.success() => Ok(String::from_utf8_lossy(&sal.stdout).trim().to_string()),
        Ok(_) => Err("`date +%Y-%m-%d` devolvió error".to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let secs = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            Ok(de_dias(secs.div_euclid(86400)))
        }
        Err(e) => Err(format!("no se pudo consultar la fecha: {e}")),
    }
}

// ---------------- helpers JSON / verdad al estilo Python ----------------

fn es_verdad(v: Option<&Json>) -> bool {
    match v {
        None | Some(Json::Null) => false,
        Some(Json::Bool(b)) => *b,
        Some(Json::Num(n)) => n.parse::<f64>().map(|f| f != 0.0).unwrap_or(false),
        Some(Json::Str(s)) => !s.is_empty(),
        Some(Json::Arr(a)) => !a.is_empty(),
        Some(Json::Obj(o)) => !o.is_empty(),
    }
}

fn texto(obj: &Json, clave: &str) -> Option<String> {
    obj.get(clave).and_then(|v| v.as_str()).map(|s| s.to_string())
}

/// `d.get(clave) or 0` para el valor numérico esperado (estrellas no se imprimen nunca).
fn entero_o_cero(obj: &Json, clave: &str) -> i64 {
    match obj.get(clave) {
        Some(Json::Num(n)) => {
            if let Ok(v) = n.parse::<i64>() {
                if v != 0 { v } else { 0 }
            } else if let Ok(f) = n.parse::<f64>() {
                if f != 0.0 { f as i64 } else { 0 }
            } else {
                0
            }
        }
        _ => 0,
    }
}

fn campo_opcion(obj: &Json, clave: &str) -> Option<String> {
    match obj.get(clave) {
        Some(Json::Str(s)) => Some(s.clone()),
        Some(Json::Num(n)) => Some(n.clone()),
        Some(Json::Bool(b)) => Some(b.to_string()),
        _ => None,
    }
}

fn campo_string(obj: &Json, clave: &str) -> String {
    campo_opcion(obj, clave).unwrap_or_default()
}

// ---------------- núcleo portado ----------------

/// `normaliza_lenguaje` del Python: vacío/`None` → «sin dato»; si no, mapa sobre `x.strip()`.
/// Ojo: `"salvo espacios"` (solo espacios) no es vacío para el Python y da `""`, no «sin dato».
pub fn normaliza_lenguaje(x: Option<&str>) -> String {
    match x {
        None => "sin dato".to_string(),
        Some(s) if s.is_empty() => "sin dato".to_string(),
        Some(s) => {
            let t = s.trim();
            match t {
                "Jupyter Notebook" => "Python (Jupyter)".to_string(),
                "Objective-C++" => "Objective-C++".to_string(),
                "C Sharp" => "C#".to_string(),
                "Csharp" => "C#".to_string(),
                "Shell/Bash" => "Shell".to_string(),
                "Bash" => "Shell".to_string(),
                otro => otro.to_string(),
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DatosRepo {
    pub lenguaje: Option<String>,
    pub descripcion: Option<String>,
    pub fecha_gh: Option<String>,
    pub estrellas: i64,
    pub archivado: bool,
}

impl DatosRepo {
    fn ninguno() -> Self {
        DatosRepo { lenguaje: None, descripcion: None, fecha_gh: None, estrellas: 0, archivado: false }
    }
}

/// `datos_repo` del Python: `(lenguaje, descripción, fecha GitHub, estrellas, archivado)`.
/// Prioridad: enriquecido sin `error` → info → nada.
pub fn datos_repo(repo: Option<&str>, enri: &Json, info: &Json) -> DatosRepo {
    let Some(repo) = repo else {
        return DatosRepo::ninguno();
    };
    if let Some(d) = enri.get(repo) {
        if d.get("error").is_none() {
            if let Json::Obj(_) = d {
                let pushed = texto(d, "pushed_at").unwrap_or_default();
                let fecha10: String = pushed.chars().take(10).collect();
                let fecha = if fecha10.is_empty() { None } else { Some(fecha10) };
                return DatosRepo {
                    lenguaje: texto(d, "language"),
                    descripcion: texto(d, "description"),
                    fecha_gh: fecha,
                    estrellas: entero_o_cero(d, "stars"),
                    archivado: es_verdad(d.get("archived")),
                };
            }
        }
    }
    if let Some(d) = info.get(repo) {
        if let Json::Obj(_) = d {
            let lenguaje = match d.get("primaryLanguage") {
                Some(p) if es_verdad(Some(p)) => {
                    p.get("name").and_then(|v| v.as_str()).map(|s| s.to_string())
                }
                _ => None,
            };
            return DatosRepo {
                lenguaje,
                descripcion: texto(d, "description"),
                fecha_gh: None,
                estrellas: entero_o_cero(d, "stargazerCount"),
                archivado: false,
            };
        }
    }
    DatosRepo::ninguno()
}

/// `actividad` del Python, con el día de hoy ya pasado a días de época.
pub fn actividad(fecha: Option<&str>, hoy_dias: i64) -> &'static str {
    let Some(fecha) = fecha.filter(|f| !f.is_empty()) else {
        return "sin dato";
    };
    match a_dias(fecha) {
        // El Python lanzaría ValueError con una fecha no ISO; aquí «sin dato».
        None => "sin dato",
        Some(d) => {
            let dias = hoy_dias - d;
            if dias <= 90 {
                "alto"
            } else if dias <= 365 {
                "medio"
            } else {
                "bajo"
            }
        }
    }
}

/// `celda` del Python: colapsa espacios, escapa `|` y recorta a `tope` caracteres con «…».
pub fn celda(x: Option<&str>, tope: usize) -> String {
    let unido = x.unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    let reemplazado = unido.replace('|', "\\|");
    if reemplazado.chars().count() > tope {
        let recortado: String = reemplazado.chars().take(tope).collect();
        format!("{recortado}…")
    } else {
        reemplazado
    }
}

fn fecha_tienda_de(f: &Json) -> Option<String> {
    let v = f.get("time")?;
    if !es_verdad(Some(v)) {
        return None;
    }
    let secs: i64 = match v {
        Json::Num(n) => n
            .parse::<i64>()
            .unwrap_or_else(|_| n.parse::<f64>().map(|x| x.floor() as i64).unwrap_or(0)),
        Json::Str(s) => s.parse::<i64>().unwrap_or(0),
        _ => 0,
    };
    Some(de_dias(secs.div_euclid(86400)))
}

#[allow(dead_code)]
struct Fila {
    nombre: String,
    categoria: String,
    lenguaje: String,
    actividad: String,
    fecha: String,
    origen: String,
    descripcion: String,
    repo: Option<String>,
    source_url: String,
    estrellas: i64,
    archivado: bool,
}

fn orden_actividad(actividad: &str) -> i64 {
    match actividad {
        "alto" => 0,
        "medio" => 1,
        "bajo" => 2,
        _ => 3,
    }
}

/// La clave del Python: `chr(0x10FFFF - ord(c))` por carácter (invierte el orden de la fecha).
fn invertida(fecha: &str) -> String {
    fecha
        .chars()
        .map(|c| char::from_u32(0x10FFFF - c as u32).unwrap_or('\u{10FFFF}'))
        .collect()
}

fn suma_contador(contador: &mut Vec<(String, usize)>, clave: &str) {
    if let Some(e) = contador.iter_mut().find(|(k, _)| k == clave) {
        e.1 += 1;
    } else {
        contador.push((clave.to_string(), 1));
    }
}

fn valor_contador(contador: &[(String, usize)], clave: &str) -> usize {
    contador.iter().find(|(k, _)| k == clave).map(|(_, v)| *v).unwrap_or(0)
}

fn lee_json(ruta: &std::path::Path) -> Result<Json, String> {
    let contenido = std::fs::read_to_string(ruta).map_err(|e| format!("{}: {e}", ruta.display()))?;
    Json::parse(&contenido).ok_or_else(|| format!("{}: JSON inválido", ruta.display()))
}

fn ejecuta() -> Result<(), String> {
    let tmpdir =
        std::env::var("TMPDIR").map_err(|_| "TMPDIR no definida (el Python exige os.environ[\"TMPDIR\"])".to_string())?;
    let t = PathBuf::from(tmpdir);
    let hoy = hoy_iso()?;
    let hoy_dias = a_dias(&hoy).ok_or_else(|| format!("fecha de hoy inválida: {hoy}"))?;

    let filas_json = lee_json(&t.join("appteka-filtrado.json"))?;
    let info = lee_json(&t.join("info-repos.json"))?;
    let ruta_enri = t.join("enriquecido.json");
    let enri = if ruta_enri.exists() {
        lee_json(&ruta_enri)?
    } else {
        Json::Obj(vec![])
    };

    let filas = match &filas_json {
        Json::Arr(v) => v,
        _ => return Err(format!("{}: no es una lista JSON", t.join("appteka-filtrado.json").display())),
    };
    let n_filas = filas.len();

    let mut tabla: Vec<Fila> = Vec::new();
    for f in filas {
        let repo = campo_opcion(f, "repo");
        let datos = datos_repo(repo.as_deref(), &enri, &info);
        let fecha_tienda = fecha_tienda_de(f);
        let fecha_gh = datos.fecha_gh.clone();
        let fecha_opt = fecha_gh.clone().or_else(|| fecha_tienda.clone());
        let origen = if fecha_gh.is_some() {
            "GitHub"
        } else if fecha_tienda.is_some() {
            "tienda"
        } else {
            "sin dato"
        };
        let descripcion = match &datos.descripcion {
            Some(s) if !s.is_empty() => s.clone(),
            _ => "sin dato".to_string(),
        };
        tabla.push(Fila {
            nombre: campo_string(f, "nombre"),
            categoria: campo_string(f, "categoria"),
            lenguaje: normaliza_lenguaje(datos.lenguaje.as_deref()),
            actividad: actividad(fecha_opt.as_deref(), hoy_dias).to_string(),
            fecha: fecha_opt.unwrap_or_else(|| "sin dato".to_string()),
            origen: origen.to_string(),
            descripcion,
            repo,
            source_url: campo_string(f, "source_url"),
            estrellas: datos.estrellas,
            archivado: datos.archivado,
        });
    }

    // Sin filas duplicadas: por nombre normalizado + repositorio.
    let mut vistos: HashSet<(String, String)> = HashSet::new();
    let mut unicas: Vec<Fila> = Vec::new();
    for r in tabla {
        let clave_repo = match &r.repo {
            Some(s) if !s.is_empty() => s.clone(),
            _ => r.source_url.clone(),
        };
        let clave = (r.nombre.trim().to_lowercase(), clave_repo);
        if vistos.contains(&clave) {
            continue;
        }
        vistos.insert(clave);
        unicas.push(r);
    }
    let mut tabla = unicas;

    // Por nivel de actividad y, dentro de cada nivel, lo más reciente primero (clave invertida).
    tabla.sort_by(|a, b| {
        orden_actividad(&a.actividad)
            .cmp(&orden_actividad(&b.actividad))
            .then_with(|| invertida(&a.fecha).cmp(&invertida(&b.fecha)))
    });

    let mut por_cat: Vec<(String, usize)> = Vec::new();
    let mut por_act: Vec<(String, usize)> = Vec::new();
    let mut por_leng: Vec<(String, usize)> = Vec::new();
    for r in &tabla {
        suma_contador(&mut por_cat, &r.categoria);
        suma_contador(&mut por_act, &r.actividad);
        suma_contador(&mut por_leng, &r.lenguaje);
    }
    let con_desc = tabla.iter().filter(|r| r.descripcion != "sin dato").count();
    let con_leng = tabla.iter().filter(|r| r.lenguaje != "sin dato").count();
    let con_gh = tabla.iter().filter(|r| r.origen == "GitHub").count();

    // `Counter.most_common(10)`: descendente; los empates conservan la primera aparición.
    let mut mas_frecuentes = por_leng.clone();
    mas_frecuentes.sort_by(|a, b| b.1.cmp(&a.1));
    mas_frecuentes.truncate(10);

    let mut lineas: Vec<String> = vec![
        "# Censo filtrado de Appteka · aplicaciones de código abierto".to_string(),
        String::new(),
        format!("**Fecha:** {hoy} · **Fuente del censo:** cosecha de Appteka en `orion-catalogo-audit` (`datos/appteka-open-source.json`, 9.671 apps de código abierto, paquetes únicos) · **Enriquecimiento:** API de GitHub consultada hoy para los repositorios que faltaban."),
        String::new(),
        "## Qué contiene y qué se filtró".to_string(),
        String::new(),
        "Del conjunto completo de código abierto (9.671 apps), se conservan las categorías de lectura y media:".to_string(),
        String::new(),
        "| Categoría | Filas |".to_string(),
        "|---|---:|".to_string(),
    ];
    for c in CATEGORIAS {
        lineas.push(format!("| {c} | {} |", valor_contador(&por_cat, c)));
    }
    lineas.extend([
        format!("| **Total** | **{}** |", tabla.len()),
        String::new(),
        "El resto de categorías (Tools con 4.314, Games, Music & Audio, etc.) se dejó fuera para que el fichero sea legible; el JSON completo sigue en la fuente.".to_string(),
        String::new(),
        "## Resumen medido".to_string(),
        String::new(),
        "| Dato | Valor |".to_string(),
        "|---|---:|".to_string(),
        format!("| Filas finales (sin duplicados) | {} |", tabla.len()),
        format!("| Repetidas retiradas (mismo nombre y repositorio) | {} |", n_filas - tabla.len()),
        format!("| Con lenguaje principal | {con_leng} |"),
        format!("| Con descripción | {con_desc} |"),
        format!("| Con fecha de GitHub | {con_gh} |"),
    ]);
    for k in ["alto", "medio", "bajo", "sin dato"] {
        lineas.push(format!("| Actividad {k} | {} |", valor_contador(&por_act, k)));
    }
    lineas.extend([
        String::new(),
        format!(
            "**Lenguajes más frecuentes:** {}",
            mas_frecuentes.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(" · ")
        ),
        String::new(),
        "## Cómo se lee cada columna".to_string(),
        String::new(),
        "- **Tipo (categoría):** la categoría que declara Appteka, con su nombre en inglés (ya normalizado por la fuente).".to_string(),
        "- **Lenguaje:** `primaryLanguage` de GitHub. Si el repositorio no se pudo consultar, `sin dato` (no se adivina).".to_string(),
        "- **Actividad:** `alto` si la última actualización es de hace 90 días o menos; `medio` hasta 365; `bajo` más antigua; `sin dato` si no hay fecha.".to_string(),
        "- **Última actualización y origen:** la fecha más reciente disponible; `GitHub` es el último push del repositorio, `tienda` es la fecha del fichero en Appteka.".to_string(),
        "- **Descripción:** la del repositorio en GitHub; `sin dato` si no declara ninguna.".to_string(),
        "- **Sin duplicados:** una fila por paquete (los 9.671 paquetes ya eran únicos) y por nombre+repositorio.".to_string(),
        String::new(),
        "## Tabla".to_string(),
        String::new(),
        "| # | Nombre | Tipo (categoría) | Lenguaje | Actividad | Última actualización | Origen | Descripción | Repositorio |".to_string(),
        "|---:|---|---|---|---|---|---:|---|---|".to_string(),
    ]);
    for (i, r) in tabla.iter().enumerate() {
        let mut repo = match &r.repo {
            Some(repo) if !repo.is_empty() => format!("[{repo}](https://github.com/{repo})"),
            _ => format!("[enlace]({})", r.source_url),
        };
        if r.archivado {
            repo += " ⚠archivado";
        }
        lineas.push(format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            i + 1,
            celda(Some(&r.nombre), 60),
            r.categoria,
            r.lenguaje,
            r.actividad,
            r.fecha,
            r.origen,
            celda(Some(&r.descripcion), 140),
            repo
        ));
    }
    lineas.extend([
        String::new(),
        "## Huecos declarados".to_string(),
        String::new(),
        format!("- **{} filas sin lenguaje** y **{} sin descripción**: son repositorios no consultables o sin esos datos en GitHub; se dejan vacíos, no se inventan.", tabla.len() - con_leng, tabla.len() - con_desc),
        "- **No es una medición en vivo**: el censo de Appteka es la cosecha guardada en `orion-catalogo-audit` (2026-11-30) y las fechas de GitHub son de hoy. Una app puede haber cambiado entre las dos.".to_string(),
        "- **80 filas** cuyo origen no es GitHub (GitLab, Codeberg, SourceForge…) no tienen lenguaje ni descripción de GitHub; llevan su enlace directo.".to_string(),
        "- No se midieron permisos, firmas ni comportamiento de las apps: esto es un censo, no una auditoría de seguridad.".to_string(),
    ]);

    let home = std::env::var("HOME")
        .map_err(|_| "HOME no definida (el Python exige os.environ[\"HOME\"])".to_string())?;
    let salida = PathBuf::from(home)
        .join("projects/entorno-de-herramientas-de-trabajo/taller-informes")
        .join(format!("appteka-oss-filtrado-{hoy}.md"));
    if let Some(padre) = salida.parent() {
        if !padre.as_os_str().is_empty() {
            std::fs::create_dir_all(padre).map_err(|e| format!("{}: {e}", padre.display()))?;
        }
    }
    let contenido = lineas.join("\n") + "\n";
    std::fs::write(&salida, &contenido).map_err(|e| format!("{}: {e}", salida.display()))?;
    println!("escrito {} · {} bytes · filas {}", salida.display(), contenido.len(), tabla.len());
    println!("  con lenguaje {con_leng} · con descripción {con_desc} · con fecha GitHub {con_gh}");
    Ok(())
}

fn main() -> ExitCode {
    match ejecuta() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(s: &str) -> Json {
        Json::parse(s).unwrap()
    }

    #[test]
    fn normaliza_vacios() {
        assert_eq!(normaliza_lenguaje(None), "sin dato");
        assert_eq!(normaliza_lenguaje(Some("")), "sin dato");
        // Solo espacios: en Python no es vacío y strip() da "" (quirk conservado).
        assert_eq!(normaliza_lenguaje(Some("   ")), "");
    }

    #[test]
    fn normaliza_mapa_y_recorte() {
        assert_eq!(normaliza_lenguaje(Some("Jupyter Notebook")), "Python (Jupyter)");
        assert_eq!(normaliza_lenguaje(Some("Objective-C++")), "Objective-C++");
        assert_eq!(normaliza_lenguaje(Some("C Sharp")), "C#");
        assert_eq!(normaliza_lenguaje(Some("  Csharp  ")), "C#");
        assert_eq!(normaliza_lenguaje(Some("Shell/Bash")), "Shell");
        assert_eq!(normaliza_lenguaje(Some("Bash")), "Shell");
        assert_eq!(normaliza_lenguaje(Some("  Python ")), "Python");
        assert_eq!(normaliza_lenguaje(Some("Rust")), "Rust");
    }

    #[test]
    fn enri_prioritario_sobre_info_y_recorta_la_fecha() {
        let enri = json(r#"{"a/r":{"language":"Bash","description":"d","pushed_at":"2026-12-01T10:00:00Z","stars":42,"archived":true}}"#);
        let info = json(r#"{"a/r":{"primaryLanguage":{"name":"Rust"},"description":"info","stargazerCount":9}}"#);
        assert_eq!(
            datos_repo(Some("a/r"), &enri, &info),
            DatosRepo {
                lenguaje: Some("Bash".to_string()),
                descripcion: Some("d".to_string()),
                fecha_gh: Some("2026-12-01".to_string()),
                estrellas: 42,
                archivado: true,
            }
        );
    }

    #[test]
    fn error_en_enri_cae_a_info() {
        let enri = json(r#"{"a/r":{"error":"404","language":"Rust","description":"x","pushed_at":"2026-01-01T00:00:00Z","stars":1,"archived":true}}"#);
        let info = json(r#"{"a/r":{"primaryLanguage":{"name":"C Sharp"},"description":"desde info","stargazerCount":7}}"#);
        assert_eq!(
            datos_repo(Some("a/r"), &enri, &info),
            DatosRepo {
                lenguaje: Some("C Sharp".to_string()),
                descripcion: Some("desde info".to_string()),
                fecha_gh: None,
                estrellas: 7,
                archivado: false,
            }
        );
        // Con error y sin info: nada.
        assert_eq!(datos_repo(Some("a/r"), &enri, &Json::Obj(vec![])), DatosRepo::ninguno());
    }

    #[test]
    fn info_sin_primary_language_da_none() {
        let info = json(r#"{"a/r":{"primaryLanguage":null,"description":null,"stargazerCount":0},"b/r":{"description":"x"}}"#);
        assert_eq!(datos_repo(Some("a/r"), &Json::Obj(vec![]), &info), DatosRepo::ninguno());
        let b = datos_repo(Some("b/r"), &Json::Obj(vec![]), &info);
        assert_eq!(b.lenguaje, None);
        assert_eq!(b.descripcion, Some("x".to_string()));
        assert_eq!(b.estrellas, 0);
        assert_eq!(b.fecha_gh, None);
    }

    #[test]
    fn enri_con_campos_vacios() {
        let enri = json(r#"{"a/r":{"language":"","description":"","pushed_at":"","stars":0,"archived":false},"b/r":{"pushed_at":null,"archived":true}}"#);
        let a = datos_repo(Some("a/r"), &enri, &Json::Obj(vec![]));
        assert_eq!(a.lenguaje, Some(String::new()));
        assert_eq!(a.descripcion, Some(String::new()));
        assert_eq!(a.fecha_gh, None);
        assert_eq!(a.estrellas, 0);
        assert!(!a.archivado);
        let b = datos_repo(Some("b/r"), &enri, &Json::Obj(vec![]));
        assert_eq!(b.lenguaje, None);
        assert_eq!(b.fecha_gh, None);
        assert!(b.archivado);
    }

    #[test]
    fn sin_repo_o_sin_datos() {
        let enri = json(r#"{"a/r":{"language":"Rust"}}"#);
        assert_eq!(datos_repo(None, &enri, &Json::Obj(vec![])), DatosRepo::ninguno());
        assert_eq!(datos_repo(Some("z/z"), &enri, &Json::Obj(vec![])), DatosRepo::ninguno());
        assert_eq!(datos_repo(Some(""), &enri, &Json::Obj(vec![])), DatosRepo::ninguno());
    }

    #[test]
    fn celda_colapsa_escapa_y_recorta() {
        assert_eq!(celda(Some("  a   b|c  "), 140), "a b\\|c");
        assert_eq!(celda(None, 140), "");
        let larga = "x".repeat(150);
        let recortada = celda(Some(&larga), 140);
        assert_eq!(recortada.chars().count(), 141);
        assert!(recortada.ends_with('…'));
    }

    #[test]
    fn actividad_por_umbrales() {
        let hoy = a_dias("2026-12-24").unwrap();
        assert_eq!(actividad(Some("2026-12-24"), hoy), "alto");
        assert_eq!(actividad(Some("2026-09-25"), hoy), "alto"); // 90 días
        assert_eq!(actividad(Some("2026-09-24"), hoy), "medio"); // 91 días
        assert_eq!(actividad(Some("2025-12-24"), hoy), "medio"); // 365 días
        assert_eq!(actividad(Some("2025-12-23"), hoy), "bajo"); // 366 días
        assert_eq!(actividad(None, hoy), "sin dato");
        assert_eq!(actividad(Some(""), hoy), "sin dato");
    }
}

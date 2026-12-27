//! censo.rs · motor compartido del censo: registro, reintentos y checkpoints.
//!
//! Qué aporta (portado de `taller-herramientas/censo_robusto.py` y usado por
//! `censo_ecosistema`, `censo_robusto` y `generar_mega_censo`):
//!   · `Registro`: log JSONL con marca ISO-8601 en milisegundos, UUID v4 de
//!     ejecución y niveles DEBUG/INFO/WARN/ERROR. Nunca registra secretos.
//!   · `ejecuta`: comando externo con timeout, reintentos exponenciales con
//!     jitter (±10 %) y código registrado; devuelve (código, salida) o -1.
//!   · `Checkpoint`: estado parcial atómico (.tmp + renombrado).
//!   · `sha256_de`, `combina` (une registros por clave, los nuevos ganan) y
//!     `gh_api` (la API de GitHub vía el CLI `gh` ya autenticado, como el Python).
//! Qué no hace: no envía nada a Slack/PagerDuty/S3/Jira (no hay credenciales:
//! el canal de aviso es la salida del proceso, como declara el original).
//! Desviaciones declaradas frente al Python:
//! - Un comando que no se puede lanzar (p. ej. `gh` ausente) cuenta como
//!   intento fallido con su mensaje en vez de tronar con `FileNotFoundError`;
//!   `gh_api` devuelve None también si la salida no es JSON válido.
//! - `Checkpoint::carga` devuelve vacío ante JSON inválido (el Python truena).
//! - El jitter y el UUID se generan desde `/dev/urandom` (con repliegue al
//!   reloj+pid si no estuviera): los valores son aleatorios en ambos lados y
//!   no se comparan byte a byte, solo su forma y límites.

use crate::comun::{sha256, Json};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const NIVELES: [&str; 4] = ["DEBUG", "INFO", "WARN", "ERROR"];
pub const MAX_REINTENTOS: u32 = 4;
pub const BASE_BACKOFF: f64 = 1.0;

fn orden_nivel(nivel: &str) -> Option<i32> {
    NIVELES.iter().position(|n| *n == nivel).map(|i| i as i32)
}

/// `str(float)` de Python para JSON: sin punto decimal se añade `.0`.
pub fn py_str_f64(x: f64) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    let s = format!("{x}");
    if s.contains('.') || s.contains('e') || s.contains('E') {
        s
    } else {
        format!("{s}.0")
    }
}

/// La verdad al estilo Python sobre un Json.
pub fn verdadero(v: &Json) -> bool {
    match v {
        Json::Null => false,
        Json::Bool(b) => *b,
        Json::Num(n) => n.parse::<f64>().map(|x| x != 0.0).unwrap_or(false),
        Json::Str(s) => !s.is_empty(),
        Json::Arr(a) => !a.is_empty(),
        Json::Obj(o) => !o.is_empty(),
    }
}

fn comillas(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `json.dumps(v, ensure_ascii=False)` en una línea (separadores por defecto).
pub fn a_compacto(v: &Json) -> String {
    match v {
        Json::Null => "null".to_string(),
        Json::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        Json::Num(n) => n.clone(),
        Json::Str(s) => comillas(s),
        Json::Arr(a) => {
            let partes: Vec<String> = a.iter().map(a_compacto).collect();
            format!("[{}]", partes.join(", "))
        }
        Json::Obj(o) => {
            let partes: Vec<String> = o
                .iter()
                .map(|(k, val)| format!("{}: {}", comillas(k), a_compacto(val)))
                .collect();
            format!("{{{}}}", partes.join(", "))
        }
    }
}

fn repr_str(s: &str) -> String {
    let mut out = String::from("'");
    for c in s.chars() {
        match c {
            '\'' => out.push_str("\\'"),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || (c as u32) == 0x7f => {
                out.push_str(&format!("\\x{:02x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push('\'');
    out
}

/// `repr()` de Python para un Json (lo que imprime `str()` de listas/dicts).
pub fn py_repr(v: &Json) -> String {
    match v {
        Json::Str(s) => repr_str(s),
        Json::Arr(a) => {
            let partes: Vec<String> = a.iter().map(py_repr).collect();
            format!("[{}]", partes.join(", "))
        }
        Json::Obj(o) => {
            let partes: Vec<String> = o
                .iter()
                .map(|(k, val)| format!("{}: {}", repr_str(k), py_repr(val)))
                .collect();
            format!("{{{}}}", partes.join(", "))
        }
        Json::Null => "None".to_string(),
        Json::Bool(b) => if *b { "True" } else { "False" }.to_string(),
        Json::Num(n) => n.clone(),
    }
}

/// `str(v)` de Python para los valores de un registro del censo.
pub fn display_py(v: &Json) -> String {
    match v {
        Json::Str(s) => s.clone(),
        _ => py_repr(v),
    }
}

fn civil_desde_dias(dias: i64) -> (i64, u32, u32) {
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let anio = if m <= 2 { y + 1 } else { y };
    (anio, m, d)
}

fn offset_local_segundos() -> i64 {
    if let Ok(o) = Command::new("date")
        .args(["+%z"])
        .stdin(Stdio::null())
        .output()
    {
        let s = String::from_utf8_lossy(&o.stdout);
        let s = s.trim();
        if s.len() == 5 {
            let signo: i64 = if s.starts_with('-') { -1 } else { 1 };
            if let (Ok(h), Ok(m)) = (s[1..3].parse::<i64>(), s[3..5].parse::<i64>()) {
                return signo * (h * 3600 + m * 60);
            }
        }
    }
    0
}

/// Marca ISO-8601 con zona y milisegundos, como `ahora_iso` del Python.
pub fn ahora_iso() -> String {
    let ahora = std::time::SystemTime::now();
    let (secs, millis) = match ahora.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => (d.as_secs() as i64, d.subsec_millis()),
        Err(_) => (0, 0),
    };
    let offset = offset_local_segundos();
    let local = secs + offset;
    let dias = local.div_euclid(86_400);
    let dia_secs = local.rem_euclid(86_400);
    let (anio, mes, dia) = civil_desde_dias(dias);
    let (hh, mm, ss) = (dia_secs / 3600, (dia_secs % 3600) / 60, dia_secs % 60);
    let signo = if offset < 0 { '-' } else { '+' };
    let ao = offset.abs();
    format!(
        "{anio:04}-{mes:02}-{dia:02}T{hh:02}:{mm:02}:{ss:02}.{millis:03}{signo}{:02}:{:02}",
        ao / 3600,
        (ao % 3600) / 60
    )
}

fn bytes_aleatorios(n: usize) -> Vec<u8> {
    let mut buf = vec![0u8; n];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        if f.read_exact(&mut buf).is_ok() {
            return buf;
        }
    }
    // Repliegue: reloj y pid mezclados (suficiente para ids y jitter propios).
    let semilla = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() ^ (d.subsec_nanos() as u64) ^ ((std::process::id() as u64) << 32))
        .unwrap_or(0x9E3779B97F4A7C15);
    let mut x = semilla | 1;
    for b in buf.iter_mut() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *b = (x >> 32) as u8;
    }
    buf
}

pub fn uuid4() -> String {
    let mut b = bytes_aleatorios(16);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: Vec<String> = b.iter().map(|x| format!("{x:02x}")).collect();
    let unido = hex.concat();
    format!(
        "{}-{}-{}-{}-{}",
        &unido[0..8],
        &unido[8..12],
        &unido[12..16],
        &unido[16..20],
        &unido[20..32]
    )
}

fn uniforme_0_1() -> f64 {
    let b = bytes_aleatorios(8);
    let mut arr = [0u8; 8];
    arr.copy_from_slice(&b);
    (u64::from_le_bytes(arr) as f64) / (u64::MAX as f64)
}

/// Espera exponencial (1, 2, 4, 8 s) con jitter de ±10 %; intento empieza en 0.
pub fn backoff_segundos(intento: i32, base: f64, jitter: bool) -> f64 {
    let mut espera = base * (2f64.powi(intento.max(0)));
    if jitter {
        espera *= 0.9 + uniforme_0_1() * 0.2;
    }
    (espera * 1000.0).round_ties_even() / 1000.0
}

/// Log JSONL: una línea por evento, con ts, run_id, nivel y evento.
#[derive(Debug, Clone)]
pub struct Registro {
    pub ruta: PathBuf,
    pub nivel: String,
    pub run_id: String,
}

impl Registro {
    pub fn nuevo(ruta: &Path, nivel: &str) -> Result<Registro, String> {
        if orden_nivel(nivel).is_none() {
            return Err(format!("nivel inválido: {nivel}"));
        }
        if let Some(padre) = ruta.parent() {
            if !padre.as_os_str().is_empty() {
                std::fs::create_dir_all(padre).map_err(|e| e.to_string())?;
            }
        }
        Ok(Registro {
            ruta: ruta.to_path_buf(),
            nivel: nivel.to_string(),
            run_id: uuid4(),
        })
    }

    pub fn con_run_id(ruta: &Path, nivel: &str, run_id: &str) -> Result<Registro, String> {
        let mut r = Registro::nuevo(ruta, nivel)?;
        r.run_id = run_id.to_string();
        Ok(r)
    }

    pub fn escribe(&self, nivel: &str, evento: &str, campos: &[(&str, Json)]) {
        let Some(orden_linea) = orden_nivel(nivel) else { return };
        let Some(orden_min) = orden_nivel(&self.nivel) else { return };
        if orden_linea < orden_min {
            return;
        }
        let mut pares: Vec<(String, Json)> = vec![
            ("ts".to_string(), Json::str(ahora_iso())),
            ("run_id".to_string(), Json::str(self.run_id.clone())),
            ("nivel".to_string(), Json::str(nivel.to_string())),
            ("evento".to_string(), Json::str(evento.to_string())),
        ];
        for (k, v) in campos {
            if *v != Json::Null {
                pares.push(((*k).to_string(), (*v).clone()));
            }
        }
        let linea = a_compacto(&Json::Obj(pares));
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&self.ruta) {
            let _ = writeln!(f, "{linea}");
        }
    }

    pub fn info(&self, evento: &str, campos: &[(&str, Json)]) {
        self.escribe("INFO", evento, campos);
    }
    pub fn warn(&self, evento: &str, campos: &[(&str, Json)]) {
        self.escribe("WARN", evento, campos);
    }
    pub fn error(&self, evento: &str, campos: &[(&str, Json)]) {
        self.escribe("ERROR", evento, campos);
    }
}

enum ResultadoCorrida {
    Ok(i32, String, String),
    Timeout,
    SinLanzar(String),
}

fn correr_con_timeout(cmd: &[String], timeout: f64) -> ResultadoCorrida {
    if cmd.is_empty() {
        return ResultadoCorrida::SinLanzar("comando vacío".to_string());
    }
    let limite = if timeout.is_finite() && timeout > 0.0 {
        Duration::from_secs_f64(timeout)
    } else {
        Duration::ZERO
    };
    let mut comando = Command::new(&cmd[0]);
    comando
        .args(&cmd[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut hijo = match comando.spawn() {
        Ok(h) => h,
        Err(e) => return ResultadoCorrida::SinLanzar(e.to_string()),
    };
    let mut so = hijo.stdout.take();
    let mut se = hijo.stderr.take();
    let th_out = std::thread::spawn(move || {
        let mut b = Vec::new();
        if let Some(s) = so.as_mut() {
            let _ = s.read_to_end(&mut b);
        }
        b
    });
    let th_err = std::thread::spawn(move || {
        let mut b = Vec::new();
        if let Some(s) = se.as_mut() {
            let _ = s.read_to_end(&mut b);
        }
        b
    });
    let inicio = Instant::now();
    let estado = loop {
        match hijo.try_wait() {
            Ok(Some(e)) => break Some(e),
            Ok(None) => {
                if inicio.elapsed() > limite {
                    let _ = hijo.kill();
                    let _ = hijo.wait();
                    break None;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => break None,
        }
    };
    let out = th_out.join().unwrap_or_default();
    let err = th_err.join().unwrap_or_default();
    match estado {
        Some(e) => {
            let codigo = match e.code() {
                Some(c) => c,
                None => {
                    #[cfg(unix)]
                    {
                        use std::os::unix::process::ExitStatusExt;
                        match e.signal() {
                            Some(s) => -s,
                            None => -1,
                        }
                    }
                    #[cfg(not(unix))]
                    {
                        -1
                    }
                }
            };
            ResultadoCorrida::Ok(
                codigo,
                String::from_utf8_lossy(&out).to_string(),
                String::from_utf8_lossy(&err).to_string(),
            )
        }
        None => ResultadoCorrida::Timeout,
    }
}

/// Ejecuta `cmd` con tiempo máximo y reintentos. Devuelve (código, salida).
/// Solo se reintenta si el comando falla o se agota el tiempo. El código final
/// puede ser -1 (timeout agotado tras todos los intentos).
pub fn ejecuta(
    cmd: &[String],
    registro: &Registro,
    max_reintentos: u32,
    timeout: f64,
    dormir: &dyn Fn(f64),
) -> (i32, String) {
    let cmd0 = cmd.first().cloned().unwrap_or_default();
    let mut ultimo = "sin intentos".to_string();
    for intento in 0..max_reintentos {
        let inicio = Instant::now();
        match correr_con_timeout(cmd, timeout) {
            ResultadoCorrida::Ok(codigo, salida, err) => {
                let ms = inicio.elapsed().as_millis() as i64;
                registro.info(
                    "comando",
                    &[
                        ("intento", Json::int(intento as i64 + 1)),
                        ("cmd", Json::str(cmd0.clone())),
                        ("ms", Json::int(ms)),
                        ("salida", Json::int(codigo as i64)),
                    ],
                );
                if codigo == 0 {
                    return (0, salida);
                }
                ultimo = err.trim().chars().take(200).collect();
            }
            ResultadoCorrida::Timeout => {
                ultimo = format!("tiempo máximo agotado ({}s)", py_str_f64(timeout));
                registro.warn(
                    "timeout",
                    &[
                        ("intento", Json::int(intento as i64 + 1)),
                        ("cmd", Json::str(cmd0.clone())),
                    ],
                );
            }
            ResultadoCorrida::SinLanzar(e) => {
                ultimo = e.chars().take(200).collect();
                registro.warn(
                    "error_lanzamiento",
                    &[
                        ("intento", Json::int(intento as i64 + 1)),
                        ("cmd", Json::str(cmd0.clone())),
                        ("detalle", Json::str(ultimo.clone())),
                    ],
                );
            }
        }
        if intento + 1 < max_reintentos {
            let pausa = backoff_segundos(intento as i32, BASE_BACKOFF, true);
            registro.warn(
                "reintento",
                &[
                    ("intento", Json::int(intento as i64 + 1)),
                    ("espera_s", Json::Num(py_str_f64(pausa))),
                ],
            );
            dormir(pausa);
        }
    }
    registro.error(
        "comando_fallido",
        &[
            ("cmd", Json::str(cmd0)),
            ("detalle", Json::str(ultimo.clone())),
        ],
    );
    (-1, ultimo)
}

pub fn sha256_de(ruta: &Path) -> Option<String> {
    std::fs::read(ruta).ok().map(|d| sha256(&d))
}

/// Estado parcial en disco: se escribe entero y se renombra (nunca a medias).
#[derive(Debug, Clone)]
pub struct Checkpoint {
    pub ruta: PathBuf,
}

impl Checkpoint {
    pub fn nuevo(ruta: &Path) -> Checkpoint {
        Checkpoint {
            ruta: ruta.to_path_buf(),
        }
    }
    pub fn guarda(&self, estado: &Json) -> std::io::Result<()> {
        if let Some(padre) = self.ruta.parent() {
            if !padre.as_os_str().is_empty() {
                std::fs::create_dir_all(padre)?;
            }
        }
        let tmp = PathBuf::from(format!("{}.tmp", self.ruta.to_string_lossy()));
        std::fs::write(&tmp, format!("{}\n", estado.to_pretty()))?;
        std::fs::rename(&tmp, &self.ruta)
    }
    pub fn carga(&self) -> Json {
        if !self.ruta.exists() {
            return Json::Obj(vec![]);
        }
        std::fs::read_to_string(&self.ruta)
            .ok()
            .and_then(|t| Json::parse(&t))
            .unwrap_or_else(|| Json::Obj(vec![]))
    }
}

fn valor_clave<'a>(registro: &'a Json, clave: &str) -> Option<String> {
    match registro.get(clave)? {
        Json::Str(s) if !s.is_empty() => Some(s.clone()),
        Json::Num(n) if n.parse::<f64>().map(|x| x != 0.0).unwrap_or(false) => Some(n.clone()),
        Json::Bool(true) => Some("true".to_string()),
        _ => None,
    }
}

/// Une por clave conservando el registro más reciente (los nuevos ganan).
pub fn combina(base: &[Json], nuevos: &[Json], clave: &str) -> Vec<Json> {
    let mut por_clave: Vec<(String, Json)> = Vec::new();
    let insertar = |registro: &Json, por_clave: &mut Vec<(String, Json)>| {
        if let Some(k) = valor_clave(registro, clave) {
            if let Some(pos) = por_clave.iter().position(|(ek, _)| *ek == k) {
                por_clave[pos].1 = registro.clone();
            } else {
                por_clave.push((k, registro.clone()));
            }
        }
    };
    for r in base {
        insertar(r, &mut por_clave);
    }
    for r in nuevos {
        insertar(r, &mut por_clave);
    }
    por_clave.into_iter().map(|(_, v)| v).collect()
}

/// El `gh` del PATH si está y es ejecutable (como `shutil.which`).
pub fn gh_programa() -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidato = dir.join("gh");
        if candidato.is_file() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let ejecutable = std::fs::metadata(&candidato)
                    .map(|m| m.permissions().mode() & 0o111 != 0)
                    .unwrap_or(false);
                if ejecutable {
                    return Some(candidato);
                }
            }
            #[cfg(not(unix))]
            {
                return Some(candidato);
            }
        }
    }
    None
}

pub fn gh_disponible() -> bool {
    gh_programa().is_some()
}

/// JSON de la API de GitHub con `gh` (ya autenticado), o None si falla.
pub fn gh_api(ruta: &str) -> Option<Json> {
    let programa = gh_programa()?;
    let salida = Command::new(programa)
        .args(["api", ruta])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !salida.status.success() {
        return None;
    }
    Json::parse(&String::from_utf8_lossy(&salida.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporal(tag: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("censo-motor-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        base
    }

    #[test]
    fn backoff_sin_jitter_es_exponencial() {
        assert_eq!(backoff_segundos(0, 1.0, false), 1.0);
        assert_eq!(backoff_segundos(1, 1.0, false), 2.0);
        assert_eq!(backoff_segundos(3, 1.0, false), 8.0);
        assert_eq!(backoff_segundos(-2, 1.0, false), 1.0);
    }

    #[test]
    fn backoff_con_jitter_queda_en_la_banda() {
        for intento in 0..6 {
            let base = 2f64.powi(intento);
            for _ in 0..10 {
                let v = backoff_segundos(intento, 1.0, true);
                assert!(v >= base * 0.9 - 0.001 && v <= base * 1.1 + 0.001, "intento {intento} -> {v}");
            }
        }
    }

    #[test]
    fn el_registro_filtra_por_nivel_y_escribio_jsonl() {
        let base = temporal("registro");
        let ruta = base.join("sub/log.jsonl");
        let r = Registro::nuevo(&ruta, "WARN").unwrap();
        r.info("filtrado", &[("x", Json::int(1))]);
        assert!(!ruta.exists());
        r.warn("aviso", &[("detalle", Json::str("hola")), ("nada", Json::Null)]);
        r.error("fallo", &[("codigo", Json::int(-1))]);
        let texto = std::fs::read_to_string(&ruta).unwrap();
        let lineas: Vec<&str> = texto.lines().collect();
        assert_eq!(lineas.len(), 2);
        let primera = Json::parse(lineas[0]).unwrap();
        assert_eq!(primera.get("nivel"), Some(&Json::str("WARN")));
        assert_eq!(primera.get("evento"), Some(&Json::str("aviso")));
        assert_eq!(primera.get("detalle"), Some(&Json::str("hola")));
        assert_eq!(primera.get("nada"), None);
        let ts = primera.get("ts").and_then(|v| v.as_str()).unwrap_or("");
        assert!(ts.len() >= 23 && ts.contains('T'), "ts={ts}");
        assert_eq!(r.run_id.len(), 36);
        assert_eq!(&r.run_id[14..15], "4");
        assert!(Registro::nuevo(&ruta, "MALO").is_err());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn ejecuta_reintenta_y_devuelve_menos_uno() {
        let base = temporal("ejecuta");
        let ruta = base.join("log.jsonl");
        let reg = Registro::nuevo(&ruta, "DEBUG").unwrap();
        let pausas: std::cell::RefCell<Vec<f64>> = std::cell::RefCell::new(Vec::new());
        let dormir = |s: f64| pausas.borrow_mut().push(s);
        let cmd: Vec<String> = vec![
            "python3".into(),
            "-c".into(),
            "import sys; print('salida'); print('err fail', file=sys.stderr); sys.exit(3)".into(),
        ];
        let (codigo, salida) = ejecuta(&cmd, &reg, 2, 30.0, &dormir);
        assert_eq!(codigo, -1);
        assert_eq!(salida, "err fail");
        assert_eq!(pausas.borrow().len(), 1);
        let ok = ejecuta(
            &["python3".into(), "-c".into(), "print('bien')".into()],
            &reg,
            2,
            30.0,
            &dormir,
        );
        assert_eq!(ok, (0, "bien\n".to_string()));
        let texto = std::fs::read_to_string(&ruta).unwrap();
        assert!(texto.contains("\"evento\": \"comando_fallido\""));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn ejecuta_timeout_y_sin_lanzar() {
        let base = temporal("timeout");
        let ruta = base.join("log.jsonl");
        let reg = Registro::nuevo(&ruta, "INFO").unwrap();
        let cmd: Vec<String> = vec![
            "python3".into(),
            "-c".into(),
            "import time; time.sleep(10)".into(),
        ];
        let (codigo, salida) = ejecuta(&cmd, &reg, 1, 0.3, &|_| {});
        assert_eq!(codigo, -1);
        assert_eq!(salida, "tiempo máximo agotado (0.3s)");
        let (codigo2, _) = ejecuta(&["/no/existe-xyz".into()], &reg, 1, 5.0, &|_| {});
        assert_eq!(codigo2, -1);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn checkpoint_roundtrip_y_sha() {
        let base = temporal("checkpoint");
        let ruta = base.join("cp.json");
        let cp = Checkpoint::nuevo(&ruta);
        assert_eq!(cp.carga(), Json::Obj(vec![]));
        let estado = Json::obj(vec![
            ("comando", Json::Arr(vec![Json::str("echo"), Json::str("hola")])),
            ("codigo", Json::int(0)),
        ]);
        cp.guarda(&estado).unwrap();
        assert!(!base.join("cp.json.tmp").exists());
        assert_eq!(cp.carga(), estado);
        let fichero = base.join("datos.txt");
        std::fs::write(&fichero, b"abc").unwrap();
        assert_eq!(
            sha256_de(&fichero).as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn combina_los_nuevos_ganan_sin_duplicados() {
        let reg = |recurso: &str, v: i64| {
            Json::obj(vec![
                ("recurso", Json::str(recurso.to_string())),
                ("v", Json::int(v)),
            ])
        };
        let base = vec![reg("a", 1), reg("b", 2), reg("", 9)];
        let nuevos = vec![reg("a", 10), reg("c", 3)];
        let salida = combina(&base, &nuevos, "recurso");
        assert_eq!(salida.len(), 3);
        assert_eq!(salida[0].get("v"), Some(&Json::int(10)));
        assert_eq!(salida[1].get("recurso"), Some(&Json::str("b")));
        assert_eq!(salida[2].get("recurso"), Some(&Json::str("c")));
    }

    #[test]
    fn el_compacto_iguala_a_dumps() {
        let v = Json::obj(vec![
            ("ts", Json::str("t")),
            ("espera_s", Json::Num(py_str_f64(1.0))),
            ("lista", Json::Arr(vec![Json::int(1), Json::str("á")])),
            ("nada", Json::Null),
        ]);
        assert_eq!(
            a_compacto(&v),
            "{\"ts\": \"t\", \"espera_s\": 1.0, \"lista\": [1, \"á\"], \"nada\": null}"
        );
        assert_eq!(py_str_f64(120.0), "120.0");
        assert_eq!(py_str_f64(0.3), "0.3");
        assert_eq!(display_py(&Json::Bool(true)), "True");
        assert_eq!(display_py(&Json::Null), "None");
    }
}

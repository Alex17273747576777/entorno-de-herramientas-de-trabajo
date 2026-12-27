//! escanear.rs · escaneo previo del entorno, obligatorio antes de cualquier tarea.
//!
//! Par Rust de `equipo/habilidades/escanear.py` (misma salida y mismo código de
//! salida sobre el alcance declarado abajo).
//! Qué hace: mide la caja de entrega (MB y ficheros, con las exclusiones de
//! siempre), si está el taller en `/var/tmp/taller`, el JDK, las plataformas
//! del SDK, qué claves hay guardadas y qué scripts del kit tienen autoprueba;
//! imprime el veredicto, compara con la línea base si se pide `--comparar`, y
//! guarda la línea base nueva en `.estado-entorno.json`, el mismo fichero que
//! usa el Python (en `equipo/habilidades/`).
//! Qué no hace: no inventa —lo que no está se dice AUSENTE igual que allí— y no
//! monta nada: los bloqueos se anuncian, no se reparan.
//! Desviaciones declaradas frente al Python:
//! - El kit (`equipo/habilidades/`) y su línea base se resuelven desde el
//!   ejecutable (`taller-rust/bin/../../equipo/habilidades`, o la carpeta del
//!   propio binario si ahí vive); el Python usa el directorio del script.
//! - La fecha local se pide a `date +%Y-%m-%dT%H:%M:%S%:z` y, si falla, se
//!   calcula en UTC; el Python usa la zona local del sistema directamente.
//! - Una línea base con JSON inválido se trata como vacía al comparar (el
//!   Python tronaría), y una salida de `java -version` vacía da línea vacía
//!   (el Python tronaría con `IndexError`).
//! - Las claves se comprueban leyendo `~/.config/sesion/tokens.json` directamente
//!   (presencia y no vacío), sin importar `tokens.py`: el resultado booleano es
//!   el mismo; los valores jamás se imprimen ni se copian.
//! Uso: escanear [--comparar] | --autoprueba
//! Salida: 0 = todo listo · 1 = avisos (se puede trabajar) · 2 = bloqueante

use std::path::{Component, Path, PathBuf};
use std::process::Command;

const LIMITE_MB: u64 = 128;
const LIMITE_FICHEROS: u64 = 10_000;

/// La docstring del Python, tal cual: `--help` la imprime y sale 0.
const AYUDA: &str = r#"ESCANEO PREVIO · obligatorio antes de cualquier tarea.

Existe porque el entorno se reinicia (ya van 5 veces) y cada reinicio me obligaba a redescubrir
a mano lo mismo: si hay taller, si hay JDK, si el SDK volvió a /home/user, qué claves sirven.
Redescubrirlo a mano cuesta minutos y, peor, se olvida un renglón — y el renglón olvidado es
siempre el que rompe el turno.

No inventa: mide. Si algo no está, lo dice AUSENTE en vez de suponerlo.

Uso:
    python3 escanear.py                # escaneo + guarda línea base
    python3 escanear.py --comparar     # escaneo + diferencias con la última línea base
    python3 escanear.py --autoprueba   # se prueba a sí mismo

Salida: 0 = todo listo · 1 = avisos (se puede trabajar) · 2 = bloqueante (hay que montar entorno)
"#;

#[derive(Debug, Clone)]
pub struct Ctx {
    pub caja: PathBuf,
    pub taller: PathBuf,
    pub sdk: PathBuf,
    pub linea_base: PathBuf,
    pub kit: PathBuf,
    pub tokens_kit: PathBuf,
}

impl Ctx {
    pub fn por_defecto() -> Self {
        let casa = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let kit = resolver_kit();
        let repo = kit
            .parent()
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf())
            .unwrap_or_default();
        Ctx {
            caja: casa,
            taller: PathBuf::from("/var/tmp/taller"),
            sdk: PathBuf::from("/var/tmp/android-sdk"),
            linea_base: kit.join(".estado-entorno.json"),
            kit: kit.clone(),
            tokens_kit: repo.join("proyectos/equipo/herramientas"),
        }
    }
}

fn resolver_kit() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("escanear.py").exists() {
                let n = normalizar(dir);
                if n.join("escanear.py").exists() {
                    return n;
                }
                return dir.to_path_buf();
            }
            let candidato = normalizar(&dir.join("../../equipo/habilidades"));
            if candidato.join("escanear.py").exists() {
                return candidato;
            }
        }
    }
    let relativo = PathBuf::from("equipo/habilidades");
    if relativo.join("escanear.py").exists() || relativo.is_dir() {
        return relativo;
    }
    relativo
}

/// Normaliza `.` y `..` léxicamente.
pub fn normalizar(ruta: &Path) -> PathBuf {
    let mut partes: Vec<std::ffi::OsString> = Vec::new();
    let mut absoluta = false;
    for c in ruta.components() {
        match c {
            Component::RootDir => absoluta = true,
            Component::CurDir => {}
            Component::ParentDir => {
                let ultimo_es_normal = partes.last().map(|p| p != "..").unwrap_or(false);
                if ultimo_es_normal {
                    partes.pop();
                } else if !absoluta {
                    partes.push("..".into());
                }
            }
            Component::Normal(n) => partes.push(n.to_os_string()),
            Component::Prefix(p) => partes.push(p.as_os_str().to_os_string()),
        }
    }
    let mut out = PathBuf::new();
    if absoluta {
        out.push("/");
    }
    for p in partes {
        out.push(p);
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

/// `round(x, 1)` de Python: redondeo al par en los empates.
pub fn redondea1(x: f64) -> f64 {
    (x * 10.0).round_ties_even() / 10.0
}

/// Cómo escribe Python un float redondeado a 1 decimal (en `print` y en JSON):
/// siempre con un decimal (`128.0`, no `128`).
pub fn py_float1(x: f64) -> String {
    format!("{x:.1}")
}

fn nombre_excluido(nombre: &str, excluidos: &[&str]) -> bool {
    excluidos.contains(&nombre)
}

/// Recorre como `os.walk` sin seguir enlaces a directorios: los directorios
/// excluidos por nombre no se bajan; las entradas que no son directorio (tras
/// seguir el enlace para clasificar) cuentan como fichero.
fn acumular(
    dir: &Path,
    excluidos: &[&str],
    tam_mb: &mut u64,
    contar: &mut u64,
    medir_tamano: bool,
    medir_cuenta: bool,
) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entrada in rd.flatten() {
        let ruta = entrada.path();
        let nombre = entrada.file_name().to_string_lossy().to_string();
        // Clasifica con el tipo del dirent (como os.walk): solo los enlaces
        // necesitan un stat para saber si apuntan a un directorio.
        let ft = entrada.file_type();
        let es_dir_real = ft.as_ref().map(|t| t.is_dir()).unwrap_or(false);
        let es_enlace_a_dir = !es_dir_real
            && ft.as_ref().map(|t| t.is_symlink()).unwrap_or(false)
            && ruta.is_dir();
        if es_dir_real || es_enlace_a_dir {
            if nombre_excluido(&nombre, excluidos) {
                continue;
            }
            if es_dir_real {
                acumular(&ruta, excluidos, tam_mb, contar, medir_tamano, medir_cuenta);
            }
            // Enlace a directorio: os.walk lo lista pero no baja (followlinks=False).
        } else {
            if medir_cuenta {
                *contar += 1;
            }
            if medir_tamano {
                if let Ok(m) = std::fs::metadata(&ruta) {
                    *tam_mb += m.len();
                }
            }
        }
    }
}

pub fn tamano_mb(ruta: &Path) -> f64 {
    if !ruta.exists() {
        return 0.0;
    }
    let mut total: u64 = 0;
    let mut n: u64 = 0;
    acumular(
        ruta,
        &["__pycache__", "node_modules", ".git", "build", "dist", ".gradle"],
        &mut total,
        &mut n,
        true,
        false,
    );
    redondea1(total as f64 / (1024.0 * 1024.0))
}

pub fn contar_ficheros(ruta: &Path) -> u64 {
    if !ruta.exists() {
        return 0;
    }
    let mut total: u64 = 0;
    let mut n: u64 = 0;
    acumular(ruta, &["__pycache__", ".git"], &mut total, &mut n, false, true);
    n
}

fn salida_version(programa: &Path) -> (String, String) {
    match Command::new(programa)
        .arg("-version")
        .stdin(std::process::Stdio::null())
        .output()
    {
        Ok(o) => (
            String::from_utf8_lossy(&o.stdout).to_string(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        ),
        Err(_) => (String::new(), String::new()),
    }
}

fn primera_linea(texto: &str) -> String {
    texto.lines().next().unwrap_or("").to_string()
}

fn cual_java() -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidato = dir.join("java");
        if candidato.is_file() {
            let ejecutable = {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    std::fs::metadata(&candidato)
                        .map(|m| m.permissions().mode() & 0o111 != 0)
                        .unwrap_or(false)
                }
                #[cfg(not(unix))]
                {
                    true
                }
            };
            if ejecutable {
                return Some(candidato);
            }
        }
    }
    None
}

pub fn java_21() -> (bool, String) {
    for candidato in [
        "/usr/lib/jvm/java-21-openjdk-amd64/bin/java",
        "/usr/lib/jvm/java-17-openjdk-amd64/bin/java",
    ] {
        let p = Path::new(candidato);
        if p.exists() {
            let (out, err) = salida_version(p);
            let texto = if err.is_empty() { out } else { err };
            return (true, primera_linea(&texto));
        }
    }
    if let Some(r) = cual_java() {
        let (out, err) = salida_version(&r);
        let texto = if err.is_empty() { out } else { err };
        return (true, format!("{} (¡no es 17/21!)", primera_linea(&texto)));
    }
    (false, "AUSENTE".to_string())
}

pub fn plataformas(ctx: &Ctx) -> Vec<String> {
    let p = ctx.sdk.join("platforms");
    if !p.exists() {
        return Vec::new();
    }
    let mut nombres = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&p) {
        for e in rd.flatten() {
            let ruta = e.path();
            let es_enlace = e.file_type().map(|t| t.is_symlink()).unwrap_or(false);
            if ruta.is_dir() || es_enlace {
                nombres.push(e.file_name().to_string_lossy().to_string());
            }
        }
    }
    nombres.sort();
    nombres
}

// --- JSON mínimo (leer la línea base y el almacén de claves) -----------------

#[derive(Debug, Clone, PartialEq)]
enum Valor {
    Obj(Vec<(String, Valor)>),
    Arr(Vec<Valor>),
    Str(String),
    Otro(String),
}

struct Lector<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Lector<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn valor(&mut self) -> Option<Valor> {
        self.ws();
        match *self.b.get(self.i)? {
            b'{' => {
                self.i += 1;
                let mut obj = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Some(Valor::Obj(obj));
                }
                loop {
                    self.ws();
                    let clave = self.cadena()?;
                    self.ws();
                    if self.b.get(self.i) != Some(&b':') {
                        return None;
                    }
                    self.i += 1;
                    let v = self.valor()?;
                    obj.push((clave, v));
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Some(Valor::Obj(obj));
                        }
                        _ => return None,
                    }
                }
            }
            b'[' => {
                self.i += 1;
                let mut arr = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Some(Valor::Arr(arr));
                }
                loop {
                    arr.push(self.valor()?);
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Some(Valor::Arr(arr));
                        }
                        _ => return None,
                    }
                }
            }
            b'"' => Some(Valor::Str(self.cadena()?)),
            _ => {
                let inicio = self.i;
                while self.i < self.b.len()
                    && !matches!(self.b[self.i], b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r')
                {
                    self.i += 1;
                }
                if self.i == inicio {
                    return None;
                }
                Some(Valor::Otro(String::from_utf8_lossy(&self.b[inicio..self.i]).to_string()))
            }
        }
    }
    fn hex4(&mut self) -> Option<u32> {
        if self.i + 4 > self.b.len() {
            return None;
        }
        let s = std::str::from_utf8(&self.b[self.i..self.i + 4]).ok()?;
        let v = u32::from_str_radix(s, 16).ok()?;
        self.i += 4;
        Some(v)
    }
    fn cadena(&mut self) -> Option<String> {
        if self.b.get(self.i) != Some(&b'"') {
            return None;
        }
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let c = *self.b.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return Some(String::from_utf8_lossy(&out).to_string()),
                b'\\' => {
                    let e = *self.b.get(self.i)?;
                    self.i += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'b' => out.push(0x08),
                        b'f' => out.push(0x0c),
                        b'u' => {
                            let mut cp = self.hex4()?;
                            if (0xD800..0xDC00).contains(&cp)
                                && self.b.get(self.i) == Some(&b'\\')
                                && self.b.get(self.i + 1) == Some(&b'u')
                            {
                                self.i += 2;
                                let lo = self.hex4()?;
                                if (0xDC00..0xE000).contains(&lo) {
                                    cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                }
                            }
                            let ch = char::from_u32(cp).unwrap_or('\u{FFFD}');
                            let mut tmp = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut tmp).as_bytes());
                        }
                        otro => out.push(otro),
                    }
                }
                _ => out.push(c),
            }
        }
    }
}

fn parsear_json(texto: &str) -> Option<Valor> {
    let mut lx = Lector {
        b: texto.as_bytes(),
        i: 0,
    };
    let v = lx.valor()?;
    lx.ws();
    if lx.i == lx.b.len() {
        Some(v)
    } else {
        None
    }
}

fn obtener<'a>(v: &'a Valor, clave: &str) -> Option<&'a Valor> {
    if let Valor::Obj(campos) = v {
        campos.iter().find(|(k, _)| k == clave).map(|(_, val)| val)
    } else {
        None
    }
}

/// Verdadero al estilo Python para los valores de un JSON.
fn verdadero(v: &Valor) -> bool {
    match v {
        Valor::Str(s) => !s.is_empty(),
        Valor::Arr(a) => !a.is_empty(),
        Valor::Obj(o) => !o.is_empty(),
        Valor::Otro(t) => match t.as_str() {
            "true" => true,
            "false" | "null" => false,
            otro => otro.parse::<f64>().map(|n| n != 0.0).unwrap_or(false),
        },
    }
}

/// `repr()` de Python para los valores de la línea base anterior.
fn py_repr(v: &Valor) -> String {
    match v {
        Valor::Str(s) => py_repr_str(s),
        Valor::Arr(a) => {
            let partes: Vec<String> = a.iter().map(py_repr).collect();
            format!("[{}]", partes.join(", "))
        }
        Valor::Obj(o) => {
            let partes: Vec<String> = o
                .iter()
                .map(|(k, val)| format!("{}: {}", py_repr_str(k), py_repr(val)))
                .collect();
            format!("{{{}}}", partes.join(", "))
        }
        Valor::Otro(t) => match t.as_str() {
            "true" => "True".to_string(),
            "false" => "False".to_string(),
            "null" => "None".to_string(),
            otro => otro.to_string(),
        },
    }
}

fn py_repr_str(s: &str) -> String {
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

fn es_numero(v: &Valor) -> Option<f64> {
    if let Valor::Otro(t) = v {
        if matches!(t.as_str(), "true" | "false" | "null") {
            return None;
        }
        return t.parse::<f64>().ok();
    }
    None
}

// --- Claves y herramientas -----------------------------------------------------

/// Presencia (no vacío) de cada clave en el almacén local, como `tokens.leer`.
/// Devuelve la lista ordenada que usa el Python; vacía si no hay `tokens.py`.
pub fn claves(ctx: &Ctx) -> Vec<(String, bool)> {
    if !ctx.tokens_kit.join("tokens.py").exists() {
        return Vec::new();
    }
    let casa = std::env::var_os("HOME").map(PathBuf::from);
    let ruta_almacen = casa.map(|c| c.join(".config/sesion/tokens.json"));
    let datos: Option<Valor> = ruta_almacen.and_then(|r| {
        if !r.exists() {
            return None;
        }
        let texto = std::fs::read_to_string(&r).ok()?;
        parsear_json(&texto)
    });
    ["github_fino", "gitlab", "codeberg"]
        .iter()
        .map(|nombre| {
            let presente = datos
                .as_ref()
                .and_then(|d| obtener(d, nombre))
                .map(verdadero)
                .unwrap_or(false);
            ((*nombre).to_string(), presente)
        })
        .collect()
}

/// `{stem: tiene_autoprueba}` sobre los `.py` del kit, en el orden del
/// directorio (el de `glob` en Python), fuera `tokens` y `__init__`.
pub fn herramientas(ctx: &Ctx) -> Vec<(String, bool)> {
    if !ctx.kit.exists() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&ctx.kit) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "py").unwrap_or(false) {
                if let Some(stem) = p.file_stem().map(|s| s.to_string_lossy().to_string()) {
                    if stem == "tokens" || stem == "__init__" {
                        continue;
                    }
                    let tiene = std::fs::read(&p)
                        .map(|b| String::from_utf8_lossy(&b).contains("--autoprueba"))
                        .unwrap_or(false);
                    out.push((stem, tiene));
                }
            }
        }
    }
    out
}

// --- Escaneo -------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Estado {
    pub fecha: String,
    pub caja_mb: f64,
    pub caja_pct_mb: f64,
    pub caja_ficheros: u64,
    pub caja_pct_ficheros: f64,
    pub taller: bool,
    pub jdk: String,
    pub jdk_ok: bool,
    pub plataformas: Vec<String>,
    pub claves: Vec<(String, bool)>,
    pub herramientas_lista: Vec<(String, bool)>,
}

fn fecha_local() -> String {
    if let Ok(o) = Command::new("date")
        .args(["+%Y-%m-%dT%H:%M:%S%:z"])
        .stdin(std::process::Stdio::null())
        .output()
    {
        let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if s.len() >= 20 && s.contains('T') {
            return s;
        }
    }
    // UTC desde el reloj del sistema (civil desde días, algoritmo de Hinnant).
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let dias = secs.div_euclid(86_400);
    let dia_secs = secs.rem_euclid(86_400);
    let (hh, mm, ss) = (dia_secs / 3600, (dia_secs % 3600) / 60, dia_secs % 60);
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let anio = if m <= 2 { y + 1 } else { y };
    format!("{anio:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}+00:00")
}

pub fn escanear(ctx: &Ctx) -> (Estado, Vec<String>, Vec<String>) {
    let mut avisos: Vec<String> = Vec::new();
    let mut bloqueos: Vec<String> = Vec::new();

    let mb = tamano_mb(&ctx.caja);
    let fich = contar_ficheros(&ctx.caja);
    let pct_mb = 100.0 * mb / LIMITE_MB as f64;
    let pct_f = 100.0 * fich as f64 / LIMITE_FICHEROS as f64;
    if mb >= LIMITE_MB as f64 * 0.9 || fich >= (LIMITE_FICHEROS as f64 * 0.9) as u64 {
        bloqueos.push(format!("caja de entrega al borde: {} MB / {} ficheros", py_float1(mb), fich));
    } else if mb >= LIMITE_MB as f64 * 0.7 || fich >= (LIMITE_FICHEROS as f64 * 0.7) as u64 {
        avisos.push(format!("caja de entrega alta: {} MB / {} ficheros", py_float1(mb), fich));
    }

    if ctx.caja.join("android-sdk").exists() {
        bloqueos.push(format!(
            "¡el SDK está DENTRO de {}! mover a /var/tmp antes de compilar",
            ctx.caja.to_string_lossy()
        ));
    }

    let taller = ctx.taller.exists();
    if !taller {
        avisos.push("taller ausente: relanzar montar_entorno.sh".to_string());
    }

    let (jdk_ok, jdk_ver) = java_21();
    if !jdk_ok {
        bloqueos.push("JDK ausente: no se puede compilar".to_string());
    }

    let plats = plataformas(ctx);
    if jdk_ok && plats.is_empty() {
        bloqueos.push("SDK ausente: no se puede compilar Android".to_string());
    }

    let cl = claves(ctx);
    let faltan: Vec<&str> = cl.iter().filter(|(_, v)| !*v).map(|(k, _)| k.as_str()).collect();
    if !faltan.is_empty() {
        avisos.push(format!("claves vacías: {}", faltan.join(", ")));
    }

    let herr = herramientas(ctx);
    let sin_prueba: Vec<&str> = herr.iter().filter(|(_, v)| !*v).map(|(k, _)| k.as_str()).collect();
    if !sin_prueba.is_empty() {
        avisos.push(format!("habilidades sin autoprueba: {}", sin_prueba.join(", ")));
    }

    let estado = Estado {
        fecha: fecha_local(),
        caja_mb: mb,
        caja_pct_mb: redondea1(pct_mb),
        caja_ficheros: fich,
        caja_pct_ficheros: redondea1(pct_f),
        taller,
        jdk: jdk_ver,
        jdk_ok,
        plataformas: plats,
        claves: cl,
        herramientas_lista: herr,
    };
    (estado, avisos, bloqueos)
}

impl Estado {
    pub fn claves_de_estado(&self) -> Vec<&'static str> {
        vec![
            "fecha", "caja_mb", "caja_pct_mb", "caja_ficheros", "caja_pct_ficheros", "taller", "jdk",
            "jdk_ok", "plataformas", "claves", "herramientas",
        ]
    }
}

pub fn imprimir(ctx: &Ctx, e: &Estado, avisos: &[String], bloqueos: &[String]) {
    println!("=== ESCANEO PREVIO · {}", e.fecha);
    println!(
        "  [1] Caja de entrega  {:>6} MB / {} ({}%) · {:>5} / {} ficheros ({}%)",
        py_float1(e.caja_mb),
        LIMITE_MB,
        py_float1(e.caja_pct_mb),
        e.caja_ficheros,
        LIMITE_FICHEROS,
        py_float1(e.caja_pct_ficheros)
    );
    println!(
        "  [2] Taller           {}  ({})",
        if e.taller { "presente" } else { "AUSENTE" },
        ctx.taller.to_string_lossy()
    );
    println!("  [3] JDK              {}", e.jdk);
    println!(
        "  [4] Android SDK      {}",
        if e.plataformas.is_empty() {
            "AUSENTE".to_string()
        } else {
            e.plataformas.join(", ")
        }
    );
    let presentes: usize = e.claves.iter().filter(|(_, v)| *v).count();
    let vacias: Vec<&str> = e.claves.iter().filter(|(_, v)| !*v).map(|(k, _)| k.as_str()).collect();
    let sufijo = if vacias.is_empty() {
        String::new()
    } else {
        format!("  vacías: {}", vacias.join(", "))
    };
    println!(
        "  [5] Claves           {}/{} presentes{}",
        presentes,
        e.claves.len(),
        sufijo
    );
    let con_auto: usize = e.herramientas_lista.iter().filter(|(_, v)| *v).count();
    println!(
        "  [6] Habilidades      {} · con autoprueba {}/{}",
        e.herramientas_lista.len(),
        con_auto,
        e.herramientas_lista.len()
    );
    for a in avisos {
        println!("  AVISO    {a}");
    }
    for b in bloqueos {
        println!("  BLOQUEO  {b}");
    }
    let veredicto = if !bloqueos.is_empty() {
        "BLOQUEADO"
    } else if !avisos.is_empty() {
        "LISTO con avisos"
    } else {
        "LISTO"
    };
    println!("\n  VEREDICTO: {veredicto}");
}

fn escape_json(s: &str) -> String {
    let mut out = String::new();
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
    out
}

fn dict_json(pares: &[(String, bool)]) -> String {
    if pares.is_empty() {
        return "{}".to_string();
    }
    let mut s = String::from("{\n");
    for (i, (k, v)) in pares.iter().enumerate() {
        if i > 0 {
            s.push_str(",\n");
        }
        s.push_str(&format!(
            "    \"{}\": {}",
            escape_json(k),
            if *v { "true" } else { "false" }
        ));
    }
    s.push_str("\n  }");
    s
}

/// `json.dumps(estado, indent=2, ensure_ascii=False)`: sin salto de línea final.
pub fn estado_a_json(e: &Estado) -> String {
    let plats = if e.plataformas.is_empty() {
        "[]".to_string()
    } else {
        let mut s = String::from("[\n");
        for (i, p) in e.plataformas.iter().enumerate() {
            if i > 0 {
                s.push_str(",\n");
            }
            s.push_str(&format!("    \"{}\"", escape_json(p)));
        }
        s.push_str("\n  ]");
        s
    };
    format!(
        "{{\n  \"fecha\": \"{}\",\n  \"caja_mb\": {},\n  \"caja_pct_mb\": {},\n  \"caja_ficheros\": {},\n  \"caja_pct_ficheros\": {},\n  \"taller\": {},\n  \"jdk\": \"{}\",\n  \"jdk_ok\": {},\n  \"plataformas\": {},\n  \"claves\": {},\n  \"herramientas\": {}\n}}",
        escape_json(&e.fecha),
        py_float1(e.caja_mb),
        py_float1(e.caja_pct_mb),
        e.caja_ficheros,
        py_float1(e.caja_pct_ficheros),
        if e.taller { "true" } else { "false" },
        escape_json(&e.jdk),
        if e.jdk_ok { "true" } else { "false" },
        plats,
        dict_json(&e.claves),
        dict_json(&e.herramientas_lista)
    )
}

pub fn comparar(ctx: &Ctx, estado: &Estado) {
    if !ctx.linea_base.exists() {
        println!("\n  (primera línea base guardada: no hay nada con qué comparar)");
        return;
    }
    let texto = std::fs::read_to_string(&ctx.linea_base).unwrap_or_default();
    let previo = parsear_json(&texto);
    let fecha_previa = match previo.as_ref().and_then(|p| obtener(p, "fecha")) {
        None => "?".to_string(),
        Some(Valor::Str(s)) => s.clone(),
        Some(otro) => py_repr(otro),
    };
    println!("\n=== DIFERENCIAS con {fecha_previa}");
    let mut cambios = 0;
    // (clave, texto del valor actual, igual?)
    let bool_str = |b: bool| if b { "True" } else { "False" };
    let lista_str = format!(
        "[{}]",
        estado
            .plataformas
            .iter()
            .map(|p| py_repr_str(p))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let filas: Vec<(&str, String, bool)> = vec![
        (
            "caja_mb",
            py_float1(estado.caja_mb),
            previo
                .as_ref()
                .and_then(|p| obtener(p, "caja_mb"))
                .and_then(es_numero)
                .map(|n| n == estado.caja_mb)
                .unwrap_or(false),
        ),
        (
            "caja_ficheros",
            estado.caja_ficheros.to_string(),
            previo
                .as_ref()
                .and_then(|p| obtener(p, "caja_ficheros"))
                .and_then(es_numero)
                .map(|n| n == estado.caja_ficheros as f64)
                .unwrap_or(false),
        ),
        (
            "taller",
            bool_str(estado.taller).to_string(),
            previo
                .as_ref()
                .and_then(|p| obtener(p, "taller"))
                .map(|v| verdadero(v) == estado.taller && matches!(v, Valor::Otro(_)))
                .unwrap_or(false),
        ),
        (
            "jdk_ok",
            bool_str(estado.jdk_ok).to_string(),
            previo
                .as_ref()
                .and_then(|p| obtener(p, "jdk_ok"))
                .map(|v| verdadero(v) == estado.jdk_ok && matches!(v, Valor::Otro(_)))
                .unwrap_or(false),
        ),
        (
            "plataformas",
            lista_str,
            previo
                .as_ref()
                .and_then(|p| obtener(p, "plataformas"))
                .map(|v| match v {
                    Valor::Arr(a) => {
                        a.len() == estado.plataformas.len()
                            && a.iter().zip(&estado.plataformas).all(|(x, nombre)| {
                                matches!(x, Valor::Str(s) if s == nombre)
                            })
                    }
                    _ => false,
                })
                .unwrap_or(false),
        ),
    ];
    for (clave, ahora, igual) in &filas {
        if !*igual {
            let antes = previo
                .as_ref()
                .and_then(|p| obtener(p, clave))
                .map(py_repr)
                .unwrap_or_else(|| "None".to_string());
            println!("  {clave}: {antes} -> {ahora}");
            cambios += 1;
        }
    }
    if cambios == 0 {
        println!("  sin cambios");
    }
}

pub fn autoprueba(ctx: &Ctx) -> i32 {
    let mut fallos = 0;
    if tamano_mb(&ctx.caja) <= 0.0 {
        println!("  FALLO: la caja mide 0 MB");
        fallos += 1;
    }
    if tamano_mb(Path::new("/ruta/que/no/existe")) != 0.0 {
        println!("  FALLO: una ruta ausente no da 0");
        fallos += 1;
    }
    if contar_ficheros(Path::new("/no/existe")) != 0 {
        println!("  FALLO: contar ficheros de ruta ausente no da 0");
        fallos += 1;
    }
    let (estado, _avisos, _bloqueos) = escanear(ctx);
    let claves_esperadas = estado.claves_de_estado();
    for k in ["caja_mb", "taller", "jdk_ok", "plataformas", "claves"] {
        if !claves_esperadas.contains(&k) {
            println!("  FALLO: falta la clave {k}");
            fallos += 1;
        }
    }
    println!(
        "  autoprueba escanear: {} comprobaciones, {fallos} fallos",
        3 + claves_esperadas.len()
    );
    if fallos == 0 {
        0
    } else {
        1
    }
}

fn guardar_linea_base(ctx: &Ctx, estado: &Estado) {
    if let Some(padre) = ctx.linea_base.parent() {
        if !padre.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(padre);
        }
    }
    let _ = std::fs::write(&ctx.linea_base, estado_a_json(estado));
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().to_string())
        .collect();
    let ctx = Ctx::por_defecto();
    if args.iter().any(|a| a == "--autoprueba") {
        return std::process::ExitCode::from(autoprueba(&ctx) as u8);
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{AYUDA}");
        println!();
        return std::process::ExitCode::from(0);
    }
    let (estado, avisos, bloqueos) = escanear(&ctx);
    imprimir(&ctx, &estado, &avisos, &bloqueos);
    if args.iter().any(|a| a == "--comparar") {
        comparar(&ctx, &estado);
    }
    guardar_linea_base(&ctx, &estado);
    std::process::ExitCode::from(if !bloqueos.is_empty() {
        2
    } else if !avisos.is_empty() {
        1
    } else {
        0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx_temp(tag: &str) -> (Ctx, PathBuf) {
        let base = std::env::temp_dir().join(format!("escanear-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let caja = base.join("caja");
        let kit = base.join("kit");
        std::fs::create_dir_all(&caja).unwrap();
        std::fs::create_dir_all(&kit).unwrap();
        let ctx = Ctx {
            caja: caja.clone(),
            taller: base.join("no-taller"),
            sdk: base.join("no-sdk"),
            linea_base: kit.join(".estado-entorno.json"),
            kit: kit.clone(),
            tokens_kit: base.join("tokenskit"),
        };
        (ctx, base)
    }

    fn escribir(ruta: &Path, bytes: usize) {
        if let Some(padre) = ruta.parent() {
            std::fs::create_dir_all(padre).unwrap();
        }
        std::fs::write(ruta, vec![b'x'; bytes]).unwrap();
    }

    #[test]
    fn tamano_y_conteo_respetan_las_exclusiones() {
        let (ctx, base) = ctx_temp("excluye");
        escribir(&ctx.caja.join("f1.bin"), 600_000);
        escribir(&ctx.caja.join("sub/f2.bin"), 600_000);
        escribir(&ctx.caja.join(".git/f3.bin"), 600_000);
        escribir(&ctx.caja.join("build/f4.bin"), 600_000);
        escribir(&ctx.caja.join("__pycache__/f5.bin"), 10);
        escribir(&ctx.caja.join("node_modules/f6.bin"), 10);
        // MB: solo f1+f2 (build/node_modules/.git/__pycache__ fuera) = 1,1
        assert_eq!(tamano_mb(&ctx.caja), 1.1);
        // Ficheros: f1, f2, build/f4, node_modules/f6 (fuera .git y __pycache__)
        assert_eq!(contar_ficheros(&ctx.caja), 4);
        assert_eq!(tamano_mb(Path::new("/ruta/que/no/existe")), 0.0);
        assert_eq!(contar_ficheros(Path::new("/no/existe")), 0);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn los_enlaces_a_directorio_no_se_bajan() {
        let (ctx, base) = ctx_temp("enlace");
        escribir(&ctx.caja.join("real/f.bin"), 600_000);
        std::os::unix::fs::symlink(ctx.caja.join("real"), ctx.caja.join("enlace")).unwrap();
        // os.walk sin followlinks: el fichero enlazado no cuenta dos veces.
        assert_eq!(contar_ficheros(&ctx.caja), 1);
        assert_eq!(tamano_mb(&ctx.caja), 0.6);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn redondea_como_python() {
        assert_eq!(redondea1(2.25), 2.2);
        assert_eq!(redondea1(2.35), 2.4);
        assert_eq!(py_float1(128.0), "128.0");
        assert_eq!(py_float1(18504.8), "18504.8");
    }

    #[test]
    fn el_estado_json_es_el_de_python() {
        let e = Estado {
            fecha: "2026-12-27T10:00:00-04:00".to_string(),
            caja_mb: 1.1,
            caja_pct_mb: 0.9,
            caja_ficheros: 4,
            caja_pct_ficheros: 0.0,
            taller: false,
            jdk: "AUSENTE".to_string(),
            jdk_ok: false,
            plataformas: vec![],
            claves: vec![("github_fino".to_string(), true)],
            herramientas_lista: vec![("escanear".to_string(), true), ("guard".to_string(), false)],
        };
        let esperado = "{\n  \"fecha\": \"2026-12-27T10:00:00-04:00\",\n  \"caja_mb\": 1.1,\n  \"caja_pct_mb\": 0.9,\n  \"caja_ficheros\": 4,\n  \"caja_pct_ficheros\": 0.0,\n  \"taller\": false,\n  \"jdk\": \"AUSENTE\",\n  \"jdk_ok\": false,\n  \"plataformas\": [],\n  \"claves\": {\n    \"github_fino\": true\n  },\n  \"herramientas\": {\n    \"escanear\": true,\n    \"guard\": false\n  }\n}";
        assert_eq!(estado_a_json(&e), esperado);
    }

    #[test]
    fn herramientas_y_claves_en_el_temporal() {
        let (ctx, base) = ctx_temp("herr");
        std::fs::write(ctx.kit.join("a.py"), "con --autoprueba aqui\n").unwrap();
        std::fs::write(ctx.kit.join("b.py"), "sin nada\n").unwrap();
        std::fs::write(ctx.kit.join("tokens.py"), "x\n").unwrap();
        std::fs::write(ctx.kit.join("__init__.py"), "x\n").unwrap();
        let herr = herramientas(&ctx);
        assert_eq!(herr.len(), 2);
        assert!(herr.contains(&("a".to_string(), true)));
        assert!(herr.contains(&("b".to_string(), false)));
        // Sin tokens.py en el kit de tokens: claves vacío, como el Python.
        assert!(claves(&ctx).is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn autoprueba_en_temporal_pasa() {
        let (ctx, base) = ctx_temp("auto");
        escribir(&ctx.caja.join("grande.bin"), 600_000);
        assert_eq!(autoprueba(&ctx), 0);
        let _ = std::fs::remove_dir_all(&base);
    }
}

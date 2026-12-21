//! plugins.rs · registro y ejecución de plugins como procesos aislados.
//!
//! Qué hace : los plugins son programas externos descritos por un manifiesto JSON. El núcleo
//!            los registra, comprueba versiones y dependencias, los ejecuta como procesos
//!            separados con su propio entorno y mide su estado y su tiempo. Cargar o descargar
//!            un plugin es registrar o quitar su manifiesto: el núcleo no se reinicia.
//! Qué no hace: no carga código nativo dentro del proceso (un plugin es un proceso, no una
//!            biblioteca dinámica) y no es una caja de seguridad: el plugin corre con los
//!            permisos del usuario. Aísla dependencias y entorno, no privilegios.
//!
//! Manifiesto (un fichero `<nombre>.json` por plugin, en la carpeta de plugins):
//!   {"nombre": "eco", "version": "1.0.0", "comando": "sh eco.sh",
//!    "capacidades": ["texto"], "requiere": [], "timeout_ms": 5000}
//!
//! Uso: plugins [--dir CARPETA] list | validar | metricas [--json]
//!      plugins [--dir CARPETA] registrar MANIFIESTO.json
//!      plugins [--dir CARPETA] quitar NOMBRE
//!      plugins [--dir CARPETA] run NOMBRE '{"entrada": 1}'

mod comun;

use comun::Json;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Versión mayor de la API de plugins que este núcleo entiende (SemVer para la API).
pub const API_MAYOR: u64 = 1;
/// Tope por defecto si el manifiesto no declara uno.
pub const TIMEOUT_MS_DEFECTO: u64 = 10_000;

// ---------------- versionado semántico ----------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub mayor: u64,
    pub menor: u64,
    pub parche: u64,
    pub pre: String,
}

impl Version {
    pub fn parse(s: &str) -> Option<Version> {
        let (base, pre) = match s.split_once('-') {
            Some((b, p)) => (b, p.to_string()),
            None => (s, String::new()),
        };
        let partes: Vec<&str> = base.split('.').collect();
        if partes.len() != 3 {
            return None;
        }
        let n = |x: &str| -> Option<u64> {
            if x.is_empty() || !x.chars().all(|c| c.is_ascii_digit()) {
                None
            } else {
                x.parse().ok()
            }
        };
        Some(Version { mayor: n(partes[0])?, menor: n(partes[1])?, parche: n(partes[2])?, pre })
    }

    /// ¿Puede este núcleo (API mayor fija) cargar el plugin? Un plugin de otra mayor no.
    pub fn compatible_con(&self, api_mayor: u64) -> bool {
        self.mayor == api_mayor
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.mayor, self.menor, self.parche)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre)?;
        }
        Ok(())
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, otra: &Version) -> Option<std::cmp::Ordering> {
        Some(self.cmp(otra))
    }
}

impl Ord for Version {
    fn cmp(&self, otra: &Version) -> std::cmp::Ordering {
        (self.mayor, self.menor, self.parche, self.pre.is_empty())
            .cmp(&(otra.mayor, otra.menor, otra.parche, otra.pre.is_empty()))
            .then_with(|| self.pre.cmp(&otra.pre))
    }
}

// ---------------- manifiesto ----------------

#[derive(Debug, Clone, PartialEq)]
pub struct Manifiesto {
    pub nombre: String,
    pub version: Version,
    pub comando: String,
    pub capacidades: Vec<String>,
    pub requiere: Vec<String>,
    pub timeout_ms: u64,
}

fn texto(v: &Json, clave: &str) -> Option<String> {
    v.get(clave).and_then(Json::as_str).map(str::to_string)
}

fn lista(v: &Json, clave: &str) -> Vec<String> {
    match v.get(clave) {
        Some(Json::Arr(a)) => a.iter().filter_map(Json::as_str).map(str::to_string).collect(),
        _ => Vec::new(),
    }
}

impl Manifiesto {
    pub fn desde_json(v: &Json) -> Result<Manifiesto, String> {
        let nombre = texto(v, "nombre").ok_or("falta «nombre»")?;
        if nombre.is_empty() || !nombre.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
            return Err(format!("nombre inválido: {nombre:?}"));
        }
        let version = Version::parse(&texto(v, "version").ok_or("falta «version»")?)
            .ok_or("«version» no es SemVer (MAYOR.MENOR.PARCHE)")?;
        let comando = texto(v, "comando").ok_or("falta «comando»")?;
        if comando.trim().is_empty() {
            return Err("«comando» vacío".into());
        }
        let timeout_ms = v.get("timeout_ms").and_then(Json::as_i64).unwrap_or(TIMEOUT_MS_DEFECTO as i64).max(1) as u64;
        Ok(Manifiesto {
            nombre,
            version,
            comando,
            capacidades: lista(v, "capacidades"),
            requiere: lista(v, "requiere"),
            timeout_ms,
        })
    }

    pub fn a_json(&self) -> Json {
        Json::obj(vec![
            ("nombre", Json::str(self.nombre.clone())),
            ("version", Json::str(self.version.to_string())),
            ("comando", Json::str(self.comando.clone())),
            ("capacidades", Json::Arr(self.capacidades.iter().cloned().map(Json::str).collect())),
            ("requiere", Json::Arr(self.requiere.iter().cloned().map(Json::str).collect())),
            ("timeout_ms", Json::int(self.timeout_ms as i64)),
        ])
    }
}

// ---------------- métricas ----------------

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Metricas {
    pub ejecuciones: u64,
    pub fallos: u64,
    pub ms_total: u128,
    pub ultimo_ms: u128,
    pub ultimo_estado: String,
}

impl Metricas {
    pub fn media_ms(&self) -> f64 {
        if self.ejecuciones == 0 {
            0.0
        } else {
            self.ms_total as f64 / self.ejecuciones as f64
        }
    }

    pub fn a_json(&self) -> Json {
        Json::obj(vec![
            ("ejecuciones", Json::int(self.ejecuciones as i64)),
            ("fallos", Json::int(self.fallos as i64)),
            ("ms_total", Json::int(self.ms_total as i64)),
            ("ultimo_ms", Json::int(self.ultimo_ms as i64)),
            ("ultimo_estado", Json::str(self.ultimo_estado.clone())),
        ])
    }

    pub fn desde_json(v: &Json) -> Option<Metricas> {
        Some(Metricas {
            ejecuciones: v.get("ejecuciones")?.as_i64()? as u64,
            fallos: v.get("fallos")?.as_i64()? as u64,
            ms_total: v.get("ms_total")?.as_i64()? as u128,
            ultimo_ms: v.get("ultimo_ms")?.as_i64()? as u128,
            ultimo_estado: v.get("ultimo_estado").and_then(Json::as_str).unwrap_or("").to_string(),
        })
    }
}

// ---------------- registro ----------------

const METRICAS: &str = ".metricas.json";

pub struct Registro {
    pub dir: PathBuf,
    pub manifiestos: BTreeMap<String, Manifiesto>,
    pub metricas: BTreeMap<String, Metricas>,
}

impl std::fmt::Debug for Registro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Registro")
            .field("dir", &self.dir)
            .field("manifiestos", &self.manifiestos.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl Registro {
    pub fn nuevo(dir: &Path) -> Result<Registro, String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("no se pudo crear {}: {e}", dir.display()))?;
        let mut r = Registro { dir: dir.to_path_buf(), manifiestos: BTreeMap::new(), metricas: BTreeMap::new() };
        r.cargar_metricas();
        r.recargar()?;
        Ok(r)
    }

    /// Vuelve a leer la carpeta: es la «carga en caliente». No toca el proceso del núcleo.
    pub fn recargar(&mut self) -> Result<usize, String> {
        let mut nuevos: BTreeMap<String, Manifiesto> = BTreeMap::new();
        let rd = std::fs::read_dir(&self.dir).map_err(|e| format!("no se pudo leer {}: {e}", self.dir.display()))?;
        let mut ficheros: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().map(|x| x == "json").unwrap_or(false))
            .filter(|p| p.file_name().map(|n| n != METRICAS).unwrap_or(true))
            .collect();
        ficheros.sort();
        for f in ficheros {
            let t = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
            let v = Json::parse(&t).ok_or_else(|| format!("{}: no es JSON válido", f.display()))?;
            let m = Manifiesto::desde_json(&v).map_err(|e| format!("{}: {e}", f.display()))?;
            if let Some(previo) = nuevos.get(&m.nombre) {
                return Err(format!("nombre duplicado «{}»: {} y {}", m.nombre, previo.nombre, f.display()));
            }
            nuevos.insert(m.nombre.clone(), m);
        }
        self.manifiestos = nuevos;
        self.validar()?;
        Ok(self.manifiestos.len())
    }

    /// Versiones compatibles, dependencias existentes y sin ciclos.
    pub fn validar(&self) -> Result<(), String> {
        for m in self.manifiestos.values() {
            if !m.version.compatible_con(API_MAYOR) {
                return Err(format!(
                    "{} {} es incompatible con la API {API_MAYOR}.x de este núcleo",
                    m.nombre, m.version
                ));
            }
            for d in &m.requiere {
                if !self.manifiestos.contains_key(d) {
                    return Err(format!("{} requiere «{d}», que no está registrado", m.nombre));
                }
            }
        }
        self.orden_de_carga().map(|_| ())
    }

    /// Orden topológico (dependencias primero) con detección de ciclos.
    pub fn orden_de_carga(&self) -> Result<Vec<String>, String> {
        let mut visitados: BTreeSet<String> = BTreeSet::new();
        let mut en_curso: Vec<String> = Vec::new();
        let mut orden: Vec<String> = Vec::new();
        fn visita(
            n: &str,
            manifiestos: &BTreeMap<String, Manifiesto>,
            visitados: &mut BTreeSet<String>,
            en_curso: &mut Vec<String>,
            orden: &mut Vec<String>,
        ) -> Result<(), String> {
            if visitados.contains(n) {
                return Ok(());
            }
            if en_curso.iter().any(|x| x == n) {
                en_curso.push(n.to_string());
                return Err(format!("ciclo de dependencias: {}", en_curso.join(" → ")));
            }
            en_curso.push(n.to_string());
            if let Some(m) = manifiestos.get(n) {
                for d in &m.requiere {
                    visita(d, manifiestos, visitados, en_curso, orden)?;
                }
            }
            en_curso.pop();
            visitados.insert(n.to_string());
            orden.push(n.to_string());
            Ok(())
        }
        for n in self.manifiestos.keys() {
            visita(n, &self.manifiestos, &mut visitados, &mut en_curso, &mut orden)?;
        }
        Ok(orden)
    }

    /// Registra un manifiesto en disco y lo carga (sin reiniciar nada).
    pub fn registrar(&mut self, m: &Manifiesto) -> Result<(), String> {
        let ruta = self.dir.join(format!("{}.json", m.nombre));
        std::fs::write(&ruta, m.a_json().to_pretty()).map_err(|e| format!("no se pudo escribir {}: {e}", ruta.display()))?;
        self.recargar().map(|_| ())
    }

    /// Descarga un plugin: borra su manifiesto y lo saca del registro.
    pub fn quitar(&mut self, nombre: &str) -> Result<(), String> {
        let ruta = self.dir.join(format!("{nombre}.json"));
        if ruta.exists() {
            std::fs::remove_file(&ruta).map_err(|e| format!("no se pudo borrar {}: {e}", ruta.display()))?;
        }
        self.manifiestos.remove(nombre);
        self.recargar().map(|_| ())
    }

    /// Ejecuta un plugin como proceso aislado: entorno mínimo, entrada JSON por stdin,
    /// salida JSON por stdout, tiempo máximo y métricas.
    pub fn ejecutar(&mut self, nombre: &str, entrada: &Json) -> Result<Json, String> {
        let m = self.manifiestos.get(nombre).cloned().ok_or_else(|| format!("no existe el plugin «{nombre}»"))?;
        for d in &m.requiere {
            if !self.manifiestos.contains_key(d) {
                return Err(format!("{} requiere «{d}», que no está registrado", m.nombre));
            }
        }
        let inicio = Instant::now();
        let resultado = ejecuta_proceso(&self.dir, &m, entrada);
        let ms = inicio.elapsed().as_millis();
        let met = self.metricas.entry(nombre.to_string()).or_default();
        met.ejecuciones += 1;
        met.ms_total += ms;
        met.ultimo_ms = ms;
        met.ultimo_estado = match &resultado {
            Ok(_) => "ok".to_string(),
            Err(e) => {
                met.fallos += 1;
                format!("fallo: {}", e.chars().take(80).collect::<String>())
            }
        };
        let _ = self.guardar_metricas();
        resultado
    }

    pub fn metricas_json(&self) -> Json {
        Json::Obj(self.metricas.iter().map(|(k, v)| (k.clone(), v.a_json())).collect())
    }

    fn cargar_metricas(&mut self) {
        let ruta = self.dir.join(METRICAS);
        if let Ok(t) = std::fs::read_to_string(&ruta) {
            if let Some(Json::Obj(pares)) = Json::parse(&t) {
                for (k, v) in pares {
                    if let Some(m) = Metricas::desde_json(&v) {
                        self.metricas.insert(k, m);
                    }
                }
            }
        }
    }

    fn guardar_metricas(&self) -> Result<(), String> {
        std::fs::write(self.dir.join(METRICAS), self.metricas_json().to_pretty()).map_err(|e| e.to_string())
    }
}

/// El comando con un tope de CPU del shell (`ulimit -t`): los hijos heredan el límite.
fn comando_con_limites(m: &Manifiesto) -> String {
    let cpu_s = m.timeout_ms.div_ceil(1000).max(1) + 2;
    format!("ulimit -t {cpu_s} 2>/dev/null; {}", m.comando)
}

/// Mata al intérprete y a su grupo de procesos entero (nietos incluidos).
fn matar_grupo(hijo: &mut std::process::Child) {
    #[cfg(unix)]
    {
        let _ = Command::new("sh")
            .arg("-c")
            .arg(format!("kill -9 -{} 2>/dev/null", hijo.id()))
            .status();
    }
    let _ = hijo.kill();
    let _ = hijo.wait();
}

/// El proceso: `sh -c comando`, con cwd en la carpeta de plugins y entorno mínimo.
fn ejecuta_proceso(dir: &Path, m: &Manifiesto, entrada: &Json) -> Result<Json, String> {
    let mut orden = Command::new("sh");
    orden
        .arg("-c")
        .arg(comando_con_limites(m))
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/system/bin:/usr/bin:/bin")
        .env("HOME", dir)
        .env("TMPDIR", dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Grupo de procesos propio: al matar, se lleva por delante a los nietos.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        orden.process_group(0);
    }
    let mut hijo = orden.spawn().map_err(|e| format!("no se pudo lanzar: {e}"))?;

    if let Some(mut entrada_hijo) = hijo.stdin.take() {
        let datos = entrada.to_pretty();
        // Si el plugin no lee la entrada, el error de escritura no debe tumbar el núcleo.
        let _ = entrada_hijo.write_all(datos.as_bytes());
    }
    let mut salida = hijo.stdout.take().ok_or("sin stdout")?;
    let mut errores = hijo.stderr.take().ok_or("sin stderr")?;
    let h_salida = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = salida.read_to_string(&mut s);
        s
    });
    let h_errores = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = errores.read_to_string(&mut s);
        s
    });

    let inicio = Instant::now();
    let limite = Duration::from_millis(m.timeout_ms);
    let estado = loop {
        match hijo.try_wait() {
            Ok(Some(e)) => break e,
            Ok(None) if inicio.elapsed() > limite => {
                matar_grupo(&mut hijo);
                let _ = h_salida.join();
                let _ = h_errores.join();
                return Err(format!("tiempo máximo superado ({} ms)", m.timeout_ms));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(format!("error esperando al plugin: {e}")),
        }
    };
    let texto = h_salida.join().unwrap_or_default();
    let errores_txt = h_errores.join().unwrap_or_default();
    if !estado.success() {
        return Err(format!(
            "el plugin salió con {}: {}",
            estado.code().map(|c| c.to_string()).unwrap_or_else(|| "señal".into()),
            errores_txt.trim().chars().take(120).collect::<String>()
        ));
    }
    Json::parse(&texto).ok_or_else(|| format!("la salida no es JSON ({} bytes)", texto.len()))
}

// ---------------- CLI ----------------

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    let mut dir = PathBuf::from("plugins");
    while i < args.len() {
        match args[i].as_str() {
            "--dir" => {
                i += 1;
                if let Some(d) = args.get(i) {
                    dir = PathBuf::from(d);
                }
            }
            _ => break,
        }
        i += 1;
    }
    let resto: Vec<&str> = args[i..].iter().map(String::as_str).collect();
    let uso = "uso: plugins [--dir CARPETA] list|validar|metricas [--json]|salud [--max-media-ms N] [--max-fallos N]|registrar MANIFIESTO.json|quitar NOMBRE|run NOMBRE '{\"json\": 1}'";
    if resto.is_empty() {
        println!("{uso}");
        return std::process::ExitCode::from(2);
    }
    let mut registro = match Registro::nuevo(&dir) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return std::process::ExitCode::from(2);
        }
    };
    match resto[0] {
        "list" => {
            match registro.orden_de_carga() {
                Ok(orden) => {
                    println!("  {} plugin(s) en {}", orden.len(), dir.display());
                    for n in orden {
                        let m = &registro.manifiestos[&n];
                        let met = registro.metricas.get(&n).cloned().unwrap_or_default();
                        println!(
                            "  {n:20} v{}  capacidades: {}  ejecuciones: {} · fallos: {} · media {:.1} ms",
                            m.version,
                            if m.capacidades.is_empty() { "ninguna".to_string() } else { m.capacidades.join(", ") },
                            met.ejecuciones,
                            met.fallos,
                            met.media_ms()
                        );
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    return std::process::ExitCode::from(1);
                }
            }
            std::process::ExitCode::from(0)
        }
        "validar" => match registro.validar() {
            Ok(_) => {
                println!("  VALIDO: {} plugin(s), versiones y dependencias correctas", registro.manifiestos.len());
                std::process::ExitCode::from(0)
            }
            Err(e) => {
                eprintln!("  INVÁLIDO: {e}");
                std::process::ExitCode::from(1)
            }
        },
        "metricas" => {
            if resto.iter().any(|a| *a == "--json") {
                println!("{}", registro.metricas_json().to_pretty());
            } else {
                for (n, m) in &registro.metricas {
                    println!(
                        "  {n:20} ejecuciones: {} · fallos: {} · media: {:.1} ms · último: {} ms ({})",
                        m.ejecuciones, m.fallos, m.media_ms(), m.ultimo_ms, m.ultimo_estado
                    );
                }
            }
            std::process::ExitCode::from(0)
        }
        "salud" => {
            let mut max_media = 1000.0f64;
            let mut max_fallos = 0u64;
            let mut j = 1;
            while j < resto.len() {
                match resto[j] {
                    "--max-media-ms" => {
                        if let Some(v) = resto.get(j + 1).and_then(|x| x.parse().ok()) {
                            max_media = v;
                        }
                        j += 2;
                    }
                    "--max-fallos" => {
                        if let Some(v) = resto.get(j + 1).and_then(|x| x.parse().ok()) {
                            max_fallos = v;
                        }
                        j += 2;
                    }
                    _ => j += 1,
                }
            }
            let mut alertas = 0;
            for (n, m) in &registro.metricas {
                let media = m.media_ms();
                let motivo = if m.fallos > max_fallos {
                    Some(format!("fallos {} > {}", m.fallos, max_fallos))
                } else if media > max_media {
                    Some(format!("media {media:.1} ms > {max_media:.1} ms"))
                } else {
                    None
                };
                match motivo {
                    Some(x) => {
                        alertas += 1;
                        println!("  ALERTA {n:20} {x}");
                    }
                    None => println!("  ok     {n:20} fallos {} · media {media:.1} ms", m.fallos),
                }
            }
            if alertas == 0 {
                println!("  SALUD: {} plugin(s) dentro de los umbrales", registro.metricas.len());
                std::process::ExitCode::from(0)
            } else {
                println!("  SALUD: {alertas} alerta(s)");
                std::process::ExitCode::from(1)
            }
        }
        "registrar" => {
            let Some(ruta) = resto.get(1) else {
                println!("{uso}");
                return std::process::ExitCode::from(2);
            };
            let m = match std::fs::read_to_string(ruta)
                .ok()
                .and_then(|t| Json::parse(&t))
                .ok_or_else(|| "no es JSON".to_string())
                .and_then(|v| Manifiesto::desde_json(&v))
            {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("manifiesto inválido: {e}");
                    return std::process::ExitCode::from(2);
                }
            };
            match registro.registrar(&m) {
                Ok(_) => {
                    println!("  registrado: {}", m.nombre);
                    std::process::ExitCode::from(0)
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::ExitCode::from(1)
                }
            }
        }
        "quitar" => {
            let Some(n) = resto.get(1) else {
                println!("{uso}");
                return std::process::ExitCode::from(2);
            };
            match registro.quitar(n) {
                Ok(_) => {
                    println!("  descargado: {n}");
                    std::process::ExitCode::from(0)
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::ExitCode::from(1)
                }
            }
        }
        "run" => {
            let (Some(n), Some(e)) = (resto.get(1), resto.get(2)) else {
                println!("{uso}");
                return std::process::ExitCode::from(2);
            };
            let Some(entrada) = Json::parse(e) else {
                eprintln!("la entrada no es JSON válido");
                return std::process::ExitCode::from(2);
            };
            match registro.ejecutar(n, &entrada) {
                Ok(salida) => {
                    println!("{}", salida.to_pretty());
                    std::process::ExitCode::from(0)
                }
                Err(err) => {
                    eprintln!("  {err}");
                    std::process::ExitCode::from(1)
                }
            }
        }
        otro => {
            eprintln!("subcomando desconocido: {otro}\n{uso}");
            std::process::ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn dir(nombre: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        base
    }

    fn script(base: &Path, nombre: &str, cuerpo: &str) {
        let p = base.join(nombre);
        std::fs::write(&p, formato_script(cuerpo)).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn formato_script(cuerpo: &str) -> String {
        format!("#!/bin/sh\n{cuerpo}\n")
    }

    fn manifiesto(base: &Path, nombre: &str, comando: &str, requiere: &[&str], timeout_ms: u64) {
        let m = Manifiesto {
            nombre: nombre.into(),
            version: Version::parse("1.0.0").unwrap(),
            comando: comando.into(),
            capacidades: vec![],
            requiere: requiere.iter().map(|s| s.to_string()).collect(),
            timeout_ms,
        };
        std::fs::write(base.join(format!("{nombre}.json")), m.a_json().to_pretty()).unwrap();
    }

    #[test]
    fn la_version_se_parsea_y_ordena() {
        let a = Version::parse("1.2.3").unwrap();
        assert_eq!(a.to_string(), "1.2.3");
        assert!(Version::parse("2.0.0").unwrap() > a);
        assert!(Version::parse("1.10.0").unwrap() > Version::parse("1.9.9").unwrap(), "10 > 9, no 1");
        assert!(Version::parse("1.0.0-rc1").unwrap() < Version::parse("1.0.0").unwrap(), "una rc va antes");
        assert_eq!(Version::parse("1.2"), None);
        assert_eq!(Version::parse("x.y.z"), None);
        assert_eq!(Version::parse("1.2.3.4"), None);
        assert!(a.compatible_con(1));
        assert!(!Version::parse("2.0.0").unwrap().compatible_con(1));
    }

    #[test]
    fn el_manifiesto_valida_sus_campos() {
        let bueno = Json::parse(r#"{"nombre": "eco", "version": "1.0.0", "comando": "sh eco.sh"}"#).unwrap();
        let m = Manifiesto::desde_json(&bueno).unwrap();
        assert_eq!(m.timeout_ms, TIMEOUT_MS_DEFECTO);
        for (json, motivo) in [
            (r#"{"version": "1.0.0", "comando": "x"}"#, "nombre"),
            (r#"{"nombre": "a/b", "version": "1.0.0", "comando": "x"}"#, "nombre"),
            (r#"{"nombre": "eco", "comando": "x"}"#, "version"),
            (r#"{"nombre": "eco", "version": "1.0", "comando": "x"}"#, "SemVer"),
            (r#"{"nombre": "eco", "version": "1.0.0"}"#, "comando"),
            (r#"{"nombre": "eco", "version": "1.0.0", "comando": "  "}"#, "vacío"),
        ] {
            let v = Json::parse(json).unwrap();
            let e = Manifiesto::desde_json(&v).unwrap_err();
            assert!(e.contains(motivo), "{json}: {e}");
        }
    }

    #[test]
    fn carga_y_descarga_en_caliente() {
        let base = dir("plugins-caliente");
        manifiesto(&base, "eco", "sh eco.sh", &[], 5000);
        let mut r = Registro::nuevo(&base).unwrap();
        assert_eq!(r.manifiestos.len(), 1);
        assert!(r.manifiestos.contains_key("eco"));
        r.quitar("eco").unwrap();
        assert!(r.manifiestos.is_empty(), "descargado en caliente");
        assert!(r.ejecutar("eco", &Json::Null).is_err(), "ya no se puede ejecutar");
        // y se vuelve a cargar sin reiniciar nada
        manifiesto(&base, "eco", "sh eco.sh", &[], 5000);
        assert_eq!(r.recargar().unwrap(), 1);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn un_nombre_duplicado_se_rechaza() {
        let base = dir("plugins-dup");
        manifiesto(&base, "uno", "true", &[], 5000);
        let m = Manifiesto {
            nombre: "uno".into(),
            version: Version::parse("1.0.0").unwrap(),
            comando: "true".into(),
            capacidades: vec![],
            requiere: vec![],
            timeout_ms: 5000,
        };
        std::fs::write(base.join("otro.json"), m.a_json().to_pretty()).unwrap();
        let e = Registro::nuevo(&base).unwrap_err();
        assert!(e.contains("duplicado"), "{e}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn el_orden_respeta_dependencias_y_caza_ciclos() {
        let base = dir("plugins-orden");
        manifiesto(&base, "c", "true", &["b"], 5000);
        manifiesto(&base, "b", "true", &["a"], 5000);
        manifiesto(&base, "a", "true", &[], 5000);
        let r = Registro::nuevo(&base).unwrap();
        assert_eq!(r.orden_de_carga().unwrap(), vec!["a", "b", "c"]);
        let _ = std::fs::remove_dir_all(&base);

        let base = dir("plugins-ciclo");
        manifiesto(&base, "a", "true", &["b"], 5000);
        manifiesto(&base, "b", "true", &["a"], 5000);
        let e = Registro::nuevo(&base).unwrap_err();
        assert!(e.contains("ciclo"), "{e}");
        let _ = std::fs::remove_dir_all(&base);

        let base = dir("plugins-falta");
        manifiesto(&base, "a", "true", &["fantasma"], 5000);
        let e = Registro::nuevo(&base).unwrap_err();
        assert!(e.contains("fantasma"), "{e}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn ejecuta_un_plugin_real_y_recibe_json() {
        let base = dir("plugins-eco");
        script(&base, "eco.sh", "cat");
        manifiesto(&base, "eco", "sh eco.sh", &[], 5000);
        let mut r = Registro::nuevo(&base).unwrap();
        let entrada = Json::parse(r#"{"a": 1, "b": "dos"}"#).unwrap();
        let salida = r.ejecutar("eco", &entrada).unwrap();
        assert_eq!(salida.get("a").and_then(Json::as_i64), Some(1));
        assert_eq!(salida.get("b").and_then(Json::as_str), Some("dos"));
        let met = &r.metricas["eco"];
        assert_eq!((met.ejecuciones, met.fallos, met.ultimo_estado.as_str()), (1, 0, "ok"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn el_entorno_del_nucleo_no_se_hereda() {
        let base = dir("plugins-entorno");
        script(&base, "entorno.sh", r#"printf '{"visto": "%s"}' "${SECRETO_DEL_NUCLEO:-vacio}""#);
        manifiesto(&base, "entorno", "sh entorno.sh", &[], 5000);
        std::env::set_var("SECRETO_DEL_NUCLEO", "no-debe-verse");
        let mut r = Registro::nuevo(&base).unwrap();
        let salida = r.ejecutar("entorno", &Json::Null).unwrap();
        assert_eq!(salida.get("visto").and_then(Json::as_str), Some("vacio"), "el entorno no se hereda");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn el_timeout_mata_y_registra_fallo() {
        let base = dir("plugins-timeout");
        script(&base, "lento.sh", "sleep 5");
        manifiesto(&base, "lento", "sh lento.sh", &[], 200);
        let mut r = Registro::nuevo(&base).unwrap();
        let e = r.ejecutar("lento", &Json::Null).unwrap_err();
        assert!(e.contains("tiempo máximo"), "{e}");
        let met = &r.metricas["lento"];
        assert_eq!(met.fallos, 1);
        assert!(met.ultimo_estado.starts_with("fallo"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn una_salida_que_no_es_json_o_un_fallo_se_registran() {
        let base = dir("plugins-malo");
        script(&base, "texto.sh", "echo hola");
        script(&base, "falla.sh", "echo boom >&2; exit 3");
        manifiesto(&base, "texto", "sh texto.sh", &[], 5000);
        manifiesto(&base, "falla", "sh falla.sh", &[], 5000);
        let mut r = Registro::nuevo(&base).unwrap();
        let e = r.ejecutar("texto", &Json::Null).unwrap_err();
        assert!(e.contains("no es JSON"), "{e}");
        let e = r.ejecutar("falla", &Json::Null).unwrap_err();
        assert!(e.contains("salió con 3"), "{e}");
        assert_eq!(r.metricas["texto"].fallos, 1);
        assert_eq!(r.metricas["falla"].fallos, 1);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn las_metricas_acumulan_y_se_guardan() {
        let base = dir("plugins-metricas");
        script(&base, "eco.sh", "cat");
        manifiesto(&base, "eco", "sh eco.sh", &[], 5000);
        {
            let mut r = Registro::nuevo(&base).unwrap();
            for _ in 0..3 {
                r.ejecutar("eco", &Json::parse("{}").unwrap()).unwrap();
            }
            let m = &r.metricas["eco"];
            assert_eq!(m.ejecuciones, 3);
            assert!(m.media_ms() >= 0.0);
        }
        // otra instancia lee las métricas guardadas
        let r = Registro::nuevo(&base).unwrap();
        assert_eq!(r.metricas["eco"].ejecuciones, 3, "las métricas persisten");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn un_plugin_de_otra_mayor_no_se_carga() {
        let base = dir("plugins-mayor");
        let m = Manifiesto {
            nombre: "futuro".into(),
            version: Version::parse("2.0.0").unwrap(),
            comando: "true".into(),
            capacidades: vec![],
            requiere: vec![],
            timeout_ms: 5000,
        };
        std::fs::write(base.join("futuro.json"), m.a_json().to_pretty()).unwrap();
        let e = Registro::nuevo(&base).unwrap_err();
        assert!(e.contains("incompatible"), "{e}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn el_timeout_mata_tambien_a_los_nietos() {
        let base = dir("plugins-nietos");
        // el plugin lanza un nieto duradero, apunta su pid y se queda esperando
        script(&base, "nieto.sh", "sleep 30 & echo $! > nieto.pid\nsleep 30");
        manifiesto(&base, "nieto", "sh nieto.sh", &[], 300);
        let mut r = Registro::nuevo(&base).unwrap();
        let e = r.ejecutar("nieto", &Json::Null).unwrap_err();
        assert!(e.contains("tiempo máximo"), "{e}");
        std::thread::sleep(Duration::from_millis(400));
        let pid: i32 = std::fs::read_to_string(base.join("nieto.pid"))
            .expect("el nieto dejó su pid")
            .trim()
            .parse()
            .unwrap();
        assert!(!Path::new(&format!("/proc/{pid}")).exists(), "el nieto {pid} sigue vivo");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn la_carga_de_treinta_ejecuciones_se_mide() {
        let base = dir("plugins-carga");
        script(&base, "eco.sh", "cat");
        manifiesto(&base, "eco", "sh eco.sh", &[], 5000);
        let mut r = Registro::nuevo(&base).unwrap();
        let entrada = Json::parse("{}").unwrap();
        let n = 30;
        let inicio = Instant::now();
        for _ in 0..n {
            r.ejecutar("eco", &entrada).unwrap();
        }
        let total = inicio.elapsed().as_millis();
        let media = total as f64 / n as f64;
        println!("  carga: {n} ejecuciones en {total} ms · media {media:.1} ms");
        assert!(media < 1000.0, "media {media:.1} ms por ejecución");
        assert_eq!(r.metricas["eco"].ejecuciones, n as u64);
        let _ = std::fs::remove_dir_all(&base);
    }
}

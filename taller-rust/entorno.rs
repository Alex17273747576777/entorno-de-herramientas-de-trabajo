//! entorno.rs — G34: el entorno de ejecución se reconstruye rápido, y se comprueba antes de usarlo.
//!
//! Par Rust de `kit/entorno.py` (misma salida y mismo código de salida sobre el
//! alcance declarado abajo).
//! Qué hace, en tres piezas: describe las capas del entorno con su huella
//! (`--capas`), comprueba si sirve para compilar ahora mismo (`--verificar`),
//! escribe el perfil de memoria de Gradle medido para este sandbox
//! (`--perfil`), empaqueta las capas presentes (`--guardar`) y las restaura
//! (`--restaurar`).
//! Desviaciones declaradas frente al Python:
//! - Las rutas de las capas se pueden fijar con `ENTORNO_SDK`,
//!   `ENTORNO_GRADLE_HOME`, `ENTORNO_TALLER` y `ENTORNO_ESTADO` (para pruebas);
//!   el Python las tiene fijas en `/var/tmp/...`.
//! - El disco libre se mide con `df` (el Python usa `statvfs`: pueden diferir
//!   en el borde del GiB) y la RAM con `/proc/meminfo` (el Python usa
//!   `sysconf`: pueden diferir algo). Sin `java`/`du` en el PATH se responde
//!   «ausente»/`?` donde el Python tronaría al lanzar el subproceso.
//! - El tar se escribe en ustar (con prefijo) y gzip de bloques almacenados con
//!   mtime 0, entradas ordenadas por nombre y sin detectar hardlinks ni ficheros
//!   especiales: los bytes del `.tar.gz` no coinciden con los de PyYAML/tarfile,
//!   pero el contenido sí es el mismo árbol y Python lo lee igual. Al restaurar
//!   se aceptan los tar de Python (pax/GNU), se carga en memoria (una capa de
//!   GB puede no caber en este sandbox: el Python extrae en streaming) y las
//!   entradas que el filtro `data` del Python rechazaría se omiten en vez de
//!   abortar.
//! Uso:
//!     entorno --verificar           # comprueba y sale con 0/1
//!     entorno --perfil              # escribe ~/.gradle/gradle.properties
//!     entorno --capas               # lista las capas y sus huellas
//!     entorno --guardar <dir>       # empaqueta las capas presentes en <dir>
//!     entorno --restaurar <dir>     # restaura desde <dir> lo que falte

mod comun;

use comun::sha256;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

/// La docstring del Python, tal cual: sin modo válido se imprime y se sale 2.
const AYUDA: &str = r#"entorno.py — G34: el entorno de ejecución se reconstruye rápido, y se comprueba antes de usarlo.

Qué problema resuelve. Cada turno empieza con `/var/tmp` vacío (G26): sin SDK, sin JDK, sin caché de Gradle.
Montarlo a mano cuesta 4-6 minutos y, peor, se monta **distinto cada vez** — una vez faltaba `android-37.2`,
otra el locale, otra el `build-tools` — y los fallos que salen de ahí no se parecen a los fallos de verdad.

Qué hace, en tres piezas:

  1. CAPAS versionadas. El entorno se describe como una lista de capas, cada una con su huella
     (`sha256`) de los ficheros que la definen. Si la huella coincide con la del almacén, la capa se
     restaura empaquetada; si no, se reconstruye y se vuelve a empaquetar. Así, cambiar una herramienta
     invalida sólo esa capa.
  2. VERIFICACIÓN antes de compilar. `--verificar` responde a la única pregunta que importa al abrir un
     turno: ¿esto sirve para compilar Kototoro/Nox ahora mismo? Comprueba java, sdk, plataformas,
     build-tools, locale y caché, y devuelve un código de salida utilizable en un `if`.
  3. PERFIL DE MEMORIA. Gradle y Kotlin se comen la RAM: el perfil de este sandbox (1,9 GB, sin swap) mata
     compilaciones a mitad. `--perfil` escribe `gradle.properties` con los valores que sí caben y avisa de
     cuándo hay que activar el swap.

Uso:
    python3 entorno.py --verificar           # comprueba y sale con 0/1
    python3 entorno.py --perfil              # escribe ~/.gradle/gradle.properties
    python3 entorno.py --capas               # lista las capas y sus huellas
    python3 entorno.py --guardar <dir>       # empaqueta las capas presentes en <dir>
    python3 entorno.py --restaurar <dir>     # restaura desde <dir> lo que falte
"#;

#[derive(Debug, Clone)]
pub struct Ctx {
    pub sdk: PathBuf,
    pub gradle_home: PathBuf,
    pub taller: PathBuf,
    pub estado: PathBuf,
    pub montar_define: PathBuf,
    pub home: PathBuf,
}

impl Ctx {
    pub fn por_defecto() -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let raiz = raiz_repo();
        let leer_env = |nombre: &str, defecto: &str| match std::env::var_os(nombre) {
            Some(v) if !v.is_empty() => PathBuf::from(v),
            _ => PathBuf::from(defecto),
        };
        Ctx {
            sdk: leer_env("ENTORNO_SDK", "/var/tmp/android-sdk"),
            gradle_home: leer_env("ENTORNO_GRADLE_HOME", "/var/tmp/gradle-home"),
            taller: leer_env("ENTORNO_TALLER", "/var/tmp/taller"),
            estado: leer_env(
                "ENTORNO_ESTADO",
                &raiz
                    .join("proyectos/equipo/entorno/entorno-estado.json")
                    .to_string_lossy(),
            ),
            montar_define: raiz.join("equipo/habilidades/montar_entorno.sh"),
            home,
        }
    }

    pub fn gradle_props_define(&self) -> PathBuf {
        self.home.join(".gradle/gradle.properties")
    }
}

/// Raíz del repo desde el ejecutable: `taller-rust/bin` o el propio `kit/`.
fn raiz_repo() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("entorno.py").exists() {
                // Desplegado junto al script: kit -> raíz es un nivel.
                return normalizar(&dir.parent().map(|p| p.to_path_buf()).unwrap_or_default());
            }
            let candidato = normalizar(&dir.join("../.."));
            if candidato.join("equipo/habilidades/montar_entorno.sh").exists() || candidato.join("kit/entorno.py").exists() {
                return candidato;
            }
            return candidato;
        }
    }
    PathBuf::from(".")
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

#[derive(Debug, Clone)]
pub struct Capa {
    pub nombre: String,
    pub ruta: PathBuf,
    pub define: Vec<String>,
    pub obligatoria: bool,
    pub por_que: String,
}

pub fn capas(ctx: &Ctx) -> Vec<Capa> {
    vec![
        Capa {
            nombre: "sdk".to_string(),
            ruta: ctx.sdk.clone(),
            define: vec![ctx.montar_define.to_string_lossy().to_string()],
            obligatoria: true,
            por_que: "sin platform 37.2 y build-tools 37 no compila Kototoro (compileSdk release(37) minor 1)".to_string(),
        },
        Capa {
            nombre: "gradle-home".to_string(),
            ruta: ctx.gradle_home.clone(),
            define: vec![ctx.gradle_props_define().to_string_lossy().to_string()],
            obligatoria: false,
            por_que: "sin caché, cada turno vuelve a descargar 6 GB de dependencias".to_string(),
        },
        Capa {
            nombre: "clones".to_string(),
            ruta: ctx.taller.clone(),
            define: vec![],
            obligatoria: false,
            por_que: "los cinco clones son reconstruibles con git; se cachean sólo si sobran minutos".to_string(),
        },
    ]
}

pub const PLATAFORMAS_MINIMAS: &[&str] = &["android-36", "android-37.2"];
pub const BUILD_TOOLS_MINIMAS: &[&str] = &["36.0.0", "37.0.0"];

/// SHA-256 hex de un fichero, o «-» si no se puede leer (como el Python).
pub fn sha_fichero(ruta: &Path) -> String {
    match std::fs::read(ruta) {
        Ok(datos) => sha256(&datos),
        Err(_) => "-".to_string(),
    }
}

/// Nombres ordenados de las entradas de un directorio; vacío si no se puede abrir.
pub fn listar(dir_: &Path) -> Vec<String> {
    let mut nombres = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir_) {
        for e in rd.flatten() {
            nombres.push(e.file_name().to_string_lossy().to_string());
        }
    }
    nombres.sort();
    nombres
}

/// Huella de la capa: sus ficheros que la definen **y** lo que tiene instalado.
pub fn huella(capa: &Capa) -> String {
    let mut datos: Vec<u8> = Vec::new();
    for f in &capa.define {
        datos.extend_from_slice(f.as_bytes());
        datos.extend_from_slice(sha_fichero(Path::new(f)).as_bytes());
    }
    for sub in ["platforms", "build-tools", "cmdline-tools"] {
        datos.extend_from_slice(sub.as_bytes());
        datos.extend_from_slice(listar(&capa.ruta.join(sub)).join("|").as_bytes());
    }
    sha256(&datos)[..16].to_string()
}

/// Tamaño legible vía `du -sh`, o «ausente»/«?» como el Python.
pub fn tam(ruta: &Path) -> String {
    if !ruta.exists() {
        return "ausente".to_string();
    }
    match Command::new("du")
        .args(["-sh"])
        .arg(ruta)
        .stdin(std::process::Stdio::null())
        .output()
    {
        Ok(o) => {
            let texto = String::from_utf8_lossy(&o.stdout).to_string();
            match texto.split_whitespace().next() {
                Some(t) => t.to_string(),
                None => "?".to_string(),
            }
        }
        Err(_) => "?".to_string(),
    }
}

pub fn java_bin() -> String {
    let preferido = "/usr/lib/jvm/java-21-openjdk-amd64/bin/java";
    if Path::new(preferido).exists() {
        preferido.to_string()
    } else {
        "java".to_string()
    }
}

fn cual(programa: &str) -> bool {
    if programa.contains('/') {
        let p = Path::new(programa);
        if !p.is_file() {
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            return std::fs::metadata(p)
                .map(|m| m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false);
        }
        #[cfg(not(unix))]
        {
            return true;
        }
    }
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    for dir in std::env::split_paths(&path_var) {
        let candidato = dir.join(programa);
        if candidato.is_file() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if std::fs::metadata(&candidato)
                    .map(|m| m.permissions().mode() & 0o111 != 0)
                    .unwrap_or(false)
                {
                    return true;
                }
            }
            #[cfg(not(unix))]
            {
                return true;
            }
        }
    }
    false
}

pub fn java_version() -> String {
    let salida = Command::new(java_bin())
        .arg("-version")
        .stdin(std::process::Stdio::null())
        .output();
    let texto = match salida {
        Ok(o) => String::from_utf8_lossy(&o.stderr).to_string(),
        Err(_) => String::new(),
    };
    match extraer_version(&texto) {
        Some(v) => v,
        None => "ausente".to_string(),
    }
}

/// `version\s+"([^"]+)"` del Python, buscado a mano.
fn extraer_version(texto: &str) -> Option<String> {
    let idx = texto.find("version")?;
    let resto = &texto[idx + "version".len()..];
    let mut chars = resto.chars().peekable();
    let mut espacios = 0;
    while matches!(chars.peek(), Some(c) if c.is_whitespace()) {
        chars.next();
        espacios += 1;
    }
    if espacios == 0 {
        return None;
    }
    if chars.next() != Some('"') {
        return None;
    }
    let mut version = String::new();
    for c in chars {
        if c == '"' {
            return Some(version);
        }
        version.push(c);
    }
    None
}

pub fn locale_utf8() -> bool {
    let combinado = format!(
        "{}{}",
        std::env::var("LC_ALL").unwrap_or_default(),
        std::env::var("LANG").unwrap_or_default()
    )
    .to_uppercase();
    combinado.contains("UTF-8") || combinado.contains("UTF8")
}

/// GiB libres en `/` vía `df` (ver la desviación en la cabecera).
pub fn libre_gb() -> u64 {
    let salida = Command::new("df")
        .args(["-P", "-k", "/"])
        .stdin(std::process::Stdio::null())
        .output();
    let Ok(o) = salida else { return 0 };
    let texto = String::from_utf8_lossy(&o.stdout).to_string();
    let Some(linea) = texto.lines().nth(1) else { return 0 };
    let Some(campo) = linea.split_whitespace().nth(3) else { return 0 };
    let kb: u64 = campo.parse().unwrap_or(0);
    (kb * 1024) / (1024 * 1024 * 1024)
}

/// MB de RAM según `/proc/meminfo` (ver la desviación en la cabecera).
pub fn mem_mb() -> u64 {
    if let Ok(texto) = std::fs::read_to_string("/proc/meminfo") {
        for linea in texto.lines() {
            if let Some(resto) = linea.strip_prefix("MemTotal:") {
                if let Some(kb) = resto
                    .split_whitespace()
                    .next()
                    .and_then(|n| n.parse::<u64>().ok())
                {
                    return kb / 1024;
                }
            }
        }
    }
    0
}

fn repr_lista(nombres: &[String]) -> String {
    if nombres.is_empty() {
        return "—".to_string();
    }
    let partes: Vec<String> = nombres.iter().map(|n| format!("'{n}'")).collect();
    format!("[{}]", partes.join(", "))
}

pub fn verificar(ctx: &Ctx) -> i32 {
    let mut fallos: Vec<String> = Vec::new();
    let mut avisos: Vec<String> = Vec::new();

    println!("  java        : {}", java_version());
    if !cual(&java_bin()) {
        fallos.push("no hay java utilizable".to_string());
    } else if !java_version().starts_with("21") {
        fallos.push(format!(
            "java {} — el proyecto compila con JDK 21 ({})",
            java_version(),
            java_bin()
        ));
    }

    let plataformas = listar(&ctx.sdk.join("platforms"));
    let bt = listar(&ctx.sdk.join("build-tools"));
    println!(
        "  sdk         : {} · plataformas={}",
        if ctx.sdk.exists() { "presente" } else { "AUSENTE" },
        repr_lista(&plataformas)
    );
    println!("  build-tools : {}", repr_lista(&bt));
    for p in PLATAFORMAS_MINIMAS {
        if !plataformas.iter().any(|x| x == *p) {
            fallos.push(format!("falta platforms/{p}"));
        }
    }
    for b in BUILD_TOOLS_MINIMAS {
        if !bt.iter().any(|x| x == *b) {
            fallos.push(format!("falta build-tools/{b}"));
        }
    }

    println!(
        "  locale      : {}",
        if locale_utf8() {
            "UTF-8"
        } else {
            "NO UTF-8 ← el informe de tests fallará"
        }
    );
    if !locale_utf8() {
        avisos.push(
            "exportar LANG=C.UTF-8 LC_ALL=C.UTF-8 (ver G34; sin esto el informe HTML de Gradle aborta en tests con nombres no ASCII)"
                .to_string(),
        );
    }

    println!("  gradle-home : {}", tam(&ctx.gradle_home));
    if !ctx.gradle_home.exists() {
        avisos.push("sin caché de Gradle: la primera compilación descargará dependencias (6 GB)".to_string());
    }

    let padre_sdk = ctx.sdk.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    println!("  claro/os    : {}", tam(&padre_sdk));
    let libre = libre_gb();
    println!("  disco libre : {libre} G");
    println!("  swapeo      : {}", tam(Path::new("/swapfile")));
    if libre < 3 {
        fallos.push(format!(
            "quedan {libre} G: por debajo de 3 G el daemon muere a mitad de compilación (medido: 68 min tirados con 1,0 G libres)"
        ));
    } else if libre < 8 {
        avisos.push(format!(
            "quedan {libre} G: una compilación en frío de :app pide ~5 G temporales"
        ));
    }

    if !avisos.is_empty() {
        println!("\n  AVISOS (no impiden compilar):");
        for a in &avisos {
            println!("    · {a}");
        }
    }
    if !fallos.is_empty() {
        println!("\n  VEREDICTO: NO sirve para compilar");
        for f in &fallos {
            println!("    ✗ {f}");
        }
        return 1;
    }
    println!("\n  VEREDICTO: entorno utilizable para compilar");
    0
}

pub fn perfil(ctx: &Ctx) -> i32 {
    let mem = mem_mb();
    let xmx = (mem as f64 * 0.6) as u64;
    let xmx = xmx.clamp(1600, 2500);
    let destino = ctx.home.join(".gradle");
    let _ = std::fs::create_dir_all(&destino);
    let contenido = format!(
        "# Generado por entorno.py --perfil (G34). RAM detectada: {mem} MB.\n\
# Por qué estos valores: con 1,9 GB y sin swap, un daemon con Xmx2g mata la compilación a mitad\n\
# (\"daemon has disappeared\"). Medido: :app de Kototoro con estos valores, 30m39s en frío.\n\
# kotlin.incremental=true a propósito: con false, el `jstack` del daemon mostraba\n\
# `IncrementalCompilerRunner.compileNonIncrementally` y cada compilación de :app volvía a empezar\n\
# de cero (20-30 min). El valor anterior venía de un perfil escrito a mano sin medir.\n\
# No se activa configuration-cache: no está medido con estos proyectos.\n\
org.gradle.jvmargs=-Xmx{xmx}m -XX:MaxMetaspaceSize=512m -Dfile.encoding=UTF-8\n\
org.gradle.parallel=false\n\
org.gradle.workers.max=1\n\
org.gradle.daemon=false\n\
org.gradle.caching=true\n\
kotlin.incremental=true\n\
kotlin.daemon.jvmargs=-Xmx512m\n"
    );
    let ruta = destino.join("gradle.properties");
    let _ = std::fs::write(&ruta, contenido);
    println!(
        "  escrito {} · Xmx={xmx}m para {mem} MB de RAM",
        ruta.to_string_lossy()
    );
    if mem < 2600 {
        println!("  nota: con menos de 2,6 GB conviene el swap de 8 GB de montar_entorno.sh");
    }
    0
}

pub fn capas_imprimir(ctx: &Ctx) -> i32 {
    println!("  {:<12} {:<24} {:<9} {:<9} obligatoria", "capa", "ruta", "tamaño", "huella");
    for c in capas(ctx) {
        println!(
            "  {:<12} {:<24} {:<9} {:<9} {}",
            c.nombre,
            c.ruta.to_string_lossy(),
            tam(&c.ruta),
            huella(&c),
            if c.obligatoria { "True" } else { "False" }
        );
        if !c.ruta.exists() {
            println!("     · ausente — {}", c.por_que);
        }
    }
    0
}

// --- Escritura tar.gz (ustar + gzip de bloques almacenados) ------------------

fn tabla_crc() -> [u32; 256] {
    let mut tabla = [0u32; 256];
    for (i, actual) in tabla.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
        }
        *actual = c;
    }
    tabla
}

struct GzipStored<W: Write> {
    w: W,
    pendiente: Vec<u8>,
    crc: u32,
    tabla: [u32; 256],
    total: u32,
}

impl<W: Write> GzipStored<W> {
    fn nuevo(w: W) -> std::io::Result<Self> {
        let mut g = GzipStored {
            w,
            pendiente: Vec::new(),
            crc: 0xFFFF_FFFF,
            tabla: tabla_crc(),
            total: 0,
        };
        g.w.write_all(&[0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255])?;
        Ok(g)
    }
    fn bloque(&mut self, datos: &[u8], ultimo: bool) -> std::io::Result<()> {
        let cab = [if ultimo { 1u8 } else { 0u8 }];
        let len = datos.len() as u16;
        self.w.write_all(&cab)?;
        self.w.write_all(&len.to_le_bytes())?;
        self.w.write_all(&(!len).to_le_bytes())?;
        self.w.write_all(datos)
    }
    fn alimentar(&mut self, datos: &[u8]) -> std::io::Result<()> {
        for b in datos {
            let idx = ((self.crc ^ *b as u32) & 0xff) as usize;
            self.crc = self.tabla[idx] ^ (self.crc >> 8);
        }
        self.total = self.total.wrapping_add(datos.len() as u32);
        self.pendiente.extend_from_slice(datos);
        while self.pendiente.len() > 65535 {
            let bloque: Vec<u8> = self.pendiente.drain(..65535).collect();
            self.bloque(&bloque, false)?;
        }
        Ok(())
    }
    fn terminar(mut self) -> std::io::Result<W> {
        let resto = std::mem::take(&mut self.pendiente);
        self.bloque(&resto, true)?;
        let crc_final = !self.crc;
        self.w.write_all(&crc_final.to_le_bytes())?;
        self.w.write_all(&self.total.to_le_bytes())?;
        self.w.flush()?;
        Ok(self.w)
    }
}

#[derive(Debug, Clone)]
struct EntradaTar {
    nombre_arc: String,
    ruta_abs: PathBuf,
    tipo: u8,
    modo: u32,
    uid: u32,
    gid: u32,
    tamano: u64,
    mtime: u64,
    enlace: String,
}

fn modo_uid_gid(ruta: &Path) -> (u32, u32, u32) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let Ok(m) = std::fs::symlink_metadata(ruta) {
            return (m.mode() & 0o7777, m.uid(), m.gid());
        }
    }
    (0o644, 0, 0)
}

fn mtime_de(ruta: &Path) -> u64 {
    std::fs::symlink_metadata(ruta)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn recolectar(ruta_abs: &Path, arc: &str, out: &mut Vec<EntradaTar>) {
    let Ok(meta) = std::fs::symlink_metadata(ruta_abs) else {
        return;
    };
    let ft = meta.file_type();
    let (modo, uid, gid) = modo_uid_gid(ruta_abs);
    let mtime = mtime_de(ruta_abs);
    if ft.is_symlink() {
        let destino = std::fs::read_link(ruta_abs)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        out.push(EntradaTar {
            nombre_arc: arc.to_string(),
            ruta_abs: ruta_abs.to_path_buf(),
            tipo: b'2',
            modo,
            uid,
            gid,
            tamano: 0,
            mtime,
            enlace: destino,
        });
        return;
    }
    if ft.is_dir() {
        out.push(EntradaTar {
            nombre_arc: arc.to_string(),
            ruta_abs: ruta_abs.to_path_buf(),
            tipo: b'5',
            modo,
            uid,
            gid,
            tamano: 0,
            mtime,
            enlace: String::new(),
        });
        let mut hijos: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(ruta_abs) {
            for e in rd.flatten() {
                hijos.push(e.path());
            }
        }
        hijos.sort();
        for hijo in hijos {
            let nombre = hijo
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            recolectar(&hijo, &format!("{arc}/{nombre}"), out);
        }
        return;
    }
    if ft.is_file() {
        out.push(EntradaTar {
            nombre_arc: arc.to_string(),
            ruta_abs: ruta_abs.to_path_buf(),
            tipo: b'0',
            modo,
            uid,
            gid,
            tamano: meta.len(),
            mtime,
            enlace: String::new(),
        });
    }
    // Ficheros especiales: se omiten (declarado en la cabecera).
}

fn poner_campo(h: &mut [u8; 512], rango: std::ops::Range<usize>, datos: &[u8]) {
    let n = datos.len().min(rango.len());
    h[rango.start..rango.start + n].copy_from_slice(&datos[..n]);
}

fn poner_octal(h: &mut [u8; 512], rango: std::ops::Range<usize>, valor: u64) {
    let digitos = rango.len() - 1;
    let texto = format!("{:0digito$o}\0", valor, digito = digitos);
    poner_campo(h, rango, texto.as_bytes());
}

fn dividir_nombre(arc: &str) -> (String, String) {
    if arc.len() <= 100 {
        return (arc.to_string(), String::new());
    }
    let mut elegido: Option<(String, String)> = None;
    for (i, _) in arc.match_indices('/') {
        let (pre, resto) = arc.split_at(i);
        let resto = &resto[1..];
        if pre.len() <= 155 && !resto.is_empty() && resto.len() <= 100 {
            elegido = Some((resto.to_string(), pre.to_string()));
        }
    }
    elegido.unwrap_or_else(|| (arc.chars().take(100).collect(), String::new()))
}

fn cabecera_tar(e: &EntradaTar) -> [u8; 512] {
    let mut h = [0u8; 512];
    let (nombre, prefijo) = dividir_nombre(&e.nombre_arc);
    poner_campo(&mut h, 0..100, nombre.as_bytes());
    poner_octal(&mut h, 100..108, e.modo as u64);
    poner_octal(&mut h, 108..116, e.uid as u64);
    poner_octal(&mut h, 116..124, e.gid as u64);
    poner_octal(&mut h, 124..136, e.tamano);
    poner_octal(&mut h, 136..148, e.mtime);
    for b in &mut h[148..156] {
        *b = b' ';
    }
    h[156] = e.tipo;
    poner_campo(&mut h, 157..257, e.enlace.as_bytes());
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    let usuario = std::env::var("USER").unwrap_or_default();
    poner_campo(&mut h, 265..297, usuario.as_bytes());
    poner_campo(&mut h, 329..337, b"0000000\0");
    poner_campo(&mut h, 337..345, b"0000000\0");
    poner_campo(&mut h, 345..500, prefijo.as_bytes());
    let suma: u32 = h.iter().map(|b| *b as u32).sum();
    let campo = format!("{:06o}\0 ", suma);
    poner_campo(&mut h, 148..156, campo.as_bytes());
    h
}

fn escribir_tar_gz(salida: &Path, raiz_capa: &Path) -> Result<u64, String> {
    let arc_raiz = raiz_capa
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut entradas = Vec::new();
    recolectar(raiz_capa, &arc_raiz, &mut entradas);
    let fichero = std::fs::File::create(salida).map_err(|e| e.to_string())?;
    let mut gz = GzipStored::nuevo(std::io::BufWriter::new(fichero)).map_err(|e| e.to_string())?;
    for e in &entradas {
        gz.alimentar(&cabecera_tar(e)).map_err(|err| err.to_string())?;
        if e.tipo == b'0' {
            let mut f = std::fs::File::open(&e.ruta_abs).map_err(|err| err.to_string())?;
            let mut buf = vec![0u8; 8192];
            loop {
                let n = f.read(&mut buf).map_err(|err| err.to_string())?;
                if n == 0 {
                    break;
                }
                gz.alimentar(&buf[..n]).map_err(|err| err.to_string())?;
            }
            let resto = (512 - (e.tamano % 512)) % 512;
            if resto > 0 {
                gz.alimentar(&vec![0u8; resto as usize])
                    .map_err(|err| err.to_string())?;
            }
        }
    }
    gz.alimentar(&[0u8; 1024]).map_err(|err| err.to_string())?;
    gz.terminar().map_err(|err| err.to_string())?;
    Ok(std::fs::metadata(salida).map(|m| m.len()).unwrap_or(0))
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

fn ahora_utc() -> String {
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
    format!("{anio:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

pub fn redondea1(x: f64) -> f64 {
    (x * 10.0).round_ties_even() / 10.0
}

struct Guardada {
    capa: String,
    fichero: String,
    bytes: u64,
    segundos: f64,
    origen: String,
}

pub fn guardar(ctx: &Ctx, destino: &str) -> i32 {
    let d = PathBuf::from(destino);
    let _ = std::fs::create_dir_all(&d);
    let mut guardadas: Vec<Guardada> = Vec::new();
    for c in capas(ctx) {
        if !c.ruta.exists() {
            continue;
        }
        if c.define.is_empty() {
            println!(
                "  {:<12} no se empaqueta: sin ficheros que la definan (se reconstruye con git)",
                c.nombre
            );
            continue;
        }
        let nombre = format!("{}-{}.tar.gz", c.nombre, huella(&c));
        let ruta = d.join(&nombre);
        let t0 = std::time::Instant::now();
        match escribir_tar_gz(&ruta, &c.ruta) {
            Ok(bytes) => {
                let secs = t0.elapsed().as_secs_f64();
                guardadas.push(Guardada {
                    capa: c.nombre.clone(),
                    fichero: nombre.clone(),
                    bytes,
                    segundos: redondea1(secs),
                    origen: c.ruta.to_string_lossy().to_string(),
                });
                println!("  {:<34} {:6.1} MB  ({secs:.0}s)", nombre, bytes as f64 / 1e6);
            }
            Err(e) => {
                eprintln!("  error: no se pudo empaquetar {nombre}: {e}");
                return 1;
            }
        }
    }
    if let Some(padre) = ctx.estado.parent() {
        if !padre.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(padre);
        }
    }
    let mut texto = String::from("{\n");
    texto.push_str(&format!("  \"guardado_en\": \"{}\",\n", ahora_utc()));
    if guardadas.is_empty() {
        texto.push_str("  \"capas\": []\n");
    } else {
        texto.push_str("  \"capas\": [\n");
        for (i, g) in guardadas.iter().enumerate() {
            if i > 0 {
                texto.push_str(",\n");
            }
            texto.push_str(&format!(
                "    {{\n      \"capa\": \"{}\",\n      \"fichero\": \"{}\",\n      \"bytes\": {},\n      \"segundos\": {:.1},\n      \"origen\": \"{}\"\n    }}",
                escape_json(&g.capa),
                escape_json(&g.fichero),
                g.bytes,
                g.segundos,
                escape_json(&g.origen)
            ));
        }
        texto.push_str("\n  ]\n");
    }
    texto.push_str("}\n");
    let _ = std::fs::write(&ctx.estado, texto);
    println!("  estado: {}", ctx.estado.to_string_lossy());
    0
}

// --- Lectura tar.gz (inflate propio) y restauración segura --------------------

struct Bits<'a> {
    datos: &'a [u8],
    pos: usize,
}

impl<'a> Bits<'a> {
    fn leer(&mut self, n: u32) -> Option<u32> {
        let mut v = 0u32;
        for i in 0..n {
            let byte = *self.datos.get(self.pos / 8)?;
            let bit = (byte >> (self.pos % 8)) & 1;
            v |= (bit as u32) << i;
            self.pos += 1;
        }
        Some(v)
    }
    fn alinear_byte(&mut self) {
        self.pos = (self.pos + 7) / 8 * 8;
    }
}

struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn construir(lengths: &[u8]) -> Option<Huffman> {
        let mut counts = [0u16; 16];
        for l in lengths {
            if *l > 15 {
                return None;
            }
            counts[*l as usize] += 1;
        }
        counts[0] = 0;
        let mut left: i32 = 1;
        for len in 1..16 {
            left <<= 1;
            left -= counts[len] as i32;
            if left < 0 {
                return None;
            }
        }
        let mut offs = [0u16; 16];
        for len in 1..16 {
            offs[len] = offs[len - 1] + counts[len - 1];
        }
        // offs[len] debe ser el inicio de los símbolos de esa longitud:
        // se recalcula bien abajo con un desplazamiento acumulado.
        let mut inicio = [0u16; 16];
        let mut acumulado: u16 = 0;
        for len in 1..16 {
            inicio[len] = acumulado;
            acumulado += counts[len];
        }
        let total = acumulado as usize;
        let mut symbols = vec![0u16; total];
        let mut copia_inicio = inicio;
        for (sym, l) in lengths.iter().enumerate() {
            if *l != 0 {
                symbols[copia_inicio[*l as usize] as usize] = sym as u16;
                copia_inicio[*l as usize] += 1;
            }
        }
        let _ = offs;
        Some(Huffman { counts, symbols })
    }
    fn decodificar(&self, bits: &mut Bits) -> Option<u16> {
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..16 {
            code |= bits.leer(1)? as i32;
            let count = self.counts[len] as i32;
            if code - first < count {
                return self.symbols.get((index + (code - first)) as usize).copied();
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

const LONG_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LONG_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

fn bloque_inflate(bits: &mut Bits, out: &mut Vec<u8>, lit: &Huffman, dist: &Huffman) -> Option<()> {
    loop {
        let sym = lit.decodificar(bits)?;
        match sym {
            256 => return Some(()),
            0..=255 => out.push(sym as u8),
            257..=285 => {
                let i = (sym - 257) as usize;
                if i >= LONG_BASE.len() {
                    // 285 es el código 258 sin bits extra: LONG_BASE[28]=258 ya vale.
                    return None;
                }
                let len = LONG_BASE[i] as usize + bits.leer(LONG_EXTRA[i])? as usize;
                let dsym = dist.decodificar(bits)? as usize;
                if dsym >= DIST_BASE.len() {
                    return None;
                }
                let distancia = DIST_BASE[dsym] as usize + bits.leer(DIST_EXTRA[dsym])? as usize;
                if distancia == 0 || distancia > out.len() {
                    return None;
                }
                let inicio = out.len() - distancia;
                for k in 0..len {
                    let b = out[inicio + k];
                    out.push(b);
                }
            }
            _ => return None,
        }
    }
}

fn inflate(datos: &[u8]) -> Option<Vec<u8>> {
    let mut bits = Bits { datos, pos: 0 };
    let mut out: Vec<u8> = Vec::new();
    loop {
        let ultimo = bits.leer(1)?;
        let tipo = bits.leer(2)?;
        match tipo {
            0 => {
                bits.alinear_byte();
                let inicio = bits.pos / 8;
                if inicio + 4 > datos.len() {
                    return None;
                }
                let len = u16::from_le_bytes([datos[inicio], datos[inicio + 1]]) as usize;
                let nlen = u16::from_le_bytes([datos[inicio + 2], datos[inicio + 3]]) as usize;
                if len != (!nlen & 0xffff) {
                    return None;
                }
                let desde = inicio + 4;
                if desde + len > datos.len() {
                    return None;
                }
                out.extend_from_slice(&datos[desde..desde + len]);
                bits.pos = (desde + len) * 8;
            }
            1 => {
                let mut litlen = [0u8; 288];
                for (i, l) in litlen.iter_mut().enumerate() {
                    *l = match i {
                        0..=143 => 8,
                        144..=255 => 9,
                        256..=279 => 7,
                        _ => 8,
                    };
                }
                let distlen = [5u8; 32];
                let lit = Huffman::construir(&litlen)?;
                let dist = Huffman::construir(&distlen)?;
                bloque_inflate(&mut bits, &mut out, &lit, &dist)?;
            }
            2 => {
                let hlit = bits.leer(5)? as usize + 257;
                let hdist = bits.leer(5)? as usize + 1;
                let hclen = bits.leer(4)? as usize + 4;
                if hlit > 286 || hdist > 32 || hlit + hdist > 320 {
                    return None;
                }
                let orden = [16usize, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
                let mut longitudes_codigo = [0u8; 19];
                for i in 0..hclen {
                    longitudes_codigo[orden[i]] = bits.leer(3)? as u8;
                }
                let codigo = Huffman::construir(&longitudes_codigo)?;
                let total = hlit + hdist;
                let mut longitudes = vec![0u8; total];
                let mut i = 0;
                while i < total {
                    let sym = codigo.decodificar(&mut bits)?;
                    match sym {
                        0..=15 => {
                            longitudes[i] = sym as u8;
                            i += 1;
                        }
                        16 => {
                            if i == 0 {
                                return None;
                            }
                            let previo = longitudes[i - 1];
                            let repetir = 3 + bits.leer(2)? as usize;
                            for _ in 0..repetir {
                                if i >= total {
                                    return None;
                                }
                                longitudes[i] = previo;
                                i += 1;
                            }
                        }
                        17 => {
                            let repetir = 3 + bits.leer(3)? as usize;
                            for _ in 0..repetir {
                                if i >= total {
                                    return None;
                                }
                                longitudes[i] = 0;
                                i += 1;
                            }
                        }
                        18 => {
                            let repetir = 11 + bits.leer(7)? as usize;
                            for _ in 0..repetir {
                                if i >= total {
                                    return None;
                                }
                                longitudes[i] = 0;
                                i += 1;
                            }
                        }
                        _ => return None,
                    }
                }
                let lit = Huffman::construir(&longitudes[..hlit])?;
                let dist = Huffman::construir(&longitudes[hlit..])?;
                bloque_inflate(&mut bits, &mut out, &lit, &dist)?;
            }
            _ => return None,
        }
        if ultimo == 1 {
            break;
        }
    }
    Some(out)
}

fn gunzip(datos: &[u8]) -> Option<Vec<u8>> {
    if datos.len() < 18 || datos[0] != 0x1f || datos[1] != 0x8b || datos[2] != 8 {
        return None;
    }
    let flg = datos[3];
    let mut pos = 10usize;
    if flg & 0x04 != 0 {
        if pos + 2 > datos.len() {
            return None;
        }
        let xlen = u16::from_le_bytes([datos[pos], datos[pos + 1]]) as usize;
        pos += 2 + xlen;
    }
    if flg & 0x08 != 0 {
        while pos < datos.len() && datos[pos] != 0 {
            pos += 1;
        }
        pos += 1;
    }
    if flg & 0x10 != 0 {
        while pos < datos.len() && datos[pos] != 0 {
            pos += 1;
        }
        pos += 1;
    }
    if flg & 0x02 != 0 {
        pos += 2;
    }
    if pos >= datos.len() {
        return None;
    }
    inflate(&datos[pos..])
}

#[derive(Debug, Clone)]
struct Leida {
    nombre: String,
    modo: u32,
    tipo: u8,
    enlace: String,
    mtime: u64,
    datos: Vec<u8>,
}

fn campo_str(b: &[u8]) -> String {
    let fin = b.iter().position(|x| *x == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..fin]).to_string()
}

fn campo_num(b: &[u8]) -> u64 {
    if !b.is_empty() && b[0] & 0x80 != 0 {
        let mut v: u64 = (b[0] & 0x7f) as u64;
        for x in &b[1..] {
            v = (v << 8) | *x as u64;
        }
        return v;
    }
    let texto = String::from_utf8_lossy(b);
    let limpio = texto.trim_matches(|c: char| c == '\0' || c == ' ');
    u64::from_str_radix(limpio, 8).unwrap_or(0)
}

fn leer_tar(datos_gz: &[u8]) -> Option<Vec<Leida>> {
    let bruto = gunzip(datos_gz)?;
    let mut entradas = Vec::new();
    let mut pos = 0usize;
    let mut pax_path: Option<String> = None;
    let mut pax_link: Option<String> = None;
    let mut pax_size: Option<u64> = None;
    let mut pax_mtime: Option<u64> = None;
    let mut gnu_name: Option<String> = None;
    let mut gnu_link: Option<String> = None;
    while pos + 512 <= bruto.len() {
        let bloque = &bruto[pos..pos + 512];
        if bloque.iter().all(|b| *b == 0) {
            break;
        }
        let tipo = bloque[156];
        let tam_cabecera = campo_num(&bloque[124..136]);
        let tam = pax_size.take().unwrap_or(tam_cabecera);
        let inicio_datos = pos + 512;
        if inicio_datos + tam as usize > bruto.len() {
            return None;
        }
        let datos = bruto[inicio_datos..inicio_datos + tam as usize].to_vec();
        pos = inicio_datos + ((tam as usize + 511) / 512) * 512;
        match tipo {
            b'x' | b'g' => {
                if tipo == b'x' {
                    // Registros pax: "<len> clave=valor\n"
                    let mut i = 0usize;
                    while i < datos.len() {
                        let resto = &datos[i..];
                        let Some(espacio) = resto.iter().position(|b| *b == b' ') else { break };
                        let Ok(longitud) = std::str::from_utf8(&resto[..espacio])
                            .unwrap_or("0")
                            .parse::<usize>()
                        else {
                            break;
                        };
                        if longitud == 0 || i + longitud > datos.len() {
                            break;
                        }
                        let registro = &datos[i..i + longitud];
                        let texto = String::from_utf8_lossy(registro);
                        if let Some(eq) = texto.find('=') {
                            let clave = texto[espacio + 1..eq].to_string();
                            let valor = texto[eq + 1..].trim_end_matches('\n').to_string();
                            match clave.as_str() {
                                "path" => pax_path = Some(valor),
                                "linkpath" => pax_link = Some(valor),
                                "size" => pax_size = valor.parse::<u64>().ok(),
                                "mtime" => {
                                    pax_mtime = valor.split('.').next().and_then(|s| s.parse::<u64>().ok())
                                }
                                _ => {}
                            }
                        }
                        i += longitud;
                    }
                }
                continue;
            }
            b'L' => {
                gnu_name = Some(campo_str(&datos));
                continue;
            }
            b'K' => {
                gnu_link = Some(campo_str(&datos));
                continue;
            }
            _ => {}
        }
        let nombre_corto = campo_str(&bloque[0..100]);
        let prefijo = campo_str(&bloque[345..500]);
        let nombre_ustar = if prefijo.is_empty() {
            nombre_corto.clone()
        } else {
            format!("{prefijo}/{nombre_corto}")
        };
        let nombre = pax_path
            .take()
            .or_else(|| gnu_name.take())
            .unwrap_or(nombre_ustar);
        let enlace = pax_link
            .take()
            .or_else(|| gnu_link.take())
            .unwrap_or_else(|| campo_str(&bloque[157..257]));
        let mtime = pax_mtime.take().unwrap_or_else(|| campo_num(&bloque[136..148]));
        entradas.push(Leida {
            nombre,
            modo: campo_num(&bloque[100..108]) as u32,
            tipo,
            enlace,
            mtime,
            datos,
        });
    }
    Some(entradas)
}

fn ruta_segura(destino_raiz: &Path, nombre: &str) -> Option<PathBuf> {
    let ruta = Path::new(nombre);
    if ruta.is_absolute() {
        return None;
    }
    let mut partes: Vec<std::ffi::OsString> = Vec::new();
    for c in ruta.components() {
        match c {
            Component::Normal(n) => partes.push(n.to_os_string()),
            Component::CurDir => {}
            Component::ParentDir => {
                if partes.pop().is_none() {
                    return None;
                }
            }
            _ => return None,
        }
    }
    if partes.is_empty() {
        return None;
    }
    let mut out = destino_raiz.to_path_buf();
    for p in partes {
        out.push(p);
    }
    Some(out)
}

fn dentro_de(raiz: &Path, destino: &Path) -> bool {
    normalizar(destino).starts_with(normalizar(raiz))
}

fn aplicar_modo_mtime(ruta: &Path, modo: u32, mtime: u64) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if modo != 0 {
            let _ = std::fs::set_permissions(ruta, std::fs::Permissions::from_mode(modo & 0o777));
        }
    }
    if mtime > 0 {
        if let Ok(f) = std::fs::OpenOptions::new().write(true).open(ruta) {
            let tiempos = std::fs::FileTimes::new()
                .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(mtime));
            let _ = f.set_times(tiempos);
        }
    }
}

fn extraer(entradas: &[Leida], destino_raiz: &Path) {
    for e in entradas {
        let Some(destino) = ruta_segura(destino_raiz, &e.nombre) else {
            continue;
        };
        match e.tipo {
            b'5' => {
                let _ = std::fs::create_dir_all(&destino);
                aplicar_modo_mtime(&destino, e.modo, e.mtime);
            }
            b'0' | 0 => {
                if let Some(padre) = destino.parent() {
                    let _ = std::fs::create_dir_all(padre);
                }
                if std::fs::write(&destino, &e.datos).is_ok() {
                    aplicar_modo_mtime(&destino, e.modo, e.mtime);
                }
            }
            b'2' => {
                if e.enlace.is_empty() {
                    continue;
                }
                let crudo_enlace = Path::new(&e.enlace);
                let destino_enlace = if crudo_enlace.is_absolute() {
                    crudo_enlace.to_path_buf()
                } else {
                    destino
                        .parent()
                        .map(|p| p.join(crudo_enlace))
                        .unwrap_or_default()
                };
                if !dentro_de(destino_raiz, &destino_enlace) {
                    continue;
                }
                if let Some(padre) = destino.parent() {
                    let _ = std::fs::create_dir_all(padre);
                }
                if destino.symlink_metadata().is_ok() && !destino.is_dir() {
                    let _ = std::fs::remove_file(&destino);
                }
                #[cfg(unix)]
                {
                    let _ = std::os::unix::fs::symlink(&e.enlace, &destino);
                }
            }
            b'1' => {
                let Some(origen) = ruta_segura(destino_raiz, &e.enlace) else {
                    continue;
                };
                if !origen.exists() {
                    continue;
                }
                if let Some(padre) = destino.parent() {
                    let _ = std::fs::create_dir_all(padre);
                }
                if destino.symlink_metadata().is_ok() && !destino.is_dir() {
                    let _ = std::fs::remove_file(&destino);
                }
                let _ = std::fs::hard_link(&origen, &destino);
            }
            _ => continue,
        }
    }
}

pub fn restaurar(ctx: &Ctx, origen: &str) -> i32 {
    let d = PathBuf::from(origen);
    if !d.exists() {
        println!("  no existe el almacén: {}", normalizar(&d).to_string_lossy());
        return 2;
    }
    for c in capas(ctx) {
        let nombre_tar = format!("{}-{}.tar.gz", c.nombre, huella(&c));
        let ruta = d.join(&nombre_tar);
        if !ruta.exists() {
            println!(
                "  {:<12} sin capa empaquetada para la huella {} → hay que reconstruirla",
                c.nombre,
                huella(&c)
            );
            continue;
        }
        let t0 = std::time::Instant::now();
        let destino_raiz = c
            .ruta
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let extraido = std::fs::read(&ruta)
            .ok()
            .and_then(|bytes| leer_tar(&bytes))
            .map(|entradas| extraer(&entradas, &destino_raiz));
        match extraido {
            Some(()) => println!(
                "  {:<12} restaurada en {:.0}s desde {}",
                c.nombre,
                t0.elapsed().as_secs_f64(),
                ruta.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
            ),
            None => {
                eprintln!("  error: tar ilegible en {}", nombre_tar);
            }
        }
    }
    0
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().to_string())
        .collect();
    if args.is_empty() {
        print!("{AYUDA}");
        println!();
        return std::process::ExitCode::from(2);
    }
    let ctx = Ctx::por_defecto();
    let codigo = match args[0].as_str() {
        "--verificar" => verificar(&ctx),
        "--perfil" => perfil(&ctx),
        "--capas" => capas_imprimir(&ctx),
        "--guardar" if args.len() > 1 => guardar(&ctx, &args[1]),
        "--restaurar" if args.len() > 1 => restaurar(&ctx, &args[1]),
        _ => {
            print!("{AYUDA}");
            println!();
            return std::process::ExitCode::from(2);
        }
    };
    std::process::ExitCode::from(codigo as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx_temp(tag: &str) -> (Ctx, PathBuf) {
        let base = std::env::temp_dir().join(format!("entorno-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let sdk = base.join("android-sdk");
        std::fs::create_dir_all(sdk.join("platforms/android-36")).unwrap();
        std::fs::write(sdk.join("platforms/android-36/android.jar"), b"jar").unwrap();
        std::fs::create_dir_all(sdk.join("build-tools/36.0.0")).unwrap();
        let gradle = base.join("gradle-home");
        std::fs::create_dir_all(&gradle).unwrap();
        std::fs::write(gradle.join("cache.bin"), b"cache").unwrap();
        let taller = base.join("taller");
        std::fs::create_dir_all(&taller).unwrap();
        let montar = base.join("montar_entorno.sh");
        std::fs::write(&montar, "echo montar\n").unwrap();
        let home = base.join("home");
        std::fs::create_dir_all(home.join(".gradle")).unwrap();
        std::fs::write(home.join(".gradle/gradle.properties"), "org.gradle.jvmargs=-Xmx1g\n").unwrap();
        let ctx = Ctx {
            sdk: sdk.clone(),
            gradle_home: gradle,
            taller,
            estado: base.join("estado.json"),
            montar_define: montar,
            home,
        };
        (ctx, base)
    }

    #[test]
    fn la_huella_cambia_si_cambia_lo_que_define() {
        let (ctx, base) = ctx_temp("huella");
        let cs = capas(&ctx);
        let h1 = huella(&cs[0]);
        assert_eq!(h1.len(), 16);
        std::fs::write(&ctx.montar_define, "echo distinto\n").unwrap();
        assert_ne!(h1, huella(&cs[0]));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn guardar_y_restaurar_roundtrip() {
        let (ctx, base) = ctx_temp("roundtrip");
        let almacen = base.join("almacen");
        assert_eq!(guardar(&ctx, &almacen.to_string_lossy()), 0);
        let cs = capas(&ctx);
        let tar_sdk = almacen.join(format!("sdk-{}.tar.gz", huella(&cs[0])));
        assert!(tar_sdk.exists());
        // clones no se empaqueta (sin define)
        assert!(!almacen.join(format!("clones-{}.tar.gz", huella(&cs[2]))).exists());
        std::fs::write(ctx.sdk.join("platforms/android-36/android.jar"), b"cambiado").unwrap();
        std::fs::remove_file(ctx.sdk.join("build-tools/36.0.0/.keep")).unwrap_or(());
        assert_eq!(restaurar(&ctx, &almacen.to_string_lossy()), 0);
        assert_eq!(
            std::fs::read(ctx.sdk.join("platforms/android-36/android.jar")).unwrap(),
            b"jar"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn un_nombre_largo_usa_prefijo_y_vuelve() {
        let (ctx, base) = ctx_temp("largo");
        let profundo = ctx.sdk.join("platforms/android-36/datos-res-valores-idioma/largo/nombre-bastante-extenso-para-forzar-prefijo.txt");
        std::fs::create_dir_all(profundo.parent().unwrap()).unwrap();
        std::fs::write(&profundo, b"profundo").unwrap();
        let almacen = base.join("almacen2");
        assert_eq!(guardar(&ctx, &almacen.to_string_lossy()), 0);
        std::fs::remove_file(&profundo).unwrap();
        assert_eq!(restaurar(&ctx, &almacen.to_string_lossy()), 0);
        assert_eq!(std::fs::read(&profundo).unwrap(), b"profundo");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn verificar_sin_minimas_devuelve_1() {
        let (mut ctx, base) = ctx_temp("verifica");
        std::fs::remove_dir_all(ctx.sdk.join("platforms")).unwrap();
        ctx.sdk = base.join("sdk-vacio");
        std::fs::create_dir_all(&ctx.sdk).unwrap();
        assert_eq!(verificar(&ctx), 1);
    }

    #[test]
    fn perfil_escribe_el_properties() {
        let (ctx, base) = ctx_temp("perfil");
        assert_eq!(perfil(&ctx), 0);
        let contenido = std::fs::read_to_string(ctx.home.join(".gradle/gradle.properties")).unwrap();
        assert!(contenido.contains("org.gradle.jvmargs=-Xmx"));
        assert!(contenido.ends_with("kotlin.daemon.jvmargs=-Xmx512m\n"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn version_y_sha() {
        assert_eq!(extraer_version("openjdk version \"21.0.13.1\" 2026\n").as_deref(), Some("21.0.13.1"));
        assert_eq!(extraer_version("nada"), None);
        assert_eq!(sha_fichero(Path::new("/no/existe")), "-");
    }
}

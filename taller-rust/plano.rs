//! plano.rs · ¿nuestros clones van al día contra la foto del espejo?
//!
//! Par Rust de `espacio-trabajo/espejos/plano.py` (misma salida y mismo código
//! de salida sobre el alcance declarado abajo).
//! Qué hace: para cada repo de la lista del espejo busca su clon local en
//! `~/projects/` y compara su HEAD con el que `espejo.py` dejó en
//! `estado.json`. Dice, por repo: al día, distinto, sin clon local, o sin
//! `.git` (un tarball no se puede medir: se dice y no se inventa).
//! Qué no hace: no descarga ni actualiza clones, no lee la red.
//! Desviaciones declaradas frente al Python:
//! - La lista de repos va embebida (es la `REPOS` de `espejo.py` al migrar);
//!   si aquella cambia, hay que actualizar esta copia.
//! - El `estado.json` por defecto se resuelve junto al ejecutable
//!   (`espacio-trabajo/espejos/estado.json` bajo la raíz del repo); el Python
//!   lo busca junto al script, que vive en esa misma carpeta. Un estado
//!   ilegible o con JSON inválido se trata como vacío; el Python tronaría.
//! - Un `head` que no es cadena se trata como ausente (el Python tronaría al
//!   formatearlo). Un comando `git` que pasa de 30 s se mata y cuenta como
//!   vacío (el Python levantaría `TimeoutExpired`).
//! Uso: plano [--proyectos DIR] [--estado RUTA] | --autoprueba
//! Códigos: 0 ningún clon medible va distinto del espejo · 1 hay alguno distinto · 2 uso

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

/// La docstring del Python, tal cual: el error de uso la imprime y sale 2.
const AYUDA: &str = r#"plano.py · ¿nuestros clones van al día contra la foto del espejo?

Qué hace : para cada repo de `espejo.REPOS` busca su clon local en `~/projects/`
            y compara su HEAD con el que `espejo.py` dejó en `estado.json`.
            Dice, por repo: al día, distinto (con adelante/atrás según las refs
            locales, que pueden estar viejas), sin clon local, o sin `.git`
            (un tarball no se puede medir: se dice y no se inventa).
Qué no hace: no descarga ni actualiza clones, no lee la red, y no afirma
            adelante/atrás contra el remoto si no hay refs locales con qué.
Uso      : plano.py [--proyectos DIR] [--estado RUTA]
           plano.py --autoprueba
Códigos  : 0 ningún clon medible va distinto del espejo · 1 hay alguno distinto · 2 uso

Reconstruido el 2026-12-27 desde el informe del 2026-12-12
(`taller-informes/espacio-trabajo-espejos.md`), que lo declaraba no aplicable
porque entonces los clones eran tarballs sin `.git` y fijaba `/home/user`.
Hoy los clones de `~/projects/` sí son git: la comprobación ya es aplicable.
"#;

/// La lista `REPOS` de `espejo.py`, en el mismo orden (ver la desviación arriba).
pub const REPOS: &[&str] = &[
    "Harrys-HQ/ShinKu",
    "salmanbappi/AniZen",
    "Kototoro-app/Kototoro",
    "PineappleTwilight/hyoukan",
    "NuvioMedia/NuvioMobile",
    "AnantPlay/android",
    "anshdeepofficial1/AniDash",
    "ProjectNox-org/anime-extensoes",
    "Suwayomi/Suwayomi-Server",
    "Alex17273747576777/entorno-de-herramientas-de-trabajo",
    "Alex17273747576777/la-bandita-archivo",
    "Alex17273747576777/normas-de-diseno",
    "Alex17273747576777/orion-catalogo-audit",
];

/// `git -C ruta ...args`: stdout recortado si sale 0; vacío en cualquier otro
/// caso (incluido el timeout, ver la cabecera).
pub fn git_de(ruta: &Path, args: &[&str]) -> String {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(ruta).args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut hijo = match cmd.spawn() {
        Ok(h) => h,
        Err(_) => return String::new(),
    };
    let mut so = hijo.stdout.take();
    let th = std::thread::spawn(move || {
        let mut b = Vec::new();
        if let Some(s) = so.as_mut() {
            let _ = s.read_to_end(&mut b);
        }
        b
    });
    let inicio = Instant::now();
    let estado = loop {
        match hijo.try_wait() {
            Ok(Some(e)) => break Some(e),
            Ok(None) => {
                if inicio.elapsed() > Duration::from_secs(30) {
                    let _ = hijo.kill();
                    let _ = hijo.wait();
                    break None;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => break None,
        }
    };
    let out = th.join().unwrap_or_default();
    match estado {
        Some(e) if e.success() => String::from_utf8_lossy(&out).trim().to_string(),
        _ => String::new(),
    }
}

/// El clon local de un repo: por nombre (sin distinguir caja) en `proyectos/`.
pub fn localizar(clave: &str, proyectos: &Path) -> Option<PathBuf> {
    let base = match clave.split_once('/') {
        Some((_, resto)) => resto.to_string(),
        None => clave.to_string(),
    };
    let directo = proyectos.join(&base);
    if directo.is_dir() {
        return Some(directo);
    }
    if !proyectos.is_dir() {
        return None;
    }
    let mut entradas: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(proyectos) {
        for e in rd.flatten() {
            entradas.push(e.path());
        }
    }
    entradas.sort();
    for d in entradas {
        if d.is_dir() {
            let nombre = d.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if nombre.to_lowercase() == base.to_lowercase() {
                return Some(d);
            }
        }
    }
    None
}

/// (sha, rama, sucio) de un clon; None si no es legible como repo git.
pub fn leer_clon(ruta: &Path) -> Option<(String, String, bool)> {
    if !ruta.join(".git").exists() {
        return None;
    }
    let sha = git_de(ruta, &["rev-parse", "HEAD"]);
    if sha.is_empty() {
        return None;
    }
    let rama = {
        let r = git_de(ruta, &["branch", "--show-current"]);
        if r.is_empty() {
            "(detach)".to_string()
        } else {
            r
        }
    };
    let sucio = !git_de(ruta, &["status", "--porcelain"]).is_empty();
    Some((sha, rama, sucio))
}

pub fn clasificar(local: Option<&str>, espejo_head: Option<&str>) -> String {
    let Some(local) = local else {
        return "sin .git (no medible)".to_string();
    };
    match espejo_head {
        None => "sin espejo previo".to_string(),
        Some("") => "sin espejo previo".to_string(),
        Some(h) if h == local => "al día".to_string(),
        Some(_) => "distinto".to_string(),
    }
}

pub fn plano_con<F: FnMut(String)>(proyectos: &Path, heads: &BTreeMap<String, String>, salida: &mut F) -> i32 {
    let mut distintos = 0;
    for clave in REPOS {
        let ruta = localizar(clave, proyectos);
        let espejo_head: Option<String> = heads.get(*clave).cloned();
        let Some(ruta) = ruta else {
            salida(format!("  sin clon local        {clave}"));
            continue;
        };
        let leido = if ruta.join(".git").exists() {
            leer_clon(&ruta)
        } else {
            None
        };
        let Some((sha, rama, sucio)) = leido else {
            let nombre = ruta.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            salida(format!("  sin .git (no medible) {clave} · {nombre}"));
            continue;
        };
        let situacion = clasificar(Some(&sha), espejo_head.as_deref());
        if situacion == "distinto" {
            distintos += 1;
        }
        let marca = if sucio { "*" } else { "" };
        let espejo10: String = {
            let h = match &espejo_head {
                Some(h) if !h.is_empty() => h.as_str(),
                _ => "—",
            };
            h.chars().take(10).collect()
        };
        let sha10: String = sha.chars().take(10).collect();
        salida(format!(
            "  {:<22} {clave} · local {sha10}{marca}@{rama} vs espejo {espejo10}",
            situacion
        ));
    }
    if distintos > 0 {
        1
    } else {
        0
    }
}

pub fn plano(proyectos: &Path, heads: &BTreeMap<String, String>) -> i32 {
    let mut imprimir = |l: String| println!("{l}");
    plano_con(proyectos, heads, &mut imprimir)
}

// --- Lector JSON mínimo (std-only) para el estado del espejo -----------------

#[allow(dead_code)]
enum Valor {
    Obj(Vec<(String, Valor)>),
    Arr(Vec<Valor>),
    Str(String),
    Otro,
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
                        Some(b',') => {
                            self.i += 1;
                        }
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
                        Some(b',') => {
                            self.i += 1;
                        }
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
                while self.i < self.b.len() && !matches!(self.b[self.i], b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r') {
                    self.i += 1;
                }
                Some(Valor::Otro)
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
                            if (0xD800..0xDC00).contains(&cp) {
                                if self.b.get(self.i) == Some(&b'\\') && self.b.get(self.i + 1) == Some(&b'u') {
                                    self.i += 2;
                                    let lo = self.hex4()?;
                                    if (0xDC00..0xE000).contains(&lo) {
                                        cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                    }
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

/// Los `head` por clave de repo en un `estado.json`. Vacío si no se puede leer
/// (ver las desviaciones de la cabecera).
pub fn heads_desde(texto: &str) -> BTreeMap<String, String> {
    let mut mapa = BTreeMap::new();
    let mut lx = Lector {
        b: texto.as_bytes(),
        i: 0,
    };
    let Some(Valor::Obj(raiz)) = lx.valor() else {
        return mapa;
    };
    for (k, v) in &raiz {
        if k == "repos" {
            if let Valor::Obj(repos) = v {
                for (clave, entrada) in repos {
                    if let Valor::Obj(campos) = entrada {
                        for (ck, cv) in campos {
                            if ck == "head" {
                                if let Valor::Str(h) = cv {
                                    mapa.insert(clave.clone(), h.clone());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    mapa
}

// --- Rutas por defecto --------------------------------------------------------

/// Normaliza `.` y `..` léxicamente, como `Path.resolve()` en lo que se ve.
pub fn normalizar(ruta: &Path) -> PathBuf {
    let mut partes: Vec<std::ffi::OsString> = Vec::new();
    let mut absoluta = false;
    for c in ruta.components() {
        match c {
            Component::RootDir => absoluta = true,
            Component::CurDir => {}
            Component::ParentDir => {
                let ultimo_es_normal = partes
                    .last()
                    .map(|p| p != "..")
                    .unwrap_or(false);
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

fn mostrar(ruta: &Path) -> String {
    normalizar(ruta).to_string_lossy().to_string()
}

pub fn estado_por_defecto() -> PathBuf {
    let mut candidatos: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidatos.push(dir.join("estado.json"));
            candidatos.push(normalizar(&dir.join("../../espacio-trabajo/espejos/estado.json")));
        }
    }
    candidatos.push(PathBuf::from("espacio-trabajo/espejos/estado.json"));
    for c in &candidatos {
        if c.exists() {
            return c.clone();
        }
    }
    candidatos.get(1).cloned().unwrap_or_else(|| PathBuf::from("espacio-trabajo/espejos/estado.json"))
}

fn proyectos_por_defecto() -> PathBuf {
    match std::env::var("HOME") {
        Ok(h) if !h.is_empty() => PathBuf::from(h).join("projects"),
        _ => PathBuf::from("projects"),
    }
}

// --- Autoprueba ---------------------------------------------------------------

fn repo_fixture(base: &Path, nombre: &str, contenido: &str) -> PathBuf {
    let d = base.join(nombre);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("f.txt"), contenido).unwrap();
    let mut envs: Vec<(&str, &str)> = Vec::new();
    for (k, v) in [
        ("GIT_AUTHOR_NAME", "prueba"),
        ("GIT_AUTHOR_EMAIL", "prueba@example.invalid"),
        ("GIT_COMMITTER_NAME", "prueba"),
        ("GIT_COMMITTER_EMAIL", "prueba@example.invalid"),
    ] {
        envs.push((k, v));
    }
    let correr = |args: &[&str]| {
        let st = Command::new("git")
            .args(args)
            .envs(envs.iter().copied())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("git disponible");
        assert!(st.success(), "git {args:?} en fixture");
    };
    correr(&["init", "-q", "-b", "main", &d.to_string_lossy()]);
    correr(&["-C", &d.to_string_lossy(), "add", "f.txt"]);
    correr(&["-C", &d.to_string_lossy(), "commit", "-qm", "fixture"]);
    d
}

pub fn autoprueba() -> i32 {
    let mut fallos = 0;
    let check = |nombre: &str, bien: bool, fallos: &mut i32| {
        println!("  {} {nombre}", if bien { "ok" } else { "FALLO" });
        if !bien {
            *fallos += 1;
        }
    };
    check("clasificar igual es al día", clasificar(Some("abc"), Some("abc")) == "al día", &mut fallos);
    check("clasificar distinto no es al día", clasificar(Some("abc"), Some("def")) == "distinto", &mut fallos);
    check("clasificar sin espejo se declara", clasificar(Some("abc"), None) == "sin espejo previo", &mut fallos);
    check("clasificar sin git es no medible", clasificar(None, Some("abc")) == "sin .git (no medible)", &mut fallos);

    let base = std::env::temp_dir().join(format!("plano-autoprueba-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let proyectos = base.join("projects");
    std::fs::create_dir_all(&proyectos).unwrap();
    let clave = REPOS[0];
    let nombre = clave.split('/').nth(1).unwrap_or(clave);
    let clon = repo_fixture(&proyectos, nombre, "uno\n");
    let sha = git_de(&clon, &["rev-parse", "HEAD"]);
    check("localizar encuentra el clon", localizar(clave, &proyectos) == Some(clon.clone()), &mut fallos);
    check(
        "leer_clon lee sha/rama/limpio",
        leer_clon(&clon) == Some((sha.clone(), "main".to_string(), false)),
        &mut fallos,
    );
    std::fs::write(clon.join("f.txt"), "dos\n").unwrap();
    check(
        "leer_clon marca el árbol sucio",
        leer_clon(&clon).map(|t| t.2) == Some(true),
        &mut fallos,
    );
    std::fs::write(clon.join("f.txt"), "uno\n").unwrap();
    repo_fixture(&proyectos, &nombre.to_uppercase(), "x\n");
    check(
        "localizar no distingue caja",
        localizar(&clave.to_lowercase(), &proyectos).is_some(),
        &mut fallos,
    );
    let sin_git = proyectos.join("tarball");
    std::fs::create_dir_all(&sin_git).unwrap();
    std::fs::write(sin_git.join("f.txt"), "x\n").unwrap();
    check("control negativo: sin .git es no medible", leer_clon(&sin_git).is_none(), &mut fallos);

    let mut lineas: Vec<String> = Vec::new();
    let mut heads = BTreeMap::new();
    heads.insert(clave.to_string(), sha.clone());
    let rc = plano_con(&proyectos, &heads, &mut |l: String| lineas.push(l));
    check(
        "plano con el clon al día sale 0 y lo dice",
        rc == 0 && lineas.iter().any(|l| l.contains("al día")),
        &mut fallos,
    );
    lineas.clear();
    heads.insert(clave.to_string(), "0".repeat(40));
    let rc = plano_con(&proyectos, &heads, &mut |l: String| lineas.push(l));
    check(
        "plano con el clon distinto sale 1 y lo nombra",
        rc == 1 && lineas.iter().any(|l| l.contains("distinto")),
        &mut fallos,
    );
    let _ = std::fs::remove_dir_all(&base);
    println!("  autoprueba plano: 11 comprobaciones, {fallos} fallos");
    if fallos == 0 {
        0
    } else {
        1
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().to_string())
        .collect();
    if args.iter().any(|a| a == "--autoprueba") {
        return ExitCode::from(autoprueba() as u8);
    }
    let mut proyectos = proyectos_por_defecto();
    let mut estado_path = estado_por_defecto();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--proyectos" && i + 1 < args.len() {
            proyectos = PathBuf::from(&args[i + 1]);
            i += 2;
        } else if args[i] == "--estado" && i + 1 < args.len() {
            estado_path = PathBuf::from(&args[i + 1]);
            i += 2;
        } else {
            print!("{AYUDA}");
            println!();
            return ExitCode::from(2);
        }
    }
    let mut heads: BTreeMap<String, String> = BTreeMap::new();
    if estado_path.exists() {
        if let Ok(texto) = std::fs::read_to_string(&estado_path) {
            heads = heads_desde(&texto);
        }
    } else {
        println!(
            "  aviso: no hay estado del espejo en {}; corre antes espejo.py actualizar",
            mostrar(&estado_path)
        );
    }
    println!("PLANO · clones locales contra la foto del espejo");
    ExitCode::from(plano(&proyectos, &heads) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clasifica_como_el_python() {
        assert_eq!(clasificar(None, Some("abc")), "sin .git (no medible)");
        assert_eq!(clasificar(Some("abc"), None), "sin espejo previo");
        assert_eq!(clasificar(Some("abc"), Some("")), "sin espejo previo");
        assert_eq!(clasificar(Some("abc"), Some("abc")), "al día");
        assert_eq!(clasificar(Some("abc"), Some("def")), "distinto");
    }

    #[test]
    fn extrae_los_heads_del_estado() {
        let texto = "{\n  \"fecha\": \"2026-12-27\",\n  \"repos\": {\n    \"Harrys-HQ/ShinKu\": {\"head\": \"abc123\", \"issues_abiertos\": 5},\n    \"x/y\": {\"head\": \"\"},\n    \"sin/head\": {\"head\": 42}\n  }\n}\n";
        let heads = heads_desde(texto);
        assert_eq!(heads.get("Harrys-HQ/ShinKu").map(|s| s.as_str()), Some("abc123"));
        assert_eq!(heads.get("x/y").map(|s| s.as_str()), Some(""));
        assert!(!heads.contains_key("sin/head"));
        assert!(heads_desde("{no json").is_empty());
        assert!(heads_desde("[1,2]").is_empty());
    }

    #[test]
    fn localizar_y_leer_clon_en_temporal() {
        let base = std::env::temp_dir().join(format!("plano-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let proyectos = base.join("projects");
        std::fs::create_dir_all(&proyectos).unwrap();
        let clon = repo_fixture(&proyectos, "ShinKu", "uno\n");
        assert_eq!(localizar("Harrys-HQ/ShinKu", &proyectos), Some(clon.clone()));
        assert_eq!(localizar("harrys-hq/shinku", &proyectos), Some(clon.clone()));
        let leido = leer_clon(&clon).unwrap();
        assert_eq!(leido.1, "main");
        assert!(!leido.2);
        let mut lineas: Vec<String> = Vec::new();
        let mut heads = BTreeMap::new();
        heads.insert("Harrys-HQ/ShinKu".to_string(), leido.0.clone());
        let rc = plano_con(&proyectos, &heads, &mut |l: String| lineas.push(l));
        assert_eq!(rc, 0);
        assert!(lineas.iter().any(|l| l.contains("al día")));
        assert!(lineas.iter().any(|l| l.contains("sin clon local")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn normaliza_como_path_resolve() {
        assert_eq!(
            mostrar(Path::new("/a/b/bin/../../espacio/estado.json")),
            "/a/espacio/estado.json"
        );
        assert_eq!(mostrar(Path::new("./x/y.json")), "x/y.json");
        assert_eq!(mostrar(Path::new("a/../b.json")), "b.json");
    }
}

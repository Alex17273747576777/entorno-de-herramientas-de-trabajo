//! reanudar.rs · el punto de control que hace que una interrupción no cueste un turno entero.
//!
//! Par Rust de `kit/reanudar.py`: al abrir un turno, primero se lee el punto de
//! control y se comprueba el entorno (reloj, taller, sdk, gradle-home, tokens,
//! procesos vivos y nube); no se empieza a trabajar hasta que los dos coinciden.
//! Uso: reanudar [--escribir [--donde X] [--pendiente Y]...] [--json]
//! Desviaciones declaradas frente al Python:
//! - Las rutas fijas (`/var/tmp/taller`, el SDK, el gradle-home y el punto de
//!   control) se pueden fijar con `REANUDAR_TALLER`, `REANUDAR_SDK`,
//!   `REANUDAR_GRADLE_HOME` y `REANUDAR_CONTROL` (para pruebas); el Python las
//!   tiene grabadas. El punto de control por defecto es el mismo fichero del repo.
//! - Un comando de sondeo que falla o pasa de 25 s vale como salida vacía (el
//!   Python ya lo hacía con `except Exception`); un RSS no numérico en `ps`
//!   salta esa línea en vez de tronar, y un punto de control con UTF-8 inválido
//!   se declara ilegible en vez de tronar al leerlo.

use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use taller_cargo::comun::Json;

#[derive(Debug, Clone)]
pub struct Ctx {
    pub taller: PathBuf,
    pub sdk: PathBuf,
    pub gradle_home: PathBuf,
    pub control: PathBuf,
    pub home: PathBuf,
}

impl Ctx {
    pub fn por_defecto() -> Ctx {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let leer_env = |nombre: &str, defecto: &str| match std::env::var(nombre) {
            Ok(v) if !v.is_empty() => PathBuf::from(v),
            _ => PathBuf::from(defecto),
        };
        let control = match std::env::var("REANUDAR_CONTROL") {
            Ok(v) if !v.is_empty() => PathBuf::from(v),
            _ => {
                let raiz = raiz_repo();
                raiz.join("proyectos/equipo/PUNTO-DE-CONTROL.json")
            }
        };
        Ctx {
            taller: leer_env("REANUDAR_TALLER", "/var/tmp/taller"),
            sdk: leer_env("REANUDAR_SDK", "/var/tmp/android-sdk"),
            gradle_home: leer_env("REANUDAR_GRADLE_HOME", "/var/tmp/gradle-home"),
            control,
            home,
        }
    }
    pub fn nube_dir(&self) -> PathBuf {
        self.home.join("respaldo-nube")
    }
}

fn normalizar(ruta: &Path) -> PathBuf {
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

fn raiz_repo() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("reanudar.py").exists() {
                return normalizar(dir.parent().unwrap_or(dir));
            }
            let candidato = normalizar(&dir.join("../.."));
            if candidato.join("kit/reanudar.py").exists() {
                return candidato;
            }
            return candidato;
        }
    }
    PathBuf::from(".")
}

/// Como `sh` del Python: `bash -c` con timeout de 25 s; "" ante cualquier fallo.
pub fn sh(cmd: &str) -> String {
    let mut hijo = match std::process::Command::new("bash")
        .args(["-c", cmd])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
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
    let inicio = std::time::Instant::now();
    let limite = std::time::Duration::from_secs(25);
    loop {
        match hijo.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if inicio.elapsed() > limite {
                    let _ = hijo.kill();
                    let _ = hijo.wait();
                    return String::new();
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(_) => return String::new(),
        }
    }
    let out = th.join().unwrap_or_default();
    String::from_utf8_lossy(&out).trim().to_string()
}

pub fn reloj() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let dias = secs.div_euclid(86_400);
    let dia_secs = secs.rem_euclid(86_400);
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
    format!(
        "{anio:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        dia_secs / 3600,
        (dia_secs % 3600) / 60,
        dia_secs % 60
    )
}

pub const REPOS: [&str; 5] = ["kototoro", "kisara", "ShinKu", "AniZen", "komikku"];

pub fn taller_estado(ctx: &Ctx) -> Vec<(String, Json)> {
    let mut estado = Vec::new();
    for r in REPOS {
        let p = ctx.taller.join(r);
        let valor = if p.is_dir() {
            let sha = sh(&format!(
                "git -C {} rev-parse --short HEAD 2>/dev/null",
                p.to_string_lossy()
            ));
            if sha.is_empty() {
                Json::str("?")
            } else {
                Json::str(sha)
            }
        } else {
            Json::Null
        };
        estado.push((r.to_string(), valor));
    }
    estado
}

pub fn sdk_estado(ctx: &Ctx) -> Json {
    let dir_plataformas = ctx.sdk.join("platforms");
    let mut plataformas: Vec<String> = Vec::new();
    if dir_plataformas.is_dir() {
        if let Ok(rd) = std::fs::read_dir(&dir_plataformas) {
            for e in rd.flatten() {
                plataformas.push(e.file_name().to_string_lossy().to_string());
            }
        }
        plataformas.sort();
    }
    let presente = ctx.sdk.is_dir();
    let android_37 = plataformas.iter().any(|p| p == "android-37");
    Json::Obj(vec![
        ("presente".to_string(), Json::Bool(presente)),
        ("android_37".to_string(), Json::Bool(android_37)),
        (
            "plataformas".to_string(),
            Json::Arr(plataformas.into_iter().map(Json::str).collect()),
        ),
    ])
}

fn partir_linea(linea: &str) -> Option<(String, String, String, String)> {
    let mut resto = linea;
    let mut partes: Vec<String> = Vec::new();
    for _ in 0..3 {
        let recortado = resto.trim_start();
        if recortado.is_empty() {
            return None;
        }
        match recortado.find(|c: char| c.is_whitespace()) {
            Some(pos) => {
                partes.push(recortado[..pos].to_string());
                resto = &recortado[pos..];
            }
            None => return None,
        }
    }
    let cmd = resto.trim_start();
    if cmd.is_empty() {
        return None;
    }
    Some((
        partes[0].clone(),
        partes[1].clone(),
        partes[2].clone(),
        cmd.to_string(),
    ))
}

pub fn parsear_procesos(salida: &str) -> Vec<Json> {
    let mut vivos = Vec::new();
    for linea in salida.lines() {
        let Some((pid, rss, etime, args)) = partir_linea(linea) else {
            continue;
        };
        let Ok(rss_kb) = rss.parse::<i64>() else {
            continue;
        };
        let rss_mb = (rss_kb as f64 / 1024.0).round_ties_even() as i64;
        vivos.push(Json::Obj(vec![
            ("pid".to_string(), Json::str(pid)),
            ("rss_mb".to_string(), Json::int(rss_mb)),
            ("tiempo".to_string(), Json::str(etime)),
            (
                "cmd".to_string(),
                Json::str(args.chars().take(90).collect::<String>()),
            ),
        ]));
    }
    vivos
}

pub fn procesos() -> Vec<Json> {
    let salida = sh("ps -eo pid,rss,etime,args --sort=-rss | grep -E '[G]radle|[K]otlin' | head -5");
    parsear_procesos(&salida)
}

fn entero_o_null(token: Option<&String>) -> Json {
    match token {
        Some(t) => t.parse::<i64>().map(Json::int).unwrap_or(Json::Null),
        None => Json::Null,
    }
}

pub fn entorno_estado(ctx: &Ctx) -> Json {
    let memoria: Vec<String> = sh("free -m | sed -n 2p")
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();
    let disco: Vec<String> = sh("df -h /var | tail -1")
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();
    Json::Obj(vec![
        (
            "ram_total_mb".to_string(),
            entero_o_null(memoria.get(1)),
        ),
        (
            "ram_libre_mb".to_string(),
            entero_o_null(memoria.get(3)),
        ),
        (
            "var_libre".to_string(),
            disco.get(3).map(|s| Json::str(s.clone())).unwrap_or(Json::Null),
        ),
        (
            "gradle_home".to_string(),
            Json::Bool(ctx.gradle_home.is_dir()),
        ),
        (
            "tokens".to_string(),
            Json::Bool(ctx.home.join(".config/sesion/tokens.json").is_file()),
        ),
    ])
}

pub fn nube_estado(ctx: &Ctx) -> Json {
    let dir = ctx.nube_dir();
    let mut respaldos: Vec<(std::time::SystemTime, String, u64)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let nombre = e.file_name().to_string_lossy().to_string();
            if nombre.starts_with("bloque-") && nombre.ends_with(".tar.gz") {
                if let Ok(m) = std::fs::metadata(e.path()) {
                    let mtime = m.modified().unwrap_or(std::time::UNIX_EPOCH);
                    respaldos.push((mtime, nombre, m.len()));
                }
            }
        }
    }
    respaldos.sort_by_key(|(t, _, _)| *t);
    match respaldos.last() {
        None => Json::obj(vec![("ultimo", Json::Null)]),
        Some((_, nombre, bytes)) => Json::Obj(vec![
            ("ultimo".to_string(), Json::str(nombre.clone())),
            ("bytes".to_string(), Json::int(*bytes as i64)),
        ]),
    }
}

pub fn leer_control(ctx: &Ctx) -> Option<Json> {
    if !ctx.control.is_file() {
        return None;
    }
    match std::fs::read_to_string(&ctx.control)
        .ok()
        .and_then(|t| Json::parse(&t))
    {
        Some(v) => Some(v),
        None => Some(Json::obj(vec![("__ilegible__", Json::Bool(true))])),
    }
}

pub fn diagnostico(ctx: &Ctx) -> Vec<(String, Json)> {
    vec![
        ("leido_en".to_string(), Json::str(reloj())),
        ("entorno".to_string(), entorno_estado(ctx)),
        ("sdk".to_string(), sdk_estado(ctx)),
        (
            "taller".to_string(),
            Json::Obj(taller_estado(ctx)),
        ),
        ("procesos_vivos".to_string(), Json::Arr(procesos())),
        ("nube".to_string(), nube_estado(ctx)),
        (
            "punto_de_control".to_string(),
            leer_control(ctx).unwrap_or(Json::Null),
        ),
    ]
}

pub fn dumps2(v: &Json) -> String {
    fn escribe(v: &Json, out: &mut String, nivel: usize) {
        match v {
            Json::Arr(a) => {
                if a.is_empty() {
                    out.push_str("[]");
                    return;
                }
                out.push_str("[\n");
                for (i, e) in a.iter().enumerate() {
                    out.push_str(&" ".repeat((nivel + 1) * 2));
                    escribe(e, out, nivel + 1);
                    if i + 1 < a.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&" ".repeat(nivel * 2));
                out.push(']');
            }
            Json::Obj(o) => {
                if o.is_empty() {
                    out.push_str("{}");
                    return;
                }
                out.push_str("{\n");
                for (i, (k, val)) in o.iter().enumerate() {
                    out.push_str(&" ".repeat((nivel + 1) * 2));
                    out.push_str(&taller_cargo::censo::a_compacto(&Json::str(k.clone())));
                    out.push_str(": ");
                    escribe(val, out, nivel + 1);
                    if i + 1 < o.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&" ".repeat(nivel * 2));
                out.push('}');
            }
            otro => out.push_str(&taller_cargo::censo::a_compacto(otro)),
        }
    }
    let mut s = String::new();
    escribe(v, &mut s, 0);
    s
}

fn obj_fijar(pares: &mut Vec<(String, Json)>, clave: &str, valor: Json) {
    if let Some(pos) = pares.iter().position(|(k, _)| k == clave) {
        pares[pos].1 = valor;
    } else {
        pares.push((clave.to_string(), valor));
    }
}

/// Guarda el diagnóstico como punto de control: `guardado_en` se añade al final.
pub fn escribir(ctx: &Ctx, d: &mut Vec<(String, Json)>) -> PathBuf {
    if let Some(padre) = ctx.control.parent() {
        let _ = std::fs::create_dir_all(padre);
    }
    if !d.iter().any(|(k, _)| k == "guardado_en") {
        d.push(("guardado_en".to_string(), Json::str(reloj())));
    }
    let texto = format!("{}\n", dumps2(&Json::Obj(d.clone())));
    let _ = std::fs::write(&ctx.control, texto);
    ctx.control.clone()
}

fn campo<'a>(d: &'a Json, clave: &str) -> Option<&'a Json> {
    d.get(clave)
}

fn mostrar(v: Option<&Json>) -> String {
    match v {
        Some(json) => taller_cargo::censo::display_py(json),
        None => "None".to_string(),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ctx = Ctx::por_defecto();
    let mut d = diagnostico(&ctx);
    let doc = Json::Obj(d.clone());
    if args.iter().any(|a| a == "--json") {
        println!("{}", dumps2(&doc));
        return ExitCode::from(0);
    }
    if args.iter().any(|a| a == "--escribir") {
        let mut donde: Option<String> = None;
        for (i, a) in args.iter().enumerate() {
            if a == "--donde" && i + 1 < args.len() {
                donde = Some(args[i + 1].clone());
            }
        }
        let pendientes: Vec<String> = args
            .iter()
            .enumerate()
            .filter(|(i, a)| *a == "--pendiente" && i + 1 < args.len())
            .map(|(i, _)| args[i + 1].clone())
            .collect();
        if let Some(donde_val) = &donde {
            obj_fijar(&mut d, "donde", Json::str(donde_val.clone()));
        }
        obj_fijar(
            &mut d,
            "pendientes",
            Json::Arr(
                pendientes
                    .iter()
                    .map(|p| Json::str(p.clone()))
                    .collect(),
            ),
        );
        let ruta = escribir(&ctx, &mut d);
        let bytes = std::fs::metadata(&ruta).map(|m| m.len()).unwrap_or(0);
        println!("  punto de control escrito: {} ({bytes} B)", ruta.to_string_lossy());
        if let Some(donde_val) = &donde {
            println!("  donde    : {donde_val}");
        }
        for p in &pendientes {
            println!("  pendiente: {p}");
        }
        return ExitCode::from(0);
    }

    let leido_en = mostrar(doc.get("leido_en"));
    println!("  reloj      : {leido_en}");
    let (entorno, sdk) = (
        campo(&doc, "entorno").cloned().unwrap_or(Json::Null),
        campo(&doc, "sdk").cloned().unwrap_or(Json::Null),
    );
    println!(
        "  memoria    : {}/{} MB libres · /var libre {}",
        mostrar(entorno.get("ram_libre_mb")),
        mostrar(entorno.get("ram_total_mb")),
        mostrar(entorno.get("var_libre"))
    );
    println!(
        "  gradle-home: {} · tokens: {}",
        if entorno.get("gradle_home") == Some(&Json::Bool(true)) { "sí" } else { "NO" },
        if entorno.get("tokens") == Some(&Json::Bool(true)) { "sí" } else { "NO" }
    );
    println!(
        "  sdk        : {} · android-37 {}",
        if sdk.get("presente") == Some(&Json::Bool(true)) { "presente" } else { "AUSENTE" },
        if sdk.get("android_37") == Some(&Json::Bool(true)) {
            "sí".to_string()
        } else {
            "NO ← enlazar antes de compilar".to_string()
        }
    );
    let taller_obj = campo(&doc, "taller").cloned().unwrap_or(Json::Null);
    let taller_pares: Vec<(String, Json)> = match &taller_obj {
        Json::Obj(p) => p.clone(),
        _ => Vec::new(),
    };
    let faltan: Vec<String> = taller_pares
        .iter()
        .filter(|(_, v)| *v == Json::Null)
        .map(|(k, _)| k.clone())
        .collect();
    let presentes: Vec<String> = taller_pares
        .iter()
        .filter(|(_, v)| taller_cargo::censo::verdadero(v))
        .map(|(k, v)| format!("{}@{}", k, taller_cargo::censo::display_py(v)))
        .collect();
    println!(
        "  taller     : {}/{} clones · {}",
        taller_pares.len() - faltan.len(),
        taller_pares.len(),
        if presentes.is_empty() {
            "vacío".to_string()
        } else {
            presentes.join(", ")
        }
    );
    if !faltan.is_empty() {
        println!("               FALTAN: {} → reconstruir ANTES de medir", faltan.join(", "));
    }
    let procesos_vivos = match campo(&doc, "procesos_vivos") {
        Some(Json::Arr(a)) => a.clone(),
        _ => Vec::new(),
    };
    if !procesos_vivos.is_empty() {
        println!("  procesos   :");
        for p in &procesos_vivos {
            println!(
                "               pid {} · {} MB · {} · {}",
                mostrar(p.get("pid")),
                mostrar(p.get("rss_mb")),
                mostrar(p.get("tiempo")),
                mostrar(p.get("cmd"))
            );
        }
        println!("               ↑ APROVECHAR: es trabajo del turno anterior, no relanzar lo mismo");
    } else {
        println!("  procesos   : ninguno vivo");
    }
    let nube = campo(&doc, "nube").cloned().unwrap_or(Json::Null);
    let n_bytes = nube
        .get("bytes")
        .map(taller_cargo::censo::display_py)
        .unwrap_or_else(|| "0".to_string());
    println!("  nube       : {} ({n_bytes} B)", mostrar(nube.get("ultimo")));
    match campo(&doc, "punto_de_control") {
        Some(Json::Obj(pares)) if !pares.is_empty() => {
            let control = Json::Obj(pares.clone());
            let guardado = control
                .get("guardado_en")
                .map(taller_cargo::censo::display_py)
                .unwrap_or_else(|| "?".to_string());
            let donde_txt = control
                .get("donde")
                .map(taller_cargo::censo::display_py)
                .unwrap_or_else(|| "?".to_string());
            println!("  control    : {guardado} → «{donde_txt}»");
            if let Some(Json::Arr(pendientes)) = control.get("pendientes") {
                for pend in pendientes.iter().take(8) {
                    println!("               · {}", taller_cargo::censo::display_py(pend));
                }
            }
        }
        _ => println!("  control    : (sin punto de control; se puede crear con --escribir)"),
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx_temp(tag: &str) -> (Ctx, PathBuf) {
        let base = std::env::temp_dir().join(format!("reanudar-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("taller")).unwrap();
        std::fs::create_dir_all(base.join("sdk/platforms")).unwrap();
        std::fs::create_dir_all(base.join("home")).unwrap();
        let ctx = Ctx {
            taller: base.join("taller"),
            sdk: base.join("sdk"),
            gradle_home: base.join("gh"),
            control: base.join("control.json"),
            home: base.join("home"),
        };
        (ctx, base)
    }

    #[test]
    fn diagnostico_y_escritura() {
        let (ctx, base) = ctx_temp("diag");
        std::fs::create_dir_all(ctx.sdk.join("platforms/android-37")).unwrap();
        std::fs::create_dir_all(ctx.sdk.join("platforms/android-36")).unwrap();
        let d = diagnostico(&ctx);
        let claves: Vec<&str> = d.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(
            claves,
            vec!["leido_en", "entorno", "sdk", "taller", "procesos_vivos", "nube", "punto_de_control"]
        );
        let sdk_json = d.iter().find(|(k, _)| k == "sdk").unwrap().1.clone();
        assert_eq!(sdk_json.get("android_37"), Some(&Json::Bool(true)));
        let mut pares = d.clone();
        obj_fijar(&mut pares, "donde", Json::str("en pruebas"));
        obj_fijar(
            &mut pares,
            "pendientes",
            Json::Arr(vec![Json::str("uno")]),
        );
        let ruta = escribir(&ctx, &mut pares);
        assert_eq!(pares.last().unwrap().0, "guardado_en");
        let leido = leer_control(&ctx).unwrap();
        assert_eq!(leido.get("guardado_en").is_some(), true);
        assert!(ruta.exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn control_ilegible_se_declara() {
        let (ctx, base) = ctx_temp("ilegible");
        std::fs::write(&ctx.control, "{no-json").unwrap();
        let leido = leer_control(&ctx).unwrap();
        assert_eq!(leido.get("__ilegible__"), Some(&Json::Bool(true)));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn parsea_procesos_como_el_python() {
        let salida = "  123 2048 01:23:45 java -jar gradle daemon con espacios\n456 512 00:01:00\n";
        let vivos = parsear_procesos(salida);
        assert_eq!(vivos.len(), 1);
        assert_eq!(vivos[0].get("pid"), Some(&Json::str("123")));
        assert_eq!(vivos[0].get("rss_mb"), Some(&Json::int(2)));
        assert_eq!(
            vivos[0].get("cmd"),
            Some(&Json::str("java -jar gradle daemon con espacios"))
        );
    }
}

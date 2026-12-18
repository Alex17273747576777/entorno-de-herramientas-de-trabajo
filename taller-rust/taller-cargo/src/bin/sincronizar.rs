//! sincronizar.rs · espejo de solo lectura GitHub → clon local.
//!
//! Qué hace: por cada repositorio, compara la cabeza remota (API, SOLO lectura)
//! con la última sincronización y, si cambió, vuelve a extraer el árbol completo
//! en el directorio local. Reanudable, con registro fechado de cada pasada.
//!
//! Uso:
//!   sincronizar normas-de-diseno                 # dueño por defecto del config
//!   sincronizar antigem antigem                 # dueño y repo explícitos
//!   sincronizar normas-de-diseno --verificar    # no escribe: sale 1 si hay cambios
//!   sincronizar todos                          # cada repo de repos.txt presente
//!
//! Reglas que respeta: nunca escribe en el original, nunca toca credenciales,
//! y si algo falla no deja el espejo a medias (se extrae aparte y luego se cambia).

use taller_cargo::comun;
use comun::Json;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const DUENO_POR_DEFECTO: &str = "Alex17273747576777";

pub trait Remoto {
    fn cabeza(&self, dueno: &str, repo: &str) -> Result<String, String>;
    fn tarball(&self, dueno: &str, repo: &str, sha: &str, destino: &Path) -> Result<(), String>;
}

pub trait Extracto {
    fn extrae(&self, tgz: &Path, destino: &Path) -> Result<(), String>;
}

/// gh api (ya autenticado): no maneja el token a mano.
pub struct GhRemoto;

impl Remoto for GhRemoto {
    fn cabeza(&self, dueno: &str, repo: &str) -> Result<String, String> {
        let o = Command::new("gh")
            .args(["api", &format!("repos/{dueno}/{repo}/commits?per_page=1"), "--jq", ".[0].sha"])
            .output()
            .map_err(|e| e.to_string())?;
        if !o.status.success() {
            return Err("no se pudo leer la cabeza remota (¿existe el repo? ¿red?)".into());
        }
        let t = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if t.is_empty() {
            return Err("la cabeza remota llegó vacía".into());
        }
        Ok(t)
    }

    fn tarball(&self, dueno: &str, repo: &str, sha: &str, destino: &Path) -> Result<(), String> {
        let o = Command::new("gh")
            .args(["api", &format!("repos/{dueno}/{repo}/tarball/{sha}")])
            .output()
            .map_err(|e| e.to_string())?;
        if !o.status.success() || o.stdout.is_empty() {
            return Err("descarga incompleta".into());
        }
        fs::write(destino, &o.stdout).map_err(|e| e.to_string())
    }
}

pub struct TarExtracto;

impl Extracto for TarExtracto {
    fn extrae(&self, tgz: &Path, destino: &Path) -> Result<(), String> {
        let o = Command::new("tar")
            .arg("xzf")
            .arg(tgz)
            .arg("-C")
            .arg(destino)
            .arg("--strip-components=1")
            .output()
            .map_err(|e| e.to_string())?;
        if o.status.success() { Ok(()) } else { Err("tar falló".into()) }
    }
}

struct Candado(PathBuf);
impl Drop for Candado {
    fn drop(&mut self) {
        let _ = fs::remove_dir(&self.0);
    }
}

struct Temporal(PathBuf);
impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn ahora_utc() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn anota(log: &Path, linea: &str) {
    println!("{linea}");
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(log) {
        use std::io::Write;
        let _ = writeln!(f, "{} {linea}", ahora_utc());
    }
}

fn cuenta_ficheros(dir: &Path) -> usize {
    let mut n = 0;
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                n += cuenta_ficheros(&p);
            } else if p.is_file() {
                n += 1;
            }
        }
    }
    n
}

fn copia_recursiva(origen: &Path, destino: &Path) -> std::io::Result<()> {
    fs::create_dir_all(destino)?;
    for e in fs::read_dir(origen)?.flatten() {
        let p = e.path();
        let d = destino.join(e.file_name());
        if p.is_dir() {
            copia_recursiva(&p, &d)?;
        } else {
            fs::copy(&p, &d)?;
        }
    }
    Ok(())
}

fn es_nombre_valido(repo: &str) -> bool {
    !repo.is_empty() && repo.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn lee_cabeza_estado(estado: &Path) -> String {
    fs::read_to_string(estado)
        .ok()
        .and_then(|t| Json::parse(&t))
        .and_then(|j| j.get("cabeza").and_then(Json::as_str).map(str::to_string))
        .unwrap_or_default()
}

/// Sincroniza un repo. Devuelve 0 (nada que hacer) o 1 (cambios con --verificar).
pub fn sincronizar(
    dueno: &str,
    repo: &str,
    raiz: &Path,
    verificar: bool,
    remoto: &dyn Remoto,
    extracto: &dyn Extracto,
) -> Result<i32, String> {
    if !es_nombre_valido(repo) {
        return Err(format!("nombre de repositorio inválido: {repo}"));
    }
    let estado_dir = raiz.join(".sync");
    fs::create_dir_all(&estado_dir).map_err(|e| e.to_string())?;
    let log = estado_dir.join("sync.log");
    let dest = raiz.join(repo);
    let estado = estado_dir.join(format!("{repo}.json"));
    anota(&log, &format!("== {dueno}/{repo} · modo {} ==", if verificar { "verificar" } else { "sincronizar" }));

    // candado atómico: dos sincronizaciones a la vez sobre el mismo taller no pueden
    let candado = estado_dir.join(".lock");
    if fs::create_dir(&candado).is_err() {
        return Err(format!("ya hay otra sincronización en curso ({}); espere o bórrelo si es un candado huérfano", candado.display()));
    }
    let _candado = Candado(candado);

    let cabeza = remoto.cabeza(dueno, repo)?;
    let anterior = lee_cabeza_estado(&estado);
    anota(&log, &format!("cabeza remota: {cabeza} · anterior: {}", if anterior.is_empty() { "ninguna".into() } else { anterior.clone() }));

    if dest.is_dir() && cabeza == anterior {
        anota(&log, "sin cambios: el espejo ya está en la cabeza remota");
        return Ok(0);
    }
    if verificar {
        anota(&log, "HAY CAMBIOS pendientes de sincronizar");
        return Ok(1);
    }

    // descarga y extracción aparte; solo se cambia el espejo si todo va bien
    static CONTADOR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = CONTADOR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = Temporal(std::env::temp_dir().join(format!("sincronizar-{}-{n}", std::process::id())));
    fs::create_dir_all(&tmp.0).map_err(|e| e.to_string())?;
    anota(&log, "descargando tarbol de la cabeza…");
    remoto.tarball(dueno, repo, &cabeza, &tmp.0.join("repo.tgz"))?;
    let nuevo = tmp.0.join("nuevo");
    fs::create_dir_all(&nuevo).map_err(|e| e.to_string())?;
    extracto.extrae(&tmp.0.join("repo.tgz"), &nuevo).map_err(|_| "el tarbol llegó corrupto (no se toca el espejo anterior)".to_string())?;

    // El tarbol no lleva .git: si el espejo tenía uno, se conserva aparte
    if dest.join(".git").is_dir() {
        copia_recursiva(&dest.join(".git"), &nuevo.join(".git")).map_err(|e| e.to_string())?;
    }
    let archivos = cuenta_ficheros(&nuevo);
    if archivos < 1 {
        return Err("árbol vacío: se conserva el espejo anterior".into());
    }
    if dest.exists() {
        fs::remove_dir_all(&dest).map_err(|e| e.to_string())?;
    }
    fs::rename(&nuevo, &dest).map_err(|e| e.to_string())?;
    let doc = Json::obj(vec![
        ("cabeza", Json::str(cabeza.clone())),
        ("fecha", Json::str(ahora_utc())),
        ("dueno", Json::str(dueno.to_string())),
        ("repo", Json::str(repo.to_string())),
        ("archivos", Json::int(archivos as i64)),
    ]);
    fs::write(&estado, doc.to_pretty()).map_err(|e| e.to_string())?;
    anota(&log, &format!("sincronizado: {archivos} archivos · {cabeza}"));
    Ok(0)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dueno_defecto = std::env::var("SYNC_DUENO").unwrap_or_else(|_| DUENO_POR_DEFECTO.to_string());
    let raiz = PathBuf::from(std::env::var("SYNC_RAIZ").unwrap_or_else(|_| ".".into()));
    let remoto = GhRemoto;
    let extracto = TarExtracto;
    if args.first().map(String::as_str) == Some("todos") {
        let resto: Vec<String> = args[1..].to_vec();
        let lista = fs::read_to_string(raiz.join("repos.txt")).unwrap_or_default();
        let mut ultimo = 0;
        for r in lista.split_whitespace() {
            if !raiz.join(r).is_dir() {
                continue;
            }
            let mut sub = vec![r.to_string()];
            sub.extend(resto.clone());
            match corre_uno(&sub, &raiz, &dueno_defecto, &remoto, &extracto) {
                Ok(c) => ultimo = ultimo.max(c),
                Err(e) => println!("  {r}: {e}"),
            }
        }
        return ExitCode::from(ultimo as u8);
    }
    match corre_uno(&args, &raiz, &dueno_defecto, &remoto, &extracto) {
        Ok(c) => ExitCode::from(c as u8),
        Err(e) => {
            eprintln!("FALLO: {e}");
            ExitCode::from(1)
        }
    }
}

fn corre_uno(args: &[String], raiz: &Path, dueno_defecto: &str, remoto: &dyn Remoto, extracto: &dyn Extracto) -> Result<i32, String> {
    let Some(a) = args.first() else {
        return Err("uso: sincronizar <repo | dueno/repo | todos> [--verificar]".into());
    };
    let modo = args.get(1).map(String::as_str).unwrap_or("");
    if !(modo.is_empty() || modo == "--verificar") {
        return Err(format!("opción desconocida: {modo}"));
    }
    let (dueno, repo) = match a.split_once('/') {
        Some((d, r)) => (d.to_string(), r.to_string()),
        None => (dueno_defecto.to_string(), a.clone()),
    };
    sincronizar(&dueno, &repo, raiz, modo == "--verificar", remoto, extracto)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Mock {
        cabeza: Result<String, String>,
        tarball: Result<(), String>,
        llamadas: RefCell<Vec<String>>,
    }

    impl Remoto for Mock {
        fn cabeza(&self, d: &str, r: &str) -> Result<String, String> {
            self.llamadas.borrow_mut().push(format!("cabeza {d}/{r}"));
            self.cabeza.clone()
        }

        fn tarball(&self, _d: &str, _r: &str, _s: &str, destino: &Path) -> Result<(), String> {
            self.llamadas.borrow_mut().push("tarball".into());
            self.tarball.clone()?;
            fs::write(destino, "tgz falso").map_err(|e| e.to_string())
        }
    }

    struct MockExtracto {
        resultado: Result<usize, String>, // nº de ficheros a crear
    }

    impl Extracto for MockExtracto {
        fn extrae(&self, _tgz: &Path, destino: &Path) -> Result<(), String> {
            match &self.resultado {
                Ok(n) => {
                    for i in 0..*n {
                        fs::write(destino.join(format!("f{i}.txt")), "x").unwrap();
                    }
                    Ok(())
                }
                Err(e) => Err(e.clone()),
            }
        }
    }

    fn raiz(nombre: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        base
    }

    fn mock(cabeza: &str) -> Mock {
        Mock { cabeza: Ok(cabeza.into()), tarball: Ok(()), llamadas: RefCell::new(Vec::new()) }
    }

    #[test]
    fn sin_cambios_no_descarga() {
        let base = raiz("sync-test");
        fs::create_dir_all(base.join("r1")).unwrap();
        fs::create_dir_all(base.join(".sync")).unwrap();
        fs::write(base.join(".sync/r1.json"), "{\"cabeza\": \"abc\"}").unwrap();
        let m = mock("abc");
        let c = sincronizar("d", "r1", &base, false, &m, &MockExtracto { resultado: Ok(1) }).unwrap();
        assert_eq!(c, 0);
        assert!(!m.llamadas.borrow().iter().any(|l| l == "tarball"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn con_cambios_y_verificar_sale_1_sin_escribir() {
        let base = raiz("sync-test2");
        fs::create_dir_all(base.join(".sync")).unwrap();
        let m = mock("nueva");
        let c = sincronizar("d", "r1", &base, true, &m, &MockExtracto { resultado: Ok(1) }).unwrap();
        assert_eq!(c, 1);
        assert!(!m.llamadas.borrow().iter().any(|l| l == "tarball"));
        assert!(!base.join("r1").exists());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn un_tarbol_corrupto_conserva_el_espejo_anterior() {
        let base = raiz("sync-test3");
        fs::create_dir_all(base.join("r1")).unwrap();
        fs::write(base.join("r1/viejo.txt"), "no se pierde").unwrap();
        let m = mock("nueva");
        let e = sincronizar("d", "r1", &base, false, &m, &MockExtracto { resultado: Err("corrupto".into()) }).unwrap_err();
        assert!(e.contains("corrupto"), "{e}");
        assert_eq!(fs::read_to_string(base.join("r1/viejo.txt")).unwrap(), "no se pierde");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn un_arbol_vacio_conserva_el_espejo_anterior() {
        let base = raiz("sync-test4");
        fs::create_dir_all(base.join("r1")).unwrap();
        fs::write(base.join("r1/viejo.txt"), "sigue").unwrap();
        let m = mock("nueva");
        let e = sincronizar("d", "r1", &base, false, &m, &MockExtracto { resultado: Ok(0) }).unwrap_err();
        assert!(e.contains("vacío"), "{e}");
        assert_eq!(fs::read_to_string(base.join("r1/viejo.txt")).unwrap(), "sigue");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn el_candado_ocupado_se_rechaza() {
        let base = raiz("sync-test5");
        fs::create_dir_all(base.join(".sync/.lock")).unwrap();
        let m = mock("x");
        let e = sincronizar("d", "r1", &base, false, &m, &MockExtracto { resultado: Ok(1) }).unwrap_err();
        assert!(e.contains("otra sincronización"), "{e}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn un_nombre_invalido_se_rechaza() {
        let base = raiz("sync-test6");
        let m = mock("x");
        let e = sincronizar("d", "../fuera", &base, false, &m, &MockExtracto { resultado: Ok(1) }).unwrap_err();
        assert!(e.contains("inválido"), "{e}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn una_sincronizacion_normal_escribe_estado_y_arbol() {
        let base = raiz("sync-test7");
        fs::create_dir_all(base.join("r1/.git")).unwrap();
        fs::write(base.join("r1/.git/config"), "[core]").unwrap();
        let m = mock("cabeza1");
        let c = sincronizar("d", "r1", &base, false, &m, &MockExtracto { resultado: Ok(3) }).unwrap();
        assert_eq!(c, 0);
        assert_eq!(cuenta_ficheros(&base.join("r1")), 4, "3 nuevos + .git conservado");
        assert!(base.join("r1/.git/config").exists());
        let estado = Json::parse(&fs::read_to_string(base.join(".sync/r1.json")).unwrap()).unwrap();
        assert_eq!(estado.get("cabeza").and_then(Json::as_str), Some("cabeza1"));
        assert_eq!(estado.get("archivos").and_then(Json::as_i64), Some(4), "3 nuevos + .git/config conservado");
        assert!(!base.join(".sync/.lock").exists(), "el candado se retira al salir");
        let _ = fs::remove_dir_all(&base);
    }
}

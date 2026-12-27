//! portero-taller.rs · impide trabajar en un taller que no está en condiciones.
//!
//! Qué hace : comprueba las precondiciones REALES antes de cualquier trabajo pesado y
//!            devuelve 0 solo si todas pasan (si alguna falla, 1 y dice cuál).
//! Qué no hace: no arregla nada; no registra "para luego": bloquea ahora.
//!
//! Comprobaciones (cada una se mide, no se supone):
//!   1. java existe y es 21 o superior.   2. gradle está en el PATH y responde.
//!   3. Hay una plataforma Android instalada en el SDK real (mayor ApiLevel) y su android.jar es un ZIP válido.
//!   4. kotlinc, d8, aapt2 y adb responden.   5. Al menos 1 GB libre.
//!   6. Sin residuos de descarga ni candados huérfanos.   7. Credenciales 600/700.
//!   8. Publicaciones sin fallos del molde (salvo el mínimo C14).
//!   9. Reloj contrastado con una fuente externa (si hora_mundial está disponible).

mod comun;

use comun::{corre, libre_kb, Json};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

fn taller_real(casa: &Path) -> PathBuf {
    if let Ok(v) = std::env::var("TALLER_DIR") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    let cand = casa.join("projects/entorno-de-herramientas-de-trabajo");
    if cand.is_dir() {
        cand
    } else {
        casa.join("projects/audit")
    }
}

fn sdk_real(casa: &Path) -> PathBuf {
    for env in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Ok(v) = std::env::var(env) {
            if !v.is_empty() {
                return PathBuf::from(v);
            }
        }
    }
    let prefix = std::env::var("PREFIX").unwrap_or_else(|_| "/data/data/ai.antialp/files/usr".to_string());
    let cands = [
        casa.join("android-sdk"),
        casa.join("Android/Sdk"),
        PathBuf::from(prefix).join("var/lib/proot-distro/containers/ubuntu/rootfs/root/android-sdk"),
    ];
    for c in &cands {
        if c.join("platforms").is_dir() {
            return c.clone();
        }
    }
    cands.into_iter().next().unwrap()
}

struct Estado {
    fallos: Vec<String>,
}

impl Estado {
    fn ok(&mut self, nombre: &str, bien: bool, detalle: &str) {
        let marca = if bien { "  ok   " } else { "  FALLA " };
        let extra = if detalle.is_empty() { String::new() } else { format!(" · {detalle}") };
        println!("{marca}{nombre}{extra}");
        if !bien {
            self.fallos.push(nombre.to_string());
        }
    }
}

fn es_zip(p: &Path) -> bool {
    let Ok(mut f) = fs::File::open(p) else { return false };
    let mut cab = [0u8; 4];
    if f.read_exact(&mut cab).is_err() {
        return false;
    }
    &cab == b"PK\x03\x04" || &cab == b"PK\x05\x06"
}

fn recorrer(dir: &Path, pred: &dyn Fn(&Path) -> bool, salida: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if pred(&p) {
            salida.push(p.clone());
        }
        if p.is_dir() {
            recorrer(&p, pred, salida);
        }
    }
}

fn main() -> ExitCode {
    let casa = home();
    let taller = taller_real(&casa);
    let sdk = sdk_real(&casa);
    let mut st = Estado { fallos: Vec::new() };

    // 1 · java
    let (bien, salida) = corre("java", &["-version"]);
    let texto = salida.join(" ");
    let mayor = (21..40).any(|n| texto.contains(&format!("\"{n}")));
    let recorte: String = texto.chars().take(60).collect();
    st.ok("java 21 o superior", bien && mayor, &recorte);

    // 2 · gradle (Python: primera linea no vacia tras strip, recortada a 40;
    // corre() solo guarda la primera linea, que en gradle va vacia: se captura entera)
    let salida_gradle = Command::new("gradle")
        .arg("--version")
        .output();
    let (bien, detalle) = match &salida_gradle {
        Ok(o) => {
            let texto = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let linea = texto.lines().next().unwrap_or("").chars().take(40).collect::<String>();
            (o.status.success(), linea)
        }
        Err(_) => (false, String::new()),
    };
    st.ok("gradle en PATH", bien, &detalle);

    // 3 · plataforma instalada: la de mayor ApiLevel declarado en el SDK real
    let mut pls: Vec<(f64, String, String, PathBuf)> = Vec::new();
    let plats = sdk.join("platforms");
    if plats.is_dir() {
        if let Ok(rd) = fs::read_dir(&plats) {
            for e in rd.flatten() {
                let d = e.path();
                if !d.is_dir() {
                    continue;
                }
                let nombre = d.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                if !nombre.starts_with("android-") {
                    continue;
                }
                let mut api = String::new();
                if let Ok(texto) = fs::read_to_string(d.join("source.properties")) {
                    for linea in texto.lines() {
                        if let Some(v) = linea.strip_prefix("AndroidVersion.ApiLevel=") {
                            api = v.trim().to_string();
                        }
                    }
                }
                let num: f64 = api.parse().unwrap_or(0.0);
                pls.push((num, nombre, api, d));
            }
        }
    }
    pls.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.1.cmp(&b.1)));
    let elegida = pls.last();
    let jar = elegida.map(|e| e.3.join("android.jar")).unwrap_or_else(|| plats.join("android.jar"));
    let jar_ok = jar.exists() && es_zip(&jar);
    let detalle_plat = elegida
        .map(|e| format!("{} (ApiLevel={})", e.1, e.2))
        .unwrap_or_else(|| "ausente".to_string());
    st.ok("plataforma android instalada", elegida.is_some(), &detalle_plat);
    let detalle = if jar.exists() {
        format!("{} MB", fs::metadata(&jar).map(|m| m.len() / 1024 / 1024).unwrap_or(0))
    } else {
        "ausente".into()
    };
    st.ok("android.jar válido", jar_ok, &detalle);

    // 4 · binarios del taller
    for (nombre, arg) in [("kotlinc", "-version"), ("d8", "--version"), ("aapt2", "version"), ("adb", "version")] {
        let (bien, salida) = corre(nombre, &[arg]);
        let detalle: String = salida.first().map(|s| s.chars().take(50).collect()).unwrap_or_default();
        st.ok(&format!("{nombre} responde"), bien, &detalle);
    }

    // 5 · disco
    let kb = libre_kb(&casa);
    st.ok("disco ≥ 1 GB libre", kb >= 1024 * 1024, &format!("{} MB libres", kb / 1024));

    // 6 · residuos y candados
    let mut residuos: Vec<String> = Vec::new();
    if let Ok(rd) = fs::read_dir(&taller) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "tgz" || x == "zip").unwrap_or(false) {
                residuos.push(p.file_name().unwrap_or_default().to_string_lossy().to_string());
            }
        }
    }
    let mut candados = Vec::new();
    if taller.is_dir() {
        recorrer(&taller, &|p: &Path| p.is_dir() && p.file_name().map(|n| n == ".lock").unwrap_or(false), &mut candados);
    }
    st.ok("sin residuos de descarga", residuos.is_empty(), &residuos.iter().take(3).cloned().collect::<Vec<_>>().join(", "));
    st.ok(
        "sin candados huérfanos",
        candados.is_empty(),
        &candados.iter().take(2).map(|p| p.display().to_string()).collect::<Vec<_>>().join(", "),
    );

    // 7 · credenciales
    let cfg = casa.join(".config");
    let mut tokens = Vec::new();
    if cfg.is_dir() {
        recorrer(&cfg, &|p: &Path| p.is_file() && p.file_name().map(|n| n.to_string_lossy().starts_with("tokens")).unwrap_or(false), &mut tokens);
    }
    let mut privadas = Vec::new();
    for p in tokens {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if fs::metadata(&p).map(|m| m.permissions().mode() & 0o077 != 0).unwrap_or(false) {
                privadas.push(p.display().to_string());
            }
        }
    }
    st.ok("credenciales 600/700", privadas.is_empty(), &privadas.iter().take(2).cloned().collect::<Vec<_>>().join(", "));

    // 8 · publicaciones con el validador del taller
    let guia = PathBuf::from(std::env::var("GUIA_DIR").unwrap_or_else(|_| casa.join("projects/guia-bandita/publicaciones").display().to_string()));
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
    let raiz_repo = exe_dir.parent().and_then(|p| p.parent()).map(Path::to_path_buf).unwrap_or_default();
    let validador_rs = exe_dir.join("validar_publicacion");
    let validador_py = raiz_repo.join("taller-herramientas/validar_publicacion.py");
    if guia.is_dir() && (validador_rs.exists() || validador_py.exists()) {
        let mut malas = Vec::new();
        let mut ficheros: Vec<PathBuf> = fs::read_dir(&guia)
            .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().map(|x| x == "md").unwrap_or(false)).collect())
            .unwrap_or_default();
        ficheros.sort();
        for f in ficheros {
            if f.file_name().map(|n| n.to_string_lossy().contains("comentario")).unwrap_or(false) {
                continue;
            }
            let salida = if validador_rs.exists() {
                Command::new(&validador_rs).arg(&f).arg("--json").output()
            } else {
                Command::new("python3").arg(&validador_py).arg(&f).arg("--json").output()
            };
            let Ok(salida) = salida else { malas.push(format!("{}: no se pudo ejecutar", f.display())); continue };
            let texto = String::from_utf8_lossy(&salida.stdout);
            match Json::parse(texto.trim()) {
                Some(datos) => {
                    let fallos = match datos.get("fallos") {
                        Some(Json::Arr(a)) => a.clone(),
                        _ => Vec::new(),
                    };
                    if let Some(otro) = fallos.iter().filter_map(Json::as_str).find(|x| !x.starts_with("C14")) {
                        malas.push(format!("{}: {otro}", f.file_name().unwrap_or_default().to_string_lossy()));
                    }
                }
                None => malas.push(format!("{}: sin salida JSON", f.file_name().unwrap_or_default().to_string_lossy())),
            }
        }
        let detalle = malas.iter().take(2).cloned().collect::<Vec<_>>().join("; ");
        st.ok("publicaciones sin fallos del molde", malas.is_empty(), &detalle);
    }

    // 9 · reloj
    let reloj = raiz_repo.join("taller-herramientas/hora_mundial.py");
    if reloj.exists() {
        let rc = Command::new("python3").arg(&reloj).arg("--comprobar").output().map(|o| o.status.code().unwrap_or(-1)).unwrap_or(-1);
        let detalle = if rc == 2 { "sin red (no medido)" } else if rc == 1 { "DERIVA" } else { "coincide con fuente externa" };
        st.ok("reloj y fecha verificados", rc == 0 || rc == 2, detalle);
    }

    println!(
        "\nVEREDICTO: {} · taller {}",
        if st.fallos.is_empty() { "LISTO".to_string() } else { format!("{} fallo(s)", st.fallos.len()) },
        taller.display()
    );
    ExitCode::from(if st.fallos.is_empty() { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_zip_se_reconoce_por_su_firma() {
        let base = std::env::temp_dir().join(format!("portero-test-{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        let zip = base.join("android.jar");
        fs::write(&zip, b"PK\x03\x04resto").unwrap();
        assert!(es_zip(&zip));
        let no = base.join("no.zip");
        fs::write(&no, b"texto plano").unwrap();
        assert!(!es_zip(&no));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn el_recorrido_es_recursivo() {
        let base = std::env::temp_dir().join(format!("portero-test2-{}", std::process::id()));
        fs::create_dir_all(base.join("a/b/.lock")).unwrap();
        fs::create_dir_all(base.join("a/c")).unwrap();
        let mut v = Vec::new();
        recorrer(&base, &|p: &Path| p.is_dir() && p.file_name().map(|n| n == ".lock").unwrap_or(false), &mut v);
        assert_eq!(v.len(), 1);
        let _ = fs::remove_dir_all(&base);
    }
}

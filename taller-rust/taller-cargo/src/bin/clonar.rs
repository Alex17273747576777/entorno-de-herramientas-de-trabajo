//! clonar.rs — traer un repositorio al taller en el mínimo tiempo, sin ensuciar el historial.
//!
//! Par Rust de `kit/clonar.py`: clona con `--depth 1`, deja el remoto sin
//! credenciales y guarda el token en un `credential.helper` local del repo,
//! de modo que `git push` funcione sin que el token aparezca en el remoto.
//! Desviaciones declaradas frente al Python:
//! - El taller se puede fijar con `CLONAR_TALLER` (defecto: `/var/tmp/taller`,
//!   como el original); sirve para pruebas y CI.
//! - Sin token en el almacén (`github_fino`), tras clonar sale un error con
//!   código 1 en vez de tronar con `KeyError`; sin `git`/`du` utilizables, el
//!   fallo de clonación se trata como error de clonación y el tamaño como `?`
//!   (el Python tronaría). `--medir` sin repo imprime la ayuda y sale 2 en vez
//!   de tronar con `IndexError`.
//! Uso:
//!     clonar kototoro                 # rama por defecto, depth 1
//!     clonar kototoro devel
//!     clonar --lista                  # los repos conocidos y su dueño
//!     clonar --medir kototoro         # sólo mide cuánto tarda y pesa (clona igual)

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use taller_cargo::comun::Json;

const AYUDA: &str = r#"clonar.py — traer un repositorio al taller en el mínimo tiempo, sin ensuciar el historial.

Por qué existe. Cada turno empiezo con `/var/tmp` vacío (G26) y hasta ahora clonaba a mano, con dos
errores repetidos:

  · `git clone` completo: el historial de Kototoro son cientos de MB que este turno no necesita.
  · el token dentro de la URL queda escrito en `.git/config` y en `git remote -v` de cualquier volcado.

Lo que hace: clona con `--depth 1` (un solo commit por rama pedida), deja el remoto **sin credenciales**
y guarda el token en un `credential.helper` de ámbito local del repositorio, de modo que `git push`
funcione sin que el token aparezca en ningún fichero versionado.

Uso:
    python3 clonar.py kototoro                 # rama por defecto, depth 1
    python3 clonar.py kototoro devel
    python3 clonar.py --lista                  # los repos conocidos y su dueño
    python3 clonar.py --medir kototoro         # sólo mide cuánto tarda y pesa
"#;

pub const REPOS: [(&str, &str); 6] = [
    ("kototoro", "Alex17273747576777/Kototoro"),
    ("kisara", "Alex17273747576777/kisara"),
    ("shinku", "Alex17273747576777/ShinKu"),
    ("anizen", "salmanbappi/AniZen"),
    ("komikku", "komikku-app/komikku"),
    ("nox", "Alex17273747576777/Orion-Data"),
];

pub fn taller_por_defecto() -> PathBuf {
    match std::env::var("CLONAR_TALLER") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from("/var/tmp/taller"),
    }
}

pub fn leer_token_fino() -> Option<String> {
    let home = std::env::var_os("HOME")?;
    let ruta = PathBuf::from(home).join(".config/sesion/tokens.json");
    let texto = std::fs::read_to_string(ruta).ok()?;
    match Json::parse(&texto)?.get("github_fino")? {
        Json::Str(s) => Some(s.clone()),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Medido {
    pub repo: String,
    pub rama: String,
    pub sha: String,
    pub segundos: f64,
    pub tamano: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MedirError {
    /// Última línea del stderr de la clonación (como el `error` del Python).
    Git(String),
    Otro(String),
}

fn redondea1(x: f64) -> f64 {
    (x * 10.0).round_ties_even() / 10.0
}

fn correr(programa: &str, args: &[String], cwd: Option<&Path>) -> Result<(i32, String, String), String> {
    let mut cmd = std::process::Command::new(programa);
    cmd.args(args).stdin(std::process::Stdio::null());
    if let Some(d) = cwd {
        cmd.current_dir(d);
    }
    let salida = cmd.output().map_err(|e| e.to_string())?;
    Ok((
        salida.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&salida.stdout).to_string(),
        String::from_utf8_lossy(&salida.stderr).to_string(),
    ))
}

pub fn medir_con<F: Fn() -> Option<String>>(
    taller: &Path,
    repo: &str,
    rama: Option<&str>,
    git: &str,
    token: &F,
) -> Result<Medido, MedirError> {
    let destino = taller.join(repo);
    if destino.is_dir() {
        let _ = std::fs::remove_dir_all(&destino);
    } else if destino.exists() {
        let _ = std::fs::remove_file(&destino);
    }
    let _ = std::fs::create_dir_all(taller);
    let slug = REPOS
        .iter()
        .find(|(k, _)| *k == repo)
        .map(|(_, v)| *v)
        .unwrap_or("");
    let url = format!("https://github.com/{slug}.git");
    let mut orden: Vec<String> = vec![
        "clone".to_string(),
        "--depth".to_string(),
        "1".to_string(),
        "--single-branch".to_string(),
    ];
    if let Some(r) = rama {
        orden.push("--branch".to_string());
        orden.push(r.to_string());
    }
    orden.push(url.clone());
    orden.push(destino.to_string_lossy().to_string());
    let t0 = std::time::Instant::now();
    let (codigo, _out, err) =
        correr(git, &orden, None).map_err(|e| MedirError::Git(e))?;
    if codigo != 0 {
        let ultima = err.trim().lines().last().unwrap_or("fallo").to_string();
        return Err(MedirError::Git(ultima));
    }
    let segundos = redondea1(t0.elapsed().as_secs_f64());
    // Credenciales fuera del remoto: el token vive en un helper local del repo.
    let _ = correr(
        git,
        &[
            "-C".to_string(),
            destino.to_string_lossy().to_string(),
            "remote".to_string(),
            "set-url".to_string(),
            "origin".to_string(),
            url.clone(),
        ],
        None,
    );
    let Some(tok) = token() else {
        return Err(MedirError::Otro(
            "no hay token github_fino en el almacén local".to_string(),
        ));
    };
    let helper = format!("!f(){{ echo username=x-access-token; echo password={tok}; }}; f");
    let dest_str = destino.to_string_lossy().to_string();
    let _ = correr(
        git,
        &[
            "-C".to_string(),
            dest_str.clone(),
            "config".to_string(),
            "credential.helper".to_string(),
            helper,
        ],
        None,
    );
    let _ = correr(
        git,
        &[
            "-C".to_string(),
            dest_str.clone(),
            "config".to_string(),
            "user.name".to_string(),
            "La Bandita".to_string(),
        ],
        None,
    );
    let _ = correr(
        git,
        &[
            "-C".to_string(),
            dest_str.clone(),
            "config".to_string(),
            "user.email".to_string(),
            "alex17273747576777@users.noreply.github.com".to_string(),
        ],
        None,
    );
    let sha = correr(
        git,
        &[
            "-C".to_string(),
            dest_str.clone(),
            "rev-parse".to_string(),
            "--short".to_string(),
            "HEAD".to_string(),
        ],
        None,
    )
    .map(|(_, out, _)| out.trim().to_string())
    .unwrap_or_default();
    let tamano = correr(
        "du",
        &["-sh".to_string(), dest_str.clone()],
        None,
    )
    .ok()
    .and_then(|(_, out, _)| out.split_whitespace().next().map(|s| s.to_string()))
    .unwrap_or_else(|| "?".to_string());
    Ok(Medido {
        repo: repo.to_string(),
        rama: rama.unwrap_or("(por defecto)").to_string(),
        sha,
        segundos,
        tamano,
    })
}

fn repr_str(s: &str) -> String {
    taller_cargo::censo::py_repr(&Json::str(s.to_string()))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        print!("{AYUDA}");
        println!();
        return ExitCode::from(2);
    }
    if args[0] == "--lista" {
        for (k, v) in REPOS {
            println!("  {:<9} {}", k, v);
        }
        return ExitCode::from(0);
    }
    let desplazamiento = if args[0] == "--medir" { 1 } else { 0 };
    if args.len() <= desplazamiento {
        print!("{AYUDA}");
        println!();
        return ExitCode::from(2);
    }
    let repo = args[desplazamiento].to_lowercase();
    if !REPOS.iter().any(|(k, _)| *k == repo) {
        println!("  repositorio desconocido: {repo} (ver --lista)");
        return ExitCode::from(2);
    }
    let rama = args.get(desplazamiento + 1).map(|s| s.as_str());
    let taller = taller_por_defecto();
    match medir_con(&taller, &repo, rama, "git", &leer_token_fino) {
        Ok(m) => {
            println!(
                "  {:<9} {:<16} {}  {}  {}s",
                m.repo,
                m.rama,
                m.sha,
                m.tamano,
                taller_cargo::censo::py_str_f64(m.segundos)
            );
            ExitCode::from(0)
        }
        Err(MedirError::Git(ultima)) => {
            println!("  ✗ {}: [{}]", repo, repr_str(&ultima));
            ExitCode::from(1)
        }
        Err(MedirError::Otro(msg)) => {
            eprintln!("error: {msg}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn medir_con_git_falso_y_en_fallo() {
        use std::os::unix::fs::PermissionsExt;
        let base = std::env::temp_dir().join(format!("clonar-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let git_falso = base.join("git-falso");
        std::fs::write(
            &git_falso,
            "#!/bin/sh\nif [ \"$1\" = \"clone\" ]; then\n  for last; do :; done\n  mkdir -p \"$last\"\n  echo x > \"$last/f.txt\"\n  exit 0\nfi\ncase \"$*\" in *rev-parse*) echo abc1234 ;; esac\nexit 0\n",
        )
        .unwrap();
        std::fs::set_permissions(&git_falso, std::fs::Permissions::from_mode(0o755)).unwrap();
        let taller = base.join("taller");
        let token = || Some("tok-falso".to_string());
        let m = medir_con(&taller, "kototoro", None, &git_falso.to_string_lossy(), &token);
        match m {
            Ok(medido) => {
                assert_eq!(medido.repo, "kototoro");
                assert_eq!(medido.rama, "(por defecto)");
                assert_eq!(medido.sha, "abc1234");
            }
            Err(e) => panic!("esperaba Ok: {e:?}"),
        }
        // Fallo de clonación: el falso sale 3 con stderr.
        let git_malo = base.join("git-malo");
        std::fs::write(&git_malo, "#!/bin/sh\necho 'fatal: no existe' >&2\nexit 128\n").unwrap();
        std::fs::set_permissions(&git_malo, std::fs::Permissions::from_mode(0o755)).unwrap();
        let err = medir_con(&taller, "kisara", Some("devel"), &git_malo.to_string_lossy(), &token)
            .unwrap_err();
        assert_eq!(err, MedirError::Git("fatal: no existe".to_string()));
        let _ = std::fs::remove_dir_all(&base);
    }
}

//! porton.rs · el portón de entrada: un comando, siempre el mismo, al abrir un turno.
//!
//! Par Rust de `equipo/habilidades/porton.py` (misma salida y mismo código de
//! salida sobre el alcance declarado abajo).
//! Qué hace: escanea el entorno (`escanear.py --comparar`), prueba las
//! habilidades (`habilidades.py --rapido`), monta solo lo que falta si se pide
//! `--montar` (`montar_entorno.sh`), y cierra con el plan y su veredicto.
//! Qué no hace: no sustituye a sus hijos. `escanear` y `habilidades` se
//! ejecutan desde `bin/escanear` y `bin/habilidades` si están junto al
//! ejecutable (la vía del taller ya migrada); si no, por `python3` sobre los
//! scripts de `equipo/habilidades/`, igual que el Python (allí
//! `sys.executable`). `espejar`/`verificar.py` y `montar_entorno.sh` siguen
//! siendo scripts. `arranque.sh` prefiere este binario si está compilado y
//! cae al `porton.py` de Python si no.
//! Desviaciones declaradas frente al Python:
//! - La carpeta de los hijos (su `KIT`) se resuelve desde el ejecutable
//!   (`taller-rust/bin/../../equipo/habilidades`) o desde el entorno `PORTON_KIT`;
//!   el Python usa el directorio del propio script, junto a los hijos.
//! - Si un hijo pasa su tiempo límite (300 s, o 900 s montar), se le mata y se
//!   sigue con código -1 y lo que hubiera salido; el Python levantaría
//!   `TimeoutExpired` y tronaría.
//! - Una línea `[ROTA` sin `]` se ignora (el Python tronaría con `IndexError`),
//!   y un re-escaneo tras montar sin línea `VEREDICTO` usa un marcador.
//! - La salida de los hijos se decodifica con sustitución si no es UTF-8 válido
//!   (el Python usa `text=True`, estricto).
//! Uso: porton [--montar] | --autoprueba | --help
//! Códigos: 0 todo listo · 1 avisos · 2 bloqueado

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

/// La docstring del Python, tal cual: `--help` la imprime y sale 0.
const AYUDA: &str = r#"PORTÓN DE ENTRADA · un comando, siempre el mismo, al abrir cualquier turno.

El problema que resuelve: al empezar un turno yo reconstruía de memoria lo que el entorno
necesitaba — ¿hay taller? ¿JDK? ¿el SDK sigue fuera de /home/user? ¿las habilidades están sanas?
Ese repaso a mano cuesta minutos y **se olvida un renglón**, y el olvidado es siempre el caro.
Ya ha pasado cinco veces.

Este portón hace, en orden y en un solo paso:
  1. ESCANEAR     el entorno y compararlo con la línea base del turno anterior.
  2. PROBAR       las habilidades: ejecuta cada --autoprueba y dice cuál está rota.
  3. MONTAR       solo si falta algo, y solo lo que falta.
  4. PLAN         imprime el estado con veredicto y devuelve código de salida útil.

Uso:
    python3 porton.py              # portón completo (escanea, prueba, no monta)
    python3 porton.py --montar     # además, lanza montar_entorno.sh si hay bloqueo
    python3 porton.py --autoprueba

Códigos: 0 todo listo · 1 avisos · 2 bloqueado
"#;

#[derive(Debug, Clone)]
pub struct Porton {
    pub kit: PathBuf,
    pub python: String,
    pub bin_escanear: Option<PathBuf>,
    pub bin_habilidades: Option<PathBuf>,
}

impl Porton {
    pub fn new(kit: PathBuf) -> Self {
        Porton {
            kit,
            python: "python3".to_string(),
            bin_escanear: None,
            bin_habilidades: None,
        }
    }

    /// El del uso real: prefiere los binarios hermanos `escanear`/`habilidades`
    /// si existen junto al ejecutable; si no, los `.py` por `python3`.
    pub fn por_defecto() -> Self {
        let kit = kit_por_defecto();
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|p| p.to_path_buf()))
            .unwrap_or_default();
        let buscar = |stem: &str| {
            let candidato = exe_dir.join(stem);
            if candidato.is_file() {
                Some(candidato)
            } else {
                None
            }
        };
        Porton {
            kit,
            python: "python3".to_string(),
            bin_escanear: buscar("escanear"),
            bin_habilidades: buscar("habilidades"),
        }
    }

    /// Un hijo con par binario: el binario si está; si no, el `.py` por python3.
    pub fn correr_hijo(&self, binario: &Option<PathBuf>, script: &str, args: &[&str]) -> (i32, String) {
        if let Some(bin) = binario {
            let args_os: Vec<std::ffi::OsString> = args.iter().map(|a| (*a).into()).collect();
            return self.correr_cmd(&bin.to_string_lossy(), &args_os, Some(&self.kit), 300);
        }
        self.correr(script, args, 300)
    }

    pub fn existe_componente(&self, binario: &Option<PathBuf>, script: &str) -> bool {
        binario.is_some() || self.kit.join(script).exists()
    }

    /// Como `correr` del Python: captura stdout y stderr y los devuelve
    /// concatenados (stdout primero, como allí). `cwd` es el kit para los
    /// scripts; `montar` hereda el directorio actual, igual que el Python.
    fn correr_cmd(&self, programa: &str, args: &[std::ffi::OsString], cwd: Option<&Path>, timeout_s: u64) -> (i32, String) {
        let mut cmd = Command::new(programa);
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(d) = cwd {
            cmd.current_dir(d);
        }
        let mut hijo = match cmd.spawn() {
            Ok(h) => h,
            Err(_) => return (-1, String::new()),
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
                    if inicio.elapsed() > Duration::from_secs(timeout_s) {
                        let _ = hijo.kill();
                        let _ = hijo.wait();
                        break None;
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(_) => break None,
            }
        };
        let out = th_out.join().unwrap_or_default();
        let err = th_err.join().unwrap_or_default();
        let mut salida = String::from_utf8_lossy(&out).to_string();
        salida.push_str(&String::from_utf8_lossy(&err));
        let codigo = match estado {
            Some(e) => match e.code() {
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
            },
            None => -1,
        };
        (codigo, salida)
    }

    pub fn correr(&self, script: &str, args: &[&str], timeout_s: u64) -> (i32, String) {
        let mut a: Vec<std::ffi::OsString> = Vec::new();
        a.push(self.kit.join(script).into_os_string());
        for x in args {
            a.push((*x).into());
        }
        self.correr_cmd(&self.python, &a, Some(&self.kit), timeout_s)
    }

    pub fn paso_escanear(&self, comparar: bool) -> (i32, String) {
        if comparar {
            self.correr_hijo(&self.bin_escanear, "escanear.py", &["--comparar"])
        } else {
            self.correr_hijo(&self.bin_escanear, "escanear.py", &[])
        }
    }

    pub fn paso_probar(&self) -> (i32, String, Vec<String>) {
        let (cod, salida) = self.correr_hijo(&self.bin_habilidades, "habilidades.py", &["--rapido"]);
        (cod, salida.clone(), parse_rotas(&salida))
    }

    pub fn paso_montar(&self) -> String {
        let args: Vec<std::ffi::OsString> =
            vec![self.kit.join("montar_entorno.sh").into_os_string()];
        let (_, salida) = self.correr_cmd("bash", &args, None, 900);
        match salida.trim().lines().last() {
            Some(u) => u.to_string(),
            None => "(sin salida)".to_string(),
        }
    }

    pub fn porton(&self, montar: bool) -> i32 {
        println!("##### 1 · ESCANEAR");
        let (mut cod_e, mut salida_e) = self.paso_escanear(true);
        println!("{}", salida_e.trim_end());

        println!("\n##### 2 · PROBAR HABILIDADES");
        let (_, salida_h, rotas) = self.paso_probar();
        let filtradas: Vec<&str> = salida_h.lines().filter(|l| l.contains('[')).collect();
        println!("{}", filtradas.join("\n"));
        if !rotas.is_empty() {
            println!("  HABILIDADES ROTAS: {}", rotas.join(", "));
        }

        if montar && cod_e >= 1 {
            println!("\n##### 3 · MONTAR LO QUE FALTA");
            println!("  {}", self.paso_montar());
            let (c, s) = self.paso_escanear(false);
            cod_e = c;
            salida_e = s;
            let veredicto = salida_e
                .lines()
                .find(|l| l.contains("VEREDICTO"))
                .map(|l| l.trim())
                .unwrap_or("(sin línea VEREDICTO)");
            println!("  re-escaneo tras montar: {veredicto}");
        } else if cod_e >= 1 {
            println!("\n##### 3 · MONTAR (omitido: usa --montar)");
        }

        println!("\n##### 4 · PLAN");
        if cod_e == 2 {
            println!("  BLOQUEADO: hay que montar entorno antes de compilar nada.");
        } else if cod_e == 1 {
            println!("  LISTO CON AVISOS: se puede trabajar; los avisos no impiden medir.");
        } else {
            println!("  LISTO: entorno completo.");
        }
        if !rotas.is_empty() {
            println!("  Antes de seguir: reparar {} habilidad(es) rota(s).", rotas.len());
        }
        cod_e
    }

    pub fn autoprueba(&self) -> i32 {
        let mut fallos = 0;
        let componentes: Vec<(&str, Option<&PathBuf>)> = vec![
            ("escanear.py", self.bin_escanear.as_ref()),
            ("habilidades.py", self.bin_habilidades.as_ref()),
            ("espejar.py", None),
            ("verificar.py", None),
        ];
        for (comp, binario) in componentes {
            if !self.existe_componente(&binario.cloned(), comp) {
                println!("  FALLO: falta {comp}");
                fallos += 1;
                continue;
            }
            let (cod, _) = self.correr_hijo(&binario.cloned(), comp, &["--autoprueba"]);
            if cod != 0 {
                println!("  FALLO: la autoprueba de {comp} no pasa");
                fallos += 1;
            }
        }
        let (cod, salida) = self.paso_escanear(false);
        if !(0..=2).contains(&cod) {
            println!("  FALLO: código de escaneo inesperado ({cod})");
            fallos += 1;
        }
        if !salida.contains("VEREDICTO") {
            println!("  FALLO: el escaneo no imprime veredicto");
            fallos += 1;
        }
        println!("  autoprueba porton: 7 comprobaciones, {fallos} fallos");
        if fallos == 0 {
            0
        } else {
            1
        }
    }
}

/// Las habilidades rotas, como en el Python: tras el primer `]` de la línea,
/// hasta la primera doble espacio, recortado. Sin `]` no hay nombre (el Python
/// tronaría; aquí se ignora la línea).
pub fn parse_rotas(salida: &str) -> Vec<String> {
    let mut rotas = Vec::new();
    for l in salida.lines() {
        if !l.contains("[ROTA") {
            continue;
        }
        if let Some(pos) = l.find(']') {
            let resto = &l[pos + 1..];
            let nombre = resto.split("  ").next().unwrap_or("");
            rotas.push(nombre.trim().to_string());
        }
    }
    rotas
}

pub fn kit_por_defecto() -> PathBuf {
    if let Ok(env) = std::env::var("PORTON_KIT") {
        if !env.is_empty() {
            return PathBuf::from(env);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(bin) = exe.parent() {
            if let Some(taller) = bin.parent() {
                let candidato = taller
                    .parent()
                    .unwrap_or(taller)
                    .join("equipo")
                    .join("habilidades");
                if candidato.is_dir() {
                    return candidato;
                }
            }
        }
    }
    let relativo = PathBuf::from("equipo/habilidades");
    if relativo.is_dir() {
        return relativo;
    }
    relativo
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().to_string())
        .collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{AYUDA}");
        println!();
        return ExitCode::from(0);
    }
    let porton = Porton::por_defecto();
    let cod = if args.iter().any(|a| a == "--autoprueba") {
        porton.autoprueba()
    } else {
        porton.porton(args.iter().any(|a| a == "--montar"))
    };
    ExitCode::from((cod & 0xff) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kit_falso(tag: &str, escanear: &str, habilidades: &str, montar: Option<&str>) -> PathBuf {
        let base = std::env::temp_dir().join(format!("porton-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join("escanear.py"), escanear).unwrap();
        std::fs::write(base.join("habilidades.py"), habilidades).unwrap();
        std::fs::write(base.join("espejar.py"), "print('espejar ok')\n").unwrap();
        std::fs::write(base.join("verificar.py"), "print('verificar ok')\n").unwrap();
        if let Some(m) = montar {
            std::fs::write(base.join("montar_entorno.sh"), m).unwrap();
        }
        base
    }

    const ESCANEAR_OK: &str = "import sys\nif '--autoprueba' in sys.argv:\n    print('autoprueba escanear: 3 comprobaciones, 0 fallos')\nelse:\n    print('ESCANEO')\n    print('  VEREDICTO: LISTO')\n";
    const HAB_OK: &str = "import sys\nif '--autoprueba' in sys.argv:\n    print('autoprueba habilidades ok')\nelse:\n    print('  [OK  ] H-1 algo    no ejecutada')\n";

    #[test]
    fn parsea_las_rotas_como_el_python() {
        let s = "  [ROTA] H-N03 el SDK    detalle\n  [OK  ] H-N01 x\n  [ROTA sin cierre\n";
        assert_eq!(parse_rotas(s), vec!["H-N03 el SDK".to_string()]);
    }

    #[test]
    fn porton_sano_devuelve_0() {
        let kit = kit_falso("sano", ESCANEAR_OK, HAB_OK, None);
        let p = Porton::new(kit.clone());
        assert_eq!(p.porton(false), 0);
        let _ = std::fs::remove_dir_all(&kit);
    }

    #[test]
    fn porton_bloqueado_devuelve_2_aunque_haya_rotas() {
        let esc = "import sys\nprint('  VEREDICTO: BLOQUEADO')\nsys.exit(2)\n";
        let hab = "print('  [ROTA] H-X mala    detalle')\n";
        let kit = kit_falso("bloqueado", esc, hab, None);
        let p = Porton::new(kit.clone());
        assert_eq!(p.porton(false), 2);
        let _ = std::fs::remove_dir_all(&kit);
    }

    #[test]
    fn montar_reescanea_y_devuelve_el_segundo_codigo() {
        let esc = "import sys\nif '--comparar' in sys.argv:\n    print('  VEREDICTO: AVISOS')\n    sys.exit(1)\nprint('  VEREDICTO: LISTO')\n";
        let kit = kit_falso("montar", esc, HAB_OK, Some("echo montando\n"));
        let p = Porton::new(kit.clone());
        assert_eq!(p.porton(true), 0);
        let _ = std::fs::remove_dir_all(&kit);
    }

    #[cfg(unix)]
    #[test]
    fn prefiere_el_binario_hermano_si_esta() {
        use std::os::unix::fs::PermissionsExt;
        let kit = kit_falso("binario", ESCANEAR_OK, HAB_OK, None);
        let bin = kit.join("escanear-binario-falso");
        std::fs::write(&bin, "#!/bin/sh\necho BINARIO-PRESENTE\nprintf '  VEREDICTO: LISTO\\n'\n").unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        let p = Porton {
            bin_escanear: Some(bin.clone()),
            ..Porton::new(kit.clone())
        };
        let (cod, salida) = p.paso_escanear(true);
        assert_eq!(cod, 0);
        assert!(salida.contains("BINARIO-PRESENTE"));
        // Sin binario (el constructor nuevo), manda el .py como antes.
        let p2 = Porton::new(kit.clone());
        let (_, salida2) = p2.paso_escanear(true);
        assert!(salida2.contains("ESCANEO"));
        let _ = std::fs::remove_dir_all(&kit);
    }

    #[test]
    fn autoprueba_ok_y_con_componente_ausente() {
        let kit = kit_falso("auto", ESCANEAR_OK, HAB_OK, None);
        let p = Porton::new(kit.clone());
        assert_eq!(p.autoprueba(), 0);
        std::fs::remove_file(kit.join("espejar.py")).unwrap();
        assert_eq!(p.autoprueba(), 1);
        let _ = std::fs::remove_dir_all(&kit);
    }
}

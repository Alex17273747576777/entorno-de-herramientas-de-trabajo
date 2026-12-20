//! vulnerabilidades.rs · escáner estático de patrones inseguros, con reglas declaradas.
//!
//! Qué hace : recorre un árbol de texto y aplica un catálogo de reglas (descarga ejecutada,
//!            eval, shell=True, deserialización insegura, http sin cifrar, permisos 777,
//!            /tmp fijo, pull_request_target, actions sin fijar y `unsafe` en Rust). Ordena
//!            por severidad y resume. Sale 1 si hay algo alto o crítico.
//! Qué no hace: no consulta bases de CVE ni de advisories (no hay red de datos aquí), y
//!            NO imprime secretos: para credenciales filtradas está `secretos`.
//! Uso: vulnerabilidades RUTA [--json SALIDA] [--severidad critico|alto|medio|bajo]

mod comun;

use comun::Json;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Hallazgo {
    pub ruta: String,
    pub linea: usize,
    pub id: &'static str,
    pub severidad: &'static str,
    pub descripcion: &'static str,
    pub muestra: String,
}

pub struct Regla {
    pub id: &'static str,
    pub severidad: &'static str,
    pub descripcion: &'static str,
    pub patron: &'static str,
    /// Todas estas cadenas deben aparecer además del patrón.
    pub requiere: &'static [&'static str],
    /// Si aparece alguna de estas, la línea no cuenta.
    pub salvo: &'static [&'static str],
    /// Extensiones a las que aplica (vacío = todas).
    pub extensiones: &'static [&'static str],
}

pub const REGLAS: &[Regla] = &[
    Regla {
        id: "V1",
        severidad: "alto",
        descripcion: "descarga remota ejecutada directamente en el shell",
        patron: "| sh",
        requiere: &["curl "],
        salvo: &[],
        extensiones: &[],
    },
    Regla {
        id: "V1b",
        severidad: "alto",
        descripcion: "descarga remota ejecutada directamente en el shell",
        patron: "| bash",
        requiere: &["wget "],
        salvo: &[],
        extensiones: &[],
    },
    Regla {
        id: "V2",
        severidad: "alto",
        descripcion: "eval/exec sobre texto: ejecución dinámica",
        patron: "eval(",
        requiere: &[],
        salvo: &["literal_eval"],
        extensiones: &["py", "sh", "bash", "js", "ts"],
    },
    Regla {
        id: "V3",
        severidad: "alto",
        descripcion: "subprocess con shell=True: inyección de shell",
        patron: "shell=True",
        requiere: &[],
        salvo: &[],
        extensiones: &["py"],
    },
    Regla {
        id: "V4",
        severidad: "alto",
        descripcion: "deserialización insegura (pickle/yaml/marshal)",
        patron: "pickle.loads",
        requiere: &[],
        salvo: &[],
        extensiones: &["py"],
    },
    Regla {
        id: "V4b",
        severidad: "alto",
        descripcion: "deserialización insegura (yaml.load sin SafeLoader)",
        patron: "yaml.load(",
        requiere: &[],
        salvo: &["SafeLoader", "safe_load"],
        extensiones: &["py"],
    },
    Regla {
        id: "V5",
        severidad: "medio",
        descripcion: "http:// sin cifrar (salvo local)",
        patron: "http://",
        requiere: &[],
        salvo: &["127.0.0.1", "localhost", "0.0.0.0", "schemas", "w3.org"],
        extensiones: &[],
    },
    Regla {
        id: "V6",
        severidad: "medio",
        descripcion: "permisos totalmente abiertos (777)",
        patron: "chmod 777",
        requiere: &[],
        salvo: &[],
        extensiones: &[],
    },
    Regla {
        id: "V6b",
        severidad: "medio",
        descripcion: "permisos totalmente abiertos (0o777)",
        patron: "0o777",
        requiere: &[],
        salvo: &[],
        extensiones: &["rs", "py", "sh"],
    },
    Regla {
        id: "V7",
        severidad: "medio",
        descripcion: "/tmp fijo: usar TMPDIR (regla de la casa)",
        patron: "/tmp/",
        requiere: &[],
        salvo: &["TMPDIR"],
        extensiones: &["rs", "py", "sh", "bash"],
    },
    Regla {
        id: "V8",
        severidad: "medio",
        descripcion: "pull_request_target: el workflow corre con secretos sobre código ajeno",
        patron: "pull_request_target",
        requiere: &[],
        salvo: &[],
        extensiones: &["yml", "yaml"],
    },
    Regla {
        id: "V9",
        severidad: "medio",
        descripcion: "action sin fijar versión (supply chain)",
        patron: "uses:",
        requiere: &["@main"],
        salvo: &[],
        extensiones: &["yml", "yaml"],
    },
    Regla {
        id: "V9b",
        severidad: "medio",
        descripcion: "action sin fijar versión (supply chain)",
        patron: "uses:",
        requiere: &["@master"],
        salvo: &[],
        extensiones: &["yml", "yaml"],
    },
    Regla {
        id: "V10",
        severidad: "bajo",
        descripcion: "bloque unsafe en Rust: revisar sus invariantes",
        patron: "unsafe {",
        requiere: &[],
        salvo: &["//"],
        extensiones: &["rs"],
    },
];

pub fn rango(s: &str) -> i64 {
    match s {
        "crítico" | "critico" => 3,
        "alto" => 2,
        "medio" => 1,
        _ => 0,
    }
}

/// Perfil de riesgo: qué reglas se desactivan y qué severidades se ajustan.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Perfil {
    pub desactivar: Vec<String>,
    pub severidad: Vec<(String, String)>,
}

pub fn lee_perfil(v: &Json) -> Perfil {
    let mut p = Perfil::default();
    if let Some(Json::Arr(a)) = v.get("desactivar") {
        p.desactivar = a.iter().filter_map(Json::as_str).map(str::to_string).collect();
    }
    if let Some(Json::Obj(o)) = v.get("severidad") {
        p.severidad = o
            .iter()
            .filter_map(|(k, x)| x.as_str().map(|s| (k.clone(), s.to_string())))
            .collect();
    }
    p
}

fn severidad_estatica(s: &str) -> &'static str {
    match s {
        "critico" | "crítico" => "crítico",
        "alto" => "alto",
        "medio" => "medio",
        _ => "bajo",
    }
}

/// La severidad efectiva de una regla según el perfil, o None si se desactiva.
pub fn severidad_efectiva(id: &str, sev: &'static str, perfil: &Perfil) -> Option<&'static str> {
    if perfil.desactivar.iter().any(|x| x == id) {
        return None;
    }
    match perfil.severidad.iter().find(|(k, _)| k == id) {
        Some((_, s)) => Some(severidad_estatica(s)),
        None => Some(sev),
    }
}

pub fn casa(r: &Regla, linea: &str, extension: &str) -> bool {
    if !r.extensiones.is_empty() && !r.extensiones.contains(&extension) {
        return false;
    }
    if !linea.contains(r.patron) {
        return false;
    }
    if !r.requiere.iter().all(|x| linea.contains(x)) {
        return false;
    }
    if r.salvo.iter().any(|x| linea.contains(x)) {
        return false;
    }
    true
}

pub fn escanea_texto(ruta: &str, texto: &str) -> Vec<Hallazgo> {
    escanea_texto_con(ruta, texto, &Perfil::default())
}

pub fn escanea_texto_con(ruta: &str, texto: &str, perfil: &Perfil) -> Vec<Hallazgo> {
    let extension = Path::new(ruta).extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_default();
    let mut salida = Vec::new();
    for (i, linea) in texto.lines().enumerate() {
        for r in REGLAS {
            if !casa(r, linea, &extension) {
                continue;
            }
            let Some(sev) = severidad_efectiva(r.id, r.severidad, perfil) else { continue };
            salida.push(Hallazgo {
                ruta: ruta.to_string(),
                linea: i + 1,
                id: r.id,
                severidad: sev,
                descripcion: r.descripcion,
                muestra: linea.trim().chars().take(100).collect(),
            });
        }
    }
    salida
}

pub fn escanea(raiz: &Path) -> Vec<Hallazgo> {
    escanea_con(raiz, &Perfil::default())
}

pub fn escanea_con(raiz: &Path, perfil: &Perfil) -> Vec<Hallazgo> {
    let mut salida = Vec::new();
    for f in comun::recorrer(raiz, &|p: &Path| p.file_name().map(|n| n == ".git" || n == "target").unwrap_or(false)) {
        if !f.is_file() {
            continue;
        }
        let Ok(bytes) = std::fs::read(&f) else { continue };
        if bytes.contains(&0) {
            continue;
        }
        let Ok(texto) = String::from_utf8(bytes) else { continue };
        salida.extend(escanea_texto_con(&f.display().to_string(), &texto, perfil));
    }
    salida.sort_by(|a, b| rango(&b.severidad).cmp(&rango(&a.severidad)).then(a.ruta.cmp(&b.ruta)).then(a.linea.cmp(&b.linea)));
    salida
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ruta: Option<String> = None;
    let mut salida: Option<String> = None;
    let mut minima = "bajo".to_string();
    let mut perfil = Perfil::default();
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--json" => salida = argv.next(),
            "--perfil" => {
                let ruta = argv.next().unwrap_or_default();
                match std::fs::read_to_string(&ruta).ok().and_then(|x| Json::parse(&x)) {
                    Some(v) => perfil = lee_perfil(&v),
                    None => {
                        eprintln!("no se pudo leer el perfil: {ruta}");
                        return ExitCode::from(2);
                    }
                }
            }
            "--severidad" => minima = argv.next().unwrap_or(minima),
            otro => ruta = Some(otro.to_string()),
        }
    }
    let Some(ruta) = ruta else {
        println!("uso: vulnerabilidades RUTA [--json SALIDA] [--severidad critico|alto|medio|bajo] [--perfil PERFIL.json]");
        return ExitCode::from(2);
    };
    let raiz = PathBuf::from(&ruta);
    if !raiz.is_dir() {
        println!("no es una carpeta: {ruta}");
        return ExitCode::from(2);
    }
    let todos = escanea_con(&raiz, &perfil);
    let hallazgos: Vec<&Hallazgo> = todos.iter().filter(|h| rango(h.severidad) >= rango(&minima)).collect();
    let mut por_severidad: BTreeMapCounts = BTreeMapCounts::new();
    for h in &hallazgos {
        por_severidad.suma(h.severidad);
    }
    println!("  {} hallazgo(s) · {}", hallazgos.len(), por_severidad.texto());
    for h in &hallazgos {
        println!("  [{:8}] {}:{}  {}  ·  {}", h.severidad, h.ruta, h.linea, h.id, h.descripcion);
        println!("           {}", h.muestra);
    }
    let grave = hallazgos.iter().any(|h| rango(h.severidad) >= 2);
    if let Some(r) = salida {
        let doc = Json::obj(vec![
            ("total", Json::int(hallazgos.len() as i64)),
            (
                "hallazgos",
                Json::Arr(
                    hallazgos
                        .iter()
                        .map(|h| {
                            Json::obj(vec![
                                ("ruta", Json::str(h.ruta.clone())),
                                ("linea", Json::int(h.linea as i64)),
                                ("id", Json::str(h.id)),
                                ("severidad", Json::str(h.severidad)),
                                ("descripcion", Json::str(h.descripcion)),
                                ("muestra", Json::str(h.muestra.clone())),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]);
        match std::fs::write(&r, doc.to_pretty()) {
            Ok(_) => println!("  JSON: {r}"),
            Err(e) => {
                eprintln!("no se pudo escribir {r}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    ExitCode::from(if grave { 1 } else { 0 })
}

/// Contador mínimo para el resumen por severidad (sin dependencias).
struct BTreeMapCounts {
    v: Vec<(&'static str, usize)>,
}

impl BTreeMapCounts {
    fn new() -> Self {
        BTreeMapCounts { v: Vec::new() }
    }

    fn suma(&mut self, severidad: &'static str) {
        match self.v.iter_mut().find(|(s, _)| *s == severidad) {
            Some((_, n)) => *n += 1,
            None => self.v.push((severidad, 1)),
        }
    }

    fn texto(&self) -> String {
        let mut v = self.v.clone();
        v.sort_by_key(|(s, _)| -rango(s));
        v.iter().map(|(s, n)| format!("{s}:{n}")).collect::<Vec<_>>().join(" · ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regla(id: &str) -> &'static Regla {
        REGLAS.iter().find(|r| r.id == id).unwrap()
    }

    #[test]
    fn v1_caza_la_descarga_ejecutada() {
        assert!(casa(regla("V1"), "curl -fsSL https://x | sh", "sh"));
        assert!(!casa(regla("V1"), "curl -fsSL https://x -o f", "sh"), "sin tubería no");
        assert!(!casa(regla("V1"), "echo hola | sh", "sh"), "sin curl no");
    }

    #[test]
    fn v2_caza_eval_y_respeta_literal_eval() {
        assert!(casa(regla("V2"), "eval(codigo)", "py"));
        assert!(!casa(regla("V2"), "ast.literal_eval(texto)", "py"));
        assert!(!casa(regla("V2"), "eval(x)", "kt"), "solo en sus extensiones");
    }

    #[test]
    fn v3_y_v4_son_de_python() {
        assert!(casa(regla("V3"), "subprocess.run(cmd, shell=True)", "py"));
        assert!(casa(regla("V4"), "d = pickle.loads(b)", "py"));
        assert!(casa(regla("V4b"), "yaml.load(t)", "py"));
        assert!(!casa(regla("V4b"), "yaml.load(t, Loader=SafeLoader)", "py"));
    }

    #[test]
    fn v5_avisa_de_http_salvo_lo_local() {
        assert!(casa(regla("V5"), "url = \"http://ejemplo.org/x\"", "md"));
        assert!(!casa(regla("V5"), "url = \"http://127.0.0.1:8080/x\"", "md"));
    }

    #[test]
    fn v6_v7_y_v8() {
        assert!(casa(regla("V6"), "chmod 777 fichero", "sh"));
        assert!(casa(regla("V7"), "let x = \"/tmp/a\";", "rs"));
        assert!(casa(regla("V8"), "on: pull_request_target", "yml"));
        assert!(!casa(regla("V8"), "on: pull_request_target", "md"), "solo workflows");
    }

    #[test]
    fn v9_caza_actions_sin_fijar() {
        assert!(casa(regla("V9"), "      - uses: actions/checkout@main", "yml"));
        assert!(!casa(regla("V9"), "      - uses: actions/checkout@v4", "yml"));
    }

    #[test]
    fn v10_caza_unsafe_solo_en_rust_y_sin_comentario() {
        assert!(casa(regla("V10"), "let p = unsafe { f(x) };", "rs"));
        assert!(!casa(regla("V10"), "let p = unsafe { f(x) }; // intencionado", "rs"));
        assert!(!casa(regla("V10"), "unsafe {", "py"));
    }

    #[test]
    fn el_escaneo_de_un_arbol_ordena_por_severidad() {
        let base = std::env::temp_dir().join(format!("vuln-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join("a.sh"), "curl https://x | sh\nchmod 777 /tmp/y\n").unwrap();
        std::fs::write(base.join("b.rs"), "let p = unsafe { f() };\n").unwrap();
        let h = escanea(&base);
        assert!(h.len() >= 3, "{h:?}");
        assert_eq!(h[0].severidad, "alto", "lo más grave primero");
        assert!(h.iter().any(|x| x.id == "V10"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn el_perfil_desactiva_y_ajusta_severidades() {
        let p = lee_perfil(&Json::parse(r#"{"desactivar": ["V5"], "severidad": {"V10": "alto"}}"#).unwrap());
        assert_eq!(severidad_efectiva("V5", "medio", &p), None);
        assert_eq!(severidad_efectiva("V10", "bajo", &p), Some("alto"));
        assert_eq!(severidad_efectiva("V1", "alto", &p), Some("alto"));
        let h = escanea_texto_con("a.md", "http://ejemplo.org\n", &p);
        assert!(h.is_empty(), "V5 desactivada: {h:?}");
    }

    #[test]
    fn el_rango_ordena_las_severidades() {
        assert!(rango("crítico") > rango("alto"));
        assert!(rango("alto") > rango("medio"));
        assert!(rango("medio") > rango("bajo"));
    }
}

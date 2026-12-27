//! validar_workflows.rs · el validador que caza lo que PyYAML no ve.
//!
//! Par Rust de `kit/validar_workflows.py` (misma salida y mismo código de salida
//! sobre el alcance declarado abajo).
//! Qué hace: valida `.github/workflows/*.y*ml` del repo dado — jobs con `uses:` y
//! `runs-on:` a la vez, `continue-on-error` junto a `uses:`, jobs sin `runs-on` ni
//! `uses:`, el efecto colateral de `continue-on-error` sobre otros llamadores de un
//! workflow local, y `test -n` sobre variables en los scripts.
//! Qué no hace: no es un parser YAML completo (std-only, sin PyYAML): solo recorre
//! el bloque `jobs:` en estilo bloque con indentación de espacios. El YAML de flujo
//! (`jobs: {a: {...}}`), las anclas, los tags, el multi-documento y los escalares
//! multilínea quedan fuera, y ahí el Python puede ver otra cosa. Detecta como
//! «YAML inválido» la tabulación en la indentación y las líneas rotas a nivel de
//! job o de clave dentro de `jobs:`; el mensaje de ese hallazgo es propio (PyYAML
//! da el suyo: difieren el texto, no la severidad, el fichero ni el código de
//! salida). Un documento vacío o que no es un mapa, y un `jobs:` que no es un
//! mapa, hacen tronar al Python (`AttributeError`); este par los trata como «sin
//! jobs». Sin PyYAML tampoco existe el exit 2 por dependencia ausente.
//! Uso: validar_workflows <ruta_al_repo> [--json]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// La docstring del Python, tal cual: sin argumentos se imprime esto y se sale 2.
const AYUDA: &str = r#"VALIDAR_WORKFLOWS · el validador que caza lo que PyYAML no ve.

Existe por un fallo propio del 2026-12-04: puse `continue-on-error` en un job que hacía
`uses: ./.github/workflows/macos-build.yml`. PyYAML lo parsea sin quejarse, `yaml.safe_load` da por bueno el
fichero, y aun así GitHub rechaza el workflow entero:

    POST /actions/workflows/nightly.yml/dispatches  ->  422
    Invalid Argument - failed to parse workflow:
      (Line: 197, Col: 5): Unexpected value 'uses',
      (Line: 190, Col: 5): Required property is missing: 'runs-on'

Ese merge dejó el nightly roto 20 minutos. Este script lo habría dicho en un segundo.

Uso:
    python3 validar_workflows.py <ruta_al_repo>          # valida .github/workflows/*.yml
    python3 validar_workflows.py <ruta> --json

Devuelve exit 1 si hay cualquier hallazgo de severidad ALTA (el workflow no compilaría en GitHub).
"#;

#[derive(Debug, Clone, PartialEq)]
pub struct Hallazgo {
    pub severidad: String,
    pub fichero: String,
    pub detalle: String,
}

#[derive(Debug, Clone, Default)]
pub struct Job {
    pub nombre: String,
    pub es_dict: bool,
    pub uses: Option<String>,
    pub uses_fuerte: bool,
    pub runs_on_fuerte: bool,
    pub coe: bool,
}

fn es_nulo(s: &str) -> bool {
    matches!(s, "" | "~" | "null" | "Null" | "NULL")
}

/// `Path(uses).name` del Python: último componente, sin la barra final.
pub fn nombre_ruta(ruta: &str) -> String {
    let t = ruta.trim_end_matches('/');
    match t.rsplit('/').next() {
        Some(n) => n.to_string(),
        None => String::new(),
    }
}

/// Cómo muestra Python `repo / ".github" / "workflows"`: sin `./` inicial,
/// sin barras duplicadas ni finales, y los `..` intactos.
pub fn ruta_workflows(repo: &str) -> String {
    let absoluto = repo.starts_with('/');
    let mut partes: Vec<&str> = Vec::new();
    for p in repo.split('/') {
        if p.is_empty() || p == "." {
            continue;
        }
        partes.push(p);
    }
    let mut s = String::new();
    if absoluto {
        s.push('/');
    }
    s.push_str(&partes.join("/"));
    if !s.is_empty() && !s.ends_with('/') {
        s.push('/');
    }
    s.push_str(".github/workflows");
    s
}

/// El glob `*.y*ml` de Python sobre el nombre del fichero.
pub fn es_workflow(nombre: &str) -> bool {
    if !nombre.ends_with("ml") {
        return false;
    }
    match nombre.find(".y") {
        Some(i) => i + 2 <= nombre.len() - 2,
        None => false,
    }
}

/// El regex `test -n\s+"\$[A-Z_]+"` del Python, buscado en la línea.
pub fn tiene_test_n(linea: &str) -> bool {
    let b = linea.as_bytes();
    let patron = b"test -n";
    if b.len() < patron.len() {
        return false;
    }
    let mut i = 0;
    while i + patron.len() <= b.len() {
        if &b[i..i + patron.len()] == patron {
            let mut j = i + patron.len();
            let mut espacios = 0;
            while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
                j += 1;
                espacios += 1;
            }
            if espacios > 0 && j + 1 < b.len() && b[j] == b'"' && b[j + 1] == b'$' {
                let mut k = j + 2;
                let mut vars = 0;
                while k < b.len() && (b[k].is_ascii_uppercase() || b[k] == b'_') {
                    k += 1;
                    vars += 1;
                }
                if vars > 0 && k < b.len() && b[k] == b'"' {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

/// Parte una línea `clave: resto` (clave simple o entrecomillada). Devuelve
/// (clave ya sin comillas, resto tras los dos puntos, con espacios iniciales fuera).
fn parte_clave(contenido: &str) -> Option<(String, String)> {
    let b = contenido.as_bytes();
    if b.is_empty() {
        return None;
    }
    if b[0] == b'"' || b[0] == b'\'' {
        let comilla = b[0] as char;
        let mut clave = String::new();
        let mut i = 1;
        let mut cerrada = false;
        while i < b.len() {
            let c = b[i] as char;
            if comilla == '"' && c == '\\' && i + 1 < b.len() {
                let sig = b[i + 1] as char;
                clave.push(match sig {
                    'n' => '\n',
                    't' => '\t',
                    otro => otro,
                });
                i += 2;
                continue;
            }
            if c == comilla {
                if comilla == '\'' && i + 1 < b.len() && b[i + 1] == b'\'' {
                    clave.push('\'');
                    i += 2;
                    continue;
                }
                cerrada = true;
                break;
            }
            // Avanza por caracteres, no por bytes: el índice solo se usa para cortar en ASCII.
            let trozo = &contenido[i..];
            let ch = trozo.chars().next()?;
            clave.push(ch);
            i += ch.len_utf8();
        }
        if !cerrada {
            return None;
        }
        let resto = contenido[i + 1..].trim_start();
        if let Some(r) = resto.strip_prefix(':') {
            if r.is_empty() || r.starts_with(' ') {
                return Some((clave, r.trim_start().to_string()));
            }
        }
        return None;
    }
    let mut i = 0;
    while i < b.len() {
        if b[i] == b':' && (i + 1 == b.len() || b[i + 1] == b' ') {
            let clave = contenido[..i].trim().to_string();
            if clave.is_empty() || clave.contains(" #") || clave.starts_with('-') {
                return None;
            }
            return Some((clave, contenido[i + 1..].trim_start().to_string()));
        }
        i += 1;
    }
    None
}

/// El valor escalar de una línea `clave: resto`: cadena si es escalar simple o
/// entrecomillado; `None` si está vacío o es nulo; marca si era flujo (no cadena).
fn valor_escalar(resto: &str) -> (Option<String>, bool) {
    let t = resto.trim();
    if t.is_empty() || es_nulo(t) {
        return (None, false);
    }
    if t.starts_with('[') || t.starts_with('{') {
        return (None, true);
    }
    if let Some(r) = t.strip_prefix('"') {
        let mut s = String::new();
        let mut chars = r.chars();
        let mut previo_barra = false;
        for c in chars.by_ref() {
            if previo_barra {
                s.push(match c {
                    'n' => '\n',
                    't' => '\t',
                    otro => otro,
                });
                previo_barra = false;
            } else if c == '\\' {
                previo_barra = true;
            } else if c == '"' {
                break;
            } else {
                s.push(c);
            }
        }
        if es_nulo(&s) {
            return (None, false);
        }
        return (Some(s), false);
    }
    if let Some(r) = t.strip_prefix('\'') {
        let mut s = String::new();
        let mut chars = r.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\'' {
                if chars.peek() == Some(&'\'') {
                    chars.next();
                    s.push('\'');
                } else {
                    break;
                }
            } else {
                s.push(c);
            }
        }
        if es_nulo(&s) {
            return (None, false);
        }
        return (Some(s), false);
    }
    // Plano: hasta el comentario (` #`) si lo hay.
    let plano = match t.find(" #") {
        Some(i) => t[..i].trim_end(),
        None => t,
    };
    if es_nulo(plano) {
        (None, false)
    } else {
        (Some(plano.to_string()), false)
    }
}

/// `true` si la siguiente línea con contenido está más indentada que `nivel`
/// (el valor de la clave viene en bloque: lista o mapa).
fn hay_bloque(lineas: &[&str], desde: usize, nivel: usize) -> bool {
    for l in &lineas[desde..] {
        let t = l.trim_end();
        if t.trim().is_empty() {
            continue;
        }
        let ind = t.len() - t.trim_start_matches(' ').len();
        return ind > nivel;
    }
    false
}

fn registrar_clave(job: &mut Job, clave: &str, resto: &str, lineas: &[&str], idx: usize, nivel: usize) {
    job.es_dict = true;
    let (valor, es_flujo) = valor_escalar(resto);
    let fuerte = match &valor {
        Some(v) => !v.is_empty(),
        None => es_flujo || resto.trim().is_empty() && hay_bloque(lineas, idx + 1, nivel),
    };
    match clave {
        "uses" => {
            job.uses = valor;
            job.uses_fuerte = fuerte;
        }
        "runs-on" => job.runs_on_fuerte = fuerte,
        "continue-on-error" => job.coe = true,
        _ => {}
    }
}

/// Extrae los jobs del bloque `jobs:` en estilo bloque. `Err(mensaje)` si hay
/// tabulación en la indentación o una línea rota a nivel de job/clave.
pub fn parse_jobs(texto: &str) -> Result<Vec<Job>, String> {
    let lineas: Vec<&str> = texto.lines().collect();
    let mut jobs: Vec<Job> = Vec::new();
    let mut en_jobs = false;
    let mut terminado = false;
    let mut indent_jobs = 0usize;
    let mut indent_top: Option<usize> = None;
    let mut indent_job: Option<usize> = None;
    let mut indent_clave: Option<usize> = None;

    for (n, linea) in lineas.iter().enumerate() {
        let num = n + 1;
        let sin_resto = linea.trim_end_matches(['\r', ' ']);
        // Tabulación antes del contenido: PyYAML lo rechaza.
        let prefijo = &sin_resto[..sin_resto.len() - sin_resto.trim_start_matches([' ', '\t']).len()];
        if prefijo.contains('\t') && !sin_resto.trim().is_empty() {
            return Err(format!("tabulación en la indentación (línea {num})"));
        }
        let indent = sin_resto.len() - sin_resto.trim_start_matches(' ').len();
        let contenido = &sin_resto[indent..];
        if contenido.is_empty() || contenido.starts_with('#') {
            continue;
        }
        if contenido == "---" || contenido == "..." {
            continue;
        }
        if terminado {
            break;
        }
        if !en_jobs {
            if indent_top.is_none() {
                if let Some((c, _)) = parte_clave(contenido) {
                    let _ = c;
                    indent_top = Some(indent);
                } else {
                    continue;
                }
            }
            if indent == indent_top.unwrap() {
                if let Some((clave, resto)) = parte_clave(contenido) {
                    if clave == "jobs" {
                        if resto.trim().is_empty() {
                            en_jobs = true;
                            indent_jobs = indent;
                        } else {
                            // `jobs:` con valor en la misma línea (flujo o escalar):
                            // fuera del alcance declarado; se trata como sin jobs.
                            terminado = true;
                        }
                    }
                }
            }
            continue;
        }
        // Dentro de `jobs:`.
        if indent <= indent_jobs {
            break;
        }
        if indent_job.is_none() {
            if contenido.starts_with("- ") || contenido == "-" {
                // `jobs:` es una secuencia, no un mapa: el Python truena; aquí, sin jobs.
                return Ok(Vec::new());
            }
            indent_job = Some(indent);
        }
        let ij = indent_job.unwrap();
        if indent == ij {
            match parte_clave(contenido) {
                Some((nombre, resto)) => {
                    let es_dict = resto.trim().is_empty();
                    // Duplicados: como en un dict de Python, manda el último
                    // valor pero se queda la primera posición.
                    if let Some(pos) = jobs.iter().position(|j| j.nombre == nombre) {
                        jobs[pos] = Job {
                            nombre,
                            es_dict,
                            ..Default::default()
                        };
                    } else {
                        jobs.push(Job {
                            nombre,
                            es_dict,
                            ..Default::default()
                        });
                    }
                    indent_clave = None;
                }
                None => {
                    return Err(format!("línea sin clave en el bloque jobs (línea {num})"));
                }
            }
            continue;
        }
        // Más indentado que el job: candidato a clave directa (o contenido anidado).
        let actual = jobs.last_mut();
        let Some(job) = actual else { continue };
        if !job.es_dict && indent_clave.is_none() {
            // Valor del job en bloque que no es un mapa (secuencia o escalar): ignorar.
            continue;
        }
        match indent_clave {
            None => {
                if contenido.starts_with("- ") || contenido == "-" {
                    continue;
                }
                match parte_clave(contenido) {
                    Some((clave, resto)) => {
                        indent_clave = Some(indent);
                        let mut job = jobs.pop().unwrap();
                        registrar_clave(&mut job, &clave, &resto, &lineas, n, indent);
                        jobs.push(job);
                    }
                    None => {
                        // Línea de un valor escalar multilínea: no es un job-mapa.
                        job.es_dict = false;
                    }
                }
            }
            Some(ik) if indent == ik => {
                if contenido.starts_with("- ") || contenido == "-" {
                    continue;
                }
                match parte_clave(contenido) {
                    Some((clave, resto)) => {
                        let mut job = jobs.pop().unwrap();
                        registrar_clave(&mut job, &clave, &resto, &lineas, n, indent);
                        jobs.push(job);
                    }
                    None => {
                        return Err(format!("línea sin clave en el bloque jobs (línea {num})"));
                    }
                }
            }
            _ => {
                // Contenido anidado (with:, steps:, bloques |, listas…): ignorar.
                continue;
            }
        }
    }
    Ok(jobs)
}

fn cargar(ruta: &Path) -> (String, Option<Vec<Job>>, Option<String>) {
    match std::fs::read_to_string(ruta) {
        Ok(texto) => match parse_jobs(&texto) {
            Ok(jobs) => (texto, Some(jobs), None),
            Err(e) => (texto, None, Some(e)),
        },
        Err(e) => (String::new(), None, Some(format!("{e}"))),
    }
}

pub fn validar(repo: &Path) -> Vec<Hallazgo> {
    let mut hallazgos: Vec<Hallazgo> = Vec::new();
    let workflows = repo.join(".github").join("workflows");
    if !workflows.is_dir() {
        hallazgos.push(Hallazgo {
            severidad: "ALTA".to_string(),
            fichero: ruta_workflows(&repo.to_string_lossy()),
            detalle: "no existe .github/workflows".to_string(),
        });
        return hallazgos;
    }
    let mut ficheros: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&workflows) {
        for e in rd.flatten() {
            let nombre = e.file_name().to_string_lossy().to_string();
            if es_workflow(&nombre) {
                ficheros.push(e.path());
            }
        }
    }
    ficheros.sort_by(|a, b| {
        a.file_name()
            .unwrap_or_default()
            .cmp(&b.file_name().unwrap_or_default())
    });
    let nombre_fichero = |p: &Path| p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();

    // 1ª pasada: qué workflows locales son llamados desde otros.
    let mut llamadores: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for wf in &ficheros {
        let (_, jobs, _) = cargar(wf);
        let Some(jobs) = jobs else { continue };
        for job in &jobs {
            if job.es_dict {
                if let Some(uses) = &job.uses {
                    if uses.starts_with("./") {
                        llamadores
                            .entry(nombre_ruta(uses))
                            .or_default()
                            .push(format!("{}:{}", nombre_fichero(wf), job.nombre));
                    }
                }
            }
        }
    }

    for wf in &ficheros {
        let (texto, jobs, error) = cargar(wf);
        let nombre = nombre_fichero(wf);
        if let Some(error) = error {
            hallazgos.push(Hallazgo {
                severidad: "ALTA".to_string(),
                fichero: nombre.clone(),
                detalle: format!("YAML inválido: {error}"),
            });
            continue;
        }
        for (n, linea) in texto.lines().enumerate() {
            if tiene_test_n(linea) {
                hallazgos.push(Hallazgo {
                    severidad: "MEDIA".to_string(),
                    fichero: format!("{nombre}:{}", n + 1),
                    detalle: "test -n sobre una variable (¿secreto?). Falla en duro si no existe; \
                              usar `if [ -z ... ]; then ::warning; exit 0`."
                        .to_string(),
                });
            }
        }
        let Some(jobs) = jobs else { continue };
        for job in &jobs {
            if !job.es_dict {
                continue;
            }
            let ref_job = format!("{nombre}:{}", job.nombre);
            if job.uses_fuerte && job.runs_on_fuerte {
                hallazgos.push(Hallazgo {
                    severidad: "ALTA".to_string(),
                    fichero: ref_job.clone(),
                    detalle: "job con `uses:` y `runs-on`: GitHub lo rechaza (422)".to_string(),
                });
            }
            if job.uses_fuerte && job.coe {
                hallazgos.push(Hallazgo {
                    severidad: "ALTA".to_string(),
                    fichero: ref_job.clone(),
                    detalle: "`continue-on-error` junto a `uses:`: 422, «missing runs-on»".to_string(),
                });
            }
            if !job.uses_fuerte && !job.runs_on_fuerte {
                hallazgos.push(Hallazgo {
                    severidad: "ALTA".to_string(),
                    fichero: ref_job.clone(),
                    detalle: "job sin `runs-on` ni `uses`".to_string(),
                });
            }
            if let Some(uses) = &job.uses {
                if uses.starts_with("./") {
                    let destino = nombre_ruta(uses);
                    let prefijo = format!("{nombre}:");
                    let otros: Vec<&String> = llamadores
                        .get(&destino)
                        .map(|v| v.iter().filter(|x| !x.starts_with(&prefijo)).collect())
                        .unwrap_or_default();
                    if !otros.is_empty() && job.coe {
                        let lista: Vec<&str> = otros.iter().map(|s| s.as_str()).collect();
                        hallazgos.push(Hallazgo {
                            severidad: "MEDIA".to_string(),
                            fichero: ref_job.clone(),
                            detalle: format!(
                                "{destino} también lo llama {}: poner continue-on-error en el hijo relaja también esos usos",
                                lista.join(", ")
                            ),
                        });
                    }
                }
            }
        }
    }
    hallazgos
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
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// `json.dumps(hallazgos, indent=2, ensure_ascii=False)` del Python.
pub fn a_json(hallazgos: &[Hallazgo]) -> String {
    if hallazgos.is_empty() {
        return "[]".to_string();
    }
    let mut s = String::from("[");
    for (i, h) in hallazgos.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "\n  {{\n    \"severidad\": \"{}\",\n    \"fichero\": \"{}\",\n    \"detalle\": \"{}\"\n  }}",
            escape_json(&h.severidad),
            escape_json(&h.fichero),
            escape_json(&h.detalle)
        ));
    }
    s.push_str("\n]");
    s
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().to_string())
        .collect();
    if args.is_empty() {
        print!("{AYUDA}");
        println!();
        return ExitCode::from(2);
    }
    let repo = PathBuf::from(&args[0]);
    let hallazgos = validar(&repo);
    if args.iter().any(|a| a == "--json") {
        println!("{}", a_json(&hallazgos));
    } else {
        if hallazgos.is_empty() {
            println!("  VEREDICTO: ningún hallazgo. Los workflows se pueden despachar.");
        }
        for h in &hallazgos {
            println!("  [{:<5}] {}: {}", h.severidad, h.fichero, h.detalle);
        }
    }
    ExitCode::from(if hallazgos.iter().any(|h| h.severidad == "ALTA") {
        1
    } else {
        0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_glob_es_el_de_python() {
        assert!(es_workflow("pruebas.yml"));
        assert!(es_workflow("nocturno.yaml"));
        assert!(es_workflow("raro.y-ml"));
        assert!(!es_workflow("notas.md"));
        assert!(!es_workflow("ml"));
    }

    #[test]
    fn la_ruta_se_muestra_como_en_python() {
        assert_eq!(ruta_workflows("."), ".github/workflows");
        assert_eq!(ruta_workflows("./"), ".github/workflows");
        assert_eq!(ruta_workflows("repo/"), "repo/.github/workflows");
        assert_eq!(ruta_workflows("/abs/path"), "/abs/path/.github/workflows");
        assert_eq!(ruta_workflows("a/./b"), "a/b/.github/workflows");
    }

    #[test]
    fn el_test_n_sigue_el_regex() {
        assert!(tiene_test_n("if test -n \"$TOKEN\"; then"));
        assert!(tiene_test_n("test -n\t\"$TOKEN\""));
        // Con llaves (`${TOKEN}`) el regex tampoco casa: `{` no es [A-Z_].
        assert!(!tiene_test_n("test -n \"${TOKEN}\""));
        assert!(!tiene_test_n("test -n \"$token\""));
        assert!(!tiene_test_n("test -n $TOKEN"));
        assert!(!tiene_test_n("test  -n \"$TOKEN\""));
        assert!(!tiene_test_n("test -z \"$TOKEN\""));
    }

    #[test]
    fn parsea_los_jobs_en_bloque() {
        let texto = "name: x\non: [push]\njobs:\n  llama:\n    uses: ./.github/workflows/reutilizable.yml\n    continue-on-error: false\n  corre:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hola\n";
        let jobs = parse_jobs(texto).unwrap();
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0].uses.as_deref(), Some("./.github/workflows/reutilizable.yml"));
        assert!(jobs[0].coe);
        assert!(jobs[1].runs_on_fuerte);
        assert!(!jobs[1].uses_fuerte);
    }

    #[test]
    fn la_tabulacion_es_yaml_invalido() {
        assert!(parse_jobs("jobs:\n\tpruebas:\n").is_err());
    }

    #[test]
    fn el_json_iguala_a_dumps() {
        assert_eq!(a_json(&[]), "[]");
        let h = vec![Hallazgo {
            severidad: "ALTA".to_string(),
            fichero: "a.yml:x".to_string(),
            detalle: "con \"comillas\" y á".to_string(),
        }];
        let esperado = "[\n  {\n    \"severidad\": \"ALTA\",\n    \"fichero\": \"a.yml:x\",\n    \"detalle\": \"con \\\"comillas\\\" y á\"\n  }\n]";
        assert_eq!(a_json(&h), esperado);
    }

    #[test]
    fn el_arbol_roto_da_los_hallazgos_del_incidente() {
        let base = std::env::temp_dir().join(format!("validar-wf-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let dir = base.join(".github/workflows");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("reutilizable.yml"),
            "name: r\non: [push]\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - run: test -n \"$TOKEN\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("nocturno.yml"),
            "name: n\non: [push]\njobs:\n  llama:\n    uses: ./.github/workflows/reutilizable.yml\n    continue-on-error: true\n  huerfano:\n    name: sin nada\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("otro.yml"),
            "name: o\non: [push]\njobs:\n  llama:\n    uses: ./.github/workflows/reutilizable.yml\n",
        )
        .unwrap();
        let hs = validar(&base);
        let resumen: Vec<(&str, &str)> = hs.iter().map(|h| (h.severidad.as_str(), h.fichero.as_str())).collect();
        assert_eq!(
            resumen,
            vec![
                ("ALTA", "nocturno.yml:llama"),
                ("MEDIA", "nocturno.yml:llama"),
                ("ALTA", "nocturno.yml:huerfano"),
                ("MEDIA", "reutilizable.yml:7"),
            ]
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn sin_workflows_hay_un_alta() {
        let base = std::env::temp_dir().join(format!("validar-wf-vacio-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let hs = validar(&base);
        assert_eq!(hs.len(), 1);
        assert_eq!(hs[0].severidad, "ALTA");
        assert!(hs[0].fichero.ends_with(".github/workflows"));
        assert_eq!(hs[0].detalle, "no existe .github/workflows");
        let _ = std::fs::remove_dir_all(&base);
    }
}

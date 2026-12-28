//! idiosincrasia.rs — en qué idioma está un repositorio, medido y no supuesto.
//!
//! Par Rust de `kit/idiosincrasia.py`: mide por separado escaparate (README),
//! trabajo (CONTRIBUTING, mensajes de commit fuera de convención y plantillas
//! de issue) y docs, contando palabras funcionales por idioma (nunca
//! vocabulario técnico, que es igual en los tres).
//! Desviaciones declaradas frente al Python:
//! - En remoto, el token se lee del almacén local de la casa; el original
//!   importa `tokens` desde el kit, donde ya no vive. Sin token, la API
//!   responde 401 y cada fichero vale como ausente (el original tronaría).
//! - Un grupo sin ningún fichero legible da idioma `?` en vez de tronar con
//!   el `ValueError` de `max()` sobre un contador vacío; `--remoto` o `--json`
//!   sin repo imprimen la ayuda y salen 2 en vez de `IndexError`.
//! - El base64 de los contenidos remotos se decodifica ignorando espacios;
//!   un contenido inválido vale como ausente (el Python tronaría).
//! Uso:
//!     idiosincrasia <ruta_del_repo> [--json]
//!     idiosincrasia --remoto owner/repo [--json]

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::OnceLock;
use taller_cargo::comun::Json;

const AYUDA: &str = r#"idiosincrasia.py — en qué idioma está un repositorio, medido y no supuesto.

Motivo de existir (G31): el idioma de los issues, de los parches y de los mensajes de commit es el
**del repositorio**, no el mío ni el del usuario. Y «el del repositorio» no es una impresión: se mide
por artefactos, porque un repo puede tener el escaparate en un idioma y el trabajo en otro.

Contradecir esto cuesta credibilidad en el primer comentario, y no se arregla después.

Uso:
    python3 idiosincrasia.py <ruta_del_repo> [--json]
    python3 idiosincrasia.py --remoto owner/repo [--json]

Mide, por separado:
    escaparate  -> README.md
    trabajo     -> CONTRIBUTING.md, mensajes de commit (últimos 30), plantillas de issue
    docs        -> CHANGELOG.md, PRIVACY.md, SECURITY.md, docs/
"#;

const PATRONES: [(&str, &str); 4] = [
    ("ES", r"\b(el|los|las|que|para|con|una|del|más|también|aplicación|puedes|desde|esto)\b"),
    ("EN", r"\b(the|and|with|your|from|this|you|that|for|not|are|was)\b"),
    ("PT", r"\b(não|você|com|como|para|também|são|aplicativo|isso|uma|dos|das)\b"),
    ("ZH", r"[\u{4e00}-\u{9fff}]"),
];

fn regexes() -> &'static Vec<(&'static str, regex::Regex)> {
    static RE: OnceLock<Vec<(&'static str, regex::Regex)>> = OnceLock::new();
    RE.get_or_init(|| {
        PATRONES
            .iter()
            .map(|(idioma, patron)| {
                let re = regex::RegexBuilder::new(patron)
                    .case_insensitive(true)
                    .build()
                    .expect("patrón de marcador válido");
                (*idioma, re)
            })
            .collect()
    })
}

/// Los cuatro contadores, siempre en el orden ES/EN/PT/ZH.
pub fn contar(texto: &str) -> Vec<(String, i64)> {
    let t = texto.to_lowercase();
    regexes()
        .iter()
        .map(|(idioma, re)| {
            let n = re.find_iter(&t).count() as i64;
            let v = if *idioma == "ZH" { n / 3 } else { n };
            (idioma.to_string(), v)
        })
        .collect()
}

pub fn dominante(c: &[(String, i64)]) -> String {
    if c.iter().map(|(_, v)| *v).sum::<i64>() == 0 {
        return "?".to_string();
    }
    let mut mejor: Option<&(String, i64)> = None;
    for par in c {
        if mejor.map(|m| par.1 > m.1).unwrap_or(true) {
            mejor = Some(par);
        }
    }
    mejor.map(|(k, _)| k.clone()).unwrap_or_else(|| "?".to_string())
}

fn actualizar(total: &mut Vec<(String, i64)>, c: &[(String, i64)]) {
    for (k, v) in c {
        if let Some(pos) = total.iter().position(|(ek, _)| ek == k) {
            total[pos].1 += *v;
        } else {
            total.push((k.clone(), *v));
        }
    }
}

pub fn leer(p: &Path) -> String {
    match std::fs::read(p) {
        Ok(b) => String::from_utf8_lossy(&b).to_string(),
        Err(_) => String::new(),
    }
}

/// `^[a-z]+(\([^)]*\))?!?:` a mano: prefijo convencional sin idioma que contar.
pub fn es_convencional(linea: &str) -> bool {
    let bytes = linea.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_lowercase() {
        i += 1;
    }
    if i == 0 {
        return false;
    }
    if i < bytes.len() && bytes[i] == b'(' {
        match bytes[i..].iter().position(|b| *b == b')') {
            Some(rel) => i += rel + 1,
            None => return false,
        }
    }
    if i < bytes.len() && bytes[i] == b'!' {
        i += 1;
    }
    i < bytes.len() && bytes[i] == b':'
}

pub fn commits(repo: &Path, n: u32) -> (String, Vec<(String, i64)>) {
    let salida = ejecutar_git_log(repo, n);
    let lineas: Vec<&str> = salida.lines().collect();
    let con_texto: Vec<&str> = lineas.iter().filter(|l| !l.trim().is_empty()).cloned().collect();
    let libres: Vec<&str> = con_texto
        .iter()
        .filter(|l| !es_convencional(l))
        .cloned()
        .collect();
    let mut c: Vec<(String, i64)> = Vec::new();
    for linea in &libres {
        let dom = dominante(&contar(linea));
        if let Some(pos) = c.iter().position(|(k, _)| *k == dom) {
            c[pos].1 += 1;
        } else {
            c.push((dom, 1));
        }
    }
    (
        format!(
            "{}/{} mensajes fuera de convención",
            libres.len(),
            con_texto.len()
        ),
        c,
    )
}

fn ejecutar_git_log(repo: &Path, n: u32) -> String {
    let mut hijo = match std::process::Command::new("git")
        .args([
            "-C",
            &repo.to_string_lossy(),
            "log",
            &format!("-{n}"),
            "--format=%s",
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(h) => h,
        Err(_) => return String::new(),
    };
    let mut so = hijo.stdout.take();
    use std::io::Read;
    let th = std::thread::spawn(move || {
        let mut b = Vec::new();
        if let Some(s) = so.as_mut() {
            let _ = s.read_to_end(&mut b);
        }
        b
    });
    let inicio = std::time::Instant::now();
    loop {
        match hijo.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if inicio.elapsed() > std::time::Duration::from_secs(60) {
                    let _ = hijo.kill();
                    let _ = hijo.wait();
                    return String::new();
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(_) => return String::new(),
        }
    }
    String::from_utf8_lossy(&th.join().unwrap_or_default()).to_string()
}

fn marcas_json(c: &[(String, i64)]) -> Json {
    Json::Obj(
        c.iter()
            .map(|(k, v)| (k.clone(), Json::int(*v)))
            .collect(),
    )
}

fn grupo_json(
    totales: Vec<(String, i64)>,
    detalle: Vec<Json>,
) -> Json {
    Json::Obj(vec![
        ("idioma".to_string(), Json::str(dominante(&totales))),
        ("detalle".to_string(), Json::Arr(detalle)),
    ])
}

pub fn medir_local(repo: &Path, repo_txt: &str) -> Json {
    let mut pares: Vec<(String, Json)> =
        vec![("repo".to_string(), Json::str(repo_txt.to_string()))];
    for (etiqueta, ficheros) in [
        ("escaparate", vec!["README.md"]),
        ("trabajo", vec!["CONTRIBUTING.md"]),
        (
            "docs",
            vec!["CHANGELOG.md", "PRIVACY.md", "SECURITY.md", "docs/README.md"],
        ),
    ] {
        let mut total: Vec<(String, i64)> = Vec::new();
        let mut detalle: Vec<Json> = Vec::new();
        for f in ficheros {
            let t = leer(&repo.join(f));
            if t.is_empty() {
                continue;
            }
            let c = contar(&t);
            detalle.push(Json::obj(vec![
                ("fichero", Json::str(f.to_string())),
                ("marcas", marcas_json(&c)),
                ("idioma", Json::str(dominante(&c))),
            ]));
            actualizar(&mut total, &c);
        }
        pares.push((etiqueta.to_string(), grupo_json(total, detalle)));
    }
    let dir_plantillas = repo.join(".github/ISSUE_TEMPLATE");
    let mut plantillas: Vec<Json> = Vec::new();
    let mut rutas: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir_plantillas) {
        for e in rd.flatten() {
            if e.path().is_file() {
                rutas.push(e.path());
            }
        }
    }
    rutas.sort();
    for p in rutas {
        let nombre = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let rel = format!(".github/ISSUE_TEMPLATE/{nombre}");
        let c = contar(&leer(&p));
        plantillas.push(Json::obj(vec![
            ("fichero", Json::str(rel)),
            ("idioma", Json::str(dominante(&c))),
        ]));
    }
    pares.push(("plantillas".to_string(), Json::Arr(plantillas)));
    let (muestra, idiomas) = commits(repo, 30);
    pares.push((
        "commits".to_string(),
        Json::Obj(vec![
            ("muestra".to_string(), Json::str(muestra)),
            ("idiomas".to_string(), marcas_json(&idiomas)),
        ]),
    ));
    Json::Obj(pares)
}

pub fn decodificar_base64(texto: &str) -> Vec<u8> {
    fn valor(b: u8) -> Option<u32> {
        match b {
            b'A'..=b'Z' => Some((b - b'A') as u32),
            b'a'..=b'z' => Some((b - b'a' + 26) as u32),
            b'0'..=b'9' => Some((b - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut out = Vec::new();
    let mut acumulador: u32 = 0;
    let mut bits = 0u32;
    for b in texto.bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'=' {
            break;
        }
        let Some(v) = valor(b) else { return Vec::new() };
        acumulador = (acumulador << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acumulador >> bits) as u8);
        }
    }
    out
}

pub fn medir_remoto<F: Fn(&str) -> String>(repo: &str, crudo: &F) -> Json {
    let mut pares: Vec<(String, Json)> =
        vec![("repo".to_string(), Json::str(repo.to_string()))];
    for (etiqueta, ficheros) in [
        ("escaparate", vec!["README.md"]),
        ("trabajo", vec!["CONTRIBUTING.md"]),
        ("docs", vec!["CHANGELOG.md", "PRIVACY.md", "SECURITY.md"]),
    ] {
        let mut total: Vec<(String, i64)> = Vec::new();
        let mut detalle: Vec<Json> = Vec::new();
        for f in ficheros {
            let t = crudo(f);
            if t.is_empty() {
                continue;
            }
            let c = contar(&t);
            detalle.push(Json::obj(vec![
                ("fichero", Json::str(f.to_string())),
                ("marcas", marcas_json(&c)),
                ("idioma", Json::str(dominante(&c))),
            ]));
            actualizar(&mut total, &c);
        }
        pares.push((etiqueta.to_string(), grupo_json(total, detalle)));
    }
    Json::Obj(pares)
}

fn dict_repr(contador: &[(String, i64)]) -> String {
    let partes: Vec<String> = contador
        .iter()
        .map(|(k, v)| format!("'{k}': {v}"))
        .collect();
    format!("{{{}}}", partes.join(", "))
}

pub fn lineas_imprimir(res: &Json) -> Vec<String> {
    let mut lineas: Vec<String> = vec![format!(
        "repo: {}",
        match res.get("repo") {
            Some(Json::Str(s)) => s.clone(),
            Some(otro) => taller_cargo::censo::display_py(otro),
            None => "None".to_string(),
        }
    )];
    for clave in ["escaparate", "trabajo", "docs"] {
        let Some(grupo) = res.get(clave) else { continue };
        let idioma = match grupo.get("idioma") {
            Some(Json::Str(s)) => s.clone(),
            Some(otro) => taller_cargo::censo::display_py(otro),
            None => "None".to_string(),
        };
        lineas.push(format!("  {:<11} → {}", clave, idioma));
        if let Some(Json::Arr(detalle)) = grupo.get("detalle") {
            for x in detalle {
                let marcas_txt = match x.get("marcas") {
                    Some(Json::Obj(pares)) => pares
                        .iter()
                        .filter(|(_, v)| matches!(v, Json::Num(n) if n.parse::<i64>().map(|n| n != 0).unwrap_or(false)))
                        .map(|(k, v)| format!("{k}={}", taller_cargo::censo::display_py(v)))
                        .collect::<Vec<_>>()
                        .join(" "),
                    _ => String::new(),
                };
                let fichero = match x.get("fichero") {
                    Some(Json::Str(s)) => s.clone(),
                    Some(otro) => taller_cargo::censo::display_py(otro),
                    None => "None".to_string(),
                };
                let idioma_x = match x.get("idioma") {
                    Some(Json::Str(s)) => s.clone(),
                    Some(otro) => taller_cargo::censo::display_py(otro),
                    None => "None".to_string(),
                };
                lineas.push(format!("      {:<16} {:<3} ({})", fichero, idioma_x, marcas_txt));
            }
        }
    }
    if let Some(Json::Arr(plantillas)) = res.get("plantillas") {
        for x in plantillas {
            let fichero = match x.get("fichero") {
                Some(Json::Str(s)) => s.clone(),
                Some(otro) => taller_cargo::censo::display_py(otro),
                None => "None".to_string(),
            };
            let idioma = match x.get("idioma") {
                Some(Json::Str(s)) => s.clone(),
                Some(otro) => taller_cargo::censo::display_py(otro),
                None => "None".to_string(),
            };
            lineas.push(format!("  plantilla   → {fichero}: {idioma}"));
        }
    }
    let commits_txt = res.get("commits");
    let muestra = commits_txt
        .and_then(|c| c.get("muestra"))
        .and_then(|m| match m {
            Json::Str(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_default();
    let idiomas_vacio = matches!(commits_txt.and_then(|c| c.get("idiomas")), Some(Json::Obj(o)) if o.is_empty())
        || commits_txt.and_then(|c| c.get("idiomas")).is_none();
    if commits_txt.is_some() && !idiomas_vacio {
        let idiomas_repr = match commits_txt.unwrap().get("idiomas") {
            Some(Json::Obj(pares)) => {
                let contador: Vec<(String, i64)> = pares
                    .iter()
                    .map(|(k, v)| {
                        (
                            k.clone(),
                            v.as_i64().unwrap_or(0),
                        )
                    })
                    .collect();
                dict_repr(&contador)
            }
            _ => "{}".to_string(),
        };
        lineas.push(format!("  commits     → {muestra}: {idiomas_repr}"));
    } else if commits_txt.is_some() {
        lineas.push(format!(
            "  commits     → {muestra}: todos convencionales, sin marcas de idioma"
        ));
    }
    if commits_txt.is_some() {
        let mut segmentos = muestra.split('/');
        let primero = segmentos.next().unwrap_or("");
        let ultimo = muestra.rsplit('/').next().unwrap_or("");
        if primero == ultimo && !muestra.is_empty() {
            lineas.push(
                "      (muestra insuficiente: el clon es --depth 1; usar --remoto o un clon completo)"
                    .to_string(),
            );
        }
    }
    let trabajo_idioma = res
        .get("trabajo")
        .and_then(|t| t.get("idioma"))
        .and_then(|v| match v {
            Json::Str(s) if !s.is_empty() => Some(s.clone()),
            _ => None,
        });
    let escaparate_idioma = res
        .get("escaparate")
        .and_then(|t| t.get("idioma"))
        .and_then(|v| match v {
            Json::Str(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "?".to_string());
    let veredicto = trabajo_idioma.unwrap_or(escaparate_idioma);
    lineas.push(String::new());
    lineas.push(format!(
        "  VEREDICTO   → se escribe en {veredicto} (manda el idioma de trabajo, no el del escaparate)"
    ));
    lineas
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

fn normalizar_display(ruta: &str) -> String {
    let mut partes: Vec<&str> = Vec::new();
    let absoluto = ruta.starts_with('/');
    for p in ruta.split('/') {
        if p.is_empty() || p == "." {
            continue;
        }
        partes.push(p);
    }
    let unido = partes.join("/");
    if absoluto {
        format!("/{unido}")
    } else if unido.is_empty() {
        ".".to_string()
    } else {
        unido
    }
}

fn leer_token() -> String {
    let Some(home) = std::env::var_os("HOME") else {
        return String::new();
    };
    let ruta = PathBuf::from(home).join(".config/sesion/tokens.json");
    let Ok(texto) = std::fs::read_to_string(ruta) else {
        return String::new();
    };
    match Json::parse(&texto).and_then(|d| d.get("github_fino").cloned()) {
        Some(Json::Str(s)) => s,
        _ => String::new(),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        print!("{AYUDA}");
        println!();
        return ExitCode::from(2);
    }
    let como_json = args.iter().any(|a| a == "--json");
    let filtrados: Vec<String> = args.iter().filter(|a| *a != "--json").cloned().collect();
    if filtrados.is_empty() {
        print!("{AYUDA}");
        println!();
        return ExitCode::from(2);
    }
    let res = if filtrados[0] == "--remoto" {
        if filtrados.len() < 2 {
            print!("{AYUDA}");
            println!();
            return ExitCode::from(2);
        }
        let repo = filtrados[1].clone();
        let token = leer_token();
        let crudo = |path: &str| -> String {
            let url = format!("https://api.github.com/repos/{repo}/contents/{path}");
            match taller_cargo::gh::get(&token, &url) {
                Ok(d) => match d.get("content") {
                    Some(Json::Str(s)) => {
                        String::from_utf8_lossy(&decodificar_base64(s)).to_string()
                    }
                    _ => String::new(),
                },
                Err(_) => String::new(),
            }
        };
        medir_remoto(&repo, &crudo)
    } else {
        let repo_txt = normalizar_display(&filtrados[0]);
        medir_local(Path::new(&filtrados[0]), &repo_txt)
    };
    if como_json {
        println!("{}", dumps2(&res));
        return ExitCode::from(0);
    }
    for linea in lineas_imprimir(&res) {
        println!("{linea}");
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuenta_marcas_por_idioma() {
        let c = contar("El lector para la aplicación y el que más también");
        let de = |k: &str| c.iter().find(|(n, _)| n == k).unwrap().1;
        assert!(de("ES") >= 5);
        let cz = contar("这是中文文本测试");
        assert_eq!(cz.iter().find(|(n, _)| n == "ZH").unwrap().1, 2); // 8 caracteres / 3
        assert_eq!(dominante(&c), "ES");
        assert_eq!(dominante(&[]), "?");
    }

    #[test]
    fn convencional_a_mano() {
        assert!(es_convencional("feat(x): algo"));
        assert!(es_convencional("fix!: roto"));
        assert!(es_convencional("chore: x"));
        assert!(!es_convencional("hola mundo"));
        assert!(!es_convencional("Feat: x"));
        assert!(!es_convencional("feat sin dos puntos"));
    }

    #[test]
    fn mide_un_repo_temporal() {
        let base = std::env::temp_dir().join(format!("idiotest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join(".github/ISSUE_TEMPLATE")).unwrap();
        std::fs::write(base.join("README.md"), "La aplicación para el lector que esto permite\n").unwrap();
        std::fs::write(
            base.join(".github/ISSUE_TEMPLATE/bug.md"),
            "this is the form for you\n",
        )
        .unwrap();
        let res = medir_local(&base, "temporal");
        assert_eq!(
            res.get("escaparate").and_then(|e| e.get("idioma")),
            Some(&Json::str("ES"))
        );
        assert_eq!(
            res.get("trabajo").and_then(|e| e.get("idioma")),
            Some(&Json::str("?")) // sin CONTRIBUTING: la desviación declarada
        );
        let lineas = lineas_imprimir(&res);
        assert!(lineas.iter().any(|l| l.contains("VEREDICTO")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn base64_con_saltos() {
        assert_eq!(decodificar_base64("aG9sYQ==\n"), b"hola".to_vec());
        assert_eq!(decodificar_base64(""), Vec::<u8>::new());
    }
}

//! censo_fmhy.rs · censo completo de los enlaces de FMHY (repo fmhy/edit, docs/**/*.md).
//!
//! Qué hace : recorre TODO el repositorio de documentación de FMHY y extrae cada enlace con su
//!            fichero, línea, sección y dominio; deduplica por URL; resume por fichero y dominio;
//!            y cruza los enlaces con el catálogo de apps de Miyomi (por repositorio de GitHub o
//!            por dominio).
//! Qué no hace: no descarga el destino de los enlaces (no verifica que estén vivos) y no
//!            interpreta si un recurso es bueno: clasifica y cuenta.
//! Salida : entradas.jsonl · resumen.json · INFORME.md en la carpeta indicada.
//! Uso    : censo_fmhy REPO_FMHY CATALOGO_APPS_JSON CARPETA_SALIDA

mod comun;

use comun::Json;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

pub const INTERNOS: &[&str] = &[
    "fmhy.net",
    "raw.githubusercontent.com/fmhy",
    "github.com/fmhy",
    "reddit.com/r/FREEMEDIAHECKYEAH",
    "t.me/fmhy",
    "discord.gg",
];

const USO: &str = "\
censo-fmhy.py · censo completo de los enlaces de FMHY (repo fmhy/edit, docs/**/*.md).\n\
\n\
Qué hace : recorre TODO el repositorio de documentación de FMHY y extrae cada enlace con su\n\
           fichero, línea, sección y dominio; deduplica por URL; resume por fichero y dominio;\n\
           y cruza los enlaces con el catálogo de apps de Miyomi (por repositorio de GitHub o\n\
           por dominio).\n\
Qué no hace: no descarga el destino de los enlaces (no verifica que estén vivos) y no\n\
           interpreta si un recurso es bueno: clasifica y cuenta.\n\
Salida : entradas.jsonl · resumen.json · INFORME.md en la carpeta indicada.\n\
Uso    : censo-fmhy.py REPO_FMHY CATALOGO_APPS_JSON CARPETA_SALIDA\n\
\n";

// Python str.strip()/regex \s reconocen también \x1c..=\x1f; Rust is_whitespace no.
fn es_espacio_python(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn recorta(s: &str) -> &str {
    s.trim_matches(es_espacio_python)
}

fn recorta_inicio(s: &str) -> &str {
    s.trim_start_matches(es_espacio_python)
}

/// Equivalente a re.match(r'https?://([^/]+)', url) + lower + removeprefix('www.').
pub fn dominio(url: &str) -> String {
    let Some(resto) = tras_esquema(url) else {
        return "?".to_string();
    };
    let host = resto.split('/').next().unwrap_or("");
    if host.is_empty() {
        return "?".to_string();
    }
    let bajo = host.to_lowercase();
    bajo.strip_prefix("www.").unwrap_or(&bajo).to_string()
}

fn tras_esquema(url: &str) -> Option<&str> {
    url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))
}

/// Equivalente a re.match(r'https?://github\.com/([^/]+)/([^/#?]+)', url),
/// con removesuffix(".git") antes de pasar a minúsculas.
pub fn repo_github(url: &str) -> Option<String> {
    let resto = tras_esquema(url)?.strip_prefix("github.com/")?;
    let fin_dueno = resto.find('/')?;
    let dueno = &resto[..fin_dueno];
    if dueno.is_empty() {
        return None;
    }
    let despues = &resto[fin_dueno + 1..];
    let fin_repo = despues.find(['/', '#', '?']).unwrap_or(despues.len());
    let repo = &despues[..fin_repo];
    if repo.is_empty() {
        return None;
    }
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    Some(format!("{dueno}/{repo}").to_lowercase())
}

fn fin_esquema(cs: &[char], i: usize) -> Option<usize> {
    if cs.get(i..i + 4)? != ['h', 't', 't', 'p'] {
        return None;
    }
    let mut j = i + 4;
    if cs.get(j) == Some(&'s') {
        j += 1;
    }
    if cs.get(j..j + 3)? == [':', '/', '/'] {
        Some(i)
    } else {
        None
    }
}

fn texto(cs: &[char], rango: std::ops::Range<usize>) -> String {
    cs[rango].iter().collect()
}

/// `(?<!!)\[([^\]]*)\]\((https?://[^)\s]+)\)` como matcher manual.
pub fn enlaces_markdown(linea: &str) -> Vec<(String, String)> {
    let cs: Vec<char> = linea.chars().collect();
    let mut salida = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '[' && (i == 0 || cs[i - 1] != '!') {
            let mut j = i + 1;
            while j < cs.len() && cs[j] != ']' {
                j += 1;
            }
            if j < cs.len() && cs.get(j + 1) == Some(&'(') {
                if let Some(inicio_url) = fin_esquema(&cs, j + 2) {
                    let mut k = inicio_url;
                    while k < cs.len() && cs[k] != ')' && !es_espacio_python(cs[k]) {
                        k += 1;
                    }
                    if k > inicio_url && cs.get(k) == Some(&')') {
                        salida.push((texto(&cs, i + 1..j), texto(&cs, inicio_url..k)));
                        i = k + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    salida
}

/// `(?<!\]\()(?<!href=")(https?://[^\s)<>"\]]+)` como matcher manual.
pub fn urls_sueltas(linea: &str) -> Vec<String> {
    let cs: Vec<char> = linea.chars().collect();
    let mut salida = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        if let Some(inicio_url) = fin_esquema(&cs, i) {
            let tras_pareja = i >= 2 && cs[i - 2] == ']' && cs[i - 1] == '(';
            let tras_href = i >= 6 && cs[i - 6..i] == ['h', 'r', 'e', 'f', '=', '"'];
            if !tras_pareja && !tras_href {
                let mut k = inicio_url;
                while k < cs.len()
                    && !es_espacio_python(cs[k])
                    && !matches!(cs[k], ')' | '<' | '>' | '"' | ']')
                {
                    k += 1;
                }
                if k > inicio_url {
                    salida.push(texto(&cs, inicio_url..k));
                    i = k;
                    continue;
                }
            }
        }
        i += 1;
    }
    salida
}

/// Los pares de una línea: primero los markdown, después las sueltas no cubiertas
/// (igual que Python, que no actualiza el conjunto de cubiertas con las sueltas).
fn extrae_de_linea(linea: &str) -> Vec<(String, String)> {
    let mut pares = enlaces_markdown(linea);
    let cubiertas: HashSet<String> = pares.iter().map(|(_, u)| u.clone()).collect();
    for u in urls_sueltas(linea) {
        if !cubiertas.contains(u.as_str()) {
            pares.push((String::new(), u));
        }
    }
    pares
}

pub fn es_interno(url: &str) -> bool {
    INTERNOS.iter().any(|x| url.contains(x))
}

/// `str.splitlines()` de Python: corta en \n, \r, \r\n, \v, \f, \x1c-\x1e, \x85, \u2028 y \u2029.
pub fn parte_lineas(texto: &str) -> Vec<String> {
    let mut lineas = Vec::new();
    let mut actual = String::new();
    let mut termino_en_salto = false;
    let mut cs = texto.chars().peekable();
    while let Some(c) = cs.next() {
        if c == '\r' {
            lineas.push(std::mem::take(&mut actual));
            if cs.peek() == Some(&'\n') {
                cs.next();
            }
            termino_en_salto = true;
        } else if matches!(
            c,
            '\n' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        ) {
            lineas.push(std::mem::take(&mut actual));
            termino_en_salto = true;
        } else {
            actual.push(c);
            termino_en_salto = false;
        }
    }
    if !texto.is_empty() && !termino_en_salto {
        lineas.push(actual);
    }
    lineas
}

/// `str(Path(ruta))` en POSIX: colapsa separadores y «.» (sin tocar «..»).
pub fn ruta_python(ruta: &str) -> String {
    if ruta.is_empty() {
        return ".".to_string();
    }
    let barras = ruta.bytes().take_while(|b| *b == b'/').count();
    let prefijo = if barras == 2 { "//" } else if barras >= 1 { "/" } else { "" };
    let trozos: Vec<&str> = ruta
        .split('/')
        .filter(|t| !t.is_empty() && *t != ".")
        .collect();
    if trozos.is_empty() {
        return if prefijo.is_empty() { ".".to_string() } else { prefijo.to_string() };
    }
    format!("{prefijo}{}", trozos.join("/"))
}

#[derive(Debug, Clone)]
struct Entrada {
    fichero: String,
    linea: usize,
    seccion: String,
    texto: String,
    url: String,
    dominio: String,
}

#[derive(Debug)]
struct Unica {
    url: String,
    dominio: String,
    texto: String,
    veces: usize,
    secciones: Vec<String>,
    ficheros: Vec<String>,
}

/// Counter de Python: orden de primera aparición; most_common desempata así.
#[derive(Default)]
struct Contador {
    orden: Vec<(String, usize)>,
    indice: HashMap<String, usize>,
}

impl Contador {
    fn incrementa(&mut self, clave: &str) {
        match self.indice.get(clave) {
            Some(&i) => self.orden[i].1 += 1,
            None => {
                self.indice.insert(clave.to_string(), self.orden.len());
                self.orden.push((clave.to_string(), 1));
            }
        }
    }

    fn contiene(&self, clave: &str) -> bool {
        self.indice.contains_key(clave)
    }

    fn most_common(&self, limite: Option<usize>) -> Vec<(String, usize)> {
        let mut v = self.orden.clone();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        if let Some(n) = limite {
            v.truncate(n);
        }
        v
    }
}

fn es_md(p: &Path) -> bool {
    p.file_name().map(|n| n.to_string_lossy().ends_with(".md")).unwrap_or(false)
}

/// `sorted((raiz / 'docs').rglob('*.md'))`: recursivo sin seguir directorios
/// enlazados (Python 3.13+), con los ocultos incluidos, ordenado por componentes.
fn recoger_md(raiz: &Path) -> Vec<PathBuf> {
    fn rec(dir: &Path, salida: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for entrada in rd.flatten() {
            let p = entrada.path();
            let Ok(md) = std::fs::symlink_metadata(&p) else { continue };
            let tipo = md.file_type();
            if tipo.is_symlink() {
                if es_md(&p) && p.is_file() {
                    salida.push(p);
                }
            } else if tipo.is_dir() {
                rec(&p, salida);
            } else if tipo.is_file() && es_md(&p) {
                salida.push(p);
            }
        }
    }
    let mut salida = Vec::new();
    rec(&raiz.join("docs"), &mut salida);
    salida.sort();
    salida
}

fn comillas(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `json.dumps(e, ensure_ascii=False)` (separadores por defecto, una línea).
fn linea_jsonl(e: &Entrada) -> String {
    format!(
        "{{\"fichero\": {}, \"linea\": {}, \"seccion\": {}, \"texto\": {}, \"url\": {}, \"dominio\": {}}}",
        comillas(&e.fichero),
        e.linea,
        comillas(&e.seccion),
        comillas(&e.texto),
        comillas(&e.url),
        comillas(&e.dominio),
    )
}

fn fecha_desde_dias(z: i64) -> String {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

/// `datetime.date.today()`: fecha local; se pide a `date +%F` (como metricas.rs),
/// con el cálculo UTC desde la época como respaldo si `date` no está.
fn hoy() -> String {
    if let Ok(o) = Command::new("date").arg("+%F").output() {
        if o.status.success() {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let bien = s.len() == 10
                && s.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
            if bien {
                return s;
            }
        }
    }
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    fecha_desde_dias(secs.div_euclid(86_400))
}

fn repo_url(app: &Json) -> &str {
    match app.get("repoUrl") {
        Some(Json::Str(s)) => s,
        _ => "",
    }
}

fn pares_json(pares: &[(String, usize)]) -> Json {
    Json::Arr(
        pares
            .iter()
            .map(|(a, n)| Json::Arr(vec![Json::str(a.clone()), Json::int(*n as i64)]))
            .collect(),
    )
}

fn ejecuta_con_fecha(repo: &str, catalogo: &str, salida: &str, fecha: &str) -> Result<(), String> {
    let raiz = Path::new(repo);
    let docs = recoger_md(raiz);
    let mut entradas: Vec<Entrada> = Vec::new();
    for f in &docs {
        let bytes = std::fs::read(f).map_err(|e| format!("no se pudo leer {}: {e}", f.display()))?;
        let texto = String::from_utf8_lossy(&bytes).into_owned();
        let fichero = f
            .strip_prefix(raiz)
            .unwrap_or(f.as_path())
            .to_string_lossy()
            .to_string();
        let mut seccion = String::new();
        let mut en_codigo = false;
        for (n, linea) in parte_lineas(&texto).into_iter().enumerate() {
            if recorta(&linea).starts_with("```") {
                en_codigo = !en_codigo;
                continue;
            }
            if en_codigo {
                continue;
            }
            if recorta_inicio(&linea).starts_with('#') {
                // Python: linea.lstrip('#').strip() sobre la línea original.
                seccion = recorta(linea.trim_start_matches('#')).to_string();
                continue;
            }
            for (texto_enlace, url_cruda) in extrae_de_linea(&linea) {
                let url = url_cruda
                    .trim_end_matches(['.', ',', ';', ':'])
                    .to_string();
                entradas.push(Entrada {
                    fichero: fichero.clone(),
                    linea: n + 1,
                    seccion: seccion.clone(),
                    texto: recorta(&texto_enlace).chars().take(120).collect(),
                    url: url.clone(),
                    dominio: dominio(&url),
                });
            }
        }
    }

    let mut por_url: Vec<Unica> = Vec::new();
    let mut indice_url: HashMap<String, usize> = HashMap::new();
    for e in &entradas {
        let i = match indice_url.get(&e.url) {
            Some(&i) => i,
            None => {
                indice_url.insert(e.url.clone(), por_url.len());
                por_url.push(Unica {
                    url: e.url.clone(),
                    dominio: e.dominio.clone(),
                    texto: e.texto.clone(),
                    veces: 0,
                    secciones: Vec::new(),
                    ficheros: Vec::new(),
                });
                por_url.len() - 1
            }
        };
        let d = &mut por_url[i];
        d.veces += 1;
        if !e.seccion.is_empty() && !d.secciones.contains(&e.seccion) {
            d.secciones.push(e.seccion.clone());
        }
        if !d.ficheros.contains(&e.fichero) {
            d.ficheros.push(e.fichero.clone());
        }
    }

    let mut dominios = Contador::default();
    for e in &entradas {
        dominios.incrementa(&e.dominio);
    }
    let n_internos = entradas.iter().filter(|e| es_interno(&e.url)).count();
    let n_externos = entradas.len() - n_internos;

    let texto_catalogo = std::fs::read_to_string(catalogo)
        .map_err(|e| format!("no se pudo leer el catálogo {catalogo}: {e}"))?;
    let json_catalogo = Json::parse(&texto_catalogo)
        .ok_or_else(|| format!("catálogo JSON inválido: {catalogo}"))?;
    let datos = match &json_catalogo {
        Json::Obj(_) => json_catalogo.get("data").cloned(),
        otro => Some(otro.clone()),
    };
    let apps: Vec<Json> = match datos {
        Some(Json::Arr(v)) => v,
        _ => return Err(format!("catálogo sin lista de apps: {catalogo}")),
    };

    let repos_catalogo: BTreeSet<String> = apps
        .iter()
        .filter_map(|a| repo_github(repo_url(a)))
        .filter(|r| !r.is_empty())
        .collect();
    // Python lo calcula y no lo usa en ninguna salida.
    let _dominios_catalogo: BTreeSet<String> = apps
        .iter()
        .filter(|a| !repo_url(a).is_empty())
        .map(|a| dominio(repo_url(a)))
        .collect();

    let mut repos_fmhy = Contador::default();
    for e in &entradas {
        if let Some(r) = repo_github(&e.url) {
            repos_fmhy.incrementa(&r);
        }
    }
    let catalogo_en_fmhy: Vec<String> = repos_catalogo
        .iter()
        .filter(|r| repos_fmhy.contiene(r))
        .cloned()
        .collect();
    let fmhy_fuera: Vec<(String, usize)> = repos_fmhy
        .most_common(None)
        .into_iter()
        .filter(|(r, _)| !repos_catalogo.contains(r))
        .collect();
    let mut urls_ordenadas: Vec<&Unica> = por_url.iter().collect();
    urls_ordenadas.sort_by(|a, b| b.veces.cmp(&a.veces));
    let top_urls: Vec<(String, usize)> = urls_ordenadas
        .iter()
        .take(15)
        .map(|u| (u.url.clone(), u.veces))
        .collect();
    let apps_por_dominio: BTreeSet<String> = apps
        .iter()
        .filter(|a| dominios.contiene(&dominio(repo_url(a))))
        .filter_map(|a| a.get("name").and_then(Json::as_str))
        .map(str::to_string)
        .collect();

    let resumen = Json::obj(vec![
        ("fecha", Json::str(fecha.to_string())),
        ("repo", Json::str(ruta_python(repo))),
        ("ficheros_md", Json::int(docs.len() as i64)),
        ("enlaces_totales", Json::int(entradas.len() as i64)),
        ("urls_unicas", Json::int(por_url.len() as i64)),
        ("dominios_unicos", Json::int(dominios.orden.len() as i64)),
        ("internos", Json::int(n_internos as i64)),
        ("externos", Json::int(n_externos as i64)),
        ("top_dominios", pares_json(&dominios.most_common(Some(20)))),
        ("top_urls", pares_json(&top_urls)),
        ("catalogo_apps", Json::int(apps.len() as i64)),
        ("catalogo_con_repo", Json::int(repos_catalogo.len() as i64)),
        ("catalogo_repos_en_fmhy", Json::int(catalogo_en_fmhy.len() as i64)),
        ("fmhy_repos_fuera_del_catalogo", Json::int(fmhy_fuera.len() as i64)),
        ("fmhy_repos_fuera_top", pares_json(&fmhy_fuera.iter().take(20).cloned().collect::<Vec<_>>())),
        ("apps_por_dominio_mencionado", Json::int(apps_por_dominio.len() as i64)),
    ]);

    let destino = Path::new(salida);
    std::fs::create_dir_all(destino)
        .map_err(|e| format!("no se pudo crear {}: {e}", destino.display()))?;

    let mut jsonl = String::new();
    for e in &entradas {
        jsonl.push_str(&linea_jsonl(e));
        jsonl.push('\n');
    }
    std::fs::write(destino.join("entradas.jsonl"), jsonl)
        .map_err(|e| format!("no se pudo escribir entradas.jsonl: {e}"))?;
    std::fs::write(
        destino.join("resumen.json"),
        format!("{}\n", resumen.to_pretty()),
    )
    .map_err(|e| format!("no se pudo escribir resumen.json: {e}"))?;

    let mut l: Vec<String> = vec![
        format!("# Censo completo de FMHY · {fecha}"),
        String::new(),
        format!(
            "**Repositorio:** `fmhy/edit` clonado en `{repo}` · **{} ficheros `.md`** de documentación recorridos (excluido `.vitepress`).",
            docs.len()
        ),
        String::new(),
        "## Lo medido".to_string(),
        String::new(),
        "| Dato | Valor |".to_string(),
        "|---|---:|".to_string(),
        format!("| Enlaces extraídos | **{}** |", entradas.len()),
        format!("| URLs únicas | {} |", por_url.len()),
        format!("| Dominios únicos | {} |", dominios.orden.len()),
        format!("| Enlaces internos de FMHY | {} |", n_internos),
        format!("| Enlaces externos | {} |", n_externos),
        String::new(),
        "## Dominios más citados".to_string(),
        String::new(),
        "| Dominio | Enlaces |".to_string(),
        "|---|---:|".to_string(),
    ];
    for (d, n) in dominios.most_common(Some(20)) {
        l.push(format!("| {d} | {n} |"));
    }
    l.push(String::new());
    l.push("## Cruce con el catálogo de Miyomi".to_string());
    l.push(String::new());
    l.push(format!(
        "- Apps en el catálogo: **{}** ({} con repositorio de GitHub).",
        apps.len(),
        repos_catalogo.len()
    ));
    l.push(format!(
        "- Repositorios del catálogo que FMHY enlaza: **{}**.",
        catalogo_en_fmhy.len()
    ));
    l.push(format!(
        "- Repositorios de GitHub que FMHY enlaza y el catálogo no tiene: **{}**. Los veinte más citados:",
        fmhy_fuera.len()
    ));
    l.push(String::new());
    for (r, n) in fmhy_fuera.iter().take(20) {
        l.push(format!("  - `{r}` ({n} veces)"));
    }
    l.push(String::new());
    l.push("## Cómo se reproduce".to_string());
    l.push(String::new());
    l.push("```bash".to_string());
    l.push("git clone --depth 1 https://github.com/fmhy/edit ~/projects/fmhy-edit".to_string());
    l.push(
        "python3 taller-herramientas/censo-fmhy.py ~/projects/fmhy-edit apps.json taller-informes/fmhy-censo"
            .to_string(),
    );
    l.push("```".to_string());
    l.push(String::new());
    l.push("## Huecos declarados".to_string());
    l.push(String::new());
    l.push("- No se ha comprobado si cada enlace destino sigue vivo (sería otra pasada de red).".to_string());
    l.push("- El cruce con el catálogo es por repositorio de GitHub o por dominio; una app sin repo ni dominio propio puede quedar fuera.".to_string());
    l.push("- La lista de «fuera del catálogo» no dice que sean apps buenas: dice que FMHY las enlaza y Miyomi no las lista.".to_string());
    std::fs::write(destino.join("INFORME.md"), format!("{}\n", l.join("\n")))
        .map_err(|e| format!("no se pudo escribir INFORME.md: {e}"))?;

    println!(
        "  enlaces {} · únicos {} · dominios {} · internos {} · externos {}",
        entradas.len(),
        por_url.len(),
        dominios.orden.len(),
        n_internos,
        n_externos
    );
    println!(
        "  catálogo: {} apps · repos en FMHY: {} · repos de FMHY fuera del catálogo: {}",
        apps.len(),
        catalogo_en_fmhy.len(),
        fmhy_fuera.len()
    );
    println!("  escrito en {}", ruta_python(salida));
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 3 {
        print!("{USO}");
        return ExitCode::from(2);
    }
    match ejecuta_con_fecha(&args[0], &args[1], &args[2], &hoy()) {
        Ok(()) => ExitCode::from(0),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_dominio_quita_www_y_pasa_a_minusculas() {
        assert_eq!(dominio("https://www.Example.COM/ruta"), "example.com");
        assert_eq!(dominio("http://sub.ejemplo.org:8080/x"), "sub.ejemplo.org:8080");
        assert_eq!(dominio("https://example.com"), "example.com");
        assert_eq!(dominio("example.com"), "?");
        assert_eq!(dominio("https:///sin-host"), "?");
        assert_eq!(dominio(""), "?");
    }

    #[test]
    fn el_repo_github_quita_git_y_corta_en_separadores() {
        assert_eq!(
            repo_github("https://github.com/Owner/Repo.git"),
            Some("owner/repo".to_string())
        );
        assert_eq!(
            repo_github("https://github.com/Owner/Repo.git?x=1"),
            Some("owner/repo".to_string())
        );
        assert_eq!(
            repo_github("http://github.com/O/R#frag"),
            Some("o/r".to_string())
        );
        assert_eq!(
            repo_github("https://github.com/O/R.GIT"),
            Some("o/r.git".to_string()),
            "removesuffix es sensible a mayúsculas"
        );
        assert_eq!(repo_github("https://example.com/O/R"), None);
        assert_eq!(repo_github("https://github.com/O"), None);
        assert_eq!(repo_github("https://github.com//R"), None);
        assert_eq!(repo_github("HTTPS://github.com/O/R"), None);
    }

    #[test]
    fn los_enlaces_markdown_no_cuentan_imagenes() {
        let linea = "[txt](https://example.com/a) y ![img](https://example.com/i.png) fin";
        assert_eq!(
            enlaces_markdown(linea),
            vec![("txt".to_string(), "https://example.com/a".to_string())]
        );
        assert_eq!(enlaces_markdown("![img](https://example.com/i.png)"), Vec::<(String, String)>::new());
        assert_eq!(
            enlaces_markdown("[a [b](https://e.example/x)"),
            vec![("a [b".to_string(), "https://e.example/x".to_string())]
        );
        assert_eq!(enlaces_markdown("[sin cierre](https://e.example/x"), Vec::<(String, String)>::new());
        assert_eq!(enlaces_markdown("[con espacio](https://e.example/x y)"), Vec::<(String, String)>::new());
    }

    #[test]
    fn las_urls_sueltas_respetan_los_lookbehinds() {
        assert_eq!(
            urls_sueltas("mira https://foo.bar/x. y https://foo.bar/y"),
            vec!["https://foo.bar/x.".to_string(), "https://foo.bar/y".to_string()]
        );
        assert_eq!(urls_sueltas("](https://no.example/a)"), Vec::<String>::new());
        assert_eq!(
            urls_sueltas("[a](https://example.com/x)"),
            Vec::<String>::new(),
            "la de un enlace markdown no se repite como suelta"
        );
        assert_eq!(
            urls_sueltas("<a href=\"https://no.example/y\">z</a>"),
            Vec::<String>::new()
        );
        assert_eq!(
            urls_sueltas("https://a.example/x>cola https://b.example/y"),
            vec!["https://a.example/x".to_string(), "https://b.example/y".to_string()]
        );
    }

    #[test]
    fn por_linea_los_markdown_van_primero_y_la_suelta_repetida_se_queda() {
        let linea = "https://suelta.example/a [m](https://md.example/b) https://suelta.example/a";
        assert_eq!(
            extrae_de_linea(linea),
            vec![
                ("m".to_string(), "https://md.example/b".to_string()),
                (String::new(), "https://suelta.example/a".to_string()),
                (String::new(), "https://suelta.example/a".to_string()),
            ]
        );
        let linea = "[m](https://md.example/b) https://md.example/b";
        assert_eq!(
            extrae_de_linea(linea),
            vec![("m".to_string(), "https://md.example/b".to_string())]
        );
    }

    #[test]
    fn internos_por_subcadena() {
        assert!(es_interno("https://fmhy.net/x"));
        assert!(es_interno("https://www.fmhy.net/x"));
        assert!(es_interno("https://raw.githubusercontent.com/fmhy/edit/main/x.md"));
        assert!(es_interno("https://github.com/fmhy/edit"));
        assert!(es_interno("https://discord.gg/abc"));
        assert!(!es_interno("https://github.com/Owner/Repo"));
        assert!(!es_interno("https://example.com/fmhy"));
    }

    #[test]
    fn parte_como_splitlines_de_python() {
        assert_eq!(parte_lineas("a\r\nb\rc\n"), vec!["a", "b", "c"]);
        assert_eq!(parte_lineas("a\u{b}b\u{85}c\u{2028}d"), vec!["a", "b", "c", "d"]);
        assert_eq!(parte_lineas(""), Vec::<String>::new());
        assert_eq!(parte_lineas("\n"), vec![""]);
        assert_eq!(parte_lineas("a\n\n"), vec!["a", ""]);
    }

    #[test]
    fn la_ruta_se_normaliza_como_path() {
        assert_eq!(ruta_python(""), ".");
        assert_eq!(ruta_python("./x"), "x");
        assert_eq!(ruta_python("x//y/"), "x/y");
        assert_eq!(ruta_python("/a/./b"), "/a/b");
        assert_eq!(ruta_python("//a//b"), "//a/b");
        assert_eq!(ruta_python("a/../b"), "a/../b");
        assert_eq!(ruta_python("/"), "/");
    }

    #[test]
    fn la_fecha_desde_dias_cuadra() {
        assert_eq!(fecha_desde_dias(0), "1970-01-01");
        assert_eq!(fecha_desde_dias(-1), "1969-12-31");
        assert_eq!(fecha_desde_dias(20_000), "2024-10-04");
    }

    #[test]
    fn el_contador_desempata_por_primera_aparicion() {
        let mut c = Contador::default();
        for x in ["b", "a", "c", "a", "b", "d"] {
            c.incrementa(x);
        }
        assert_eq!(
            c.most_common(Some(20)),
            vec![
                ("b".to_string(), 2),
                ("a".to_string(), 2),
                ("c".to_string(), 1),
                ("d".to_string(), 1),
            ]
        );
        assert_eq!(c.most_common(Some(2)), vec![("b".to_string(), 2), ("a".to_string(), 2)]);
    }

    #[test]
    fn de_punta_a_punta_con_fixture_minima() {
        let base = std::env::temp_dir().join(format!("censo-fmhy-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let repo = base.join("repo");
        let salida = base.join("salida");
        std::fs::create_dir_all(repo.join("docs/sub")).unwrap();
        std::fs::write(
            repo.join("docs/uno.md"),
            "# Uno\n- [Ejemplo](https://example.com/uno)\n- ![Img](https://example.com/i.png)\n- Suelta https://fmhy.net/x.\n- [Repo](https://github.com/Owner/Repo.git)\n- [Dup](https://example.org/dup)\n```\n[Oculto](https://oculto.example/c)\n```\n## Dos\n",
        )
        .unwrap();
        std::fs::write(
            repo.join("docs/sub/dos.md"),
            "# Sub\n- Otra vez https://example.org/dup,\n- [Fuera](https://github.com/Otra/Proyecto)\n",
        )
        .unwrap();
        let catalogo = base.join("apps.json");
        std::fs::write(
            &catalogo,
            r#"{"data":[{"name":"AppRepo","repoUrl":"https://github.com/Owner/Repo.git"},{"name":"AppDominio","repoUrl":"https://example.com/dos"}]}"#,
        )
        .unwrap();
        ejecuta_con_fecha(
            &repo.to_string_lossy(),
            &catalogo.to_string_lossy(),
            &salida.to_string_lossy(),
            "2026-12-24",
        )
        .unwrap();

        let jsonl = std::fs::read_to_string(salida.join("entradas.jsonl")).unwrap();
        let lineas: Vec<&str> = jsonl.lines().collect();
        assert_eq!(lineas.len(), 6, "{jsonl}");
        // sorted(rglob) ordena por ruta: docs/sub/dos.md va antes que docs/uno.md.
        let ejemplo = lineas
            .iter()
            .find(|l| l.contains("\"texto\": \"Ejemplo\""))
            .expect("entrada Ejemplo");
        assert!(
            ejemplo.contains("\"fichero\": \"docs/uno.md\"")
                && ejemplo.contains("\"seccion\": \"Uno\"")
                && ejemplo.contains("\"dominio\": \"example.com\""),
            "{jsonl}"
        );
        assert!(!jsonl.contains("imagen") && !jsonl.contains("oculto"), "{jsonl}");
        assert!(jsonl.contains("\"url\": \"https://fmhy.net/x\""), "{jsonl}");
        assert!(jsonl.contains("\"fichero\": \"docs/sub/dos.md\""), "{jsonl}");

        let resumen = std::fs::read_to_string(salida.join("resumen.json")).unwrap();
        assert!(resumen.contains("\"fecha\": \"2026-12-24\""), "{resumen}");
        assert!(resumen.contains("\"enlaces_totales\": 6"), "{resumen}");
        assert!(resumen.contains("\"urls_unicas\": 5"), "{resumen}");
        assert!(resumen.contains("\"catalogo_repos_en_fmhy\": 1"), "{resumen}");
        assert!(resumen.contains("\"fmhy_repos_fuera_del_catalogo\": 1"), "{resumen}");
        assert!(resumen.contains("\"apps_por_dominio_mencionado\": 2"), "{resumen}");

        let informe = std::fs::read_to_string(salida.join("INFORME.md")).unwrap();
        assert!(informe.starts_with("# Censo completo de FMHY · 2026-12-24\n"), "{informe}");
        assert!(informe.contains("  - `otra/proyecto` (1 veces)"), "{informe}");
        let _ = std::fs::remove_dir_all(&base);
    }
}

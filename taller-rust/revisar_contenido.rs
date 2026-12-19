//! revisar_contenido.rs · el comprobante de contenido de una publicación.
//!
//! Qué revisa (cada cosa se mide, no se supone):
//!   · ORTOGRAFÍA  · palabras desconocidas para aspell (es) + errores deterministas
//!                   (palabra repetida, doble espacio, espacio antes de coma, falta
//!                   de espacio tras punto/coma). Los términos técnicos y el código
//!                   no se cuentan como errores: se excluyen con su regla.
//!   · TONOS       · clasifica cada sección con un lexicón y avisa si toda la pieza
//!                   habla con una sola voz; añade el léxico de 200 estilos.
//!   · EMOJIS      · todo emoji usado debe estar declarado; genera el índice de la pieza.
//!   · PUNTOS      · un punto no puede convertir texto en enlace.
//!   · DENSIDAD    · párrafos largos y, en modo Feynman, sin ejemplo.
//!
//! Qué NO hace: no reescribe la pieza ni decide por ti; propone (lista) y mide.
//! Uso: revisar_contenido PIEZA.md [--json] [--breve|--feynman]

mod comun;
#[path = "anotar_emojis.rs"]
mod anotar_emojis;
#[path = "tonos_200.rs"]
mod tonos_200;

use anotar_emojis::{indice, secciones};
use comun::Json;
use std::io::Write;
use std::process::{Command, ExitCode, Stdio};

const TONOS: &[(&str, &[&str])] = &[
    ("profesional", &["evidencia", "medido", "se declara", "protocolo", "informe", "verificad", "criterio", "fuente"]),
    ("cercano", &["hola", "amig", "querid", "vamos", "juntos", "tranqui", "te "]),
    ("técnico", &["commit", "repo", "build", "api", "json", "hash", "gradle", "sdk", "apk"]),
    ("didáctico", &["ejemplo", "significa", "imagina", "se aprende", "ejercicio", "en claro", "explica"]),
    ("exhortativo", &["debes", "haz ", "no uses", "prueba ", "escribe ", "revisa"]),
    ("humor", &["meme", "broma", "jeje", "😄", "chiste"]),
];

const TERMINOS_TECNICOS: &[&str] = &[
    "gradle", "json", "kotlin", "android", "androidx", "apk", "apksigner", "aapt", "aapt2", "adb", "shizuku",
    "termux", "sqlite", "jsonl", "sha", "sha256", "head", "commit", "repo", "readme", "issue", "issues", "pr", "ci",
    "sdk", "jvm", "aar", "jar", "xml", "md", "yaml", "github", "gitlab", "codeberg", "fdroid", "f-droid", "webdav",
    "nostr", "protobuf", "hls", "dash", "mpv", "ssiv", "coil", "okhttp", "sq", "sqm", "pid", "uid", "ip", "dns",
    "vpn", "tls", "https", "http", "url", "api", "cli", "ui", "ux", "ram", "oom", "gc", "anr", "png", "jpg", "webp",
    "gif", "pdf", "html", "css", "js", "ts", "kt", "go", "rust", "python", "bash", "shell", "script", "toolchain",
    "rootfs", "proot", "chroot", "daemon", "blocker", "r8", "agp", "gms", "saf", "uri", "imei", "mac", "gpu", "cpu",
    "soc", "selinux", "vulkan", "opengl", "ndk", "cmake", "ninja", "jansi", "weblate", "spdx", "cc0", "cc-by", "gpl",
    "mit",
];

fn es_palabra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn es_min_es(c: char) -> bool {
    matches!(c, 'a'..='z' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ñ')
}

fn es_may_es(c: char) -> bool {
    matches!(c, 'A'..='Z' | 'Á' | 'É' | 'Í' | 'Ó' | 'Ú' | 'Ñ')
}

/// Sustituye el código por testigos (no lo borra: borrarlo pegaría palabras y crearía
/// falsos «espacio antes de puntuación»). Bloques ``` → salto; en línea `x` → «código»;
/// líneas indentadas → fuera.
pub fn sin_codigo(texto: &str) -> String {
    // ```…``` → "\n"
    let mut t = String::new();
    let mut resto = texto;
    loop {
        match resto.find("```") {
            None => {
                t.push_str(resto);
                break;
            }
            Some(a) => {
                t.push_str(&resto[..a]);
                let tras = &resto[a + 3..];
                match tras.find("```") {
                    None => {
                        t.push_str(&resto[a..]);
                        break;
                    }
                    Some(b) => {
                        t.push('\n');
                        resto = &tras[b + 3..];
                    }
                }
            }
        }
    }
    // `x` → «código» (sin saltos dentro)
    let cs: Vec<char> = t.chars().collect();
    let mut t2 = String::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '`' {
            let mut j = i + 1;
            while j < cs.len() && cs[j] != '`' && cs[j] != '\n' {
                j += 1;
            }
            if j < cs.len() && cs[j] == '`' && j > i + 1 {
                t2.push_str("«código»");
                i = j + 1;
                continue;
            }
        }
        t2.push(cs[i]);
        i += 1;
    }
    // líneas indentadas (4+ espacios o tab, y algo que no sea espacio después)
    let lineas: Vec<String> = t2
        .split('\n')
        .map(|linea| {
            let mut indentada = false;
            if let Some(resto) = linea.strip_prefix('\t') {
                indentada = resto.chars().next().map(|c| !c.is_whitespace()).unwrap_or(false);
            } else {
                let espacios = linea.chars().take_while(|c| *c == ' ').count();
                if espacios >= 4 {
                    indentada = linea.chars().nth(espacios).map(|c| !c.is_whitespace()).unwrap_or(false);
                }
            }
            if indentada { String::new() } else { linea.to_string() }
        })
        .collect();
    lineas.join("\n")
}

fn quita_urls(texto: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < texto.len() {
        let resto = &texto[i..];
        let es = resto.starts_with("http://") || resto.starts_with("https://");
        if es {
            let mut j = i;
            for c in resto.chars() {
                if c.is_whitespace() || matches!(c, ')' | ']' | '>' | '"' | '\'' | '`') {
                    break;
                }
                j += c.len_utf8();
            }
            out.push(' ');
            i = j;
        } else {
            let c = resto.chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

pub fn parrafos(texto: &str) -> Vec<String> {
    let s = sin_codigo(texto);
    let cs: Vec<char> = s.chars().collect();
    let mut partes = Vec::new();
    let mut inicio = 0;
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '\n' {
            let mut j = i + 1;
            let mut hay_nl = false;
            while j < cs.len() && cs[j].is_whitespace() {
                if cs[j] == '\n' {
                    hay_nl = true;
                }
                j += 1;
            }
            if hay_nl {
                partes.push(cs[inicio..i].iter().collect::<String>());
                inicio = j;
                i = j;
                continue;
            }
        }
        i += 1;
    }
    partes.push(cs[inicio..].iter().collect());
    partes.into_iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
}

fn palabras(texto: &str) -> Vec<(usize, usize, String)> {
    let mut salida = Vec::new();
    let mut i = 0;
    while i < texto.len() {
        let c = texto[i..].chars().next().unwrap();
        if es_palabra(c) {
            let ini = i;
            while i < texto.len() && es_palabra(texto[i..].chars().next().unwrap()) {
                i += texto[i..].chars().next().unwrap().len_utf8();
            }
            salida.push((ini, i, texto[ini..i].to_string()));
        } else {
            i += c.len_utf8();
        }
    }
    salida
}

/// (deterministas, desconocidas), ya truncadas como en la casa.
pub fn ortografia(texto: &str) -> (Vec<String>, Vec<String>) {
    let cuerpo = sin_codigo(texto);
    let sin_urls = quita_urls(&cuerpo);
    let mut det: Vec<String> = Vec::new();
    let cs: Vec<char> = sin_urls.chars().collect();
    let byte_de: Vec<usize> = {
        let mut v = Vec::with_capacity(cs.len() + 1);
        let mut b = 0;
        for c in &cs {
            v.push(b);
            b += c.len_utf8();
        }
        v.push(b);
        v
    };

    // 1 · palabra repetida: \b(\w{4,})[ \t]+\1\b (sin distinguir mayúsculas)
    let pals = palabras(&sin_urls);
    let mut k = 0;
    while k + 1 < pals.len() {
        let (a0, a1, pa) = &pals[k];
        let (b0, b1, pb) = &pals[k + 1];
        let entre = &sin_urls[*a1..*b0];
        if pa.chars().count() >= 4
            && pa.to_lowercase() == pb.to_lowercase()
            && !entre.is_empty()
            && entre.chars().all(|c| c == ' ' || c == '\t')
        {
            det.push(format!("palabra repetida: «{}»", &sin_urls[*a0..*b1]));
            k += 2;
            continue;
        }
        k += 1;
    }

    // 2 · doble espacio entre palabras
    let mut i = 0;
    while i < cs.len() {
        if es_min_es(cs[i]) {
            let mut j = i + 1;
            let mut n = 0;
            while j < cs.len() && (cs[j] == ' ' || cs[j] == '\t') {
                j += 1;
                n += 1;
            }
            if n >= 2 && j < cs.len() && es_min_es(cs[j]) {
                det.push("doble espacio entre palabras".into());
                break;
            }
        }
        i += 1;
    }

    // 3 · espacio antes de puntuación
    let mut i = 0;
    while i < cs.len() {
        if (cs[i] == ' ' || cs[i] == '\t') && (i == 0 || !cs[i - 1].is_whitespace()) {
            if let Some(sig) = cs.get(i + 1) {
                if matches!(sig, ',' | ';' | ':') {
                    det.push(format!("espacio antes de puntuación: « {sig}»"));
                    i += 2;
                    continue;
                }
                if *sig == '.' {
                    let tras = cs.get(i + 2);
                    if tras.map(|c| !es_palabra(*c) && *c != '.').unwrap_or(true) {
                        det.push("espacio antes de puntuación: « .»".into());
                        i += 2;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }

    // 4 · falta espacio tras puntuación: minúscula + . , ; : + MAYÚSCULA
    let mut i = 0;
    while i + 2 < cs.len() {
        if es_min_es(cs[i]) && matches!(cs[i + 1], '.' | ',' | ';' | ':') && es_may_es(cs[i + 2]) {
            let fin = byte_de[i + 1];
            let mut ini = fin;
            while ini > 0 {
                let prev = sin_urls[..ini].chars().next_back().unwrap();
                if !es_palabra(prev) {
                    break;
                }
                ini -= prev.len_utf8();
            }
            let palabra = &sin_urls[ini..fin];
            if !palabra.chars().any(|c| c.is_uppercase()) {
                det.push(format!("falta espacio tras «{}»", cs[i + 1]));
            }
            i += 3;
            continue;
        }
        i += 1;
    }
    det.truncate(20);

    // palabras desconocidas para aspell
    let mut desc: Vec<String> = Vec::new();
    if comun::cual("aspell").is_none() {
        desc.push("(aspell no disponible: [Errno 2] No such file or directory: 'aspell')".into());
    } else if let Ok(mut hijo) = Command::new("aspell")
        .args(["-l", "es", "--list"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        if let Some(mut entrada) = hijo.stdin.take() {
            let _ = entrada.write_all(cuerpo.as_bytes());
        }
        if let Ok(o) = hijo.wait_with_output() {
            for w in String::from_utf8_lossy(&o.stdout).split_whitespace() {
                let base: String = w
                    .to_lowercase()
                    .trim_matches(|c| ".,;:()«»\"'".contains(c))
                    .to_string();
                if base.chars().count() < 3 || base.chars().any(|c| c.is_ascii_digit()) || base.contains('_') {
                    continue;
                }
                if TERMINOS_TECNICOS.contains(&base.as_str()) {
                    continue;
                }
                if filtro_tecnico(w) {
                    continue;
                }
                desc.push(w.to_string());
            }
        }
    }
    desc.sort();
    desc.dedup();
    desc.truncate(30);
    (det, desc)
}

/// Las formas que el molde no cuenta como error: identificadores, siglas, correos y rutas.
fn filtro_tecnico(w: &str) -> bool {
    let cs: Vec<char> = w.chars().collect();
    // [A-Z][a-z]+[A-Z].*
    if cs.len() >= 3 && cs[0].is_ascii_uppercase() {
        let mut j = 1;
        while j < cs.len() && cs[j].is_ascii_lowercase() {
            j += 1;
        }
        if j > 1 && j < cs.len() && cs[j].is_ascii_uppercase() {
            return true;
        }
    }
    // [A-Z]{2,}s?
    let mayus = cs.iter().take_while(|c| c.is_ascii_uppercase()).count();
    if mayus >= 2 && (mayus == cs.len() || (mayus == cs.len() - 1 && cs.last() == Some(&'s'))) {
        return true;
    }
    w.contains('@') || w.starts_with('/')
}

pub fn tonos(texto: &str) -> Json {
    let mut por_seccion = Vec::new();
    let mut global: Vec<(String, usize)> = Vec::new();
    for (titulo, cuerpo) in secciones(texto) {
        let bajo = cuerpo.to_lowercase();
        let mut cuenta = Vec::new();
        for (t, marcas) in TONOS {
            let n: usize = marcas.iter().map(|m| bajo.matches(m).count()).sum();
            if n >= 2 {
                cuenta.push((t.to_string(), n));
            }
        }
        if !cuenta.is_empty() {
            for (t, n) in &cuenta {
                match global.iter_mut().find(|(x, _)| x == t) {
                    Some((_, v)) => *v += n,
                    None => global.push((t.clone(), *n)),
                }
            }
            por_seccion.push((
                titulo.chars().take(50).collect::<String>(),
                Json::Obj(cuenta.into_iter().map(|(t, n)| (t, Json::int(n as i64))).collect()),
            ));
        }
    }
    let distintos = global.len();
    let ampliado = tonos_200::tonos_200(texto);
    Json::obj(vec![
        ("por_seccion", Json::Obj(por_seccion)),
        ("global", Json::Obj(global.into_iter().map(|(t, n)| (t, Json::int(n as i64))).collect())),
        ("distintos", Json::int(distintos as i64)),
        ("una_sola_voz", Json::Bool(distintos < 3)),
        ("ampliado", Json::Obj(ampliado.into_iter().map(|(t, n)| (t, Json::int(n as i64))).collect())),
    ])
}

pub fn emojis(texto: &str) -> Json {
    let (entradas, no_declarados) = indice(texto);
    Json::obj(vec![
        (
            "indice",
            Json::Obj(
                entradas
                    .into_iter()
                    .map(|(e, s, v, d)| {
                        (
                            e,
                            Json::obj(vec![
                                ("significado", Json::str(s)),
                                ("veces", Json::int(v as i64)),
                                ("primera_vez_en", Json::str(d)),
                            ]),
                        )
                    })
                    .collect(),
            ),
        ),
        ("no_declarados", Json::Arr(no_declarados.into_iter().map(Json::str).collect())),
    ])
}

pub fn puntos_enlaces(texto: &str) -> Vec<String> {
    let texto = sin_codigo(texto); // las URLs dentro de código son ejemplos, no citas
    let mut fallos = Vec::new();
    let cs: Vec<char> = texto.chars().collect();
    let byte_de: Vec<usize> = {
        let mut v = Vec::with_capacity(cs.len() + 1);
        let mut b = 0;
        for c in &cs {
            v.push(b);
            b += c.len_utf8();
        }
        v.push(b);
        v
    };
    let es_inicio_enlace = |i: usize| -> Option<usize> {
        // devuelve la longitud del prefijo (https?:// o www.) que empieza en i
        let resto: String = cs[i..].iter().take(8).collect();
        if resto.starts_with("https://") {
            Some(8)
        } else if resto.starts_with("http://") {
            Some(7)
        } else if resto.starts_with("www.") {
            Some(4)
        } else {
            None
        }
    };
    // 1 · URL pegada a una palabra: \w(https?://|www\.)
    let mut i = 0;
    while i < cs.len() {
        if es_palabra(cs[i]) {
            if let Some(pref) = es_inicio_enlace(i + 1) {
                let ini = byte_de[i.saturating_sub(12)];
                let fin = byte_de[(i + 1 + pref + 12).min(cs.len())];
                fallos.push(format!("URL pegada a una palabra: «…{}…»", &texto[ini..fin]));
                i += 2;
                continue;
            }
        }
        i += 1;
    }
    // 2 · un punto precede al enlace: [a-z0-9]\.(https?://|www\.)
    let mut i = 0;
    while i < cs.len() {
        if (cs[i].is_ascii_lowercase() || cs[i].is_ascii_digit()) && cs.get(i + 1) == Some(&'.') {
            if let Some(pref) = es_inicio_enlace(i + 2) {
                fallos.push(format!("un punto precede al enlace (no es enlace): «{}»", &texto[byte_de[i]..byte_de[(i + 2 + pref).min(cs.len())]]));
                i += 3;
                continue;
            }
        }
        i += 1;
    }
    // 3 · «http» suelto sin dominio: \bhttps?(?!s?://)(?=[._/:\-])
    let mut i = 0;
    while i < cs.len() {
        if (i == 0 || !es_palabra(cs[i - 1])) && cs[i] == 'h' {
            let resto: String = cs[i..].iter().take(5).collect();
            if resto.starts_with("http") {
                let mut j = i + 4;
                let mut tiene_s = false;
                if cs.get(j) == Some(&'s') {
                    j += 1;
                    tiene_s = true;
                }
                let tras_dos_puntos = cs.get(j) == Some(&':') && cs.get(j + 1) == Some(&'/') && cs.get(j + 2) == Some(&'/');
                let _ = tiene_s;
                let siguiente = cs.get(j);
                if !tras_dos_puntos && siguiente.map(|c| matches!(c, '.' | '_' | '/' | ':' | '-')).unwrap_or(false) {
                    let fin = byte_de[(i + 12).min(cs.len())];
                    fallos.push(format!("«http» suelto sin dominio: «{}»", &texto[byte_de[i]..fin]));
                }
            }
        }
        i += 1;
    }
    fallos.truncate(10);
    fallos
}

fn redondeo_half_even(x: f64) -> f64 {
    let f = x.floor();
    let d = x - f;
    if (d - 0.5).abs() < f64::EPSILON {
        if (f as i64) % 2 == 0 { f } else { f + 1.0 }
    } else {
        x.round()
    }
}

pub fn densidad(texto: &str, modo: Option<&str>) -> Json {
    let ps = parrafos(texto);
    let media = redondeo_half_even(ps.iter().map(|p| p.chars().count()).sum::<usize>() as f64 / ps.len().max(1) as f64);
    let largos: Vec<Json> = ps
        .iter()
        .filter(|p| p.chars().count() > 700)
        .map(|p| Json::str(p.chars().take(40).collect::<String>()))
        .take(10)
        .collect();
    let mut campos = vec![
        ("parrafos", Json::int(ps.len() as i64)),
        ("media_car", Json::int(media as i64)),
        ("largos", Json::Arr(largos)),
    ];
    if modo == Some("feynman") {
        let sin: Vec<Json> = ps
            .iter()
            .filter(|p| p.chars().count() > 300 && !p.to_lowercase().contains("ejemplo") && !p.contains("```"))
            .map(|p| Json::str(p.chars().take(40).collect::<String>()))
            .take(10)
            .collect();
        campos.push(("feynman_sin_ejemplo", Json::Arr(sin)));
    }
    Json::obj(campos)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut pieza: Option<String> = None;
    let mut como_json = false;
    let mut breve = false;
    let mut feynman = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--json" => como_json = true,
            "--breve" => breve = true,
            "--feynman" => feynman = true,
            otro => pieza = Some(otro.to_string()),
        }
    }
    let Some(ruta) = pieza else {
        println!("uso: revisar_contenido PIEZA.md [--json] [--breve|--feynman]");
        return ExitCode::from(2);
    };
    let t = match std::fs::read_to_string(&ruta) {
        Ok(t) => t,
        Err(e) => {
            println!("no se pudo leer {ruta}: {e}");
            return ExitCode::from(2);
        }
    };
    let nombre = std::path::Path::new(&ruta)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let modo = if breve { Some("breve") } else if feynman { Some("feynman") } else { None };
    let (det, desc) = ortografia(&t);
    let informe = Json::obj(vec![
        ("pieza", Json::str(nombre.clone())),
        ("caracteres", Json::int(t.chars().count() as i64)),
        (
            "ortografia",
            Json::obj(vec![
                ("deterministas", Json::Arr(det.iter().cloned().map(Json::str).collect())),
                ("desconocidas", Json::Arr(desc.iter().cloned().map(Json::str).collect())),
            ]),
        ),
        ("tonos", tonos(&t)),
        ("emojis", emojis(&t)),
        ("puntos", Json::Arr(puntos_enlaces(&t).into_iter().map(Json::str).collect())),
        ("densidad", densidad(&t, modo)),
    ]);
    if como_json {
        println!("{}", informe.to_pretty());
        return ExitCode::from(0);
    }
    println!("{nombre}: {} caracteres", t.chars().count());
    println!("ORTGRAFÍA · deterministas {} · desconocidas {}", det.len(), desc.len());
    for x in det.iter().take(6) {
        println!("   ✗ {x}");
    }
    for x in desc.iter().take(10) {
        println!("   ? {x}");
    }
    let distintos = informe.get("tonos").and_then(|x| x.get("distintos")).and_then(Json::as_i64).unwrap_or(0);
    let una_voz = matches!(informe.get("tonos").and_then(|x| x.get("una_sola_voz")), Some(Json::Bool(true)));
    let global = match informe.get("tonos").and_then(|x| x.get("global")) {
        Some(Json::Obj(o)) => o.iter().map(|(k, v)| format!("{k}: {}", v.as_i64().unwrap_or(0))).collect::<Vec<_>>().join(", "),
        _ => String::new(),
    };
    println!("TONOS · distintos {distintos} · {} · {{{global}}}", if una_voz { "UNA SOLA VOZ (aviso)" } else { "variado" });
    let declarados = match informe.get("emojis").and_then(|x| x.get("indice")) {
        Some(Json::Obj(o)) => o.len(),
        _ => 0,
    };
    let no_decl = match informe.get("emojis").and_then(|x| x.get("no_declarados")) {
        Some(Json::Arr(a)) => a.len(),
        _ => 0,
    };
    println!("EMOJIS · declarados {declarados} · no declarados {no_decl}");
    println!("PUNTOS · fallos {}", puntos_enlaces(&t).len());
    let d = densidad(&t, modo);
    let n_parrafos = d.get("parrafos").and_then(Json::as_i64).unwrap_or(0);
    let media = d.get("media_car").and_then(Json::as_i64).unwrap_or(0);
    let largos = match d.get("largos") {
        Some(Json::Arr(a)) => a.len(),
        _ => 0,
    };
    let feyn = match d.get("feynman_sin_ejemplo") {
        Some(Json::Arr(a)) => format!(" · feynman sin ejemplo {}", a.len()),
        _ => String::new(),
    };
    println!("DENSIDAD · {n_parrafos} párrafos · media {media} car. · largos {largos}{feyn}");
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_codigo_se_sustituye_por_testigos() {
        let t = "antes\n```\nlo que sea\n```\nmedio `x = 1` fin\n    linea indentada\nultima\n";
        let s = sin_codigo(t);
        assert!(!s.contains("lo que sea"), "{s}");
        assert!(s.contains("«código»"), "{s}");
        assert!(!s.contains("linea indentada"), "{s}");
        assert!(s.contains("ultima"), "{s}");
    }

    #[test]
    fn los_parrafos_se_separan_por_lineas_en_blanco() {
        let p = parrafos("uno\n\n  dos  \n\n\n tres\n");
        assert_eq!(p, vec!["uno", "dos", "tres"]);
    }

    #[test]
    fn la_ortografia_caza_lo_determinista() {
        let (det, _) = ortografia("hola hola mundo.\nEsto  tiene doble espacio.\nMira , esto.\nfin.Y sigue.\n");
        assert!(det.iter().any(|x| x.contains("palabra repetida")), "{det:?}");
        assert!(det.iter().any(|x| x.contains("doble espacio")), "{det:?}");
        assert!(det.iter().any(|x| x.contains("espacio antes de puntuación")), "{det:?}");
        assert!(det.iter().any(|x| x.contains("falta espacio")), "{det:?}");
    }

    #[test]
    fn la_ortografia_no_caza_identificadores() {
        // Dispatchers.IO no es prosa: la mayúscula del identificador lo salva
        let (det, _) = ortografia("Se usa Dispatchers.IO y se acaba.\n");
        assert!(!det.iter().any(|x| x.contains("falta espacio")), "{det:?}");
    }

    #[test]
    fn puntos_caza_los_enlaces_pegados() {
        let f = puntos_enlaces("mirahttps://a.org texto.https://b.org www.ejemplo.org y http://x.org\n");
        assert!(f.iter().any(|x| x.contains("pegada")), "{f:?}");
        assert!(f.iter().any(|x| x.contains("punto precede")), "{f:?}");
        let limpio = puntos_enlaces("Hola, mundo. Todo bien: https://a.org\n");
        assert!(limpio.len() <= 1, "{limpio:?}");
    }

    #[test]
    fn los_tonos_se_cuentan_por_seccion() {
        let t = "# Sección\n\nEvidencia y criterio: se declara el protocolo del informe.\n";
        let j = tonos(t);
        let g = match j.get("global") {
            Some(Json::Obj(o)) => o.iter().find(|(k, _)| k == "profesional").map(|(_, v)| v.as_i64().unwrap_or(0)),
            _ => None,
        };
        assert_eq!(g, Some(5), "las 5 marcas profesionales del cuerpo");
    }

    #[test]
    fn los_emojis_declarados_entran_en_el_indice() {
        let j = emojis("# T\n\n⚡ rápido.\n🦄 no declarado.\n");
        match j.get("indice") {
            Some(Json::Obj(o)) => {
                assert!(o.iter().any(|(k, _)| k == "⚡"));
                assert!(!o.iter().any(|(k, _)| k == "🦄"));
            }
            _ => panic!("sin índice"),
        }
        match j.get("no_declarados") {
            Some(Json::Arr(a)) => assert_eq!(a.len(), 1),
            _ => panic!("sin no_declarados"),
        }
    }

    #[test]
    fn la_densidad_cuenta_parrafos_y_marca_feynman() {
        let largo = "x".repeat(400);
        let t = format!("Corto.\n\n{largo}\n");
        let d = densidad(&t, Some("feynman"));
        assert_eq!(d.get("parrafos").and_then(Json::as_i64), Some(2));
        match d.get("feynman_sin_ejemplo") {
            Some(Json::Arr(a)) => assert_eq!(a.len(), 1),
            _ => panic!("sin feynman"),
        }
    }

    #[test]
    fn casos_de_borde_no_panican() {
        assert_eq!(sin_codigo(""), "");
        assert!(parrafos("").is_empty());
        assert!(puntos_enlaces("").is_empty());
        let (det, _) = ortografia("");
        assert!(det.is_empty());
        let d = densidad("", Some("feynman"));
        assert_eq!(d.get("parrafos").and_then(Json::as_i64), Some(0));
        let t = tonos("");
        assert_eq!(t.get("distintos").and_then(Json::as_i64), Some(0));
        match emojis("").get("indice") {
            Some(Json::Obj(o)) => assert!(o.is_empty()),
            _ => panic!("sin índice"),
        }
        let enorme = "á 😀 ".repeat(20_000);
        let _ = ortografia(&enorme);
        let _ = puntos_enlaces(&enorme);
    }

}

//! validar_publicacion.rs · el molde de La Bandita, ejecutado.
//!
//! Qué hace : valida una publicación (o parte de ella) contra el molde mejorado y
//!            devuelve 0 solo si pasa todas las comprobaciones; si no, 1 y dice cuál.
//! Qué no hace: no reescribe la pieza ni juzga su contenido; comprueba forma y honestidad.
//!
//! Comprobaciones (cada una se mide, no se supone):
//!   C1  cabecera: «Publicación NN» con NN de dos dígitos y una fecha de corte en palabras.
//!   C2  mapa de la guía (🗺️) presente con 5 a 12 secciones; C2b sin prometer secciones falsas.
//!   C3  «En una página» presente.
//!   C4  FAQ: entre 6 y 12 preguntas.
//!   C5  firma textual exacta: «La Bandita informa a partir de fuentes fechadas.»
//!   C6  el meme va antes de la firma.
//!   C7  remate propio después de la firma.
//!   C8  fichas: todo «★N» va acompañado de URL, versión con fecha y licencia en su misma ficha.
//!   C9  sin superlativos prohibidos ni autoridad vacía.
//!   C10 sin promesas de vigilancia sin mecanismo («te avisaré», «estaré pendiente»).
//!   C11 enlaces: toda URL del cuerpo aparece en la sección de enlaces y viceversa.
//!   C12 longitud dentro del tope de la casa.
//!   C13 sin meta-comentarios del proceso («aquí va un dato importante»).
//!   C14 mínimo de la casa (solo si se pide: la regla es de publicación, no de forma).
//!   C15 notas al pie con fecha.
//!   C16 rango de plataforma (WhatsApp / Facebook) solo si se nombra.
//!   C17 las secciones nuevas obligatorias del molde (2026-12-15).
//!   C22 versiones Meta: ningún token con forma de dominio.
//!
//! Uso: validar_publicacion PIEZA.md [whatsapp|facebook|archivo] [--minimo N] [--maximo N] [--json]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

pub const FIRMA: &str = "La Bandita informa a partir de fuentes fechadas.";

const PROHIBIDAS: [&str; 11] = [
    "la mejor para todos",
    "imprescindible",
    "100% segur",
    "todo el mundo sabe",
    "según expertos",
    "revolucionari",
    "sin precedentes",
    "game changer",
    "el único que necesitas",
    "nadie te cuenta",
    "lo que no quieren que sepas",
];
const PROMESAS: [&str; 4] = ["te avisaré", "estaré pendiente", "te mantendré informad", "prometo vigilar"];
const META: [&str; 5] = ["aquí va", "como te decía", "en este punto del proceso", "nota del modelo", "he generado"];
const MESES: [&str; 12] = [
    "enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre",
    "noviembre", "diciembre",
];
const TLDS: [&str; 16] = ["io", "com", "org", "net", "dev", "app", "moe", "wiki", "xyz", "store", "gg", "tv", "me", "co", "sh", "md"];

fn es_palabra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn empieza_con(cs: &[char], i: usize, s: &str) -> bool {
    let mut j = i;
    for c in s.chars() {
        if j >= cs.len() || cs[j] != c {
            return false;
        }
        j += 1;
    }
    true
}

/// Busca `frase` sin distinguir mayúsculas y con límites de palabra en los extremos.
fn buscar_palabra(texto: &str, frase: &str) -> Option<String> {
    let t = texto.to_lowercase();
    let f = frase.to_lowercase();
    let mut desde = 0;
    while let Some(pos) = t[desde..].find(&f) {
        let i = desde + pos;
        let j = i + f.len();
        let antes = t[..i].chars().next_back().map_or(true, |c| !es_palabra(c));
        let despues = t[j..].chars().next().map_or(true, |c| !es_palabra(c));
        if antes && despues {
            return Some(frase.to_string());
        }
        desde = i + f.chars().next().map_or(1, |c| c.len_utf8());
    }
    None
}

fn contar_lineas_hash(linea: &str) -> usize {
    linea.chars().take_while(|c| *c == '#').count().min(7)
}

fn es_titulo(linea: &str) -> bool {
    let n = contar_lineas_hash(linea);
    (1..=6).contains(&n)
}

fn es_titulo_espacio(linea: &str) -> bool {
    let n = contar_lineas_hash(linea);
    (1..=6).contains(&n) && linea[n..].starts_with(' ')
}

/// Extrae las URLs igual que `https?://[^\s)\]>\"'\`]+`.
pub fn extraer_urls(texto: &str) -> Vec<String> {
    let mut salida = Vec::new();
    let mut i = 0;
    while i < texto.len() {
        let resto = &texto[i..];
        let inicio = if resto.starts_with("https://") {
            Some(i + 8)
        } else if resto.starts_with("http://") {
            Some(i + 7)
        } else {
            None
        };
        if let Some(mut j) = inicio {
            while j < texto.len() {
                let c = texto[j..].chars().next().unwrap();
                if c.is_whitespace() || matches!(c, ')' | ']' | '>' | '"' | '\'' | '`') {
                    break;
                }
                j += c.len_utf8();
            }
            if j > inicio.unwrap() {
                salida.push(texto[i..j].to_string());
            }
            i = j;
        } else {
            i += texto[i..].chars().next().unwrap().len_utf8();
        }
    }
    salida
}

/// Quita los bloques ```…``` (no codicioso, también en varias líneas).
pub fn quitar_bloques_codigo(texto: &str) -> String {
    let mut salida = String::new();
    let mut resto = texto;
    loop {
        match resto.find("```") {
            None => {
                salida.push_str(resto);
                break;
            }
            Some(a) => {
                salida.push_str(&resto[..a]);
                let tras = &resto[a + 3..];
                match tras.find("```") {
                    None => {
                        salida.push_str(&resto[a..]);
                        break;
                    }
                    Some(b) => resto = &tras[b + 3..],
                }
            }
        }
    }
    salida
}

fn rstrip_urlish(u: &str) -> &str {
    u.trim_end_matches(['.', ',', ';', ':'])
}

/// La fecha de corte en palabras: `\b\d{1,2} de MES de \d{4}\b`.
fn tiene_fecha_completa(texto: &str) -> bool {
    let cs: Vec<char> = texto.chars().collect();
    let low: Vec<char> = cs.iter().map(|c| c.to_lowercase().next().unwrap_or(*c)).collect();
    for i in 0..low.len() {
        if i > 0 && es_palabra(low[i - 1]) {
            continue;
        }
        if !low[i].is_ascii_digit() {
            continue;
        }
        let mut j = i;
        while j < low.len() && low[j].is_ascii_digit() {
            j += 1;
        }
        if j - i > 2 || !empieza_con(&low, j, " de ") {
            continue;
        }
        let k = j + 4;
        let Some(mes) = MESES.iter().find(|m| empieza_con(&low, k, m)) else { continue };
        let fin_mes = k + mes.chars().count();
        if !empieza_con(&low, fin_mes, " de ") {
            continue;
        }
        let a = fin_mes + 4;
        let mut b = a;
        while b < low.len() && low[b].is_ascii_digit() {
            b += 1;
        }
        if b - a == 4 && (b == low.len() || !es_palabra(low[b])) {
            return true;
        }
    }
    false
}

/// `\((\d{1,2}[- ][A-Za-z0-9]{2,10})\)|\b\d{4}-\d{2}-\d{2}\b` dentro de una línea.
fn tiene_version_fecha(linea: &str) -> bool {
    let cs: Vec<char> = linea.chars().collect();
    for i in 0..cs.len() {
        // (dd-mm) o (dd mes)
        if cs[i] == '(' {
            let mut j = i + 1;
            let mut nd = 0;
            while j < cs.len() && cs[j].is_ascii_digit() && nd < 2 {
                j += 1;
                nd += 1;
            }
            if nd >= 1 && j < cs.len() && (cs[j] == '-' || cs[j] == ' ') {
                j += 1;
                let mut na = 0;
                while j < cs.len() && cs[j].is_ascii_alphanumeric() && na < 10 {
                    j += 1;
                    na += 1;
                }
                if na >= 2 && j < cs.len() && cs[j] == ')' {
                    return true;
                }
            }
        }
        // fecha ISO con límites
        if cs[i].is_ascii_digit() && (i == 0 || !es_palabra(cs[i - 1])) {
            let resto: String = cs[i..].iter().collect();
            let b = resto.as_bytes();
            if b.len() >= 10
                && b[..4].iter().all(u8::is_ascii_digit)
                && b[4] == b'-'
                && b[5..7].iter().all(u8::is_ascii_digit)
                && b[7] == b'-'
                && b[8..10].iter().all(u8::is_ascii_digit)
                && (b.len() == 10 || !es_palabra(cs[i + 10]))
            {
                return true;
            }
        }
    }
    false
}

fn mapa_secciones(texto: &str) -> Option<Vec<String>> {
    let marca = "🗺️";
    let pos = texto.find(marca)?;
    let tras = &texto[pos + marca.len()..];
    let fin_linea = tras.find('\n')?;
    let resto = &tras[fin_linea + 1..];
    let fin = resto.find("\n\n").unwrap_or(resto.len());
    let bloque = &resto[..fin];
    let mut secciones = Vec::new();
    for linea in bloque.lines() {
        let p = match (linea.find("├──"), linea.find("└──")) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
        if let Some(p) = p {
            let s = linea[p + 3..].trim_start();
            if !s.is_empty() {
                secciones.push(s.to_string());
            }
        }
    }
    Some(secciones)
}

/// Normaliza como `re.sub(r"[^\wáéíóúñü ]", " ", s)`: solo letras/dígitos/guion bajo y espacios.
fn normaliza(s: &str) -> String {
    s.chars()
        .map(|c| if es_palabra(c) || c == ' ' { c } else { ' ' })
        .collect()
}

fn titulos_normalizados(texto: &str) -> String {
    let mut titulos = String::new();
    for linea in texto.lines() {
        let n = contar_lineas_hash(linea);
        if (1..=6).contains(&n) {
            let resto = linea[n..].trim_start();
            if !resto.is_empty() {
                titulos.push_str(resto);
                titulos.push(' ');
            }
        }
    }
    normaliza(&titulos.to_lowercase())
}

fn seccion_faq(texto: &str) -> Option<String> {
    let mut off = 0;
    let mut inicio: Option<usize> = None;
    for linea in texto.split('\n') {
        if inicio.is_none() {
            if es_titulo(linea)
                && (linea.contains("Preguntas frecuentes") || linea.contains("preguntas frecuentes"))
            {
                inicio = Some(off + linea.len() + 1);
            }
        } else if es_titulo_espacio(linea) {
            return Some(texto[inicio.unwrap()..off].to_string());
        }
        off += linea.len() + 1;
    }
    inicio.map(|i| texto[i..].to_string())
}

fn cuenta_preguntas(sec: &str) -> usize {
    let mut n = 0;
    for linea in sec.split('\n') {
        let mut cuenta = false;
        if let Some(q) = linea.rfind('?') {
            let resto = &linea[q + 1..];
            let r = resto.trim_start();
            let r = r.strip_prefix("**").unwrap_or(r);
            if r.chars().all(char::is_whitespace) {
                cuenta = true;
            }
        }
        if !cuenta && linea.starts_with("**") && linea.contains("?**") {
            cuenta = true;
        }
        if cuenta {
            n += 1;
        }
    }
    n
}

/// Meme de dos líneas (empiezan por «-» o «—») antes de la firma.
fn hay_meme(texto: &str) -> bool {
    let lineas: Vec<&str> = texto.split('\n').collect();
    let es_marca = |l: &str| {
        let t = l.trim_start();
        t.starts_with('-') || t.starts_with('—')
    };
    lineas.windows(2).any(|w| es_marca(w[0]) && es_marca(w[1]))
}

/// `\d{1,2}[- ]\w{3}` | `\d{4}-\d{2}-\d{2}` | `de \w+ de \d{4}` en una nota.
fn fecha_en_nota(s: &str) -> bool {
    let cs: Vec<char> = s.chars().collect();
    for i in 0..cs.len() {
        // ISO
        if i + 10 <= cs.len()
            && cs[i..i + 4].iter().all(|c| c.is_ascii_digit())
            && cs[i + 4] == '-'
            && cs[i + 5..i + 7].iter().all(|c| c.is_ascii_digit())
            && cs[i + 7] == '-'
            && cs[i + 8..i + 10].iter().all(|c| c.is_ascii_digit())
        {
            return true;
        }
        // 14-dic / 14 dic
        if cs[i].is_ascii_digit() {
            let mut j = i;
            while j < cs.len() && cs[j].is_ascii_digit() && j - i < 2 {
                j += 1;
            }
            if j - i >= 1 && j < cs.len() && (cs[j] == '-' || cs[j] == ' ') {
                let k = j + 1;
                let mut w = 0;
                while k + w < cs.len() && es_palabra(cs[k + w]) {
                    w += 1;
                }
                if w >= 3 {
                    return true;
                }
            }
        }
        // de diciembre de 2026
        if empieza_con(&cs, i, "de ") {
            let mut j = i + 3;
            let mut w = 0;
            while j < cs.len() && es_palabra(cs[j]) {
                j += 1;
                w += 1;
            }
            if w >= 1 && empieza_con(&cs, j, " de ") {
                let a = j + 4;
                let mut b = a;
                while b < cs.len() && cs[b].is_ascii_digit() {
                    b += 1;
                }
                if b - a == 4 {
                    return true;
                }
            }
        }
    }
    false
}

fn meta_sin_enlaces(texto: &str) -> bool {
    texto.lines().any(|l| {
        l.strip_prefix("##")
            .map(|r| !r.starts_with('#') && r.trim_start().starts_with("📤 Compartir sin enlaces"))
            .unwrap_or(false)
    })
}

/// Primer token con forma de dominio (`\w+(\.\w+)*\.(tld)`), sin distinguir mayúsculas.
fn primer_dominio(texto: &str) -> Option<String> {
    let cs: Vec<char> = texto.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if es_palabra(cs[i]) || cs[i] == '.' {
            let ini = i;
            while i < cs.len() && (es_palabra(cs[i]) || cs[i] == '.') {
                i += 1;
            }
            let span: String = cs[ini..i].iter().collect();
            let segs: Vec<&str> = span.split('.').collect();
            for k in (1..segs.len()).rev() {
                let tld = segs[k].to_lowercase();
                if TLDS.contains(&tld.as_str())
                    && segs[..=k].iter().all(|s| !s.is_empty())
                {
                    return Some(segs[..=k].join("."));
                }
            }
        } else {
            i += 1;
        }
    }
    None
}

pub fn validar(texto: &str, plataforma: &str, minimo: Option<usize>, maximo: usize) -> Vec<String> {
    let mut fallos: Vec<String> = Vec::new();

    // C1 cabecera
    match texto.find("Publicación") {
        None => fallos.push("C1: falta la cabecera «Publicación NN»".into()),
        Some(pos) => {
            let tras = &texto[pos + "Publicación".len()..];
            let dig: String = tras.trim_start().chars().take_while(char::is_ascii_digit).collect();
            if dig.is_empty() {
                fallos.push("C1: falta la cabecera «Publicación NN»".into());
            } else if dig.chars().count() != 2 {
                fallos.push(format!("C1: el número {dig} no tiene dos dígitos"));
            }
        }
    }
    let cabecera: String = texto.chars().take(400).collect();
    if !tiene_fecha_completa(&cabecera) {
        fallos.push("C1: falta la fecha de corte en palabras en la cabecera".into());
    }

    // C2 mapa
    match mapa_secciones(texto) {
        None => fallos.push("C2: falta el mapa de la guía (🗺️)".into()),
        Some(secciones) => {
            if !(5..=12).contains(&secciones.len()) {
                fallos.push(format!("C2: el mapa tiene {} secciones (se exigen 5 a 12)", secciones.len()));
            }
            let titulos = titulos_normalizados(texto);
            for s in &secciones {
                let limpio = normaliza(&s.to_lowercase());
                let limpio = limpio.trim();
                let palabras: Vec<&str> = limpio.split_whitespace().filter(|p| p.chars().count() > 2).collect();
                let base = |p: &str| -> String {
                    if p.chars().count() > 4 && p.ends_with('s') {
                        p[..p.len() - 1].to_string()
                    } else {
                        p.to_string()
                    }
                };
                if !palabras.is_empty() && !palabras.iter().all(|p| titulos.contains(&base(p))) {
                    fallos.push(format!("C2b: el mapa promete «{}» y no hay sección con ese título", s.trim()));
                    break;
                }
            }
        }
    }

    // C3 en una página
    if !texto.contains("En una página") && !texto.contains("⚡ En una página") {
        fallos.push("C3: falta la sección «En una página»".into());
    }

    // C4 FAQ
    match seccion_faq(texto) {
        None => fallos.push("C4: falta la sección de preguntas frecuentes".into()),
        Some(sec) => {
            let n = cuenta_preguntas(&sec);
            if !(6..=12).contains(&n) {
                fallos.push(format!("C4: {n} preguntas en FAQ (se exigen 6 a 12)"));
            }
        }
    }

    // C5 firma
    let pos_firma: Option<usize> = texto.find(FIRMA);
    if pos_firma.is_none() {
        fallos.push("C5: falta la firma textual exacta".into());
    }

    // C6 meme antes de la firma
    let antes = match pos_firma {
        Some(p) if p > 0 => &texto[..p],
        _ => texto,
    };
    if !hay_meme(antes) {
        fallos.push("C6: no se encontró el meme de dos líneas antes de la firma".into());
    }

    // C7 remate después de la firma
    if let Some(p) = pos_firma {
        if p > 0 {
            let resto = texto[p + FIRMA.len()..].trim();
            if resto.chars().count() < 20 {
                fallos.push("C7: falta el remate propio después de la firma".into());
            }
        }
    }

    // C8 fichas
    let mut estrellas = Vec::new();
    let mut i = 0;
    while i < texto.len() {
        let c = texto[i..].chars().next().unwrap();
        if c == '★' {
            if let Some(d) = texto[i + c.len_utf8()..].chars().next() {
                if d.is_ascii_digit() {
                    estrellas.push(i);
                }
            }
        }
        i += c.len_utf8();
    }
    for ini_estrella in estrellas {
        let ini = texto[..ini_estrella].rfind('\n').map_or(0, |p| p + 1);
        let fin = texto[ini_estrella..].find('\n').map_or(texto.len(), |p| ini_estrella + p);
        let ventana = &texto[ini..fin];
        if !ventana.contains("http") || !tiene_version_fecha(ventana) {
            fallos.push("C8: hay un ★N sin URL o sin versión con fecha en su ficha".into());
            break;
        }
        let bajo = ventana.to_lowercase();
        let licencias = ["licencia", "gpl", "mit", "apache", "agpl", "mpl", "bsd", "propietari", "sin licencia"];
        if !licencias.iter().any(|l| bajo.contains(l)) {
            fallos.push("C8: hay un ★N sin licencia en su ficha".into());
            break;
        }
    }

    // C9 prohibidas
    for p in PROHIBIDAS {
        if let Some(m) = buscar_palabra(texto, p) {
            fallos.push(format!("C9: expresión prohibida «{m}»"));
            break;
        }
    }

    // C10 promesas
    for p in PROMESAS {
        if let Some(m) = buscar_palabra(texto, p) {
            fallos.push(format!("C10: promesa de vigilancia sin mecanismo «{m}»"));
            break;
        }
    }

    // C11 enlaces
    let sin_codigo = quitar_bloques_codigo(texto);
    let cuerpo: BTreeSet<String> =
        extraer_urls(&sin_codigo).iter().map(|u| rstrip_urlish(u).to_string()).collect();
    let mut seccion: Option<&str> = None;
    let mut off = 0;
    for linea in texto.split('\n') {
        if es_titulo(linea) && linea.contains("Enlaces") {
            seccion = Some(&texto[off + linea.len() + 1..]);
            break;
        }
        off += linea.len() + 1;
    }
    if let Some(sec) = seccion {
        let lista: BTreeSet<String> =
            extraer_urls(sec).iter().map(|u| rstrip_urlish(u).to_string()).collect();
        let solo_cuerpo = cuerpo.difference(&lista).count();
        let solo_lista = lista.difference(&cuerpo).count();        if solo_cuerpo > 0 {
            fallos.push(format!("C11: {solo_cuerpo} URL del cuerpo no están en la sección de enlaces"));
        }
        if solo_lista > 0 {
            fallos.push(format!("C11: {solo_lista} URL de la sección de enlaces no están en el cuerpo"));
        }
    } else if !cuerpo.is_empty() {
        fallos.push("C11: hay URLs pero no hay sección de enlaces".into());
    }

    // C12 máximo de la casa · C16 rango de plataforma
    let n = texto.chars().count();
    if n > maximo {
        fallos.push(format!("C12: {n} caracteres superan el máximo de la casa ({maximo})"));
    }
    let tramo = match plataforma {
        "whatsapp" => Some((50000, 84000)),
        "facebook" => Some((50000, 65000)),
        _ => None,
    };
    if let Some((min_p, max_p)) = tramo {
        if n > max_p {
            fallos.push(format!("C16: {n} caracteres superan el máximo de {plataforma} ({max_p}): parte la pieza"));
        } else if n < min_p {
            fallos.push(format!("C16: {n} caracteres no llegan al mínimo de {plataforma} ({min_p})"));
        }
    }

    // C14 mínimo de la casa
    if let Some(min) = minimo {
        if min > 0 && n < min {
            fallos.push(format!("C14: {n} caracteres, por debajo del mínimo de la casa ({min})"));
        }
    }

    // C17 secciones nuevas obligatorias
    for sec in ["Lo que se probó", "Veredicto", "Huecos declarados", "Actualización"] {
        let sec_low = sec.to_lowercase();
        let presente = texto.lines().any(|l| {
            let h = contar_lineas_hash(l);
            (1..=6).contains(&h) && l.to_lowercase().contains(&sec_low)
        });
        if !presente {
            fallos.push(format!("C17: falta la sección obligatoria «{sec}»"));
        }
    }

    // C22 versiones Meta
    if meta_sin_enlaces(texto) {
        if let Some(d) = primer_dominio(texto) {
            fallos.push(format!("C22: token con forma de dominio en versión Meta: «{d}»"));
        }
    }

    // C13 meta
    for p in META {
        if let Some(m) = buscar_palabra(texto, p) {
            fallos.push(format!("C13: meta-comentario del proceso «{m}»"));
            break;
        }
    }

    // C15 notas al pie
    for linea in texto.lines() {
        let low = linea.to_lowercase();
        let empieza = low.starts_with("**nota ");
        let tipo = empieza
            && ["del corte", "de corrección", "de verificación", "de mudanza", "pendiente"]
                .iter()
                .any(|t| low["**nota ".len()..].starts_with(t));
        if tipo && !fecha_en_nota(linea) {
            let recorte: String = linea.chars().take(60).collect();
            fallos.push(format!("C15: nota al pie sin fecha: «{recorte}…»"));
            break;
        }
    }

    fallos
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn main() -> ExitCode {
    let mut argv: Vec<String> = std::env::args().skip(1).collect();
    let as_json = argv.iter().any(|a| a == "--json");
    argv.retain(|a| a != "--json");
    let mut minimo: Option<usize> = Some(50000);
    let mut maximo: usize = 84000;
    if let Some(i) = argv.iter().position(|a| a == "--minimo") {
        if i + 1 < argv.len() {
            minimo = argv[i + 1].parse().ok();
        }
        argv.drain(i..=(i + 1).min(argv.len() - 1));
    }
    if let Some(i) = argv.iter().position(|a| a == "--maximo") {
        if i + 1 < argv.len() {
            maximo = argv[i + 1].parse().unwrap_or(84000);
        }
        argv.drain(i..=(i + 1).min(argv.len() - 1));
    }
    if argv.is_empty() {
        println!("uso: validar_publicacion PIEZA.md [whatsapp|facebook|archivo] [--minimo N] [--maximo N] [--json]");
        return ExitCode::from(2);
    }
    let ruta = Path::new(&argv[0]);
    if !ruta.exists() {
        println!("no existe: {}", ruta.display());
        return ExitCode::from(2);
    }
    let plataforma = argv.get(1).map(String::as_str).unwrap_or("archivo");
    let texto = match fs::read_to_string(ruta) {
        Ok(t) => t,
        Err(e) => {
            println!("no se pudo leer {}: {e}", ruta.display());
            return ExitCode::from(2);
        }
    };
    let fallos = validar(&texto, plataforma, minimo, maximo);
    let nombre = ruta.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    if as_json {
        let mut items = String::new();
        if fallos.is_empty() {
            items.push_str("[]");
        } else {
            items.push_str("[\n");
            for (k, f) in fallos.iter().enumerate() {
                items.push_str(&format!("  \"{}\"{}", json_escape(f), if k + 1 < fallos.len() { ",\n" } else { "\n" }));
            }
            items.push(']');
        }
        println!(
            "{{\n \"pieza\": \"{}\",\n \"caracteres\": {},\n \"plataforma\": \"{}\",\n \"estado\": \"{}\",\n \"fallos\": {}\n}}",
            json_escape(&nombre),
            texto.chars().count(),
            json_escape(plataforma),
            if fallos.is_empty() { "VERDE" } else { "ROJO" },
            items
        );
        return ExitCode::from(if fallos.is_empty() { 0 } else { 1 });
    }
    println!("{nombre}: {} caracteres · plataforma {plataforma}", texto.chars().count());
    if fallos.is_empty() {
        println!("VERDE: todas las comprobaciones del molde pasan");
        return ExitCode::from(0);
    }
    for f in &fallos {
        println!("  ROJO  {f}");
    }
    ExitCode::from(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieza(extra: &str, firma: bool, url: &str) -> String {
        let faq: String = (1..=6)
            .map(|i| format!("**¿Pregunta {i}?** Respuesta honesta {i}."))
            .collect::<Vec<_>>()
            .join("\n");
        let firm = if firma { FIRMA } else { "Gracias por leer." };
        format!(
            "Publicación 07 — Prueba del molde\n\
             \n\
             La Bandita · 13 de diciembre de 2026\n\
             \n\
             🗺️ Mapa de esta guía\n\
             \n\
             ├── ⚡ En una página\n\
             ├── 🏪 Tiendas\n\
             ├── 📊 Datos\n\
             ├── ❓ Preguntas frecuentes\n\
             └── 🔗 Enlaces\n\
             \n\
             # ⚡ En una página\n\
             \n\
             Esta pieza prueba el molde. Define, da alcance y delimita lo que no cubre.\n\
             \n\
             # 🏪 Tiendas\n\
             \n\
             **App** ★12 · {url} · v1.2 (2026-12-01) · GPL-3.0 · \"una descripción citada\".\n\
             \n\
             # 📊 Datos\n\
             \n\
             Datos medidos para la prueba.\n\
             \n\
             # 🧪 Lo que se probó\n\
             \n\
             Esta prueba se ejecuta de verdad.\n\
             \n\
             # ⚖️ Veredicto\n\
             \n\
             Apto: el molde pasa.\n\
             \n\
             # 🕳️ Huecos declarados\n\
             \n\
             Ninguno en la prueba.\n\
             \n\
             # 🔁 Actualización\n\
             \n\
             Se mide al corte del 13-dic.\n\
             \n\
             {extra}\n\
             \n\
             # ❓ Preguntas frecuentes\n\
             \n\
             {faq}\n\
             \n\
             # 🔗 Enlaces\n\
             \n\
             - {url}\n\
             \n\
             —¿Y cuál vale?\n\
             —El que amaneció con release nueva.\n\
             \n\
             {firm}\n\
             \n\
             Remate propio: la prueba de hoy vale más que la promesa de mañana.\n"
        )
    }

    fn buena() -> String {
        pieza("", true, "https://ejemplo.org/app")
    }

    #[test]
    fn la_pieza_buena_pasa() {
        assert_eq!(validar(&buena(), "archivo", None, 84000), Vec::<String>::new());
    }

    #[test]
    fn la_firma_cambiada_se_caza() {
        let f = validar(&pieza("", false, "https://ejemplo.org/app"), "archivo", None, 84000);
        assert!(f.iter().any(|x| x.starts_with("C5")), "{f:?}");
    }

    #[test]
    fn la_expresion_prohibida_se_caza() {
        let f = validar(&pieza("Es imprescindible y la mejor para todos.", true, "https://ejemplo.org/app"), "archivo", None, 84000);
        assert!(f.iter().any(|x| x.starts_with("C9")), "{f:?}");
    }

    #[test]
    fn la_frase_normal_no_se_caza() {
        // «la mejor ayuda posible» es español normal: no es un superlativo de marketing
        let f = validar(&pieza("Escribe la mejor ayuda posible, con calma.", true, "https://ejemplo.org/app"), "archivo", None, 84000);
        assert!(!f.iter().any(|x| x.starts_with("C9")), "{f:?}");
    }

    #[test]
    fn la_promesa_de_vigilancia_se_caza() {
        let f = validar(&pieza("Te avisaré cuando salga la próxima versión.", true, "https://ejemplo.org/app"), "archivo", None, 84000);
        assert!(f.iter().any(|x| x.starts_with("C10")), "{f:?}");
    }

    #[test]
    fn el_enlace_fuera_de_lista_se_caza() {
        let f = validar(&pieza("Mira también https://otro-sitio.org/x", true, "https://ejemplo.org/app"), "archivo", None, 84000);
        assert!(f.iter().any(|x| x.starts_with("C11")), "{f:?}");
    }

    #[test]
    fn el_numero_de_un_digito_se_caza() {
        let f = validar(&buena().replace("Publicación 07", "Publicación 7"), "archivo", None, 84000);
        assert!(f.iter().any(|x| x.starts_with("C1")), "{f:?}");
    }

    #[test]
    fn el_rango_de_facebook_se_caza() {
        // Facebook: 50.000–65.000. 70k se pasa; 55k entra.
        let pasado = format!("{}{}", buena(), "relleno ".repeat(9000));
        assert!(validar(&pasado, "facebook", None, 84000).iter().any(|x| x.starts_with("C16")),
                "en Facebook, pasar de 65.000 debe señalarse");
        let vale = format!("{}{}", buena(), "x ".repeat(27000)); // ~55.000 caracteres
        assert!(!validar(&vale, "facebook", None, 84000).iter().any(|x| x.starts_with("C16")),
                "una pieza de ~55.000 no debe señalarse en Facebook");
        assert!(!validar(&pasado, "archivo", None, 84000).iter().any(|x| x.starts_with("C16")),
                "sin plataforma no se aplica C16");
    }

    #[test]
    fn el_maximo_de_la_casa_se_caza() {
        let enorme = format!("{}{}", buena(), "x".repeat(84000));
        assert!(validar(&enorme, "archivo", None, 84000).iter().any(|x| x.starts_with("C12")),
                "el máximo de la casa debe morder");
    }

    #[test]
    fn las_secciones_nuevas_son_obligatorias() {
        let f = validar(&buena().replace("# ⚖️ Veredicto", "# Otra cosa"), "archivo", None, 84000);
        assert!(f.iter().any(|x| x.starts_with("C17")), "falta Veredicto y debe fallar");
    }

    #[test]
    fn la_version_meta_no_puede_llevar_dominios() {
        let meta = "# T\n\n## 📤 Compartir sin enlaces\n\nSe cita Dispatchers.IO y f-droid.org.\n";
        let f = validar(meta, "archivo", None, 84000);
        assert!(f.iter().any(|x| x.starts_with("C22")), "{f:?}");
        let limpia = "# T\n\n## 📤 Compartir sin enlaces\n\nSe cita el hilo de entrada/salida y F-Droid.\n";
        let f = validar(limpia, "archivo", None, 84000);
        assert!(!f.iter().any(|x| x.starts_with("C22")), "sin dominios no debe fallar");
    }

    #[test]
    fn el_mapa_que_promete_lo_que_no_hay_se_caza() {
        let rota = buena().replace("├── 📊 Datos", "├── 🧪 Sección fantasma");
        let f = validar(&rota, "archivo", None, 84000);
        assert!(f.iter().any(|x| x.starts_with("C2b")), "{f:?}");
    }

    #[test]
    fn la_nota_al_pie_sin_fecha_se_caza() {
        let f = validar(&format!("{}\n**Nota pendiente:** algo sin fecha.\n", buena()), "archivo", None, 84000);
        assert!(f.iter().any(|x| x.starts_with("C15")), "{f:?}");
    }

    #[test]
    fn la_entrada_vacia_no_panica_y_declara_fallos() {
        let f = validar("", "archivo", None, 84000);
        assert!(!f.is_empty(), "una pieza vacía no puede salir VERDE");
    }

    #[test]
    fn un_texto_enorme_multibyte_no_panica() {
        // 200.000 caracteres acentuados (400.000 bytes): los índices de bytes del código
        // no deben confundir bytes con caracteres.
        let t = "á".repeat(200_000);
        let f = validar(&t, "whatsapp", None, 84000);
        assert!(f.iter().any(|x| x.starts_with("C12") || x.starts_with("C16")), "debe avisar de longitud");
    }

    #[test]
    fn unicode_en_todas_las_secciones_no_panica() {
        let t = "# Publicación 07 · 🐳 áéíóú ñ\n\nLa Bandita · 13 de diciembre de 2026\n\n\
                 🗺️ Mapa de esta guía\n\n├── ⚡ En una página\n├── ❓ Preguntas frecuentes\n└── 🔗 Enlaces\n\n\
                 # ⚡ En una página\n\nTexto con 😀 emoji y 中文 y Марина.\n\n\
                 # ❓ Preguntas frecuentes\n\n**¿Pregunta 1?** Sí.\n\n\
                 # 🔗 Enlaces\n\n- https://ñandú.org/á\n\nMIT, GPL-3.0 y ★12 · AGPL-3.0\n\n\
                 La Bandita informa a partir de fuentes fechadas.\n\nRemate propio suficientemente largo.\n";
        let _ = validar(t, "archivo", None, 84000); // el criterio es que no entre en pánico
    }

    #[test]
    fn la_nota_al_pie_con_fecha_pasa() {
        let f = validar(&format!("{}\n**Nota del corte (14-dic):** algo con fecha.\n", buena()), "archivo", None, 84000);
        assert!(!f.iter().any(|x| x.starts_with("C15")), "{f:?}");
    }
}

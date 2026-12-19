//! generar_variantes.rs · crea las tres variantes de una publicación, adaptándose a su contenido.
//!
//! Qué hace : lee una publicación y genera:
//!   -META.md    · cero enlaces (política de Meta) + sección de compartir generada con
//!                 los nombres de los dominios que ESA pieza citaba, recortada al tope
//!                 medido de la plataforma si hace falta (recortar_meta).
//!   -PRIVADA.md · solo los enlaces de confianza (SEGURO) del clasificador; el resto
//!                 se citan por nombre, con nota de cuántos quedaron fuera.
//!   La pública es el original: no se toca.
//! Qué no hace: no copia una plantilla fija: cada variante se calcula del texto de la pieza.
//!   No imprime secretos. No modifica la original.
//! Uso: generar_variantes PIEZA.md [--forzar]

mod comun;
#[path = "recortar_meta.rs"]
mod recortar_meta;
#[path = "validar_publicacion.rs"]
mod validar_publicacion;

use comun::clasifica;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

const NOMBRES_DOMINIO: &[(&str, &str)] = &[
    ("github.io", "GitHub Pages"),
    ("github.com", "GitHub"),
    ("gitlab.com", "GitLab"),
    ("codeberg.org", "Codeberg"),
    ("f-droid.org", "F-Droid"),
    ("wikidata.org", "Wikidata"),
    ("musicbrainz.org", "MusicBrainz"),
    ("developer.mozilla.org", "MDN"),
    ("python.org", "Python"),
    ("fmhy.net", "FMHY"),
    ("dispatchers.io", "el hilo de entrada/salida"),
    ("dispatchers.main", "el hilo principal"),
    ("android.com", "Android"),
    ("google.com", "Google"),
    ("youtube.com", "YouTube"),
    ("reddit.com", "Reddit"),
    ("discord.gg", "Discord"),
    ("discord.com", "Discord"),
    ("theindex.moe", "The Index"),
    ("wotaku.wiki", "Wotaku"),
    ("everythingmoe.com", "EverythingMoe"),
    ("privateers.wiki", "Privateers"),
    ("thewiki.moe", "The Wiki"),
    ("rentry.org", "Rentry"),
    ("rentry.co", "Rentry"),
    ("itch.io", "Itch"),
    ("archive.org", "Internet Archive"),
    ("kagi.com", "Kagi"),
    ("api.github.com", "la API de GitHub"),
    ("ooh.directory", "Ooh Directory"),
    ("indieblog.page", "IndieBlog"),
    ("theindex.fyi", "The Index"),
    ("forumdirectory.com", "Forum Directory"),
    ("ibiblio.org", "ibiblio"),
    ("deletedcity.net", "Deleted City"),
    ("href.cool", "href.cool"),
    ("ossinsight.io", "OSS Insight"),
    ("libhunt.com", "LibHunt"),
    ("bestofjs.org", "Best of JS"),
    ("opensustain.tech", "OpenSustain"),
    ("git.news", "Git News"),
    ("disroot.org", "Disroot"),
    ("riseup.net", "Riseup"),
    ("tchncs.de", "Tchncs"),
    ("systemli.org", "Systemli"),
    ("nolog.cz", "Nolog"),
    ("sr.ht", "sourcehut"),
];

pub fn nombre(u: &str) -> String {
    let sin_esquema = u
        .strip_prefix("https://")
        .or_else(|| u.strip_prefix("http://"))
        .unwrap_or(u);
    let sin_www = sin_esquema.strip_prefix("www.").unwrap_or(sin_esquema);
    sin_www.trim_end_matches(['.', ',', ';', ':']).to_string()
}

pub fn seccion_sin_enlaces(dominios: &[String]) -> String {
    let mut d: Vec<String> = dominios.to_vec();
    d.sort();
    d.dedup();
    let lista = if d.is_empty() { "ninguno".to_string() } else { d.join(", ") };
    format!(
        "## 📤 Compartir sin enlaces\n\nVersión sin enlaces para Meta. Recursos por nombre: {lista}. \
         Búscalos en tu buscador; la lista completa está en las versiones privada y pública."
    )
}

/// Sustituye cada URL por lo que devuelve `f`, como `URL.sub(f, texto)`.
pub fn sustituir_urls(texto: &str, f: &dyn Fn(&str) -> String) -> String {
    let mut out = String::new();
    let mut resto = texto;
    while let Some(pos) = resto.find("http") {
        // solo http:// o https://
        let cola = &resto[pos..];
        let es = cola.starts_with("http://") || cola.starts_with("https://");
        if !es {
            let sig = pos + 1;
            out.push_str(&resto[..sig]);
            resto = &resto[sig..];
            continue;
        }
        out.push_str(&resto[..pos]);
        let mut fin = pos;
        for c in cola.chars() {
            if c.is_whitespace() || matches!(c, ')' | ']' | '>' | '"' | '\'' | '`') {
                break;
            }
            fin += c.len_utf8();
        }
        let url = &resto[pos..fin];
        out.push_str(&f(url));
        resto = &resto[fin..];
    }
    out.push_str(resto);
    out
}

/// El token con forma de dominio más largo que empieza en `span` (o None).
fn dominio_en(span: &str) -> Option<String> {
    let segs: Vec<&str> = span.split('.').collect();
    for k in (1..segs.len()).rev() {
        let tld = segs[k].to_lowercase();
        if matches!(
            tld.as_str(),
            "io" | "com" | "org" | "net" | "dev" | "app" | "moe" | "wiki" | "xyz" | "store" | "gg" | "tv" | "me" | "co"
        ) && segs[..=k].iter().all(|s| !s.is_empty())
        {
            return Some(segs[..=k].join("."));
        }
    }
    None
}

pub fn neutraliza_dominios(texto: &str) -> String {
    let texto = texto.replace("Dispatchers.IO", "el hilo de entrada/salida").replace("Dispatchers.Main", "el hilo principal");
    let cs: Vec<char> = texto.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        if es_palabra_o_punto(cs[i]) {
            let ini = i;
            while i < cs.len() && es_palabra_o_punto(cs[i]) {
                i += 1;
            }
            let span: String = cs[ini..i].iter().collect();
            out.push_str(&neutraliza_span(&span));
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}

fn es_palabra_o_punto(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '.'
}

fn neutraliza_span(span: &str) -> String {
    let mut resto = span;
    let mut out = String::new();
    loop {
        match dominio_en(resto) {
            Some(dom) => {
                let bajo = dom.to_lowercase();
                let reemplazo = NOMBRES_DOMINIO
                    .iter()
                    .find(|(d, _)| *d == bajo)
                    .map(|(_, n)| n.to_string())
                    .unwrap_or_else(|| {
                        let etiqueta = bajo.split('.').next().unwrap_or("");
                        let mut cs = etiqueta.chars();
                        match cs.next() {
                            Some(p) => p.to_uppercase().collect::<String>() + cs.as_str(),
                            None => String::new(),
                        }
                    });
                out.push_str(&reemplazo);
                resto = &resto[dom.len()..];
            }
            None => {
                out.push_str(resto);
                break;
            }
        }
    }
    out
}

/// ~200 palabras/min español, ~6 caracteres por palabra.
pub fn tiempo_lectura(texto: &str) -> String {
    let n = texto.chars().count();
    let palabras = 1.max(n / 6);
    let minutos = 1.max(redondeo_half_even(palabras as f64 / 200.0) as u64);
    format!("⏱️ Tiempo estimado de lectura atenta: {minutos}–{} minutos", minutos + 3)
}

/// Python `round()`: mitad al par más cercano.
fn redondeo_half_even(x: f64) -> f64 {
    let f = x.floor();
    let d = x - f;
    if (d - 0.5).abs() < f64::EPSILON {
        if (f as i64) % 2 == 0 {
            f
        } else {
            f + 1.0
        }
    } else {
        x.round()
    }
}

pub fn anotar_tiempo(texto: &str) -> String {
    let linea = tiempo_lectura(texto);
    // ¿ya existe la línea?
    let mut off = 0;
    for l in texto.split('\n') {
        if l.starts_with("⏱️ Tiempo estimado de lectura atenta:") {
            let mut out = String::new();
            out.push_str(&texto[..off]);
            out.push_str(&linea);
            out.push_str(&texto[off + l.len()..]);
            return out;
        }
        off += l.len() + 1;
    }
    // insertar tras el primer título «# …»
    let mut off = 0;
    for l in texto.split('\n') {
        if l.starts_with("# ") {
            let fin = off + l.len();
            return format!("{}\n\n{linea}{}", &texto[..fin], &texto[fin..]);
        }
        off += l.len() + 1;
    }
    texto.to_string()
}

const PALABRAS_VACIAS: &[&str] = &[
    "una", "un", "el", "la", "los", "las", "de", "del", "y", "o", "en", "para", "por", "que", "con", "sin", "al",
    "lo", "su", "sus", "más", "como", "es", "son", "tu",
];

fn sin_acentos(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

pub fn hashtags(texto: &str) -> String {
    let titulo = texto
        .lines()
        .find(|l| l.starts_with("# "))
        .map(str::to_string)
        .unwrap_or_else(|| texto.chars().take(200).collect());
    let palabras: Vec<String> = titulo
        .split(|c: char| !(c.is_ascii_alphanumeric() || "ÁÉÍÓÚÑáéíóúñ".contains(c)))
        .filter(|w| w.chars().count() >= 4)
        .map(|w| w.to_lowercase())
        .collect();
    let mut etiquetas: Vec<String> = vec!["#LaBandita".into(), "#SoftwareLibre".into()];
    let mut vistos: Vec<String> = etiquetas.iter().map(|e| e.to_lowercase()).collect();
    for w in palabras {
        let w = sin_acentos(&w);
        if PALABRAS_VACIAS.contains(&w.as_str()) || w.chars().count() < 5 {
            continue;
        }
        let tag = format!("#{w}");
        if !vistos.contains(&tag) {
            etiquetas.push(tag.clone());
            vistos.push(tag);
        }
        if etiquetas.len() >= 8 {
            break;
        }
    }
    etiquetas.join(" ")
}

/// Rehace el mapa con las secciones que de verdad quedan (máx. 12).
pub fn rehacer_mapa(texto: &str) -> String {
    let titulos: Vec<&str> = texto
        .lines()
        .filter_map(|l| l.strip_prefix("## "))
        .filter(|t| !t.is_empty())
        .collect();
    let mut lineas: Vec<&str> = vec!["⚡ En una página"];
    lineas.extend(titulos.iter().filter(|t| !t.contains("En una página")).take(11).copied());
    let arbol: Vec<String> = lineas
        .iter()
        .enumerate()
        .map(|(i, t)| format!("{}{t}", if i < lineas.len() - 1 { "├── " } else { "└── " }))
        .collect();
    let nuevo = format!("🗺️ Mapa de esta guía\n\n{}\n\n", arbol.join("\n"));
    // re.sub(r"🗺️[^\n]*\n.*?\n\n", ..., count=1, flags=S)
    if let Some(pos) = texto.find('🗺') {
        let tras = &texto[pos..];
        if let Some(fin_linea) = tras.find('\n') {
            let resto = &tras[fin_linea + 1..];
            if let Some(fin) = resto.find("\n\n") {
                let total = pos + fin_linea + 1 + fin + 2;
                return format!("{}{nuevo}{}", &texto[..pos], &texto[total..]);
            }
        }
    }
    texto.to_string()
}

/// Reemplaza las secciones «🔗 Enlaces» / «📤 Compartir sin enlaces» por la nueva.
fn reemplazar_seccion(texto: &str, nueva: &str) -> String {
    let mut out = String::new();
    let mut off = 0;
    loop {
        let resto = &texto[off..];
        // inicio: línea exactamente «## 🔗 Enlaces» o «## 📤 Compartir sin enlaces»
        let mut inicio = None;
        let mut p = 0;
        for l in resto.split('\n') {
            if l == "## 🔗 Enlaces" || l == "## 📤 Compartir sin enlaces" {
                inicio = Some(p);
                break;
            }
            p += l.len() + 1;
        }
        let Some(ini) = inicio else {
            out.push_str(resto);
            break;
        };
        out.push_str(&resto[..ini]);
        let tras = &resto[ini..];
        let fin_linea = tras.find('\n').map(|x| x + 1).unwrap_or(tras.len());
        let cuerpo = &tras[fin_linea..];
        // fin: siguiente «## » al inicio de línea, o «\n---», o final
        let mut fin = cuerpo.len();
        let mut q = 0;
        for l in cuerpo.split('\n') {
            if l.starts_with("## ") {
                fin = q;
                break;
            }
            if l.starts_with("---") {
                fin = q.saturating_sub(1);
                break;
            }
            q += l.len() + 1;
        }
        out.push_str(nueva);
        off += ini + fin_linea + fin;
    }
    out
}

pub fn generar(pieza: &Path, forzar: bool) -> i32 {
    let Ok(texto) = fs::read_to_string(pieza) else {
        println!("no existe: {}", pieza.display());
        return 2;
    };
    let mut urls: Vec<String> = validar_publicacion::extraer_urls(&texto);
    urls.sort();
    urls.dedup();
    let categorias: Vec<(String, &'static str)> = urls.iter().map(|u| (u.clone(), clasifica(u).0)).collect();
    let stem = pieza.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let meta_f = pieza.with_file_name(format!("{stem}-META.md"));
    let priv_f = pieza.with_file_name(format!("{stem}-PRIVADA.md"));
    if (meta_f.exists() || priv_f.exists()) && !forzar {
        println!("  {}: ya existen variantes (usa --forzar para regenerarlas)", pieza.file_name().unwrap_or_default().to_string_lossy());
        return 0;
    }

    // META: quitar todos los enlaces y neutralizar tokens con forma de dominio
    let dominios: Vec<String> = urls.iter().map(|u| nombre(u)).collect();
    let mut meta = sustituir_urls(&texto, &|u| nombre(u));
    meta = neutraliza_dominios(&meta);
    meta = reemplazar_seccion(&meta, &seccion_sin_enlaces(&dominios));
    meta = meta.replace("└── 🔗 Enlaces", "└── 📤 Compartir sin enlaces");
    meta = quitar_estrellas(&meta);
    meta = neutraliza_dominios(&meta); // pasada final: la sección de compartir también
    meta = format!("{}\n\n{}\n", meta.trim_end(), hashtags(&texto));
    let (mut meta, mut quitadas) = recortar_meta::recortar(&meta, 48000);
    while meta.chars().count() > 48000 {
        let (m, mas) = recortar_meta::recortar(&meta, 48000);
        meta = m;
        let vacio = mas.is_empty();
        quitadas.extend(mas);
        if vacio {
            break;
        }
    }
    if !quitadas.is_empty() {
        meta = rehacer_mapa(&meta);
    }
    let _ = fs::write(&meta_f, &meta);

    // PRIVADA: solo confianza
    let cat = |u: &str| -> Option<&'static str> {
        categorias.iter().find(|(x, _)| x == u).map(|(_, c)| *c)
    };
    let privada = sustituir_urls(&texto, &|u| if cat(u) == Some("SEGURO") { u.to_string() } else { nombre(u) });
    let fuera = categorias.iter().filter(|(_, c)| *c != "SEGURO").count();
    let privada = format!(
        "{privada}\n\n**Nota de la versión privada (15-dic):** {fuera} enlace(s) se citan por nombre \
         por no ser fuente oficial; la lista completa está en la versión pública.\n"
    );
    let _ = fs::write(&priv_f, &privada);

    // verificación
    for (f, minimo, maximo) in [(&meta_f, 0usize, 48000usize), (&priv_f, 40000, 84000)] {
        let Ok(t) = fs::read_to_string(f) else { continue };
        let fallos = if minimo > 0 {
            validar_publicacion::validar(&t, "archivo", Some(minimo), maximo)
        } else {
            validar_publicacion::validar(&t, "archivo", None, maximo)
        };
        let sin_codigo = validar_publicacion::quitar_bloques_codigo(&t);
        let n = validar_publicacion::extraer_urls(&sin_codigo).len();
        let estado = if fallos.is_empty() {
            "VERDE".to_string()
        } else {
            let recorte: String = fallos[0].chars().take(60).collect();
            format!("ROJO: {recorte}")
        };
        let extra = if quitadas.is_empty() { String::new() } else { format!(" · recortadas {} partes", quitadas.len()) };
        println!(
            "  {:48} {:6} car. · {:3} URLs · {estado}{extra}",
            f.file_name().unwrap_or_default().to_string_lossy(),
            t.chars().count(),
            n
        );
    }
    0
}

/// `★12` / `★1.234` → `12 estrellas` / `1.234 estrellas`.
fn quitar_estrellas(texto: &str) -> String {
    let mut out = String::new();
    let cs: Vec<char> = texto.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '★' && i + 1 < cs.len() && cs[i + 1].is_ascii_digit() {
            let mut j = i + 1;
            while j < cs.len() && (cs[j].is_ascii_digit() || cs[j] == '.' || cs[j] == ',') {
                j += 1;
            }
            if j > i + 1 {
                out.extend(&cs[i + 1..j]);
                out.push_str(" estrellas");
                i = j;
                continue;
            }
        }
        out.push(cs[i]);
        i += 1;
    }
    out
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let forzar = args.iter().any(|a| a == "--forzar");
    let Some(ruta) = args.iter().find(|a| !a.starts_with("--")) else {
        println!("uso: generar_variantes PIEZA.md [--forzar]");
        return ExitCode::from(2);
    };
    ExitCode::from(generar(Path::new(ruta), forzar) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_urls_se_sustituyen_por_su_nombre() {
        let t = "mira https://f-droid.org/x y http://www.ejemplo.org/y?z.";
        let r = sustituir_urls(t, &|u| nombre(u));
        // el punto final lo consume la URL y nombre() lo recorta, igual que en Python
        assert_eq!(r, "mira f-droid.org/x y ejemplo.org/y?z");
    }

    #[test]
    fn los_dominios_se_neutralizan() {
        let r = neutraliza_dominios("Se cita fmhy.net y Dispatchers.IO y api.github.com.");
        assert!(r.contains("FMHY"), "{r}");
        assert!(r.contains("el hilo de entrada/salida"), "{r}");
        assert!(r.contains("la API de GitHub"), "{r}");
        assert!(!r.contains("github.com"), "{r}");
    }

    #[test]
    fn el_tiempo_de_lectura_se_anota_bajo_el_titulo() {
        let t = "# Título\n\nCuerpo.\n";
        let r = anotar_tiempo(t);
        assert!(r.starts_with("# Título\n\n⏱️ Tiempo estimado de lectura atenta: "), "{r}");
        // segunda pasada: actualiza, no duplica
        let r2 = anotar_tiempo(&r);
        assert_eq!(r2.matches("⏱️ Tiempo estimado").count(), 1);
    }

    #[test]
    fn los_hashtags_salen_del_titulo() {
        let t = "# Publicación 07 · Android y Shizuku para tu teléfono\n\nCuerpo.\n";
        let h = hashtags(t);
        assert!(h.starts_with("#LaBandita #SoftwareLibre"), "{h}");
        assert!(h.contains("#android"), "{h}");
        assert!(h.contains("#shizuku"), "{h}");
    }

    #[test]
    fn el_mapa_se_rehace_con_las_secciones_reales() {
        let t = "Titulo\n\n🗺️ Mapa de esta guía\n\n├── Vieja\n\n## ⚡ En una página\n\nx\n\n## Nueva\n\ny\n";
        let r = rehacer_mapa(t);
        assert!(r.contains("├── ⚡ En una página"), "{r}");
        assert!(r.contains("└── Nueva"), "{r}");
        assert!(!r.contains("Vieja"), "{r}");
    }

    #[test]
    fn la_seccion_de_enlaces_se_reemplaza_entera() {
        let t = "# T\n\n## 🔗 Enlaces\n\n- https://a.org\n\n## Otra\n\nfin\n";
        let r = reemplazar_seccion(t, "## 📤 Compartir sin enlaces\n\nnuevo\n");
        assert!(r.contains("## 📤 Compartir sin enlaces"), "{r}");
        assert!(!r.contains("https://a.org"), "{r}");
        assert!(r.contains("## Otra"), "{r}");
        assert!(r.contains("fin"), "{r}");
    }

    #[test]
    fn genera_las_dos_variantes_en_ficheros_temporales() {
        let dir = std::env::temp_dir().join(format!("gv-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let pieza = dir.join("07-prueba.md");
        let mut t = String::from("# Publicación 07 · Prueba\n\nLa Bandita · 17 de diciembre de 2026\n\n🗺️ Mapa de esta guía\n\n├── ⚡ En una página\n└── 🔗 Enlaces\n\n## ⚡ En una página\n\nMira https://f-droid.org/x y https://fmhy.net/y.\n\n");
        for sec in ["🧪 Lo que se probó", "⚖️ Veredicto", "🕳️ Huecos declarados", "🔁 Actualización"] {
            t.push_str(&format!("## {sec}\n\nTexto.\n\n"));
        }
        t.push_str("## ❓ Preguntas frecuentes\n\n");
        for i in 1..=6 {
            t.push_str(&format!("**¿Pregunta {i}?** Respuesta.\n"));
        }
        t.push_str("\n## 🔗 Enlaces\n\n- https://f-droid.org/x\n- https://fmhy.net/y\n\n---\n\nLa Bandita informa a partir de fuentes fechadas.\n\nRemate propio del cierre, suficientemente largo.\n");
        fs::write(&pieza, &t).unwrap();
        let rc = generar(&pieza, true);
        assert_eq!(rc, 0);
        let meta = fs::read_to_string(dir.join("07-prueba-META.md")).unwrap();
        let privada = fs::read_to_string(dir.join("07-prueba-PRIVADA.md")).unwrap();
        assert!(!meta.contains("https://"), "Meta no debe llevar enlaces");
        assert!(meta.contains("Compartir sin enlaces"), "{}", &meta[..200.min(meta.len())]);
        assert!(privada.contains("https://f-droid.org/x"), "la privada conserva los SEGURO");
        assert!(!privada.contains("https://fmhy.net/y"), "la privada cita por nombre los demás");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn casos_de_borde_no_panican() {
        assert_eq!(sustituir_urls("", &|u| nombre(u)), "");
        assert_eq!(rehacer_mapa("sin mapa"), "sin mapa");
        assert_eq!(neutraliza_dominios(""), "");
        let r = neutraliza_dominios("github.com fmhy.net disroot.org");
        assert!(r.contains("GitHub") && r.contains("FMHY") && r.contains("Disroot"), "{r}");
    }

}

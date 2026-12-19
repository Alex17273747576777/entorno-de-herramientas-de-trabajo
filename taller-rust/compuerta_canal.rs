//! compuerta_canal.rs · las dos compuertas que a la vara de la-bandita-archivo le faltan.
//!
//! La casa tiene 17 compuertas (G0-G17) que dan «fallos: NINGUNO» y aun así el paquete puede
//! estar roto, porque miden forma/presencia/integridad pero NO:
//!   · G18 CANAL  — ¿el texto se renderiza en la plataforma donde se publica? (Facebook no
//!                  renderiza vallas de código ``` ni tablas Markdown |.)
//!   · G19 MISIÓN — ¿la pieza es de código abierto como manda la Parte 0-BIS, o derivó a
//!                  cultura pop? («no lo popular, lo de moda o lo fácil».)
//!
//! Uso: compuerta_canal RUTA_PUBLICACIONES [--json]
//! Sale 1 si alguna pieza falla G18 o G19 (es una vara, no un adorno).

mod comun;

use comun::Json;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn es_palabra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Límite de palabra real (`\b`): hay transición entre palabra y no-palabra.
fn hay_limite(cs: &[char], pos: usize) -> bool {
    let antes = pos.checked_sub(1).and_then(|p| cs.get(p)).map(|c| es_palabra(*c)).unwrap_or(false);
    let despues = cs.get(pos).map(|c| es_palabra(*c)).unwrap_or(false);
    antes != despues
}

/// Cuenta ocurrencias de `palabra` con límites de palabra (como `\bp\b`, sensible a mayúsculas).
fn cuenta_palabra(texto: &str, palabra: &str) -> usize {
    let mut n = 0;
    let mut desde = 0;
    while let Some(pos) = texto[desde..].find(palabra) {
        let i = desde + pos;
        let j = i + palabra.len();
        let antes = texto[..i].chars().next_back().map(|c| !es_palabra(c)).unwrap_or(true);
        let despues = texto[j..].chars().next().map(|c| !es_palabra(c)).unwrap_or(true);
        if antes && despues {
            n += 1;
        }
        desde = j.max(i + 1);
    }
    n
}

/// (canal, ficheros del cuerpo) por carpeta de canal.
pub fn piezas_carpetas(raiz: &Path) -> Vec<(String, Vec<PathBuf>)> {
    let mut canales = Vec::new();
    let Ok(rd) = std::fs::read_dir(raiz) else { return canales };
    let mut carpetas: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    carpetas.sort();
    for carpeta in carpetas {
        let nombre = carpeta.file_name().unwrap_or_default().to_string_lossy().to_string();
        if nombre.starts_with('_') {
            continue;
        }
        let mut cuerpo = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&carpeta) {
            let mut md: Vec<PathBuf> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file() && p.extension().map(|x| x == "md").unwrap_or(false))
                .collect();
            md.sort();
            for f in md {
                let n = f.file_name().unwrap_or_default().to_string_lossy().to_string();
                if n.contains("Comentario-fijado") || n.starts_with("LEEME") {
                    continue;
                }
                cuerpo.push(f);
            }
        }
        if !cuerpo.is_empty() {
            canales.push((nombre, cuerpo));
        }
    }
    canales
}

/// G18: qué rompe el renderizado en este canal.
pub fn chequear_canal(canal: &str, texto: &str) -> Vec<String> {
    let mut fallos = Vec::new();
    if canal.to_lowercase().contains("facebook") {
        if texto.contains("```") {
            fallos.push("valla de código ``` (Facebook muestra los backticks literales)".to_string());
        }
        let filas = texto
            .split('\n')
            .filter(|l| l.starts_with('|') && l.ends_with('|') && l.chars().count() >= 3)
            .count();
        if filas > 0 {
            fallos.push(format!("tabla Markdown | ({filas} filas) (Facebook no renderiza tablas; CORAZON:312)"));
        }
    }
    fallos
}

/// URLs únicas de repo: `github.com/<owner>/<repo>`.
pub fn urls_repo(texto: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let mut desde = 0;
    while let Some(pos) = texto[desde..].find("github.com/") {
        let i = desde + pos + "github.com/".len();
        let mut j = i;
        let mut barras = 0;
        while j < texto.len() {
            let c = texto[j..].chars().next().unwrap();
            if c.is_alphanumeric() || matches!(c, '.' | '_' | '-') {
                j += c.len_utf8();
            } else if c == '/' && barras < 2 {
                barras += 1;
                j += 1;
            } else {
                break;
            }
        }
        let trozo = &texto[i..j];
        let partes: Vec<&str> = trozo.split('/').collect();
        if partes.len() >= 2 && !partes[0].is_empty() && !partes[1].is_empty() {
            let u = format!("github.com/{}/{}", partes[0], partes[1]);
            if !v.contains(&u) {
                v.push(u);
            }
        }
        desde = j.max(i);
    }
    v
}


/// Identificadores SPDX únicos, con la misma semántica que el regex de la casa:
/// alternativas en orden (AGPL antes que GPL por el prefijo compartido) y límites de palabra.
pub fn licencias(texto: &str) -> Vec<String> {
    let cs: Vec<char> = texto.chars().collect();
    let mut salida: Vec<String> = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        if i > 0 && es_palabra(cs[i - 1]) {
            i += 1;
            continue;
        }
        let resto: String = cs[i..].iter().collect();
        let mut hallado: Option<String> = None;
        for l in ["Apache-2.0", "GPL-2.0", "GPL-3.0", "AGPL-", "MIT", "MPL-2.0", "BSD-2-Clause", "BSD-3-Clause", "UPL", "NOASSERTION"] {
            if resto.starts_with(l) {
                if l == "AGPL-" {
                    let n = resto[l.len()..].chars().take_while(|c| *c == '3' || *c == '.').count();
                    if n > 0 {
                        hallado = Some(format!("AGPL-{}", &resto[l.len()..l.len() + n]));
                    }
                } else {
                    hallado = Some(l.to_string());
                }
                break;
            }
        }
        if let Some(h) = hallado {
            let n = h.chars().count();
            if hay_limite(&cs, i + n) {
                if !salida.contains(&h) {
                    salida.push(h);
                }
                i += n;
                continue;
            }
        }
        i += 1;
    }
    salida
}

/// G19: ¿es pieza de código abierto o derivó a cultura pop?
pub fn chequear_mision(nombre_canal: &str, texto: &str) -> Option<String> {
    if !nombre_canal.contains("dominicano-ES") {
        return None; // POSTS-COMUNIDAD y otros no son serie de misión
    }
    let estrellas = texto.matches('★').count() + cuenta_palabra(texto, "estrellas");
    let urls = urls_repo(texto).len();
    let repos = cuenta_palabra(texto, "repositorio") + cuenta_palabra(texto, "repositorios") + cuenta_palabra(texto, "repos");
    let lics = licencias(texto).len();
    let en_mision = estrellas >= 3 || urls >= 1 || repos >= 3 || lics >= 2;
    if en_mision {
        None
    } else {
        Some(format!(
            "MISIÓN: {estrellas} ★, {urls} URLs de repo, {repos} «repositorio», {lics} licencias \
             → no mide código abierto; fuera de la misión (Parte 0-BIS: «no lo popular, lo de moda o lo fácil»)"
        ))
    }
}

/// Autoprueba: los casos que muerden, sin red ni disco del usuario.
pub fn autoprueba() -> (usize, usize) {
    let mut comprobaciones = 0;
    let mut fallos = 0;
    let mut comprobar = |nombre: &str, bien: bool| {
        comprobaciones += 1;
        if !bien {
            println!("  FALLO: {nombre}");
            fallos += 1;
        }
    };
    let con_valla_y_tabla = "```\nx\n```\n\n| a | b |\n| 1 | 2 |\n";
    comprobar("facebook caza valla y tabla", chequear_canal("facebook-dominicano-ES", con_valla_y_tabla).len() == 2);
    comprobar("otro canal no tiene esa regla", chequear_canal("whatsapp-dominicano-ES", con_valla_y_tabla).is_empty());
    comprobar("cultura pop fuera de misión", chequear_mision("facebook-dominicano-ES", "Kung Fu Panda y El Quijote").is_some());
    comprobar("3 estrellas son misión", chequear_mision("facebook-dominicano-ES", "★ ★ ★ apps libres").is_none());
    comprobar("un slug de repo es misión", chequear_mision("facebook-dominicano-ES", "github.com/a/b").is_none());
    comprobar("2 licencias son misión", chequear_mision("facebook-dominicano-ES", "MIT y Apache-2.0").is_none());
    comprobar("canal ajeno no se juzga", chequear_mision("POSTS-COMUNIDAD", "pop").is_none());
    comprobar("AGPL no se cuenta dos veces", licencias("AGPL-3.0-only") == vec!["AGPL-3.".to_string()]);
    (comprobaciones, fallos)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ruta: Option<String> = None;
    let mut como_json = false;
    let mut solo: Option<String> = None;
    let mut canal_filtro: Option<String> = None;
    let mut salida: Option<String> = None;
    let mut con_autoprueba = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--json" => como_json = true,
            "--solo" => solo = argv.next(),
            "--canal" => canal_filtro = argv.next(),
            "--salida" => salida = argv.next(),
            "--autoprueba" => con_autoprueba = true,
            otro => ruta = Some(otro.to_string()),
        }
    }
    if con_autoprueba {
        let (n, fallos) = autoprueba();
        println!("  autoprueba compuerta: {n} comprobaciones, {fallos} fallos");
        return ExitCode::from(if fallos > 0 { 1 } else { 0 });
    }
    let Some(ruta) = ruta else {
        println!("uso: compuerta_canal RUTA_PUBLICACIONES [--json] [--solo g18|g19] [--canal NOMBRE] [--salida F] [--autoprueba]");
        return ExitCode::from(2);
    };
    if let Some(s) = &solo {
        if s != "g18" && s != "g19" {
            eprintln!("--solo acepta g18 o g19 (recibido: {s})");
            return ExitCode::from(2);
        }
    }
    let raiz = Path::new(&ruta);
    if !raiz.is_dir() {
        eprintln!("ERROR no existe la carpeta: {ruta}");
        return ExitCode::from(2);
    }
    let canales = piezas_carpetas(raiz);
    let mut rojas: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut total = 0;
    for (canal, ficheros) in &canales {
        if let Some(f) = &canal_filtro {
            if canal != f {
                continue;
            }
        }
        for f in ficheros {
            total += 1;
            let mut fallos = Vec::new();
            match std::fs::read(f) {
                Ok(b) => {
                    let texto = String::from_utf8_lossy(&b).to_string();
                    if solo.as_deref() != Some("g19") {
                        fallos.extend(chequear_canal(canal, &texto));
                    }
                    if solo.as_deref() != Some("g18") {
                        if let Some(m) = chequear_mision(canal, &texto) {
                            fallos.push(m);
                        }
                    }
                }
                Err(e) => fallos.push(format!("no se pudo leer el fichero: {e}")),
            }
            if !fallos.is_empty() {
                rojas.push((canal.clone(), f.file_name().unwrap_or_default().to_string_lossy().to_string(), fallos));
            }
        }
    }
    let g18 = rojas.iter().filter(|(_, _, fs)| fs.iter().any(|x| x.contains("valla") || x.contains("tabla") || x.contains("leer"))).count();
    let g19 = rojas.iter().filter(|(_, _, fs)| fs.iter().any(|x| x.starts_with("MISIÓN"))).count();
    let doc = Json::obj(vec![
        (
            "resumen",
            Json::obj(vec![
                ("piezas_examinadas", Json::int(total as i64)),
                ("piezas_en_rojo", Json::int(rojas.len() as i64)),
                ("g18_formato_canal", Json::int(g18 as i64)),
                ("g19_mision", Json::int(g19 as i64)),
            ]),
        ),
        (
            "rojas",
            Json::Arr(
                rojas
                    .iter()
                    .map(|(c, p, fs)| {
                        Json::obj(vec![
                            ("canal", Json::str(c.clone())),
                            ("pieza", Json::str(p.clone())),
                            ("fallos", Json::Arr(fs.iter().cloned().map(Json::str).collect())),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]);
    if como_json {
        match &salida {
            Some(r) => {
                if let Err(e) = std::fs::write(r, doc.to_pretty()) {
                    eprintln!("no se pudo escribir {r}: {e}");
                    return ExitCode::from(2);
                }
                println!("  JSON: {r}");
            }
            None => println!("{}", doc.to_pretty()),
        }
    } else {
        println!("COMPUERTA CANAL (G18) + MISIÓN (G19) · las dos que le faltan a la vara");
        println!("  piezas examinadas : {total}");
        println!("  piezas en rojo    : {}", rojas.len());
        println!("  → G18 formato/canal: {g18} piezas rompen el renderizado de su canal");
        println!("  → G19 misión        : {g19} piezas fuera de la misión de código abierto");
        println!();
        for (c, p, fs) in &rojas {
            println!("  ✗ [{c}] {}", p.chars().take(70).collect::<String>());
            for x in fs {
                println!("      · {x}");
            }
        }
        println!();
        if rojas.is_empty() {
            println!("VEREDICTO: VERDE · ninguna pieza falla G18/G19");
        } else {
            println!("VEREDICTO: ROJO · {} piezas fallan G18/G19 (la vara de la casa da NINGUNO; ésta no)", rojas.len());
        }
    }
    ExitCode::from(if rojas.is_empty() { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arbol(nombre: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        base
    }

    #[test]
    fn facebook_caza_vallas_y_tablas_pero_otro_canal_no() {
        let t = "```\ncódigo\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
        let f = chequear_canal("facebook-dominicano-ES", t);
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(f[0].contains("valla"));
        assert!(f[1].contains("tabla Markdown | (3 filas)"), "{f:?}");
        assert!(chequear_canal("whatsapp-dominicano-ES", t).is_empty());
    }

    #[test]
    fn los_conteos_de_mision_son_los_de_la_casa() {
        let estrellas = |t: &str| t.matches('★').count() + cuenta_palabra(t, "estrellas");
        assert_eq!(estrellas("★ ★ y estrellas"), 3);
        assert_eq!(urls_repo("github.com/a/b y github.com/a/b y github.com/c/d").len(), 2);
        assert_eq!(cuenta_palabra("repos, repositorio y repositorios", "repos")
            + cuenta_palabra("repos, repositorio y repositorios", "repositorio")
            + cuenta_palabra("repos, repositorio y repositorios", "repositorios"), 3);
        assert_eq!(licencias("MIT, GPL-3.0, AGPL-3.0-only, BSD-2-Clause").len(), 4);
        // el prefijo compartido no duplica: AGPL-3.0 también contiene GPL-3.0
        // fiel al regex original: AGPL-[3.]+ captura «AGPL-3.» (el 0 no está en la clase)
        assert_eq!(licencias("AGPL-3.0"), vec!["AGPL-3.".to_string()]);
        assert_eq!(licencias("GPL-3.0"), vec!["GPL-3.0".to_string()]);
    }

    #[test]
    fn la_mision_solo_aplica_a_la_serie_numerada() {
        assert_eq!(chequear_mision("POSTS-COMUNIDAD", "Kung Fu Panda"), None);
    }

    #[test]
    fn una_pieza_de_cultura_pop_sale_fuera_de_mision() {
        let m = chequear_mision("01-PUBLICACIONES/facebook-dominicano-ES", "Hablemos de Kung Fu Panda y de su director.").unwrap();
        assert!(m.starts_with("MISIÓN:"), "{m}");
        assert!(m.contains("0 ★"), "{m}");
    }

    #[test]
    fn una_pieza_que_mide_repos_esta_en_mision() {
        let con_estrellas = "Ficha ★ ★ ★ del proyecto.";
        assert_eq!(chequear_mision("facebook-dominicano-ES", con_estrellas), None);
        let con_url = "Mira https://github.com/dueno/repo y su README.";
        assert_eq!(chequear_mision("facebook-dominicano-ES", con_url), None);
        let con_repos = "repositorio repositorios repos y el repo.";
        assert_eq!(chequear_mision("facebook-dominicano-ES", con_repos), None);
    }

    #[test]
    fn las_urls_de_repo_se_cuentan_sin_repetir() {
        let u = urls_repo("https://github.com/a/b y https://github.com/a/b/tree/main y https://github.com/c/d");
        assert_eq!(u, vec!["github.com/a/b", "github.com/c/d"]);
    }

    #[test]
    fn las_carpetas_se_listan_sin_guiones_bajos_ni_leeme() {
        let base = arbol("compuerta-test");
        std::fs::create_dir_all(base.join("_privado")).unwrap();
        std::fs::create_dir_all(base.join("facebook-dominicano-ES")).unwrap();
        std::fs::write(base.join("facebook-dominicano-ES/01-pieza.md"), "texto").unwrap();
        std::fs::write(base.join("facebook-dominicano-ES/LEEME.md"), "no").unwrap();
        std::fs::write(base.join("facebook-dominicano-ES/01-Comentario-fijado.md"), "no").unwrap();
        let c = piezas_carpetas(&base);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].0, "facebook-dominicano-ES");
        assert_eq!(c[0].1.len(), 1);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn casos_de_borde_no_panican() {
        assert!(chequear_canal("facebook", "").is_empty());
        assert!(chequear_mision("dominicano-ES", "").is_some(), "sin medir nada, fuera de misión");
        assert!(licencias("").is_empty());
        assert!(urls_repo("").is_empty());
        assert!(piezas_carpetas(Path::new("/no/existe")).is_empty());
        let l = licencias("AGPL-3.0 y GPL-3.0");
        assert!(l.contains(&"AGPL-3.".to_string()) && l.contains(&"GPL-3.0".to_string()), "{l:?}");
    }

}

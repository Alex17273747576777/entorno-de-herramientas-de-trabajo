//! medir_pieza.rs · mide una pieza y audita su relleno (porta lib/medicion.py + lib/auditoria.py).
//!
//! Regla de oro: medir el CUERPO, no el archivo. Un encabezado de 200 caracteres
//! y siete párrafos repetidos no son una pieza de 46.000 caracteres.
//!
//! Qué hace : cuenta caracteres de archivo y de cuerpo, palabras, líneas, párrafos de prosa,
//!            párrafos únicos, caracteres de prosa y útiles; da un veredicto contra el
//!            mínimo/máximo. Con --auditar detecta párrafos repetidos y frases-muletilla.
//! Qué no hace: no reescribe la pieza; mide y declara.
//! Uso: medir_pieza RUTA [--minimo N] [--maximo N] [--json] [--auditar]

mod comun;

use comun::Json;
use std::collections::BTreeSet;
use std::process::ExitCode;

pub const MIN_FACEBOOK: usize = 45_000; // mínimo declarado en CIMIENTOS
pub const MAX_SANO: usize = 62_000; // por encima de esto, casi siempre es relleno
pub const RELLENO_TOLERADO: f64 = 8.0; // % de caracteres repetidos que se acepta

pub fn leer(ruta: &str) -> String {
    std::fs::read(ruta)
        .map(|b| String::from_utf8_lossy(&b).to_string())
        .unwrap_or_default()
}

/// Quita líneas de título markdown (#) que no son prosa.
pub fn sin_encabezado(texto: &str) -> String {
    texto
        .split('\n')
        .map(|l| {
            let n = l.chars().take_while(|c| *c == '#').count();
            if (1..=6).contains(&n) && l[n..].starts_with(' ') {
                ""
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Trozos separados por línea en blanco (`\n\s*\n`).
fn bloques(texto: &str) -> Vec<String> {
    let cs: Vec<char> = texto.chars().collect();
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
    partes
}

/// Párrafos normalizados y de prosa real (>= mínimo caracteres).
pub fn parrafos(texto: &str, minimo: usize) -> Vec<String> {
    let limpio = sin_encabezado(texto);
    bloques(&limpio)
        .into_iter()
        .filter_map(|t| {
            let n = t.split_whitespace().collect::<Vec<_>>().join(" ");
            let n = n.trim();
            if n.chars().count() >= minimo && !n.starts_with('|') && !n.starts_with('━') {
                Some(n.to_string())
            } else {
                None
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Medida {
    pub ruta: String,
    pub bytes: usize,
    pub caracteres_archivo: usize,
    pub caracteres_cuerpo: usize,
    pub palabras: usize,
    pub lineas: usize,
    pub parrafos: usize,
    pub parrafos_unicos: usize,
    pub caracteres_prosa: usize,
    pub caracteres_utiles: usize,
}

pub fn medir(ruta: &str) -> Medida {
    let texto = leer(ruta);
    let cuerpo = sin_encabezado(&texto);
    let ps = parrafos(&texto, 120);
    let unicos: BTreeSet<&String> = ps.iter().collect();
    Medida {
        ruta: ruta.to_string(),
        bytes: texto.as_bytes().len(),
        caracteres_archivo: texto.chars().count(),
        caracteres_cuerpo: cuerpo.chars().count(),
        palabras: cuerpo.split_whitespace().count(),
        lineas: texto.matches('\n').count() + 1,
        parrafos: ps.len(),
        parrafos_unicos: unicos.len(),
        caracteres_prosa: ps.iter().map(|p| p.chars().count()).sum(),
        caracteres_utiles: unicos.iter().map(|p| p.chars().count()).sum(),
    }
}

fn miles(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.chars().count() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// (estado, notas). ESTRICTO: cuenta la prosa útil, sin repetidos.
pub fn veredicto(m: &Medida, minimo: usize, maximo: usize) -> (String, Vec<String>) {
    let mut notas = Vec::new();
    let c = m.caracteres_utiles;
    if c < minimo {
        notas.push(format!("FALTA: {} caracteres de prosa para el mínimo ({}/{})", miles(minimo - c), miles(c), miles(minimo)));
    }
    if c > maximo {
        notas.push(format!("EXCESO: {} caracteres por encima del techo sano ({}/{})", miles(c - maximo), miles(c), miles(maximo)));
    }
    ((if notas.is_empty() { "APTO" } else { "NO APTO" }).to_string(), notas)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Auditoria {
    pub ruta: String,
    pub parrafos: usize,
    pub bloques_repetidos: usize,
    pub caracteres_repetidos: usize,
    pub pct_relleno: f64,
    pub veredicto: String,
    pub peores: Vec<(usize, usize, String)>, // (veces, longitud, inicio)
}

pub fn auditar(ruta: &str, minimo_parrafo: usize) -> Auditoria {
    let ps = parrafos(&leer(ruta), minimo_parrafo);
    let total = ps.iter().map(|p| p.chars().count()).sum::<usize>().max(1);
    let mut cuenta: Vec<(String, usize)> = Vec::new();
    for p in &ps {
        match cuenta.iter_mut().find(|(x, _)| x == p) {
            Some((_, n)) => *n += 1,
            None => cuenta.push((p.clone(), 1)),
        }
    }
    let repetidos: Vec<&(String, usize)> = cuenta.iter().filter(|(_, n)| *n > 1).collect();
    let chars_repetidos: usize = repetidos.iter().map(|(p, n)| p.chars().count() * (n - 1)).sum();
    let pct = 100.0 * chars_repetidos as f64 / total as f64;
    let mut peores: Vec<&(String, usize)> = repetidos.clone();
    peores.sort_by_key(|(p, n)| std::cmp::Reverse(p.chars().count() * (n - 1)));
    Auditoria {
        ruta: ruta.to_string(),
        parrafos: ps.len(),
        bloques_repetidos: repetidos.len(),
        caracteres_repetidos: chars_repetidos,
        pct_relleno: (pct * 10.0).round() / 10.0,
        veredicto: (if pct <= RELLENO_TOLERADO { "LIMPIO" } else { "RELLENO" }).to_string(),
        peores: peores
            .iter()
            .take(5)
            .map(|(p, n)| (*n, p.chars().count(), p.chars().take(110).collect()))
            .collect(),
    }
}

/// Caracteres de prosa que quedan si se eliminan las repeticiones.
pub fn prosa_unica(ruta: &str) -> usize {
    let a = auditar(ruta, 120);
    let m = medir(ruta);
    m.caracteres_prosa - a.caracteres_repetidos
}

/// Muletilla de plantilla: la misma frase inicial n veces o más.
pub fn frase_repetida(ruta: &str, n: usize) -> Option<String> {
    let texto = leer(ruta);
    let mut cuenta: Vec<(String, usize)> = Vec::new();
    for linea in texto.split('\n') {
        let punto = match linea.find('.') {
            Some(p) => p,
            None => continue,
        };
        let antes = &linea[..punto];
        if antes.contains('.') || antes.chars().count() < 60 || antes.chars().count() > 140 {
            continue;
        }
        let frase = linea[..=punto].split_whitespace().collect::<Vec<_>>().join(" ");
        match cuenta.iter_mut().find(|(f, _)| *f == frase) {
            Some((_, c)) => *c += 1,
            None => cuenta.push((frase, 1)),
        }
    }
    let (mejor, veces) = cuenta.iter().max_by_key(|(_, c)| *c)?;
    if *veces >= n {
        Some(format!("{veces}× · {}", mejor.chars().take(120).collect::<String>()))
    } else {
        None
    }
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ruta: Option<String> = None;
    let mut minimo = MIN_FACEBOOK;
    let mut maximo = MAX_SANO;
    let mut como_json = false;
    let mut con_auditoria = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--minimo" => minimo = argv.next().and_then(|v| v.parse().ok()).unwrap_or(MIN_FACEBOOK),
            "--maximo" => maximo = argv.next().and_then(|v| v.parse().ok()).unwrap_or(MAX_SANO),
            "--json" => como_json = true,
            "--auditar" => con_auditoria = true,
            otro => ruta = Some(otro.to_string()),
        }
    }
    let Some(ruta) = ruta else {
        println!("uso: medir_pieza RUTA [--minimo N] [--maximo N] [--json] [--auditar]");
        return ExitCode::from(2);
    };
    if !std::path::Path::new(&ruta).is_file() {
        println!("no existe: {ruta}");
        return ExitCode::from(2);
    }
    let m = medir(&ruta);
    let (estado, notas) = veredicto(&m, minimo, maximo);
    let a = con_auditoria.then(|| auditar(&ruta, 120));
    if como_json {
        let mut campos = vec![
            ("ruta", Json::str(m.ruta.clone())),
            ("bytes", Json::int(m.bytes as i64)),
            ("caracteres_archivo", Json::int(m.caracteres_archivo as i64)),
            ("caracteres_cuerpo", Json::int(m.caracteres_cuerpo as i64)),
            ("palabras", Json::int(m.palabras as i64)),
            ("lineas", Json::int(m.lineas as i64)),
            ("parrafos", Json::int(m.parrafos as i64)),
            ("parrafos_unicos", Json::int(m.parrafos_unicos as i64)),
            ("caracteres_prosa", Json::int(m.caracteres_prosa as i64)),
            ("caracteres_utiles", Json::int(m.caracteres_utiles as i64)),
            ("veredicto", Json::str(estado.clone())),
            ("notas", Json::Arr(notas.iter().cloned().map(Json::str).collect())),
        ];
        if let Some(a) = &a {
            campos.push((
                "auditoria",
                Json::obj(vec![
                    ("bloques_repetidos", Json::int(a.bloques_repetidos as i64)),
                    ("caracteres_repetidos", Json::int(a.caracteres_repetidos as i64)),
                    ("pct_relleno", Json::Num(format!("{}", a.pct_relleno))),
                    ("veredicto", Json::str(a.veredicto.clone())),
                    ("peores", Json::Arr(a.peores.iter().map(|(n, l, p)| Json::obj(vec![("veces", Json::int(*n as i64)), ("longitud", Json::int(*l as i64)), ("inicio", Json::str(p.clone()))])).collect())),
                ]),
            ));
        }
        println!("{}", Json::obj(campos).to_pretty());
        return ExitCode::from(0);
    }
    println!("{ruta}");
    println!(
        "  archivo {} car. · cuerpo {} car. · {} palabras · {} líneas",
        m.caracteres_archivo, m.caracteres_cuerpo, m.palabras, m.lineas
    );
    println!(
        "  párrafos {} ({} únicos) · prosa {} car. · útiles {} car.",
        m.parrafos, m.parrafos_unicos, m.caracteres_prosa, m.caracteres_utiles
    );
    println!("  VEREDICTO: {estado}");
    for n in &notas {
        println!("    {n}");
    }
    if let Some(a) = &a {
        println!(
            "  AUDITORÍA: {} · {} bloques repetidos · {} car. repetidos ({:.1} %)",
            a.veredicto, a.bloques_repetidos, a.caracteres_repetidos, a.pct_relleno
        );
        for (n, l, p) in a.peores.iter().take(5) {
            println!("    {n}× ({l} car.) {p}");
        }
        if let Some(f) = frase_repetida(&ruta, 6) {
            println!("  MULETILLA: {f}");
        }
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieza(nombre: &str, texto: &str) -> String {
        let p = std::env::temp_dir().join(format!("{nombre}-{}.md", std::process::id()));
        std::fs::write(&p, texto).unwrap();
        p.display().to_string()
    }

    fn relleno() -> String {
        "Este es un párrafo de prosa real, suficientemente largo para contar como párrafo de verdad en la medición, con más de ciento veinte caracteres para pasar el filtro.".to_string()
    }

    #[test]
    fn los_encabezados_no_son_prosa() {
        let t = "# Título\n\nTexto normal.\n\n## Otro\n\nMás texto.\n";
        let s = sin_encabezado(t);
        assert!(!s.contains("Título"));
        assert!(!s.contains("Otro"));
        assert!(s.contains("Texto normal."));
    }

    #[test]
    fn los_parrafos_filtran_cortos_tablas_y_rayas() {
        let t = format!("{0}\n\ncorto\n\n| tabla | x |\n\n━━━━━\n\n{0}\n", relleno());
        let ps = parrafos(&t, 120);
        assert_eq!(ps.len(), 2);
    }

    #[test]
    fn medir_cuenta_lo_que_hay() {
        let p = pieza("medir-test", &format!("# T\n\n{0}\n\n{0}\n", relleno()));
        let m = medir(&p);
        assert!(m.parrafos == 2);
        assert!(m.parrafos_unicos == 1);
        assert!(m.caracteres_utiles < m.caracteres_prosa, "el repetido no cuenta como útil");
        assert!(m.palabras > 20);
        assert!(m.lineas > 3);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn el_veredicto_compara_con_los_topes() {
        let p = pieza("veredicto-test", &format!("{0}\n", relleno()));
        let m = medir(&p);
        let (estado, notas) = veredicto(&m, 100_000, 200_000);
        assert_eq!(estado, "NO APTO");
        assert!(notas[0].contains("FALTA"), "{notas:?}");
        let (estado, notas) = veredicto(&m, 10, 100_000);
        assert_eq!(estado, "APTO");
        assert!(notas.is_empty());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn la_auditoria_caza_el_relleno() {
        let p = pieza("auditar-test", &format!("{0}\n\n{0}\n\n{0}\n\n{1}\n", relleno(), "Otro párrafo distinto, también largo, con más de ciento veinte caracteres para que cuente como prosa real en la auditoría de relleno del taller."));
        let a = auditar(&p, 120);
        assert_eq!(a.bloques_repetidos, 1);
        assert!(a.caracteres_repetidos > 0);
        assert!(a.pct_relleno > 50.0);
        assert_eq!(a.veredicto, "RELLENO");
        assert_eq!(a.peores[0].0, 3);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn la_muletilla_se_detecta() {
        let frase = "Esta es una frase de plantilla que se repite muchas veces en el texto y tiene la longitud justa para ser contada.";
        let t = (0..6).map(|_| format!("{frase}\n")).collect::<String>();
        let p = pieza("muletilla-test", &t);
        let f = frase_repetida(&p, 6);
        assert!(f.is_some(), "debe cazar la repetición");
        assert!(f.unwrap().starts_with("6×"));
        let _ = std::fs::remove_file(&p);
    }
}

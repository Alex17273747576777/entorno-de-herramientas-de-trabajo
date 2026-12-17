//! revisar_texto.rs · el revisor determinista de un texto, en Rust.
//!
//! Qué hace (las comprobaciones que no necesitan diccionario externo):
//!   · palabra repetida en la misma línea («la la»)
//!   · espacio antes de puntuación (« .», « ,»)
//!   · falta de espacio tras punto/coma cuando sigue mayúscula («hola.Mundo»)
//!   · emojis usados que no están declarados en el diccionario
//!   · tokens con forma de dominio (para versiones Meta)
//!
//! Qué no hace: no usa aspell ni la red; no reescribe el texto.
//! Uso: revisar_texto FICHERO [--meta]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

pub const DICCIONARIO: &[(&str, &str)] = &[
    ("🛡", "protección o seguridad"), ("⚠", "advertencia o peligro"), ("✅", "comprobado o hecho"),
    ("❌", "fallo o no"), ("🧪", "prueba o medición"), ("📊", "datos o tabla"), ("🔗", "enlace"),
    ("📤", "compartir"), ("🕳", "hueco declarado"), ("⚖", "veredicto"), ("🔁", "actualización"),
    ("🧾", "constancia"), ("🗺", "mapa o índice"), ("⚡", "resumen rápido"), ("❓", "pregunta"),
    ("🌱", "origen o semilla"), ("🌐", "red o internet"), ("🏪", "tienda"), ("🛠", "herramienta"),
    ("📚", "bibliografía o guía"), ("😄", "humor o meme"), ("💓", "firma de la casa"),
    ("🔍", "verificación"), ("📖", "lectura"), ("📌", "nota o corrección"), ("🧠", "memoria"),
    ("💾", "almacenamiento"), ("🔒", "privacidad"), ("👶", "para principiantes"), ("🔧", "arreglo"),
    ("🎙", "grabación o audio"), ("🎵", "música"), ("🪪", "identidad o ficha"), ("📀", "discos"),
    ("🕯", "homenaje"), ("📦", "paquete"), ("🎧", "playlist"), ("🪞", "espejo o copia"),
    ("🧩", "módulo o pieza"), ("📜", "regla o licencia"), ("🌙", "segundo plano"), ("🔑", "llave"),
    ("🧭", "brújula"), ("📈", "métrica"), ("🕵", "diagnóstico"), ("🎮", "juego"), ("📱", "teléfono"),
    ("💻", "ordenador"), ("🔢", "cifra"), ("🧮", "algoritmo"), ("🗄", "base de datos"),
    ("🖥", "servidor"), ("🔌", "API o conector"), ("🌊", "marea o lector"), ("🔐", "llaves"),
    ("🧰", "caja de herramientas"), ("★", "estrella o valoración"), ("✗", "fallo o no"),
    ("🌿", "naturaleza o rama"), ("🏠", "inicio o casa"), ("🏷", "etiqueta"), ("🐍", "Python"),
    ("🐞", "error o bicho"), ("💽", "disco o datos"), ("📎", "adjunto"), ("🔋", "batería"),
    ("🙋", "pregunta o ayuda"), ("🤝", "acuerdo o ayuda"), ("🧑", "persona"), ("🧬", "arquitectura"),
    ("⚔", "conflicto o lucha"), ("⛓", "cadena o esclavitud"), ("🌤", "esperanza"),
    ("🌾", "cosecha o abundancia"), ("🐜", "trabajo pequeño"), ("💰", "dinero"), ("🕊", "paz o libertad"),
    ("🚶", "camino o paso"),
];

/// ¿Es un carácter emoji? (rangos habituales, suficiente para este uso)
pub fn es_emoji(c: char) -> bool {
    let u = c as u32;
    (0x1F300..=0x1FAFF).contains(&u) || (0x2600..=0x27BF).contains(&u) || (0x1F000..=0x1F2FF).contains(&u) || u == 0xFE0F
}

fn declarado(e: char) -> bool {
    DICCIONARIO.iter().any(|(k, _)| k.starts_with(e))
}

pub struct Informe {
    pub repetidas: Vec<String>,
    pub puntuacion: Vec<String>,
    pub emojis_sin_declarar: Vec<char>,
    pub dominios: Vec<String>,
}

pub fn revisar(texto: &str) -> Informe {
    let mut repetidas = Vec::new();
    let mut puntuacion = Vec::new();
    let mut emojis_sin_declarar = BTreeSet::new();
    let mut dominios = BTreeSet::new();
    for linea in texto.lines() {
        // palabra repetida
        let palabras: Vec<String> = linea.split_whitespace().map(|p| p.to_lowercase()).collect();
        for par in palabras.windows(2) {
            if par[0].len() >= 4 && par[0] == par[1] && par[0].chars().all(|c| c.is_alphanumeric()) {
                repetidas.push(format!("{} {}", par[0], par[1]));
            }
        }
        // puntuación
        let chars: Vec<char> = linea.chars().collect();
        for i in 1..chars.len() {
            if chars[i - 1] == ' ' && ",.;:".contains(chars[i]) && (i < 2 || chars[i - 2] != ' ') {
                puntuacion.push(format!("« {0}»", chars[i]));
            }
            if ".,;:".contains(chars[i - 1]) && chars[i].is_uppercase() && i >= 2 && chars[i - 2].is_lowercase() {
                puntuacion.push(format!("falta espacio tras «{}»", chars[i - 1]));
            }
        }
        // emojis
        for c in linea.chars().filter(|c| es_emoji(*c)) {
            if !declarado(c) && c != '\u{fe0f}' {
                emojis_sin_declarar.insert(c);
            }
        }
        // dominios
        for palabra in linea.split_whitespace() {
            if palabra.matches('.').count() >= 1 {
                let tld = palabra.rsplit('.').next().unwrap_or("").trim_end_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
                if ["io", "com", "org", "net", "dev", "app", "moe", "wiki", "xyz", "store", "gg", "tv", "me", "co"].contains(&tld.as_str()) {
                    dominios.insert(palabra.to_string());
                }
            }
        }
    }
    Informe { repetidas, puntuacion, emojis_sin_declarar: emojis_sin_declarar.into_iter().collect(), dominios: dominios.into_iter().collect() }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("uso: revisar_texto FICHERO [--meta]");
        std::process::exit(2);
    }
    let texto = fs::read_to_string(&args[1]).unwrap_or_else(|e| {
        eprintln!("no se pudo leer {}: {e}", args[1]);
        std::process::exit(2)
    });
    let meta = args.iter().any(|a| a == "--meta");
    let i = revisar(&texto);
    let mut cuenta: BTreeMap<&str, usize> = BTreeMap::new();
    cuenta.insert("repetidas", i.repetidas.len());
    cuenta.insert("puntuación", i.puntuacion.len());
    cuenta.insert("emojis sin declarar", i.emojis_sin_declarar.len());
    cuenta.insert("dominios", i.dominios.len());
    println!("{}: {} caracteres · {:?}", args[1], texto.chars().count(), cuenta);
    for x in i.puntuacion.iter().take(5) { println!("  ✗ {x}"); }
    for e in i.emojis_sin_declarar.iter().take(5) { println!("  ✗ emoji {e}"); }
    if meta {
        for d in i.dominios.iter().take(10) { println!("  ✗ dominio en versión Meta: {d}"); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caza_los_fallos_deterministas() {
        let i = revisar("hola hola . mira.Https\n🦄 y 🛡\napi.github.com\n");
        assert!(i.repetidas.iter().any(|x| x.starts_with("hola")));
        assert!(!i.puntuacion.is_empty());
        assert!(i.emojis_sin_declarar.contains(&'🦄'));
        assert!(!i.emojis_sin_declarar.contains(&'🛡'));
        assert!(i.dominios.iter().any(|d| d.contains("github.com")));
    }

    #[test]
    fn el_texto_limpio_pasa() {
        let i = revisar("Hola, mundo. Todo bien.\n🛡 protegido\n");
        assert!(i.repetidas.is_empty());
        assert!(i.puntuacion.is_empty(), "{:?}", i.puntuacion);
        assert!(i.emojis_sin_declarar.is_empty());
    }
}

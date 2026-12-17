//! anotar_emojis.rs · añade a una publicación su índice de emojis (adaptado a la pieza).
//!
//! Qué hace : lee la pieza, cuenta los emojis que usa, y le añade (si no lo tiene) una
//!            sección «📇 Índice de emojis» con SOLO los usados, su significado del
//!            diccionario de la casa y la primera sección donde aparecen. No es una
//!            copia: dos piezas distintas producen índices distintos.
//! Qué no hace: no cambia el cuerpo, no inventa emojis y no toca las variantes
//!            (se regeneran después con generar_variantes).
//! Uso: anotar_emojis PIEZA.md [...]

use std::fs;
use std::process::ExitCode;

const MARCA: &str = "## 📇 Índice de emojis";

const DICCIONARIO: &[(&str, &str)] = &[
    ("🛡️", "protección o seguridad"),
    ("⚠️", "advertencia o peligro"),
    ("✅", "comprobado o hecho"),
    ("❌", "fallo o no"),
    ("🧪", "prueba o medición"),
    ("📊", "datos o tabla"),
    ("🔗", "enlace"),
    ("📤", "compartir"),
    ("🕳️", "hueco declarado"),
    ("⚖️", "veredicto"),
    ("🔁", "actualización o repetición"),
    ("🧾", "constancia o recibo"),
    ("🗺️", "mapa o índice"),
    ("⚡", "resumen rápido"),
    ("❓", "pregunta"),
    ("🌱", "origen o semilla"),
    ("🌐", "red o internet"),
    ("🏪", "tienda"),
    ("🛠️", "herramienta"),
    ("📚", "bibliografía o guía"),
    ("😄", "humor o meme"),
    ("💓", "firma de la casa"),
    ("🔍", "verificación"),
    ("📖", "lectura"),
    ("📌", "nota o corrección"),
    ("🧠", "memoria o razonamiento"),
    ("💾", "almacenamiento"),
    ("🔒", "privacidad"),
    ("👶", "para principiantes"),
    ("🔧", "arreglo o configuración"),
    ("🎙️", "grabación o audio"),
    ("🎵", "música"),
    ("🪪", "identidad o ficha"),
    ("📀", "discos u obra"),
    ("🕯️", "homenaje o memoria"),
    ("📦", "paquete"),
    ("🎧", "playlist"),
    ("🪞", "espejo o copia"),
    ("🧩", "módulo o pieza"),
    ("📜", "regla o licencia"),
    ("🌙", "segundo plano o nocturno"),
    ("🔑", "llave o clave"),
    ("🧭", "brújula u orientación"),
    ("📈", "métrica o tendencia"),
    ("🕵️", "diagnóstico o investigación"),
    ("🎮", "juego"),
    ("📱", "teléfono"),
    ("💻", "ordenador"),
    ("🔢", "cifra"),
    ("🧮", "algoritmo o cuenta"),
    ("🗄️", "base de datos"),
    ("🖥️", "servidor"),
    ("🔌", "API o conector"),
    ("🌊", "marea o lector"),
    ("🔐", "llaves o seguridad"),
    ("🧰", "caja de herramientas"),
    ("★", "estrella o valoración"),
    ("✗", "fallo o no"),
    ("🌿", "naturaleza o rama"),
    ("🏠", "inicio o casa"),
    ("🏷", "etiqueta"),
    ("🐍", "Python"),
    ("🐞", "error o bicho"),
    ("💽", "disco o datos"),
    ("📎", "adjunto"),
    ("🔋", "batería"),
    ("🙋", "pregunta o ayuda"),
    ("🤝", "acuerdo o ayuda"),
    ("🧑", "persona"),
    ("🧬", "arquitectura o genealogía"),
    ("⚔", "conflicto o lucha"),
    ("⛓", "cadena o esclavitud"),
    ("🌤", "esperanza o clima"),
    ("🌾", "cosecha o abundancia"),
    ("🐜", "trabajo pequeño o constancia"),
    ("💰", "dinero"),
    ("🕊", "paz o libertad"),
    ("🚶", "camino o paso"),
];

fn significado(clave: &str) -> Option<&'static str> {
    DICCIONARIO.iter().find(|(e, _)| *e == clave).map(|(_, s)| *s)
}

/// El mismo conjunto de caracteres que el patrón `EMOJI` de la casa.
fn es_emoji(c: char) -> bool {
    matches!(c as u32, 0x1F300..=0x1FAFF | 0x2600..=0x27BF | 0x1F000..=0x1F2FF | 0xFE0F)
}

/// Secciones como `secciones()` en Python: (título, cuerpo) por cada encabezado.
fn secciones(texto: &str) -> Vec<(String, String)> {
    let mut salida: Vec<(String, String)> = Vec::new();
    let mut titulo_actual: Option<String> = None;
    let mut cuerpo = String::new();
    for linea in texto.split('\n') {
        let n = linea.chars().take_while(|c| *c == '#').count().min(7);
        let resto = if n <= linea.len() { &linea[n..] } else { "" };
        let resto = resto.trim_start();
        if (1..=6).contains(&n) && !resto.is_empty() {
            if let Some(t) = titulo_actual.take() {
                salida.push((t, std::mem::take(&mut cuerpo)));
            }
            titulo_actual = Some(resto.trim().to_string());
        } else if titulo_actual.is_some() {
            cuerpo.push_str(linea);
            cuerpo.push('\n');
        }
    }
    if let Some(t) = titulo_actual {
        salida.push((t, cuerpo));
    }
    salida
}

/// (clave, significado, veces, primera sección), en orden de aparición, y los no declarados.
fn indice(texto: &str) -> (Vec<(String, String, usize, String)>, Vec<String>) {
    let mut usados: Vec<(char, usize)> = Vec::new();
    for c in texto.chars() {
        if c != '\u{fe0f}' && es_emoji(c) {
            match usados.iter_mut().find(|(e, _)| *e == c) {
                Some((_, n)) => *n += 1,
                None => usados.push((c, 1)),
            }
        }
    }
    let mut no_declarados: Vec<String> = Vec::new();
    for (e, _) in &usados {
        let s = e.to_string();
        if significado(&s).is_none() && significado(&format!("{s}\u{fe0f}")).is_none() {
            no_declarados.push(s);
        }
    }
    no_declarados.sort();
    no_declarados.dedup();

    let seccs = secciones(texto);
    let mut salida = Vec::new();
    for (e, veces) in usados {
        let s = e.to_string();
        let clave = if significado(&s).is_some() {
            s.clone()
        } else if significado(&format!("{s}\u{fe0f}")).is_some() {
            format!("{s}\u{fe0f}")
        } else {
            s.clone()
        };
        let Some(sig) = significado(&clave) else { continue };
        let mut donde = "cuerpo".to_string();
        for (titulo, cuerpo) in &seccs {
            let junto = format!("{titulo}{cuerpo}");
            if junto.contains(&clave) {
                donde = titulo.chars().take(50).collect();
                break;
            }
        }
        salida.push((clave, sig.to_string(), veces, donde));
    }
    (salida, no_declarados)
}

/// Devuelve el texto anotado, o `None` si no procede (ya tiene el índice o no hay emojis).
pub fn anotar_texto(t: &str) -> Option<String> {
    if t.contains(MARCA) {
        return None;
    }
    let (entradas, _) = indice(t);
    if entradas.is_empty() {
        return None;
    }
    let mut lineas = vec![
        MARCA.to_string(),
        String::new(),
        "Los emojis de esta pieza, en orden de aparición:".to_string(),
        String::new(),
    ];
    for (emoji, sig, veces, donde) in entradas {
        lineas.push(format!("- {emoji} **{sig}** · {veces} vez/veces · primera vez en: {donde}"));
    }
    lineas.push(String::new());
    lineas.push("Este índice se genera del texto de la pieza (`anotar_emojis`): no se copia de otra lista.".to_string());
    lineas.push(String::new());
    Some(format!("{}\n\n---\n\n{}", t.trim_end(), lineas.join("\n")))
}

fn main() -> ExitCode {
    let mut cambiadas = 0;
    for ruta in std::env::args().skip(1) {
        let Ok(t) = fs::read_to_string(&ruta) else { continue };
        if let Some(nuevo) = anotar_texto(&t) {
            if fs::write(&ruta, nuevo).is_ok() {
                cambiadas += 1;
                let nombre = std::path::Path::new(&ruta)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                println!("  anotado: {nombre}");
            }
        }
    }
    println!("  {cambiadas} pieza(s) con índice nuevo");
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dos_piezas_distintas_dan_indices_distintos() {
        let a = anotar_texto("# Pieza A\n\n⚡ Una página.\n\n🔗 Enlaces.\n").unwrap();
        let b = anotar_texto("# Pieza B\n\n🧪 Prueba.\n\n✅ Hecho.\n").unwrap();
        assert!(a.contains("⚡"));
        assert!(!a.contains("🧪"));
        assert!(b.contains("🧪"));
        assert!(b.contains("✅"));
        assert_ne!(a, b);
    }

    #[test]
    fn el_emoji_no_declarado_no_entra() {
        let (entradas, no_declarados) = indice("🦄 y 🛡️\n");
        assert!(entradas.iter().all(|(e, _, _, _)| e != "🦄"));
        assert!(no_declarados.contains(&"🦄".to_string()));
    }

    #[test]
    fn la_variante_con_selector_se_agrupa() {
        // 🛡 + FE0F es una sola entrada, con el significado del diccionario
        let (entradas, _) = indice("🛡️ protegido\n");
        assert_eq!(entradas.len(), 1);
        assert_eq!(entradas[0].0, "🛡️");
        assert_eq!(entradas[0].2, 1);
    }

    #[test]
    fn no_se_anota_dos_veces() {
        let una = anotar_texto("# T\n\n📊 Datos.\n").unwrap();
        assert!(anotar_texto(&una).is_none());
    }

    #[test]
    fn sin_emojis_conocidos_no_hay_indice() {
        assert!(anotar_texto("# T\n\nSin emojis.\n").is_none());
    }

    #[test]
    fn la_primera_seccion_se_registra() {
        let (entradas, _) = indice("# Título\n\nTexto.\n\n## 🧪 Prueba\n\n⚡ aquí.\n");
        let e = entradas.iter().find(|(e, _, _, _)| e == "⚡").unwrap();
        assert_eq!(e.3, "🧪 Prueba");
    }
}

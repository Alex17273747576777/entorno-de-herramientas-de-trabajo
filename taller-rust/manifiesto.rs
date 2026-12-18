//! manifiesto.rs · metadatos de una carpeta de contenido para transiciones precisas.
//!
//! Qué hace : recorre una carpeta, detecta el TIPO REAL de cada fichero por sus bytes
//!            (no por su extensión), mide tamaño y SHA-256 y, si `ffprobe` está
//!            disponible, añade duración y resolución de audio/vídeo. Escribe un JSON
//!            con el orden de transición estable y el resumen por tipo.
//! Qué no hace: no convierte ni reproduce nada; no inventa duración si no puede medirla
//!            (la declara ausente).
//! Uso: manifiesto CARPETA [--json SALIDA.json] [--sin-media]

mod comun;

use comun::{cual, sha256, Json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// El tipo real por los primeros bytes; la extensión no decide.
pub fn tipo_real(datos: &[u8]) -> &'static str {
    let empieza = |firma: &[u8]| datos.starts_with(firma);
    if empieza(&[0x89, b'P', b'N', b'G']) { "imagen/png" }
    else if empieza(&[0xFF, 0xD8, 0xFF]) { "imagen/jpeg" }
    else if empieza(b"GIF8") { "imagen/gif" }
    else if empieza(b"RIFF") && datos.get(8..12) == Some(b"WEBP") { "imagen/webp" }
    else if empieza(b"%PDF") { "documento/pdf" }
    else if empieza(b"PK\x03\x04") { "archivo/zip" }
    else if empieza(&[0x7f, b'E', b'L', b'F']) { "binario/elf" }
    else if datos.get(4..8) == Some(b"ftyp") { "video/mp4" }
    else if empieza(b"ID3") { "audio/mp3" }
    else if empieza(b"OggS") { "audio/ogg" }
    else if empieza(b"RIFF") { "audio/wav" }
    else if !datos.contains(&0) && std::str::from_utf8(datos).is_ok() { "texto" }
    else { "desconocido" }
}

fn recorre(dir: &Path, salida: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().map(|n| n != ".git").unwrap_or(true) {
                recorre(&p, salida);
            }
        } else if p.is_file() {
            salida.push(p);
        }
    }
}

/// (duración, resolución) de un audio/vídeo con ffprobe; None si no se puede medir.
pub fn media(ruta: &Path) -> Option<(String, String)> {
    let ff = cual("ffprobe")?;
    let out = Command::new(ff)
        .args(["-v", "error", "-show_entries", "format=duration:stream=width,height", "-of", "json"])
        .arg(ruta)
        .output()
        .ok()?;
    let v = Json::parse(&String::from_utf8_lossy(&out.stdout))?;
    let duracion = v.get("format")?.get("duration")?.as_str()?.to_string();
    let stream = match v.get("streams")? {
        Json::Arr(a) => a.first()?,
        _ => return None,
    };
    let w = stream.get("width").and_then(Json::as_i64).unwrap_or(0);
    let h = stream.get("height").and_then(Json::as_i64).unwrap_or(0);
    Some((duracion, if w > 0 && h > 0 { format!("{w}x{h}") } else { "sin resolución".into() }))
}

pub fn manifiesto(carpeta: &Path, con_media: bool) -> Json {
    let mut ficheros = Vec::new();
    recorre(carpeta, &mut ficheros);
    ficheros.sort();
    let mut entradas = Vec::new();
    let mut por_tipo: BTreeMap<String, i64> = BTreeMap::new();
    let mut total: u64 = 0;
    let mut orden = Vec::new();
    for f in &ficheros {
        let Ok(datos) = fs::read(f) else { continue };
        let tipo = tipo_real(&datos).to_string();
        let bytes = datos.len() as u64;
        total += bytes;
        *por_tipo.entry(tipo.clone()).or_insert(0) += 1;
        let rel = f.strip_prefix(carpeta).unwrap_or(f).to_string_lossy().to_string();
        orden.push(Json::str(rel.clone()));
        let mut campos = vec![
            ("ruta", Json::str(rel)),
            ("tipo", Json::str(tipo)),
            ("bytes", Json::int(bytes as i64)),
            ("sha256", Json::str(sha256(&datos))),
        ];
        if con_media {
            if let Some((dur, res)) = media(f) {
                campos.push(("duracion_s", Json::str(dur)));
                campos.push(("resolucion", Json::str(res)));
            }
        }
        entradas.push(Json::obj(campos));
    }
    Json::obj(vec![
        ("carpeta", Json::str(carpeta.display().to_string())),
        ("total_ficheros", Json::int(entradas.len() as i64)),
        ("peso_total_bytes", Json::int(total as i64)),
        ("por_tipo", Json::Obj(por_tipo.into_iter().map(|(k, v)| (k, Json::int(v))).collect())),
        ("orden_de_transicion", Json::Arr(orden)),
        ("ficheros", Json::Arr(entradas)),
    ])
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut carpeta: Option<PathBuf> = None;
    let mut salida: Option<PathBuf> = None;
    let mut con_media = true;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--json" => salida = Some(PathBuf::from(argv.next().unwrap_or_default())),
            "--sin-media" => con_media = false,
            otro => carpeta = Some(PathBuf::from(otro)),
        }
    }
    let Some(carpeta) = carpeta else {
        println!("uso: manifiesto CARPETA [--json SALIDA.json] [--sin-media]");
        return ExitCode::from(2);
    };
    if !carpeta.is_dir() {
        println!("no es una carpeta: {}", carpeta.display());
        return ExitCode::from(2);
    }
    let doc = manifiesto(&carpeta, con_media);
    if let Some(ruta) = salida {
        if let Some(dir) = ruta.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if fs::write(&ruta, doc.to_pretty()).is_ok() {
            println!("manifiesto escrito en {}", ruta.display());
        }
    } else {
        println!("{}", doc.to_pretty());
    }
    if con_media && cual("ffprobe").is_none() {
        eprintln!("aviso: ffprobe no está instalado; duración y resolución quedan sin medir (declarado)");
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arbol(nombre: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        base
    }

    #[test]
    fn el_tipo_se_detecta_por_los_bytes_no_por_la_extension() {
        assert_eq!(tipo_real(&[0x89, b'P', b'N', b'G', 0, 0]), "imagen/png");
        assert_eq!(tipo_real(b"%PDF-1.7"), "documento/pdf");
        assert_eq!(tipo_real(b"PK\x03\x04resto"), "archivo/zip");
        assert_eq!(tipo_real(b"hola, mundo"), "texto");
        assert_eq!(tipo_real(b"con\x00nul"), "desconocido");
        assert_eq!(tipo_real(&[0x7f, b'E', b'L', b'F']), "binario/elf");
    }

    #[test]
    fn el_manifiesto_lista_y_resume() {
        let base = arbol("manifiesto-test");
        fs::write(base.join("a.txt"), "hola").unwrap();
        fs::write(base.join("b.png"), [0x89, b'P', b'N', b'G', 0, 0]).unwrap();
        fs::create_dir_all(base.join("sub")).unwrap();
        fs::write(base.join("sub/c.txt"), "otro").unwrap();
        let doc = manifiesto(&base, false);
        assert_eq!(doc.get("total_ficheros").and_then(Json::as_i64), Some(3));
        let tipos = match doc.get("por_tipo").unwrap() {
            Json::Obj(o) => o.clone(),
            _ => panic!("sin por_tipo"),
        };
        assert_eq!(tipos.iter().find(|(k, _)| k == "texto").unwrap().1.as_i64(), Some(2));
        assert_eq!(tipos.iter().find(|(k, _)| k == "imagen/png").unwrap().1.as_i64(), Some(1));
        // orden de transición estable y ordenado
        let orden = match doc.get("orden_de_transicion").unwrap() {
            Json::Arr(a) => a.iter().filter_map(Json::as_str).map(str::to_string).collect::<Vec<_>>(),
            _ => panic!("sin orden"),
        };
        let mut ordenado = orden.clone();
        ordenado.sort();
        assert_eq!(orden, ordenado);
        assert_eq!(orden.len(), 3);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn el_hash_es_el_mismo_para_el_mismo_contenido() {
        let base = arbol("manifiesto-test2");
        fs::write(base.join("uno.txt"), "igual").unwrap();
        fs::write(base.join("dos.txt"), "igual").unwrap();
        let doc = manifiesto(&base, false);
        let hashes: Vec<String> = match doc.get("ficheros").unwrap() {
            Json::Arr(a) => a
                .iter()
                .filter_map(|f| f.get("sha256").and_then(Json::as_str).map(str::to_string))
                .collect(),
            _ => panic!("sin ficheros"),
        };
        assert_eq!(hashes.len(), 2);
        assert_eq!(hashes[0], hashes[1]);
        let _ = fs::remove_dir_all(&base);
    }
}

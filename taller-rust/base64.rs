//! base64.rs · codifica y decodifica en base64 estándar (RFC 4648), sin dependencias.
//!
//! Qué hace : convierte bytes a base64 y de vuelta, aceptando saltos de línea y espacios
//!            al decodificar (lo que llega de una API o de un correo). Lo necesita la capa
//!            de red: la API de contenidos de GitHub viaja en base64.
//! Qué no hace: no usa variantes URL-safe (`-_`) ni valida que el contenido decodificado
//!            sea texto.
//! Uso: base64 [FICHERO] [--decodificar]   (sin fichero lee la entrada estándar)

mod comun;

use std::io::{Read, Write};
use std::process::ExitCode;

const ALFABETO: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn codifica(datos: &[u8]) -> String {
    let mut out = String::new();
    for trozo in datos.chunks(3) {
        let b = [trozo[0], *trozo.get(1).unwrap_or(&0), *trozo.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(ALFABETO[((n >> 18) & 63) as usize] as char);
        out.push(ALFABETO[((n >> 12) & 63) as usize] as char);
        out.push(if trozo.len() > 1 { ALFABETO[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if trozo.len() > 2 { ALFABETO[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn valor(c: u8) -> Option<u32> {
    ALFABETO.iter().position(|x| *x == c).map(|p| p as u32)
}

pub fn decodifica(texto: &str) -> Option<Vec<u8>> {
    let limpio: Vec<u8> = texto.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    if limpio.len() % 4 != 0 {
        return None;
    }
    let mut out = Vec::new();
    for trozo in limpio.chunks(4) {
        let relleno = trozo.iter().filter(|c| **c == b'=').count();
        if relleno > 2 || (relleno > 0 && !trozo[4 - relleno..].iter().all(|c| *c == b'=')) {
            return None;
        }
        let v: Vec<u32> = trozo.iter().take(4 - relleno).map(|c| valor(*c)).collect::<Option<_>>()?;
        if v.len() < 2 {
            return None;
        }
        let n = (v[0] << 18) | (v[1] << 12) | (v.get(2).copied().unwrap_or(0) << 6) | v.get(3).copied().unwrap_or(0);
        out.push(((n >> 16) & 0xFF) as u8);
        if v.len() > 2 {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if v.len() > 3 {
            out.push((n & 0xFF) as u8);
        }
    }
    Some(out)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut ruta: Option<String> = None;
    let mut decodificar = false;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--decodificar" | "-d" => decodificar = true,
            otro => ruta = Some(otro.to_string()),
        }
    }
    let datos = match &ruta {
        Some(r) => match std::fs::read(r) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("no se pudo leer {r}: {e}");
                return ExitCode::from(2);
            }
        },
        None => {
            let mut d = Vec::new();
            let _ = std::io::stdin().read_to_end(&mut d);
            d
        }
    };
    if decodificar {
        match decodifica(&String::from_utf8_lossy(&datos)) {
            Some(b) => {
                let _ = std::io::stdout().write_all(&b);
                ExitCode::from(0)
            }
            None => {
                eprintln!("entrada base64 inválida");
                ExitCode::from(1)
            }
        }
    } else {
        println!("{}", codifica(&datos));
        ExitCode::from(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_vectores_oficiales_rfc4648() {
        for (entrada, esperado) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(codifica(entrada.as_bytes()), esperado, "{entrada:?}");
            assert_eq!(decodifica(esperado), Some(entrada.as_bytes().to_vec()), "{esperado:?}");
        }
    }

    #[test]
    fn ida_y_vuelta_con_bytes_no_texto() {
        let datos: Vec<u8> = (0..=255).collect();
        let ida = codifica(&datos);
        assert_eq!(decodifica(&ida), Some(datos));
    }

    #[test]
    fn se_ignoran_espacios_y_saltos() {
        assert_eq!(decodifica("Zm9v\nYmFy"), Some(b"foobar".to_vec()));
        assert_eq!(decodifica(" Zm9v "), Some(b"foo".to_vec()));
    }

    #[test]
    fn lo_invalido_devuelve_none() {
        assert_eq!(decodifica("Zm9vY"), None, "longitud no múltiplo de 4");
        assert_eq!(decodifica("!!!!"), None, "símbolos fuera del alfabeto");
        assert_eq!(decodifica("Zg==="), None, "demasiado relleno");
        assert_eq!(decodifica("Z=g="), None, "relleno en medio");
    }
}

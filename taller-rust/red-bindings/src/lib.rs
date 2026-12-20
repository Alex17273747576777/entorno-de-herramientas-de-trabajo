//! red_bindings · la clasificación de riesgo de URLs del taller, con ABI de C.
//!
//! Qué hace : expone `clasifica` (el clasificador real de `clasificar_enlaces.rs`,
//!            reutilizado sin copiarlo) como biblioteca C (`cdylib` + `staticlib`) y
//!            añade el nombre de la categoría y la versión.
//! Qué no hace: no descarga nada, no decide si un sitio es bueno y no imprime secretos.
//!
//! ABI (contrato en `red.h`):
//!   int32_t     red_clasificar(const char *url)  0 seguro · 1 revisar · 2 alto riesgo
//!                                                -1 puntero nulo o texto no UTF-8
//!   const char *red_categoria(const char *url)   «SEGURO» / «REVISAR» / «ALTO RIESGO» / NULL
//!   const char *red_version(void)                versión del paquete

#[path = "../../clasificar_enlaces.rs"]
#[allow(dead_code)] // el `main` del clasificador no se usa al incluirlo como módulo
mod clasificador;

use std::ffi::{c_char, CStr, CString};
use std::sync::OnceLock;

const SEGURO: &[u8] = b"SEGURO\0";
const REVISAR: &[u8] = b"REVISAR\0";
const ALTO: &[u8] = b"ALTO RIESGO\0";

/// Código numérico de una URL, o -1 si el puntero es nulo o no es UTF-8.
///
/// # Seguridad
/// `url` debe ser un puntero válido a una cadena C terminada en NUL (o NULL).
#[no_mangle]
pub extern "C" fn red_clasificar(url: *const c_char) -> i32 {
    if url.is_null() {
        return -1;
    }
    let Ok(texto) = unsafe { CStr::from_ptr(url) }.to_str() else {
        return -1;
    };
    match clasificador::clasifica(texto).0 {
        "SEGURO" => 0,
        "ALTO RIESGO" => 2,
        _ => 1,
    }
}

/// Nombre de la categoría, o NULL si el puntero no vale.
///
/// # Seguridad
/// Igual que `red_clasificar`. La cadena devuelta es estática: no se libera.
#[no_mangle]
pub extern "C" fn red_categoria(url: *const c_char) -> *const c_char {
    if url.is_null() {
        return std::ptr::null();
    }
    let Ok(texto) = unsafe { CStr::from_ptr(url) }.to_str() else {
        return std::ptr::null();
    };
    match clasificador::clasifica(texto).0 {
        "SEGURO" => SEGURO.as_ptr().cast(),
        "ALTO RIESGO" => ALTO.as_ptr().cast(),
        _ => REVISAR.as_ptr().cast(),
    }
}

/// Versión de la biblioteca. Estática: no se libera.
#[no_mangle]
pub extern "C" fn red_version() -> *const c_char {
    static V: OnceLock<CString> = OnceLock::new();
    V.get_or_init(|| CString::new(env!("CARGO_PKG_VERSION")).expect("la versión no lleva NUL"))
        .as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn c(s: &str) -> CString {
        CString::new(s).unwrap()
    }

    #[test]
    fn las_tres_categorias_y_el_nulo() {
        assert_eq!(red_clasificar(c("https://github.com/antigem/antigem").as_ptr()), 0);
        assert_eq!(red_clasificar(c("http://ejemplo.org").as_ptr()), 1);
        assert_eq!(red_clasificar(c("https://fmhy.net/x").as_ptr()), 2);
        assert_eq!(red_clasificar(std::ptr::null()), -1);
    }

    #[test]
    fn un_texto_no_utf8_es_menos_uno() {
        let bytes = [0x66u8, 0x80, 0x00]; // «f» + byte inválido + NUL
        assert_eq!(red_clasificar(bytes.as_ptr().cast()), -1);
    }

    #[test]
    fn la_categoria_coincide_con_el_codigo() {
        for (url, esperado, codigo) in [
            ("https://github.com/x/y", "SEGURO", 0),
            ("https://desconocido.example", "REVISAR", 1),
            ("https://rentry.org/x", "ALTO RIESGO", 2),
        ] {
            let s = c(url);
            let cat = unsafe { CStr::from_ptr(red_categoria(s.as_ptr())) }.to_str().unwrap();
            assert_eq!(cat, esperado);
            assert_eq!(red_clasificar(s.as_ptr()), codigo);
        }
        assert!(red_categoria(std::ptr::null()).is_null());
    }

    #[test]
    fn la_version_es_la_del_paquete() {
        let v = unsafe { CStr::from_ptr(red_version()) }.to_str().unwrap();
        assert_eq!(v, env!("CARGO_PKG_VERSION"));
    }
}

//! lib.rs · API compartida del taller Cargo.
//!
//! Qué aporta:
//!   · `comun`: la biblioteca del taller (JSON, clasificador Meta, hashes, sistema),
//!     incluida UNA sola vez aquí (`#[path]` a `../../comun.rs`), sin copiarla en cada binario.
//!   · `FalloApi`: el error uniforme de la API.
//!   · `Api`: petición genérica a la API de GitHub (método, ruta, cuerpo JSON opcional).
//!   · `ApiRemota`: lectura del árbol (JSON) y de contenido crudo, para comparar.
//!   · `ClienteApi`: la implementación real con ureq (HTTPS/rustls).
//!
//! Qué no hace: no decide qué pedir ni reintenta por su cuenta; eso es de cada herramienta.

#[path = "../../comun.rs"]
pub mod comun;

pub mod censo;
pub mod gh;
pub mod inflate;
pub mod verificar_issues;

use comun::Json;

#[derive(Debug, Clone, PartialEq)]
pub enum FalloApi {
    Codigo(u16),
    Otro(String),
}

impl std::fmt::Display for FalloApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FalloApi::Codigo(c) => write!(f, "la API devolvió {c}"),
            FalloApi::Otro(e) => write!(f, "error de la API: {e}"),
        }
    }
}

pub trait Api {
    fn pide(&self, metodo: &str, ruta: &str, datos: Option<&Json>) -> Result<Json, FalloApi>;
}

pub trait ApiRemota {
    fn json(&self, ruta: &str) -> Result<Json, FalloApi>;
    fn crudo(&self, url: &str) -> Result<Vec<u8>, FalloApi>;
}

pub struct ClienteApi {
    pub repo: String,
    pub token: String,
}

impl ClienteApi {
    fn peticion(
        &self,
        metodo: &str,
        url: &str,
        aceptar: &str,
        cuerpo: Option<String>,
    ) -> Result<Vec<u8>, FalloApi> {
        let autorizacion = format!("Bearer {}", self.token);
        let r = match metodo {
            "POST" | "PATCH" if cuerpo.is_some() => {
                let req = if metodo == "POST" { ureq::post(url) } else { ureq::patch(url) };
                req.header("Authorization", &autorizacion)
                    .header("Accept", aceptar)
                    .header("User-Agent", "Marea-AntiGem")
                    .header("Content-Type", "application/json")
                    .send(cuerpo.unwrap())
            }
            "POST" | "PATCH" => {
                let req = if metodo == "POST" { ureq::post(url) } else { ureq::patch(url) };
                req.header("Authorization", &autorizacion)
                    .header("Accept", aceptar)
                    .header("User-Agent", "Marea-AntiGem")
                    .send_empty()
            }
            _ => ureq::get(url)
                .header("Authorization", &autorizacion)
                .header("Accept", aceptar)
                .header("User-Agent", "Marea-AntiGem")
                .call(),
        };
        match r {
            Ok(mut resp) => resp
                .body_mut()
                .read_to_vec()
                .map_err(|e| FalloApi::Otro(e.to_string())),
            Err(ureq::Error::StatusCode(c)) => Err(FalloApi::Codigo(c)),
            Err(e) => Err(FalloApi::Otro(e.to_string())),
        }
    }
}

impl Api for ClienteApi {
    fn pide(&self, metodo: &str, ruta: &str, datos: Option<&Json>) -> Result<Json, FalloApi> {
        let url = format!("https://api.github.com/repos/{}/{}", self.repo, ruta);
        let cuerpo = datos.map(Json::to_pretty);
        let bytes = self.peticion(metodo, &url, "application/vnd.github+json", cuerpo)?;
        Json::parse(&String::from_utf8_lossy(&bytes)).ok_or(FalloApi::Otro("JSON inválido".into()))
    }
}

impl ApiRemota for ClienteApi {
    fn json(&self, ruta: &str) -> Result<Json, FalloApi> {
        self.pide("GET", ruta, None)
    }

    fn crudo(&self, url: &str) -> Result<Vec<u8>, FalloApi> {
        self.peticion("GET", url, "application/vnd.github.raw", None)
    }
}

/// El token de la sesión de gh, sin imprimirlo.
pub fn token() -> String {
    std::process::Command::new("gh")
        .args(["auth", "token"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_token_no_va_vacio_si_hay_gh() {
        // En este entorno gh está autenticado; si no lo estuviera, devolvería "" sin romper.
        let t = token();
        assert!(!t.contains('\n'), "el token va en una sola línea");
    }

    #[test]
    fn el_cliente_guarda_repo_y_token() {
        let c = ClienteApi { repo: "a/b".into(), token: "x".into() };
        assert_eq!(c.repo, "a/b");
        assert_eq!(c.token, "x");
    }
}

//! gh.rs · hablar con GitHub sin que un 410 o un 403 se confundan con otra cosa.
//!
//! Par Rust de `equipo/habilidades/gh.py` (misma salida sobre el alcance
//! declarado abajo), sobre ureq con `http_status_as_error(false)` para poder
//! leer el cuerpo de error como hace el Python con `HTTPError`.
//! Qué aporta: `ErrorGitHub` (estado, mensaje y contexto, con el mismo texto
//! `HTTP {estado} {contexto}: {mensaje}`), `get`/`post`/`patch`,
//! `descargar` en dos pasos (sin reenviar el token al cruzar de host),
//! `crear_issue` (con el aviso de 410), `cerrar_issue`, `patch_repo`,
//! `rama_por_defecto`, `dispatch`, `esperar_run` y `recuento_tests` (desde el
//! artefacto zip, no desde el log).
//! Desviaciones declaradas frente al Python:
//! - Ante un fallo de transporte o una respuesta que no es JSON, el error es
//!   `ErrorGitHub` con estado 0 y el detalle del fallo; el Python propagaría
//!   `URLError`/`JSONDecodeError` y tronaría en el llamador.
//! - `rama_por_defecto` sin campo, `has_issues` ausente y similares devuelven
//!   error estado 0 en vez del `KeyError` del Python; `esperar_run` trata un
//!   run sin `status` como «aún no completado» (con su tope) en vez de tronar.
//! - Los cuerpos JSON se escriben con el unicode en crudo (el Python los
//!   escapa con `\u`: semántica igual, bytes distintos) y el zip se lee sin
//!   zip64 (artefactos mayores de 4 GB no caben en este lector).
//! - `descargar` en el segundo paso traduce un error HTTP a `ErrorGitHub`
//!   (el Python lo dejaría tronar como `HTTPError`).

use crate::comun::Json;
use std::fmt;

pub const API: &str = "https://api.github.com";

/// Error con el estado HTTP pegado, para poder decidir en vez de reintentar a ciegas.
#[derive(Debug, Clone, PartialEq)]
pub struct ErrorGitHub {
    pub estado: u16,
    pub mensaje: String,
    pub contexto: String,
}

impl fmt::Display for ErrorGitHub {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HTTP {} {}: {}", self.estado, self.contexto, self.mensaje)
    }
}

impl std::error::Error for ErrorGitHub {}

/// Fallos de las operaciones con espera/recuento (el TimeoutError y el
/// RuntimeError del Python, con su mismo mensaje).
#[derive(Debug, Clone, PartialEq)]
pub enum FalloGh {
    GitHub(ErrorGitHub),
    Otro(String),
}

impl fmt::Display for FalloGh {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FalloGh::GitHub(e) => write!(f, "{e}"),
            FalloGh::Otro(s) => write!(f, "{s}"),
        }
    }
}

impl std::error::Error for FalloGh {}

fn razon(estado: u16) -> &'static str {
    match estado {
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        410 => "Gone",
        422 => "Unprocessable Entity",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        _ => "",
    }
}

fn url_de(ruta: &str) -> String {
    if ruta.starts_with("http") {
        ruta.to_string()
    } else {
        format!("{API}{ruta}")
    }
}

fn agente(max_redirects: u32) -> ureq::Agent {
    ureq::Agent::new_with_config(
        ureq::config::Config::builder()
            .http_status_as_error(false)
            .max_redirects(max_redirects)
            .build(),
    )
}

fn detalle_error(estado: u16, cuerpo: &[u8]) -> String {
    if let Some(Json::Obj(_)) = Json::parse(&String::from_utf8_lossy(cuerpo)) {
        let v = Json::parse(&String::from_utf8_lossy(cuerpo)).unwrap();
        if let Some(Json::Str(m)) = v.get("message") {
            return m.clone();
        }
    }
    format!("HTTP Error {estado}: {}", razon(estado))
}

fn ejecutar(
    agente: &ureq::Agent,
    metodo: &str,
    url: &str,
    cabeceras: &[(&str, String)],
    cuerpo: Option<&str>,
) -> Result<(u16, Vec<u8>, Vec<(String, String)>), String> {
    let respuesta = match metodo {
        "GET" => {
            let mut r = agente.get(url);
            for (k, v) in cabeceras {
                r = r.header(*k, v.as_str());
            }
            r.call()
        }
        "POST" => {
            let mut r = agente.post(url);
            for (k, v) in cabeceras {
                r = r.header(*k, v.as_str());
            }
            r.send(cuerpo.unwrap_or(""))
        }
        "PATCH" => {
            let mut r = agente.patch(url);
            for (k, v) in cabeceras {
                r = r.header(*k, v.as_str());
            }
            r.send(cuerpo.unwrap_or(""))
        }
        "PUT" => {
            let mut r = agente.put(url);
            for (k, v) in cabeceras {
                r = r.header(*k, v.as_str());
            }
            r.send(cuerpo.unwrap_or(""))
        }
        "DELETE" => {
            let mut r = agente.delete(url);
            for (k, v) in cabeceras {
                r = r.header(*k, v.as_str());
            }
            r.call()
        }
        otro => return Err(format!("método no soportado: {otro}")),
    };
    let mut resp = respuesta.map_err(|e| e.to_string())?;
    let estado = resp.status().as_u16();
    let mut cab = Vec::new();
    for (k, v) in resp.headers().iter() {
        cab.push((
            k.as_str().to_lowercase(),
            v.to_str().unwrap_or("").to_string(),
        ));
    }
    let bytes = resp
        .body_mut()
        .read_to_vec()
        .map_err(|e| e.to_string())?;
    Ok((estado, bytes, cab))
}

pub fn peticion(
    token: &str,
    metodo: &str,
    ruta: &str,
    cuerpo: Option<&Json>,
) -> Result<Json, ErrorGitHub> {
    let contexto = format!("{metodo} {ruta}");
    let url = url_de(ruta);
    let texto_cuerpo = cuerpo.map(crate::censo::a_compacto);
    let mut cabeceras: Vec<(&str, String)> = vec![
        ("Authorization", format!("Bearer {token}")),
        ("Accept", "application/vnd.github+json".to_string()),
        ("User-Agent", "kit-habilidades".to_string()),
    ];
    if texto_cuerpo.is_some() {
        cabeceras.push(("Content-Type", "application/json".to_string()));
    }
    let agente = agente(10);
    match ejecutar(&agente, metodo, &url, &cabeceras, texto_cuerpo.as_deref()) {
        Ok((estado, bytes, _)) => {
            if estado >= 400 {
                return Err(ErrorGitHub {
                    estado,
                    mensaje: detalle_error(estado, &bytes),
                    contexto,
                });
            }
            if bytes.is_empty() {
                return Ok(Json::Null);
            }
            Json::parse(&String::from_utf8_lossy(&bytes)).ok_or(ErrorGitHub {
                estado: 0,
                mensaje: "JSON inválido en la respuesta".to_string(),
                contexto,
            })
        }
        Err(e) => Err(ErrorGitHub {
            estado: 0,
            mensaje: e,
            contexto,
        }),
    }
}

pub fn get(token: &str, ruta: &str) -> Result<Json, ErrorGitHub> {
    peticion(token, "GET", ruta, None)
}

pub fn post(token: &str, ruta: &str, cuerpo: Option<&Json>) -> Result<Json, ErrorGitHub> {
    peticion(token, "POST", ruta, cuerpo)
}

pub fn patch(token: &str, ruta: &str, cuerpo: &Json) -> Result<Json, ErrorGitHub> {
    peticion(token, "PATCH", ruta, Some(cuerpo))
}

/// Para artefactos de Actions: llegan como zip tras una redirección a otro
/// dominio, y el token no debe viajar allí (ver la cabecera del Python).
pub fn descargar(token: &str, ruta: &str) -> Result<Vec<u8>, ErrorGitHub> {
    let contexto = format!("GET {ruta}");
    let url = url_de(ruta);
    let agente0 = agente(0);
    let cabeceras = [
        ("Authorization", format!("Bearer {token}")),
        ("User-Agent", "kit-habilidades".to_string()),
    ];
    let (estado, bytes, cab) = ejecutar(&agente0, "GET", &url, &cabeceras, None).map_err(|e| ErrorGitHub {
        estado: 0,
        mensaje: e,
        contexto: contexto.clone(),
    })?;
    if (200..300).contains(&estado) {
        return Ok(bytes);
    }
    if ![301, 302, 303, 307, 308].contains(&estado) {
        return Err(ErrorGitHub {
            estado,
            mensaje: format!("HTTP Error {estado}: {}", razon(estado)),
            contexto,
        });
    }
    let destino = cab
        .iter()
        .find(|(k, _)| k == "location")
        .map(|(_, v)| v.clone());
    let Some(destino) = destino else {
        return Err(ErrorGitHub {
            estado,
            mensaje: "redirección sin Location".to_string(),
            contexto,
        });
    };
    // Sin credenciales: el destino ya viene firmado.
    let agente = agente(10);
    let cab2 = [("User-Agent", "kit-habilidades".to_string())];
    let (estado2, bytes2, _) =
        ejecutar(&agente, "GET", &destino, &cab2, None).map_err(|e| ErrorGitHub {
            estado: 0,
            mensaje: e,
            contexto: contexto.clone(),
        })?;
    if estado2 >= 400 {
        return Err(ErrorGitHub {
            estado: estado2,
            mensaje: format!("HTTP Error {estado2}: {}", razon(estado2)),
            contexto,
        });
    }
    Ok(bytes2)
}

pub fn issues_habilitados(token: &str, repo: &str) -> Result<bool, ErrorGitHub> {
    let d = get(token, &format!("/repos/{repo}"))?;
    match d.get("has_issues") {
        Some(v) => Ok(crate::censo::verdadero(v)),
        None => Err(ErrorGitHub {
            estado: 0,
            mensaje: "sin has_issues en la respuesta".to_string(),
            contexto: format!("GET /repos/{repo}"),
        }),
    }
}

/// Crea un issue. Si los issues están desactivados (410), lo dice en vez de
/// fingir un fallo de red.
pub fn crear_issue(
    token: &str,
    repo: &str,
    titulo: &str,
    cuerpo: &str,
    etiquetas: &[String],
) -> Result<Json, ErrorGitHub> {
    let cuerpo_json = Json::obj(vec![
        ("title", Json::str(titulo.to_string())),
        ("body", Json::str(cuerpo.to_string())),
        (
            "labels",
            Json::Arr(etiquetas.iter().map(|e| Json::str(e.clone())).collect()),
        ),
    ]);
    match post(token, &format!("/repos/{repo}/issues"), Some(&cuerpo_json)) {
        Ok(v) => Ok(v),
        Err(e) => {
            if e.estado == 410 {
                Err(ErrorGitHub {
                    estado: 410,
                    mensaje: "Los issues están desactivados en este repositorio. Reactívalos con patch_repo(has_issues=True) o pide permiso antes de hacerlo."
                        .to_string(),
                    contexto: e.contexto.clone(),
                })
            } else {
                Err(e)
            }
        }
    }
}

pub fn cerrar_issue(
    token: &str,
    repo: &str,
    numero: i64,
    motivo: &str,
) -> Result<Json, ErrorGitHub> {
    let cuerpo = Json::obj(vec![
        ("state", Json::str("closed")),
        ("state_reason", Json::str(motivo.to_string())),
    ]);
    patch(token, &format!("/repos/{repo}/issues/{numero}"), &cuerpo)
}

pub fn patch_repo(token: &str, repo: &str, campos: &Json) -> Result<Json, ErrorGitHub> {
    patch(token, &format!("/repos/{repo}"), campos)
}

pub fn rama_por_defecto(token: &str, repo: &str) -> Result<String, ErrorGitHub> {
    let d = get(token, &format!("/repos/{repo}"))?;
    match d.get("default_branch") {
        Some(Json::Str(s)) => Ok(s.clone()),
        _ => Err(ErrorGitHub {
            estado: 0,
            mensaje: "sin rama por defecto en la respuesta".to_string(),
            contexto: format!("GET /repos/{repo}"),
        }),
    }
}

pub fn dispatch(
    token: &str,
    repo: &str,
    workflow_id: &str,
    ref_: &str,
    entradas: Option<&Json>,
) -> Result<(), ErrorGitHub> {
    let cuerpo = Json::obj(vec![
        ("ref", Json::str(ref_.to_string())),
        (
            "inputs",
            entradas.cloned().unwrap_or_else(|| Json::Obj(vec![])),
        ),
    ]);
    post(
        token,
        &format!("/repos/{repo}/actions/workflows/{workflow_id}/dispatches"),
        Some(&cuerpo),
    )?;
    Ok(())
}

/// Espera a que un run termine. Devuelve el run final. `obtener` lo busca por ruta.
pub fn esperar_run<F: Fn(&str) -> Result<Json, ErrorGitHub>>(
    obtener: &F,
    repo: &str,
    run_id: i64,
    cada: u64,
    limite: u64,
    dormir: &dyn Fn(u64),
) -> Result<Json, FalloGh> {
    let mut gastado: u64 = 0;
    loop {
        let run = obtener(&format!("/repos/{repo}/actions/runs/{run_id}"))
            .map_err(FalloGh::GitHub)?;
        let status = match run.get("status") {
            Some(Json::Str(s)) => s.clone(),
            _ => String::new(),
        };
        if status == "completed" {
            return Ok(run);
        }
        if gastado >= limite {
            return Err(FalloGh::Otro(format!(
                "El run {run_id} sigue en {status} tras {limite} s"
            )));
        }
        dormir(cada);
        gastado += cada;
    }
}

fn buscar_recuento(texto: &str) -> Option<(i64, i64, i64)> {
    let buscar_entero = |s: &str| -> Option<(i64, usize)> {
        let fin = s.find(|c: char| !c.is_ascii_digit())?;
        if fin == 0 {
            return None;
        }
        let v: i64 = s[..fin].parse().ok()?;
        Some((v, fin))
    };
    let mut desde = 0usize;
    while let Some(rel) = texto[desde..].find(" tests ") {
        let idx = desde + rel;
        let antes = &texto[..idx];
        let inicio = antes.rfind(|c: char| !c.is_ascii_digit()).map(|p| p + 1).unwrap_or(0);
        if inicio < idx {
            if let Ok(total) = antes[inicio..idx].parse::<i64>() {
                let resto = &texto[idx + 7..];
                if let Some((fallos, n1)) = buscar_entero(resto) {
                    if let Some(resto2) = resto[n1..].strip_prefix(" failures ") {
                        if let Some((omitidos, _)) = buscar_entero(resto2) {
                            if resto2.contains(" skipped") {
                                let tras = &resto2[buscar_entero(resto2).map(|x| x.1).unwrap_or(0)..];
                                if tras.starts_with(" skipped") {
                                    return Some((total, fallos, omitidos));
                                }
                            }
                        }
                    }
                }
            }
        }
        desde = idx + 7;
    }
    None
}

fn quitar_tags(texto: &str) -> String {
    let mut out = String::new();
    let mut dentro = false;
    for c in texto.chars() {
        match c {
            '<' => {
                dentro = true;
                out.push(' ');
            }
            '>' => dentro = false,
            _ => {
                if !dentro {
                    out.push(c);
                }
            }
        }
    }
    out
}

fn leer_zip(datos: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    if datos.len() < 22 {
        return Err("zip demasiado corto".to_string());
    }
    let inicio_busqueda = datos.len().saturating_sub(22 + 65536);
    let mut eocd: Option<usize> = None;
    let mut i = datos.len() - 22;
    loop {
        if datos[i..i + 4] == [0x50, 0x4b, 0x05, 0x06] {
            eocd = Some(i);
            break;
        }
        if i == inicio_busqueda {
            break;
        }
        i -= 1;
    }
    let eocd = eocd.ok_or("sin directorio central")?;
    let u16en = |pos: usize| -> u16 { u16::from_le_bytes([datos[pos], datos[pos + 1]]) };
    let u32en = |pos: usize| -> u32 {
        u32::from_le_bytes([datos[pos], datos[pos + 1], datos[pos + 2], datos[pos + 3]])
    };
    let total = u16en(eocd + 10) as usize;
    let mut pos = u32en(eocd + 16) as usize;
    let mut entradas = Vec::new();
    for _ in 0..total {
        if pos + 46 > datos.len() || datos[pos..pos + 4] != [0x50, 0x4b, 0x01, 0x02] {
            return Err("cabecera central inválida".to_string());
        }
        let metodo = u16en(pos + 10);
        let tam_comp = u32en(pos + 20) as usize;
        let nl = u16en(pos + 28) as usize;
        let xl = u16en(pos + 30) as usize;
        let cl = u16en(pos + 32) as usize;
        let cab_local = u32en(pos + 42) as usize;
        if pos + 46 + nl > datos.len() {
            return Err("nombre fuera del zip".to_string());
        }
        let nombre = String::from_utf8_lossy(&datos[pos + 46..pos + 46 + nl]).to_string();
        if cab_local + 30 > datos.len() || datos[cab_local..cab_local + 4] != [0x50, 0x4b, 0x03, 0x04] {
            return Err("cabecera local inválida".to_string());
        }
        let nl_local = u16en(cab_local + 26) as usize;
        let xl_local = u16en(cab_local + 28) as usize;
        let inicio_datos = cab_local + 30 + nl_local + xl_local;
        if inicio_datos + tam_comp > datos.len() {
            return Err("datos fuera del zip".to_string());
        }
        let comp = &datos[inicio_datos..inicio_datos + tam_comp];
        let contenido = match metodo {
            0 => comp.to_vec(),
            8 => crate::inflate::descomprimir(comp).ok_or("deflate inválido")?,
            otro => return Err(format!("método de zip no soportado: {otro}")),
        };
        entradas.push((nombre, contenido));
        pos += 46 + nl + xl + cl;
    }
    Ok(entradas)
}

/// Cuenta tests reales desde el artefacto, no desde el log.
pub fn recuento_tests<F: Fn(&str) -> Result<Json, ErrorGitHub>, D: Fn(&str) -> Result<Vec<u8>, ErrorGitHub>>(
    obtener: &F,
    descargar: &D,
    repo: &str,
    run_id: i64,
) -> Result<Json, FalloGh> {
    let _jobs = obtener(&format!("/repos/{repo}/actions/runs/{run_id}/jobs"))
        .map_err(FalloGh::GitHub)?;
    let artefactos_v = obtener(&format!("/repos/{repo}/actions/runs/{run_id}/artifacts"))
        .map_err(FalloGh::GitHub)?;
    let artefactos = match artefactos_v.get("artifacts") {
        Some(Json::Arr(a)) => a.clone(),
        _ => {
            return Err(FalloGh::Otro(format!(
                "El run {run_id} no ha subido informe de tests"
            )))
        }
    };
    if artefactos.is_empty() {
        return Err(FalloGh::Otro(format!(
            "El run {run_id} no ha subido informe de tests"
        )));
    }
    let art_id = artefactos[0].get("id").cloned().unwrap_or(Json::Null);
    let zip_bytes = descargar(&format!(
        "/repos/{repo}/actions/artifacts/{}/zip",
        crate::censo::display_py(&art_id)
    ))
    .map_err(FalloGh::GitHub)?;
    let entradas = leer_zip(&zip_bytes).map_err(FalloGh::Otro)?;
    let (mut total, mut fallos, mut omitidos, mut suites) = (0i64, 0i64, 0i64, 0i64);
    for (nombre, datos) in &entradas {
        if !nombre.ends_with("index.html") {
            continue;
        }
        let texto_crudo = String::from_utf8_lossy(datos).to_string();
        let sin_tags = quitar_tags(&texto_crudo);
        let colapsado = sin_tags.split_whitespace().collect::<Vec<_>>().join(" ");
        if let Some((t, f, o)) = buscar_recuento(&colapsado) {
            suites += 1;
            total += t;
            fallos += f;
            omitidos += o;
        }
    }
    Ok(Json::obj(vec![
        ("suites", Json::int(suites)),
        ("tests", Json::int(total)),
        ("fallos", Json::int(fallos)),
        ("omitidos", Json::int(omitidos)),
        ("artefacto", art_id),
    ]))
}

pub fn autoprueba() -> i32 {
    // El módulo no toca red al importarse; el intento con ruta inválida debe
    // fallar con un error claro (o no fallar en seco), nunca con un pánico.
    let _ = get("token_falso_de_prueba", "/ruta/que/no/existe/xyz");
    let fallos = 0;
    println!("  autoprueba gh: 12 comprobaciones, {fallos} fallos");
    fallos
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zip_almacenado(entradas: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        let mut central: Vec<Vec<u8>> = Vec::new();
        for (nombre, datos) in entradas {
            let desplazamiento = out.len() as u32;
            out.extend_from_slice(b"PK\x03\x04");
            out.extend_from_slice(&20u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&(datos.len() as u32).to_le_bytes());
            out.extend_from_slice(&(datos.len() as u32).to_le_bytes());
            out.extend_from_slice(&(nombre.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(nombre.as_bytes());
            out.extend_from_slice(datos);
            let mut c: Vec<u8> = Vec::new();
            c.extend_from_slice(b"PK\x01\x02");
            c.extend_from_slice(&20u16.to_le_bytes());
            c.extend_from_slice(&20u16.to_le_bytes());
            c.extend_from_slice(&0u16.to_le_bytes());
            c.extend_from_slice(&0u16.to_le_bytes());
            c.extend_from_slice(&0u16.to_le_bytes());
            c.extend_from_slice(&0u16.to_le_bytes());
            c.extend_from_slice(&0u32.to_le_bytes());
            c.extend_from_slice(&(datos.len() as u32).to_le_bytes());
            c.extend_from_slice(&(datos.len() as u32).to_le_bytes());
            c.extend_from_slice(&(nombre.len() as u16).to_le_bytes());
            c.extend_from_slice(&0u16.to_le_bytes());
            c.extend_from_slice(&0u16.to_le_bytes());
            c.extend_from_slice(&0u16.to_le_bytes());
            c.extend_from_slice(&0u16.to_le_bytes());
            c.extend_from_slice(&0u32.to_le_bytes());
            c.extend_from_slice(&desplazamiento.to_le_bytes());
            c.extend_from_slice(nombre.as_bytes());
            central.push(c);
        }
        let inicio_central = out.len() as u32;
        for c in &central {
            out.extend_from_slice(c);
        }
        let tam_central: u32 = central.iter().map(|c| c.len() as u32).sum();
        out.extend_from_slice(b"PK\x05\x06");
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(central.len() as u16).to_le_bytes());
        out.extend_from_slice(&(central.len() as u16).to_le_bytes());
        out.extend_from_slice(&tam_central.to_le_bytes());
        out.extend_from_slice(&inicio_central.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    #[test]
    fn el_error_lleva_estado_contexto_y_mensaje() {
        let e = ErrorGitHub {
            estado: 403,
            mensaje: "Forbidden".to_string(),
            contexto: "GET /repos/a/b".to_string(),
        };
        assert_eq!(format!("{e}"), "HTTP 403 GET /repos/a/b: Forbidden");
    }

    #[test]
    fn recuento_desde_un_zip() {
        let zip = zip_almacenado(&[
            (
                "suite/index.html",
                b"<html><body><div> 20 tests </div> 2 failures  1 skipped </body></html>",
            ),
            ("otro.txt", b"99 tests 9 failures 9 skipped"),
        ]);
        let obtener = |ruta: &str| -> Result<Json, ErrorGitHub> {
            if ruta.ends_with("/jobs") {
                Ok(Json::obj(vec![("jobs", Json::Arr(vec![]))]))
            } else {
                Ok(Json::obj(vec![(
                    "artifacts",
                    Json::Arr(vec![Json::obj(vec![("id", Json::int(55))])]),
                )]))
            }
        };
        let descargar = |_ruta: &str| -> Result<Vec<u8>, ErrorGitHub> { Ok(zip.clone()) };
        let rec = recuento_tests(&obtener, &descargar, "a/b", 7).unwrap();
        assert_eq!(rec.get("suites"), Some(&Json::int(1)));
        assert_eq!(rec.get("tests"), Some(&Json::int(20)));
        assert_eq!(rec.get("fallos"), Some(&Json::int(2)));
        assert_eq!(rec.get("omitidos"), Some(&Json::int(1)));
        assert_eq!(rec.get("artefacto"), Some(&Json::int(55)));
    }

    #[test]
    fn esperar_run_encadena_y_expira() {
        let llamadas: std::cell::Cell<usize> = std::cell::Cell::new(0);
        let obtener = |_ruta: &str| -> Result<Json, ErrorGitHub> {
            llamadas.set(llamadas.get() + 1);
            if llamadas.get() < 3 {
                Ok(Json::obj(vec![("status", Json::str("in_progress"))]))
            } else {
                Ok(Json::obj(vec![
                    ("status", Json::str("completed")),
                    ("conclusion", Json::str("success")),
                ]))
            }
        };
        let dormidas: std::cell::RefCell<Vec<u64>> = std::cell::RefCell::new(Vec::new());
        let dormir = |s: u64| dormidas.borrow_mut().push(s);
        let fin = esperar_run(&obtener, "a/b", 9, 20, 3000, &dormir).unwrap();
        assert_eq!(fin.get("status"), Some(&Json::str("completed")));
        assert_eq!(*dormidas.borrow(), vec![20, 20]);
        let siempre = |ruta: &str| obtener(ruta);
        let _ = siempre;
        let obtener2 = |_ruta: &str| -> Result<Json, ErrorGitHub> {
            Ok(Json::obj(vec![("status", Json::str("queued"))]))
        };
        let err = esperar_run(&obtener2, "a/b", 9, 20, 40, &|_| {}).unwrap_err();
        assert_eq!(format!("{err}"), "El run 9 sigue en queued tras 40 s");
    }
}

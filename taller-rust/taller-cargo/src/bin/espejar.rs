//! espejar.rs · publicar en las tres forjas y comprobarlo leyendo de vuelta.
//!
//! Par Rust de `equipo/habilidades/espejar.py` (sobre ureq; ver las
//! desviaciones abajo). Existe porque cada espejo falló por un motivo distinto:
//! GitLab codifica la ruta entera (%2F), Codeberg tiene otro usuario (13
//! dígitos, no 14) y GitHub necesita el `sha` para actualizar. Y aplica
//! H-N02/H-N05: no se declara subido hasta leer el tamaño de vuelta en las tres.
//! Desviaciones declaradas frente al Python:
//! - Los tokens se leen del almacén local (`~/.config/sesion/tokens.json`),
//!   como hacía `tokens.leer`; uno ausente o vacío viaja como credencial vacía
//!   y la forja responderá su error, en vez de tronar con `TypeError` al
//!   construir la cabecera. Un error de transporte vale como «no existe» al
//!   comprobar si el fichero está, y como `ERR ...` al subir (el Python solo
//!   capturaba `HTTPError` y tronaba con el resto).
//! - Los cuerpos JSON se escriben con el unicode en crudo (el Python los
//!   escapa con `\u`: semántica igual, bytes distintos).
//! Uso:
//!     espejar <ruta_en_repo> <fichero_local> "<mensaje>"
//!     espejar --solo-verificar <ruta_en_repo>
//!     espejar --autoprueba

use std::path::PathBuf;
use std::process::ExitCode;
use taller_cargo::censo::a_compacto;
use taller_cargo::comun::Json;

const AYUDA: &str = r#"ESPEJAR · publicar en las tres forjas y comprobarlo leyendo de vuelta.

Existe porque durante varios turnos escribí un script nuevo cada vez para lo mismo, y porque
cada espejo falló por un motivo distinto que nadie recordaba:

  · GitLab devolvía 404 porque la ruta del fichero hay que codificarla ENTERA (%2F, barras incluidas).
  · Codeberg devolvía 404 porque su usuario NO es el de GitLab:
        Codeberg  Alex1727374757677   (13 dígitos)
        GitLab    Alex17273747576777  (14 dígitos)
    El mismo patrón para las dos parece un token roto y no lo es.
  · GitHub necesita el `sha` para actualizar un fichero que ya existe.

Y aplica H-N02/H-N05: **no se declara subido hasta leer el tamaño de vuelta en las tres**.

Uso:
    python3 espejar.py <ruta_en_repo> <fichero_local> "<mensaje>"
    python3 espejar.py --solo-verificar <ruta_en_repo>
    python3 espejar.py --autoprueba
"#;

pub const REPO: &str = "entorno-de-herramientas-de-trabajo";
pub const USUARIOS: [(&str, &str); 3] = [
    ("github", "Alex17273747576777"),
    ("gitlab", "Alex17273747576777"),
    ("codeberg", "Alex1727374757677"),
];
pub const RAMA: &str = "main";

/// Transporte HTTP inyectable: (estado, cuerpo) o error de transporte.
pub trait Transporte {
    fn pide(
        &self,
        metodo: &str,
        url: &str,
        cabeceras: &[(String, String)],
        cuerpo: Option<&str>,
    ) -> Result<(u16, String), String>;
}

pub struct TransporteUreq {
    agente: ureq::Agent,
}

impl TransporteUreq {
    pub fn nuevo() -> Self {
        TransporteUreq {
            agente: ureq::Agent::new_with_config(
                ureq::config::Config::builder()
                    .http_status_as_error(false)
                    .build(),
            ),
        }
    }
}

impl Transporte for TransporteUreq {
    fn pide(
        &self,
        metodo: &str,
        url: &str,
        cabeceras: &[(String, String)],
        cuerpo: Option<&str>,
    ) -> Result<(u16, String), String> {
        let respuesta = match metodo {
            "GET" => {
                let mut r = self.agente.get(url);
                for (k, v) in cabeceras {
                    r = r.header(k.as_str(), v.as_str());
                }
                r.call()
            }
            "POST" => {
                let mut r = self.agente.post(url);
                for (k, v) in cabeceras {
                    r = r.header(k.as_str(), v.as_str());
                }
                r.send(cuerpo.unwrap_or(""))
            }
            "PUT" => {
                let mut r = self.agente.put(url);
                for (k, v) in cabeceras {
                    r = r.header(k.as_str(), v.as_str());
                }
                r.send(cuerpo.unwrap_or(""))
            }
            otro => return Err(format!("método no soportado: {otro}")),
        };
        let mut resp = respuesta.map_err(|e| e.to_string())?;
        let estado = resp.status().as_u16();
        let bytes = resp.body_mut().read_to_vec().map_err(|e| e.to_string())?;
        Ok((estado, String::from_utf8_lossy(&bytes).to_string()))
    }
}

/// `urllib.parse.quote(s, safe)`: no toca lo no reservado ni lo de `safe`.
pub fn codifica(s: &str, safe: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        let c = b as char;
        let libre = c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~');
        if libre || safe.as_bytes().contains(&b) {
            out.push(c);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn usuario_de(nombre: &str) -> &'static str {
    USUARIOS
        .iter()
        .find(|(n, _)| *n == nombre)
        .map(|(_, u)| *u)
        .unwrap_or("")
}

pub fn url_github(ruta: &str) -> String {
    format!(
        "https://api.github.com/repos/{}/{REPO}/contents/{}",
        usuario_de("github"),
        codifica(ruta, "/")
    )
}

pub fn url_gitlab(ruta: &str) -> String {
    let proyecto = codifica(&format!("{}/{}", usuario_de("gitlab"), REPO), "");
    let fichero = codifica(ruta, "");
    format!("https://gitlab.com/api/v4/projects/{proyecto}/repository/files/{fichero}")
}

pub fn url_codeberg(ruta: &str) -> String {
    format!(
        "https://codeberg.org/api/v1/repos/{}/{REPO}/contents/{}",
        usuario_de("codeberg"),
        codifica(ruta, "/")
    )
}

/// Lee una clave del almacén local de tokens (nunca se imprime).
pub fn leer_token(clave: &str) -> Option<String> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let ruta = home.join(".config/sesion/tokens.json");
    let texto = std::fs::read_to_string(ruta).ok()?;
    match Json::parse(&texto)?.get(clave)? {
        Json::Str(s) => Some(s.clone()),
        _ => None,
    }
}

pub fn token_de(forja: &str, leer: &dyn Fn(&str) -> Option<String>) -> String {
    let clave = if forja == "github" { "github_fino" } else { forja };
    leer(clave).unwrap_or_default()
}

pub fn cabeceras(nombre: &str, token: &str) -> Vec<(String, String)> {
    match nombre {
        "github" => vec![
            ("Authorization".to_string(), format!("Bearer {token}")),
            ("User-Agent".to_string(), "espejar".to_string()),
            ("Accept".to_string(), "application/vnd.github+json".to_string()),
        ],
        "gitlab" => vec![("PRIVATE-TOKEN".to_string(), token.to_string())],
        _ => vec![("Authorization".to_string(), format!("token {token}"))],
    }
}

fn base64(datos: &[u8]) -> String {
    const TABLA: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for trozo in datos.chunks(3) {
        let b0 = trozo[0] as u32;
        let b1 = *trozo.get(1).unwrap_or(&0) as u32;
        let b2 = *trozo.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLA[(n >> 18) as usize & 63] as char);
        out.push(TABLA[(n >> 12) as usize & 63] as char);
        out.push(if trozo.len() > 1 { TABLA[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if trozo.len() > 2 { TABLA[n as usize & 63] as char } else { '=' });
    }
    out
}

fn sha_de(t: &dyn Transporte, url: &str, cab: &[(String, String)]) -> Option<String> {
    let (estado, cuerpo) = t.pide("GET", url, cab, None).ok()?;
    if !(200..300).contains(&estado) {
        return None;
    }
    match Json::parse(&cuerpo)?.get("sha") {
        Some(Json::Str(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}

pub fn subir(
    t: &dyn Transporte,
    leer: &dyn Fn(&str) -> Option<String>,
    nombre: &str,
    ruta: &str,
    contenido: &str,
    mensaje: &str,
) -> String {
    let token = token_de(nombre, leer);
    let mut cab = cabeceras(nombre, &token);
    cab.push(("Content-Type".to_string(), "application/json".to_string()));
    let (url, metodo, cuerpo_json): (String, &str, Json) = match nombre {
        "github" => {
            let u = url_github(ruta);
            let sha = sha_de(t, &u, &cab);
            let mut pares = vec![
                ("message".to_string(), Json::str(mensaje.to_string())),
                (
                    "content".to_string(),
                    Json::str(base64(contenido.as_bytes())),
                ),
                ("branch".to_string(), Json::str(RAMA.to_string())),
            ];
            if let Some(sha) = sha {
                pares.push(("sha".to_string(), Json::str(sha)));
            }
            (u, "PUT", Json::Obj(pares))
        }
        "gitlab" => {
            let u = url_gitlab(ruta);
            let existe = match t.pide("GET", &format!("{u}?ref={RAMA}"), &cab, None) {
                Ok((estado, _)) => (200..400).contains(&estado),
                Err(_) => false,
            };
            let cuerpo = Json::obj(vec![
                ("branch", Json::str(RAMA.to_string())),
                ("content", Json::str(contenido.to_string())),
                ("commit_message", Json::str(mensaje.to_string())),
                ("encoding", Json::str("text")),
            ]);
            (u, if existe { "PUT" } else { "POST" }, cuerpo)
        }
        _ => {
            let u = url_codeberg(ruta);
            let sha = sha_de(t, &u, &cab);
            let mut pares = vec![
                ("branch".to_string(), Json::str(RAMA.to_string())),
                ("message".to_string(), Json::str(mensaje.to_string())),
                (
                    "content".to_string(),
                    Json::str(base64(contenido.as_bytes())),
                ),
            ];
            let metodo = if let Some(sha) = sha {
                pares.push(("sha".to_string(), Json::str(sha)));
                "PUT"
            } else {
                "POST"
            };
            (u, metodo, Json::Obj(pares))
        }
    };
    match t.pide(metodo, &url, &cab, Some(&a_compacto(&cuerpo_json))) {
        Ok((estado, _cuerpo)) if estado < 300 => "subido".to_string(),
        Ok((estado, cuerpo)) => {
            format!("ERR {estado} {}", cuerpo.chars().take(100).collect::<String>())
        }
        Err(e) => format!("ERR {e}"),
    }
}

pub fn tamano(
    t: &dyn Transporte,
    leer: &dyn Fn(&str) -> Option<String>,
    nombre: &str,
    ruta: &str,
) -> Option<Json> {
    let token = token_de(nombre, leer);
    let cab = cabeceras(nombre, &token);
    let url = match nombre {
        "github" => url_github(ruta),
        "gitlab" => format!("{}?ref={RAMA}", url_gitlab(ruta)),
        _ => url_codeberg(ruta),
    };
    let (estado, cuerpo) = t.pide("GET", &url, &cab, None).ok()?;
    if !(200..300).contains(&estado) {
        return None;
    }
    Json::parse(&cuerpo)?.get("size").cloned()
}

fn tamano_ok(v: &Json, esperado: Option<i64>) -> bool {
    match esperado {
        None => matches!(v, Json::Num(n) if n.parse::<f64>().map(|x| x > 0.0).unwrap_or(false)),
        Some(n) => matches!(v, Json::Num(s) if s.parse::<i64>() == Ok(n)),
    }
}

/// H-N02: tres lecturas. Si una falla, se dice «sin medir», no «sincronizado».
pub fn verificar(
    t: &dyn Transporte,
    leer: &dyn Fn(&str) -> Option<String>,
    ruta: &str,
    esperado: Option<i64>,
) -> (bool, Vec<(String, Option<Json>)>) {
    let mut tamanos: Vec<(String, Option<Json>)> = Vec::new();
    for (nombre, _) in USUARIOS {
        tamanos.push((nombre.to_string(), tamano(t, leer, nombre, ruta)));
    }
    let ok = tamanos.iter().all(|(_, v)| match v {
        Some(json) => tamano_ok(json, esperado),
        None => false,
    });
    (ok, tamanos)
}

fn mostrar_tamanos(tamanos: &[(String, Option<Json>)]) -> String {
    tamanos
        .iter()
        .map(|(n, v)| {
            format!(
                "{n} {}",
                match v {
                    Some(json) => taller_cargo::censo::display_py(json),
                    None => "None".to_string(),
                }
            )
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

pub fn publicar(
    t: &dyn Transporte,
    leer: &dyn Fn(&str) -> Option<String>,
    ruta: &str,
    local: &str,
    mensaje: &str,
) -> i32 {
    let datos = match std::fs::read(local) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: no se pudo leer {local}: {e}");
            return 1;
        }
    };
    let contenido = String::from_utf8_lossy(&datos).to_string();
    let esperado = contenido.as_bytes().len() as i64;
    for (nombre, _) in USUARIOS {
        println!("  {:<9} {}", nombre, subir(t, leer, nombre, ruta, &contenido, mensaje));
    }
    let (ok, tamanos) = verificar(t, leer, ruta, Some(esperado));
    println!("  verificación (esperado {esperado} B): {}", mostrar_tamanos(&tamanos));
    println!(
        "  VEREDICTO: {}",
        if ok { "SINCRONIZADO en las tres" } else { "DESACUADRE" }
    );
    if ok {
        0
    } else {
        1
    }
}

pub fn autoprueba_con(leer: &dyn Fn(&str) -> Option<String>) -> i32 {
    let mut fallos = 0;
    // 1. Codeberg y GitLab NO son el mismo usuario (el fallo que costó dos 404 y un turno entero)
    if usuario_de("codeberg") == usuario_de("gitlab") {
        println!("  FALLO: el usuario de Codeberg vuelve a ser el de GitLab");
        fallos += 1;
    }
    let recorta = |s: &str| -> String {
        s.trim_start_matches(['A', 'l', 'e', 'x']).to_string()
    };
    if recorta(usuario_de("codeberg")).chars().count() != 13
        || recorta(usuario_de("gitlab")).chars().count() != 14
    {
        println!("  FALLO: los dígitos de usuario no son 13 y 14");
        fallos += 1;
    }
    // 2. GitLab codifica las barras de la ruta
    let u = url_gitlab("proyectos/nox/informe.md");
    let tras_files = u.split("/files/").nth(1).unwrap_or("");
    if !u.contains("%2F") || tras_files.contains('/') {
        println!("  FALLO: GitLab no codifica las barras -> {u}");
        fallos += 1;
    }
    // 3. GitHub y Codeberg NO las codifican (serían 404)
    if codifica("a/b.md", "/") != "a/b.md" {
        println!("  FALLO: GitHub/Codeberg codificarían las barras");
        fallos += 1;
    }
    // 4. los tokens necesarios existen
    for (nombre, _) in USUARIOS {
        if token_de(nombre, leer).is_empty() {
            println!("  FALLO: token vacío para {nombre}");
            fallos += 1;
        }
    }
    println!("  autoprueba espejar: 6 comprobaciones, {fallos} fallos");
    if fallos == 0 {
        0
    } else {
        1
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{AYUDA}");
        println!();
        return ExitCode::from(0);
    }
    if args[0] == "--autoprueba" {
        return ExitCode::from(autoprueba_con(&leer_token) as u8);
    }
    let transporte = TransporteUreq::nuevo();
    if args[0] == "--solo-verificar" && args.len() >= 2 {
        let (ok, tamanos) = verificar(&transporte, &leer_token, &args[1], None);
        println!("{}", mostrar_tamanos(&tamanos));
        return ExitCode::from(if ok { 0 } else { 1 });
    }
    if args.len() >= 3 {
        return ExitCode::from(publicar(&transporte, &leer_token, &args[0], &args[1], &args[2]) as u8);
    }
    print!("{AYUDA}");
    println!();
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct FakeTransporte {
        respuestas: RefCell<Vec<Result<(u16, String), String>>>,
        peticiones: RefCell<Vec<(String, String, Vec<(String, String)>, Option<String>)>>,
    }

    impl FakeTransporte {
        fn nuevo(respuestas: Vec<Result<(u16, String), String>>) -> Self {
            FakeTransporte {
                respuestas: RefCell::new(respuestas.into_iter().rev().collect()),
                peticiones: RefCell::new(Vec::new()),
            }
        }
    }

    impl Transporte for FakeTransporte {
        fn pide(
            &self,
            metodo: &str,
            url: &str,
            cabeceras: &[(String, String)],
            cuerpo: Option<&str>,
        ) -> Result<(u16, String), String> {
            self.peticiones.borrow_mut().push((
                metodo.to_string(),
                url.to_string(),
                cabeceras.to_vec(),
                cuerpo.map(|c| c.to_string()),
            ));
            self.respuestas.borrow_mut().pop().unwrap_or(Ok((200, "{}".to_string())))
        }
    }

    fn tokens_presentes(clave: &str) -> Option<String> {
        Some(format!("tok-{clave}"))
    }

    #[test]
    fn github_actualiza_con_sha() {
        let t = FakeTransporte::nuevo(vec![
            Ok((200, "{\"sha\": \"abc123\"}".to_string())),
            Ok((201, "{}".to_string())),
        ]);
        let r = subir(&t, &tokens_presentes, "github", "docs/a.md", "hola", "mensaje");
        assert_eq!(r, "subido");
        let peticiones = t.peticiones.borrow();
        assert_eq!(peticiones[1].0, "PUT");
        assert!(peticiones[1].1.contains("/contents/docs/a.md"));
        let cuerpo = peticiones[1].3.clone().unwrap();
        assert!(cuerpo.contains("\"sha\": \"abc123\""), "cuerpo: {cuerpo}");
        assert!(cuerpo.contains("\"content\": \"aG9sYQ==\""), "cuerpo: {cuerpo}");
    }

    #[test]
    fn gitlab_crea_codificando_las_barras() {
        let t = FakeTransporte::nuevo(vec![Ok((404, "nf".to_string())), Ok((201, "{}".to_string()))]);
        let r = subir(&t, &tokens_presentes, "gitlab", "proyectos/nox/informe.md", "contenido", "m");
        assert_eq!(r, "subido");
        let peticiones = t.peticiones.borrow();
        assert_eq!(peticiones[1].0, "POST");
        assert!(peticiones[1].1.contains("Alex17273747576777%2Fentorno-de-herramientas-de-trabajo"));
        assert!(peticiones[1].1.contains("proyectos%2Fnox%2Finforme.md"));
    }

    #[test]
    fn codeberg_sin_sha_postea_con_su_usuario() {
        let t = FakeTransporte::nuevo(vec![Ok((404, "nf".to_string())), Ok((201, "{}".to_string()))]);
        let r = subir(&t, &tokens_presentes, "codeberg", "docs/a.md", "contenido", "m");
        assert_eq!(r, "subido");
        let peticiones = t.peticiones.borrow();
        assert_eq!(peticiones[1].0, "POST");
        assert!(peticiones[1].1.contains("codeberg.org/api/v1/repos/Alex1727374757677/"));
        assert!(!peticiones[1].1.contains("Alex17273747576777/"));
    }

    #[test]
    fn verificar_tres_lecturas() {
        let t = FakeTransporte::nuevo(vec![
            Ok((200, "{\"size\": 10}".to_string())),
            Ok((200, "{\"size\": 10}".to_string())),
            Ok((200, "{\"size\": 999}".to_string())),
        ]);
        let (ok, tamanos) = verificar(&t, &tokens_presentes, "docs/a.md", Some(10));
        assert!(!ok);
        assert_eq!(tamanos.len(), 3);
        let t2 = FakeTransporte::nuevo(vec![
            Ok((200, "{\"size\": 10}".to_string())),
            Ok((200, "{\"size\": 0}".to_string())),
            Ok((200, "{\"size\": 5}".to_string())),
        ]);
        let (ok2, _) = verificar(&t2, &tokens_presentes, "docs/a.md", None);
        assert!(!ok2); // un tamaño 0 no cuenta como sincronizado sin esperado
    }

    #[test]
    fn autoprueba_con_y_sin_tokens() {
        assert_eq!(autoprueba_con(&tokens_presentes), 0);
        let sin_tokens = |_clave: &str| -> Option<String> { None };
        assert_eq!(autoprueba_con(&sin_tokens), 1);
    }
}

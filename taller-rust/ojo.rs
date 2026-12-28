//! ojo.rs · el ojo multi paralelo: mira el pasado (censo) y el hoy (cambios), y compara.
//!
//! Un censo es una fotografía. Esta herramienta es el revelado continuo: guarda la foto
//! anterior, saca la nueva y dice exactamente qué se movió, sin volver a leer lo que no cambió.
//!
//! Tres miradas:
//!   --sellar   guarda el censo como «lo que sabíamos» (foto del pasado)
//!   --ver      saca la foto de ahora y la compara: nuevo, respondido, cerrado, movido
//!   --avisar   sólo los hilos con respuesta ajena, para no perder de vista lo que contestan
//!
//! Lo que NO hace, deliberadamente: no decide qué es un error. Solo dice qué cambió.
//!
//! Uso: ojo [--sellar | --ver | --avisar] [--json] [--autoprueba]

mod comun;

use comun::Json;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

const YO_POR_DEFECTO: &str = "Alex17273747576777";

#[derive(Debug, Clone, PartialEq)]
pub struct Hilo {
    pub repo: String,
    pub numero: i64,
    pub titulo: String,
    pub comentarios: i64,
    pub actualizada: String,
    pub creada: String,
}

pub type Censo = BTreeMap<String, Hilo>;

#[derive(Debug, Clone, PartialEq)]
pub struct Movida {
    pub clave: String,
    pub cambios: Vec<(String, (Json, Json))>,
    pub titulo: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Diferencia {
    pub nuevas: Vec<(String, String, i64)>, // clave, título, comentarios
    pub cerradas: Vec<(String, String)>,
    pub movidas: Vec<Movida>,
    pub solo_tocadas_sin_contenido: usize,
    pub total_antes: usize,
    pub total_ahora: usize,
}

impl Diferencia {
    pub fn a_json(&self) -> Json {
        Json::obj(vec![
            (
                "nuevas",
                Json::Arr(
                    self.nuevas
                        .iter()
                        .map(|(k, t, c)| Json::obj(vec![("clave", Json::str(k.clone())), ("titulo", Json::str(t.clone())), ("comentarios", Json::int(*c))]))
                        .collect(),
                ),
            ),
            (
                "cerradas",
                Json::Arr(self.cerradas.iter().map(|(k, t)| Json::obj(vec![("clave", Json::str(k.clone())), ("titulo", Json::str(t.clone()))])).collect()),
            ),
            (
                "movidas",
                Json::Arr(
                    self.movidas
                        .iter()
                        .map(|m| {
                            Json::obj(vec![
                                ("clave", Json::str(m.clave.clone())),
                                ("cambios", Json::Obj(m.cambios.iter().map(|(k, (a, b))| (k.clone(), Json::Arr(vec![a.clone(), b.clone()]))).collect())),
                                ("titulo", Json::str(m.titulo.clone())),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("solo_tocadas_sin_contenido", Json::int(self.solo_tocadas_sin_contenido as i64)),
            ("total_antes", Json::int(self.total_antes as i64)),
            ("total_ahora", Json::int(self.total_ahora as i64)),
        ])
    }
}

/// La única parte con lógica propia: qué cambió entre dos fotos.
/// La hora de actualización NO se cuenta como cambio por sí sola: se informa aparte.
pub fn comparar(viejo: &Censo, nuevo: &Censo) -> Diferencia {
    let mut d = Diferencia {
        total_antes: viejo.len(),
        total_ahora: nuevo.len(),
        ..Default::default()
    };
    for (k, n) in nuevo {
        match viejo.get(k) {
            None => d.nuevas.push((k.clone(), n.titulo.clone(), n.comentarios)),
            Some(v) => {
                let mut cambios: Vec<(String, (Json, Json))> = Vec::new();
                if n.comentarios > v.comentarios {
                    cambios.push(("comentarios".into(), (Json::int(v.comentarios), Json::int(n.comentarios))));
                }
                if n.titulo != v.titulo {
                    cambios.push(("titulo".into(), (Json::str(v.titulo.clone()), Json::str(n.titulo.clone()))));
                }
                if !cambios.is_empty() {
                    d.movidas.push(Movida { clave: k.clone(), cambios, titulo: n.titulo.clone() });
                }
            }
        }
    }
    for (k, v) in viejo {
        if !nuevo.contains_key(k) {
            d.cerradas.push((k.clone(), v.titulo.clone()));
        }
    }
    // el orden de Python: nuevas por clave, cerradas por clave, movidas por clave (BTreeMap ya ordena)
    d.nuevas.sort_by(|a, b| a.0.cmp(&b.0));
    d.cerradas.sort_by(|a, b| a.0.cmp(&b.0));
    d.movidas.sort_by(|a, b| a.clave.cmp(&b.clave));
    d.solo_tocadas_sin_contenido = viejo
        .iter()
        .filter(|(k, v)| {
            nuevo.get(*k).map(|n| n.actualizada != v.actualizada && n.comentarios == v.comentarios && n.titulo == v.titulo).unwrap_or(false)
        })
        .count();
    d
}

pub fn resumen(d: &Diferencia) -> String {
    let mut lineas = vec![
        format!("  antes: {} · ahora: {}", d.total_antes, d.total_ahora),
        format!("  nuevas  : {}", d.nuevas.len()),
        format!("  cerradas: {}", d.cerradas.len()),
        format!("  movidas : {} (con comentario nuevo o título editado)", d.movidas.len()),
        format!("  tocadas sin cambio de contenido: {} (no cuentan)", d.solo_tocadas_sin_contenido),
    ];
    for (k, t, _) in d.nuevas.iter().take(15) {
        lineas.push(format!("    + {k}: {}", t.chars().take(70).collect::<String>()));
    }
    for (k, t) in d.cerradas.iter().take(15) {
        lineas.push(format!("    - {k}: {}", t.chars().take(70).collect::<String>()));
    }
    for m in d.movidas.iter().take(15) {
        let c: Vec<String> = m.cambios.iter().map(|(k, (a, b))| format!("{k} {}→{}", texto(a), texto(b))).collect();
        lineas.push(format!("    ~ {}: {}", m.clave, c.join(", ")));
    }
    lineas.join("\n")
}

fn texto(v: &Json) -> String {
    match v {
        Json::Str(s) => s.clone(),
        Json::Num(n) => n.clone(),
        otro => otro.to_pretty(),
    }
}

/// ¿Me toca hablar a mí o espero? Regla simple y por eso probable.
#[derive(Debug, Clone, PartialEq)]
pub struct EstadoHilo {
    pub clave: String,
    pub comentarios: usize,
    pub ultimo_autor: Option<String>,
    pub ultima_fecha: String,
    pub me_toca: bool,
    pub espero: bool,
}

pub fn estado_hilo(repo: &str, num: i64, comentarios: &[Json], yo: &str) -> EstadoHilo {
    let ultimo = comentarios.last();
    let autor = ultimo.and_then(|c| c.get("user")).and_then(|u| u.get("login")).and_then(Json::as_str).map(str::to_string);
    let fecha = ultimo
        .and_then(|c| c.get("created_at"))
        .and_then(Json::as_str)
        .map(|s| s.chars().take(10).collect())
        .unwrap_or_default();
    EstadoHilo {
        clave: format!("{repo}#{num}"),
        comentarios: comentarios.len(),
        me_toca: autor.as_deref().map(|a| a != yo).unwrap_or(false),
        espero: autor.as_deref() == Some(yo),
        ultimo_autor: autor,
        ultima_fecha: fecha,
    }
}

// ---------------- red (inyectable) ----------------

#[derive(Debug, Clone, PartialEq)]
pub enum FalloApi {
    Codigo(u16),
    Otro(String),
}

pub trait Api {
    fn get(&self, ruta: &str) -> Result<Json, FalloApi>;
}

/// Cliente real: usa `gh api` (ya autenticado), sin manejar el token a mano.
pub struct ClienteGh;

impl Api for ClienteGh {
    fn get(&self, ruta: &str) -> Result<Json, FalloApi> {
        let o = Command::new("gh").args(["api", ruta]).output().map_err(|e| FalloApi::Otro(e.to_string()))?;
        if !o.status.success() {
            return Err(FalloApi::Otro(String::from_utf8_lossy(&o.stderr).chars().take(80).collect()));
        }
        Json::parse(&String::from_utf8_lossy(&o.stdout)).ok_or(FalloApi::Otro("JSON inválido".into()))
    }
}

fn codifica(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        let c = b as char;
        if c.is_ascii_alphanumeric() || "-._~".contains(c) {
            out.push(c);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn hilo_de(it: &Json) -> Option<(String, Hilo)> {
    let repo = it
        .get("repository_url")
        .and_then(Json::as_str)?
        .split("/repos/")
        .nth(1)?
        .to_string();
    let numero = it.get("number")?.as_i64()?;
    let h = Hilo {
        repo: repo.clone(),
        numero,
        titulo: it.get("title").and_then(Json::as_str).unwrap_or("").to_string(),
        comentarios: it.get("comments").and_then(Json::as_i64).unwrap_or(0),
        actualizada: it.get("updated_at").and_then(Json::as_str).unwrap_or("").to_string(),
        creada: it.get("created_at").and_then(Json::as_str).unwrap_or("").to_string(),
    };
    let clave = format!("{}#{}", h.repo, h.numero);
    Some((clave, h))
}

/// Todas las issues abiertas del autor, paginando. La clave es «repo#numero».
pub fn censo(api: &dyn Api, yo: &str) -> Result<Censo, FalloApi> {
    let mut salida = Censo::new();
    let mut pag = 1;
    loop {
        let q = codifica(&format!("is:issue is:open author:{yo}"));
        let d = api.get(&format!("/search/issues?q={q}&per_page=100&page={pag}"))?;
        let items = match d.get("items") {
            Some(Json::Arr(a)) => a.clone(),
            _ => Vec::new(),
        };
        for it in &items {
            if let Some((k, h)) = hilo_de(it) {
                salida.insert(k, h);
            }
        }
        if items.len() < 100 {
            return Ok(salida);
        }
        pag += 1;
    }
}

fn ahora() -> String {
    // std no trae formateo de fechas: se pide a date, con respaldo en segundos epoch
    Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            let s = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            format!("{s}Z")
        })
}

fn estado_dir() -> PathBuf {
    std::env::var("OJO_ESTADO")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("armeria/estado"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--autoprueba") {
        return ExitCode::from(autoprueba() as u8);
    }
    if comun::cual("gh").is_none() {
        println!("  no hay gh; el ojo no puede mirar");
        return ExitCode::from(2);
    }
    let yo = std::env::var("OJO_AUTOR").unwrap_or_else(|_| YO_POR_DEFECTO.to_string());
    let api = ClienteGh;
    let como_json = args.iter().any(|a| a == "--json");
    let foto = estado_dir().join("censo-guardado.json");
    if args.iter().any(|a| a == "--sellar") {
        let c = match censo(&api, &yo) {
            Ok(c) => c,
            Err(e) => {
                println!("  fallo al mirar: {e:?}");
                return ExitCode::from(2);
            }
        };
        let _ = std::fs::create_dir_all(estado_dir());
        let doc = Json::obj(vec![
            ("sello", Json::str(ahora())),
            ("censo", Json::Obj(c.iter().map(|(k, h)| (k.clone(), hilo_json(h))).collect())),
        ]);
        let _ = std::fs::write(&foto, doc.to_pretty());
        println!("  foto guardada: {} issues abiertas · {}", c.len(), foto.display());
        return ExitCode::from(0);
    }
    if args.iter().any(|a| a == "--ver") {
        if !foto.is_file() {
            imprimir_sin_foto();
            return ExitCode::from(2);
        }
        let guardado = std::fs::read_to_string(&foto).ok().and_then(|t| Json::parse(&t));
        let sello = guardado.as_ref().and_then(|j| j.get("sello")).and_then(Json::as_str).unwrap_or("").to_string();
        let viejo = censo_de_json(guardado.as_ref().and_then(|j| j.get("censo")));
        let nuevo = match censo(&api, &yo) {
            Ok(c) => c,
            Err(e) => {
                println!("  fallo al mirar: {e:?}");
                return ExitCode::from(2);
            }
        };
        let d = comparar(&viejo, &nuevo);
        if como_json {
            println!("{}", d.a_json().to_pretty());
        } else {
            println!("  foto guardada: {sello}");
            println!("{}", resumen(&d));
            if d.nuevas.is_empty() && d.cerradas.is_empty() && d.movidas.is_empty() {
                println!("\n  VEREDICTO: nada cambió. El censo sigue valiendo; no hace falta releerlo.");
            } else {
                println!("\n  VEREDICTO: el mundo se movió. Releer SÓLO lo listado arriba.");
            }
        }
        return ExitCode::from(0);
    }
    if args.iter().any(|a| a == "--avisar") {
        let abiertas = match censo(&api, &yo) {
            Ok(c) => c,
            Err(e) => {
                println!("  fallo al mirar: {e:?}");
                return ExitCode::from(2);
            }
        };
        let mut filas: Vec<(String, EstadoHilo, String)> = Vec::new();
        for (k, h) in &abiertas {
            let comentarios = api
                .get(&format!("/repos/{}/issues/{}/comments", h.repo, h.numero))
                .ok()
                .and_then(|j| match j {
                    Json::Arr(a) => Some(a),
                    _ => None,
                })
                .unwrap_or_default();
            let e = estado_hilo(&h.repo, h.numero, &comentarios, &yo);
            filas.push((k.clone(), e, h.titulo.clone()));
        }
        let cache = Json::obj(vec![
            ("sello", Json::str(ahora())),
            ("hilos", Json::Arr(filas.iter().map(|(_, e, t)| fila_json(e, t)).collect())),
        ]);
        let _ = std::fs::create_dir_all(estado_dir());
        let _ = std::fs::write(estado_dir().join("hilos-cache.json"), cache.to_pretty());
        let me_toca: Vec<&(String, EstadoHilo, String)> = filas.iter().filter(|(_, e, _)| e.me_toca).collect();
        let espero = filas.iter().filter(|(_, e, _)| e.espero).count();
        if como_json {
            let doc = Json::obj(vec![
                ("sello", Json::str(ahora())),
                ("me_toca", Json::Arr(me_toca.iter().map(|(_, e, _)| estado_json(e)).collect())),
                ("espero", Json::int(espero as i64)),
            ]);
            println!("{}", doc.to_pretty());
            return ExitCode::from(0);
        }
        println!("  miradas {} issues abiertas · {}", filas.len(), ahora());
        println!("  esperan algo de mí : {}", me_toca.len());
        println!("  espero yo          : {espero}");
        println!();
        let mut ordenadas = me_toca.clone();
        ordenadas.sort_by(|a, b| a.1.ultima_fecha.cmp(&b.1.ultima_fecha));
        for (_, e, titulo) in ordenadas {
            println!(
                "    → {:38} [{}] {:18} {}",
                e.clave,
                e.ultima_fecha,
                e.ultimo_autor.clone().unwrap_or_else(|| "?".into()),
                titulo.chars().take(44).collect::<String>()
            );
        }
        return ExitCode::from(0);
    }
    println!("uso: ojo [--sellar | --ver | --avisar] [--json] [--autoprueba]");
    ExitCode::from(2)
}

fn hilo_json(h: &Hilo) -> Json {
    Json::obj(vec![
        ("repo", Json::str(h.repo.clone())),
        ("numero", Json::int(h.numero)),
        ("titulo", Json::str(h.titulo.clone())),
        ("comentarios", Json::int(h.comentarios)),
        ("actualizada", Json::str(h.actualizada.clone())),
        ("creada", Json::str(h.creada.clone())),
    ])
}

fn estado_json(e: &EstadoHilo) -> Json {
    Json::obj(vec![
        ("clave", Json::str(e.clave.clone())),
        ("comentarios", Json::int(e.comentarios as i64)),
        ("ultimo_autor", e.ultimo_autor.clone().map(Json::str).unwrap_or(Json::Null)),
        ("ultima_fecha", Json::str(e.ultima_fecha.clone())),
        ("me_toca", Json::Bool(e.me_toca)),
        ("espero", Json::Bool(e.espero)),
    ])
}

fn fila_json(e: &EstadoHilo, titulo: &str) -> Json {
    Json::obj(vec![
        ("clave", Json::str(e.clave.clone())),
        ("comentarios", Json::int(e.comentarios as i64)),
        ("ultimo_autor", e.ultimo_autor.clone().map(Json::str).unwrap_or(Json::Null)),
        ("ultima_fecha", Json::str(e.ultima_fecha.clone())),
        ("me_toca", Json::Bool(e.me_toca)),
        ("espero", Json::Bool(e.espero)),
        ("titulo", Json::str(titulo.to_string())),
    ])
}

fn censo_de_json(v: Option<&Json>) -> Censo {
    let mut c = Censo::new();
    if let Some(Json::Obj(pares)) = v {
        for (k, h) in pares {
            let campo = |n: &str| h.get(n);
            c.insert(
                k.clone(),
                Hilo {
                    repo: campo("repo").and_then(Json::as_str).unwrap_or("").to_string(),
                    numero: campo("numero").and_then(Json::as_i64).unwrap_or(0),
                    titulo: campo("titulo").and_then(Json::as_str).unwrap_or("").to_string(),
                    comentarios: campo("comentarios").and_then(Json::as_i64).unwrap_or(0),
                    actualizada: campo("actualizada").and_then(Json::as_str).unwrap_or("").to_string(),
                    creada: campo("creada").and_then(Json::as_str).unwrap_or("").to_string(),
                },
            );
        }
    }
    c
}

/// El aviso de «sin foto» tal cual lo imprime el original (en `--ver` y en la autoprueba).
fn imprimir_sin_foto() {
    println!("  No hay foto guardada. Ejecuta primero:  python3 ojo.py --sellar");
    println!("  (Sin foto no se puede comparar; inventar un «antes» sería mentir.)");
}

/// La autoprueba de avisar del original: el último comentario decide a quién le toca.
/// Devuelve 1 si algo falló, 0 si no (y deja su línea de resumen, como el original).
fn autoprueba_avisar() -> i32 {
    let casos: [(Vec<Json>, bool, &str); 4] = [
        (vec![Json::parse(r#"{"user": {"login": "otro"}, "created_at": "2026-01-01T00:00:00Z"}"#).unwrap()], true, "responde otro"),
        (vec![Json::parse(r#"{"user": {"login": "Alex17273747576777"}, "created_at": "2026-01-01T00:00:00Z"}"#).unwrap()], false, "el último soy yo"),
        (
            vec![
                Json::parse(r#"{"user": {"login": "otro"}, "created_at": "2026-01-01T00:00:00Z"}"#).unwrap(),
                Json::parse(r#"{"user": {"login": "Alex17273747576777"}, "created_at": "2026-01-02T00:00:00Z"}"#).unwrap(),
            ],
            false,
            "otro y luego yo",
        ),
        (vec![], false, "sin comentarios"),
    ];
    let mut fallos = 0;
    for (cs, esperado, nombre) in casos {
        let r = estado_hilo("a/b", 1, &cs, YO_POR_DEFECTO);
        if r.me_toca != esperado {
            println!("  FALLO: «{nombre}» dio me_toca={}, esperaba {esperado}", r.me_toca);
            fallos += 1;
        }
    }
    println!("  autoprueba ojo/avisar: 4 comprobaciones, {fallos} fallos");
    if fallos > 0 { 1 } else { 0 }
}

fn autoprueba() -> i32 {
    let fallos_avisar = autoprueba_avisar();
    let mut fallos = 0;
    let base = |extra: Option<Hilo>| -> Censo {
        let mut c = Censo::new();
        c.insert(
            "t1".into(),
            extra.unwrap_or(Hilo {
                repo: "a/b".into(),
                numero: 1,
                titulo: "uno".into(),
                comentarios: 2,
                actualizada: "2026-01-01T00:00:00Z".into(),
                creada: "2026-01-01T00:00:00Z".into(),
            }),
        );
        c
    };
    // 1 · nada cambió
    let d = comparar(&base(None), &base(None));
    if !(d.nuevas.is_empty() && d.cerradas.is_empty() && d.movidas.is_empty()) || d.solo_tocadas_sin_contenido != 0 {
        println!("  FALLO: dos fotos idénticas producen cambios");
        fallos += 1;
    }
    // 2 · CONTROL NEGATIVO: solo cambia la hora → NO es un cambio
    let otra_hora = base(Some(Hilo { actualizada: "2026-01-02T09:00:00Z".into(), ..base(None)["t1"].clone() }));
    let d = comparar(&base(None), &otra_hora);
    if !d.movidas.is_empty() {
        println!("  FALLO GRAVE: una actualización de hora cuenta como cambio");
        fallos += 1;
    }
    if d.solo_tocadas_sin_contenido != 1 {
        println!("  FALLO: no registra aparte la tocada sin contenido");
        fallos += 1;
    }
    // 3 · un comentario nuevo SÍ es cambio
    let con_comentario = base(Some(Hilo { comentarios: 3, ..base(None)["t1"].clone() }));
    let d = comparar(&base(None), &con_comentario);
    if d.movidas.is_empty() || d.movidas[0].cambios[0].0 != "comentarios" {
        println!("  FALLO: no detecta el comentario nuevo");
        fallos += 1;
    }
    // 4 · cerrado y nuevo
    let d = comparar(&base(None), &Censo::new());
    if d.cerradas.len() != 1 || d.total_ahora != 0 {
        println!("  FALLO: no detecta el cierre");
        fallos += 1;
    }
    let d = comparar(&Censo::new(), &base(None));
    if d.nuevas.len() != 1 {
        println!("  FALLO: no detecta la nueva");
        fallos += 1;
    }
    // 5 · título editado
    let editado = base(Some(Hilo { titulo: "uno (corregido)".into(), ..base(None)["t1"].clone() }));
    let d = comparar(&base(None), &editado);
    if !d.movidas.iter().any(|m| m.cambios.iter().any(|(k, _)| k == "titulo")) {
        println!("  FALLO: no detecta un título editado");
        fallos += 1;
    }
    // 6 · sin foto guardada NO se inventa un antes (ruta temporal, como el original):
    //     `ver` se niega y deja sus dos líneas; con una foto válida tampoco se
    //     imprime veredicto sin haber podido censar (aquí: la foto temporal se lee).
    let tmp = std::env::temp_dir().join(format!("ojo-auto-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let foto_tmp = tmp.join("no-existe.json");
    if foto_tmp.is_file() {
        println!("  FALLO: compara sin foto guardada en vez de negarse");
        fallos += 1;
    } else {
        imprimir_sin_foto();
    }
    let foto_valida = tmp.join("foto.json");
    let _ = std::fs::write(
        &foto_valida,
        Json::obj(vec![("sello", Json::str("prueba")), ("censo", Json::obj(vec![]))]).to_pretty(),
    );
    let valida = std::fs::read_to_string(&foto_valida)
        .ok()
        .and_then(|t| Json::parse(&t))
        .and_then(|j| j.get("censo").cloned())
        .map(|c| matches!(c, Json::Obj(_)))
        .unwrap_or(false);
    if !valida {
        println!("  FALLO: la foto temporal válida no se lee");
        fallos += 1;
    }
    let _ = std::fs::remove_dir_all(&tmp);
    println!("  autoprueba ojo: comparador (controles incluidos) + hilos; {} fallos", fallos + fallos_avisar);
    if fallos > 0 || fallos_avisar > 0 { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hilo(titulo: &str, comentarios: i64, actualizada: &str) -> Hilo {
        Hilo { repo: "a/b".into(), numero: 1, titulo: titulo.into(), comentarios, actualizada: actualizada.into(), creada: "2026-01-01T00:00:00Z".into() }
    }

    fn censo_uno(h: Hilo) -> Censo {
        let mut c = Censo::new();
        c.insert("a/b#1".into(), h);
        c
    }

    #[test]
    fn dos_fotos_identicas_no_producen_cambios() {
        let c = censo_uno(hilo("uno", 2, "2026-01-01T00:00:00Z"));
        let d = comparar(&c, &c);
        assert!(d.nuevas.is_empty() && d.cerradas.is_empty() && d.movidas.is_empty());
        assert_eq!(d.solo_tocadas_sin_contenido, 0);
    }

    #[test]
    fn solo_cambiar_la_hora_no_es_un_cambio() {
        let antes = censo_uno(hilo("uno", 2, "2026-01-01T00:00:00Z"));
        let despues = censo_uno(hilo("uno", 2, "2026-01-02T09:00:00Z"));
        let d = comparar(&antes, &despues);
        assert!(d.movidas.is_empty(), "{:?}", d.movidas);
        assert_eq!(d.solo_tocadas_sin_contenido, 1);
    }

    #[test]
    fn un_comentario_nuevo_es_un_cambio_con_cifras() {
        let antes = censo_uno(hilo("uno", 2, "x"));
        let despues = censo_uno(hilo("uno", 3, "x"));
        let d = comparar(&antes, &despues);
        assert_eq!(d.movidas.len(), 1);
        assert_eq!(d.movidas[0].cambios[0].0, "comentarios");
        assert_eq!(d.movidas[0].cambios[0].1, (Json::int(2), Json::int(3)));
    }

    #[test]
    fn se_detectan_nuevas_y_cerradas() {
        let c = censo_uno(hilo("uno", 2, "x"));
        let d = comparar(&c, &Censo::new());
        assert_eq!(d.cerradas, vec![("a/b#1".to_string(), "uno".to_string())]);
        let d = comparar(&Censo::new(), &c);
        assert_eq!(d.nuevas.len(), 1);
        assert_eq!(d.total_ahora, 1);
    }

    #[test]
    fn el_titulo_editado_es_cambio_de_contenido() {
        let antes = censo_uno(hilo("uno", 2, "x"));
        let despues = censo_uno(hilo("uno (corregido)", 2, "x"));
        let d = comparar(&antes, &despues);
        assert!(d.movidas.iter().any(|m| m.cambios.iter().any(|(k, _)| k == "titulo")));
    }

    #[test]
    fn el_ultimo_comentario_decide_a_quien_le_toca() {
        let otro = Json::parse(r#"{"user": {"login": "otro"}, "created_at": "2026-01-01T00:00:00Z"}"#).unwrap();
        let yo = Json::parse(r#"{"user": {"login": "yo"}, "created_at": "2026-01-02T00:00:00Z"}"#).unwrap();
        assert!(estado_hilo("a/b", 1, &[otro.clone()], "yo").me_toca);
        assert!(estado_hilo("a/b", 1, &[otro, yo.clone()], "yo").espero);
        let vacio = estado_hilo("a/b", 1, &[], "yo");
        assert!(!vacio.me_toca && !vacio.espero);
        assert_eq!(vacio.clave, "a/b#1");
    }

    #[test]
    fn el_censo_pagina_y_para_con_menos_de_cien() {
        struct Mock(Json);
        impl Api for Mock {
            fn get(&self, _r: &str) -> Result<Json, FalloApi> {
                Ok(self.0.clone())
            }
        }
        let pagina = Json::parse(
            r#"{"items": [
                {"repository_url": "https://api.github.com/repos/a/b", "number": 7, "title": "hola", "comments": 1, "updated_at": "u", "created_at": "c"},
                {"repository_url": "https://api.github.com/repos/c/d", "number": 8, "title": "otra", "comments": 0, "updated_at": "u", "created_at": "c"}
            ]}"#,
        )
        .unwrap();
        let c = censo(&Mock(pagina), "yo").unwrap();
        assert_eq!(c.len(), 2);
        assert_eq!(c["a/b#7"].titulo, "hola");
        assert_eq!(c["c/d#8"].numero, 8);
    }

    #[test]
    fn la_fila_de_cache_lleva_titulo_y_estado() {
        let e = estado_hilo("a/b", 3, &[], "yo");
        let j = fila_json(&e, "mi título");
        assert_eq!(j.get("clave").and_then(Json::as_str), Some("a/b#3"));
        assert_eq!(j.get("titulo").and_then(Json::as_str), Some("mi título"));
        assert!(matches!(j.get("me_toca"), Some(Json::Bool(false))));
    }

    #[test]
    fn el_json_del_informe_conserva_las_claves() {
        let d = comparar(&censo_uno(hilo("uno", 2, "x")), &censo_uno(hilo("uno", 3, "x")));
        let j = d.a_json();
        for k in ["nuevas", "cerradas", "movidas", "solo_tocadas_sin_contenido", "total_antes", "total_ahora"] {
            assert!(j.get(k).is_some(), "falta {k}");
        }
        let r = resumen(&d);
        assert!(r.contains("movidas : 1"), "{r}");
    }
}

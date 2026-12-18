//! escanear_linaje.rs · la misma vara para varios clones de CUALQUIER tipo de proyecto.
//!
//! Qué hace, por cada repo clonado en una carpeta:
//!   · cuenta ficheros totales y los agrupa por extensión (su "tipo" dominante);
//!   · si hay Kotlin, cuenta los anti-patrones conocidos (runBlocking · readBytes() ·
//!     Bitmap.createBitmap · synchronized) como en ShinKu;
//!   · calcula la matriz de ficheros idénticos byte a byte entre pares, extensión por
//!     extensión: sirve para comparar linajes distintos entre sí (Kotlin con Kotlin,
//!     Dart con Dart, TS con TS...) y no solo un linaje.
//! Qué no hace: no compila, no descarga, no modifica los clones.
//! Uso: escanear_linaje CARPETA [--json] [--ext kt,dart,ts] [--top 5] [--salida FICHERO]

mod comun;

use comun::{sha256, Json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const PATRONES_KT: &[(&str, &str)] = &[
    ("runBlocking", "runBlocking"),
    ("readBytes()", "readBytes()"),
    ("Bitmap.createBitmap", "Bitmap.createBitmap"),
    ("synchronized", "synchronized"),
];
const TEXTO: &[&str] = &[
    ".kt", ".kts", ".java", ".dart", ".ts", ".tsx", ".js", ".jsx", ".py", ".go", ".rs", ".swift", ".md",
    ".json", ".yml", ".yaml", ".toml", ".gradle", ".sq", ".sqm", ".xml", ".css", ".html", ".sh",
];

fn es_texto(ext: &str) -> bool {
    TEXTO.contains(&ext)
}

fn recorre(base: &Path, dir: &Path, salida: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().map(|n| n != ".git").unwrap_or(true) {
                recorre(base, &p, salida);
            }
        } else if p.is_file() {
            salida.push(p);
        }
    }
}

/// extensión → {hash: [rutas]} (solo extensiones de texto conocidas).
pub fn por_extension(repo: &Path) -> BTreeMap<String, BTreeMap<String, Vec<String>>> {
    let mut d: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
    let mut ficheros = Vec::new();
    recorre(repo, repo, &mut ficheros);
    for p in ficheros {
        let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase())).unwrap_or_default();
        if !es_texto(&ext) {
            continue;
        }
        let Ok(datos) = fs::read(&p) else { continue };
        let h = sha256(&datos);
        let rel = p.strip_prefix(repo).unwrap_or(&p).to_string_lossy().to_string();
        d.entry(ext).or_default().entry(h).or_default().push(rel);
    }
    d
}

/// Pares de repos con ficheros idénticos por extensión: «x∩y» → {ext: n}.
pub fn pares(
    h: &BTreeMap<String, BTreeMap<String, BTreeMap<String, Vec<String>>>>,
    filtro: &BTreeSet<String>,
) -> BTreeMap<String, BTreeMap<String, usize>> {
    let nombres: Vec<&String> = h.keys().collect();
    let mut salida = BTreeMap::new();
    for i in 0..nombres.len() {
        for j in (i + 1)..nombres.len() {
            let (x, y) = (nombres[i], nombres[j]);
            let mut comunes = BTreeMap::new();
            for (ext, hx) in &h[x] {
                let Some(hy) = h.get(y).and_then(|d| d.get(ext)) else { continue };
                if !filtro.is_empty() && !filtro.contains(ext.trim_start_matches('.')) {
                    continue;
                }
                let n = hx.keys().filter(|k| hy.contains_key(*k)).count();
                if n > 0 {
                    comunes.insert(ext.clone(), n);
                }
            }
            if !comunes.is_empty() {
                salida.insert(format!("{x}∩{y}"), comunes);
            }
        }
    }
    salida
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut carpeta = None;
    let mut como_json = false;
    let mut filtro = BTreeSet::new();
    let mut top = 5usize;
    let mut salida = PathBuf::from("_informes/linaje-escaneo.json");
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--json" => como_json = true,
            "--ext" => {
                if let Some(v) = argv.next() {
                    filtro = v.split(',').filter(|e| !e.trim().is_empty()).map(|e| e.trim().trim_start_matches('.').to_string()).collect();
                }
            }
            "--top" => top = argv.next().and_then(|v| v.parse().ok()).unwrap_or(5),
            "--salida" => salida = PathBuf::from(argv.next().unwrap_or_default()),
            otro => carpeta = Some(PathBuf::from(otro)),
        }
    }
    let Some(base) = carpeta else {
        println!("uso: escanear_linaje CARPETA [--json] [--ext kt,dart,ts] [--top 5]");
        return ExitCode::from(2);
    };
    let mut repos: Vec<PathBuf> = match fs::read_dir(&base) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir() && p.file_name().map(|n| !n.to_string_lossy().starts_with('.')).unwrap_or(false))
            .collect(),
        Err(e) => {
            println!("no se pudo leer {}: {e}", base.display());
            return ExitCode::from(2);
        }
    };
    repos.sort();
    let mut h: BTreeMap<String, BTreeMap<String, BTreeMap<String, Vec<String>>>> = BTreeMap::new();
    let mut anti_por_repo: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
    for r in &repos {
        let d = por_extension(r);
        if d.is_empty() {
            continue;
        }
        let nombre = r.file_name().unwrap_or_default().to_string_lossy().to_string();
        let total: usize = d.values().map(|m| m.values().map(Vec::len).sum::<usize>()).sum();
        let mut tipos: Vec<(String, usize)> = d.iter().map(|(e, m)| (e.clone(), m.values().map(Vec::len).sum())).collect();
        tipos.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut anti: Vec<(String, usize)> = Vec::new();
        if d.contains_key(".kt") {
            let mut kt = Vec::new();
            recorre(r, r, &mut kt);
            for (nombre_p, pat) in PATRONES_KT {
                let n = kt
                    .iter()
                    .filter(|p| p.extension().map(|x| x == "kt").unwrap_or(false))
                    .filter(|p| fs::read_to_string(p).map(|t| t.contains(pat)).unwrap_or(false))
                    .count();
                anti.push((nombre_p.to_string(), n));
            }
        }
        h.insert(nombre.clone(), d);
        anti_por_repo.insert(nombre.clone(), anti.clone());
        let tipos_txt: Vec<String> = tipos.iter().take(top).map(|(e, n)| format!("{e}:{n}")).collect();
        let anti_txt: Vec<String> = anti.iter().map(|(k, v)| format!("{k} {v}")).collect();
        println!(
            "  {nombre:22} {total:6} ficheros de texto · {}{}",
            tipos_txt.join(" "),
            if anti_txt.is_empty() { String::new() } else { format!(" · {}", anti_txt.join(" · ")) }
        );
    }
    println!();
    println!("  idénticos byte a byte entre pares (por extensión):");
    let p = pares(&h, &filtro);
    for (par, comunes) in &p {
        let (x, y) = par.split_once('∩').unwrap_or((par.as_str(), ""));
        let detalle: Vec<String> = {
            let mut v: Vec<(&String, &usize)> = comunes.iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            v.iter().map(|(e, n)| format!("{e}={n}")).collect()
        };
        println!("    {x:20} ∩ {y:20} {}", detalle.join(" "));
    }
    if como_json {
        let mut repos_json = Vec::new();
        for (nombre, d) in &h {
            let total: usize = d.values().map(|m| m.values().map(Vec::len).sum::<usize>()).sum();
            let mut tipos: Vec<(String, usize)> = d.iter().map(|(e, m)| (e.clone(), m.values().map(Vec::len).sum())).collect();
            tipos.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            repos_json.push((
                nombre.clone(),
                Json::obj(vec![
                    ("ficheros_texto", Json::int(total as i64)),
                    ("tipos", Json::Obj(tipos.iter().take(top).map(|(e, n)| (e.clone(), Json::int(*n as i64))).collect())),
                    (
                        "anti_patrones_kt",
                        Json::Obj(
                            anti_por_repo
                                .get(nombre)
                                .map(|v| v.iter().map(|(k, n)| (k.clone(), Json::int(*n as i64))).collect())
                                .unwrap_or_default(),
                        ),
                    ),
                ]),
            ));
        }
        let pares_json: Vec<(String, Json)> = p
            .iter()
            .map(|(k, v)| (k.clone(), Json::Obj(v.iter().map(|(e, n)| (e.clone(), Json::int(*n as i64))).collect())))
            .collect();
        let informe = Json::obj(vec![("repos", Json::Obj(repos_json)), ("pares", Json::Obj(pares_json))]);
        if let Some(dir) = salida.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if fs::write(&salida, informe.to_pretty()).is_ok() {
            println!("  JSON: {}", salida.display());
        }
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arbol(nombre: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        base
    }

    #[test]
    fn agrupa_por_extension_y_hash() {
        let base = arbol("linaje-test");
        fs::create_dir_all(base.join("r1/.git")).unwrap();
        fs::write(base.join("r1/a.kt"), "igual").unwrap();
        fs::write(base.join("r1/b.kt"), "igual").unwrap();
        fs::write(base.join("r1/c.kt"), "distinto").unwrap();
        fs::write(base.join("r1/d.apk"), "binario").unwrap();
        fs::write(base.join("r1/.git/e.kt"), "no se cuenta").unwrap();
        let d = por_extension(&base.join("r1"));
        assert_eq!(d[".kt"].len(), 2, "a y b comparten hash, c no");
        assert_eq!(d[".kt"].values().map(Vec::len).sum::<usize>(), 3, "los 3 .kt se listan");
        assert!(!d.contains_key(".apk"), "las extensiones binarias no entran");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn los_pares_cuentan_identicos_y_respetan_el_filtro() {
        let base = arbol("linaje-test2");
        for r in ["x", "y"] {
            fs::create_dir_all(base.join(r)).unwrap();
            fs::write(base.join(format!("{r}/comun.kt")), "mismo texto").unwrap();
            fs::write(base.join(format!("{r}/comun.md")), "mismo texto md").unwrap();
            fs::write(base.join(format!("{r}/propio-{r}.kt")), format!("solo {r}")).unwrap();
        }
        let mut h = BTreeMap::new();
        for r in ["x", "y"] {
            h.insert(r.to_string(), por_extension(&base.join(r)));
        }
        let p = pares(&h, &BTreeSet::new());
        let comun = p.get("x∩y").expect("hay un par x∩y");
        assert_eq!(comun[".kt"], 1, "solo comun.kt es idéntico");
        assert_eq!(comun[".md"], 1);
        let filtro: BTreeSet<String> = ["md".to_string()].into();
        let p2 = pares(&h, &filtro);
        assert_eq!(p2["x∩y"].len(), 1);
        assert!(p2["x∩y"].contains_key(".md"));
        let _ = fs::remove_dir_all(&base);
    }
}

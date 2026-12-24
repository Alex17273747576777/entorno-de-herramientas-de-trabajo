//! generar_indice_publicaciones.rs · índice único de las publicaciones de La Bandita: una fila
//!                                   por pieza, con sus variantes, sus caracteres y su estado
//!                                   medido por el validador del molde.
//!
//! Qué hace : escanea ~/projects/guia-bandita/publicaciones/*.md (saltando los *comentario*),
//!            extrae a mano el número inicial `(\d+)-`, clasifica cada fichero como META,
//!            PRIVADA o PUBLICA por sufijo, toma el título de la primera línea `# `, mide cada
//!            variante lanzando el binario `validar_publicacion` con los topes de su variante
//!            (META 0..48000;_PUBLICA_/_PRIVADA_ 50000..84000), y escribe el índice en Markdown
//!            con tabla, veredictos, resumen y detalle de fallos.
//! Qué no hace: no reescribe las publicaciones ni sustituye al validador; solo lo invoca.
//! Uso: generar_indice_publicaciones [--salida RUTA]
//!   Por defecto escribe en
//!     ~/projects/entorno-de-herramientas-de-trabajo/docs/INDICE-PUBLICACIONES-<hoy>.md
//!   `--salida RUTA` (argumento oculto, para paridad/pruebas) y la variable de entorno
//!   `PRUEBAS_SALIDA` permiten desviar la escritura; el argumento tiene prioridad sobre la env.
//!   Paridad con `taller-herramientas/generar-indice-publicaciones.py`: el texto generado es
//!   idéntico salvo una única línea admitida, la del comando de regeneración final, que aquí
//!   nombra al binario Rust `generar_indice_publicaciones` en vez de `python3 <este script>`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

const PUBLICA: &str = "PUBLICA";
const PRIVADA: &str = "PRIVADA";
const META: &str = "META";
const ORDEN_TIPOS: [&str; 3] = [PUBLICA, PRIVADA, META];

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".to_string()))
}

/// Extrae el número inicial de `(\d+)-` hecho a mano (sin regex).
pub fn numero_inicial(nombre: &str) -> Option<u64> {
    let digs: usize = nombre.bytes().take_while(u8::is_ascii_digit).count();
    if digs == 0 || nombre.as_bytes().get(digs) != Some(&b'-') {
        return None;
    }
    nombre[..digs].parse::<u64>().ok()
}

/// Clasifica la variante por el sufijo del nombre de fichero.
pub fn tipo_de(nombre: &str) -> &'static str {
    if nombre.ends_with("-META.md") {
        META
    } else if nombre.ends_with("-PRIVADA.md") {
        PRIVADA
    } else {
        PUBLICA
    }
}

/// (número de pieza, tipo de variante), o `None` si el nombre no empieza por `(\d+)-`.
pub fn clasifica_variante(nombre: &str) -> Option<(u64, &'static str)> {
    Some((numero_inicial(nombre)?, tipo_de(nombre)))
}

/// Formatea con coma de miles, como la f-string `{n:,}` de Python.
pub fn con_comas(n: usize) -> String {
    let d = n.to_string();
    let bytes = d.as_bytes();
    let mut out = String::with_capacity(d.len() + d.len() / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

/// Primera línea con ROJO: `l.strip().replace("ROJO", "", 1).strip()`, o «fallo».
pub fn primer_fallo(salida: &str) -> String {
    salida
        .lines()
        .find(|l| l.contains("ROJO"))
        .map(|l| l.trim().replacen("ROJO", "", 1).trim().to_string())
        .unwrap_or_else(|| "fallo".to_string())
}

/// `re.sub(r"^Publicación \d+ · ", "", titulo)[:64]` hecho a mano.
pub fn limpia_titulo(titulo: &str) -> String {
    let mut s = titulo;
    if let Some(resto) = s.strip_prefix("Publicación ") {
        let digs = resto.bytes().take_while(u8::is_ascii_digit).count();
        if digs > 0 {
            if let Some(despues) = resto[digs..].strip_prefix(" · ") {
                s = despues;
            }
        }
    }
    s.chars().take(64).collect()
}

/// Veredicto de una pieza: VERDE solo si todas sus variantes están VERDE (vacío => VERDE).
pub fn veredicto(estados: &[&str]) -> &'static str {
    if estados.iter().all(|&e| e == "VERDE") {
        "VERDE"
    } else {
        "ROJO"
    }
}

#[derive(Clone)]
struct Variante {
    fichero: String,
    caracteres: usize,
    estado: &'static str,
    fallo: String,
    titulo: String,
}

struct Pieza {
    variantes: BTreeMap<&'static str, Variante>,
    /// Orden de inserción de las claves de `variantes`, como el dict de Python.
    orden: Vec<&'static str>,
}

fn topes(tipo: &str) -> [&'static str; 4] {
    if tipo == META {
        ["--minimo", "0", "--maximo", "48000"]
    } else {
        ["--minimo", "50000", "--maximo", "84000"]
    }
}

fn hoy_iso() -> Result<String, String> {
    let sal = Command::new("date")
        .arg("+%Y-%m-%d")
        .output()
        .map_err(|e| format!("no se pudo consultar la fecha: {e}"))?;
    if !sal.status.success() {
        return Err("`date +%Y-%m-%d` devolvió error".to_string());
    }
    Ok(String::from_utf8_lossy(&sal.stdout).trim().to_string())
}

fn ruta_salida(hoy: &str) -> Result<PathBuf, String> {
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        if a == "--salida" {
            return Ok(PathBuf::from(it.next().ok_or("--salida necesita una ruta")?));
        }
    }
    if let Ok(env) = std::env::var("PRUEBAS_SALIDA") {
        if !env.is_empty() {
            return Ok(PathBuf::from(env));
        }
    }
    Ok(home().join("projects/entorno-de-herramientas-de-trabajo/docs")
        .join(format!("INDICE-PUBLICACIONES-{hoy}.md")))
}

fn main() -> ExitCode {
    let hoy = match hoy_iso() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let salida = match ruta_salida(&hoy) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };

    let g = home().join("projects/guia-bandita/publicaciones");
    let b = home().join("projects/entorno-de-herramientas-de-trabajo/taller-rust/bin/validar_publicacion");

    let mut ficheros: Vec<PathBuf> = match std::fs::read_dir(&g) {
        Ok(rd) => rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with(".md")))
            .collect(),
        Err(e) => {
            eprintln!("{}: {e}", g.display());
            return ExitCode::from(1);
        }
    };
    ficheros.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

    let mut piezas: BTreeMap<u64, Pieza> = BTreeMap::new();
    let mut comentarios = 0usize;
    for f in &ficheros {
        let nombre = f.file_name().unwrap().to_str().unwrap();
        if nombre.contains("comentario") {
            comentarios += 1;
            continue;
        }
        let Some((n, tipo)) = clasifica_variante(nombre) else {
            continue;
        };
        let texto = match std::fs::read_to_string(f) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{}: {e}", f.display());
                return ExitCode::from(1);
            }
        };
        let titulo = texto
            .lines()
            .find_map(|l| l.strip_prefix("# ").map(|t| t.trim()))
            .unwrap_or(nombre)
            .to_string();

        let topes = topes(tipo);
        let r = match Command::new(&b).arg(f).args(topes).output() {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: {e}", b.display());
                return ExitCode::from(1);
            }
        };
        let estado = if r.status.success() { "VERDE" } else { "ROJO" };
        let fallo = if r.status.success() {
            String::new()
        } else {
            primer_fallo(&String::from_utf8_lossy(&r.stdout))
        };

        let pieza = piezas.entry(n).or_insert_with(|| Pieza {
            variantes: BTreeMap::new(),
            orden: Vec::new(),
        });
        if !pieza.variantes.contains_key(tipo) {
            pieza.orden.push(tipo);
        }
        pieza.variantes.insert(tipo, Variante {
            fichero: nombre.to_string(),
            caracteres: texto.chars().count(),
            estado,
            fallo,
            titulo,
        });
    }

    let mut tot = BTreeMap::from([
        ("VERDE", 0usize),
        ("ROJO", 0usize),
        ("VERDE-pieza", 0usize),
        ("ROJO-pieza", 0usize),
    ]);
    let mut lineas: Vec<String> = vec![
        "# Índice único de publicaciones · La Bandita".to_string(),
        String::new(),
        format!(
            "**Fecha de la medición:** {hoy} · **Carpeta:** `~/projects/guia-bandita/publicaciones` · \
             **Validador:** `validar_publicacion` (Rust) con los topes de cada variante (Meta 0–48.000; pública y privada 50.000–84.000)."
        ),
        String::new(),
        format!(
            "**{} piezas** · {} ficheros de publicación · {comentarios} comentarios fijados (fuera del índice).",
            piezas.len(),
            piezas.values().map(|p| p.variantes.len()).sum::<usize>()
        ),
        String::new(),
        "## Estado por pieza".to_string(),
        String::new(),
        "| # | Título | Pública | Privada | Meta | Veredicto |".to_string(),
        "|---:|---|---|---|---|---|".to_string(),
    ];

    for (&n, p) in &piezas {
        let mut celdas = Vec::new();
        for tipo in ORDEN_TIPOS {
            match p.variantes.get(tipo) {
                None => celdas.push("—".to_string()),
                Some(x) => {
                    *tot.get_mut(x.estado).unwrap() += 1;
                    celdas.push(format!("{} {}", con_comas(x.caracteres), x.estado));
                }
            }
        }
        let estados: Vec<&str> = p.orden.iter().map(|t| p.variantes[t].estado).collect();
        let v = veredicto(&estados);
        let clave = if v == "VERDE" { "VERDE-pieza" } else { "ROJO-pieza" };
        *tot.get_mut(clave).unwrap() += 1;
        let titulo = limpia_titulo(&p.variantes[p.orden[0]].titulo);
        lineas.push(format!("| {n:02} | {titulo} | {} | **{v}** |", celdas.join(" | ")));
    }

    lineas.extend([
        String::new(),
        "## Resumen".to_string(),
        String::new(),
        "| Dato | Valor |".to_string(),
        "|---|---:|".to_string(),
    ]);
    for (k, etiqueta) in [("VERDE", "Variantes VERDE"), ("ROJO", "Variantes ROJO")] {
        lineas.push(format!("| {etiqueta} | {} |", tot[k]));
    }
    lineas.push(format!("| Piezas todas VERDE | {} |", tot["VERDE-pieza"]));
    lineas.push(format!("| Piezas con alguna variante ROJO | {} |", tot["ROJO-pieza"]));

    lineas.extend(["".to_string(), "## Detalle de lo que falla".to_string(), String::new()]);
    let mut hay = false;
    for (&n, p) in &piezas {
        for &tipo in &p.orden {
            let x = &p.variantes[tipo];
            if x.estado == "ROJO" {
                hay = true;
                let fallo: String = x.fallo.chars().take(120).collect();
                lineas.push(format!(
                    "- **{n:02} {tipo}** (`{}`, {} car.): {fallo}",
                    x.fichero,
                    con_comas(x.caracteres)
                ));
            }
        }
    }
    if !hay {
        lineas.push("- Nada: todas las variantes medidas pasan el molde.".to_string());
    }

    lineas.extend([
        String::new(),
        "## Cómo se regenera".to_string(),
        String::new(),
        "```bash".to_string(),
        "generar_indice_publicaciones   # vuelve a medir todas las piezas con el validador actual".to_string(),
        "```".to_string(),
        String::new(),
        "El índice se genera del contenido real: si una pieza cambia, se vuelve a ejecutar y cambia con ella.".to_string(),
    ]);

    if let Some(padre) = salida.parent() {
        if !padre.as_os_str().is_empty() {
            if let Err(e) = std::fs::create_dir_all(padre) {
                eprintln!("{}: {e}", padre.display());
                return ExitCode::from(1);
            }
        }
    }
    if let Err(e) = std::fs::write(&salida, lineas.join("\n") + "\n") {
        eprintln!("{}: {e}", salida.display());
        return ExitCode::from(1);
    }
    println!("escrito {}", salida.display());
    println!(
        "  piezas: {} · variantes VERDE: {} · ROJO: {} · piezas todas VERDE: {}",
        piezas.len(),
        tot["VERDE"],
        tot["ROJO"],
        tot["VERDE-pieza"]
    );
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clasificacion_de_variante_por_nombre() {
        assert_eq!(clasifica_variante("01-empezar-aqui-META.md"), Some((1, META)));
        assert_eq!(clasifica_variante("03-ecosistema-PRIVADA.md"), Some((3, PRIVADA)));
        assert_eq!(clasifica_variante("12-tu-biblioteca.md"), Some((12, PUBLICA)));
        assert_eq!(numero_inicial("007-x.md"), Some(7));
        assert_eq!(clasifica_variante("comentario-01.md"), None);
        assert_eq!(clasifica_variante("01sin-guion.md"), None);
        assert_eq!(clasifica_variante("-01-x.md"), None);
        assert_eq!(tipo_de("99-otro-META.md"), META);
        assert_eq!(tipo_de("99-otro-PRIVADA.md"), PRIVADA);
        assert_eq!(tipo_de("99-otro.md"), PUBLICA);
    }

    #[test]
    fn formato_de_miles() {
        assert_eq!(con_comas(0), "0");
        assert_eq!(con_comas(999), "999");
        assert_eq!(con_comas(1000), "1,000");
        assert_eq!(con_comas(48000), "48,000");
        assert_eq!(con_comas(50000), "50,000");
        assert_eq!(con_comas(1234567), "1,234,567");
    }

    #[test]
    fn limpieza_de_primer_fallo() {
        let salida = "  ROJO C1 falta cabecera\n  ROJO C9 superlativo\n";
        assert_eq!(primer_fallo(salida), "C1 falta cabecera");
        assert_eq!(primer_fallo("sin fallos\n"), "fallo");
        assert_eq!(primer_fallo(""), "fallo");
        assert_eq!(primer_fallo("  aviso: ROJO emerge  \n"), "aviso:  emerge");
    }

    #[test]
    fn veredicto_de_pieza() {
        assert_eq!(veredicto(&["VERDE", "VERDE", "VERDE"]), "VERDE");
        assert_eq!(veredicto(&["VERDE", "ROJO"]), "ROJO");
        assert_eq!(veredicto(&["ROJO"]), "ROJO");
        assert_eq!(veredicto(&[]), "VERDE");
    }

    #[test]
    fn titulo_se_limpia_y_recorta() {
        assert_eq!(limpia_titulo("Publicación 01 · Empezar aquí"), "Empezar aquí");
        assert_eq!(limpia_titulo("Publicación 123 · x"), "x");
        assert_eq!(limpia_titulo("Publicación sin número"), "Publicación sin número");
        let largo = "á".repeat(80);
        assert_eq!(limpia_titulo(&largo).chars().count(), 64);
    }
}

//! generar_inventario_set.rs · el inventario del set, generado y no recordado.
//!
//! Qué hace : recorre las raíces del taller (bin, lib, taller, taller-herramientas,
//!            equipo, habilidades, kit, entorno, espacio-trabajo, armeria, proyectos)
//!            y clasifica cada `.py`/`.sh`: CON PAR (con el `.rs` presente en disco),
//!            SIN PAR, SIN PAR taller-cargo (red/API), SUITE oráculo, ENVOLTURA,
//!            INFRA, COPIA DE PROYECTO o demo. Escribe el CSV y el MD del inventario.
//! Qué no hace: no decide migraciones ni toca los ficheros que cuenta; la tabla de
//!            pares es declarada y se verifica contra disco en cada corrida
//!            (si un par declarado no está, la fila cae a SIN PAR y lo dice).
//! Uso      : generar_inventario_set [--raiz R] [--csv RUTA] [--md RUTA] | --autoprueba

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

// (ruta en el repo, par_rust, origen, red) — la tabla sale del inventario 2026-12-24
// verificado en disco + lib/* como motor de medir_pieza (2026-12-27).
const PARES: &[(&str, &str, &str, bool)] = &[
    ("bin/compuerta-canal-y-mision.py", "compuerta_canal", "raiz", false),
    ("bin/medir-pieza", "medir_pieza", "raiz", false),
    ("bin/pruebas-descubiertas.py", "pruebas_descubiertas", "raiz", false),
    ("bin/trasladar-issues.py", "trasladar_issues", "raiz", true),
    ("armeria/herramientas/ojo.py", "ojo", "raiz", true),
    ("equipo/habilidades/guard.py", "guard", "raiz", false),
    ("equipo/habilidades/verificar.py", "verificar", "raiz", true),
    ("habilidades/comparar.py", "comparar", "cargo", false),
    ("habilidades/localizar_riesgo.py", "localizar_riesgo", "raiz", false),
    ("habilidades/verificar_perfil.py", "verificar_perfil", "raiz", false),
    ("lib/auditoria.py", "medir_pieza", "raiz", false),
    ("lib/medicion.py", "medir_pieza", "raiz", false),
    ("kit/validar_workflows.py", "validar_workflows", "raiz", false),
    ("equipo/habilidades/porton.py", "porton", "raiz", false),
    ("equipo/habilidades/habilidades.py", "habilidades", "raiz", false),
    ("espacio-trabajo/espejos/plano.py", "plano", "raiz", false),
    ("equipo/habilidades/escanear.py", "escanear", "raiz", false),
    ("kit/entorno.py", "entorno", "raiz", false),
    ("taller-herramientas/censo-ecosistema.py", "censo_ecosistema", "cargo", true),
    ("taller-herramientas/censo_robusto.py", "censo_robusto", "cargo", false),
    ("taller-herramientas/generar-mega-censo.py", "generar_mega_censo", "cargo", true),
    ("equipo/habilidades/gh.py", "gh", "cargo", true),
    ("equipo/habilidades/espejar.py", "espejar", "cargo", true),
    ("equipo/habilidades/verificar_issues.py", "verificar_issues", "cargo", true),
    ("equipo/habilidades/cierre.py", "cierre", "cargo", true),
    ("entorno/buscar-v2.py", "buscar_v2", "cargo", true),
    ("entorno/medir-velocidad.py", "medir_velocidad", "cargo", true),
    ("entorno/medir.py", "medir", "cargo", true),
    ("kit/anotaciones.py", "anotaciones", "cargo", true),
    ("kit/clonar.py", "clonar", "cargo", true),
    ("kit/idiosincrasia.py", "idiosincrasia", "cargo", true),
    ("kit/reanudar.py", "reanudar", "cargo", false),
    ("espacio-trabajo/espejos/espejo.py", "espejo", "cargo", true),
    ("espacio-trabajo/espejos/vigia_issues.py", "vigia_issues", "cargo", false),
    ("proyectos/equipo/herramientas/guard.py", "guard", "raiz", false),
    ("proyectos/kisara/comparar.py", "comparar", "cargo", false),
    ("proyectos/kisara/localizar_riesgo.py", "localizar_riesgo", "raiz", false),
    ("taller/clasificar_arbol.py", "clasificar_arbol", "raiz", false),
    ("taller/doctor.py", "doctor", "raiz", true),
    ("taller/empujar_carpeta.py", "empujar_carpeta", "cargo", true),
    ("taller/empujar_por_api.py", "empujar_por_api", "cargo", true),
    ("taller/inventario_entorno.py", "inventario_entorno", "raiz", true),
    ("taller/ojo_indices.py", "ojo_indices", "cargo", true),
    ("taller/verificar_enlaces.py", "verificar_enlaces", "cargo", true),
    ("taller-herramientas/anotar_emojis.py", "anotar_emojis", "raiz", false),
    ("taller-herramientas/censo-fmhy.py", "censo_fmhy", "raiz", true),
    ("taller-herramientas/clasificar_arbol.py", "clasificar_arbol", "raiz", false),
    ("taller-herramientas/clasificar_enlaces_meta.py", "clasificar_enlaces_meta", "raiz", true),
    ("taller-herramientas/comparar.py", "comparar", "cargo", true),
    ("taller-herramientas/consultar_forja.py", "consultar_forja", "cargo", true),
    ("taller-herramientas/doctor.py", "doctor", "raiz", true),
    ("taller-herramientas/empujar_carpeta.py", "empujar_carpeta", "cargo", true),
    ("taller-herramientas/empujar_por_api.py", "empujar_por_api", "cargo", true),
    ("taller-herramientas/escanear_linaje.py", "escanear_linaje", "raiz", false),
    ("taller-herramientas/generar-censo-appteka-md.py", "generar_censo_appteka_md", "raiz", false),
    ("taller-herramientas/generar-indice-publicaciones.py", "generar_indice_publicaciones", "raiz", false),
    ("taller-herramientas/generar_variantes.py", "generar_variantes", "raiz", true),
    ("taller-herramientas/hora_mundial.py", "hora_mundial", "cargo", true),
    ("taller-herramientas/inventario_entorno.py", "inventario_entorno", "raiz", true),
    ("taller-herramientas/ojo_indices.py", "ojo_indices", "cargo", true),
    ("taller-herramientas/portero-taller.py", "portero-taller", "raiz", true),
    ("taller-herramientas/recortar_meta.py", "recortar_meta", "raiz", false),
    ("taller-herramientas/revisar_contenido.py", "revisar_contenido", "raiz", false),
    ("taller-herramientas/tonos_200.py", "tonos_200", "raiz", false),
    ("taller-herramientas/validar_publicacion.py", "validar_publicacion", "raiz", false),
    ("taller-herramientas/verificar_enlaces.py", "verificar_enlaces", "cargo", true),
    ("taller/sincronizar.sh", "sincronizar", "cargo", true),
    ("taller-herramientas/retomar.sh", "retomar", "cargo", false),
    ("taller-herramientas/sincronizar.sh", "sincronizar", "cargo", true),
];

// Sin par todavía, con destino taller-cargo (red/API). Incluye los reconstruidos.
const RED_CARGO: &[&str] = &[];

const RAICES: &[&str] = &[
    "bin", "lib", "taller", "taller-herramientas", "equipo", "habilidades",
    "kit", "entorno", "espacio-trabajo", "armeria", "proyectos",
];

#[derive(Debug, Clone)]
pub struct Fila {
    pub herramienta: String,
    pub tipo: String,
    pub lineas: usize,
    pub par_rust: String,
    pub origen_par: String,
    pub estado: String,
    pub red: String,
    pub nota: String,
}

fn contar_lineas(p: &Path) -> usize {
    fs::read(p).map(|b| String::from_utf8_lossy(&b).lines().count()).unwrap_or(0)
}

fn par_en_disco(raiz: &Path, par: &str, origen: &str) -> bool {
    if origen == "cargo" {
        raiz.join("taller-rust/taller-cargo/src/bin").join(format!("{par}.rs")).exists()
    } else {
        raiz.join("taller-rust").join(format!("{par}.rs")).exists()
    }
}

pub fn clasificar(raiz: &Path, rel: &str) -> Fila {
    let nombre = rel.rsplit('/').next().unwrap_or(rel);
    let tipo = if rel.ends_with(".sh") { "shell" } else { "python" }.to_string();
    let lineas = contar_lineas(&raiz.join(rel));
    let mut fila = Fila {
        herramienta: rel.to_string(),
        tipo,
        lineas,
        par_rust: String::new(),
        origen_par: String::new(),
        estado: String::new(),
        red: "no".to_string(),
        nota: String::new(),
    };
    if rel == "taller-rust/red-bindings/pruebas/demo.py" {
        fila.estado = "Demo de bindings".into();
        fila.nota = "prueba de interoperabilidad, no herramienta".into();
        return fila;
    }
    if nombre == "__init__.py" {
        fila.estado = "INFRA".into();
        return fila;
    }
    if nombre.starts_with("test_") || nombre == "pruebas.py" {
        fila.estado = "SUITE (oraculo Python)".into();
        fila.nota = "no es herramienta migrable".into();
        return fila;
    }
    if let Some((_, par, origen, red)) = PARES.iter().find(|(r, _, _, _)| *r == rel) {
        fila.par_rust = par.to_string();
        fila.origen_par = origen.to_string();
        fila.red = if *red { "SI" } else { "no" }.to_string();
        if par_en_disco(raiz, par, origen) {
            fila.estado = "CON PAR".into();
            if rel == "bin/compuerta-canal-y-mision.py" {
                fila.nota = "PARCIAL: verificar alcance (canal y mision vs solo canal)".into();
            } else if rel == "armeria/herramientas/ojo.py" {
                fila.nota = "par ojo.rs pendiente de cotejo de alcance (copia en armeria/)".into();
            } else if rel.starts_with("lib/") {
                fila.nota = "motor de medir_pieza (medicion equivalente; CLI distinta)".into();
            }
        } else {
            fila.estado = if RED_CARGO.contains(&rel) { "SIN PAR · taller-cargo" } else { "SIN PAR" }.into();
            fila.nota = format!("par declarado ({par}) pero ausente en disco");
        }
        return fila;
    }
    if rel.starts_with("proyectos/") {
        fila.estado = "COPIA DE PROYECTO".into();
        return fila;
    }
    if RED_CARGO.contains(&rel) {
        fila.estado = "SIN PAR · taller-cargo".into();
        fila.red = "SI".into();
        fila.nota = "red/API: destino cargo".into();
        return fila;
    }
    if rel.ends_with(".sh") {
        fila.estado = "ENVOLTURA/ENTORNO".into();
        fila.nota = "shell de arranque; no migrable por diseno".into();
        return fila;
    }
    fila.estado = "SIN PAR".into();
    fila
}

fn recorrer(dir: &Path, raiz: &Path, out: &mut Vec<Fila>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entradas: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entradas.sort();
    for p in entradas {
        let nombre = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if nombre == "__pycache__" || nombre == ".git" {
            continue;
        }
        if p.is_dir() {
            recorrer(&p, raiz, out);
        } else if p.extension().map(|e| e == "py" || e == "sh").unwrap_or(false)
            || p.file_name().map(|n| n == "medir-pieza").unwrap_or(false)
        {
            let rel = p.strip_prefix(raiz).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            out.push(clasificar(raiz, &rel));
        }
    }
}

pub fn generar(raiz: &Path) -> Vec<Fila> {
    let mut out = Vec::new();
    for r in RAICES {
        let d = raiz.join(r);
        if d.is_dir() {
            recorrer(&d, raiz, &mut out);
        }
    }
    let demo = raiz.join("taller-rust/red-bindings/pruebas/demo.py");
    if demo.exists() {
        out.push(clasificar(raiz, "taller-rust/red-bindings/pruebas/demo.py"));
    }
    out.sort_by(|a, b| a.herramienta.cmp(&b.herramienta));
    out.dedup_by(|a, b| a.herramienta == b.herramienta);
    out
}

fn csv_campo(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn a_csv(filas: &[Fila]) -> String {
    let mut s = String::from("herramienta,tipo,lineas,par_rust,origen_par,estado,red,nota\n");
    for f in filas {
        s.push_str(&[
            csv_campo(&f.herramienta),
            csv_campo(&f.tipo),
            f.lineas.to_string(),
            csv_campo(&f.par_rust),
            csv_campo(&f.origen_par),
            csv_campo(&f.estado),
            csv_campo(&f.red),
            csv_campo(&f.nota),
        ].join(","));
        s.push('\n');
    }
    s
}

pub fn a_md(filas: &[Fila], fecha: &str) -> String {
    let mut out = format!(
        "# INVENTARIO DE HERRAMIENTAS · {fecha} (generado por generar_inventario_set.rs)\n\n\
         Generado por script sobre el repo (no editar a mano: se regenera).\n\
         CSV completo: `taller-informes/inventario-herramientas-2026-12-24.csv`.\n\n\
         ## Resumen\n\n| Estado | Piezas |\n|---|---:|\n"
    );
    let mut orden: Vec<&str> = Vec::new();
    for f in filas {
        if !orden.contains(&f.estado.as_str()) {
            orden.push(f.estado.as_str());
        }
    }
    orden.sort_by_key(|e| {
        let n = filas.iter().filter(|f| f.estado == *e).count();
        std::cmp::Reverse(n)
    });
    for e in &orden {
        let n = filas.iter().filter(|f| f.estado == *e).count();
        out.push_str(&format!("| {e} | {n} |\n"));
    }
    for e in &orden {
        out.push_str(&format!("\n## {e}\n\n| herramienta | lineas | par_rust | origen_par | red | nota |\n|---|---|---|---|---|---|\n"));
        for f in filas.iter().filter(|f| f.estado == *e) {
            out.push_str(&format!("| {} | {} | {} | {} | {} | {} |\n",
                f.herramienta, f.lineas, f.par_rust, f.origen_par, f.red, f.nota));
        }
    }
    out
}

fn fecha_hoy() -> String {
    Command::new("date").arg("+%F").output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn autoprueba() -> ExitCode {
    let mut fallos = 0;
    let check = |nombre: &str, bien: bool, fallos: &mut i32| {
        println!("  {} {nombre}", if bien { "ok" } else { "FALLO" });
        if !bien { *fallos += 1; }
    };
    let base = std::env::temp_dir().join(format!("inv-set-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let mk = |rel: &str, contenido: &str| {
        let p = base.join(rel);
        if let Some(par) = p.parent() { let _ = fs::create_dir_all(par); }
        let _ = fs::write(&p, contenido);
    };
    mk("bin/medir-pieza", "x\n");
    mk("taller-rust/medir_pieza.rs", "fn main(){}\n");
    mk("lib/medicion.py", "x = 1\n");
    mk("kit/entorno.py", "x = 1\n");
    mk("equipo/habilidades/test_guard.py", "x = 1\n");
    mk("equipo/habilidades/espejar.py", "x = 1\n");
    mk("taller-herramientas/doctor.py", "x = 1\n"); // par declarado pero ausente en disco
    mk("proyectos/kisara/comparar.py", "x = 1\n");
    mk("taller-rust/taller-cargo/src/bin/comparar.rs", "fn main(){}\n");
    mk("espacio-trabajo/espejos/espejo.py", "x = 1\n");
    mk("bin/pruebas-descubiertas.py", "x = 1\n");
    mk("taller-rust/pruebas_descubiertas.rs", "fn main(){}\n");
    let filas = generar(&base);
    let estado = |rel: &str| filas.iter().find(|f| f.herramienta == rel).map(|f| f.estado.clone()).unwrap_or_default();
    check("medir-pieza CON PAR", estado("bin/medir-pieza") == "CON PAR", &mut fallos);
    check("lib/medicion CON PAR via medir_pieza", estado("lib/medicion.py") == "CON PAR", &mut fallos);
    check("kit/entorno SIN PAR", estado("kit/entorno.py") == "SIN PAR", &mut fallos);
    check("test_guard SUITE", estado("equipo/habilidades/test_guard.py") == "SUITE (oraculo Python)", &mut fallos);
    check("espejar SIN PAR (par declarado ausente en fixture)", estado("equipo/habilidades/espejar.py") == "SIN PAR", &mut fallos);
    check("kisara/comparar CON PAR cargo", estado("proyectos/kisara/comparar.py") == "CON PAR", &mut fallos);
    check("espejo SIN PAR (par declarado ausente en fixture)", estado("espacio-trabajo/espejos/espejo.py") == "SIN PAR", &mut fallos);
    // Control negativo: doctor sin .rs en disco no puede salir CON PAR.
    check("control negativo: par ausente cae a SIN PAR", estado("taller-herramientas/doctor.py") == "SIN PAR", &mut fallos);
    let csv = a_csv(&filas);
    check("CSV con cabecera y filas", csv.starts_with("herramienta,tipo,") && csv.lines().count() == filas.len() + 1, &mut fallos);
    let _ = fs::remove_dir_all(&base);
    println!("  autoprueba generar_inventario_set: 9 comprobaciones, {fallos} fallos");
    ExitCode::from(if fallos == 0 { 0 } else { 1 })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--autoprueba") {
        return autoprueba();
    }
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
    let mut raiz = exe_dir.parent().and_then(|p| p.parent()).map(Path::to_path_buf).unwrap_or_default();
    let mut csv_path: Option<PathBuf> = None;
    let mut md_path: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--raiz" if i + 1 < args.len() => { raiz = PathBuf::from(&args[i + 1]); i += 2; }
            "--csv" if i + 1 < args.len() => { csv_path = Some(PathBuf::from(&args[i + 1])); i += 2; }
            "--md" if i + 1 < args.len() => { md_path = Some(PathBuf::from(&args[i + 1])); i += 2; }
            _ => { eprintln!("uso: generar_inventario_set [--raiz R] [--csv RUTA] [--md RUTA] | --autoprueba"); return ExitCode::from(2); }
        }
    }
    let csv_path = csv_path.unwrap_or_else(|| raiz.join("taller-informes/inventario-herramientas-2026-12-24.csv"));
    let md_path = md_path.unwrap_or_else(|| raiz.join("docs/INVENTARIO-HERRAMIENTAS-2026-12-24.md"));
    let filas = generar(&raiz);
    if let Some(par) = csv_path.parent() { let _ = fs::create_dir_all(par); }
    if fs::write(&csv_path, a_csv(&filas)).is_err() { return ExitCode::from(1); }
    if fs::write(&md_path, a_md(&filas, &fecha_hoy())).is_err() { return ExitCode::from(1); }
    let con_par = filas.iter().filter(|f| f.estado == "CON PAR").count();
    println!("inventario: {} filas · {con_par} CON PAR · csv={} · md={}", filas.len(), csv_path.display(), md_path.display());
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn el_csv_escapa_comas() {
        assert_eq!(csv_campo("a,b"), "\"a,b\"");
    }
    #[test]
    fn la_clasificacion_existe_en_codigo() {
        assert!(!PARES.is_empty() && RAICES.contains(&"espacio-trabajo"));
    }
}

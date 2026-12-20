//! diff.rs · diferencia unificada entre dos ficheros de texto, sin dependencias.
//!
//! Qué hace : calcula la subsecuencia común más larga por líneas (programación dinámica)
//!            y escribe la salida unificada (`---`, `+++`, `@@ -l,c +l,c @@`, líneas con
//!            espacio, `-` y `+`), con el contexto configurable.
//! Qué no hace: no aplica parches ni compara binarios; con ficheros enormes se niega
//!            (la tabla sería demasiado grande) en vez de morir sin avisar.
//! Uso: diff A B [--contexto N]

mod comun;

use std::process::ExitCode;

/// Operaciones: (' ' igual · '-' solo en A · '+' solo en B) con su texto.
pub fn edita(a: &[&str], b: &[&str]) -> Result<Vec<(char, String)>, String> {
    let (n, m) = (a.len(), b.len());
    if n.saturating_mul(m) > 25_000_000 {
        return Err(format!("demasiado grande para comparar: {n}×{m} líneas"));
    }
    let mut dp = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a[i] == b[j] { dp[i + 1][j + 1] + 1 } else { dp[i + 1][j].max(dp[i][j + 1]) };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut ops = Vec::new();
    while i < n && j < m {
        if a[i] == b[j] {
            ops.push((' ', a[i].to_string()));
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            ops.push(('-', a[i].to_string()));
            i += 1;
        } else {
            ops.push(('+', b[j].to_string()));
            j += 1;
        }
    }
    while i < n {
        ops.push(('-', a[i].to_string()));
        i += 1;
    }
    while j < m {
        ops.push(('+', b[j].to_string()));
        j += 1;
    }
    Ok(ops)
}

/// Salida unificada con `contexto` líneas alrededor de cada cambio.
pub fn unificado(a: &[&str], b: &[&str], contexto: usize, nombre_a: &str, nombre_b: &str) -> Result<String, String> {
    let ops = edita(a, b)?;
    let cambios: Vec<usize> = ops.iter().enumerate().filter(|(_, (c, _))| *c != ' ').map(|(i, _)| i).collect();
    if cambios.is_empty() {
        return Ok(String::new());
    }
    // número de línea (1-based) de A y B antes de cada operación
    let mut linea_a = vec![0usize; ops.len() + 1];
    let mut linea_b = vec![0usize; ops.len() + 1];
    for (k, (c, _)) in ops.iter().enumerate() {
        linea_a[k + 1] = linea_a[k] + if *c != '+' { 1 } else { 0 };
        linea_b[k + 1] = linea_b[k] + if *c != '-' { 1 } else { 0 };
    }
    // agrupar cambios cercanos en un mismo bloque
    let mut grupos: Vec<(usize, usize)> = Vec::new();
    let mut ini = cambios[0];
    let mut fin = cambios[0];
    for k in &cambios[1..] {
        if *k - fin <= 2 * contexto + 1 {
            fin = *k;
        } else {
            grupos.push((ini, fin));
            ini = *k;
            fin = *k;
        }
    }
    grupos.push((ini, fin));

    let mut out = format!("--- {nombre_a}\n+++ {nombre_b}\n");
    for (ini, fin) in grupos {
        let desde = ini.saturating_sub(contexto);
        let hasta = (fin + contexto + 1).min(ops.len());
        let ca = linea_a[hasta] - linea_a[desde];
        let cb = linea_b[hasta] - linea_b[desde];
        let inicio_a = if ca == 0 { linea_a[desde] } else { linea_a[desde] + 1 };
        let inicio_b = if cb == 0 { linea_b[desde] } else { linea_b[desde] + 1 };
        out.push_str(&format!("@@ -{inicio_a},{ca} +{inicio_b},{cb} @@\n"));
        for (c, texto) in &ops[desde..hasta] {
            out.push(*c);
            out.push_str(texto);
            out.push('\n');
        }
    }
    Ok(out)
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut rutas: Vec<String> = Vec::new();
    let mut contexto = 3usize;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--contexto" | "-U" => contexto = argv.next().and_then(|v| v.parse().ok()).unwrap_or(3),
            otro => rutas.push(otro.to_string()),
        }
    }
    if rutas.len() != 2 {
        println!("uso: diff A B [--contexto N]");
        return ExitCode::from(2);
    }
    let leer = |r: &str| -> Result<String, ExitCode> {
        std::fs::read_to_string(r).map_err(|e| {
            eprintln!("no se pudo leer {r}: {e}");
            ExitCode::from(2)
        })
    };
    let (ta, tb) = match (leer(&rutas[0]), leer(&rutas[1])) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(c), _) | (_, Err(c)) => return c,
    };
    let a: Vec<&str> = ta.lines().collect();
    let b: Vec<&str> = tb.lines().collect();
    match unificado(&a, &b, contexto, &rutas[0], &rutas[1]) {
        Ok(s) => {
            print!("{s}");
            ExitCode::from(if s.is_empty() { 0 } else { 1 })
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(a: &str, b: &str) -> String {
        unificado(&a.lines().collect::<Vec<_>>(), &b.lines().collect::<Vec<_>>(), 3, "a", "b").unwrap()
    }

    #[test]
    fn lo_identico_no_tiene_diff() {
        assert_eq!(u("uno\ndos\ntres\n", "uno\ndos\ntres\n"), "");
    }

    #[test]
    fn una_linea_cambiada() {
        let d = u("uno\ndos\ntres\n", "uno\nDOS\ntres\n");
        assert!(d.contains("-dos"), "{d}");
        assert!(d.contains("+DOS"), "{d}");
        assert!(d.contains("@@ -1,3 +1,3 @@"), "{d}");
    }

    #[test]
    fn una_linea_anadida() {
        let d = u("uno\ntres\n", "uno\ndos\ntres\n");
        assert!(d.contains("+dos"), "{d}");
        // ninguna línea borrada (la cabecera «--- a» no cuenta)
        assert_eq!(d.lines().filter(|l| l.starts_with('-') && !l.starts_with("---")).count(), 0, "{d}");
    }

    #[test]
    fn una_linea_borrada() {
        let d = u("uno\ndos\ntres\n", "uno\ntres\n");
        assert!(d.contains("-dos"), "{d}");
        assert!(!d.contains("+dos"), "{d}");
    }

    #[test]
    fn dos_cambios_lejanos_son_dos_bloques() {
        let a = (1..=30).map(|i| format!("linea {i}")).collect::<Vec<_>>().join("\n");
        let mut b = a.clone();
        b = b.replace("linea 2\n", "linea 2 cambiada\n").replace("linea 29\n", "linea 29 cambiada\n");
        let d = u(&(a + "\n"), &(b + "\n"));
        assert_eq!(d.matches("@@").count(), 4, "dos bloques → dos cabeceras @@…@@: {d}");
    }

    #[test]
    fn el_contexto_es_configurable() {
        let a = (1..=10).map(|i| format!("l{i}")).collect::<Vec<_>>().join("\n") + "\n";
        let mut b = a.clone();
        b = b.replace("l5\n", "l5 cambiada\n");
        let av: Vec<&str> = a.lines().collect();
        let bv: Vec<&str> = b.lines().collect();
        let con1 = unificado(&av, &bv, 1, "a", "b").unwrap();
        let con3 = unificado(&av, &bv, 3, "a", "b").unwrap();
        assert!(con3.lines().count() > con1.lines().count());
    }


}

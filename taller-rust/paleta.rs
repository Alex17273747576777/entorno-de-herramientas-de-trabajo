//! paleta.rs · paleta de colores ampliada, personalizable y con contraste medido.
//!
//! Qué hace : parte de colores semilla (por JSON o por defecto), genera una escala de
//!            tonos por color, deriva los tokens del tema (claro y oscuro), elige el
//!            color de texto encima de cada acento y comprueba el contraste WCAG de los
//!            pares que importan (AA exige 4,5:1; AA grande, 3:1; AAA, 7:1).
//! Qué no hace: no pinta nada ni inventa un diseño; mide y declara lo que no alcanza.
//! Uso: paleta [COLORES.json] [--json] [--escala N]

mod comun;

use comun::Json;
use std::process::ExitCode;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const NEGRO: Color = Color { r: 0, g: 0, b: 0 };
    pub const BLANCO: Color = Color { r: 255, g: 255, b: 255 };

    pub fn hex(s: &str) -> Option<Color> {
        let h = s.trim().trim_start_matches('#');
        let dig = |i: usize| u8::from_str_radix(&h[i..i + 1], 16).ok();
        let par = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
        match h.len() {
            3 => Some(Color { r: dig(0)? * 17, g: dig(1)? * 17, b: dig(2)? * 17 }),
            6 | 8 => Some(Color { r: par(0)?, g: par(2)?, b: par(4)? }),
            _ => None,
        }
    }

    pub fn a_hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Luminancia relativa WCAG 2.x.
    pub fn luminancia(&self) -> f64 {
        let canal = |v: u8| {
            let v = v as f64 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * canal(self.r) + 0.7152 * canal(self.g) + 0.0722 * canal(self.b)
    }

    /// Mezcla lineal: t=0 deja self, t=1 devuelve otro.
    pub fn mezcla(&self, otro: Color, t: f64) -> Color {
        let m = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t).round().clamp(0.0, 255.0) as u8;
        Color { r: m(self.r, otro.r), g: m(self.g, otro.g), b: m(self.b, otro.b) }
    }

    pub fn aclarar(&self, t: f64) -> Color {
        self.mezcla(Self::BLANCO, t)
    }

    pub fn oscurecer(&self, t: f64) -> Color {
        self.mezcla(Self::NEGRO, t)
    }

    /// Texto legible encima de este color (blanco o negro, el que más contraste da).
    pub fn texto_encima(&self) -> Color {
        if contraste(self, &Self::BLANCO) >= contraste(self, &Self::NEGRO) {
            Self::BLANCO
        } else {
            Self::NEGRO
        }
    }

    pub fn a_hsl(&self) -> (f64, f64, f64) {
        let (r, g, b) = (self.r as f64 / 255.0, self.g as f64 / 255.0, self.b as f64 / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        if (max - min).abs() < f64::EPSILON {
            return (0.0, 0.0, l);
        }
        let d = max - min;
        let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
        let h = if max == r {
            ((g - b) / d + if g < b { 6.0 } else { 0.0 }) / 6.0
        } else if max == g {
            ((b - r) / d + 2.0) / 6.0
        } else {
            ((r - g) / d + 4.0) / 6.0
        };
        (h, s, l)
    }

    pub fn de_hsl(h: f64, s: f64, l: f64) -> Color {
        let canal = |p: f64, q: f64, mut t: f64| {
            if t < 0.0 { t += 1.0 }
            if t > 1.0 { t -= 1.0 }
            if t < 1.0 / 6.0 {
                p + (q - p) * 6.0 * t
            } else if t < 0.5 {
                q
            } else if t < 2.0 / 3.0 {
                p + (q - p) * (2.0 / 3.0 - t) * 6.0
            } else {
                p
            }
        };
        let (r, g, b) = if s == 0.0 {
            (l, l, l)
        } else {
            let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
            let p = 2.0 * l - q;
            (canal(p, q, h + 1.0 / 3.0), canal(p, q, h), canal(p, q, h - 1.0 / 3.0))
        };
        let a255 = |v: f64| (v * 255.0).round().clamp(0.0, 255.0) as u8;
        Color { r: a255(r), g: a255(g), b: a255(b) }
    }
}

/// Contraste WCAG entre dos colores (1:1 a 21:1).
pub fn contraste(a: &Color, b: &Color) -> f64 {
    let (la, lb) = (a.luminancia(), b.luminancia());
    let (mayor, menor) = if la >= lb { (la, lb) } else { (lb, la) };
    (mayor + 0.05) / (menor + 0.05)
}

pub fn nivel(razon: f64) -> &'static str {
    if razon >= 7.0 { "AAA" } else if razon >= 4.5 { "AA" } else if razon >= 3.0 { "AA grande" } else { "insuficiente" }
}

/// Escala de tonos de un color base, de claro a oscuro, conservando tono y saturación.
pub fn escala(base: Color, n: usize) -> Vec<(String, Color)> {
    let (h, s, _) = base.a_hsl();
    let claridades = [0.95, 0.90, 0.80, 0.70, 0.60, 0.50, 0.42, 0.34, 0.26, 0.18, 0.12];
    let s = s.min(0.85);
    (0..n.min(claridades.len()))
        .map(|i| (format!("tono-{}", (i + 1) * 100), Color::de_hsl(h, s, claridades[i])))
        .collect()
}

/// Tokens del tema a partir de semillas (las que falten usan el valor por defecto).
#[derive(Debug, Clone)]
pub struct Semillas {
    pub fondo: Color,
    pub superficie: Color,
    pub texto: Color,
    pub primario: Color,
    pub acento: Color,
    pub exito: Color,
    pub aviso: Color,
    pub peligro: Color,
}

impl Default for Semillas {
    fn default() -> Self {
        Semillas {
            fondo: Color::hex("#0F172A").unwrap(),
            superficie: Color::hex("#1E293B").unwrap(),
            texto: Color::hex("#F8FAFC").unwrap(),
            primario: Color::hex("#3B82F6").unwrap(),
            acento: Color::hex("#A855F7").unwrap(),
            exito: Color::hex("#22C55E").unwrap(),
            aviso: Color::hex("#F59E0B").unwrap(),
            peligro: Color::hex("#EF4444").unwrap(),
        }
    }
}

impl Semillas {
    pub fn de_json(v: &Json) -> Semillas {
        let mut s = Semillas::default();
        let mut pon = |clave: &str, dest: &mut Color| {
            if let Some(c) = v.get(clave).and_then(Json::as_str).and_then(Color::hex) {
                *dest = c;
            }
        };
        pon("fondo", &mut s.fondo);
        pon("superficie", &mut s.superficie);
        pon("texto", &mut s.texto);
        pon("primario", &mut s.primario);
        pon("acento", &mut s.acento);
        pon("exito", &mut s.exito);
        pon("aviso", &mut s.aviso);
        pon("peligro", &mut s.peligro);
        s
    }
}

/// Token generado y su pareja de contraste cuando la tiene.
pub struct Token {
    pub nombre: String,
    pub color: Color,
    pub con: Option<(&'static str, Color)>,
}

pub fn tema(s: &Semillas) -> Vec<Token> {
    let t = |nombre: &str, color: Color, con: Option<(&'static str, Color)>| Token { nombre: nombre.into(), color, con };
    let texto_suave = s.texto.mezcla(s.fondo, 0.35);
    let borde = s.fondo.mezcla(s.texto, 0.22);
    vec![
        t("fondo", s.fondo, None),
        t("superficie", s.superficie, None),
        t("superficie_alta", s.superficie.aclarar(0.06), None),
        t("borde", borde, None),
        t("texto", s.texto, Some(("fondo", s.fondo))),
        t("texto_suave", texto_suave, Some(("fondo", s.fondo))),
        t("texto_sobre_superficie", s.texto, Some(("superficie", s.superficie))),
        t("primario", s.primario, Some(("fondo", s.fondo))),
        t("sobre_primario", s.primario.texto_encima(), Some(("primario", s.primario))),
        t("primario_hover", s.primario.mezcla(s.primario.texto_encima(), 0.15), None),
        t("acento", s.acento, None),
        t("sobre_acento", s.acento.texto_encima(), Some(("acento", s.acento))),
        t("exito", s.exito, Some(("fondo", s.fondo))),
        t("aviso", s.aviso, Some(("fondo", s.fondo))),
        t("peligro", s.peligro, Some(("fondo", s.fondo))),
    ]
}

fn main() -> ExitCode {
    let mut argv = std::env::args().skip(1);
    let mut entrada: Option<String> = None;
    let mut como_json = false;
    let mut n_escala = 10usize;
    while let Some(a) = argv.next() {
        match a.as_str() {
            "--json" => como_json = true,
            "--escala" => n_escala = argv.next().and_then(|v| v.parse().ok()).unwrap_or(10),
            otra => entrada = Some(otra.to_string()),
        }
    }
    let semillas = match entrada {
        None => Semillas::default(),
        Some(ruta) => match std::fs::read_to_string(&ruta).ok().and_then(|t| Json::parse(&t)) {
            Some(v) => Semillas::de_json(&v),
            None => {
                println!("no se pudo leer la configuración: {ruta}");
                return ExitCode::from(2);
            }
        },
    };
    let tokens = tema(&semillas);
    println!("  {:26} {:9} contraste", "token", "color");
    let mut fallos = 0;
    for tok in &tokens {
        let extra = match tok.con {
            Some((otro_nombre, otro)) => {
                let c = contraste(&tok.color, &otro);
                let n = nivel(c);
                if c < 4.5 {
                    fallos += 1;
                }
                format!("{c:5.2}:1 {n:11} con {otro_nombre}")
            }
            None => String::new(),
        };
        println!("  {:26} {:9} {extra}", tok.nombre, tok.color.a_hex());
    }
    println!("\n  escala del primario ({} tonos):", n_escala);
    for (nombre, c) in escala(semillas.primario, n_escala) {
        print!("  {nombre} {}  ", c.a_hex());
    }
    println!();
    if fallos > 0 {
        println!("  AVISO: {fallos} par(es) por debajo de AA (4,5:1)");
    }
    if como_json {
        let doc = Json::obj(vec![
            (
                "tokens",
                Json::Obj(tokens.iter().map(|t| (t.nombre.clone(), Json::str(t.color.a_hex()))).collect()),
            ),
            (
                "escala",
                Json::Obj(escala(semillas.primario, n_escala).into_iter().map(|(n, c)| (n, Json::str(c.a_hex()))).collect()),
            ),
            (
                "contrastes",
                Json::Obj(
                    tokens
                        .iter()
                        .filter_map(|t| t.con.map(|(otro, c)| (format!("{} sobre {otro}", t.nombre), Json::Num(format!("{:.2}", contraste(&t.color, &c))))))
                        .collect(),
                ),
            ),
        ]);
        let ruta = "paleta-informe.json";
        let _ = std::fs::write(ruta, doc.to_pretty());
        println!("  JSON: {ruta}");
    }
    ExitCode::from(if fallos > 0 { 1 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_hex_se_lee_en_sus_formatos() {
        assert_eq!(Color::hex("#fff"), Some(Color::BLANCO));
        assert_eq!(Color::hex("102030"), Some(Color { r: 16, g: 32, b: 48 }));
        assert_eq!(Color::hex("#10203044"), Some(Color { r: 16, g: 32, b: 48 }));
        assert_eq!(Color::hex("#12"), None);
        assert_eq!(Color::hex("#gggggg"), None);
    }

    #[test]
    fn el_contraste_va_de_1_a_21() {
        let c = contraste(&Color::NEGRO, &Color::BLANCO);
        assert!((c - 21.0).abs() < 0.01, "{c}");
        assert!((contraste(&Color::BLANCO, &Color::NEGRO) - c).abs() < 1e-9);
        assert!((contraste(&Color::BLANCO, &Color::BLANCO) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn el_texto_encima_elige_el_que_mas_contrasta() {
        assert_eq!(Color::NEGRO.texto_encima(), Color::BLANCO);
        assert_eq!(Color::BLANCO.texto_encima(), Color::NEGRO);
        let azul = Color::hex("#3B82F6").unwrap();
        // medido: negro 5,6:1 · blanco 3,7:1 sobre este azul
        assert_eq!(azul.texto_encima(), Color::NEGRO);
    }

    #[test]
    fn los_niveles_wcag_se_clasifican() {
        assert_eq!(nivel(7.5), "AAA");
        assert_eq!(nivel(4.5), "AA");
        assert_eq!(nivel(3.0), "AA grande");
        assert_eq!(nivel(2.9), "insuficiente");
    }

    #[test]
    fn la_escala_es_coherente() {
        let base = Color::hex("#3B82F6").unwrap();
        let e = escala(base, 10);
        assert_eq!(e.len(), 10);
        // de claro a oscuro: la luminancia no crece
        for par in e.windows(2) {
            assert!(par[0].1.luminancia() >= par[1].1.luminancia(), "{:?}", par);
        }
        // el tono se conserva (misma familia azul: b >= r)
        assert!(e.iter().all(|(_, c)| c.b >= c.r));
    }

    #[test]
    fn el_tema_tiene_los_tokens_clave_y_contrastes_medibles() {
        let s = Semillas::default();
        let t = tema(&s);
        for clave in ["fondo", "texto", "primario", "sobre_primario", "acento", "sobre_acento"] {
            assert!(t.iter().any(|x| x.nombre == clave), "falta {clave}");
        }
        let texto = t.iter().find(|x| x.nombre == "texto").unwrap();
        assert_eq!(texto.con.unwrap().0, "fondo");
        assert!(contraste(&texto.color, &s.fondo) >= 4.5, "el texto debe ser legible sobre el fondo");
    }

    #[test]
    fn las_semillas_se_personalizan_por_json() {
        let v = Json::parse(r##"{"fondo": "#FFFFFF", "primario": "#000000"}"##).unwrap();
        let s = Semillas::de_json(&v);
        assert_eq!(s.fondo, Color::BLANCO);
        assert_eq!(s.primario, Color::NEGRO);
        // lo no indicado conserva su valor por defecto
        assert_eq!(s.texto, Semillas::default().texto);
    }
}

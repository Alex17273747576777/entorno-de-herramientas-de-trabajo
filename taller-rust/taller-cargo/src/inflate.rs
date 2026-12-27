//! inflate.rs · descompresión DEFLATE (RFC 1951) en std puro.
//!
//! Lo comparten la lectura de tar.gz de `entorno` (copia standalone allí) y el
//! lector de zip de `gh` (artefactos de Actions): bloques almacenados, fijos
//! y dinámicos. Sin red ni dependencias.

pub fn descomprimir(datos: &[u8]) -> Option<Vec<u8>> {
    inflate(datos)
}

struct Bits<'a> {
    datos: &'a [u8],
    pos: usize,
}

impl<'a> Bits<'a> {
    fn leer(&mut self, n: u32) -> Option<u32> {
        let mut v = 0u32;
        for i in 0..n {
            let byte = *self.datos.get(self.pos / 8)?;
            let bit = (byte >> (self.pos % 8)) & 1;
            v |= (bit as u32) << i;
            self.pos += 1;
        }
        Some(v)
    }
    fn alinear_byte(&mut self) {
        self.pos = (self.pos + 7) / 8 * 8;
    }
}

struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn construir(lengths: &[u8]) -> Option<Huffman> {
        let mut counts = [0u16; 16];
        for l in lengths {
            if *l > 15 {
                return None;
            }
            counts[*l as usize] += 1;
        }
        counts[0] = 0;
        let mut left: i32 = 1;
        for len in 1..16 {
            left <<= 1;
            left -= counts[len] as i32;
            if left < 0 {
                return None;
            }
        }
        let mut offs = [0u16; 16];
        for len in 1..16 {
            offs[len] = offs[len - 1] + counts[len - 1];
        }
        // offs[len] debe ser el inicio de los símbolos de esa longitud:
        // se recalcula bien abajo con un desplazamiento acumulado.
        let mut inicio = [0u16; 16];
        let mut acumulado: u16 = 0;
        for len in 1..16 {
            inicio[len] = acumulado;
            acumulado += counts[len];
        }
        let total = acumulado as usize;
        let mut symbols = vec![0u16; total];
        let mut copia_inicio = inicio;
        for (sym, l) in lengths.iter().enumerate() {
            if *l != 0 {
                symbols[copia_inicio[*l as usize] as usize] = sym as u16;
                copia_inicio[*l as usize] += 1;
            }
        }
        let _ = offs;
        Some(Huffman { counts, symbols })
    }
    fn decodificar(&self, bits: &mut Bits) -> Option<u16> {
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..16 {
            code |= bits.leer(1)? as i32;
            let count = self.counts[len] as i32;
            if code - first < count {
                return self.symbols.get((index + (code - first)) as usize).copied();
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

const LONG_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LONG_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

fn bloque_inflate(bits: &mut Bits, out: &mut Vec<u8>, lit: &Huffman, dist: &Huffman) -> Option<()> {
    loop {
        let sym = lit.decodificar(bits)?;
        match sym {
            256 => return Some(()),
            0..=255 => out.push(sym as u8),
            257..=285 => {
                let i = (sym - 257) as usize;
                if i >= LONG_BASE.len() {
                    // 285 es el código 258 sin bits extra: LONG_BASE[28]=258 ya vale.
                    return None;
                }
                let len = LONG_BASE[i] as usize + bits.leer(LONG_EXTRA[i])? as usize;
                let dsym = dist.decodificar(bits)? as usize;
                if dsym >= DIST_BASE.len() {
                    return None;
                }
                let distancia = DIST_BASE[dsym] as usize + bits.leer(DIST_EXTRA[dsym])? as usize;
                if distancia == 0 || distancia > out.len() {
                    return None;
                }
                let inicio = out.len() - distancia;
                for k in 0..len {
                    let b = out[inicio + k];
                    out.push(b);
                }
            }
            _ => return None,
        }
    }
}

fn inflate(datos: &[u8]) -> Option<Vec<u8>> {
    let mut bits = Bits { datos, pos: 0 };
    let mut out: Vec<u8> = Vec::new();
    loop {
        let ultimo = bits.leer(1)?;
        let tipo = bits.leer(2)?;
        match tipo {
            0 => {
                bits.alinear_byte();
                let inicio = bits.pos / 8;
                if inicio + 4 > datos.len() {
                    return None;
                }
                let len = u16::from_le_bytes([datos[inicio], datos[inicio + 1]]) as usize;
                let nlen = u16::from_le_bytes([datos[inicio + 2], datos[inicio + 3]]) as usize;
                if len != (!nlen & 0xffff) {
                    return None;
                }
                let desde = inicio + 4;
                if desde + len > datos.len() {
                    return None;
                }
                out.extend_from_slice(&datos[desde..desde + len]);
                bits.pos = (desde + len) * 8;
            }
            1 => {
                let mut litlen = [0u8; 288];
                for (i, l) in litlen.iter_mut().enumerate() {
                    *l = match i {
                        0..=143 => 8,
                        144..=255 => 9,
                        256..=279 => 7,
                        _ => 8,
                    };
                }
                let distlen = [5u8; 32];
                let lit = Huffman::construir(&litlen)?;
                let dist = Huffman::construir(&distlen)?;
                bloque_inflate(&mut bits, &mut out, &lit, &dist)?;
            }
            2 => {
                let hlit = bits.leer(5)? as usize + 257;
                let hdist = bits.leer(5)? as usize + 1;
                let hclen = bits.leer(4)? as usize + 4;
                if hlit > 286 || hdist > 32 || hlit + hdist > 320 {
                    return None;
                }
                let orden = [16usize, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
                let mut longitudes_codigo = [0u8; 19];
                for i in 0..hclen {
                    longitudes_codigo[orden[i]] = bits.leer(3)? as u8;
                }
                let codigo = Huffman::construir(&longitudes_codigo)?;
                let total = hlit + hdist;
                let mut longitudes = vec![0u8; total];
                let mut i = 0;
                while i < total {
                    let sym = codigo.decodificar(&mut bits)?;
                    match sym {
                        0..=15 => {
                            longitudes[i] = sym as u8;
                            i += 1;
                        }
                        16 => {
                            if i == 0 {
                                return None;
                            }
                            let previo = longitudes[i - 1];
                            let repetir = 3 + bits.leer(2)? as usize;
                            for _ in 0..repetir {
                                if i >= total {
                                    return None;
                                }
                                longitudes[i] = previo;
                                i += 1;
                            }
                        }
                        17 => {
                            let repetir = 3 + bits.leer(3)? as usize;
                            for _ in 0..repetir {
                                if i >= total {
                                    return None;
                                }
                                longitudes[i] = 0;
                                i += 1;
                            }
                        }
                        18 => {
                            let repetir = 11 + bits.leer(7)? as usize;
                            for _ in 0..repetir {
                                if i >= total {
                                    return None;
                                }
                                longitudes[i] = 0;
                                i += 1;
                            }
                        }
                        _ => return None,
                    }
                }
                let lit = Huffman::construir(&longitudes[..hlit])?;
                let dist = Huffman::construir(&longitudes[hlit..])?;
                bloque_inflate(&mut bits, &mut out, &lit, &dist)?;
            }
            _ => return None,
        }
        if ultimo == 1 {
            break;
        }
    }
    Some(out)
}


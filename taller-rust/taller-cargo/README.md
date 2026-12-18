# taller-cargo · herramientas Rust que necesitan crates externos

Proyecto Cargo aislado del taller para las herramientas que **no** caben en la biblioteca estándar.
La lógica común vive en `src/lib.rs` y cada binario la importa como `taller_cargo::…`.

## Arquitectura

```
taller-cargo/
├── src/lib.rs          API compartida: Api, ApiRemota, FalloApi, ClienteApi, token()
│   └── comun           #[path] a ../../comun.rs · ÚNICA inclusión del taller
├── src/bin/            6 herramientas (abajo), cada una con sus pruebas
├── Cargo.toml          versión 0.2.0 · dependencias exactas
├── Cargo.lock          build reproducible (--locked)
└── CHANGELOG.md        cambios por versión semántica
```

`comun` se declara una sola vez, en la biblioteca. Los binarios lo consumen con
`use taller_cargo::comun;` (sin `#[path]` ni copias), y las suites de `comun` corren
únicamente en `lib.rs`.

## Dependencias fijadas (Cargo.toml + Cargo.lock)

| Crate | Versión exacta | Para qué |
|---|---|---|
| `chrono` | =0.4.46 | hora, fechas y formato |
| `chrono-tz` | =0.10.4 | base de zonas horarias (tzdata incluida) |
| `ureq` | =3.6.0 | cliente HTTP/HTTPS con rustls (síncrono, sin runtime async) |
| `regex` | =1.10.4 | rastreo de índices |

## Herramientas

| Binario | Qué hace |
|---|---|
| `hora_mundial` | hora local/UTC/8 zonas · deriva del reloj · `--json` `--comprobar` |
| `verificar_enlaces` | mide enlaces de fichas JSON: repos de GitHub y URLs (HEAD→GET) |
| `ojo_indices` | rastreo acotado y reanudable de índices (estado JSONL) |
| `empujar_por_api` | sube ficheros concretos con UN commit por la API de git + lectura de vuelta |
| `comparar` | compara carpeta local con el remoto (sha de blob), respeta `.gitignore`, sincroniza |
| `empujar_carpeta` | sube una carpeta por lotes + lectura de vuelta + poda protegida |

## Ejemplos

```bash
cargo build --locked
cargo test --locked

# hora del mundo y comprobación del reloj
cargo run --locked --bin hora_mundial -- --comprobar

# comparar una carpeta con su repo remoto (solo lectura)
cargo run --locked --bin comparar -- --repo OWNER/REPO --carpeta RUTA --detalle

# subir una carpeta a un destino del repo
cargo run --locked --bin empujar_carpeta -- --repo OWNER/REPO --carpeta RUTA --destino sub/dir --mensaje "cambio"
```

## Notas de migración

- El cliente de API se movió de cada binario a `lib.rs`; la API pública de cada
  herramienta no cambió.
- `comun` ya no se incluye en cada binario: se importa de la biblioteca. Si una
  herramienta necesita una utilidad nueva, se añade a `comun.rs`, no se copia.


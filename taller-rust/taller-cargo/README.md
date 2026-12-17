# taller-cargo · herramientas Rust que necesitan crates externos

Proyecto Cargo aislado del taller para las herramientas que **no** caben en la biblioteca estándar.
El núcleo (`../comun.rs`) se reutiliza tal cual, sin duplicarlo, vía `#[path = "../../../comun.rs"]`.

## Dependencias fijadas (Cargo.toml + Cargo.lock)

| Crate | Versión exacta | Para qué |
|---|---|---|
| `chrono` | =0.4.46 | hora, fechas y formato |
| `chrono-tz` | =0.10.4 | base de zonas horarias (tzdata incluida) |
| `ureq` | =3.6.0 | cliente HTTP/HTTPS con rustls (síncrono, sin runtime async) |

El `Cargo.lock` está commiteado: el build es reproducible con `cargo build --locked`.

## Herramientas

- `hora_mundial` (bin): hora local, UTC y 8 zonas del mundo; zona del sistema por
  `getprop persist.sys.timezone` o `$TZ`; contraste del reloj con la cabecera `Date` de
  Google y GitHub; `--json` y `--comprobar` (0 fiable · 1 deriva · 2 sin verificar).

## Pruebas

```bash
cargo test          # pruebas de hora_mundial + las de comun
cargo build --locked
```

## Por qué aquí y no en la raíz

Las herramientas de la raíz se compilan con `rustc` a pelo (sin dependencias). Meter crates
allí obligaría a convertir todo el taller en un workspace Cargo. Este subproyecto aísla las
dependencias externas: si un crate se rompe o cambia, solo afecta a esta carpeta.

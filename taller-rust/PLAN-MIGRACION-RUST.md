# Plan de migración del taller a Rust (2026-12-17)

**Estado:** fase 1 iniciada y medida. No es una migración terminada: es el plan con su primer entregable compilado y probado.

## Por qué Rust (lo que se puede afirmar y lo que no)

- Se puede afirmar: el binario es nativo (no hay intérprete en ejecución), sin recolector de basura, con comprobaciones de tipos y de préstamos en tiempo de compilación; el compilador ya está en el teléfono (`rustc 1.100.1`).
- Se puede afirmar: la primera herramienta Rust del taller (`contar_herramientas.rs`) compila con `rustc -O` en un binario de **573.800 bytes** y pasa sus **2 pruebas unitarias** (`rustc --test`).
- **No** se puede afirmar todavía que «Rust consume menos RAM» en nuestro caso: eso se mide con benchmarks (fase 4). La promesa de rendimiento es una hipótesis hasta medirse.

## Criterios de aceptación

1. Cada herramienta migrada tiene: misma salida que la de Python (para los mismos datos), pruebas unitarias, y una prueba de integración.
2. El binario se compila sin red (std-only) mientras `cargo` no esté disponible; con red se permite `cargo` y sus dependencias.
3. El informe comparativo (Rust vs Python) incluye: tiempo, memoria máxima (`/usr/bin/time -v` si existe; si no, `dumpsys meminfo`), y estabilidad en 3 ejecuciones.
4. Nada se borra de la versión Python hasta que la Rust pase las mismas pruebas con la misma salida.

## Fases, entregables y estado

| Fase | Qué | Entregable | Estado |
|---|---|---|---|
| 0 | Plan | este documento | hecho |
| 1 | Piloto: `contar_herramientas.rs` | compila, 2 pruebas, binario 574 KB | **hecho** |
| 2 | Texto: `clasificar_enlaces.rs` + `validar_publicacion.rs` | compilan, 16 pruebas, **~8,9×** (clasificador) y **~4,9×** (validador) más rápidos que Python | **hecho** |
| 3 | Red asíncrona: `red-async` (sockets, pool, carga) | compila, 2 pruebas, **10.000 peticiones · 0 errores · ~3.016 pet/s** | **hecho** (bindings pendientes) |
| 4 | Benchmarks Rust vs Python | informe con tiempo, memoria y estabilidad | **en curso** (ver abajo) |
| 5 | Integración: `retomar.sh` y el portero usan los binarios Rust | scripts actualizados | pendiente |

## Benchmark medido (2026-12-17)

Corpus: todas las publicaciones concatenadas, **2.211.600 bytes**. Mismo fichero, misma salida.

| Pasada | Rust (`rustc -O`) | Python |
|---|---:|---:|
| 1 | 86 ms | 910 ms |
| 2 | 82 ms | 722 ms |
| 3 | 82 ms | 732 ms |
| **Mediana** | **82 ms** | **732 ms** |

**Resultado: ~8,9× más rápido en Rust**, con **salida idéntica** (88 URLs · ALTO RIESGO 6 · REVISAR 52 · SEGURO 30).
Lo que no se midió: memoria máxima (el entorno no tiene `/usr/bin/time -v`); se declara y se medirá con `dumpsys meminfo` si hace falta. La estabilidad: 3 pasadas sin errores.

## Benchmark 2 (2026-12-17): revisor de texto

Corpus: el mismo, **2.153.764 caracteres**. Rust (`revisar_texto.rs`) contra Python (`revisar_contenido.py`, que incluye aspell).

| Pasada | Rust | Python |
|---|---:|---:|
| 1 | 467 ms | 24.105 ms |
| 2 | 564 ms | 22.510 ms |
| 3 | 371 ms | 22.750 ms |
| **Mediana** | **467 ms** | **22.750 ms** |

**Resultado: ~48,7× más rápido en Rust.** Rust encontró 323 incidencias de puntuación, 6 palabras repetidas, 7 emojis sin declarar y 123 dominios. La diferencia tan grande se explica: Python lanza aspell como subproceso por cada pasada; Rust hace solo las comprobaciones deterministas en memoria. (No se compara lo mismo al 100 %: se declara.)

## Benchmark 3 (2026-12-17): validador de publicación

Corpus: las 12 piezas de `guia-bandita` repetidas hasta **2.399.000 bytes**. Misma salida en los 12 ficheros originales (comparada línea a línea).

| Pasada | Rust (`rustc -O`) | Python |
|---|---:|---:|
| 1 | 1.183 ms | 5.845 ms |
| 2 | 1.217 ms | 5.877 ms |
| 3 | 1.080 ms | 3.531 ms |
| **Mediana** | **1.183 ms** | **5.845 ms** |

**Resultado: ~4,9× más rápido en Rust** (medianas), con salida idéntica. El corpus pequeño (47.980 bytes) da ~7× por el arranque de Python; en 2,4 MB la ventaja se estabiliza en ~4–5×.

## Benchmark 4 (2026-12-17): recortador Meta

Corpus: pieza sintética de 87.108 caracteres (12 partes + cierre) repetida hasta **2.613.240 bytes**. Salida idéntica byte a byte en la pieza de 87k (87.108 → 45.389, 5 partes omitidas).

| Pasada | Rust (`rustc -O`) | Python |
|---|---:|---:|
| 1 | 130 ms | 570 ms |
| 2 | 115 ms | 579 ms |
| 3 | 127 ms | 552 ms |
| **Mediana** | **127 ms** | **570 ms** |

**Resultado: ~4,5× más rápido en Rust.** El tiempo de Python es en proceso; el de Rust incluye arranque y escritura del fichero.

## Benchmark 5 (2026-12-17): anotador de emojis

Corpus: 2.399.000 bytes. Salida equivalente a la de Python en las 12 piezas reales, con una diferencia intencional declarada: la línea de procedencia cita `anotar_emojis` (Rust) en vez de `anotar_emojis.py`.

| Pasada | Rust (`rustc -O`) | Python |
|---|---:|---:|
| 1 | 153 ms | 1.260 ms |
| 2 | 162 ms | 1.074 ms |
| 3 | 147 ms | 1.215 ms |
| **Mediana** | **153 ms** | **1.215 ms** |

**Resultado: ~7,9× más rápido en Rust.**

## Benchmark 6 (2026-12-17): clasificador de árbol

Corpus: 100.000 líneas JSONL (~7 MB), salida idéntica byte a byte (comparada con `cmp`).

| Pasada | Rust (`rustc -O`) | Python |
|---|---:|---:|
| 1 | 7.693 ms | 9.562 ms |
| 2 | 5.615 ms | 19.909 ms |
| 3 | 4.739 ms | 11.689 ms |
| **Mediana** | **5.615 ms** | **11.689 ms** |

**Resultado: ~2,1× más rápido en Rust.** Aquí domina la escritura del JSON de salida; la variación entre pasadas es alta (carga del aparato), por eso se dan las tres mediciones.

## Benchmark 7 (2026-12-18): comprobante de contenido

Corpus: 2.399.000 bytes. Salida JSON idéntica en las 12 piezas reales (comparada con `cmp`).

| Pasada | Rust (`rustc -O`) | Python |
|---|---:|---:|
| 1 | 6.962 ms | 13.226 ms |
| 2 | 6.955 ms | 12.642 ms |
| 3 | 6.329 ms | 14.805 ms |
| **Mediana** | **6.955 ms** | **13.226 ms** |

**Resultado: ~1,9× más rápido en Rust.** El comprobante hace muchas pasadas sobre el texto y la regex de Python está en C; la ventaja es honesta, no espectacular.

## El taller Rust

- `Makefile`: `make todo` compila las cuarenta y nueve herramientas de la raíz; `make pruebas` ejecuta sus pruebas; `make limpiar`.
- 49 herramientas en la raíz: `contar_herramientas`, `clasificar_enlaces`, `revisar_texto`, `validar_publicacion`, `recortar_meta`, `anotar_emojis`, `clasificar_arbol`, `doctor`, `portero-taller`, `inventario_entorno`, `generar_variantes`, `escanear_linaje`, `orquestar`, `clasificar_enlaces_meta`, `tonos_200`, `paleta`, `manifiesto`, `revisar_contenido`, `medir_pieza`, `ojo`, `compuerta_canal`, `trasladar_issues`, `permisos`, `metricas`, `logs`, `duplicados`, `secretos`, `regresion`, `base64`, `jsonl`, `entropia`, `csv`, `tabla`, `plantilla`, `fechas`, `buscar`, `unir`, `texto`, `contar`, `ordenar`, `rango`, `indice`, `diff`, `linea`, `consulta`, `historial`, `vulnerabilidades`, `plugins`, `escenarios`; más la biblioteca compartida `comun.rs` (JSON mínimo, clasificador Meta, SHA-256 y utilidades del sistema: `cual`, `permisos`, `libre_kb`, `corre`). **288 pruebas únicas** (la suite completa mide 633 ejecuciones y 0 fallos; incluye `comparar_arboles.rs`, ajeno y sin seguimiento), compiladas con `--edition 2021`.
- 9 herramientas en `taller-cargo` (proyecto Cargo aparte, para crates externos): `hora_mundial`, `verificar_enlaces`, `ojo_indices`, `empujar_por_api`, `comparar`, `empujar_carpeta`, `consultar_forja`, `retomar` y `sincronizar`, con `chrono =0.4.46`, `chrono-tz =0.10.4`, `ureq =3.6.0` (rustls) y `regex =1.10.4`. La API compartida vive en `src/lib.rs` y `comun` se incluye una sola vez allí. **52 ejecuciones de prueba**; `Cargo.lock` commiteado para builds reproducibles con `--locked`.
- `red-bindings/`: biblioteca C/Python del clasificador (`red_bindings`), con `red.h` generado por cbindgen y probado de extremo a extremo en C (`gcc`) y Python (`ctypes`). **6 pruebas** (4 propias + las 2 del clasificador reutilizado).

## Lo que se midió hoy (fase 1)

- Compilador: `rustc 1.100.1`.
- Errores de compilación reales corregidos: `&String` donde se espera `&str` y `OsStr` comparado con `&str` (E0308).
- Resultado en el taller: `herramientas (programas): 19 · módulos: 2 · ficheros: 21`.
- Pruebas: `test result: ok. 2 passed`.

## Riesgos declarados

- `cargo` con dependencias necesita red y espacio; de inicio se usa std-only.
- Migrar las 25 herramientas es trabajo de varias rondas: se hace de una en una, con su prueba, sin borrar la versión anterior.
- La RAM no se promete: se mide.

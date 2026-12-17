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
| 2 | Texto: `clasificar_enlaces.rs` (+ validador pendiente) | compila, 2 pruebas, **~8,9× más rápido** que Python | **hecho (clasificador)** |
| 3 | Herramientas de red: espejo y empujador | 2 binarios + pruebas | pendiente |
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

## Lo que se midió hoy (fase 1)

- Compilador: `rustc 1.100.1`.
- Errores de compilación reales corregidos: `&String` donde se espera `&str` y `OsStr` comparado con `&str` (E0308).
- Resultado en el taller: `herramientas (programas): 19 · módulos: 2 · ficheros: 21`.
- Pruebas: `test result: ok. 2 passed`.

## Riesgos declarados

- `cargo` con dependencias necesita red y espacio; de inicio se usa std-only.
- Migrar las 25 herramientas es trabajo de varias rondas: se hace de una en una, con su prueba, sin borrar la versión anterior.
- La RAM no se promete: se mide.

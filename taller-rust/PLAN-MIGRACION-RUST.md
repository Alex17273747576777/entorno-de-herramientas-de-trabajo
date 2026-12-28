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
| 5 | Integración: `retomar.sh` y el portero usan los binarios Rust | scripts actualizados | **hecho en `retomar.sh`** (2026-12-27: portero y validador Rust con fallback a Python, paridad byte a byte; benchmarks completos de todas las herramientas siguen en curso en fase 4) |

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

## Benchmark 8 (2026-12-27): tanda de cierre (portero, medir_pieza, doctor, inventario)

Mediciones en este equipo (3 pasadas por lenguaje, medianas), con salida comparada:

| Herramienta | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| `portero-taller` (fichero, tras corregir rutas SDK/taller) | 29,8 s | 10,0 s | **~3,0×** | byte a byte idéntica |
| `medir_pieza` (`muestras/p31.md`) | 0,80 s | 0,024 s | ~33× | medición equivalente (mismos conteos: 45.540 car., 27.497 útiles, FALTA 17.503); presentación distinta declarada (la CLI Rust es compacta y de un fichero, sin `--tabla` por lote) |
| `doctor` | 0,84 s | 0,25 s | ~3,4× | difiere en la primera comprobación (Python cita su versión; Rust cita rustc); el resto coincide |
| `inventario_entorno` | 16,4 s | 22,0 s | **0,75× (Rust más lento aquí)** | idéntica salvo la línea de atribución del generador; domina lanzar ~25 subprocesos de versión |

Lección declarada: la ventaja de Rust aparece cuando el trabajo es de cómputo interno; cuando manda lanzar subprocesos externos (`inventario_entorno`), el binario no ahorra nada. Los benchmarks completos de *todas* las herramientas siguen en curso (fase 4); esta tanda no los sustituye.

## Benchmark 9 (2026-12-27): tanda 2 (pruebas_descubiertas, localizar_riesgo, generar_indice)

| Herramienta | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| `pruebas_descubiertas` | 0,63 s | 0,24 s | **2,6×** | idéntica byte a byte |
| `localizar_riesgo` (fixture con patrones conocidos) | 0,47 s | 0,03 s | **16,4×** | idéntica byte a byte |
| `generar_indice_publicaciones` | 3,24 s | 2,73 s | **1,2×** | idéntica salvo la línea «cómo se regenera» (nombra al binario usado; desviación ya declarada en la cabecera) |

## Benchmark 10 (2026-12-27): tanda 3 (comparar_kotlin, generar_variantes)

| Herramienta | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| `comparar_kotlin --autoprueba` | 0,65 s | 0,03 s | **21,4×** | idéntica byte a byte |
| `comparar_kotlin` (fixture base/fork) | 0,47 s | 0,04 s | **13,2×** | idéntica byte a byte (exit 1 en ambos al haber diferencias) |
| `generar_variantes` (pieza 01 real, 3 pasadas) | 1,14 s | 0,09 s | **12,2×** | META/PRIVADA byte a byte idénticas |

## Benchmark 11 (2026-12-27): validar_workflows (fase 1 del set)

Corpus: 31 workflows (63.314 bytes: 30 copias de `pruebas.yml` y una de `espejo-diario.yml`, nombres distintos). Misma salida en texto y en `--json` sobre el alcance declarado en la cabecera del `.rs` (parser YAML acotado al bloque `jobs:`; el detalle de «YAML inválido» difiere de PyYAML, y un documento vacío que al Python lo hace tronar aquí no da hallazgos).

| Herramienta | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| `validar_workflows` (3 pasadas) | 5.604 ms (mediana) | 37 ms (mediana) | **~150×** | idéntica en el alcance declarado |

Caveat honesto: en este dispositivo mandan los costes fijos de la vía Python (arranque ~350 ms + importar PyYAML ~800 ms; los tiempos por pasada variaron mucho, de 3,2 a 6,3 s). El orden de magnitud —segundos frente a decenas de milisegundos— es lo estable; el ratio exacto, no.

## Benchmark 12 (2026-12-27): porton (fase 1 del set)

`porton` es un orquestador: invoca a los mismos hijos Python (`escanear.py`, `habilidades.py`) que el original, así que el tiempo real lo mandan ellos. Paridad byte a byte (salida y exit) en 11 escenarios con hijos falsos deterministas, incluida la rama `--montar` con un `montar_entorno.sh` falso; y una corrida real por lenguaje con la misma línea base restaurada: mismo exit (2) y mismas líneas clave, con los tiempos empatados por los hijos.

| Alcance | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| Envoltorio, hijos falsos instantáneos (3 pasadas) | 1.189 ms (mediana) | 554 ms (mediana) | **2,15×** | idéntica |
| Corrida real en este entorno (1 pasada) | 173,3 s | 174,6 s | ~1,0× | mismas claves y veredicto (el resto es volátil: hora y contadores del escaneo) |

Caveat: el 2,15× del envoltorio es en su mayoría el arranque del intérprete que el binario no paga; con hijos reales el ahorro es invisible hasta que `escanear` y `habilidades` se migren. Por eso `arranque.sh` sigue llamando al `.py` por ahora.

## Benchmark 13 (2026-12-27): habilidades (fase 1 del set)

Paridad byte a byte (salida y exit) en el kit real (`--rapido`, `--json`, `--autoprueba`, `--help`) y en kits falsos deterministas para el modo completo (MEDIDA/DECLARADA/PAPEL/ROTA, última línea stdout+stderr como detalle, «(sin salida)», truncado a 46).

| Alcance | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| `--rapido` real, 3 pasadas | 506 ms (mediana) | 19 ms (mediana) | **26,7×** | idéntica |
| Completo con hijos falsos, 3 pasadas | 2.581 ms (mediana) | 1.823 ms (mediana) | **1,42×** | idéntica |

Caveats: en `--rapido` el corpus es leer 11 ficheros del kit, así que el ratio es casi todo el arranque del intérprete que el binario no paga. En el completo mandan los arranques de los hijos Python (los mismos en ambos lados), incluido `habilidades.py` para H-N10. El modo completo real no se ejecutó: varias autoprueba de hijos tardan minutos o tocan red, y ya quedaron cubiertas por los falsos deterministas y por el `--rapido` real.

## Benchmark 14 (2026-12-27): plano (fase 1 del set)

Paridad byte a byte (salida y exit) en fixtures con clones git reales pequeños (al día, distinto y sucio con `*`, sin `.git`, sin espejo previo con `head` vacío, sin clon local, `@(detach)`, nombre con otra caja), sin estado (aviso), proyectos inexistente, errores de uso (exit 2 con la docstring), `--autoprueba` de 11 comprobaciones en ambos, y la corrida real por defecto contra `~/projects` y el `estado.json` del repo. Desviación declarada: un `estado.json` con JSON inválido hace tronar al Python (`JSONDecodeError`); el par Rust lo trata como vacío.

| Alcance | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| Corrida real por defecto, 3 pasadas | 2.673 ms (mediana) | 1.598 ms (mediana) | **1,67×** | idéntica byte a byte |

Caveat: mandan los subprocesos `git` por clon (los mismos en ambos lados); el ahorro es el arranque del intérprete y el recorrido sin Python.

## Benchmark 15 (2026-12-27): escanear (fase 1 del set)

Paridad byte a byte (salida y exit; la fecha al segundo se normaliza) en un layout falso completo —HOME falsa con caja pequeña y exclusiones, kit copiado, almacén de claves falso, línea base semilla y línea base escrita idéntica (salvo la fecha)—, más `--autoprueba` real byte a byte en ambos (14 comprobaciones, 0 fallos). Desviaciones declaradas en la cabecera del `.rs`.

| Alcance | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| Hogar falso, 3 pasadas (binario actual) | 1.125 ms (mediana) | 477 ms (mediana) | **2,36×** | idéntica |
| `--autoprueba` real, 1 pasada | 163,8 s | 117,6 s | ~1,4× | idéntica |

Caveats: en el hogar falso mandan el arranque del intérprete y el subproceso `java -version` (común a ambos); en la caja real manda la E/S del recorrido, con varianza grande entre pasadas (el mismo binario sin optimizar midió 253 s y 137 s en dos corridas: caché y carga). La clasificación por dirent (sin `stat` extra por entrada) dejó el recorrido en el orden de `os.walk`.

## Benchmark 16 (2026-12-27): entorno (fase 1 del set, cierre)

Paridad byte a byte en los modos reales (`--verificar`, `--capas` con huellas SHA-256 idénticas, uso incorrecto con exit 2) y en layout falso (`--perfil` idéntico incluida la RAM medida, `--guardar`/`--restaurar` con compatibilidad cruzada de tar en ambos sentidos: el Rust lee los tar de Python (pax, inflate propio) y Python lee los del Rust (ustar+prefijo, gzip almacenado), con árboles y contenidos iguales). Desviaciones declaradas en la cabecera del `.rs`.

| Alcance | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| `--verificar` real, 3 pasadas | 2.215 ms (mediana) | 1.493 ms (mediana) | **1,48×** | idéntica |
| `--capas` falso, 3 pasadas | 1.176 ms (mediana) | 162 ms (mediana) | **7,26×** | idéntica |

Caveats: `--verificar` lanza `java -version` varias veces y `du` en ambos lados (esos subprocesos mandan); `--capas` es sobre todo arranque del intérprete. Con esto, los SIN PAR locales quedan en cero y la fase 1 del set está cerrada.

## Integración del portón a los binarios (2026-12-27)

`porton` ahora ejecuta `bin/escanear` y `bin/habilidades` cuando están junto al ejecutable, y cae a los `.py` por `python3` cuando no (los demás hijos siguen siendo scripts). `arranque.sh` prefiere `taller-rust/bin/porton` si está compilado, con el mismo fallback. Paridad byte a byte (salvo la fecha al segundo) en layout falso espejo del repo —integrado y sin hermanos, en default/`--autoprueba`/`--montar`/`--help`— y corrida real equivalente en estructura y exit (2) con la misma línea base: 106,9 s integrado frente a 173,3 s del Python con hijos `.py` (1 pasada cada uno; en el layout falso, 3 pasadas: 1.708→601 ms, 2,84×). Tests del portón: 6/6, incluida la preferencia de binario.

## Benchmark 17 (2026-12-27): familia de censos (fase 2 del set, primera pieza)

Motor compartido nuevo en `taller-cargo/src/censo.rs` (registro JSONL, reintentos con jitter, checkpoints atómicos, `gh_api` vía el CLI `gh`) y tres binarios sobre él: `censo_robusto`, `censo_ecosistema` y `generar_mega_censo`. Paridad byte a byte con `gh` y `git` falsos deterministas: JSON/CSV del ecosistema (con forks paginados y tope, y clonación medida con git falso), logs/checkpoints del robusto normalizados (ts/run_id/ms), e `INFORME.md` + censo reescrito del mega-censo idénticos. Los textos de ayuda/errores de uso son propios (no los de argparse), declarado en cada cabecera.

| Alcance | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| `censo_ecosistema` sin forks, `gh` falso, 3 pasadas | 1.971 ms (mediana) | 1.365 ms (mediana) | **1,44×** | idéntica |
| `censo_robusto` comando ok, 3 pasadas | 1.021 ms (mediana) | 328 ms (mediana) | **3,12×** | idéntica (logs normalizados) |

Caveat: en el ecosistema mandan los subprocesos `gh` por repo (los mismos en ambos lados); en el robusto, el arranque del intérprete del comando hijo es común y el ahorro es el del propio binario.

## Benchmark 18 (2026-12-27): familia de equipo (fase 2 del set)

Módulos nuevos en `taller-cargo`: `gh` (cliente GitHub con ureq que lee el cuerpo de error, `descargar` sin reenviar el token al cruzar de host, `esperar_run` y `recuento_tests` desde el zip del artefacto) y `verificar_issues` (runs, rutas con línea y tablas con respaldo); binarios `gh`, `verificar_issues`, `espejar` (tres forjas con transporte inyectable) y `cierre` (guardián por CLI binario o `.py`, con el fallback documentado). Paridad byte a byte: `gh` (autoprueba/help/sin args), `espejar` (autoprueba y `--solo-verificar` real en las tres forjas; publicar no se ejerció contra las forjas reales, solo con transporte falso), `verificar_issues` local y con token falso contra la API real, y `cierre` en layout falso limpio y con hallazgo grave (stdout y actas idénticos salvo fecha/sha). Los pasos 3-5 de `cierre` contra la API real no se ejercieron (dispararían workflows y crearían issues de verdad); quedan probados en seco con transportes falsos en los tests de `asegurar_workflow`, `esperar_run` y `recuento_tests`.

| Alcance | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| `verificar_issues` local, 3 pasadas | 430 ms (mediana) | 49 ms (mediana) | **8,73×** | idéntica |
| `cierre` limpio en layout falso, 3 pasadas | 1.468 ms (mediana) | 662 ms (mediana) | **2,22×** | idéntica (actas normalizadas) |

Caveats: corpus pequeño y local (manda el arranque del intérprete en ambos); en `cierre` mandan además los subprocesos del guardián y de `git`, comunes a ambos lados.

## Benchmark 19 (2026-12-28): las sueltas de la fase 2 (fase 2 del set, tercera pieza)

Siete binarios nuevos en `taller-cargo`: `buscar_v2`, `medir`, `medir_velocidad`, `anotaciones`, `clonar`, `idiosincrasia` y `reanudar`, escritos en el turno interrumpido del 2026-12-27 y verificados hoy contra los originales Python. La paridad en vivo cazó tres defectos latentes, corregidos antes del cierre: (1) en `medir`/`medir_velocidad`/`buscar_v2` la ruta API se pasaba sin la `/` inicial que `gh::get` espera y todo era «error 0» (los tests con *fixtures* no cubrían la formación de la URL); (2) en `buscar_v2` las muestras `.kt` del JSON solo se rellenaban para «IA» y faltaba la línea en blanco antes del resumen; (3) un import sin usar en `idiosincrasia`. Paridad tras la corrección: `medir` (17 repos), `medir_velocidad` (4) y `buscar_v2` (9) byte a byte —salida y JSON— contra copias Python parcheadas solo en la lectura del token y la carpeta de salida (las rutas `/home/user/.gh-tokens` y `/opt/work` no existen en este entorno); `anotaciones` byte a byte en vivo (informe del run `52011709216` de Kototoro, con 2 jobs cancelados, y `--buscar`); `idiosincrasia` byte a byte en local (repo *fixture*) y en `--remoto` (kisara y normas-de-diseno, texto y `--json`); `clonar` byte a byte en ayuda/lista/errores y con `git` falso en la secuencia de llamadas y la salida (normalizados segundos y tamaño); `reanudar` idéntico normalizando reloj/RAM/disco/procesos en `--json`, texto y `--escribir`. Desviaciones declaradas en cada cabecera (overrides solo para pruebas, token desde el almacén local donde el original importa `tokens` ya inexistente, errores con código en vez de *traceback*). Tests propios nuevos: 14; suite de `taller-cargo`: **101 en verde**.

| Alcance | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| `medir_velocidad` vivo, 1 pasada | 8.300 ms | 7.500 ms | **1,11×** | idéntica |
| `medir` vivo (17 repos), 1 pasada | 51.700 ms | 36.600 ms | **1,41×** | idéntica |
| `buscar_v2` vivo (9 repos), 2 pasadas | 21.300 ms (mediana) | 17.000 ms (mediana) | **1,25×** | idéntica |
| `anotaciones` informe vivo, 1 pasada | 2.839 ms | 2.337 ms | **1,22×** | idéntica |
| `idiosincrasia` local (*fixture*), 5 pasadas | 857 ms (mediana) | 140 ms (mediana) | **6,11×** | idéntica |
| `reanudar --json` real, 5 pasadas | 641 ms (mediana) | 305 ms (mediana) | **2,10×** | idéntica (normalizada) |
| `clonar` con `git` falso, 5 pasadas | 2.238 ms (mediana) | 1.672 ms (mediana) | **1,34×** | idéntica (normalizada) |

Caveats: en las cuatro mediciones en vivo manda la red (las mismas llamadas API en ambos lados; los ratios miden sobre todo el envoltorio); en `clonar` mandan el `git` falso y `du`, comunes; en `idiosincrasia` local y `reanudar` manda el arranque del intérprete, que el binario no paga.

## Benchmark 20 (2026-12-28): los dos de espejos (fase 2 del set, cierre del bucket)

Dos binarios nuevos en `taller-cargo`: `espejo` (la pasada diaria de los 13 repos: cabeza, issues abiertos, último release y push, con estado ordenado y cambios en `cambios.jsonl`) y `vigia_issues` (el resumen humano de los movimientos de `issues_abiertos` desde ese historial). Paridad byte a byte: ambas autoprueba idénticas (la del espejo incluye su lectura real a ShinKu y conserva el «12 comprobaciones» del original, que imprime 12 aunque las comprobaciones visibles son 11); ayudas de uso idénticas (con los dos saltos finales del `print` original); `vigia_issues` en historial real, *fixture* con líneas rotas/`null`/cadena/`bool`/float, `--ultimos` 0/1/2/99/-1/-2/-99/`1_0` y errores de uso; y `espejo actualizar` en vivo contra estado temporal sembrado con la foto del 27-dic: salida, estado (salvo la fecha) e historial (salvo el sello) idénticos, con `sin_origen` conservando la entrada anterior. Desviaciones declaradas en cada cabecera: rutas fijables por entorno solo para pruebas, un historial ilegible vale como vacío en `vigia_issues` (allí `--estado` figuraba en el uso pero el parser nunca lo aceptó), y en `espejo` un fallo de escritura sale 1 con mensaje en vez de traceback. Tests propios nuevos: 8; suite de `taller-cargo`: **109 en verde**. Con esto, el bucket `taller-cargo` de la fase 2 queda completo: **0 SIN PAR de cargo**.

| Alcance | Python | Rust | Ratio | Salida |
|---|---:|---:|---:|---|
| `espejo actualizar` vivo (13 repos), 1 pasada | 19.900 ms | 19.600 ms | **1,02×** | idéntica (salvo fecha) |
| `espejo --autoprueba`, 3 pasadas | 1.903 ms (mediana) | 1.649 ms (mediana) | **1,15×** | idéntica |
| `vigia_issues` historial de 50.000 líneas `--ultimos 5`, 5 pasadas | 1.858 ms (mediana) | 2.232 ms (mediana) | **0,83×** | idéntica |
| `vigia_issues --autoprueba`, 5 pasadas | 441 ms (mediana) | 31 ms (mediana) | **14,13×** | idéntica |

Caveats: en `espejo` manda la red (39 llamadas API, las mismas en ambos lados); en el historial grande de `vigia_issues` el parser JSON mínimo carácter a carácter del Rust va más lento que el de Python —se declara, no se oculta— y el caso real es un historial de 13 repos con pocos movimientos al día, donde manda el arranque del intérprete (autoprueba). Fase 2 cerrada; sigue la fase 3 (endurecer el set).

## Fase 3 del set (2026-12-28): endurecimiento

Cerrada con tres entregables. (1) **Deduplicación**: `doctor.py`, `inventario_entorno.py` y `ojo_indices.py` existían en `taller/` y en `taller-herramientas/` con un solo par Rust cada una; las copias de `taller/` (las viejas, de la limpieza Ruff anterior) quedan archivadas en `docs/piezas-historicas/duplicados-taller-2026-12-28/` con nota de procedencia, tras verificar paridad (autoprueba idéntica en ambas copias y contra el Rust; `ojo_indices` sin wiki da el mismo informe). (2) **Arnés único de paridad**: `taller-rust/correr-paridad.sh` (destino `paridad` en el Makefile del taller y paso final de `pruebas`) corre 5 casos deterministas Python↔Rust byte a byte —`doctor` e `inventario_entorno` (autoprueba), `plano` (autoprueba), `validar_workflows --json` sobre este repo y `vigia_issues` sobre *fixture*— sin tocar la red; su primera corrida cazó una diferencia real (`True`/`true` en la autoprueba de `inventario_entorno.rs`), corregida en el Rust. (3) **Inventario regenerado** desde el generador: **126 filas, 66 CON PAR, 0 SIN PAR** (locales y de cargo). Las herramientas de red quedan fuera del arnés por diseño: su paridad es la viva registrada en los benchmarks 11–20 y las *fixtures* de sus tests unitarios.

## Fase 4 del set (2026-12-28): uso automatizado y manual

Auditoría completa del set cerrado (91 herramientas: 66 de la raíz + 25 de `taller-cargo`, 0 SIN PAR) contra el criterio de la fase 4, con estos resultados medidos:

- **Pruebas**: `make -C taller-rust pruebas` = **67 suites, 763 ejecuciones, 0 fallos** (incluye el arnés de paridad como paso final y las pruebas de `comun` repetidas en cada binario que lo incluye; en fuentes hay 402 `#[test]` en la raíz más 7 de `comun`); `cargo test --locked` = **109 ejecuciones en verde** (85 en los binarios + las de `lib.rs`/`censo.rs`/`gh.rs`/`verificar_issues.rs`).
- **`--autoprueba`**: la tienen 19 herramientas (13 de la raíz y 6 de cargo), heredada del original Python en casi todos los casos. El arnés la compara byte a byte contra Python en 12 (`doctor`, `inventario_entorno`, `plano`, `guard`, `verificar`, `verificar_perfil`, `espejar`, `gh`, `verificar_issues`, `cierre` con *stub* de `tokens`, más `validar_workflows` y `vigia_issues` sobre *fixture*) y vigila 3 solo-Rust (`compuerta_canal`, `generar_inventario_set`, `comparar_kotlin`). El resto se cubre con sus tests unitarios, que es el control que la fase 4 pedía donde el original no traía autoprueba. Excepciones declaradas: `escanear` y `porton`/`habilidades` (su autoprueba recorre la caja entera o invoca hijos con red: minutos; cubiertas por unitarias y por la paridad de los benchmarks 12/13/15), `espejo` (lectura real opcional: cubierta por la *fixture* del vigía, unitarias y la pasada viva del benchmark 20) y `ojo` (su autoprueba Python imprime una sección extra de «avisar» que el Rust no reproduce; el cotejo de alcance sigue anotado en el inventario).
- **Benchmarks**: 20 tandas registradas arriba (1–20), por familias; los filtros triviales std-only no tienen benchmark individual propio —declarado, no inventado— porque su coste es el arranque, medido en cada tanda que los agrupa.
- **Automatizado**: la CI (`.github/workflows/pruebas.yml`, jobs `pruebas` + `rust`) ejecuta suites Python, raíz Rust con el arnés, `taller-cargo` y `red-bindings` en cada push; en verde sobre el commit de cierre. **Manual**: la CLI de cada par es la del original Python (misma salida y mismos códigos sobre el alcance declarado en cada cabecera), así que el uso en terminal no cambia al migrar.

## El taller Rust

- `Makefile`: `make todo` compila las herramientas de la raíz; `make pruebas` ejecuta sus pruebas; `make limpiar`.
- 66 herramientas en la raíz: `anotar_emojis`, `base64`, `buscar`, `censo_fmhy`, `clasificar_arbol`, `clasificar_enlaces`, `clasificar_enlaces_meta`, `comparar_arboles`, `comparar_kotlin`, `compuerta_canal`, `consulta`, `contar`, `contar_herramientas`, `csv`, `diff`, `doctor`, `duplicados`, `entorno`, `entropia`, `escanear`, `escanear_linaje`, `escenarios`, `fechas`, `generar_censo_appteka_md`, `generar_indice_publicaciones`, `generar_inventario_set`, `generar_variantes`, `guard`, `habilidades`, `historial`, `indice`, `inventario_entorno`, `jsonl`, `linea`, `localizar_riesgo`, `logs`, `manifiesto`, `medir_pieza`, `metricas`, `ojo`, `ordenar`, `orquestar`, `paleta`, `permisos`, `plano`, `plantilla`, `plugins`, `portero-taller`, `porton`, `pruebas_descubiertas`, `rango`, `recortar_meta`, `regresion`, `revisar_contenido`, `revisar_texto`, `secretos`, `tabla`, `texto`, `tonos_200`, `trasladar_issues`, `unir`, `validar_publicacion`, `validar_workflows`, `verificar`, `verificar_perfil`, `vulnerabilidades`; más la biblioteca compartida `comun.rs` (JSON mínimo, clasificador Meta, SHA-256 y utilidades del sistema: `cual`, `permisos`, `libre_kb`, `corre`). Verificado el 2026-12-25: `make pruebas` = 60 suites (incl. `comun.rs` como fuente) y **718 ejecuciones, 0 fallos** (incluye las pruebas de `comun` repetidas en cada binario que lo incluye), compiladas con `--edition 2021`. Paridad humeada el mismo día: `censo_fmhy` (3 ficheros idénticos a Python), `guard --autoprueba` (0 fallos en ambos) y `generar_censo_appteka_md` (Markdown idéntico en fixture).
- Fase 0 del set (2026-12-27): el inventario del set ya no depende de un script no versionado: vive en `generar_inventario_set.rs` (autoprueba 9/9 con control negativo, 2 tests unitarios; regeneración byte-idéntica e idempotente verificada). El inventario resultante tiene 129 filas: 47 CON PAR, 6 SIN PAR locales, 16 SIN PAR taller-cargo, 10 suites-oráculo, 8 envolturas, 39 copias de proyecto, 2 infra y 1 demo. Uso: `make -C taller-rust bin/generar_inventario_set && ./taller-rust/bin/generar_inventario_set`.
- 25 herramientas en `taller-cargo` (proyecto Cargo aparte, para crates externos): `hora_mundial`, `verificar_enlaces`, `ojo_indices`, `empujar_por_api`, `comparar`, `empujar_carpeta`, `consultar_forja`, `retomar`, `sincronizar`, `censo_ecosistema`, `censo_robusto`, `generar_mega_censo`, `gh`, `espejar`, `verificar_issues`, `cierre`, `buscar_v2`, `medir`, `medir_velocidad`, `anotaciones`, `clonar`, `idiosincrasia`, `reanudar`, `espejo` y `vigia_issues`, con `chrono =0.4.46`, `chrono-tz =0.10.4`, `ureq =3.6.0` (rustls) y `regex =1.10.4`. La API compartida vive en `src/lib.rs`, el motor del censo en `src/censo.rs`, el cliente GitHub en `src/gh.rs` y `comun` se incluye una sola vez allí. **109 ejecuciones de prueba**; `Cargo.lock` commiteado para builds reproducibles con `--locked`.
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

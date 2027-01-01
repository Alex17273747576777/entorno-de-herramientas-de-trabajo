# Reorganización 2027-01-01 · cimientos primero

*Acta de la reorganización del repositorio `entorno-de-herramientas-de-trabajo`, paso 8 de la
misión anterior, autorizada por el dueño el 2027-01-01 con criterio rector «cimientos primero»
y reiterada hoy sin demoras. Alcance: solo este repositorio. No se tocó `la-bandita-archivo/`,
no se borró `guia-bandita/`, no se editaron la META 16 ni el bloque B (son de otra misión).
Agente: opencode, única sesión viable (Antigravity/Gemini y Codex al 100 % de cuota; Claude sin
sesión iniciada, prohibido lanzarlo sin login — regla `reglas/REGLA-SESION-AGENTES-2026-12-31.md`,
verificada por Jarvis hoy 05:56). Patrón de ciclo: el acta gemela
`la-bandita-archivo/taller-informes/REORGANIZACION-2027-01-01.md`, leída entera antes de mover
(norma de lectura triple de `reglas/NORMAS-PERMANENTES-2026-12-31.md`, norma 3).*

## Resumen

Lo vigente quedó intacto; lo ambiguo quedó en su sitio único. Se movieron 4 ficheros con
`git mv` y se disolvió la carpeta suelta `taller/` (2 ficheros: 1 herramienta anterior y 1
informe fechado, ambos con gemelo vigente en las carpetas `taller-*`): la herramienta pasó a
`taller-herramientas/sincronizar-v1.sh` y el informe a `taller-informes/`. El par suelto de
respaldo de la raíz (`RESTORE-respaldo-2026-11-17.md` + su `.sha256`) bajó a
`docs/respaldo-2026-11-17/`, junto y fuera de la puerta. **Ficheros perdidos: 0. Duplicados
retirados: 0.** Los hashes SHA-256 de los 4 ficheros movidos son idénticos antes y después.

| | Antes | Después |
|---|---|---|
| Ficheros versionados | 799 | 799 + 1 esta acta = 800 |
| Carpetas raíz versionadas | 20 | 19 (`taller/` disuelta) |
| Ficheros sueltos versionados en raíz | 9 | 7 |
| Carpetas `taller-*` en raíz | 4 + la suelta `taller/` | 4, con un propósito cada una |

## Fase A · Inventario antes de tocar nada

- Rama `main` @ `d3622f26f8d305f267b1980a24daccd330bbb3b3`, árbol limpio, 0 sin seguimiento.
  Remotos `origin` (GitHub) y `gitlab` (GitLab), mismo repositorio.
- Conteos versionados por raíz: proyectos 293 · taller-rust 119 · taller-informes 116 · docs 91 ·
  taller-herramientas 38 · equipo 29 · taller-trabajo 25 · entorno 13 · muestras 11 · kit 11 ·
  armeria 9 · reglas 8 · bin 7 · espacio-trabajo 5 · tests 3 · lib 3 · habilidades 3 ·
  taller 2 · _trabajo 2 · .github 2 · 9 ficheros sueltos en raíz.
- Tamaños en disco por raíz: taller-rust 4.590 MB (inflado por `target/`, ignorado por git;
  versionados solo 119 ficheros) · proyectos 19,2 MB · taller-informes 8,4 MB · docs 1,9 MB ·
  taller-trabajo 1,2 MB · muestras 0,5 MB · taller-herramientas 0,5 MB · equipo 0,3 MB.
- **La carpeta suelta `taller/` tenía 2 ficheros y un gemelo vigente de cada uno:**
  `taller/sincronizar.sh` (3.187 B, sha256 `63d3b40e…`) frente a `taller-herramientas/sincronizar.sh`
  (3.714 B, sha256 `fc078fed…`, superconjunto: añade modo `todos` y candado; el diff es solo
  añadidos) y `taller/INVENTARIO-ENTORNO.md` (2026-12-13, sha256 `d30c8604…`) frente a
  `taller-herramientas/INVENTARIO-ENTORNO.md` (2026-12-27, el que escribe hoy
  `inventario_entorno.py` en su propia carpeta). No son duplicados byte-idénticos: son la
  versión anterior y el informe fechado de cada cosa, tirados en un pasillo con nombre ambiguo.
- Referencias vivas a lo movido, antes de mover:
  - `taller/sincronizar.sh`: solo la tabla `PARES` de `taller-rust/generar_inventario_set.rs:79`
    (la raíz `"taller"` también está en su lista `RAICES`) y las dos salidas fechadas de ese
    generador (`docs/INVENTARIO-HERRAMIENTAS-2026-12-24.md:82`,
    `taller-informes/inventario-herramientas-2026-12-24.csv:123`). Ningún test, Makefile ni
    `correr-paridad.sh` la invoca (comprobado con grep).
  - `taller/INVENTARIO-ENTORNO.md`: **0 referencias**. Su generador escribe en
    `taller-herramientas/`, no ahí.
  - Par de respaldo: `RESTORE-respaldo-2026-11-17.md` se cita a sí mismo en nombres pelados
    (líneas 9 y 18, correctos si el par se mueve junto) y en `docs/CHECKPOINT-ACTUAL.md:256`.
    Su línea 17 (`git cat-file blob HEAD:respaldo-2026-11-17.tar.xz`) apunta a la ruta histórica
    del blob en el historial: **se conserva tal cual**, porque el blob vive en esa ruta en los
    commits antiguos.
- **`_trabajo/` no se mueve**: `taller-herramientas/retomar.sh` escribe ahí
  `portero-ultimo.log` y `publicaciones-ultimo.txt`. Es salida viva, no desorden.
- Cimientos que no se tocan (los usa el Makefile, los tests o la CI): `bin/ lib/ tests/ muestras/`
  (`make prueba`/`medir`), `espacio-trabajo/` (workflow `.github/workflows/espejo-diario.yml`),
  `equipo/habilidades/` (`make guard-tests`), `habilidades/` (pares Rust, declarado «conservar»
  en el mapa del README de 2026-12-27), `proyectos/` por dentro (sus `MANIFIESTO.sha256`
  custodian cada copia; `make copias-estrictas` los verifica), `kit/` (grupo único desde
  2026-12-27), y el `.coverage` versionado por excepción expresa en `.gitignore`.
- Validador real del repo: `make todo` = prueba + copias-estrictas + copias-tests +
  manual-tests + guard-tests + taller-tests + rust-tests + pruebas-descubiertas. Sin
  herramientas nuevas: solo shell, `git mv`, `sha256sum` y el generador Rust ya existente.

## Fase B · Taxonomía y mapa de movimientos

Principios: lo vigente separado de lo histórico; un solo sitio por cosa; las rutas que usan
Makefile, tests y CI no se mueven; pocas carpetas en la raíz, cada una con su propósito
escrito en el README.

| Se mudó | Ficheros | Motivo |
|---|---|---|
| `taller/sincronizar.sh` → `taller-herramientas/sincronizar-v1.sh` | 1 | La versión anterior de la herramienta, junto a la vigente; conserva su par Rust por la tabla `PARES` actualizada |
| `taller/INVENTARIO-ENTORNO.md` → `taller-informes/INVENTARIO-ENTORNO-2026-12-13.md` | 1 | Es un informe fechado (2026-12-13 en su cabecera); el inventario vigente vive con su generador |
| `RESTORE-respaldo-2026-11-17.md` y `respaldo-2026-11-17.tar.xz.sha256` → `docs/respaldo-2026-11-17/` | 2 | El par de restauración, junto y fuera de la puerta; sus nombres internos no cambian |

Hashes idénticos antes y después del `git mv` (contenido intacto):

- `63d3b40eca6330caad64b98f5967beaf68f61afadb1daf7c3940e331904c0a56` — `taller/sincronizar.sh` → `taller-herramientas/sincronizar-v1.sh`
- `d30c8604345cd5c567b0e495c924faf6924389ee6914b2fbd8dfd7b62313d4cf` — `taller/INVENTARIO-ENTORNO.md` → `taller-informes/INVENTARIO-ENTORNO-2026-12-13.md`
- `49cb412d0d9780767acc7cb8fb7a899d5bb4fb9c684f8b05ee21f80f77012aac` — `RESTORE-respaldo-2026-11-17.md` → `docs/respaldo-2026-11-17/`
- `44c8e03f2dc843c301397ba0fdbbe997d1a39a0d56bd85042496b3e5e39ce5fe` — `respaldo-2026-11-17.tar.xz.sha256` → `docs/respaldo-2026-11-17/`

**Diccionario de la raíz** (añadido al README como «Reorganización 2027-01-01», sin reescribir
el mapa de 2026-12-27): puerta y núcleo `bin/ lib/ tests/ muestras/`; ley `reglas/`; taller con
un propósito por carpeta (`taller-herramientas/` herramientas, `taller-rust/` pares Rust,
`taller-informes/` informes generados, `taller-trabajo/` artefactos de trabajo); datos por
proyecto `proyectos/`; documentación `docs/`; entorno y equipo `entorno/ equipo/ habilidades/
kit/ armeria/ espacio-trabajo/` (rutas vivas, no se mueven); `_trabajo/` (salidas de
`retomar.sh`, no se mueve).

## Duplicados byte-idénticos

Método: SHA-256 de los 799 ficheros versionados, agrupados por contenido. Resultado:
**15 grupos · 30 ficheros implicados**, todos parejas separadas por un sitio conservado:

- `3972dc9744f6499f0f9b2dbf76696f2ae7ad8af9b23dde66d6af86c9dfb36986` — `LICENSE` de la raíz y `proyectos/cero-X/herramientas/LICENSE-de-origen.txt` (licencia de origen de la copia, custodiada por su MANIFIESTO).
- `dc11ed3c108a9a46a4096bdb08f5a3360fcdfd6ed7eeedb678a59ac46901eda8` — `bin/checkpoint.sh` y su copia en la etapa archivada de `proyectos/la-bandita-archivo/`.
- `e5dadff7630ca77102758a166a8e21d80c435262cfecfe32ff64d11fd2b55c59` — comparativa Shinku en `docs/` y en `proyectos/shinku/` (mismo documento, dos capas: repo y proyecto).
- `34874f2678ed176805f18359671fdb4b490222be3534bc74d9ffc8138fb63d8f` — `equipo/AUTORIA-REAL-2026-12-06.md` y `proyectos/equipo/AUTORIA-REAL-2026-12-06.md`.
- `1b018bedaefc93415a0ebd1c219f3393c34ec925fc03e2ed881bd822c07d0679` — `equipo/LINAJE-COMPLETO-2026-12-06.md` y su gemela en `proyectos/equipo/`.
- `eccdac572108b6aa807948a3bcd34070dfec5933c124e7d66797b3cc327f795d` — `equipo/SUBSISTEMAS-EN-PARALELO-2026-12-06.md` y su gemela en `proyectos/equipo/`.
- `fee2589eba964798995939a3f1a784b0349a827128a687583eed4568ebb46a30` — `proyectos/feed-novedades/43.sqm` y `proyectos/feed-novedades/pestanas/43.sqm`.
- `ffadd587043b1591faf5736643f8f5581faa3af4afaf33d243ce162d27b38eef` — `feed_categories.sq` en la raíz del proyecto y en `pestanas/`.
- `c2f998a5229692edaab5cd8c4ee97db19c33245a14803098895999adc9af63a8` — `feed_saved_search.sq` en la raíz del proyecto y en `pestanas/`.
- `89be4f8942228260f8bfd5862ec51a41bec2d5db038888fd8cf28ff1c98d0ba7` — molde maestro es-dominicano y la pieza 01 en esa misma lengua (copia por etapa archivada).
- `3a45b39e8c41659e59e1fdd0c5a48f3bc12c6ab9f350217f5c9e91323e9a15da` — molde maestro en inglés y su pieza 01 (ídem).
- `2a359dd2f18c45e9c095779b3c23c446e1dcef44317bbe85b3936828b9dc86ea` — `LEEME-en-ingles.md` en dos carpetas de la reestructura archivada.
- `1c0dbc24e55d8fa5e4f180ed3d88746d694a0a7a519ac10e7b5b1f2c4f9ad0ab` — `LEEME-es-dominicano.md` en dos carpetas de la reestructura archivada.
- `b4ab935455bab323a09aa89cd357382a88b93611ed54af16d0686f3cf0f1d8e5` — `taller-herramientas/CONECTORES.md` y `taller-informes/03-CONECTORES.md` (documento de la herramienta y su informe en el taller).
- `1d5f5ea70b4cd4b6d3ba4a82f58cdac83bdcf3180338d0b04d331e297f2752af` — el censo Appteka suelto en `taller-informes/` y su copia en `censos-2026-12-29/`.

**Duplicados retirados: ninguno.** Cada pareja vive en un sitio con función propia (licencia de
origen con MANIFIESTO, etapa archivada, capa de proyecto, informe del taller): borrar una copia
perdería la ubicación, no el contenido, y tocar `proyectos/` por dentro pondría en riesgo la
verificación de copias. Ante la duda se documentó con hash, no se borró. Los 4 ficheros movidos
no pertenecen a ningún grupo duplicado.

## Referencias actualizadas

6 ficheros editados, sin contar esta acta:

- `taller-rust/generar_inventario_set.rs`: la fila de `PARES` apunta a `taller-herramientas/sincronizar-v1.sh`; la raíz `"taller"` salió de `RAICES` y de la cabecera (3 ediciones mínimas). Es la única referencia viva en código.
- `docs/INVENTARIO-HERRAMIENTAS-2026-12-24.md` y `taller-informes/inventario-herramientas-2026-12-24.csv`: una línea cada uno con la ruta nueva. La regeneración completa con el generador difiere además por deriva preexistente (conteos de líneas de 3 herramientas y 4 ficheros nuevos desde el 2026-12-28): no se metió esa deriva en esta tanda; la próxima regeneración oficial la recogerá entera.
- `docs/CHECKPOINT-ACTUAL.md:256`: el puntero a la guía de restauración dice ahora `docs/respaldo-2026-11-17/RESTORE-respaldo-2026-11-17.md`.
- `README.md`: sección nueva «Reorganización 2027-01-01 (cimientos primero)» con la tabla de mudanzas y el diccionario de la raíz. El mapa de 2026-12-27 no se reescribió.
- `docs/respaldo-2026-11-17/RESTORE-respaldo-2026-11-17.md`: **sin cambios** — sus nombres pelados siguen valiendo junto a su `.sha256`, y la ruta histórica del blob en su línea 17 se conserva a propósito.

Verificación con grep tras mover: `taller/sincronizar.sh` y `taller/INVENTARIO` solo sobreviven
en la tabla de mudanzas del README (con su destino al lado, que es el mapa, no una ruta muerta
viva); `"taller"` como raíz ya no está en `RAICES`; ningún script, test ni workflow cita las
rutas viejas.

## Validador · línea base (antes) y resultado (después)

Línea base, con el árbol en `d3622f2` y sin tocar nada:

- `make prueba` → **EXIT=2, rojo preexistente**: `tests/pruebas.py` pasa (TODO BIEN, 11/11),
  pero 1 de los 8 tests descubiertos falla — `test_el_arbol_real_no_tiene_pruebas_huerfanas`:
  la prueba `taller-trabajo/auditoria-issues/test_auditar_comentarios_issues.py` no la nombra
  ningún destino de `make todo`. Es ajena a esta reorganización.
- `make pruebas-descubiertas` → **EXIT=2** por la misma huérfana (16 encontradas, 15 cubiertas).
- `make copias-estrictas` → EXIT=0 · `make copias-tests` → EXIT=0 (15 tests) ·
  `make manual-tests` → EXIT=0 · `make guard-tests` → EXIT=0 · `make taller-tests` → EXIT=0 (48 tests).
- `make -C taller-rust pruebas` → los 67 tests unitarios `.rs` en verde (0 fallos); la paridad
  (`correr-paridad.sh`) quedó cortada por el timeout de 570 s de esta sesión con todos los
  casos mostrados en `ok` (entorno lento, no un rojo).
- `cargo test --locked` (taller-cargo) → EXIT=0 · `make -C taller-rust/red-bindings pruebas` → EXIT=0.

Después de mover, con el árbol ya reorganizado:

- `make prueba` → **EXIT=2, el mismo rojo preexistente** (misma huérfana, mismo test; ningún
  rojo nuevo). `make pruebas-descubiertas` → EXIT=2 idéntico.
- `make copias-estrictas` / `copias-tests` / `manual-tests` / `guard-tests` / `taller-tests` → EXIT=0 todos.
- Tests unitarios Rust: **67/67 en verde** (43 por `make -C taller-rust pruebas` hasta el
  timeout de 570 s, completados los 24 restantes con los mismos comandos por fichero que usa
  el Makefile; 0 fallos en ambos tramos). El fichero editado,
  `generar_inventario_set.rs`, pasa además su test unitario (2/2) y su `--autoprueba` (9/9).
- `bash taller-rust/correr-paridad.sh` → **EXIT=0 · 16/16 casos iguales, 0 fallos** (en la
  línea base no llegó a terminar por timeout: el resultado tras mover es mejor, no peor).
- `cargo test --locked` → EXIT=0 · `make -C taller-rust/red-bindings pruebas` → EXIT=0.

## Conteos antes y después

| | Antes | Después |
|---|---|---|
| Ficheros versionados | 799 | 799 − 0 retirados + 1 esta acta = 800 |
| `taller/` (suelta) | 2 | 0 (carpeta eliminada) |
| `taller-herramientas/` | 38 | 39 (+ `sincronizar-v1.sh`) |
| `taller-informes/` | 116 | 117 (+ el inventario de 2026-12-13; 118 con esta acta) |
| `docs/` | 91 | 93 (+ el par de respaldo) |
| Ficheros sueltos en raíz | 9 | 7 |
| Carpetas raíz versionadas | 20 | 19 |

Cuadre: ningún fichero se perdió; los únicos cambios de conteo son el alta de esta acta.

## Incidencias

- **Rojo preexistente, no causado por esta tanda** (y no corregido, porque arreglarlo es otra
  tarea): `make prueba` y `make pruebas-descubiertas` salen 2 antes y después, por la prueba
  huérfana `taller-trabajo/auditoria-issues/test_auditar_comentarios_issues.py`, que ningún
  destino nombra. Queda registrada aquí para la próxima tanda de cimientos.
- El generador Rust del inventario quedó con deriva entre lo cometido (2026-12-28) y lo que
  regenera hoy (conteos y ficheros nuevos). Se aplicó solo la traducción de ruta; regenerar
  entero es una tanda aparte, para no mezclar cambios ajenos en la reorganización.
- `make -C taller-rust pruebas` no completa en 570 s en este entorno ni antes ni después
  (67 compilaciones `rustc --test` + paridad). Se completó la evidencia por tramos con los
  mismos comandos del Makefile, y la paridad sola sí terminó: 16/16, EXIT=0.
- Fuera de alcance a propósito: el interior de `proyectos/` (MANIFIESTOs), las rutas vivas del
  Makefile/CI/tests, `_trabajo/` (salida de `retomar.sh`), y todo lo relativo a
  `la-bandita-archivo`, `guia-bandita`, la META 16 y el bloque B.

## Plantilla Feynman

- **Qué pasó:** la raíz tenía una carpeta `taller/` ambigua —con la versión vieja de
  `sincronizar.sh` y un inventario de diciembre— conviviendo con las cuatro carpetas
  `taller-*`, y el par de restauración del respaldo suelto en la puerta. Ahora la herramienta
  vieja vive junto a la vigente como `sincronizar-v1.sh`, el inventario es un informe fechado
  en `taller-informes/` y el par de respaldo descansa junto en `docs/respaldo-2026-11-17/`.
- **Por qué:** quien llega busca cada cosa en un solo sitio; cinco carpetas casi iguales y
  dos `sincronizar.sh` sueltos hacen perder tiempo y arriesgan editar la copia equivocada.
- **Para qué:** para que el mapa de la raíz se pueda decir de memoria —herramientas,
  pares Rust, informes y trabajo, una carpeta por oficio— y para que ningún generador tenga
  que adivinar qué `taller/` es la de verdad.
- **Ejemplo:** es ordenar el cajón de herramientas sin tirar ninguna: el destornillador viejo
  pasa a la caja de la herramienta vigente con una etiqueta «-v1», la foto fechada del cajón
  se archiva con las fotos, y el manual de emergencia baja al armario de documentación con
  su llave de cotejo.
- **Cómo se comprobó:** conteos antes (799) y después cuadrados salvo esta acta, hashes
  SHA-256 idénticos en los 4 movidos, grep sin rutas vivas muertas, y el validador completo
  (`make prueba`, copias, manual, guard, taller, Rust, cargo, paridad) igual o mejor que la
  línea base: el único rojo, la prueba huérfana, ya estaba.

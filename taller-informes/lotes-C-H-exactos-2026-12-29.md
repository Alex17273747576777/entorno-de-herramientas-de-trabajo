# Lotes C–H exactos · Orden de Trabajo v2.1 · Estado real verificado 2026-12-29

Documento de aclaración pedido por el dueño («de qué exactamente se trataban los lotes C–H»).
Verificación en disco del **2026-12-29 (tarde)**, no copia del reporte de la mañana.
Alcance: solo lectura sobre el resto del repo; este fichero es el único escrito.

Fuentes leídas completas:

- `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md` (148 líneas; §1 líneas 34–50 y §5 líneas 95–105 en detalle).
- `docs/REPORTE-ESTADO-LOTES-2026-12-29.md` (42 líneas; escrito **2026-12-29 12:20**, entregable A).
- `taller-informes/lote-c-d-e-f-2026-12-29/` (7 ficheros, todos **2026-12-29 16:05**):
  `registro_errores.csv/.md`, `MATRIZ-COBERTURA-12x9.csv/.md`, `PILOTO.md`, `feed_antigem.xml`, `piloto.db`.
- `docs/ESPECIFICACION-FEED-SHINKU-2026-12-21.md` (313 líneas, 16.328 bytes, insumo de E).
- Export del chat anterior `Verificaci_n_del_contexto_anterior_20261229_160749.md`
  (34.010 líneas; origen de los artefactos de la tarde en las líneas 33714–33917).

La clave de OpenRouter no se trata en este documento por decisión cerrada del dueño.

## Advertencia previa: la Orden v2.1 original no está en el repo

La **Orden de Trabajo v2.1 del 24-dic-2026** no existe como fichero en el repo. Sobreviven
solo testigos indirectos:

1. `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:6` — «La orden vigente es la Orden de Trabajo
   v2.1 del 24-dic-2026 (turno final del segundo archivo [export])».
2. Tabla de entregables A–H con plazos en `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:38–47`
   y preguntas abiertas §5/§12 en `:97–105`.
3. Índice de epígrafes de la Orden perdida en `docs/CONTEXTO-RECONSTRUIDO-2026-12-24.md:2651–2679`
   (apunta a las líneas 76094–76563 del export original, hoy irrecuperable): §5 FASE 2
   «plantilla de 10 campos» (C), §6 FASE 3 matriz de cobertura (D), §7 FASE 4 feed híbrido
   con 7.1 qué es / 7.2 arquitectura v1.0 / 7.3 piloto / 7.4 optimización (E, F, G).
   **Solo quedan los títulos**: los cuerpos (nombres de campos, ejes, piezas de arquitectura)
   no están en el repo — verificado por búsqueda (`ERR-`, `severidad`: 0 coincidencias de cuerpo).
4. `docs/REPORTE-ESTADO-LOTES-2026-12-29.md:3–6` lo declara expresamente: «La Orden v2.1
   original **no está en el repo** (solo referenciada en `PENDIENTES…` §1/§5); donde el formato
   exacto dependía de su texto, este reporte lo declara en vez de inventarlo».

Por tanto, en cada lote se distingue entre **(a)** lo que la Orden exigía según los testigos
que sobreviven y **(b)** lo que la tarde del 29-dic reconstruyó/inventó el agente.

### Cronología del 29-dic (por qué el reporte de la mañana ya no vale para C/D/F)

| Hora (mtime en disco) | Hecho | Evidencia |
|---|---|---|
| 12:20 | REPORTE (A) declara C/D/E/F/G «NO EXISTE» | `docs/REPORTE-ESTADO-LOTES-2026-12-29.md:24–28` |
| 14:03 | Tracker `SEGUIMIENTO` aún pide al dueño campos/ejes/§5.2/§5.3 para C–F | `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md:35–38` |
| 16:04 | El dueño autoriza en el chat anterior: fuentes = todo FMHY + índices externos (Miyomi) + proyectos abiertos; «el texto de la Orden lo organizadas tú con todos los datos recopilados»; respecto a §5.2+§5.3: «lo autorizo pero amplia mas tu vision… elimina los superfluos y aquellos errados» | Export líneas 33647 (hora) y 33665 |
| 16:05:30–35 | El agente genera C, D y F con el script `gen_lotes_cdf.py` | Export líneas 33714–33901; mtimes de la carpeta |
| 16:05+ | El agente anuncia «reconstruyo la Orden (E incluida)» y **falla por límite del proveedor** antes de escribir la Orden reconstruida ni el documento E | Export líneas 33905, 33909, 33915–33917 |

Consecuencia verificada hoy: `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` —citada como
autoridad en `registro_errores.md:3`, `MATRIZ…md:1` y en el título del XML— **no existe**
(`ls: No such file or directory`). Es una cita colgante: los artefactos existen, su supuesta
fuente normativa no. Y la carpeta se llama `lote-c-d-e-f` pero **no contiene ningún fichero E**
(solo 2 de C + 2 de D + 3 de F). Carpeta además **sin seguimiento en git** (`??` en `git status`).

> Regla aplicada en todo el documento: **existe-generado ≠ entregable-cerrado**. Un artefacto
> generado la tarde del 29-dic con formato reconstruido por el agente no equivale al
> entregable de la Orden original mientras el dueño no confirme la reconstrucción.

---

## Lote C — `registro_errores.csv/.md` (10 campos)

### (a) Qué era exactamente

- **Entregable:** registro de errores/auditoría en dos formatos gemelos, `registro_errores.csv`
  y `registro_errores.md`, con **exactamente 10 campos por fila**.
- **Plazo según la Orden:** **25-dic mediodía** (`PENDIENTES…:42`).
- **Sentido en la Orden:** FASE 2 «Auditoría de errores con registro verificado (plantilla de
  10 campos)» (índice en `CONTEXTO-RECONSTRUIDO:2667`). La definición operativa que sobrevivió
  en el chat del 29-dic por la mañana (export líneas 33600–33605): registro con 10 campos por
  fila, poblado desde errores ya verificados en el workspace (`docs/FALLAS-Y-CONTRAPARCHES.md`,
  issues GitHub, mediciones de censos) con remisiones archivo:línea por fila.
- **Formato/campos:** los **nombres y tipos de los 10 campos vivían solo en la Orden ausente**.
  Ningún testigo del repo los lista (ver (b)).

### (b) Dónde se supera el texto de la Orden

- `REPORTE…:24`: «**Bloqueo de formato**: los 10 nombres de campo están solo en la Orden v2.1,
  ausente del repo. No se inventan campos». `SEGUIMIENTO…:35` pedía al dueño «nombre y tipo de
  cada uno de los 10 campos».
- La tarde del 29-dic el dueño autorizó organizar el texto con los datos recopilados
  (export 33665), y el agente **fijó él mismo** los campos (export línea 33737,
  `CAMPOS=[...]`). Son una reconstrucción razonable, **no** la tabla original recuperada:
  `id · fecha · entidad · app · tipo · severidad · titulo · evidencia · estado · accion`.
  Tampoco constan en la Orden superviviente los vocabularios cerrados de `tipo`/`severidad`/
  `estado`: el CSV usa `bug/ci/rendimiento/infra/...`, severidades `alta/media/baja` y estados
  `abierto/resuelto/documentado`, todo elegido por el agente.
- El encabezado generado afirma que el esquema está «fijado en la Orden reconstruida
  `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`» (`registro_errores.md:3`), pero ese fichero
  nunca se escribió (fallo del proveedor, export 33915). La cita es falsa hoy.

### (c) Estado verificado hoy en disco — EXISTE-GENERADO, no cerrado

| Fichero | Tamaño | Modificado |
|---|---|---|
| `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv` | 4.539 bytes | 2026-12-29 16:05:30 |
| `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md` | 5.334 bytes | 2026-12-29 16:05:30 |

- Cabecera CSV real (10 columnas): `id,fecha,entidad,app,tipo,severidad,titulo,evidencia,estado,accion`.
- **16 filas de datos** `ERR-001`…`ERR-016` (17 líneas con cabecera); todas con ancho 10.
- Estados: `resuelto` 8, `abierto` 6, `documentado` 2. Severidades: `media` 9, `baja` 4, `alta` 3.
- El `.md` (24 líneas) reproduce las mismas 16 filas en tabla.
- El REPORTE de las 12:20 decía «NO EXISTE» (`REPORTE…:24`): correcto entonces, desfasado a las 16:05.

### (d) Qué falta exactamente para cerrar C

1. Confirmación del dueño de que los 10 campos reconstruidos son los de la Orden (o entrega
   de la tabla original) — sin ella el esquema no es auditable contra la Orden.
2. Reparar la cita colgante: escribir por fin `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`
   declarando los criterios de reconstrucción, o retirar la referencia en ambos ficheros.
3. Confirmar el alcance: ¿16 filas bastan o la Orden exigía barrido exhaustivo del workspace?
   Hoy las 16 filas cubren sobre todo errores de **esta** sesión (exports truncados, 404,
   divergencia pieza 06, subagentes caídos…), no un inventario cerrado e independiente.
4. Integrar en git (hoy sin seguimiento).

**Veredicto C:** entregable **generado con formato reconstruido**; pendiente de validación
de formato y de alcance por el dueño. No cerrado.

---

## Lote D — Matriz de cobertura 12×9

### (a) Qué era exactamente

- **Entregable:** matriz de cobertura de **12 filas × 9 columnas** (CSV + vista Markdown).
- **Plazo:** **25-dic mediodía** (`PENDIENTES…:43`).
- **Sentido en la Orden:** FASE 3 «Análisis comparativo de funcionalidades con matriz de
  cobertura verificada» (`CONTEXTO-RECONSTRUIDO:2668`). Definición operativa superviviente
  (export 33607–33612): matriz rellena celda a celda con procedencia (qué censo/fuente
  respalda cada valor), a partir de los 9 censos del Lote B.
- **Formato:** 9 columnas = las 9 entidades canónicas, sí constan: Anizen, Kototoro, ShinKu,
  Appteka Store, FMHY, Wotaku, Miyomi, EverythingMoe, AniPirate (`PENDIENTES…:49–50`).
  Las **12 dimensiones** (filas) vivían solo en la Orden ausente.
- Advertencia de la propia Orden: `armeria/MATRIZ-VERSIONES.json` **no vale** (es de
  versiones). Ese fichero existe (1.775 bytes, 17-dic) pero está explícitamente descartado.

### (b) Dónde se supera el texto de la Orden

- `REPORTE…:33`: «formatos exactos de … D (12×9: ejes) viven solo ahí [en la Orden]».
  `SEGUIMIENTO…:36` pedía al dueño «qué son las 12 filas y las 9 columnas».
- La tarde del 29-dic el agente fijó él mismo las 12 dimensiones (export línea 33767,
  `DIMS=[...]`) y los valores `SI/PARCIAL/NO/SD/#N` (línea 33771). Las 9 entidades sí coinciden
  con las canónicas; las 12 dimensiones y la escala de valores son **reconstrucción**, no
  texto original. El `.md` generado lo presenta como «ejes fijados en la Orden reconstruida»,
  con la misma cita colgante inexistente señalada en C.

### (c) Estado verificado hoy en disco — EXISTE-GENERADO 12×9 real, pero con 44 % de celdas sin datos

| Fichero | Tamaño | Modificado |
|---|---|---|
| `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv` | 5.709 bytes | 2026-12-29 16:05:30 |
| `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md` | 1.351 bytes | 2026-12-29 16:05:30 |

- Cabecera CSV: `dimension,entidad,valor,evidencia` (formato «largo»: una fila por celda).
- **Verificación dimensional: SÍ es 12×9 de verdad.** 108 filas de datos = 12 dimensiones ×
  9 entidades, sin huecos ni duplicados de par (dimensión, entidad).
  Dimensiones (12): Fuentes y contenido; Extensiones y plugins; Lector / reproductor;
  Descargas y offline; Sync y backup; Trackers y seguimiento; Descubrimiento y feed;
  Personalización y temas; Privacidad y seguridad; Rendimiento; Accesibilidad;
  Documentación y comunidad.
- Valores: `SI` 40, `SD` (sin datos) **48**, `NO` 9, `PARCIAL` 5, `#N` (issue abierto) 6.
  Es decir, **48 de 108 celdas (44 %) están sin verificar (`SD`)**.
- Desglose `SD`: las 3 entidades sin cosecha (wotaku, everythingmoe, anipirate) aportan
  36 `SD` (12×3, columna entera); las otras 12 `SD` están dentro de entidades censadas
  (appteka 5, fmhy 2, miyomi 2, anizen/kototoro/shinku 1). La fila Accesibilidad es
  `SD` en las 9 entidades.
- Evidencia declarada por celda: `censos B 632c341` ×66, `sin cosecha (declarado)` ×36,
  `issue abierto (ver matriz)` ×6. Los 9 censos B existen en
  `taller-informes/censos-2026-12-29/` (`censo_<app>.md` ×9 + `censos_resumen.csv`), pero
  3 están declarados vacíos/sin cosecha, de ahí las columnas `SD`.

### (d) Qué falta exactamente para cerrar D

1. Confirmación del dueño de las 12 dimensiones reconstruidas (o de las originales).
2. Cosecha real de Wotaku/EverythingMoe/AniPirate para sustituir las 36 celdas `SD`
   (mismo hueco ya registrado como `ERR-011` en el propio Lote C).
3. Datos verificados para las 12 `SD` restantes y para la fila Accesibilidad, o aceptación
   expresa del dueño de mantenerlas como `SD` declarado.
4. Resolución posterior de las 6 celdas `#N` cuando cierren sus issues.
5. Reparar la cita a la Orden reconstruida inexistente e integrar en git.

**Veredicto D:** matriz **estructuralmente 12×9 correcta y generada**, sustantivamente
incompleta (44 % sin datos) y con ejes reconstruidos sin validar. No cerrada.

---

## Lote E — Arquitectura del feed híbrido v1.0

### (a) Qué era exactamente

- **Entregable:** el **documento de arquitectura del feed híbrido v1.0** (fuentes + reglas de
  mezcla/deduplicación, «pieza por pieza»).
- **Plazo:** **24-dic noche** (`PENDIENTES…:44`) — el más temprano de C–H y por tanto el
  más vencido.
- **Sentido en la Orden:** FASE 4, §7.1–7.2: qué es el feed híbrido y su arquitectura
  propuesta v1.0 (`CONTEXTO-RECONSTRUIDO:2669–2671`). Definición operativa superviviente
  (export 33614–33619): documento que deriva de la especificación del 21-dic, sin inventar
  fuentes nuevas, a la espera solo del OK del dueño a las fuentes base.
- **Insumo declarado (no es el entregable):** `docs/ESPECIFICACION-FEED-SHINKU-2026-12-21.md`
  (16.328 bytes, 313 líneas, Rev. 2 del 21-dic). Ojo: esa especificación trata del **feed de
  ShinKu en solitario** (perfil de contenido + filtros «sin dato» + recomendación explicable;
  7 ADR, modelo SQLDelight/JSON), no de un feed **híbrido** multi-fuente/multi-entidad con
  índices externos (FMHY, Miyomi…). Sirve de base, pero E exigía un documento nuevo.

### (b) Dónde se supera el texto de la Orden

- El contenido exigido («pieza por pieza»: qué piezas componían la v1.0) vivía en la Orden
  ausente (§7.2, índice en `CONTEXTO-RECONSTRUIDO:2671`); ningún testigo lo reproduce.
- `PENDIENTES…:44` y `REPORTE…:26` son coincidentes: E **NO EXISTE** y la especificación
  del 21-dic es solo «insumo».
- La tarde del 29-dic el agente prometió E por partida doble —«Reconstruyo la Orden desde
  los datos verificados» (export 33905) y «reconstruyo la Orden (E incluida)» (export 33909)—
  pero el script generado (`gen_lotes_cdf.py`, export 33714) solo implementa C, D y F, y el
  turno murió por límite gratuito del proveedor (export 33915–33917) **antes** de escribir
  ni la Orden reconstruida ni el documento E. La promesa quedó sin artefacto.

### (c) Estado verificado hoy en disco — NO EXISTE

- La carpeta `taller-informes/lote-c-d-e-f-2026-12-29/` contiene **0 ficheros de E**:
  solo los 2 de C, los 2 de D y los 3 de F listados en la tabla cronológica. El nombre
  `lote-c-d-e-f` induce a error: E no está dentro.
- Búsqueda en `docs/` y `taller-informes/` por `*ARQUITECTURA*`, `*ORDEN*`, `*FEED*HIBRID*`:
  **0 resultados hoy** (el `ls` de `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` devuelve
  «No such file or directory»). Las únicas menciones a «feed híbrido» en el repo son las de
  `PENDIENTES…:44`, `REPORTE…:26` y el índice de `CONTEXTO-RECONSTRUIDO:2652–2672`.
- Lo único que existe de E es su **insumo**: `docs/ESPECIFICACION-FEED-SHINKU-2026-12-21.md`.

### (d) Qué falta exactamente para cerrar E

1. **Escribir el documento** de arquitectura v1.0 (fuentes autorizadas el 29-dic: FMHY
   completo + índices externos tipo Miyomi + proyectos abiertos, export 33665; reglas de
   mezcla/deduplicación derivadas de la especificación del 21-dic y de lo ya aplicado en F),
   declarando que es reconstruido — o que el dueño facilite el texto original de §7.2.
2. Escribir también (o retirar la cita a) `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`.
3. Decisión del dueño sobre si la arquitectura híbrida multi-índice sustituye o se suma al
   alcance original de ShinKu-solo de la especificación insumo.

**Veredicto E:** **no generado**. Es el único de C–F del que ni siquiera existe artefacto
de la tarde; el nombre de la carpeta no debe leerse como entrega.

---

## Lote F — Piloto del feed + `feed_antigem.xml` + SQLite

### (a) Qué era exactamente

- **Entregable:** el piloto funcionando —un `feed_antigem.xml` generado y una base SQLite
  que lo consume— con su primera corrida y conteos de comprobación.
- **Plazo:** **27-dic** (`PENDIENTES…:45`).
- **Sentido en la Orden:** FASE 4, §7.3 «Piloto del feed híbrido (alcance cerrado y
  alcanzable)» (`CONTEXTO-RECONSTRUIDO:2672`).
- **Formato:** el esquema exacto del XML y de la SQLite vivía en la Orden ausente. Los dos
  insumos que lo bloqueaban (preguntas §5.2/§5.3 de la Orden, `PENDIENTES…:98–99`):
  §5.2 fuentes aprobadas más allá de las verificadas y §5.3 exportación OPML/JSON de series
  seguidas o lista anonimizada de ejemplo. Definición operativa superviviente en export
  33621–33627.

### (b) Dónde se supera el texto de la Orden

- Por la mañana F estaba bloqueado dos veces: sin texto de la Orden y sin respuestas
  §5.2/§5.3 (`REPORTE…:27`). La tarde del 29-dic el dueño **sí respondió §5.2+§5.3 en
  sentido amplio** (export 33665: todo FMHY + índices como Miyomi + proyectos abiertos,
  eliminar superfluos y erróneos), lo que desbloqueó la generación.
- Pero la **interpretación concreta es del agente** y no verificable contra la Orden:
  (1) el «feed» se materializó como OPML de **repos GitHub** agrupados por fuente, no como
  feed de series seguidas del usuario (§5.3 pedía OPML/JSON de series o lista anonimizada:
  no se usó ninguna entrada personal, se sustituyó por índices de repos);
  (2) reglas de normalización/deduplicación (owner/repo en minúsculas sin `.git`), esquema
  SQLite (`repos` + `corrida`) y agrupación por fuente: elecciones del script
  (export 33800–33861). El propio XML se titula «(Orden v2.1 reconstruida)», con la cita
  colgante ya señalada.

### (c) Estado verificado hoy en disco — EXISTE-GENERADO y parseable, con verificaciones pendientes declaradas

| Fichero | Tamaño | Modificado | Verificación hoy |
|---|---|---|---|
| `taller-informes/lote-c-d-e-f-2026-12-29/feed_antigem.xml` | 1.838.193 bytes | 2026-12-29 16:05:35 | XML válido, OPML 2.0, parsea OK |
| `taller-informes/lote-c-d-e-f-2026-12-29/piloto.db` | 1.040.384 bytes | 2026-12-29 16:05:33 | SQLite, `integrity_check = ok` |
| `taller-informes/lote-c-d-e-f-2026-12-29/PILOTO.md` | 964 bytes | 2026-12-29 16:05:35 | 10 líneas |

- `feed_antigem.xml`: raíz `opml version=2.0`; título «Feed Antigem - piloto F (Orden v2.1
  reconstruida)», `dateCreated 2026-12-29`. Cuatro categorías con sus repos:
  **miyomi 174, fmhy 4.802, megacenso 5.532, appteka 959** = **11.467 outlines ho­ja**
  (+4 categorías = 11.471 outlines totales). Cada hoja: `type=github-repo`,
  `xmlUrl/htmlUrl = https://github.com/<owner>/<repo>`.
- `piloto.db`: tabla `repos(repo PK, display, fuentes)` con **11.113 filas** (repos únicos
  deduplicados) y tabla `corrida` con 1 fila: `(2026-12-29, 11113, 3)`. 236 repos aparecen
  en más de una fuente; por eso el XML (agrupado, sin deduplicar entre categorías) muestra
  11.467 hojas frente a 11.113 únicos (354 duplicados entre categorías).
- Excluidos por 404 verificado el 2026-12-29 (`cranci1/sora`, `kodjodevf/mangayomi`,
  `kodjodevf/mihon`): aplicados en la generación (no están en la DB ni en el XML), como
  pedía la autorización de eliminar lo erróneo. Superfluos eliminados según `PILOTO.md:8`:
  snapshot Miyomi sync22 del 22-dic (sustituido por API viva, 191 apps) y las 3 entidades
  sin cosecha fuera del piloto.
- El propio `PILOTO.md:10` declara lo pendiente: «Verificaciones pendientes de la Orden
  para el piloto completo: dispositivo y reproduccion de reportes (Kotlin retirado de este
  entorno)». Es decir, el artefacto no se declara completo ni a sí mismo.

### (d) Qué falta exactamente para cerrar F

1. Confirmación del dueño de que la interpretación «feed de repos por índices» satisface el
   §5.3 original (series seguidas / lista anonimizada), o entrega de esa entrada.
2. Las dos verificaciones de la Orden (dispositivo y reproducción de reportes), imposibles
   en este entorno sin Kotlin: requieren entorno/dispositivo ajeno o renuncia expresa.
3. Decisión sobre la duplicación entre categorías (11.467 hojas vs 11.113 únicos) si el
   piloto debía ser una lista única deduplicada.
4. Reparar la cita «Orden v2.1 reconstruida» (fichero inexistente) e integrar en git.

**Veredicto F:** piloto **generado, válido y con conteos reproducibles**
(11.113 únicos), pero **no cerrado**: formato reconstruido sin validar contra la Orden y
con las verificaciones de dispositivo/reproducción expresamente pendientes.

---

## Lote G — Informe de optimización (≥3 antes/después)

### (a) Qué era exactamente

- **Entregable:** informe de optimización con **al menos 3 mediciones antes/después**.
- **Plazo:** **29-dic** (hoy) (`PENDIENTES…:46`).
- **Sentido en la Orden:** FASE 4, §7.4 «Optimización (la segunda mitad del trabajo
  laborioso)» (`CONTEXTO-RECONSTRUIDO:2673`). Sin builds/benchmarks no hay «antes/después»
  medible: el entregable exigía medición real en un entorno con toolchain.

### (b) Dónde se supera el texto de la Orden

- Aquí no hubo reconstrucción: el hecho nuevo es externo a la Orden. El dueño **retiró
  Kotlin de este entorno el 29-dic** (`REPORTE…:14,28`). Sin compilación no existen
  mediciones antes/después producibles aquí, y fabricar cifras fue expresamente rechazado:
  «Se declara imposible-aquí en vez de fabricar cifras» (`REPORTE…:28`).
- `SEGUIMIENTO…:38` lo registra como decisión: «**Retirado por orden del dueño (29-dic):
  Kotlin fuera de este entorno.** No se toca», y el resumen al dueño en el export
  (línea 33633) lo repite: «G: retirado por tu orden (sin Kotlin no hay antes/después
  medibles aquí)».

### (c) Estado verificado hoy en disco — NO EXISTE (retirado, no fabricado)

- Ningún informe de optimización en `docs/` ni en `taller-informes/` (búsqueda por nombre
  `*OPTIMI*`: 0 resultados). El REPORTE de las 12:20 ya lo declaraba «NO EXISTE y no producible
  en este entorno» (`REPORTE…:28`) y **nada posterior lo ha cambiado**: a diferencia de C/D/F,
  por la tarde no se generó ningún artefacto G.

### (d) Qué falta exactamente para cerrar G

1. Nada que generar en este entorno. Para cerrar administrativamente basta que el Informe
   de cierre (H, 31-dic) lo registre como **retirado por decisión del dueño del 29-dic**,
   no como pendiente disfrazado.
2. Solo si el dueño lo reabre: reprogramar G a un entorno con toolchain (Kotlin/builds) y
   producir ahí las ≥3 mediciones antes/después. La fecha de la Orden (hoy, 29-dic) ya
   venció sin él.

**Veredicto G:** **no entregado y no entregable aquí**; estado correcto = retirado por el
dueño, pendiente solo de constancia en H.

---

## Lote H — Informe de cierre del ciclo

### (a) Qué era exactamente

- **Entregable:** informe de cierre del ciclo (estado final de A–G).
- **Plazo:** **31-dic** (`PENDIENTES…:47`) — **futuro** respecto a hoy (29-dic): faltan 2 días.
- **Sentido:** es el entregable de síntesis de la Orden; su inventario previo ya existe en
  el Lote A (`docs/REPORTE-ESTADO-LOTES-2026-12-29.md`) más el tracker
  `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md`.

### (b) Dónde se supera el texto de la Orden

- El formato exacto del informe de cierre también vivía en la Orden ausente (§8 entregables
  reales / §9 criterios de aceptación, índice en `CONTEXTO-RECONSTRUIDO:2675–2676`); ningún
  testigo superviviente lo detalla. `REPORTE…:29` lo trata como «pre-inventario» honesto
  en vez de inventar formato, y `SEGUIMIENTO…:39` fija su fuente: «Se escribe el 31-dic con
  este tracker + Lote A (`f62f8cd`) como inventario».

### (c) Estado verificado hoy en disco — Aún no toca (sin documento, sin vencer)

- No existe ningún informe de cierre del ciclo con fecha 31-dic en el repo (búsqueda por
  `*CIERRE*CICLO*`: 0 ficheros de la Orden; los `CIERRE-*` existentes son de presupuestos
  editoriales ajenos). Correcto: su plazo es pasado mañana.
- Pre-inventario disponible hoy: `REPORTE…` (A, 12:20) + `SEGUIMIENTO…` (tracker 14:03) +
  este documento (estado C–H de las 16:05).

### (d) Qué falta exactamente para cerrar H

1. Escribirlo el **31-dic** con el estado final real de A–G a esa fecha (en particular:
   validación o no de las reconstrucciones de C/D/F, documento E, y constancia de G retirado).
2. Nada más está bloqueado «en secreto»: H es simplemente futuro.

**Veredicto H:** **no vencido**; pendiente legítimo por fecha, no por bloqueo.

---

## Resumen (una línea por lote)

| Lote | Qué era (plazo Orden) | Estado real hoy, 29-dic tarde |
|---|---|---|
| C | `registro_errores.csv/.md`, 10 campos (25-dic) | Generado 16:05 con 10 campos reconstruidos y 16 filas; formato y alcance **sin validar** contra la Orden ausente. |
| D | Matriz de cobertura 12×9 (25-dic) | Generada 16:05, **12×9 real (108 celdas)** pero 48 `SD` (44 %) y ejes reconstruidos sin validar. |
| E | Arquitectura del feed híbrido v1.0 (24-dic noche) | **No existe ningún documento** (carpeta `lote-c-d-e-f` sin E; prometido y perdido por el fallo del proveedor); solo queda el insumo del 21-dic. |
| F | Piloto + `feed_antigem.xml` + SQLite (27-dic) | Generado 16:05 y válido: OPML con 11.467 repos por fuente y SQLite con 11.113 únicos; verificaciones de dispositivo/reproducción **pendientes declaradas**. |
| G | Informe de optimización ≥3 antes/después (29-dic) | **Retirado por el dueño** al retirar Kotlin de este entorno; no fabricado, solo falta su constancia en H. |
| H | Informe de cierre del ciclo (31-dic) | **No vencido**: se escribe el 31-dic con A + tracker como inventario. |

Nota final: el `NO EXISTE` del REPORTE de las 12:20 sigue siendo correcto para E y G,
está superado como hecho material (aunque no como cierre) para C, D y F desde las 16:05,
y para H era —y sigue siendo— un futuro legítimo. La Orden reconstruida citada por los
artefactos de la tarde nunca llegó a escribirse: hasta que se escriba o se confirme la
reconstrucción, C, D y F son artefactos generados, no entregables cerrados.

---

## Corrección de alcance 2026-12-29 (añadida al final; no reescribe lo anterior)

Decisión del dueño del **2026-12-29**: las definiciones de E y F de las secciones
anteriores quedan **corregidas** en este alcance (el resto del documento no se toca):

> E (arquitectura del feed híbrido v1.0) y F (piloto del feed) **no** eran solo para
> Miyomi ni solo para AniZen/ShinKu: son **sugerencias para mejorar los feeds de
> ShinKu, AniZen, Yugen y Kototoro**, analizando **cada app encontrada en las páginas
> anteriores** (todas las fuentes del censo/piloto, no solo Miyomi), eligiendo las
> que tienen opciones de feed de novedades o de sugerencias, haciéndoles **análisis
> estático** y combinando lo mejor de cada una.

Consecuencias para el estado registrado arriba:

- **Lote E:** el veredicto «no existe ningún documento» (sección Lote E) queda
  superado como hecho material por
  `taller-informes/feed-arquitectura-E-2026-12-29.md` (generado hoy con el alcance
  corregido: método de detección S1–S5, muestra de 8 apps, análisis estático con
  `ruta:línea` de las 4 destino, elementos combinados, arquitectura v1.0 y mejoras
  por app con issues rectores). Sigue pendiente la validación del dueño y la
  decisión sobre la Orden reconstruida citada antes (sección Lote E, apartados b/d).
- **Lote F:** el veredicto «generado, válido y con conteos reproducibles, pero no
  cerrado» se mantiene y se precisa en
  `taller-informes/feed-piloto-F-revision-2026-12-29.md`: el piloto sirve tal cual
  como registro de índices deduplicado (11.113 únicos, DB íntegra, 3 excluidos por
  404 — re-verificado hoy) y **no** como feed de novedades consumible por las 4 apps;
  falta todo lo de tipos A/B/C de la arquitectura E y la cosecha o renuncia expresa
  de Wotaku/EverythingMoe/AniPirate.
- **Issues ya abiertos que no deben duplicarse** (verificados hoy con `gh`):
  ShinKu #139 (News RSS/Atom), #88 (perfil), #127 (calendario); AniZen #153 (News),
  #142 (perfil), #156 (calendario); Kototoro #1304 (News Hub), #1197 (perfil);
  Yugen #80 (News, upstream Project-DeepSync/Yugen), #77 (calendario).
- **Sin cambios** en C, D, G y H: esta corrección solo redefine E y F.

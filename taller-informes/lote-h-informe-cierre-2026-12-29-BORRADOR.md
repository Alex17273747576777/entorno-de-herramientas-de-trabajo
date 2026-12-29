# Lote H · Informe de cierre del ciclo (Orden v2.1) — BORRADOR

> **ESTADO: BORRADOR provisional, no publicado — integrado con los valores
> finales de C/D.** Creado el 2026-12-29 (PASO 10) y actualizado ese mismo día
> tras la corrección de C/D ya entregada en disco.
> Plazo del Lote H en la Orden: **31-dic** (`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:47`).
> Sigue como borrador únicamente por los pendientes provisionales reales del
> Anexo C (Orden v2.1 oficial ausente; 62 celdas `SD` sin evidencia; alcance
> de las 16 filas de C) y por la aprobación del dueño para publicar.
> **Commit local autorizado por el dueño el 2026-12-29; sin push.**
> **Aprobación del dueño registrada el 2026-12-29:** el dueño aprobó el
> vocabulario provisional de la Orden/C/D el 2026-12-29 a las 17:33, por lo
> que P-01 queda cerrado solo en su vertiente de confirmación del vocabulario
> y sigue abierto únicamente por la Orden v2.1 oficial ausente (Anexo C).
>
> ⚠️ **ACLARACIÓN PROVISIONAL VISIBLE — Orden v2.1 oficial:** la Orden de Trabajo v2.1
> oficial **no apareció en todo el entorno** (solo referenciada en
> `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md` §1/§5 y declarada ausente en
> `docs/REPORTE-ESTADO-LOTES-2026-12-29.md:4-6`). La Orden reconstruida
> (`docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`, banner `ACLARACIÓN PROVISIONAL`
> en su línea 3) se reconstruyó solo desde fuentes vivas citadas, con huecos
> declarados en su §7. El **formato y el vocabulario** usados en los lotes C y D
> quedan fijados allí como reconstrucción provisional **cerrada** — C: 10 campos
> y enums de su §4; D: 12 dimensiones reconstruidas, 9 entidades canónicas y
> valores cerrados `{SI, PARCIAL, NO, SD}` de su §5 (`#N` ya no es un valor de
> celda: vive en la evidencia) — y seguirán vigentes **solo hasta que aparezca
> la Orden oficial** o el dueño confirme por escrito la reconstrucción. Ningún
> valor reconstruido se presenta aquí como texto original de la Orden.
>
> **Ámbito de este documento:** único fichero escrito en esta integración. La Orden
> reconstruida, `registro_errores*`, `MATRIZ-COBERTURA-12x9*` y la propuesta
> Kototoro **no** se tocan aquí: se leen en su estado final de disco del
> 2026-12-29 como insumo (ver Anexo C).

**Foto final integrada (re-medida en disco el 2026-12-29 tras la corrección de
C/D):** Lote C = 16 filas × 10 campos **sin cambio de valores** (resuelto 8 ·
abierto 6 · documentado 2), con enums cerrados provisionales de la Orden §4 y
banner provisional en `registro_errores.md:3`; Lote D = 108 celdas 12×9 solo
`{SI, PARCIAL, NO, SD}`: **SI 28 · PARCIAL 11 · NO 7 · SD 62 · `#N` como valor 0**.
Antes→después de D (histórico de la foto provisional anterior de este
borrador): SI 40 · PARCIAL 5 · NO 9 · SD 48 · `#N` 6 → SI 28 · PARCIAL 11 ·
NO 7 · SD 62 · `#N` 0 (las 6 referencias `#N` pasaron a la evidencia como
`PARCIAL`; +14 `SD` por degradación ante falta de evidencia funcional —los
censos B `632c341` prueban catálogos/forks, no dimensiones—). La Orden
reconstruida existe completa (15.226 bytes, 100 líneas, 17:10:07): §4/§5
fijan el vocabulario provisional cerrado, §7 declara los huecos y §8 declara
validación 28/28, contrastada por re-parseo propio en esta integración
(Anexo D). Detalle y método: §1, §2, §3 y Anexo A.4; pruebas: Anexo D.

---

## Índice

1. [Resumen ejecutivo](#1--resumen-ejecutivo)
2. [Detalle de errores corregidos](#2--detalle-de-errores-corregidos)
3. [Matriz actualizada con leyenda](#3--matriz-actualizada-con-leyenda)
4. [Documentos de soporte](#4--documentos-de-soporte)
5. [Conclusiones y recomendaciones](#5--conclusiones-y-recomendaciones)
- [Anexo A · Metodología](#anexo-a--metodología)
- [Anexo B · Registro de cambios del borrador](#anexo-b--registro-de-cambios-del-borrador)
- [Anexo C · Huecos C/D cerrados y pendientes provisionales reales](#anexo-c--huecos-cd-cerrados-y-pendientes-provisionales-reales)
- [Anexo D · Checklist de revisión y resultados de pruebas](#anexo-d--checklist-de-revisión-y-resultados-de-pruebas)

---

## 1 · Resumen ejecutivo

**Qué es este documento.** Borrador del informe de cierre del ciclo de la Orden de
Trabajo v2.1 (Lote H, plazo 31-dic según
`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:47`), creado el 2026-12-29 y aquí
integrado con los valores finales de C/D ya entregados (PASO 10 de la misión
previa, estado **6/10** declarado por Jarvis al delegar la tarea de creación,
con los pasos 6, 8, 9 y 10 como frentes abiertos en ese momento; el paso 10 es
esta integración final del borrador). Aclaración de método: en el
repo **no se localizó ningún acta con el marcador «6/10»** (búsqueda del
2026-12-29 en `docs/` y `taller-informes/`: 0 coincidencias), así que ese estado
se registra aquí como insumo fechado de la delegación, no como hecho verificado
en disco, y no se inventa el contenido de los pasos 6, 8 y 9.

**Estado real de los lotes A–H tras la corrección de C/D (2026-12-29), re-medido en esta integración:**

| Lote | Qué era (plazo Orden) | Estado verificado en disco el 2026-12-29 |
|---|---|---|
| A | Reporte de Estado de Lotes (24-dic 14:00) | Existe: `docs/REPORTE-ESTADO-LOTES-2026-12-29.md` (4.549 bytes, 42 líneas, 12:20). Vencido 5 días al escribirse; su «NO EXISTE» de C/D/F quedó superado como hecho material a las 16:05 (ver cronología en Anexo A) |
| B | 9 censos + `censos_resumen.csv` (25-dic mediodía) | Existe en `taller-informes/censos-2026-12-29/` (9 `censo_<app>.md` + resumen, commit `632c341`). 6 entidades con datos (anizen 19, kototoro 50, shinku 6, appteka 1.065, miyomi 191, fmhy «ver INFORME 23-dic») y **3 sin cosecha** (wotaku/everythingmoe/anipirate = 0 filas); faltan las 3 verificaciones de la Orden (dispositivo, descargas, reproducción de reportes) |
| C | `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv` y su gemelo `.md`, 10 campos (25-dic mediodía) | **Existe-corregido, vocabulario cerrado provisional**: 16 filas `ERR-001`…`ERR-016` × 10 campos **sin cambio de valores** (resuelto 8 · abierto 6 · documentado 2), enums cerrados de la Orden reconstruida §4 (`tipo` 11 valores incl. `premisa-obsoleta`; `severidad` baja/media/alta/critica; `estado` abierto/resuelto/documentado) y banner provisional en `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md:3`; pendiente solo el alcance según la Orden §7.2 y la oficial (detalle en §2 y Anexo C) |
| D | Matriz de cobertura 12×9 (25-dic mediodía) | **Existe-corregida, valores cerrados**: 108 celdas 12×9 (12×9 sin duplicados) solo `{SI, PARCIAL, NO, SD}`: **SI 28 · PARCIAL 11 · NO 7 · SD 62 (57,4 %)** y `#N` como valor 0 (histórico antes: SI 40 · PARCIAL 5 · NO 9 · SD 48 · `#N` 6); ejes reconstruidos provisionales de la Orden §5, con evidencia por celda en el CSV (detalle en §3 y Anexo C) |
| E | Arquitectura del feed híbrido v1.0 (24-dic noche) | Existe con el **alcance corregido** por el dueño: `taller-informes/feed-arquitectura-E-2026-12-29.md` (32.653 bytes, 460 líneas, 16:49): sugerencias para mejorar los feeds de ShinKu, AniZen, Yugen y Kototoro desde todas las fuentes, con análisis estático de una muestra de 8 apps. Pendiente solo la validación del dueño |
| F | Piloto del feed + `feed_antigem.xml` + SQLite (27-dic) | Existe-generado y re-verificado: OPML válido con 11.467 hojas (11.471 outlines) y SQLite íntegra con **11.113 repos únicos**; sirve como registro de índices, **no** como feed de novedades consumible por las 4 apps destino (`taller-informes/feed-piloto-F-revision-2026-12-29.md`, §6) |
| G | Informe de optimización ≥3 antes/después (29-dic) | **Retirado por decisión del dueño** al retirar Kotlin de este entorno; no fabricado. Solo falta su constancia aquí, que es esta fila |
| H | Informe de cierre del ciclo (31-dic) | **Este borrador integrado**: no vencido (plazo futuro); completo en estructura y redacción, con los valores finales de C/D del 2026-12-29 ya incorporados en §1–§3, provisional solo por los pendientes reales del Anexo C y por la aprobación del dueño |

**Regla que gobierna todo el cierre:** *existe-generado ≠ entregable-cerrado*
(`taller-informes/lotes-C-H-exactos-2026-12-29.md:57-59`). Un artefacto generado
la tarde del 29-dic con formato reconstruido por el agente —hoy adoptado como
vocabulario cerrado **provisional** en los §4/§5 de la Orden reconstruida y
validado en su §8 (validación contrastada por re-parseo propio, Anexo D)— no
equivale al entregable de la Orden original mientras la oficial siga ausente
y el dueño no confirme la reconstrucción.

**Hechos de alcance que el cierre debe respetar** (verificados hoy):

- Kototoro es lector multiplataforma de **manga, novela y vídeo**
  (`taller-informes/Kototoro.md:7-8`); ShinKu es **solo manga**
  (`taller-informes/ShinKu.md:7-8`); AniZen es **solo vídeo** — por eso los
  issues #154 (OPDS-manga) y #159 (hide-forever de páginas), que presuponían un
  lector manga inexistente, se cerraron por alcance y constan como ERR-002
  (§2). El error de alcance #154/#159 ya estaba registrado antes de este borrador.
- E y F **no** son solo para Miyomi ni solo para AniZen/ShinKu: son sugerencias
  para mejorar los feeds de **ShinKu, AniZen, Yugen y Kototoro** analizando
  cada app de las fuentes del censo/piloto (corrección de alcance del dueño,
  `taller-informes/lotes-C-H-exactos-2026-12-29.md:414-446`).
- `gh` está autenticado como `Alex17273747576777` (verificado hoy con
  `gh auth status`); no se ha abierto, editado ni comentado ningún issue en
  esta tarea, y no hay commit ni push: los cambios quedan en el árbol para revisión.

## 2 · Detalle de errores corregidos

**Fuente final medida en esta integración:**
`taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv` (4.539 bytes,
17 líneas = 1 cabecera + **16 filas de datos**, mtime 2026-12-29 16:05:30: la
normalización no cambió ningún valor, por eso conserva ese mtime) y su gemelo
`taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md` (7.083 bytes,
35 líneas, mtime 17:09:40, banner provisional en su línea 3 y vocabulario
cerrado en su línea 5; mismas 16 filas en tabla). Cabecera CSV real (10 campos):
`id, fecha, entidad, app, tipo, severidad, titulo, evidencia, estado, accion`.
Las 16 filas tienen ancho 10 (verificado por parseo CSV propio, Anexo D).

**Reparto final (sin cambio de valores antes→después: la corrección no
renombró ninguna fila; mapeo 1:1 a los enums cerrados de la Orden §4):**

- Por `estado`: **resuelto 8 · abierto 6 · documentado 2** (suma 16).
- Por `severidad`: **media 9 · baja 4 · alta 3** (suma 16; `critica` pertenece
  al enum cerrado pero tiene 0 usos actuales).
- Por `tipo`: bug 2, ci 2, calidad-dato 2, dato-obsoleto 2, infra 2,
  error-proceso 1, rendimiento 1, dato-erroneo 1, hueco-dato 1,
  divergencia-copias 1, premisa-obsoleta 1 (suma 16; los 11 valores del enum
  están en uso).

> Ojo: «resuelto» aquí es el valor del campo `estado` en el esquema
> **reconstruido cerrado provisional** (Orden §4; `registro_errores.md:5`); no
> significa lote cerrado como entregable de la Orden original ni validación
> del dueño. Los vocabularios quedaron cerrados como reconstrucción en la
> corrección (C-HUECO-01/02 resueltos en el Anexo C); su provisionalidad
> residual frente a la Orden oficial es el pendiente P-01 del Anexo C.

| ID | Título (resumen) | Sev. | Estado final (CSV) | Corrección / acción registrada en la fila |
|---|---|---|---|---|
| ERR-001 | AniZen: extensiones instaladas marcadas «Orphaned» (Nox Anime 14.x) | alta | abierto | Diagnóstico con `ruta:línea` e issue #163; pendiente decidir re-trust/successor-mapping y prueba de reinstalación del reportero |
| ERR-002 | Issues #154/#159 de AniZen presuponían lector manga inexistente (app solo vídeo) | media | resuelto | **Corregido por alcance**: issues cerrados con comentario el 2026-12-29; alcance registrado. Es el error #154/#159 ya conocido, integrado en el lote C |
| ERR-003 | AniZen: CI sin ejecución de tests (98 tests JVM declarados, 0 runs) | alta | abierto | Issue #134 ya abierto (no duplicar); hacer correr la suite en CI |
| ERR-004 | AniZen: detekt declara baseline inexistente | media | abierto | Issue #136 ya abierto; crear baseline o quitar la referencia |
| ERR-005 | AniZen: `baseline-prof.txt` de otro paquete (5.485 clases ajenas) | media | abierto | Issue #135 ya abierto; regenerar o eliminar baseline |
| ERR-006 | ShinKu: subpáginas recortadas incorrectamente (reporte de tercero, v2.8.15) | media | abierto | Issue #106 de tercero; mantenedor, no regresión de esta sesión |
| ERR-007 | Export del chat: 17 salidas truncadas irrecuperables | media | documentado | Aceptado por el dueño: barrido estructural en su lugar; contenido no reconstruible |
| ERR-008 | Export: ids de sesión truncados en origen | baja | documentado | Declarado en el informe final de aquella misión; no reconstruible |
| ERR-009 | Repos 404 en resúmenes previos (`kodjodevf/mangayomi`, `kodjodevf/mihon`, `cranci1/Sora`) | media | resuelto | **Corregido**: los tres devuelven 404 (verificado 2026-12-29) y fueron excluidos del piloto F y de fuentes |
| ERR-010 | Memoria decía «320/416 sin commitear» cuando el JSON ya tenía 416 | baja | resuelto | Dato corregido en el Lote A (`f62f8cd`); re-corrida 29-dic: 416/416, 0 pendientes |
| ERR-011 | Wotaku/EverythingMoe/AniPirate sin cosecha estructurada | media | abierto | **Hueco vivo**: cosechar con fuente aprobada antes de cualquier fila; es la causa directa de 36 de las 62 celdas `SD` finales de la matriz D (§3) |
| ERR-012 | Yugen: clon sin `.git` con parches aplicados, sin build verificado | media | resuelto | Baseline git local `e3f608e` (2.719 ficheros); **build no verificable** (Kotlin retirado) — el «resuelto» cubre el git, no el build; la fila quedó sin cambio de redacción en la corrección (ver C-HUECO-04 en el Anexo C) |
| ERR-013 | Pieza 06: dos copias divergentes | alta | resuelto | Fast-forward ejecutado 2026-12-29 (copia idéntica a cierre, diff 0); deduplicación editorial no aplica (etiquetas estructurales), validado VERDE ×3 |
| ERR-014 | Premisa «kotlinc/d8 ausentes» quedó como pendiente obsoleto | baja | resuelto | Premisa cerrada por orden del dueño (Kotlin retirado de este entorno); no reabrir sin orden nueva |
| ERR-015 | Snapshot Miyomi sync22 (22-dic) usado como catálogo | baja | resuelto | Sustituido por la API viva (191 apps, 2026-12-29); sync22 conservado solo como histórico |
| ERR-016 | 7 auditorías de subagentes Claude fallaron («Not logged in») sin reporte | media | resuelto | Aceptado por el dueño: barrido estructural propio en su lugar |

**Lectura de cierre de esta sección.** De las 16 filas, 6 siguen **abiertas**
(ERR-001, ERR-003, ERR-004, ERR-005, ERR-006, ERR-011): cinco dependen de
mantenedores/issues ya abiertos y una (ERR-011) es el hueco de datos que
también deja 36 de las 62 celdas `SD` finales de la matriz D sin cosecha
(el resto son `SD` declarados por falta de evidencia funcional, §3). Como
validación formal, la corrección deja C-HUECO-01…04 cerrados (Anexo C: Orden
§8, validación 28/28 contrastada por re-parseo propio), con las salvedades
literales por fila citadas arriba; ninguna fila se da por cerrada como
entregable de la Orden original hasta que aparezca la oficial o el dueño
confirme la reconstrucción (pendientes P-01 y P-03 del Anexo C).

## 3 · Matriz actualizada con leyenda

**Fuente final medida en esta integración:**
`taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv`
(12.411 bytes, 109 líneas = 1 cabecera `dimension,entidad,valor,evidencia` +
**108 filas de datos**, mtime 2026-12-29 17:09:24) y su vista
`taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md`
(3.871 bytes, 31 líneas, mtime 17:09:35, 12 filas de dimensiones).
Verificación dimensional ejecutada en esta integración:
**108 pares (dimensión, entidad) únicos, 0 duplicados** (108 = 12 × 9), y la
vista Markdown coincide celda a celda con el CSV (**0 diferencias**, Anexo D).

**Leyenda de valores — conjunto cerrado** (declarado en
`taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md:3,5` y en la
Orden reconstruida §5; las 12 dimensiones siguen siendo reconstruidas
provisionales, ver Anexo A):

| Valor | Significado declarado | Nº celdas (final 29-dic) | % de 108 |
|---|---|---|---|
| `SI` | Capacidad verificada con evidencia en disco por celda (clon/README/inventario/censo, según la columna `evidencia` del CSV) | 28 | 25,9 % |
| `PARCIAL` | Capacidad parcial o base presente con salvedad declarada en `evidencia` (incl. las 6 ex-`#N`, con el issue abierto citado en `evidencia`) | 11 | 10,2 % |
| `NO` | Sin la capacidad, declarado en la evidencia de la celda | 7 | 6,5 % |
| `SD` | **Sin datos verificados** (sin cosecha declarado o falta de evidencia funcional en entidad censada; nunca inventado) | **62** | **57,4 %** |
| `#N` como valor | — (ninguna celda-valor es una referencia; las 6 referencias viven en `evidencia`) | **0** | **0 %** |
| **Total** | | **108** | **100 %** |

Desglose por prefijo de la evidencia declarada en el CSV (re-medido; suma
108): `sin cosecha (declarado…)` ×36 · `SD declarado…` en entidades censadas
×26 · evidencia específica por celda (clon/README/censo/inventario/ficha) ×33 ·
`NO provisional…` ×7 · `PARCIAL provisional…`/ERR ×5 · `SI provisional…` ×1.
Ninguna celda conserva como única evidencia el literal genérico
`censos B 632c341` (0 celdas; los censos prueban catálogos/forks, no por sí
solos las dimensiones funcionales — Orden reconstruida §3).

**Antes→después (histórico: foto provisional anterior de este mismo
borrador).** Cambiaron 24 celdas: las 6 ex-`#N` pasaron a `PARCIAL` con el
issue en `evidencia` (Sync anizen #157 / shinku #138; Trackers anizen #147 /
shinku #142; Descubrimiento anizen #153 / shinku #139); 4 `SI` pasaron a
`PARCIAL` (Descubrimiento miyomi; Rendimiento kototoro y shinku; Documentacion
miyomi); y 14 celdas pasaron a `SD` (`SI`→`SD` ×8, `PARCIAL`→`SD` ×4,
`NO`→`SD` ×2) por falta de evidencia funcional suficiente en disco. Saldo:
SI 40→28 · PARCIAL 5→11 · NO 9→7 · SD 48→62 · `#N` como valor 6→0.

**Desglose de las 62 celdas `SD` finales** (re-medido; detalle celda a celda
en el Anexo C):

- **36 `SD` por entidades sin cosecha**: wotaku ×12, everythingmoe ×12 y
  anipirate ×12 (columna entera cada una; las 3 entidades tienen 0 filas en
  `censos_resumen.csv` y el mismo hueco consta como ERR-011 en el lote C).
- **26 `SD` declarados en entidades censadas** (sin evidencia funcional
  verificable, evidencia por celda en el CSV): appteka ×9, miyomi ×7, fmhy ×5,
  anizen ×2, shinku ×2 y kototoro ×1. Incluyen las 12 coordenadas ya `SD` en
  la foto anterior y las 14 degradaciones honestas listadas arriba (p. ej.
  Privacidad anizen/shinku; Extensiones/Lector/Descargas/Sync de appteka;
  Descubrimiento/Personalizacion/Privacidad de fmhy; Extensiones/Sync/
  Trackers/Personalizacion/Privacidad de miyomi). La fila **Accesibilidad**
  sigue `SD` en las 9 entidades (9 de las 62).

### Matriz 12×9 (valores finales de la corrección del 2026-12-29)

Reproducida celda a celda desde
`taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv` (paridad
con su vista `.md` verificada: 0 diferencias):

| Dimension | anizen | kototoro | shinku | appteka | fmhy | wotaku | miyomi | everythingmoe | anipirate |
|---|---|---|---|---|---|---|---|---|---|
| Fuentes y contenido | SI | SI | SI | SI | SI | SD | SI | SD | SD |
| Extensiones y plugins | SI | SI | SI | SD | NO | SD | SD | SD | SD |
| Lector / reproductor | SI | SI | SI | SD | NO | SD | NO | SD | SD |
| Descargas y offline | SI | SI | SI | SD | NO | SD | NO | SD | SD |
| Sync y backup | PARCIAL | SI | PARCIAL | SD | NO | SD | SD | SD | SD |
| Trackers y seguimiento | PARCIAL | SI | PARCIAL | SD | NO | SD | SD | SD | SD |
| Descubrimiento y feed | PARCIAL | SI | PARCIAL | SI | SD | SD | PARCIAL | SD | SD |
| Personalizacion y temas | SI | SI | SI | SD | SD | SD | SD | SD | SD |
| Privacidad y seguridad | SD | SI | SD | SD | SD | SD | SD | SD | SD |
| Rendimiento | PARCIAL | PARCIAL | PARCIAL | SD | SD | SD | SD | SD | SD |
| Accesibilidad | SD | SD | SD | SD | SD | SD | SD | SD | SD |
| Documentacion y comunidad | SI | SI | SI | SI | SI | SD | PARCIAL | SD | SD |

**Lectura honesta de esta foto final.** Estructuralmente la matriz es un 12×9
real, sin huecos de forma y con valores cerrados; sustantivamente sigue
**incompleta en cobertura**: 62 de 108 celdas (57,4 %) están `SD` sin
evidencia verificada —36 por las tres entidades sin cosecha y 26 declaradas
en entidades censadas—, y las 12 dimensiones son reconstruidas provisionales
vigentes hasta que aparezca la Orden oficial. Que el `SD` suba de 48 a 62
frente a la foto anterior no es un relleno nuevo: es la degradación honesta
de celdas cuya única evidencia era genérica (los censos B prueban
catálogos/forks, no dimensiones). Las 6 antiguas celdas `#N` ya no son
valores: son `PARCIAL` con el issue abierto citado en la evidencia del CSV.

## 4 · Documentos de soporte

Todos los números de este borrador salen de estos ficheros, re-medidos en disco
el 2026-12-29 (tamaño/líneas/mtime medidos hoy; «OK» = existe y se leyó):

| # | Ruta (relativa a la raíz del repo) | Estado hoy | Qué aporta a este cierre |
|---|---|---|---|
| 1 | `docs/REPORTE-ESTADO-LOTES-2026-12-29.md` | OK · 4.549 B · 42 líneas · 12:20 | Lote A: inventario de la mañana; declara ausente la Orden v2.1 (líneas 4–6) y bloqueos de formato de C/D |
| 2 | `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md` | OK · 6.619 B · 75 líneas · 14:03 | Tracker por bloques y acta de la misión de verificación del contexto (5/5 pasos); pide al dueño campos/ejes/§5.2/§5.3 antes de C–F |
| 3 | `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md` | OK · 12.862 B · 148 líneas | Testigo principal de la Orden perdida: tabla A–H con plazos (líneas 38–47), 9 entidades canónicas (49–50) y preguntas §5 (97–105) |
| 4 | `taller-informes/lotes-C-H-exactos-2026-12-29.md` | OK · 28.343 B · 446 líneas · 16:49 | Aclaración exacta de C–H pedida por el dueño: qué exigía cada lote, dónde se supera el texto de la Orden, estado real y qué falta; incluye la corrección de alcance de E/F (líneas 414–446) |
| 5 | `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv` | OK · 4.539 B · 17 líneas · 16:05:30 | Lote C (datos, final): 16 filas × 10 campos **sin cambio de valores** tras la normalización (§2) |
| 6 | `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md` | OK · 7.083 B · 35 líneas · 17:09:40 | Lote C (vista, final): mismas 16 filas; banner provisional en su línea 3 y vocabulario cerrado provisional en su línea 5 |
| 7 | `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv` | OK · 12.411 B · 109 líneas · 17:09:24 | Lote D (datos, final): 108 celdas en formato largo, valores cerrados `{SI, PARCIAL, NO, SD}` (§3) |
| 8 | `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md` | OK · 3.871 B · 31 líneas · 17:09:35 | Lote D (vista 12×9, final) y leyenda cerrada declarada (líneas 3 y 5, conteo en su línea 24) |
| 9 | `taller-informes/censos-2026-12-29/censos_resumen.csv` | OK · 616 B · 10 líneas · 13:05 | Lote B resumido: filas por entidad y fuente (3 entidades en 0 = sin cosecha) |
| 10 | `taller-informes/censos-2026-12-29/` (carpeta) | OK · 10 ficheros (9 `censo_<app>.md` + resumen) | Los 9 censos (`632c341`): prueban existencia/catálogos/forks, **no** verifican por sí solos las dimensiones funcionales de D (Orden reconstruida §3) |
| 11 | `taller-informes/feed-arquitectura-E-2026-12-29.md` | OK · 32.653 B · 460 líneas · 16:49 | Lote E con alcance corregido: método S1–S5, muestra de 8 apps, análisis estático con `ruta:línea` de ShinKu/AniZen/Kototoro/Yugen, elementos combinados y arquitectura v1.0 |
| 12 | `taller-informes/feed-piloto-F-revision-2026-12-29.md` | OK · 7.713 B · 99 líneas · 16:49 | Revisión del piloto F bajo el alcance corregido: qué sirve (registro de índices) y qué falta (tipos A/B/C) |
| 13 | `taller-informes/lote-c-d-e-f-2026-12-29/PILOTO.md` | OK · 964 B · 10 líneas | Declaración del piloto: fuentes, 11.113 únicos, 3 excluidos por 404 y verificaciones pendientes (línea 10) |
| 14 | `taller-informes/lote-c-d-e-f-2026-12-29/feed_antigem.xml` | OK · 1.838.193 B · 16:05:35 | OPML 2.0 del piloto: 11.471 outlines (11.467 hojas + 4 categorías) |
| 15 | `taller-informes/lote-c-d-e-f-2026-12-29/piloto.db` | OK · 1.040.384 B · 16:05:33 | SQLite del piloto: `repos` (11.113 filas) + `corrida` (1 fila); `integrity_check = ok` |
| 16 | `docs/ESPECIFICACION-FEED-SHINKU-2026-12-21.md` | OK · 16.328 B · 313 líneas | Insumo de E (feed de ShinKu en solitario, Rev. 2 del 21-dic); **no** es el entregable E |
| 17 | `armeria/MATRIZ-VERSIONES.json` | OK · 1.775 B · 41 líneas | Fichero de versiones que la propia Orden declara **no válido** para el lote D; se cita solo para descartarlo |
| 18 | `taller-informes/Kototoro.md` · `taller-informes/AniZen.md` · `taller-informes/ShinKu.md` | OK · 46 / 51 / 47 líneas | Alcances por app usados en §1 (Kototoro multiplataforma manga+novela+vídeo; AniZen solo vídeo; ShinKu solo manga) |
| 19 | `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` | **Reconstruida completa el 2026-12-29 17:10:07** (15.226 B · 100 líneas) | Reconstrucción provisional desde fuentes citadas (banner en su línea 3): §4 fija el vocabulario cerrado de C, §5 los ejes/valores de D, §7 los huecos y §8 la validación 28/28. **No** es la Orden oficial (pendiente P-01 del Anexo C) |

La carpeta `taller-informes/lote-c-d-e-f-2026-12-29/` contiene hoy **7 ficheros**
(C ×2, D ×2, F ×3) y **ninguno de E**: el nombre de la carpeta no debe leerse
como entrega de E, cuyo documento vive en la fila 11 de esta tabla.

## 5 · Conclusiones y recomendaciones

**Conclusiones (sobre la foto medida el 2026-12-29):**

1. **El ciclo A–H tiene artefacto en todos los lotes salvo G**, y G no es un
   olvido: está retirado por decisión del dueño (sin Kotlin no hay
   antes/después medibles aquí) y no se fabricó ninguna cifra. El estado
   correcto de G en el cierre es «retirado», no «pendiente».
2. **C y D existen, están corregidos y cerrados formalmente como
   reconstrucción provisional**: C cuadra 16×10 **sin cambio de valores**
   dentro de los enums cerrados de la Orden §4, y D cuadra 108 = 12×9 sin
   duplicados, con valores cerrados `{SI, PARCIAL, NO, SD}`, evidencia por
   celda y sin diferencias entre CSV y vista (validación 28/28 de la Orden
   §8 contrastada por re-parseo propio). Aun así siguen **provisionales**
   frente a la Orden oficial, que **no está en el repo ni apareció en el
   entorno**, y frente al alcance de las 16 filas de C (Anexo C, P-01/P-03):
   ningún valor de §2/§3 se firma como texto original de la Orden.
3. **El hueco sustantivo nº 1 es de datos, no de forma**: 62 de 108 celdas de
   la matriz están `SD` (57,4 %; histórico antes de la corrección: 48), de las
   que 36 vienen de tres entidades sin cosecha (wotaku, everythingmoe,
   anipirate = ERR-011) y 26 son `SD` declarados en entidades censadas por
   falta de evidencia funcional verificable. La fila Accesibilidad está `SD`
   en las 9 entidades. Mientras eso siga así, la matriz describe sobre todo
   a 6 entidades, no a las 9 canónicas.
4. **E y F cambian de significado con la corrección de alcance**: E ya no es
   «la arquitectura de un feed» en abstracto, sino sugerencias por app para
   ShinKu/AniZen/Yugen/Kototoro desde todas las fuentes; F sirve como registro
   de índices (11.113 únicos, DB íntegra, 3 excluidos por 404 verificados hoy)
   y **no** como feed consumible (le faltan los tipos A/B/C, metadatos, TTL y
   ranking de la propia arquitectura E). Cerrar F exige el piloto v2 mínimo
   definido en la revisión de F (§5 de ese documento), no más repos.
5. **La cronología importa para auditar**: el REPORTE de las 12:20 («NO
   EXISTE») era correcto a su hora y quedó superado a las 16:05 para C/D/F, y
   la foto provisional de las ~17:03 de este borrador quedó superada por la
   corrección de C/D de las 17:09 y la Orden reconstruida completa de las
   17:10; leer cualquiera de ellas hoy como estado final sería un error. Este
   borrador cita siempre la foto con su fecha, y los valores anteriores solo
   aparecen como histórico antes→después.

**Recomendaciones (en orden):**

1. **No publicar nada el 31-dic sin aprobación explícita del dueño de esta
   lista completa.** Los valores de C/D ya están integrados y re-medidos
   (Anexo D); este fichero solo perderá la marca de borrador con esa
   aprobación. Si aparece la Orden oficial o llega cosecha nueva, se
   re-miden los conteos, se renueva el Anexo D y se registra el cambio en
   el Anexo B antes de publicar.
2. **Resolver la Orden ausente por una de dos vías y dejar constancia**:
   (a) aparece la oficial —si difiere, prevalece y el vocabulario cerrado
   provisional (§4/§5 de la reconstruida) se migra—, o (b) el dueño confirma
   por escrito la reconstrucción (10 campos y enums de C; 12 dimensiones, 9
   entidades y escala `{SI, PARCIAL, NO, SD}` de D). Hasta entonces, mantener
   visible la aclaración provisional de la cabecera.
3. **Atacar el hueco ERR-011 antes que cualquier cosmética**: cosecha real de
   wotaku/everythingmoe/anipirate con fuente aprobada, o renuncia expresa y
   firmada a esas 36 celdas. En paralelo, decidir si las 26 `SD` declaradas
   en entidades censadas (sobre todo la fila Accesibilidad, `SD` en las 9) se
   miden con auditoría por celda o se aceptan como `SD` declarado permanente.
4. **No duplicar issues ya abiertos** al seguir E/F: ShinKu #139/#88/#127,
   AniZen #153/#142/#156, Kototoro #1304/#1197, Yugen #80/#77 (verificados
   con `gh` en los documentos de E/F). Y respetar los alcances: AniZen solo
   vídeo (error #154/#159 ya corregido), ShinKu solo manga, Kototoro
   manga+novela+vídeo.
5. **Dejar G como retirado y no reabrirlo sin entorno con toolchain**: si el
   dueño lo reabre, las ≥3 mediciones antes/después deben producirse allí,
   con fecha nueva; nunca rellenarlas desde este entorno.
6. **Mantener la disciplina de publicación ya fijada**: sin commit ni push
   hasta la aprobación, sin abrir/editar/comentar issues en esta tarea, y
   con la lista revisada minuciosamente, documentada y probada (Anexo D)
   antes de cualquier publicación en GitHub.

## Anexo A · Metodología

### A.1 Aclaración provisional sobre la Orden v2.1 oficial (repetida a propósito)

La **Orden de Trabajo v2.1 oficial no está en el repo**. Sobreviven solo
testigos indirectos: la referencia en
`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:6` y su tabla A–H con plazos
(`:38-47`), el índice de epígrafes citado en
`taller-informes/lotes-C-H-exactos-2026-12-29.md:28-33` (solo quedan los
títulos: los cuerpos —nombres de los 10 campos, ejes de la matriz— no están en
el repo) y la declaración expresa de ausencia en
`docs/REPORTE-ESTADO-LOTES-2026-12-29.md:4-6`.

Nota de cierre: el esqueleto de `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`
creado el 2026-12-29 a las 17:05:21 (1.996 bytes, 45 líneas, §4/§5
«(pendiente)») quedó superado ese mismo día por la reconstrucción completa
leída en esta integración (15.226 bytes, 100 líneas, mtime 17:10:07): §4 fija
el vocabulario cerrado de C, §5 los ejes y valores de D, §7 declara los
huecos (texto íntegro, alcance de C, cosecha y contexto §5.2/§5.3–§12) y §8
declara la validación 28/28. Eso **sigue sin sustituir** a la Orden oficial:
solo convierte la antigua cita colgante en una cita a una reconstrucción
provisional documentada (huecos C-HUECO-01/D-HUECO-05 cerrados como tales en
el Anexo C; residual en el pendiente P-01).

Por tanto, el **formato y el vocabulario reconstruidos** —los 10 campos
`id·fecha·entidad·app·tipo·severidad·titulo·evidencia·estado·accion`, los
enums de `tipo` (11 valores), `severidad` {baja, media, alta, critica} y
`estado` {abierto, resuelto, documentado}, las 12 dimensiones reconstruidas
de la matriz, las 9 entidades canónicas y la escala cerrada
`{SI, PARCIAL, NO, SD}` (`#N` fuera de la celda-valor)— fueron **fijados por
el agente la tarde del 29-dic** (autorizado por el dueño a organizar el texto
con los datos recopilados), adoptados como vocabulario **cerrado
provisional** en los §4/§5 de la reconstruida y están **declarados como
reconstrucción, vigentes solo hasta que aparezca la Orden oficial o el dueño
confirme la reconstrucción**. En este borrador nunca se presentan como texto
original de la Orden; las cifras de §2/§3 son las finales de la corrección,
provisionales solo frente a la oficial en los términos del Anexo C (P-01…P-03).

### A.2 Fuentes leídas completas para esta foto

`docs/REPORTE-ESTADO-LOTES-2026-12-29.md` (42 líneas) ·
`docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md` (75 líneas) ·
`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md` (148 líneas; §1 y §5 en detalle) ·
`taller-informes/lotes-C-H-exactos-2026-12-29.md` (446 líneas, incl. su
corrección de alcance final) ·
`docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` (100 líneas, reconstrucción
completa: §0 búsqueda sin original, §4/§5 vocabulario provisional cerrado,
§7 huecos, §8 validación) ·
`taller-informes/feed-arquitectura-E-2026-12-29.md` (460 líneas) ·
`taller-informes/feed-piloto-F-revision-2026-12-29.md` (99 líneas) · los 7
ficheros de `taller-informes/lote-c-d-e-f-2026-12-29/` en su estado final
(C `.csv`/`.md` y D `.csv`/`.md` corregidos el 2026-12-29 a las 17:09) ·
`taller-informes/censos-2026-12-29/censos_resumen.csv` y el listado de su
carpeta. Nada de C/D se ha escrito en esta integración: solo se ha leído su
estado final y re-parseado.

### A.3 Cronología que explica los testigos contradictorios

| Hora (mtime en disco) | Hecho | Evidencia |
|---|---|---|
| 12:20 | El REPORTE (Lote A) declara C/D/E/F/G «NO EXISTE» | `docs/REPORTE-ESTADO-LOTES-2026-12-29.md:24-28` |
| 14:03 | El tracker aún pide al dueño campos/ejes/§5.2/§5.3 para C–F | `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md:35-38` |
| 16:05:30–35 | Se generan C, D y F con formato reconstruido | mtimes de los 7 ficheros del lote; conteos en Anexo D |
| 16:49 | Aparecen E (alcance corregido) y la revisión de F; se añade la corrección de alcance a `lotes-C-H…` | mtimes 16:49:04 / 16:49:15 / 16:49:20 |
| ~17:03 | Primera foto de este borrador: re-medición completa en disco (superada para C/D por las dos filas siguientes) | Anexo D, histórico en el Anexo B |
| 17:09:24–40 | Corrección de C/D en disco: D `.csv` 17:09:24, D `.md` 17:09:35, C `.md` 17:09:40 (C `.csv` sin cambio de valores, mtime 16:05:30) | `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv` y `.md`; `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md` |
| 17:10:07 | Orden reconstruida completa (15.226 B · 100 líneas; §4/§5/§7/§8) | `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` |

### A.4 Cómo se midió cada número (reproducible)

- **Lote C (validación csv/md de la corrección, re-ejecutada en esta
  integración):** parseo CSV con el módulo `csv` (cabecera exacta de 10
  campos, nº de filas, ancho 10 por fila, Counter de `estado`/`severidad`/
  `tipo`, pertenencia de los tres campos a los enums cerrados de la Orden §4
  —`critica` ∈ enum con 0 usos—, fechas ISO `AAAA-MM-DD` válidas ×16 e ids
  ERR-001…ERR-016) + paridad celda a celda entre el CSV y la tabla del `.md`
  (**0 diferencias**, 16 filas `| ERR-`). Contrasta el ítem C del §8 de la
  Orden reconstruida (validación 28/28 allí declarada).
- **Lote D (validación csv/md de la corrección, re-ejecutada en esta
  integración):** parseo CSV (108 filas, Counter de `valor` ∈
  `{SI, PARCIAL, NO, SD}` y de prefijos de `evidencia`, pares únicos
  `(dimension, entidad)` con `set`, desglose `SD` por entidad y en entidades
  censadas, lista de las 6 celdas ex-`#N` ahora `PARCIAL` con su issue citado
  en `evidencia`)
  + paridad celda a celda entre la vista Markdown y el CSV (**0
  diferencias**, 12 filas de dimensiones). Contrasta los ítems D y de
  paridad del §8 de la Orden reconstruida.
- **Lote F:** `xml.etree.ElementTree` sobre `feed_antigem.xml` (raíz,
  outlines, hijos por categoría) y `sqlite3` sobre `piloto.db`
  (`PRAGMA integrity_check`, conteo de `repos`, fila de `corrida`, presencia
  de los 3 repos excluidos por 404). Sin cambios en esta integración.
- **Existencia/tamaño:** `stat`/`len` en bytes y líneas y mtime de cada ruta
  citada en §4 y de los 4 ficheros C/D corregidos; la ausencia declarada es
  la Orden v2.1 **oficial** (la reconstruida sí existe como documento
  provisional). Extracción automática de rutas citadas entre backticks
  (Anexo D, D13).
- **Porcentajes:** calculados sobre los totales medidos (28/108 = 25,9 %;
  11/108 = 10,2 %; 7/108 = 6,5 %; 62/108 = 57,4 %; suman 100,0 % con redondeo
  a un decimal). Los de la foto anterior (48/108 = 44,4 %; 40/108 = 37,0 %;
  9/108 = 8,3 %; 5/108 = 4,6 %; 6/108 = 5,6 %) solo se citan como histórico
  antes→después.

### A.5 Reglas respetadas en esta tarea

Ámbito exclusivo de un único fichero escrito en esta integración (este
borrador, sin crear ningún fichero nuevo); sin commit ni push; sin
abrir/editar/comentar issues en GitHub (solo lectura ya hecha por otros
documentos, citada como insumo); sin tocar la Orden reconstruida,
`registro_errores*`, `MATRIZ-COBERTURA-12x9*` ni la propuesta Kototoro —la
corrección de C/D ya entregada por la tarea anterior se lee aquí solo como
insumo final fechado y se contrasta por re-parseo—. Este documento no trata
la clave de OpenRouter por decisión cerrada del dueño.

## Anexo B · Registro de cambios del borrador

| Fecha | Cambio | Fuente |
|---|---|---|
| 2026-12-29 | Creación del borrador H con estructura completa (5 apartados + anexos A–D) tras relanzamiento por fallo de infraestructura; esqueleto guardado en disco antes de rellenar | Instrucción PASO 10 de Jarvis (contexto verificado 2026-12-29 ~17:01) |
| 2026-12-29 | Relleno completo v1: §1 con la tabla A–H a la foto de las ~17:03, §2 con las 16 filas ERR-001…016 y sus repartos, §3 con la matriz 12×9 reproducida y su leyenda (48 `SD` = 44,4 %), §4 con 19 documentos de soporte, §5 con conclusiones y recomendaciones | Re-medición en disco del 2026-12-29 (Anexo A.4): parseos CSV/Markdown de C y D, parseo XML y SQLite de F, existencia/tamaño/mtime de cada ruta citada |
| 2026-12-29 | Anexos A–D completos: metodología con la aclaración provisional de la Orden ausente, lista exacta de huecos C-HUECO-01…04 y D-HUECO-01…05 con coordenadas e instrucción de actualización en 8 pasos, y checklist de revisión con resultados D1–D15 | Mismos insumos; huecos tomados de los apartados (d) de C y D en `taller-informes/lotes-C-H-exactos-2026-12-29.md` y re-medidos celda a celda hoy |
| 2026-12-29 ~17:07 | Ajuste por hecho nuevo de la tarea paralela: apareció el esqueleto de `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` (17:05:21; §4/§5 «pendiente»). Se actualizan cabecera, §4 fila 19, Anexo A.1 y huecos C-HUECO-01/D-HUECO-05: la cita deja de ser colgante pero aún no valida nada. Se expanden además las abreviaturas de rutas C/D a rutas completas para la extracción D13 | Re-verificación en disco ~17:06–17:07 (mtime/tamaño del fichero paralelo leído como insumo; C/D sin cambios desde las 16:05:30) |
| 2026-12-29 | **Integración final del paso 10 tras la corrección de C/D** (único fichero tocado: este borrador): cabecera y §1 con la foto final; §2 con C final (16×10 **sin cambio de valores**, enums cerrados: estado 8/6/2, severidad 9/4/3 + `critica` en enum con 0 usos, tipo 11 valores); §3 con D final reproducida del CSV (108 celdas solo `{SI, PARCIAL, NO, SD}`: SI 28 · PARCIAL 11 · NO 7 · SD 62 · `#N` como valor 0; antes→después histórico SI 40·PARCIAL 5·NO 9·SD 48·`#N` 6, 24 celdas cambiadas); §4/§5/Anexos A, C y D renovados. Huecos C-HUECO-01…04 y D-HUECO-01…05 marcados resueltos/cerrados como declaración en el Anexo C; pendientes finales solo P-01 (Orden oficial), P-02 (62 `SD`), P-03 (alcance C) | Fuentes exactas re-leídas y re-parseadas en disco: `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` (15.226 B · 100 líneas · 17:10:07; §4 líneas 58–64, §5 líneas 66–73, §7 líneas 79–84, §8 líneas 86–95) · `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv` (4.539 B · 17 líneas · 16:05:30, 16×10) · `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md` (7.083 B · 35 líneas · 17:09:40; banner línea 3) · `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv` (12.411 B · 109 líneas · 17:09:24, 108 celdas) · `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md` (3.871 B · 31 líneas · 17:09:35). Conteos contrastados por re-parseo propio de ambos CSV (Anexo D) |
| 2026-12-29 17:48 | **Registro de la aprobación del dueño y del commit local**: cabecera actualizada (commit local autorizado, sin push; aprobación del vocabulario provisional fechada) y Anexo C (P-01 actualizado: confirmado el vocabulario, pendiente solo la Orden oficial). Sin cambio de valores en §1–§3 ni en los CSV de C/D | Mensaje del dueño del 2026-12-29 17:33 que aprueba el vocabulario provisional de Orden/C/D, mantiene separado el nº 1 (OPDS público), da el visto bueno a los 7 títulos de Kototoro si son descriptivamente intuitivos y autoriza el commit; registrado tras la verificación del contexto ejecutada ese mismo día |

## Anexo C · Huecos C/D cerrados y pendientes provisionales reales

Tras la corrección de C/D ya entregada en disco, los nueve huecos originales
de este borrador quedan marcados **resueltos** (o **cerrados como
declaración**, cuando el tratamiento correcto era declarar el hueco en vez de
rellenarlo) con su verificación contrastada: la validación 28/28 declarada en
el §8 de `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`, re-ejecutada por
re-parseo propio de ambos CSV y de sus gemelos `.md` en esta integración
(Anexo D). Ningún hueco cerrado se ha rellenado con un valor inventado. Los
**únicos pendientes finales** son los tres provisionales reales de la tabla
«Pendientes finales» de este anexo (P-01…P-03); nada más de C/D queda
pendiente de corrección.

### C — `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv` y gemelo `.md` (16 filas × 10 campos, sin cambio de valores)

| Hueco | Estado tras la corrección | Verificación contrastada / residual |
|---|---|---|
| **C-HUECO-01 · Cita a la reconstruida** | **RESUELTO** (como reconstrucción provisional documentada) | La reconstruida ya no es un esqueleto: su §4 (líneas 58–64) fija campos y enums de C y su §8 (líneas 86–95) declara la validación; la cita resuelve a contenido. Contrastado en esta integración: `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md:3` (banner), `:5` (vocabulario) y `:7` (cita al §4) frente a la Orden §4, y re-parseo C 16×10 dentro de enums (Anexo D). Residual: la reconstrucción no es la oficial → P-01 |
| **C-HUECO-02 · Campos y vocabularios** | **RESUELTO** (vocabulario cerrado provisional) | Orden §4 línea 62 (enums cerrados) y `registro_errores.md:5`; mapeo 1:1 sin renombrar ninguna fila (Orden §4 línea 63 y validación en `registro_errores.md:30-35`). Contrastado por re-parseo propio: cabecera exacta de 10, los 16 valores de `tipo` ∈ 11 valores (incl. `premisa-obsoleta`), `severidad` ∈ {baja, media, alta, critica} (en uso: media 9, baja 4, alta 3; `critica` 0) y `estado` ∈ {abierto, resuelto, documentado} (6/8/2); conteos idénticos antes→después. Residual frente a la oficial → P-01 |
| **C-HUECO-03 · Alcance del barrido** | **CERRADO como declaración**; pendiente sustantivo → P-03 | Las 16 filas `ERR-001`…`ERR-016` quedan declaradas, centradas en errores de esta sesión (Orden §4 línea 64: «si la Orden exigía barrido exhaustivo, es HUECO»; §7.2). No hay pronunciamiento nuevo que las dé por exhaustivas: el alcance sigue pendiente de la Orden oficial (P-03), sin inventar filas |
| **C-HUECO-04 · Filas a revalidar una a una** | **RESUELTO en validación formal**; sin cambio de redacción por fila | Contrastado en esta integración contra el ítem C del §8 de la Orden: 16×10, ids ERR-001…016, fechas ISO válidas ×16, valores dentro de enums y paridad CSV↔MD **0 diferencias** —el CSV conserva valores y mtime 16:05:30 porque la normalización fue 1:1—. Las salvedades literales permanecen visibles en §2 y no se ocultan: (a)–(d) y (f) quedan como estados/acciones de la propia fila (ERR-001/003/004/005/006/011 `abierto` por issues o cosecha; ERR-014 `resuelto` por retirada de Kotlin ordenada por el dueño); (e) ERR-012 `resuelto` cubre el git local y su acción sigue diciendo «build no verificable (Kotlin retirado)»; (g) la acción de ERR-002 sigue citando la memoria de alcances, que **no** se lista en §4 ni se usa aquí como ruta verificable (la evidencia de la fila es la de su columna `evidencia` en el CSV) |

### D — `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv` y gemelo `.md` (108 celdas, valores cerrados)

Dimensiones abreviadas abajo: FU Fuentes y contenido · EX Extensiones y
plugins · LE Lector/reproductor · DE Descargas y offline · SY Sync y backup ·
TR Trackers y seguimiento · DF Descubrimiento y feed · PT Personalizacion y
temas · PS Privacidad y seguridad · RE Rendimiento · AC Accesibilidad ·
DC Documentacion y comunidad.

| Hueco | Estado tras la corrección | Verificación contrastada / residual |
|---|---|---|
| **D-HUECO-01 · 36 `SD` sin cosecha** | **CERRADO como declaración**; pendiente sustantivo → P-02 | Las 36 celdas siguen `SD` en el CSV final, ahora con evidencia explícita por celda («sin cosecha (declarado en su censo, `632c341`); SD declarado»): columnas enteras de **wotaku**, **everythingmoe** y **anipirate** (FU…DC ×3, mismo hueco que ERR-011). Contrastado por re-parseo: 36 celdas con ese prefijo. Ninguna se rellenó sin fuente (los 3 censos tienen 0 filas); quedan `SD` hasta cosecha real (P-02) |
| **D-HUECO-02 · `SD` en entidades censadas** | **CERRADO como declaración por celda**; pendiente sustantivo → P-02 | Las 12 coordenadas ya `SD` en la foto anterior —(TR/PT/PS/RE, appteka), (RE, fmhy), (RE, miyomi) y (AC, las 9)— siguen `SD`, y el total de ciegas censadas sube a **26** por las 14 degradaciones honestas de §3 (`SI`→`SD` ×8, `PARCIAL`→`SD` ×4, `NO`→`SD` ×2), cada una con evidencia `SD declarado…` específica en el CSV (Orden §5; `MATRIZ-COBERTURA-12x9.md:29`). Contrastado: 26 celdas con ese prefijo. Seguirán `SD` hasta auditoría por celda (P-02); la fila AC completa (9 `SD`) no se cierra con una sola medición |
| **D-HUECO-03 · 6 celdas `#N`** | **RESUELTO** | Las 6 coordenadas son `PARCIAL` en el CSV final y el `#N` vive en `evidencia` con verificación `gh` del 2026-12-29: (SY, anizen) #157 y (SY, shinku) #138; (TR, anizen) #147 y (TR, shinku) #142; (DF, anizen) #153 y (DF, shinku) #139 —capacidad base en el clon + feature `[Feature]` OPEN (sync E2EE, tracker Hikka, News RSS/Atom)—. Regla en la Orden §5 línea 72 y resumen en `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md:28`. Contrastado por re-parseo: 0 celdas con valor `#N`; las 6 referencias aparecen en `evidencia` |
| **D-HUECO-04 · Ejes y escala** | **RESUELTO** (como reconstrucción provisional cerrada) | Orden §5 líneas 69–71: las 9 entidades son las canónicas de `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:49-50` (único eje acreditado en testigos), las 12 dimensiones son las reconstruidas el 29-dic (con «Personalizacion»/«Documentacion» sin tilde, tal como están en el CSV/MD) y los valores de celda quedan en el conjunto **cerrado** `{SI, PARCIAL, NO, SD}`. Declarado también en `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md:5`. Residual frente a los ejes originales → P-01 |
| **D-HUECO-05 · Cita y evidencia genérica** | **RESUELTO** | La cita resuelve al §5 completo de la reconstruida (líneas 66–73), igual que C-HUECO-01, y aplica la regla del §3 de la Orden: los censos `632c341` prueban catálogos/forks, no dimensiones; por eso la evidencia va por celda (clon/README/inventario/ficha/censo según el caso, o `SD` declarado). Contrastado por re-parseo: **0 celdas** conservan como única evidencia el literal `censos B 632c341` (antes, histórico: ×66 en bloque); desglose final por prefijo en §3. Las celdas `SD` comparten fórmula declarada, no evidencia inventada (→ P-02) |

**Transversal a C y D:** la carpeta del lote figura hoy sin seguimiento en git
(`?? taller-informes/lote-c-d-e-f-2026-12-29/` en `git status`, igual que la
Orden reconstruida y este borrador): su integración queda para el momento de
publicación autorizada, no para este borrador, que tampoco se commitea
(§5, recomendación 6).

### Pendientes finales (lista cerrada: solo estos tres)

| # | Pendiente provisional real | Qué lo cierra |
|---|---|---|
| **P-01** | **Orden v2.1 oficial ausente en todo el entorno.** La búsqueda de la reconstruida (§0/§0.1: 0 ficheros `*ORDEN-V2*` antes de reconstruirla; ningún texto original de campos/ejes/vocabularios) y su §7.1 lo dejan como hueco declarado. El vocabulario cerrado provisional de C (Orden §4) y las dimensiones/valores de D (Orden §5) rigen **hasta que aparezca la oficial**; si difiere, prevalece y se migra. Alternativa de cierre: confirmación escrita del dueño de la reconstrucción. **Actualización registrada el 2026-12-29:** el dueño aprobó el vocabulario provisional a las 17:33, por lo que la vía de confirmación del dueño queda cumplida para el vocabulario; P-01 permanece abierto solo por la ausencia de la Orden oficial | Aparición de la Orden oficial (la confirmación del vocabulario ya consta) |
| **P-02** | **62 celdas `SD` sin evidencia verificada suficiente**: 36 por sin cosecha (wotaku/everythingmoe/anipirate ×12, ERR-011) y 26 declaradas en entidades censadas (incl. la fila Accesibilidad ×9). Ninguna debe rellenarse sin fuente | Cosecha real y auditoría funcional por celda, o aceptación expresa y firmada de mantenerlas `SD` |
| **P-03** | **Alcance de las 16 filas de C**: declaradas como barrido de errores de esta sesión; si la Orden oficial exigía barrido exhaustivo del workspace, falta ese barrido (Orden §4 línea 64 y §7.2) | Orden oficial, o pronunciamiento expreso sobre el alcance exigible |

Fuera de esta tabla no queda ningún pendiente de corrección de C/D: la
aprobación del dueño para publicar (cabecera y §5) es condición de cierre de
*este borrador*, no un hueco de datos de C/D.

### Instrucción de actualización paso a paso (para cuando se cierre un pendiente P-01…P-03)

Los pasos 1–5 y 7 ya se ejecutaron para la corrección de C/D en esta
integración (foto final de §1–§3, re-medición y Anexo D renovado). Quedan
como procedimiento para el día en que aparezca la Orden oficial, llegue
cosecha/auditoría para las celdas `SD` o se pronuncie el alcance de C:

1. **Congelar la foto nueva:** anotar fecha/hora y mtimes de los ficheros
   afectados; trabajar solo sobre esa copia (no sobre la foto final del 29-dic).
2. **Re-medir antes de tocar texto:** ejecutar los parseos del Anexo A.4 y
   guardar los conteos nuevos (filas C, reparto por estado/severidad/tipo;
   celdas D por valor, `SD` desglosado y pares únicos). Si algún total no
   cuadra (16×10 en C salvo cambio de alcance ordenado, 108 = 12×9 en D),
   parar y resolverlo antes de redactar.
3. **Sustituir en §2** únicamente las filas/coordenadas afectadas por el
   disparador (oficial, alcance o evidencia nueva) con los valores finales
   y su fuente; si cambia el vocabulario, recalcular repartos completos.
4. **Sustituir en §3** únicamente las coordenadas afectadas, fila a fila;
   recalcular los porcentajes sobre 108 y el desglose de `SD` (hoy 36 + 26).
5. **Actualizar §1** (tabla A–H) y **§5** (conclusiones) solo en lo que el
   disparador cambie de verdad; no reescribir conclusiones que sigan vigentes.
6. **Registrar el cambio en el Anexo B** (fecha, qué se sustituyó, fuente) y
   retirar de la cabecera/Anexo A la marca provisional **solo** si la Orden
   oficial apareció o el dueño confirmó la reconstrucción por escrito.
7. **Repetir el Anexo D completo** sobre el borrador ya actualizado y dejar
   sus resultados escritos; cualquier ruta citada que no exista se corrige
   o se retira antes de seguir.
8. **Parar antes de publicar:** sin aprobación explícita del dueño no se
   quita «BORRADOR», no hay commit/push ni publicación en GitHub. La
   aprobación debe cubrir esta lista completa, no solo este fichero.

## Anexo D · Checklist de revisión y resultados de pruebas

Pruebas re-ejecutadas en esta integración el **2026-12-29**, sobre el estado
final en disco tras la corrección de C/D (D `.csv`/`.md` y C `.md` corregidos
a las 17:09; Orden reconstruida completa a las 17:10): re-parseo propio de
**ambos CSV** y de sus gemelos `.md`, contraste de la validación 28/28
declarada en el §8 de la Orden reconstruida, y extracción de rutas citadas.
Las pruebas de la primera foto (~17:03) quedan como histórico en el Anexo B;
ninguna fila de esta tabla conserva un resultado «fuera de ámbito».

| # | Comprobación | Resultado |
|---|---|---|
| D1 | Lote C en CSV: cabecera, nº de filas, ancho, enums y reparto por campo | **OK** — cabecera de 10 campos exacta; **16 filas** `ERR-001`…`ERR-016`, todas de ancho 10; estado 8/6/2, severidad 9/4/3 (`critica` en el enum cerrado con 0 usos), tipos suman 16 con los 11 valores del enum en uso (incl. `premisa-obsoleta` ×1); fechas ISO válidas ×16. Sin cambio de valores antes→después |
| D2 | Lote C en Markdown: mismas filas que el CSV | **OK** — 35 líneas en total (banner provisional línea 3), **16 filas `ERR-`** con los mismos ids/valores en el mismo orden y paridad celda a celda **0 diferencias** contra el CSV |
| D3 | Lote D en CSV: dimensiones reales 12×9 | **OK** — **108 filas**, 12 dimensiones × 9 entidades, **108 pares únicos, 0 duplicados** |
| D4 | Lote D: reparto por valor y suma | **OK** — `SI` 28 + `PARCIAL` 11 + `NO` 7 + `SD` 62 = **108** (`#N` como valor: **0**); `SD` por entidad 12+12+12+9+7+5+2+2+1 = 62 (36 sin cosecha + 26 declarados en censadas); evidencia por prefijo 36+26+33+7+5+1 = 108 |
| D5 | Lote D: vista Markdown contra CSV, celda a celda | **OK** — 12 filas de dimensiones, **0 diferencias** entre la tabla MD y el CSV (incluidas las 6 `PARCIAL` ex-`#N`) |
| D6 | Existencia de las rutas candidatas citadas | **OK** — las 19 rutas de §4 contando la carpeta de censos **existen**, incluida `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` ya completa (15.226 B · 100 líneas · 17:10:07; §4/§5 con contenido, §8 validación 28/28). La única ausencia declarada sigue siendo la Orden v2.1 **oficial** (Anexo C, P-01), no la reconstruida |
| D7 | Piloto F: XML parseable y conteos por categoría | **OK** — raíz `opml 2.0`; **11.471 outlines** = 11.467 hojas + 4 categorías (miyomi 174, fmhy 4.802, megacenso 5.532, appteka 959) |
| D8 | Piloto F: SQLite íntegra y excluidos por 404 ausentes | **OK** — `integrity_check = ok`; `repos` = **11.113** filas; `corrida` = (1, 2026-12-29, 11113, 3); los 3 repos 404 (`cranci1/sora`, `kodjodevf/mangayomi`, `kodjodevf/mihon`) aparecen **0** veces |
| D9 | Censos B: carpeta y resumen coherentes con la matriz | **OK** — 10 ficheros en `taller-informes/censos-2026-12-29/`; resumen con 6 entidades con datos y 3 en 0 filas, de donde salen las 36 celdas `SD` sin cosecha de las 62 finales; las otras 26 `SD` son de entidades censadas por falta de evidencia funcional (los censos prueban catálogos/forks, no dimensiones — Orden §3) |
| D10 | Aritmética de porcentajes de §3 | **OK** — 28/108 = 25,9 %; 11/108 = 10,2 %; 7/108 = 6,5 %; 62/108 = 57,4 % (suman 100,0 % con redondeo a un decimal). Cuadre antes→después: 24 celdas cambiadas (6 `#N`→`PARCIAL`, 4 `SI`→`PARCIAL`, 14 a `SD`) |
| D11 | Coherencia interna del borrador: secciones y anclas del índice | **OK** — están §1–§5 y los Anexos A–D con los títulos enlazados desde el índice (ancla del Anexo C actualizada a su nuevo título); el registro de cambios (Anexo B) cubre la creación, el relleno y esta integración |
| D12 | Disciplina de la tarea: ámbito, publicación y claves | **OK** — único fichero escrito en esta integración: este borrador; **sin commit ni push**; **ningún issue abierto/editado/comentado**; la clave de OpenRouter no se lista como pendiente en ninguna sección; Orden, C/D y demás ficheros solo se han **leído** y re-parseado |
| D13 | Extracción automática de rutas citadas en el texto ya redactado | **OK** — extracción por script de los tokens entre backticks con «/» y extensión de documento (md/csv/json/xml/db), comodines excluidos por diseño: **20 rutas completas únicas extraídas (71 ocurrencias) y todas existen** en disco en la pasada final de esta integración, incluida la Orden reconstruida completa; los tokens restantes con «/» son nombres de repo, directorios o el propio `git status`, no rutas de fichero. Las abreviaturas sin directorio usadas en algún título se han expandido a ruta completa en esta misma revisión; los tokens que son valores/enums (p. ej. `SI`, `critica`) no son rutas y quedan fuera por diseño |
| D14 | Valores definitivos de C tras la corrección (C-HUECO-01…04) | **OK — integrado y contrastado**: C final 16×10 sin cambio de valores dentro de los enums cerrados (Orden §4), banner en `registro_errores.md:3`; huecos marcados resueltos/cerrados como declaración en el Anexo C (C-HUECO-03 → P-03). Residual solo P-01/P-03 |
| D15 | Valores definitivos de D tras la corrección (D-HUECO-01…05) | **OK — integrado y contrastado**: D final reproducida en §3 desde el CSV (SI 28 · PARCIAL 11 · NO 7 · SD 62 · `#N` como valor 0; paridad CSV↔MD 0 diferencias); huecos marcados resueltos/cerrados como declaración en el Anexo C (D-HUECO-01/02 → P-02; D-HUECO-04/05 → P-01). Residual solo P-01/P-02 |

**Veredicto de la revisión:** la estructura está completa (5 apartados pedidos
por el dueño + metodología con la aclaración provisional visible + registro de
cambios actualizado + huecos C/D cerrados con verificación y lista cerrada de
pendientes) y todos los conteos citados cuadran con los ficheros finales
medidos en esta integración. Lo que queda provisional es, exclusivamente, lo
enumerado en el Anexo C (P-01 Orden oficial ausente, P-02 62 celdas `SD` sin
evidencia, P-03 alcance de las 16 filas de C): no es un defecto oculto, es el
estado declarado del borrador hasta que la Orden oficial aparezca o el dueño
confirme la reconstrucción, y hasta la aprobación del dueño para publicar.

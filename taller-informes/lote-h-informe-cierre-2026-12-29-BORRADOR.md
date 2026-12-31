# Lote H · Informe de cierre del ciclo (Orden v2.1) — BORRADOR

> **ESTADO: CERRADO a 31-dic-2026 — integrado con los valores finales de C/D
> tras los barridos P-02 y P-03. Se conserva el nombre de fichero
> `…-BORRADOR.md` por trazabilidad; el cierre no borra las salvedades
> visibles P-01 (Orden v2.1 oficial ausente) y P-02 (50 celdas `SD`
> restantes, Anexo C).** Creado el 2026-12-29 (PASO 10), actualizado ese
> mismo día tras la corrección de C/D, completado con P-02/P-03 y cerrado
> aquí el 2026-12-31.
> Plazo del Lote H en la Orden: **31-dic** (`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:47`).
> **Versionado en este cierre:** commit de los 6 ficheros de ámbito
> (Orden reconstruida, C ×2, D ×2 y este informe) con push a GitHub
> (`origin`) y GitLab (`gitlab`) sin force-push, según la regla de nube
> obligatoria; hashes remotos verificados por `ls-remote` en la entrega.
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
> **Ámbito de este cierre:** los 6 ficheros declarados (este informe, la
> Orden reconstruida `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`,
> `registro_errores.csv/.md` y `MATRIZ-COBERTURA-12x9.csv/.md`). No se
> modifican originales en `~/.antigem/uploads` ni la propuesta Kototoro;
> los clones `~/projects/{AniZen,Kototoro,ShinKu,Yugen,fmhy-edit}` se han
> leído en solo lectura para verificar las citas `archivo:línea` (Anexo D).

**Foto final integrada (re-medida en disco al cierre, 2026-12-31):** Lote C =
**20 filas** × 10 campos (`ERR-001`…`ERR-020`; resuelto 9 · abierto 7 ·
documentado 4; severidad media 13 · baja 4 · alta 3), con enums cerrados
provisionales de la Orden §4 y banner provisional en `registro_errores.md:3`;
Lote D = 108 celdas 12×9 solo `{SI, PARCIAL, NO, SD}`: **SI 28 · PARCIAL 23 ·
NO 7 · SD 50 · `#N` como valor 0**. Histórico antes→después completo de D:
SI 40 · PARCIAL 5 · NO 9 · SD 48 · `#N` 6 → (corrección C/D) SI 28 · PARCIAL
11 · NO 7 · SD 62 · `#N` 0 → (**barrido P-02, 12 `SD`→`PARCIAL` con
`archivo:línea`, ninguna a `SI`**) SI 28 · PARCIAL 23 · NO 7 · SD 50 ·
`#N` 0. Desglose final de las 50 `SD` (recomputado desde el CSV): 29
«sin cosecha estructurada» (wotaku 9, everythingmoe 10, anipirate 10) + 21
declaradas en entidades censadas (appteka 9, miyomi 7, fmhy 3, anizen 1,
shinku 1). La Orden reconstruida existe completa: §4/§5 fijan el vocabulario
provisional cerrado, §7 declara los huecos y §8 su validación; todo ello
re-verificado por script propio en este cierre (Anexo D), incluida cada cita
`archivo:línea` nueva (12 celdas P-02 + ERR-017…ERR-020). Detalle y método:
§1, §2, §3 y Anexo A.4; pruebas: Anexo D.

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

**Qué es este documento.** Informe de cierre del ciclo de la Orden de
Trabajo v2.1 (Lote H, plazo 31-dic según
`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:47`), creado el 2026-12-29,
integrado ese día con la corrección de C/D (PASO 10 de la misión previa,
estado **6/10** declarado por Jarvis al delegar la tarea de creación,
con los pasos 6, 8, 9 y 10 como frentes abiertos en ese momento), completado
con los barridos P-02/P-03 y **cerrado el 2026-12-31**. Aclaración de método
(conservada como histórico del 29-dic): en el repo **no se localizó ningún
acta con el marcador «6/10»** (búsqueda del 2026-12-29 en `docs/` y
`taller-informes/`: 0 coincidencias), así que ese estado se registró como
insumo fechado de la delegación, no como hecho verificado en disco, y no se
inventó el contenido de los pasos 6, 8 y 9.

**Estado real de los lotes A–H al cierre (2026-12-31), re-medido en esta integración:**

| Lote | Qué era (plazo Orden) | Estado verificado en disco el 2026-12-29 |
|---|---|---|
| A | Reporte de Estado de Lotes (24-dic 14:00) | Existe: `docs/REPORTE-ESTADO-LOTES-2026-12-29.md` (4.549 bytes, 42 líneas, 12:20). Vencido 5 días al escribirse; su «NO EXISTE» de C/D/F quedó superado como hecho material a las 16:05 (ver cronología en Anexo A) |
| B | 9 censos + `censos_resumen.csv` (25-dic mediodía) | Existe en `taller-informes/censos-2026-12-29/` (9 `censo_<app>.md` + resumen, commit `632c341`). 6 entidades con datos (anizen 19, kototoro 50, shinku 6, appteka 1.065, miyomi 191, fmhy «ver INFORME 23-dic») y **3 sin cosecha** (wotaku/everythingmoe/anipirate = 0 filas); faltan las 3 verificaciones de la Orden (dispositivo, descargas, reproducción de reportes) |
| C | `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv` y su gemelo `.md`, 10 campos (25-dic mediodía) | **Existe-corregido, vocabulario cerrado provisional**: **20 filas** `ERR-001`…`ERR-020` × 10 campos (resuelto 9 · abierto 7 · documentado 4; severidad media 13 · baja 4 · alta 3), enums cerrados de la Orden reconstruida §4 (`tipo` 11 valores incl. `premisa-obsoleta`; `severidad` baja/media/alta/critica; `estado` abierto/resuelto/documentado) y banner provisional en `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md:3`. **P-03 cerrado como barrido documentado** (29-dic): +4 filas con evidencia (`ERR-017`…`ERR-020`) y resto de candidatas descartado con motivo en `registro_errores.md` («Barrido exhaustivo P-03»); residual solo frente a la Orden oficial vía P-01 (detalle en §2 y Anexo C) |
| D | Matriz de cobertura 12×9 (25-dic mediodía) | **Existe-corregida, valores cerrados**: 108 celdas 12×9 (12×9 sin duplicados) solo `{SI, PARCIAL, NO, SD}`: **SI 28 · PARCIAL 23 · NO 7 · SD 50 (46,3 %)** y `#N` como valor 0 (histórico completo: SI 40 · PARCIAL 5 · NO 9 · SD 48 · `#N` 6 → SI 28 · PARCIAL 11 · NO 7 · SD 62 → final SI 28 · PARCIAL 23 · NO 7 · SD 50, tras 12 `SD`→`PARCIAL` del barrido P-02 con `archivo:línea`); ejes reconstruidos provisionales de la Orden §5, con evidencia por celda en el CSV (detalle en §3 y Anexo C) |
| E | Arquitectura del feed híbrido v1.0 (24-dic noche) | Existe con el **alcance corregido** por el dueño: `taller-informes/feed-arquitectura-E-2026-12-29.md` (32.653 bytes, 460 líneas, 16:49): sugerencias para mejorar los feeds de ShinKu, AniZen, Yugen y Kototoro desde todas las fuentes, con análisis estático de una muestra de 8 apps. Pendiente solo la validación del dueño |
| F | Piloto del feed + `feed_antigem.xml` + SQLite (27-dic) | Existe-generado y re-verificado: OPML válido con 11.467 hojas (11.471 outlines) y SQLite íntegra con **11.113 repos únicos**; sirve como registro de índices, **no** como feed de novedades consumible por las 4 apps destino (`taller-informes/feed-piloto-F-revision-2026-12-29.md`, §6) |
| G | Informe de optimización ≥3 antes/después (29-dic) | **Retirado por decisión del dueño** al retirar Kotlin de este entorno; no fabricado. Solo falta su constancia aquí, que es esta fila |
| H | Informe de cierre del ciclo (31-dic) | **Este informe, cerrado a 31-dic-2026**: completo en estructura y redacción, con los valores finales de C/D tras P-02/P-03 ya incorporados en §1–§3 y re-verificados cita a cita (Anexo D); conserva el nombre de fichero `…-BORRADOR.md` y las salvedades visibles P-01 (Orden oficial ausente) y P-02 (50 `SD` restantes) del Anexo C |

**Regla que gobierna todo el cierre:** *existe-generado ≠ entregable-cerrado*
(`taller-informes/lotes-C-H-exactos-2026-12-29.md:57-59`). Un artefacto generado
la tarde del 29-dic con formato reconstruido por el agente —hoy adoptado como
vocabulario cerrado **provisional** en los §4/§5 de la Orden reconstruida y
validado en su §8 (validación contrastada por re-parseo propio, Anexo D)— no
equivale al entregable de la Orden original mientras la oficial siga ausente.
El dueño aprobó el vocabulario provisional el 2026-12-29 a las 17:33 (cabecera),
pero eso no convierte la reconstrucción en la Orden oficial (P-01 sigue visible).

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
- `gh` está autenticado como `Alex17273747576777` (verificado el 2026-12-29 con
  `gh auth status`); en este cierre no se ha abierto, editado ni comentado
  ningún issue. Sí hay commit + push en este cierre, limitado a los 6 ficheros
  de ámbito, a GitHub (`origin`) y GitLab (`gitlab`) sin force-push, con
  verificación `ls-remote` de que ambos remotos quedan en el mismo HEAD.

## 2 · Detalle de errores corregidos

**Fuente final medida en esta integración de cierre:**
`taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv`
(21 líneas = 1 cabecera + **20 filas de datos**) y su gemelo
`taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md`
(55 líneas, banner provisional en su línea 3 y vocabulario cerrado en su
línea 5; mismas 20 filas en tabla, de ellas las 4 nuevas del barrido P-03 en
sus líneas 29–32, con la sección «Barrido exhaustivo P-03» en la línea 34).
Cabecera CSV real (10 campos):
`id, fecha, entidad, app, tipo, severidad, titulo, evidencia, estado, accion`.
Las 20 filas tienen ancho 10 (verificado por parseo CSV propio, Anexo D).

**Reparto final (las 16 primeras filas sin renombrar —mapeo 1:1 a los enums
cerrados de la Orden §4— y las 4 nuevas naciendo ya dentro de los enums):**

- Por `estado`: **resuelto 9 · abierto 7 · documentado 4** (suma 20).
- Por `severidad`: **media 13 · baja 4 · alta 3** (suma 20; `critica` pertenece
  al enum cerrado pero tiene 0 usos actuales).
- Por `tipo`: calidad-dato 4, infra 3, bug 2, ci 2, dato-obsoleto 2,
  error-proceso 2, rendimiento 1, dato-erroneo 1, hueco-dato 1,
  divergencia-copias 1, premisa-obsoleta 1 (suma 20; los 11 valores del enum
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
| ERR-011 | Wotaku/EverythingMoe/AniPirate sin cosecha estructurada | media | abierto | **Hueco vivo**: cosechar con fuente aprobada antes de cualquier fila; es la causa directa de 29 de las 50 celdas `SD` finales de la matriz D (§3; 7 celdas de esas entidades pasaron a `PARCIAL` provisional en P-02 por evidencia de índice, sin cosecha 29-dic) |
| ERR-012 | Yugen: clon sin `.git` con parches aplicados, sin build verificado | media | resuelto | Baseline git local `e3f608e` (2.719 ficheros); **build no verificable** (Kotlin retirado) — el «resuelto» cubre el git, no el build; la fila quedó sin cambio de redacción en la corrección (ver C-HUECO-04 en el Anexo C) |
| ERR-013 | Pieza 06: dos copias divergentes | alta | resuelto | Fast-forward ejecutado 2026-12-29 (copia idéntica a cierre, diff 0); deduplicación editorial no aplica (etiquetas estructurales), validado VERDE ×3 |
| ERR-014 | Premisa «kotlinc/d8 ausentes» quedó como pendiente obsoleto | baja | resuelto | Premisa cerrada por orden del dueño (Kotlin retirado de este entorno); no reabrir sin orden nueva |
| ERR-015 | Snapshot Miyomi sync22 (22-dic) usado como catálogo | baja | resuelto | Sustituido por la API viva (191 apps, 2026-12-29); sync22 conservado solo como histórico |
| ERR-016 | 7 auditorías de subagentes Claude fallaron («Not logged in») sin reporte | media | resuelto | Aceptado por el dueño: barrido estructural propio en su lugar |
| ERR-017 | Guion restaurador Kotlin obsoleto: espera `/var/tmp/kc-2.3.10` x86_64; no debe ejecutarse tal cual | media | abierto | Decisión del dueño: reescribir a Termux o retirar con nota (**nueva en P-03**) |
| ERR-018 | Export de 34.010 líneas: 49 salidas truncadas irrecuperables | media | documentado | Aceptado: barrido estructural en su lugar; contenido truncado no reconstruible (**nueva en P-03**) |
| ERR-019 | Última respuesta perdida: el export termina en error de proveedor («Free usage limit») | media | documentado | Declarado en la verificación de contexto; la respuesta final no existe y no se inventa (**nueva en P-03**) |
| ERR-020 | Fallos de infraestructura al cargar tareas/chats (ECONNRESET, `127.0.0.1:1240`, «done» vacío) | media | resuelto | Relanzadas con método esqueleto-en-disco; verificado al reanudar (**nueva en P-03**) |

**Lectura de cierre de esta sección.** De las 20 filas, 7 siguen **abiertas**
(ERR-001, ERR-003, ERR-004, ERR-005, ERR-006, ERR-011 y ERR-017): cinco
dependen de mantenedores/issues ya abiertos, ERR-011 es el hueco de cosecha
que también deja 29 de las 50 celdas `SD` finales de la matriz D sin cosecha
estructurada, y ERR-017 queda a decisión del dueño (reescribir o retirar el
guion). **P-03 queda cerrado como barrido documentado**: el barrido exhaustivo
del workspace visible (2026-12-29) añadió ERR-017…ERR-020 con evidencia
verificada cita a cita en este cierre (Anexo D, D16) y descartó el resto con
motivo en `registro_errores.md` (registros canónicos FALLAS/cero-X, issues
externos, `[Feature]` de Kototoro, cosméticos); el residual es solo si la
Orden oficial exigía otro alcance (vía P-01). Como validación formal, C/D
quedan contrastados por re-parseo propio (Anexo D), con las salvedades
literales por fila citadas arriba; ninguna fila se da por cerrada como
entregable de la Orden original mientras la oficial siga ausente (P-01).

## 3 · Matriz actualizada con leyenda

**Fuente final medida en esta integración de cierre:**
`taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv`
(109 líneas = 1 cabecera `dimension,entidad,valor,evidencia` +
**108 filas de datos**) y su vista
`taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md`
(32 líneas, 12 filas de dimensiones).
Verificación dimensional ejecutada en este cierre:
**108 pares (dimensión, entidad) únicos, 0 duplicados** (108 = 12 × 9), y la
vista Markdown coincide celda a celda con el CSV (**0 diferencias**, Anexo D).

**Leyenda de valores — conjunto cerrado** (declarado en
`taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md:3,5` y en la
Orden reconstruida §5; las 12 dimensiones siguen siendo reconstruidas
provisionales, ver Anexo A):

| Valor | Significado declarado | Nº celdas (final P-02) | % de 108 |
|---|---|---|---|
| `SI` | Capacidad verificada con evidencia en disco por celda (clon/README/inventario/censo, según la columna `evidencia` del CSV) | 28 | 25,9 % |
| `PARCIAL` | Capacidad parcial o base presente con salvedad declarada en `evidencia` (incl. las 6 ex-`#N`, con el issue abierto citado en `evidencia`, y las 12 nuevas de P-02, con `archivo:línea`) | 23 | 21,3 % |
| `NO` | Sin la capacidad, declarado en la evidencia de la celda | 7 | 6,5 % |
| `SD` | **Sin datos verificados** (sin cosecha estructurada o falta de evidencia funcional en entidad censada; nunca inventado) | **50** | **46,3 %** |
| `#N` como valor | — (ninguna celda-valor es una referencia; las 6 referencias viven en `evidencia`) | **0** | **0 %** |
| **Total** | | **108** | **100 %** |

Desglose por prefijo de la evidencia declarada en el CSV (recomputado en este
cierre; suma 108): evidencia específica por celda (clon/README/censo/
inventario/ficha) ×33 · `sin cosecha estructurada…` ×29 · `SD declarado…` en
entidades censadas ×20 · `SD declarado tras barrido P-02…` ×1 ·
`PARCIAL provisional…` ×12 · `NO provisional…` ×7 · `PARCIAL:…` ×5 ·
`SI provisional…` ×1.
Ninguna celda conserva como única evidencia el literal genérico
`censos B 632c341` (0 celdas; los censos prueban catálogos/forks, no por sí
solos las dimensiones funcionales — Orden reconstruida §3).

**Antes→después histórico completo (tres fotos).** (1) *Foto inicial →
corrección C/D:* cambiaron 24 celdas — las 6 ex-`#N` pasaron a `PARCIAL` con
el issue en `evidencia` (Sync anizen #157 / shinku #138; Trackers anizen #147
/ shinku #142; Descubrimiento anizen #153 / shinku #139); 4 `SI` pasaron a
`PARCIAL` (Descubrimiento miyomi; Rendimiento kototoro y shinku; Documentacion
miyomi); y 14 celdas pasaron a `SD` (`SI`→`SD` ×8, `PARCIAL`→`SD` ×4,
`NO`→`SD` ×2) por falta de evidencia funcional suficiente. Saldo 1:
SI 40→28 · PARCIAL 5→11 · NO 9→7 · SD 48→62 · `#N` como valor 6→0.
(2) *Corrección → barrido P-02 (2026-12-29):* 12 celdas `SD`→`PARCIAL`
(ninguna a `SI`) con `archivo:línea` verificada cita a cita en este cierre —
Fuentes wotaku/everythingmoe/anipirate; Descubrimiento fmhy/wotaku/
everythingmoe/anipirate; Personalizacion fmhy; Privacidad anizen/shinku;
Accesibilidad kototoro; Documentacion wotaku (lista y líneas en Anexo D, D15–D16).
Saldo 2: SI 28 · PARCIAL 11→23 · NO 7 · SD 62→50 · `#N` 0. (3) *Barrido →
cierre 31-dic:* ningún valor cambia; solo se corrigen 3 textos de `evidencia`
(Accesibilidad/anizen: la mención real en `.md` es 1 sin auditoría, no 0;
Descubrimiento/fmhy y Personalizacion/fmhy: rutas completas de las citas).
Saldo neto inicial→final: SI −12 · PARCIAL +18 · NO −2 · SD +2 · `#N` −6
(4 coordenadas —Privacidad anizen/shinku, Descubrimiento y Personalizacion
fmhy— tocaron dos veces: degradadas a `SD` en (1) y reclasificadas en (2)).

**Desglose de las 50 celdas `SD` finales** (recomputado desde el CSV; detalle
celda a celda en el Anexo C):

- **29 `SD` «sin cosecha estructurada»**: wotaku ×9, everythingmoe ×10 y
  anipirate ×10 (las 3 entidades tienen 0 filas en `censos_resumen.csv` y el
  mismo hueco consta como ERR-011 en el lote C; en P-02 se reclasificaron 7
  de sus 36 celdas a `PARCIAL` provisional por evidencia de índice, siempre
  con la salvedad «sin cosecha estructurada 29-dic» en la propia evidencia).
- **21 `SD` declarados en entidades censadas** (sin evidencia funcional
  verificable, evidencia por celda en el CSV): appteka ×9, miyomi ×7, fmhy ×3,
  anizen ×1 y shinku ×1 (20 con prefijo `SD declarado…` + 1 con prefijo
  `SD declarado tras barrido P-02…`, Accesibilidad/anizen). La fila
  **Accesibilidad** queda `SD` en 8 de las 9 entidades: solo kototoro pasa a
  `PARCIAL` provisional (auditoría iOS 2026-10-29 con testing limitado
  declarado); shinku declara la suya sin medir y en anizen no hay auditoría
  en disco (8 de las 50).

### Matriz 12×9 (valores finales tras el barrido P-02, integrados al cierre del 2026-12-31)

Reproducida celda a celda desde
`taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv` (paridad
con su vista `.md` verificada: 0 diferencias):

| Dimension | anizen | kototoro | shinku | appteka | fmhy | wotaku | miyomi | everythingmoe | anipirate |
|---|---|---|---|---|---|---|---|---|---|
| Fuentes y contenido | SI | SI | SI | SI | SI | PARCIAL | SI | PARCIAL | PARCIAL |
| Extensiones y plugins | SI | SI | SI | SD | NO | SD | SD | SD | SD |
| Lector / reproductor | SI | SI | SI | SD | NO | SD | NO | SD | SD |
| Descargas y offline | SI | SI | SI | SD | NO | SD | NO | SD | SD |
| Sync y backup | PARCIAL | SI | PARCIAL | SD | NO | SD | SD | SD | SD |
| Trackers y seguimiento | PARCIAL | SI | PARCIAL | SD | NO | SD | SD | SD | SD |
| Descubrimiento y feed | PARCIAL | SI | PARCIAL | SI | PARCIAL | PARCIAL | PARCIAL | PARCIAL | PARCIAL |
| Personalizacion y temas | SI | SI | SI | SD | PARCIAL | SD | SD | SD | SD |
| Privacidad y seguridad | PARCIAL | SI | PARCIAL | SD | SD | SD | SD | SD | SD |
| Rendimiento | PARCIAL | PARCIAL | PARCIAL | SD | SD | SD | SD | SD | SD |
| Accesibilidad | SD | PARCIAL | SD | SD | SD | SD | SD | SD | SD |
| Documentacion y comunidad | SI | SI | SI | SI | SI | PARCIAL | PARCIAL | SD | SD |

**Lectura honesta de esta foto final.** Estructuralmente la matriz es un 12×9
real, sin huecos de forma y con valores cerrados; sustantivamente sigue
**incompleta en cobertura**: 50 de 108 celdas (46,3 %) están `SD` sin
evidencia verificada —29 sin cosecha estructurada en las tres entidades sin
cosecha y 21 declaradas en entidades censadas—, y las 12 dimensiones son
reconstruidas provisionales vigentes hasta que aparezca la Orden oficial.
El barrido P-02 bajó el `SD` de 62 a 50 reclasificando 12 celdas a `PARCIAL`
provisional con `archivo:línea` real (verificada cita a cita en el Anexo D);
ninguna subió a `SI`, porque ninguna acredita por sí sola la dimensión
completa: varias son evidencia de índice/índice enlazado (wotaku,
everythingmoe, anipirate) con la salvedad «sin cosecha 29-dic» escrita en la
propia celda. Las 6 antiguas celdas `#N` ya no son valores: son `PARCIAL` con
el issue abierto citado en la evidencia del CSV.

## 4 · Documentos de soporte

Todos los números de este informe salen de estos ficheros, re-medidos en disco
en el cierre del 2026-12-31 para las filas 5–8 y 19 (C, D y Orden, las tocadas
por P-02/P-03 y este cierre) y heredados de la medición del 2026-12-29 para el
resto, sin cambios desde entonces («OK» = existe y se leyó):

| # | Ruta (relativa a la raíz del repo) | Estado hoy | Qué aporta a este cierre |
|---|---|---|---|
| 1 | `docs/REPORTE-ESTADO-LOTES-2026-12-29.md` | OK · 4.549 B · 42 líneas · 12:20 | Lote A: inventario de la mañana; declara ausente la Orden v2.1 (líneas 4–6) y bloqueos de formato de C/D |
| 2 | `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md` | OK · 6.619 B · 75 líneas · 14:03 | Tracker por bloques y acta de la misión de verificación del contexto (5/5 pasos); pide al dueño campos/ejes/§5.2/§5.3 antes de C–F |
| 3 | `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md` | OK · 12.862 B · 148 líneas | Testigo principal de la Orden perdida: tabla A–H con plazos (líneas 38–47), 9 entidades canónicas (49–50) y preguntas §5 (97–105) |
| 4 | `taller-informes/lotes-C-H-exactos-2026-12-29.md` | OK · 28.343 B · 446 líneas · 16:49 | Aclaración exacta de C–H pedida por el dueño: qué exigía cada lote, dónde se supera el texto de la Orden, estado real y qué falta; incluye la corrección de alcance de E/F (líneas 414–446) |
| 5 | `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv` | OK · 21 líneas al cierre 31-dic | Lote C (datos, final): **20 filas** × 10 campos tras el barrido P-03 (§2) |
| 6 | `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md` | OK · 55 líneas al cierre 31-dic | Lote C (vista, final): mismas 20 filas; banner provisional en su línea 3, vocabulario en la 5 y sección «Barrido exhaustivo P-03» desde la 34 |
| 7 | `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv` | OK · 109 líneas al cierre 31-dic | Lote D (datos, final): 108 celdas en formato largo, valores cerrados `{SI, PARCIAL, NO, SD}`; SI 28 · PARCIAL 23 · NO 7 · SD 50 (§3) |
| 8 | `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md` | OK · 32 líneas al cierre 31-dic | Lote D (vista 12×9, final), leyenda en sus líneas 3 y 5 y conteo final en su línea 24 |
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
| 19 | `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` | **Reconstruida completa el 2026-12-29 17:10:07 y actualizada con P-02/P-03** (117 líneas al cierre) | Reconstrucción provisional desde fuentes citadas (banner en su línea 3): §4 fija el vocabulario cerrado de C (20 filas), §5 los ejes/valores de D (SD 50 tras P-02), §7 los huecos y §8 la validación con histórico antes→después y paridad corregida a 20×10. **No** es la Orden oficial (pendiente P-01 del Anexo C) |

La carpeta `taller-informes/lote-c-d-e-f-2026-12-29/` contiene hoy **7 ficheros**
(C ×2, D ×2, F ×3) y **ninguno de E**: el nombre de la carpeta no debe leerse
como entrega de E, cuyo documento vive en la fila 11 de esta tabla.

## 5 · Conclusiones y recomendaciones

**Conclusiones (sobre la foto final medida al cierre, 2026-12-31):**

1. **El ciclo A–H tiene artefacto en todos los lotes salvo G**, y G no es un
   olvido: está retirado por decisión del dueño (sin Kotlin no hay
   antes/después medibles aquí) y no se fabricó ninguna cifra. El estado
   correcto de G en el cierre es «retirado», no «pendiente».
2. **C y D existen, están corregidos y cerrados formalmente como
   reconstrucción provisional**: C cuadra **20×10** (16 originales sin
   renombrar + 4 del barrido P-03 con evidencia verificada) dentro de los
   enums cerrados de la Orden §4, y D cuadra 108 = 12×9 sin duplicados, con
   valores cerrados `{SI, PARCIAL, NO, SD}`, evidencia por celda y sin
   diferencias entre CSV y vista (validación de la Orden §8 contrastada por
   re-parseo propio y verificación cita a cita, Anexo D). Aun así siguen
   **provisionales** frente a la Orden oficial, que **no está en el repo ni
   apareció en el entorno** (Anexo C, P-01): ningún valor de §2/§3 se firma
   como texto original de la Orden. El alcance de C quedó además cerrado
   como barrido documentado del workspace visible (P-03), sin afirmar
   exhaustividad frente a la oficial.
3. **El hueco sustantivo nº 1 es de datos, no de forma**: 50 de 108 celdas de
   la matriz están `SD` (46,3 %; histórico: 48 iniciales → 62 tras la
   corrección → 50 tras P-02), de las que 29 vienen de tres entidades sin
   cosecha estructurada (wotaku, everythingmoe, anipirate = ERR-011) y 21
   son `SD` declarados en entidades censadas por falta de evidencia funcional
   verificable. La fila Accesibilidad está `SD` en 8 de las 9 entidades (solo
   kototoro es `PARCIAL` provisional, con testing limitado declarado).
   Mientras eso siga así, la matriz describe sobre todo a 6 entidades, no a
   las 9 canónicas.
4. **E y F cambian de significado con la corrección de alcance**: E ya no es
   «la arquitectura de un feed» en abstracto, sino sugerencias por app para
   ShinKu/AniZen/Yugen/Kototoro desde todas las fuentes; F sirve como registro
   de índices (11.113 únicos, DB íntegra, 3 excluidos por 404 verificados hoy)
   y **no** como feed consumible (le faltan los tipos A/B/C, metadatos, TTL y
   ranking de la propia arquitectura E). Cerrar F exige el piloto v2 mínimo
   definido en la revisión de F (§5 de ese documento), no más repos.
5. **La cronología importa para auditar**: el REPORTE de las 12:20 («NO
   EXISTE») era correcto a su hora y quedó superado a las 16:05 para C/D/F; la
   foto provisional de las ~17:03 de este borrador quedó superada por la
   corrección de C/D de las 17:09 y la Orden reconstruida completa de las
   17:10; y esas fotos quedaron a su vez superadas por los barridos P-02/P-03
   de la tarde del 29-dic (C 20 filas, D con 50 `SD`), integrados y verificados
   cita a cita en este cierre del 31-dic. Leer cualquiera de las anteriores
   hoy como estado final sería un error. Este informe cita siempre la foto
   con su fecha, y los valores anteriores solo aparecen como histórico
   antes→después.

**Recomendaciones (en orden):**

1. **Este cierre se versiona con salvedades visibles, no como oficial.** Los
   valores de C/D están integrados, re-medidos y verificados cita a cita
   (Anexo D); el fichero conserva el nombre `…-BORRADOR.md` y las salvedades
   P-01/P-02 quedan a la vista en cabecera y Anexo C. Si aparece la Orden
   oficial o llega cosecha nueva, se re-miden los conteos, se renueva el
   Anexo D y se registra el cambio en el Anexo B antes de volver a versionar.
2. **Resolver la Orden ausente por una de dos vías y dejar constancia**:
   (a) aparece la oficial —si difiere, prevalece y el vocabulario cerrado
   provisional (§4/§5 de la reconstruida) se migra—, o (b) el dueño confirma
   por escrito la reconstrucción (10 campos y enums de C; 12 dimensiones, 9
   entidades y escala `{SI, PARCIAL, NO, SD}` de D). Hasta entonces, mantener
   visible la aclaración provisional de la cabecera.
3. **Atacar el hueco ERR-011 antes que cualquier cosmética**: cosecha real de
   wotaku/everythingmoe/anipirate con fuente aprobada, o renuncia expresa y
   firmada a las 29 celdas que quedan `SD` en esas entidades. En paralelo,
   decidir si las 21 `SD` declaradas en entidades censadas (sobre todo la fila
   Accesibilidad, `SD` en 8 de las 9) se miden con auditoría por celda o se
   aceptan como `SD` declarado permanente.
4. **No duplicar issues ya abiertos** al seguir E/F: ShinKu #139/#88/#127,
   AniZen #153/#142/#156, Kototoro #1304/#1197, Yugen #80/#77 (verificados
   con `gh` en los documentos de E/F). Y respetar los alcances: AniZen solo
   vídeo (error #154/#159 ya corregido), ShinKu solo manga, Kototoro
   manga+novela+vídeo.
5. **Dejar G como retirado y no reabrirlo sin entorno con toolchain**: si el
   dueño lo reabre, las ≥3 mediciones antes/después deben producirse allí,
   con fecha nueva; nunca rellenarlas desde este entorno.
6. **Mantener la disciplina de publicación**: commit limitado a los ficheros
   de ámbito declarados, push a GitHub y GitLab sin force-push y con
   `ls-remote` verificado, escaneo de secretos sin formas reales antes de
   commitear, sin abrir/editar/comentar issues en esta tarea, y con la lista
   revisada minuciosamente, documentada y probada (Anexo D).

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
el Anexo C; residual en el pendiente P-01). Los barridos P-02/P-03 de la tarde
del 29-dic actualizaron después esa reconstruida (C 20 filas, D con 50 `SD`)
y este cierre del 31-dic la re-verificó sin cambiar ningún valor de C/D: la
provisionalidad frente a la oficial (P-01) permanece intacta.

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
original de la Orden; las cifras de §2/§3 son las finales tras P-02/P-03,
provisionales solo frente a la oficial en los términos del Anexo C (P-01, y
P-02 como cobertura `SD` restante; P-03 cerrado como barrido documentado).

### A.2 Fuentes leídas completas para esta foto

`docs/REPORTE-ESTADO-LOTES-2026-12-29.md` (42 líneas) ·
`docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md` (75 líneas) ·
`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md` (148 líneas; §1 y §5 en detalle) ·
`taller-informes/lotes-C-H-exactos-2026-12-29.md` (446 líneas, incl. su
corrección de alcance final) ·
`docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` (117 líneas al cierre,
reconstrucción completa con P-02/P-03: §0 búsqueda sin original, §4/§5
vocabulario provisional cerrado, §7 huecos, §8 validación con histórico) ·
`taller-informes/feed-arquitectura-E-2026-12-29.md` (460 líneas) ·
`taller-informes/feed-piloto-F-revision-2026-12-29.md` (99 líneas) · los 7
ficheros de `taller-informes/lote-c-d-e-f-2026-12-29/` en su estado final
(C `.csv`/`.md` y D `.csv`/`.md` corregidos el 2026-12-29 a las 17:09 y
completados la tarde de ese día con P-02/P-03) ·
`taller-informes/censos-2026-12-29/censos_resumen.csv` y el listado de su
carpeta. En este cierre del 31-dic, C y D se recibieron ya con P-02/P-03 en
disco y solo se han re-verificado (script propio + apertura cita a cita de
cada `archivo:línea` nueva en clones/docs, Anexo D); los únicos cambios en
C/D son 3 correcciones de texto de `evidencia` sin tocar ningún valor.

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
| 2026-12-29 tarde (~17:59 →) | Barridos P-02/P-03 completados en disco: D reclasifica 12 `SD`→`PARCIAL` con `archivo:línea` (SD 62→50) y C añade ERR-017…ERR-020 con evidencia (16→20 filas), con el resto descartado con motivo | `registro_errores.md` («Barrido exhaustivo P-03»), `MATRIZ-COBERTURA-12x9.md` (notas P-02) y `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` §4/§5/§7/§8 |
| 2026-12-31 | **Cierre del Lote H**: verificación propia de forma, paridad y cada cita `archivo:línea` nueva; integración completa de este informe (cabecera, §1–§5, Anexos B/C/D) con la foto final C 20 / D 50 `SD`; corrección de 3 textos de evidencia y de la paridad stale de la Orden §8, sin cambiar valores | Anexo D de este informe (pruebas D1–D17 con salida); commit+push de los 6 ficheros de ámbito a GitHub+GitLab sin force-push |

### A.4 Cómo se midió cada número (reproducible)

- **Lote C (validación csv/md re-ejecutada en este cierre con script
  propio):** parseo CSV con el módulo `csv` (cabecera exacta de 10 campos,
  nº de filas, ancho 10 por fila, Counter de `estado`/`severidad`/`tipo`,
  pertenencia de los tres campos a los enums cerrados de la Orden §4
  —`critica` ∈ enum con 0 usos—, fechas ISO `AAAA-MM-DD` válidas ×20 e ids
  ERR-001…ERR-020) + paridad celda a celda entre el CSV y la tabla del `.md`
  (**0 diferencias**, 20 filas `| ERR-`). Contrasta el ítem C del §8 de la
  Orden reconstruida, ya actualizado a 20×10.
- **Lote D (validación csv/md re-ejecutada en este cierre con script
  propio):** parseo CSV (108 filas, Counter de `valor` ∈
  `{SI, PARCIAL, NO, SD}` y de prefijos de `evidencia`, pares únicos
  `(dimension, entidad)` con `set`, desglose `SD` por entidad —wotaku 9,
  everythingmoe 10, anipirate 10, appteka 9, miyomi 7, fmhy 3, anizen 1,
  shinku 1— y por prefijo —29 sin cosecha estructurada + 20 `SD declarado` +
  1 `SD declarado tras barrido`—, lista de las 6 celdas ex-`#N` y de las 12
  nuevas de P-02, ahora `PARCIAL` con su `archivo:línea` citada)
  + paridad celda a celda entre la vista Markdown y el CSV (**0
  diferencias**, 12 filas de dimensiones). Contrasta los ítems D y de
  paridad del §8 de la Orden reconstruida.
- **Verificación cita a cita `archivo:línea` (esta integración):** apertura
  real de cada fichero citado en clons/docs —repo, `~/projects/fmhy-edit`,
  `~/projects/AniZen`, `~/projects/ShinKu`, `~/projects/Kototoro`— para las
  12 celdas P-02, las 4 filas ERR-017…ERR-020 y las evidencias `SD` nuevas de
  Accesibilidad (anizen/shinku), comprobando que la línea existe y que su
  contenido respalda lo afirmado. Resultado: todas resuelven salvo una
  afirmación falsa («0 menciones en .md» en AniZen: hay 1 mención sin
  auditoría, `spec.md:16`), corregida en el CSV sin cambiar el valor `SD`;
  más 2 precisiones de ruta completa (búsqueda fmhy y `ThemeDropdown.vue`)
  también sin cambio de valor. Ninguna celda se revierte a `SD` por cita
  falsa ya corregida y ninguna evidencia inventada queda en pie (detalle en
  Anexo D, D16).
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
  23/108 = 21,3 %; 7/108 = 6,5 %; 50/108 = 46,3 %; suman 100,0 % con redondeo
  a un decimal). Los de las fotos anteriores (62/108 = 57,4 % tras la
  corrección; 48/108 = 44,4 %, 40/108 = 37,0 %, 9/108 = 8,3 %, 5/108 = 4,6 %,
  6/108 = 5,6 % al inicio) solo se citan como histórico antes→después.

### A.5 Reglas respetadas en esta tarea

Ámbito de este cierre: solo los 6 ficheros declarados en la cabecera (con
2 precisiones en la Orden §8 y 3 textos de evidencia en el CSV de D, sin
cambiar valores), sin crear ficheros nuevos versionados; originales en
`~/.antigem/uploads` intactos y clones en solo lectura. Commit de esos 6
ficheros con push a GitHub y GitLab sin force-push (fetch previo de ambos,
rebase+autostash solo si hiciera falta, `ls-remote` final coincidente), tras
escanear el diff en busca de secretos con formas reales (0). Sin
abrir/editar/comentar issues en GitHub (solo lectura ya hecha por otros
documentos, citada como insumo). Este documento no trata la clave de
OpenRouter por decisión cerrada del dueño, y ningún secreto se imprime.

## Anexo B · Registro de cambios del borrador

| Fecha | Cambio | Fuente |
|---|---|---|
| 2026-12-29 | Creación del borrador H con estructura completa (5 apartados + anexos A–D) tras relanzamiento por fallo de infraestructura; esqueleto guardado en disco antes de rellenar | Instrucción PASO 10 de Jarvis (contexto verificado 2026-12-29 ~17:01) |
| 2026-12-29 | Relleno completo v1: §1 con la tabla A–H a la foto de las ~17:03, §2 con las 16 filas ERR-001…016 y sus repartos, §3 con la matriz 12×9 reproducida y su leyenda (48 `SD` = 44,4 %), §4 con 19 documentos de soporte, §5 con conclusiones y recomendaciones | Re-medición en disco del 2026-12-29 (Anexo A.4): parseos CSV/Markdown de C y D, parseo XML y SQLite de F, existencia/tamaño/mtime de cada ruta citada |
| 2026-12-29 | Anexos A–D completos: metodología con la aclaración provisional de la Orden ausente, lista exacta de huecos C-HUECO-01…04 y D-HUECO-01…05 con coordenadas e instrucción de actualización en 8 pasos, y checklist de revisión con resultados D1–D15 | Mismos insumos; huecos tomados de los apartados (d) de C y D en `taller-informes/lotes-C-H-exactos-2026-12-29.md` y re-medidos celda a celda hoy |
| 2026-12-29 ~17:07 | Ajuste por hecho nuevo de la tarea paralela: apareció el esqueleto de `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` (17:05:21; §4/§5 «pendiente»). Se actualizan cabecera, §4 fila 19, Anexo A.1 y huecos C-HUECO-01/D-HUECO-05: la cita deja de ser colgante pero aún no valida nada. Se expanden además las abreviaturas de rutas C/D a rutas completas para la extracción D13 | Re-verificación en disco ~17:06–17:07 (mtime/tamaño del fichero paralelo leído como insumo; C/D sin cambios desde las 16:05:30) |
| 2026-12-29 | **Integración final del paso 10 tras la corrección de C/D** (único fichero tocado: este borrador): cabecera y §1 con la foto final; §2 con C final (16×10 **sin cambio de valores**, enums cerrados: estado 8/6/2, severidad 9/4/3 + `critica` en enum con 0 usos, tipo 11 valores); §3 con D final reproducida del CSV (108 celdas solo `{SI, PARCIAL, NO, SD}`: SI 28 · PARCIAL 11 · NO 7 · SD 62 · `#N` como valor 0; antes→después histórico SI 40·PARCIAL 5·NO 9·SD 48·`#N` 6, 24 celdas cambiadas); §4/§5/Anexos A, C y D renovados. Huecos C-HUECO-01…04 y D-HUECO-01…05 marcados resueltos/cerrados como declaración en el Anexo C; pendientes finales solo P-01 (Orden oficial), P-02 (62 `SD`), P-03 (alcance C) | Fuentes exactas re-leídas y re-parseadas en disco: `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` (15.226 B · 100 líneas · 17:10:07; §4 líneas 58–64, §5 líneas 66–73, §7 líneas 79–84, §8 líneas 86–95) · `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv` (4.539 B · 17 líneas · 16:05:30, 16×10) · `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md` (7.083 B · 35 líneas · 17:09:40; banner línea 3) · `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv` (12.411 B · 109 líneas · 17:09:24, 108 celdas) · `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md` (3.871 B · 31 líneas · 17:09:35). Conteos contrastados por re-parseo propio de ambos CSV (Anexo D) |
| 2026-12-29 17:48 | **Registro de la aprobación del dueño y del commit local**: cabecera actualizada (commit local autorizado, sin push; aprobación del vocabulario provisional fechada) y Anexo C (P-01 actualizado: confirmado el vocabulario, pendiente solo la Orden oficial). Sin cambio de valores en §1–§3 ni en los CSV de C/D | Mensaje del dueño del 2026-12-29 17:33 que aprueba el vocabulario provisional de Orden/C/D, mantiene separado el nº 1 (OPDS público), da el visto bueno a los 7 títulos de Kototoro si son descriptivamente intuitivos y autoriza el commit; registrado tras la verificación del contexto ejecutada ese mismo día |
| 2026-12-29 ~17:59 → tarde | **Cierre P-02/P-03 completado** (sustituye sin duplicar la fila-esqueleto de las ~17:59): barrido de evidencia real en clones `~/projects/{Kototoro,ShinKu,AniZen,Yugen,fmhy-edit}` y censos/docs existentes —regla: sin evidencia ⇒ `SD` declarado / sin fila inventada—. **P-02:** 12 celdas `SD`→`PARCIAL` con `archivo:línea` (ninguna a `SI`): Fuentes wotaku/everythingmoe/anipirate; Descubrimiento fmhy/wotaku/everythingmoe/anipirate; Personalizacion fmhy; Privacidad anizen/shinku; Accesibilidad kototoro; Documentacion wotaku. D pasa de SI 28 · PARCIAL 11 · NO 7 · SD 62 a **SI 28 · PARCIAL 23 · NO 7 · SD 50**. **P-03:** barrido exhaustivo del workspace visible con +4 filas con evidencia (ERR-017 guion restaurador obsoleto; ERR-018/ERR-019 export de 34.010 líneas truncado y cerrado por error de proveedor; ERR-020 fallos de infra al cargar chats/tareas) y el resto descartado con motivo (registros canónicos FALLAS/cero-X, issues externos, `[Feature]` de Kototoro, cosméticos, ver `registro_errores.md`). C pasa de 16 a **20 filas** (estado 9/7/4, severidad media 13 · baja 4 · alta 3). La Orden reconstruida §4/§5/§7/§8 y las vistas `.md` de C/D se actualizan con estas fotos | Relanzamiento de Jarvis 2026-12-29 ~17:59 (verificado en disco al recibirlo: HEAD `b373450`, C 16 filas, D `SD` 62) y barridos P-02/P-03 ya presentes en disco al inicio de este cierre (C 20 filas, D `SD` 50) |
| 2026-12-31 | **Cierre e integración final del Lote H (este informe)** —único entregable de esta entrada—: cabecera con foto final recomputada (C 20; D SI 28 · PARCIAL 23 · NO 7 · SD 50, desglose `SD` 29 sin cosecha estructurada + 21 censadas); §1 con la tabla A–H al 31-12; §2 con las 20 filas y sus conteos (estado 9/7/4, severidad media 13 · baja 4 · alta 3); §3 con la matriz 12×9 final reproducida del CSV, leyenda, desglose por prefijo recomputado e histórico antes→después completo (SI 40/P5/NO9/SD48/#N6 → SI28/P11/NO7/SD62 → SI28/P23/NO7/SD50); §4/§5 renovados; Anexo C con P-02 actualizado a 50 `SD` con desglose y P-03 cerrado como barrido documentado (residual solo vía P-01); Anexo D con las pruebas reales de este cierre. Correcciones sin cambio de valor: 3 textos de `evidencia` en el CSV de D (la falsa «0 menciones» de Accesibilidad/anizen → 1 mención real sin auditoría; rutas completas en Descubrimiento/fmhy y Personalizacion/fmhy) y la paridad stale «C 16×10» de la Orden §8 → 20×10. Versionado: commit de los 6 ficheros de ámbito con push a GitHub+GitLab sin force-push | Script propio de este cierre (Anexo D, D1–D17): conteos C/D, paridad CSV↔MD 20/20 y 108/108, y apertura cita a cita de las 12 celdas P-02 + ERR-017…ERR-020 + `SD` de Accesibilidad en clones/docs (todas resuelven; 1 afirmación falsa corregida, 0 celdas revertidas por cita falsa) |

## Anexo C · Huecos C/D cerrados y pendientes provisionales reales

Tras la corrección de C/D y los barridos P-02/P-03 ya entregados en disco, los
nueve huecos originales de este informe quedan marcados **resueltos** (o
**cerrados como declaración** / **como barrido documentado**, cuando el
tratamiento correcto era declarar el hueco o barrer con descarte motivado en
vez de rellenar) con su verificación contrastada: la validación declarada en
el §8 de `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`, re-ejecutada por
re-parseo propio de ambos CSV y de sus gemelos `.md` en este cierre, más la
apertura cita a cita de cada `archivo:línea` nueva (Anexo D). Ningún hueco
cerrado se ha rellenado con un valor inventado. Los **pendientes finales
abiertos** son P-01 (Orden oficial) y P-02 (50 `SD` restantes, actualizado con
desglose); **P-03 queda cerrado como barrido documentado**, con residual solo
frente a la Orden oficial vía P-01. Nada más de C/D queda pendiente de corrección.

### C — `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv` y gemelo `.md` (20 filas × 10 campos, tras el barrido P-03)

| Hueco | Estado tras la corrección | Verificación contrastada / residual |
|---|---|---|
| **C-HUECO-01 · Cita a la reconstruida** | **RESUELTO** (como reconstrucción provisional documentada) | La reconstruida ya no es un esqueleto: su §4 fija campos y enums de C y su §8 declara la validación con histórico; la cita resuelve a contenido. Contrastado en este cierre: `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md:3` (banner), `:5` (vocabulario) y `:7` (cita al §4) frente a la Orden §4, y re-parseo C 20×10 dentro de enums (Anexo D). Residual: la reconstrucción no es la oficial → P-01 |
| **C-HUECO-02 · Campos y vocabularios** | **RESUELTO** (vocabulario cerrado provisional) | Orden §4 (enums cerrados) y `registro_errores.md:5`; mapeo 1:1 sin renombrar las 16 filas originales y las 4 nuevas nacidas ya dentro de los enums. Contrastado por re-parseo propio: cabecera exacta de 10, los 20 valores de `tipo` ∈ 11 valores (incl. `premisa-obsoleta`), `severidad` ∈ {baja, media, alta, critica} (en uso: media 13, baja 4, alta 3; `critica` 0) y `estado` ∈ {abierto, resuelto, documentado} (resuelto 9, abierto 7, documentado 4). Residual frente a la oficial → P-01 |
| **C-HUECO-03 · Alcance del barrido** | **CERRADO como barrido documentado (P-03)**; residual solo vía P-01 | Barrido exhaustivo del workspace visible ejecutado el 2026-12-29 y documentado en `registro_errores.md` («Barrido exhaustivo P-03», desde su línea 34): +4 filas con evidencia verificada cita a cita en este cierre (ERR-017 restaurador obsoleto, `diagnostico-kotlin-2026-12-29.md:38,184` + `restaurar-toolchain-kotlin.sh:11-15`; ERR-018 export truncado, `verificacion-contexto-2026-12-29.md:21,104`; ERR-019 respuesta final perdida, `:107,187,206`; ERR-020 fallos infra, `verificacion-contexto-20261229-1741.md:50,64,77,156`) y resto de candidatas descartado con motivo (registros canónicos FALLAS/cero-X, issues externos, `[Feature]` de Kototoro, cosméticos). No se afirma exhaustividad frente a la Orden oficial ausente: si exigía otro alcance, ese residual es P-01. Sin inventar filas |
| **C-HUECO-04 · Filas a revalidar una a una** | **RESUELTO en validación formal**; sin cambio de redacción por fila | Contrastado en este cierre contra el ítem C del §8 de la Orden: 20×10, ids ERR-001…020, fechas ISO válidas ×20, valores dentro de enums y paridad CSV↔MD **0 diferencias**. Las salvedades literales permanecen visibles en §2 y no se ocultan: ERR-001/003/004/005/006/011/017 `abierto` por issues, cosecha o decisión pendiente; ERR-014 `resuelto` por retirada de Kotlin ordenada por el dueño; ERR-012 `resuelto` cubre el git local y su acción sigue diciendo «build no verificable (Kotlin retirado)»; la acción de ERR-002 sigue citando la memoria de alcances, que **no** se usa aquí como ruta verificable (la evidencia de la fila es la de su columna `evidencia` en el CSV) |

### D — `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv` y gemelo `.md` (108 celdas, valores cerrados)

Dimensiones abreviadas abajo: FU Fuentes y contenido · EX Extensiones y
plugins · LE Lector/reproductor · DE Descargas y offline · SY Sync y backup ·
TR Trackers y seguimiento · DF Descubrimiento y feed · PT Personalizacion y
temas · PS Privacidad y seguridad · RE Rendimiento · AC Accesibilidad ·
DC Documentacion y comunidad.

| Hueco | Estado tras la corrección | Verificación contrastada / residual |
|---|---|---|
| **D-HUECO-01 · `SD` sin cosecha estructurada** | **Actualizado por P-02**; pendiente sustantivo → P-02 (ERR-011) | De las 36 celdas sin cosecha del censo (`632c341`, 0 filas en las 3 entidades; mismo hueco que ERR-011), 7 pasan a `PARCIAL` provisional en P-02 por evidencia de índice verificada (Fuentes wotaku/everythingmoe/anipirate; Descubrimiento wotaku/everythingmoe/anipirate; Documentacion wotaku), siempre con la salvedad «sin cosecha estructurada 29-dic» en la propia evidencia. Quedan **29 `SD`** con prefijo `sin cosecha estructurada…` (wotaku 9, everythingmoe 10, anipirate 10), contrastado por re-parseo. Ninguna se rellenó sin fuente; quedan `SD` hasta cosecha real estructurada (P-02) |
| **D-HUECO-02 · `SD` en entidades censadas** | **Actualizado por P-02**; pendiente sustantivo → P-02 | Quedan **21 `SD`** en entidades censadas (appteka 9, miyomi 7, fmhy 3, anizen 1, shinku 1: 20 con prefijo `SD declarado…` + 1 `SD declarado tras barrido P-02…` en Accesibilidad/anizen, ya corregida su cita falsa de «0 menciones» a la mención real sin auditoría). En P-02 salieron de `SD` por evidencia propia: Privacidad anizen/shinku, Descubrimiento y Personalizacion fmhy, y Accesibilidad kototoro. La fila AC ya no está completa en `SD`: queda `SD` en 8 de las 9 (kototoro `PARCIAL` provisional; shinku declara la suya sin medir). Seguirán `SD` hasta auditoría por celda (P-02) |
| **D-HUECO-03 · 6 celdas `#N`** | **RESUELTO** | Las 6 coordenadas son `PARCIAL` en el CSV final y el `#N` vive en `evidencia` con verificación `gh` del 2026-12-29: (SY, anizen) #157 y (SY, shinku) #138; (TR, anizen) #147 y (TR, shinku) #142; (DF, anizen) #153 y (DF, shinku) #139 —capacidad base en el clon + feature `[Feature]` OPEN (sync E2EE, tracker Hikka, News RSS/Atom)—. Regla en la Orden §5 línea 72 y resumen en `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md:28`. Contrastado por re-parseo: 0 celdas con valor `#N`; las 6 referencias aparecen en `evidencia` |
| **D-HUECO-04 · Ejes y escala** | **RESUELTO** (como reconstrucción provisional cerrada) | Orden §5 líneas 69–71: las 9 entidades son las canónicas de `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:49-50` (único eje acreditado en testigos), las 12 dimensiones son las reconstruidas el 29-dic (con «Personalizacion»/«Documentacion» sin tilde, tal como están en el CSV/MD) y los valores de celda quedan en el conjunto **cerrado** `{SI, PARCIAL, NO, SD}`. Declarado también en `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md:5`. Residual frente a los ejes originales → P-01 |
| **D-HUECO-05 · Cita y evidencia genérica** | **RESUELTO** | La cita resuelve al §5 completo de la reconstruida (líneas 66–73), igual que C-HUECO-01, y aplica la regla del §3 de la Orden: los censos `632c341` prueban catálogos/forks, no dimensiones; por eso la evidencia va por celda (clon/README/inventario/ficha/censo según el caso, o `SD` declarado). Contrastado por re-parseo: **0 celdas** conservan como única evidencia el literal `censos B 632c341` (antes, histórico: ×66 en bloque); desglose final por prefijo en §3. Las celdas `SD` comparten fórmula declarada, no evidencia inventada (→ P-02) |

**Transversal a C y D:** en este cierre los 6 ficheros de ámbito (la carpeta
del lote C/D, la Orden reconstruida y este informe) se versionan juntos en un
solo commit, con push a GitHub y GitLab sin force-push y verificación
`ls-remote` de HEAD coincidente en ambos (Anexo D, D12/D17). Ningún otro
fichero del repo entra en ese commit.

### Pendientes finales (lista cerrada: P-01 y P-02 abiertos; P-03 cerrado)

| # | Pendiente provisional real | Qué lo cierra |
|---|---|---|
| **P-01** | **Orden v2.1 oficial ausente en todo el entorno.** La búsqueda de la reconstruida (§0/§0.1: 0 ficheros `*ORDEN-V2*` antes de reconstruirla; ningún texto original de campos/ejes/vocabularios) y su §7.1 lo dejan como hueco declarado. El vocabulario cerrado provisional de C (Orden §4) y las dimensiones/valores de D (Orden §5) rigen **hasta que aparezca la oficial**; si difiere, prevalece y se migra. Alternativa de cierre: confirmación escrita del dueño de la reconstrucción. **Actualización registrada el 2026-12-29:** el dueño aprobó el vocabulario provisional a las 17:33, por lo que la vía de confirmación del dueño queda cumplida para el vocabulario; P-01 permanece abierto solo por la ausencia de la Orden oficial | Aparición de la Orden oficial (la confirmación del vocabulario ya consta) |
| **P-02** | **50 celdas `SD` sin evidencia verificada suficiente (actualizado con desglose tras el barrido P-02)**: 29 «sin cosecha estructurada» (wotaku 9, everythingmoe 10, anipirate 10; ERR-011 sigue abierto por la cosecha) y 21 declaradas en entidades censadas (appteka 9, miyomi 7, fmhy 3, anizen 1, shinku 1; la fila Accesibilidad queda `SD` en 8 de las 9, salvo kototoro `PARCIAL` provisional). Ninguna debe rellenarse sin fuente; las 12 reclasificadas a `PARCIAL` en P-02 llevan su salvedad en la evidencia y no cuentan como cobertura completa | Cosecha real y auditoría funcional por celda, o aceptación expresa y firmada de mantenerlas `SD` |
| **P-03** | **CERRADO como barrido documentado (2026-12-29)**: barrido exhaustivo del workspace visible ejecutado y documentado en `registro_errores.md` (+4 filas con evidencia ERR-017…ERR-020 verificadas cita a cita; resto descartado con motivo). Residual solo si la Orden oficial exigía un alcance distinto → vía P-01 | Hecho el barrido sobre el workspace visible; el residual lo cierra solo la Orden oficial (P-01) |

Fuera de esta tabla no queda ningún pendiente de corrección de C/D. Los
abiertos son P-01 y P-02, visibles en cabecera: son salvedades del cierre,
no defectos ocultos de forma.

### Instrucción de actualización paso a paso (para cuando se cierre un pendiente P-01…P-03)

Los pasos 1–5 y 7 ya se ejecutaron para la corrección de C/D y para los
barridos P-02/P-03 integrados en este cierre (foto final de §1–§3, re-medición
cita a cita y Anexo D renovado). Quedan como procedimiento para el día en
que aparezca la Orden oficial o llegue cosecha/auditoría para las `SD`:

1. **Congelar la foto nueva:** anotar fecha/hora y mtimes de los ficheros
   afectados; trabajar solo sobre esa copia (no sobre la foto final del 29-dic).
2. **Re-medir antes de tocar texto:** ejecutar los parseos del Anexo A.4 y
   guardar los conteos nuevos (filas C, reparto por estado/severidad/tipo;
   celdas D por valor, `SD` desglosado y pares únicos). Si algún total no
   cuadra (20×10 en C salvo cambio de alcance ordenado, 108 = 12×9 en D),
   parar y resolverlo antes de redactar.
3. **Sustituir en §2** únicamente las filas/coordenadas afectadas por el
   disparador (oficial, alcance o evidencia nueva) con los valores finales
   y su fuente; si cambia el vocabulario, recalcular repartos completos.
4. **Sustituir en §3** únicamente las coordenadas afectadas, fila a fila;
   recalcular los porcentajes sobre 108 y el desglose de `SD` (hoy 29 + 21).
5. **Actualizar §1** (tabla A–H) y **§5** (conclusiones) solo en lo que el
   disparador cambie de verdad; no reescribir conclusiones que sigan vigentes.
6. **Registrar el cambio en el Anexo B** (fecha, qué se sustituyó, fuente) y
   retirar de la cabecera/Anexo A la marca provisional **solo** si la Orden
   oficial apareció o el dueño confirmó la reconstrucción por escrito.
7. **Repetir el Anexo D completo** sobre el borrador ya actualizado y dejar
   sus resultados escritos; cualquier ruta citada que no exista se corrige
   o se retira antes de seguir.
8. **Versionar solo tras verificar:** commit limitado a los ficheros de
   ámbito, escaneo de secretos sin formas reales, push a GitHub y GitLab
   sin force-push (fetch previo; rebase+autostash solo si un push es
   rechazado) y `ls-remote` con GitHub = GitLab = HEAD antes de reportar.

## Anexo D · Checklist de revisión y resultados de pruebas

Pruebas **re-ejecutadas en este cierre el 2026-12-31 con script propio**
(python3, módulos `csv`/`xml.etree`/`sqlite3`), sobre el estado final en disco
tras P-02/P-03: re-parseo propio de **ambos CSV** y de sus gemelos `.md`,
contraste de la validación declarada en el §8 de la Orden reconstruida,
apertura cita a cita de cada `archivo:línea` nueva en clones/docs (solo
lectura), extracción de rutas citadas y escaneo de secretos del diff. Salida
real, resumida por fila: C = 20 filas (resuelto 9 · abierto 7 · documentado 4;
media 13 · baja 4 · alta 3); D = 108 celdas (SI 28 · PARCIAL 23 · NO 7 ·
SD 50; 108 pares únicos); paridad CSV↔MD con **0 diferencias** en C (20/20) y
en D (108/108). Las pruebas de las fotos del 2026-12-29 quedan como histórico
en el Anexo B; ninguna fila conserva un resultado «fuera de ámbito».

| # | Comprobación | Resultado |
|---|---|---|
| D1 | Lote C en CSV: cabecera, nº de filas, ancho, enums y reparto por campo | **OK** — cabecera de 10 campos exacta; **20 filas** `ERR-001`…`ERR-020`, todas de ancho 10; estado resuelto 9 · abierto 7 · documentado 4, severidad media 13 · baja 4 · alta 3 (`critica` en el enum cerrado con 0 usos), tipos suman 20 (calidad-dato 4, infra 3, bug/ci/dato-obsoleto/error-proceso 2, resto 1; los 11 valores del enum en uso, incl. `premisa-obsoleta` ×1); fechas ISO válidas ×20 |
| D2 | Lote C en Markdown: mismas filas que el CSV | **OK** — 55 líneas en total (banner provisional línea 3), **20 filas `ERR-`** con los mismos ids/valores en el mismo orden y paridad celda a celda **0 diferencias** contra el CSV (20/20) |
| D3 | Lote D en CSV: dimensiones reales 12×9 | **OK** — **108 filas**, 12 dimensiones × 9 entidades, **108 pares únicos, 0 duplicados** |
| D4 | Lote D: reparto por valor, suma y desglose `SD` | **OK** — `SI` 28 + `PARCIAL` 23 + `NO` 7 + `SD` 50 = **108** (`#N` como valor: **0**); `SD` por entidad: anizen 1, kototoro 0, shinku 1, appteka 9, fmhy 3, wotaku 9, miyomi 7, everythingmoe 10, anipirate 10 (= 50; 29 sin cosecha estructurada + 21 en censadas); evidencia por prefijo (todas las celdas) 33+29+20+1+12+7+5+1 = 108 |
| D5 | Lote D: vista Markdown contra CSV, celda a celda | **OK** — 12 filas de dimensiones, **0 diferencias** entre la tabla MD y el CSV (108/108), incluidas las 6 `PARCIAL` ex-`#N` y las 12 `PARCIAL` de P-02 |
| D6 | Existencia de las rutas de §4 | **OK** — las 19 rutas de §4 contando la carpeta de censos **existen** (filas 5–8 y 19 re-medidas al cierre: C 21/55 líneas, D 109/32, Orden 117; resto sin cambios desde el 2026-12-29). La única ausencia declarada sigue siendo la Orden v2.1 **oficial** (Anexo C, P-01), no la reconstruida |
| D7 | Piloto F: XML parseable y conteos por categoría (re-ejecutado al cierre) | **OK** — raíz `opml 2.0`; **11.471 outlines** = 11.467 hojas + 4 categorías (miyomi 174, fmhy 4.802, megacenso 5.532, appteka 959) |
| D8 | Piloto F: SQLite íntegra y excluidos por 404 ausentes (re-ejecutado al cierre) | **OK** — `integrity_check = ok`; `repos` = **11.113** filas; `corrida` = (1, 2026-12-29, 11113, 3); los 3 repos 404 (`cranci1/sora`, `kodjodevf/mangayomi`, `kodjodevf/mihon`) aparecen **0** veces en cualquier columna de `repos` |
| D9 | Censos B: carpeta y resumen coherentes con la matriz | **OK** — 10 ficheros en `taller-informes/censos-2026-12-29/`; resumen con 6 entidades con datos y 3 en 0 filas, de donde salen las 29 celdas `SD` sin cosecha estructurada de las 50 finales (las otras 7 de esas entidades son `PARCIAL` provisional por índice, con salvedad en la celda); las otras 21 `SD` son de entidades censadas por falta de evidencia funcional (los censos prueban catálogos/forks, no dimensiones — Orden §3) |
| D10 | Aritmética de porcentajes de §3 e histórico | **OK** — 28/108 = 25,9 %; 23/108 = 21,3 %; 7/108 = 6,5 %; 50/108 = 46,3 % (suman 100,0 % con redondeo a un decimal). Cuadre por etapas: inicial SI40/P5/NO9/SD48/#N6 → corrección (24 celdas: 6 `#N`→`PARCIAL`, 4 `SI`→`PARCIAL`, 14 a `SD`) SI28/P11/NO7/SD62 → P-02 (12 `SD`→`PARCIAL`) SI28/P23/NO7/SD50 |
| D11 | Coherencia interna: secciones y anclas del índice | **OK** — están §1–§5 y los Anexos A–D con los títulos enlazados desde el índice; el Anexo B cubre creación, relleno, corrección, P-02/P-03 completado (sin duplicar el esqueleto ~17:59) y este cierre 31-dic |
| D12 | Disciplina: ámbito, versionado y claves | **OK** — ámbito limitado a los 6 ficheros declarados; originales en `~/.antigem/uploads` intactos, clones solo lectura; **ningún issue abierto/editado/comentado**; la clave de OpenRouter no se lista como pendiente; commit+push a GitHub+GitLab sin force-push con `ls-remote` coincidente (hashes en la entrega, no en este texto) |
| D13 | Extracción automática de rutas citadas | **OK** — extracción por script de tokens entre backticks con «/» y extensión md/csv/json/xml/db (comodines excluidos; 2 shorthands `…csv/.md` expandidos a sus 4 ficheros): **las rutas completas extraídas existen en disco** en la pasada final de este cierre, incluida la Orden reconstruida; los tokens restantes son valores/enums, nombres de repo o directorios, no rutas de fichero |
| D14 | Valores definitivos de C tras P-03 (C-HUECO-01…04) | **OK — integrado y contrastado**: C final 20×10 dentro de los enums cerrados (Orden §4), banner en `registro_errores.md:3`, sección «Barrido exhaustivo P-03» en `registro_errores.md:34`; huecos en el Anexo C (C-HUECO-03 **cerrado como barrido documentado**). Residual solo P-01 |
| D15 | Valores definitivos de D tras P-02 (D-HUECO-01…05) | **OK — integrado y contrastado**: D final reproducida en §3 desde el CSV (SI 28 · PARCIAL 23 · NO 7 · SD 50 · `#N` como valor 0; paridad CSV↔MD 0 diferencias); las 12 celdas P-02 son `PARCIAL` con `archivo:línea` y salvedad escrita cuando aplica (sin cosecha / feed no verificado / testing limitado); huecos en el Anexo C (D-HUECO-01/02 → P-02 actualizado; D-HUECO-04/05 → P-01). Residual P-01/P-02 |
| D16 | **Verificación cita a cita `archivo:línea`** (12 celdas P-02 + ERR-017…020 + `SD` de Accesibilidad), abriendo cada fichero en repo/clones | **OK con 1 corrección** — Todas resuelven y el contenido respalda lo afirmado: exploracion-4-fuentes:3,9 (barrido 8-nov sobre wotaku.wiki/everythingmoe.com e índices recorridos); fmhy-edit misc:17-18, reading:210-211,417, audio:650,815, video:299,423, mobile:870 (enlaces Wotaku/EverythingMoe/glosario); ECOSISTEMA…:7 (237 entradas); censos wotaku/everythingmoe/anipirate:3 (sin cosecha) y anizen:41 (sin medición); rss.ts:25,64 + config.mts:98-100,195 (genera feed.rss) y constants:238 (search); config.mts:147-176 (localStorage temas) + ThemeDropdown:3 (AppearancePanel); AniZen SecurityPreferences:14,18,27 y PrivacyPreferences:8-10 (default true, también en ShinKu); ShinKu legal/privacy:5,11-19; Kototoro ios-ux-audit:55-70 (44pt/dinámico/VoiceOver) + platforms:114; ShinKu project-review:19,152 + mockup-visual-audit:38 (sin medir); ERR-017 diagnostico:38,184 + restaurar:11-15; ERR-018 verif:21,104 (49 truncadas); ERR-019 verif:107,187,206; ERR-020 verif1741:50,64,77,156. **Única afirmación falsa corregida**: Accesibilidad/anizen decía «0 menciones en .md» y hay 1 (spec.md:16, tarea sin auditoría) → texto corregido, valor `SD` intacto. **0 celdas revertidas a `SD` por cita falsa** tras la corrección |
| D17 | Escaneo de secretos y de ámbito del diff | **OK** — búsqueda en el diff de los 6 ficheros de credenciales con formas reales (prefijos de token de GitHub/GitLab/OpenRouter con material a continuación, bloques de clave privada, claves de acceso AWS): **0 coincidencias** (sin imprimir credenciales; los nombres genéricos de patrón no llevan material); `git status`/`diff --stat` limitados a los 6 ficheros de ámbito antes de commitear |

**Veredicto de la revisión:** la estructura está completa (5 apartados pedidos
por el dueño + metodología con la aclaración provisional visible + registro de
cambios actualizado, con el esqueleto ~17:59 sustituido por la entrada
completa P-02/P-03 y la entrada de cierre 31-dic, + huecos C/D cerrados con
verificación y lista cerrada de pendientes) y todos los conteos citados
cuadran con los ficheros finales medidos en este cierre (C 20 filas, estado
9/7/4 y severidad media 13 · baja 4 · alta 3; D SI 28 · PARCIAL 23 · NO 7 ·
SD 50; paridad 0 diferencias; citas nuevas verificadas una a una, con 1
afirmación falsa corregida y 0 evidencias inventadas en pie). Lo que queda
provisional/abierto es, exclusivamente, lo enumerado en el Anexo C (**P-01**
Orden oficial ausente —el vocabulario provisional ya fue aprobado por el
dueño el 2026-12-29— y **P-02**: 50 celdas `SD` restantes con desglose;
**P-03 cerrado** como barrido documentado, con residual solo vía P-01): no es
un defecto oculto, es el estado declarado de este cierre a 31-dic.

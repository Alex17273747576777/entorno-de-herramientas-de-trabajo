# Orden de Trabajo v2.1 — RECONSTRUIDA (2026-12-29) · provisional

> **ACLARACIÓN PROVISIONAL (visible para todos los usuarios): este documento usa un vocabulario provisional bien definido, reconstruido el 2026-12-29, vigente hasta que aparezca la Orden v2.1 oficial; si la oficial difiere, prevalece la oficial y este vocabulario se migrará.**

**Estado:** RECONSTRUCCIÓN PROVISIONAL — no es la Orden original. Nada inventado: cada sección lleva fuente (`archivo:línea` o commit); lo no acreditado queda declarado como **HUECO**.
**Fecha de reconstrucción:** 2026-12-29 · **Proyecto:** `~/projects/entorno-de-herramientas-de-trabajo`

## 0. Método y resultado de la búsqueda de la original

- [x] Búsqueda de solo lectura en `~/projects/entorno-de-herramientas-de-trabajo` (`.md/.csv/.txt/.json`, sin `.git`) por: `ORDEN`, `v2.1`, `§4.6`, `§5.2`, `registro_errores`, `12x9`, `12×9`.
- [x] Búsqueda de ficheros `*ORDEN-V2*`: **0 antes de esta reconstrucción** (el único hoy es este documento, creado el 2026-12-29; verificado también en `taller-informes/lotes-C-H-exactos-2026-12-29.md:51-55` «no existe… cita colgante»).

### 0.1 Evidencia de la búsqueda (2026-12-29)

| Término | Ficheros con hits | Lectura |
|---|---|---|
| `ORDEN` | 11 | Solo referencias indirectas y citas a esta reconstrucción; ningún texto de la Orden |
| `v2.1` | 34 | Citas en PENDIENTES/REPORTE/SEGUIMIENTO; el resto son versiones de apps (p. ej. Kototoro v2.1.x) |
| `§4.6` | 4 | Solo menciones de ausencia/bloqueo (`PENDIENTES:41`, `REPORTE:23`, `REPORTE:33`) |
| `§5.2` | 9 | Solo menciones de ausencia/bloqueo (`REPORTE:27`, `SEGUIMIENTO:37`) |
| `registro_errores` | 9 | Citas al entregable C; ningún esquema original |
| `12x9` / `12×9` | 5 / 8 | Citas al entregable D; ningún eje original |

**Conclusión:** la Orden v2.1 original **no está en el repo** — coincide con `docs/REPORTE-ESTADO-LOTES-2026-12-29.md:4-6` («La Orden v2.1 original **no está en el repo**… donde el formato exacto dependía de su texto, este reporte lo declara en vez de inventarlo») y con `taller-informes/lotes-C-H-exactos-2026-12-29.md:19-36`. **Se reconstruye desde fuentes vivas citables** (§1–§6); lo no acreditado es **HUECO** (§7).

**Fuentes vivas usadas (únicas):** `docs/REPORTE-ESTADO-LOTES-2026-12-29.md` · `taller-informes/lotes-C-H-exactos-2026-12-29.md` · `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md` §1/§5 · los propios C/D actuales · `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md` · censos `taller-informes/censos-2026-12-29/` (commit `632c341`) · inventario `taller-informes/miyomi-inventario-2026-12-29/inventario.csv` · clones `~/projects/{AniZen,Kototoro,ShinKu}` (solo lectura). `gh` verificado como `Alex17273747576777` (solo lectura de issues; nada publicado, como exige la tarea).

## 1. Identidad y vigencia de la Orden v2.1 — RECONSTRUIDA

- Es la **Orden de Trabajo v2.1 del 24-dic-2026**, «turno final del segundo archivo [export]» (`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:6-7`).
- Su índice de epígrafes sobrevive en `docs/CONTEXTO-RECONSTRUIDO-2026-12-24.md:2651-2679` (apunta a las líneas 76094–76563 del export original, hoy irrecuperable): §0 cómo leerla, §1 contexto, §2 reglas, §3 FASE 0 verificación, §4 FASE 1 censos (4.1 plantilla 9 dimensiones; **4.6 censo Appteka**), §5 FASE 2 auditoría de errores (plantilla 10 campos), §6 FASE 3 matriz de cobertura, §7 FASE 4 feed híbrido (7.1 qué es, 7.2 arquitectura v1.0, 7.3 piloto, 7.4 optimización), §8 entregables, §9 criterios de aceptación, §10 riesgos, §11 fuentes, §12 preguntas formales. **Solo quedan los títulos**: los cuerpos (nombres de campos, ejes, piezas de arquitectura) no están en el repo (`lotes-C-H-exactos:28-33`).
- **HUECO:** el texto íntegro de la Orden (redacción literal, definiciones y vocabularios originales) no se ha hallado en disco el 2026-12-29.

## 2. Entregables A–H y plazos (24–31 dic) — RECONSTRUIDA

Tabla de la Orden según testigos, con estado verificado el 29-dic. Fuentes: `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:38-47` (tabla original) y `docs/REPORTE-ESTADO-LOTES-2026-12-29.md:20-29` (estado 29-dic); detalle C/D en `taller-informes/lotes-C-H-exactos-2026-12-29.md:63-185`.

| ID | Entregable | Plazo Orden | Estado a 2026-12-29 (testigos) |
|---|---|---|---|
| A | Reporte de Estado de Lotes | 24-dic 14:00 | HECHO tarde: `docs/REPORTE-ESTADO-LOTES-2026-12-29.md` (`REPORTE:22`) |
| B | 9 censos `censo_<app>.md` + `censos_resumen.csv` | 25-dic mediodía | Existen desde commit `632c341` (13:05) — ver §3; verificaciones pendientes |
| C | `registro_errores.csv/.md` (10 campos) | 25-dic mediodía | Generado 16:05 con esquema reconstruido; **vocabulario cerrado provisional §4** |
| D | Matriz cobertura 12×9 | 25-dic mediodía | Generada 16:05 con ejes reconstruidos; **valores normalizados §5** |
| E | Arquitectura feed híbrido v1.0 | 24-dic noche | No existía en la carpeta C–F (`lotes-C-H-exactos:54-55`); fuera de este ámbito |
| F | Piloto feed + `feed_antigem.xml` + SQLite | 27-dic | Generado 16:05 (`REPORTE:27` lo daba por inexistente a las 12:20); fuera de este ámbito |
| G | Informe optimización ≥3 antes/después | 29-dic | No producible aquí: exige mediciones y Kotlin retirado (`REPORTE:28`) |
| H | Informe cierre de ciclo | 31-dic | Futuro (borrador paralelo, **no tocado** en esta tarea) |

**Entidades (9, nombres canónicos corregidos):** Anizen, Kototoro, ShinKu, Appteka Store, FMHY, Wotaku, Miyomi, EverythingMoe (=«Everthynmoe»), AniPirate (=«Anipiracy.xy/Anipiracy») — `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:49-50`. Premisas de alcance verificadas en disco (inventario Miyomi): AniZen = `Anime` solo (`inventario.csv:16`); Kototoro = `Manga;Anime;Light Novel` (`inventario.csv:79`, lector multiplataforma manga+novela+vídeo); ShinKu = `Manga` (`inventario.csv:140`).

## 3. Lote B — §4.6 y censos (contexto para C/D) — RECONSTRUIDA

- §4.6 era «Censo de Appteka Store — base verificada al 24-dic-2026» (`docs/CONTEXTO-RECONSTRUIDO-2026-12-24.md:2666`); su formato exacto vivía solo en la Orden (`docs/REPORTE-ESTADO-LOTES-2026-12-29.md:23,33`).
- **Contradicción resuelta (B):** el REPORTE de las 12:20 decía «NO EXISTEN» (`REPORTE:23`), pero el commit `632c341` (2026-12-29 13:05 -0400, «lote B: 9 censos + censos_resumen.csv…») **sí los creó** en `taller-informes/censos-2026-12-29/` (`censo_<app>.md` ×9 + `censos_resumen.csv:1-10`): Appteka 1065 filas generado hoy; anizen 19 / kototoro 50 / shinku 6 forks (mega-censo 22-dic); Miyomi 191 API viva; FMHY datos 23-dic; wotaku/everythingmoe/anipirate **declarados sin cosecha** (3 líneas c/u). Coincide con `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md:45` y con `taller-informes/lotes-C-H-exactos-2026-12-29.md:170-172`.
- **Corrección de premisa:** esos censos prueban existencia, catálogos y forks; **no verifican por sí solos** las dimensiones funcionales de la matriz D (p. ej. `censo_anizen.md`/`censo_shinku.md` solo listan forks y declaran «Sin medición de permisos/firmas», líneas 41 y 28 respectivamente). Por eso §5 cita además clon/README/inventario o declara `SD`.
- Pendiente de B (declarado, no inventado): las 3 verificaciones de la Orden (dispositivo, descargas, reproducción de reportes) (`SEGUIMIENTO:46`; descargas parciales API en `SEGUIMIENTO:48`).

## 4. Lote C — `registro_errores` (10 campos, vocabulario provisional cerrado) — RECONSTRUIDA

- Entregable: registro en dos formatos gemelos con **exactamente 10 campos por fila**, plazo 25-dic mediodía (`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:42`); sentido FASE 2 «plantilla de 10 campos» (`CONTEXTO-RECONSTRUIDO:2667`). Los nombres/tipos originales vivían solo en la Orden ausente (`REPORTE:24`; `SEGUIMIENTO:35` los pedía al dueño). La tarde del 29-dic el agente fijó el esquema por reconstrucción (`lotes-C-H-exactos:83-89`); **esta Orden lo adopta como vocabulario provisional cerrado** hasta que aparezca la oficial.
- **Campos exactos (10):** `id` · `fecha` · `entidad` · `app` · `tipo` · `severidad` · `titulo` · `evidencia` · `estado` · `accion` (`taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv:1`; cabecera idéntica a la fijada en `lotes-C-H-exactos:101`).
- **Enums cerrados:** `tipo` ∈ {bug, error-proceso, ci, rendimiento, calidad-dato, dato-erroneo, dato-obsoleto, hueco-dato, infra, divergencia-copias, premisa-obsoleta}; `severidad` ∈ {baja, media, alta, critica}; `estado` ∈ {abierto, resuelto, documentado}. `fecha` = ISO `AAAA-MM-DD`.
- **Mapeo aplicado (antes→después):** los valores en disco ya caen 1:1 en estos enums — **ninguna fila fue renombrada**. El tipo de ERR-014 ya era `premisa-obsoleta` (grafía correcta); el «premisa-obseleto» del encargo era errata del encargo, no del registro, y no existía en disco. Ficheros: `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.csv` y `.md` (este último lleva el banner provisional y esta tabla de vocabulario; el CSV no admite banner sin romper su cabecera, por eso se declara aquí).
- Filas actuales: **20** (`ERR-001`…`ERR-020`). Alcance (cierre P-03, 2026-12-29): barrido exhaustivo del workspace ejecutado y documentado en `registro_errores.md` (sección «Barrido exhaustivo P-03»): +4 filas con evidencia (`ERR-017` guion restaurador obsoleto, `ERR-018`/`ERR-019` export de 34.010 líneas truncado y cerrado por error de proveedor, `ERR-020` fallos de infraestructura al cargar chats/tareas) y resto de candidatas descartadas con motivo (registros canónicos FALLAS/cero-X, issues externos, `[Feature]` de Kototoro, cosméticos). Si la Orden oficial exigía otro alcance, sigue siendo **HUECO** frente a la oficial (`lotes-C-H-exactos:113-115`); el barrido sí cubre el workspace visible.

## 5. Lote D — Matriz de cobertura 12×9 (ejes provisionales, valores cerrados) — RECONSTRUIDA

- Entregable: matriz **12×9** (CSV + vista MD), plazo 25-dic mediodía (`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:43`); advertencia de la propia Orden: `armeria/MATRIZ-VERSIONES.json` **NO vale** (es de versiones) (`:43`; `lotes-C-H-exactos:136-137`). Sentido FASE 3 (`CONTEXTO-RECONSTRUIDA:2668`).
- **Columnas (9 entidades canónicas):** anizen, kototoro, shinku, appteka, fmhy, wotaku, miyomi, everythingmoe, anipirate (`PENDIENTES:49-50` — único eje acreditado en testigos).
- **Filas (12 dimensiones provisionales reconstruidas el 29-dic; las originales vivían solo en la Orden — `REPORTE:33`, `SEGUIMIENTO:36`, `lotes-C-H-exactos:144-146`):** Fuentes y contenido; Extensiones y plugins; Lector / reproductor; Descargas y offline; Sync y backup; Trackers y seguimiento; Descubrimiento y feed; Personalizacion y temas; Privacidad y seguridad; Rendimiento; Accesibilidad; Documentacion y comunidad (orden del CSV/MD actuales, `lotes-C-H-exactos:159-162`).
- **Valores de celda — conjunto CERRADO:** solo {`SI`, `PARCIAL`, `NO`, `SD`}. `SD` = sin datos verificados en disco (declarado, nunca inventado). **Las referencias `#N` salen de la celda-valor** a la columna `evidencia` del CSV `taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.csv` (y a las notas del MD).
- **Regla aplicada a las 6 celdas `#N`:** feature específica solicitada y ABIERTA (`gh`, solo lectura, 2026-12-29) + capacidad base presente en el clon ⇒ celda `PARCIAL`, con el `#N` en evidencia: Sync anizen #157 / shinku #138 (sync E2EE); Trackers anizen #147 / shinku #142 (Hikka); Descubrimiento anizen #153 / shinku #139 (News RSS/Atom) — los seis `[Feature]` OPEN; series abiertas también en `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md:54-55`.
- **Completado de `SD` solo con evidencia verificada en disco** (censos `632c341`, clones, inventarios, fichas `taller-informes/{AniZen,Kototoro,ShinKu}.md`): ninguna celda `SD` se rellenó sin esa evidencia. Celdas con valor provisional sin evidencia funcional suficiente fueron degradadas a `SD`/`PARCIAL` y documentadas en el MD de la matriz (Privacidad anizen/shinku; Extensiones/Lector/Descargas/Sync appteka; Descubrimiento/Personalización/Privacidad fmhy; Extensiones/Sync/Trackers/Personalización/Privacidad miyomi; Rendimiento kototoro/shinku `SI`→`PARCIAL`).
- **Barrido P-02 (2026-12-29):** búsqueda de evidencia real celda a celda en los clones `~/projects/{Kototoro,ShinKu,AniZen,Yugen,fmhy-edit}` y en censos/docs existentes, contando solo capacidad **propia** de cada entidad y exigiendo `archivo:línea` en la `evidencia` del CSV. Resultado: **12 celdas `SD`→`PARCIAL`** (ninguna a `SI`): Privacidad anizen/shinku (preferencias de seguridad/privacidad en el clon; política `docs/legal/privacy.md` de ShinKu, con salvedad de toggles por defecto), Descubrimiento fmhy (feed RSS generado, `hooks/rss.ts`) y Personalización fmhy (temas persistidos, `config.mts`), Accesibilidad kototoro (auditoría iOS con testing limitado declarado), Fuentes/Descubrimiento de wotaku y everythingmoe (índices recorridos en 2026-11 y secciones en el clon FMHY), Documentación wotaku (glosario/guía enlazados) y Fuentes/Descubrimiento anipirate (237 entradas verificadas a 2026-11-26). Lo no acreditado **queda `SD` declarado** (50 celdas: 29 en las tres entidades sin cosecha estructurada —ERR-011 sigue abierto por esa cosecha— y 21 en censadas; Accesibilidad salvo kototoro, con evidencia de auditoría ausente o sin medir en anizen/shinku).

## 6. Lotes E/F — §5.2/§5.3 (solo contexto, fuera del ámbito de edición) — RECONSTRUIDA

- E = arquitectura feed híbrido v1.0 (24-dic noche, `PENDIENTES:44`); F = piloto feed + XML + SQLite (27-dic, `:45`), bloqueado por §5.2/§5.3 (`REPORTE:27`). Las preguntas §5 (fuentes aprobadas; exportación OPML/JSON de ejemplo) están en `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:97-100`, y su petición literal en `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md:37`. Esta reconstrucción **no** edita E/F ni el borrador H ni la propuesta de Kototoro (tareas paralelas).

## 7. Huecos declarados (no acreditado en fuentes vivas)

1. **Texto íntegro de la Orden v2.1** (incl. formato §4.6, tabla original de los 10 campos con tipos, ejes originales 12×9 y escala de valores original): solo sobreviven títulos/índice (`CONTEXTO-RECONSTRUIDO:2651-2679`) y referencias (`PENDIENTES:6,34-47,95-105`).
2. Si el lote C exigía barrido exhaustivo más allá de las filas: **barrido del workspace ejecutado el 2026-12-29 (P-03)** y documentado en `registro_errores.md` (+4 filas con evidencia, resto descartado con motivo); queda como hueco solo si la Orden oficial exigía un alcance distinto (`lotes-C-H-exactos:113-115`).
3. Cosecha real de Wotaku/EverythingMoe/AniPirate (quedan 29 celdas `SD` en esas tres entidades tras reclasificar 7 por evidencia de índice; ya registrado como ERR-011) y auditorías de Accesibilidad/Privacidad/Rendimiento por entidad (50 celdas `SD` declaradas en total tras P-02).
4. Respuestas originales del dueño a §5.2/§5.3 y a §12 antes de la autorización del 29-dic tarde (`lotes-C-H-exactos:47`).

## 8. Checklist de revisión y validación (antes/después)

Método: script python3 (`$TMPDIR/orden-v21/validar.py`, no versionado; no modifica originales fuera del ámbito). Ejecutado el 2026-12-29: **TODO OK (28/28)**.

- [x] **C:** 20 filas (16→20 por el barrido P-03: +4 con evidencia `ERR-017`…`ERR-020`, 0 renombradas); cabecera exacta de 10 campos; 10 campos por fila; `tipo`/`severidad`/`estado` dentro de los enums cerrados de §4 (mapeo 1:1 en las 16 anteriores); fechas ISO válidas ×20; ids `ERR-001`…`ERR-020`. Conteos: tipo {calidad-dato 4, infra 3, bug 2, ci 2, dato-obsoleto 2, error-proceso 2, rendimiento 1, dato-erroneo 1, hueco-dato 1, divergencia-copias 1, premisa-obsoleta 1}; severidad {media 13, baja 4, alta 3}; estado {resuelto 9, abierto 7, documentado 4}.
- [x] **D:** 108 celdas = 12×9 (pares únicos 108). **Antes:** SI 40 · PARCIAL 5 · NO 9 · SD 48 · `#N` 6. **Después de la corrección:** SI 28 · PARCIAL 11 · NO 7 · SD 62 · `#N` 0 (las 6 referencias viven en `evidencia`; +14 `SD` por degradación documentada, −12 `SI`). **Después del barrido P-02:** SI 28 · PARCIAL 23 · NO 7 · SD 50 (12 `SD`→`PARCIAL` con `archivo:línea`, ninguna a `SI`).
- [x] **Paridad CSV↔MD** celda a celda por script: C (20×10 tras P-03, 0 diferencias; 16×10 antes del barrido) y D (108 celdas, 0 diferencias). Re-verificado el 2026-12-31 en el cierre del Lote H con script propio (Anexo D del informe H: paridad C 20/20 y D 108/108, 0 diferencias).
- [x] **Enlaces/rutas citados existen:** REPORTE, lotes-C-H-exactos, PENDIENTES, SEGUIMIENTO, `censos_resumen.csv`, esta Orden, ambos CSV de C/D.
- [x] Banner provisional §cabecera presente en esta Orden, en `registro_errores.md` y en `MATRIZ-COBERTURA-12x9.md` (en los CSV no cabe sin romperlos; queda declarado en §4/§5).
- [x] Sin commit ni push; sin abrir/editar/comentar issues en GitHub (solo lectura `gh` de 6 issues para verificar títulos/estado); borrador H y propuesta de Kototoro intactos.

## 9. Qué queda provisional a la espera de la Orden oficial

- El vocabulario cerrado de C (§4) y D (§5), las 12 dimensiones de D y el alcance de filas de C: **provisionales** hasta que aparezca la Orden v2.1 oficial; si la oficial difiere, **prevalece la oficial** y este vocabulario se migrará (banner de cabecera).
- Las 50 celdas `SD` de D restantes (tras el barrido P-02) y las verificaciones de B (dispositivo/descargas/reproducción): pendientes de datos verificados, no de este documento.

## 10. Registro de aprobación del vocabulario provisional (2026-12-29)

- **Aprobación del dueño:** el 2026-12-29 a las **17:33** el dueño aprobó el
  vocabulario provisional de esta Orden reconstruida y de los lotes C/D
  (§4 y §5), mantuvo siempre separado el nº 1 de Kototoro (OPDS público) y
  autorizó el commit local de todo este trabajo como fase final, sin push.
- **Registro:** esta aprobación se deja registrada por escrito el
  2026-12-29 a las **17:48**, tras la verificación del contexto del chat
  anterior. Queda asimismo anotada en el borrador H (cabecera, Anexo B y
  pendiente P-01 del Anexo C) y en el registro de issues publicados de
  Kototoro.
- **Alcance exacto:** lo aprobado es el **vocabulario provisional** (§4/§5).
  La Orden v2.1 oficial sigue ausente en todo el entorno; si aparece y
  difiere, **prevalece la oficial** y el vocabulario se migrará (banner de
  cabecera). Este registro no cambia ningún valor de C ni de D.

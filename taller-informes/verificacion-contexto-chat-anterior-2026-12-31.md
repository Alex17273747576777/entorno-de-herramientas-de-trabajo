# Verificación al 100 % del contexto del chat anterior exportado — 2026-12-31

> **Informe de solo verificación.** El archivo adjunto original **no ha sido modificado, movido, renombrado ni borrado**.
> **Sin commit ni push** (pendientes de confirmación expresa del dueño). No se ha ejecutado ningún encargo pendiente.

- **Fecha del informe:** 2026-12-31
- **Archivo verificado (solo lectura):** `/data/user/0/ai.antialp/files/home/.antigem/uploads/389c37714bfb460a/Verificar_contexto_del_chat_anterior_20261231_091749.md`
- **Conversation ID exportado:** `ses_d3c3d47e8ffe2GmSbfpiQv5Krb` (L4)
- **Exportado en:** `2026-12-31 09:17:49` (L3)
- **Proyecto contrastado:** `/data/user/0/ai.antialp/files/home/projects/entorno-de-herramientas-de-trabajo`
- **Rama / HEAD / remotos verificados al inicio de la auditoría:** `main` · `HEAD = origin/main = gitlab/main = 699e33c501b9fe808a8798d043527dd098570dd4` (`git ls-remote` en ambos remotos). *(Nota posterior concurrente: al cierre de este informe, otra sesión avanzó `main`/`origin/main`/`gitlab/main` a `16a9c62` «regla sesiones agentes 2026-12-31…», sin intervención de esta tarea.)*
- **Único archivo sin seguimiento previo a este informe:** `taller-informes/generador-indice-y-ojo-2026-12-31.md` (25 líneas, 1.090 bytes, esqueleto `PENDIENTE`)

---

## 1. Confirmación explícita

**¿Quedó el contexto reconstruido íntegramente y comprendido?**

- **SÍ** en estructura, cronología, decisiones del dueño, hechos verificables contra el repositorio/remotos y tareas hechas/pendientes: se leyeron **8.354 / 8.354 líneas (100 %)** y **884.883 / 884.883 bytes (100 %)**, de la primera a la última línea, incluidos todos los bloques anidados y salidas JSON.
- **NO literal al 100 % respecto al historial completo previo** por **límites propios del export** (no por omisión de lectura): truncamientos automáticos de `task_goal` a ~600 caracteres, `<task_reply cut="…">`, `Salida truncada`, dos exports más antiguos anidados parcialmente (`20261229_174100.md` y `Greeting_20261229_165153.md`), IDs `ses_*` truncados en origen y el cierre interrumpido por `Free usage limit reached` (`L8226`, `L8240`, `L8283`, `L8297`, `L8348`).

---

## 2. Cobertura, pasos seguidos y conteos contrastados

### 2.1 Verificación de las cifras previas medidas por Jarvis

| Métrica | Dato de Jarvis | Medición propia | Veredicto |
|---|---:|---:|---|
| Tamaño | `884883` bytes | `884883` bytes (SHA-256 `6defe1bc15eeefd34013feb2936b68138ebbb6bee6724825504705a29fa64ea1`) | **Coincide exacto** |
| Líneas | `8354` | `8354` (`splitlines()` = `8354`, `LF` = `8354`, termina en `\n`) | **Coincide exacto** |
| Bloques `User` | `28` | `28` cabeceras `### 👤 User` (**26 de nivel superior** + **2 anidadas** en L237 y L462) | **Coincide en bruto; matiz estructural clave** |
| Bloques `Assistant` | `27` | `27` cabeceras `### 🤖 Assistant` (**25 de nivel superior** + **2 anidadas** en L436 y L568) | **Coincide en bruto; `U6` L5326 sin respuesta antes de `U7` L5370** |
| Ocurrencias `http` | `219` | `https?://` = **`219`** · literal `http` sensible a mayúsculas = **`226`** · insensible = **`239`** | **Coincide solo para `https?://`** (ver §4) |
| Fechas `AAAA-MM-DD` | `1256` | `\d{4}-\d{2}-\d{2}` sin `\b` = **`1256`** · con `\b` = **`1211`** (45 incrustadas tras `_` u otros caracteres de palabra) | **Coincide solo sin `\b`** |
| Conversation ID | `ses_d3c3d47e8ffe2GmSbfpiQv5Krb` | Idéntico (L4, 66 apariciones) | **Coincide exacto** |
| Exportado | `2026-12-31 09:17:49` | Idéntico (L3) | **Coincide exacto** |

### 2.2 Otras métricas exhaustivas extraídas

- **Caracteres / palabras:** `873.780` caracteres · `109.800` palabras.
- **Menciones `ses_*`:** `631` ocurrencias (`71` formas únicas tras `rstrip('.')`).
- **Finales de línea `CRLF` (`\r\n`):** `2` (L4647 `https://gitlab.com/NyanTV/NyanTV\r`, L4668 `https://gitlab.com/shosetsuorg/shosetsu\r`).
- **Caracteres Unicode especiales:** `U+202F` (espacio estrecho irrompible) = `17` (L193, L195, L422, L424, etc.); `U+2011` (guion no separable) = `5` (L5149 ×4, L7674 ×1).
- **Líneas con caracteres CJK:** `13` (`12` legítimas de `Kototoro/README.md` y `CLAUDE.md:594`; **`1` errata intrusa**: `深度` en L7486).
- **URLs `https?://`:** `219` coincidencias (`204` capturadas como URL no vacía excl. comillas/backticks/delimitadores; `81` cadenas únicas en bruto).
- **Secretos de forma real** (`ghp_`, `github_pat_`, `sk-or-`, `glpat-`, `PRIVATE KEY`, `AKIA`): **`0` coincidencias**.
- **Primera y última línea:** L1 `# Verificar contexto del chat anterior` · L8353 `---` · L8354 vacía (trailing newline).

### 2.3 Pasos seguidos

1. Medición binaria/textual e inspección de estructura (`wc`, `sha256sum`, `python3` de conteos y localización de turnos).
2. Lectura íntegra secuencial con `read_file` por rangos y `ByteOffset` de las **8.354 líneas** completas (sin muestreo; incluidos los bloques truncados por el límite de 46.080 bytes de cada llamada).
3. Extracción exhaustiva con Python de: jerarquía de turnos (nivel superior vs anidados), variantes de usuario `Alex172737475767*`, claves `credential.*.helper=`, todas las URLs y menciones `http` no-URL, IDs `ses_*`, fechas/horas `now:`, `notes:` y `status:` de `<mission_brief>`, caracteres CJK y Unicode especiales, erratas, bloques de error y secretos reales.
4. Contraste directo contra el entorno real: `git status`, `git remote -v`, `git log`, `git ls-remote` en GitHub y GitLab de `entorno-de-herramientas-de-trabajo`, remotos e historial local de `guia-bandita` y `la-bandita-archivo`, verificación de existencia de 20 hashes de commit citados, lectura de `reglas/NORMAS-PERMANENTES-2026-12-31.md` (comparación normalizada literal contra L7670–L7674), `reglas/REGLA-RUST-ENTORNOS-LIMITADOS-2026-12-24.md`, `docs/CHECKPOINT-ACTUAL.md`, `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md`, `docs/POLITICA-DE-ALMACENAMIENTO.md`, conteos vivos de `registro_errores.csv` y `MATRIZ-COBERTURA-12x9.csv`, `taller-informes/generador-indice-y-ojo-2026-12-31.md`, `taller-informes/foto-publicaciones-2026-12-31.md` y `taller-informes/ojo-indices-fmhy-2026-12-31.md`.

---

## 3. Contexto reconstruido (ordenado)

### 3.1 Qué se pidió (6 mensajes humanos reales en `ses_d3c3d47e8ffe2GmSbfpiQv5Krb`)

1. **U1 · `2026-12-29 17:44` (L8, texto L193–L195):** Verificar al 100 % el contexto del chat anterior adjunto (`Verificar_contexto_del_chat_anterior_20261229_174100.md`, 2.894 líneas, que a su vez anidaba `Greeting_20261229_165153.md`, 2.794 líneas), revisando nombres, fechas, números, enlaces, ortografía, consistencia temporal y entorno, y confirmar explícitamente antes de ejecutar pendientes.
2. **U2 · `2026-12-29 17:48` (L3841, texto L3867):** `lo autorizo` — autoriza registrar la aprobación del vocabulario provisional P-01 (del 29-dic 17:33), hacer el commit local sin push y entregar informe final de publicación/commit.
3. **U3 · `2026-12-29 17:52` (L4493, texto L4519):** Corrección obligatoria de regla: **siempre sincronizar con GitHub y GitLab** (commit+push o issues); toda actividad debe respaldarse en la nube, nunca solo en local.
4. **U4 · `2026-12-29 17:58` (L5053, texto L5078):** Proseguir hasta acabar cada pendiente de todo el historial al 100 %, salvo lo limitado por el entorno: corregir errores, mejorar lo existente, crear opciones, reconstruir lo incompleto, eliminar duplicados, fortalecer cimientos y anotar todo.
5. **U21 · `2026-12-31 09:11` (L7634, texto L7666–L7674):** Registrar en memoria permanente y subir a GitHub y GitLab tres normas permanentes nuevas (lenguajes ligeros en entornos limitados, restricción de bibliotecas externas, procedimiento previo al build con lectura triple e informe post-build).
6. **U24 · `2026-12-31 09:16` (L8160, texto L8195):** Revisar con detenimiento los comentarios de respuesta de **todos** los issues abiertos por la cuenta en GitHub (no solo la última semana), analizarlos en profundidad y elaborar nuevas reglas universales.

*(Los otros 20 mensajes `### 👤 User` de nivel superior son eventos automáticos `<jarvis_events>` de la app: resultados/fallos de subagentes y un nudge en U14 L6192.)*

### 3.2 Qué se decidió

- **OpenRouter (decisión cerrada del dueño, 2026-12-29):** NO revocar la clave hasta acabar el trabajo en curso. **No listar como pendiente ni insistir en revocarla.**
- **Sincronización en nube obligatoria (2026-12-29):** siempre **GitHub + GitLab** (commit+push o issues); si una tarea dice «sin push», esta regla la corrige.
- **Vocabulario provisional Orden v2.1 / C / D aprobado** (2026-12-29 17:33, registrado 17:48): rige hasta que aparezca la Orden v2.1 oficial.
- **Kototoro nº 1 (OPDS público #1337):** mantener siempre separado, sin mezclar con `#1198`. Los 7 títulos `#1337–#1343` fueron aprobados por ser descriptivos e intuitivos.
- **Kotlin fuera de este entorno** (2026-12-29, heredado del chat previo): builds/emuladores Android fuera de alcance aquí.
- **Tres normas permanentes 2026-12-31** dictadas y vigentes en `reglas/NORMAS-PERMANENTES-2026-12-31.md` + memoria Jarvis.

### 3.3 Qué se hizo (verificado contra git/disco/remotos actuales)

| Hito / commit | Fecha (`-0400`) | Verificado en entorno |
|---|---|---|
| Verificación de `20261229_174100.md` | 2026-12-29 17:44 | `taller-informes/verificacion-contexto-20261229-1741.md` (248 líneas) |
| **`0a04fb4`** — Orden v2.1 reconstruida (§10 P-01), C/D, H, 7 issues Kototoro `#1337–#1343` | 2026-12-29 17:49:50 | Existe en `git log`, ancestro de `HEAD` |
| **`b373450`** — Respaldo nube 11 archivos (verificaciones, diagnóstico Kotlin, E/F, piloto F, pieza 06, lotes C–H) + alta remoto `gitlab` | 2026-12-29 17:55:07 | Existe en `git log`, ancestro de `HEAD` |
| **`5a62fa9`** — `pendientes-maestro-2026-12-29.md` (98 filas M01–M98: HECHO 26, COMPLETABLE 34, LIMITADO 16, DECISIÓN 22) | 2026-12-29 18:13:37 | Existe en `git log` |
| **`74fe569`** — `POLITICA-DE-ALMACENAMIENTO.md` (GitHub+GitLab), corrección `verificacion:179`, `correcciones-cimientos` | 2026-12-29 18:13:42 | Existe en `git log`; `POLITICA` L116–L141 confirmada |
| **`c2c0b0e`** — Versionado `clasificar_candidatos.py` y 5 JSON `migracion-issues` + README (M60/M93) | 2026-12-29 18:16:55 | Existe en `git log` |
| Repos hermanos sincronizados | 2026-12-29 / 12-31 | `guia-bandita` en `f86692a` (`fork/14-brujula`, GH=GL, `M27/M23/M76`); `la-bandita-archivo` en `fd0c17e33` (`main`, GH=GL=Codeberg) |
| **`e41a18a`** — Espejo pasada diaria 2026-12-30 | 2026-12-30 14:17 +0000 | Existe en `git log` (rebased sobre commit paralelo) |
| **`288c225`** — Auditoría de 80 issues (ShinKu 37, AniZen 17, Yugen 19, Kototoro 7, 0 duplicados exactos) | 2026-12-31 08:58:10 | Existe en `git log` |
| **`fb5e420`** — Lote H cerrado a 31-dic (C: 20 filas `ERR-001..020`, estado 9/7/4, sev 13/4/3; D: 108 celdas `SI 28 / PARCIAL 23 / NO 7 / SD 50`) | 2026-12-31 09:05:26 | Existe en `git log`; **CSVs actuales coinciden exacto** |
| **`e3174ec`** — `CHECKPOINT-ACTUAL.md` actualizado (L3–L9) + `chequeos-api-2026-12-31.md` (M69/M47/M75) | 2026-12-31 09:07:44 | Existe en `git log`; `CHECKPOINT` L3–L9 confirmado |
| Automatización regresión semanal **`aut_2cc33b084001XAus31f56vVTeW`** | 2026-12-31 ~09:04 | Reportada creada (lunes 09:00); trimestral activa `2027-01-01 09:00`; 2 de 8h pausadas desde 24-dic |
| **`beca035`** — Fix molde META en `generar_variantes.py` + 3 tests + `molde-meta-2026-12-31.md` | 2026-12-31 09:09:32 | Existe en `git log` |
| **`0ee6d67`** — `reglas/NORMAS-PERMANENTES-2026-12-31.md` (113 líneas) + memoria Jarvis | 2026-12-31 09:12:13 | Existe en `git log`; **3/3 normas idénticas al texto dictado** |
| **`699e33c`** — M56 (`ojo-indices-fmhy-2026-12-31.md`: 127 semillas, 125 vivas, 2 no-200: `cs.rin.ru` 401, `xranks.com` 429; `OJO_PROFUNDIDAD=0`) + M86 (`foto-publicaciones-2026-12-31.md`: 62 ficheros, 2.653.524 B; única discrepancia: pieza 06) | 2026-12-31 09:15:01 | **`HEAD = origin/main = gitlab/main = 699e33c`** confirmado por `ls-remote` |

*(Los 20 hashes del repositorio `entorno` comprobados con `git cat-file -t` existen como commits válidos.)*

### 3.4 Qué quedó pendiente (al corte 2026-12-31 09:17:49 y verificado en disco ahora)

1. **`Informe final de pendientes`** (`ses_d33c1ef99ffeo3nL2wzBYIJVmS`, paso 6 + panel M39): **`failed`** por `Free usage limit reached` (L8290–L8298). `taller-informes/informe-final-pendientes-2026-12-31.md` **no existe** en disco.
2. **`Arreglar generador índice y ojo`** (`ses_d33c1ef96ffehVRjf29scsISX0`): primer `done` vacío en 12 s rechazado (L8025–L8154); relanzado, terminó **`failed`** por `Free usage limit reached` (L8231–L8241). En disco solo quedó el esqueleto `taller-informes/generador-indice-y-ojo-2026-12-31.md` (25 líneas, todo `PENDIENTE`, único `??` previo en `git status`). `test_generar_indice.py` no existe.
3. **Encargo U24 (L8195):** revisión profunda de comentarios de respuesta de **todos** los issues abiertos por la cuenta (`total_count=483`, 480 devueltos) + elaboración de reglas universales. Interrumpido por `KeyError: 'createdAt'` (L8214) y `Free usage limit reached` (L8226).
4. **Residuales abiertos heredados (no ejecutables sin datos/decisión):**
   - **P-01:** ausencia de la Orden v2.1 oficial (vocabulario provisional aprobado el 29-dic 17:33).
   - **P-02:** `50` celdas `SD` en la matriz D (`29` sin cosecha estructurada + `21` censadas).
   - **Decisiones del dueño y limitados por entorno** inventariados en `pendientes-maestro-2026-12-29.md` (entre otros: regenerar META de `guia-bandita` con el molde `beca035`, invariante en `recortar_meta.py`, `C22` en la 06, lista de 18 lecciones, re-sondeo WS2 MusicBrainz, `ERR-017` restaurador Kotlin, licencia `NOASSERTION` de Miyomi e inactividad de `kisara`).
5. **Confirmación pendiente de este mismo informe:** sin commit ni push hasta que el dueño lo autorice.

### 3.5 Reglas aplicables

- Responder siempre en español.
- No modificar, mover, renombrar ni borrar archivos adjuntos originales.
- **Sincronizar siempre GitHub + GitLab** (`docs/POLITICA-DE-ALMACENAMIENTO.md:116-141` + memoria Jarvis).
- **OpenRouter:** decisión cerrada del dueño — no revocar ni listar como pendiente.
- **Normas permanentes 2026-12-31** (`reglas/NORMAS-PERMANENTES-2026-12-31.md`) y antecedente Rust 2026-12-24 (`reglas/REGLA-RUST-ENTORNOS-LIMITADOS-2026-12-24.md`).
- Confirmar reconstrucción antes de avanzar a encargos pendientes.

---

## 4. Hallazgos: ambigüedades, inconsistencias, desfases, erratas y artefactos (priorizados)

### 4.1 Críticos / altos

| # | Categoría | Ubicación exacta (línea · bloque · hora · id) | Hallazgo | Corrección propuesta |
|---|---|---|---|---|
| H1 | **Inconsistencia interna** (desfase en campo vivo) | Export L8050, L8185, L8258, L8315 (`notes:` de `<mission_brief>`, `09:16`–`09:17`, `ses_d3c3d47e8ffe2GmSbfpiQv5Krb`) vs L7915, L7964–L7971, L8077–L8084 (`699e33c`) y repo real `HEAD = 699e33c` | **`HEAD fb5e420` vs `699e33c`:** el export **sí contiene** `699e33c`, pero el campo `notes:` del `<mission_brief>` quedó congelado en `fb5e420` desde L7086 (`~09:05`) y nunca se actualizó tras `e3174ec`, `beca035`, `0ee6d67` y `699e33c`. No es un desfase entre el export y el repo; es un campo `notes:` obsoleto dentro del propio export. *(Aparte, `docs/CHECKPOINT-ACTUAL.md:6` sí es un desfase temporal explicable porque se escribió en `e3174ec` antes de los 3 commits siguientes.)* | Tratar `699e33c` como estado real al corte del export (y del repo antes de este informe). Al actualizar `CHECKPOINT-ACTUAL.md` en el siguiente cierre, actualizar también `notes:` de la misión o dejar de confiar en ese campo sin verificar `git rev-parse HEAD`. |
| H2 | **Inconsistencia interna** (regla de memoria vs docs vigentes en repo) | Memoria Jarvis L176, L405, L4998 vs `taller-informes/pendientes-maestro-2026-12-29.md:122` (`M77`), `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md:28,59-66`, y cita subagente L5873 (U10, `ses_d3c275e82ffesJaVigseESMFhZ`) | La memoria Jarvis ordena **no volver a listar la clave OpenRouter como pendiente** (decisión cerrada del dueño). Sin embargo, el subagente `Inventario maestro pendientes (2)` la incluyó como `M77` («diferida por ti», L5873) y `SEGUIMIENTO:28` todavía la rotula «Diferida por decisión del dueño» con el procedimiento de rotación debajo. | En futuros informes finales, tratar OpenRouter **únicamente** como decisión cerrada (no pendiente). Si el dueño lo autoriza, actualizar la redacción de `M77` y `SEGUIMIENTO:28` para alinearla con la memoria. |
| H3 | **Inconsistencia real entre plataformas** (no errata de export) | L5788–L5789 (A8, `ses_d3c3d47e8ffe2GmSbfpiQv5Krb`, salida de `git remote -v` de `la-bandita-archivo`) vs 85 ocurrencias de `Alex17273747576777` | **`Alex1727374757677` (13 dígitos) vs `Alex17273747576777` (14 dígitos):** **REFUTADA como errata del export.** Comprobado directamente en `~/projects/la-bandita-archivo/.git/config`: el remoto `codeberg` realmente es `https://codeberg.org/Alex1727374757677/la-bandita-archivo.git` (13 dígitos) y el push a `codeberg` tuvo éxito en `fd0c17e33` (L5798–L5799). GitHub y GitLab usan `14` dígitos. | **No «corregir»** el remoto de Codeberg a 14 dígitos o se romperá el push. Documentar explícitamente esta asimetría de usuario (`Codeberg = 13 dígitos`, `GitHub/GitLab = 14 dígitos`). |
| H4 | **Artefacto de lectura / falso positivo de URL** | L4915–L4920 (A3, `git config --list --show-origin`) | **`codeberg.org.helper=...` / `github.com.helper=...` / `gitlab.com.helper=...`:** **REFUTADOS como enlaces rotos o pegados.** Son claves válidas de configuración de Git (`credential.<url>.helper=<comando>`). Una regex simple de `https?://` las captura erróneamente como URLs malformadas. | Excluir `credential.<url>.helper=` de cualquier auditoría automática de enlaces. |
| H5 | **Errata de código / fallo funcional** | L8201–L8216 (A23, `2026-12-31 09:16`, U24) | El script de Jarvis contra `gh api search/issues` (REST) pidió `it['createdAt']` (campo GraphQL), provocando `KeyError: 'createdAt'` y exit 1. Además reportó `total_count=483` pero las 5 páginas devolvieron **`480`** ítems (`100×4 + 80`) sin explicar el `-3` (habitual en GitHub Search por filtros/deduplicación o `incomplete_results`). | Usar `created_at` (REST) en lugar de `createdAt`, y registrar siempre `incomplete_results` y el método de paginación/filtro al explicar `480` vs `483`. |
| H6 | **Artefacto de exportación / estructura anidada** | L8–L8337; anidados en L237/L436 (`20261229_174100.md`) y L462/L568 (`Greeting_20261229_165153.md`) | Contar `### 👤 User` / `### 🤖 Assistant` en bruto da `28/27`, mezclando **2+2 cabeceras anidadas** con los **26+25 turnos reales** del chat exportado. Además, dentro de L213–L3840 se citan números de línea que pertenecen al `Greeting` o a `20261229_174100.md`, no a este export (p. ej. `elimando` L1615 del `Greeting` vs L502 del `1741` vs L996/L3061 aquí). | Separar siempre el conteo por nivel de anidación y no reutilizar citas `L<n>` heredadas sin reconvertirlas al archivo vigente. |
| H7 | **Artefacto de exportación / corte final** | L8225–L8227 (A23), L8240 (U25), L8282–L8284 (A24), L8297 (U26), L8339–L8349 (A25), L8351 | El chat termina sin cerrar por `Free usage limit reached` (incluso tras cambio automático `opencode/muse-ember-1.1-free → opencode/crux-alpha-free` en L8339–L8343). También hubo cortes previos iguales en L6087, L6130, L6144, L6187, y `Failed to connect to /127.0.0.1:1240` en L5335, L5379, L5387, L5568, L5576. | Reconocer que las respuestas finales de U24, U25 y U26 no existen en el export. No inventarlas ni asumir ejecutadas las tareas fallidas. |

### 4.2 Medios

| # | Categoría | Ubicación exacta | Hallazgo | Corrección propuesta |
|---|---|---|---|---|
| H8 | **Errata confirmada (carácter CJK intruso)** | L7486 (U20, `task_reply` de `ses_d33d1a7c6ffe3NYKqHfupsuijJ`) | Palabra china intrusa en texto en español: `(rastreo con深度 por defecto)`. | Sustituir mentalmente / al citar por **`profundidad`**. (Las otras 12 líneas con CJK son citas reales de `Kototoro/README.md` y `CLAUDE.md:594`, no erratas.) |
| H9 | **Inconsistencia interna (consulta de verificación fallida)** | L7988–L7989 (A21, script de verificación sobre `foto-publicaciones-2026-12-31.md`) vs L7919 y archivo real | Jarvis buscó `'2.653.524'` y `'78.825'` (separador punto) y obtuvo **`0` hits**, pese a lo cual afirmó verificar la foto. El archivo real sí contiene esos números, pero en formato coma: **`2,653,524`** (L16, L56) y **`78,825`** (L35, L50, L83). | Normalizar separadores de miles antes de comprobar cifras en scripts de auditoría. |
| H10 | **Inconsistencia interna (dato falso corregido dentro del chat)** | L7577, L7624, L7628 (A19) vs L7907, L7917 (U22, `ses_d33d1a7c6ffe3NYKqHfupsuijJ`) | Jarvis concluyó que el rastreo de FMHY «ya no corre» porque `ps aux | grep` no lo mostró (L7527/L7577, con `SyntaxWarning` por `\|`). El subagente corrigió que **PID 12888 seguía vivo** (JSONL creciendo hasta 579 URLs) antes de detenerlo y relanzar con `OJO_PROFUNDIDAD=0`. | Dar por buena la corrección posterior (U22, confirmada en `ojo-indices-fmhy-2026-12-31.md`) y declarar la comprobación A19 superada. |
| H11 | **Artefacto de exportación (`ses_*` truncados y colisiones)** | Todo el export (631 menciones); p. ej. `ses_d4270a4d0ffe…` (L1090, L1138, L1191, L3415–L3420), `ses_d3c6` (123), `ses_d3c2` (64), `ses_d33d` (36), `ses_d33c` (29), `ses_d3c5` (16), `ses_d3c7` (13) | IDs truncados en los `<mission_brief>` colisionan entre tareas distintas (p. ej. 4 tareas `ses_d3c2f16e…` bajo `ses_d3c2`). Además, `ses_d4270a4d0ffe…` **no existe completo** en ningún punto del export (ni en los exports anidados; ya registrado en `ERR-008`). | Usar siempre los IDs completos de 30 caracteres de `<event task_id="…">` o `jarvis_task_list`; `ses_d4270a4d0ffe…` queda como no recuperable localmente. |
| H12 | **Inconsistencia interna (cambio de estado `U6` sin respuesta)** | L5326 (U6) → L5370 (U7), `ses_d3c3d47e8ffe2GmSbfpiQv5Krb` | `U6` (fallo de `Correcciones y cimientos entorno`) no tiene bloque `### 🤖 Assistant` propio antes de `U7` (2 fallos juntos). Por eso hay 26 User vs 25 Assistant de nivel superior. | Tenerlo en cuenta al emparejar índices `U[i]/A[i]`: a partir de U7 se desplazan en 1. |
| H13 | **Desfase temporal explicable (salto 29-dic → 31-dic)** | L5061 (`mar 29 dic 2026, 17:58`) → L6235–L6284 (`2026-12-31`, commit paralelo `e41a18a` del `2026-12-30 14:17Z`) → L7642 (`jue 31 dic 2026, 09:11`) → L8168 (`09:16`) | El chat estuvo pausado entre el 29-dic ~18:16 (`c2c0b0e`) y el 31-dic ~08:58 (`288c225`), periodo en el que entró el commit automático `e41a18a` (pasada diaria del 30-dic). No hay desorden cronológico real. | Documentar el corte temporal como normal; no confundir eventos del 29-dic con los del 31-dic. |
| H14 | **Inconsistencia interna (métrica `http` y `AAAA-MM-DD` ambigua)** | Encargo / conteo previo de Jarvis vs §2.1 | «219 ocurrencias http» corresponde a `https?://` (`219`), no a la subcadena `http` (`226` case-sensitive, `239` case-insensitive). «1256 fechas» corresponde a `\d{4}-\d{2}-\d{2}` sin `\b` (`1256`), no con `\b` (`1211`). | Especificar siempre la expresión regular exacta al reportar conteos. |
| H15 | **Artefacto de exportación (múltiples `done` vacíos/prematuros)** | L5211–L5232 (U5, ×3), L7062–L7071 (U17), L7471–L7489 (U20), L8025–L8035 (U23) | En 6 ocasiones el evento reportó `task_done` sin texto o con el trabajo todavía en curso/esqueleto; Jarvis verificó en disco y rechazó los 6 correctamente. | Mantener la verificación en disco/git antes de aceptar cualquier `done`. |
| H16 | **Dato no verificable localmente (automatizaciones)** | L6869, L6881 (A14, `2026-12-31T13:04:21Z`) | Las 4 automatizaciones (`aut_295d6060a001wZ6302L8l2LVOt` trimestral activa, `aut_2cc33b084001XAus31f56vVTeW` semanal creada, y 2 de 8h pausadas) viven en el estado interno de `tools.automation`, no en archivos del repo. | Confirmar su estado con la herramienta `automation` / panel de la app cuando corresponda. *(Nota: en `pendientes-maestro-2026-12-29.md` M40 figuraba otro prefijo `aut_2939351…`, L6493, distinto de `aut_295d6060a001wZ6302L8l2LVOt` visto en L6869: **discrepancia de ID de automatización trimestral**, no verificable desde el repo.)* |

### 4.3 Bajos (ortografía, puntuación, formato, heredados)

| # | Categoría | Ubicación exacta | Hallazgo | Corrección propuesta |
|---|---|---|---|---|
| H17 | **Erratas confirmadas (mensajes de Jarvis / commit)** | L6966 (`movimientovacío`), L7831/L7837/L7965/L8078 (`y informe` en commit `0ee6d67`), L8021 (`Aparció`) | Typos menores en prosa de Jarvis y en el mensaje del commit `0ee6d67` (ya inmutable en historia si no se reescribe). | Corregir en futuros informes: `movimiento vacío`, `e informe`, `Apareció`. No reescribir `0ee6d67` (ya pusheado GH+GL). |
| H18 | **Erratas confirmadas (prosa del dueño, comprendidas por contexto)** | L193/L422 (`Antigem App`), L424 (`tambien`, `seria`, frase final truncada `aunque tambien seria bueno darle importancia`), L4519 (`Commit  push` doble espacio), L5078 (`a unica`, `lo dema`, `rescontruyendo`, `deduplicados` en vez de `duplicados`), L7666 (`la aplicación anteriormente denominada Jarvis` — posible confusión nombre AntiGem/Jarvis), L8195 (uso de `U+202F`) | Errores menores de dictado/tecleo; el sentido es inequívoco en todos los casos. | Interpretar según contexto (`AntiGem App`, `la única`, `lo demás`, `reconstruyendo`, `duplicados`). |
| H19 | **Erratas heredadas del export anidado** | L996/L1019/L1061/L1147/L1190/L3061–L3065/L3661–L3663 (`elimando`, `tratabalos`, `ssolamente`, `caratericas`, `hicisteis`, `revocare`), L1997/L2014/L3066/L3438/L3672 (`Markdown002`), L6356 (`premisa-obseleto`), L707/L3424–L3425 (`Verificaci_n_…`) | Ya inventariadas en `verificacion-contexto-20261229-1741.md`; aparecen en este export únicamente como citas/ecos. | No confundirlas con errores nuevos de este chat. |
| H20 | **Artefacto de exportación (URLs truncadas/no reales heredadas)** | L577/L780–L782/L792–L794/L800–L801/L3077/L3680 (`https://github.com/Kotatsu-Redo/K`, `https://`), L4611 (`https://x-access-token:github_pat_...@github.com/...` — ejemplo documental), L4629 (`https://gitlab\.com/[^` — regex), L4650 (`https://gitlab.com/a/b` — ejemplo), L4653 y L6530 (plantillas `{proyecto}`/`{repo}`) | No son enlaces activos rotos de este chat: son fragmentos truncados del `Greeting` o ejemplos/regex de documentación y scripts. | No reutilizar `https://github.com/Kotatsu-Redo/K` ni tratar plantillas/regex como URLs vivas. |
| H21 | **Artefacto de exportación (`CRLF`, Unicode, `task_goal` 600 car.)** | L4647, L4668 (`\r\n`); `U+202F` (×17), `U+2011` (×5); `<task_goal>` truncados a ~600 car. en L5217, L5223, L5229, L5677, L5840, L6084, L6141, L6918, L7068, L7340, L7477, L8031, L8237, L8294; `<task_reply cut="…">` en L6700, L6920, L7191, L7342 | Normal de la exportación de AntiGem; impide reconstruir literal el texto completo de los `task_goal` largos y del inicio de los `task_reply` cortados (cuando Jarvis no los leyó enteros). | Declarado como límite estructural del export. |
| H22 | **Inconsistencia menor de capitalización / nombres** | L4905 (`alex17273747576777` minúscula en prueba GitLab, respondió `04bfc76` igual que `Alex...`), L4921 (`Alexaindruews Santo inocencio Placencia veras` en `.gitconfig` vs `Alexaindruews Santo Inocencio Placencia` en perfil AntiGem L154), L6343–L6345 (`Verificaci_n_...` citado en CSV `registro_errores.csv` vs nombres reales sin `_n`) | GitLab es case-insensitive en rutas; el nombre de `.gitconfig` coincide con el perfil público de GitHub (L3165). | Mantener la grafía `Alexaindruews Santo Inocencio Placencia` para trato formal y respetar el nombre público de GitHub/git. |
| H23 | **Artefacto de consola (`SyntaxWarning`)** | L7530 (`"\|\|"` invalid escape in inline Python), L7527 | Solo ruido de sintaxis Python 3.14 en el comando de diagnóstico de Jarvis. | Sin impacto en los datos salvo el falso negativo de `ps aux` ya corregido en H10. |

### 4.4 Categorías revisadas SIN hallazgos

- **Secretos de forma real** (`ghp_`, `github_pat_`, `sk-or-`, `glpat-`, `PRIVATE KEY`, `AKIA`): **0 hallazgos** en todo el export.
- **Fidelidad de `reglas/NORMAS-PERMANENTES-2026-12-31.md` frente al texto dictado (L7670–L7674):** **3/3 coincidencia literal normalizada exacta** (sin añadir ni quitar obligaciones).
- **Integridad de hashes de commit del repo `entorno` citados:** **20/20 commits válidos** (`fb5e420`, `e3174ec`, `beca035`, `0ee6d67`, `699e33c`, `288c225`, `e41a18a`, `c2c0b0e`, `74fe569`, `5a62fa9`, `b373450`, `0a04fb4`, `bbbfe24`, `a76fa56`, `ec6b5f3`, `22c6d19`, `632c341`, `04bfc76`, `3e168bc`, `42528ff`).
- **Integridad de archivos adjuntos originales y sin cambios inesperados en disco:** el export mantiene SHA-256 `6defe1bc…a64ea1` (884.883 B, 8.354 líneas) sin tocar; `main` está exactamente en `699e33c` (GH = GL = HEAD) con el único `??` previo `taller-informes/generador-indice-y-ojo-2026-12-31.md`.
- **Conteos de C/D actuales en disco vs cierre H (`fb5e420`):** **0 diferencias** (C: 20 filas, estado 9/7/4, sev media 13/baja 4/alta 3; D: 108 celdas, `SD 50 / SI 28 / PARCIAL 23 / NO 7`).

---

## 5. Puntos críticos que requieren confirmación del dueño antes de seguir

1. **¿Aceptas esta reconstrucción del contexto** (con las salvedades de truncamientos del export y el cierre cortado por límite gratuito) para continuar?
2. **Autorización de commit+push de este informe** (`taller-informes/verificacion-contexto-chat-anterior-2026-12-31.md`) a **GitHub y GitLab** (por tu regla permanente; no se ha commiteado aún).
3. **Prioridad para retomar los 3 encargos cortados al final** (una vez haya capacidad/modelo disponible):
   - `Arreglar generador índice y ojo` (tiene esqueleto de 25 líneas en disco).
   - `Informe final de pendientes` (paso 6 + panel M39, aún no creado).
   - Auditoría de comentarios de **todos** los issues abiertos por la cuenta (U24, ~480–483 issues; corrigiendo `createdAt` → `created_at`).
4. **Alineación documental menor opcional:** ¿actualizar `notes:` / `CHECKPOINT-ACTUAL.md:6` (ahora en `fb5e420` → `699e33c`) y la redacción de `M77`/`SEGUIMIENTO:28` para que OpenRouter figure explícitamente como **decisión cerrada** y no «diferida»?
5. **Confirmar la asimetría Codeberg (`Alex1727374757677`, 13 dígitos)** como intencionada/real de esa cuenta, para no tocar el remoto de `la-bandita-archivo`, y aclarar si el ID de la automatización trimestral (`aut_2939351…` en M40 vs `aut_295d6060a001wZ6302L8l2LVOt` en L6869) corresponde a una recreación.

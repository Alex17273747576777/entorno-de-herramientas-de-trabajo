# Propuesta de issues para Kototoro-app/Kototoro — PASO 8 (solo analítica, SIN publicar)

- Fecha: 2026-12-29
- Repositorio destino propuesto: Kototoro-app/Kototoro
- **Confirmación explícita: NO se ha abierto, editado ni comentado ningún issue en GitHub en esta tarea.** Solo se han hecho lecturas (`gh issue list/view`, `gh api search`) y lecturas de código local.
- Alcance: este archivo + `taller-informes/kototoro-issues-borradores-2026-12-29/` (un `.md` por propuesta). No se ha tocado ningún clon (Kototoro/ShinKu/AniZen/Yugen) ni ningún otro informe.
- Estado: **BORRADOR para aprobación del dueño.** Nada se publica sin aprobación explícita. Sin commit ni push: los cambios quedan en el árbol de trabajo.
- Base de código verificada: clon `~/projects/Kototoro`, rama `devel`, commit `1e6857c` («feat(video): load local WebVTT and SubRip subtitles in the Android player (#1192)»), leído el 2026-12-29.
- Cuenta de GitHub verificada: `Alex17273747576777` (`gh auth status` OK, solo lectura en esta tarea).

## 0. Resumen ejecutivo

Se evaluaron **13 candidatos** (ideas ganadas de los issues buenos publicados hoy en ShinKu/AniZen, más huecos propios de Kototoro). Tras verificar cada uno en **código de Kototoro** y con chequeo anti-duplicados en GitHub:

- **7 propuestas** pasan a la lista para aprobación (sección 3/4, borradores en §6).
- **6 descartes** documentados en la sección 5: 2 ya existen en Kototoro (E-Ink flash, Telegram), 1 aterrizó hoy mismo en código (subtítulos WebVTT/SubRip, #1192), 2 duplican issues de Kototoro (#1198 servidores autohospedados; #1304 calendario/noticias + #882 cerrado), 1 genérico ya cubierto en Kototoro (AVIF/JXL) reducido a su hueco real (presupuesto global de píxeles/GPU, propuesta nº 7).

Arithmética: 13 evaluados = 7 propuestos + 6 descartados.

La lección central de hoy, aplicada aquí: **ninguna propuesta se escribió copiando un issue de ShinKu/AniZen.** Cada título salió de evidencia Kototoro propia (`archivo:línea` en el commit `1e6857c`), y dos ideas importadas murieron al chocar con código/issues de Kototoro (E-Ink, Telegram, LANraragi). Kototoro es lector de manga + novela + vídeo multiplataforma (Android/`desktop-app`/`iosApp`), así que allí donde AniZen falló por presuponer un lector manga inexistente, en Kototoro el lector manga/novel sí existe en código — y precisamente por eso OPDS e «hide forever» son propuestas legítimas aquí y fueron errores allí (ERR-002).

## 1. Checklist anti-errores (destilada)

### 1.1 Errores de los primeros issues de ShinKu de hoy (investigados con `gh`)

Evidencia: `gh issue list -R Harrys-HQ/ShinKu` + `gh issue view` de #107–#143 el 2026-12-29. Los primeros issues del día (#107–#116, creados 15:15Z) fueron **revisados ~30 min después** (15:46–15:48Z) con un comentario de revisión del propio autor en cada uno; la segunda tanda (#117–#128, 15:43Z) recibió un «Addendum» de elevación al estándar (15:50Z); desde #129 en adelante ya nacieron con el estándar completo (sin comentario, `createdAt == updatedAt`). Anti-patrones destilados:

1. **Publicar versión corta y corregir después.** Los comentarios de revisión dicen literalmente «Previous short version superseded». Coste: ruido en el tracker y correcciones públicas. → *Regla: no publicar hasta que el cuerpo cumpla el estándar completo de una vez.*
2. **Proponer algo que ya existe (sin medir antes).** Causa de los rescopings de #107 (el núcleo ranged ya existía en `Downloader.kt:713/766`: propuesta reducida a la capa de política que falta), #113 (la sonda de salud de fuentes ya existía; #50 ya shipped: propuesta reducida a historial + export), #114 (precarga de páginas y de siguiente capítulo ya existían: reducida a prefetch en segundo plano con puerta de datos). → *Regla: grep de lo existente antes de proponer; si existe el 80%, proponer solo el hueco medido y decirlo.*
3. **Solapar un issue cerrado/no-planificado o uno ya entregado sin declararlo.** #110 tuvo que acotar su alcance «explícitamente más estrecho que #97 (cerrado not-planned)» y como issue independiente; #111 se acotó contra #49 (ya entregado) reutilizándolo en vez de reproponerlo. → *Regla: declarar la relación con issues vecinos (abiertos, cerrados y entregados) en el cuerpo.*
4. **Asumir permisos de mantenedor.** Las revisiones de #107/#115 anotan: «Labels: author lacks maintainer label permission on this repo, so suggested label 'enhancement' is recorded in the body instead». → *Regla: si no puedes poner etiquetas, escribe la etiqueta sugerida en el cuerpo; no simules metadatos que no controlas.*
5. **Estándar bueno al que se llegó (y que este documento exige):** evidencia medida sobre un commit concreto con fecha de acceso, implementador de referencia con commit/fecha, diagrama de flujo, ejemplo trabajado línea a línea, alternativas comparadas, criterios de aceptación comprobables, comandos Gradle exactos de verificación, riesgos/no-objetivos y declaración de límites conocidos. Coincide con Kototoro: PRs acotados, verificar localmente, explicar qué se verificó y declarar límites (`docs/contributing.md`).

### 1.2 Error de contexto de AniZen (ERR-002)

Fuente: `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md` (ERR-002) + `gh issue view` de AniZen #154/#159/#158 el 2026-12-29.

- #154 (OPDS para «el lado manga») y #159 (hide-forever de páginas del lector manga) se **cerraron el mismo día** con comentario de corrección del autor: AniZen es solo vídeo (Miyomi `types=Anime`, sin capa de presentación manga; solo el modelo de dominio heredado). Presupusieron un lector manga inexistente.
- #158 (JPEG XL) se **editó** con una nota de corrección arriba del cuerpo y el título reescrito («…cover/thumbnail images (video-only app: no manga reader)») + comentario de corrección. El patrón de reparación fue bueno, pero el error de partida fue el mismo: copiar el contexto de una app hermana (ShinKu, manga) sin verificar el tipo de contenido en el código de AniZen.
- → *Regla derivada (la nº 1 de esta checklist): verificar el alcance en el código de la app destino (qué tipos de contenido y qué superficies existen) antes de escribir una sola línea del issue. Un `grep` de 0 resultados en la superficie presupuesta es señal de parada, no detalle menor.*

### 1.3 Estándar Kototoro que gobierna cualquier publicación aquí

Leídos el 2026-12-29 en el clon (`devel@1e6857c`): `AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md`, `docs/contributing.md`, `docs/community.md`, y `taller-informes/Kototoro.md`.

1. **Issue primero para función nueva** (`CONTRIBUTING.md`): si ya hay issue, asignarse/comentar antes de trabajar; si es función nueva, abrir issue o discusión primero para asegurar aceptación.
2. **Informe de issue útil** (`docs/contributing.md`): versión de la app, dispositivo/Android, pasos exactos, logs/capturas, si afecta a fuentes internas o externas. PR acotado, verificado localmente, explicación de lo verificado y límites conocidos declarados (no ocultos).
3. **Rendimiento manda sobre la belleza; APK importa** (`CONTRIBUTING.md`): evitar dependencias nuevas salvo necesidad justificada. Traducciones: ojo — `CONTRIBUTING.md` remite a Weblate, pero `AGENTS.md`/`CLAUDE.md` dicen que el proyecto ya no usa Weblate y se edita `values-*/strings.xml` directamente manteniendo orden/tipos de placeholders. Ante conflicto, manda `AGENTS.md`/`CLAUDE.md` (guías agentes del repo) y se declara la discrepancia en el issue si toca.
4. **Compartir UI:** Android y escritorio convergen a Compose Multiplatform compartido en `core-ui/commonMain` (`AGENTS.md`, `CLAUDE.md`); toda propuesta de UI nueva debe decir dónde vive el componente compartido, no solo la pantalla Android.
5. **Retener invariantes de build:** `app/build.gradle` es Groovy DSL (no `.kts`); Hilt `enableAggregatingTask=true`; no tocar README salvo erratas; comandos acotados (`:app:compileDebugKotlin`, `:app:testDebugUnitTest --tests "…"`).
6. **Comunidad (docs/community.md):** sistema descentralizado Nostr + snapshots estáticos, opt-in, historial nunca subido. Toda propuesta que toque valoraciones/comentarios debe respetar ese boundary: lo local-privado no se publica; lo público va firmado y con controles NSFW/fuente. (Relevante para la propuesta nº 5: los ratings por capítulo se proponen **locales y respaldados, no publicados**.)
7. **Alcance de contenido verificado en código:** Kototoro integra manga, novela y vídeo en un solo lector (`CLAUDE.md`, «项目概述»), con módulos `reader/` (incl. `reader/translate/` OCR), `video/` (super-resolución, DLNA, danmaku, subtítulos), `sync/`+`backups/`, `tracker/`, `scrobbling/`, `desktop-app`, `iosShared/iosApp`. Por eso OPDS e hide-forever —ilegítimos en AniZen— aquí tienen superficie real (verificado por propuesta en §3).

### 1.4 Patrón bueno observado hoy y el contraejemplo Kototoro #1304

- **Bueno (ShinKu #129–#143, AniZen #147–#153/#155–#162):** título `[Feature] <qué>: <cómo/acotación>` que ya contiene el alcance; cuerpo con evidencia medida con commit/fecha; propuesta numerada y acotada; qué NO hace (scope cut declarado); criterios de aceptación; verificación ejecutable. Ej.: ShinKu #141 declara la puerta de medición (heap antes/después) antes que la feature.
- **Contraejemplo (Kototoro #1304, abierto, leído el 2026-12-29):** «Unified Upcoming Releases Calendar & News Hub»: petición mega que mezcla calendario de anime/películas/TV + manga/manhwa/novela + noticias + notificaciones + filtros + fuentes externas, **sin evidencia de código, sin versión/dispositivo, sin pasos, sin criterios**. Ocupa el espacio de «calendario + noticias» en Kototoro: por eso todo candidato de calendario/noticias se descarta aquí (§5, D4) en vez de duplicarlo. Si el dueño quiere actuar sobre #1304, debería ser comentando ese issue con una propuesta acotada, no abriendo otro.

### 1.5 Checklist anti-errores reutilizable (aplicada a cada candidato de §3)

- [ ] Alcance verificado en código de Kototoro (superficie existe: lector manga/novel/vídeo, fuentes, sync, trackers, reader-core…).
- [ ] Grep de lo existente hecho **antes** de proponer; propuesta = hueco medido, no re-propuesta de lo entregado.
- [ ] Chequeo anti-duplicados en GitHub (abiertos y cerrados) con consulta exacta registrada, incluidos mega-issues cerrados (#446/#206) y vecinos abiertos (#1198, #1304).
- [ ] Título con alcance incorporado; sin mega-peticiones (un hueco por issue).
- [ ] Evidencia `archivo:línea` re-leída en `1e6857c`; fecha/commit de acceso declarados.
- [ ] «Issue primero» respetado: esto es propuesta de issue, no de PR directo; sin dependencias nuevas injustificadas (impacto APK declarado).
- [ ] Criterios de aceptación comprobables + comandos Gradle/`gh` de verificación exactos.
- [ ] Límites y riesgos declarados; relación con issues vecinos escrita en el cuerpo (transparencia estilo #158-corregido, pero **antes** de publicar).

## 2. Método

1. Lectura de gobernanza: `AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md`, `docs/contributing.md`, `docs/community.md` (Kototoro `devel@1e6857c`) + `taller-informes/Kototoro.md`.
2. Estudio del patrón de hoy con `gh`: ShinKu #107–#143 (incl. comentarios de revisión/addendum y `createdAt`/`updatedAt`), AniZen #147–#163 (incl. cierres #154/#159 y edición #158), Kototoro #1304 y #1198.
3. Barrido de huecos en Kototoro: greps de superficie (`opds`, `hideForever|hidden_pages`, `hikka`, `lanraragi`, `argon2|encrypt.*sync`, `telegram`, `EInk`, `AVIF/JXL`, `DLNA`, `WebVTT`, trackers, destinos de backup) sobre `app/src`, `core-*/src`, `desktop-app/src`, `iosApp`, `reader-core/src`, `reader-novel/src`; más los pendientes declarados por el propio proyecto en `CLAUDE.md`.
4. Para cada candidato superviviente: evidencia de **fontanería existente** (archivo:línea) + evidencia de **ausencia** (grep = 0 archivos), re-leídas una a una.
5. Anti-duplicados: `gh issue list -R Kototoro-app/Kototoro --state all --search "<término>"` por candidato (consulta y resultado en §3/Anexo A), más lectura de los vecinos que aparecieron (#1198, #1304, #882, #446).
6. Borradores de cuerpo completo por propuesta (carpeta hermana), con: contexto, evidencia medida, propuesta acotada numerada, fuera de alcance, criterios de aceptación, prueba de verificación.
7. Pruebas finales (§7): re-lectura de citas, escaneo de placeholders, resolución de enlaces `gh`, aritmética de conteos.

## 3. Tabla final de candidatos propuestos para aprobación

| Nº | Título EXACTO listo para publicar | Área | Evidencia Kototoro (archivo:línea) | Consulta anti-duplicados (exacta) | Resultado | Borrador |
|---|---|---|---|---|---|---|
| 1 | `[Feature] OPDS public catalogues as a source: browse, then download into your local library (manga & novel)` | Fuentes / manga+novela | Ausencia: grep `opds` = 0 archivos. Fontanería: import local `app/src/main/kotlin/org/skepsun/kototoro/local/data/LocalMangaRepository.kt:183`, config-de-fuente-por-usuario `…/core/jsonsource/JsonSourceManager.kt:42`, motor de novelas `…/core/lnreader/LNReaderEngine.kt:27` | `gh issue list -R Kototoro-app/Kototoro --state all --search "OPDS" --limit 10` | #1198 (abierto, servidores autohospedados Komga/Kavita/Suwayomi; considera OPDS como alternativa genérica) y #206 (cerrado, blueprint). **Sin solape directo**: OPDS público ≠ APIs de servidor. Relación declarada en el borrador; decisión del dueño si preferiría plegarlo en #1198 | `borradores/01-opds-catalogues.md` |
| 2 | `[Feature] Hide forever in the manga reader: rub a page to hide it permanently (manageable, reversible)` | Lector manga | Ausencia: grep `hideForever\|hidden_pages\|HiddenPage` = 0 archivos. Patrón de estado por capítulo: `core-db/src/commonMain/kotlin/org/skepsun/kototoro/core/db/entity/ChapterEntity.kt:20` (PK manga+chapter), `…/history/data/HistoryEntity.kt:37` (`furthest_chapter_id`, migración `Migration87To88.kt:15`) | `gh issue list -R Kototoro-app/Kototoro --state all --search "hide forever" --limit 10` | **0 resultados.** Sin duplicado | `borradores/02-hide-forever-pages.md` |
| 3 | `[Feature] Hikka tracker: search, bind and monotonic progress sync` | Tracking | Ausencia: grep `hikka` = 0 archivos. Registro de trackers: `app/src/main/kotlin/org/skepsun/kototoro/scrobbling/common/domain/model/ScrobblerService.kt:14` (ids 1–9: SHIKIMORI…TMDB en :14-22; Hikka sería el siguiente id libre) | `gh issue list -R Kototoro-app/Kototoro --state all --search "Hikka" --limit 10` + `gh api "search/issues?q=repo:Kototoro-app/Kototoro+Hikka"` | Solo #446 (cerrado, lista-mega de sugerencias 2026, sin issue dedicado ni implementación). **Sin duplicado abierto** | `borradores/03-hikka-tracker.md` |
| 4 | `[Feature] Optional encrypted backup payload (passphrase-based, AES-256-GCM) for WebDAV/Drive sync` | Sync / backups | Ausencia: grep `argon2\|encrypt.*sync` = 0 archivos. Destinos actuales sin cifrado de payload: `…/backups/domain/BackupFlowPolicy.kt:17` (destinos local/Telegram/WebDAV en :17-23), cliente WebDAV `core-net/src/commonMain/kotlin/org/skepsun/kototoro/backups/webdav/WebDavBackupClient.kt:37`. Precedente AES-GCM ligado a dispositivo (no portable): `…/community/data/CommunityKeyStore.kt:21` | `gh issue list -R Kototoro-app/Kototoro --state all --search "encrypted sync" --limit 10` | #1198 (sin relación: trata servidores, no cifrado) y #535 (cerrado: sync vía Nostr, propuesta distinta). **Sin duplicado** | `borradores/04-encrypted-backup-payload.md` |
| 5 | `[Feature] Per-chapter personal ratings (local 0-5 stars, backed up, not published to community)` | Manga/novela/vídeo · biblioteca | Ausencia: grep `chapterRating\|personalRating` en código propio = 0 (único `personalRating` es de la librería Cloudstream, `SyncCompatibility.kt:139`). Dónde viviría: `ChapterEntity.kt:20` (sin campo de rating); estado por capítulo ya persistido como patrón: `HistoryEntity.kt:37`; valoraciones de comunidad son por obra y públicas (`docs/community.md` §1), no por capítulo ni locales | `gh issue list -R Kototoro-app/Kototoro --state all --search "per-chapter rating" --limit 10` | Solo #446 (cerrado, mega-lista genérica). **Sin duplicado abierto** | `borradores/05-per-chapter-ratings.md` |
| 6 | `[Feature] GitHub backup destination (private repository file, optimistic concurrency)` | Sync / backups | Ausencia: grep `GitHubSync` = 0 archivos. Enum de destinos sin GitHub: `BackupFlowPolicy.kt:17` (solo local/Telegram/WebDAV, :19-23). Patrón a espejar: `…/backups/ui/periodical/TelegramBackupUploader.kt:25`, `…/backups/ui/periodical/WebDavBackupUploader.kt:32`; consumo en `PeriodicalBackupService.kt:89` (Telegram) y `:93` (WebDAV) | `gh issue list -R Kototoro-app/Kototoro --state all --search "GitHub sync" --limit 10` | Resultados ruidosos sin relación (subtítulos #1218, casinos de explore #980, Drive #574…). **Ningún destino GitHub existente** | `borradores/06-github-backup-destination.md` |
| 7 | `[Feature] Global pixel/GPU memory budget for large WebP/other-format pages (bounded like the PNG/JPEG region path)` | Lector manga · rendimiento (pendiente propio de Kototoro) | Pendiente declarado por el proyecto: `CLAUDE.md:594` («codec 内部临时内存与全局像素/GPU 预算仍待验证和控制» = memoria temporal del codec y presupuesto global de píxeles/GPU aún por verificar y controlar). Estado actual acotado a PNG/JPEG+geometría: `reader-core/src/commonMain/kotlin/org/skepsun/kototoro/reader/core/ImageDecodeSize.kt:6`, `…/reader/image/TilePolicy.kt:26` | `gh issue list -R Kototoro-app/Kototoro --state all --search "pixel budget GPU" --limit 10` | **0 resultados.** Sin duplicado en tracker; es hueco ya reconocido en la documentación del proyecto | `borradores/07-global-pixel-gpu-budget.md` |

## 4. Lista numerada de títulos propuestos para aprobación

1. `[Feature] OPDS public catalogues as a source: browse, then download into your local library (manga & novel)`
2. `[Feature] Hide forever in the manga reader: rub a page to hide it permanently (manageable, reversible)`
3. `[Feature] Hikka tracker: search, bind and monotonic progress sync`
4. `[Feature] Optional encrypted backup payload (passphrase-based, AES-256-GCM) for WebDAV/Drive sync`
5. `[Feature] Per-chapter personal ratings (local 0-5 stars, backed up, not published to community)`
6. `[Feature] GitHub backup destination (private repository file, optimistic concurrency)`
7. `[Feature] Global pixel/GPU memory budget for large WebP/other-format pages (bounded like the PNG/JPEG region path)`

## 5. Descartes por duplicado o por ya existente en Kototoro

| Nº | Candidato descartado | Motivo | Evidencia |
|---|---|---|---|
| D1 | Fuente LANraragi integrada | **Duplicado de #1198** (abierto): «Self-hosted library servers (Komga/Kavita/Suwayomi)» ya cubre servidores autohospedados y cita LANraragi en su evidencia. Abrir LANraragi aparte repetiría el error de solapar sin declarar. Si el dueño quiere LANraragi, el cauce es comentar #1198 | `gh issue view 1198` (leído 2026-12-29); búsqueda `"LANraragi"` → solo #1198 |
| D2 | Flash de cambio de página E-Ink | **Ya existe en Kototoro** (válido confirmar antes de proponer, lección ShinKu §1.1.2) | `…/core/prefs/EInkRefreshColor.kt:8`, `…/core/prefs/AppSettings.kt:1358`, uso en lector manga `…/reader/ui/ReaderActivity.kt:1624` y novela `…/reader/novel/NovelReaderActivity.kt:4817` |
| D3 | Destino de backup Telegram | **Ya existe en Kototoro** | `…/backups/ui/periodical/TelegramBackupUploader.kt:25`; destino registrado en `BackupFlowPolicy.kt:19` y consumido en `PeriodicalBackupService.kt:89-91` |
| D4 | Calendario de lanzamientos previstos / hub de noticias | **Duplicado**: #1304 abierto («Unified Upcoming Releases Calendar & News Hub») ocupa calendario+noticias en Kototoro; #882 (calendario en la pestaña Updates, cerrado) ya exploró la variante acotada. Proponer plazos/noticias de nuevo = repetir el mega-issue sin acotar | `gh issue view 1304` (OPEN), `gh issue view 882` (CLOSED); búsqueda `"release calendar"` → #1304, #882 |
| D5 | Soporte AVIF/JXL genérico | **Ya existe extensamente en Kototoro** (decodificadores, tests de ciclo de vida AVIF, etc.). El hueco real y propio es el presupuesto global de píxeles/GPU → reformulado como propuesta nº 7 | Grep `AVIF\|JXL` = 46 archivos (p. ej. tests `AvifAnimationPolicyDecodeTest.kt` en `app/src/androidTest/…/core/image/`) |
| D6 | Subtítulos externos WebVTT/SubRip en el reproductor Android | **Aterrizó hoy en el código** (HEAD del clon): no es propuesta, es pasado | Commit `1e6857c` (#1192): `…/video/player/LocalSubtitleInspector.kt`, `SubtitleMimeTypeResolver.kt`, `Media3VideoPlayerEngine.kt` |

Conteo: 7 propuestos + 6 descartados = **13 candidatos evaluados** ✔.

## 6. Borradores de cuerpo completo

Carpeta: `taller-informes/kototoro-issues-borradores-2026-12-29/`

| Borrador | Propuesta nº |
|---|---|
| `01-opds-catalogues.md` | 1 — OPDS |
| `02-hide-forever-pages.md` | 2 — Hide forever |
| `03-hikka-tracker.md` | 3 — Hikka |
| `04-encrypted-backup-payload.md` | 4 — Payload cifrado |
| `05-per-chapter-ratings.md` | 5 — Ratings por capítulo |
| `06-github-backup-destination.md` | 6 — Destino GitHub |
| `07-global-pixel-gpu-budget.md` | 7 — Presupuesto píxeles/GPU |

Cada borrador sigue la plantilla: título exacto, contexto, evidencia medida (commit `1e6857c`, 2026-12-29), propuesta acotada numerada, fuera de alcance, criterios de aceptación, verificación (`:app:compileDebugKotlin` / tests acotados según `AGENTS.md`), relación con issues vecinos y chequeo anti-duplicados con la consulta exacta.

## 7. Pruebas y verificación

- [x] Cada evidencia `archivo:línea` citada se re-leyó en el clon `devel@1e6857c` (ver §7.1).
- [x] Sin marcadores de posición pendientes en la propuesta final ni en los borradores (escaneo §7.1). La sección 4 quedó con numeración limpia (una línea de corrección intermedia fue retirada antes de esta verificación).
- [x] Enlaces/`gh` citados resuelven: #1198, #1304, #882, #446 verificados con `gh issue view` el 2026-12-29; `gh auth status` = `Alex17273747576777`.
- [x] Aritmética: 13 evaluados = 7 propuestos + 6 descartados.
- [x] **Ningún issue abierto/editado/comentado** durante esta tarea (solo lecturas `list/view/api search`).
- [x] Sin commit ni push; único ámbito tocado: este archivo + la carpeta de borradores.

### 7.1 Salida resumida de pruebas

Corrida 2026-12-29 sobre el clon `devel@1e6857c` (script Python: re-lectura de cada cita `archivo:línea`, escaneo de marcadores, conteo de títulos/descartes; más `gh issue view` de vecinos):

```text
CITAS OK: 20/20
  LocalMangaRepository.kt:183 :: LocalContentParser(uri).getContent(...)
  JsonSourceManager.kt:42 · LNReaderEngine.kt:27 · ChapterEntity.kt:20 (data class)
  HistoryEntity.kt:37 · Migration87To88.kt:15 · ScrobblerService.kt:14 (SHIKIMORI(1)…)
  BackupFlowPolicy.kt:17 · WebDavBackupClient.kt:37 · TelegramBackupUploader.kt:25
  WebDavBackupUploader.kt:32 · PeriodicalBackupService.kt:89 · CommunityKeyStore.kt:21
  EInkRefreshColor.kt:8 · AppSettings.kt:1358 · ReaderActivity.kt:1624
  NovelReaderActivity.kt:4817 · ImageDecodeSize.kt:6 · TilePolicy.kt:26 · CLAUDE.md:594
PLACEHOLDERS: ninguno (escaneo sensible a mayúsculas sobre propuesta + 7 borradores;
  un falso positivo inicial fue la palabra española «todo» en minúscula, no un marcador real)
DRAFTS: 7 (01-opds-catalogues.md … 07-global-pixel-gpu-budget.md)
seccion4 titulos [Feature]: 7
tabla descartes D1-D6: 6
ARITMETICA: 13 evaluados = 7 propuestos + 6 descartados ✔
== gh resolve ==
#1198 OPEN · #1304 OPEN · #882 CLOSED · #446 CLOSED
gh auth: Alex17273747576777 ✔ (solo lecturas; ningún issue abierto/editado/comentado)
```

## 8. Riesgos, límites conocidos y decisiones pendientes del dueño

1. **OPDS vs #1198 (decisión del dueño):** #1198 abrió la puerta a servidores concretos y mencionó OPDS como alternativa genérica con pérdida de funciones. La propuesta nº 1 está acotada a *catálogos públicos OPDS* (no a Komga/Kavita/Suwayomi). Si el dueño prefiere un único cauce, puede plegar OPDS como comentario en #1198 y retirar la nº 1 de la lista. El borrador lo declara.
2. **Hikka y ratings por capítulo solo chocan con #446** (mega-lista cerrada de sugerencias): no hay issue dedicado, pero un mantenedor podría considerarlos ya «trampados» en aquella lista. El borrador lo declara y pide decisión explícita.
3. **Sin verificación en dispositivo:** este entorno no compila Android (sin SDK, según `taller-informes/Kototoro.md` §Observaciones). Las pruebas son de lectura de código y de tracker, no de ejecución. Ningún borrador promete un PR: promete un issue «primero», como manda `CONTRIBUTING.md`.
4. **Discrepancia de gobernanza detectada (no bloqueante):** `CONTRIBUTING.md` remite traducciones a Weblate; `AGENTS.md`/`CLAUDE.md` afirman lo contrario (edición directa de `values-*/strings.xml`). Si algún issue aprobado toca textos, el borrador debe seguir la guía de agentes vigente y señalarlo.
5. **Etiquetas:** si el autor carece de permiso de mantenedor en Kototoro-app (como pasó en ShinKu), la etiqueta sugerida debe escribirse en el cuerpo (lección §1.1.4). Los borradores incluyen línea de «etiqueta sugerida» por este motivo.
6. **Clave OpenRouter:** por instrucción expresa, **no** se lista como pendiente en ningún punto de esta entrega.

## Anexo A. Consultas `gh` exactas ejecutadas

```bash
gh auth status
gh issue list -R Harrys-HQ/ShinKu --state all --limit 60 --json number,title,state,createdAt,author,labels,url
gh issue view <n> -R Harrys-HQ/ShinKu --json title,body,state,labels,comments   # n en 107..143 (muestreo + revisiones)
gh issue list -R salmanbappi/AniZen --state all --limit 60 --json number,title,state,createdAt,author,url
gh issue view <n> -R salmanbappi/AniZen --json title,body,state,comments          # n en 154,159,158,161
gh issue view 1304 -R Kototoro-app/Kototoro --json title,state,body,labels,comments,url
gh issue view 1198 -R Kototoro-app/Kototoro --json title,state,body,url
gh issue view 882  -R Kototoro-app/Kototoro --json title,state,body
gh issue view 446  -R Kototoro-app/Kototoro --json state,title
gh api "search/issues?q=repo:Kototoro-app/Kototoro+Hikka"
# Anti-duplicados por candidato (abiertos y cerrados):
gh issue list -R Kototoro-app/Kototoro --state all --search "OPDS" --limit 10
gh issue list -R Kototoro-app/Kototoro --state all --search "hide forever" --limit 10
gh issue list -R Kototoro-app/Kototoro --state all --search "Hikka" --limit 10
gh issue list -R Kototoro-app/Kototoro --state all --search "LANraragi" --limit 10
gh issue list -R Kototoro-app/Kototoro --state all --search "encrypted sync" --limit 10
gh issue list -R Kototoro-app/Kototoro --state all --search "per-chapter rating" --limit 10
gh issue list -R Kototoro-app/Kototoro --state all --search "GitHub sync" --limit 10
gh issue list -R Kototoro-app/Kototoro --state all --search "release calendar" --limit 10
gh issue list -R Kototoro-app/Kototoro --state all --search "E-Ink flash" --limit 10
gh issue list -R Kototoro-app/Kototoro --state all --search "pixel budget GPU" --limit 10
```

## Anexo B. Evidencia de código re-leída (archivo:línea)

Clon `~/projects/Kototoro`, `devel@1e6857c`, 2026-12-29. Rutas abreviadas con `…/` = `app/src/main/kotlin/org/skepsun/kototoro/`.

- `…/local/data/LocalMangaRepository.kt:183` — `LocalContentParser(uri).getContent(...)` (import local reutilizable por descargas OPDS).
- `…/core/jsonsource/JsonSourceManager.kt:42` — `class JsonSourceManager` (configuración de fuentes definida por el usuario).
- `…/core/lnreader/LNReaderEngine.kt:27` — `class LNReaderEngine` (superficie de novela existente).
- `core-db/src/commonMain/kotlin/org/skepsun/kototoro/core/db/entity/ChapterEntity.kt:20` — entidad de capítulo (PK `manga_id`+`chapter_id`); sin campos para hide-forever ni rating por capítulo.
- `core-db/src/commonMain/kotlin/org/skepsun/kototoro/history/data/HistoryEntity.kt:37` — `furthest_chapter_id` (patrón de estado persistido por capítulo).
- `core-db/src/commonMain/kotlin/org/skepsun/kototoro/core/db/migrations/Migration87To88.kt:15` — migración que añadió ese patrón (precedente de migración aditiva).
- `…/scrobbling/common/domain/model/ScrobblerService.kt:14` — enum de trackers (ids 1–9, líneas 14–22); sin Hikka.
- `…/backups/domain/BackupFlowPolicy.kt:17` — `PeriodicalBackupDestinations` (local/Telegram/WebDAV en :17-23; :52 Telegram, :53 WebDAV).
- `…/backups/ui/periodical/TelegramBackupUploader.kt:25`, `…/backups/ui/periodical/WebDavBackupUploader.kt:32` — patrón de destino a espejar.
- `…/backups/ui/periodical/PeriodicalBackupService.kt:89` (Telegram) y `:93` (WebDAV) — consumo de destinos en el servicio periódico.
- `core-net/src/commonMain/kotlin/org/skepsun/kototoro/backups/webdav/WebDavBackupClient.kt:37` — cliente WebDAV compartido (Android/desktop/iOS).
- `…/community/data/CommunityKeyStore.kt:21` — secreto sellado con AES-GCM de Android Keystore (precedente criptográfico ligado a dispositivo; la nº 4 propone passphrase portable, distinta).
- `…/core/prefs/EInkRefreshColor.kt:8`, `…/core/prefs/AppSettings.kt:1358`, `…/reader/ui/ReaderActivity.kt:1624`, `…/reader/novel/NovelReaderActivity.kt:4817` — flash E-Ink **ya existente** (descartes D2).
- `reader-core/src/commonMain/kotlin/org/skepsun/kototoro/reader/core/ImageDecodeSize.kt:6` y `…/reader/image/TilePolicy.kt:26` — presupuestos de decodificación actuales (propuesta nº 7).
- `CLAUDE.md:594` — pendiente propio del proyecto: memoria temporal del codec y presupuesto global de píxeles/GPU aún por verificar/controlar.
- Greps de ausencia (0 archivos) sobre `app/src core-*/src desktop-app/src iosApp reader-core/src reader-novel/src`: `opds`, `hideForever|hidden_pages|HiddenPage`, `hikka`, `lanraragi`, `argon2|encrypt.*sync`, `GitHubSync`.

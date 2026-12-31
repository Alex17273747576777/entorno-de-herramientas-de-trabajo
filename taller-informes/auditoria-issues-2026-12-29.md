# Auditoría de issues abiertos hoy (2026-12-29) — ShinKu / AniZen / Yugen / Kototoro

> Estado: COMPLETO (relleno con evidencia `gh`, solo lecturas).
> Alcance: solo lecturas `gh issue list/view/search` y clones locales en solo lectura. Sin abrir/editar/comentar issues. Sin commits en clones auditados.
> Autor auditado: `Alex17273747576777`. Fecha de auditoría: 2026-12-29 (~22:16Z, 18:16 -04:00).
> Criterio «hoy»: `createdAt` = 2026-12-29 (UTC). Verificación cruzada: `gh search issues --created 2026-12-29 --author Alex17273747576777` contra `gh issue list --state all` filtrado por fecha — conteos idénticos en los 4 repos.

## 1. Método y alcance

- Herramienta: `gh` 2.108.0, cuenta activa `Alex17273747576777` (auth verificada, solo lecturas: `repo view`, `issue list`, `issue view --json …body,comments`, `search issues`, `api …/timeline` para etiquetado).
- Repos auditados (confirmados con `gh repo view` + remote/README del clon local):
  - ShinKu: `Harrys-HQ/ShinKu` (clon `~/projects/ShinKu` @ `1866d8e`).
  - AniZen: `salmanbappi/AniZen` (clon `~/projects/AniZen` @ `1fccdc5`, rama `master`).
  - Yugen: **`Project-DeepSync/Yugen`** (el esqueleto ya lo nombraba bien; verificado: el `README.md` del clon local `~/projects/Yugen` enlaza `github.com/Project-DeepSync/Yugen` como repo Android del proyecto DeepSync, y `gh repo view` confirma repo público, rama `main`. El clon local no tiene remote configurado — baseline local `e3f608e` sin remote; los cuerpos citan upstream `5ed7ec5`).
  - Kototoro: `Kototoro-app/Kototoro` (clon `~/projects/Kototoro` @ `1e6857c`, rama `devel`).
- Cuerpos y comentarios descargados para los 80 issues de hoy (`gh issue view --json number,title,state,stateReason,author,createdAt,updatedAt,closedAt,url,labels,body,comments`) y analizados con escaneo de patrones (meta de borrador) + lectura de secciones «What exists today».
- Duplicados: `gh search issues` por término clave en cada repo (OPDS, Hikka, hide forever, e-ink, Telegram, encrypted, RSS/News, catalogue, crop, GPU filter, JXL/AVIF, LANraragi, summaries, mokuro, release calendar, storage budget, Seanime, M3U, pixel budget…), excluyendo los números de hoy, + inventario de issues abiertos ajenos/anteriores por repo.
- Spot-checks de código en clones (solo lectura): ShinKu E-Ink (`PerformanceModeSelector.kt` etc. — el modo existe), ShinKu `TextToSpeech` = 0 ficheros, AniZen sin capa de presentación manga (solo modelo heredado `domain/manga`), Yugen `JsHost.kt` existe (`org.koitharu.kotatsu.lnreader.js.JsHost`).
- Nada fue abierto, editado ni comentado durante esta auditoría. Los originales en `~/.antigem/uploads` no se tocaron. Ámbito exclusivo: este informe.

## 2. ShinKu (Harrys-HQ/ShinKu) — #107–#143 (37 issues, todos OPEN)

37 issues consecutivos creados entre 15:15:05Z y 17:02:22Z (11:15–13:02 -04:00). Sin etiquetas (el propio autor deja constancia en #107 de que carece de permiso de *maintainer* para etiquetar en este repo). #107–#128 tienen 1 comentario cada uno (revisiones del autor el mismo día, ver §6–§7); #129–#143, 0 comentarios (publicados ya en formato completo).

| # | Título | Estado | Creado (UTC) |
|---|---|---|---|
| #107 | [Feature] Download retry policy: bounded per-chapter attempts, backoff with jitter, failed-chapters list | OPEN | 15:15:05Z |
| #108 | [Feature] Per-manga reader memory: extend viewer memory to brightness, zoom and night filter | OPEN | 15:15:55Z |
| #109 | [Feature] Unified rating distribution: normalised tracker scores in one honest histogram | OPEN | 15:15:55Z |
| #110 | [Feature] Listen to synopsis on details screen (system TTS, standalone scope vs #97) | OPEN | 15:15:55Z |
| #111 | [Feature] AI diagnostics assistant: consent-first answers from local records only | OPEN | 15:15:55Z |
| #112 | [Feature] Adaptive presets: night theme, metered data-saver and battery-saver caps (user veto first) | OPEN | 15:15:55Z |
| #113 | [Feature] Source health history + exportable JSON report (extends shipped diagnostics #50) | OPEN | 15:15:55Z |
| #114 | [Feature] Background next-chapter prefetch: resolve ahead while reading (extends existing preload) | OPEN | 15:15:55Z |
| #115 | [Feature] Pre-flight storage check before chapter downloads (200 MB reserve gate) | OPEN | 15:15:55Z |
| #116 | [Feature] Upscaling levels for pages: Fast/Balanced/High, per-manga override, byte-bounded cache | OPEN | 15:15:55Z |
| #117 | [Feature] EPUB book mode: device fonts, in-chapter search and character-anchored resume | OPEN | 15:43:45Z |
| #118 | [Feature] Sequel/prequel relation cards on manga details (AniList, MangaBaka, MangaDex) | OPEN | 15:43:46Z |
| #119 | [Feature] Bookmark colours with combined chapter filtering | OPEN | 15:43:48Z |
| #120 | [Feature] Category tools: one-tap sort by name/date and bulk delete with undo | OPEN | 15:44:10Z |
| #121 | [Feature] Sandboxed JavaScript plugins for novel sources (LNReader/Mangayomi-style) | OPEN | 15:44:12Z |
| #122 | [Feature] Telegram backup destination via Bot API (own chat, honest 50 MB limit) | OPEN | 15:44:14Z |
| #123 | [Feature] Continue Reading home-screen widget (Glance, page-accurate resume) | OPEN | 15:44:43Z |
| #124 | [Feature] Safer sync: preview-before-merge diff, immutable inputs, credentials excluded | OPEN | 15:44:45Z |
| #125 | [Feature] Switch scanlator upload from inside the reader, keeping position | OPEN | 15:44:46Z |
| #126 | [Feature] GitHub sync destination (private repo file, optimistic concurrency) | OPEN | 15:45:14Z |
| #127 | [Feature] Release calendar: predicted next-chapter dates from local upload history | OPEN | 15:45:16Z |
| #128 | [Feature] Per-chapter personal ratings (local 0–5 stars, backed up) | OPEN | 15:45:17Z |
| #129 | [Feature] Language-learning toolkit: dictionary popup, flashcard export and .mokuro files (no OCR) | OPEN | 16:00:59Z |
| #130 | [Feature] Volume-based local library: filename volume parsing and per-volume covers | OPEN | 16:01:01Z |
| #131 | [Feature] Built-in LANraragi source: browse, search and read your self-hosted archives | OPEN | 16:01:42Z |
| #132 | [Feature] Download storage budget: byte cap with protected, reported eviction of read chapters | OPEN | 16:01:44Z |
| #133 | [Feature] On-device extractive summaries for local book chapters (offline, no provider) | OPEN | 16:01:45Z |
| #134 | [Feature] OPDS catalogues as a source: browse, then download into your local library | OPEN | 16:30:50Z |
| #135 | [Feature] Hide forever: rub a page to hide it permanently (manageable, reversible) | OPEN | 16:37:31Z |
| #136 | [Feature] Crop borders per manga (tri-state override, measured detection incl. AVIF) | OPEN | 16:37:49Z |
| #137 | [Feature] Per-manga GPU image filters: vibrance, sharpen, deband, denoise, line adjust, overlay | OPEN | 16:40:06Z |
| #138 | [Feature] Optional end-to-end encrypted sync payload (Argon2id + AES-256-GCM envelope) | OPEN | 16:40:08Z |
| #139 | [Feature] Opt-in News tab: user RSS/Atom feeds with bounded parser, cache and profile gating | OPEN | 16:46:42Z |
| #140 | [Feature] E-Ink page-change flash inside the existing E-Ink performance mode | OPEN | 16:46:44Z |
| #141 | [Feature] Band-tiled decoding for AVIF/JXL giant strips (bounded memory like the region path) | OPEN | 16:53:41Z |
| #142 | [Feature] Hikka tracker: search, bind and monotonic progress sync | OPEN | 17:02:20Z |
| #143 | [Feature] Built-in source catalogue: audit, publish counts, wire majors, gate drift in CI | OPEN | 17:02:22Z |

URL base: `https://github.com/Harrys-HQ/ShinKu/issues/<n>`. Contexto de abiertos no-de-hoy relevantes: solo 4 abiertos fuera de la tanda (#106 bug ajeno de recorte, #88/#72/#61 del autor, anteriores).

## 3. AniZen (salmanbappi/AniZen) — #147–#163 (17 issues: 15 OPEN, 2 CLOSED)

Creados entre 16:05:41Z y 16:57:13Z. Etiquetas aplicadas por el propio autor segundos después de crear la segunda tanda (verificado en timeline de #155: `enhancement` a las 16:38:13Z): #147–#153 sin etiqueta, #154–#162 `enhancement`, #163 `bug`. No se observa etiquetado de mantenedores.

| # | Título | Estado | Creado (UTC) |
|---|---|---|---|
| #147 | [Feature] Hikka tracker: search, bind and monotonic progress sync | OPEN | 16:05:41Z |
| #148 | [Feature] Self-hosted server trackers: Seanime, Plex and Emby (Jellyfin pattern) | OPEN | 16:05:43Z |
| #149 | [Feature] M3U/IPTV playlist source: your playlist as a built-in source | OPEN | 16:06:05Z |
| #150 | [Feature] Sandboxed JavaScript addons for video sources (Miru-style, read-only v1) | OPEN | 16:06:07Z |
| #151 | [Feature] Telegram backup destination via Bot API (own chat, honest 50 MB limit) | OPEN | 16:06:31Z |
| #152 | [Feature] Continue Watching home-screen widget (resume at stored position) | OPEN | 16:06:32Z |
| #153 | [Feature] Opt-in News tab: user feeds RSS/Atom with bounded parser and cache | OPEN | 16:06:34Z |
| #154 | [Feature] OPDS catalogues as a source for the manga side (browse, download into library) | **CLOSED** (error del autor) | 16:38:08Z |
| #155 | [Feature] Download storage budget: byte cap with protected, reported eviction of watched episodes | OPEN | 16:38:11Z |
| #156 | [Feature] Next-episode prediction calendar: estimated air dates from local episode history | OPEN | 16:40:29Z |
| #157 | [Feature] Optional end-to-end encrypted sync payload (Argon2id + AES-256-GCM envelope) | OPEN | 16:40:31Z |
| #158 | [Feature] JPEG XL support for cover/thumbnail images (video-only app: no manga reader) | OPEN (corregido) | 16:47:07Z |
| #159 | [Feature] Hide forever in manga reader: rub a page to hide it permanently (manageable, reversible) | **CLOSED** (error del autor) | 16:47:09Z |
| #160 | [Feature] E-Ink mode for player and browse UI: static surfaces, episode-change flash | OPEN | 16:51:33Z |
| #161 | [Feature] Per-series video crop profiles with confirmed black-bar detection assist | OPEN | 16:51:35Z |
| #162 | [Feature] Built-in source catalogue: audit, publish counts, wire majors, gate drift in CI | OPEN | 16:53:43Z |
| #163 | [Bug] All installed extensions from one repository marked "Orphaned" while repo publishes newer versions (Nox Anime 14.x → 16.x) | OPEN | 16:57:13Z |

URL base: `https://github.com/salmanbappi/AniZen/issues/<n>`. #163 es el único bug de la tanda; tiene 2 comentarios de actualización del autor con datos del reportante (índice de 302 paquetes analizado en vivo; causa confirmada para ese conjunto: paquetes retirados/renombrados en la republicación 16.x). #158 tiene comentario de corrección de ámbito. #154/#159 cerrados por el autor ~2 min tras crearlos (16:49:13Z/16:49:15Z) con comentario de cierre visible («wrong-scope: AniZen is video-only»); GitHub marca `stateReason=COMPLETED` por defecto, pese a tratarse de errores de ámbito del autor.

## 4. Yugen (Project-DeepSync/Yugen) — #66–#84 (19 issues, todos OPEN)

Creados entre 16:24:12Z y 17:02:53Z, sin etiquetas. Repo correcto confirmado (ver §1). Fuera de la tanda solo hay 2 abiertos ajenos (#64 crash al responder, de hoy pero de otro autor; #63 traducción de páginas manga).

| # | Título | Estado | Creado (UTC) |
|---|---|---|---|
| #66 | [Feature] Per-manga GPU image filters: vibrance, sharpen, deband, denoise, line adjust, overlay | OPEN | 16:24:12Z |
| #67 | [Feature] JPEG XL decode path (sniff + fallback ladder) and animated pages in paged reader | OPEN | 16:24:14Z |
| #68 | [Feature] Hide forever: rub a page to hide it permanently (manageable, reversible) | OPEN | 16:24:16Z |
| #69 | [Feature] Crop borders per manga (tri-state override, measured detection incl. AVIF) | OPEN | 16:24:40Z |
| #70 | [Feature] OPDS catalogues as a source: browse, then download into your local library | OPEN | 16:24:42Z |
| #71 | [Feature] Optional end-to-end encrypted sync payload (Argon2id + AES-256-GCM envelope) | OPEN | 16:25:06Z |
| #72 | [Feature] E-Ink reader mode: page-change flash and animation suppression | OPEN | 16:25:08Z |
| #73 | [Feature] Telegram backup destination via Bot API (SecretStore credentials, honest 50 MB limit) | OPEN | 16:25:35Z |
| #74 | [Feature] Volume-based local library: filename volume parsing and per-volume covers | OPEN | 16:25:37Z |
| #75 | [Feature] Flashcard capture from dictionary lookup (Anki TSV export) and .mokuro support | OPEN | 16:25:39Z |
| #76 | [Feature] Hikka tracker: search, bind and monotonic progress sync | OPEN | 16:30:52Z |
| #77 | [Feature] Release calendar: predicted next-chapter dates from local upload history | OPEN | 16:38:18Z |
| #78 | [Feature] Self-hosted server scrobblers: Seanime, Plex and Emby (library-first, monotonic) | OPEN | 16:38:20Z |
| #79 | [Feature] Download storage budget: byte cap with protected, reported eviction of read chapters | OPEN | 16:40:50Z |
| #80 | [Feature] Opt-in News tab: user RSS/Atom feeds with bounded parser and offline cache | OPEN | 16:40:52Z |
| #81 | [Feature] Built-in M3U/IPTV playlist source for the anime side (groups, channels, AnimePlayer) | OPEN | 16:47:38Z |
| #82 | [Feature] Built-in parsers coverage: publish the count, wire the missing, gate drift in CI | OPEN | 16:47:40Z |
| #83 | [Feature] General JS addons beyond LNReader novels: reuse JsHost for manga/anime sources | OPEN | 17:02:51Z |
| #84 | [Feature] On-device extractive summaries for local novel/EPUB chapters (offline, no provider) | OPEN | 17:02:53Z |

URL base: `https://github.com/Project-DeepSync/Yugen/issues/<n>`.

## 5. Kototoro (Kototoro-app/Kototoro) — #1337–#1343 ya verificados (7 issues, todos OPEN)

Reconfirmados hoy con `gh` (coinciden con `taller-informes/kototoro-issues-publicados-2026-12-29.md`): creados 21:34:26Z–21:36:01Z (17:34–17:36 -04:00), sin etiquetas, 0 comentarios, cuerpos 3,2–4,3k caracteres con `Acceptance criteria` y verificación Gradle, sin meta de borrador.

| # | Título | Estado | Creado (UTC) |
|---|---|---|---|
| #1337 | [Feature] OPDS public catalogues as a source: browse, then download into your local library (manga & novel) | OPEN | 21:34:26Z |
| #1338 | [Feature] Hide forever in the manga reader: rub a page to hide it permanently (manageable, reversible) | OPEN | 21:34:40Z |
| #1339 | [Feature] Hikka tracker: search, bind and monotonic progress sync | OPEN | 21:34:54Z |
| #1340 | [Feature] Optional encrypted backup payload (passphrase-based, AES-256-GCM) for WebDAV/Drive sync | OPEN | 21:35:09Z |
| #1341 | [Feature] Per-chapter personal ratings (local 0–5 stars, backed up, not published to community) | OPEN | 21:35:28Z |
| #1342 | [Feature] GitHub backup destination (private repository file, optimistic concurrency) | OPEN | 21:35:43Z |
| #1343 | [Feature] Global pixel/GPU memory budget for large WebP/other-format pages (bounded like the PNG/JPEG region path) | OPEN | 21:36:01Z |

URL base: `https://github.com/Kototoro-app/Kototoro/issues/<n>`. Antes de publicar se verificó anti-duplicados por issue (registro en el informe de publicación citado); esta auditoría lo reconfirma en §6.

## 6. Duplicados

**Veredicto: sin duplicados exactos.** Ningún issue de hoy duplica a otro dentro de su repo, y las búsquedas por término clave no hallan issue dedicado preexistente equivalente en ninguno de los 4 repos (salvo menciones en megas cerrados, abajo). Lo que sí hay: (a) solapamientos declarados con issues anteriores que los propios cuerpos acotan, (b) referencias cruzadas recomendables con abiertos ajenos, y (c) adaptaciones de la misma familia entre repos (§6.3), que no son duplicados sino propuestas paralelas por app.

### 6.1 Dentro de cada repo (tanda de hoy)

- ShinKu: clusters complementarios, no duplicados — destinos de backup/seguridad (#122 Telegram, #126 GitHub, #138 cifrado extremo-a-extremo, #124 sync más seguro; capas distintas), memoria de imagen (#141 decodificación AVIF/JXL por bandas, primo conceptual de Kototoro #1343 en otro repo), catálogo/fuentes (#131 LANraragi, #134 OPDS, #143 catálogo built-in, #121 plugins JS novelas).
- AniZen: #148 (trackers Seanime/Plex/Emby) vs #151 (Telegram) vs #157 (cifrado): capas distintas. #154/#159 ya cerrados por error de ámbito (§7).
- Yugen: #82 (cobertura de parsers built-in) vs #83 (addons JS generalizando JsHost): relacionados, alcances distintos y declarados.
- Kototoro: los 7 son temas distintos; #1337 declara su relación con el abierto #1198 en el cuerpo (sin comentarlo/editarlo).

### 6.2 Contra issues existentes (abiertos o cerrados)

- **ShinKu — solapamientos declarados en los cuerpos (no duplicados):** #110 (TTS solo pantalla de detalles) se acota explícitamente frente a #97 cerrado *not-planned* (TTS con coordinador de audio); #113 se redefine sobre #50 cerrado/enviado (diagnostics ya existe; se propone historial + exportación JSON); #111 se acota frente a #49/#50 enviados (pipeline de consentimiento reutilizado, no repropuesto); #107/#108/#114 se redefinen tras medir que el núcleo ya existe (núcleo ranged en `Downloader.kt:713/766`, `viewerFlags` por manga, preload existente en `SettingsReaderScreen.kt:556`/`ReaderViewModel.kt:582/594/662`). Búsquedas `Hikka`/`hide forever`/`e-ink`/`LANraragi`/`mokuro`/`storage budget`/`release calendar`: 0 issues dedicados previos. `OPDS` solo aparece en megas cerrados antiguos (#7/#8/#12/#13, planes maestros) y `RSS` solo incidental en #69 cerrado (CI); `summaries` en megas y en #50 (diagnostics, distinto). #77 cerrado (lista de 10 opciones del linaje lector, incl. «self-host») no es duplicado de #131/#134: esos son desarrollos dedicados posteriores. #88 abierto (perfil de contenido, del autor, 21-dic) gobierna #139 (News gated por perfil): dependencia declarada, no duplicado. **Referencia cruzada recomendable:** #136 (crop borders) ↔ #106 abierto de hoy por otro autor («Subpages not cropped correctly», bug de recorte): mismo subsistema, no duplicado. #118 (tarjetas secuela/precuela) toca la misma pantalla de detalles que #105 cerrado (carrusel de sugerencias): conviene enlazarlos al triangular.
- **AniZen — familia de extensiones:** #163 (huérfanos) es síntoma distinto dentro de la familia #111 (misma extensión por repo), #116 (bucle de actualización), #123 (doble fila por firma), #140/#141 (congelación/duplicado en lista): el cuerpo de #163 lo reconoce («Existing extension/duplicate tests (#111/#116/#141 family) stay green»). No es duplicado; los mantenedores pueden agruparlo. Cluster «hide» previo (#109/#121/#128/#139: ocultar entradas ya en biblioteca) ≠ #159 (ocultar página; app sin lector, cerrado). #104 abierto (webhooks Discord/JSON) ≠ #151 (Telegram backup). Búsquedas por término: 0 dedicados previos para toda la tanda.
- **Yugen:** solo 2 abiertos ajenos; #63 (traducción de páginas) es adyacente a #75 (flashcards/.mokuro) sin solaparse. Búsquedas: 0 dedicados previos.
- **Kototoro:** `OPDS` → #1198 abierto (servidores Komga/Kavita/Suwayomi; relación declarada en #1337) y #206 cerrado (blueprint). `Hikka` → solo mención en #446 cerrado (mega 2026). #1172 abierto ajeno («Tracking», metadatos Simkl incompletos al vincular) es complementario de #1339 (nuevo servicio tracker): enlazar al triangular, no duplicado. #1304 abierto ajeno (calendario de estrenos + hub de noticias, 28-dic) muestra demanda del mismo tema que ShinKu #127/#139 y AniZen #153/#156 tratan en sus repos; en Kototoro no se abrió hoy issue de calendario/noticias, luego no hay duplicado intra-repo.

### 6.3 Entre repos: misma familia adaptada por app (no duplicados)

Cada fila es una familia propuesta en paralelo con alcance adaptado al tipo de app (manga/novel/video). AniZen siempre en variante de vídeo; sus dos propuestas manga (#154 OPDS, #159 hide-forever) quedaron cerradas por error de ámbito.

| Familia | ShinKu | AniZen | Yugen | Kototoro |
|---|---|---|---|---|
| OPDS como fuente | #134 | #154 **CERRADO** (sin biblioteca manga) | #70 | #1337 |
| Hide forever (página) | #135 | #159 **CERRADO** (sin lector paginado) | #68 | #1338 |
| Hikka tracker | #142 | #147 | #76 | #1339 |
| Payload cifrado E2E (Argon2id + AES-256-GCM) | #138 | #157 | #71 | #1340 (WebDAV/Drive) |
| Ratings por capítulo (0–5 local) | #128 | — | — | #1341 |
| Destino GitHub (repo privado, concurrencia optimista) | #126 | — | — | #1342 |
| Telegram backup (Bot API, límite 50 MB honesto) | #122 | #151 | #73 | — |
| News tab RSS/Atom opt-in | #139 | #153 | #80 | — (ver #1304 ajeno) |
| E-Ink | #140 (flash en modo E-Ink existente) | #160 (modo nuevo player/browse) | #72 (modo lector) | — |
| Presupuesto de descargas (tope + expulsión protegida) | #132 | #155 (episodios vistos) | #79 | — |
| Calendario de estrenos predicho | #127 | #156 (episodios, análogo) | #77 | — (ver #1304 ajeno) |
| Filtros GPU por manga | #137 | — (#161 crop de vídeo es análogo) | #66 | — |
| Recorte de bordes / crop | #136 (bordes de página) | #161 (barras negras de vídeo) | #69 | — |
| JPEG XL / AVIF memoria acotada | #141 (bandas AVIF/JXL) | #158 (arte JXL, corregido) | #67 (decode JXL) | #1343 (presupuesto pixel/GPU) |
| Biblioteca por volúmenes | #130 | — | #74 | — |
| Toolkit de idioma (.mokuro / flashcards) | #129 (completo) | — | #75 (captura + .mokuro) | — |
| Resúmenes extractivos on-device | #133 | — | #84 (novel/EPUB) | — |
| Fuentes self-hosted / playlists | #131 LANraragi | #148 Seanime/Plex/Emby · #149 M3U/IPTV | #78 scrobblers · #81 M3U/IPTV | — (#1198 previo) |
| Addons JS sandbox | #121 (novelas) | #150 (vídeo, read-only v1) | #83 (generaliza JsHost) | — |
| Catálogo built-in + gate CI | #143 | #162 | #82 (parsers, variante) | — |
| Widget home-screen | #123 Continue Reading | #152 Continue Watching | — | — |

## 7. Cuerpos con meta de borrador / promesas de lo ya existente

**Escaneo de meta de borrador en los 80 cuerpos** (patrones: `Borrador`, `Título exacto`, `Estado:`, `SD`, `sin dato`, `pendiente de relleno`, `TODO`, `placeholder`, `lorem`, rutas `taller-informes`/`antigem`/`TMPDIR`): **0 hits** para borrador/título exacto/estado/SD/TODO/lorem/antigem/TMPDIR en los 80 cuerpos. Los 80 contienen sección `Acceptance criteria` y comandos de verificación Gradle. Dos únicos residuos:

- **Ruta de espacio de trabajo local publicada:** ShinKu #134 y #135 citan en el cuerpo la ruta interna del proponente `taller-informes/miyomi-inventario-2026-12-29/` (inventario Miyomi + matriz cruzada, no accesible para lectores). Es meta de borrador residual menor: no revela secretos, pero la referencia es muerta para terceros. Recomendación ejecutable sin decisión de mantenedor (§8).
- `placeholder` en AniZen #160: falso positivo (describe «static placeholders» de UI en modo E-Ink, término legítimo).

**Errores históricos ya corregidos (trazables en los propios issues):**

- **ShinKu #107–#116:** versiones cortas iniciales sustituidas el mismo día. Cada uno conserva comentario de revisión del autor (15:46–15:48Z aprox.) con la re-medición y el re-scope («Previous short version superseded»). Cuerpos actuales en estándar completo («What exists today (measured on 1866d8e…)» + diagrama + criterios + Gradle). #117–#128 recibieron igualmente comentario de revisión/adenda; #129 en adelante se publicaron ya completos. Estado actual: corregidos in-situ, sin acción pendiente salvo las referencias cruzadas de §8.
- **AniZen #154/#159:** error de ámbito ( AniZen es *video-only*; sin lector manga paginado ni biblioteca manga). Cerrados por el autor a los ~2 min con comentario de cierre visible y deliberado. Los cuerpos no fueron editados (la corrección vive solo en comentarios de cierre; `stateReason=COMPLETED` es el defecto de GitHub). Spot-check del clon lo confirma: solo existe el modelo heredado `domain/manga`, sin presentación de lectura manga.
- **AniZen #158:** mismo error detectado antes de cerrar: nota de corrección de ámbito insertada arriba del cuerpo + comentario; alcance redefinido a decodificación JXL de portadas/miniaturas. Residuo: el texto antiguo («AniZen's manga image pipeline… JXL pages») sigue debajo de la nota, en tensión con el alcance corregido.

**Promesas de lo ya existente:** patrón general honesto. Los cuerpos miden el árbol y se redefinen sobre lo que falta cuando el núcleo ya existe (ShinKu #107 núcleo ranged, #108 `viewerFlags`, #110 `TextToSpeech`=0 ficheros — verificado en clon —, #113 sondeo de salud ya enviado en #50, #114 preload ya existente, #123 datos de historial ya consultables, #129 segmentación de paneles ya existente #87; Kototoro #1343 admite que el manejo AVIF/JXL «already exists broadly in-tree» y acota la propuesta al presupuesto; Yugen #83 reutiliza el `JsHost` existente — verificado —; ShinKu #140 se inserta en el modo E-Ink existente — verificado —). Los únicos casos en que la propuesta presuponía capacidad inexistente fueron #154/#159 (cerrados) y el texto original de #158 (corregido). Ningún cuerpo promete reimplementar algo ya enviado.

**Nota de formato Kototoro:** cuerpos más cortos (3,2–4,3k) sin sección de implementación de referencia ni diagrama Mermaid, con plantilla «What exists today / Proposal / Out of scope / Acceptance criteria / Verification / Duplicate check». Es el formato fiel a los borradores aprobados (ver informe de publicación), no residuo de borrador.

## 8. Acciones completable-ahora (sin publicar en esta auditoría)

Ejecutables por el autor del lobby de issues sin esperar a mantenedores. **Ninguna ejecutada aquí** (esta auditoría no abre/edita/comenta issues); quedan como recomendaciones:

1. **Limpiar rutas locales** en ShinKu #134 y #135: sustituir `taller-informes/miyomi-inventario-2026-12-29/` por referencia pública (enlace al repo/inventario publicado o descripción sin ruta).
2. **Armonizar el cuerpo de AniZen #158:** retirar o reescribir los párrafos posteriores a la nota de corrección que aún hablan de «manga image pipeline» y «JXL pages», dejando un solo alcance coherente (arte de portada/miniatura).
3. **Nota superior opcional en AniZen #154/#159** (ya cerrados): una línea «Superseded/closed as wrong-scope — see closing comment» para quien llegue desde buscadores; baja prioridad porque los comentarios de cierre ya son visibles y visibles deliberadamente.
4. **Referencias cruzadas internas (sin tocar issues ajenos):** enlazar desde el cuerpo/comentario propio — ShinKu #136↔#106 (bug ajeno de recorte), #118↔#105 (carrusel cerrado), #13x… mejor: #110↔#97 ya está declarado; AniZen #163↔familia #111/#116/#141/#123 ya reconocida en su cuerpo (solo falta el enlace cruzado explícito si el mantenedor la acepta); Kototoro #1339↔#1172 (tracking Simkl ajeno) y #1337↔#1198 ya declarado en cuerpo.
5. **Cerrar el único *needs-info* de AniZen #163:** si reinstalar un paquete aún listado borra la insignia «Orphaned» (pregunta abierta en el cuerpo tras completar datos de dispositivo Android 13/HiOS). Con eso el bug queda totalmente especificado.
6. **Etiquetas ShinKu/Yugen/Kototoro:** hoy 0 etiquetas en ShinKu (37), Yugen (19) y Kototoro (7) — el autor carece de permiso de maintainer en ShinKu (consta en #107); AniZen sí quedó auto-etiquetada por el autor (#154–#162 `enhancement`, #163 `bug`). Sugerir etiquetas en cuerpo es lo ya hecho; el etiquetado real requiere mantenedor (§9).

## 9. Acciones que requieren decisión del dueño o de mantenedores

1. **Priorización y carga de revisión:** 80 issues en un día (78 abiertos) por una sola cuenta es una carga de triaje excepcional. Decisión del dueño/mantenedores: aceptar la tanda como backlog, pedir agrupación por familia (§6.3), o cerrar duplicados de familia con enlace (p. ej. mantener un issue «survey» por app). Recomendación de esta auditoría: no cerrar por volumen sin respuesta; etiquetar por familia y responder con plantilla breve por repo.
2. **AniZen #158:** si los mantenedores juzgan el arte JXL demasiado raro para un decodificador, cierre *not-planned* aceptable (el propio cuerpo corregido lo concede). La corrección de ámbito, no la feature, es el valor del issue.
3. **AniZen #160 (E-Ink sin API estándar Android):** detección de dispositivo-ink *advisory-only*, nunca auto-activada; requiere aceptación del compromiso de mantenimiento de UI estática en player/browse.
4. **Addons JS sandbox (#121 ShinKu novelas, #150 AniZen vídeo read-only, #83 Yugen generalización JsHost):** implican política de seguridad (red, filesystem, firmas) y superficie de soporte; decisión de mantenedores por repo, no cedible al autor del lobby.
5. **Destinos de backup con credenciales (Telegram #122/#151/#73, GitHub #126/#1342, cifrado E2E #138/#157/#71/#1340):** política de almacenamiento de tokens (Sentinel/SecretStore/preferencias cifradas ya citadas en cuerpos), límites honestos (Telegram 50 MB) y términos de servicios tracker (Hikka #142/#147/#76/#1339: API oficial y ToS). Requieren visto bueno de mantenedores.
6. **Gates de CI/catálogo (#143 ShinKu, #162 AniZen, #82 Yugen):** publicar conteos y fallar CI ante deriva built-in crea obligación de mantenimiento continua; decidir si se acepta como contrato o como informe periódico sin gate.
7. **Etiquetado y roadmap en ShinKu/Yugen/Kototoro:** aplicar `enhancement`/`bug` (donde proceda) y señalar qué familia se prioriza; en ShinKu enlazar #106 (bug ajeno) con #136 si el mantenedor triagea el recorte junto.
8. **AniZen #154/#159:** verificar que el cierre queda como *wrong-scope* humano (ya comentado) y no como «completado»; si la API de vídeo tipo OPDS interesara, pedir propuesta nueva acotada a vídeo (no reabrir).

## 10. Conteos

| Repo | Hoy (autor) | OPEN | CLOSED | Rango | Etiquetas hoy | Comentarios del autor hoy |
|---|---|---|---|---|---|---|
| Harrys-HQ/ShinKu | 37 | 37 | 0 | #107–#143 | 0/37 | 22 (revisiones #107–#128) |
| salmanbappi/AniZen | 17 | 15 | 2 (#154, #159) | #147–#163 | #154–#162 `enhancement`, #163 `bug` (auto-aplicadas) | #154/#158/#159 correcciones, #163 ×2 actualizaciones |
| Project-DeepSync/Yugen | 19 | 19 | 0 | #66–#84 | 0/19 | 0 |
| Kototoro-app/Kototoro | 7 | 7 | 0 | #1337–#1343 | 0/7 | 0 |
| **Total** | **80** | **78** | **2** | — | — | — |

- Duplicados exactos (intra-repo o frente a dedicados preexistentes): **0**. Adaptaciones inter-repo de la misma familia: 20 familias (§6.3), con 2 variantes AniZen cerradas por error de ámbito.
- Cuerpos con meta de borrador textual (`Borrador`/`Título exacto`/`Estado:`/SD/TODO): **0/80**. Con ruta de workspace local residual: **2/80** (ShinKu #134, #135). Con cuerpo internamente inconsistente tras corrección: **1/80** (AniZen #158, texto antiguo bajo la nota).
- Errores de ámbito del día: 3 detectados y autocorregidos el mismo día (AniZen #154/#159 cerrados; #158 redefinido). Versiones cortas superseded y corregidas in-situ: ShinKu #107–#128 (22 con comentario de revisión).
- Sin issues abiertos/comentados/editados en esta auditoría; evidencia 100 % `gh` de lectura + clones en solo lectura.

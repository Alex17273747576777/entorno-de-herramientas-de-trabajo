# E · Arquitectura del feed híbrido v1.0 — alcance corregido

**Fecha:** 2026-12-29 · **Estado:** documento E generado hoy (antes no existía: ver
`taller-informes/lotes-C-H-exactos-2026-12-29.md`, sección Lote E).
**Corrección de alcance dictada por el dueño (2026-12-29):** E y F **no** son «solo para
Miyomi» ni «solo para AniZen/ShinKu». Son **sugerencias para mejorar los feeds de
ShinKu, AniZen, Yugen y Kototoro**, analizando **cada app encontrada en las páginas
anteriores** (todas las fuentes del censo/piloto, no solo Miyomi), eligiendo las que
tienen opciones de feed de novedades o de sugerencias, haciéndoles análisis estático y
combinando lo mejor de cada una. Este documento cumple ese alcance corregido; el piloto
F se revisa en el documento hermano `taller-informes/feed-piloto-F-revision-2026-12-29.md`.

> Nada de lo afirmado sobre código se da por supuesto: cada afirmación lleva
> `ruta:línea` o el comando exacto ejecutado el 2026-12-29. Lo que no se pudo medir
> (compilación, dispositivo) se declara, no se inventa — Kotlin está retirado de este
> entorno por orden del dueño (`docs/ESPECIFICACION-FEED-SHINKU-2026-12-21.md:311-313`
> ya lo declaraba para su revisión).

---

## 1 · Universo y método reproducible de detección

### 1.1 Universo (verificado hoy en disco)

| Fuente | Cifra verificada | Evidencia |
|---|---|---|
| Piloto F (`piloto.db`) | **11.113 repos únicos**; por fuente (un repo puede estar en varias): megacenso 5.532 apariciones brutas en XML, fmhy 4.802, appteka 959, miyomi 174 | `taller-informes/lote-c-d-e-f-2026-12-29/PILOTO.md:3-6`; re-verificado hoy: `sqlite3 …/piloto.db "select fuentes,count(*) from repos group by fuentes"` → 5.352 solo-megacenso, 4.703 solo-fmhy, 817 solo-appteka, 5 solo-miyomi y solapes; `corrida=(1,'2026-12-29',11113,3)` |
| Mega-censo (muestra 15 recursos + forks) | `censo.csv` = 15 recursos (16 líneas con cabecera); `censo-completo.csv` = 228 filas de datos (229 líneas con cabecera) | `wc -l taller-informes/mega-censo-2026-12-22/censo*.csv` → 229 y 16; `taller-informes/mega-censo-2026-12-22/INFORME.md:3` |
| Candidatos clasificados | **416 forks** con ★≥2 fuera de Miyomi: 124 propios, 166 inactivos, 115 a revisar, 6 sin acceso, 5 personales | `docs/CLASIFICACION-CANDIDATOS-2026-12-23.md:3-5` |
| Censos B (9 entidades) | 6 con datos (anizen 19, kototoro 50, shinku 6, appteka 1065, miyomi 191, fmhy «ver INFORME») y **3 sin cosecha** (wotaku, everythingmoe, anipirate = 0 filas) | `taller-informes/censos-2026-12-29/censos_resumen.csv` |

Consecuencia: el universo para detectar «apps con feed» son los 11.113 repos únicos del
piloto (índices Miyomi + FMHY + mega-censo + Appteka) **más** los clones locales ya
presentes en esta máquina. Clonar miles de repos está explícitamente fuera de alcance.

### 1.2 Señales reproducibles (método)

Una app entra en la muestra si cumple **al menos una** señal fuerte (S1–S4) verificable
con búsqueda textual acotada sobre su árbol local:

- **S1 — Superficie de feed/descubrimiento en código:** ficheros/clases con
  `Feed|Discover|Trending|Recommend` en `app/src/main`, excluidos los falsos positivos
  léxicos (`Atomic*`, `HapticFeedback`).
- **S2 — Búsqueda guardada convertida en fila de feed:** `FeedSavedSearch|SavedSearch`
  persistido (SQLDelight/Room) y consumido por una pantalla de feed.
- **S3 — Listados de novedades/populares de fuentes:** `getLatestUpdates|getPopular|LatestUpdates`.
- **S4 — Superficie de novedades/noticias:** `news|RSS|Atom|Gnews` en README y código
  (con la misma exclusión de falsos positivos).
- **S5 — Recomendación desde trackers:** `recommendations` en APIs de descubrimiento
  (AniList/MAL/TMDB/Bangumi/Shikimori/Kitsu).

Comandos ejecutados hoy (salida resumida en §2):

```bash
grep -rn --include='*.kt' -E 'rss|RSS|Atom|newsFeed|NewsRepository|Gnews' \
  ~/projects/{ShinKu,AniZen,Kototoro,Yugen,Hyoukan,neiro,Yakuyomi}/app/src/main 2>/dev/null
# Resultado: solo falsos positivos Atomic*/atomics → 0 sistemas de noticias RSS/Atom en las 7 apps.
find ~/projects/<app> -iname '*feed*' -o -iname '*discover*' -o -iname '*recommend*'
grep -n -iE 'news|rss|feed' <app>/README.md
```

### 1.3 Muestra documentada (8 apps: 4 destino + 4 de referencia/control)

| # | App | Procedencia | Señales | Método de análisis |
|---|---|---|---|---|
| 1 | **ShinKu** (destino) | Clon local `~/projects/ShinKu`, `Harrys-HQ/ShinKu` @ `1866d8e` | S1, S2, S3 | Estático completo de `ui/browse/feed/` |
| 2 | **AniZen** (destino) | Clon local `~/projects/AniZen`, `salmanbappi/AniZen` @ `1fccdc5` | S1, S2, S3 | Estático de `ui/home/Feed*` + `.sq` |
| 3 | **Kototoro** (destino) | Clon local `~/projects/Kototoro`, `Kototoro-app/Kototoro` @ `1e6857c` (devel) | S1, S3, S5 | Estático de `tracker/ui/feed`, `explore/domain`, `core-net/tracking/discovery` |
| 4 | **Yugen** (destino) | Clon local `~/projects/Yugen`, baseline `e3f608e` **sin remote**; upstream verificado con `gh repo view Project-DeepSync/Yugen` | S1, S3 | Estático de `tracker/ui/feed`, `community`, `home/ui/adapter` |
| 5 | Hyoukan (referencia) | Clon local `~/projects/Hyoukan` | S1/S3 declaradas en README (`Feed tab`, «Heavily improved Feed») | README + grep acotado (sin lectura profunda) |
| 6 | Yakuyomi (referencia) | Clon local `~/projects/Yakuyomi` | S1, S3 (+ancla/snapshot) | README:124 + `BrowseSourceScreen.kt` |
| 7 | neiro (control negativo) | Clon local `~/projects/neiro` | **Ninguna** de feed (sí `SavedSearch` de filtros) | Grep: solo falsos positivos `HapticFeedback` |
| 8 | Animetail (referencia externa) | **Sin clon**; leído vía `gh api repos/Animetailapp/Animetail/readme` | S4 (News: Gnews) | Solo README decodificado (líneas abajo) |

Decisión declarada: no se descargó ningún repo nuevo. La muestra prioriza clones
locales y descripciones del censo, como pedía el encargo; Animetail se incluye solo
como referencia de README porque es **la referencia citada por los propios issues**
de ShinKu #139 y AniZen #153 (ver §4).

---

## 2 · Análisis estático por app: qué hace, lo mejor que aporta, limitaciones

### 2.1 ShinKu — el feed de descubrimiento más completo de la muestra

- **Qué hace:** `FeedScreenModel` (`app/src/main/java/com/shinku/reader/ui/browse/feed/FeedScreenModel.kt:85`)
  compone el feed desde fuentes del catálogo con categorías (`GetFeedCategories`,
  `GetFeedSavedSearchGlobalByCategory`) y búsquedas guardadas; aplica
  `personalizedSections` (`FeedScreenModel.kt:512`) y el filtro de contenido
  (`FeedScreenModel.kt:1012`, `FeedContentFilter.matches`).
- **Lo mejor que aporta (combinable):**
  1. **Limitador de red por fuente con timeout:** `FeedRequestLimiter`
     (`…/ui/browse/feed/FeedRequests.kt:23` timeout 8.000 ms; `:25-26` semáforo global
     + por fuente; `:35` `Semaphore(maxConcurrentPerSource)`; `:38` `withTimeoutOrNull`).
     Una fuente lenta no consume el presupuesto global ni cuelga el feed.
  2. **Recomendación explicable con decaimiento temporal:** pesos
     (`PersonalizedSuggestions.kt:33`, `RecommendationWeights`), `recencyDecay`
     (`:50`, vida media 30 días), anclas = últimos 12 del historial (`:91`),
     secciones por franquicia/similitud/fuente/etiqueta con `reason` legible
     («Same franchise as…», «Shares X, Y with…») y tope de 12 por sección (`:182`).
  3. **Deduplicación contra biblioteca en dos claves:** identidad resuelta
     (`PersonalizedSuggestions.kt:86`) **y** título normalizado (`:87`, `:111-112`:
     descarta si `favorite`, si la identidad ya está en biblioteca, si el título
     normalizado coincide, o si `!seen.add(id)`).
  4. **Filtros honestos con «sin dato»:** `SafeModePreset` (`FeedContentFilter.kt:5-9`),
     `MediaTypeFilter.NO_DATA` (`:25`), `FilterPreviewStats` con
     `totalLoaded/matching/withMetadata/noData` (`:48-53`) — el conteo dice de qué
     cargado se calculó.
  5. **Límite de composición centralizado:** `FeedLimits.MAX_SOURCES_PER_FEED = 25`
     (`domain/…/service/FeedLimits.kt:9-10`), antes una regla plana de 10.
- **Limitaciones:** **no hay sistema de noticias**: el grep S4 sobre su árbol solo
  devuelve `Atomic*`; no existe `NewsRepository`. La especificación del 21-dic ya lo
  dejó medido (`docs/ESPECIFICACION-FEED-SHINKU-2026-12-21.md:39-49`: feed, filtros y
  sugerencias existen; `customTag`/`isAiGenerated` = 0 resultados) y propuso el perfil
  (etiquetas+reglas+JSON, §7.1–7.2) que hoy sigue abierto como issue #88 (§4).
- **Fuentes/formato/caché:** fuentes = extensiones del catálogo (`CatalogueSource.getLatestUpdates`,
  `source-api/…/CatalogueSource.kt:44`); sin parser RSS/Atom; la caché es la de las
  propias fuentes/paginación, no una caché de feed con TTL declarado.

### 2.2 AniZen — búsquedas guardadas como filas de feed, con categorías ordenables

- **Qué hace:** `FeedScreenModel` (`app/src/main/java/eu/kanade/tachiyomi/ui/home/FeedScreenModel.kt:43`)
  suscribe categorías y, por cada `FeedSavedSearch`, carga en paralelo con
  `withTimeout(15000L)` (`:155`): `Latest → getLatestUpdates(1)` con fallback a
  `getPopularAnime(1)` si falla (`:159-161`), `Popular → getPopularAnime(1)` (`:164`)
  y `SavedSearch → getSearchAnime(1, query, filtros)` (`:173`). El README lo describe
  como «Category-Styled Feeds», «Saved Search Feeds» y «Unified Feed Tab»
  (`~/projects/AniZen/README.md:62-65`); la wiki: fijar una búsqueda en Browse la
  convierte en fila del Feed (`.github/wiki/FAQ-Browse.md:65-69`).
- **Lo mejor que aporta:**
  1. **Persistencia explícita del feed como dato:** tabla `feed_saved_search`
     (`data/src/main/sqldelight/tachiyomi/data/feed_saved_search.sq:3-16`: `source`,
     `saved_search`, `global`, `feed_order`, `search_type`, `category`,
     `last_top_url`) con ordenación por `feed_order` en todas las consultas
     (`selectAllGlobal`, `selectGlobalByCategory`, `selectBySource` en el mismo `.sq`).
     El feed es **reordenable y categorizable**, no una lista efímera.
  2. **Timeout por fila y degradación honesta:** si `Latest` falla, cae a `Popular`
     en vez de dejar la fila vacía sin explicar (`FeedScreenModel.kt:159-161`), y una
     búsqueda guardada que falla se registra y devuelve lista vacía (`:173` y catch
     con `logcat ERROR`).
  3. **Categoría «Global» creada sin bloquear la UI** (placeholder mientras se inserta,
     `FeedScreenModel.kt` init, comentario «Subscribe FIRST… don't block state update»).
- **Limitaciones:** tampoco hay noticias RSS/Atom (grep S4 = falsos positivos
  `Atomic*`); el propio issue #153 lo declara medido: «searching
  `newsFeed|NewsRepository|Gnews` returns 0 files» (AniZen #153, §4). Deuda conocida
  y abierta en el propio repo: «Hide in library only works in the catalogue… search
  and feed show duplicates» (#139) y «'Hide entries already in library' is read once
  at construction and applies to one surface only» (#128) — es decir, la
  deduplicación contra biblioteca **no** es uniforme entre superficies, al contrario
  que ShinKu §2.1.3.

### 2.3 Kototoro — doble feed: novedades de seguimiento + descubrimiento con TTL

Kototoro tiene **dos** superficies distintas que conviene no confundir:

- **(a) Feed de actualizaciones (tracker):** `FeedViewModel`
  (`app/src/main/kotlin/org/skepsun/kototoro/tracker/ui/feed/FeedViewModel.kt:113`)
  sobre un snapshot inmutable: `FeedSnapshotStore`
  (`tracker/domain/feed/FeedSnapshotStore.kt:32`) garantiza emisiones completas y
  autoconsistentes, sin red en la lectura, y permite descartar entradas
  (`withoutDismissedEntries`, `FeedSnapshotStore.kt:56`). Incluye cabecera de
  «contenido actualizado» con lookahead de 200 (`FeedViewModel.kt:83`,
  `:294 observeUpdatedContent(200, filters)`).
- **(b) Discovery Feed (explorar):** `DiscoveryFeedRowLoader`
  (`explore/domain/DiscoveryFeedRowLoader.kt:37`) con contrato explícito en su KDoc
  (`:28-34`): **concurrencia global capada** (`DEFAULT_MAX_CONCURRENCY = 3`, `:162`),
  **caché en memoria con TTL de 30 min** (`DEFAULT_CACHE_TTL_MS = 30*60*1000`, `:163`)
  claveada por fila **y por huella de petición que incluye el estado NSFW**
  (`fingerprintFor`, `:158 nsfwDisabled = isNsfwContentDisabled()`), y **aislamiento
  de errores por fila** (una fila en error no tumba las demás; solo se relanza
  `CancellationException`). El filtro NSFW se aplica al cargar la fila, no al pintar.
- **(c) Recomendaciones de trackers (S5):** `core-net/…/tracking/discovery/TrackingAccountApi.kt:806`
  («Sites and media kinds whose connected account can produce recommendations»),
  `:829` recomendaciones AniList desde la propia lista, y `:1003-1016` semillas TMDB
  = títulos mejor valorados de la cuenta, excluyendo lo que ya está en la lista;
  `TrackingSupplementApi.kt:118,202,340,374` recomendaciones/relacionados por obra.
  Es la única app de la muestra con recomendaciones **desde la cuenta del tracker**.
- **Lo mejor que aporta:** el contrato (b) completo —cap de concurrencia + TTL con
  huella + aislamiento por fila— y el snapshot (a) como modelo de lectura sin red.
- **Limitaciones:** sin RSS/Atom de noticias (grep S4 sin sistema de noticias); el
  hueco está pedido por la comunidad en Kototoro **#1304** «Unified Upcoming Releases
  Calendar & News Hub» (OPEN, §4), no por este workspace.

### 2.4 Yugen — feed por modo (manga/anime/novel) + feed comunitario con cursor

- **Qué hace:** `FeedViewModel` del tracker
  (`android/app/src/main/kotlin/org/koitharu/kotatsu/tracker/ui/feed/FeedViewModel.kt:55`)
  pagina de 20 en 20 (`PAGE_SIZE = 20`, `:52`; `requestMoreItems` en `:180`) y filtra
  **antes** de limitar: el comentario en `:96-97` documenta el bug real corregido —
  «Limiting in SQL first let a run of manga updates push every anime update out of
  the first page». La fila de Home reutiliza el mismo `FeedItem` con chip de nuevos
  (`home/ui/adapter/HomeFeedAdapter.kt:16`, `bind` cuenta `chapters.count { it.isNew }`).
- **Feed comunitario (distinto):** `CommunityFeedFragment` (`community/CommunityFeedFragment.kt:42`)
  separa Anime/Manga/Novel/Movies, pagina por **cursor** (`getSocialFeed(cursor, mediaType)`,
  `:117`; `nextCursor`, `:124`) y persiste la selección entre reinicios
  (`android/CHANGELOG.md:20,34`). Es un feed **social con servidor propio**, no un
  feed de novedades exportable: se cita como referencia de paginación por cursor y de
  persistencia de modo, no como modelo a copiar tal cual.
- **Lo mejor que aporta:** (1) la lección «filtrar por modo **antes** de paginar»;
  (2) el feed por modo coherente con el resto de la app (`CHANGELOG.md:242`:
  «per-mode Feed and Suggestions», `:111`: «Anime updates now show in the Feed» tras
  la corrección); (3) cursor en vez de offset en el feed comunitario.
- **Limitaciones:** sin remote en el clon local (baseline `e3f608e`; upstream
  verificado `Project-DeepSync/Yugen` vía `gh`); sin RSS/Atom —hueco ya pedido en
  Yugen **#80** (§4)—; el feed comunitario depende de servidor, así que no sirve como
  fuente offline.

### 2.5 Referencias y control negativo

- **Hyoukan:** README declara «**Heavily improved Feed** — opt-in by default»
  (`~/projects/Hyoukan/README.md:66`) y hereda el «Feed tab» de TachiyomiSY
  (`:100`: latest entries o saved search de múltiples fuentes). Evidencia débil
  (README): se registra como referencia de linaje, no como implementación medida.
- **Yakuyomi:** aporta el mecanismo más original de la muestra: **ancla por fuente +
  snapshot offline**. El README lo describe (crawl paginado y espaciado hasta el
  ancla, reanudable tras cierres, guardado como snapshot recortado al ancla,
  `:124`) y el código lo implementa: `browseAnchor`/`browseSnapshot`
  (`ui/browse/source/browse/BrowseSourceScreen.kt:142-165`), guardado manual del
  snapshot (`:291-293 saveSnapshot(urls)`) y listing `Snapshot` (`:181`).
- **neiro (control negativo):** el grep S1/S4 solo devuelve falsos positivos
  (`HapticFeedback`); sí tiene `SavedSearch` de filtros por fuente
  (`neiro/filters/BrowseFilters.kt:71,184`) pero **ninguna superficie de feed**.
  Sirve para calibrar el método: tener búsquedas guardadas ≠ tener feed (S2 exige
  además la pantalla que las consume, como en AniZen/ShinKu).
- **Animetail (sin clon):** el README vía API de GitHub declara «📰 **News:**
  [Gnews](https://akiled.org)» (README decodificado, línea 12) y un «Multimedia Home
  Feed with Movies, Series, Anime, and Manga recommendations» (línea 35). Es la
  referencia que citan ShinKu #139 y AniZen #153; **no** se afirma nada de su código.

### 2.6 Tabla comparativa (muestra)

| App | Fuentes del feed | Formato | Caché | Dedup | Personalización | Privacidad |
|---|---|---|---|---|---|---|
| ShinKu | Extensiones (`getLatestUpdates`) + saved searches + historial local | Interno (SQLDelight) | Paginación de fuente; limiter 6 global/3 por fuente, timeout 8 s | Identidad + título normalizado vs biblioteca (`:86-87,112`) | Alta: explicable, pesos, decay 30 d, presets «sin dato» | Local, sin telemetría declarada (spec 21-dic NFR-1) |
| AniZen | Extensiones anime (`getLatestUpdates/getPopularAnime/getSearchAnime`) | SQLDelight `feed_saved_search` | Sin TTL de feed; timeout 15 s por fila | Débil entre superficies (issues #139/#128) | Media: categorías + orden, sin ranking explicable | Local; issue #153 exige excluir URLs tokenizadas de exports |
| Kototoro | Tracker propio + filas Discovery + recomendaciones de cuenta (AniList/TMDB/…) | Snapshot Room + filas en memoria | TTL 30 min con huella (incl. NSFW), snapshot sin red | Por snapshot (`withoutDismissedEntries`) | Media-alta: quick filters, categorías favoritas | Local; NSFW en la huella evita servir caché del modo contrario |
| Yugen | Tracker propio por modo + comunitario (servidor) | Room + cursor (comunitario) | Log recortado; paginación 20 | `collapseDuplicates` (import en FeedViewModel) | Media: por modo, unread-only persistido | Comunitario depende de servidor; el tracker es local |
| Yakuyomi | `Latest` de cada fuente hasta el ancla | Snapshot offline (URLs en prefs) | Snapshot persistente recortado al ancla | Por ancla (fin de crawl) | Baja (mecanismo, no ranking) | Local; crawl espaciado para no provocar ban |
| Hyoukan / Animetail | Múltiples fuentes / Gnews (README) | No medido | No medido | No medido | Declarada, no medida | No medido |
| neiro | — (sin feed) | — | — | — | Filtros por fuente | Local |

---

## 3 · Los 5 mejores elementos combinados (propuesta de combinación)

1. **Limitador acotado por fuente con timeout que no penaliza la cola**
   (ShinKu `FeedRequests.kt:23,25-26,35,38`): semáforo global + por fuente, timeout
   solo sobre la petición (la espera en cola no consume timeout). Es la pieza que
   evita que una fuente lenta degrade todo el feed; AniZen ya aplica la idea simple
   (timeout por fila, `FeedScreenModel.kt:155`), ShinKu la hace completa.
2. **Caché de filas con TTL + huella de petición + aislamiento de errores**
   (Kototoro `DiscoveryFeedRowLoader.kt:28-34,77,158,162-163`): la huella incluye
   los interruptores que cambian el resultado (NSFW), así la caché nunca sirve el
   modo contrario; un error de fila se muestra como error de fila.
3. **Recomendación explicable y acotada** (ShinKu `PersonalizedSuggestions.kt:33,50,75,91,182`):
   pesos por señal, decaimiento con vida media, motivo legible por título y tope
   por sección. Nada de caja negra; coincide con la spec del 21-dic (FR-8/ADR-06).
4. **El feed como dato persistente y reordenable** (AniZen `feed_saved_search.sq:3-16`):
   filas con `feed_order`, categoría y tipo (`Latest/Popular/SavedSearch`). Es lo
   que permite «pinchar una búsqueda y que viva en el feed» sin inventar un formato
   nuevo en cada app.
5. **Snapshot offline con ancla reanudable** (Yakuyomi `README.md:124` +
   `BrowseSourceScreen.kt:142-165,291-293`) y la lección de Yugen
   (`FeedViewModel.kt:96-97`): filtrar por modo/tipo **antes** de paginar, y poder
   ponerse al día sin conexión ni martillear a la fuente.

Elemento transversal (no es de una sola app): **conteo honesto de lo oculto**.
ShinKu ya cuenta lo cargado vs lo casado (`FilterPreviewStats`, `FeedContentFilter.kt:48-53`);
los issues #139/#153 lo exigen para noticias («hidden with a visible count»). Se adopta
como regla general de la arquitectura (§5.4).

---

## 4 · Estado de issues abiertos (no duplicar propuestas ya hechas)

Verificado hoy con `gh issue list/view` (salidas en el registro de trabajo):

| App | Issue | Título (resumen) | Estado |
|---|---|---|---|
| ShinKu | **#139** | «Opt-in News tab: user RSS/Atom feeds with bounded parser, cache and profile gating» — ya midió que `newsFeed|NewsRepository` = 0 y cita a Animetail/Gnews como referencia | OPEN |
| ShinKu | **#88** | «User content profile: custom tags, allow/block rules and versioned JSON import/export» | OPEN |
| ShinKu | #127 | «Release calendar: predicted next-chapter dates from local upload history» | OPEN |
| AniZen | **#153** | «Opt-in News tab: user feeds RSS/Atom with bounded parser and cache» (misma medición: 0 ficheros) | OPEN |
| AniZen | **#142** | «Cross-app content profile JSON (tags + rules) v1» | OPEN |
| AniZen | #156 | «Next-episode prediction calendar» | OPEN |
| AniZen | #139 / #128 | Dedup de «hide in library» no uniforme entre superficies (deuda **existente**, no propuesta nueva) | OPEN |
| Kototoro | **#1304** | «Unified Upcoming Releases Calendar & News Hub» (calendario + noticias + feed personalizado + notificaciones) | OPEN |
| Kototoro | #1197 | «Cross-app content profile JSON (tags + rules) v1» | OPEN |
| Kototoro | #1247 | «Make the home page as main screen» | OPEN |
| Yugen | **#80** | «Opt-in News tab: user RSS/Atom feeds with bounded parser and offline cache» (Project-DeepSync/Yugen) | OPEN |
| Yugen | #77 | «Release calendar: predicted next-chapter dates…» | OPEN |

Regla aplicada: ninguna mejora de §6 se presenta como propuesta nueva si ya tiene
issue; se **referencia** el issue y se formula solo el delta que falta.

---

## 5 · Arquitectura del feed híbrido v1.0 (propuesta)

### 5.1 Fuentes (cuatro tipos, ninguna obligatoria)

| Tipo | Ejemplos medidos | Opt-in |
|---|---|---|
| **A. Catálogo de extensiones** | ShinKu/AniZen `getLatestUpdates/getPopular/getSearch` | Ya existente; el feed consume, no duplica |
| **B. Cuenta/tracker** | Kototoro recomendaciones AniList/TMDB desde la lista (`TrackingAccountApi.kt:806,1003`) y snapshot de actualizaciones | Solo si el usuario conecta la cuenta |
| **C. RSS/Atom del usuario** | Forma propuesta en ShinKu #139 / AniZen #153 / Yugen #80; referencia Animetail/Gnews (README:12) | **Opt-in, oculto por defecto, defaults retirables** |
| **D. Índices externos** | Miyomi/FMHY/mega-censo/Appteka del piloto F (11.113 repos) | Solo como **descubrimiento de apps/fuentes**, nunca como feed de lectura (§5.5) |

### 5.2 Pipeline (orden obligatorio)

```
suscripción (fila persistente, tipo A/B/C/D)
  → fetch acotado (cap de bytes ANTES de parsear; GET condicional si aplica)
  → parseo de subconjunto (título/enlace/fecha/resumen/imagen o metadatos de obra)
  → normalización (título normalizado + identidad canónica; filtro de enlaces absolutos)
  → dedup (contra biblioteca y entre filas, en dos claves)
  → puerta de perfil (etiquetas/reglas del usuario; oculta CON conteo visible)
  → ranking explicable (señal × peso × decaimiento; motivo por ítem)
  → caché con TTL + etiqueta de edad en offline (snapshot si no hay red)
```

Orden no intercambiable: el cap va **antes** del parser (entrada remota no fiable),
el filtro por modo/tipo va **antes** de paginar (lección Yugen `FeedViewModel.kt:96-97`)
y la puerta de perfil va **antes** de pintar pero **después** de contar (conteo honesto).

### 5.3 Caché y límites (valores medidos de la muestra, no inventados)

- Concurrencia: global capada y por fuente (ShinKu 6/3, `FeedRequests.kt:23-26`;
  Kototoro 3 global, `DiscoveryFeedRowLoader.kt:162`). La arquitectura no impone una
  cifra única: exige que exista cap y que la espera en cola no consuma el timeout.
- Timeout por petición: 8 s (ShinKu) / 15 s por fila (AniZen). Se adopta «timeout por
  fila/fuente con degradación a caché o a lista sin dato», nunca bloqueo de pantalla.
- TTL de filas en memoria: 30 min con huella (Kototoro `:163`). En offline se sirve
  snapshot **etiquetado con su edad**; el límite de tamaño del snapshot y su
  recorte (estilo Yakuyomi) quedan como decisión de cada app, declarada en su issue.
- Composición: máximo de fuentes por feed centralizado y configurable
  (referencia: ShinKu 25, `FeedLimits.kt:10`).

### 5.4 Ranking, personalización y privacidad (reglas)

- Toda sugerencia lleva motivo legible y es desactivable (patrón ShinKu §2.1.2;
  spec 21-dic FR-8/ADR-06 en `docs/ESPECIFICACION-FEED-SHINKU-2026-12-21.md:83,160-162`).
- Lo oculto por perfil se **cuenta en pantalla**, nunca se borra en silencio
  (patrón `FilterPreviewStats`; exigido por ShinKu #139 y AniZen #153).
- «Sin dato» es un valor válido y visible (tipo/calificación no declarados por la
  fuente): se muestra como sin dato o se filtra por preferencia explícita, jamás se
  adivina (`FeedContentFilter.kt:25,48-53`; spec ADR-05).
- Sin telemetría ni servidor propio: el dispositivo habla con las fuentes/feed que
  el usuario suscribe. Las URLs de feed con token se tratan como credenciales:
  excluidas de exports y redactadas en logs (texto de ShinKu #139 §Privacy).
- Sin detección automática de IA: solo etiquetas/metadatos declarados (spec ADR-04).

### 5.5 Formatos de intercambio

| Formato | Uso | Estado |
|---|---|---|
| **OPML 2.0** | Lista de suscripciones (feeds RSS/Atom y, en el piloto F, repos de índice) | Ya probado en F como lista de repos; **no** es un formato de lectura de novedades (§ revisión F) |
| **JSON versionado** (perfil) | Etiquetas + reglas + pesos, sin historial | Diseñado en la spec del 21-dic §7.2 (`{version, etiquetas, reglas, pesos}`, líneas 209-225); pedido por ShinKu #88 / AniZen #142 / Kototoro #1197 |
| **JSON de ítems** (feed exportado) | Ítems ya parseados con proveniencia (fuente, fecha, motivo) para depurar/interoperar | **Propuesta E**, no existe aún en ninguna de las 4 apps; se define para que el piloto v2 lo genere (§ revisión F) |
| **SQLite local por app** | Persistencia del feed en cada app (SQLDelight en ShinKu/AniZen, Room en Kototoro/Yugen) | Ya existe en las 4; la arquitectura no pide una BD común, pide el **contrato de fila** (§5.2) |

### 5.6 Cómo lo consumiría cada app

- **ShinKu:** fila tipo C como pestaña oculta por defecto sobre `FeedScreenModel`;
  puerta de perfil = #88; limiter y ranking ya existen (solo se cablean las noticias
  al mismo pipeline). Issue rector: **#139** (no abrir otro).
- **AniZen:** fila tipo C como nueva categoría en `feed_saved_search`
  (`search_type` nuevo) sin tocar el esquema básico; antes, cerrar la deuda de dedup
  entre superficies (#139/#128 de AniZen) para que la puerta de perfil no tenga fugas.
  Issue rector: **#153**.
- **Kototoro:** tipo C como hub dentro de su doble feed: reutilizar el contrato de
  `DiscoveryFeedRowLoader` (TTL+huella+aislamiento) para las filas de noticias y el
  snapshot del tracker para «recientes»; el calendario de #1304 se alimenta de tipo B,
  no de scraping nuevo. Issue rector: **#1304**.
- **Yugen:** tipo C separado por modo (Anime/Manga/Novel) respetando «filtrar antes
  de paginar» (`FeedViewModel.kt:96-97`); el feed comunitario **no** se mezcla con
  noticias (es social, con cursor y servidor). Issue rector: **#80** (upstream
  Project-DeepSync/Yugen; el clon local no tiene remote).

---

## 6 · Mejoras concretas por app (orden impacto/esfuerzo, con issue si ya existe)

### ShinKu
1. **(Ya pedida, #139)** Pestaña News opt-in RSS/Atom: cap antes de parsear, subset
   título/enlace/fecha/resumen, caché con edad, apertura en navegador, puerta #88 con
   conteo. Esfuerzo medio; impacto alto (única superficie diaria nueva).
2. **(Ya pedida, #88)** Perfil JSON versionado sobre el modelo ya diseñado en la spec
   del 21-dic §7.1–7.2; prerequisito de 1. Esfuerzo medio; sin esto la puerta de perfil
   de noticias no existe.
3. **(Ya pedida, #127)** Calendario con fecha predicha desde el historial local: se
   alimenta del tipo B sin red nueva. Esfuerzo bajo-medio.
4. **(Nueva en este documento, delta)** Publicar el contrato de fila del feed
   (§5.2) como tipos compartidos `FeedRow/NewsItem` testeables con fixtures
   (RSS/Atom válido, malformado, oversize) reusando `FeedRequestLimiter` tal cual.

### AniZen
1. **(Ya pedida, #153)** News opt-in igual que ShinKu #139, reutilizando la tabla
   `feed_saved_search` con un `search_type` nuevo. Esfuerzo medio.
2. **(Deuda existente, #139/#128 de AniZen)** Unificar «hide in library» en todas las
   superficies antes de añadir noticias: hoy la dedup es por superficie y el feed
   mostraría duplicados con la biblioteca. Esfuerzo bajo-medio; es prerequisito de
   credibilidad de cualquier ranking.
3. **(Ya pedida, #142)** Perfil JSON cross-app; **(ya pedida, #156)** calendario de
   episodios desde el historial local (mismo patrón que ShinKu #127).

### Kototoro
1. **(Ya pedida, #1304)** Hub unificado calendario+noticias: noticias tipo C con el
   contrato de `DiscoveryFeedRowLoader` (TTL 30 min con huella, aislamiento por fila)
   y lanzamientos desde el tracker/snapshot ya existente. Esfuerzo medio-alto por
   alcance (tres categorías), pero la maquinaria ya está medida.
2. **(Nueva en este documento, delta)** Exponer el snapshot del feed
   (`FeedSnapshotStore`, `FeedSnapshotStore.kt:32`) como fuente offline etiquetada
   por edad para la vista de inicio pedida en #1247, sin red al arrancar.
3. **(Ya pedida, #1197)** Perfil JSON cross-app; la puerta de perfil se aplica en el
   loader (donde ya se aplica NSFW, `:158`), no en cada pantalla.

### Yugen
1. **(Ya pedida, #80 upstream)** News opt-in RSS/Atom con parser acotado y caché
   offline, **por modo** y filtrando antes de paginar (`FeedViewModel.kt:96-97`).
   Esfuerzo medio.
2. **(Ya pedida, #77)** Calendario desde historial local (sin scraping).
3. **(Nueva en este documento, delta)** Documentar en el repo local el mapeo
   clon↔upstream: el clon de trabajo no tiene remote (`git remote -v` vacío,
   baseline `e3f608e`) y el upstream verificado es `Project-DeepSync/Yugen`;
   cualquier propuesta debe abrirse allí, no darse por publicada en local.

---

## 7 · Huecos declarados

- No se compilo nada (sin Kotlin en este entorno) ni se ejecutó ninguna app:
  todo el análisis es estático, como ya declaraba la spec del 21-dic (§12).
- Hyoukan y Animetail: evidencia de README, no de código (Animetail sin clon).
- Los valores de TTL/límites citados son los **medidos en la muestra**; la cifra
  concreta para noticias RSS (cap de bytes, TTL de disco) la fija cada issue rector
  con sus fixtures, no este documento.
- El JSON de ítems (§5.5) es propuesta: no lo genera hoy ninguna app ni el piloto F.

## 8 · Evidencia ejecutada hoy (comandos)

```bash
sqlite3 taller-informes/lote-c-d-e-f-2026-12-29/piloto.db \
  "select fuentes,count(*) from repos group by fuentes order by 2 desc"
# → megacenso 5352 · fmhy 4703 · appteka 817 · … (11.113 únicos; corrida=(2026-12-29,11113,3))
wc -l taller-informes/mega-censo-2026-12-22/censo-completo.csv   # → 229 (228 datos)
grep -rn --include='*.kt' -E 'rss|RSS|Atom|newsFeed|NewsRepository|Gnews' \
  ~/projects/{ShinKu,AniZen,Kototoro,Yugen,Hyoukan,neiro,Yakuyomi}/app/src/main
# → solo Atomic*/atomics (0 sistemas de noticias)
gh issue list -R Harrys-HQ/ShinKu --state open   # → #139 News, #88 perfil, #127 calendario
gh issue list -R salmanbappi/AniZen --state open # → #153 News, #142 perfil, #156 calendario
gh issue list -R Kototoro-app/Kototoro --state open # → #1304 News Hub, #1197 perfil
gh issue list -R Project-DeepSync/Yugen --state open # → #80 News, #77 calendario
gh api repos/Animetailapp/Animetail/readme --jq .content | base64 -d
# → línea 12: News: Gnews (akiled.org) · línea 35: Multimedia Home Feed…
git -C ~/projects/Yugen remote -v   # → vacío (sin remote; baseline e3f608e)
git -C ~/projects/ShinKu log --oneline -1   # → 1866d8e
git -C ~/projects/AniZen log --oneline -1   # → 1fccdc5
git -C ~/projects/Kototoro log --oneline -1 # → 1e6857c
```

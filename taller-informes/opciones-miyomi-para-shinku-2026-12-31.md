# Opciones Miyomi ampliadas para ShinKu

**Corte:** 2026-12-31. **Estado:** análisis y borradores, no issues publicados. **Ámbito:** manga, cómic, manhua, manhwa e imágenes secuenciales. Se excluyen novelas ligeras, visuales y vídeo aunque una app admita esos formatos.

## 1. Método, evidencia y deduplicación

### Base local obligatoria

- `censo-repaso-miyomi-todo-acumulado-2026-12-31.md`: snapshot congelado del 29-dic, 191 aplicaciones; subconjunto recalculado/documentado de 120 con Manga/Comics/Webtoon; conflictos y dudas en §§2, 3 y tabla maestra. La etiqueta del catálogo no prueba compatibilidad funcional.
- `censo-miyomi-ampliado-2026-12-31.md`: tres exploraciones previas (Aidoku, Komga/Kavita, Suwayomi), borradores A/B/C y limitaciones de API 403 y canales sin confirmar.
- `ShinKu.md`: lector Android basado en Mihon/TachiyomiSY; estructura incluye `source-api`; ya anuncia extensiones Mihon, trackers, biblioteca online/offline y backups `.tachibk`. Documento estructural fechado 12-dic, no prueba exhaustiva del estado actual.
- Evidencia del catálogo por candidata: `miyomi-inventario-2026-12-29/INVENTARIO.md` y tabla filtrada del censo ampliado. Todas las versiones/fechas Miyomi que siguen son del snapshot; no se interpretan como release actual ni como stable.

### Consultas de issues (solo lectura)

Se consultó `gh issue list --repo Harrys-HQ/ShinKu --state all --limit 250` y búsquedas de los términos concretos de cada idea (Komga, Kavita, Suwayomi, Aidoku, YACReader, FMD2, JHenTai, HakuNeko, KOReader, Komelia, Tsumiru, descargas, CBZ y trackers). La lista cubrió los issues abiertos y cerrados recuperados; las búsquedas por texto son apoyo y no sustituyen leer el issue completo antes de publicar.

| Coincidencia del original | Decisión para este informe |
|---|---|
| Abiertos #148 Komga/Kavita, #149 Suwayomi y #150 Aidoku (abiertos 31-dic) | Ya existen: no duplicar. Komelia se plantea abajo solo como extensión del #148, con un cliente Android existente como referencia de interacción, no como otra integración de servidor. |
| Abierto #61 backup bidireccional Kototoro/Usagi; #53 preservación de repositorios de extensiones; #124 preview de sync | Ya existe cobertura de backups/sync. El borrador de intercambio de progreso YACReader queda condicionado a que #61 se resuelva y no propone otro backup general. |
| Cerrados #94/#24 OCR; #47 glosario; #49 consentimiento IA | Ya existen/revisados: descartar OCR, traducción contextual, glosarios o consentimiento de IA como sugerencias nuevas. |
| Cerrados #102/#54 trackers; #142 Hikka tracker planificado | Tracker genérico ya cubierto. No sugerir nuevo tracker ni duplicar búsqueda/binding/sync; los candidatos de esta lista no añaden trackers. |
| Cerrado #134 OPDS, `wontfix` | Descartado como conector OPDS genérico. No reabrir sin evidencia y argumento nuevo; ninguno de los borradores depende de reabrirlo. |
| Cerrado #131 LANraragi, `wontfix` | Descartado como fuente LANraragi integrada. No convertirlo en integración de archivo genérica por la puerta de atrás. |
| Cerrado #130 volúmenes por nombre/cubiertas | No proponer parsing de volúmenes ni cubiertas duplicadas. Cualquier mención de importación se limita a progreso, IDs estables y vista previa. |
| Cerrado #121 plugins JavaScript sandboxed para fuentes de novelas | No proponer runtime de plugins ni contenido de novelas. Fuentes Mihon solo aparecen como compatibilidad existente, no como idea nueva. |
| Cerrados #90 estadísticas; #23 marcado automático por tracker; #107 retries; #115 reserva de almacenamiento | Ya cubren métricas personales, sync de progreso y aspectos de descargas. Métricas de los pilotos aquí son observabilidad de la función propuesta, no otra función de estadísticas de usuario. |
| Abiertos #144–#147 (OCR/traducción, modelos IA, logros) | No relacionados con estas propuestas; no reabrir ni duplicar. |

**Clasificación:** “nueva” = no se halló issue por el alcance consultado; “extensión” = depende de una capacidad/issues existente pero acota un hueco distinto; “descartada” = choque con `wontfix`, issue vigente o falta de base. Ninguna sugerencia se considera aprobada para apertura. El issue #61 es abierto y tiene `needs info`; comprobar su estado y alcance de nuevo antes de basar trabajo en él.

### Contraste GitHub puntual

`gh repo view OWNER/REPO --json nameWithOwner,description,pushedAt,licenseInfo` y `gh release list -R OWNER/REPO -L 3`; datos observados el 31-dic-2026. `Latest` es la marca que devuelve GitHub para esa fila. Un release listado no demuestra que la versión de Miyomi coincida.

| App (dato de Miyomi) | GitHub público (push; licencia; descripción) | Tres releases recientes; canal observado |
|---|---|---|
| YACReader — Manga; Windows/Mac/Linux/iOS/Android; versión no indicada; fecha 2026-10-09 | `YACReader/yacreader`; push 2026-12-27; GPL-3.0; “This repo contains the code of YACReader's desktop version.” | 10.6.0 `Latest` (2026-12-16), 10.5.1, 10.5.0. Stable/prerelease no visible como campo en el listado; Latest sí confirmado. |
| Komelia — Manga; Android/macOS/Windows; 0.20.0; fecha vacía | `Snd-R/Komelia`; push 2026-12-09; Apache-2.0; “Komga media client”. | 0.20.0 `Latest` (2026-09-27), 0.19.0, 0.18.6. Latest confirmado; prerelease desconocido en listado. |
| FMD2 — Manga/Comics/Webtoon; Windows; 2.0.34.5; 2025-03-17 | `dazedcat19/FMD2`; push 2026-12-31; GPL-2.0; descripción vacía | 2.0.35.0 `Latest` (2026-12-26), 2.0.34.5, 2.0.34.1. Latest confirmado; Miyomi queda una versión atrás. |
| HakuNeko — Manga/Anime; Windows/Linux/macOS; 6.1.7; fecha vacía | `manga-download/hakuneko`; push 2026-12-16; Unlicense; “Manga & Anime Downloader for Linux, Windows & MacOS” | `nightly-20200705.1` marcado Pre-release (2020-07-05), `v6.1.7` Latest (2020-01-18). Canal listado confirmado, pero releases muy antiguos pese al push reciente; no equiparar push con mantenimiento de release. |
| Tsumiru — Manga; Android/macOS/Linux/Windows/Web/iOS; 1.4.0; fecha vacía | `Suwayomi/Suwayomi-Tsumiru` está en la tabla local; no se hizo contraste individual suficiente de GitHub/release en esta pasada. | Desconocido. Evidencia insuficiente para shortlist ejecutable; queda como candidata de reserva, no borrador publicable. |
| KOReader — Manga/Light Novel; Android/Linux; v2026.07.1; 2026-08-01 | `koreader/koreader`; push 2026-12-31; AGPL-3.0; lector de ebooks multi-formato/plataforma | OTA (Pre-release) 2026-09-29; 2026.07.1 `Latest` 2026-08-01; 2026.07. Latest confirmado y OTA prerelease confirmado. Solo se evalúa páginas secuenciales de manga en archivos locales; no se recomienda modo EPUB. |

## 2. Patrones de integración, por valor/riesgo

| Orden | Patrón | Problema que puede resolver en ShinKu hoy | Guardarraíles de alcance | Esfuerzo / riesgo |
|---:|---|---|---|---|
| 1 | Lectura local e importación de progreso | El lector tiene biblioteca offline, pero una colección ya seguida en otro lector puede requerir rehacer el punto de lectura. | Admitir solo series de páginas/imágenes; vista previa, IDs y capítulos; ignorar o reportar ebooks textuales, novela ligera/visual y vídeo. No reemplazar backup general #61. | Bajo-medio / bajo si solo analiza fixtures; medio si escribe datos. |
| 2 | Interoperabilidad con cliente/biblioteca de cómics | Usuarios con bibliotecas locales o clientes de escritorio pueden querer conservar progreso al pasar al teléfono. | No introducir OPDS genérico (#134 `wontfix`); protocolo/API concreta debe documentarse antes. Sin escrituras remotas en piloto. | Medio / medio por APIs/versiones y credenciales. |
| 3 | Cola de descarga de manga y transferencia local | Flujo de descargas en desktop no siempre resulta reproducible en móvil. | No crear motor de fuentes/plugins ni saltarse políticas de sitios; probar solo fixtures/autorización del usuario; ninguna novela o audiovisual. FMD2 no aporta prueba suficiente de API exportable. | Medio-alto / alto por fuente, términos, red y mantenimiento. |
| 4 | Extensión del conector Komga/Kavita | #148 propone explorar conector; cliente existente puede revelar operaciones/prioridades de lectura que conviene cubrir. | Ser extensión de #148, no issue paralelo; separar tracking de navegación/lectura; consultas read-only y credenciales fuera de logs. | Medio / medio-alto. |
| 5 | Exportación portable acotada de estado lector | Mover punto de lectura/lista entre clientes sin adoptar el formato entero de una app. | No prometer compatibilidad sin formato verificable; export de usuario con preview, sin importar automáticamente. No duplicar backup completo ni metadatos IA. | Bajo para estudio/documentación; medio para parser. |

## 3. Shortlist y borradores en inglés listos para triage

La shortlist contiene cinco propuestas publicables tras revisión y una extensión condicionada (#148). No son issues abiertos. Se conserva el formato habitual `feat(area): ...`; cada cuerpo queda en inglés por el idioma de trabajo del repositorio. Los valores de métricas son objetivos de piloto, no resultados observados.

### 3.1 YACReader — export/import de progreso de lectura (extensión condicionada a #61)

**Evidencia Miyomi:** Manga; Windows, Mac, Linux, iOS, Android; versión no indicada; snapshot fecha 2026-10-09; canal desconocido. **GitHub:** `YACReader/yacreader`, push 2026-12-27, GPL-3.0, repositorio desktop; `10.6.0 Latest` 2026-12-16 y dos releases anteriores, prerelease no indicado. **Decisión:** extensión documental/interop; issue search no halló coincidencia YACReader, pero #61 ya cubre backups de otros clientes.

**Draft (English):**

```markdown
Title: feat(interop): evaluate a YACReader reading-progress exchange for manga

### Why
The Miyomi snapshot lists YACReader as a manga reader on desktop and mobile platforms. ShinKu already has backup and sync work in flight (#61 and #124), so this proposal is limited to a feasibility study for reading position and stable manga/chapter identifiers. It must not become a second general-purpose backup format.

### Proposed steps
1. Recheck #61 and the current project memory; stop if its accepted scope already includes YACReader.
2. Find a documented, user-exportable YACReader format and record its version and license.
3. Build sanitized fixtures with manga-only entries; do not copy YACReader code or assets.
4. Document field mapping, unsupported fields, duplicate handling, and a preview-only import design.
5. Implement nothing unless the format is documented and the project maintainers approve a narrow follow-up.

### Risks and safeguards
- The desktop repository is GPL-3.0. Do not copy or link its code into ShinKu without a separate license review; documentation and independently produced fixtures only.
- Format or field semantics may be undocumented or change without notice. Unknown fields must be shown, never silently discarded.
- Progress is personal data. Keep fixtures synthetic and never include titles, paths, or account data in telemetry.
- Exclude novels, visual novels, video, and non-page-based records.

### Pilot and success measures
Phase 0: format and license review. Phase 1: synthetic fixture parser in a throwaway branch, preview only. Phase 2: opt-in test with at least five users only if phase 1 is clean.
Targets: 100% of supported fixture fields round-trip; zero writes before explicit confirmation; 100% of unsupported fields shown in preview; at least 4/5 average usefulness rating from five pilot users.

### Acceptance criteria
- Current #61 scope is checked and this work is demonstrably non-duplicative.
- A cited public format and version exist, or the study closes as not feasible.
- Manga-only fixtures cover duplicate IDs, missing chapters, and unknown fields.
- Preview clearly reports every proposed change and supports cancel with no mutation.
- No third-party source code, assets, account data, or non-manga content is included.

### Rollback and post-deployment review
Keep the feature behind an opt-in flag. Rollback disables the importer and removes only its temporary mapping data; source backups remain untouched. Review aggregate parse/error counts and pilot feedback at 7 and 30 days, with no title or path collection.

### Lessons to record
Record field compatibility, ambiguity rates, data-loss cases, and whether a standalone exchange is worth maintaining.

### Ready for triage
- [ ] #61 and #124 rechecked for overlap
- [ ] Format, version, and license evidence linked
- [ ] Sanitized manga-only fixtures attached or described
- [ ] No code/assets copied from YACReader
- [ ] Maintainer confirms scope before implementation
```

### 3.2 Komelia — extensión de #148 para flujos de lectura en cliente

**Evidencia Miyomi:** Manga; Android/macOS/Windows; 0.20.0; fecha vacía; canal no confirmado por Miyomi. **GitHub:** `Snd-R/Komelia`, push 2026-12-09, Apache-2.0, “Komga media client”; 0.20.0 `Latest` 2026-09-27 y anteriores. **Decisión:** extensión explícita de #148, no candidatura independiente de servidor; no procede si #148 ya incluye cliente/lectura.

**Draft (English):**

```markdown
Title: feat(library): extend #148 discovery to Komelia-style manga reading flows

### Why
Issue #148 already evaluates a read-only Komga/Kavita library connector. Miyomi also lists Komelia, an Android/macOS/Windows Komga client. This is a bounded discovery addendum: verify whether the #148 scope covers the manga reading flows users need, rather than opening another server connector proposal.

### Proposed steps
1. Read the current #148 body and project memory; close this addendum as duplicate if reading flows are already covered.
2. Compare documented Komga API capabilities with public Komelia user-facing flows, using documentation only.
3. Add a manga-only acceptance matrix to #148: browse, open a chapter, page order, resume position, offline/error behavior.
4. Use synthetic fixtures and a disposable server; make no remote writes in the pilot.

### Risks and safeguards
- Komelia is Apache-2.0, but no code or assets are needed or permitted in this discovery task.
- Server APIs and client workflows may differ by version; document versions and avoid claiming compatibility from the catalog entry.
- Credentials must be masked and excluded from logs. Prefer local test networks and read-only access.
- Filter out ebooks, prose novels, video, and other non-sequential content even if the server supports them.

### Pilot and success measures
Phase 0: compare #148 scope and docs. Phase 1: synthetic fixture matrix. Phase 2: opt-in LAN staging with five manga-only testers if a real connector is separately accepted.
Targets: all required manga flows represented in the matrix; at least 99% successful page/list loads over 100 fixture requests; zero write requests; p95 first-page display under 2 seconds on the test LAN; average usefulness at least 4/5 from five testers.

### Acceptance criteria
- The work is attached to #148 and does not create a parallel connector.
- Every claim links to a versioned public API or user-flow source.
- Test cases cover manga, manhwa vertical pages, comics, auth rejection, offline state, and empty library.
- Logs and screenshots contain no credentials, personal titles, or server addresses.
- If #148 already covers the matrix, this addendum is closed as duplicate.

### Rollback and post-deployment review
The discovery phase has no runtime change. If a later implementation fails, disable its feature flag and revoke the test credential; leave the remote library and local ShinKu library unchanged. Review load/error aggregates and tester feedback after 7 and 30 days.

### Lessons to record
Record API gaps, pagination behavior, page ordering, resume-position mapping, and whether Komelia exposes any workflow not already represented in #148.

### Ready for triage
- [ ] #148 body and status rechecked
- [ ] Public API/client references and versions linked
- [ ] Manga-only scenario matrix attached
- [ ] No copied Komelia code/assets
- [ ] Close as duplicate if #148 already contains this scope
```

### 3.3 FMD2 — estudio de intercambio de cola de descargas (solo documentación)

**Evidencia Miyomi:** Manga/Comics/Webtoon; Windows; 2.0.34.5; 2025-03-17; canal sin confirmar. **GitHub:** `dazedcat19/FMD2`, push 2026-12-31, GPL-2.0, descripción vacía; 2.0.35.0 `Latest` 2026-12-26, luego 2.0.34.5 y 2.0.34.1. **Decisión:** nueva exploración documental muy condicionada; no se afirma API o export de cola existente.

**Draft (English):**

```markdown
Title: docs(downloads): assess a manga-only queue handoff from FMD2

### Why
The Miyomi snapshot lists Free Manga Downloader 2 for manga, comics, and webtoons on Windows. Its GitHub repository has a recent 2.0.35.0 Latest release, while the catalog snapshot reports 2.0.34.5. ShinKu has download safeguards already (#107 and #115); this proposal asks only whether a documented, user-controlled queue export could reduce repetitive setup.

### Proposed steps
1. Check #107, #115, #121, source policy, and project memory for overlap.
2. Search public documentation for a stable queue export/import contract; do not infer one from UI behavior.
3. If documented, describe a format-neutral mapping using synthetic manga-only fixtures.
4. If no supported contract exists, publish the negative finding and stop without code.

### Risks and safeguards
- FMD2 is GPL-2.0. No source, adapter, scraper, or asset may be copied into ShinKu without a separate compatibility review.
- A queue handoff must not add a source/plugin runtime, bypass site rules, or automate access to third-party content.
- Import must be preview-only and respect existing download/storage limits.
- Reject prose, visual novels, and video entries; accept only sequential manga/comics/webtoon pages.

### Pilot and success measures
Phase 0: public-format/license review. Phase 1: synthetic fixture mapping. No network or real-content pilot unless maintainers approve a separate design.
Targets: 100% of documented queue fields mapped or explicitly marked unsupported; zero network requests in the study; zero writes before confirmation; five reviewer assessments with at least 4/5 clarity.

### Acceptance criteria
- The output cites a public, versioned queue contract or states that none was found.
- No runtime source integration, downloader, or code reuse is proposed.
- Fixtures include malformed, duplicate, and out-of-scope entries.
- Existing retry and storage safeguards remain authoritative.
- If no stable contract exists, the issue is closed with a documented no-go.

### Rollback and post-deployment review
The documentation study has no runtime footprint. If a later opt-in importer is approved, keep it feature-flagged; rollback disables it and discards only uncommitted preview state. Review errors and user feedback after 7 and 30 days.

### Lessons to record
Record contract stability, mapping loss, license boundaries, and whether queue exchange solves a demonstrated user problem.

### Ready for triage
- [ ] #107, #115, and #121 checked for overlap
- [ ] Public contract and version linked, or explicit no-contract finding included
- [ ] GPL-2.0 boundary reviewed
- [ ] Manga-only fixtures described
- [ ] No scraping, plugin runtime, or downloaded content included
```

### 3.4 HakuNeko — reanudación de lectura de archivos descargados

**Evidencia Miyomi:** Manga/Anime; Windows/Linux/macOS; v6.1.7; fecha vacía; canal no confirmado. **GitHub:** `manga-download/hakuneko`, push 2026-12-16, Unlicense; `v6.1.7 Latest` de 2020-01-18 y `nightly-20200705.1` Pre-release. **Decisión:** nueva solo como intercambio de estado de lectura sobre archivos locales; la brecha temporal de releases reduce prioridad.

**Draft (English):**

```markdown
Title: feat(interop): resume manga from user-selected HakuNeko local archives

### Why
Miyomi lists HakuNeko as a desktop manga downloader. The public repository was pushed in December 2026, but its latest listed release is from January 2020, so release freshness is uncertain. A narrow local-file workflow could help users continue reading manga they already own without making ShinKu a downloader or remote source client.

### Proposed steps
1. Verify current project policy and inspect local archive import behavior before implementation.
2. Use user-selected CBZ/CBR/image folders only; do not connect to HakuNeko or fetch content.
3. Prototype a preview that maps archive filename, page count, and local resume position to a ShinKu local entry.
4. Test malformed archives, duplicate names, and cancellation using synthetic page images.

### Risks and safeguards
- HakuNeko is Unlicense; this proposal uses no HakuNeko code or assets. Archive handling must follow ShinKu's own dependencies and security review.
- Archives are untrusted input. Enforce size, entry-count, and decompression limits; reject traversal paths and malformed images.
- Do not parse or transmit account credentials, source URLs, or download history.
- Only page-image comics/manga/manhwa are in scope; reject video and text-only/visual-novel material.

### Pilot and success measures
Phase 0: confirm local archive APIs and limits. Phase 1: synthetic CBZ/CBR fixtures. Phase 2: opt-in local beta with five users and user-selected files.
Targets: 99% successful opens for valid fixtures; zero path traversal or unbounded decompression cases; p95 first page under 1.5 seconds for the defined fixture set; 100% cancellation leaves library unchanged; average usefulness at least 4/5 from five testers.

### Acceptance criteria
- No remote HakuNeko integration or downloading is introduced.
- Preview shows the exact local files and proposed resume mapping before writing.
- Invalid, oversized, and out-of-scope entries fail with actionable messages.
- Tests cover right-to-left manga, vertical webtoon, and western comic page order.
- User files remain local and are never added to telemetry.

### Rollback and post-deployment review
Gate the importer behind an opt-in flag. Rollback disables the flag and removes only importer-created mappings; never delete or rewrite source archives. Review crashes, validation failures, and opt-in feedback after 7 and 30 days.

### Lessons to record
Record archive compatibility, resource-limit behavior, page-order expectations, and the distinction between a local reader and a downloader.

### Ready for triage
- [ ] Current local archive capabilities checked in ShinKu
- [ ] HakuNeko release-age uncertainty stated
- [ ] Synthetic fixtures and resource limits specified
- [ ] No remote access, downloader, or third-party code reuse
- [ ] Manga/comic-only behavior confirmed
```

### 3.5 KOReader — compatibilidad de lectura de archivos de páginas secuenciales

**Evidencia Miyomi:** Manga/Light Novel; Android/Linux; v2026.07.1; 2026-08-01; canal Miyomi sin confirmar. **GitHub:** `koreader/koreader`, push 2026-12-31, AGPL-3.0; el repo se describe como lector multi-formato/plataforma; 2026.07.1 `Latest` y OTA `Pre-release`. **Decisión:** candidata solo para matriz de interoperabilidad de formatos de imagen/archivo local; no se recomienda EPUB ni código AGPL integrado.

**Draft (English):**

```markdown
Title: docs(interop): define manga page-archive compatibility using KOReader fixtures

### Why
The Miyomi snapshot lists KOReader for manga as well as light novels. ShinKu should evaluate only sequential page-image manga/comics. A format matrix can clarify local archive behavior without importing KOReader's reader, EPUB features, or code.

### Proposed steps
1. Check current local-file and archive support in ShinKu and review #130 for overlap.
2. Document public format expectations for CBZ/CBR and image directories using independently created fixtures.
3. Compare page ordering, nested folders, image formats, and resume-position behavior.
4. File a separate implementation proposal only for a demonstrated gap; otherwise retain the matrix as documentation.

### Risks and safeguards
- KOReader is AGPL-3.0. Do not copy code, assets, or implementation snippets; any future code dependency requires legal review.
- Do not expand into EPUB, prose, visual novels, or general ebook mode; #117 already covers a rejected EPUB direction.
- Treat archive and image inputs as untrusted; impose bounded entry, decompression, and image dimensions.
- Avoid claiming KOReader compatibility from a Miyomi label; cite exact public format documentation.

### Pilot and success measures
Phase 0: documentation and license review. Phase 1: synthetic fixture matrix on supported Android devices. No third-party runtime dependency.
Targets: 100% of the documented fixture matrix has an explicit supported/unsupported result; zero crashes over 100 fixture opens; p95 first page under 1.5 seconds on the reference device; zero unbounded memory growth.

### Acceptance criteria
- Scope is limited to sequential manga/comic images and local archives.
- #130 overlap is resolved; no duplicate volume filename parsing or cover feature is added.
- Fixtures cover CBR/CBZ where supported, nested folders, corrupt entries, and mixed page dimensions.
- Results distinguish ShinKu behavior from KOReader behavior and cite documentation.
- No AGPL code or asset is copied or linked.

### Rollback and post-deployment review
The documentation phase changes no runtime. If a later parser change is approved, keep it isolated behind existing local-import pathways; rollback restores the prior parser and leaves user files untouched. Review crash and memory metrics after 7 and 30 days.

### Lessons to record
Record supported formats, parser limits, page-order differences, and any license boundary that blocks future implementation.

### Ready for triage
- [ ] #130 and #117 checked for overlap
- [ ] Exact format documentation cited
- [ ] AGPL-3.0 boundary reviewed
- [ ] Synthetic manga-only fixture matrix attached
- [ ] No EPUB/novel feature or third-party code reuse
```

### 3.6 JHenTai — evaluación de transferencia de punto de lectura local

**Evidencia Miyomi:** Manga; Android/iOS/Windows/Linux; v8.0.14+328; 2026-09-09; canal no confirmado por Miyomi. **GitHub:** `jiangtian616/JHenTai`, push 2026-12-26, Apache-2.0; descripción “A cross-platform manga app made for e-hentai & exhentai by Flutter”; v8.0.18+348 `Latest` 2026-12-26, dos builds más recientes listadas; Latest confirmado. **Decisión:** extensión condicionada a #61/#124 y al formato público; evaluar solo lectura de posición local, sin servicio/trackers/sitios.

**Draft (English):**

```markdown
Title: docs(interop): assess a JHenTai manga resume-position exchange

### Why
The Miyomi snapshot lists JHenTai as a cross-platform manga app. ShinKu already has backup/sync proposals (#61 and #124), so this is only a small compatibility study for a user-exported resume position, not another account tracker or full backup destination.

### Proposed steps
1. Recheck #61 and #124; stop if either already covers JHenTai or a generic resume-only exchange.
2. Verify whether JHenTai documents a user-exportable, versioned reading-position format.
3. If one exists, create synthetic manga fixtures and map only stable title/chapter/page identifiers.
4. Publish a mapping and loss report; do not implement an importer without maintainer approval.

### Risks and safeguards
- Apache-2.0 is reported by GitHub, but no code or assets are needed for this study.
- The app description targets specific sites; this proposal does not integrate those sites, credentials, trackers, or content endpoints.
- A resume position may be ambiguous across editions or chapter numbering. Never overwrite a local position silently.
- Exclude novels, visual novels, and video entries.

### Pilot and success measures
Phase 0: contract/license review. Phase 1: fixture-only mapping and preview design. Phase 2: opt-in user testing only if a documented export format is found and overlap is cleared.
Targets: 100% of supported fields mapped; all ambiguous mappings surfaced; zero writes without confirmation; at least 4/5 clarity rating from five reviewers.

### Acceptance criteria
- #61/#124 overlap is documented and resolved before implementation.
- A public, versioned export contract is cited, or the result is an explicit no-go.
- Manga fixtures cover changed chapter numbering, duplicate titles, missing page index, and RTL/vertical page modes.
- No tracker or third-party-site client is added.
- Import preview supports cancellation with no changes.

### Rollback and post-deployment review
The study has no runtime change. Any later importer must be opt-in and reversible; rollback drops its temporary mapping state and preserves the original backup and ShinKu progress. Review aggregate mapping errors and user feedback at 7 and 30 days without collecting titles or account data.

### Lessons to record
Record identifier stability, edition ambiguity, format availability, and whether resume-only exchange adds value beyond #61.

### Ready for triage
- [ ] #61 and #124 checked for duplicate scope
- [ ] Public export contract and version linked, or no-go stated
- [ ] Manga-only synthetic cases defined
- [ ] No trackers, credentials, or site integration proposed
- [ ] Explicit confirmation and cancel behavior specified
```

## 4. Descartes y no-go del subconjunto manga

El grupo de 120 no tiene una licencia verificada individualmente en el inventario; el `NOASSERTION` del repo Miyomi no se atribuye a cada app. Por eso la licencia GitHub es señal del repositorio, no permiso automático para copiar código. Este informe descarta o difiere por los siguientes grupos; no afirma que cada app tenga el mismo problema.

| Grupo / ejemplos del filtro | Cantidad orientativa | Motivo y decisión |
|---|---:|---|
| Issues ya existentes: Aidoku, Komga, Kavita, Suwayomi | 4 nombres (3 temas) | Ya en #148–#150; no duplicar. Solo extensión con límite explícito (Komelia/#148, progreso/#61) y verificación posterior. |
| OPDS/LANraragi | 2 nombres (Komga puede también ofrecer OPDS) | #134 y #131 `wontfix`; no reabrir sin evidencia nueva. |
| OCR/IA/glosario/traducción | Grupo funcional, no conteo app | #24/#94/#47/#49 y #144–#147; ya está cubierto. Excluir cualquier app sugerida solo por OCR. |
| Tracker/sync de progreso genérico | Grupo funcional | #54/#102/#142 y #23; no añadir otro tracker. Las propuestas de intercambio local quedan en pausa si #61/#124 ya lo resuelven. |
| Plugins/descargadores como fuente nueva | FMD2, HakuNeko y otros clientes | #121 rechazó runtime de plugins; #107/#115 cubren reintento/almacenamiento. No proponer scraping, JS sandbox, ni descarga automatizada. Solo documentar formatos locales y parar si no hay contrato. |
| Formatos de novela/ebook | KOReader, Boundless Reader, AniDash, etc. (solo la faceta no-manga) | Fuera de alcance; KOReader se limita a archivos secuenciales de manga y no EPUB. No importar novelas ligeras/visuales. |
| Sin repo/canal claro o ficha sin versión | Ascent Browser, CDisplayEx, Madomi, Moe Browser, entre otros del inventario | Evidencia insuficiente para integración; plataformas o repositorios ausentes dificultan evaluación. Requieren enlace/repo y contrato verificables antes de sugerir. |
| Releases viejos o actividad engañosa | HakuNeko (release latest 2020 pese a push 2026), Houdoku (censo dormido), FMD2 (snapshot atrasado) | Diferir integración de red; push reciente no prueba release mantenido. HakuNeko solo entra como archivo local; Houdoku no se incluye. |
| Plataformas sin relación directa con cliente Android | Apps solo desktop/iOS como componente de código | No portar ni depender de sus apps. Solo estudio de formato si hay contrato público y valor de migración concreto. |
| Licencia incompatible o incierta | KOReader AGPL-3.0; catálogo con licencia no verificada; repos sin SPDX | Bloqueante para código/derivados. Documentación, fixtures propios o interoperabilidad de protocolo solo tras confirmación legal/técnica; no copiar assets/código. |
| Funciones locales ya rechazadas | Features de #130, #117, #134 y otros `wontfix` | No reformular el mismo alcance como una candidata Miyomi distinta. Si una propuesta depende materialmente de reabrir un rechazo, debe declararse como reapertura argumentada con evidencia concreta; no hay tal reapertura en esta shortlist. |

**Conteo de triage:** 6 borradores preparados, de los cuales 4 son exploraciones nuevas/condicionadas (FMD2, HakuNeko, KOReader, JHenTai) y 2 extensiones explícitas (YACReader respecto a #61; Komelia respecto a #148). Tsumiru queda en reserva por contraste incompleto. Esta clasificación no equivale a recomendación de implementación: cualquier formato desconocido, overlap descubierto o bloqueo de licencia convierte la candidata en no-go.

## 5. Orden recomendado y dependencias

1. **YACReader (documentación/interop)** — barato si #61 deja espacio: comprobar formato; terminar con no-go si no hay export público. Dependencia: estado y alcance de #61.
2. **KOReader (matriz local)** — documentación/fixtures propios; mantener fuera EPUB. Dependencia: revisar #130 y capacidades locales actuales.
3. **HakuNeko (archivo local)** — piloto local sin red; el canal release antiguo impide priorizar cualquier conector online. Dependencia: confirmar import/archive API y límites existentes.
4. **JHenTai (resume exchange)** — solo tras #61/#124 y contrato público; no repetir backup ni tracker. Dependencia: resolver duplicación primero.
5. **FMD2 (cola)** — última prioridad y solo estudio documental; si no existe contrato público, cerrar como no viable. Dependencia: #107/#115/#121 y política de fuentes.
6. **Komelia/#148** — no crear issue separado; añadir escenarios únicamente si #148 está abierto/aceptado y no contempla lectura/resume. Dependencia completa de #148.

## 6. Incógnitas y limitaciones

- Miyomi `/api/apps` respondió HTTP 403 en el sondeo anterior. No hubo refresh de las 120 apps; el snapshot sigue fechado 29-dic.
- El listado de releases `-L3` no siempre expone `isPrerelease` de forma exhaustiva ni tags fuera de los tres recientes. La etiqueta `Latest` queda citada; canal stable/prerelease se deja desconocido cuando no se ve.
- YACReader, Komelia, FMD2, HakuNeko y KOReader se contrastaron puntualmente desde GitHub; Tsumiru no. Ninguna de esas consultas prueba API pública de import/export ni compatibilidad con ShinKu.
- No se inspeccionó exhaustivamente código, plantillas vigentes, `PROJECT_MEMORY.md`, roadmap ni builds del repo original. Antes de issue, Jarvis debe revalidar estado actual, plantilla, overlap y evidencia con el repo original.
- `ShinKu.md` documenta estructura al 12-dic y no sustituye inspección actual; por eso cada propuesta exige revisar estado real antes de triage.
- El ámbito “solo manga” se aplica a uso y fixtures, no significa que el upstream sea manga exclusivo. Interfaces multi-contenido deben filtrar categorías y no importar registros fuera de alcance.
- No se descargaron apps ni assets. GitHub y la web se usaron solo para lectura; los borradores son texto original.
- No se abrieron issues, no se hizo commit/push y no se contactó Codeberg.

## Fuentes locales y consultas

- `taller-informes/censo-repaso-miyomi-todo-acumulado-2026-12-31.md`
- `taller-informes/censo-miyomi-ampliado-2026-12-31.md`
- `taller-informes/ShinKu.md`
- `taller-informes/miyomi-inventario-2026-12-29/INVENTARIO.md`
- Issues GitHub de `Harrys-HQ/ShinKu`, consulta `gh issue list`/`gh issue search`, solo lectura.
- Repositorios citados en §1, consulta `gh repo view`/`gh release list`, solo lectura.

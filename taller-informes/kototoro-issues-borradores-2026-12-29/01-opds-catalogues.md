# Borrador de issue — Propuesta nº 1 (para Kototoro-app/Kototoro)

**Título exacto:**
`[Feature] OPDS public catalogues as a source: browse, then download into your local library (manga & novel)`

**Etiqueta sugerida** (si el autor no puede etiquetar): `enhancement`
**Estado:** borrador para aprobación del dueño. No publicado.

---

## Describe your suggested feature

Kototoro is a manga, novel **and** video reader, but it cannot browse an **OPDS catalogue**: the open feed standard that public-domain collections and many self-hosted book servers expose. I propose OPDS public catalogues as a first-party source type: add a catalogue URL, browse natively, and download entries (EPUB/CBZ/PDF acquisitions) into the existing local library, where they behave as ordinary local manga/novels — offline, favouritable, with zero OPDS dependency afterwards.

This is deliberately **not** a Komga/Kavita/Suwayomi client (that is #1198's scope: server-specific REST APIs, reading state, collections). OPDS is the protocol-level catalogue; #1198 itself lists a generic OPDS client as the alternative it sets aside. This issue proposes that alternative as its own scoped item, for public catalogues mainly. If maintainers prefer a single track, folding this into #1198 as a comment is fine — I am not asking for both blindly.

### What exists today (measured on 1e6857c, accessed 2026-12-29)

- No OPDS support: searching `opds` over `app/src`, `core-*/src`, `desktop-app/src`, `iosApp`, `reader-*/src` returns **0 files**.
- The receiving surfaces exist and are shared: local import (`app/src/main/kotlin/org/skepsun/kototoro/local/data/LocalMangaRepository.kt:183` — `LocalContentParser(uri).getContent(...)`), user-defined JSON sources (`…/core/jsonsource/JsonSourceManager.kt:42`), and the novel engine (`…/core/lnreader/LNReaderEngine.kt:27`). A downloaded OPDS entry becomes a normal local item through these paths; no new reader is proposed.
- Kototoro already integrates self-hosted server plumbing outside the extension system (WebDAV client in `core-net`, §4 of the companion proposal), so first-party catalogue fetching fits the existing shape.

### Proposal

1. **Catalogue config**: OPDS root URL + optional HTTP Basic auth, stored like other server credentials (encrypted store; see the companion encrypted-payload proposal), excluded from backups/exports and redacted in logs. Setup validates OPDS markers on the root feed; a wrong URL fails with the reason and adds nothing.
2. **Browsing**: acquisition feeds → navigation/catalog groups → entries; metadata mapped onto the existing content model (title, authors, summary, cover, language); lazy pagination; a pure parser (XML subset: title/link/date/summary/image/acquisition links) with hard size caps and fixture tests.
3. **Download into library**: acquisition links (EPUB/CBZ/PDF) fetched through the existing downloader/importer as local manga/novel entries. Afterwards fully offline.
4. **Safety gates**: size caps before import; private/loopback acquisition URLs refused (SSRF); cross-host redirect refusal for acquisition downloads.
5. **Offline honesty**: browsing needs the server (age-labelled cached snapshot when unreachable, never a silent empty list); downloads are local.

### Out of scope

- Komga/Kavita/Suwayomi native APIs (#1198). Video OPDS acquisition is not proposed in v1 (manga & novel only, as titled). No in-app OPDS renderer; no sync of reading state back to the catalogue.

### Acceptance criteria

- [ ] Adding a valid OPDS root URL lists groups/entries with covers; an invalid URL errors with a stated reason and persists nothing.
- [ ] Downloading an EPUB/CBZ acquisition yields a normal local entry readable offline; progress/history/backups treat it like any local item.
- [ ] Parser fixtures (including oversized and malformed feeds) respect the size caps; SSRF/redirect fixtures are refused.
- [ ] Credentials never appear in backups, exports or logs (fixture-checked).

### Verification

- `./gradlew :app:compileDebugKotlin`
- `./gradlew :app:testDebugUnitTest --tests "*Opds*" --no-daemon` (new parser/source tests)

### Duplicate check (2026-12-29)

`gh issue list -R Kototoro-app/Kototoro --state all --search "OPDS" --limit 10` → #1198 OPEN (self-hosted servers; distinct scope, declared above) and #206 CLOSED (blueprint). No dedicated OPDS issue exists.

### Known limits

Static code read only (no device run in this environment). OPDS dialects vary (OPDS 1.x vs 2.0); v1 targets the 1.x acquisition-feed subset stated above.

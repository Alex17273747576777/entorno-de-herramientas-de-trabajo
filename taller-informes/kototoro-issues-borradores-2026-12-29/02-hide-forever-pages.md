# Borrador de issue — Propuesta nº 2 (para Kototoro-app/Kototoro)

**Título exacto:**
`[Feature] Hide forever in the manga reader: rub a page to hide it permanently (manageable, reversible)`

**Etiqueta sugerida:** `enhancement`
**Estado:** borrador para aprobación del dueño. No publicado.

---

## Describe your suggested feature

Some manga pages you never want to see again: a credits page with a spoiler, a mis-scanned duplicate, an author's note that ruins the chapter. I propose **Hide forever** in Kototoro's manga reader: rub (or long-press) a page to hide it permanently, across sessions, with a management screen so hidden pages are always findable and reversible. Kototoro has a real paged/webtoon manga reader and durable per-chapter state, so this is a reader-native feature here — not a transplanted one.

### What exists today (measured on 1e6857c, accessed 2026-12-29)

- No hide-forever mechanism: searching `hideForever|hidden_pages|HiddenPage` over the Kotlin sources returns **0 files**.
- Durable per-chapter records exist to extend, not reinvent: chapters are keyed by `(manga_id, chapter_id)` in `core-db/src/commonMain/kotlin/org/skepsun/kototoro/core/db/entity/ChapterEntity.kt:20`, and per-chapter user state already persists on the history row (`…/history/data/HistoryEntity.kt:37`, `furthest_chapter_id`; additive migration precedent in `Migration87To88.kt:15`).
- Chapter-scoped actions already live on the details/reader surfaces (mark read/unread, delete local download), so a per-page curation action has a natural home.

### Proposal

1. **Gesture + confirmation**: rub/long-press a page in paged and webtoon modes → confirm sheet with thumbnail and Undo. Confirming stores the record and advances past the page; the page never flashes again that session.
2. **Storage**: additive table `hidden_pages(manga_id, chapter_id, page_key, created_at)`; `page_key` = stable page URL (online) or archive-relative path (local), following the same identity rules history/sync already use. Included in backups; sync follows the same deletion semantics as other curation (tombstones, no resurrection).
3. **Rendering**: page lists filter hidden pages at build time; positions/progress compute on the *visible* list, and the UI labels chapters with hides («2 pages hidden») — never silent.
4. **Management**: Settings → Reader → Hidden pages lists records grouped by manga with thumbnails; per-record Unhide and clear-all.

### Out of scope

- Novel reader and video player (a page is a manga concept; stated boundary). No cloud/server component.

### Acceptance criteria

- [ ] Hiding a page persists across restarts and devices via backup/sync; unhiding restores it in place.
- [ ] Progress/percent and page counts reflect the visible list and say so in UI when hides exist.
- [ ] Hidden-pages management lists every record incl. for uninstalled sources; clear-all is undoable or confirmed.
- [ ] Migration is additive (existing installs upgrade without data loss), with a migration test.

### Verification

- `./gradlew :app:compileDebugKotlin`
- `./gradlew :app:testDebugUnitTest --tests "*HiddenPage*" --no-daemon` (new tests)
- `./gradlew :core-db:jvmTest` (shared migration check, per project docs)

### Duplicate check (2026-12-29)

`gh issue list -R Kototoro-app/Kototoro --state all --search "hide forever" --limit 10` → **0 results**. No duplicate.

### Known limits

Page identity for sources that rotate URLs may need the same stability treatment history already applies; stated as an implementation check, not assumed solved.

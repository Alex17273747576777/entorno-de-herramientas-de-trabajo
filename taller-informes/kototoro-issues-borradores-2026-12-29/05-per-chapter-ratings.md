# Borrador de issue — Propuesta nº 5 (para Kototoro-app/Kototoro)

**Título exacto:**
`[Feature] Per-chapter personal ratings (local 0-5 stars, backed up, not published to community)`

**Etiqueta sugerida:** `enhancement`
**Estado:** borrador para aprobación del dueño. No publicado.

---

## Describe your suggested feature

Kototoro lets you rate a **work** (community ratings, signed Nostr events) and track progress per chapter — but there is no **personal, local rating per chapter**: «this chapter was a 5/5» as a private note to yourself. I propose per-chapter personal ratings: local 0–5 stars (plus «clear»), stored with the chapter record, carried in backups/sync like other private curation, and explicitly **never published** to the community system. A chapter row/detail action sets it; favourites/history lists can optionally filter or sort by it later — v1 is capture + persistence + one visible surface.

### What exists today (measured on 1e6857c, accessed 2026-12-29)

- No per-chapter personal rating: searching `chapterRating|personalRating` in project code returns **0 files** (the only `personalRating` is inside the bundled Cloudstream compat layer, `…/cloudstream3/syncproviders/SyncCompatibility.kt:139`, not a Kototoro feature).
- The storing shape exists: chapters keyed by `(manga_id, chapter_id)` in `core-db/src/commonMain/kotlin/org/skepsun/kototoro/core/db/entity/ChapterEntity.kt:20` (no rating field today), and per-chapter persisted user state already rides the history pattern (`…/history/data/HistoryEntity.kt:37`).
- Boundary with community ratings: `docs/community.md` rates **works** publicly and signed, opt-in, with NSFW/source controls. A private per-chapter star is a different object by design — this proposal keeps it local-only and says so in UI copy, so it cannot leak into the public stream by accident.

### Proposal

1. **Storage**: additive column/record keyed by `(manga_id, chapter_id, branch)` with `stars TINYINT NULL` (NULL = unrated, distinct from 0) + `updated_at`; additive migration following the established migration pattern in `core-db` (shared migrations list), backup/sync carried with the same tombstone semantics as other curation.
2. **Capture surfaces**: chapter overflow actions on details (next to mark read/unread and delete download) and, if cheap, a long-press action in the chapter list. Shared component lives in `core-ui/commonMain` per the CMP direction, consumed by Android and desktop alike.
3. **Visibility**: chapter row shows the stars when set; an «only rated / min stars» filter is **out of v1** unless it falls out of the list-filter criteria for free — stated scope cut.
4. **Privacy copy**: the picker states «Private — stored only in your backups, never posted publicly», distinct from the community *Rate* action on the work.

### Out of scope

- Publishing per-chapter ratings anywhere (community, trackers). Aggregates/averages across chapters. Video-episode ratings in v1 (same table shape could extend later; not proposed here).

### Acceptance criteria

- [ ] Set/clear stars on a chapter; persists across restart and through backup→restore on a clean install.
- [ ] Unrated (NULL) never renders as 0 stars; cleared rating disappears from row and backup.
- [ ] Rating an uninstalled/removed source's chapter does not crash lists (orphan handling like history).
- [ ] Additive migration test: pre-feature database upgrades with ratings absent = unrated everywhere.

### Verification

- `./gradlew :app:compileDebugKotlin`
- `./gradlew :app:testDebugUnitTest --tests "*ChapterRating*" --no-daemon` (new tests)
- `./gradlew :core-db:jvmTest` (shared migration check)

### Duplicate check (2026-12-29)

`gh issue list -R Kototoro-app/Kototoro --state all --search "per-chapter rating" --limit 10` → only #446 CLOSED (2026 mega-list of suggestions). No dedicated open issue; community per-work ratings (#docs/community.md) are a different feature by design and are declared as the boundary above.

### Known limits

Branch handling (same chapter number, different scanlator branch) must key the rating to the picked record, or users will see ratings «move» between uploads; the key choice in Proposal §1 is the stated mitigation to verify at implementation.

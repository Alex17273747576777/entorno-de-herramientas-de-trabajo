# Borrador de issue — Propuesta nº 3 (para Kototoro-app/Kototoro)

**Título exacto:**
`[Feature] Hikka tracker: search, bind and monotonic progress sync`

**Etiqueta sugerida:** `enhancement`
**Estado:** borrador para aprobación del dueño. No publicado.

---

## Describe your suggested feature

Kototoro tracks progress with Shikimori, AniList, MyAnimeList, Kitsu, Bangumi, MangaUpdates, SimKL, MangaBaka and TMDB — but not **Hikka**. For users whose manga/anime lists live on Hikka, Kototoro cannot read or write progress. I propose a Hikka tracker following the existing scrobbler contract exactly: search, bind, monotonic progress sync, credentials excluded from backups.

### What exists today (measured on 1e6857c, accessed 2026-12-29)

- No Hikka code: searching `hikka` over the Kotlin sources returns **0 files**.
- The registration contract exists: `app/src/main/kotlin/org/skepsun/kototoro/scrobbling/common/domain/model/ScrobblerService.kt:14` enumerates the trackers (ids 1–9 at lines 14–22: SHIKIMORI(1) … TMDB(9)). Hikka would take the next free id through the same enum + `PublicTrackingSite` wiring — no new screens, shared tracker UI picks it up.
- Credential discipline exists in-tree (e.g. the community key store seals secrets and excludes them from backups: `…/community/data/CommunityKeyStore.kt:21`); tracker tokens follow the same rule.

### Proposal

1. **Tracker module** mirroring AniList's structure: contract (search/bind/update), API client over the existing network stack, DTO parsing. Interceptor only if token refresh proves necessary.
2. **Auth**: Hikka token through its documented flow, stored in the encrypted store, **excluded from backups/sync payloads** (fixture-tested), redacted in logs. Logout clears it in one tap like other trackers.
3. **Semantics**: progress writes monotonic (never rewind remote state); score conversion through one stated mapping function (Hikka scale → Kototoro score UI), tested at boundaries; reading dates only if the shared contract declares support.
4. **Registration**: next free `ScrobblerService` id + `PublicTrackingSite` entry; existing tracker surfaces (search/bind/edit rows) pick Hikka up automatically.
5. **No scope creep**: tracking only — no Hikka social features, no recommendations feed.

### Out of scope

- Hikka community/social features. Any second tracker API bundled without its own tests.

### Acceptance criteria

- [ ] Search/bind a Hikka entry and read remote progress/score/status.
- [ ] Local progress ahead → pushes; remote ahead → pulls; remote never moves backwards (test).
- [ ] Token absent from backup/sync fixtures and from logs; logout clears it.
- [ ] Score mapping tested at min/max/boundary values.

### Verification

- `./gradlew :app:compileDebugKotlin`
- `./gradlew :app:testDebugUnitTest --tests "*Hikka*" --no-daemon` (new tests)

### Duplicate check (2026-12-29)

`gh issue list -R Kototoro-app/Kototoro --state all --search "Hikka" --limit 10` and `gh api "search/issues?q=repo:Kototoro-app/Kototoro+Hikka"` → only #446 CLOSED (a 2026 mega-list of suggestions, no dedicated tracker issue, nothing implemented). No open duplicate. If maintainers consider #446 to have already «claimed» Hikka, this can be folded into a comment there — declaring the relationship up front either way.

### Known limits

Static read only; Hikka's public API surface/rate limits to be confirmed against its docs at implementation time (stated, not assumed).

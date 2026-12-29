# Borrador de issue — Propuesta nº 6 (para Kototoro-app/Kototoro)

**Título exacto:**
`[Feature] GitHub backup destination (private repository file, optimistic concurrency)`

**Etiqueta sugerida:** `enhancement`
**Estado:** borrador para aprobación del dueño. No publicado.

---

## Describe your suggested feature

Kototoro's periodic backups can go to a local copy, Telegram, or WebDAV. For many users a **private GitHub repository file** is the backup store they already trust and can version-view from anywhere. I propose a GitHub backup destination: a **private repository** holding one backup file (the existing payload), updated with optimistic concurrency (read current blob SHA → write new blob; on mismatch, re-read and retry once, then fail loudly instead of clobbering). Same payload, same retention rules, one more `periodicalBackupPlan` destination.

### What exists today (measured on 1e6857c, accessed 2026-12-29)

- No GitHub sync destination: searching `GitHubSync` over the Kotlin sources returns **0 files**.
- The destination contract exists: `…/backups/domain/BackupFlowPolicy.kt:17` defines `PeriodicalBackupDestinations` (local copy / Telegram / WebDAV at lines 17–23; Telegram availability at :52, WebDAV at :53) and the periodical service uploads through each (`…/backups/ui/periodical/PeriodicalBackupService.kt:89` Telegram, :93 WebDAV).
- Uploader pattern to mirror: `…/backups/ui/periodical/TelegramBackupUploader.kt:25` (availability check + `uploadBackup(output)`), `WebDavBackupUploader.kt:32` (coordinator with commit semantics).

### Proposal

1. **Config**: owner/repo (private), path (default a single `.bk.zip`-named file), token (fine-grained PAT, `contents:write` on that repo only), cooldown/retry inherited from the periodical plan. Token stored in the encrypted store, excluded from backups/exports, redacted in logs.
2. **Upload**: GET current blob SHA → PUT new file contents with `sha` (create-or-update). On `409`/SHA mismatch, re-read once and retry; second mismatch aborts with a stated reason (never force-overwrite a newer remote backup).
3. **Plan integration**: new `hasGitHubDestination` in `PeriodicalBackupDestinations` + settings toggles mirroring the WebDAV block; `autoRestore`/startup decisions unchanged in v1 (restore-from-GitHub is out of scope below).
4. **Honesty in UI**: repository must be private (warn if the API reports public); file size limits of the Contents API stated; a failed upload is reported as failed (no silent «uploaded»).

### Out of scope

- Restore-from-GitHub in v1 (download path can follow once upload semantics are proven). Public-repo support. Multi-file/history browsing. Any GitHub API use beyond Contents read/write of the one configured file.

### Acceptance criteria

- [ ] Periodic backup uploads to the configured private repo file; second run updates it (same path, new blob).
- [ ] Concurrent remote change → one retry, then a visible failure (no clobber); test with a fake client.
- [ ] Token absent from backup payloads, exports and logs (fixture-checked); public-repo config warns.
- [ ] Plan logic: GitHub-only config satisfies «has destination» exactly like WebDAV-only does (unit test on `BackupFlowPolicy`).

### Verification

- `./gradlew :app:compileDebugKotlin`
- `./gradlew :app:testDebugUnitTest --tests "*GitHubBackup*" --no-daemon` (new tests)
- `./gradlew :app:testDebugUnitTest --tests "*BackupFlowPolicy*" --no-daemon` (existing + new destination cases)

### Duplicate check (2026-12-29)

`gh issue list -R Kototoro-app/Kototoro --state all --search "GitHub sync" --limit 10` → unrelated hits only (subtitle search #1218, explore-row state #980, Drive-sync visibility #574, …). No GitHub backup-destination issue exists; Drive visibility (#574, closed) concerns a different destination already shipped.

### Known limits

GitHub Contents API size limits apply to large libraries (single-file cap must be checked at implementation and stated in settings copy; oversize fails loudly, never truncates). Token scope guidance belongs in the setup copy.

# Borrador de issue — Propuesta nº 4 (para Kototoro-app/Kototoro)

**Título exacto:**
`[Feature] Optional encrypted backup payload (passphrase-based, AES-256-GCM) for WebDAV/Drive sync`

**Etiqueta sugerida:** `enhancement`
**Estado:** borrador para aprobación del dueño. No publicado.

---

## Describe your suggested feature

Kototoro's periodic backups already upload to WebDAV (and Drive-class sync exists in the shared core), and the archive is a ZIP. **The payload itself is plaintext**: anyone who obtains the file on the server, a shared folder, or a copied backup reads the whole library — favourites, history, reading progress, statistics. I propose an **optional, passphrase-encrypted backup payload** (Argon2id key derivation + AES-256-GCM): with a passphrase set, the uploaded archive is ciphertext; without one, behaviour is unchanged. Opt-in, off by default, stated plainly in settings.

### What exists today (measured on 1e6857c, accessed 2026-12-29)

- No payload encryption: searching `argon2|encrypt.*sync` over the Kotlin sources returns **0 files**. Destinations are enumerated in `…/backups/domain/BackupFlowPolicy.kt:17` (local copy / Telegram / WebDAV at lines 17–23) with no encryption toggle.
- The shared transport exists and would not change: WebDAV client `core-net/src/commonMain/kotlin/org/skepsun/kototoro/backups/webdav/WebDavBackupClient.kt:37`; uploaders `…/backups/ui/periodical/WebDavBackupUploader.kt:32` and `TelegramBackupUploader.kt:25`.
- Precedent, deliberately different: `…/community/data/CommunityKeyStore.kt:21` seals the community secret with an AES-GCM key that never leaves the Android Keystore. That is device-bound and useless for a portable backup file; a passphrase-derived key is the portable counterpart (and must be labelled as such: server-side ciphertext protects against file theft, not against a weak passphrase).

### Proposal

1. **Envelope format** (versioned, additive): header with KDF id (Argon2id), salt, parameters, nonce, and cipher id (AES-256-GCM); payload = existing backup ZIP, byte-for-byte inside the envelope. Old plaintext archives keep restoring exactly as today.
2. **Settings**: «Encrypt backup payload» off by default; enabling requires a passphrase (confirm + strength hint, no server-side check possible — stated). Applies to WebDAV/Drive destinations; Telegram destination inherits the same envelope (same file pipeline).
3. **Restore**: encrypted archives prompt for the passphrase before any parse; wrong passphrase fails with a stated reason and writes nothing; no plaintext temp files left behind (streaming encrypt/decrypt, temp cleanup tested).
4. **Metadata honesty**: the envelope header is not secret (KDF params/salt) — stated in settings copy and in the commit/PR description; file size and upload timing are not hidden (known limit).
5. **Dependency discipline**: prefer platform/provider crypto already in the tree (AndroidKeyStore is *not* usable for a portable passphrase key; if `Argon2id` needs a new dependency, that dependency must be justified in the PR with APK-size impact — per CONTRIBUTING, or a KDF already present should be reused and named here at implementation).

### Out of scope

- Key escrow/recovery, multi-user keys, per-file encryption, hiding that a backup exists. Community identity keys stay as-is (not part of backups).

### Acceptance criteria

- [ ] With encryption on, the uploaded object does not contain readable ZIP entries (fixture inspects bytes).
- [ ] Round-trip: encrypt → wipe app data → restore with correct passphrase yields the same library snapshot; wrong passphrase restores nothing.
- [ ] Pre-existing plaintext backups still restore; mixed-version restore paths tested.
- [ ] No passphrase or derived key in logs, backups, or sync payloads (grep-tested).

### Verification

- `./gradlew :app:compileDebugKotlin`
- `./gradlew :app:testDebugUnitTest --tests "*EncryptedBackup*" --no-daemon` (new tests)
- `./gradlew :core-net:jvmTest` if the envelope lands in core-net (shared WebDAV path)

### Duplicate check (2026-12-29)

`gh issue list -R Kototoro-app/Kototoro --state all --search "encrypted sync" --limit 10` → #1198 OPEN (self-hosted library servers; unrelated) and #535 CLOSED (Nostr-based sync proposal; different mechanism, closed). No existing encrypted-backup-payload issue.

### Known limits

A forgotten passphrase means an unrestorable backup — the settings copy must say so before enabling, and local plaintext copies (if the user keeps them) are the user's stated choice.

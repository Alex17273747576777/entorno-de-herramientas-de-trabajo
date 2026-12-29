# Kototoro — Issues publicados (fase final aprobada)

- **Fecha/hora:** 2026-12-29 17:34:09–17:36:08 (-04:00)
- **Repo:** Kototoro-app/Kototoro
- **Cuenta (`gh auth status`):** Alex17273747576777 (activa, scopes `repo` entre otros)
- **Fuente única:** `taller-informes/kototoro-issues-borradores-2026-12-29/01-…07-*.md` (sin editar). Cuerpos extraídos con `tail -n +10` a `$TMPDIR/kototoro-issues-2026-12-29/`; verificación previa: sin `Borrador`, sin `Título exacto`, sin `Estado:` y con `Acceptance criteria` (1 por fichero).
- **Sin flags:** no se pasó `--label` ni `--assignee` en ningún create. Sin commit/push.
- **Incidencias / parcial:** ninguna. No hubo parada segura, ni errores/timeouts, ni descartes por duplicado. Publicación secuencial 1→7.

## Condición de intuitividad — reconfirmación previa (1 línea por issue)

1. OPDS browse→download manga&novel = cuerpo: browse + download EPUB/CBZ/PDF a biblioteca local. Fiel.
2. Hide forever rub/permanent/manageable/reversible = cuerpo: rub/long-press, permanente, gestión reversible. Fiel.
3. Hikka search/bind/monotonic = cuerpo: search/bind, sync monótono. Fiel.
4. Encrypted payload passphrase AES-256-GCM WebDAV/Drive = cuerpo: Argon2id+AES-256-GCM en WebDAV/Drive. Fiel.
5. Per-chapter local 0-5 backed up not published = cuerpo: 0–5 local, backup/sync, never published. Fiel.
6. GitHub private repo optimistic concurrency = cuerpo: repo privado, SHA con optimistic concurrency. Fiel.
7. Global pixel/GPU budget bounded like PNG/JPEG = cuerpo: presupuesto global espejo de los límites PNG/JPEG. Fiel.

Los 7 son descriptivos e intuitivos (no llamativos) y fieles a su borrador: se publicaron los 7.

## Tabla de publicación

| Nº | Título exacto | Número / URL | Chequeo anti-duplicados inmediato (antes del create) y resultado | Verificación posterior (`gh issue view`) |
|---|---|---|---|---|
| 1 | `[Feature] OPDS public catalogues as a source: browse, then download into your local library (manga & novel)` | #1337 — https://github.com/Kototoro-app/Kototoro/issues/1337 | Título exacto: 0. `OPDS` (all): #1198 OPEN (self-hosted servers, alcance distinto y declarado en el cuerpo) y #206 CLOSED (blueprint). Sin issue OPDS dedicado. | OPEN, título exacto, autor Alex17273747576777, contiene `Acceptance criteria`, sin meta de borrador. |
| 2 | `[Feature] Hide forever in the manga reader: rub a page to hide it permanently (manageable, reversible)` | #1338 — https://github.com/Kototoro-app/Kototoro/issues/1338 | Título exacto: 0. `hide forever`: 0. `hidden pages`: #448/#206/#446 CLOSED (megas/blueprint) y #158 CLOSED (bug grid bar), ajenos. Sin duplicado. | OPEN, título exacto, autor Alex17273747576777, contiene `Acceptance criteria`, sin meta de borrador. |
| 3 | `[Feature] Hikka tracker: search, bind and monotonic progress sync` | #1339 — https://github.com/Kototoro-app/Kototoro/issues/1339 | Título exacto: 0. `Hikka`: solo #446 CLOSED (mega-list 2026, sin issue dedicado). Sin duplicado abierto. | OPEN, título exacto, autor Alex17273747576777, contiene `Acceptance criteria`, sin meta de borrador. |
| 4 | `[Feature] Optional encrypted backup payload (passphrase-based, AES-256-GCM) for WebDAV/Drive sync` | #1340 — https://github.com/Kototoro-app/Kototoro/issues/1340 | Título exacto: 0. `encrypted backup`/`encrypted sync`: #1198 OPEN ajeno, #535 CLOSED (Nostr, mecanismo distinto) y los recién creados #1337/#1339 (menciones de tema, no duplicados). Sin duplicado. | OPEN, título exacto, autor Alex17273747576777, contiene `Acceptance criteria`, sin meta de borrador. |
| 5 | `[Feature] Per-chapter personal ratings (local 0-5 stars, backed up, not published to community)` | #1341 — https://github.com/Kototoro-app/Kototoro/issues/1341 | Título exacto: 0. `per-chapter rating`: solo #446 CLOSED. `chapter rating` amplio: #1324/#1172 OPEN inspeccionados (metadatos/tracking Simkl, ajenos) y resto CLOSED ajenos. Sin duplicado dedicado. | OPEN, título exacto, autor Alex17273747576777, contiene `Acceptance criteria`, sin meta de borrador. |
| 6 | `[Feature] GitHub backup destination (private repository file, optimistic concurrency)` | #1342 — https://github.com/Kototoro-app/Kototoro/issues/1342 | Título exacto: 0. `GitHub sync`/`GitHub backup`: hits ajenos (#1218 subtítulos, #980, #574 Drive visibility, bugs y megas CLOSED). Sin destino GitHub dedicado. | OPEN, título exacto, autor Alex17273747576777, contiene `Acceptance criteria`, sin meta de borrador. |
| 7 | `[Feature] Global pixel/GPU memory budget for large WebP/other-format pages (bounded like the PNG/JPEG region path)` | #1343 — https://github.com/Kototoro-app/Kototoro/issues/1343 | Título exacto: 0. `pixel budget GPU`: 0. `pixel GPU budget`: 0. Sin duplicado. | OPEN, título exacto, autor Alex17273747576777, contiene `Acceptance criteria`, sin meta de borrador. |

## Declaraciones

- OPDS quedó como issue propio y separado (#1337), sin mezclarlo con otros temas. No se comentó, editó ni cerró #1198 ni ningún otro issue (solo lecturas `list`/`search`/`view`); la relación con #1198 va declarada únicamente en el cuerpo publicado, tal cual el borrador.
- Ningún otro issue fue abierto/comentado/editado. Borradores y demás archivos del proyecto, intactos; no commit/push (pendiente de Jarvis).

## Registro posterior (2026-12-29)

- El dueño aprobó el vocabulario provisional de la Orden/C/D el 2026-12-29 a
  las 17:33 y autorizó el commit local de todo este trabajo como fase final,
  sin push. La aprobación queda registrada ese mismo día en la Orden
  reconstruida (§10) y en el borrador H (cabecera, Anexo B y P-01).
- El commit local se ejecuta en este cierre, solo con los archivos del
  proceso (pasos 8/9/10 y fase final); sin push y sin tocar ningún issue.

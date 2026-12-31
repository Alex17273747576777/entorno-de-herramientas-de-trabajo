# Dossier de investigación: biblioteca Shinku a gran escala

**Fecha de consulta:** 2026-12-31 (UTC). **Propósito:** propuestas listas para revisión de Jarvis y posible pegado como comentarios en issues existentes. No se abrió ningún issue, no se editó el repo original y no se hizo commit/push.

## Premisa reportada por el dueño

El dueño reporta que Shinku hoy no soporta bien ni 20.000 entradas, que las copias de seguridad fallan a menudo (incompletas, no inician o la restauración se corta sin información suficiente). Esto se registra como premisa reportada, no como causa raíz verificada en código. Cada trabajo empieza midiendo una línea base reproducible; no se afirma que un mecanismo concreto cause los síntomas antes de medirlo.

## 1. Referencias públicas verificadas

Consulta de solo lectura con `gh repo view` el 2026-12-31. La licencia es la que GitHub expone en los metadatos; no se hizo auditoría legal del contenido.

| Repositorio | Descripción observada | Lenguaje principal | Licencia observable | Último push (`pushedAt`) | Mecanismo tomado como referencia de ideas |
|---|---|---|---|---|---|
| [PineappleTwilight/hyoukan](https://github.com/PineappleTwilight/hyoukan) | Free and open source manga reader for Android. Formerly Houri. | Kotlin | Apache-2.0 | 2026-12-31 03:41:59 UTC | Organización jerárquica opcional para categorías y navegación; para el borrador B, como inspiración de agrupación de biblioteca. No se propone copiar implementación ni recursos. |
| [unseensnick/Reikai](https://github.com/unseensnick/Reikai) | One library for manga and light novels; lector Android sobre Mihon con agrupación y fusión multi-fuente. | Kotlin | Apache-2.0 | 2026-12-27 23:16:31 UTC | Grupos persistidos, prioridad de fuente y agrupación explícita; referencia para B. Detección de pares como ayuda conceptual para C, sin reutilizar código. Solo se considera el ámbito manga/cómic pertinente a Shinku. |
| [Kototoro-app/Kototoro](https://github.com/Kototoro-app/Kototoro) | Manga, Novel, and Video reader for Android. | Kotlin | Apache-2.0 | 2026-12-31 14:22:13 UTC | Selector/formatos y flujo de importación/exportación local documentados; ideas para D/E y para el intercambio de biblioteca en #61. De Kototoro solo cuentan mecanismos de biblioteca/lectura de manga; novela y video quedan expresamente fuera del alcance Shinku. |

Estas son referencias de ideas públicas, no permiso para copiar código, textos, diseños, nombres internos o assets.

## 2. Dedupe en Harrys-HQ/ShinKu

Se consultó `gh issue list --state all` y se inspeccionó el cuerpo/estado de los issues relevantes. Resultados de búsqueda temática dentro del listado completo de issues (abiertos y cerrados):

| Tema | Issues encontrados | Decisión para este dossier |
|---|---|---|
| Capacidad, 20k, rendimiento de biblioteca | #33 (cerrado, library at scale/performance package), #75 (cerrado, puntos medidos del page path), #78 (cerrado, lecturas de archivos y `runBlocking`), #43 (cerrado, bulk library management); #46 y #40 (restauración/heap con bibliotecas o backups grandes). | Extender #33 con comentario: primero baseline 20k/100k+ y criterios medibles. No crear issue nuevo. El reporte del dueño de 20k no está validado por estos issues. |
| Merge/fusion/grouping | #33 (merge groups persistidos), #65 (crash al agrupar duplicado ya agrupado), #66 (prioridad de fuente), #58 (subcategorías jerárquicas), #120 (operaciones masivas de categorías). | Extender #33 con comentario para coincidencias configurables, revisión/diffs, undo/auditoría y jerarquía; referenciar #58 para jerarquía. No duplicar. |
| Duplicados / detección | #74 (detección por substring, falsos positivos/negativos), #71 (scan en UI thread), #65 (agrupación repetida con UNIQUE), #33 (agrupación de duplicados). | Extender #74 con comentario para asistencia IA y revisión segura, coordinado con #33/#71/#65. No crear issue nuevo. |
| Integridad de backup/checksum/restore | #40 (OOM durante validar backup), #46 (restore grande detenido/killed), #76 (restore falla con mensaje genérico de archivo corrupto), #53 (preservación de repos de extensiones), #61 (export interop). | Extender #76 con comentario, enlazando #40/#46; verificar si el trabajo de #61 puede compartir instrumentación. No duplicar el síntoma general. |
| Export/import, perfiles y rendimiento | #61 (export bidireccional Kototoro/Usagi, abierto), #41 (evaluación de import), #96 (perfil JSON cross-app, cerrado), #124 (merge/preview de sync, cerrado), #40/#46 (rendimiento restore). | D es comentario propuesto para #61, incluyendo perfiles y diagnóstico. La parte de formato de perfil/tags de #96 no se debe confundir con perfiles de recursos de export. No abrir duplicado de #61. |

**Issues abiertos #144–154:** vistos en el listado. #144 trata preferencias de OCR/traducción; #145 logros; #146–147 proveedor/modelos IA; #148–153 interop, fuentes, archivos y lector; #154 posición de lectura. Ninguno cubre de forma equivalente estos cinco temas. #61 sí está abierto y cubre export Kototoro/Usagi: D y la parte exportadora de E se proponen como comentario/alcance coordinado, no como ticket independiente.

### Mapeo final de borradores

1. A → comentario propuesto en #33.
2. B → comentario propuesto en #33 (coordinar con #58/#65/#66).
3. C → comentario propuesto en #74 (coordinar con #71/#33).
4. D → comentario propuesto en #61 (coordinar con #41/#96).
5. E → comentario propuesto en #76 (coordinar con #40/#46/#61).

Los textos siguientes son propuestas completas para comentarios en esos issues; no son nuevos issues. Se usa `enhancement` como etiqueta sugerida, que existe en el repo. La plantilla `request_feature.yml` actualmente aplica `Feature request` (etiqueta distinta/no visible en `gh label list`) y pide “Describe your suggested feature”, “Other details” y acknowledgements; los borradores incluyen esas ideas y una checklist ampliada, sin marcar como cumplidas verificaciones aún pendientes. La etiqueta real `documentation` solo sería preferible si Jarvis decide publicar únicamente un estudio sin implementación.

## 3. Borradores EN listos para pegar

### A. Comentario en #33 — capacidad y baseline

**Suggested label:** `enhancement`  
**Suggested title:** `feat(library): establish reproducible 20k/100k+ capacity baselines and targets`

```markdown
### Describe your suggested feature

Please extend this library-scale work with a measured capacity and responsiveness contract for manga/comic/image libraries above 20,000 entries. The owner reports that ShinKu does not handle even 20,000 entries well; this is a reported premise, not a verified root cause or a measured product limit. Start by recording a reproducible baseline before attributing the behavior or claiming an improvement.

Scope is manga, comics, and image-based reading/library entries. Novel and video library behavior is out of scope.

### Technical proposal and steps

1. Record the app commit/build, Android version, device/SoC, physical RAM, available storage, battery state, thermal state, library fixture generator/seed, entry/chapter/image counts, and enabled filters/sources. Use synthetic metadata and local image fixtures; do not use or publish private library data.
2. Measure cold and warm library open, first usable frame, scroll jank, search/filter latency, paging latency, peak process memory, GC pauses, and ANR/error rate at 20,000, 100,000, and the largest practical fixture. Include a chapter-heavy and a metadata-heavy shape.
3. Profile the measured hot paths before changing SQL, paging, caching, or UI composition. Record query plans and allocations where available. Separate startup, database, image decoding, and UI costs.
4. Define stable paging, search, and filter semantics, including deterministic ordering, cancellation, and no duplicate/missing rows across page boundaries during updates.
5. Make changes in independently measurable slices and rerun the exact fixture and device matrix. Publish raw result summaries and scripts/fixture recipes that another maintainer can reproduce.

### Risks and mitigation

- A desktop or emulator result may not predict constrained Android devices; report device classes separately.
- Synthetic distributions can hide title, chapter, category, or image outliers; include multiple fixture shapes and clearly label synthetic data.
- Paging can cause stale or skipped results while the library changes; use stable ordering and test mutation during navigation.
- Caches can trade latency for memory and stale data; cap them and report both memory and latency.
- Do not claim that the owner-reported 20k symptom has a particular cause until a controlled reproduction identifies one.

### Success metrics

Provisional targets, to be reviewed after the first baseline: on a named mid-range reference device, 20k cold library open p95 <= 2.0 s and warm open p95 <= 1.0 s; search/filter p95 <= 500 ms; page fetch p95 <= 250 ms; peak incremental library-screen memory <= 150 MiB; no ANR in 100 scripted open/search/scroll cycles and <0.5% operation errors. At 100k, each path must complete with no missing/duplicate entries and remain within 2x its 20k latency, with explicit memory cap and device class. If existing baseline is already better, preserve it; if targets are infeasible, publish measured rationale and revised targets before calling the work successful.

### Phased pilot

Phase 0: establish fixture and baseline at 20k and 100k on one constrained and one mid-range device. Phase 1: profile and fix the single highest-cost library path. Phase 2: add paging/search/filter changes behind a reversible setting or internal pilot. Phase 3: expand the device matrix and compare before/after under identical conditions.

### Acceptance criteria

- [ ] Baseline results identify exact build, device, fixture, and measurement procedure.
- [ ] 20k and 100k+ fixtures cover manga/comic/image entries and at least two metadata/chapter distributions.
- [ ] Paging/search/filter tests prove deterministic ordering and no missing/duplicate rows under page traversal and controlled library mutation.
- [ ] Memory, latency, ANR, and error results are published with p50/p95 and sample count.
- [ ] Any claimed improvement is supported by repeatable before/after measurements on the same device and fixture; no improvement is claimed before baseline.
- [ ] Rollback or disable path is documented for any new paging/cache behavior.

### Contingency

If 100k is not viable on the minimum supported device, document the tested safe operating range and the first failing metric, keep smaller libraries fully supported, and provide a clear actionable error only where the app cannot safely continue. Revert the experimental path if it increases errors, memory, or p95 latency beyond the agreed regression budget.

### Lessons learned and post-deployment review

After the pilot, compare the exact baseline and production-device results, list regressions and unexpected bottlenecks, and update the supported-size guidance. Review after one release cycle and again after enough opt-in diagnostics or reproducible reports exist; do not collect library titles or content.

### Other details

This extends #33 and should be coordinated with #75/#78. The “20,000 entries” statement above is owner-reported and is not a code-verified limit. Manga/comics/images only; no novel or video work is implied.

#### Ready for triage

- [x] Description and proposed scope are included.
- [x] Reproduction is not yet a verified code defect; a measurable baseline at 20k/100k+ is the first required step.
- [x] Existing history was reviewed in Harrys-HQ/ShinKu: #33, #43, #46, #75, #78; no new issue is proposed.
- [ ] Jarvis internal validation dated 2026-12-31.
- [x] Suggested existing label: `enhancement`.
```

### B. Comentario en #33 — fusión y agrupación multi-fuente

**Suggested label:** `enhancement`  
**Suggested title:** `feat(library): add reviewable multi-source grouping and merge history`

```markdown
### Describe your suggested feature

Extend the persisted merge-group work with a reviewable manga/comic grouping workflow. Let users configure match evidence, compare source records side by side, choose field/source priority, undo a merge, and organize groups hierarchically as series, collections, and tags. Grouping must remain an explicit user decision.

Scope is manga, comics, and image-based reading entries only. Novel and video records are excluded.

### Technical proposal and steps

1. Establish a baseline using a versioned fixture of same-work and distinct-work pairs before changing matching behavior. Record precision/recall and user corrections; do not infer match quality from titles alone.
2. Provide configurable evidence fields: normalized title, author/creator, ISBN when available/applicable to a manga edition, publication year, publisher, and language. Let users enable/weight fields and see missing-field status. Never treat ISBN as universally present or authoritative.
3. Show candidates side by side with field-level diffs and provenance. Require an explicit selection of canonical values and source priority before applying a merge.
4. Preserve stable group identity and source membership. Support a ranked preferred source and per-field priority so the chosen title/cover/metadata source is clear.
5. Add undo for the complete merge operation and an append-only change log with actor (local user/profile), timestamp, action, affected entry IDs, and before/after field references. Avoid storing private content in logs.
6. Add hierarchical series/collection/tag organization with parent-child rules, cycle prevention, and a migration path compatible with #58. Keep existing flat categories valid.
7. Test backup/restore round trips for group identity, priority, hierarchy, undo-relevant state, and logs; coordinate schema decisions with #33/#65/#66.

### Risks and mitigation

- Sparse or incorrect metadata may produce misleading candidates; show evidence and confidence per field and allow manual search.
- A merge can lose edition-specific metadata or reading state; preview every affected field and preserve original entries until commit succeeds.
- Hierarchy can create cycles or ambiguous counts; enforce acyclic parent links and specify whether counts include descendants.
- Audit history can grow; bound/compact it without losing undo guarantees, and exclude titles/content when an ID reference suffices.
- ISBN matching is optional and edition-specific; never merge solely on an ISBN without preview/confirmation.

### Success metrics

For a curated fixture of at least 200 manga/comic pairs, achieve >=95% precision for auto-suggested candidates at the default threshold, while reporting recall separately; zero silent merges; 100% of applied merges have an undo record; 100% of tested undo operations restore the prior membership and field values. Candidate review p95 <= 300 ms for a 20k library after the #33 baseline establishes the device and fixture.

### Phased pilot

Phase 0: review existing #33/#58/#65/#66 behavior and capture pair-level baseline. Phase 1: side-by-side preview and explicit merge with undo for two entries. Phase 2: configurable evidence, per-field source priority, and audit log. Phase 3: hierarchical collections/tags and migration/backup compatibility.

### Acceptance criteria

- [ ] Matching criteria can be configured from the stated fields; absent fields are visible and do not silently count as matches.
- [ ] Preview shows side-by-side values, provenance, differences, and proposed winner before mutation.
- [ ] Source priority is explicit and deterministic, including tie behavior.
- [ ] Undo restores membership, metadata, and reading/library state for a successful merge.
- [ ] Change history records who/when/what and is queryable without exposing private content.
- [ ] Hierarchy supports series/collections/tags, prevents cycles, and defines descendant counts.
- [ ] Tests include same-title different-author, same series across sources, edition/volume differences, missing ISBN, language/year conflicts, restore, and undo.

### Contingency

If the proposed match score cannot meet precision targets, ship only a user-driven manual grouping flow with transparent evidence and keep automatic suggestions disabled by default. If hierarchy migration is unsafe, deliver merge review first and defer hierarchy to #58.

### Lessons learned and post-deployment review

Review correction/undo rates, false-positive reports, and merge completion time after the pilot. Tune defaults only from opt-in aggregate counts or local user feedback; do not upload titles or library contents. Document migration/undo failures and adjust the matching rubric.

### Other details

This is an extension comment for #33, coordinated with #58 (hierarchical categories), #65 (grouping constraint), and #66 (source priority). Reikai and Hyoukan are idea references only. Manga/comic/image scope only.

#### Ready for triage

- [x] Description and implementation steps included.
- [x] Reproduction of a single bug is not applicable; baseline pair fixtures and measurable precision/recall are specified.
- [x] Original issue history reviewed: #33, #58, #65, #66; no new issue proposed.
- [ ] Jarvis internal validation dated 2026-12-31.
- [x] Suggested label: `enhancement`.
```

### C. Comentario en #74 — detección asistida de duplicados

**Suggested label:** `enhancement`  
**Suggested title:** `feat(library): add opt-in AI-assisted duplicate review with safe bulk actions`

```markdown
### Describe your suggested feature

Extend duplicate detection for manga/comic/image libraries with an opt-in background assistant that ranks likely duplicate pairs and explains its confidence. It should tolerate spelling errors, punctuation/format variants, and common abbreviations, while preserving a review-per-action workflow. An “apply to all” action is optional and must require an explicit confirmation after preview.

No entry may be deleted or merged without a confirmed user action. Every applied change must be undoable.

### Technical proposal and steps

1. Measure current candidate precision/recall and runtime on a labeled, synthetic or user-consented fixture, including false-positive pairs from #74. Establish the baseline before choosing an AI/model approach.
2. Run analysis as bounded background work. Use a time-limited wake lock only while actively processing and release it on completion, pause, cancellation, failure, and process shutdown. Prefer OS-scheduled work and cooperative cancellation.
3. Compare normalized title, author/creator, language, year, publisher, ISBN when applicable, and available edition/volume clues. Handle typos, formatting, punctuation, transliteration/abbreviation only where the model or rules can explain the evidence.
4. Produce a report with pair IDs, confidence score/band, evidence fields, reasons, model/rules version, and status. Make the sensitivity threshold user-configurable with a clear preview of how candidate volume changes.
5. Offer review actions per pair: merge/group, keep separate, dismiss, or inspect. “Apply to all” is opt-in per review session, limited to candidates above the user-selected threshold, and still produces a confirmation summary and undo batch.
6. Integrate with the existing group/undo model from #33 and run off the UI thread as required by #71. Never perform destructive action from a score alone.

### Risks and mitigation

- False positives can combine different works or editions; default to review-only, show evidence, require confirmation, and provide batch undo.
- AI inference may be slow, battery-intensive, or nondeterministic; bound concurrency, cache versioned results, expose pause/cancel, and keep a deterministic rules-only fallback.
- Wake locks can drain battery; enforce a short renewable cap, show active work, and stop on low battery/thermal pressure.
- Sensitive library metadata must stay local unless the user explicitly chooses a documented provider; default to on-device processing and disclose any network use before it occurs.
- Confidence scores are not calibrated probabilities unless validated; label them as ranking/confidence bands until calibration is measured.

### Success metrics

On a labeled fixture of >=500 candidate/non-candidate pairs, default-threshold precision >=98% and recall reported separately; zero unconfirmed destructive operations across automated tests; 100% undo success in the test matrix; analysis p95 and peak memory documented at 20k entries; cancellation stops work within 2 seconds in 99% of scripted runs; no analysis ANR in 100 runs. If precision falls below the target, default to review-only and do not enable apply-to-all.

### Phased pilot

Phase 0: establish #74 pair fixture and baseline for current detector/runtime. Phase 1: background report only, no writes, opt-in pilot. Phase 2: single-pair actions integrated with #33 undo. Phase 3: optional session-level apply-to-all after thresholds and safeguards pass; monitor correction and undo rates.

### Acceptance criteria

- [ ] Sensitivity threshold is configurable and candidate count previewed before a scan.
- [ ] Report includes confidence, evidence, model/rules version, and review status.
- [ ] Typo, format, abbreviation, different-author, sequel, volume, and same-work cross-source cases are covered.
- [ ] Each pair has a review action; batch action is optional, confirmed, and undoable.
- [ ] No score or background scan deletes/merges entries without explicit confirmed action.
- [ ] Work is cancellable and bounded; any wake lock has a documented hard maximum and is released on every exit path.
- [ ] Runtime, memory, false-positive rate, and cancellation results are measured against baseline.

### Contingency

If an on-device AI model does not meet battery, memory, or precision constraints, retain the report/review UI with deterministic normalized matching and defer model inference. Disable apply-to-all if any test or pilot shows an unacceptably high false-positive or undo-failure rate.

### Lessons learned and post-deployment review

After the pilot, review false-positive/negative corrections, undo frequency, scan completion, and battery/thermal outcomes. Keep per-title data local; use only opt-in aggregate counters. Recalibrate the threshold and publish the model/rules version and known limitations.

### Other details

Proposed as a comment on #74, coordinated with #71 (background performance), #33 (group/undo semantics), and #65 (group constraint). Existing issues already document a substring-based false-positive/negative problem and UI-thread scan; this proposal does not assert those remain current without baseline recheck. Scope: manga, comics, and image entries only.

#### Ready for triage

- [x] Feature description and safeguards included.
- [x] Reproduction of one current defect is not applicable; first step is a labeled measurable baseline and recheck of #74 behavior.
- [x] Original issue history reviewed: #74, #71, #65, #33; no new issue proposed.
- [ ] Jarvis internal validation dated 2026-12-31.
- [x] Suggested label: `enhancement`.
```

### D. Comentario en #61 — perfiles de export/import

**Suggested label:** `enhancement`  
**Suggested title:** `feat(backup): add resource-aware import/export profiles and resumable progress`

```markdown
### Describe your suggested feature

Extend the existing Kototoro/Usagi export proposal with resource-aware profiles for manga/comic/image library import and export: Lightweight, Standard, Advanced, Ultra, and Extreme. Before starting, estimate duration (ETA), explain expected battery, mobile-data, thermal, and CPU impact, and recommend a profile from a device preflight. Show percentage and item/file counts, allow pause/cancel without corrupting the destination, and expose bounded advanced rate/temperature limits.

Support CSV, JSON, and XML where each format has a documented schema and a clear distinction between metadata/library exchange and full backup. This is not a request to add novels or video data.

### Technical proposal and steps

1. Establish a baseline for existing import/export at 20k and 100k+ manga/comic/image entries: elapsed time, throughput, peak memory, output size, battery delta, temperature, failure rate, and integrity. Record device and exact fixture.
2. Add a read-only preflight for available RAM, battery level/charging state, CPU/device temperature where Android exposes it, storage space, and network type/availability. State when a metric is unavailable; avoid unsupported claims about CPU temperature.
3. Recommend one of Lightweight, Standard, Advanced, Ultra, or Extreme from measured resource estimates. Show a plain-language warning for battery, data, heat, and CPU; let users override with confirmation. Estimate ETA from measured throughput and update it as work progresses.
4. Define each profile as a documented set of bounded concurrency, batch size, compression, image inclusion, and optional network rate limits. Advanced controls must have safe min/max values and a temperature threshold. Alert and pause/throttle when a configured threshold is crossed; do not promise temperature control beyond platform capabilities.
5. Stream work in bounded batches, write to a temporary destination, validate it, and atomically finalize where the destination supports it. Persist a resumable checkpoint only when the format/destination can guarantee safe continuation; otherwise offer cancel with cleanup and explain the behavior.
6. Show progress percentage plus completed/total files and entries, current phase, throughput, and bottleneck (read, transform, compress, or write). Support pause/cancel and retain a queryable/exportable diagnostic result without library titles or image contents.
7. Add schema-versioned CSV/JSON/XML fixtures and round-trip validation. Keep Kototoro `.bk.zip` and confirmed Usagi schema handling aligned with #61/#41.

### Risks and mitigation

- ETA and device sensors are estimates or unavailable; show confidence/range, refresh estimates, and label unsupported values.
- Extreme settings can overheat or drain battery; warn before work, cap concurrency, allow thermal pause, and retain user override only within hard safe bounds.
- Resume checkpoints can create partial/corrupt archives; checkpoint only at validated record boundaries and verify before finalization.
- CSV cannot represent every nested backup field cleanly; define a loss report and never silently discard unsupported data.
- Network exports consume user data; identify metered network use and require explicit consent before transfer.

### Success metrics

For 20k and 100k fixtures on named reference devices, >=99.5% successful completed operations; 100% of successful outputs pass schema/integrity validation and fixture round-trip assertions; 100% cancellation tests leave either a valid finalized output or a clearly identified removable temporary artifact; progress count is monotonic and ends at 100% only after validation; ETA median absolute percentage error <=30% after the first 10% of work; temperature threshold alert delivered within 10 seconds of observed crossing where sensor polling permits. Report memory, battery, throughput, and error rates per profile.

### Phased pilot

Phase 0: baseline and output-integrity contract for current #61 formats. Phase 1: preflight, five recommendations, warnings, ETA, and read-only diagnostics. Phase 2: progress/pause/cancel around existing export with bounded batches and validation. Phase 3: import support and resume only for formats/destinations that pass interruption tests. Phase 4: CSV/JSON/XML exchange with explicit loss mapping.

### Acceptance criteria

- [ ] Five profiles are defined by measurable settings and have battery/data/thermal/CPU warnings.
- [ ] Preflight reports RAM, battery, temperature, and network with unavailable states represented accurately, and recommends a profile.
- [ ] ETA is shown before start and updated with progress; percentage and completed/total file or entry counts are visible.
- [ ] Pause/cancel tests at multiple phases preserve integrity and state exactly what can be resumed.
- [ ] Advanced speed/temperature controls are bounded and thermal alerts/pause behavior is tested.
- [ ] CSV, JSON, and XML schemas are versioned; unsupported fields produce an explicit loss report.
- [ ] Diagnostics are queryable/exportable and omit private titles, pages, credentials, and source tokens.
- [ ] 20k and 100k baseline and post-pilot results include p50/p95 duration, memory, battery, temperature, output validation, and failures.

### Contingency

If temperature sensors or reliable resume are unavailable on a device/destination, show that limitation and keep the operation cancellable with integrity validation. If a profile exceeds thermal, battery, or error budgets, disable or downgrade that recommendation until retested. If CSV loses essential backup state, restrict CSV to explicitly labeled metadata exchange.

### Lessons learned and post-deployment review

Review ETA accuracy, profile choices, cancellations, thermal pauses, output validation failures, and device-specific results after the pilot. Export only user-requested diagnostics; do not collect titles, pages, or backup contents. Update profile recommendations from measured results and preserve prior format compatibility.

### Other details

This extends open #61 as a comment, not a new issue. Coordinate with #41 for import scope and schema fixtures and #96 for the distinction between content-profile JSON and backup/resource profiles. Kototoro is multi-media; only its manga library/reading mechanisms are relevant here. Scope: manga, comics, and images only.

#### Ready for triage

- [x] Description, profile behavior, and formats included.
- [x] No single failure reproduction is claimed; collect baseline and interruption/integrity measurements first.
- [x] Original history reviewed: #61, #41, #96, #40, #46; #61 is open and is the target comment.
- [ ] Jarvis internal validation dated 2026-12-31.
- [x] Suggested label: `enhancement`.
```

### E. Comentario en #76 — integridad y diagnósticos de backup/restore

**Suggested label:** `enhancement`  
**Suggested title:** `feat(backup): verify backup integrity and make restore failures actionable`

```markdown
### Describe your suggested feature

Extend this backup/restore reliability work with post-copy integrity verification, detailed phase progress, bounded automatic retries, a searchable restore history, selective restore by date/type/project, and proactive corruption notices. The owner reports that backups may be incomplete, fail to start, or stop during restore without enough information; these observations are not a verified root cause. Start with a controlled baseline and distinguish archive corruption, compatibility, resource exhaustion, cancellation, and destination I/O failures.

Scope is manga/comic/image library and reading data supported by ShinKu. Do not imply novel/video restore support.

### Technical proposal and steps

1. Capture baseline on representative valid, truncated, modified, incompatible, and large backups: start/completion rates, phase durations, entry counts, peak memory, bytes, failure phase, and whether the source/destination remains unchanged. Include 20k and 100k+ manga fixtures where practical.
2. After writing a backup, compute and store per-file or per-record hashes/checksums plus a manifest with schema/version, counts, sizes, and consistency summaries. Verify the completed artifact by reading it back before reporting success. Use cryptographic hashes for corruption detection, not as a claim of authenticity.
3. During restore, verify archive/container checks, hashes, record counts, and referential consistency before applying data where feasible. Report validation and apply phases separately; never call a backup “corrupt” solely because of an unrelated parse, compatibility, storage, or cancellation failure.
4. Show detailed progress: percent, phase, completed/total files and records, bytes, elapsed/remaining estimate, and current bottleneck (read, verify, decode, database apply, or write). Keep progress monotonic and only show 100% after final consistency verification.
5. Retry transient I/O failures automatically with a bounded attempt count and backoff. Do not retry deterministic format/checksum failures. Make retry state visible and avoid duplicate inserts on retry.
6. Store local history entries with date, operation type, project/library scope, format/version, counts, outcome, and diagnostic code. Offer selective restore by date/type/project with a preview and confirmation; define conflict/merge semantics and exclude credentials/private content from logs.
7. Notify proactively when a completed backup fails later verification or when restore detects corruption, naming the phase and actionable next step. Preserve the original backup and avoid destructive repair.
8. Coordinate stream/batch and foreground-work changes with #40/#46. Keep cross-app export projections under #61 while sharing validation primitives only where formats support the same guarantees.

### Risks and mitigation

- Hashing adds CPU and I/O; measure overhead and use streaming hashes rather than loading entire archives into memory.
- Checksums detect accidental changes but not malicious tampering; describe them accurately and do not present them as signatures.
- Selective restore can create inconsistent relationships; preview dependencies and validate referential integrity before commit.
- Retries can duplicate or partially apply records; use idempotent checkpoints/transactions and retry only classified transient failures.
- Progress estimates can be wrong; expose phase and counts as authoritative, ETA as an estimate.
- History may reveal usage; keep it local by default and omit titles, image data, tokens, and credentials.

### Success metrics

On a controlled matrix of >=100 operations spanning valid and fault-injected archives: 100% of successful backups pass post-write verification; 100% of injected checksum/truncation faults are detected before success is reported; zero silent partial restores; >=99% completion for valid supported fixtures on the named device matrix; retry count never exceeds the configured cap; and every failed run reports phase plus actionable diagnostic code. For 20k/100k fixtures, publish p50/p95 duration, peak memory, and verification overhead against baseline; target <=15% additional wall time for post-write verification on local storage, subject to baseline review.

### Phased pilot

Phase 0: reproduce and classify baseline failures without changing behavior. Phase 1: manifest/checksum and post-write verification for one backup format. Phase 2: phase-aware restore progress and diagnostics, then bounded transient retries. Phase 3: local history and selective restore preview. Phase 4: expand format/device matrix and link verified cross-app export paths.

### Acceptance criteria

- [ ] Valid, truncated, modified, incompatible, and I/O-failure fixtures produce distinct diagnostic outcomes.
- [ ] Completed backup is verified after copy; hash/manifest and record consistency results are retained.
- [ ] Restore progress exposes phase, percent, counts, and bottleneck; 100% follows final validation only.
- [ ] Automatic retries are bounded, classified, visible, and idempotent.
- [ ] Local history can be queried/exported and supports previewed selective restore by date/type/project.
- [ ] Corruption notification is proactive and actionable; the source backup is preserved.
- [ ] Large-library baseline/post-pilot results include memory, time, success/error rates, and verification overhead.
- [ ] Tests prove cancellation, process interruption, retry, and restore do not leave unreported partial state.

### Contingency

If a format cannot provide per-record integrity or safe resume, verify the whole artifact and state that limitation. If a selective restore cannot preserve referential consistency, disable that selection mode and offer full restore with a clear preview. If verification overhead exceeds the agreed budget, retain verification as the safe default and optimize using measured bottlenecks rather than silently skipping checks.

### Lessons learned and post-deployment review

Review classified failures, false corruption alerts, retry recovery, selective-restore conflicts, and verification overhead after the pilot. Update diagnostics based on reproducible cases and keep anonymized examples free of library metadata. Recheck the owner-reported symptoms against controlled results before describing a root cause.

### Other details

Proposed as a comment on #76 and coordinated with #40 (large-backup validation/OOM), #46 (large restore/background reliability), and open #61 (cross-app export). The owner-reported frequent backup failures are not verified causes. Manga/comic/image scope only.

#### Ready for triage

- [x] Description and diagnostic/integrity proposal included.
- [x] A universal reproduction is not yet established; baseline/fault-injection matrix is specified before causal claims.
- [x] Original history reviewed: #40, #46, #53, #61, #76; #76 is the target comment.
- [ ] Jarvis internal validation dated 2026-12-31.
- [x] Suggested label: `enhancement`.
```

## 4. Orden recomendado y dependencias

1. **Baseline común antes de implementar:** fixture reproducible y mediciones 20k/100k+ (A fase 0) para lectura, búsqueda, filtros, memoria, restore y export/import. Añadir escenarios de fallo de backup y matriz de dispositivo/Android/build. La premisa de 20k y los reportes de backup no sustituyen estos datos.
2. **E (integridad/diagnóstico)** primero después de baseline: reduce ambigüedad de fallos y define operaciones seguras para export, restore, pausa y retry. Coordinar con #40/#46/#76/#61.
3. **A (capacidad)**: priorizar el cuello medido. Sus límites de paging/orden y medición orientan B–D.
4. **B (grupos/fusión)**: depender del contrato de identidad/undo y backup de E y del rendimiento/paging de A; coordinar con #33/#58/#65/#66.
5. **C (asistente de duplicados)**: depende de baseline etiquetado, mecanismo de undo/grupos de B y trabajo no bloqueante de A/#71. Mantener sugerencias sin mutación hasta pasar métricas.
6. **D (perfiles de import/export)**: depende de E para integridad, pausa y validación; de A para límites de tamaño; de #61/#41 para formatos/interoperabilidad.

## 5. Incógnitas y limitaciones

- No se inspeccionó el código fuente de Shinku para este dossier; no se verificaron las causas reales de los fallos reportados ni el límite real de entradas.
- “No soporta bien ni 20.000” y los fallos frecuentes de backup son premisas reportadas por el dueño, no conclusiones técnicas demostradas.
- Los issues #40/#46/#76 documentan experiencias y señales concretas, pero no prueban que sean la misma causa ni que describan el comportamiento actual de `main`.
- Las licencias se leyeron de metadatos GitHub (Apache-2.0); no se inspeccionaron todos los archivos, avisos de copyright, dependencias o restricciones de marcas de los repos de referencia.
- `pushedAt` y metadatos son una fotografía del 2026-12-31 UTC y pueden cambiar. No se verificó un commit/tag concreto para cada mecanismo, ni se ejecutaron esas aplicaciones.
- Se inspeccionó `request_feature.yml` mediante API y la lista de etiquetas; la checklist de “Ready for triage” es una ampliación de propuesta, no una sección literal de la plantilla. Jarvis debe validar la fecha/identidad y marcar su casilla solo tras revisión real.
- Los números de aceptación son objetivos propuestos para negociar, no resultados existentes. La viabilidad térmica, sensores disponibles, perfiles, ETA y soporte real de CSV/XML deben verificarse en dispositivos y esquemas concretos.
- No se verificó Kototoro para novelas o video y deliberadamente no se deriva de esos medios ninguna propuesta de Shinku.
- Ningún issue se abrió, comentó, editó o cerró; no hubo commit/push.

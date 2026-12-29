# Borrador de issue — Propuesta nº 7 (para Kototoro-app/Kototoro)

**Título exacto:**
`[Feature] Global pixel/GPU memory budget for large WebP/other-format pages (bounded like the PNG/JPEG region path)`

**Etiqueta sugerida:** `enhancement`
**Estado:** borrador para aprobación del dueño. No publicado.

---

## Describe your suggested feature

This is a gap **Kototoro's own documentation already declares**: the shared memory discipline covers PNG/JPEG long pages (file-header sizing, region tiling, a 2 MiB per-tile output budget, at most two concurrent decode tasks), but for large WebP and other formats the project notes that codec-internal temporary memory and a **global pixel/GPU budget are still to be verified and controlled** (`CLAUDE.md:594`). I propose closing exactly that: a global, enforced pixel/GPU memory budget for large non-region-decodable pages, mirroring the bounds the PNG/JPEG path already honours, with measurement fixtures before/after.

### What exists today (measured on 1e6857c, accessed 2026-12-29)

- Project-declared pending item: `CLAUDE.md:594` — «大 WebP 等格式暂以降采样保留兼容，codec 内部临时内存与全局像素/GPU 预算仍待验证和控制» (large WebPs currently kept compatible via downsampling; codec-internal temporary memory and the global pixel/GPU budget still need verification and control).
- Existing bounded geometry: `reader-core/src/commonMain/kotlin/org/skepsun/kototoro/reader/core/ImageDecodeSize.kt:6` — `ImageDecodeSize.resolve(...)` caps output pixels/dimension (e.g. 4,194,304 px / 16384) shared across platforms; tiling policy in `…/reader/image/TilePolicy.kt:26`; unit tests at `reader-core/src/jvmTest/…/ImageDecodeSizeTest.kt:6`.
- AVIF/JXL handling already exists broadly in-tree today (decoders + lifecycle tests under `app/src/androidTest/…/core/image/`), so this proposal is **not** «add AVIF/JXL support» — it is the missing global budget across the formats that lack cheap region decoding.

### Proposal

1. **One global budget, stated numbers**: a single shared budget (live decoded pixels + GPU-imported textures) enforced at the decode/import boundary in `reader-core`/platform adapters — e.g. «N MiB of decoded pixels and at most 2 concurrent large-page decodes», reusing the existing 2-task discipline rather than inventing a parallel one. Exact constants justified by measurement in the PR, not picked here.
2. **Band/tile fallback for non-region formats**: where a codec cannot region-decode, decode sequentially in bounded bands and recycle immediately, so peak memory matches the PNG/JPEG region path; exceeding the budget degrades to today's downsampled compatible path **with a diagnostics note**, never an OOM.
3. **Prefetch parity**: pages under the budget participate in preload with the same ahead-count semantics as JPEG pages (no format-based behaviour fork).
4. **Measurement gate**: the implementing PR attaches before/after peak-heap (or pixel-accounting) numbers on giant-strip fixtures (≥16,000 px tall WebP and at least one AVIF/JXL control) — the budget ships with its evidence, per the project's «performance first» rule. No new dependency without APK-size justification (CONTRIBUTING).

### Out of scope

- New codecs/formats. GPU super-resolution quality work. Changing the PNG/JPEG region path's existing bounds.

### Acceptance criteria

- [ ] Fixture: a ≥16,000 px WebP strip decodes with peak live pixels ≤ the stated budget (asserted in test or benchmark output attached to the PR).
- [ ] Budget exhaustion degrades to the compatible downsampled path and records a diagnostics entry — reader never crashes on the fixture set.
- [ ] PNG/JPEG behaviour unchanged (existing `ImageDecodeSizeTest` + reader tests green).
- [ ] Budget constants live in one shared place (`reader-core`) — Android/desktop/iOS adapters consume, not redefine.

### Verification

- `./gradlew :app:compileDebugKotlin`
- `./gradlew :reader-core:jvmTest --tests "*ImageDecodeSize*"` (existing + new budget tests)
- `./gradlew :app:testDebugUnitTest --tests "*Tile*" --no-daemon` (reader tiling regressions)

### Duplicate check (2026-12-29)

`gh issue list -R Kototoro-app/Kototoro --state all --search "pixel budget GPU" --limit 10` → **0 results**. The item is tracked in project documentation (`CLAUDE.md:594`) but has no open issue — this proposal converts that declared pending item into one.

### Known limits

Codec-internal temporary allocations cannot be fully governed from Kotlin; the proposal bounds what the app controls (live pixels, concurrency, band recycling) and measures the rest honestly rather than claiming total control.

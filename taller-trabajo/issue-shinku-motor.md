## Summary

A static pass over the page path of the reader (`TachiyomiImageDecoder.kt`, `ReaderPageImageView.kt`, `PagerPageHolder.kt`, `PageLoader`/`ChapterLoader`) found 9 places where memory or time is spent more than once. This is a **measurement proposal, not a claim of numbers**: I could not build `:app` in my environment (the Gradle daemon does not start there: 1.982 MB of RAM), so every expected gain below is a hypothesis with how to measure it, and no X-factor is promised.

App version: 2.8.9 (159), `main`. Platform: Android, arm64.

## Findings, each with its line

**Memory**

1. `TachiyomiImageDecoder.kt:199-210` - the fallback path decodes the **whole page** (`fullBitmap`) and then slices it into strips: peak = full page **+** all strips. *Hypothesis:* recycling each strip source as it is copied (or decoding by regions when possible) lowers the peak to ~1 strip + 1 page. *Measure:* macrobenchmark memory + `dumpsys meminfo`.
2. `TachiyomiImageDecoder.kt:95-105` - RGBA bitmap and its HARDWARE copy are alive at the same time before the first is recycled. *Hypothesis:* decode directly into HARDWARE where the format allows it. *Measure:* peak native heap with `Debug.getNativeHeapAllocatedSize()`.
3. `TachiyomiImageDecoder.kt:255` - `MAX_PAGE_BYTES = 128 MB`. For a 2.000 px wide page this allows strips of ~4 MB and a whole page of tens of MB. *Hypothesis:* a budget based on view width × visible height × 4 lowers the peak with no visible loss. *Measure:* screenshots for quality + meminfo.
4. `ReaderPageImageView.kt:408-447` - SubsamplingScaleImageView uses the default tile size (512). *Hypothesis:* a larger tile (1024) means fewer decodes per visible page at the cost of memory per tile. *Measure:* macrobenchmark, both values.
5. Coil (`TachiyomiImageDecoder`) and SSIV (its region decoder) are **two decode paths**: for large pages there can be two live representations. *Hypothesis:* routing a page through one path only reduces memory. *Measure:* meminfo before/after.

**Time / jank**

6. `TachiyomiImageDecoder.kt:257` - `Semaphore(1)` serialises all strip decodes: the next page waits for the previous one. *Hypothesis:* 2 permits (with a measured memory cap) reduce next-page latency. *Measure:* next-page latency in a macrobenchmark, 1 vs 2.
7. `TachiyomiImageDecoder.kt:228-241` - `isApplicable` opens the source twice per page (image type and Cbz cover detection). *Hypothesis:* one shared `peek()` saves one open per page; at 100.000 entries that I/O adds up. *Measure:* microbenchmark of `isApplicable`.
8. `PagerPageHolder.kt:81-82` - two pages are preloaded in parallel (`loadJob` + `extraLoadJob`). With the decoder's `Semaphore(1)` the second waits anyway. *Hypothesis:* on low-RAM phones 1 page is enough. *Measure:* latency + meminfo with 1 vs 2.

**What is already right (do not touch)**

9. Jobs are cancelled on release (`PagerPageHolder.kt:91-93`), chapter preloading runs on IO (`ReaderActivity.kt:1709`), and strips are immutable and uploaded to the GPU only when drawn (`StripsImage`).

## What I can offer

- The exact line references above are from `main` @ `19121ebc`'s family (2.8.9).
- I can prepare the test benches (macrobenchmark module) as a design document, or as code in my own clone, if you want them.
- I am **not** sending a PR: this is a report. If you want code, I will prepare it in my clone only.

## Summary

This is the long-form version of the four points in #69, re-measured today against `main`
(`67434a0`, 2026-11-28) rather than against a copy, and with the parts that had gone stale removed.
Two of my earlier statements were wrong and are corrected here explicitly.

**What I got wrong, first:**
- I wrote "0 CI runs in the whole history". The correct numbers are **237 runs total**, of which
  **4 belong to the `CI` workflow**, **all 4 on branches (`research/…`, `feed-cap-i18n`), all 4
  failed**, and **0 on `main`**. The "0" was my fork's counter, not yours.
- Twice-repeated claim "six branches 8–19 days behind": **stale**. The repository now has
  **one branch, `main`**. That point is withdrawn.

## 1 · The only job that runs tests is wired to a branch that does not exist

| workflow | trigger | reality |
| :--- | :--- | :--- |
| `build_push.yml` (contains `testReleaseUnitTest`) | `push: branches: [release]` | **no `release` branch exists** → never run |
| `build_check.yml` (`CI`, `Build app`) | pull requests | runs only on PRs; last one 2026-11-20 |
| `deploy-docs.yml` | push to `main` | runs, but it only builds docs |

So a push to `main` reaches **no** test job. The fix is two lines in `on:` — but see point 2, which
must come first.

## 2 · `spotlessCheck` fails, and it fails in `:data`, not in `:app`

I no longer have to infer this from formatting proxies: the log of run `44744820098` says it.

```
> Task :data:spotlessKotlinCheck FAILED
> The following files had format violations:
>   Violations also present in 15 other files.
> BUILD FAILED in 3m 22s
```

**16 files**, and the block is `:data`. `build_check.yml` runs `./gradlew spotlessCheck
assembleDevDebug` as its **first** command, so wiring `main` to CI before fixing this would only
produce a red check that hides the tests — which is exactly the state we want to leave.

*What I could not do and am not claiming:* I could not reproduce the violation list locally. My
`./gradlew spotlessCheck` attempt was killed by my environment before finishing, so **the 16-file
count is from your CI log, and the file-by-file list is not something I have.** Saying "run
`spotlessApply`" is safe; saying "these 16 files are the ones" would not be.

## 3 · `baseline-prof.txt`: 33.494 lines that belong to library code

```
$ wc -l app/src/main/baseline-prof.txt   →  33494
first rule                              →  L_COROUTINE/_BOUNDARY;
```

A baseline profile generated from real use of ShinKu starts in `com/shinku/…`, not in
`_COROUTINE/_BOUNDARY`. The consequences of shipping a baseline that was never regenerated are
measurable rather than dramatic: the profile compile step spends time on rules that never match, and
the AOT compilation it is supposed to steer does not cover the app's own hot paths.

*Correction to my own earlier framing:* I had described this as "Komikku's file, 94 % of its
classes do not exist". I have not re-measured that 94 % today, so I am dropping the number and
keeping only what I can show: the size and the first rule.

The fix is a tooling task, not a code change: run the macrobenchmark baseline-profile generator on a
release build and replace the file. I have not run it here — a full release build is beyond what my
environment could finish — so I am not proposing a diff for it.

## 4 · Modules: 9 of 12 have no test at all

Measured by counting `*Test.kt` under each module on `main`:

```
app ................ 50      domain ............. 11
core-metadata ......  0      core/common ........  0
data ...............  0      i18n ...............  0
i18n-sy ............  0      macrobenchmark .....  0
presentation-core ..  0      presentation-widget  0
source-api .........  0      source-local .......  0
```

`data` at zero is the one that matters most: it is where the repository and preference wiring lives,
and it is also the module whose formatting currently breaks CI (point 2). `source-api` and
`source-local` at zero means the extension contract has no executable definition of correct
behaviour.

## 5 · 25 files live in a folder that is not their package

Measured on `main`: **1.536 `.kt` files**, **4 without a `package` declaration**, and **25 whose
directory does not end with their package** (excluding two `androidx` shims that are intentional).

Examples, with the package they declare:

```
app/src/main/java/com/shinku/reader/source/AndroidSourceManager.kt   →  eu/kanade/tachiyomi/source
app/src/main/java/com/shinku/reader/source/online/all/MangaDex.kt     →  eu/kanade/tachiyomi/source/online/all
app/src/main/java/com/shinku/reader/exh/assets/ehassets/exh/__Assets.kt  →  com/shinku/reader/exh
```

*Correction:* I earlier said "27 files / 25 with no apparent reason". The count of 25 stands; the
"27" was double counting. This is a hygiene issue, not a bug — it costs nothing at runtime and
costs time when navigating. Worth doing once, in a single mechanical commit, or not at all.

## 6 · The reader: three costs inside the page path

Unchanged from #69 and the one I would prioritise last **only because** it is the riskiest to
change: `ImageUtil.kt:288` decoding without `BitmapFactory.Options`, six `JPEG 100` re-encodes, and
no cache of the transformation. Everything I said there I stand behind.

## What I have not done

- No branch, commit or PR in this repository. Everything is in my copy.
- No release build, so no baseline-profile diff and no measured APK impact.
- No device trace for the reader costs.
- I have not touched the 16 files with format violations, on purpose: `spotlessApply` on `main` is a
  mechanical commit that deserves to be its own change, reviewed as such.

If any single point above is worth splitting into its own issue so it can be tracked separately,
say which and I will do it — but I would rather not open six issues where one measured report
suffices.

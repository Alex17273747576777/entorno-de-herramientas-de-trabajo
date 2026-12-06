# `:data` and `:core:archive` have no tests at all, and CI never looks at them

**Type:** testing · **Priority:** high for `:core:archive` (it holds the Zip Slip guard), medium for `:data`
**Measured on:** `main` @ `04ac7a2`, 2026-12-05
**Language:** English, following the repository's working language (see `00-INDICE.md`)

---

## What I measured

I counted test sources per module in a `--depth 1` clone, one `find` per module:

| module | `src/test` | `src/androidTest` |
|---|---|---|
| `app` | 127 | 5 |
| `domain` | 5 | 0 |
| `core/common` | 1 | 0 |
| **`data`** | **0** | **0** |
| **`core/archive`** | **0** | **0** |
| the other 14 modules | 0 | 0 |

```
cd project-nox-app
for m in $(sed -n 's/^include(":\(.*\)")$/\1/p' settings.gradle.kts); do
  printf '%-20s %s\n' "$m" "$(find "${m//://}"'/src/test' -name '*.kt' 2>/dev/null | wc -l)"
done
```

Only **three** modules have tests worth running, and `.github/workflows/build.yml` runs exactly those three by
name. `data` and `core/archive` are not in that list, and they have nothing to run anyway.

## Why these two and not the other twelve

The other twelve are either resource-only (`i18n*`, `flagkit`, `branding`), generated bindings (`dbnet-native`),
or thin wrappers (`telemetry`, `presentation-widget`). `data` and `core/archive` are different:

- **`data`** is the repository implementation layer between `domain` and the database/network: preferences,
  library storage, downloads. It is where a bad migration or a wrong default *persists* — a bug that reaches
  `app` only after it has already been written to disk.
- **`core:archive`** holds backup/restore and the **Zip Slip guard** that PR #30 introduced. A security guard
  without a test is a guard that the next refactor can remove silently: nobody would notice until an archive
  with `../../` entries is opened.

## What I ask for (each one is independently mergeable)

1. **`core:archive` — the Zip Slip test first.** Build an in-memory archive with an entry named
   `../../escaped.txt`, run the restore path against a temporary directory, and assert that (a) it throws or
   refuses, and (b) **no file is created outside** the target directory. That second assertion is the one that
   matters: an implementation can throw *after* writing.
2. **`data` — one test per repository that has a default.** Not coverage for coverage's sake: pick the three
   places where a wrong value would be written to disk (preferences defaults, library flags, download queue
   state) and pin the current behaviour with a test that fails if someone changes it by accident.
3. **Make the omission visible.** Add a step to `build.yml` that lists every module with `src/test` files and
   fails when one of them produced no test results — the same idea as `scripts/comprobar_tests.py` in Kisara,
   which caught exactly this class of silent hole.

## Acceptance criteria

- `:core:archive` has a test that fails if the Zip Slip guard is removed (verify by deleting the guard locally
  and watching the test go red).
- `:data` has at least three tests over persistence defaults.
- A CI step fails when a module with test sources runs nothing.

## What I did not do

I have **read-only access** to this repository (`pull` only), so these are drafts for whoever can open and merge
them. I have not compiled the project: everything above is file counts and `settings.gradle.kts`, both
reproducible with the command shown. Anything that needs a build is written as a criterion, not as a claim.

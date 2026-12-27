## What happens

With two anime repositories carrying the same package, the extensions screen shows that extension
**twice**, and there is no way to tell which one you are installing.

## The cause, in the current tree

The deduplication exists, but its key is `(packageName, signature)`:

```kotlin
// ExtensionManager.kt — setAvailableExtensions
availableExtensionListFlow.value = extensions
availableExtensionsMapFlow.value = extensions
    .groupBy { it.pkgName to normalizeSigningKey(it.signingKeyFingerprint) }
    .mapValues { (_, listings) -> listings.maxWith(versionComparator) }
```

If the two repositories sign with **different keys**, the two entries get different keys and both
survive the `groupBy`. That is deliberate for the update check — an update is only valid if the
signature matches — but it is wrong for the **browse** list, where the two rows are one package to
the user.

## Verified today on `preview` (`867d3970`)

`GetExtensionsByType.kt` builds the lists that the screen consumes:

```
:40   val (updates, installed) = _installed ... .partition { it.hasUpdate }
:55   val available = _available
:56       .filter { extension ->
:57           val extKey = normalizeSigningKey(extension.signingKeyFingerprint)
:58           val extRepoUrl = extension.repoUrl.substringBefore("/index.min.json").removeSuffix("/")
:59           _installed.none { it.pkgName == extension.pkgName &&
:61               it.signatures.any { sig -> normalizeSigningKey(sig) == extKey } } &&
:63           _untrusted.none { ... } &&
:65           contentWarningLevel.allowsDiscovery(extension.contentWarning) &&
:66           extRepoUrl !in hiddenRepos
```

Two honest observations, because this changes the diagnosis:

1. **The filter is good news I have to correct myself on.** `:59-62` already hides an available
   entry when it is installed **with the same signature**, and `signatures.any { }` is the right
   predicate (any matching signature counts). So the "installed and available at the same time"
   case is mostly handled here. I originally wrote this issue broader than the code supports.
2. **The duplicate that survives is between two *available* rows, not between available and
   installed.** Because the key includes the signature, two repositories signing the same package
   differently produce two rows in `available`, both pass `:59` (neither is installed with that key),
   and the language lists show both. That is the actual defect, and it lives in
   `ExtensionManager.setAvailableExtensions`, not in this filter.

## Measurable goal

- With the two repositories added, each language list shows **one** row per `pkgName`.
- Where two listings exist, there is a visible way to choose the repository, and the choice is
  remembered.
- Installing from the chosen repository is impossible to confuse with the other one: if the
  signatures differ, the install screen says so before installing.
- The tiebreak between two listings with the same `versionCode` is deterministic and does not depend
  on the order in which the index was fetched.

## Variants

### A — deduplicate by package in the **browse** list, signature as tiebreak

Publish a second, browse-only list grouped by `pkgName`, keeping the `(pkg, signature)` map for the
update check, where signatures genuinely matter:

```kotlin
availableExtensionListFlow.value = extensions
    .groupBy { it.pkgName }
    .map { (_, listings) -> listings.maxWith(versionComparator) }
```

*Advantages:* one row per package, and the update path is untouched — the safest change to make
first. *Limits:* it hides that two repositories disagree on the signing key, which is information
the user may need. *Risks:* if the two listings have different `versionCode`s, the largest wins and
the "other" repository silently disappears from the list.

### B — one row with an indicator and a chooser

Same dedup, but the row carries "2 sources" and opens a small sheet to pick which repository;
the choice persists per package.

*Advantages:* nothing is hidden, and the user learns something true. *Limits:* new UI, new
persisted preference, more surface to test. *Risks:* more code in a screen that already handles
search, NSFW filter, downloads and selection.

### C — refuse to browse a package whose signature conflicts with an installed one

Do not show a second row at all; show the installed one, marked as conflict.

*Advantages:* least ambiguity, no new UI. *Limits:* it hides a real, installable extension.
*Risks:* the user cannot install the version they actually want.

My recommendation is **A now, B later**: A is the one change that removes the duplication without
touching the update logic, and it is reviewable in a few lines. But this is your decision, not mine.

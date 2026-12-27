**A correction to my own draft, first.** I had this written up as "the update runs on the main
thread". That is false, and I would rather delete my own sentence than have you check it and find
it wrong: `ExtensionInstaller.kt:47` is `private val scope = CoroutineScope(Dispatchers.IO)`, and
`ExtensionsScreenModel:204` wraps each update in `screenModelScope.launchIO { }`. The downloads
are already off the main thread.

The real problem is narrower and easier to measure: **`updateAllExtensions()` starts one job per
pending update, with no concurrency limit.**

```kotlin
// ExtensionsScreenModel.kt:190
fun updateAllExtensions() {
    screenModelScope.launchIO {
        state.value.items.values.flatten()
            .map { it.extension }
            .filterIsInstance<Extension.Installed>()
            .filter { it.hasUpdate }
            .forEach(::updateExtension)      // :194  ← a job each, not one at a time
    }
}

// :204
fun updateExtension(extension: Extension.Installed) {
    screenModelScope.launchIO {
        extensionManager.updateExtension(extension).collectToInstallUpdate(extension)
    }
}
```

If 180 extensions have a pending update, that is 180 APKs downloading at once, through the same
`httpClient` and the same `Dispatchers.IO` pool, each writing into `context.cacheDir`
(`ExtensionInstaller.kt:70`) and each starting an install intent
(`installApk`, `ExtensionInstaller.kt:87`). There is no `Semaphore`, no `Mutex`, no `awaitAll`.

**Why this produces the freeze the reports describe**, stated as a hypothesis and not as a
measured fact: the frame drop is not the download itself, it is the *bookkeeping* — 180 jobs each
emitting `InstallStep` into `activeSteps`, each triggering a recomposition of the same list, plus
N concurrent package-installer dialogs. On the low-end devices where this is reported, that is a
main-thread storm even though every individual job is on IO.

**What I did not measure and will not claim:** I have no device trace for this project. I have not
counted how many extensions a typical user has pending, and I have not reproduced the freeze. What
I *can* show is that there is no concurrency limit in the code above; the consequence is reasoning,
not a measurement.

Three options, and I would not pick without you:

1. **Bound the concurrency** — a `Semaphore(3)` around the per-extension body in `:194`, or replace
   `forEach` + `launchIO` with a serial `for (item in list) { updateExtensionAndWait(item) }`.
   One-line-ish, keeps the UI semantics, removes the storm. This is what I would do.
2. **One job, sequential, with progress** — same as above but the caller is a single coroutine that
   updates a counter, so the dialog can say "7 of 180" instead of showing 180 spinners. More honest
   to the user, a bit more code.
3. **Queue it in a WorkManager job** — best for "update overnight", worst for interactive use;
   it changes what the button means.

The measurable goal is simple: **with N pending updates, peak concurrent downloads is
`min(N, limit)`, and the screen does not recompose more than once per finished extension.** If that
can't be observed in a test, at minimum the limit should be a named constant so it is reviewable.

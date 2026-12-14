Here is what the current code actually has, measured on `main` (ShinKu 2.8.9), so the request can be split into what exists and what is missing:

**Three of the four pieces already exist:**

1. **The sync engine**: `SyncManager` (`app/src/main/java/com/shinku/reader/data/sync/`) already handles library and history sync.
2. **The WebDAV backend**: it is already one of the sync services in settings (`SyncPreferences`, `app/src/main/java/com/shinku/reader/domain/sync/SyncPreferences.kt`).
3. **A lifecycle hook**: `App` is a `DefaultLifecycleObserver` and registers `ProcessLifecycleOwner` (`App.kt:135`). It already overrides `onStop` (`App.kt:292`).

**What is missing:**

- **A fifth trigger.** `SyncTriggerOptions` (`data/sync/models/SyncTriggerOptions.kt`) has exactly four: `syncOnChapterRead`, `syncOnChapterOpen`, `syncOnAppStart`, `syncOnAppResume`. There is no `syncOnAppStop`, and `App.onStop` today only calls `SecureActivityDelegate.onApplicationStopped()` (`App.kt:293`).
- **A restore-on-open policy** that decides what wins when the local library changed while offline.

**One caution from the code, not from opinion:** on `ON_STOP` Android gives seconds, not minutes. An upload started there can be cut in the middle and leave a partial backup on the server. A safer design is the one I would suggest: **on stop, only mark that there are pending changes; on start/resume, compare with the server and upload or merge before applying.** That reuses `syncOnAppStart`, which already exists and is off by default (`SyncPreferences.kt:98`).

I have not run any of this: my environment cannot build `:app` (it runs out of memory), so this is a reading of the code, not a tested patch. If a code change is wanted, it would be a small PR against `preview` with the test for the "closed with no network does not lose data" case.

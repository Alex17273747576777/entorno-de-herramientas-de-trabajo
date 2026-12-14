**Resolved, confirmed by the app owner: the Flutter builds option installs after clearing the Gradle cache.**

The fix that worked on this phone: delete the Gradle cache and install the Flutter builds again from AntiGem. That matches the diagnosis above: the "hang" was stale cache / lock contention, not Flutter itself (it runs in 2.9 s once the cache is clean).

Environment limits that remain and are unrelated: Google's `platform-tools` / `aapt2` are x86_64 (cannot run on aarch64), and Gradle's single-use daemon does not start in the app's sandbox because the project asks for -Xmx4096m on a phone with 3.8 GB RAM in total.

Leaving this open for the maintainers to close.

**Correction, with evidence: Flutter works. My earlier report was a false positive, and the maintainer was right.**

After more measurement, I have to correct what I said above. I am leaving it visible on purpose instead of deleting it.

What was actually happening:

1. **The first `flutter` run builds the flutter tool.** That takes a long time, and my timeouts (150 s, 280 s, 550 s) killed it while it was working.
2. **My parallel and detached attempts then waited forever on `bin/cache/lockfile`** (`flock`). That looked like a hang, but it was lock contention caused by my own attempts.
3. With no contention, `flutter --version` returns in **2.9 s**: `Flutter 3.50.3 · Dart 3.14.3`.

I also found and fixed why `flutter doctor` said "Unable to locate Android SDK" even with `ANDROID_HOME` set, in the container SDK:

- `adb` was missing: installed Ubuntu's arm64 `adb`.
- `build-tools` was missing: Flutter's own `AndroidSdkVersion` requires it (it returns no SDK version when there are no build-tools). Installed Ubuntu's arm64 `aapt` as `build-tools/30.0.0/aapt`.

Result now, inside the container:

```
[✓] Flutter (Channel stable, 3.50.3)
[✓] Android toolchain - develop for Android devices (Android SDK version 30.0.0)
[✓] Connected device (1 available)
[✓] Network resources
• No issues found!
```

So: no PATH is needed in your phone, as you said, and my "hangs" was my fault. Sorry for the noise.

Still real environment limits (measured, not part of this bug): Gradle's single-use daemon does not start in this sandbox (it requests -Xmx4096m and the phone has 3.8 GB RAM in total; it does not complete even with 768m), and Google's `platform-tools` / `aapt2` binaries are x86_64, so they cannot run on aarch64.

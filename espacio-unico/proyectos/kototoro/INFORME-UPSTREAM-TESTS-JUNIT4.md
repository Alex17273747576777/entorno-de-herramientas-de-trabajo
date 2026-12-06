### Brief summary

`app/build.gradle:225` enables `useJUnitPlatform()`, so only JUnit 5 tests are discovered. There
are **23 test files under `app/src/test` that import `org.junit.Test`** (JUnit 4), and no
`junit-vintage-engine` on the test runtime classpath. The runner does not fail on them — it
silently does not run them.

Measured on `devel` (`b762f51`):

```
app/src/test, files total ........................ 710
files importing org.junit.Test (JUnit 4) ......... 23
junit-vintage / robolectric in libs.versions.toml   absent
```

This matters more than the count suggests: when those 23 files are forced to run, **two of them
fail**. They have been failing for as long as they have been skipped, and nothing reported it,
because the suite was green. A suite that is green because it did not run is the worst state to
be in — it looks like coverage and is not.

`AGENTS.md:69` states "Unit tests use JUnit Platform (`useJUnitPlatform()`)". That is true as
written and is exactly why the 23 files went unnoticed: the project convention is documented from
the build file, and the 23 files contradict it without anyone noticing.

The fix I tested in my own copy, and which I am *not* pushing:

```kotlin
// app/build.gradle, testOptions.unitTests.all
testRuntimeOnly(libs.junit.vintage.engine)
```

With that single line the 23 files are discovered and the 2 failures surface. The engine is the
declared, supported way to run JUnit 4 tests on the JUnit 5 platform, so this isn't a workaround —
but it *does* mean adopting two test styles at once, and I would rather the maintainer choose
between:

1. **add `junit-vintage-engine`** — one line, the 23 files run immediately, 2 failures to fix;
2. **migrate the 23 files to JUnit 5** — more work, one style afterwards, no new dependency;
3. **delete the 23 files** — only if they are dead, and I have not established that; two of them
   fail, which means they are reaching real code.

I have not chosen for you, and I have not measured how much the 23 files cover — only that they
exist, are skipped, and that two fail.

### Steps to reproduce

```
./gradlew :app:testDebugUnitTest     # green; 23 files never load
# add junit-vintage-engine, then:
./gradlew :app:testDebugUnitTest     # 2 failures
```

### Device information

Not device-specific; affects any unit-test run.

### Acknowledgements

- [x] I have searched the existing issues and this is not a duplicate.

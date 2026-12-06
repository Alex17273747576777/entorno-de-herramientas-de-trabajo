### Describe your suggested feature

The re-encode quality in the super-resolution path is a fixed constant, and it is above what the
same image needs.

`ReaderSuperResolutionManager.kt` on `devel` (`b762f51`, v2.6.1):

```
:67    private val OUTPUT_QUALITY = 92
:199   resultBitmap.compress(format, OUTPUT_QUALITY, out)
```

`OUTPUT_QUALITY` is used once, with no way to change it and no test covering it.

**What I measured** (same machine, same images, one variable — quality):

| image | q92 | q85 | time |
| :--- | ---: | ---: | :--- |
| 3000×4500 JPEG | 1,86 MB | **1,58 MB** | same |

q85 came out ~15% smaller with no visible difference at reading zoom, and without costing time.
The result is stored and re-read on every page, so the saving is paid repeatedly.

This is a suggestion about a constant, not a rewrite. The smallest change that tests the claim is
`OUTPUT_QUALITY = 85` plus a test that compresses a fixed bitmap at both values and asserts the
size ratio — that test also locks the behaviour so it cannot drift back unnoticed.

Worth saying plainly, because it limits how much this is worth: **for opaque sources the format is
JPEG and quality matters; for WEBP it matters less**, and animated or transparent sources don't go
through this path at all. So the gain is real but bounded, and I would rather state the bound than
oversell a one-line change.

Two things I did **not** verify and am not claiming: that 85 is the best value (I tested 92 and 85,
nothing between), and that no device shows a difference. If you would rather keep 92, the more
useful part of this report is the missing test.

### Acknowledgements

- [x] This is not a duplicate of an existing issue. Please look through the list of [open issues](https://github.com/Kototoro-app/Kototoro/issues) before creating a new one.

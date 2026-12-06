## First, a correction that shrinks this issue

I had this written as "Hide in library only works in the catalogue: it is applied in one file". I
checked it against the current `preview` tree and it is **partly wrong**, so here is the corrected
version.

The preference is **global**, not per source:

```kotlin
// SourcePreferences.kt:108
fun hideInAnimeLibraryItems() = preferenceStore.getBoolean(
    "browse_hide_in_anime_library_items",
    false,
)

// SettingsBrowseScreen.kt:48 — exposed in Settings → Browse
pref = sourcePreferences.hideInAnimeLibraryItems(),
```

and the English label is `pref_hide_in_library_items` → `"Hide entries already in library"`
(`i18n/.../base/strings.xml:951`).

## What is still true, and is the actual issue

`preview` reads that preference in exactly **one** place:

```
$ git grep -c "hideInLibrary" preview -- "*.kt"
app/src/main/java/eu/kanade/tachiyomi/ui/browse/source/browse/BrowseSourceScreenModel.kt:2
```

```kotlin
// BrowseSourceScreenModel.kt:181
private val hideInLibraryItems = sourcePreferences.hideInAnimeLibraryItems().get()
// :209
.filter { !hideInLibraryItems || !it.value.favorite }
```

So the filter is applied in the **source catalogue pager** and nowhere else — not in
`SourceSearchScreen` (search results across sources, `:145` passes `favoriteIds` for display but
does not filter), not in the migration search, not in the feed.

**The question this raises, stated honestly:** is that intended? A global setting labelled "Hide
entries already in library" reads as a promise about *every* place a source listing appears. If it
is intentionally scoped to the catalogue, then the wording is what should change, not the code, and
this issue becomes a documentation fix — which is a much smaller change and I would not object to it.

The two readings cost very different amounts:

- **If the wording is wrong:** rename or scope the setting ("Hide entries already in library in the
  source catalogue"). One string, no logic, no risk.
- **If the behaviour is wrong:** apply the same `.filter` in `SourceSearchScreen`'s pager, next to
  `state.favoriteIds`. Small, but it touches a screen where "hide" is more surprising — in search,
  a user is often looking *for* a title they already have, to check the source has it.

Which is why I am not proposing the second one as a patch. The honest version of this issue is a
question with a measured scope: **the setting is global, the enforcement is one screen.**

## Measurable goal

State the intended semantics in the issue, then make code and label agree:

- If global: searching a source with the setting on does not show titles already in the library.
- If catalogue-only: the label says so, and `git grep hideInLibrary` staying at one file is the
  documented contract rather than an accident.

I have no strong preference between them — both are defensible, and this is the kind of decision
that belongs to whoever sets the product direction. I only ask that it stops being accidental.

# Censo Miyomi ampliado — solo manga y cómic — 2026-12-31

**Alcance:** aplicaciones del snapshot Miyomi del 2026-12-29 cuyo tipo declarado contiene `Manga`, `Comics` o `Webtoon`; se cuentan 120 fichas distintas (algunas con más de un tipo). “Solo-manga” define el ámbito de análisis: las funciones de anime o novelas no se consideran elegibles para esta recomendación. No se evalúan novelas ligeras, novelas visuales ni vídeo. Sin commit/push.

## Resumen ejecutivo

- El inventario local congelado contiene **191** apps; **120** entran al filtro manga/cómic. Entre ellas: 83 tienen fecha de último release en la captura; 37 no. Estas cifras describen el snapshot, no el estado vivo al 31-dic.
- Veredictos: candidatas de integración para explorar con ShinKu: **Aidoku, Komga/Kavita, Suwayomi** (tres propuestas de interoperabilidad en fase de descubrimiento, ninguna integración confirmada). Excluidas del alcance manga: **71** fichas sin tipo manga/comics/webtoon en el snapshot; no se detallan porque el filtro es explícito.
- No se puede afirmar conteo exhaustivo por canal GitHub: el API de Miyomi devolvió HTTP 403 desde el entorno; la página pública y las páginas individuales son accesibles, pero no se inspeccionaron 120 releases/tag lists una por una. Para cada ficha se conserva versión/fecha del snapshot y se separa de canal confirmado.

## Canales y versión en snapshot

Canal es atributo de publicación, no sinónimo de antigüedad ni de versión. La única señal disponible masivamente en el CSV es el texto de versión: sufijos beta/alpha/nightly se etiquetan como indicio textual; un número sin sufijo **no demuestra** que GitHub lo marque como latest stable. No se observó ningún nombre de canal `dev` inequívoco en ese campo. `preview` y `stable` requieren confirmación en releases/tags por repo. Conteo de indicios en la captura: beta 3, alpha 1, nightly 1, preview 0 explícito; 94 cadenas de versión sin sufijo prerelease (canal stable **no confirmado**); 21 versiones vacías. Por canal GitHub confirmado: stable 0, preview 0, beta 0, alpha 0, dev 0 y nightly 0; los seis están **desconocidos**, porque no se inspeccionaron sus etiquetas/releases de forma exhaustiva.

## Inventario filtrado (captura Miyomi 2026-12-29)

Versión y fecha son valores publicados por Miyomi en la captura; “reciente” no implica canal estable. La actividad y licencia de terceros no se infieren desde esa captura. `tipos` conserva el alcance declarado.

| App | Tipos (Miyomi) | Plataforma | Versión reportada | Release reportado | Canal verificable | Repo/GitHub | Licencia app | Actividad actual |
|---|---|---|---|---|---|---|---|---|
| Aidoku | Manga | iOS;macOS;iPadOS | v0.8.4 | 2026-09-03 | sin sufijo prerelease (no confirma stable) | [Aidoku/Aidoku](https://github.com/Aidoku/Aidoku) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| AL-Chan | Anime;Manga | Android | v2.1.3 | — | sin sufijo prerelease (no confirma stable) | [zend10/AL-chan](https://github.com/zend10/AL-chan) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| AniDash | Anime;Manga;Light Novel;Multi | Android;macOS | v3.3.4 | 2026-10-15 | sin sufijo prerelease (no confirma stable) | [anshdeepofficial1/AniDash](https://github.com/anshdeepofficial1/AniDash) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| AniLabX | Anime;Manga;Light Novel | Android | v5.8_update15 | 2026-09-02 | sin sufijo prerelease (no confirma stable) | [AniLabX/AniLabX](https://github.com/AniLabX/AniLabX) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Animetail | Anime;Manga | Android | v0.19.5.1 | 2026-08-05 | sin sufijo prerelease (no confirma stable) | [Animetailapp/Animetail](https://github.com/Animetailapp/Animetail) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Animite | Manga;Light Novel;Anime | Android | v0.6.3-alpha01 | 2026-09-20 | alpha indicado en versión | [imashnake0/Animite](https://github.com/imashnake0/Animite) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Aniyomi | Manga;Anime | Android | v0.18.1.2 | 2026-09-14 | sin sufijo prerelease (no confirma stable) | [aniyomiorg/aniyomi](https://github.com/aniyomiorg/aniyomi) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| AnymeX | Anime;Manga;Light Novel | Android;iOS;Windows;Linux;Mac;Web | v3.0.4 | 2026-09-20 | sin sufijo prerelease (no confirma stable) | [RyanYuuki/AnymeX](https://github.com/RyanYuuki/AnymeX) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Ascent Browser | Manga | Android | — | — | desconocido | sin repo publicado | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Atahon | Manga | Android | v0.5.0 | 2026-05-24 | sin sufijo prerelease (no confirma stable) | [diogorainhalopes/atahon](https://github.com/diogorainhalopes/atahon) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Boundless Reader | Manga;Light Novel | Android;iOS;Windows;macOS | v4.0.3 | — | sin sufijo prerelease (no confirma stable) | [BoundlessReader/BoundlessReader](https://github.com/BoundlessReader/BoundlessReader) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| CDisplayEx | Manga | Android;Windows | — | — | desconocido | sin repo publicado | desconocida (no verificable en lote) | no re-sondeada individualmente |
| chimahon | Manga;Light Novel;Anime | Android | v1.6.2 | 2026-09-28 | sin sufijo prerelease (no confirma stable) | [Chimahon/chimahon](https://github.com/Chimahon/chimahon) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| ComicRack CE | Manga | Windows | — | 2026-08-25 | desconocido | [maforget/ComicRackCE](https://github.com/maforget/ComicRackCE) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| DailyAL | Anime;Manga | Android | 2026.2.5+107 | — | sin sufijo prerelease (no confirma stable) | [JICA98/DailyAL](https://github.com/JICA98/DailyAL) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Dantotsu | Manga;Anime | Android | v3.2.2+9136cb7 | 2026-10-10 | sin sufijo prerelease (no confirma stable) | [itsmechinmoy/dantotsu-updater](https://github.com/itsmechinmoy/dantotsu-updater) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Dartotsu | Manga;Anime;Light Novel | Android;iOS;Windows;Mac;Linux | — | 2026-07-24 | desconocido | [aayush2622/Dartotsu](https://github.com/aayush2622/Dartotsu) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| DropSauce | Manga;Light Novel | Android | v0.9.1 | 2026-10-15 | sin sufijo prerelease (no confirma stable) | [HuzaifaKhalid1311/DropSauce](https://github.com/HuzaifaKhalid1311/DropSauce) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Editotsu | Anime;Manga | Android | v0.9.5-beta02 | — | beta indicado en versión | [patrykjaki/editotsu](https://github.com/patrykjaki/editotsu) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| EhPanda | Manga | iOS | 3.1.0 | — | sin sufijo prerelease (no confirma stable) | [EhPanda-Team/EhPanda](https://github.com/EhPanda-Team/EhPanda) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Emaki | Light Novel;Manga | Android | V0.5.6 | 2026-09-04 | sin sufijo prerelease (no confirma stable) | [Aatricks/Emaki](https://github.com/Aatricks/Emaki) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Foxlations | Manga;Light Novel | iOS;Android;Windows | v1.2.2+188 | — | sin sufijo prerelease (no confirma stable) | [Foxlations/Foxlations](https://github.com/Foxlations/Foxlations) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Frank Yomik | Manga | — | v0.4.4 | 2026-10-10 | sin sufijo prerelease (no confirma stable) | [akitaonrails/FrankYomik](https://github.com/akitaonrails/FrankYomik) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Free Manga Downloader 2 (FMD2) | Manga;Comics;Webtoon | Windows | 2.0.34.5 | 2025-03-17 | sin sufijo prerelease (no confirma stable) | [dazedcat19/FMD2](https://github.com/dazedcat19/FMD2) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Futon | Manga | Android | v9.8.1 | 2026-10-03 | sin sufijo prerelease (no confirma stable) | [AppFuton/Futon](https://github.com/AppFuton/Futon) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| HakuNeko | Manga;Anime | Windows;Linux;macOS | v6.1.7 | — | sin sufijo prerelease (no confirma stable) | [manga-download/hakuneko](https://github.com/manga-download/hakuneko) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| harbor | Anime;Manga | Windows;macOS | v1.0.1-beta | 2026-11-04 | beta indicado en versión | [HarborCommunity/Harbor](https://github.com/HarborCommunity/Harbor) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| HaruNeko | Manga;Anime | Windows;macOS;Linux | nightly | — | nightly indicado en versión | [manga-download/haruneko](https://github.com/manga-download/haruneko) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| hayai | Manga;Light Novel | Android | 1.0.6 | 2025-04-20 | sin sufijo prerelease (no confirma stable) | [HayaiApp/hayai](https://github.com/HayaiApp/hayai) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Houdoku | Manga | Windows;Mac;Linux | — | 2024-12-17 | desconocido | [xgi/houdoku](https://github.com/xgi/houdoku) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| hyoukan | Manga | Android | v1.25.3 | 2026-10-15 | sin sufijo prerelease (no confirma stable) | [PineappleTwilight/hyoukan](https://github.com/PineappleTwilight/hyoukan) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Ichaival | Manga | Android | v1.11.0 | 2026-08-26 | sin sufijo prerelease (no confirma stable) | [Utazukin/Ichaival](https://github.com/Utazukin/Ichaival) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| InkNest | Manga | Android | 1.5.2 | — | sin sufijo prerelease (no confirma stable) | [p2devs/InkNest](https://github.com/p2devs/InkNest) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| JHenTai | Manga | Android;iOS;Windows;Linux | v8.0.14+328 | 2026-09-09 | sin sufijo prerelease (no confirma stable) | [jiangtian616/JHenTai](https://github.com/jiangtian616/JHenTai) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kaisoku | Manga | Android | v9.8.2 | 2026-10-06 | sin sufijo prerelease (no confirma stable) | [glitch-228/Kaisoku](https://github.com/glitch-228/Kaisoku) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| kaizen-app | Anime;Manga;Webtoon;Comics;Light Novel | — | v3.2.1 | 2026-06-08 | sin sufijo prerelease (no confirma stable) | [serene-brew/kaizen-app](https://github.com/serene-brew/kaizen-app) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kavita | Manga | Web;Windows;Linux;macOS | v0.9.1.4 | — | sin sufijo prerelease (no confirma stable) | [Kareadita/Kavita](https://github.com/Kareadita/Kavita) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kihon | Manga | Android | 2.0.5 | — | sin sufijo prerelease (no confirma stable) | [tbvns/Kihon](https://github.com/tbvns/Kihon) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kiroku | Anime;Manga | — | v1.1.97 | — | sin sufijo prerelease (no confirma stable) | [Nahiro18/Kiroku](https://github.com/Nahiro18/Kiroku) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kitsune | Anime;Manga | Android | v2.1.3 | — | sin sufijo prerelease (no confirma stable) | [Drumber/Kitsune](https://github.com/Drumber/Kitsune) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| koeyomi | Manga | Android | v1.1.2 | 2026-08-11 | sin sufijo prerelease (no confirma stable) | [ReitanSora/koeyomi](https://github.com/ReitanSora/koeyomi) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| koharu | Manga | Linux;Windows | 0.41.0 | 2026-09-22 | sin sufijo prerelease (no confirma stable) | [koharu-rs/koharu](https://github.com/koharu-rs/koharu) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| KOMA | Manga | Android | v1.0.7 | — | sin sufijo prerelease (no confirma stable) | [UDIN-K/KOMA](https://github.com/UDIN-K/KOMA) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| KomaStream | Manga;Comics;Light Novel | Android | v2.37 | 2026-09-14 | sin sufijo prerelease (no confirma stable) | [Paduu29/KomaStream](https://github.com/Paduu29/KomaStream) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Komelia | Manga | Android;macOS;Windows | 0.20.0 | — | sin sufijo prerelease (no confirma stable) | [Snd-R/Komelia](https://github.com/Snd-R/Komelia) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Komga | Comics;Manga;Ebooks;Magazines | Windows;macOS;Linux | 1.24.1 | 2026-10-14 | sin sufijo prerelease (no confirma stable) | [gotson/komga](https://github.com/gotson/komga) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Komikku | Manga | Android | v1.13.5 | 2026-07-17 | sin sufijo prerelease (no confirma stable) | [komikku-app/komikku](https://github.com/komikku-app/komikku) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| KOReader | Manga;Light Novel | Android;Linux | v2026.07.1 | 2026-08-01 | sin sufijo prerelease (no confirma stable) | [koreader/koreader](https://github.com/koreader/koreader) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kotatsu | Manga | Android | 9.4.1 | 2025-11-03 | sin sufijo prerelease (no confirma stable) | [KotatsuApp/Kotatsu](https://github.com/KotatsuApp/Kotatsu) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kotatsu Redo | Manga | Android | 9.6.7 | 2026-09-17 | sin sufijo prerelease (no confirma stable) | [Kotatsu-Redo/Kotatsu-Redo](https://github.com/Kotatsu-Redo/Kotatsu-Redo) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kotatsu-Next | Manga | Android | 9.8.1 | 2026-09-21 | sin sufijo prerelease (no confirma stable) | [Ero-gamer/Kotatsu-Next](https://github.com/Ero-gamer/Kotatsu-Next) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kototoro | Manga;Anime;Light Novel | Android;Windows;iOS | v2.3.9 | 2026-10-15 | sin sufijo prerelease (no confirma stable) | [Kototoro-app/Kototoro](https://github.com/Kototoro-app/Kototoro) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kumo | Manga | Android | v0.21.0 | 2026-08-20 | sin sufijo prerelease (no confirma stable) | [nubesurrealista/Kumo](https://github.com/nubesurrealista/Kumo) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kuro Reader + | Manga | Android | — | 2026-02-09 | desconocido | [VandersonQk/KuroReaderReleases/](https://github.com/VandersonQk/KuroReaderReleases/) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Kybio | Manga | Windows;Android | v0.21.3 | — | sin sufijo prerelease (no confirma stable) | [AnGabSS/Kybio](https://github.com/AnGabSS/Kybio) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| LANraragi | Manga | Web;Windows | v.0.9.82 | — | sin sufijo prerelease (no confirma stable) | [Difegue/LANraragi](https://github.com/Difegue/LANraragi) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Madomi | Manga | Android;iOS;macOS;Web | — | — | desconocido | sin repo publicado | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Manga You Know | Manga | Windows;Mac;Linux | — | 2025-09-28 | desconocido | [manga-you-know/desktop](https://github.com/manga-you-know/desktop) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| manga-tui | Manga | Linux;macOS | v0.10.1 | — | sin sufijo prerelease (no confirma stable) | [josueBarretogit/manga-tui](https://github.com/josueBarretogit/manga-tui) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Mangayomi | Light Novel;Anime;Manga | Windows;Mac;Android;iOS;Linux | v0.8.2 | 2026-10-12 | sin sufijo prerelease (no confirma stable) | [kodjodevf/mangayomi](https://github.com/kodjodevf/mangayomi) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Mangayomi Forked | Manga;Anime;Light Novel | Windows;Linux;Android;iOS;macOS | 1.0.0-beta | — | beta indicado en versión | [mangayomi-forked/mangayomi-forked](https://github.com/mangayomi-forked/mangayomi-forked) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Mihon | Manga | Android | v0.20.4 | 2026-10-13 | sin sufijo prerelease (no confirma stable) | [mihonapp/mihon](https://github.com/mihonapp/mihon) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| MiruShin | Anime;Manga;Light Novel;Multi | Android;iOS;Linux;macOS;Windows;Web | v3.3.2 | — | sin sufijo prerelease (no confirma stable) | [emp0ry/MiruShin](https://github.com/emp0ry/MiruShin) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| MIYO | Manga | Android | v0.0.5-1 | 2026-06-15 | sin sufijo prerelease (no confirma stable) | [Torro101/MIYO](https://github.com/Torro101/MIYO) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Miyorare | Manga;Light Novel | Android | v1.4.33 | 2026-12-22 | sin sufijo prerelease (no confirma stable) | [Noirero/Miyorare](https://github.com/Noirero/Miyorare) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Moe Browser | Manga;Webtoon;Comics;Anime;Light Novel | Android;Linux;macOS;iOS;Windows;Web | 6.0 | — | sin sufijo prerelease (no confirma stable) | sin repo publicado | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Moku | Manga;Light Novel;Anime | Windows;Linux;macOS | v0.10.4 | 2026-10-12 | sin sufijo prerelease (no confirma stable) | [moku-project/Moku](https://github.com/moku-project/Moku) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Neiro | Manga | Android | v0.21.3.33 | — | sin sufijo prerelease (no confirma stable) | [hazptr/neiro](https://github.com/hazptr/neiro) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Neko | Manga | Android | 3.3.4 | 2026-10-14 | sin sufijo prerelease (no confirma stable) | [nekomangaorg/Neko](https://github.com/nekomangaorg/Neko) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Nekoyomi | Anime;Manga;Light Novel | Android | v0.19.7 | 2026-09-11 | sin sufijo prerelease (no confirma stable) | [Seguaz/Nekoyomi](https://github.com/Seguaz/Nekoyomi) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| NHApp | Manga | — | 1.3.1 | 2026-05-07 | sin sufijo prerelease (no confirma stable) | [e18lab/NHApp](https://github.com/e18lab/NHApp) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Nyora | Manga | Android;iOS;Windows;macOS;Linux;Web | v2.7.3 | 2026-07-31 | sin sufijo prerelease (no confirma stable) | [Nyora-Manga](https://github.com/Nyora-Manga) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| OpenComic | Manga | Windows;Mac;Linux | — | 2025-10-31 | desconocido | [ollm/OpenComic](https://github.com/ollm/OpenComic) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| OtakuWorld | Anime;Manga | Android | v32.1.2 | 2026-06-29 | sin sufijo prerelease (no confirma stable) | [jakepurple13/OtakuWorld](https://github.com/jakepurple13/OtakuWorld) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Otraku | Anime;Manga | Android;iOS | v.1.13.1 | — | sin sufijo prerelease (no confirma stable) | [lotusprey/otraku](https://github.com/lotusprey/otraku) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Panels | Manga | iOS | — | — | desconocido | sin repo publicado | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Paperback | Manga | iOS | v0.8.11-r2 | 2025-05-20 | sin sufijo prerelease (no confirma stable) | [Paperback-iOS/app](https://github.com/Paperback-iOS/app) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Perfect Viewer | Manga | Android | — | — | desconocido | sin repo publicado | desconocida (no verificable en lote) | no re-sondeada individualmente |
| PlayTorrio | Anime;Manga;Multi | Windows;Linux;macOS;Android;iOS | v1.0.8 | 2026-09-16 | sin sufijo prerelease (no confirma stable) | https://playtorrio.xyz/# | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Project Nox | Anime;Manga;Light Novel | Android | v0.3.7 | 2026-12-13 | sin sufijo prerelease (no confirma stable) | [ProjectNox-org/project-nox-app](https://github.com/ProjectNox-org/project-nox-app) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Readest | Light Novel;Manga | Android;iOS;Windows;Mac;Linux;Web | — | 2026-10-13 | desconocido | [readest/readest](https://github.com/readest/readest) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| ReDantotsu | Anime;Manga;Light Novel | Android | v1.0.7 | 2026-06-26 | sin sufijo prerelease (no confirma stable) | [AsrOfficialDev/ReDantotsu](https://github.com/AsrOfficialDev/ReDantotsu) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Reikai | Manga;Light Novel | Android | v0.5.1 | 2026-10-13 | sin sufijo prerelease (no confirma stable) | [unseensnick/Reikai](https://github.com/unseensnick/Reikai) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Rokku | Manga | Android | v1.7.1 | 2026-08-29 | sin sufijo prerelease (no confirma stable) | [rokku-app/rokku](https://github.com/rokku-app/rokku) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Seanime Tenji | Anime;Manga | Android;iOS | v0.4.0 | — | sin sufijo prerelease (no confirma stable) | [5rahim/seanime-tenji](https://github.com/5rahim/seanime-tenji) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| ShinKu | Manga | Android | v2.8.0 | 2026-10-13 | sin sufijo prerelease (no confirma stable) | [Harrys-HQ/ShinKu](https://github.com/Harrys-HQ/ShinKu) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| ShinYomi | Anime;Manga;Light Novel | Windows;macOS;Linux | v0.1.0 | 2026-12-15 | sin sufijo prerelease (no confirma stable) | [Project-DeepSync/Shinyomi](https://github.com/Project-DeepSync/Shinyomi) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| ShonenX | Anime;Manga | Android;Windows;Linux | v1.7.6 | 2026-09-25 | sin sufijo prerelease (no confirma stable) | [roshancodespace/ShonenX](https://github.com/roshancodespace/ShonenX) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| StreamLah | Multi;Anime;Manga;Light Novel | macOS;Windows;Linux;Android;iOS | v1.4.1 | 2026-12-21 | sin sufijo prerelease (no confirma stable) | [Latrixz/streamlah](https://github.com/Latrixz/streamlah) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Sumizuri | Manga;Light Novel;Anime | Linux;Android;iOS;Windows;macOS | 0.5.5 | — | sin sufijo prerelease (no confirma stable) | [not-akari/sumizuri](https://github.com/not-akari/sumizuri) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Suwatte | Manga | iOS | — | — | desconocido | [Suwatte/Suwatte](https://github.com/Suwatte/Suwatte) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Suwayomi | Manga | Windows;Mac;Linux | v2.1.1867 | 2026-09-30 | sin sufijo prerelease (no confirma stable) | [Suwayomi/Suwayomi-Server](https://github.com/Suwayomi/Suwayomi-Server) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Tachimanga | Manga | iOS | — | — | desconocido | [tachimanga](https://github.com/tachimanga) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Tachiyomi | Manga | Android | v0.15.3 | 2024-01-13 | sin sufijo prerelease (no confirma stable) | sin repo publicado | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Tachiyomi AT | Manga | Android | — | 2024-07-12 | desconocido | [mannu691/TachiyomiAT](https://github.com/mannu691/TachiyomiAT) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Tachiyomi AZ | Manga | Android | v8.9.1-AZ | 2026-08-14 | sin sufijo prerelease (no confirma stable) | [az4521/TachiyomiAZ](https://github.com/az4521/TachiyomiAZ) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Tachiyomi J2K | Manga | Android | v1.8.1 | 2026-08-15 | sin sufijo prerelease (no confirma stable) | [Jays2Kings/tachiyomiJ2K](https://github.com/Jays2Kings/tachiyomiJ2K) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Tachiyomi SY | Manga | Android | 1.13.2 | 2026-07-13 | sin sufijo prerelease (no confirma stable) | [jobobby04/TachiyomiSY](https://github.com/jobobby04/TachiyomiSY) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Tadami | Manga;Anime;Light Novel | Android | 0.60 | 2026-10-06 | sin sufijo prerelease (no confirma stable) | [andarcanum/Tadami-Aniyomi-fork](https://github.com/andarcanum/Tadami-Aniyomi-fork) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| taihon | Manga | Android | v0.20.4 | 2026-08-05 | sin sufijo prerelease (no confirma stable) | [Saud-97/taihon](https://github.com/Saud-97/taihon) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Taison | Manga | Android | — | 2026-08-02 | desconocido | [Gent8/Taison](https://github.com/Gent8/Taison) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| tankobon | Manga | Android | v0.4.0 | 2026-07-20 | sin sufijo prerelease (no confirma stable) | [mednasserallah/tankobon](https://github.com/mednasserallah/tankobon) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Tankobun | Anime;Manga | Android | v3.3.2 | 2026-09-07 | sin sufijo prerelease (no confirma stable) | [Tankobun/Tankobun](https://github.com/Tankobun/Tankobun) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Tsumiru | Manga | Android;macOS;Linux;Windows;Web;iOS | v1.4.0 | — | sin sufijo prerelease (no confirma stable) | [Suwayomi/Suwayomi-Tsumiru](https://github.com/Suwayomi/Suwayomi-Tsumiru) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Tsundoku | Light Novel;Manga | Android | v0.1.4 | 2026-08-31 | sin sufijo prerelease (no confirma stable) | [tsundoku-otaku/tsundoku](https://github.com/tsundoku-otaku/tsundoku) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Unyo | Anime;Manga | Windows;Mac;Linux | — | 2024-10-30 | desconocido | [K3vinb5/unyo-app](https://github.com/K3vinb5/unyo-app) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Usagi | Manga | Android | v0.0.31 | 2026-10-03 | sin sufijo prerelease (no confirma stable) | [UsagiApp/Usagi](https://github.com/UsagiApp/Usagi) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| uwumi | Anime;Manga;Multi;Light Novel | Android;iOS | v4.0.0 | 2026-10-10 | sin sufijo prerelease (no confirma stable) | [uwumilabs/uwumi](https://github.com/uwumilabs/uwumi) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| VyseTV | Anime;Manga | Android;iOS;Windows;macOS;Linux | 1.0.3 | — | sin sufijo prerelease (no confirma stable) | [ayman700-UX/VyseTV](https://github.com/ayman700-UX/VyseTV) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Wammy | Manga;Light Novel | — | v0.1.5 | — | sin sufijo prerelease (no confirma stable) | [Wammy-app/Wammy](https://github.com/Wammy-app/Wammy) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| YACReader | Manga | Windows;Mac;Linux;iOS;Android | — | 2026-10-09 | desconocido | [YACReader/yacreader](https://github.com/YACReader/yacreader) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Yakuyomi | Manga | Android | v0.23.0 | 2026-10-08 | sin sufijo prerelease (no confirma stable) | [joyeli/Yakuyomi](https://github.com/joyeli/Yakuyomi) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Yokai | Manga | Android | v1.9.7.4 | 2026-09-23 | sin sufijo prerelease (no confirma stable) | [null2264/yokai](https://github.com/null2264/yokai) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Yomihon | Manga | Android | — | 2026-09-21 | desconocido | [yomihon/yomihon](https://github.com/yomihon/yomihon) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Yomikiru | Manga;Light Novel | Windows;Linux | — | 2026-03-29 | desconocido | [mienaiyami/yomikiru](https://github.com/mienaiyami/yomikiru) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Yomira | Manga | Android | v1.1.8 | — | sin sufijo prerelease (no confirma stable) | [heyshaquib/Yomira](https://github.com/heyshaquib/Yomira) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Yorumi | Anime;Manga | Android;Windows;iOS;macOS | v4.2.0 | 2026-09-25 | sin sufijo prerelease (no confirma stable) | [davenarchives/Yorumi](https://github.com/davenarchives/Yorumi) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Yugen | Anime;Manga;Light Novel | Android | v0.1.7 | 2026-12-20 | sin sufijo prerelease (no confirma stable) | [Project-DeepSync/Yugen](https://github.com/Project-DeepSync/Yugen) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Zangetsu | Anime;Manga;Light Novel;Multi | Android | — | 2026-10-14 | desconocido | [Spyou/Zangetsu](https://github.com/Spyou/Zangetsu) | desconocida (no verificable en lote) | no re-sondeada individualmente |
| Zenbu | Anime;Manga;Webtoon;Comics | Android | v0.4.0 | — | sin sufijo prerelease (no confirma stable) | [meesam4687/zenbu](https://github.com/meesam4687/zenbu) | desconocida (no verificable en lote) | no re-sondeada individualmente |

### Lectura correcta de la tabla

La columna de canal no convierte una versión en release probado. Para confirmar stable/preview/beta/alpha/dev/nightly de una app hacen falta la lista de releases y tags de su repo, incluyendo prerelease/draft y fecha. En este entorno no hubo acceso API masivo: `https://miyomi.app/api/apps` respondió **HTTP 403** con `urllib`; abrir ese endpoint con el navegador también falló. Por eso no se rellena con suposiciones. La tabla sí ofrece URL/repositorio y la versión/fecha que Miyomi reportaba el día de corte local.

## Características, compatibilidad, rendimiento y límites observables

- **Miyomi** es un directorio, no runtime ni tienda/hosting. El README público describe apps, repositorios de extensiones y guías; declara que revisa manualmente envíos, pero no garantiza seguridad, estabilidad ni legalidad del software enlazado. Por tanto, inclusión en catálogo no equivale a compatibilidad verificada.
- **ShinKu**: README público del repositorio describe lector Android basado en TachiyomiSY/Mihon, biblioteca online/offline, extensiones, backups `.tachibk` compatibles con Mihon/SY, trackers y traducción/OCR anunciados como beta o con motores configurables. La compatibilidad indicada por el mantenedor no sustituye prueba de instalación/uso. El README menciona optimización/perfil 120 Hz/E-Ink, pero no ofrece resultados cuantitativos reproducibles; rendimiento medido aquí: desconocido. El inventario estructural local recuerda que no se compila sin SDK Android.
- **Evidencia específica no inferible para otras 119 apps:** el tipo, plataformas, versión/captura y descripción del catálogo no bastan para afirmar formatos, APIs, arquitectura, rendimiento, requisitos mínimos o soporte real. Se dejan desconocidos. El veredicto manga se limita al tipo declarado en Miyomi; no es una auditoría funcional.
- Adaptabilidad general: fichas declaradas Manga son relevantes para contenido de páginas secuenciales; Comics/Webtoon son relevantes por clasificación explícita. Formatos de archivo, DRM, dirección de lectura, paneles, servidor remoto e interoperabilidad concreta: desconocidos hasta prueba en app/repositorio.

## Candidatas ShinKu: borradores de sugerencia (no publicados)

El reglamento local `armeria/R1-REGLAMENTO.md` exige B3 medir antes de issue, B4 fuente por dato, B5 desconocidos explícitos, D1 evidencia→explicación→propuesta, D2 pequeña primero, D3 sección de no verificado, D4 no afirmar build no ejecutado, F1 medir aporte y A5 evitar repos muertos. Como aquí no se han hecho las tres verificaciones ni una prueba en clone/device de cada integración, los textos son **borradores exploratorios** y no deben publicarse todavía. Idioma de issue: inglés según C1/C2 y la auditoría ShinKu; plantilla completa y regla A11 deben cotejarse en la plantilla vigente del repositorio antes de abrir.

### A. Komga / Kavita — modo de conexión de biblioteca externa para cómics locales

**Título propuesto (EN):** `feat(library): evaluate a read-only Komga/Kavita library connector for local comics`

**Razonamiento:** Miyomi lista Komga como servidor de comics/manga y Kavita como servidor de biblioteca manga. ShinKu ya anuncia trackers Komga/Suwayomi/Comick, pero eso no demuestra navegación/lectura de bibliotecas Komga/Kavita. Proponer primero una evaluación de alcance y API, evitando afirmar que el conector falta sin inspeccionar `main`.

**Pasos técnicos pequeños:** (1) comprobar duplicados/roadmap y `PROJECT_MEMORY.md`; (2) fijar API soportada, auth y formato de páginas/lectura desde docs oficiales de cada servidor; (3) spike read-only Kotlin contra fixtures locales, no red de terceros; (4) mapear series/volúmenes/capítulos a modelo fuente sin migración; (5) medir paginación, miniaturas, lectura y errores de auth en staging; (6) si el contrato no encaja con `source-api`, cerrar con hallazgo documentado.

**Riesgos:** exposición de credenciales, endpoints LAN sin TLS, APIs cambiantes, paginación lenta, grandes bibliotecas, duplicados con extensiones, incompatibilidad del modelo volumen/capítulo.

**Métricas:** éxito de carga de lista ≥ 99% en fixtures válidos; p95 de primera página ≤ 1.5 s en LAN de prueba; errores auth presentados/registrados sin secretos; 0 lecturas/escrituras destructivas; satisfacción piloto ≥ 4/5 (n≥5). Son umbrales propuestos, no resultados actuales.

**Piloto/aceptación:** fase 0 contrato/documentación; fase 1 fixtures pequeños (10 series, cómic occidental, manga derecha/izquierda, webtoon vertical); fase 2 servidor staging con biblioteca de prueba y credenciales revocables; fase 3 opt-in con 5 usuarios. Aceptar si auth, paginación, miniaturas y progreso funcionan en todos escenarios, sin filtración de secretos ni bloqueos; prueba negativa offline/401/500 y títulos duplicados. Rollback: feature flag desactivada, desconectar y borrar token almacenado; no tocar biblioteca local ni historial. Post despliegue: revisar métricas agregadas sin títulos/URLs/secretos a 7 y 30 días, satisfacción y crashes.

**Lecciones a registrar:** diferencias entre volumen/capítulo, límites reales de API, caso de cómic occidental y fallback offline.

**No verificado:** compatibilidad/API actual de ambas apps, presencia/ausencia de código equivalente en ShinKu, disponibilidad de servidor de prueba y capacidad actual del modelo fuente.

### B. Suwayomi — evaluar descubrimiento/selección de servidor como origen de manga

**Título propuesto (EN):** `feat(source): assess a user-configured Suwayomi server source for manga`

**Razonamiento:** Miyomi clasifica Suwayomi como servidor manga multiplataforma. El README de ShinKu enumera extensiones Mihon y trackers, no prueba conectividad con Suwayomi Server. Antes de proponer cliente, confirmar si una integración ya existe y si el protocolo permite uso compatible.

**Pasos técnicos:** inventariar APIs/documentación y autenticación; registrar una fuente manual LAN/HTTPS en spike; limitar permisos a lectura; transformar catálogo y páginas bajo contrato `source-api`; caché/paginación con límites; añadir tests para respuestas parciales, servidor desconectado y auth rechazada.

**Riesgos:** superficie de red local, SSRF al aceptar URL, protocolos/versiones divergentes, extensiones no confiables, duplicación de catálogo.

**Métricas:** 0 solicitudes fuera del host configurado; ≥99% de páginas fixture parseadas; p95 ≤2 s LAN; tasa de fallos visible ≥99%; 0 crash en 100 ciclos reconnect; satisfacción ≥4/5, n≥5.

**Piloto:** contrato y análisis; fixture mock; server staging aislado con 20 títulos de manga/manhwa y páginas de prueba; opt-in con 5 usuarios y solo LAN; expansión tras una semana. Aceptación: instalación/configuración recuperable, carga/búsqueda/página y error offline comprobados, sin escritura ni credenciales en logs. Rollback: deshabilitar conector, purgar solo credencial/endpoints del conector, conservar biblioteca local. Revisión post: 7/30 días, métricas agregadas de carga/error y encuesta. Lecciones: compatibilidad de API, tiempos y si fuentes duplicadas confunden.

**No verificado:** versionado de protocolo vigente, cualquier módulo de integración que ya exista, fixture/dispositivo y riesgo real de SSRF en implementación.

### C. Aidoku — intercambio de metadatos/lectura local como spike de interoperabilidad, no portar extensiones

**Título propuesto (EN):** `docs(interoperability): document a manga-library metadata exchange feasibility study`

**Razonamiento:** la ficha Miyomi describe Aidoku para iOS/macOS con biblioteca, descargas y archivos locales. Es una app de otra plataforma y no candidata a importar código ni extensiones; interés acotado a formatos/metadatos de biblioteca que puedan mejorar import/export de ShinKu, si existe documentación pública utilizable.

**Pasos:** comprobar formato público/licencia; muestrear backups generados por usuario o fixtures fabricados; mapear solo campos comunes; propuesta pequeña de documento/matriz antes de código; si no hay contrato público, no implementar parser especulativo.

**Riesgos:** formato propietario/cambiante, pérdida de progreso/categorías, datos personales, confusión entre similar y compatible.

**Métricas:** round-trip ≥99% de campos soportados en fixture; 0 cambios en origen; 100% de campos ignorados reportados; satisfacción ≥4/5, n≥5.

**Piloto:** analizar contrato; fixtures sanitizados; import preview sin escritura; confirmación explícita en entorno de prueba. Aceptación: diff previo, reversión íntegra y cobertura de lecturas/estados/categorías; si no hay formato documentado, cerrar como no viable. Rollback: cancelar importación o restaurar copia anterior; no modificar backup fuente. Post: auditoría de pérdidas y satisfacción a 7 días. Lecciones: campos interoperables/no interoperables.

**No verificado:** formato/API de Aidoku, compatibilidad legal/técnica y existencia de importación equivalente en ShinKu.

## Delta respecto a censos previos

- Base anterior: snapshot fechado 2026-12-29 con 191 apps, matrices y versiones; este informe filtra 120 fichas por etiqueta de manga/comics/webtoon y separa veredicto de contenido de canal de release. No añade nombres de catálogo nuevos porque la API viva no se pudo reconsultar (403).
- Cambio confirmado en Miyomi: la API REST seguía reportando `NOASSERTION` según checkpoint del 2026-12-31; GitHub consultado hoy enlaza licencia y README que declara “All Rights Reserved” para material original, con reglas de permiso/trademark. Por ello se reemplaza el estado “sin aclarar” por “licencia web observada: All Rights Reserved; tratar la licencia legal aplicable como sujeta a lectura de LICENSE actual”, y se documenta la discrepancia REST. El repo muestra actividad reciente en el rango del 26–30 dic (checkpoint local indica push 30-dic); GitHub hoy muestra 388 commits y 229 estrellas, pero su ficha no expone fecha del commit más reciente en el texto extraído.
- ShinKu: GitHub público muestra Apache-2.0, 64 estrellas, 9.812 commits y README con capacidades manga; el catálogo del 29-dic llevaba v2.8.0/13-oct, por lo que su release era stale frente a la actividad posterior comunicada por el repo/listado. La página web capturada por buscador/listado accesible menciona preview 2.8.13-preview.1, pero no se pudo corroborar su fecha/estado en releases GitHub; no se cuenta como estable.
- No hay evidencia de cambios por app entre 29 y 31 para las 119 restantes; versiones, plataformas y tipos quedan congelados a 29-dic explícitamente.

## Limitaciones y fuentes

- Snapshot local: `taller-informes/miyomi-inventario-2026-12-29/inventario.csv` (191 filas, incluye campos de versión/último release/tipo/plataforma/descripción). No es snapshot generado hoy.
- Falla de reconsulta: API Miyomi `GET /api/apps` respondió HTTP 403 en solicitud Python y fue inaccesible al abrir desde navegador. El sitio `/software?view=grid` sí se pudo consultar; ofrece fichas/descripciones y ratings, no un dump descargable verificable en este entorno.
- GitHub Miyomi: repo vivo consultado, README, commits, licencia enlazada; checkpoint local aporta push 2026-12-30. En el contenido actual se observa cambio respecto a la nota anterior de AGPL: README actual dice All Rights Reserved. No se interpreta como licencia open source.
- GitHub ShinKu: README, árbol, licencia, actividad; sin build ni pruebas ejecutadas aquí, sin mediciones en dispositivo y sin inspección exhaustiva de release assets/tags por canal.
- Criterios: `armeria/R1-REGLAMENTO.md` (A5–A8, B1–B7, C1–C2, D1–D6, F1–F3); `taller-informes/ShinKu.md` (plantilla completa/A11, build no declarado sin CI); snapshot/checkpoint mencionados arriba. No se publicó issue ni se modificó repo externo.

### Fuentes web

- [Miyomi Software](https://miyomi.app/software?view=grid) y [ficha/About Miyomi](https://miyomi.app/about).
- [Repositorio Miyomi (README, licencia y actividad)](https://github.com/miyomiorg/Miyomi).
- [Repositorio ShinKu (README, licencia, actividad)](https://github.com/Harrys-HQ/ShinKu).
- [Issue template/configuración ShinKu](https://github.com/Harrys-HQ/ShinKu/tree/main/.github/ISSUE_TEMPLATE) (debe abrirse/confirmarse antes de un eventual issue).

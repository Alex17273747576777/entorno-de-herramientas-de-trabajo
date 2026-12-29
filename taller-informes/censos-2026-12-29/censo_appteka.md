# Censo filtrado de Appteka · aplicaciones de código abierto

**Fecha:** 2026-12-29 · **Fuente del censo:** cosecha de Appteka en `orion-catalogo-audit` (`datos/appteka-open-source.json`, 9.671 apps de código abierto, paquetes únicos) · **Enriquecimiento:** API de GitHub consultada hoy para los repositorios que faltaban.

## Qué contiene y qué se filtró

Del conjunto completo de código abierto (9.671 apps), se conservan las categorías de lectura y media:

| Categoría | Filas |
|---|---:|
| Comics | 151 |
| Books & Reference | 173 |
| TV | 243 |
| Entertainment | 403 |
| Video Players & Editors | 95 |
| **Total** | **1065** |

El resto de categorías (Tools con 4.314, Games, Music & Audio, etc.) se dejó fuera para que el fichero sea legible; el JSON completo sigue en la fuente.

## Resumen medido

| Dato | Valor |
|---|---:|
| Filas finales (sin duplicados) | 1065 |
| Repetidas retiradas (mismo nombre y repositorio) | 28 |
| Con lenguaje principal | 858 |
| Con descripción | 863 |
| Con fecha de GitHub | 810 |
| Actividad alto | 556 |
| Actividad medio | 257 |
| Actividad bajo | 252 |
| Actividad sin dato | 0 |

**Lenguajes más frecuentes:** Kotlin 478 · sin dato 207 · Dart 148 · Java 107 · TypeScript 40 · JavaScript 28 · C 10 · HTML 9 · Python 8 · C++ 6

## Cómo se lee cada columna

- **Tipo (categoría):** la categoría que declara Appteka, con su nombre en inglés (ya normalizado por la fuente).
- **Lenguaje:** `primaryLanguage` de GitHub. Si el repositorio no se pudo consultar, `sin dato` (no se adivina).
- **Actividad:** `alto` si la última actualización es de hace 90 días o menos; `medio` hasta 365; `bajo` más antigua; `sin dato` si no hay fecha.
- **Última actualización y origen:** la fecha más reciente disponible; `GitHub` es el último push del repositorio, `tienda` es la fecha del fichero en Appteka.
- **Descripción:** la del repositorio en GitHub; `sin dato` si no declara ninguna.
- **Sin duplicados:** una fila por paquete (los 9.671 paquetes ya eran únicos) y por nombre+repositorio.

## Tabla

| # | Nombre | Tipo (categoría) | Lenguaje | Actividad | Última actualización | Origen | Descripción | Repositorio |
|---:|---|---|---|---|---|---:|---|---|
| 1 | Neko | Comics | Kotlin | alto | 2026-12-22 | GitHub | Unofficial MangaDex Reader for Android 8+ | [nekomangaorg/Neko](https://github.com/nekomangaorg/Neko) |
| 2 | Kodi | TV | C++ | alto | 2026-12-22 | GitHub | Kodi is an award-winning free and open source home theater/media center software and entertainment hub for digital media. With its beautiful… | [xbmc/xbmc](https://github.com/xbmc/xbmc) |
| 3 | Kototoro | Comics | Kotlin | alto | 2026-12-22 | GitHub | Manga, Novel, and Video reader for Android | [skepsun/Kototoro](https://github.com/skepsun/Kototoro) |
| 4 | MeeTube | Entertainment | Java | alto | 2026-12-22 | GitHub | MeeTube: a modern YouTube and YouTube Music client in one app, with an aesthetic liquid glass UI. No ads, background play, synced lyrics and… | [yashoncode/meetube](https://github.com/yashoncode/meetube) |
| 5 | WizeStream | Entertainment | Kotlin | alto | 2026-12-22 | GitHub | WizeStream is an independent, NewPipe-based streaming client for Android. It combines a modern Material 3 Expressive interface with privacy-… | [wizdom13/WizeStream](https://github.com/wizdom13/WizeStream) |
| 6 | Readest | Books & Reference | TypeScript | alto | 2026-12-22 | GitHub | Readest is a modern, feature-rich ebook reader designed for avid readers offering seamless cross-platform access, powerful tools, and an int… | [readest/readest](https://github.com/readest/readest) |
| 7 | Tuvora | Entertainment | Kotlin | alto | 2026-12-22 | GitHub | Tuvora for Android and iPhone/iPad — free IPTV player for your own M3U, Xtream Codes and Stalker playlists, with EPG and cross-device sync. … | [paradox-kush/TuvoraMobile](https://github.com/paradox-kush/TuvoraMobile) |
| 8 | YouPipe | Entertainment | Kotlin | alto | 2026-12-22 | GitHub | A full mobile ecosystem | [vayun-mathur/Modern-Apps](https://github.com/vayun-mathur/Modern-Apps) |
| 9 | 轻阅 | Books & Reference | TypeScript | alto | 2026-12-22 | GitHub | 轻阅 LightRead · 免费开源的全格式电子书阅读器 Free open-source ebook reader: EPUB / PDF / MOBI / AZW3 / FB2 / TXT / DjVu / 漫画 · 点睛阅读、打字机等多种阅读模式 · 听书 TTS · P… | [yzfly/LightRead](https://github.com/yzfly/LightRead) |
| 10 | CineVault | Video Players & Editors | Kotlin | alto | 2026-12-22 | GitHub | Not The Player For Every File, But The Player For Every Film | [omgaks/CineVault](https://github.com/omgaks/CineVault) |
| 11 | 星空地图 | Books & Reference | Kotlin | alto | 2026-12-22 | GitHub | Sky Map (formerly Google Sky Map, open sourced in 2012) | [sky-map-team/stardroid](https://github.com/sky-map-team/stardroid) |
| 12 | Streamyfin | Entertainment | TypeScript | alto | 2026-12-22 | GitHub | A modern Jellyfin client built with Expo | [streamyfin/streamyfin](https://github.com/streamyfin/streamyfin) |
| 13 | Tsukimi | Comics | Kotlin | alto | 2026-12-22 | GitHub | A high-performance, feature-rich manga reader for Android. | [salmanbappi/Tsukimi](https://github.com/salmanbappi/Tsukimi) |
| 14 | MovieFlix | Entertainment | Kotlin | alto | 2026-12-22 | GitHub | A movie diary to track and to be up to date with latest shows & movies | [shalenMathew/MovieFlix_App](https://github.com/shalenMathew/MovieFlix_App) |
| 15 | Manga Watcher X | Comics | Batchfile | alto | 2026-12-22 | GitHub | Парсеры для Manga Watcher X и инструкция к ним | [veopot/mwx-json](https://github.com/veopot/mwx-json) |
| 16 | Kanshi. | Entertainment | Svelte | alto | 2026-12-22 | GitHub | Anime, Manga, & Novel Recommender (Website and Android Application). Also includes Manhwa, Light Novel (LN), Manhua, & One Shot. | [u-Kuro/Kanshi.Anime-Recommendation](https://github.com/u-Kuro/Kanshi.Anime-Recommendation) |
| 17 | AnymeX Beta | Comics | Shell | alto | 2026-12-21 | GitHub | An Open Source app for anime, reading mangas and novels | [Shebyyy/AnymeX-Preview](https://github.com/Shebyyy/AnymeX-Preview) |
| 18 | CloudStream Beta | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Android app for streaming and downloading media. | [recloudstream/cloudstream](https://github.com/recloudstream/cloudstream) |
| 19 | Аудиокниги Nova | Books & Reference | sin dato | alto | 2026-12-21 | GitHub | Official Audiobooks Nova downloads, release notes and privacy information | [SroedingerS/AudiobooksNova-Releases](https://github.com/SroedingerS/AudiobooksNova-Releases) |
| 20 | BiliPai | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | 原生、纯净、可扩展 —— 重新定义你的 B 站体验 | [jay3-yy/BiliPai](https://github.com/jay3-yy/BiliPai) |
| 21 | Tadami | Comics | Kotlin | alto | 2026-12-21 | GitHub | An app for manga, anime and ranobe | [andarcanum/Tadami-Aniyomi-fork](https://github.com/andarcanum/Tadami-Aniyomi-fork) |
| 22 | ShonenX | Comics | Dart | alto | 2026-12-21 | GitHub | A modern Flutter application for media discovery, tracking, and streaming. Featuring seamless AniList and MyAnimeList integration, customiza… | [roshancodespace/ShonenX](https://github.com/roshancodespace/ShonenX) |
| 23 | DropSauce | Comics | Kotlin | alto | 2026-12-21 | GitHub | A comic and novel reading app designed with Material Expressive that works with a wide range of extensions | [HuzaifaKhalid1311/DropSauce](https://github.com/HuzaifaKhalid1311/DropSauce) |
| 24 | Vega | Entertainment | TypeScript | alto | 2026-12-21 | GitHub | A app to Play, Stream or Cast Media for andorid. | [vega-org/vega-app](https://github.com/vega-org/vega-app) |
| 25 | DeepNight Cinema | TV | sin dato | alto | 2026-12-21 | GitHub | Универсальный самодостаточный онлайн-кинотеатр для любых Android-устройств: Android TV, Google TV, ТВ-приставок, смартфонов и планшетов — бе… | [Igor1974/DeepNight-Cinema](https://github.com/Igor1974/DeepNight-Cinema) |
| 26 | Materialious | Video Players & Editors | TypeScript | alto | 2026-12-21 | GitHub | Materialious is a modern material design frontend for YouTube & Invidious, focused on a clean, privacy-friendly YouTube experience. It suppo… | [Materialious/Materialious](https://github.com/Materialious/Materialious) |
| 27 | Kazumi | Entertainment | Dart | alto | 2026-12-21 | GitHub | 基于自定义规则的番剧采集APP，支持流媒体在线观看，支持弹幕，支持实时超分辨率。 | [Predidit/Kazumi?tab=readme-ov-file](https://github.com/Predidit/Kazumi?tab=readme-ov-file) |
| 28 | Tsuki | Comics | Kotlin | alto | 2026-12-21 | GitHub | 🌙 Android Manga and Light Novel Reader App with 1200+ sources, auto parser detection, Android 6+ | [TsukiAndroid/Tsuki](https://github.com/TsukiAndroid/Tsuki) |
| 29 | SmarterTube | Entertainment | Java | alto | 2026-12-21 | GitHub | SmartTube for Android phones and tablets, kept in step with SmartTube. A companion to SmartTube (which is for TV): native touch UI, Shorts, … | [CodeSculptor/SmarterTube](https://github.com/CodeSculptor/SmarterTube) |
| 30 | MKCinema | TV | HTML | alto | 2026-12-21 | GitHub | Tomorrow’s cinema, for the whole house. A free home cinema app for the whole family, on every screen. | [itbelikethatbruh/MKCinema](https://github.com/itbelikethatbruh/MKCinema) |
| 31 | VeneraNext | Comics | Dart | alto | 2026-12-21 | GitHub | VeneraNext 是一个跨平台漫画阅读器，支持本地漫画、WebDAV 漫画源、第三方网络漫画源，支持 Android、iOS、Windows、鸿蒙、Linux、macOS 平台。 | [CyrilPeng/Venera-Next](https://github.com/CyrilPeng/Venera-Next) |
| 32 | AbsentMotion | Video Players & Editors | Kotlin | alto | 2026-12-21 | GitHub | The free and Open-source Alight Motion and Capcut Alternative! | [Comett1225/AbsentMotion](https://github.com/Comett1225/AbsentMotion) |
| 33 | NouTube | Entertainment | TypeScript | alto | 2026-12-21 | GitHub | YouTube and YouTube Music in a single app. No ads, plays in the background. | [nonbili/NouTube](https://github.com/nonbili/NouTube) |
| 34 | YTDLnis | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Full-featured audio/video downloader for Android using yt-dlp | [deniscerri/ytdlnis](https://github.com/deniscerri/ytdlnis) |
| 35 | Stream Goat | TV | Kotlin | alto | 2026-12-21 | GitHub | Stream Goat: movies, series, anime and Live TV on Windows, Linux, Android and Android TV. Runs CloudStream extensions and Stremio add-ons. C… | [sherazi5110/stream-goat](https://github.com/sherazi5110/stream-goat) |
| 36 | animestream | Comics | Dart | alto | 2026-12-21 | GitHub | An app to stream and download anime | [frostnova721/animestream](https://github.com/frostnova721/animestream) |
| 37 | PipePipe | Entertainment | Shell | alto | 2026-12-21 | GitHub | An open-source Android streaming client for YouTube, BiliBili, NicoNico and more, with powerful customization, content filtering and plugin … | [InfinityLoop1308/PipePipe](https://github.com/InfinityLoop1308/PipePipe) |
| 38 | OmniStream | TV | Kotlin | alto | 2026-12-21 | GitHub | sin dato | [sauliiin/open-Stremio](https://github.com/sauliiin/open-Stremio) |
| 39 | ARVIO | TV | Kotlin | alto | 2026-12-21 | GitHub | ARVIO - A poweful All-In-One mediahub with a modern and beautiful interface. | [ProdigyV21/ARVIO](https://github.com/ProdigyV21/ARVIO) |
| 40 | VesperTV | TV | Dart | alto | 2026-12-21 | GitHub | Free, open-source universal media player for Android TV, Fire TV, phones and Windows: live IPTV (M3U / Xtream Codes) with a real TV guide, c… | [NoXqc/VesperTV](https://github.com/NoXqc/VesperTV) |
| 41 | SmartTube | Entertainment | Java | alto | 2026-12-21 | GitHub | Browse media content with your own rules on Android TV | [yuliskov/SmartTube](https://github.com/yuliskov/SmartTube) |
| 42 | QuranApp | Books & Reference | Kotlin | alto | 2026-12-21 | GitHub | An ad-free and privacy-focused app for exploring the Holy Qur’an. | [AlfaazPlus/QuranApp](https://github.com/AlfaazPlus/QuranApp) |
| 43 | RuVideoHub | Entertainment | sin dato | alto | 2026-12-21 | GitHub | Приложение для просмотра онлайн видео | [bytebudda/RuVideoHub](https://github.com/bytebudda/RuVideoHub) |
| 44 | IReader | Books & Reference | Kotlin | alto | 2026-12-21 | GitHub | Free and open source novel reader for Android and Desktop. | [IReaderorg/IReader](https://github.com/IReaderorg/IReader) |
| 45 | Zangetsu | Entertainment | Dart | alto | 2026-12-21 | GitHub | Free, open-source app for anime, movies, series, manga and light novels — on Android, Android TV and iOS.. AppleTv(beta) Windows(beta) . | [Spyou/Zangetsu](https://github.com/Spyou/Zangetsu) |
| 46 | Next Player | Video Players & Editors | Kotlin | alto | 2026-12-21 | GitHub | An Android native video player | [anilbeesetti/nextplayer](https://github.com/anilbeesetti/nextplayer) |
| 47 | NewPipe | Entertainment | Java | alto | 2026-12-21 | GitHub | A libre lightweight streaming front-end for Android. | [TeamNewPipe/NewPipe](https://github.com/TeamNewPipe/NewPipe) |
| 48 | Miyorare | Comics | Kotlin | alto | 2026-12-21 | GitHub | A comic/novel reader forked DropSauce - based on Kotatsu, built to my own taste, feature requests welcome. | [Noirero/Miyorare](https://github.com/Noirero/Miyorare) |
| 49 | AnantPlay | Entertainment | Java | alto | 2026-12-21 | GitHub | AnantPlay: any streaming site, a real player. A TV-first Android app with a native player, ad blocking, in-app WARP and IPTV. Ships with no … | [AnantPlay/android](https://github.com/AnantPlay/android) |
| 50 | ShinKu | Comics | Kotlin | alto | 2026-12-21 | GitHub | a modern, rebranded, and enhanced fork of TachiyomiSY/Mihon, designed for a immersive and intelligent manga-reading experience. | [Harrys-HQ/ShinKu](https://github.com/Harrys-HQ/ShinKu) |
| 51 | Chimahon | Comics | Kotlin | alto | 2026-12-21 | GitHub | Mihon immersion fork with native dictionary lookup (Yomitan), Mokuro manga and anime support, Novel EPUB reader, and instant Anki card minin… | [Chimahon/chimahon](https://github.com/Chimahon/chimahon) |
| 52 | Kotatsu Next | Comics | Kotlin | alto | 2026-12-21 | GitHub | Full featured lightweight FOSS Manga/Manhua/Manhwa reader app for Android. | [Ero-gamer/Kotatsu-Next](https://github.com/Ero-gamer/Kotatsu-Next) |
| 53 | EhViewer | Comics | C | alto | 2026-12-21 | GitHub | ehviewer，用爱发电，快乐前行 | [xiaojieonly/Ehviewer_CN_SXJ](https://github.com/xiaojieonly/Ehviewer_CN_SXJ) |
| 54 | DebForge | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Android app for your debrid cloud. Stream or download movies and shows from Real-Debrid, TorBox etc. on phone, tablet and Android TV | [AbhinavXT/debforge](https://github.com/AbhinavXT/debforge) |
| 55 | FFmpeg GUI | Video Players & Editors | Kotlin | alto | 2026-12-21 | GitHub | Privacy-first media editor for Android powered by FFmpeg and local AI. Material 3 Expressive, live preview, zero permissions. | [marcomorosi06/FFmpegGUI](https://github.com/marcomorosi06/FFmpegGUI) |
| 56 | Houri | Comics | Kotlin | alto | 2026-12-21 | GitHub | Free and open source manga reader for Android. Formerly Houri. | [PineappleTwilight/houri](https://github.com/PineappleTwilight/houri) |
| 57 | 极光视界 | Video Players & Editors | Kotlin | alto | 2026-12-21 | GitHub | 极光视界：Material 3 多视频源 Android 客户端，支持原生播放与离线缓存 | [RandyVae/AuroraShelf](https://github.com/RandyVae/AuroraShelf) |
| 58 | CYTV | TV | Python | alto | 2026-12-21 | GitHub | A clean home screen for LG webOS. No root. No always-on computer. On-TV Home-button helper, a customizable app grid and dock, and a way back… | [Razdva122/clean-your-tv-lg-webos](https://github.com/Razdva122/clean-your-tv-lg-webos) |
| 59 | Novelia | Books & Reference | Kotlin | alto | 2026-12-21 | GitHub | 面向轻小说机翻机器人的安卓客户端 | [nobYoQ/novelia](https://github.com/nobYoQ/novelia) |
| 60 | Usagi | Comics | Kotlin | alto | 2026-12-21 | GitHub | Just a simple, free and open-source manga reader for Android 5.0+ | [UsagiApp/Usagi](https://github.com/UsagiApp/Usagi) |
| 61 | mpvRx | Video Players & Editors | Kotlin | alto | 2026-12-21 | GitHub | The most Powerful, Efficient + Feature-packed media player fork you’ll find anywhere. | [Riteshp2001/mpvRx](https://github.com/Riteshp2001/mpvRx) |
| 62 | Breeze | Comics | Dart | alto | 2026-12-21 | GitHub | 使用flutter构建的漫画阅读器，通过插件提供漫画支持。 | [deretame/Breeze](https://github.com/deretame/Breeze) |
| 63 | XCimoc | Comics | Java | alto | 2026-12-21 | GitHub | XCimoc 漫画阅读器，拥有众多漫画源，支持下载漫画和导出漫画 | [xyrlsz/XCimoc](https://github.com/xyrlsz/XCimoc) |
| 64 | 红果TV | TV | sin dato | alto | 2026-12-21 | GitHub | 壳 + 内容插件 + 播放内核完全分离的 Android 短剧客户端（MIT） | [pan8664716/HGTV](https://github.com/pan8664716/HGTV) |
| 65 | 茗影院 | TV | Java | alto | 2026-12-21 | GitHub | 一个面向 Android 横屏大屏（平板 / 投影仪 / TV） 的影视播放器，兼容 TVBox 生态的接口源与爬虫生态， 内置双播放内核、直播、网盘、投屏、推送配置等模块，全部用 Java + 原生 Android 实现。 | [gaojunxiangfree/ming-tv](https://github.com/gaojunxiangfree/ming-tv) |
| 66 | 默影视 | Entertainment | PowerShell | alto | 2026-12-21 | GitHub | 默影视实验室版自动构建 | [woaiguyu1314/webhtv-lab](https://github.com/woaiguyu1314/webhtv-lab) |
| 67 | Anikku | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Free and open source anime watcher for Android | [komikku-app/anikku](https://github.com/komikku-app/anikku) |
| 68 | Just+ Player | Video Players & Editors | sin dato | alto | 2026-12-21 | GitHub | sin dato | [just-plus-player/just-plus-player](https://github.com/just-plus-player/just-plus-player) |
| 69 | myDV | TV | sin dato | alto | 2026-12-21 | GitHub | 保持深呼吸！ | [mytv-android/myDV](https://github.com/mytv-android/myDV) |
| 70 | Bangumi | Entertainment | TypeScript | alto | 2026-12-21 | GitHub | :electron: An unofficial https://bgm.tv ui first app client for Android and iOS, built with React Native. 一个无广告、以爱好为驱动、不以盈利为目的、专门做 ACG 的类似豆瓣… | [czy0729/Bangumi](https://github.com/czy0729/Bangumi) |
| 71 | Syncwe | TV | sin dato | alto | 2026-12-21 | GitHub | Syncwe（一起看）— 跨平台异地同步观影 \| 三内核播放器 · 弹幕互动 · Emby 集成 · 夸克网盘 · WebDAV \| iOS · Android · Windows · macOS | [SyncweApp/syncwe](https://github.com/SyncweApp/syncwe) |
| 72 | mpvium | Video Players & Editors | Kotlin | alto | 2026-12-21 | GitHub | Sane defaults, pro-level control. An Android video player powered by mpv and libmpv. | [Aryan447/mpvium](https://github.com/Aryan447/mpvium) |
| 73 | Komiho | Comics | Kotlin | alto | 2026-12-21 | GitHub | Komiho: a native Android comic reader with multi-source support and built-in AI image enhancement. | [ruzhe85/Komiho](https://github.com/ruzhe85/Komiho) |
| 74 | Слушать всем | Books & Reference | Kotlin | alto | 2026-12-21 | GitHub | sin dato | [smold22/AudioBook](https://github.com/smold22/AudioBook) |
| 75 | CyTube | TV | Kotlin | alto | 2026-12-21 | GitHub | CyTube APK for Android, Android TV and Fire TV — an open-source native CyTube client with synchronized video playback, chat, playlists and c… | [Hostu404/cytube-apk](https://github.com/Hostu404/cytube-apk) |
| 76 | Sozo | Entertainment | Dart | alto | 2026-12-21 | GitHub | Sozo focuses on a cinematic mobile experience: fast browsing, clean visuals, smooth playback, and a layout that feels made for everyday watc… | [professorDeveloper/sozo](https://github.com/professorDeveloper/sozo) |
| 77 | AniDash | Comics | Dart | alto | 2026-12-21 | GitHub | AniDash – Open-source anime streaming, tracking, manga and offline download app for Android. | [anshdeepofficial/AniDash](https://github.com/anshdeepofficial/AniDash) |
| 78 | Izuko TV | TV | Kotlin | alto | 2026-12-21 | GitHub | Izuko TV：安卓电视（Android TV）番剧应用，基于 Animeko，直连 Bangumi（最低支持 Android 7.1） | [GrahamZen/izuko-tv](https://github.com/GrahamZen/izuko-tv) |
| 79 | LNReader | Books & Reference | TypeScript | alto | 2026-12-21 | GitHub | Light novel reader for Android. | [LNReader/lnreader](https://github.com/LNReader/lnreader) |
| 80 | mpvRx | Video Players & Editors | Kotlin | alto | 2026-12-21 | GitHub | The most Powerful, Efficient + Feature-packed media player fork you’ll find anywhere. | [Utsavrajputt/Replay](https://github.com/Utsavrajputt/Replay) |
| 81 | LUMI | Books & Reference | Kotlin | alto | 2026-12-21 | GitHub | 一款简洁易用的 Android 电子书阅读器。 | [huangder/Lumi_Books](https://github.com/huangder/Lumi_Books) |
| 82 | CinefinTV | TV | Kotlin | alto | 2026-12-21 | GitHub | Android TV Client for Jellyfin | [rpeters1430/CinefinTV](https://github.com/rpeters1430/CinefinTV) |
| 83 | Shikimori App | Comics | Kotlin | alto | 2026-12-21 | GitHub | Android client for shikimori.io | [kotoshii/Shikimori-App-Remastered](https://github.com/kotoshii/Shikimori-App-Remastered) |
| 84 | Core Shift | TV | Kotlin | alto | 2026-12-21 | GitHub | Core Builds apps for Android TV: an icon pack with banners and wallpapers for Projectivy Launcher, room EQ measured with your remote, a spor… | [brevityA/CoreBuildsApps](https://github.com/brevityA/CoreBuildsApps) |
| 85 | Core Builds Pop | TV | Kotlin | alto | 2026-12-21 | GitHub | Core Builds apps for Android TV: an icon pack with banners and wallpapers for Projectivy Launcher, room EQ measured with your remote, a spor… | [brevityA/CoreBuildsApps](https://github.com/brevityA/CoreBuildsApps) |
| 86 | Core Builds Icon Pack | TV | Kotlin | alto | 2026-12-21 | GitHub | Core Builds apps for Android TV: an icon pack with banners and wallpapers for Projectivy Launcher, room EQ measured with your remote, a spor… | [brevityA/CoreBuildsIconPack](https://github.com/brevityA/CoreBuildsIconPack) |
| 87 | StoryArc | Books & Reference | Swift | alto | 2026-12-21 | GitHub | Native comic, manga and ebook readers for iOS and Android — read local files, SMB shares, OPDS catalogues and Kavita servers, offline-first | [me-cedric/StoryArc](https://github.com/me-cedric/StoryArc) |
| 88 | LunarTune | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Yet another awesome YT music Client | [cognitiveshadows03/LunarTune](https://github.com/cognitiveshadows03/LunarTune) |
| 89 | Aulama Anime TV | TV | Kotlin | alto | 2026-12-21 | GitHub | 目前最好的 Android TV／Google TV 動漫 App：免費下載，支援中文動漫搜尋、電視追番、多線路播放、收藏新集提醒及跳過片頭片尾。 | [siumiu1968/AulamaAnime_TV](https://github.com/siumiu1968/AulamaAnime_TV) |
| 90 | Kahon | Comics | Kotlin | alto | 2026-12-21 | GitHub | A fork of Mihon with some annoying restrictions removed | [AmanoTeam/Kahon](https://github.com/AmanoTeam/Kahon) |
| 91 | Tsuki β | Comics | Kotlin | alto | 2026-12-21 | GitHub | 🌙 Android Manga and Light Novel Reader App with 1200+ sources, auto parser detection, Android 6+ | [TsukiAndroid/Tsuki](https://github.com/TsukiAndroid/Tsuki) |
| 92 | Atlas Player | TV | Kotlin | alto | 2026-12-21 | GitHub | Atlas Player es un reproductor IPTV para Android TV diseñado para navegar entre diferentes canales de televisión, todo en una interfaz fluid… | [Vicioware/Atlas-Player](https://github.com/Vicioware/Atlas-Player) |
| 93 | 柠檬IPTV直播 | TV | Kotlin | alto | 2026-12-21 | GitHub | 柠檬IPTV直播播放器 内置最新直播源 | [jia070310/lemonTV](https://github.com/jia070310/lemonTV) |
| 94 | Extreme TV | TV | Kotlin | alto | 2026-12-21 | GitHub | ARVIO - A media hub application with a modern, beautiful interface. | [derangedchief-crypto/ARVIO](https://github.com/derangedchief-crypto/ARVIO) |
| 95 | OpenBible | Books & Reference | Kotlin | alto | 2026-12-21 | GitHub | OpenBible provides the Bible with as little distractions as possible | [SchweGELBin/OpenBible2](https://github.com/SchweGELBin/OpenBible2) |
| 96 | Hanime | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | 第三方 Han1me 原生Android客户端，支持视频浏览、搜索、流媒体播放、离线下载、收藏与历史记录。 | [Amisles/HanimeAndroid](https://github.com/Amisles/HanimeAndroid) |
| 97 | Core Motion | TV | Kotlin | alto | 2026-12-21 | GitHub | Core Builds apps for Android TV: an icon pack with banners and wallpapers for Projectivy Launcher, room EQ measured with your remote, a spor… | [brevityA/CoreBuildsApps](https://github.com/brevityA/CoreBuildsApps) |
| 98 | Core Line | TV | Kotlin | alto | 2026-12-21 | GitHub | Core Builds apps for Android TV: an icon pack with banners and wallpapers for Projectivy Launcher, room EQ measured with your remote, a spor… | [brevityA/CoreBuildsApps](https://github.com/brevityA/CoreBuildsApps) |
| 99 | Hedon Haven | Entertainment | Dart | alto | 2026-12-21 | GitHub | An adult content aggregator app. | [Hedon-Haven/Hedon-Haven](https://github.com/Hedon-Haven/Hedon-Haven) |
| 100 | Kototoro Nightly | Comics | Kotlin | alto | 2026-12-21 | GitHub | Manga, Novel, and Video reader for Android | [Kototoro-app/Kototoro](https://github.com/Kototoro-app/Kototoro) |
| 101 | AnimeWorld | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Anime Watcher, Manga Reader, and Novel Reader as three separate apps, same UI | [jakepurple13/OtakuWorld](https://github.com/jakepurple13/OtakuWorld) |
| 102 | NovelWorld | Books & Reference | Kotlin | alto | 2026-12-21 | GitHub | Anime Watcher, Manga Reader, and Novel Reader as three separate apps, same UI | [jakepurple13/OtakuWorld](https://github.com/jakepurple13/OtakuWorld) |
| 103 | MangaWorld | Comics | Kotlin | alto | 2026-12-21 | GitHub | Anime Watcher, Manga Reader, and Novel Reader as three separate apps, same UI | [jakepurple13/OtakuWorld](https://github.com/jakepurple13/OtakuWorld) |
| 104 | Showlyfin | TV | Kotlin | alto | 2026-12-21 | GitHub | Showlyfin — Yeshowly + Yellyfin unified Android app (phone + TV) | [jankoran90/showlyfin](https://github.com/jankoran90/showlyfin) |
| 105 | Moo-vie | TV | Kotlin | alto | 2026-12-21 | GitHub | Plex/Stremio/Streaming websites, all-in-one alternative for Android TV and Desktop | [JibayMcs/MooVie](https://github.com/JibayMcs/MooVie) |
| 106 | Rokku | Comics | Kotlin | alto | 2026-12-21 | GitHub | Free and open source manga reader for Android. Fork of Yōkai/TachiyomiJ2K/Mihon | [rokku-app/rokku](https://github.com/rokku-app/rokku) |
| 107 | Wholphin | TV | Kotlin | alto | 2026-12-21 | GitHub | An OSS Android TV client for Jellyfin | [damontecres/Wholphin](https://github.com/damontecres/Wholphin) |
| 108 | RdTube | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Reddit Client for Videos with YouTube like ui and controls, with optional sign in option | [LeanBitLab/RdTube](https://github.com/LeanBitLab/RdTube) |
| 109 | ErmChat | Entertainment | Dart | alto | 2026-12-21 | GitHub | Mobile Twitch chat app made from Flutter | [banan-guh/ErmChat](https://github.com/banan-guh/ErmChat) |
| 110 | 网页电视 | TV | Java | alto | 2026-12-21 | GitHub | 开源网页电视 | [buhanzhe/NativeWasmTv](https://github.com/buhanzhe/NativeWasmTv) |
| 111 | KOReader | Books & Reference | Lua | alto | 2026-12-21 | GitHub | An ebook reader application supporting PDF, DjVu, EPUB, FB2 and many more formats, running on Cervantes, Kindle, Kobo, PocketBook and Androi… | [koreader/koreader](https://github.com/koreader/koreader) |
| 112 | JTBS IPTV | TV | JavaScript | alto | 2026-12-21 | GitHub | sin dato | [joelgomes001/IPTV-Player](https://github.com/joelgomes001/IPTV-Player) |
| 113 | NewPipe refactor.nightly | Entertainment | Java | alto | 2026-12-21 | GitHub | A libre lightweight streaming front-end for Android. | [TeamNewPipe/NewPipe](https://github.com/TeamNewPipe/NewPipe) |
| 114 | Tsuki α | Comics | Kotlin | alto | 2026-12-21 | GitHub | 🌙 Android Manga and Light Novel Reader App with 1200+ sources, auto parser detection, Android 6+ | [TsukiAndroid/Tsuki](https://github.com/TsukiAndroid/Tsuki) |
| 115 | Conty | Books & Reference | TypeScript | alto | 2026-12-21 | GitHub | Interactive stories for kids. Download & play offline, anytime! | [Akylas/conty](https://github.com/Akylas/conty) |
| 116 | LTvLauncher | TV | Dart | alto | 2026-12-21 | GitHub | A minimal, open-source Android TV launcher featuring WiFi data usage widget, an inbuilt OLED friendly screensaver, and improved UX. A custom… | [LeanBitLab/LtvLauncher](https://github.com/LeanBitLab/LtvLauncher) |
| 117 | Findroid | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Third-party native Jellyfin Android app | [jarnedemeulemeester/findroid](https://github.com/jarnedemeulemeester/findroid) |
| 118 | Petal | Entertainment | Dart | alto | 2026-12-21 | GitHub | A cross-platform torrent streaming client built with Flutter | [kawaiiepic/Petal](https://github.com/kawaiiepic/Petal) |
| 119 | StreamVault | TV | Kotlin | alto | 2026-12-21 | GitHub | StreamVault is a TV-first free IPTV player for Android TV built with Kotlin, Jetpack Compose, Room, Hilt, and Media3. | [Davidona/StreamVault-IPTV](https://github.com/Davidona/StreamVault-IPTV) |
| 120 | Freeflix | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | I-m Done — Android streaming app | [ashtonhardy555-stack/I-m-done](https://github.com/ashtonhardy555-stack/I-m-done) |
| 121 | RuVideoHub | Entertainment | sin dato | alto | 2026-12-21 | GitHub | Приложение для просмотра онлайн видео | [ByteBudda/RuVideoHub](https://github.com/ByteBudda/RuVideoHub) |
| 122 | Linplayer | Entertainment | Go | alto | 2026-12-21 | GitHub | 一个开源的播放器 | [zzzwannasleep/LinPlayer](https://github.com/zzzwannasleep/LinPlayer) |
| 123 | NewPipe nightly | Entertainment | Java | alto | 2026-12-21 | GitHub | A libre lightweight streaming front-end for Android. | [TeamNewPipe/NewPipe](https://github.com/TeamNewPipe/NewPipe) |
| 124 | Hoshi Reader | Books & Reference | Kotlin | alto | 2026-12-21 | GitHub | Hoshi Reader Android: Japanese EPUB reader with Yomitan lookup, Anki mining, audiobook read-along, text-to-speech(TTS), and e-ink support. | [HuangAntimony/Hoshi-Reader-Android](https://github.com/HuangAntimony/Hoshi-Reader-Android) |
| 125 | ViTune | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | An Android application for seamless music streaming | [25huizengek1/ViTune](https://github.com/25huizengek1/ViTune) |
| 126 | ArchiveTune | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | 🌸 The Cutest Music Player With Support Local File and Youtube Music for Android! | [koiverse/ArchiveTune](https://github.com/koiverse/ArchiveTune) |
| 127 | NullFlix | Entertainment | TypeScript | alto | 2026-12-21 | GitHub | Movie Streaming Platform | [X-TechPro/NullFlix](https://github.com/X-TechPro/NullFlix) |
| 128 | KiduyuTV | TV | Kotlin | alto | 2026-12-21 | GitHub | 📺 Android TV and Fire TV streaming app offering a curated collection of 🎬 movies and 📺 TV shows with a comfortable 🛋️ lean-back interface de… | [kiduyu-klaus/KiduyuTv_final](https://github.com/kiduyu-klaus/KiduyuTv_final) |
| 129 | Anx Reader | Books & Reference | Dart | alto | 2026-12-21 | GitHub | Featuring powerful AI capabilities and supporting various e-book formats, it makes reading smarter and more focused. | [Anxcye/anx-reader](https://github.com/Anxcye/anx-reader) |
| 130 | VPN4TV Native | TV | Kotlin | alto | 2026-12-21 | GitHub | VPN4TV Native — Kotlin Android TV VPN client based on sing-box | [VPN4TV/vpn4tv-native](https://github.com/VPN4TV/vpn4tv-native) |
| 131 | Kaizoyu! | Comics | Python | alto | 2026-12-21 | GitHub | k.delivery simplifies the process of creating anime tracking apps | [astarivi/KaizoDelivery](https://github.com/astarivi/KaizoDelivery) |
| 132 | HA TV Dashboard | TV | sin dato | alto | 2026-12-21 | GitHub | sin dato | [nodinosaur/ha_tv_dashboard_wiki](https://github.com/nodinosaur/ha_tv_dashboard_wiki) |
| 133 | mediastorm | TV | Go | alto | 2026-12-21 | GitHub | Repository for the mediastorm project. | [godver3/strmr](https://github.com/godver3/strmr) |
| 134 | Navis | Books & Reference | Dart | alto | 2026-12-21 | GitHub | Cephalon Navis is an app inspired by Warframe Hub. | [WFCD/navis](https://github.com/WFCD/navis) |
| 135 | FlauncherL | TV | Dart | alto | 2026-12-21 | GitHub | A minimal, open-source Android TV launcher featuring WiFi data usage widget, an inbuilt OLED friendly screensaver, and improved UX. A custom… | [LeanBitLab/FlauncherL](https://github.com/LeanBitLab/FlauncherL) |
| 136 | SmartTube | Video Players & Editors | Java | alto | 2026-12-21 | GitHub | Browse media content with your own rules on Android TV | [yuliskov/SmartTubeNext](https://github.com/yuliskov/SmartTubeNext) |
| 137 | Dantotsu | Comics | Python | alto | 2026-12-21 | GitHub | Automatically Builds Dantotsu Dev Branch | [itsmechinmoy/dantotsu-updater](https://github.com/itsmechinmoy/dantotsu-updater) |
| 138 | SmartTube beta | Entertainment | Java | alto | 2026-12-21 | GitHub | Browse media content with your own rules on Android TV | [yuliskov/SmartTube](https://github.com/yuliskov/SmartTube) |
| 139 | PJY TV | TV | HTML | alto | 2026-12-21 | GitHub | korea live tv app for android | [kenpark76/kenpark76.github.io](https://github.com/kenpark76/kenpark76.github.io) |
| 140 | 轻小说文库 | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | 轻小说文库 (Wenku8.com) 安卓版第三方公益App，始于2014年的初版Material Design风格、非盈利、Play Store上安装包最小的轻小说阅读器 (light novel reader)。目前网站的API由于被大量滥用，已更新成我自己架的 Cloudf… | [MewX/light-novel-library_Wenku8_Android](https://github.com/MewX/light-novel-library_Wenku8_Android) |
| 141 | Jellyfin | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Android TV Client for Jellyfin | [jellyfin/jellyfin-androidtv](https://github.com/jellyfin/jellyfin-androidtv) |
| 142 | Shaft | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Pixiv第三方Android客户端 | [CeuiLiSA/Pixiv-Shaft](https://github.com/CeuiLiSA/Pixiv-Shaft) |
| 143 | Movie DB | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | ShowCase is a fully open-source android application for exploring and organizing your personal collection of films and television series. | [WirelessAlien/MovieDB](https://github.com/WirelessAlien/MovieDB) |
| 144 | LISTEN.moe | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Official LISTEN.moe Android app | [LISTEN-moe/android-app](https://github.com/LISTEN-moe/android-app) |
| 145 | Flux News | Books & Reference | Swift | alto | 2026-12-21 | GitHub | A simple Newsreader for the miniflux backend (https://miniflux.app). | [KevinCFechtel/FluxNews](https://github.com/KevinCFechtel/FluxNews) |
| 146 | Animite | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | AniList client for Android | [imashnake0/Animite](https://github.com/imashnake0/Animite) |
| 147 | OtakuManager | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Anime Watcher, Manga Reader, and Novel Reader as three separate apps, same UI | [jakepurple13/OtakuWorld](https://github.com/jakepurple13/OtakuWorld) |
| 148 | AnimeWorldTV | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Anime Watcher, Manga Reader, and Novel Reader as three separate apps, same UI | [jakepurple13/OtakuWorld](https://github.com/jakepurple13/OtakuWorld) |
| 149 | KnownReader premium | Books & Reference | C | alto | 2026-12-21 | GitHub | Fork of CoolReader project. Origin: https://github.com/buggins/coolreader ; https://sourceforge.net/projects/crengine/ | [plotn/coolreader](https://github.com/plotn/coolreader) |
| 150 | Openreads | Books & Reference | Dart | alto | 2026-12-21 | GitHub | A mobile books tracker written in Flutter that respects your privacy. | [mateusz-bak/openreads](https://github.com/mateusz-bak/openreads) |
| 151 | TachiyomiJ2K | Comics | Kotlin | alto | 2026-12-21 | GitHub | Free and open source manga reader for Android | [Jays2Kings/tachiyomiJ2K](https://github.com/Jays2Kings/tachiyomiJ2K) |
| 152 | SunsetScrob | Entertainment | Kotlin | alto | 2026-12-21 | GitHub | Last.fm Android client app | [mataku/SunsetScrob](https://github.com/mataku/SunsetScrob) |
| 153 | TimeLapse | Video Players & Editors | C++ | alto | 2026-12-21 | GitHub | Create time lapse from a series of images or a video (android) | [danopdev/TimeLapse](https://github.com/danopdev/TimeLapse) |
| 154 | Kiwix | Books & Reference | Kotlin | alto | 2026-12-21 | GitHub | Kiwix for Android | [kiwix/kiwix-android](https://github.com/kiwix/kiwix-android) |
| 155 | AnimeFlow | Entertainment | Dart | alto | 2026-12-20 | GitHub | 跨平台看番 、追番软件,对接Bangumi服务同步用户收藏数据,对接弹弹Play提供弹幕体验，为您提供流畅的观影体验 | [openAnimeFlow/AnimeFlow](https://github.com/openAnimeFlow/AnimeFlow) |
| 156 | ThystTV | Entertainment | Kotlin | alto | 2026-12-20 | GitHub | Open-source Twitch client for Android with floating chat, flexible playback controls, local viewing stats and foldable layouts. Based on Xtr… | [tzii/ThystTV](https://github.com/tzii/ThystTV) |
| 157 | Nova Video Player | Video Players & Editors | HTML | alto | 2026-12-20 | GitHub | NOVA opeN sOurce Video plAyer: main repository to build them all | [nova-video-player/aos-AVP](https://github.com/nova-video-player/aos-AVP) |
| 158 | NClientV3 | Comics | Java | alto | 2026-12-20 | GitHub | A modernized, unofficial NHentai Android client. Fork of NClientV2 by Dar9586. | [yosefario-dev/NClientV3](https://github.com/yosefario-dev/NClientV3) |
| 159 | FireTheDJ TV | TV | Kotlin | alto | 2026-12-20 | GitHub | sin dato | [suryablaze02-byte/FireTheDJ](https://github.com/suryablaze02-byte/FireTheDJ) |
| 160 | Episteme | Books & Reference | Kotlin | alto | 2026-12-20 | GitHub | A multi-platform document and e-book reader. | [Aryan-Raj3112/episteme](https://github.com/Aryan-Raj3112/episteme) |
| 161 | TorrStream | Video Players & Editors | Kotlin | alto | 2026-12-20 | GitHub | TorrStream для Android: клиент TorrServer со встроенным плеером (форк LAMPA) | [cash94/TorrStream-Android](https://github.com/cash94/TorrStream-Android) |
| 162 | Yugen | Comics | Kotlin | alto | 2026-12-20 | GitHub | Yugen : a manga, light-novel reader and anime player. Yugen is the Android app of Project DeepSync with a full AniList / MyAnimeList / Manga… | [Arthurpendragon9876/DeepSync](https://github.com/Arthurpendragon9876/DeepSync) |
| 163 | AniZen Preview | Entertainment | sin dato | alto | 2026-12-20 | GitHub | Automated Preview Builds for AniZen | [salmanbappi/anizen-preview](https://github.com/salmanbappi/anizen-preview) |
| 164 | Kaisoku | Comics | Kotlin | alto | 2026-12-20 | GitHub | Manga reader for Android | [glitch-228/Kaisoku](https://github.com/glitch-228/Kaisoku) |
| 165 | Quallenkino | TV | Kotlin | alto | 2026-12-20 | GitHub | Quallenkino – Android-TV- und Fire-TV-App für Jellyfin mit Kino-Startseite, persönlichen Empfehlungen, Welten, Live-TV-Besetzung und Jellyse… | [DrdotHouse2106/Jellyfin-TV-Client](https://github.com/DrdotHouse2106/Jellyfin-TV-Client) |
| 166 | Hitori | Comics | Kotlin | alto | 2026-12-20 | GitHub | Hitori is a fork of Kotatsu-Redo. \| Manga reader for Android | [Hynf5/Hitori](https://github.com/Hynf5/Hitori) |
| 167 | Plume | TV | Kotlin | alto | 2026-12-20 | GitHub | 🪶 A lightweight, ad-free launcher for Android TV and Google TV. No tracking, no ads. Downloader code: 2125356 | [aradhyas8/Plume_Launcher](https://github.com/aradhyas8/Plume_Launcher) |
| 168 | 影视 | TV | Java | alto | 2026-12-20 | GitHub | sin dato | [wobuhui666/TV](https://github.com/wobuhui666/TV) |
| 169 | AniHyou | Entertainment | Kotlin | alto | 2026-12-20 | GitHub | Another unofficial Android AniList client | [axiel7/AniHyou-android](https://github.com/axiel7/AniHyou-android) |
| 170 | Bills | Entertainment | Kotlin | alto | 2026-12-20 | GitHub | 一个简洁、原生、高性能的第三方b站Android客户端 | [dhs0319/Bills](https://github.com/dhs0319/Bills) |
| 171 | 红果TV | TV | Kotlin | alto | 2026-12-20 | GitHub | 红果 TV · 原生客户端与自动更新,hongguoTV 的备份库，随对应仓库自动更新 | [jycao2/hongguoTV-updates](https://github.com/jycao2/hongguoTV-updates) |
| 172 | Komikku | Comics | Kotlin | alto | 2026-12-20 | GitHub | Free and open source manga reader for Android | [komikku-app/komikku](https://github.com/komikku-app/komikku) |
| 173 | nexhub | Entertainment | Dart | alto | 2026-12-20 | GitHub | NexHub 是一个基于 Flutter 构建的跨平台媒体聚合客户端，把「动漫、漫画、小说、影视、音频、直播」内容统一到一个应用里浏览、搜索、阅读与观看，兼容legado书源。 | [nexhub-app/Nexhub](https://github.com/nexhub-app/Nexhub) |
| 174 | myHotpot | TV | sin dato | alto | 2026-12-20 | GitHub | 火锅火锅一锅煮！ | [mytv-android/myHotpot](https://github.com/mytv-android/myHotpot) |
| 175 | 红果短剧 | TV | JavaScript | alto | 2026-12-20 | GitHub | 红果短剧 Android TV 及webOS、Mac、Windows 、Linux正式安装包、版本信息与更新说明 Android TV,webOS,Mac,Windows,Linux app for Hongguo short dramas. | [aston314/hongguo-tv-releases](https://github.com/aston314/hongguo-tv-releases) |
| 176 | Medeo | TV | Kotlin | alto | 2026-12-20 | GitHub | 一个影视播放app | [UntR/Medeo](https://github.com/UntR/Medeo) |
| 177 | Handy Reading | Books & Reference | Java | alto | 2026-12-20 | GitHub | Handy News Reader is a light and modern Android feed reader, based on Flym News Reader | [yanus171/Handy-News-Reader](https://github.com/yanus171/Handy-News-Reader) |
| 178 | Kararead | Books & Reference | Kotlin | alto | 2026-12-20 | GitHub | sin dato | [L-K-M/Kararead](https://github.com/L-K-M/Kararead) |
| 179 | Love Iwara | Entertainment | Dart | alto | 2026-12-20 | GitHub | Love Iwara (2i) — 非官方 Iwara 跨平台客户端，Flutter 打造：Android · Meta Quest · Windows · macOS · Linux · iOS。An unofficial cross-platform Iwara client… | [FoxSensei001/LoveIwara](https://github.com/FoxSensei001/LoveIwara) |
| 180 | CO3 | Books & Reference | JavaScript | alto | 2026-12-20 | GitHub | CO3 (Client of our own) is a FOSS mobile client for AO3 (Archive of our own) | [tbvns/CO3](https://github.com/tbvns/CO3) |
| 181 | REX Player | Video Players & Editors | Kotlin | alto | 2026-12-20 | GitHub | A modern Android video player powered by libmpv, built with Jetpack Compose. | [mpvRex/REX-Player](https://github.com/mpvRex/REX-Player) |
| 182 | Muzza | Entertainment | Kotlin | alto | 2026-12-20 | GitHub | A Material 3 YouTube Music client for Android | [Maloy-Android/Muzza](https://github.com/Maloy-Android/Muzza) |
| 183 | TVApp LiveTv & IPTV | TV | Kotlin | alto | 2026-12-20 | GitHub | Android TV and Google TV Live TV client using vendor TIF with custom channel management and IPTV support | [poolsoft/TVApp-LiveTV](https://github.com/poolsoft/TVApp-LiveTV) |
| 184 | Headent Client | Video Players & Editors | Kotlin | alto | 2026-12-20 | GitHub | Android client for Tvheadend — live TV, EPG, DVR and radio, for Android TV boxes and phones. Kotlin / Jetpack Compose. | [MikrotikExe/headentclient](https://github.com/MikrotikExe/headentclient) |
| 185 | Tubular-Fork | Entertainment | Java | alto | 2026-12-20 | GitHub | A fork of NewPipe that implements SponsorBlock and ReturnYouTubeDislike. | [feuerswut/Tubular-Revived](https://github.com/feuerswut/Tubular-Revived) |
| 186 | Aniyaa | Entertainment | Kotlin | alto | 2026-12-20 | GitHub | An app for everything on Nyaa | [Gourab0002/Aniyaa](https://github.com/Gourab0002/Aniyaa) |
| 187 | Buge Player | Video Players & Editors | Kotlin | alto | 2026-12-20 | GitHub | Buge Player is a privacy-first Android media player with Material Design 3. Play local audio/video and network streams with queue management… | [BugeStudioTeam/Buge-Player](https://github.com/BugeStudioTeam/Buge-Player) |
| 188 | NClientV3 | Comics | Java | alto | 2026-12-20 | GitHub | An unofficial NHentai android client | [maxwai/NClientV3](https://github.com/maxwai/NClientV3) |
| 189 | AniZen | Comics | Kotlin | alto | 2026-12-20 | GitHub | sin dato | [salmanbappi/AniZen](https://github.com/salmanbappi/AniZen) |
| 190 | Cinetry | Entertainment | sin dato | alto | 2026-12-20 | GitHub | Cinetry多媒体播放器，Jellyfin、Emby、CMS、IPTV、Webdav、Alist、Openlist、Subsonic、Navidrom、GD音乐台、audiobookshelf、道理鱼、飞牛影视数据导入，服务器一键切换，多服务器数据聚合搜索，支持Andorid、… | [gstory0404/Cinetry](https://github.com/gstory0404/Cinetry) |
| 191 | mpx | Video Players & Editors | Kotlin | alto | 2026-12-20 | GitHub | a media player for android built on mpv player with nice UI | [mohammedbakri123/MPx-player](https://github.com/mohammedbakri123/MPx-player) |
| 192 | EhViewer | Entertainment | Kotlin | alto | 2026-12-20 | GitHub | 🥥 A fork of EhViewer, feature requests are not accepted. Forked from https://gitlab.com/NekoInverter/EhViewer | [EhViewer-NekoInverter/EhViewer](https://github.com/EhViewer-NekoInverter/EhViewer) |
| 193 | Anikku | Comics | sin dato | alto | 2026-12-20 | GitHub | sin dato | [komikku-app/anikku-preview](https://github.com/komikku-app/anikku-preview) |
| 194 | 看动漫 | TV | Kotlin | alto | 2026-12-20 | GitHub | Android TV版动漫app, 不止是樱花动漫 | [peacefulprogram/sakura-animation](https://github.com/peacefulprogram/sakura-animation) |
| 195 | Tubular | Entertainment | Java | alto | 2026-12-20 | GitHub | sin dato | [mikooomich/Tubular](https://github.com/mikooomich/Tubular) |
| 196 | Katana Beta | Comics | Kotlin | alto | 2026-12-20 | GitHub | Compose Multiplatform (Android/iOS) client for Anilist. 100% Kotlin & Compose. | [alvr/katana](https://github.com/alvr/katana) |
| 197 | Anecdote | Entertainment | Java | alto | 2026-12-20 | GitHub | Simple application that parse website data such as 9GAG or FML. Support any website, display a list of predefined website at startup | [HugoGresse/Anecdote](https://github.com/HugoGresse/Anecdote) |
| 198 | BookTorr | Books & Reference | JavaScript | alto | 2026-12-19 | GitHub | Self-hosted library for e-books and audiobooks over torrents | [Dift45445/BookTorr](https://github.com/Dift45445/BookTorr) |
| 199 | Xadarr | TV | Kotlin | alto | 2026-12-19 | GitHub | Xadarr - Android TV media hub that syncs across all your devices | [Vansmak/xadarr](https://github.com/Vansmak/xadarr) |
| 200 | Animetail | Comics | sin dato | alto | 2026-12-19 | GitHub | sin dato | [Dark25/Animetail-preview](https://github.com/Dark25/Animetail-preview) |
| 201 | Pulsar | TV | sin dato | alto | 2026-12-19 | GitHub | Pulsar - device pulse on screen: floating load monitor, live charts, remote/keyboard bindings, gestures, dock panel, AFR. For Android phones… | [drugoj00/pulsar](https://github.com/drugoj00/pulsar) |
| 202 | Dartotsu | Entertainment | Dart | alto | 2026-12-19 | GitHub | A multiplatform tracking client based on Dantotsu | [aayush2622/Dartotsu](https://github.com/aayush2622/Dartotsu) |
| 203 | BitChord | TV | Kotlin | alto | 2026-12-19 | GitHub | BitChord - A modern YouTube music client with clean aesthetics inspired from Apple Music | [kushagrasinghx/BitChord](https://github.com/kushagrasinghx/BitChord) |
| 204 | 哔哩经典 | Entertainment | Java | alto | 2026-12-19 | GitHub | 旧设备也要看B站！正在公测中（） | [AktuelleKamera/BiliClassic](https://github.com/AktuelleKamera/BiliClassic) |
| 205 | QuickNovel | Books & Reference | Kotlin | alto | 2026-12-19 | GitHub | Android app for downloading novels | [LagradOst/QuickNovel](https://github.com/LagradOst/QuickNovel) |
| 206 | NewTube | Entertainment | Java | alto | 2026-12-19 | GitHub | SmartTube for phones, unofficial: an open-source YouTube client for Android. Background play, PiP, SponsorBlock, DeArrow, save for offline, … | [aleixrodriala/newtube](https://github.com/aleixrodriala/newtube) |
| 207 | BLBL-ZD 兼容版 | TV | sin dato | alto | 2026-12-19 | GitHub | 一个使用ai开发的B站安卓客户端，支持TV遥控器操作、平板触摸操作。An AI-developed Bilibili Android client ,that supports both TV remote control and tablet touch operations. | [cwe88108/BLBL-ZD](https://github.com/cwe88108/BLBL-ZD) |
| 208 | 好听-TV | TV | Kotlin | alto | 2026-12-19 | GitHub | sin dato | [qq294716498/walkman-tv](https://github.com/qq294716498/walkman-tv) |
| 209 | StreamBridge | Entertainment | Kotlin | alto | 2026-12-19 | GitHub | Open-source media client for Android and iOS. Your Media, Your Way. | [sascio/MyBridge](https://github.com/sascio/MyBridge) |
| 210 | 4789 TV | TV | Kotlin | alto | 2026-12-19 | GitHub | Standalone video and IPTV app for Android TV, Google TV and Fire TV, with remote browsing, a live guide and optional iPhone casting. | [4789-app/4789-tv](https://github.com/4789-app/4789-tv) |
| 211 | uukanshu | Books & Reference | Kotlin | alto | 2026-12-19 | GitHub | Clean minimalist Android reader for novels from uukanshu.cc — no images, no ads | [edisoncks/uukanshu-app](https://github.com/edisoncks/uukanshu-app) |
| 212 | 柠檬影视 | TV | Java | alto | 2026-12-19 | GitHub | 一款在手机和电视上看影视剧的安卓TV APP，前端支持安卓TV，后端服务器是MACCMS影视服务 | [jia070310/lemonTV-Film](https://github.com/jia070310/lemonTV-Film) |
| 213 | RaccNet Lite | Entertainment | Kotlin | alto | 2026-12-19 | GitHub | sin dato | [RechoRaccoon/RaccNet-Pocket](https://github.com/RechoRaccoon/RaccNet-Pocket) |
| 214 | LR Reader | Comics | Kotlin | alto | 2026-12-19 | GitHub | An Android client for LANraragi | [Xslx98/LRReader](https://github.com/Xslx98/LRReader) |
| 215 | Megacubo | TV | JavaScript | alto | 2026-12-19 | GitHub | Free, open-source IPTV/M3U player for Desktop & Android since 2008. Support the project with optional Premium features like recording and ca… | [EdenwareApps/Megacubo](https://github.com/EdenwareApps/Megacubo) |
| 216 | Pokomi | Entertainment | Kotlin | alto | 2026-12-19 | GitHub | Free and open source manga reader for Android, featuring Author Following to easily subscribe and track your favorite authors' latest works. | [pokedo0/Pokomi](https://github.com/pokedo0/Pokomi) |
| 217 | Han1meViewer | Entertainment | Kotlin | alto | 2026-12-19 | GitHub | hanime1的三方客户端，提高了一些播放体验 | [misaka10032w/Han1meViewer](https://github.com/misaka10032w/Han1meViewer) |
| 218 | maytube | Entertainment | Kotlin | alto | 2026-12-19 | GitHub | eys | [jhu7600codes/dir-projects](https://github.com/jhu7600codes/dir-projects) |
| 219 | Compressor | Video Players & Editors | Kotlin | alto | 2026-12-19 | GitHub | Lightning fast, ad free, super lightweight native video compressor for Android | [JoshAtticus/Compressor](https://github.com/JoshAtticus/Compressor) |
| 220 | Aperture | TV | Kotlin | alto | 2026-12-19 | GitHub | Finally, a Material 3 Expressive Media Player for Android TV. | [XDanfr/Aperture](https://github.com/XDanfr/Aperture) |
| 221 | Bible Study | Books & Reference | Kotlin | alto | 2026-12-19 | GitHub | AndBible: Bible Study | [AndBible/and-bible](https://github.com/AndBible/and-bible) |
| 222 | Nosved Player | Video Players & Editors | Kotlin | alto | 2026-12-19 | GitHub | Modern Android video player built using Material 3 Expressive and mpv-android for Smooth performance and less heavy UI | [DevSon1024/Nosved-Player](https://github.com/DevSon1024/Nosved-Player) |
| 223 | pic2acg | Comics | Dart | alto | 2026-12-19 | GitHub | bika 哔咔 全平台客户端。A comic browser，support Android / iOS / MacOS / Windows / Linux. | [ComicSparks/pikapika](https://github.com/ComicSparks/pikapika) |
| 224 | Mikansei | Entertainment | Kotlin | alto | 2026-12-19 | GitHub | Danbooru client for Android | [uragiristereo/Mikansei](https://github.com/uragiristereo/Mikansei) |
| 225 | Komikku | Comics | sin dato | alto | 2026-12-19 | GitHub | sin dato | [komikku-app/komikku-preview](https://github.com/komikku-app/komikku-preview) |
| 226 | Violet | Entertainment | TypeScript | alto | 2026-12-19 | GitHub | next gen project violet | [project-violet/violet](https://github.com/project-violet/violet) |
| 227 | Animetail | Comics | Kotlin | alto | 2026-12-19 | GitHub | Official fork of Aniyomi | [Animetailapp/Animetail](https://github.com/Animetailapp/Animetail) |
| 228 | AniTrend | Entertainment | Kotlin | alto | 2026-12-19 | GitHub | Track all your favorite Anime & Manga with AniTrend as it offers anime or manga lookup, tracking and reference powered by AniList | [AniTrend/anitrend-app](https://github.com/AniTrend/anitrend-app) |
| 229 | Immich TV | TV | Kotlin | alto | 2026-12-19 | GitHub | An Android TV app for the self hosted photos and videos backup solution. | [giejay/Immich-Android-TV](https://github.com/giejay/Immich-Android-TV) |
| 230 | Bibledit | Books & Reference | C | alto | 2026-12-19 | GitHub | Bibledit for Android | [bibledit/android](https://github.com/bibledit/android) |
| 231 | AnimeGo | Comics | Dart | alto | 2026-12-19 | GitHub | An unofficial app for gogoanime | [HQAnime/AnimeGo-Re](https://github.com/HQAnime/AnimeGo-Re) |
| 232 | PixEz | Comics | Dart | alto | 2026-12-19 | GitHub | 一个支持免代理直连及查看动图的第三方Pixiv flutter客户端 | [Notsfsssf/pixez-flutter](https://github.com/Notsfsssf/pixez-flutter) |
| 233 | TachiyomiAZ | Comics | Kotlin | alto | 2026-12-19 | GitHub | Free and open source EMAIL AND FREE DOUJIN reader for Android and iOS | [az4521/TachiyomiAZ](https://github.com/az4521/TachiyomiAZ) |
| 234 | NekoVideo | Video Players & Editors | Kotlin | alto | 2026-12-18 | GitHub | A Android video player | [FellipitoPV/NekoVideo](https://github.com/FellipitoPV/NekoVideo) |
| 235 | Amai | Entertainment | Kotlin | alto | 2026-12-18 | GitHub | Android app for browsing and downloading content from Nhentai.net - currently in development | [wightwulf1944/Amai](https://github.com/wightwulf1944/Amai) |
| 236 | YouTube | TV | Python | alto | 2026-12-18 | GitHub | Android TV YouTube client with integrated NoDPI engine for transparent censorship circumvention | [commensal/NoDpiTube](https://github.com/commensal/NoDpiTube) |
| 237 | PiliPlus | Entertainment | Dart | alto | 2026-12-18 | GitHub | PiliPlus | [bggRGjQaUbCoE/PiliPlus](https://github.com/bggRGjQaUbCoE/PiliPlus) |
| 238 | PlayTube | Entertainment | Kotlin | alto | 2026-12-18 | GitHub | Stream and download YouTube videos without intrusive ads. Fast and lightweight at just ~8MB, with a clean, modern UI. | [arslandaim-hub/PlayTube](https://github.com/arslandaim-hub/PlayTube) |
| 239 | Futon | Comics | Kotlin | alto | 2026-12-18 | GitHub | Manga and novel reader for Android | [AppFuton/Futon](https://github.com/AppFuton/Futon) |
| 240 | HDBYvv | TV | sin dato | alto | 2026-12-18 | GitHub | 支持手机、平板、Android TV 与 Android 车机的直播聚合（虎牙、斗鱼、Bilibili、抖音、YY、快手、Twitch、IPTV）、 红果与 WebDAV 媒体客户端 | [leonwu85/HDBYvv](https://github.com/leonwu85/HDBYvv) |
| 241 | KazumiTV | TV | Dart | alto | 2026-12-18 | GitHub | A Kazumi-based anime browser and player for Android TV, optimized for remote controls, with danmaku and phone remote support. | [znbsf/KazumiTV](https://github.com/znbsf/KazumiTV) |
| 242 | VisInk | TV | sin dato | alto | 2026-12-18 | GitHub | 一款免费的安卓TV端的Emby客户端。如果用的还行，感谢点个小星星 🫡 | [skymei/VisInkAndroidTVRelease](https://github.com/skymei/VisInkAndroidTVRelease) |
| 243 | AfuseKt | Video Players & Editors | sin dato | alto | 2026-12-18 | GitHub | sin dato | [AttemptD/AfuseKt-release](https://github.com/AttemptD/AfuseKt-release) |
| 244 | Personal YouTube | Entertainment | Kotlin | alto | 2026-12-18 | GitHub | 🎬 Vixz YouTube Player — High-performance, ad-free YouTube client for Android built with Jetpack Compose & ExoPlayer. Features SponsorBlock, … | [Viguru24/YouTube](https://github.com/Viguru24/YouTube) |
| 245 | Takion | Comics | Dart | alto | 2026-12-18 | GitHub | Android app for Metron-powered comic pull-list and collection tracking. | [allanabiud/takion](https://github.com/allanabiud/takion) |
| 246 | WatchBox | Entertainment | Kotlin | alto | 2026-12-18 | GitHub | Watchbox, A native anime, movie and series client for Android phones, tablets and TV | [Nicartjay/Watchbox-Android](https://github.com/Nicartjay/Watchbox-Android) |
| 247 | FreeTube | Entertainment | Vue | alto | 2026-12-18 | GitHub | a soft fork of FreeTube which brings it to Android (formerly FreeTubeCordova) | [MarmadileManteater/FreeTubeAndroid](https://github.com/MarmadileManteater/FreeTubeAndroid) |
| 248 | Tsundoku | Comics | Kotlin | alto | 2026-12-18 | GitHub | Free and open source novel and manga reader for Android | [tsundoku-otaku/tsundoku](https://github.com/tsundoku-otaku/tsundoku) |
| 249 | Myne | Books & Reference | Kotlin | alto | 2026-12-18 | GitHub | An android app to download & read ebooks from Project Gutenberg, built with Jetpack Compose. | [Pool-Of-Tears/Myne](https://github.com/Pool-Of-Tears/Myne) |
| 250 | One Player | Video Players & Editors | Kotlin | alto | 2026-12-18 | GitHub | 增强的 Android 视频播放器 | [Kindness-Kismet/One-Player](https://github.com/Kindness-Kismet/One-Player) |
| 251 | Cinemax | Entertainment | Kotlin | alto | 2026-12-18 | GitHub | Cinemax is a Movies & TV Shows application for Android. | [AfigAliyev/Cinemax](https://github.com/AfigAliyev/Cinemax) |
| 252 | Universal Installer | TV | Kotlin | alto | 2026-12-17 | GitHub | A modern Android app for installing and managing APK packages with split APK support, silent install via Shizuku, and VirusTotal malware sca… | [pass-with-high-score/universal-installer](https://github.com/pass-with-high-score/universal-installer) |
| 253 | Olib | Books & Reference | Dart | alto | 2026-12-17 | GitHub | 🤖 An open-source ebook reader built entirely with AI assistance. Third-party client, frontend interface only. | [shiyi-0x7f/olib-mobile](https://github.com/shiyi-0x7f/olib-mobile) |
| 254 | Plavio | Entertainment | Kotlin | alto | 2026-12-17 | GitHub | Plavio — free, open-source Android streaming app with built-in player Discord: https://discord.gg/cwzHH3r9pa | [PlavioMedia/Plavio](https://github.com/PlavioMedia/Plavio) |
| 255 | OpenlibExtended | Books & Reference | Dart | alto | 2026-12-17 | GitHub | An Open source app to download and read books from shadow libraries (Anna’s Archive, libgen, zlib) | [warreth/OpenlibExtended](https://github.com/warreth/OpenlibExtended) |
| 256 | Plavio TV | TV | Kotlin | alto | 2026-12-17 | GitHub | Plavio — free, open-source Android streaming app with built-in player Discord: https://discord.gg/cwzHH3r9pa | [PlavioMedia/Plavio](https://github.com/PlavioMedia/Plavio) |
| 257 | Jellyfin | Entertainment | Kotlin | alto | 2026-12-17 | GitHub | Android Client for Jellyfin | [jellyfin/jellyfin-android](https://github.com/jellyfin/jellyfin-android) |
| 258 | BV | Entertainment | Kotlin | alto | 2026-12-17 | GitHub | 哔哩哔哩 的第三方 Android 应用。A third-party Android app for Bilibili. | [leonwu85/bv](https://github.com/leonwu85/bv) |
| 259 | AniSync | Entertainment | Kotlin | alto | 2026-12-17 | GitHub | A modern, native Android client for AniList built with Jetpack Compose, Material 3, and Clean Architecture. | [Marco-9456/AniSync](https://github.com/Marco-9456/AniSync) |
| 260 | Programma di installazione universale | TV | Kotlin | alto | 2026-12-17 | GitHub | A modern Android app for installing and managing APK packages with split APK support, silent install via Shizuku, and VirusTotal malware sca… | [pass-with-high-score/universal-installer](https://github.com/pass-with-high-score/universal-installer) |
| 261 | Wikisource Reader | Books & Reference | Kotlin | alto | 2026-12-17 | GitHub | Android app to read public domain and freely licensed works from the Wikisource project. | [cis-india/Wikisource-Reader](https://github.com/cis-india/Wikisource-Reader) |
| 262 | StreamHub | Video Players & Editors | Kotlin | alto | 2026-12-17 | GitHub | 🎬 Next-gen ultra-high-performance native Android media streaming ecosystem built with Kotlin 2.0, Jetpack Compose, and Media3 ExoPlayer. Fea… | [WorkerOfArea51/StreamHub](https://github.com/WorkerOfArea51/StreamHub) |
| 263 | EasyCopy | Comics | Dart | alto | 2026-12-17 | GitHub | 第三方的拷贝漫画客户端 | [huangusaki/EasyCopy](https://github.com/huangusaki/EasyCopy) |
| 264 | Jellyshelf | Entertainment | Kotlin | alto | 2026-12-17 | GitHub | Android companion for a self-hosted Jellyfin library of yt-dlp-archived YouTube videos — catalog, categories and watch-state sync | [volkovskiyda/Jellyshelf](https://github.com/volkovskiyda/Jellyshelf) |
| 265 | Shiru | Entertainment | JavaScript | alto | 2026-12-17 | GitHub | A personal anime library manager for watching and tracking your collection in real time. Lightweight, powerful, and paws-itively fast. No wa… | [RockinChaos/Shiru](https://github.com/RockinChaos/Shiru) |
| 266 | قرآني | Books & Reference | Dart | alto | 2026-12-17 | GitHub | Lightweight, offline Quran with advanced search | [DMouayad/my_quran](https://github.com/DMouayad/my_quran) |
| 267 | Otaku | Comics | Kotlin | alto | 2026-12-17 | GitHub | Otaku is a modern Android application tailored for anime and manga enthusiasts to effortlessly discover, share, and experience their favorit… | [ClandEstine47/otaku](https://github.com/ClandEstine47/otaku) |
| 268 | Kitsune | Comics | Kotlin | alto | 2026-12-17 | GitHub | Unofficial android app for Kitsu.app (Kitsu.io) | [Drumber/Kitsune](https://github.com/Drumber/Kitsune) |
| 269 | MyTVB | TV | Kotlin | alto | 2026-12-16 | GitHub | AI复刻BBLL播放器，加了一些自己的功能。将就用吧~ | [qianxuntudou-ops/MyTVB](https://github.com/qianxuntudou-ops/MyTVB) |
| 270 | Riwaq | Books & Reference | TypeScript | alto | 2026-12-16 | GitHub | sin dato | [TheMostafaOsamaDev/Riwaq-Reader](https://github.com/TheMostafaOsamaDev/Riwaq-Reader) |
| 271 | YummyDroid | TV | Kotlin | alto | 2026-12-16 | GitHub | Неофициальный клиент YummyAnime для Android, Android TV, планшетов и ТВ-приставок. | [saltek1995/YummyDroid](https://github.com/saltek1995/YummyDroid) |
| 272 | Mihon | Comics | sin dato | alto | 2026-12-16 | GitHub | sin dato | [mihonapp/mihon-preview](https://github.com/mihonapp/mihon-preview) |
| 273 | TVBox | TV | Kotlin | alto | 2026-12-16 | GitHub | 面向 Android 9+ 电视盒子与 Android TV 的影视播放应用，支持电视直播、电影点播、平台直播及遥控器操作。内置多条播放源 | [ZxxXinI/tvbox](https://github.com/ZxxXinI/tvbox) |
| 274 | 阅读 | Books & Reference | Kotlin | alto | 2026-12-16 | GitHub | 阅读NG — Next Generation Legado 基于阅读Sigma继续演进的独立阅读器分支 | [joestar817/legado_NG](https://github.com/joestar817/legado_NG) |
| 275 | 素扉 | Books & Reference | Kotlin | alto | 2026-12-16 | GitHub | 素扉 (SuFei) - 一款基于 Material 3 设计规范的极简中国传统诗集应用，专注于沉浸式诗词阅读体验。 | [wceng/SuFei](https://github.com/wceng/SuFei) |
| 276 | MyBili | TV | Kotlin | alto | 2026-12-16 | GitHub | AI复刻BBLL播放器，加了一些自己的功能。将就用吧~ | [qianxuntudou-ops/MyBili](https://github.com/qianxuntudou-ops/MyBili) |
| 277 | Animiru | Entertainment | Kotlin | alto | 2026-12-16 | GitHub | video player and library manager | [quickdesh/Animiru](https://github.com/quickdesh/Animiru) |
| 278 | E621 | Entertainment | Kotlin | alto | 2026-12-16 | GitHub | Android client for e621.net | [HeroBrine1st/E621](https://github.com/HeroBrine1st/E621) |
| 279 | LibreTube Debug | Entertainment | Kotlin | alto | 2026-12-16 | GitHub | An alternative frontend for YouTube, for Android. | [libre-tube/LibreTube](https://github.com/libre-tube/LibreTube) |
| 280 | DailyAL | Entertainment | Dart | alto | 2026-12-16 | GitHub | DailyAL - MyAnimeList Client | [JICA98/DailyAL](https://github.com/JICA98/DailyAL) |
| 281 | Linux Command Library | Books & Reference | Kotlin | alto | 2026-12-15 | GitHub | 2M+ app downloads, 500k+ monthly website visitors, Linux basics, tips and formatted man pages | [SimonSchubert/LinuxCommandLibrary](https://github.com/SimonSchubert/LinuxCommandLibrary) |
| 282 | Tunespark | Entertainment | Kotlin | alto | 2026-12-15 | GitHub | A modern, open-source Android music streaming player with an AI-powered radio experience. | [ItzHarshXD/Tunespark](https://github.com/ItzHarshXD/Tunespark) |
| 283 | BV | TV | Kotlin | alto | 2026-12-15 | GitHub | 哔哩哔哩 的第三方 Android TV 应用 BV 的个人修改版 | [Frost819/bv](https://github.com/Frost819/bv) |
| 284 | wax | Comics | Dart | alto | 2026-12-15 | GitHub | 绅士全平台漫画客户端。A comic browser，support Android / iOS / MacOS / Windows / Linux. | [ComicSparks/wax](https://github.com/ComicSparks/wax) |
| 285 | BVD | Video Players & Editors | Kotlin | alto | 2026-12-15 | GitHub | Android Bilibili视频下载器 | [KafuuNeko/BiliDownload](https://github.com/KafuuNeko/BiliDownload) |
| 286 | Nekome | Entertainment | Kotlin | alto | 2026-12-15 | GitHub | Nekome is an Android application to manage tracked Anime and Manga lists. | [Chesire/Nekome](https://github.com/Chesire/Nekome) |
| 287 | 豆逗 | TV | sin dato | alto | 2026-12-14 | GitHub | 豆逗 Android TV APK 下载、版本说明和应用更新清单（不含源码） | [aston314/doudou-tv-releases](https://github.com/aston314/doudou-tv-releases) |
| 288 | NoveLA | Books & Reference | Kotlin | alto | 2026-12-14 | GitHub | Free Android reader for web novels, light novels, ranobe, webtoons & EPUB, FB2. 25+ sources, built-in Google/Gemini translator, TTS, offline… | [HnDK0/NoveLA](https://github.com/HnDK0/NoveLA) |
| 289 | Ghosten Player | Video Players & Editors | Dart | alto | 2026-12-14 | GitHub | 一个视频播放器，支持网盘直连、元数据刮削、IPTV、文件管理等 / A video player that supports direct connection to network disk, metadata scraping, IPTV, file management, … | [GhostenEditor/Ghosten-Player](https://github.com/GhostenEditor/Ghosten-Player) |
| 290 | FluxTube | Entertainment | Dart | alto | 2026-12-14 | GitHub | A powerful and ad-free YouTube client built using Flutter. Watch YouTube videos without ads, subscribe to channels, retrieve video dislikes,… | [mu-fazil-vk/FluxTube](https://github.com/mu-fazil-vk/FluxTube) |
| 291 | Aniraku | Comics | TypeScript | alto | 2026-12-14 | GitHub | Native Android anime discovery, playback, and library. Visit the app-inspired download site. | [Aniraku/Aniraku-App](https://github.com/Aniraku/Aniraku-App) |
| 292 | LitPlayer | Video Players & Editors | sin dato | alto | 2026-12-14 | GitHub | sin dato | [daluobo/LitPlayer-release](https://github.com/daluobo/LitPlayer-release) |
| 293 | Bismuth | Entertainment | TypeScript | alto | 2026-12-14 | GitHub | 基于苹果CMS 的影视播放器 | [Eq52/Bismuth-Player](https://github.com/Eq52/Bismuth-Player) |
| 294 | GodSVG | Video Players & Editors | GDScript | alto | 2026-12-14 | GitHub | A vector graphics application for structured SVG editing, available on all major desktop platforms and on web. Currently in late alpha. | [MewPurPur/GodSVG](https://github.com/MewPurPur/GodSVG) |
| 295 | AerioTV | TV | Kotlin | alto | 2026-12-13 | GitHub | AerioTV — IPTV streaming app for Android and Android TV with support for Dispatcharr's API, Xtream Codes, and M3U + EPG | [jonzey231/AerioTV-Android](https://github.com/jonzey231/AerioTV-Android) |
| 296 | PageDrop | Books & Reference | Kotlin | alto | 2026-12-13 | GitHub | The store closed. The Kindle didn't. Find books on your phone and send them over Wi-Fi to old, jailbroken Kindles running KOReader. | [spandan-kumar/PageDrop](https://github.com/spandan-kumar/PageDrop) |
| 297 | FoxyBook | Books & Reference | Kotlin | alto | 2026-12-13 | GitHub | sin dato | [maximbogatchenko/FoxyBook](https://github.com/maximbogatchenko/FoxyBook) |
| 298 | 云视TV | TV | sin dato | alto | 2026-12-13 | GitHub | 云视TV APK 发布仓库（仅存放版本信息和安装包） | [linpeiming666-hash/tv-release](https://github.com/linpeiming666-hash/tv-release) |
| 299 | AIBOX | Comics | JavaScript | alto | 2026-12-13 | GitHub | AIBOX · 影视、小说、漫画与音乐聚合客户端 \| Android / Windows / Linux / iOS \| 自定义内容源、播放阅读、离线下载与插件扩展 | [yunwuee/AIBOX-public](https://github.com/yunwuee/AIBOX-public) |
| 300 | NeoDB You | Entertainment | Kotlin | alto | 2026-12-13 | GitHub | A native Android app for NeoDB, crafted with Jetpack Compose and Material 3/You. | [heddxh/NeoDB-You](https://github.com/heddxh/NeoDB-You) |
| 301 | LightNovelReader | Books & Reference | Kotlin | alto | 2026-12-13 | GitHub | 一款基于Compose的多数据源轻小说阅读器。支持epub导出，自定义背景样式，本地书架和更新提醒等功能。 | [dmzz-yyhyy/LightNovelReader](https://github.com/dmzz-yyhyy/LightNovelReader) |
| 302 | Pix-EzViewer | Entertainment | Kotlin | alto | 2026-12-13 | GitHub | 一个支持免代理直连+多种额外特性功能优化的第三方 Pixiv android 客户端 \| A third-party Pixiv Android client with modern design and many other enhancements | [ultranity/Pix-EzViewer](https://github.com/ultranity/Pix-EzViewer) |
| 303 | Animity | Comics | Kotlin | alto | 2026-12-13 | GitHub | 🎦 Use the Android app to watch anime on your phone without ads and with the best streaming quality available. | [kl3jvi/animity](https://github.com/kl3jvi/animity) |
| 304 | Baka | Entertainment | Dart | alto | 2026-12-12 | GitHub | 一个支持超分辨率的在线动漫弹幕APP。多平台，多番剧源，多弹幕，高清无广告。追番看番必备软件。 | [AniBakaBaka/AniBaka](https://github.com/AniBakaBaka/AniBaka) |
| 305 | One Player | Video Players & Editors | Kotlin | alto | 2026-12-12 | GitHub | One Player is an offline‑first, all‑in‑one, all‑format native Android Media player designed to be your universal hub for music and video. Bu… | [googol-apps/OnePlayer](https://github.com/googol-apps/OnePlayer) |
| 306 | Tonkatsu Box | Entertainment | Dart | alto | 2026-12-12 | GitHub | Free open-source app to organize collections of retro games, movies, TV shows & anime. Track progress, rate favorites, create visual boards,… | [hacan359/tonkatsu_box](https://github.com/hacan359/tonkatsu_box) |
| 307 | BLive | TV | Kotlin | alto | 2026-12-12 | GitHub | BLive - 一个开源、无广告的 Bilibili (B站) 直播第三方客户端，专为 Android TV 和电视盒子设计。支持 4K 画质、实时弹幕、扫码登录与遥控器操作。基于 Kotlin + Leanback 开发。 | [Kola96/BLive](https://github.com/Kola96/BLive) |
| 308 | StashAppAndroidTV | Entertainment | Kotlin | alto | 2026-12-12 | GitHub | Android/Fire TV App for Stash | [damontecres/StashAppAndroidTV](https://github.com/damontecres/StashAppAndroidTV) |
| 309 | xkcdViewer | Books & Reference | Kotlin | alto | 2026-12-12 | GitHub | A beautiful xkcd viewer app written with Flutter | [wakahuula/xkcdViewer](https://github.com/wakahuula/xkcdViewer) |
| 310 | B视机 | TV | Kotlin | alto | 2026-12-11 | GitHub | B视机 — 第三方 Bilibili Android TV / 车机 客户端 \| 非官方 \| Kotlin + Koin \| 双播放内核 · 弹幕评论 · 空降助手 \| 无广告 | [qaqmin/btelly](https://github.com/qaqmin/btelly) |
| 311 | Nest Music | Entertainment | Kotlin | alto | 2026-12-11 | GitHub | a sleek little music player for android, made for your playlists and that one song you play 40 times a day :3 | [Davidix07TV/Nest-Music](https://github.com/Davidix07TV/Nest-Music) |
| 312 | TVRelay | TV | Java | alto | 2026-12-11 | GitHub | Identifies the movie's title via TheTVDB or TMDB, and opens it in the user's chosen player instead — Nuvio, Stremio, Jellyfin, or Wuplay | [hmartinez94/TVRelay](https://github.com/hmartinez94/TVRelay) |
| 313 | Ishi Reader | Books & Reference | Kotlin | alto | 2026-12-11 | GitHub | Companion to the Ishi-Read Repo. This is meant to be the mobile solution for the self-hosted library served by Ishi-Reader: https://github.c… | [Derpytaco64/Ishi-Reader-Android](https://github.com/Derpytaco64/Ishi-Reader-Android) |
| 314 | azyx | Comics | Dart | alto | 2026-12-11 | GitHub | An Anilist client | [reyyuuki/Azyx](https://github.com/reyyuuki/Azyx) |
| 315 | ShikiRip | Comics | Kotlin | alto | 2026-12-10 | GitHub | Неофициальное мобильное приложение Shikimori | [pewaru-333/ShikiApp](https://github.com/pewaru-333/ShikiApp) |
| 316 | Orion Viewer | Books & Reference | Kotlin | alto | 2026-12-10 | GitHub | Orion Viewer is pdf, djvu, xps, cbz and tiff file viewer for Android devices based on mupdf and DjVuLibre libraries | [max-kammerer/orion-viewer](https://github.com/max-kammerer/orion-viewer) |
| 317 | 海因影视 | Entertainment | Dart | alto | 2026-12-10 | GitHub | 海因影视，用于lunatv（moontv）的Android TV客户端，以及手机、Windows等多平台客户端，本地缓存比网页版更流畅的访问速度 | [hein1225/HeinPlay](https://github.com/hein1225/HeinPlay) |
| 318 | DarkShiki | Comics | Kotlin | alto | 2026-12-10 | GitHub | Неофициальное мобильное приложение Shikimori | [pewaru-333/ShikiApp](https://github.com/pewaru-333/ShikiApp) |
| 319 | Tele | TV | Java | alto | 2026-12-10 | GitHub | Telegram client for Android TV | [saieshshirodkar/Tele](https://github.com/saieshshirodkar/Tele) |
| 320 | WikiReader | Books & Reference | Kotlin | alto | 2026-12-10 | GitHub | Android app for reading Wikipedia pages distraction-free | [nsh07/WikiReader](https://github.com/nsh07/WikiReader) |
| 321 | JTV-GO Server | Entertainment | Kotlin | alto | 2026-12-09 | GitHub | Stream JioTV Go without extra dependencies using dedicated app (Android 5+)📲✨ | [JioTV-Go/jiotv_go_app](https://github.com/JioTV-Go/jiotv_go_app) |
| 322 | BT | TV | sin dato | alto | 2026-12-09 | GitHub | sin dato | [chinasoul/BT](https://github.com/chinasoul/BT) |
| 323 | StreamBooru | Entertainment | JavaScript | alto | 2026-12-09 | GitHub | StreamBooru is a desktop/Android viewer for multiple booru engines (Danbooru, Moebooru/Yande.re/Konachan, Gelbooru family, e621/e926, Derpib… | [Amateur-God/StreamBooru](https://github.com/Amateur-God/StreamBooru) |
| 324 | Youplex | Entertainment | JavaScript | alto | 2026-12-09 | GitHub | Youplex movie streaming app for android,ios and android tv | [steveyout/youplex-apk](https://github.com/steveyout/youplex-apk) |
| 325 | Mirarr | Entertainment | Dart | alto | 2026-12-09 | GitHub | Mirarr, FOSS Movie App | [mirarr-app/mirarr](https://github.com/mirarr-app/mirarr) |
| 326 | Komelia | Comics | Kotlin | alto | 2026-12-09 | GitHub | Komga media client | [Snd-R/Komelia](https://github.com/Snd-R/Komelia) |
| 327 | Booru | Entertainment | Kotlin | alto | 2026-12-08 | GitHub | Booru is your all-in-one app for viewing content from the most popular booru sites! | [weekanya/Booru](https://github.com/weekanya/Booru) |
| 328 | 小老虎爱看剧 | TV | Kotlin | alto | 2026-12-08 | GitHub | 小老虎爱看剧：多来源影视搜索与播放工具。 | [qvshuo/TigerTV](https://github.com/qvshuo/TigerTV) |
| 329 | Yomiru | Books & Reference | Dart | alto | 2026-12-08 | GitHub | 使用 Flutter 开发的轻之国度第三方客户端 | [hesitation-snow/Yomiru](https://github.com/hesitation-snow/Yomiru) |
| 330 | BILI | TV | sin dato | alto | 2026-12-08 | GitHub | BiliBili非官方安卓TV客户端(Unofficial Bilibili Android TV Client) BILI Android TV public APK releases only; source code is maintained privately. | [Yaronluo/BILI-For-Android-TV](https://github.com/Yaronluo/BILI-For-Android-TV) |
| 331 | Boorusama | Comics | Dart | alto | 2026-12-08 | GitHub | A mobile client for booru sites built with Flutter | [khoadng/Boorusama](https://github.com/khoadng/Boorusama) |
| 332 | DuoX | TV | Java | alto | 2026-12-07 | GitHub | Free Twitch and Kick client for Fire TV and Android TV: 4-channel multiview, voice-synced VODs, voice search, QR chat. | [Errorx0x/DuoX-TV](https://github.com/Errorx0x/DuoX-TV) |
| 333 | Bubble2 | Books & Reference | Java | alto | 2026-12-07 | GitHub | Android Comic Book Reader, Image Archive Viewer. Simple yet comfy. Open PDF, CBR, RAR, CBZ, ZIP, CB7, 7Z, CBT, TAR files or FOLDERs. Display… | [edeso/bubble2](https://github.com/edeso/bubble2) |
| 334 | Filmax | TV | sin dato | alto | 2026-12-07 | GitHub | Filmax — неофициальный клиент kino.pub для Android TV и телефона. Здесь только готовые APK. | [malyi-m-dev/filmax](https://github.com/malyi-m-dev/filmax) |
| 335 | notPipe | Entertainment | Java | alto | 2026-12-07 | GitHub | A working YouTube client for Android 1.5+ utilizing multiple APIs and instances. Made with ❤ and longevity in mind. | [gohoski/notPipe](https://github.com/gohoski/notPipe) |
| 336 | Susan | Entertainment | sin dato | alto | 2026-12-07 | GitHub | VIP视频解析 Android App | [Jiangmenghao/susan](https://github.com/Jiangmenghao/susan) |
| 337 | BBTTVV | TV | Kotlin | alto | 2026-12-07 | GitHub | BiliPai的电视客户端---哔哩哔哩bilibil电视客户端TV | [609293964/BBTTVV](https://github.com/609293964/BBTTVV) |
| 338 | Litube | Entertainment | Kotlin | alto | 2026-12-06 | GitHub | An unofficial, open-source YouTube client for Android. | [HydeYYHH/litube](https://github.com/HydeYYHH/litube) |
| 339 | Han1me+ | Entertainment | Dart | alto | 2026-12-06 | GitHub | ​一款基于 Flutter & Dart 构建的跨平台 Hanime1 第三方客户端，支持 Android、iOS、macOS 、Windows 及 Linux。 | [1wc10086/Han1mePlus](https://github.com/1wc10086/Han1mePlus) |
| 340 | VNDB | Entertainment | Kotlin | alto | 2026-12-06 | GitHub | Unofficial VNDB Android client with Miuix UI | [Kifranei/VNDBforAndroid](https://github.com/Kifranei/VNDBforAndroid) |
| 341 | Watch with FritzBox | TV | Java | alto | 2026-12-06 | GitHub | Android TV application for watching OTA TV via your FritzBox | [Philipp0002/Watch-with-FritzBox](https://github.com/Philipp0002/Watch-with-FritzBox) |
| 342 | Interlude | TV | Kotlin | alto | 2026-12-05 | GitHub | A minimal Android TV launcher. | [qvshuo/Interlude](https://github.com/qvshuo/Interlude) |
| 343 | YtBili | Entertainment | Kotlin | alto | 2026-12-05 | GitHub | 哔哩视界 —— 仿 YouTube 界面的哔哩哔哩第三方 Android 客户端（Jetpack Compose） | [ke25019/YtBili](https://github.com/ke25019/YtBili) |
| 344 | NullSeek | TV | Kotlin | alto | 2026-12-05 | GitHub | Android app to interact with Torbox | [LivingWithHippos/nullseek](https://github.com/LivingWithHippos/nullseek) |
| 345 | Yokan | Entertainment | Kotlin | alto | 2026-12-05 | GitHub | Cliente y reproductor nativo de anime para Android con streaming directo 1080p, selector SUB/LAT en vivo y BitTorrent P2P | [prabarxx/Yokan](https://github.com/prabarxx/Yokan) |
| 346 | Grabber | Entertainment | C++ | alto | 2026-12-05 | GitHub | Very customizable imageboard/booru downloader with powerful filenaming features. | [Bionus/imgbrd-grabber](https://github.com/Bionus/imgbrd-grabber) |
| 347 | ShellTV | TV | sin dato | alto | 2026-12-05 | GitHub | TvBox的改版，更适合大屏观看的通用播放器 | [MyShellTV/ShellTV](https://github.com/MyShellTV/ShellTV) |
| 348 | Sound TV | Video Players & Editors | sin dato | alto | 2026-12-05 | GitHub | An alternative app to watch the Twitch streaming service for Android TV devices | [S0und/S0undTV](https://github.com/S0und/S0undTV) |
| 349 | Tiwee | Entertainment | Dart | alto | 2026-12-05 | GitHub | IPTV player | [neffex97/Tiwee](https://github.com/neffex97/Tiwee) |
| 350 | QuranyApp | Books & Reference | Kotlin | alto | 2026-12-05 | GitHub | Open Source HolyQuran app that provide Read, Listen, Tafseer, Test all of them and app is very small size. | [MahmoudMabrok/QuranyApp](https://github.com/MahmoudMabrok/QuranyApp) |
| 351 | CineDheu | Entertainment | JavaScript | alto | 2026-12-04 | GitHub | CineDheu — A fast, privacy-first Android OTT streaming & offline download app for movies, series, and anime with Media3 ExoPlayer, Picture-i… | [code9xrs-hub/CineDheu](https://github.com/code9xrs-hub/CineDheu) |
| 352 | Lactea | TV | Kotlin | alto | 2026-12-04 | GitHub | MilkDrop-style music visualizer for Android TV, powered by projectM | [Karlos-fr/lactea](https://github.com/Karlos-fr/lactea) |
| 353 | Reikai | Comics | Kotlin | alto | 2026-12-04 | GitHub | One library for manga and light novels. A free and open source reader for Android, built on Mihon, with multi-source grouping and merge. | [unseensnick/Reikai](https://github.com/unseensnick/Reikai) |
| 354 | HIDEOUT | Entertainment | Kotlin | alto | 2026-12-04 | GitHub | 안드로이드 전용 e621 Client | [Canned-F0xy/HIDEOUT-e621_Android_Client](https://github.com/Canned-F0xy/HIDEOUT-e621_Android_Client) |
| 355 | Rupoop | Entertainment | Kotlin | alto | 2026-12-04 | GitHub | Приложение для просмотра Rutube, вконтакте, одноаклассники, lordfilm без рекламы | [santiago43rus/Rupoop](https://github.com/santiago43rus/Rupoop) |
| 356 | Smart Player | Video Players & Editors | Kotlin | alto | 2026-12-04 | GitHub | Видеоплеер для Android TV: торренты через TorrServer, связка с Lampa, Auto Frame Rate | [PoInT8137/smart-player](https://github.com/PoInT8137/smart-player) |
| 357 | TvNinja | Entertainment | Dart | alto | 2026-12-04 | GitHub | IPTV and M3U8 player for Android and the web: Xtream Codes, IPTV.org playlists, picture-in-picture and a persistent mini-player. Flutter, FO… | [Giuig/tvninja](https://github.com/Giuig/tvninja) |
| 358 | IwaraFlow | Entertainment | Kotlin | alto | 2026-12-04 | GitHub | sin dato | [Ling-LA/IwaraFlow](https://github.com/Ling-LA/IwaraFlow) |
| 359 | TikTok AntiBurn | Entertainment | Java | alto | 2026-12-04 | GitHub | Remove interface elements from the application using a module or overlapping elements to prevent screen burnout. | [0mnr0/TikTokAntiBurn](https://github.com/0mnr0/TikTokAntiBurn) |
| 360 | Nekomo | Entertainment | sin dato | alto | 2026-12-04 | GitHub | The official Nekomo Android and Android TV anime & manga client. Discover, track, watch, and read using your own external sources and extens… | [Nekomo-App/Nekomo](https://github.com/Nekomo-App/Nekomo) |
| 361 | 哔咔 | Comics | Kotlin | alto | 2026-12-03 | GitHub | 第三方哔咔漫画 | [shizq123/BIKA](https://github.com/shizq123/BIKA) |
| 362 | TVS | Entertainment | Python | alto | 2026-12-02 | GitHub | TVBox 类空壳聚合播放器 \| Flutter 跨平台：Android TV / 电视盒子 / iOS / iPadOS / macOS \| 支持羊壳(PeekPro)订阅、M3U/TXT/JSON 直播源、遥控器 D-pad 适配 \| 提供 APK / IPA / DM… | [yuluoos/TVBox-tvs](https://github.com/yuluoos/TVBox-tvs) |
| 363 | 纯粹直播 | Entertainment | Dart | alto | 2026-12-02 | GitHub | 已搬到 wzgrx/PureLive，本仓库不再更新 · Moved to https://github.com/wzgrx/PureLive | [wzgrx/pure_live](https://github.com/wzgrx/pure_live) |
| 364 | MovieRoom | Video Players & Editors | Kotlin | alto | 2026-12-02 | GitHub | Create your imagination | [kasimuissa01-ai/LINKA-MOVIE](https://github.com/kasimuissa01-ai/LINKA-MOVIE) |
| 365 | TinyPPI | Video Players & Editors | Kotlin | alto | 2026-12-02 | GitHub | An Android app for TinyPPI: the playback information the add-on draws over a running video on the television, on the phone instead. | [CE-Repo/tinyppi-mobile](https://github.com/CE-Repo/tinyppi-mobile) |
| 366 | Novel DR | Books & Reference | TypeScript | alto | 2026-12-02 | GitHub | NovelDR is a free, open-source Android application that lets you download webnovels from multiple sources and read them offline. Built for r… | [Moggle-Khraum/NovelDR](https://github.com/Moggle-Khraum/NovelDR) |
| 367 | Prism | Video Players & Editors | Kotlin | alto | 2026-12-01 | GitHub | Modern Liquid Glass video player for Android powered by libVLC. Supports almost all video/audio formats, network streams, gestures, and exte… | [RonovaMain/Prism](https://github.com/RonovaMain/Prism) |
| 368 | Xtra | Entertainment | Kotlin | alto | 2026-12-01 | GitHub | Third-party Twitch client for Android | [crackededed/Xtra](https://github.com/crackededed/Xtra) |
| 369 | Tankobun | Comics | Kotlin | alto | 2026-12-01 | GitHub | Unofficial AniList-first manga library shell and tracking client for Android | [JohanKRS/Tankobun](https://github.com/JohanKRS/Tankobun) |
| 370 | Mohyeong | Entertainment | Kotlin | alto | 2026-12-01 | GitHub | Enhanced Android manga reader forked from Mihon, with linked sources and cloud sync. Built with Claude AI. | [sjoygsh/Mohyeong](https://github.com/sjoygsh/Mohyeong) |
| 371 | Manga Slayer | Comics | HTML | alto | 2026-12-01 | GitHub | A replica of MangaSlayer, an Arabic manga reading application. | [abdlhay/Manga_slayer](https://github.com/abdlhay/Manga_slayer) |
| 372 | LiveTL | Entertainment | Kotlin | alto | 2026-12-01 | GitHub | LiveTL Android app. | [LiveTL/android](https://github.com/LiveTL/android) |
| 373 | Arc Launcher | TV | Dart | alto | 2026-11-30 | GitHub | A minimal, open-source Android TV launcher featuring WiFi data usage widget, an inbuilt OLED friendly screensaver, and improved UX. A custom… | [meddouribadis/arclauncher](https://github.com/meddouribadis/arclauncher) |
| 374 | Cmby | Entertainment | sin dato | alto | 2026-11-30 | GitHub | Emby 第三方多平台客户端 | [CeRu-007/Cmby](https://github.com/CeRu-007/Cmby) |
| 375 | Nyora | Comics | Kotlin | alto | 2026-11-30 | GitHub | Nyora for Android — free, ad-free, open-source manga/manhwa/manhua reader with AI page translation, offline downloads and cloud sync. | [Nyora-Manga/nyora-android](https://github.com/Nyora-Manga/nyora-android) |
| 376 | Lector | Books & Reference | Kotlin | alto | 2026-11-30 | GitHub | sin dato | [QuantEmber/lector](https://github.com/QuantEmber/lector) |
| 377 | Streamflix | Entertainment | sin dato | alto | 2026-11-29 | tienda | sin dato | [enlace](https://git.gay/streamflix-reborn2/streamflix/) |
| 378 | SmartTube VOX | Entertainment | Java | alto | 2026-11-29 | GitHub | SmartTube fork with Yandex VOT integration, TV-friendly OAuth and additional playback improvements | [Kiryuhak/SmartTube-Vox](https://github.com/Kiryuhak/SmartTube-Vox) |
| 379 | LF.Tv | TV | Kotlin | alto | 2026-11-29 | tienda | LostFilm Android TV app | [kraaton11/new_lostfilmatv](https://github.com/kraaton11/new_lostfilmatv) |
| 380 | OpenStream | Entertainment | Kotlin | alto | 2026-11-29 | GitHub | Movies, series and anime in one native Android app. TMDB metadata, extension-based sources, quality switching, subtitles, dubs, downloads an… | [Ivorisnoob/OpenStream](https://github.com/Ivorisnoob/OpenStream) |
| 381 | CA'NIM | Comics | Kotlin | alto | 2026-11-29 | GitHub | Unofficial Lightweight Android Anime and Manga Tracker using AniList API and MAL Account Sync | [Kh1zZ/CA-NIM](https://github.com/Kh1zZ/CA-NIM) |
| 382 | e621 | Entertainment | Kotlin | alto | 2026-11-29 | GitHub | Unofficial Android client for e621 and e6AI, built with Kotlin and Jetpack Compose. | [ProcioneDeConti/MonosodiumPDC](https://github.com/ProcioneDeConti/MonosodiumPDC) |
| 383 | Quran Majeed | Books & Reference | Kotlin | alto | 2026-11-29 | GitHub | Sadaqah Jariah Quran app, open-source and free for everyone. | [muhammadhaseebiqbal-dev/QuranMajeed](https://github.com/muhammadhaseebiqbal-dev/QuranMajeed) |
| 384 | Twire | Entertainment | Kotlin | alto | 2026-11-29 | GitHub | Twire is an alternative and open source Twitch client for Android | [twireapp/Twire](https://github.com/twireapp/Twire) |
| 385 | ShikiWatch | Entertainment | Dart | alto | 2026-11-29 | GitHub | Unofficial mobile and desktop application for Shikimori | [wheremyfiji/ShikiWatch](https://github.com/wheremyfiji/ShikiWatch) |
| 386 | FlixQuest | Entertainment | sin dato | alto | 2026-11-29 | GitHub | Open-source Android app made with Flutter with functionality of watching movies and tv series for free. | [BeamlakAschalew/flixquest](https://github.com/BeamlakAschalew/flixquest) |
| 387 | MDBTV | TV | sin dato | alto | 2026-11-28 | tienda | sin dato | [JacobPau1/mdb (Не исходный код, просто место где скачивать апк)](https://github.com/JacobPau1/mdb (Не исходный код, просто место где скачивать апк)) |
| 388 | Open Shelf | TV | Kotlin | alto | 2026-11-28 | tienda | An app store for Android TV that installs open-source TV apps from GitHub releases | [wingedpanther/openshelf](https://github.com/wingedpanther/openshelf) |
| 389 | Wammy | Comics | Kotlin | alto | 2026-11-28 | GitHub | Free open source manga and novel reader for android | [Wammy-app/Wammy](https://github.com/Wammy-app/Wammy) |
| 390 | Wakaranai | Entertainment | Dart | alto | 2026-11-28 | GitHub | Android app for manga, anime, novels and audiobooks with script-based extensions. Komga, Kavita, Jellyfin and OPDS support. | [Sayuri128/wakaranai](https://github.com/Sayuri128/wakaranai) |
| 391 | Catgirl Downloader Go | Entertainment | Kotlin | alto | 2026-11-27 | GitHub | An Android port of Nyarch Linux's Catgirl Downloader, with some personal enhancements. | [diverselightchara/CatgirlDownloaderGo](https://github.com/diverselightchara/CatgirlDownloaderGo) |
| 392 | M-Bookstore | Books & Reference | JavaScript | alto | 2026-11-27 | GitHub | sin dato | [mjnr0477/Book-read-repo](https://github.com/mjnr0477/Book-read-repo) |
| 393 | AstroFrame | TV | Kotlin | alto | 2026-11-27 | GitHub | 🌌 4K NASA Cosmos & The Met Museum wallpaper updater & native screensaver for Android TV & Projectivy Launcher | [mandy321/AstroFrame](https://github.com/mandy321/AstroFrame) |
| 394 | XingBili | TV | Kotlin | alto | 2026-11-27 | GitHub | 一个自研运行在 Android TV / 电视盒子上的哔哩哔哩第三方客户端，针对遥控器 D-Pad 操作优化。支持扫码登录、沉浸式短视频刷流、完整弹幕、长按一键三连、多种主题预设 | [aj760/XingBili](https://github.com/aj760/XingBili) |
| 395 | Seenema：观影记录 | Entertainment | Kotlin | alto | 2026-11-27 | GitHub | 🎬 Track the films and series you have watched, rate them, and keep a list of what to watch next. | [Sitavi/Seenema-movie-tracker](https://github.com/Sitavi/Seenema-movie-tracker) |
| 396 | TelePlay | TV | Kotlin | alto | 2026-11-27 | GitHub | A self-hosted media streaming solution that lets you store, organize, and stream your video files from Telegram Servers. Access your media l… | [subinps/TelePlay](https://github.com/subinps/TelePlay) |
| 397 | Birdfeet | Entertainment | HTML | alto | 2026-11-26 | GitHub | A calm social media app | [timothyg830/Birdfeet](https://github.com/timothyg830/Birdfeet) |
| 398 | Otraku | Entertainment | Dart | alto | 2026-11-26 | GitHub | An unofficial AniList client for Android and iOS | [lotusprey/otraku](https://github.com/lotusprey/otraku) |
| 399 | InkNest | Comics | JavaScript | alto | 2026-11-26 | GitHub | "InkNest" offers free access to a vast collection of comics and anime on your mobile device. Enjoy content from top studios and publishers, … | [p2devs/InkNest](https://github.com/p2devs/InkNest) |
| 400 | Prisma | Entertainment | Dart | alto | 2026-11-25 | GitHub | Cross-platform client for booru imageboards, manga, and creator archives (Android, Linux, Windows, macOS). | [RarDog/Prisma](https://github.com/RarDog/Prisma) |
| 401 | Sofadrop | TV | Kotlin | alto | 2026-11-25 | tienda | Movie & TV backdrops for Projectivy Launcher, generated on your Android TV from TMDB, Trakt, Simkl and MDBList lists | [rfmarcos/sofadrop](https://github.com/rfmarcos/sofadrop) |
| 402 | Embeddy | Video Players & Editors | Kotlin | alto | 2026-11-25 | GitHub | Quick video editor and embed-media toolkit for Android and the web: trim, join, speed, crop and convert to MP4/WebP/GIF under chat size limi… | [tribixbite/Embeddy](https://github.com/tribixbite/Embeddy) |
| 403 | LostFilm | Entertainment | Kotlin | alto | 2026-11-25 | GitHub | sin dato | [toxeh/LostFilm](https://github.com/toxeh/LostFilm) |
| 404 | SkyTube Legacy Extra | Entertainment | Java | alto | 2026-11-25 | GitHub | Copylefted libre / open source YouTube player for old Android | [SkyTubeTeam/SkyTubeLegacy](https://github.com/SkyTubeTeam/SkyTubeLegacy) |
| 405 | SkyTube Legacy | Entertainment | Java | alto | 2026-11-25 | GitHub | Copylefted libre / open source YouTube player for old Android | [SkyTubeTeam/SkyTubeLegacy](https://github.com/SkyTubeTeam/SkyTubeLegacy) |
| 406 | Pulse Player | Video Players & Editors | sin dato | alto | 2026-11-24 | GitHub | Pulse Player is a native Android player for M3U8 HLS streams and MP4 files — local or over the network — with a built-in downloader, custom … | [pulseplayer/pulse-player](https://github.com/pulseplayer/pulse-player) |
| 407 | NutFlix | Entertainment | sin dato | alto | 2026-11-24 | tienda | sin dato | [enlace](https://github.com) |
| 408 | M3U Player | TV | Java | alto | 2026-11-24 | GitHub | Enthalten: USB-Dateiauswahl über Android Storage Access Framework Unterstützung für .m3u und .m3u8 M3U-Parsing mit Sendernamen und Gruppen D… | [b3taisadonna/m3u-player](https://github.com/b3taisadonna/m3u-player) |
| 409 | AdiXtream | Entertainment | Kotlin | alto | 2026-11-24 | GitHub | Android app for streaming and downloading media. | [michat88/AdiXtream](https://github.com/michat88/AdiXtream) |
| 410 | Quotes | Books & Reference | Java | alto | 2026-11-24 | GitHub | Quotes Status Creator lets you share quotations as status images on social media | [VishnuSanal/Quotes](https://github.com/VishnuSanal/Quotes) |
| 411 | Ichaival | Entertainment | Kotlin | alto | 2026-11-24 | GitHub | Android client for the LANraragi manga/doujinshi web manager. | [Utazukin/Ichaival](https://github.com/Utazukin/Ichaival) |
| 412 | Rezka | TV | TypeScript | alto | 2026-11-23 | GitHub | HDRezka app for Android, Android TV and Google TV: watch films and series from HDRezka in a Netflix-style experience, with watch history and… | [lastrowcritic/rezka-android](https://github.com/lastrowcritic/rezka-android) |
| 413 | Sofa | TV | Kotlin | alto | 2026-11-23 | tienda | Sofa is a Free and Open Source private web browser for Android TV and Google TV, built to be used with a remote. No ads, no accounts, no tra… | [sonalder-darlene/sofa-tv-browser](https://github.com/sonalder-darlene/sofa-tv-browser) |
| 414 | Flow Reader | Books & Reference | Kotlin | alto | 2026-11-23 | GitHub | Personal Android eReader — EPUB/TXT, Flow scroll, TTS, library and Que. | [Oxika95/FlowReader](https://github.com/Oxika95/FlowReader) |
| 415 | Senkuro Unofficial | Comics | Kotlin | alto | 2026-11-22 | tienda | 1141 Unofficial App | [kuchkaapp/1141](https://github.com/kuchkaapp/1141) |
| 416 | MihonSY | Comics | Kotlin | alto | 2026-11-22 | GitHub | MihonSY — A Mihon Fork focused on image enhancement, an enhanced webtoon experience and multi-device sync | [ruzhe85/MihonSY](https://github.com/ruzhe85/MihonSY) |
| 417 | AfterSleep | Video Players & Editors | Kotlin | alto | 2026-11-22 | GitHub | Delayed media playback app for Android that pauses playback now and resumes it later after a configurable sleep delay. | [nihaltp/AfterSleep](https://github.com/nihaltp/AfterSleep) |
| 418 | OrionTV | TV | TypeScript | alto | 2026-11-22 | GitHub | 一个基于 React Native TVOS 和 Expo 构建的播放器，旨在提供流畅的视频观看体验。 | [yaniswang/OrionTV](https://github.com/yaniswang/OrionTV) |
| 419 | mpvKt | Video Players & Editors | Kotlin | alto | 2026-11-22 | GitHub | A media player for android, based on mpv-android and built with Jetpack Compose. | [abdallahmehiz/mpvKt](https://github.com/abdallahmehiz/mpvKt) |
| 420 | Tachidesk Sorayomi | Entertainment | Dart | alto | 2026-11-22 | GitHub | A free and open source manga reader app to read manga from a Tachidesk-Server instance. | [Suwayomi/Tachidesk-Sorayomi](https://github.com/Suwayomi/Tachidesk-Sorayomi) ⚠archivado |
| 421 | FilmCraft | Video Players & Editors | Rust | alto | 2026-11-21 | GitHub | ArtCraft Craft apps on Android: Rust/egui ports (FilmCraft, LightCraft, PhotoCraft, EffectCraft, PrintCraft, GridCraft) with source patches,… | [tzhazuma/artcraft-android](https://github.com/tzhazuma/artcraft-android) |
| 422 | EffectCraft | Video Players & Editors | Rust | alto | 2026-11-21 | GitHub | ArtCraft Craft apps on Android: Rust/egui ports (FilmCraft, LightCraft, PhotoCraft, EffectCraft, PrintCraft, GridCraft) with source patches,… | [tzhazuma/artcraft-android](https://github.com/tzhazuma/artcraft-android) |
| 423 | Кинотрек | Entertainment | Python | alto | 2026-11-21 | GitHub | Кинотрек — бесплатный торрент-кинотеатр для Android TV: поиск по трекерам и просмотр без скачивания, ТВ-каналы, аниме, синхронизация устройс… | [dncdante911/Kinotrek-TV](https://github.com/dncdante911/Kinotrek-TV) |
| 424 | Strumok | Entertainment | Dart | alto | 2026-11-21 | GitHub | Watch tv shows, movies, anime and read manga in singe app. On android (with android tv), windows and linux. | [strumok-app/strumok](https://github.com/strumok-app/strumok) |
| 425 | DTV | Entertainment | JavaScript | alto | 2026-11-21 | GitHub | 抖音、b站、斗鱼、虎牙轻量化安卓客户端(非官方) | [chen-zeong/dtv_mobile](https://github.com/chen-zeong/dtv_mobile) |
| 426 | 堇年影视 | Entertainment | Kotlin | alto | 2026-11-21 | GitHub | 原生 Android 苹果CMS 影视客户端，支持播放、搜索、登录、注册、收藏、历史与会员功能 | [jinnian0703/JlenVideo](https://github.com/jinnian0703/JlenVideo) |
| 427 | RecentsSwitcher | TV | sin dato | alto | 2026-11-20 | tienda | sin dato | [enlace](https://4pda.to/forum/index.php?showtopic=1118122#entry142012645) |
| 428 | OmniStream | Entertainment | Kotlin | alto | 2026-11-20 | tienda | sin dato | [sauliiin/open-stremio-mobile](https://github.com/sauliiin/open-stremio-mobile) |
| 429 | Weather Wallpaper | TV | Kotlin | alto | 2026-11-20 | tienda | Weather panel wallpaper plugin for Projectivy Launcher | [shortusername/projectivy-weather-wallpaper](https://github.com/shortusername/projectivy-weather-wallpaper) |
| 430 | رقية | Books & Reference | Dart | alto | 2026-11-20 | GitHub | الرقية الشرعية من القرآن والسنة للدكتور خالد بن عبدالرحمن الجريسي | [muslimpack/Ruqayyah](https://github.com/muslimpack/Ruqayyah) |
| 431 | Audiobookshelf | Books & Reference | Vue | alto | 2026-11-19 | GitHub | Mobile application for Audiobookshelf | [advplyr/audiobookshelf-app](https://github.com/advplyr/audiobookshelf-app) |
| 432 | FUSE | TV | sin dato | alto | 2026-11-19 | GitHub | 聚合直播（FUSE）,支持虎牙/抖音/快手/哔哩哔哩/斗鱼/YY/网易CC/电视直播，支持手机/平板/电视/车机 | [jayjd/HuYaTv](https://github.com/jayjd/HuYaTv) |
| 433 | Debrify | Entertainment | Dart | alto | 2026-11-18 | tienda | Your personal media hub — browse, stream, and organize media from your own services and servers, with a cinematic built-in player. Android, … | [varunsalian/debrify](https://github.com/varunsalian/debrify) |
| 434 | Cinebox | TV | Rust | alto | 2026-11-18 | tienda | A native movie streaming app for Windows, Linux & Android TV. Discover, browse, and watch movies in one window, powered by TMDB metadata, Ja… | [dexsper/cinebox](https://github.com/dexsper/cinebox) |
| 435 | SideCheck | TV | Kotlin | alto | 2026-11-18 | GitHub | SideCheck by Bastion Security — Android TV app checker for sideloaded apps | [gitzero-io/SideCheck](https://github.com/gitzero-io/SideCheck) |
| 436 | Puber | TV | Kotlin | alto | 2026-11-18 | GitHub | Android TV client for kino.pub service | [rovkinmax/Puber](https://github.com/rovkinmax/Puber) |
| 437 | Yuno | Video Players & Editors | Kotlin | alto | 2026-11-17 | GitHub | Ad-free YouTube player for Android | [danielkanan/Yuno](https://github.com/danielkanan/Yuno) |
| 438 | TV Overlay Suite | TV | Java | alto | 2026-11-17 | GitHub | Draw, point, dim and pop messages on your Android TV / Google TV from your phone. | [TVOVERLAYSUITE/tv-overlay-suite](https://github.com/TVOVERLAYSUITE/tv-overlay-suite) |
| 439 | Mirror | Video Players & Editors | C++ | alto | 2026-11-17 | tienda | First screen mirroring hub with support for sharing screen content over AirPlay, Moonlight/Sunshine, and DisplayLink | [jqssun/android-display-mirror](https://github.com/jqssun/android-display-mirror) |
| 440 | Y-Live | TV | Java | alto | 2026-11-17 | GitHub | sin dato | [lunatickochiya/Y-TVBOX](https://github.com/lunatickochiya/Y-TVBOX) |
| 441 | DpadTV | TV | Kotlin | alto | 2026-11-17 | GitHub | LibreTV 的 Android TV 原生客户端，不依赖 WebView | [AresCNZJ/DpadTV](https://github.com/AresCNZJ/DpadTV) |
| 442 | حصن المسلم | Books & Reference | Dart | alto | 2026-11-17 | GitHub | يحتوي التطبيق على كتاب حصن المسلم كاملا مع خاصية البحث في الفهرس و ميزات أخرى. | [muslimpack/HisnElmoslem_App](https://github.com/muslimpack/HisnElmoslem_App) |
| 443 | GramStream | TV | Java | alto | 2026-11-16 | GitHub | Stream from Telegram to your local player. | [GLlgGL/GramStream](https://github.com/GLlgGL/GramStream) |
| 444 | Автозапуск | TV | Java | alto | 2026-11-16 | GitHub | Android TV auto-start app with Russian UI. Launch selected apps automatically on boot or wake. Free open-source APK. | [d-p4d-67/Launch-On-Boot](https://github.com/d-p4d-67/Launch-On-Boot) |
| 445 | Y影音 | TV | sin dato | alto | 2026-11-16 | GitHub | Y影音，面向Android TV / 手机 / 平板的直播应用。 | [usertest001/Ylive](https://github.com/usertest001/Ylive) |
| 446 | DodoStream | Entertainment | TypeScript | alto | 2026-11-16 | GitHub | Streaming evolved. | [DodoraApp/DodoStream](https://github.com/DodoraApp/DodoStream) |
| 447 | Phony | Entertainment | Kotlin | alto | 2026-11-16 | GitHub | An Open Source App to simulate incoming calls on Android. Designed in Material 3 UI with Monet support | [DDOneApps/FakeCall](https://github.com/DDOneApps/FakeCall) |
| 448 | JHenTai | Comics | Dart | alto | 2026-11-15 | GitHub | A cross-platform manga app made for e-hentai & exhentai by Flutter | [jiangtian616/JHenTai](https://github.com/jiangtian616/JHenTai) |
| 449 | LoliSnatcher | Entertainment | Dart | alto | 2026-11-15 | GitHub | A booru client with support for batch downloading | [NO-ob/LoliSnatcher_Droid](https://github.com/NO-ob/LoliSnatcher_Droid) |
| 450 | UPnP Kino | Video Players & Editors | Kotlin | alto | 2026-11-15 | GitHub | UPnP media server for Android | [naive-HA/UpnpKino](https://github.com/naive-HA/UpnpKino) |
| 451 | الأذكار النووية | Books & Reference | Dart | alto | 2026-11-15 | GitHub | الأذكار للإمام الحافظ يحيى بن شرف الدين النواوي رحمه الله تعالى | [muslimpack/Al-Azkar](https://github.com/muslimpack/Al-Azkar) |
| 452 | JUMPFLIX | TV | Kotlin | alto | 2026-11-14 | GitHub | Native JUMPFLIX app for Android and Android TV. Parkour films, XPOP, creator profiles and soundtrack discovery. | [m-a-x-s-e-e-l-i-g/jumpflix-android](https://github.com/m-a-x-s-e-e-l-i-g/jumpflix-android) |
| 453 | eBrake | Video Players & Editors | Kotlin | alto | 2026-11-14 | tienda | Мобильный мини-HandBrake: перекодирование видео прямо на телефоне, через ffmpeg, без компьютера и без интернета. | [imd4n/ebrake](https://github.com/imd4n/ebrake) |
| 454 | Watchtower | Entertainment | Dart | alto | 2026-11-14 | tienda | Free & open-source manga · anime · series · music · novels hub — cross-platform, self-hostable, extensible via JS plugins | [ferelking242/watchtower](https://github.com/ferelking242/watchtower) |
| 455 | Boorusphere | Entertainment | Dart | alto | 2026-11-14 | tienda | Simple, content-focused booru viewer for Android. a fork from https://github.com/nullxception/boorusphere | [azrim/boorusphere](https://github.com/azrim/boorusphere) |
| 456 | goon | Entertainment | sin dato | alto | 2026-11-14 | tienda | sin dato | [enlace](https://git.goon-foss.org/goon-foss/goon) |
| 457 | OrionTV | TV | Kotlin | alto | 2026-11-14 | GitHub | sin dato | [xirtam-zhang/OrionTV-Android](https://github.com/xirtam-zhang/OrionTV-Android) |
| 458 | Sozo Tv | TV | Kotlin | alto | 2026-11-14 | GitHub | Sozo app for Tv | [professorDeveloper/sozo-tv](https://github.com/professorDeveloper/sozo-tv) |
| 459 | StreamBox | Entertainment | JavaScript | alto | 2026-11-14 | GitHub | A free online movie and series streaming platform created taking inspiration from Netflix | [Swabhimanc/StreamHub](https://github.com/Swabhimanc/StreamHub) |
| 460 | УкрТВ | TV | Kotlin | alto | 2026-11-14 | GitHub | Android TV додаток для перегляду фільмів та серіалів з українських онлайн-ресурсів | [hohukraine/UkrtvApp](https://github.com/hohukraine/UkrtvApp) |
| 461 | Sozo Tv Login | Comics | Kotlin | alto | 2026-11-14 | GitHub | Sozo app for Tv | [professorDeveloper/sozo-tv](https://github.com/professorDeveloper/sozo-tv) |
| 462 | Dtv | TV | Kotlin | alto | 2026-11-13 | GitHub | DTV · 抖音 TV 客户端（Android TV / 4.2 盒子）+ 手机遥控。双解码引擎、弹幕、D-pad 全键盘导航、扫码导入凭据、在线更新。 | [Alone2235/DTV](https://github.com/Alone2235/DTV) |
| 463 | Koharia | Comics | Kotlin | alto | 2026-11-13 | GitHub | Koharia 是一款面向 Komga、Kavita、LANraragi、smanga、Suwayomi 服务器与本地媒体库的第三方 Android 客户端和阅读器 / Koharia is a third-party Android client and reader for … | [Mister-album/Koharia](https://github.com/Mister-album/Koharia) |
| 464 | XT | TV | sin dato | alto | 2026-11-13 | GitHub | sin dato | [chinasoul/XT](https://github.com/chinasoul/XT) |
| 465 | chryssibooru | Entertainment | Dart | alto | 2026-11-13 | GitHub | Derpibooru viewer made in Flutter | [Atulin/Chryssibooru](https://github.com/Atulin/Chryssibooru) |
| 466 | HQhma Rule34 | Entertainment | sin dato | alto | 2026-11-12 | GitHub | Rule34 Android App - A simple, user-friendly app for browsing Rule34 content. Explore, search, and enjoy a seamless experience with this lig… | [HQhma/Rule34-Android-App](https://github.com/HQhma/Rule34-Android-App) |
| 467 | GHOST PLAY | Video Players & Editors | Kotlin | alto | 2026-11-12 | GitHub | 🎬 GHOST PLAY - Powerful Video & Audio Player for Android | [divudon21/GHOST-PLAY](https://github.com/divudon21/GHOST-PLAY) |
| 468 | Lumbina | TV | Kotlin | alto | 2026-11-11 | GitHub | A launcher for Android TV. Works without Google services. | [Kasavy/lumbina](https://github.com/Kasavy/lumbina) |
| 469 | Tsacdop-Fork | Entertainment | Dart | alto | 2026-11-11 | GitHub | Enjoy podcasts with Tsacdop! A podcast player built with flutter. (Fork) | [Lojcs/tsacdop](https://github.com/Lojcs/tsacdop) |
| 470 | Wohnzimmer | TV | Java | alto | 2026-11-10 | GitHub | Persönliches Android TV. Einfacher als OwnTV: eine M3U- oder Xtream-Quelle, Live, Filme, Serien. Keine Profile, keine Aufnahme, kein Multivi… | [b3taisadonna/wohnzimmer](https://github.com/b3taisadonna/wohnzimmer) |
| 471 | Kiroku | Comics | Kotlin | alto | 2026-11-09 | GitHub | Kiroku — fork of ReDantotsu: app anime/manga | [Nahiro18/ReDantotsu](https://github.com/Nahiro18/ReDantotsu) |
| 472 | Kotatsu-Redo | Comics | Kotlin | alto | 2026-11-08 | GitHub | Manga reader for Android | [druvx13/Kotatsu-Redo](https://github.com/druvx13/Kotatsu-Redo) |
| 473 | MyPlayer | Video Players & Editors | Kotlin | alto | 2026-11-08 | GitHub | sin dato | [mirahtisham13/MyPlayer](https://github.com/mirahtisham13/MyPlayer) |
| 474 | Hentoid | Comics | sin dato | alto | 2026-11-07 | tienda | sin dato | [enlace](https://codeberg.org/VioletKnight/Hentoid) |
| 475 | SIIISHUB | TV | Rust | alto | 2026-11-07 | tienda | Streaming hub for Windows, Linux and Android: TMDB catalog, Stremio addons, torrent streaming, Real-Debrid and AllDebrid, with the mpv playe… | [spettrix01/siiishub](https://github.com/spettrix01/siiishub) |
| 476 | Paperis | Books & Reference | Kotlin | alto | 2026-11-07 | GitHub | Paperis 纸墨 — 如纸般温润，让阅读回归纯粹。As gentle as paper, as pure as reading. A native Android tablet reader with a warm monochrome e-paper feel. | [dpan538/Paperis](https://github.com/dpan538/Paperis) |
| 477 | YouTube Medusa | TV | sin dato | alto | 2026-11-06 | GitHub | Inspired by ReVanced and RVX, built for Android TV. SponsorBlock, ad controls, Russian/English Yandex dubbing, Medusa Fix connection recover… | [whitedictator/youtube-medusa](https://github.com/whitedictator/youtube-medusa) |
| 478 | Torrento Drive | TV | Kotlin | alto | 2026-11-06 | tienda | Android TV app: say a title, pick a release, watch it streamed through TorrServer | [nindzyago/torrento-drive](https://github.com/nindzyago/torrento-drive) |
| 479 | Book's Story | Books & Reference | Kotlin | alto | 2026-11-05 | GitHub | Book's Story — Material You eBook reader built with Jetpack Compose. Free & Open source & Ad-free, with extensive customization options and … | [Acclorite/book-story](https://github.com/Acclorite/book-story) |
| 480 | GIMP Inkscape zz | Video Players & Editors | C | alto | 2026-11-05 | GitHub | Port of SDL library and several games to the Android OS. | [pelya/commandergenius](https://github.com/pelya/commandergenius) |
| 481 | CapCraft | Video Players & Editors | Rust | alto | 2026-11-04 | GitHub | An open-source mobile video editor in Rust while using Kotlin as the UI framework. | [artcraft-android/capcraft-android](https://github.com/artcraft-android/capcraft-android) |
| 482 | AniLabX | Comics | sin dato | alto | 2026-11-04 | GitHub | AniLabX - android app for watching anime/dramas/cartoons and reading manga/comics/light novels | [AniLabX/AniLabX](https://github.com/AniLabX/AniLabX) |
| 483 | ВНосКино | TV | Kotlin | alto | 2026-11-03 | GitHub | Открытый стример с торрентов для Android TV (поиск + каталог + плеер) | [ValeriyNoskov/TorrentTV](https://github.com/ValeriyNoskov/TorrentTV) |
| 484 | 轻小说文库 | Books & Reference | Dart | alto | 2026-11-03 | GitHub | A free Wenku8 and local-book reader for Android, iOS and HarmonyOS, with offline reading, text-to-speech, reading reports, widgets and S3 sy… | [mikufoxxx/Wenku8_Flutter](https://github.com/mikufoxxx/Wenku8_Flutter) |
| 485 | NIplayer | Video Players & Editors | Kotlin | alto | 2026-11-03 | GitHub | 安卓媒体播放器（本地+局域网）支持视频、音频、图片 | [NICHX/NIplayer](https://github.com/NICHX/NIplayer) |
| 486 | Aniyomi Nested | Comics | Kotlin | alto | 2026-11-03 | GitHub | An app for manga and anime | [Med-amine0/aniyomi_plus](https://github.com/Med-amine0/aniyomi_plus) |
| 487 | Киношка | Entertainment | sin dato | alto | 2026-11-01 | tienda | sin dato | [HalfyDay/Kinoshka](https://github.com/HalfyDay/Kinoshka) |
| 488 | NetPrime | Entertainment | TypeScript | alto | 2026-11-01 | GitHub | Movies and Shows | [roshang1t/NetPrime](https://github.com/roshang1t/NetPrime) |
| 489 | 随阅 | Books & Reference | C | alto | 2026-10-31 | GitHub | Handy Reader is an Android-based e-reader that supports both e-books and audiobooks. It supports various file formats such as EPUB, MOBI, AZ… | [EucWang/HandyReader](https://github.com/EucWang/HandyReader) |
| 490 | GoRead | Books & Reference | TypeScript | alto | 2026-10-31 | GitHub | GoRead is a lightweight reader application designed specifically for local e‑book reading. | [zhashut/goread](https://github.com/zhashut/goread) |
| 491 | Novella | Books & Reference | TypeScript | alto | 2026-10-31 | GitHub | 轻书架第三方客户端 | [Kanscape/Novella](https://github.com/Kanscape/Novella) ⚠archivado |
| 492 | SmartTube с закадровым переводом | Entertainment | Java | alto | 2026-10-30 | GitHub | Unofficial SmartTube fork with Yandex Voice-Over Translation (VOT) for Android TV — закадровый перевод YouTube-видео на русский | [Adrena1ine-ai/SmartTube-Yandex-VOT](https://github.com/Adrena1ine-ai/SmartTube-Yandex-VOT) |
| 493 | bilimiao | Entertainment | Kotlin | alto | 2026-10-30 | tienda | bilimiao 2.x | [10miaomiao/bilimiao2](https://github.com/10miaomiao/bilimiao2) |
| 494 | Foxlations | Comics | Dart | alto | 2026-10-29 | GitHub | sin dato | [Foxlations/Foxlations](https://github.com/Foxlations/Foxlations) |
| 495 | Chaka | Books & Reference | Java | alto | 2026-10-29 | GitHub | Android book reader | [elementdavv/chaka](https://github.com/elementdavv/chaka) |
| 496 | Flick | Entertainment | TypeScript | alto | 2026-10-29 | GitHub | A free premium, ad-free streaming experience that brings thousands of movies and TV shows to your fingertips—with offline downloads, intelli… | [sheeshcake/Flickv4](https://github.com/sheeshcake/Flickv4) |
| 497 | Coder TV Plus | TV | sin dato | alto | 2026-10-28 | tienda | sin dato | [enlace](https://github.com/coder-brasil) |
| 498 | BV | TV | Kotlin | alto | 2026-10-28 | GitHub | 哔哩哔哩 的第三方 Android TV 应用。A third-party Android TV app for Bilibili. | [mytv-android/bv](https://github.com/mytv-android/bv) ⚠archivado |
| 499 | FckSVIP | Entertainment | sin dato | alto | 2026-10-27 | GitHub | 一站式影视服务，在线观看、弹幕评论、视频下载、投屏播放，观影从未如此简单。 | [kanju56/fcksvip](https://github.com/kanju56/fcksvip) |
| 500 | MiniReel TV | TV | Dart | alto | 2026-10-26 | GitHub | flutter多端短剧播放器 | [yixuexiaoao/minireel-tv](https://github.com/yixuexiaoao/minireel-tv) |
| 501 | Bible Notify | Books & Reference | Dart | alto | 2026-10-26 | GitHub | Offline, privacy-friendly daily Bible verse notification app for Android | [BibleNotify/BibleNotify](https://github.com/BibleNotify/BibleNotify) |
| 502 | JellyBook | Books & Reference | Dart | alto | 2026-10-26 | GitHub | A nice way to read books and comics from Jellyfin | [JellyBookOrg/JellyBook](https://github.com/JellyBookOrg/JellyBook) |
| 503 | Quran | Books & Reference | Kotlin | alto | 2026-10-25 | tienda | a quran reading application for android | [quran/quran_android](https://github.com/quran/quran_android) |
| 504 | mpvEx | Video Players & Editors | Kotlin | alto | 2026-10-24 | GitHub | A beautiful media player for android, based on mpv-android and built with Jetpack Compose. Forked from mpvKt | [marlboro-advance/mpvEx](https://github.com/marlboro-advance/mpvEx) |
| 505 | Houselights | Entertainment | sin dato | alto | 2026-10-23 | tienda | sin dato | [lchamp-lab/houselights](https://github.com/lchamp-lab/houselights) |
| 506 | B0BEmby VR | Video Players & Editors | sin dato | alto | 2026-10-23 | tienda | sin dato | [wangbob-0787/B0BEmby-VR](https://github.com/wangbob-0787/B0BEmby-VR) |
| 507 | White | Books & Reference | Kotlin | alto | 2026-10-22 | GitHub | Minimal white-and-blue continuous EPUB reader for Android | [prvn2004/White](https://github.com/prvn2004/White) |
| 508 | Blbl | TV | Kotlin | alto | 2026-10-20 | GitHub | 基于开源项目blbl进行的二次开发，增加了电影/电视剧/动漫等筛选，增加了多个主题色，有bug和新功能欢迎提出issue，不定时更新和解决 | [MyMaskKing/blbl-up](https://github.com/MyMaskKing/blbl-up) |
| 509 | 纯纯看番 | Comics | Kotlin | alto | 2026-10-20 | GitHub | 纯纯看番，使用 Compose 开发的 Android 看番软件，支持多番剧源 | [easybangumiorg/EasyBangumi](https://github.com/easybangumiorg/EasyBangumi) |
| 510 | KonnectTV | TV | Kotlin | alto | 2026-10-19 | GitHub | KonnectTV: make your old Android TV feel new again, from your phone. Debloat, RAM boost, phone remote, app manager and Glowlauncher, a clean… | [yashoncode/konnect-tv](https://github.com/yashoncode/konnect-tv) |
| 511 | Debritsu | Entertainment | Kotlin | alto | 2026-10-19 | GitHub | An AniList-driven anime client for Android that gets its video from Stremio addons instead of scraping streaming sites. Point it at a debrid… | [gpd114/Debritsu](https://github.com/gpd114/Debritsu) |
| 512 | Trim Video Pro | Video Players & Editors | Kotlin | alto | 2026-10-19 | GitHub | Android | [moeunzinkh-debug/Trim-Video-Pro-](https://github.com/moeunzinkh-debug/Trim-Video-Pro-) |
| 513 | KazumiTV | TV | Dart | alto | 2026-10-18 | GitHub | 非官方 KazumiTV Android TV 修改版：ARMv7、ECH、规则 API 9、弹弹play授权接入；保留 TV 遥控界面。 | [cwj844728477-lgtm/KazumiTV-ECH](https://github.com/cwj844728477-lgtm/KazumiTV-ECH) |
| 514 | KitsuX | Comics | Kotlin | alto | 2026-10-18 | GitHub | KitsuX is a modern open-source anime and manga platform based on Aniyomi, featuring a Netflix-inspired UI, smart recommendations powered by … | [richtunic/Kitsu-X](https://github.com/richtunic/Kitsu-X) |
| 515 | SkyStream | Entertainment | Dart | alto | 2026-10-17 | GitHub | SkyStream is a modern, cross-platform media streaming client inspired by CloudStream. It uses a custom JavaScript runtime for plugins, allow… | [akashdh11/skystream](https://github.com/akashdh11/skystream) |
| 516 | Liseur | Books & Reference | Kotlin | alto | 2026-10-17 | tienda | Open-source EPUB reader and remote library client for Android, with a Kindle-inspired reading experience | [chmouel/liseur](https://github.com/chmouel/liseur) |
| 517 | YouTube | TV | sin dato | alto | 2026-10-16 | GitHub | Experience TizenTube on other devices that are not Tizen. | [reisxd/TizenTubeCobalt](https://github.com/reisxd/TizenTubeCobalt) |
| 518 | Kazumi TV | TV | Dart | alto | 2026-10-16 | GitHub | Forked from https://github.com/Predidit/Kazumi 基于 2.3.8 版本做 Android TV 适配【非官方】 | [Carey-L/Kazumi-TV](https://github.com/Carey-L/Kazumi-TV) |
| 519 | 红果 TV | TV | sin dato | alto | 2026-10-16 | tienda | sin dato | [sgsjsvc/hongguoTV](https://github.com/sgsjsvc/hongguoTV) |
| 520 | 红果电视端 | TV | sin dato | alto | 2026-10-16 | tienda | sin dato | [waligoraamodio288-rgb/hongguo-desktop-releases](https://github.com/waligoraamodio288-rgb/hongguo-desktop-releases) |
| 521 | YouTube ® | TV | sin dato | alto | 2026-10-16 | GitHub | Experience TizenTube on other devices that are not Tizen. | [reisxd/TizenTubeCobalt](https://github.com/reisxd/TizenTubeCobalt) |
| 522 | TV AppLock | TV | Kotlin | alto | 2026-10-16 | GitHub | tv app lock | [eym-the-dev/applocktv](https://github.com/eym-the-dev/applocktv) |
| 523 | القرآن الكريم | Books & Reference | Dart | alto | 2026-10-14 | tienda | sin dato | [hhhhhh48/noor_quran](https://github.com/hhhhhh48/noor_quran) |
| 524 | 阿B听书 | Entertainment | Dart | alto | 2026-10-13 | tienda | 免登录、无广告、专注收听的第三方 B 站有声小说播放器 | [fengqiao57/abts](https://github.com/fengqiao57/abts) |
| 525 | UTV | TV | Kotlin | alto | 2026-10-13 | tienda | IPTV player for Android TV / Google TV, smartphone, tablet, Windows and Mac — Xtream Codes and M3U. TV guide, replay, live pause, profiles, … | [khalilbenaz/ultra-tv](https://github.com/khalilbenaz/ultra-tv) |
| 526 | Kihon | Comics | Java | alto | 2026-10-13 | GitHub | Simple PDF exporter for Mihon | [tbvns/Kihon](https://github.com/tbvns/Kihon) |
| 527 | Fred TV | Entertainment | Dart | alto | 2026-10-12 | GitHub | Fred TV for Android and iOS | [Fredolx/open-tv-mobile](https://github.com/Fredolx/open-tv-mobile) |
| 528 | OuterTune | Entertainment | Kotlin | alto | 2026-10-12 | GitHub | A Material 3 Music Player for Android with local file & YouTube Music support. Forked from InnerTune | [OuterTune/OuterTune](https://github.com/OuterTune/OuterTune) |
| 529 | Cmbok | Books & Reference | sin dato | alto | 2026-10-11 | tienda | sin dato | [hlning/cmbok_app](https://github.com/hlning/cmbok_app) |
| 530 | QuotesApp | Books & Reference | Kotlin | alto | 2026-10-11 | GitHub | A beautiful android Quotes App where you can read and save quotes. | [gouravkhunger/QuotesApp](https://github.com/gouravkhunger/QuotesApp) |
| 531 | NovelDokusha | Books & Reference | Kotlin | alto | 2026-10-11 | GitHub | Android web novel reader | [nanihadesuka/NovelDokusha](https://github.com/nanihadesuka/NovelDokusha) |
| 532 | 短剧TV | TV | Kotlin | alto | 2026-10-10 | tienda | Google TV / Android TV 短剧观看应用（Jetpack Compose + Media3） | [xieyihong04-creator/duanju-tv](https://github.com/xieyihong04-creator/duanju-tv) |
| 533 | Shiori | Books & Reference | Dart | alto | 2026-10-10 | GitHub | The app you need for Genshin Impact | [Wolfteam/Shiori](https://github.com/Wolfteam/Shiori) |
| 534 | Keen | TV | sin dato | alto | 2026-10-09 | tienda | sin dato | [SirPrizeNZ/keen](https://github.com/SirPrizeNZ/keen) |
| 535 | TVBox | TV | Shell | alto | 2026-10-09 | GitHub | sin dato | [zyqfork/TVBoxOSC](https://github.com/zyqfork/TVBoxOSC) |
| 536 | ChillHub | TV | sin dato | alto | 2026-10-09 | GitHub | Your Android TV, Reimagined! A modern home screen launcher designed for simplicity, beauty, and putting you in control. | [AppleChillVibez/ChillHub](https://github.com/AppleChillVibez/ChillHub) |
| 537 | MoeList | Entertainment | Kotlin | alto | 2026-10-09 | GitHub | Another unofficial Android MAL client | [axiel7/MoeList](https://github.com/axiel7/MoeList) ⚠archivado |
| 538 | Flicky | TV | sin dato | alto | 2026-10-08 | tienda | sin dato | [mlm-games/flicky](https://github.com/mlm-games/flicky) |
| 539 | NEXUS | Comics | Kotlin | alto | 2026-10-07 | GitHub | An open-source manga reader built for performance, flexibility, and the community, with authenticated hidden categories designed to provide … | [the-nexus-app/NEXUS](https://github.com/the-nexus-app/NEXUS) |
| 540 | 纯粹直播 | TV | Dart | alto | 2026-10-06 | GitHub | 纯粹直播:哔哩哔哩/虎牙/斗鱼/快手/抖音/网易cc/M38自定义源应有尽有。 | [liuchuancong/pure_live_TV](https://github.com/liuchuancong/pure_live_TV) |
| 541 | Riffle | Books & Reference | Kotlin | alto | 2026-10-05 | tienda | Read and listen to your books on Android, from any of several supported sources. | [pkmetski/riffle](https://github.com/pkmetski/riffle) |
| 542 | BOATFLIX | Entertainment | sin dato | alto | 2026-10-05 | tienda | sin dato | [wGodfather/BOATFLIX](https://github.com/wGodfather/BOATFLIX) |
| 543 | FirTube | Entertainment | Java | alto | 2026-10-04 | GitHub | sin dato | [sirdeepsleep/FirTube](https://github.com/sirdeepsleep/FirTube) |
| 544 | conduit | TV | TypeScript | alto | 2026-10-03 | tienda | Self-hosted film and television app with web, desktop, Android, iOS, and experimental Android TV clients. | [davidvanderklay/conduit](https://github.com/davidvanderklay/conduit) |
| 545 | sky-tv | Entertainment | Dart | alto | 2026-10-03 | tienda | 跨平台视频播放器，支持导入自己的影视源和 IPTV 直播源。 | [sky22333/sky-tv](https://github.com/sky22333/sky-tv) |
| 546 | 阅读引擎 | Books & Reference | Kotlin | alto | 2026-10-03 | GitHub | 阅读引擎 —— 本地书源解析引擎, 局域网内即插即用, 支持小说/漫画/听书 | [Smalluniverseheng/ReadingEngine](https://github.com/Smalluniverseheng/ReadingEngine) |
| 547 | TaiwanEbookSearcher | Books & Reference | Kotlin | alto | 2026-10-03 | GitHub | An Ebook search app | [YuanLiou/TaiwanEbookSearch](https://github.com/YuanLiou/TaiwanEbookSearch) |
| 548 | PeerTube | Entertainment | sin dato | alto | 2026-10-02 | tienda | sin dato | [enlace](https://framagit.org/framasoft/peertube/mobile-application/) |
| 549 | Aura Player | Video Players & Editors | Kotlin | alto | 2026-10-02 | GitHub | Media player for Android | [Adnan7156/aura-player](https://github.com/Adnan7156/aura-player) |
| 550 | Readeck App | Books & Reference | Kotlin | alto | 2026-10-02 | GitHub | Readeck App is an Android client for the Readeck self-hosted read-it-later service | [jensomato/ReadeckApp](https://github.com/jensomato/ReadeckApp) |
| 551 | Yagami | Books & Reference | Kotlin | alto | 2026-10-01 | tienda | Yagami - lector EPUB offline en español | [prabarxx/yagami](https://github.com/prabarxx/yagami) |
| 552 | SmartDiary | Books & Reference | Kotlin | alto | 2026-09-30 | GitHub | Андроид приложения для читателей книг на английском языке с переводчиком и словарем внутри. | [Johny5142/smartdiary](https://github.com/Johny5142/smartdiary) |
| 553 | AniDeskTV | TV | Kotlin | alto | 2026-09-30 | GitHub | AniDesk TV — клиент Anixart для Android TV (Kotlin, Compose, Leanback, Media3) | [smold22/AniDeskTV](https://github.com/smold22/AniDeskTV) |
| 554 | Plezy | Entertainment | Dart | alto | 2026-09-30 | tienda | Modern cross-platform media server client built with Flutter | [edde746/plezy](https://github.com/edde746/plezy) |
| 555 | Next Player | Video Players & Editors | Kotlin | alto | 2026-09-30 | GitHub | An Android native video player | [Xtnayue/nextplayer](https://github.com/Xtnayue/nextplayer) |
| 556 | 小喵Player | Video Players & Editors | Dart | alto | 2026-09-30 | tienda | 一款Android平台本地视频播放器。核心是本地播放集成Anime4K实时超分，并围绕本地播放打造了完善的配套功能，同时接入网络存储与哔哩哔哩生态等在线播放。详情请见README。 An Android local video player. Core: local playba… | [azxcvn/xiaomiao-player](https://github.com/azxcvn/xiaomiao-player) |
| 557 | NexoraTV | TV | Dart | medio | 2026-09-29 | GitHub | NexoraTV - lecteur IPTV (M3U / Xtream Codes) en Flutter, Windows + Android | [Klovy-Dev/nexoratv-app](https://github.com/Klovy-Dev/nexoratv-app) |
| 558 | NekoRead | Comics | Kotlin | medio | 2026-09-29 | GitHub | manga reader | [codegeasse1/Nekoread](https://github.com/codegeasse1/Nekoread) |
| 559 | PiliPlus TV | TV | Dart | medio | 2026-09-28 | GitHub | PiliPlus | [N3urda/PiliPlus-TV](https://github.com/N3urda/PiliPlus-TV) |
| 560 | Animeko TV Preview | TV | Kotlin | medio | 2026-09-28 | GitHub | 集找番、追番、看番的一站式弹幕追番平台，云收藏同步 (Bangumi)，离线缓存，BitTorrent，弹幕云过滤。100% Kotlin/Compose Multiplatform | [N3urda/animeko](https://github.com/N3urda/animeko) |
| 561 | IPTV Player | Video Players & Editors | Kotlin | medio | 2026-09-28 | GitHub | Um simples reprodutor de IPTV. | [ToshGate/IPTV-Player](https://github.com/ToshGate/IPTV-Player) |
| 562 | Yōkai Nightly | Comics | sin dato | medio | 2026-09-28 | tienda | sin dato | [null2264/yokai-nightly](https://github.com/null2264/yokai-nightly) |
| 563 | PacilRead | Books & Reference | Kotlin | medio | 2026-09-28 | GitHub | PacilRead 原生 Android 版，本地阅读 TXT/EPUB/PDF，支持 WebDAV 跨端同步、听书与阅读统计。 | [Metahumanz/PacilReadMobile](https://github.com/Metahumanz/PacilReadMobile) |
| 564 | ReaderLB | Books & Reference | Kotlin | medio | 2026-09-27 | tienda | Android-приложение для импорта EPUB и TXT в локальную библиотеку RanobeLib | [aleksandreev2/readerlb](https://github.com/aleksandreev2/readerlb) |
| 565 | SubRead | Books & Reference | Kotlin | medio | 2026-09-27 | tienda | SubRead for Android: times an audiobook against its ebook on the device | [equwal/subread-android](https://github.com/equwal/subread-android) |
| 566 | 新影视 | TV | sin dato | medio | 2026-09-26 | tienda | sin dato | [laozhangaa/TDXY](https://github.com/laozhangaa/TDXY) |
| 567 | Muzic-X | Entertainment | sin dato | medio | 2026-09-26 | GitHub | sin dato | [MrTG-CodeBot/muzicX-music-app](https://github.com/MrTG-CodeBot/muzicX-music-app) |
| 568 | RogPlay | TV | TypeScript | medio | 2026-09-24 | GitHub | Addons Based Streaming Platform, IPTV & Video Player | [kunwarxshashank/rogplay](https://github.com/kunwarxshashank/rogplay) |
| 569 | مكتبتي | Books & Reference | sin dato | medio | 2026-09-23 | tienda | sin dato | [ammar-alfifi/MyLibrary](https://github.com/ammar-alfifi/MyLibrary) |
| 570 | Lumina | Books & Reference | Dart | medio | 2026-09-23 | GitHub | A lightweight, cross-platform EPUB reader built with Flutter, supporting iOS and Android systems. | [MilkFeng/lumina](https://github.com/MilkFeng/lumina) |
| 571 | Bookaccio | Books & Reference | TypeScript | medio | 2026-09-23 | tienda | Book Tracker App | [bugsdev2/bookaccio](https://github.com/bugsdev2/bookaccio) |
| 572 | YapTalker | Entertainment | Kotlin | medio | 2026-09-22 | GitHub | Mobile client for yaplakal.com | [djkovrik/YapTalker](https://github.com/djkovrik/YapTalker) |
| 573 | StreamDek Mobile | Entertainment | sin dato | medio | 2026-09-22 | tienda | sin dato | [StreamDek/StreamDekMobile](https://github.com/StreamDek/StreamDekMobile) |
| 574 | 影视 | TV | Java | medio | 2026-09-21 | tienda | 基于 FongMi / CatVod 二次开发的 Android TV 影音聚合客户端，支持 WebHome 自定义首页、网盘检测、站点健康排序与一键同步。 | [motao123/webtv](https://github.com/motao123/webtv) |
| 575 | TvRecommendationBridge | TV | HTML | medio | 2026-09-20 | GitHub | Moved to github.com/Yushetf33/WatchBridge | [Yushetf33/TvReccomendationBridge](https://github.com/Yushetf33/TvReccomendationBridge) |
| 576 | Anime Witcher + | Entertainment | Kotlin | medio | 2026-09-19 | tienda | Anime Witcher Morphe Patches | [catsmoker/anime-witcher-patches](https://github.com/catsmoker/anime-witcher-patches) |
| 577 | Star BookOrbit | Books & Reference | Kotlin | medio | 2026-09-19 | GitHub | A clean, open-source Android client for your self-hosted BookOrbit library. No browsers. No tracking. No ads. No accounts. Just your books. … | [Star-Trowa/StarBookOrbit](https://github.com/Star-Trowa/StarBookOrbit) |
| 578 | GalleryCherry | Entertainment | Kotlin | medio | 2026-09-19 | GitHub | XXX galleries Android App | [RobbWatershed/GalleryCherry](https://github.com/RobbWatershed/GalleryCherry) |
| 579 | Kikoeru | Entertainment | sin dato | medio | 2026-09-19 | GitHub | kikoeru android app distribute repo | [loli-ball/KikoeruRelease](https://github.com/loli-ball/KikoeruRelease) |
| 580 | Ficsave Middleware | Books & Reference | Java | medio | 2026-09-17 | GitHub | Just share story url with this app, and you'll get it in a variety of differernt ways | [xRahul/FicsaveMiddleware](https://github.com/xRahul/FicsaveMiddleware) |
| 581 | LiteTube Debug | Entertainment | Java | medio | 2026-09-16 | GitHub | Fork of Newpipe, A libre lightweight streaming front-end for Android , with youtube login | [diekaiju/LiteTube](https://github.com/diekaiju/LiteTube) |
| 582 | 小喵Player | Video Players & Editors | Kotlin | medio | 2026-09-15 | GitHub | 【已归档】项目已用 Flutter 重写并迁移至 azxcvn/xiaomiao-player，本仓库停止维护、不再发布新版本。Archived: rewritten in Flutter and moved to azxcvn/xiaomiao-player. No longe… | [azxcvn/mpv-android-anime4k](https://github.com/azxcvn/mpv-android-anime4k) ⚠archivado |
| 583 | UKIKU TV | Entertainment | Kotlin | medio | 2026-09-15 | GitHub | UKIKU App | [jordyamc/UKIKU](https://github.com/jordyamc/UKIKU) |
| 584 | UKIKU | Entertainment | Kotlin | medio | 2026-09-15 | GitHub | UKIKU App | [jordyamc/UKIKU](https://github.com/jordyamc/UKIKU) |
| 585 | Aniyomi | Comics | sin dato | medio | 2026-09-14 | GitHub | sin dato | [aniyomiorg/aniyomi-preview](https://github.com/aniyomiorg/aniyomi-preview) |
| 586 | Aniteve | Comics | TypeScript | medio | 2026-09-14 | GitHub | Application Android TV pour regarder des animes en streaming, sans pub en VF/VOSTFR. | [Edd-io/Aniteve_TV](https://github.com/Edd-io/Aniteve_TV) |
| 587 | Aniyomi | Comics | Kotlin | medio | 2026-09-14 | GitHub | An app for manga and anime | [aniyomiorg/aniyomi](https://github.com/aniyomiorg/aniyomi) ⚠archivado |
| 588 | My-Kazumi-TV | TV | Dart | medio | 2026-09-13 | GitHub | My-Kazumi-TV | [terrowlee/My-Kazumi-TV](https://github.com/terrowlee/My-Kazumi-TV) |
| 589 | JM Manga | Comics | Dart | medio | 2026-09-13 | tienda | A simple mobile manga reader app for iOS and Android. | [bangbang0103/jm-manga](https://github.com/bangbang0103/jm-manga) |
| 590 | 揽星 TV | TV | Kotlin | medio | 2026-09-13 | tienda | Android TV / 电视盒子 IPTV 播放器：Media3 ExoPlayer 内核、M3U/TXT 直播源与 XMLTV 节目单管理、遥控器操作、局域网扫码配置、GitHub Actions 自动构建 | [cyj265/lanxing-tv](https://github.com/cyj265/lanxing-tv) |
| 591 | Velune | Entertainment | Kotlin | medio | 2026-09-13 | GitHub | A premium ad-free YouTube Music client for Android. Built with Kotlin & Jetpack Compose. | [nikhilvishwakarma00/Velune](https://github.com/nikhilvishwakarma00/Velune) |
| 592 | BetterStreamflix | Entertainment | sin dato | medio | 2026-09-12 | tienda | sin dato | [dskja/BetterStreamflix](https://github.com/dskja/BetterStreamflix) |
| 593 | eBookSender | Books & Reference | Kotlin | medio | 2026-09-12 | GitHub | Android-приложение для отправки книг, документов и манги на электронные читалки по FTP. Поддерживает OPDS-каталоги, скачивание манги, очеред… | [CyberCat2033/eBookSender](https://github.com/CyberCat2033/eBookSender) |
| 594 | YouTube Origin | Entertainment | sin dato | medio | 2026-09-12 | tienda | sin dato | [enlace](https://gitlab.com/energylove/originproject) |
| 595 | Nexo | TV | Kotlin | medio | 2026-09-11 | GitHub | Nexo TV app (VLC live, Xtream, Android TV) | [pjaraf/nexo-plus](https://github.com/pjaraf/nexo-plus) |
| 596 | 看电视 | TV | Kotlin | medio | 2026-09-11 | GitHub | 面向 Android TV 和触屏设备的全屏官方直播网页播放器，支持 GeckoView/WebView 双内核、遥控器与触屏操作。 | [lipengzhou/WebTvLive](https://github.com/lipengzhou/WebTvLive) |
| 597 | Shoumei Player | TV | Kotlin | medio | 2026-09-11 | GitHub | A Jellyfin client for Android TV, built with Jetpack Compose and mpv. | [maik205/shoumeiplayer](https://github.com/maik205/shoumeiplayer) |
| 598 | Miko | Comics | Kotlin | medio | 2026-09-11 | GitHub | A manga reader app built purely with kotlin and jetpack compose, features latest material 3 expressive ui and online catalogue manga library | [Hotaro26/miko](https://github.com/Hotaro26/miko) |
| 599 | 资源猫 | TV | HTML | medio | 2026-09-11 | GitHub | 资源猫用到的相关数据集 | [Jason-wam/Cat-Maven-2023?tab=readme-ov-file](https://github.com/Jason-wam/Cat-Maven-2023?tab=readme-ov-file) |
| 600 | LocalTube | Entertainment | Java | medio | 2026-09-10 | GitHub | LocalTube transforms the NewPipe Extractor engine into a private, self-hosted streaming web server hosted directly on your Android device. B… | [diekaiju/localtube](https://github.com/diekaiju/localtube) |
| 601 | BBC | TV | Kotlin | medio | 2026-09-09 | GitHub | An open-source Android TV IPTV player built for big screens. Add M3U playlists and browse channels from your couch. | [unfamiliardev/BBC](https://github.com/unfamiliardev/BBC) |
| 602 | 我的电视 | TV | Kotlin | medio | 2026-09-08 | tienda | 使用Android原生开发的电视直播软件 | [minyoad/mytv-android](https://github.com/minyoad/mytv-android) |
| 603 | hibiki | Entertainment | TypeScript | medio | 2026-09-08 | tienda | Anime app with installable sources, offline downloads, and a built-in player | [akkirrai1337/hibiki](https://github.com/akkirrai1337/hibiki) |
| 604 | Home on Fire | TV | Java | medio | 2026-09-08 | tienda | Home on Fire is a small Android app for Fire TV that redirects the remote's Home button to a launcher of your choice. Optionally also launch… | [toolicious/home-on-fire](https://github.com/toolicious/home-on-fire) |
| 605 | Lumen App | Entertainment | TypeScript | medio | 2026-09-06 | tienda | Modern application to view films on TV and Mobile | [falcofemoralis/lumen](https://github.com/falcofemoralis/lumen) |
| 606 | Audiobooks | Books & Reference | Kotlin | medio | 2026-09-06 | tienda | Audiobooks — a minimalist audiobook player for the Light Phone III | [fenleon/audiobooks](https://github.com/fenleon/audiobooks) |
| 607 | 极简TV | Entertainment | sin dato | medio | 2026-09-06 | tienda | sin dato | [enlace](https://gitee.com/AMuMuSir/easy_tv_live) |
| 608 | 湯影视 | TV | Java | medio | 2026-09-06 | tienda | 基于鱼佬的WebHomeTV和默影视修改试用 | [alantang1977/tangtv](https://github.com/alantang1977/tangtv) |
| 609 | Aniverse | Comics | HTML | medio | 2026-09-06 | GitHub | Aniverse — Premium Android anime & streaming app with anime, movies, shows, manga, live channels, downloads and CinePlayer. | [Nyyrox/aniverse-release](https://github.com/Nyyrox/aniverse-release) |
| 610 | Areada | Books & Reference | Kotlin | medio | 2026-09-05 | GitHub | A lightweight e-book and document reader for Android. | [iTsMe-Zen/Areada](https://github.com/iTsMe-Zen/Areada) |
| 611 | NAS Music TV | TV | sin dato | medio | 2026-09-05 | tienda | sin dato | [hxzhang2000/NASMusicTV](https://github.com/hxzhang2000/NASMusicTV) |
| 612 | 문카타 리더 | Books & Reference | Kotlin | medio | 2026-09-05 | GitHub | Offline Android text reader for local .txt novels — Kotlin, Jetpack Compose, Room, manual MVVM | [katalog/Android-Text-Reader](https://github.com/katalog/Android-Text-Reader) ⚠archivado |
| 613 | Yomikai | Comics | sin dato | medio | 2026-09-04 | tienda | sin dato | [sj0404-collab/yomihon-custom](https://github.com/sj0404-collab/yomihon-custom) |
| 614 | Syncplay Droid | Video Players & Editors | Kotlin | medio | 2026-09-04 | tienda | Native Android Syncplay client powered by Jetpack Compose and AndroidX Media3. | [neura-neura/syncplay-droid](https://github.com/neura-neura/syncplay-droid) |
| 615 | 星视TV | TV | C | medio | 2026-09-03 | GitHub | sin dato | [djiaoshu/XingShiTV](https://github.com/djiaoshu/XingShiTV) |
| 616 | PornWeb | Entertainment | Kotlin | medio | 2026-09-03 | tienda | PornWeb native Android client (Emby/Jellyfin-style media library) | [cnsunsz/pornweb-android](https://github.com/cnsunsz/pornweb-android) |
| 617 | 就词典 | Books & Reference | Kotlin | medio | 2026-09-03 | tienda | JuiceDict - Pure dictionary app for Android (Kotlin) | [qiuminal/juicedict](https://github.com/qiuminal/juicedict) |
| 618 | KênhLive | TV | sin dato | medio | 2026-09-03 | tienda | sin dato | [hanhk112023-jpg/kenhlive-tv](https://github.com/hanhk112023-jpg/kenhlive-tv) |
| 619 | blili | TV | Dart | medio | 2026-09-03 | GitHub | 一个哔哩哔哩的第三方TV客户端 | [liang-coder/BLILI](https://github.com/liang-coder/BLILI) |
| 620 | 麻瓜音乐 | TV | Java | medio | 2026-09-02 | GitHub | 麻瓜音乐（Muggles Music）— 基于 boluofan/music-tv 的独立维护版：https://github.com/boluofan/music-tv | [Muggles001/muggles-music](https://github.com/Muggles001/muggles-music) |
| 621 | BooruNova | Entertainment | Dart | medio | 2026-08-31 | tienda | 📱 One app, every booru — open-source Android booru client supporting 8 engines (Flutter/Dart) | [qingzhuo-cn/boorunova](https://github.com/qingzhuo-cn/boorunova) |
| 622 | PearCinema | Entertainment | JavaScript | medio | 2026-08-30 | tienda | Your self-hosted films and TV, playable anywhere. P2P video player for Jellyfin, Emby or a plain folder. No port forwarding, no VPN, no acco… | [peerloomllc/pearcinema](https://github.com/peerloomllc/pearcinema) |
| 623 | Plumage | Entertainment | Kotlin | medio | 2026-08-30 | tienda | A smooth, safe-only art browser for e926. Features a swipe-to-collect mechanic, advanced tag filtering, and a refined, adaptive UI built wit… | [devinitelynotafurry/plumage-app](https://github.com/devinitelynotafurry/plumage-app) |
| 624 | Sukiniyaa | Entertainment | Kotlin | medio | 2026-08-30 | GitHub | An app for sukebei.nyaa.si | [Gourab0002/Sukiniyaa](https://github.com/Gourab0002/Sukiniyaa) |
| 625 | Иллюзион | TV | C | medio | 2026-08-30 | tienda | Домашний медиацентр для Android: стриминг видео напрямую с SMB-шары, Kodi-совместимая библиотека, офлайн-загрузки, Android TV | [maximredko91/illusion](https://github.com/maximredko91/illusion) |
| 626 | Home Cinema | Video Players & Editors | sin dato | medio | 2026-08-29 | tienda | sin dato | [maximredko91/HomeCinema](https://github.com/maximredko91/HomeCinema) |
| 627 | MusicFreeTV | TV | TypeScript | medio | 2026-08-28 | GitHub | A refined Android TV derivative of MusicFree with D-pad navigation and plugin compatibility. | [Lostonelzq/MusicFreeTV](https://github.com/Lostonelzq/MusicFreeTV) |
| 628 | BlueStacks TV Mode Module | TV | Java | medio | 2026-08-27 | GitHub | sin dato | [1-AlenToma/bluestacks_tv_mode_lsposed](https://github.com/1-AlenToma/bluestacks_tv_mode_lsposed) |
| 629 | MpvRx | Video Players & Editors | Kotlin | medio | 2026-08-27 | GitHub | Fork of the most Powerful, Efficient + Feature-packed media player. | [WHITE-KNIGHT5/MpvRxN](https://github.com/WHITE-KNIGHT5/MpvRxN) |
| 630 | oneAnime | Entertainment | Dart | medio | 2026-08-27 | GitHub | 一款简洁清爽无广告的看番软件。 一款带弹幕的 anime1 第三方客户端，界面符合 Material You 规范。 | [Predidit/oneAnime](https://github.com/Predidit/oneAnime) |
| 631 | Nkiri TV | Entertainment | sin dato | medio | 2026-08-25 | tienda | sin dato | [Nwokike/nkiri-tv](https://github.com/Nwokike/nkiri-tv) |
| 632 | LX Music TV | TV | Kotlin | medio | 2026-08-25 | tienda | 使用AI基于lx-music开发的Android TV版本,适配遥控器操作逻辑，在电视上播放音乐有良好体验。 | [bmizhou/lx-music-tv](https://github.com/bmizhou/lx-music-tv) |
| 633 | Pupil | Comics | sin dato | medio | 2026-08-24 | tienda | sin dato | [tom5079/Pupil](https://github.com/tom5079/Pupil) |
| 634 | 拷贝Lite | Comics | Kotlin | medio | 2026-08-23 | tienda | 拷贝漫画的第三方APP，仅提供基础功能，更多丰富功能请移步官方版本 | [fumiama/copymanga](https://github.com/fumiama/copymanga) |
| 635 | Kompact | Video Players & Editors | sin dato | medio | 2026-08-23 | tienda | sin dato | [enlace](https://git.naxod.com/luca/Kompact) |
| 636 | SourCherry | Books & Reference | Java | medio | 2026-08-23 | GitHub | Android app to open CherryTree databases | [FFDA/SourCherry](https://github.com/FFDA/SourCherry) |
| 637 | 橙子网络电视 | TV | Kotlin | medio | 2026-08-22 | GitHub | 橙子网络电视 - 手机/平板/车机/大屏 IPTV 直播播放器 (Android) | [OrangeWay520/OrangeIPTV](https://github.com/OrangeWay520/OrangeIPTV) |
| 638 | Suicang EH | Comics | Dart | medio | 2026-08-22 | GitHub | Suicang EH — 跨平台 E-Hentai / ExHentai 漫画阅读器。支持角色标签翻译、中文补全、作品收藏、账户云收藏、关注作者、离线下载与沉浸式阅读。 | [barbosaglibby41-sys/Suicang-EH](https://github.com/barbosaglibby41-sys/Suicang-EH) |
| 639 | TvHop | TV | Kotlin | medio | 2026-08-22 | GitHub | sin dato | [owen-tariq/TvRecommendationBridge](https://github.com/owen-tariq/TvRecommendationBridge) |
| 640 | ZFree Cutter | Video Players & Editors | Kotlin | medio | 2026-08-22 | GitHub | An Android app for cropping, editing, converting, and compressing videos, photos, and GIFs, featuring effects and flexible export settings. | [zmorok/zfree-cutter](https://github.com/zmorok/zfree-cutter) |
| 641 | XingBox | TV | sin dato | medio | 2026-08-21 | GitHub | XingBox 影视 - 安卓电视点播客户端 | [ciyuekl/XingBox](https://github.com/ciyuekl/XingBox) |
| 642 | Cove | TV | Kotlin | medio | 2026-08-20 | tienda | A media streaming app for Linux, Windows, macOS, Android & Android TV. Discover, track, and stream movies and TV shows - powered by TMDB met… | [coveninja/cove](https://github.com/coveninja/cove) |
| 643 | DongYuTvWeb | TV | Kotlin | medio | 2026-08-20 | GitHub | 这是一个电视浏览器项目，可以在电视上观看直播。 | [Yu2002s/DongYuTVWeb](https://github.com/Yu2002s/DongYuTVWeb) |
| 644 | Kumo | Comics | Kotlin | medio | 2026-08-20 | GitHub | A fork of Mihon with small custom changes and patches from other forks. | [nubesurrealista/Kumo](https://github.com/nubesurrealista/Kumo) ⚠archivado |
| 645 | btv | TV | Kotlin | medio | 2026-08-19 | tienda | btv 安卓 IPTV 直播播放器（手机/电视双端）：拼音搜台、多源多线路、EPG、测速、老人模式，无内置源 | [2020743996/btv](https://github.com/2020743996/btv) |
| 646 | NovelRead | Books & Reference | Kotlin | medio | 2026-08-19 | GitHub | NovelRead（阅读）是一款离线优先、注重隐私的 Android 小说阅读应用，以沉浸式、可定制的阅读体验为设计理念，融合多格式导入（TXT/EPUB/HTML/Markdown）、分页与滚动双模式、TTS 朗读、全文搜索、书签笔记与备份恢复等核心功能，为长篇小说阅读提供舒适… | [hzySerein/NovelRead](https://github.com/hzySerein/NovelRead) |
| 647 | MaxStream | Entertainment | Kotlin | medio | 2026-08-17 | tienda | Movie and Series Streaming Android Application | [chila254/maxstream](https://github.com/chila254/maxstream) |
| 648 | Rayniyomi | Entertainment | Kotlin | medio | 2026-08-15 | tienda | Free and Open source anime/manga/light novel reader. Based of aniyomi | [ryacub/rayniyomi](https://github.com/ryacub/rayniyomi) |
| 649 | WowIPTV | Video Players & Editors | Kotlin | medio | 2026-08-15 | GitHub | Lightweight Android IPTV player. Xtream Codes & M3U sources, Live TV / VOD / Series / EPG, multi-source management, bilingual zh/en UI. Jetp… | [ljd1995/WowIPTV](https://github.com/ljd1995/WowIPTV) |
| 650 | BILI | TV | sin dato | medio | 2026-08-15 | GitHub | 一个面向 Android 4.4+ 老电视盒子的 Bilibili TV 客户端学习项目，专注于 TV UI 交互、低内存环境实验以及旧版 Android 兼容性研究。 | [k1moj1s/BILI-TV](https://github.com/k1moj1s/BILI-TV) |
| 651 | Signal Desk | Entertainment | sin dato | medio | 2026-08-14 | tienda | sin dato | [QSlotus/iwara-flutter](https://github.com/QSlotus/iwara-flutter) |
| 652 | YTV | TV | Kotlin | medio | 2026-08-14 | tienda | sin dato | [blyenso-del/ytv](https://github.com/blyenso-del/ytv) |
| 653 | 微光阅 | Books & Reference | Kotlin | medio | 2026-08-14 | GitHub | sin dato | [Alumos/LumosReader](https://github.com/Alumos/LumosReader) |
| 654 | FreeView | Books & Reference | Kotlin | medio | 2026-08-13 | GitHub | A lightweight Android app that opens and displays Freedium pages (unofficial Medium article viewer) using WebView. | [roufsyed/FreeView](https://github.com/roufsyed/FreeView) |
| 655 | Veil | Entertainment | Dart | medio | 2026-08-13 | GitHub | Veil — minimalist Android streaming aggregator. TMDB metadata + self-hosted cinepro-org/core (OMSS) resolver + ExoPlayer playback. | [dikshadamahe/veil-android](https://github.com/dikshadamahe/veil-android) |
| 656 | APP Info TV | TV | Java | medio | 2026-08-12 | GitHub | AppInfo | [FlutterGenerator/AppInfo](https://github.com/FlutterGenerator/AppInfo) |
| 657 | nhappandroid | Comics | TypeScript | medio | 2026-08-11 | GitHub | nhentai app is a modern and lightweight android and pc client for nhentai | [e18lab/NHApp](https://github.com/e18lab/NHApp) |
| 658 | TV直播 | TV | Kotlin | medio | 2026-08-10 | GitHub | sin dato | [afeimod/TVlive](https://github.com/afeimod/TVlive) |
| 659 | Lightning Launcher+ | TV | Java | medio | 2026-08-10 | GitHub | App launcher for Meta Quest and Android TV. 🎉 700K+ Downloads | [threethan/LightningLauncher](https://github.com/threethan/LightningLauncher) |
| 660 | Shadowsocks | TV | Kotlin | medio | 2026-08-09 | GitHub | A shadowsocks client for Android | [shadowsocks/shadowsocks-android](https://github.com/shadowsocks/shadowsocks-android) |
| 661 | EhViewer | Entertainment | Java | medio | 2026-08-08 | GitHub | A Modified Unofficial E-Hentai Application for Android | [exzhawk/EhViewer](https://github.com/exzhawk/EhViewer) |
| 662 | Sashimi | Entertainment | Kotlin | medio | 2026-08-08 | tienda | Sashimi for Android: native Jellyfin client for phones and tablets (Kotlin, Compose) | [bitstorm-labs/sashimi-android](https://github.com/bitstorm-labs/sashimi-android) |
| 663 | Aniwave | Entertainment | sin dato | medio | 2026-08-07 | tienda | sin dato | [jacj90021-sys/AniwaveStream](https://github.com/jacj90021-sys/AniwaveStream) |
| 664 | NoctPlayer | Video Players & Editors | Kotlin | medio | 2026-08-06 | GitHub | sin dato | [FDzaki-dev/NoctPlayer](https://github.com/FDzaki-dev/NoctPlayer) |
| 665 | Homestuck Collection | Comics | Kotlin | medio | 2026-08-05 | GitHub | The Unofficial Homestuck Collection on Android. | [ltnkrieg/homestuck-collection-android](https://github.com/ltnkrieg/homestuck-collection-android) |
| 666 | Odysee | Entertainment | Kotlin | medio | 2026-08-05 | GitHub | The Odysee Android app with wallet functionality | [OdyseeTeam/odysee-android](https://github.com/OdyseeTeam/odysee-android) |
| 667 | Anikin | Comics | Dart | medio | 2026-08-05 | GitHub | A multi-platform app to stream/download videos. | [jerry08/Anikin](https://github.com/jerry08/Anikin) |
| 668 | AniStream | Comics | Dart | medio | 2026-08-05 | GitHub | A multi-platform app to stream/download videos. | [jerry08/Anikin](https://github.com/jerry08/Anikin) |
| 669 | Taison | Comics | Kotlin | medio | 2026-08-02 | GitHub | Free and open source manga reader for Android | [Gent8/Taison](https://github.com/Gent8/Taison) ⚠archivado |
| 670 | Streaming TV | TV | Java | medio | 2026-08-02 | GitHub | A simple app to watch webTV on Fire TV | [alessiomanai/StreamingTV](https://github.com/alessiomanai/StreamingTV) |
| 671 | 阅读 | Books & Reference | Kotlin | medio | 2026-08-01 | GitHub | 阅读Sigma是legado的继承，保持开源免费，延续开源精神。 | [Luoyacheng/legado](https://github.com/Luoyacheng/legado) |
| 672 | SongTube | Entertainment | Dart | medio | 2026-08-01 | GitHub | Simple & Beautiful App (Tool) made in Flutter to Download Media from YouTube | [SongTube/SongTube-App](https://github.com/SongTube/SongTube-App) |
| 673 | VideLibri | Books & Reference | HTML | medio | 2026-08-01 | tienda | :books: Cross-platform library client to automate any OPAC and library catalog from your local device, e.g. for renewing of borrowed books o… | [benibela/videlibri](https://github.com/benibela/videlibri) |
| 674 | Sobuu | Books & Reference | sin dato | medio | 2026-08-01 | tienda | sin dato | [enlace](https://gitlab.com/sobuu/sobuu) |
| 675 | PocketDhamma | Books & Reference | Dart | medio | 2026-08-01 | tienda | A mobile app for the Dhammapada. | [s4nj1th/pocket-dhamma](https://github.com/s4nj1th/pocket-dhamma) |
| 676 | Self.Tube | Entertainment | sin dato | medio | 2026-08-01 | tienda | sin dato | [enlace](https://codeberg.org/WreckingBANG/Self.Tube) |
| 677 | TachiyomiS97 | Comics | Kotlin | medio | 2026-08-01 | GitHub | Free and open source manga reader for Android. A faster version of Tachiyomi | [Saud-97/TachiyomiS97](https://github.com/Saud-97/TachiyomiS97) |
| 678 | UPnP Explorer | Video Players & Editors | Dart | medio | 2026-07-31 | GitHub | Flutter app to detect and control UPnP devices on a network. | [huffSamuel/upnp_explorer](https://github.com/huffSamuel/upnp_explorer) |
| 679 | Anilili | Entertainment | sin dato | medio | 2026-07-30 | tienda | sin dato | [kompoti121/anilili](https://github.com/kompoti121/anilili) |
| 680 | YouTube | TV | Java | medio | 2026-07-29 | GitHub | 免費兒童幼兒頻道管理youtube 播放apk。安卓TV盒子遙控器操作版；APP直接透過YT或BILIBILI頻道管理限制可以觀看的影片內容。 | [fekilooo/kidytlocktv](https://github.com/fekilooo/kidytlocktv) |
| 681 | Bare Launcher | TV | Java | medio | 2026-07-29 | GitHub | Minimal, fast and privacy-focused Android TV launcher with no ads, no telemetry and lightweight performance. | [f102mithunysypdlcjr-pixel/BareLauncherv3](https://github.com/f102mithunysypdlcjr-pixel/BareLauncherv3) |
| 682 | RNutz Nuvio | Entertainment | sin dato | medio | 2026-07-27 | tienda | sin dato | [lucidconviction/NuvioMobile](https://github.com/lucidconviction/NuvioMobile) |
| 683 | Anifuri | Comics | TypeScript | medio | 2026-07-26 | GitHub | A free anime streaming app - No ads. | [pratham-jaiswal/anifuri](https://github.com/pratham-jaiswal/anifuri) ⚠archivado |
| 684 | Sanin | TV | sin dato | medio | 2026-07-25 | tienda | sin dato | [Shippun/sanin](https://github.com/Shippun/sanin) |
| 685 | Aulama TV | TV | Kotlin | medio | 2026-07-23 | tienda | Aulama TV for Android TV, Google TV and Android: smart route selection, EPG and Aulama ID sync. | [siumiu1968/mytv-tv-origpatch](https://github.com/siumiu1968/mytv-tv-origpatch) |
| 686 | ForbendLauncher | TV | Kotlin | medio | 2026-07-22 | GitHub | Fork's Fork of Leanback - Migrated all java parts, and removed legacy OpenWeather, GMS and Firebase deps | [mlm-games/ForbendLauncher](https://github.com/mlm-games/ForbendLauncher) |
| 687 | BiliTV Native | TV | Kotlin | medio | 2026-07-22 | GitHub | BiliTVNative | [Hyper-Beast/BiliTVNative](https://github.com/Hyper-Beast/BiliTVNative) |
| 688 | Baca | Books & Reference | JavaScript | medio | 2026-07-21 | GitHub | A privacy-first, local e-book reader built with Material 3 Expressive design | [dyunayuna90-bit/baca.](https://github.com/dyunayuna90-bit/baca.) |
| 689 | PanGalacticMonkey | TV | Java | medio | 2026-07-20 | GitHub | PanGalactic Monkey is a full-featured, remote-control-friendly web browser that supports Userscripts and Firefox extensions designed from th… | [PDFMerger2025/PanGalacticMonkey](https://github.com/PDFMerger2025/PanGalacticMonkey) |
| 690 | NeoQN-Extension-Template | Books & Reference | Kotlin | medio | 2026-07-20 | GitHub | Android app for downloading and reading novels. | [Shadyteal2/QuickNovel-Enhanced](https://github.com/Shadyteal2/QuickNovel-Enhanced) |
| 691 | NeoQN | Books & Reference | Kotlin | medio | 2026-07-20 | GitHub | Android app for downloading and reading novels. | [Shadyteal2/QuickNovel-Enhanced](https://github.com/Shadyteal2/QuickNovel-Enhanced) |
| 692 | bbspace | Entertainment | Kotlin | medio | 2026-07-18 | tienda | 欢迎来到 bb 空间，这是一个简洁、原生、高颜值、高性能的第三方b站客户端，充满了麻辣与鲜香 | [naaammme/bbspace](https://github.com/naaammme/bbspace) |
| 693 | Podder | Entertainment | Kotlin | medio | 2026-07-16 | GitHub | Open-source Android podcast auto-archiver — subscribe to RSS feeds and auto-download new episodes in the background. Built-in player, qualit… | [AMREESHAYS/Podder](https://github.com/AMREESHAYS/Podder) |
| 694 | EhViewer | Entertainment | sin dato | medio | 2026-07-15 | tienda | sin dato | [FooIbar/EhViewer](https://github.com/FooIbar/EhViewer) |
| 695 | TV Randshow | Entertainment | Dart | medio | 2026-07-14 | GitHub | App to choose a random TV show episode - Made with #Flutter | [deandreamatias/tv-randshow](https://github.com/deandreamatias/tv-randshow) ⚠archivado |
| 696 | DroidPlay | Video Players & Editors | Java | medio | 2026-07-12 | GitHub | AirPlay (version 1) client for Android | [warren-bank/Android-AirPlay-Client](https://github.com/warren-bank/Android-AirPlay-Client) |
| 697 | 柠檬TV | TV | Kotlin | medio | 2026-07-11 | GitHub | 播放NAS webdav网盘 影视剧集 TV播放器 | [jia070310/lomenTV-VDS](https://github.com/jia070310/lomenTV-VDS) |
| 698 | PlayTorrio | Entertainment | sin dato | medio | 2026-07-08 | tienda | sin dato | [ayman708-UX/PlayTorrioV2](https://github.com/ayman708-UX/PlayTorrioV2) |
| 699 | PlayTorrio TV | TV | sin dato | medio | 2026-07-08 | tienda | sin dato | [ayman708-UX/PlayTorrioTVKT](https://github.com/ayman708-UX/PlayTorrioTVKT) |
| 700 | HDRezka | Entertainment | sin dato | medio | 2026-07-08 | tienda | sin dato | [enlace](https://codeberg.org/rezkatv/app/) |
| 701 | Tubular | Entertainment | Java | medio | 2026-07-07 | GitHub | A fork of NewPipe that implements SponsorBlock and ReturnYouTubeDislike. | [polymorphicshade/Tubular](https://github.com/polymorphicshade/Tubular) ⚠archivado |
| 702 | YouTroc | Entertainment | Kotlin | medio | 2026-07-06 | GitHub | Cliente open-source de YouTube para Android TV, sin anuncios por construcción. Kotlin · Clean/Hexagonal Architecture · Compose for TV · Medi… | [jatroconis/YouTroc](https://github.com/jatroconis/YouTroc) |
| 703 | garlic-player | Video Players & Editors | C++ | medio | 2026-07-04 | tienda | Digital Signage Software - Media Player based on SMIL | [sagiadinos/garlic-player](https://github.com/sagiadinos/garlic-player) |
| 704 | tiefprompt | Video Players & Editors | Dart | medio | 2026-07-01 | tienda | An extraordinarily simple teleprompter app | [tiefseetauchner/tiefprompt](https://github.com/tiefseetauchner/tiefprompt) |
| 705 | Live TV | TV | Kotlin | medio | 2026-06-30 | GitHub | An Android TV Guide I created for personal use on my Google Streamer - UK. | [johnfourty-40/AndroidLiveTVGuideUK](https://github.com/johnfourty-40/AndroidLiveTVGuideUK) |
| 706 | Mihon DS | Comics | Kotlin | medio | 2026-06-30 | GitHub | A specialized fork of Mihon optimized for devices with secondary physical displays (like the AYN Thor, AYANEO Flip DS, and external monitors… | [mis0suppe/mihon-ds](https://github.com/mis0suppe/mihon-ds) |
| 707 | NyanTV | Comics | Kotlin | medio | 2026-06-28 | GitHub | An Open Source app for Tracking Anime via AniList & MyAnimeList or Shows and Movies via Simkl on Android TVs. Made with Jetpack Compose. | [NyanTV/NyanTV](https://github.com/NyanTV/NyanTV) |
| 708 | Minimalist Icon Pack | TV | sin dato | medio | 2026-06-27 | GitHub | Minimalist Projectivy icon pack | [hqn-scl/android-tv-minimalist-icon-pack](https://github.com/hqn-scl/android-tv-minimalist-icon-pack) |
| 709 | Sheepy Horn | Entertainment | Kotlin | medio | 2026-06-27 | GitHub | sin dato | [mendhak/SheepyHorn](https://github.com/mendhak/SheepyHorn) |
| 710 | Live Radio Karaoke | Entertainment | Kotlin | medio | 2026-06-27 | tienda | On-device live radio transcription with karaoke highlighting, summaries & translation — native Android port for F-Droid (sherpa-onnx ASR + l… | [vieenrose/live-radio-karaoke-android](https://github.com/vieenrose/live-radio-karaoke-android) |
| 711 | Hikari | Comics | sin dato | medio | 2026-06-27 | tienda | sin dato | [LeverTeam/hikari](https://github.com/LeverTeam/hikari) |
| 712 | bchan | Comics | Kotlin | medio | 2026-06-26 | tienda | Free and open-source manga & comic reader for Android — a streamlined fork of TachiyomiSY/Mihon | [geograms/bchan](https://github.com/geograms/bchan) |
| 713 | IPTV | TV | Dart | medio | 2026-06-24 | GitHub | Watch 500+ live india TV channels with IPTV Android Application | [kananinirav/Indian-IPTV-App](https://github.com/kananinirav/Indian-IPTV-App) |
| 714 | SeleneTV | TV | sin dato | medio | 2026-06-22 | GitHub | 以 MoonTV v100 版本 / Helios 为后端的 Android TV 客户端，针对遥控器设备优化 | [MoonTechLab/Selene-TV](https://github.com/MoonTechLab/Selene-TV) |
| 715 | Media Collection | Entertainment | C | medio | 2026-06-20 | GitHub | Media Collection Android Project | [ReneArentz/net.forestany.mediacollection](https://github.com/ReneArentz/net.forestany.mediacollection) |
| 716 | NeoBV | TV | Kotlin | medio | 2026-06-19 | GitHub | 支持触屏、投屏、直播、sponsorblock、双语字幕、AI同声翻译、评论、弹幕过滤以及widewine | [b1ackmarket/NeoBV](https://github.com/b1ackmarket/NeoBV) |
| 717 | Videos | Video Players & Editors | sin dato | medio | 2026-06-15 | tienda | sin dato | [infinitycode-dev/InfinityVideoPlayer](https://github.com/infinitycode-dev/InfinityVideoPlayer) |
| 718 | pansy | Entertainment | Dart | medio | 2026-06-15 | GitHub | A illustration client. (PIXIV) build with flutter and rust | [niuhuan/pansy](https://github.com/niuhuan/pansy) |
| 719 | QuandoInTV | Entertainment | Kotlin | medio | 2026-06-14 | GitHub | QuandoInTV è un'app che consente di non perdere la messa in onda di programmi, film o serie TV. Compatibile da Android 7.0 (Nougat) in poi. | [Messina-Agata/QuandoInTV](https://github.com/Messina-Agata/QuandoInTV) |
| 720 | Stream | Entertainment | Kotlin | medio | 2026-06-13 | GitHub | Modern Android streaming app for movies and TV shows | [TheBlissless/stream](https://github.com/TheBlissless/stream) ⚠archivado |
| 721 | MPDL | Entertainment | sin dato | medio | 2026-06-12 | tienda | sin dato | [DevLARLEY/mpdl (Read-only) https:](https://github.com/DevLARLEY/mpdl (Read-only) https:) |
| 722 | HyperFlatSender | TV | Kotlin | medio | 2026-06-10 | GitHub | Android TV app that captures the screen via MediaProjection and streams scaled-down frames to a Hyperion/HyperHDR ambient-lighting server — … | [Uroshino/HyperFlatSender](https://github.com/Uroshino/HyperFlatSender) |
| 723 | TV Auto | TV | Java | medio | 2026-06-10 | GitHub | TV Auto 是一款使用 WebView 的轻量级电视直播软件。操作超级简单，将网络视频直播资源整合为频道列表，在 Android TV、手机和平板上提供一致的沉浸式播放体验。 | [ymlyyy/TVAuto](https://github.com/ymlyyy/TVAuto) |
| 724 | 红宝书 | Books & Reference | Kotlin | medio | 2026-06-07 | GitHub | 基于 CosyVoice 的语音克隆电子书架 | [ceasarXuu/Hongbaoshu](https://github.com/ceasarXuu/Hongbaoshu) |
| 725 | Stremio Channels | TV | Kotlin | medio | 2026-06-06 | GitHub | Brings TMDB-powered movie and TV rows to your Android TV home screen or launcher. | [tedbigham/StremioChannels](https://github.com/tedbigham/StremioChannels) |
| 726 | Rays | Comics | Kotlin | medio | 2026-06-06 | GitHub | 🥰 A tool to record, search and manage stickers / meme on your phone. ⭐️ Star to support our work! | [SkyD666/Rays-Android](https://github.com/SkyD666/Rays-Android) |
| 727 | P2Play | Entertainment | sin dato | medio | 2026-06-05 | tienda | sin dato | [enlace](https://gitlab.com/agosto182/p2play) |
| 728 | Quire | Books & Reference | Python | medio | 2026-06-03 | tienda | Self-hosted EPUB reading stack: native Android reader (Quire) + FastAPI sync server (opds-sync), backed by calibre-web. No telemetry, no clo… | [vitofico/quire](https://github.com/vitofico/quire) |
| 729 | HaKa Comic | Comics | Dart | medio | 2026-06-01 | tienda | 哔咔漫画(PicACG/Bika/Pica)第三方跨平台客户端，清爽无广告 | [raoxwup/haka_comic](https://github.com/raoxwup/haka_comic) |
| 730 | AnimePahe TV | Comics | sin dato | medio | 2026-05-30 | tienda | sin dato | [Nwokike/animepahe-tv](https://github.com/Nwokike/animepahe-tv) |
| 731 | Animius | TV | Kotlin | medio | 2026-05-29 | GitHub | 一个简洁的播放动漫的App，支持弹幕，多数据源等，使用Jetpack Compose进行开发 | [lanlinju/Animius](https://github.com/lanlinju/Animius) |
| 732 | Sozo Read | Books & Reference | Dart | medio | 2026-05-29 | GitHub | Sozo-Read Manga,Novel etc... Multiple sources, offline downloads, cloud sync. | [Spyou/Sozo-Read](https://github.com/Spyou/Sozo-Read) |
| 733 | Anime | Entertainment | Kotlin | medio | 2026-05-29 | GitHub | 一个简洁的播放动漫的App，支持弹幕，多数据源等，使用Jetpack Compose进行开发 | [lanlinju/Anime](https://github.com/lanlinju/Anime) |
| 734 | AL-chan | Entertainment | Kotlin | medio | 2026-05-29 | GitHub | Unofficial Android client for AniList, a place where you can track Anime and Manga. | [zend10/AL-chan](https://github.com/zend10/AL-chan) |
| 735 | LibreTune | Entertainment | Kotlin | medio | 2026-05-27 | tienda | LibreTune is an alternative frontend for YouTube Music, with a focus on user privacy. | [acoluzzi/libre-tune](https://github.com/acoluzzi/libre-tune) |
| 736 | Legado | Books & Reference | Kotlin | medio | 2026-05-27 | GitHub | Legado 3.0 Book Reader with powerful controls & full functions❤️阅读3.0, 阅读是一款可以自定义来源阅读网络内容的工具，为广大网络文学爱好者提供一种方便、快捷舒适的试读体验。 | [gedoor/legado](https://github.com/gedoor/legado) |
| 737 | Atahon | Comics | TypeScript | medio | 2026-05-24 | GitHub | A modern manga reader for Android — Tachiyomi-compatible extensions, powerful reader, offline-first. | [diogorainhalopes/atahon](https://github.com/diogorainhalopes/atahon) |
| 738 | MoviesBox | Entertainment | Java | medio | 2026-05-24 | GitHub | 使用jsoup爬取一些影视网站数据内容编写的第三方应用。 | [670848654/MoviesBox](https://github.com/670848654/MoviesBox) |
| 739 | Kantan | Books & Reference | Kotlin | medio | 2026-05-21 | GitHub | Kantan is an open-source Japanese dictionary and learning tool for Android | [mariinkys/kantan](https://github.com/mariinkys/kantan) ⚠archivado |
| 740 | streamed | Entertainment | TypeScript | medio | 2026-05-21 | GitHub | The Ultimate ALL-IN-ONE Streaming App (Movies, TV Shows & Hi-Fi Music) | [chandradev28/streamed.app](https://github.com/chandradev28/streamed.app) |
| 741 | WaveStream | TV | sin dato | medio | 2026-05-20 | GitHub | sin dato | [annierane/ws-releases](https://github.com/annierane/ws-releases) |
| 742 | WayTube | Entertainment | Kotlin | medio | 2026-05-20 | GitHub | A distraction-free YouTube client for Android, built with Jetpack Compose. | [sinatoe/waytube](https://github.com/sinatoe/waytube) ⚠archivado |
| 743 | AnimeTadka | Entertainment | sin dato | medio | 2026-05-15 | tienda | sin dato | [enlace](https://animetadka.com/app/) |
| 744 | 91学院 | TV | sin dato | medio | 2026-05-13 | tienda | sin dato | [enlace](https://www.123pan.com/s/Dsqljv-A2iHh.html) |
| 745 | Animedia | Entertainment | sin dato | medio | 2026-05-11 | tienda | sin dato | [kevinriverrrr-sudo/Animedia-Android](https://github.com/kevinriverrrr-sudo/Animedia-Android) |
| 746 | Projectivy Wallpaper : Overflight | TV | Kotlin | medio | 2026-05-10 | tienda | sin dato | [spocky/projectivy-plugin-wallpaper-overflight](https://github.com/spocky/projectivy-plugin-wallpaper-overflight) |
| 747 | Projectivy Wallpaper : Photo of the Day | TV | Kotlin | medio | 2026-05-10 | tienda | sin dato | [spocky/projectivy-plugin-wallpaper-bingwallpaper](https://github.com/spocky/projectivy-plugin-wallpaper-bingwallpaper) |
| 748 | readIt | Books & Reference | sin dato | medio | 2026-05-09 | tienda | sin dato | [AndreasME53/ReadIT](https://github.com/AndreasME53/ReadIT) |
| 749 | Novery | Comics | Kotlin | medio | 2026-05-03 | GitHub | A modern Android novel reader with multi-source support, TTS, and offline reading | [1Finn2me/Novery](https://github.com/1Finn2me/Novery) |
| 750 | Ютуп | Video Players & Editors | C | medio | 2026-05-02 | GitHub | Android YouTube client with built-in DPI bypass via ByeDPI | [frethernet/yutup](https://github.com/frethernet/yutup) |
| 751 | AniLiberty | TV | Kotlin | medio | 2026-04-29 | tienda | android app source code | [anilibria/anilibria-app](https://github.com/anilibria/anilibria-app) |
| 752 | Gelbooru | Entertainment | Kotlin | medio | 2026-04-28 | GitHub | Native Android Booru Client - Kotlin/Jetpack Compose with Tactile Minimalism UI | [VenInDays/GelbooruClient](https://github.com/VenInDays/GelbooruClient) |
| 753 | AniLiberty Lite | TV | Kotlin | medio | 2026-04-28 | tienda | android app source code | [anilibria/anilibria-app](https://github.com/anilibria/anilibria-app) |
| 754 | 京墨文库 | Books & Reference | Kotlin | medio | 2026-04-27 | tienda | 『京墨』开源的中华文化阅读 APP，诗（词）文（名句）、汉字、成语、词语、歇后语、绕口令、传统节日、传统色、节气、人物等。 | [hefengbao/jingmo](https://github.com/hefengbao/jingmo) |
| 755 | Kafka | Books & Reference | Kotlin | medio | 2026-04-20 | GitHub | Read, play, and download millions of books; served by archive.org. | [vipulyaara/Kafka](https://github.com/vipulyaara/Kafka) |
| 756 | FloraFilm | Entertainment | Java | medio | 2026-04-19 | GitHub | sin dato | [varnavsky07rus/FloraFilmV2](https://github.com/varnavsky07rus/FloraFilmV2) |
| 757 | NewPipe SponsorBlock | Entertainment | sin dato | medio | 2026-04-15 | tienda | sin dato | [enlace](https://git.ptr.moe/baalajimaestro/NewPipe) |
| 758 | قاموس شِنجِكاي | Books & Reference | Kotlin | medio | 2026-04-14 | tienda | Offline Japanese and Arabic dictionary for Android, with fast search, detailed entries, bookmarks, history, Yomitan format support, and Anki… | [obj44/shinjikai](https://github.com/obj44/shinjikai) |
| 759 | Koodo Reader | Books & Reference | JavaScript | medio | 2026-04-13 | tienda | A modern ebook manager and reader with sync and backup capacities for Windows, macOS, Linux, Android, iOS and Web | [koodo-reader/koodo-reader](https://github.com/koodo-reader/koodo-reader) |
| 760 | Astronia | Video Players & Editors | Kotlin | medio | 2026-04-10 | GitHub | Astronia is a lightweight and modern M3U8 video player for Android. | [antoniegil/Astronia](https://github.com/antoniegil/Astronia) |
| 761 | LearnTube | Entertainment | Java | medio | 2026-04-10 | GitHub | A libre lightweight streaming front-end for Android focused on learning. | [akshvaishnav21/LearnTube](https://github.com/akshvaishnav21/LearnTube) |
| 762 | Soma | Books & Reference | sin dato | medio | 2026-04-08 | tienda | sin dato | [you0ssef/SomaApp](https://github.com/you0ssef/SomaApp) |
| 763 | Noted | Entertainment | Dart | medio | 2026-04-08 | tienda | A simple and minimalist tracker app for all your entertainment. | [3slam11/noted](https://github.com/3slam11/noted) |
| 764 | Lumera | TV | Kotlin | medio | 2026-04-08 | GitHub | Android TV streaming app for Stremio addons | [LumeraD3v/Lumera](https://github.com/LumeraD3v/Lumera) |
| 765 | Yomihon | Comics | Kotlin | medio | 2026-04-07 | tienda | Free and open source manga reader for Android - now with OCR (text recognition) | [yomihon/yomihon](https://github.com/yomihon/yomihon) |
| 766 | Breadboard | Entertainment | Kotlin | medio | 2026-04-07 | tienda | An artwork discovery and searching app for Android. | [breadboardapp/breadboard](https://github.com/breadboardapp/breadboard) |
| 767 | Псалтырь | Books & Reference | sin dato | medio | 2026-04-06 | tienda | sin dato | [kostya29/Psaltir](https://github.com/kostya29/Psaltir) |
| 768 | Projectivy Icon Pack | TV | sin dato | medio | 2026-04-05 | GitHub | Custom made icon pack for projectivy launcher | [SicMundus86/ProjectivyIconPack](https://github.com/SicMundus86/ProjectivyIconPack) |
| 769 | Fishtank | Entertainment | Kotlin | medio | 2026-04-05 | tienda | A basic app for watching Fishtank.live on Android TV / Fire TV (unofficial). | [barrettotte/fishtank-android-tv](https://github.com/barrettotte/fishtank-android-tv) |
| 770 | venera | Comics | Dart | medio | 2026-04-05 | GitHub | A comic app | [venera-app/venera](https://github.com/venera-app/venera) ⚠archivado |
| 771 | Ranobe | Books & Reference | Java | medio | 2026-04-01 | tienda | A simple extensible light novel reader | [ranobe-org/ranobe](https://github.com/ranobe-org/ranobe) |
| 772 | Snoozy | TV | sin dato | medio | 2026-03-30 | GitHub | Snoopy screensavers on your Android TV and Google TV. | [avadhesh18/Snoozy](https://github.com/avadhesh18/Snoozy) |
| 773 | Archive Dive | Video Players & Editors | sin dato | medio | 2026-03-28 | GitHub | Infinite Scroll TikTok-Styled Android App for Internet Archive Video Content | [imzacksong/Archive-Dive](https://github.com/imzacksong/Archive-Dive) |
| 774 | FreakManga | Entertainment | Java | medio | 2026-03-28 | GitHub | youkoso, sinners-tachi! which hell would you like to go to? 🙂 | [Abealkindy/FreakMangaBrandNew](https://github.com/Abealkindy/FreakMangaBrandNew) |
| 775 | Animeko | Entertainment | Kotlin | medio | 2026-03-27 | tienda | 集找番、追番、看番的一站式弹幕追番平台，云收藏同步 (Bangumi)，离线缓存，BitTorrent，弹幕云过滤。100% Kotlin/Compose Multiplatform | [open-ani/animeko](https://github.com/open-ani/animeko) |
| 776 | 小猫影视 | Video Players & Editors | TypeScript | medio | 2026-03-27 | GitHub | 小猫影视是一款全平台的影视播放器, 支持 VOD/JS 扩展源 | [waifu-project/movie?tab=readme-ov-file](https://github.com/waifu-project/movie?tab=readme-ov-file) |
| 777 | Zenith TV+ | Entertainment | Kotlin | medio | 2026-03-22 | GitHub | A lightweight (<5 MB) Android TV app with a clean interface. Fully open-source and no ads, designed for easy and fast streaming. | [4texas4/Zenith-TV](https://github.com/4texas4/Zenith-TV) |
| 778 | T9 Remote | TV | Kotlin | medio | 2026-03-20 | GitHub | An Android TV app that lets you type using your remote control's number pad, just like a classic flip phone keyboard. | [Vicioware/T9-Remote](https://github.com/Vicioware/T9-Remote) |
| 779 | AlexTV | TV | Kotlin | medio | 2026-03-20 | GitHub | Android TV WebView app - ALEX media browser | [lunatestus/ALEX-TV](https://github.com/lunatestus/ALEX-TV) |
| 780 | Anthology | Books & Reference | Svelte | medio | 2026-03-19 | GitHub | Sleek ebook reader app for Android. | [nikhilmwarrier/anthology](https://github.com/nikhilmwarrier/anthology) |
| 781 | Enigma Bridge | TV | Kotlin | medio | 2026-03-16 | GitHub | Enigma Bridge is a plugin for the TV-Browser app to quickly schedule a recording on your Enigma2 device via context menu. | [Legandy/EnigmaBridge](https://github.com/Legandy/EnigmaBridge) |
| 782 | Heicos | Comics | Kotlin | medio | 2026-03-15 | GitHub | Android app-parser for hentai-cosplay-xxx.com | [JorikDura/Heicos](https://github.com/JorikDura/Heicos) |
| 783 | Flixorent | TV | Kotlin | medio | 2026-03-12 | GitHub | A native, ad-free Android & TV media manager for Debrid services. Stream in 4K with Real-Debrid, TorBox, and AllDebrid, or use the built-in … | [Hashaleen420/Flixorent](https://github.com/Hashaleen420/Flixorent) |
| 784 | Android TV File Server | TV | Kotlin | medio | 2026-03-08 | tienda | android tv file server for file upload and apk installation, no adb needed anymore. | [cxfcxf/fbs](https://github.com/cxfcxf/fbs) |
| 785 | ProjectM Visualizer | TV | Python | medio | 2026-03-08 | tienda | ProjectM Android is a music visualizer for phones and TV's. Based on unreleased projectM 4.2 master, the engine combines upstream fixes with… | [johnneerdael/projectm-android-tv](https://github.com/johnneerdael/projectm-android-tv) |
| 786 | DashScreen | TV | sin dato | medio | 2026-03-08 | tienda | sin dato | [enlace](https://github-store.org/app?repo=DedBash/AndroidTV-WebAPP) |
| 787 | HMoegirl.cyou | Entertainment | Kotlin | medio | 2026-03-07 | GitHub | sin dato | [HmoegirlCyou/Moegirl-plus-native](https://github.com/HmoegirlCyou/Moegirl-plus-native) |
| 788 | HDRezka Custom | Entertainment | Kotlin | medio | 2026-03-07 | GitHub | HDRezka Custom - минимальное легковесное приложение для просмотра контента с сервиса HDRezka | [CustomPhase/HDRC](https://github.com/CustomPhase/HDRC) |
| 789 | EchoTV | Entertainment | Dart | medio | 2026-03-05 | GitHub | 🎉 极致纯净的 Zen-iOS 风格全平台影视聚合客户端 | [hoowhoami/EchoTV](https://github.com/hoowhoami/EchoTV) ⚠archivado |
| 790 | Azari | Entertainment | Dart | medio | 2026-03-05 | GitHub | Booru client | [TheBigLettuce/azari](https://github.com/TheBigLettuce/azari) |
| 791 | Logline | Entertainment | Kotlin | medio | 2026-03-03 | GitHub | An Android Open Source Movie App | [Patch4Code/Logline](https://github.com/Patch4Code/Logline) |
| 792 | Live Screensaver | TV | Kotlin | medio | 2026-03-02 | tienda | sin dato | [hauxir/androidtv-live-screensaver](https://github.com/hauxir/androidtv-live-screensaver) |
| 793 | Kura | Comics | Kotlin | medio | 2026-02-28 | GitHub | 蔵 Kura: A modern, native Android client for Kemono | [AntarcDev/Kura](https://github.com/AntarcDev/Kura) ⚠archivado |
| 794 | Kotatsu | Comics | Kotlin | medio | 2026-02-26 | GitHub | Manga reader for Android | [vtorres-t/Kotardo](https://github.com/vtorres-t/Kotardo) |
| 795 | Movie Library | Entertainment | sin dato | medio | 2026-02-26 | tienda | sin dato | [mihan92/movie_library](https://github.com/mihan92/movie_library) |
| 796 | Unmcrawesome | Video Players & Editors | sin dato | medio | 2026-02-23 | tienda | sin dato | [EkinStrop/Unmcrawesome-Releases](https://github.com/EkinStrop/Unmcrawesome-Releases) |
| 797 | Manga Samurai | Books & Reference | sin dato | medio | 2026-02-22 | tienda | sin dato | [PierrotTheCat/MangaSamurai2](https://github.com/PierrotTheCat/MangaSamurai2) |
| 798 | Hikari Novel | Books & Reference | Kotlin | medio | 2026-02-22 | GitHub | 第三方轻小说文库app | [15dd/wenku8reader](https://github.com/15dd/wenku8reader) ⚠archivado |
| 799 | 轻小说文库 | Entertainment | Kotlin | medio | 2026-02-22 | GitHub | 第三方轻小说文库app | [15dd/wenku8reader](https://github.com/15dd/wenku8reader) ⚠archivado |
| 800 | libretv_app | TV | sin dato | medio | 2026-02-15 | tienda | sin dato | [laopaoer-wallet/DTV](https://github.com/laopaoer-wallet/DTV) |
| 801 | LeanKeyboard | TV | Java | medio | 2026-02-12 | GitHub | Keyboard for Android TV devices (set-top-boxes, TVs etc) | [yuliskov/LeanKeyboard](https://github.com/yuliskov/LeanKeyboard) |
| 802 | TV Background Suite | TV | Kotlin | medio | 2026-02-11 | tienda | A Wallpaper Provider Plugin for Projectivy Launcher on Android TV. Connects to the self-hosted TV Background Suite to display dynamic movie … | [z9m/projectivy-tvbgsuite-plugin](https://github.com/z9m/projectivy-tvbgsuite-plugin) |
| 803 | StreamVerSea | Entertainment | sin dato | medio | 2026-02-07 | tienda | sin dato | [StreamVerSea/StreamVerSea-Releases](https://github.com/StreamVerSea/StreamVerSea-Releases) |
| 804 | WaifuBoard | Comics | sin dato | medio | 2026-01-31 | tienda | sin dato | [enlace](https://git.waifuboard.app/ItsSkaiya/WaifuBoard) |
| 805 | MSM | Entertainment | Dart | medio | 2026-01-26 | GitHub | All in one manager for your media server | [prinzpiuz/MSM](https://github.com/prinzpiuz/MSM) |
| 806 | DUNE | TV | Kotlin | medio | 2026-01-21 | GitHub | Dune is a Jellyfin Android tv Client | [Sam42a/DUNE](https://github.com/Sam42a/DUNE) ⚠archivado |
| 807 | ShareMyBook | Books & Reference | Kotlin | medio | 2026-01-20 | GitHub | ShareMyBook est une application Android de partage de livres (projet ENSSAT) | [lewis8512/share-my-book-android-enssat](https://github.com/lewis8512/share-my-book-android-enssat) |
| 808 | Openlib | Books & Reference | Dart | medio | 2026-01-18 | GitHub | An Open source app to download and read books from shadow library (Anna’s Archive) | [dstark5/Openlib](https://github.com/dstark5/Openlib) |
| 809 | jasmine | Entertainment | sin dato | medio | 2026-01-13 | GitHub | sin dato | [niuhuan/jasmine](https://github.com/niuhuan/jasmine) |
| 810 | Awery | Comics | Kotlin | medio | 2026-01-13 | GitHub | A mobile app for watching Anime, Movies and TV series based on Dantotsu, which is based on Saikou. | [MrBoomDeveloper/Awery](https://github.com/MrBoomDeveloper/Awery) |
| 811 | Streamify | Entertainment | JavaScript | medio | 2026-01-11 | GitHub | A movie/webseries native app. Click the link below to download the app for android | [Dhruvil2511/Streamify](https://github.com/Dhruvil2511/Streamify) |
| 812 | PsTube | Entertainment | Dart | medio | 2026-01-11 | GitHub | Watch and download videos without ads | [prateekmedia/pstube](https://github.com/prateekmedia/pstube) |
| 813 | Goraku | Comics | Vue | medio | 2026-01-07 | GitHub | An anime, manga, novel discovery app - with bonuses! Powered by Anilist | [KuzuLabz/GorakuSite](https://github.com/KuzuLabz/GorakuSite) |
| 814 | 催眠APP | Entertainment | Kotlin | bajo | 2025-12-22 | GitHub | 安卓催眠APP | [Stand404/HypnosisAPP](https://github.com/Stand404/HypnosisAPP) |
| 815 | e1547 | Entertainment | Dart | bajo | 2025-12-22 | tienda | A sophisticated e621 browser | [clragon/e1547](https://github.com/clragon/e1547) |
| 816 | Yōkai | Comics | Kotlin | bajo | 2025-12-22 | tienda | Free and open source manga reader for Android | [null2264/yokai](https://github.com/null2264/yokai) |
| 817 | Kinoko | Entertainment | C | bajo | 2025-12-21 | GitHub | An online manga browser. | [gsioteam/kinoko](https://github.com/gsioteam/kinoko) |
| 818 | NovelReaderApp | Books & Reference | Kotlin | bajo | 2025-12-11 | GitHub | A lightweight Android app for reading web novels from RoyalRoad(En), Novelbin(En), NovelasLigeras(Es), featuring basic TTS, adjustable fonts… | [ByronZurita/NovelReaderApp](https://github.com/ByronZurita/NovelReaderApp) |
| 819 | SubTypo | Video Players & Editors | Kotlin | bajo | 2025-12-07 | GitHub | SubTypo! Make subtitles, the "subtitleedit" for mobile! | [teixeira0x/SubTypo](https://github.com/teixeira0x/SubTypo) |
| 820 | Yande | Entertainment | Kotlin | bajo | 2025-11-24 | GitHub | An konachan.com & yande.re application for android. | [yueeng/moebooru](https://github.com/yueeng/moebooru) |
| 821 | Konachan | Entertainment | Kotlin | bajo | 2025-11-24 | GitHub | An konachan.com & yande.re application for android. | [yueeng/moebooru](https://github.com/yueeng/moebooru) |
| 822 | Aradia | Books & Reference | Dart | bajo | 2025-11-22 | GitHub | Aradia Audiobook is a free and open-source app designed to help you browse, search, and download audiobooks from the public domain. With an … | [sagarchaulagai/aradia](https://github.com/sagarchaulagai/aradia) |
| 823 | VPT#023-MYC - Memorize Your Classics | Books & Reference | Java | bajo | 2025-11-19 | GitHub | Memorize poems, songs, etc. with this nice poem viewer. | [v4lpt/MYC](https://github.com/v4lpt/MYC) |
| 824 | Spi Channels | TV | sin dato | bajo | 2025-11-18 | tienda | sin dato | [enlace](https://www.appcreator24.com/app3817324-h7wzy8) |
| 825 | LxReader | Books & Reference | sin dato | bajo | 2025-11-18 | tienda | sin dato | [enlace](https://gitlab.com/coolreader-ng/lxreader) |
| 826 | OpenComicVine | Entertainment | Kotlin | bajo | 2025-11-15 | GitHub | FOSS Comic Vine client for Android. comicvine.gamespot.com | [proninyaroslav/OpenComicVine](https://github.com/proninyaroslav/OpenComicVine) |
| 827 | xkcd | Books & Reference | Kotlin | bajo | 2025-11-15 | GitHub | xkcd app for xkcd comics | [zjn0505/xkcd-Android](https://github.com/zjn0505/xkcd-Android) |
| 828 | SUic Player | Video Players & Editors | Java | bajo | 2025-10-31 | GitHub | SUic Player Android Audio and Video Player based on AndroidX Media3 ExoPlayer. This Application Made by Soiad Mahedi From Bangladesh | [soiadmahedi/SUic-Player](https://github.com/soiadmahedi/SUic-Player) |
| 829 | Pixiv-MultiPlatform | Entertainment | Kotlin | bajo | 2025-10-22 | GitHub | 跨平台第三方pixiv客户端，专注于浏览。 | [kagg886/Pixiv-MultiPlatform](https://github.com/kagg886/Pixiv-MultiPlatform) |
| 830 | Qur'an Lite | Books & Reference | Java | bajo | 2025-10-03 | tienda | Just your regular Qur'an apps on Android platform, except I'm trying to make it's app size as small as possible while not sacrificing any fu… | [fathonyfath/quran-lite-android](https://github.com/fathonyfath/quran-lite-android) |
| 831 | Homer Player | Books & Reference | Java | bajo | 2025-10-03 | GitHub | An audio book player for the elderly and visually impaired | [msimonides/homerplayer](https://github.com/msimonides/homerplayer) |
| 832 | AniFlow | Comics | Dart | bajo | 2025-10-01 | GitHub | An unofficial client for AniList. | [andannn/aniflow](https://github.com/andannn/aniflow) ⚠archivado |
| 833 | Bkash & Nagad - Fake | Entertainment | sin dato | bajo | 2025-09-28 | tienda | sin dato | [enlace](https://t.me/PremiumHub24) |
| 834 | Pearl Pix | TV | sin dato | bajo | 2025-09-26 | tienda | sin dato | [enlace](https://t.me/vpnfreeinternetkhanmodz) |
| 835 | TV 256 | TV | sin dato | bajo | 2025-09-25 | tienda | sin dato | [enlace](https://t.me/vpnfreeinternetkhanmodz) |
| 836 | kostori | Entertainment | Dart | bajo | 2025-09-24 | tienda | An open-source anime app, build in Flutter. | [kostori-app/kostori](https://github.com/kostori-app/kostori) |
| 837 | Seeneva | Books & Reference | Kotlin | bajo | 2025-09-21 | GitHub | A libre smart powered comic book reader for Android. | [Seeneva/seeneva-reader-android](https://github.com/Seeneva/seeneva-reader-android) |
| 838 | Kitsune | Entertainment | Kotlin | bajo | 2025-09-19 | GitHub | An Android Anilist & MAL client. Working With Apollo | [professorDeveloper/Kitsune-App](https://github.com/professorDeveloper/Kitsune-App) |
| 839 | OneTV | TV | sin dato | bajo | 2025-09-17 | tienda | sin dato | [enlace](https://play.google.com/store/apps/details?id=com.kamal.androidtv) |
| 840 | Clipious | Entertainment | Dart | bajo | 2025-09-13 | GitHub | Invidious client for android | [lamarios/clipious](https://github.com/lamarios/clipious) ⚠archivado |
| 841 | AniTown4U | Entertainment | sin dato | bajo | 2025-09-07 | tienda | sin dato | [enlace](https://anitown4u-apk.top) |
| 842 | Projectivy Wallpaper : Bing Wallpaper | TV | Kotlin | bajo | 2025-09-03 | tienda | sin dato | [spocky/projectivy-plugin-wallpaper-bingwallpaper](https://github.com/spocky/projectivy-plugin-wallpaper-bingwallpaper) |
| 843 | MangaReader | Entertainment | TypeScript | bajo | 2025-08-22 | GitHub | 一个漫画 APP📱，基于 react-native 构建，兼容 Android、Ios 平台 | [youniaogu/MangaReader](https://github.com/youniaogu/MangaReader) ⚠archivado |
| 844 | 抖音短视频 | Video Players & Editors | sin dato | bajo | 2025-08-20 | tienda | sin dato | [enlace](https://douyin.com/downloadpage/tv) |
| 845 | VNDB Lite | Entertainment | Dart | bajo | 2025-08-18 | GitHub | A lite, free, and open-source mobile version of your favorite website, vndb.org. | [daniel-c-j/vndb-lite](https://github.com/daniel-c-j/vndb-lite) |
| 846 | 电影 猎手 | Entertainment | sin dato | bajo | 2025-08-18 | tienda | sin dato | [enlace](https://www.55dy6.com/?utm_source=WZ-shandiandh&utm_medium=WZ-shandiandh-555&utm_id=WZ-shandiandh) |
| 847 | 荐片 | Entertainment | sin dato | bajo | 2025-08-18 | tienda | sin dato | [enlace](https://www.jianpian15.com/#/Mhome) |
| 848 | Flick | Entertainment | Kotlin | bajo | 2025-08-16 | GitHub | 🎬 A movie app built entirely with Jetpack Compose and Material 3 | [f33lnothin9/flick](https://github.com/f33lnothin9/flick) |
| 849 | frigoligo | Books & Reference | Dart | bajo | 2025-08-13 | tienda | Your articles with you | [casimir/frigoligo](https://github.com/casimir/frigoligo) |
| 850 | PoPixiv | Entertainment | Kotlin | bajo | 2025-08-13 | GitHub | A customizable native Android Pixiv client | [OscarGlo/popixiv](https://github.com/OscarGlo/popixiv) |
| 851 | Sleep | TV | Kotlin | bajo | 2025-08-12 | GitHub | Stop your TV automatically when you fall asleep, so you wake up knowing exactly where you left off in your series. No more scrolling through… | [LuciPanuci/Sleep](https://github.com/LuciPanuci/Sleep) |
| 852 | Migu | Comics | Svelte | bajo | 2025-08-12 | GitHub | Stream anime torrents, real-time with no waiting for downloads | [NoCrypt/migu](https://github.com/NoCrypt/migu) ⚠archivado |
| 853 | Anon TV | TV | Kotlin | bajo | 2025-08-11 | GitHub | Anon-TV is an Google TV application for seamlessly browsing imageboard content, including webm and images, directly on your TV. | [Ph-ill/Anon-TV](https://github.com/Ph-ill/Anon-TV) |
| 854 | Evil Spin | Entertainment | Java | bajo | 2025-08-08 | GitHub | Evil spin app | [Eve-146T/EVILSPIN](https://github.com/Eve-146T/EVILSPIN) |
| 855 | HAcg | Entertainment | sin dato | bajo | 2025-08-05 | tienda | sin dato | [enlace](https://bgithub.xyz/shizheng233/hacg) |
| 856 | ONE阅读 | Books & Reference | sin dato | bajo | 2025-08-05 | tienda | sin dato | [SX-Code/one_read](https://github.com/SX-Code/one_read) |
| 857 | Hoyomi | Comics | sin dato | bajo | 2025-07-28 | tienda | sin dato | [tachibana-shin/hoyomi](https://github.com/tachibana-shin/hoyomi) |
| 858 | FLauncher | TV | Dart | bajo | 2025-07-27 | GitHub | Fork of https://gitlab.com/flauncher/flauncher | [osrosal/flauncher](https://github.com/osrosal/flauncher) |
| 859 | LaQoo | Entertainment | Kotlin | bajo | 2025-07-26 | GitHub | 【LaQoo】一个简洁的播放动漫的App，支持下载，弹幕等功能 | [laqoome/LaQoo](https://github.com/laqoome/LaQoo) |
| 860 | AList | Entertainment | Dart | bajo | 2025-07-26 | GitHub | AList 安卓版本，APK安装即用，无需Root或Termux。 | [jing332/AListFlutter](https://github.com/jing332/AListFlutter) |
| 861 | JCYTV | Entertainment | Kotlin | bajo | 2025-07-23 | GitHub | A third party android tv client for a pirate anime video web, develop with Jetpack Compose. | [muedsa/JCYTV](https://github.com/muedsa/JCYTV) ⚠archivado |
| 862 | AGE TV | Entertainment | Kotlin | bajo | 2025-07-23 | GitHub | A third party android tv client for a pirate anime video web, develop with Jetpack Compose. | [muedsa/AGETV](https://github.com/muedsa/AGETV) ⚠archivado |
| 863 | IPTV Mine | TV | sin dato | bajo | 2025-07-21 | GitHub | Watch 500+ live india TV channels with IPTV Android Application | [IPTVmine-org/IPTVmine](https://github.com/IPTVmine-org/IPTVmine) |
| 864 | kobi | Entertainment | Dart | bajo | 2025-07-21 | GitHub | 美观易用且无广告的漫画和轻小说客户端, 同时支持MacOS，Windows，Android，iOS。(拷贝漫画) | [niuhuan/kobi](https://github.com/niuhuan/kobi) |
| 865 | Toko | Entertainment | Kotlin | bajo | 2025-07-15 | GitHub | Toko is an Android application that functions as an ad-free and registration-free library of anime. | [N-Pu/Toko?tab=readme-ov-file](https://github.com/N-Pu/Toko?tab=readme-ov-file) |
| 866 | Yummybooru | Entertainment | Kotlin | bajo | 2025-07-13 | GitHub | Yummybooru is a Danbooru/Moebooru client/viewer for android | [Yochyo/Yummybooru](https://github.com/Yochyo/Yummybooru) |
| 867 | 低端影视 | TV | Kotlin | bajo | 2025-07-08 | GitHub | android tv client for ddys.tv | [peacefulprogram/ddys](https://github.com/peacefulprogram/ddys) ⚠archivado |
| 868 | OnlineTelevizor | Entertainment | C# | bajo | 2025-07-08 | GitHub | Unofficial Android, UWP and iOS application for playing internet TV and radio through czech IPTV services SledovaniTV and Kuki | [petrj/OnlineTelevizor](https://github.com/petrj/OnlineTelevizor) |
| 869 | BKASH FAKE SS | Entertainment | sin dato | bajo | 2025-07-03 | tienda | sin dato | [enlace](https://t.me/BKashFakeSS) |
| 870 | Люмен | Entertainment | sin dato | bajo | 2025-06-30 | tienda | sin dato | [OrcPoin/Lumen](https://github.com/OrcPoin/Lumen) |
| 871 | Zantaku | Comics | sin dato | bajo | 2025-06-24 | tienda | sin dato | [zantaku/Zantaku](https://github.com/zantaku/Zantaku) |
| 872 | VPNPrivacyDot | TV | sin dato | bajo | 2025-06-18 | tienda | sin dato | [enlace](https://vpnprivacydot.com/) |
| 873 | 悠兔电视 | Entertainment | sin dato | bajo | 2025-06-13 | tienda | sin dato | [enlace](http://kgq.youtu8.cn/) |
| 874 | NoTubeTV | TV | JavaScript | bajo | 2025-06-09 | GitHub | YouTube Leanback for Android TV with 4K, Adblock, SponsorBlock. | [ycngmn/NoTubeTV](https://github.com/ycngmn/NoTubeTV) ⚠archivado |
| 875 | libretv | Entertainment | JavaScript | bajo | 2025-06-08 | GitHub | LibreTV 跨平台客户端（Android, Windows, Linux, MacOS等），直装免部署 | [KeyRotate/LibreTV-App](https://github.com/KeyRotate/LibreTV-App) |
| 876 | MovieApp | Entertainment | sin dato | bajo | 2025-05-29 | tienda | sin dato | [emcuongmatma/MovieApp](https://github.com/emcuongmatma/MovieApp) |
| 877 | Kotatsu Nightly | Comics | sin dato | bajo | 2025-05-25 | tienda | sin dato | [KotatsuApp/Kotatsu-nightly](https://github.com/KotatsuApp/Kotatsu-nightly) |
| 878 | Praxis | Books & Reference | TypeScript | bajo | 2025-05-18 | GitHub | Android and iOS app for Christian daily prayers, reading, and fasting | [JLucasGaldino/Praxis](https://github.com/JLucasGaldino/Praxis) |
| 879 | daisy | Entertainment | Dart | bajo | 2025-05-17 | GitHub | 美观易用且无广告的漫画和轻小说客户端, 同时支持MacOS，Windows，Android，iOS。(动漫之家) | [niuhuan/daisy](https://github.com/niuhuan/daisy) |
| 880 | CloudTV | TV | sin dato | bajo | 2025-05-16 | tienda | sin dato | [enlace](https://cloudtv.link/zh-hans/) |
| 881 | 247看 | TV | sin dato | bajo | 2025-05-15 | tienda | sin dato | [enlace](https://247kan.com/) |
| 882 | HDHub4u | Entertainment | sin dato | bajo | 2025-05-11 | tienda | sin dato | [enlace](https://hdhub4u.mn/) |
| 883 | 空壳影视 | TV | sin dato | bajo | 2025-05-09 | tienda | sin dato | [enlace](https://www.mac-cms.com/) |
| 884 | OpenBooksDownloader | Books & Reference | Kotlin | bajo | 2025-05-05 | GitHub | sin dato | [NimaKhajehpour/OpenBooksDownloader](https://github.com/NimaKhajehpour/OpenBooksDownloader) |
| 885 | Open Video Editor | Video Players & Editors | Kotlin | bajo | 2025-05-05 | tienda | Open source Android video editor, built with Media3 and Jetpack Compose. | [devhyper/open-video-editor](https://github.com/devhyper/open-video-editor) |
| 886 | ShariganManga | Entertainment | Kotlin | bajo | 2025-04-27 | GitHub | 一个第三方的拷贝漫画带有M3风格，支持动态主题。该App已通过Kotlin来实现，只是标题没改。 | [shizheng233/CopyMangaJava](https://github.com/shizheng233/CopyMangaJava) |
| 887 | Relaxo Adblock IPTV Player | Video Players & Editors | sin dato | bajo | 2025-04-19 | GitHub | Relaxo Player is an android IPTV video player app with adblocker for live TV: stream live sports, watch movies, TV shows adfree with subtitl… | [relaxo-player/RelaxoPlayer-Android](https://github.com/relaxo-player/RelaxoPlayer-Android) |
| 888 | KinAni | Entertainment | Java | bajo | 2025-04-15 | GitHub | An Android app to watch and download anime and anime movies, asian drama and movies | [PyPiSan/KinAni](https://github.com/PyPiSan/KinAni) |
| 889 | Stop-o-Moto | Video Players & Editors | sin dato | bajo | 2025-04-12 | tienda | sin dato | [enlace](https://gitlab.com/deadlockz/caputhown) |
| 890 | NekoAnime | Comics | sin dato | bajo | 2025-04-03 | tienda | sin dato | [enlace](https://pan.quark.cn/s/3c66fcbd7675) |
| 891 | Movies | Entertainment | Kotlin | bajo | 2025-04-02 | tienda | Kotlin Multiplatform movie discovery app powered by TMDb – Android, iOS and Desktop with Compose Multiplatform and Material3 | [michaelbel/movies](https://github.com/michaelbel/movies) |
| 892 | 海燕直播 | TV | sin dato | bajo | 2025-03-26 | tienda | sin dato | [enlace](https://pan.quark.cn/s/3c66fcbd7675) |
| 893 | Camera | Video Players & Editors | sin dato | bajo | 2025-03-26 | tienda | sin dato | [enlace](https://pan.quark.cn/s/3c66fcbd7675) |
| 894 | Heimao | Books & Reference | sin dato | bajo | 2025-03-26 | tienda | sin dato | [enlace](https://pan.quark.cn/s/3c66fcbd7675) |
| 895 | 红豆短剧 | Entertainment | sin dato | bajo | 2025-03-24 | tienda | sin dato | [enlace](https://pan.quark.cn/s/3c66fcbd7675) |
| 896 | 三号动漫 | Entertainment | sin dato | bajo | 2025-03-24 | tienda | sin dato | [enlace](https://pan.quark.cn/s/3c66fcbd7675) |
| 897 | Escapepod | Entertainment | sin dato | bajo | 2025-03-22 | tienda | sin dato | [enlace](https://codeberg.org/y20k/escapepod) |
| 898 | Clip Buddy | Video Players & Editors | Kotlin | bajo | 2025-03-21 | GitHub | Clip Buddy is a simple video player app built with Kotlin that allows you to fetch and play videos stored on your device. It provides a user… | [memeusix/Clip-Buddy](https://github.com/memeusix/Clip-Buddy) |
| 899 | ShiraBox | Comics | Kotlin | bajo | 2025-03-14 | GitHub | Save and watch your favourite animes in many voiceovers! | [urFate/shirabox-app](https://github.com/urFate/shirabox-app) |
| 900 | NAJIKA TV | TV | sin dato | bajo | 2025-03-13 | tienda | sin dato | [enlace](https://www.mediafire.com/file/blc755swgdw5kxh/NAJIKATV2.apk/file) |
| 901 | PixivCompose | Entertainment | Kotlin | bajo | 2025-03-10 | GitHub | Why do you put stars? | [AnyGogin31/PixivCompose](https://github.com/AnyGogin31/PixivCompose) ⚠archivado |
| 902 | BLUE 4K | Entertainment | sin dato | bajo | 2025-03-03 | tienda | sin dato | [enlace](https://play.google.com/store/apps/details?id=com.mbm_soft.blueprotv) |
| 903 | PiliPalaX | Entertainment | Dart | bajo | 2025-03-01 | GitHub | PiliPalaX 是使用Flutter开发的BiliBili第三方客户端，感谢使用，欢迎Star。 | [orz12/PiliPalaX](https://github.com/orz12/PiliPalaX) ⚠archivado |
| 904 | DOTAKU | Comics | sin dato | bajo | 2025-03-01 | GitHub | Beauty and user-friendly app that allow you to read manga and fanfic or watch any anime. | [devastaza/DOTAKU](https://github.com/devastaza/DOTAKU) |
| 905 | Kitsunee | Comics | TypeScript | bajo | 2025-02-28 | GitHub | Kitsunee App | [R4V3NSH4D0W/kitsuneev3](https://github.com/R4V3NSH4D0W/kitsuneev3) |
| 906 | Android Creator 24 | Entertainment | sin dato | bajo | 2025-02-27 | tienda | sin dato | [enlace](https://apkpure.com/p/androit.creator245) |
| 907 | TachiyomiAT | Comics | Kotlin | bajo | 2025-02-24 | GitHub | Free and open source manga reader for Android | [mannu691/TachiyomiAT](https://github.com/mannu691/TachiyomiAT) |
| 908 | Felis Reader | Comics | sin dato | bajo | 2025-02-22 | tienda | sin dato | [felistron/felis-reader](https://github.com/felistron/felis-reader) |
| 909 | Anime World | TV | sin dato | bajo | 2025-02-21 | tienda | sin dato | [enlace](https://anime-world.co/) |
| 910 | Shachi | Entertainment | Kotlin | bajo | 2025-02-20 | tienda | Booru client for Android (personal fork with fixes etc) | [hyphenrf/shachi](https://github.com/hyphenrf/shachi) |
| 911 | InShot | Video Players & Editors | sin dato | bajo | 2025-02-20 | tienda | sin dato | [enlace](https://inshot.com/) |
| 912 | Netflix | Video Players & Editors | sin dato | bajo | 2025-02-15 | tienda | sin dato | [enlace](https://netmirror.app/) |
| 913 | Showly OSS | Entertainment | Kotlin | bajo | 2025-02-12 | GitHub | Fork of the Showly app without Google Trackers. | [1RandomDev/showly-oss](https://github.com/1RandomDev/showly-oss) ⚠archivado |
| 914 | Book Dash | Books & Reference | Java | bajo | 2025-02-12 | GitHub | An Android app that lets you download free children's books in different languages from non-profit publisher Book Dash | [bookdash/bookdash-android-app](https://github.com/bookdash/bookdash-android-app) |
| 915 | JMdict droid | Books & Reference | Kotlin | bajo | 2025-02-06 | GitHub | A Japanese to English dictionary for Android, based on JMdict | [benoitryder/jmdict-droid](https://github.com/benoitryder/jmdict-droid) |
| 916 | knkpanime | Entertainment | Dart | bajo | 2025-02-01 | GitHub | KNKPAnime：支持多番剧源与弹幕的看番软件。 | [KNKPA/KNKPAnime](https://github.com/KNKPA/KNKPAnime) |
| 917 | Lunar Gaze | Entertainment | Kotlin | bajo | 2025-01-31 | GitHub | Giphy client for Android | [NecroEye/LunarGaze](https://github.com/NecroEye/LunarGaze) |
| 918 | Hyper | Entertainment | Kotlin | bajo | 2025-01-30 | GitHub | Simple Music Downloader for Android | [emreesen27/Hyper-N](https://github.com/emreesen27/Hyper-N) |
| 919 | pixes | Entertainment | Dart | bajo | 2025-01-22 | tienda | Unofficial pixiv app | [wgh136/pixes](https://github.com/wgh136/pixes) |
| 920 | Artvier | Entertainment | Dart | bajo | 2025-01-22 | tienda | A third-party app for pixiv. 一个第三方pixiv App。还在开发中... | [kerrinz/pixiv-artvier](https://github.com/kerrinz/pixiv-artvier) |
| 921 | aniplay | Comics | Dart | bajo | 2025-01-17 | GitHub | free streaming app for android | [seph1709/AniPlay](https://github.com/seph1709/AniPlay) ⚠archivado |
| 922 | PWA Player | Video Players & Editors | sin dato | bajo | 2025-01-08 | tienda | sin dato | [enlace](https://gitlab.e.foundation/e/os/pwa-player) |
| 923 | Hitomi Search Plus | Entertainment | Dart | bajo | 2025-01-04 | GitHub | A fast and efficient Hitomi.la search application built with Flutter. Features advanced search, smart bookmarks, and a modern UI. | [h-akatsuki/hitomi_search_plus](https://github.com/h-akatsuki/hitomi_search_plus) |
| 924 | BTTV | Entertainment | Java | bajo | 2024-12-27 | GitHub | A mod of the Twitch Android Mobile App adding BetterTTV, FrankerFaceZ and 7TV emotes | [bttv-android/bttv](https://github.com/bttv-android/bttv) |
| 925 | html | Entertainment | Dart | bajo | 2024-12-26 | GitHub | A hitomi.la client. 一个 Hitomi.la客户端。 | [niuhuan/html-comic](https://github.com/niuhuan/html-comic) |
| 926 | NHViewer | Comics | Java | bajo | 2024-12-22 | GitHub | (NSFW) NHViewer is a simple third-party nhentai client for Android | [ttdyce/NHentai-NHViewer](https://github.com/ttdyce/NHentai-NHViewer) ⚠archivado |
| 927 | Pica Comic | Entertainment | Dart | bajo | 2024-12-21 | GitHub | A comic app built with Flutter, supporting multiple comic sources. | [wgh136/PicaComic](https://github.com/wgh136/PicaComic) ⚠archivado |
| 928 | Yuro | Entertainment | Dart | bajo | 2024-12-19 | GitHub | sin dato | [asmroneapp/Yuro](https://github.com/asmroneapp/Yuro) |
| 929 | Ficbook Reader | Books & Reference | Kotlin | bajo | 2024-12-17 | GitHub | Клиент для сайта ficbook.net | [B1ays/ficbook-reader](https://github.com/B1ays/ficbook-reader) |
| 930 | BilibiliLiveTV | Entertainment | Java | bajo | 2024-12-03 | GitHub | [Deprecated]Bilibili Live APP for Android TV | [muedsa/BilibiliLiveTV](https://github.com/muedsa/BilibiliLiveTV) ⚠archivado |
| 931 | WebCast | Video Players & Editors | Java | bajo | 2024-11-26 | GitHub | Android app to extract video (file/stream) URLs from websites and watch them elsewhere (internal/external video player, Google Chromecast, E… | [warren-bank/Android-WebCast](https://github.com/warren-bank/Android-WebCast) |
| 932 | coco | Entertainment | Dart | bajo | 2024-11-16 | GitHub | A illustrations and wallpapers client. (Konachan) | [niuhuan/coco](https://github.com/niuhuan/coco) |
| 933 | animegoat | Entertainment | Dart | bajo | 2024-11-13 | GitHub | AnimeGoat is an anime streaming app that allows users to watch their favorite anime episodes with a simple and intuitive interface | [jigarvarma2k20/AnimeGoat](https://github.com/jigarvarma2k20/AnimeGoat) |
| 934 | Tivi | Entertainment | Kotlin | bajo | 2024-11-12 | GitHub | Tivi is a TV show tracking Android app, which connects to trakt.tv | [chrisbanes/tivi](https://github.com/chrisbanes/tivi) ⚠archivado |
| 935 | Kotatsu Dev | Comics | sin dato | bajo | 2024-11-03 | tienda | sin dato | [dragonx943/KotatsuDev](https://github.com/dragonx943/KotatsuDev) |
| 936 | KGino | TV | Dart | bajo | 2024-10-31 | GitHub | Приложение для Android TV для ознакомления с фильмами и сериалами из открытых источников | [delletenebre/kgino](https://github.com/delletenebre/kgino) |
| 937 | PxView R | Entertainment | JavaScript | bajo | 2024-10-31 | GitHub | An unofficial Pixiv app client for Android and iOS, built with React Native. | [alphasp/pxview](https://github.com/alphasp/pxview) |
| 938 | Online TV | TV | sin dato | bajo | 2024-10-26 | tienda | sin dato | [enlace](https://play.google.com/store/apps/details?id=com.onlinetvone.onlinetviptvbox) |
| 939 | Omnivore | Books & Reference | TypeScript | bajo | 2024-10-11 | tienda | Omnivore is a complete, open source read-it-later solution for people who like reading. | [omnivore-app/omnivore](https://github.com/omnivore-app/omnivore) |
| 940 | Streamflix | Entertainment | sin dato | bajo | 2024-09-30 | tienda | sin dato | [enlace](http://streamflix.in/) |
| 941 | Himitsu | Comics | sin dato | bajo | 2024-09-22 | tienda | sin dato | [enlace](https://repodevil.vercel.app/download/) |
| 942 | Grindr Plus | Entertainment | Kotlin | bajo | 2024-09-18 | GitHub | Making Grindr funnier than ever before! | [ElJaviLuki/GrindrPlus](https://github.com/ElJaviLuki/GrindrPlus) |
| 943 | EBookDroid | Books & Reference | sin dato | bajo | 2024-09-17 | tienda | sin dato | [enlace](https://code.google.com/archive/p/ebookdroid/source/default/source) |
| 944 | IPTV Player | Entertainment | Java | bajo | 2024-09-16 | GitHub | IPTV Player android player ..It reads, categorizes and enables playback of the m3u file. now DRM supported. | [broscr/IPTV-Player](https://github.com/broscr/IPTV-Player) |
| 945 | Fogplix TV | Comics | sin dato | bajo | 2024-09-11 | tienda | sin dato | [Benojir/Fogplix-Anime-TV](https://github.com/Benojir/Fogplix-Anime-TV) |
| 946 | Fogplix Anime | Comics | sin dato | bajo | 2024-09-08 | tienda | sin dato | [Benojir/Fogplix-Anime](https://github.com/Benojir/Fogplix-Anime) |
| 947 | Kaguya Alpha | Entertainment | TypeScript | bajo | 2024-09-08 | GitHub | Kaguya is an application that track your anime progress using AniList. | [hoangvu12/kaguya-app](https://github.com/hoangvu12/kaguya-app) ⚠archivado |
| 948 | Fetch | Comics | Kotlin | bajo | 2024-09-03 | GitHub | Android app for watching animes | [snehilrx/Fetch](https://github.com/snehilrx/Fetch) |
| 949 | Replayer | Video Players & Editors | JavaScript | bajo | 2024-08-30 | tienda | A cue-based media player, as a PWA | [suterma/replayer-pwa](https://github.com/suterma/replayer-pwa) |
| 950 | 电子书城 | Books & Reference | Dart | bajo | 2024-08-18 | GitHub | 【Flutter】电子书城APP - 你的豆瓣阅读，也可能是电子书城 | [SX-Code/ebook](https://github.com/SX-Code/ebook) |
| 951 | Hiwara | Entertainment | Vue | bajo | 2024-08-08 | tienda | Iwara for Tauri, Apply mobile and desktop | [shanmaomaoymmm/hiwara](https://github.com/shanmaomaoymmm/hiwara) |
| 952 | HAcg | Entertainment | Kotlin | bajo | 2024-08-08 | tienda | 琉璃神社 hacg android app | [yueeng/hacg](https://github.com/yueeng/hacg) |
| 953 | Kuukiyomi | Entertainment | sin dato | bajo | 2024-08-06 | tienda | sin dato | [LuftVerbot/kuukiyomi](https://github.com/LuftVerbot/kuukiyomi) |
| 954 | 赛马娘同人集中楼大书库 | Books & Reference | sin dato | bajo | 2024-08-01 | tienda | sin dato | [enlace](https://gitgud.io/umalib/UmaLibAndroid) |
| 955 | Pomf.tv | Entertainment | sin dato | bajo | 2024-07-31 | tienda | sin dato | [enlace](https://git.allthefallen.moe/Nikuz/pomf-app) |
| 956 | The Life | Books & Reference | sin dato | bajo | 2024-07-30 | tienda | sin dato | [enlace](https://gitlab.com/hotlittlewhitedog/BibleTheLife) |
| 957 | 拷贝漫画 | Entertainment | Kotlin | bajo | 2024-07-30 | tienda | 拷贝漫画的第三方APP，仅提供基础功能，更多丰富功能请移步官方版本 | [fumiama/copymanga](https://github.com/fumiama/copymanga) |
| 958 | 漫迹 | Entertainment | Dart | bajo | 2024-07-22 | tienda | 漫迹：动漫清单软件，记录动漫计划和观看历史 | [linyi102/anime_trace](https://github.com/linyi102/anime_trace) |
| 959 | Anime Store | Entertainment | Dart | bajo | 2024-07-22 | tienda | A Flutter japanese anime video streaming app. | [sc4v3ng3r/animestore_app](https://github.com/sc4v3ng3r/animestore_app) |
| 960 | Jellyflix | Entertainment | Dart | bajo | 2024-07-21 | tienda | Jellyfix is an easy-to-use Jellyfin client for movies and shows. It's cross-platform and supports Mobile (iOS, Android) and Desktop (Windows… | [jellyflix-app/jellyflix](https://github.com/jellyflix-app/jellyflix) |
| 961 | 비공식 Chzzk for Android TV | Entertainment | sin dato | bajo | 2024-07-21 | tienda | sin dato | [Escaper-Park/unofficial_chzzk_android_tv](https://github.com/Escaper-Park/unofficial_chzzk_android_tv) |
| 962 | Anna's Archive | Books & Reference | sin dato | bajo | 2024-07-21 | tienda | sin dato | [dheison0/annas-archive](https://github.com/dheison0/annas-archive) |
| 963 | AnimeX | Entertainment | sin dato | bajo | 2024-07-21 | tienda | sin dato | [dsoumitra693/AnimeX](https://github.com/dsoumitra693/AnimeX) |
| 964 | AnimeVsub | Entertainment | Kotlin | bajo | 2024-07-21 | tienda | Free Anime watch app with no ads | [anime-vsub/app](https://github.com/anime-vsub/app) |
| 965 | Aniflow 2 | Entertainment | sin dato | bajo | 2024-07-21 | tienda | sin dato | [MineJayPH/Animepisode](https://github.com/MineJayPH/Animepisode) |
| 966 | Pixiv Viewer | Entertainment | JavaScript | bajo | 2024-07-21 | tienda | Yet Another Pixiv Illust&Novel Viewer. 又一个 Pixiv 阅览工具，提供 pixiv 的插画、动图、漫画和小说等作品的在线浏览，适配多端样式，提供多种浏览布局选择，支持 PWA 安装，支持自定义 API 与图床，支持 RefreshToke… | [asadahimeka/pixiv-viewer](https://github.com/asadahimeka/pixiv-viewer) |
| 967 | MoeViewerR | Entertainment | sin dato | bajo | 2024-07-21 | tienda | sin dato | [tsukiseele/MoeViewerR](https://github.com/tsukiseele/MoeViewerR) |
| 968 | APM | Entertainment | TypeScript | bajo | 2024-07-19 | tienda | 移动端的抽象b站音乐播放器 | [lovegaoshi/azusa-player-mobile](https://github.com/lovegaoshi/azusa-player-mobile) |
| 969 | Anilibria You | Comics | sin dato | bajo | 2024-07-06 | tienda | sin dato | [enlace](https://underlevel.ddns.net/git/quantumde1/anilibria-you) |
| 970 | NClientV2 | Comics | Java | bajo | 2024-07-03 | GitHub | An unofficial NHentai android client | [Dar9586/NClientV2](https://github.com/Dar9586/NClientV2) |
| 971 | PlayAnime | Entertainment | Kotlin | bajo | 2024-07-02 | GitHub | PlayAnime is an Android app where user can watch and download anime videos. | [bikkysamuel/PlayAnime](https://github.com/bikkysamuel/PlayAnime) |
| 972 | SilverDict | Books & Reference | JavaScript | bajo | 2024-06-18 | GitHub | Mobile client of SilverDict | [Crissium/SilverDict-mobile](https://github.com/Crissium/SilverDict-mobile) |
| 973 | BeeAnime | Comics | sin dato | bajo | 2024-06-14 | GitHub | sin dato | [beeanime/Banime](https://github.com/beeanime/Banime) |
| 974 | مسلسلات كرتون وانمي | Entertainment | sin dato | bajo | 2024-05-30 | tienda | sin dato | [enlace](https://apps-anime.com/) |
| 975 | AYA TV | Entertainment | sin dato | bajo | 2024-05-30 | tienda | sin dato | [enlace](https://ayatv.org/) |
| 976 | Umbrella | Books & Reference | Kotlin | bajo | 2024-05-27 | GitHub | Open source Android, iOS and Web app for learning about and managing digital and physical security. From how to send a secure message to dea… | [securityfirst/Umbrella_android](https://github.com/securityfirst/Umbrella_android) |
| 977 | Saikou β | Comics | sin dato | bajo | 2024-05-18 | tienda | sin dato | [saikou-app/saikou](https://github.com/saikou-app/saikou) |
| 978 | NekoFlix | Comics | sin dato | bajo | 2024-05-14 | tienda | sin dato | [Infinite-Null/NekoFlix](https://github.com/Infinite-Null/NekoFlix) |
| 979 | e305 | Entertainment | sin dato | bajo | 2024-05-11 | tienda | sin dato | [Archid-Arcadia/e305](https://github.com/Archid-Arcadia/e305) |
| 980 | S3 Manager | Video Players & Editors | sin dato | bajo | 2024-04-25 | tienda | sin dato | [enlace](https://git.asgardius.company/asgardius/s3manager) |
| 981 | Pixiv Func | Entertainment | sin dato | bajo | 2024-04-25 | tienda | sin dato | [git-xiaocao/pixiv_func_mobile](https://github.com/git-xiaocao/pixiv_func_mobile) |
| 982 | Sstream | Entertainment | sin dato | bajo | 2024-04-23 | tienda | sin dato | [enlace](https://apkmb.com/es/sstream/) |
| 983 | jenny | Entertainment | Dart | bajo | 2024-04-16 | GitHub | A comic browser，support Android / iOS / MacOS / Windows / Linux. (JMComic) | [niuhuan/jenny](https://github.com/niuhuan/jenny) |
| 984 | DTube | Entertainment | Java | bajo | 2024-04-05 | GitHub | D.tube client app for Android | [powerpoint45/dtube-mobile-unofficial](https://github.com/powerpoint45/dtube-mobile-unofficial) |
| 985 | Tokei | Entertainment | Kotlin | bajo | 2024-03-31 | GitHub | Movie and TV Streaming Android App | [Sovan22/Tokeii](https://github.com/Sovan22/Tokeii) |
| 986 | Pepper&Carrot Reader | Books & Reference | sin dato | bajo | 2024-03-31 | tienda | sin dato | [enlace](https://framagit.org/peppercarrot/e-reader) |
| 987 | Aniki | Entertainment | sin dato | bajo | 2024-03-28 | tienda | sin dato | [enlace](https://gitlab.com/ZzerkaA/Aniki) |
| 988 | Alexandria | Books & Reference | sin dato | bajo | 2024-03-28 | tienda | sin dato | [aloussase/alexandria-app.](https://github.com/aloussase/alexandria-app.) |
| 989 | Ammonite | Entertainment | sin dato | bajo | 2024-03-25 | tienda | sin dato | [enlace](https://codeberg.org/Arunhegde1231/Ammonite) |
| 990 | arXiv Papers | Books & Reference | JavaScript | bajo | 2024-03-20 | tienda | ArXiv Papers, a React Native app, currently available for Android. Search, download and save arXiv scientific papers | [lopespm/arxiv-papers-mobile](https://github.com/lopespm/arxiv-papers-mobile) |
| 991 | DOI to SciHub | Books & Reference | sin dato | bajo | 2024-03-20 | tienda | sin dato | [enlace](https://gitlab.com/sigmarelax/doi_to_scihub) |
| 992 | VideoCrop | Video Players & Editors | Kotlin | bajo | 2024-03-17 | GitHub | Crop video with Android Media Codec API | [CherryPerry/VideoCrop](https://github.com/CherryPerry/VideoCrop) ⚠archivado |
| 993 | Fabsemanga | Entertainment | sin dato | bajo | 2024-03-15 | tienda | sin dato | [enlace](https://codeberg.org/fabseman/fabsemanga) |
| 994 | Holywarsoo | Entertainment | sin dato | bajo | 2024-03-15 | tienda | sin dato | [enlace](https://gitlab.com/Kanedias/holywarsoo-android) |
| 995 | Netflix | Entertainment | sin dato | bajo | 2024-03-07 | tienda | sin dato | [enlace](https://t.me/ROCKTHON_077) |
| 996 | plexmanager | Entertainment | JavaScript | bajo | 2024-03-02 | GitHub | A cross platform app build in React Native, based on the Plex API for managing Plex Media Servers from a phone. | [sikelio/plexmanager](https://github.com/sikelio/plexmanager) ⚠archivado |
| 997 | WTF‽ (The MirOS Project) | Books & Reference | sin dato | bajo | 2024-02-26 | tienda | sin dato | [enlace](https://edugit.org/nik/MirWTFApp.git) |
| 998 | IwrQk | Entertainment | Dart | bajo | 2024-02-23 | GitHub | Unofficial Iwara Flutter Client | [iwrqk/iwrqk](https://github.com/iwrqk/iwrqk) ⚠archivado |
| 999 | VNDB Android | Entertainment | sin dato | bajo | 2024-02-22 | tienda | sin dato | [enlace](https://gitlab.com/thomas_herbeth/VNDBA/) |
| 1000 | Radio Player | Entertainment | sin dato | bajo | 2024-02-20 | tienda | sin dato | [cy8018/RadioPlayer.Android](https://github.com/cy8018/RadioPlayer.Android) |
| 1001 | Teapod | Entertainment | sin dato | bajo | 2024-02-17 | tienda | sin dato | [enlace](https://git.mosad.xyz/Seil0/teapod) |
| 1002 | JoyReactor | Entertainment | Kotlin | bajo | 2024-02-10 | GitHub | Android client app for website joyreactor.cc | [ShiftHackZ/Joy-Reactor-Android](https://github.com/ShiftHackZ/Joy-Reactor-Android) |
| 1003 | EP RSS Reader | Books & Reference | sin dato | bajo | 2024-01-26 | tienda | sin dato | [enlace](https://gitlab.com/pds-git/EPRSSReader) |
| 1004 | Miru | Comics | Dart | bajo | 2024-01-23 | tienda | 🎉 A versatile application that is free, open-source, and supports extension sources for videos, comics, and novels, available on Android, Wi… | [miru-project/miru-app](https://github.com/miru-project/miru-app) |
| 1005 | Cool Reader | Books & Reference | C++ | bajo | 2024-01-20 | tienda | Official site of CoolReader project. Sourceforge repository is obsolete. | [buggins/coolreader](https://github.com/buggins/coolreader) |
| 1006 | Collector | Books & Reference | sin dato | bajo | 2024-01-20 | tienda | sin dato | [InfinityLoop1309/Collector](https://github.com/InfinityLoop1309/Collector) |
| 1007 | Tachiyomi | Comics | sin dato | bajo | 2024-01-14 | tienda | sin dato | [tachiyomiorg/tachiyomi](https://github.com/tachiyomiorg/tachiyomi) |
| 1008 | Aniriot | Entertainment | Dart | bajo | 2024-01-03 | GitHub | A anime streaming app made using flutter | [Ari1009/Aniriot](https://github.com/Ari1009/Aniriot) |
| 1009 | Muezzin | Books & Reference | Java | bajo | 2023-12-15 | GitHub | An Android application for Islamic prayer times | [makiftutuncu/Muezzin](https://github.com/makiftutuncu/Muezzin) |
| 1010 | 亦搜 | Entertainment | Dart | bajo | 2023-11-25 | GitHub | 亦搜，亦看，亦闻 manga&novel reader, audio&video player in one app developed by flutter | [mabDc/eso](https://github.com/mabDc/eso) |
| 1011 | CustomerSupport | Books & Reference | sin dato | bajo | 2023-11-11 | tienda | sin dato | [enlace](https://docs.google.com/forms/d/e/1FAIpQLSdKbDwxpOOPKTyfOahsKNnzmMDxdNMGGnYh6glCDM2FKjjS-Q/viewform) |
| 1012 | Hendroid | Entertainment | Java | bajo | 2023-11-05 | GitHub | Doujinshi Android App | [Nonononoki/Hendroid](https://github.com/Nonononoki/Hendroid) ⚠archivado |
| 1013 | KURDTV | Entertainment | sin dato | bajo | 2023-11-01 | tienda | sin dato | [enlace](https://t.me/kurdtvapk) |
| 1014 | pancake | Entertainment | Dart | bajo | 2023-10-07 | GitHub | Pancake is an android streaming app for movies, for movies, tv-shows and anime. | [tejas-xd/Pancake](https://github.com/tejas-xd/Pancake) |
| 1015 | AnimeClassroom | Entertainment | Kotlin | bajo | 2023-09-10 | GitHub | Anime Classroom - To watch, download or talk about anime and classic cartoons or read manga and comics. No ads ! I promise ! | [justdvnsh/AnimeClassroom](https://github.com/justdvnsh/AnimeClassroom) |
| 1016 | BiliYou | Entertainment | Dart | bajo | 2023-08-26 | GitHub | 一个用flutter制作的第三方B站客户端. | [lucinhu/bili_you](https://github.com/lucinhu/bili_you) ⚠archivado |
| 1017 | translationRecorder | Books & Reference | Java | bajo | 2023-08-23 | GitHub | Repository for translationRecorder Android App | [WycliffeAssociates/translationRecorder](https://github.com/WycliffeAssociates/translationRecorder) |
| 1018 | Shosetsu | Books & Reference | sin dato | bajo | 2023-08-04 | tienda | sin dato | [enlace](https://gitlab.com/shosetsuorg/shosetsu) |
| 1019 | YaShlang | Entertainment | Java | bajo | 2023-08-04 | tienda | PeerTube and YouTube player for Android with local playlists and whitelisted recommendations | [sadr0b0t/yashlang](https://github.com/sadr0b0t/yashlang) |
| 1020 | watchi | Entertainment | Dart | bajo | 2023-07-31 | GitHub | This is a flutter app to watch and download movies and series. | [irania9O/Watchi](https://github.com/irania9O/Watchi) |
| 1021 | Akiyama | Entertainment | Kotlin | bajo | 2023-07-27 | GitHub | An anime website and mobile app that web scrapes AnimeFLV | [Fmaldonado6/Akiyama](https://github.com/Fmaldonado6/Akiyama) |
| 1022 | tunedetective | Entertainment | sin dato | bajo | 2023-07-21 | tienda | sin dato | [n000tavailable/tunedetective](https://github.com/n000tavailable/tunedetective) |
| 1023 | NoFasel | Entertainment | JavaScript | bajo | 2023-07-20 | GitHub | A streaming app with no ADs. | [N0-0NE-Dev/NoFasel](https://github.com/N0-0NE-Dev/NoFasel) ⚠archivado |
| 1024 | Fox RSS | Books & Reference | Kotlin | bajo | 2023-06-12 | GitHub | RSS Reader for Android | [16arpi/Fox-RSS](https://github.com/16arpi/Fox-RSS) |
| 1025 | Duofolio | Books & Reference | JavaScript | bajo | 2023-05-12 | GitHub | Ebook reader for linguaphiles 📖 | [farshed/duofolio](https://github.com/farshed/duofolio) |
| 1026 | TikTok Compose | Entertainment | Kotlin | bajo | 2023-04-15 | GitHub | TikTok sample app built with jetpack compose following clean architecture & modularization. | [puskal-khadka/TikTok-Compose](https://github.com/puskal-khadka/TikTok-Compose) |
| 1027 | Okami | Entertainment | Kotlin | bajo | 2023-04-07 | GitHub | An easy app for anime and manga exploration | [YohannesTz/Okami](https://github.com/YohannesTz/Okami) |
| 1028 | Meme Creator | Video Players & Editors | Java | bajo | 2023-03-23 | GitHub | Android application for creating meme easily! | [jasonycw/MemeCreator](https://github.com/jasonycw/MemeCreator) |
| 1029 | NClientV2 VPN | Entertainment | Java | bajo | 2023-03-05 | GitHub | An unofficial NHentai android client + VPN (https://github.com/Dar9586/NClientV2/tree/master) | [Sacamoto84/NClientVPN](https://github.com/Sacamoto84/NClientVPN) |
| 1030 | Vita Browser | TV | Java | bajo | 2023-02-02 | GitHub | Convenient and fast browser which designed for Android TVs | [mehmetumit/VitaBrowser](https://github.com/mehmetumit/VitaBrowser) |
| 1031 | WikiAnime | Entertainment | Kotlin | bajo | 2023-01-30 | GitHub | sin dato | [NimaKhajehpour/WikiAnime](https://github.com/NimaKhajehpour/WikiAnime) |
| 1032 | SongBook | Books & Reference | Java | bajo | 2023-01-25 | GitHub | Create, edit, transpose guitar songs, generate a great looking songbook in PDF, HTML or LaTex and view the songbooks via Android app. | [janecekt/guitar-song-book-editor](https://github.com/janecekt/guitar-song-book-editor) |
| 1033 | anim_search | Entertainment | Dart | bajo | 2023-01-06 | GitHub | Anime and Manga search app. created using Flutter and Jikan API | [ArizArmeidi/AnimSearch](https://github.com/ArizArmeidi/AnimSearch) |
| 1034 | Mejiboard | Entertainment | Kotlin | bajo | 2022-12-23 | GitHub | Anime image board (booru) viewer for Android | [uragiristereo/Mejiboard](https://github.com/uragiristereo/Mejiboard) |
| 1035 | MangaTain | Entertainment | Java | bajo | 2022-12-15 | GitHub | MANGA + enterTAIN \| yes another manga reader app | [AP-Atul/mangatain](https://github.com/AP-Atul/mangatain) |
| 1036 | Nekos | Entertainment | Kotlin | bajo | 2022-12-14 | GitHub | Mobile app for https://nekos.moe | [Pepijn98/Nekos](https://github.com/Pepijn98/Nekos) |
| 1037 | PhotoPlay | Entertainment | Kotlin | bajo | 2022-10-20 | GitHub | An Android app written using Jetpack Compose that helps you discover movies and make your watchlist | [sanskar10100/PhotoPlay](https://github.com/sanskar10100/PhotoPlay) |
| 1038 | nhentai | Entertainment | Dart | bajo | 2022-10-18 | GitHub | A nhentai client | [niuhuan/nhentai-cross](https://github.com/niuhuan/nhentai-cross) |
| 1039 | MovieLab | Entertainment | Dart | bajo | 2022-09-27 | GitHub | An open source movie tracker and movie finder. | [ErfanRht/MovieLab](https://github.com/ErfanRht/MovieLab) |
| 1040 | Anime TV | Entertainment | Dart | bajo | 2022-09-25 | GitHub | Anime Viewer for your android device using flutter. | [GnikDroy/AnimeTV](https://github.com/GnikDroy/AnimeTV) |
| 1041 | EnglishWhiz | Books & Reference | Kotlin | bajo | 2022-06-08 | GitHub | Yet Another English Dictionary App. EnglishWhiz is an offline dictionary app that features fast word look-up. It features modern Android tec… | [ezechuka/EnglishWhiz](https://github.com/ezechuka/EnglishWhiz) |
| 1042 | Canary Флибуста | Books & Reference | Java | bajo | 2022-03-05 | GitHub | sin dato | [veldor/FlibustaBookLoader](https://github.com/veldor/FlibustaBookLoader) |
| 1043 | Tako Anime Tracker | Entertainment | Dart | bajo | 2022-01-27 | GitHub | A Mobile App to Track Your Favourite Anime in One Place. | [kaungsatthe1n/Tako-AnimeTracker](https://github.com/kaungsatthe1n/Tako-AnimeTracker) ⚠archivado |
| 1044 | YetAnotherVideoPlayer | Video Players & Editors | Java | bajo | 2022-01-10 | GitHub | Yet Another Video Player for Andoid | [shadow578/YetAnotherVideoPlayer](https://github.com/shadow578/YetAnotherVideoPlayer) ⚠archivado |
| 1045 | GPS Video Logger | Video Players & Editors | Java | bajo | 2022-01-03 | GitHub | Android App to record video and track GPS data simultaneously. GPS Logger with Video. GPS and video recording. | [abinpaul1/GPS-Video-Logger](https://github.com/abinpaul1/GPS-Video-Logger) |
| 1046 | Man Man | Books & Reference | Kotlin | bajo | 2021-08-04 | GitHub | [mirror of GitLab repository] | [Kaned1as/Man-Man](https://github.com/Kaned1as/Man-Man) |
| 1047 | Mangatana | Entertainment | Kotlin | bajo | 2021-07-18 | GitHub | Mangatana is an open-source Android app designed to help you keep track of your anime and manga. | [Aredruss/Mangatana](https://github.com/Aredruss/Mangatana) |
| 1048 | Support | Entertainment | sin dato | bajo | 2021-05-27 | GitHub | Unofficial Android Anime App for MyAnimeList | [zunjae/AnYme](https://github.com/zunjae/AnYme) |
| 1049 | AnYme X | Entertainment | sin dato | bajo | 2021-05-27 | GitHub | Unofficial Android Anime App for MyAnimeList | [zunjae/AnYme](https://github.com/zunjae/AnYme) |
| 1050 | SyncPlayer | Video Players & Editors | Java | bajo | 2021-02-16 | GitHub | Android app that uses the syncplay-java library. Should work with http://syncplay.pl protocol. | [mo3rfan/syncplayer](https://github.com/mo3rfan/syncplayer) ⚠archivado |
| 1051 | Cineaste | Entertainment | Kotlin | bajo | 2020-12-13 | GitHub | An Android Application to manage movies you would like to see and movies you have seen. | [spacepandas/cineaste-android](https://github.com/spacepandas/cineaste-android) |
| 1052 | BookShelf | Books & Reference | Java | bajo | 2020-10-19 | GitHub | An Open-Source Android App for books management | [smartjinyu/MyBookshelf](https://github.com/smartjinyu/MyBookshelf) |
| 1053 | Youtube audio player | Entertainment | Java | bajo | 2020-10-18 | GitHub | Youtube audio player for android - listen to your favorites songs on youtube without ads and in a background | [antonyhaman/youtube-audio-player](https://github.com/antonyhaman/youtube-audio-player) |
| 1054 | BookList | Books & Reference | Java | bajo | 2020-09-23 | GitHub | Android library to bridge between RecyclerView and sources like web page or database. Includes demonstrator (Google Books viewer) | [andviane/google-books-android-viewer](https://github.com/andviane/google-books-android-viewer) |
| 1055 | Mi Manga Nu | Entertainment | Java | bajo | 2020-07-23 | GitHub | *ES - Lector de Manga online / offline, gratuito y de código abierto. *EN - Manga reader online / offline, free and open source. *FR - Lecte… | [raulhaag/MiMangaNu](https://github.com/raulhaag/MiMangaNu) ⚠archivado |
| 1056 | yande | Entertainment | Dart | bajo | 2019-04-29 | GitHub | yande.re 的第三方 APP | [xiao-po/yande](https://github.com/xiao-po/yande) |
| 1057 | FreeMp | Entertainment | Java | bajo | 2019-02-26 | GitHub | Free Media Player (FreeMp) | [recoilme/freemp](https://github.com/recoilme/freemp) ⚠archivado |
| 1058 | Bhagavad Gita | Books & Reference | Java | bajo | 2019-02-07 | GitHub | Maximum compatible open-source Android App for the Bhagavad Gita | [niccokunzmann/bhagavad-gita-android](https://github.com/niccokunzmann/bhagavad-gita-android) |
| 1059 | SwpieView | Video Players & Editors | Java | bajo | 2019-01-10 | GitHub | A minimal Android image viewer | [err4nt/SwpieView](https://github.com/err4nt/SwpieView) |
| 1060 | BakaReader EX | Entertainment | Java | bajo | 2018-09-25 | GitHub | Light novel reader for android test project collab | [calvinaquino/LNReader-Android](https://github.com/calvinaquino/LNReader-Android) |
| 1061 | OpenStax CNX | Books & Reference | Java | bajo | 2017-08-08 | GitHub | Connexions Android App | [Connexions/CNXAndroid](https://github.com/Connexions/CNXAndroid) ⚠archivado |
| 1062 | Funkytunes | Entertainment | Kotlin | bajo | 2017-08-03 | GitHub | A streaming music player for Android, using torrents. | [funkyg/funkytunes](https://github.com/funkyg/funkytunes) |
| 1063 | Chord Reader | Books & Reference | Java | bajo | 2017-07-07 | GitHub | Android app for reading and transposing downloaded guitar chord charts. (unmaintained) | [nolanlawson/ChordReaderRoot](https://github.com/nolanlawson/ChordReaderRoot) |
| 1064 | Opengur | Entertainment | Java | bajo | 2017-05-13 | GitHub | Open source Imgur Android App | [Kennyc1012/Opengur](https://github.com/Kennyc1012/Opengur) |
| 1065 | DroidPlay | Video Players & Editors | Java | bajo | 2015-10-10 | GitHub | AirPlay client for Android | [tutikka/DroidPlay](https://github.com/tutikka/DroidPlay) |

## Huecos declarados

- **207 filas sin lenguaje** y **202 sin descripción**: son repositorios no consultables o sin esos datos en GitHub; se dejan vacíos, no se inventan.
- **No es una medición en vivo**: el censo de Appteka es la cosecha guardada en `orion-catalogo-audit` (2026-11-30) y las fechas de GitHub son de hoy. Una app puede haber cambiado entre las dos.
- **80 filas** cuyo origen no es GitHub (GitLab, Codeberg, SourceForge…) no tienen lenguaje ni descripción de GitHub; llevan su enlace directo.
- No se midieron permisos, firmas ni comportamiento de las apps: esto es un censo, no una auditoría de seguridad.

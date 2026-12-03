# CORRECCIONES · lo que dije mal y la medición que lo corrige

*Regla `CIMIENTOS/06` punto 5: dejar rastro. Una corrección sin acta es una corrección que volverá.*

| # | Lo que dije | Lo que mide el entorno | Cómo se detectó |
|---|---|---|---|
| 1 | «ShinKu **no** tiene baseline profile» | **Sí lo tiene**: `app/src/main/baseline-prof.txt`, 3,3 MB (el mismo tamaño que en Kisara) | `find -name 'baseline-prof*'` en el clon |
| 2 | «El diálogo de portada con `CachePolicy.DISABLED` es un defecto» | **Solo en el diálogo, y solo si la imagen no cambia.** En el **lector** es intencionado: el lector ya gestiona sus bitmaps y cachearlos duplicaría memoria | leer el contexto de `ReaderPageImageView` (líneas 485-500 de ShinKu) |
| 3 | «Clonar en `/tmp`» | **`/tmp` es tmpfs de 992 MB**; el taller es **`/var/tmp`** (20 GB) | `df -h /tmp` y escritura real de 300 MB |
| 4 | «1 GB de RAM» | **1.982 MB** | `free -m` |
| 5 | «Kototoro: 6.254 tests» | **4.503 `@Test`** en `src/test` (1.018 ficheros) | conteo restringido a `src/test` |
| 6 | «Kisara tiene el diálogo en `NovelCoverDialog.kt:135`» | **Tiene cuatro**: `NovelCoverDialog:135`, `AnimeImagesDialog:176`, `MangaCoverDialog:209`, `SaveImageNotifier:42` — y **tres en el lector** | `grep -rn memoryCachePolicy` |
| 7 | «AniZen no tiene reproductor de vídeo» | **medido solo en dependencias declaradas**; puede haberlo vía extensión o WebView | pendiente de comprobar en el código, no solo en el `.toml` |
| 8 | «El token fino con permisos de escritura ya puede abrir PRs» | Sigue dando **`403`** en repos públicos ajenos; el **clásico** sí funciona | dos intentos con cada credencial |

## La lección que ordena todas

**Un patrón de búsqueda que no encuentra algo no prueba que no exista.** El baseline profile de ShinKu
estaba donde tenía que estar; mi `find` miraba otra ruta. Antes de decir «no hay», se prueba una segunda
vía — y si no se probó, se dice «no lo encontré», no «no existe».

Eso es exactamente lo que advierte `L-12` de La Bandita: *«una fuente que parece vacía es la mentira más
fácil de creerse»*.

# DIEZ PROPUESTAS · qué es viable, qué cuesta y qué recomiendo

**Fecha:** 2026-12-06, 16:05 UTC (12:05 local) · Medido sobre `ShinKu@67434a0`, `AniZen@62cbfd9`, `Nox@04ac7a2`, `Kototoro@devel 656f3ec`, `kisara@main 58c6264`.
**Regla que se ha aplicado:** ninguna propuesta se aprueba «porque suena bien». Cada una lleva el fichero y la línea donde vive, o se dice expresamente que **no hay código todavía**.

---

## 0 · Primero lo que me obliga a corregirme

Tres cosas que ayer quedaron escritas y hoy **no son verdad**. Las corrijo antes de proponer nada:

| lo que se dijo | lo que hay |
|---|---|
| «AniZen: issues #109/#110/#111/#113 publicados en inglés» | **No estaban publicados.** AniZen solo tenía 5 issues (#1–#5). Los cuatro eran borradores locales. Los acabo de publicar: **#6, #7, #8, #9** |
| «Nox: issues 01–06 no publicables, permiso `pull`» | **Tengo `admin`** sobre `ProjectNox-org/project-nox-app`. Los seis están publicados: **#32–#37** |
| «ShinKu sin cambios» | Cierto de ayer, pero hoy hay **3 issues nuevos** (#7, #8, #9) medidos: el CI de `main` no existe de verdad, el baseline tiene 33.494 líneas y el motor tiene tres costes concretos |

Con eso, el recuento real de issues abiertos hoy: **Kototoro 2 · ShinKu 9 · AniZen 9 · Nox 6 · kisara 0**.

---

## 1 · Confirmación del progreso (lo que pide el punto 1)

### Hecho y verificado

| trabajo | prueba |
|---|---|
| Kisara PR #5 (arreglo MPV) | fusionado, `main` = `58c6264`, CI de `main` **verde** (run `47602168092`) |
| Kototoro PR #24 (CI filtrado + caché) | fusionado, `devel` = `656f3ec`, **verde en 15m45s** (run `47603971774`) |
| Kototoro PR #25 (JDK 21) | abierto, pendiente de un run que quepa |
| ShinKu 6 issues + AniZen 4 + Nox 6 | publicados y **leídos de vuelta byte a byte idénticos** |
| Re-verificación de hoy | 3 issues de ShinKu comentados con cifras nuevas; 3 de AniZen re-verificados |

### En curso
- **PR #22 Kototoro** (q85 + Robolectric): en borrador, con la verificación local completa y la de CI imposible por tiempo de compilación.
- **PR #25 Kototoro**: el arreglo es correcto; falta que un run quepa.

### Pendiente
- MPV de Kisara: fusión y CI verdes, **falta la confirmación manual en el móvil** (criterio escrito en el PR #5).

### Datos del ecosistema: lo que **no** puedo afirmar

Aquí tengo que ser directo, porque es la parte que más fácil sería adornar. **No hay base de datos de fuentes con métricas reales.** Lo que existe es un medidor en la app (`ui/sourcehealth/SourceHealthScreenModel.kt`, con `UpdateSourceHealth`, `LiveHealthScanState` y `performanceScore`), pero sus datos viven **solo en el dispositivo de cada usuario**. Desde aquí no tengo ningún volcado de: qué fuentes fallan, cuáles van lentas, cuáles ya no responden.

Lo que **sí** se puede afirmar, medido sobre el código:

| dato | valor |
|---|---|
| fuentes compiladas en la app | **11** (`source/online/`: 4 `en`, 2 `all`, 2 por delegación, más gestores) |
| fuentes que aportan las extensiones | dinámico, se descarga del repositorio de extensiones |
| idiomas de las fuentes integradas | `en` (4), `all` (2), delegado (3) |
| salud de fuentes | se mide en la app, **no se reporta a ningún sitio** |
| latencia histórica | no se guarda histórico, solo el último chequeo |

**Recomendación honesta:** si quiere decisiones sobre fuentes basadas en datos, hace falta un paso previo: que la app pueda **exportar** el informe de `sourcehealth` (ya existe la pantalla, falta el «exportar»). Es una tarde de trabajo y convierte «creo que X va lenta» en una tabla. Sin eso, cualquier priorización de fuentes sería inventada.

---

## 2 · Motor de renderizado de ShinKu (punto 2)

Esto ya no es una propuesta: está **medido y publicado** como issue **#8**. Resumen de lo que encontré:

| # | hallazgo | fichero:línea | coste |
|---|---|---|---|
| 1 | la página se decodifica a tamaño completo sin `BitmapFactory.Options` | `ImageUtil.kt:288` | ~24 MB por bitmap ARGB de 2000×3000; hasta 3 vivos en doble página |
| 2 | se re-codifica a **JPEG q100** en 6 sitios solo para entregarla al visor | `ImageUtil.kt:303/313/351/393/446/987` | re-codificado con pérdida en cada página |
| 3 | el resultado de la transformación **no se cachea** | `PagerPageHolder.kt:229-327` | volver atrás re-decodifica y re-codifica |
| 4 | `RGB_565` / `inPreferredConfig` | **0 ocurrencias** en `app/src/main` | nunca se intentó |

**Y un cierre honesto:** mi primera sospecha era que el decodificador de Coil tampoco muestreaba. **Es falso**: `data/coil/TachiyomiImageDecoder.kt:82/131/191` sí calcula `inSampleSize`. El problema es la ruta de transformación, no el decodificador.

**Opciones (A/B/C/D) y recomendación**, en el issue #8: **medir primero con el macrobenchmark que ya existe** (`macrobenchmark/.../StartupBenchmark.kt`), luego muestrear la decodificación (seguro, mecánico), luego cachear la transformación, y solo al final tocar el q100 (que cambia lo que ve el usuario y exige medir bytes+PSNR como en Kototoro #7).

---

## 3 · Issues pendientes: subidos y re-verificados (punto 3)

| repo | antes | ahora | re-verificación |
|---|---|---|---|
| ShinKu | 6 | **9** | #6 (7 ramas, no 6), #4 (25 ficheros, no 27), #2 (33.494 líneas) comentados hoy |
| AniZen | 5 | **9** | #1, #2 (37.789 líneas), #3 re-verificados hoy con comentario |
| Nox | 0 | **6** | publicados #32–#37 con el informe ya verificado ayer |
| Kototoro | 2 | 2 | #23 sigue abierto; PR #22/#25 con comentario de estado |

Cada uno lleva el criterio de verificación dentro. Ninguno se ha cerrado «porque sí»: los que siguen abiertos siguen siendo ciertos hoy.

---

## 4 · Las propuestas del feed, una por una

### 4.1 · Botón de búsqueda al añadir fuente — **VIABLE, y medio hecho**

**Lo medido:** el diálogo es `FeedDialogs.kt → FeedAddDialog`, y su cuerpo es literalmente:

```kotlin
text = { RadioSelector(options = sources, selected = selected) { selected = it } }
```

Un `RadioSelector` con **todas** las fuentes habilitadas, sin caja de texto. Con 9 fuentes se aguanta; con 40, no.

Y lo bueno: **el filtro ya existe en el modelo**. `ExtensionsScreenModel.kt:57-60` tiene `queryFilter`, con soporte de comas y `debounce` (`:92`). **La UI de extensiones nunca lo llama** — no hay ninguna `SearchBar` en `ExtensionsScreen.kt`.

- **Coste:** bajo. Un `OutlinedTextField` sobre el `RadioSelector` y un `remember { derivedStateOf }` para filtrar. Cero cambios de modelo.
- **Riesgo:** nulo (no toca datos).
- **Recomendación:** **hacerlo**, y de paso conectar el `queryFilter` que ya está escrito y sin usar. Es el mejor ratio de toda la lista.

### 4.2 · Banderas de idioma en vez de texto — **VIABLE con una salvedad importante**

**Lo medido:** el idioma se pinta en **3 sitios** (`SourcesScreen.kt:308-311`, `MigrateSourceScreen.kt:339-342`, `BaseSourceItem.kt:28`), siempre como texto de `LocaleHelper.getSourceDisplayName`.

**La salvedad, y es de fondo:** una bandera es **un país, no un idioma**. `en` no tiene bandera que no ofenda a medio mundo (🇬🇧/🇺🇸), `es` tampoco (🇪🇸/🇲🇽/🇦🇷…), y ShinKu tiene un idioma `"all"` y fuentes `"custom|…"` que **no son países en absoluto**. Komikku puede permitírselo porque su catálogo es más estrecho; aquí hay `all`.

- **Coste:** bajo en código (un mapa `lang → emoji`), **medio en decisiones** (qué bandera para `en`, qué para `all`).
- **Riesgo:** el de siempre — que un usuario coreano vea una bandera que no considera suya.
- **Recomendación:** **sí, pero como complemento, no como sustituto**: bandera pequeña **+** el código ISO (`EN`, `ES`, `ALL`) en mayúsculas al lado, y `contentDescription` con el nombre completo para lectores de pantalla. Es lo que hace que quepa menos y siga siendo accesible. Un `ALL` con un icono de globo en vez de bandera resuelve el caso que ninguna bandera resuelve.

### 4.3 · Feed global solo con fuentes elegidas — **YA EXISTE A MEDIAS; falta un modo**

**Lo medido:** `FeedScreenModel.kt:348-372` ya tiene exactamente esto:

```kotlin
val pinnedSources = sourcePreferences.pinnedSources().get()
...
if (sourceFilterMode == "pinned" && pinnedSources.isNotEmpty()) { ... }
```

Con preferencias `feedSourceFilter` y `feedLanguageFilter` (`:356-357`). Es decir: **los dos primeros modos que pide (fijadas / todas) ya están**. Lo que **no** existe es el tercero: un **grupo personalizado** distinto de «fijadas».

- **Coste:** bajo-medio. Una preferencia nueva `feedSourceGroup` (lista de IDs) y un modo `"custom"` en el mismo `if`, más una pantalla de selección.
- **Riesgo:** bajo, pero hay una trampa ya escrita en el código: si `pinned` queda vacío, cae a `filtered` sin avisar (`:370`). Con grupos personalizados esa trampa se multiplica: hay que decir en pantalla «tu grupo está vacío, mostrando todas».
- **Recomendación:** **hacerlo**, como tercer valor del mismo desplegable que ya existe (no una pantalla nueva). Barato y coherente con lo que hay.

### 5.1 · Filtro Safe / +18 / Mixto en las pestañas de fuentes — **VIABLE, y hay una base real**

**Lo medido:** ya existe `Extension.isNsfw` (`extension/model/Extension.kt:17`) y ya existe la preferencia `showNsfwSource` (`SourcePreferences.kt:36`). Y la pantalla de extensiones **ya marca** las NSFW en rojo (`ExtensionsScreen.kt:517`).

Lo que **no** existe: un filtro de tres estados en la lista de fuentes. Hoy es un booleano global, no un selector por pestaña.

- **Coste:** bajo. El dato ya viaja; es una preferencia `Int` (0=safe, 1=mixed, 2=adult) y un `filter` en la lista.
- **Riesgo:** bajo. El riesgo real es de producto: **un filtro no es un control parental** — se cambia en dos toques y no pide nada. Si la intención es «que no aparezca», esto no lo consigue; si es «que no me lo enseñe por defecto», sí.
- **Recomendación:** **hacerlo**, con el nombre `Contenido` y tres estados, y dejando el ajuste global existente como está (no romper lo que ya usa la gente).

### 5.2 · Clasificación por formato (Manga/Manhwa/Manhua/Cómic) — **NO VIABLE como filtro fiable hoy**

Esta es la que tengo que frenar, y con datos.

**Lo medido:** en el modelo de datos **no existe el formato**. Buscado `manhwa`, `manhua`, `doujin`, `webtoon` en `domain/src/main` y en `app/.../domain`: **0 campos**. Lo único parecido es `SManga.getGenres()` (`domain/manga/model/SManga.kt:17`), que son **etiquetas de la fuente**, en texto libre, distintas en cada fuente y en el idioma de cada fuente.

Es decir: el «formato» **no es un dato que la app tenga**; habría que **inferirlo** del género (buscar «Manhwa» dentro de la lista de géneros), y esa inferencia:

1. Falla en toda fuente que no etiquete el origen (la mayoría).
2. Falla en los cómics y en las obras que son manhwa sin decirlo.
3. Falla en las 11 fuentes integradas: son hentai/doujin, no catalogan «manhwa».

- **Coste real:** alto (un clasificador + mantenimiento por fuente), y el resultado sería **aproximado y silenciosamente erróneo** en los casos que más importan.
- **Riesgo:** peor que no tenerlo — un filtro que dice «Manhwa» y esconde la mitad de los manhwas es una promesa incumplida.
- **Recomendación:** **no hacerlo como filtro de origen**. En su lugar, **dos cosas que sí son ciertas**: (a) filtro por las **etiquetas/géneros que la propia fuente declara**, tal cual, sin reinterpretarlas; (b) si más adelante se quiere origen real, eso se resuelve **en las extensiones** (que declaren `format`), no adivinándolo en la app.

### 5.3 · Filtros para excluir contenido (IA, Yaoi, Yuri, Furry) — **VIABLE solo como «excluir etiquetas»**

**Lo medido:** no hay ninguna etiqueta de «contenido hecho con IA» en el modelo; Yaoi/Yuri/Furry **sí** aparecen, pero como géneros de texto libre de cada fuente, con nombres distintos (`Yaoi` / `Boys Love` / `BL` / `Shounen Ai`).

- **Viabilidad:** como **función genérica de exclusión de etiquetas** — «no me muestres nada cuyo género contenga X» — es **barata y honesta**: la app no juzga, obedece al usuario.
- **Lo que no es viable:** una lista fija de cuatro cosas que la app conozca por su nombre. No las conoce, y cada fuente las llama distinto.
- **Riesgo:** bajo, con un aviso: en modo «excluir» es fácil esconder el 90 % del catálogo sin darse cuenta. Hace falta mostrar **cuántos se han ocultado** y un botón para deshacer (el mismo patrón que el issue #109 de AniZen pide para «hide in library»).
- **Recomendación:** **sí**, pero como **exclusión de etiquetas configurable** (la misma pieza que 5.4), no como cuatro interruptores con nombres que la app finge conocer.

### 5.4 · Búsqueda por etiquetas tipo Booru — **VIABLE, y ya hay un motor de filtros que lo soporta**

**Lo medido:** el API de fuentes ya trae un sistema de filtros completo, `source-api/.../model/Filter.kt`:

```
Header · Separator · Select · Text · CheckBox · TriState · Group · Sort · AutoComplete
```

`AutoComplete` y `Group` son literalmente lo que un Booru usa para etiquetas. Y `BrowseSourceScreenModel.kt:162` ya los pide y aplica (`source.getFilterList()`).

- **Lo que ya existe:** búsqueda con los filtros **de la fuente**, por fuente.
- **Lo que no existe:** un lenguaje común entre fuentes (`tagA -tagB OR tagC`), guardar combinaciones (hay `saved_search`, sí) y aplicarlas **en el feed** (que no pasa por el filtro de una fuente concreta).
- **Coste:** **alto pero acotado**. Tres fases honestas:
  1. **Exclusión global de etiquetas** (la de 5.3): barata, sirve ya, y es el 80 % del valor percibido.
  2. **Editor de combinación** por fuente, guardable con el `saved_search` que ya existe.
  3. **Sintaxis común** (`-tag`, `OR`): solo tiene sentido si las fuentes comparten vocabulario, y **no lo comparten**. Traducir `-Yaoi` a cada fuente es un proyecto en sí.
- **Recomendación:** **fase 1 ahora; fase 2 después; fase 3 no** hasta que exista un diccionario de etiquetas propio. Prometer sintaxis Booru entre 40 fuentes que no comparten vocabulario es prometer algo que se rompe en la primera fuente nueva.

---

## 6 · Orden que recomiendo (y por qué)

| # | propuesta | coste | riesgo | por qué en este puesto |
|---|---|---|---|---|
| 1 | **4.1 buscador al añadir fuente** | bajo | nulo | medio hecho ya; el filtro existe sin usar |
| 2 | **CI de `main` (ShinKu #7)** | bajo | bajo | sin CI, todo lo demás se verifica a ciegas |
| 3 | **5.1 Safe/+18/Mixto** | bajo | bajo | el dato (`isNsfw`) ya existe |
| 4 | **4.3 grupo personalizado del feed** | bajo-medio | bajo | dos de los tres modos ya están |
| 5 | **4.2 banderas + código ISO** | bajo | medio (decisión) | es diseño; necesita su decisión de producto |
| 6 | **5.3 exclusión de etiquetas** | medio | medio | es la base real de 5.4 |
| 7 | **motor (#8): medir → muestrear → cachear** | medio | bajo | medir primero evita tres cambios a ciegas |
| 8 | **5.4 fase 2 (combinaciones guardadas)** | alto | medio | encima de 5.3 |
| — | 5.2 formato por origen | alto | **alto** | **no**: el dato no existe; hay que crearlo en las extensiones |
| — | 5.4 fase 3 (sintaxis Booru común) | muy alto | alto | **no** hasta tener diccionario propio |

---

## 7 · Lo que le pido decidir (cuestionario, G30)

**Q1 · Banderas (4.2).** ¿(a) bandera + código ISO, como recomiendo; (b) solo bandera, más limpio pero `all`/`en` quedan mal; (c) solo código ISO, sin banderas, cero riesgo cultural?
→ Recomiendo **(a)**.

**Q2 · Formato (5.2).** ¿(a) se descarta como filtro de origen y se apuesta por etiquetas de la fuente; (b) se intenta inferir del género, aceptando que fallará; (c) se abre una vía en las extensiones para que declaren `format` (correcto, pero es trabajo del lado de las extensiones)?
→ Recomiendo **(a) ahora y (c) como proyecto aparte**, nunca **(b)**.

**Q3 · Orden de ejecución.** ¿Empiezo por el bloque barato (1, 2, 3, 4 de la tabla) y le presento el motor medido después, o prefiere **motor primero** porque es lo que más se nota al leer?
→ Recomiendo **bloque barato primero**: son cuatro cambios pequeños y deja el motor con medición en vez de con fe.

**Q4 · Datos de fuentes.** ¿Quiere que añada el **exportar informe de salud** (para tener datos reales de fuentes), o lo dejamos y trabajamos solo con datos de código?
→ Recomiendo **añadirlo**: es la única forma de que la próxima conversación sobre fuentes tenga números y no impresiones.

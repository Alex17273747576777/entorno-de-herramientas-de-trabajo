# NOX · qué es de verdad (medido 2026-12-03)

*Respuesta a la pregunta que dejaste abierta: «no lo sé, averígualo tú». Medido sobre el clon de
`ProjectNox-org/project-nox-app`, HEAD `b550c03`.*

## 1 · La respuesta corta

**Nox es un fork de Mihon/Komikku**, exactamente el mismo linaje que Kisara y ShinKu. No es un cliente
propio:

| Comprobación | Dato |
|---|---|
| `namespace` en `app/build.gradle.kts` | **`eu.kanade.tachiyomi`** — el paquete heredado, sin renombrar |
| `applicationId` | `org.projectnox.nox` (con sufijos `.dev`, `.foss`, `.debug`, `.benchmark`) |
| Ficheros Kotlin que mencionan `eu.kanade` | **1.261** de 1.576 |
| Ficheros que mencionan `com.shinku` | 0 |
| Ficheros que mencionan `mihon` | 204 |
| Lenguajes | **0 ficheros Dart, 0 TypeScript** — es Kotlin/Android puro |

Traducción: **todos los hallazgos de Kisara y ShinKu aplican a Nox**, con una diferencia a su favor que
se explica abajo. Eso ahorra redescubrir tres veces lo mismo, que era el motivo de medirlo antes.

## 2 · Lo único que Nox hace mejor que los otros tres

```toml
# gradle/mihon.versions.toml
android-sdk-compile = "37.2"
android-sdk-target  = "36"
android-sdk-min     = "26"
```

**Nox declara `compileSdk 37.2`.** Es **el único de los cuatro proyectos que compila contra Android 17**.
Y lo hace bien: `compile` en 37.2 y `target` en 36, que es la combinación correcta — compilar contra lo
nuevo sin reclamar comportamiento nuevo. Es exactamente lo que intenté forzar en Kisara y no se podía
porque su build no acepta el decimal.

**Consecuencia práctica:** la pregunta «¿Android 17 para Kisara o para Nox?» tiene respuesta medida —
**para Nox**, y ya está hecho. Kisara no puede mientras su `AndroidConfig.kt` declare `Int`.

## 3 · Tamaño

| Módulo | Líneas Kotlin |
|---|---|
| **app** | **211.913** |
| domain | 5.624 |
| presentation-core | 5.225 |
| source-api | 4.572 |
| data | 3.166 |
| ppocr-sdk | 2.088 |

**16 módulos**, entre ellos `dbnet-native`, `ppocr-sdk` (OCR) y un módulo `baseline-profile` completo con
`BaselineProfileGenerator`, `StartupProfileGenerator` y `StartupBenchmarks`.

## 4 · Tests: el mejor de los cuatro

| Proyecto | `src/test` | `androidTest` |
|---|---|---|
| Kisara | **9** | 0 |
| ShinKu | 48 | 14 |
| Kototoro | 1.018 (JVM) | — |
| **Nox** | **126** | **5** |

Con 211.913 líneas en `app`, 126 ficheros de test sigue siendo poco, **pero es 14 veces más que Kisara**
con la mitad de código. Nox no parte de cero en esto.

## 5 · Los defectos heredados, presentes

```
app/src/main/java/eu/kanade/presentation/manga/components/MangaCoverDialog.kt:171
    .memoryCachePolicy(CachePolicy.DISABLED)
app/src/main/java/eu/kanade/tachiyomi/ui/reader/viewer/ReaderPageImageView.kt:416 / 498
    .memoryCachePolicy(CachePolicy.DISABLED)      ← en el lector es intencionado
app/src/main/java/eu/kanade/tachiyomi/ui/reader/SaveImageNotifier.kt:38
    .memoryCachePolicy(CachePolicy.DISABLED)
```

**El mismo patrón, cuarta vez.** Diálogo de portada + notificador de guardado: los dos sitios donde
desactivar la caché cuesta memoria y red. (En el lector, no: allí es deliberado, medido ayer.)

## 6 · Dependencias de JitPack: las 13 responden `ok`

```
com.github.jmir1/ffmpeg-kit                    1.18                   ok
com.github.Diegopyl1209/torrentserver-aniyomi  c18f58e51b             ok
com.github.tdlibx/td                           1.8.6                  ok
com.github.tachiyomiorg/DirectionalViewPager   1.0.0                  ok
com.github.arkon/FlexibleAdapter               3268efe4               ok
com.github.mihonapp/image-decoder              e03b81e18a             ok
com.github.mihonapp/injekt                     91edab2317             ok
com.github.gpanther/java-nat-sort              natural-comparator-1.1 ok
com.github.chrisbanes/PhotoView                2.3.0                  ok
com.github.zhanghai/quickjs-java               547f5b1597             ok
com.github.mihon/sqldelight-androidx-driver    0637a964a1             ok
com.github.tachiyomiorg/subsampling-…          66e0db195d             ok
com.github.mihon/unifile                       08f224c8f9             ok
```

**Ojo al detalle que casi me hace dar una falsa alarma:** Nox usa **el mismo artefacto** que rompió el
build de Kisara (`com.github.arkon.FlexibleAdapter:flexible-adapter`), pero con **otra versión**
(`3268efe4` en vez de `c8013533`). Esa versión **sí existe**. Si alguien «arreglara» Nox copiando el
parche de Kisara sin mirar, cambiaría un artefacto válido por otro — sin daño, pero sin motivo.

## 7 · La corrección que me tuve que hacer a mitad

Mi primera comprobación dijo que 3 de las 13 estaban «problemáticas» con `status: none`. **Era falso, y
el fallo era mi lector:** construía la URL de JitPack con el nombre del **módulo** como si fuera el
**repositorio**.

```
mal:   com.github.arkon.FlexibleAdapter/flexible-adapter:3268efe4   -> 404
bien:  com.github.arkon/FlexibleAdapter:3268efe4                    -> ok
```

Y la calibración que lo demuestra, con el coordinado que **sí** rompió Kisara:

| Coordinado | `status` | POM |
|---|---|---|
| `c8013533` (el que rompió el build) | **`Error`** | **404** |
| `3268efe4` (el de Nox) | `ok` | 200, 1.258 B |
| `844a070` (el que funcionó) | `ok` | 200, 1.576 B |

**Señal válida = `status` `Error` **y** POM 404.** `status: none` era una URL inexistente, no un artefacto
roto. Es L-12 de La Bandita otra vez: *«una fuente que parece vacía es la mentira más fácil de creerse»*.

## 8 · Lo que esto cambia en el plan

1. **Nox hereda los mismos cuatro defectos**: caché del diálogo, permisos incoherentes, JitPack fijado por
   commit, monolito `app`. Arreglarlos aquí y llevarlos a los otros tres es el orden eficiente.
2. **Nox es el único que compila contra Android 17** y ya tiene baseline profile con generador propio:
   sirve de **referencia** para los otros, no de alumno.
3. **Nox es compilable ya**: 13 de 13 dependencias vivas, sin el bloqueo de Kisara.

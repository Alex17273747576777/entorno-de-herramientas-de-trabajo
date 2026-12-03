# KISARA · escaneo integral (2026-12-03)

*Medido sobre el clon de `/var/tmp/taller/kisara`, rama `main` del fork (que ya trae el arreglo de
dependencia). Cada fila salió de un comando. Lo que no se pudo medir, se dice.*

## 1 · Tamaño del proyecto

| Módulo | Líneas Kotlin | Nota |
|---|---|---|
| **app** | **415.173** | el 88 % del código vive aquí: monolito real |
| domain | 15.502 | |
| data | 9.478 | |
| source-api | 7.279 | contrato de extensiones |
| presentation-core | 5.926 | |
| source-local | 2.717 | |
| presentation-widget | 493 | |
| core-metadata | 250 | |
| buildSrc | 213 | |
| telemetry | 141 | |
| macrobenchmark | 122 | |
| flagkit, i18n, i18n-kmk, i18n-sy | 0 | módulos solo de recursos |

**17 módulos en `settings.gradle.kts`.** El desequilibrio app/módulos es el hallazgo de estructura: casi
todo el código está en un módulo que se recompila entero en cada cambio.

## 2 · Tests: el dato que duele

| | Ficheros |
|---|---|
| `src/test` (JVM) | **9** |
| `src/androidTest` | **0** |

**9 ficheros de test para 415.173 líneas de Kotlin en `app`.** Y hay `macrobenchmark` con
`StartupBenchmark`, es decir: están medidos los tiempos de arranque pero **no hay red de seguridad de
comportamiento**. Cualquier refactor grande en `app` es a ciegas.

> Esto es lo más valioso que se puede ofrecer al autor, y es **barato**: no hay que tocar el código, hay
> que empezar a cubrirlo. Es la propuesta con mejor relación beneficio/riesgo de todo el proyecto.

## 3 · Dependencias: 9 de JitPack, **las 9 responden `ok`**

Comprobadas una por una contra `https://jitpack.io/api/builds/...`:

| Artefacto | Versión | Fijada por | Estado |
|---|---|---|---|
| `android-shortcut-gradle-plugin` | 0.2.0 | tag | ok |
| `UniFile` | `084a54140a` | commit | ok |
| `sqlite-android` | `665608662e` | commit | ok |
| `injekt` | `91edab2317` | commit | ok |
| `subsampling-scale-image-view` | `66e0db195d` | commit | ok |
| `image-decoder` | `41c059e540` | commit | ok |
| `java-nat-sort` | natural-comparator-1.1 | tag | ok |
| `PhotoView` | 2.3.0 | tag | ok |
| `DirectionalViewPager` | 1.0.0 | tag | ok |

**Total declaradas: 48.** Las 21 de Maven Central no dependen de JitPack. **Ninguna versión dinámica ni
`-SNAPSHOT`**: todo fijado. Eso es buena disciplina y hay que decirlo también.

**Pero el riesgo sigue ahí:** **6 de las 9 están fijadas por *commit***, y JitPack puede perder el
artefacto de un commit cuando reconstruye. Es exactamente el fallo que dejó el build roto. La fragilidad
no era una dependencia mala: era el **modelo** de fijar por commit en un servicio que reconstruye.

## 4 · Rendimiento: lo que ya hace bien y lo que no

- **`baseline-prof.txt` de 3,3 MB YA EXISTE** en `app/src/main/`. Baseline profile generado y versionado.
  Eso es lo que en ShinKu **no** aparece y sería la mejora de arranque más barata.
- **3,3 MB de perfil es enorme.** Un baseline profile útil suele pesar decenas o cientos de KB; 3,3 MB
  sugiere que se perfilaron recorridos muy amplios. Merece mirarse: un perfil inflado también cuesta en
  el arranque (se verifica al instalar).
- Sin `maxSizePercent` en la caché de Coil: no se encontró configuración equivalente a la de ShinKu
  (`memoryCache(MemoryCache.Builder().maxSizePercent(context, 0.4))`).

## 5 · El defecto repetido: caché de memoria desactivada a mano

`app/src/main/java/eu/kanade/presentation/entries/novel/components/NovelCoverDialog.kt:135`

```kotlin
memoryCachePolicy(CachePolicy.DISABLED)
```

**Es la tercera vez que aparece el mismo patrón**, y ya no es casualidad de un proyecto:

| Proyecto | Fichero | Línea |
|---|---|---|
| ShinKu | `MangaCoverDialog.kt` | 173 |
| AniZen | `AnimeCoverDialog.kt` | 171 |
| **Kisara** | `NovelCoverDialog.kt` | **135** |

Los tres vienen del linaje Mihon/Tachiyomi/Komikku y **los tres arrastran la misma línea**. En un diálogo
que se abre y se cierra, cada apertura vuelve a pedir por red y a decodificar. **Un condicional de dos
líneas en cada uno** (desactivar solo cuando el usuario acaba de cambiar la portada) lo arregla.

**Esto es una propuesta conjunta para los tres proyectos, con la misma evidencia.**

## 6 · Peso del repositorio

| Fichero | Tamaño | Juicio |
|---|---|---|
| `app/src/main/assets/taxonomy/canonical_tags.json` | **7,1 MB** | legítimo, pero se carga en memoria: vigilar |
| **`logcat_dump.txt`** | **5,6 MB** | **basura de depuración versionada**. No debería estar en el repo |
| `app/src/main/baseline-prof.txt` | 3,3 MB | legítimo, ver §4 |

## 7 · Permisos y raya legal

19 permisos; **2 sensibles**: `MANAGE_EXTERNAL_STORAGE` y `QUERY_ALL_PACKAGES`.

- `QUERY_ALL_PACKAGES` es **necesario** para una app de extensiones (tiene que ver qué extensiones hay
  instaladas). Justificado.
- `MANAGE_EXTERNAL_STORAGE` sí es discutible: Google lo restringe a apps cuyo núcleo sea un gestor de
  ficheros. Para descargas y backups existe `SAF` (`ACTION_OPEN_DOCUMENT_TREE`), que es **lo que la propia
  app ya usa en su asistente inicial** (medido con `uiautomator`: «Select a folder»).
  **Incoherencia real: pide el permiso total y luego usa SAF.** Eso es un hallazgo publicable.

## 8 · Lo que este escaneo aporta a ShinKu

| Hallazgo de Kisara | Traslado a ShinKu |
|---|---|
| `baseline-prof.txt` versionado y funcionando | **ShinKu tiene el `macrobenchmark` pero no se encontró el perfil: es la mejora de arranque más barata** |
| 9 tests para 415 k líneas | ShinKu, con 225 ficheros de UI, merece que se mida su cobertura antes de tocarla |
| Caché `DISABLED` en el diálogo de portada | **mismo defecto, línea 173 de `MangaCoverDialog.kt`** |
| `logcat_dump.txt` de 5,6 MB | comprobar si ShinKu arrastra basura parecida |
| `MANAGE_EXTERNAL_STORAGE` + SAF a la vez | comprobar lo mismo en ShinKu y AniZen |

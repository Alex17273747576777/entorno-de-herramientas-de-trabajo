# KISARA · tests, y tres hallazgos que no estaban en la lista

*2026-12-03. Klon `--depth 1` de `Alex17273747576777/Kisara`, HEAD `141790c`. Todo lo que sigue está
medido en este entorno, con el comando al lado.*

---

## 1 · Los tests de Kisara: 71, no 10. Y 61 estaban escondidos

Ayer conté «9 ficheros de test en `src/test`». Hoy los ejecuté, y el recuento real es otro:

| Tarea | Tests | Fallos | Omitidos | Tiempo |
|---|---|---|---|---|
| `:app:testDebugUnitTest` | **10** | 0 | 1 | 24m 32s (build completo) |
| `:domain:testDebugUnitTest` | **61** | 0 | 0 | 38s (incremental) |
| **Total** | **71** | **0** | 1 | |

```
$ ./gradlew :app:testDebugUnitTest      -> BUILD SUCCESSFUL in 24m 32s
$ ./gradlew :domain:testDebugUnitTest   -> BUILD SUCCESSFUL in 38s
```

**El hallazgo:** `:app:testDebugUnitTest` **no ejecuta los tests de `:domain`**. Hay seis ficheros en
`domain/src/test/` —`ChapterRecognitionTest` (34 tests), `FetchIntervalTest` (10),
`MissingChaptersTest` (6), `LibraryFlagsTest` (5), `GetApplicationReleaseTest` (4),
`GranularScoreCalculatorTest` (2)— que solo corren si alguien pide esa tarea por su nombre.

> Quien ejecute «los tests de Kisara» con una sola tarea **se deja el 86 % de las pruebas fuera**
> y ve un `BUILD SUCCESSFUL` verde. Es la misma clase de verde falso de la regla R-2, esta vez
> producido por Gradle en vez de por un script mío.

**Lo que hay que hacer en CI:** ejecutar `./gradlew test` (agregado) o enumerar `:app:` y `:domain:`.

---

## 2 · Kisara compila contra Android 36, no contra 37

```kotlin
// buildSrc/src/main/kotlin/mihon/buildlogic/AndroidConfig.kt
const val COMPILE_SDK = 36
const val TARGET_SDK = 36
const val MIN_SDK = 26
```

Es `Int`, así que **no acepta `37.2`** — que es exactamente lo que Android 17 requiere. Confirma la
medición del bloque anterior: **el único de los cuatro proyectos que puede tocar Android 17 es Nox**,
que ya lo hace con `compile 37.2 / target 36`. En Kisara haría falta cambiar el tipo a `String` en
todo el `buildSrc`; es una migración, no un número.

---

## 3 · HALLAZGO GRAVE: el ajuste del reproductor se pierde en silencio

En `app/src/main/java/eu/kanade/presentation/more/settings/Preference.kt:179`:

```kotlin
if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R &&
    Environment.isExternalStorageManager()) {
    val inputFile = storageManager.getMPVConfigDirectory()?.createFile(fileName)
    inputFile?.openOutputStream()?.bufferedWriter()?.use { writer -> writer.write(value) }
    preference.set(value)          // <-- solo se guarda DENTRO del if
}
return true                        // <-- siempre devuelve true: la UI no se entera
```

Y el permiso:

```xml
<!-- app/src/main/AndroidManifest.xml:12 -->
<uses-permission android:name="android.permission.MANAGE_EXTERNAL_STORAGE"
    tools:ignore="ScopedStorage" />
```

**La cadena del fallo, medida:**

1. `getMPVConfigDirectory()` → `baseDir?.findFile(...)` (`StorageManager.kt:170`).
2. `baseDir` se asigna desde una **URI de árbol SAF**: `baseDir = getBaseDir(uri)` (`StorageManager.kt:74`).
3. Escribir en un `UniFile` SAF **no requiere** `MANAGE_EXTERNAL_STORAGE`. El permiso no hace falta aquí.
4. Pero el `if` exige `isExternalStorageManager()`.
5. Y Kisara **nunca pide ese permiso en ejecución**: la única referencia en todo `app/src/main` es esa
   comprobación. No hay `ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION` en ninguna pantalla.

**Consecuencia:** si el usuario no ha concedido «acceso a todos los ficheros» por su cuenta (y la app
no se lo pide), entra en la pantalla del editor de MPV, escribe, sale — y **el ajuste no se guardó y no
se avisó de nada**. El prefijo se corrompe sin que nadie lo sepa.

**Reproducción:**
```
grep -rn "MANAGE_EXTERNAL_STORAGE" app/src/main        # 1 sola aparición: el manifiesto
grep -rn "isExternalStorageManager" app/src/main       # 1 sola: esta comprobación
grep -rn "ACTION_MANAGE_APP_ALL_FILES_ACCESS" app/src/main   # 0: nunca se solicita
grep -n -A3 "fun getMPVConfigDirectory" domain/src/main/java/tachiyomi/domain/storage/service/StorageManager.kt
```

**Arreglo mínimo:** escribir siempre (el `UniFile` SAF ya gestiona el permiso), y no tocar
`preference.set` desde dentro del `if`. Una línea de condición, no una migración.

---

## 4 · `logcat_dump.txt`: 5,9 MB de registro de un móvil real, versionado en la raíz

```
logcat_dump.txt · 5.883.273 B · 44.541 líneas · en la RAÍZ del repo · SIN ignorar por .gitignore
```
`git ls-files logcat_dump.txt` → versionado.

**No lo referencia ningún fichero** del proyecto (`grep -rn logcat_dump` sobre `*.kt`, `*.kts`, `*.xml`
→ 0 resultados). Es basura de depuración subida por error.

**Y contiene datos de un dispositivo real:**

| Qué | Cuánto |
|---|---|
| Rutas del almacenamiento del usuario | `608` apariciones de `/storage/emulated/0/Aaaaa/Otaku/Komikku` |
| Nombres de carpetas de biblioteca | `downloads/3Hentai`, `translations/3Hentai` |
| Apps de terceros instaladas en el móvil | ≥12, entre ellas `com.redsoft.appkiller`, `com.github.cvzi.screenshottile`, `com.sachinmandawi.telegramdrive`, `com.draco.buoy.services` |
| Volcados de fallo nativo | `--------- beginning of crash`, `F DEBUG : #01 pc …` |

**No es solo peso:** es la lista de aplicaciones instaladas de una persona concreta, publicada en un
repo. El `.gitignore` no lo cubre y llevará ahí desde que se subió.

**Hecho:** copia comprimida a la nube (`kisara-logcat_dump-2026-12-03.txt.gz`, **585.683 B**, de
5.883.273 — comprime 10:1) antes de tocar nada, con su `sha256`
`1aa82c598bfe727dab25f07455f543fa6702c1941d1ddc947009ee9243d19abf` del original.

---

## 5 · Kisara publica APKs sin firmar

```kotlin
// app/build.gradle.kts — cinco buildTypes hacen lo mismo
signingConfig = debug.signingConfig
```

No hay bloque `signingConfigs` en ningún `.gradle.kts` del proyecto, así que `debug.signingConfig`
es el certificado de depuración de la máquina que compila. El workflow de CI firma **después**, con
`apksigner` y el keystore de los secretos (`.github/workflows/build.yml:66`).

**Consecuencia:** cualquiera que compile el repo localmente y publique el APK produce una firma
distinta. Para quien instala, es «otra app»: no actualiza, hay que desinstalar, y se pierden los datos.
No es un fallo de compilación; es un fallo de distribución que aparece semanas después.

---

## 6 · Los `CachePolicy.DISABLED`: 8, y solo 3 son intencionados

| Fichero:línea | Veredicto |
|---|---|
| `NovelCoverDialog.kt:135` | defecto (caché apagada en un diálogo de portada) |
| `AnimeImagesDialog.kt:176` | defecto |
| `MangaCoverDialog.kt:209` | defecto |
| `SaveImageNotifier.kt:42` | defecto |
| `presentation-widget/…/BaseUpdatesGridGlanceWidget.kt:135` | defecto |
| `ReaderPageImageView.kt:351, 398, 475` | **intencionados** (reintento con `BufferedSource`) |

Coincide con lo medido ayer en ShinKu y Nox: **el mismo patrón, cuarta vez**. Los tres del lector no se
tocan; los otros cinco sí.

---

## 7 · Presupuesto

`/home/user`: **34 MB / 322 ficheros**. El SDK sigue en `/var/tmp`, como manda R-1. El taller aguanta
97 MB de Kisara + 8 GB de swap en uso durante el build.

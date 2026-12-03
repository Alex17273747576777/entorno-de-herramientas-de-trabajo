# El ajuste «MPV config» no se guarda, y el editor de ficheros escribe donde el reproductor no lee

*Corregido: una versión anterior de este issue afirmaba que la app «nunca solicita»
`MANAGE_EXTERNAL_STORAGE`. Es falso: se solicita en `StorageManager.allowAccessStorage`, solo cuando el
dispositivo no tiene selector de documentos. La afirmación venía de un `grep` limitado a `app/src/main`
que no miraba `domain/`. Lo demás está re-verificado sobre `141790c`.*

## Reproducción

```bash
git clone --depth 1 https://github.com/Alex17273747576777/Kisara.git && cd Kisara

# 1. el permiso sí se pide, pero solo en un camino poco frecuente
grep -rn "ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION" --include=*.kt . --exclude-dir=build
grep -n -A12 "fun allowAccessStorage" domain/src/main/java/tachiyomi/domain/storage/service/StorageManager.kt

# 2. el ajuste solo se guarda dentro de un if que es falso en el uso normal
sed -n '176,196p' app/src/main/java/eu/kanade/presentation/more/settings/Preference.kt

# 3. el reproductor lee el mpv.conf de filesDir, no de la carpeta del usuario
grep -n -A6 "private fun setupPlayerMPV" app/src/main/java/eu/kanade/tachiyomi/ui/player/PlayerActivity.kt
```

## Fallo 1 · el ajuste se pierde en silencio

`app/src/main/java/eu/kanade/presentation/more/settings/Preference.kt:177`

```kotlin
if (fileName != null) {
    val storageManager: StorageManager = Injekt.get()
    if (SDK_INT >= R && Environment.isExternalStorageManager()) {   // falso en el uso normal
        val inputFile = storageManager.getMPVConfigDirectory()?.createFile(fileName)
        inputFile?.openOutputStream()?.bufferedWriter()?.use { it.write(value) }
        preference.set(value)                     // <- el valor se guarda SOLO aquí
    }
}
return true                                       // <- la UI dice «guardado» siempre
```

El permiso solo se pide en esta rama:

```kotlin
// StorageManager.kt:199
if (isIntentAvailable(context, documentTreeIntent)) {
    pickStorageLocation()          // camino normal: selector SAF, sin pedir el permiso
} else {
    handleStoragePermission(...)   // pide MANAGE_EXTERNAL_STORAGE solo aquí
}
```

Y escribir por SAF (`getMPVConfigDirectory()` → `baseDir`, resuelto desde una URI de árbol) **no
necesita** ese permiso. La condición no protege de nada: solo impide guardar.

**Efecto:** el usuario edita «MPV config», sale, y el valor no está. Sin aviso.

## Fallo 2 · el editor escribe donde el reproductor no lee

`PlayerActivity.setupPlayerMPV():468` construye el fichero que MPV consume desde **almacenamiento
interno**:

```kotlin
val mpvDir = UniFile.fromFile(applicationContext.filesDir)!!.createDirectory(MPV_DIR)!!
val mpvConfFile = mpvDir.createFile("mpv.conf")!!
advancedPlayerPreferences.mpvConf().get().let { mpvConfFile.writeText(it) }   // <- del ajuste
```

Mientras que el editor de ficheros
(`PlayerSettingsEditorScreenModel`) escribe en `<carpeta base del usuario>/mpv-config/`.

Son dos sitios distintos. Quien edite el `mpv.conf` desde el editor y luego reproduzca no verá ningún
cambio, porque el reproductor reescribe su copia desde el ajuste.

## Arreglo propuesto para el fallo 1 (un fichero, +14/−3)

```kotlin
val inputFile = storageManager.getMPVConfigDirectory()?.createFile(fileName)
val escrito = runCatching {
    inputFile?.openOutputStream()?.bufferedWriter()?.use { writer -> writer.write(value) }
    inputFile != null
}.getOrDefault(false)
if (escrito) {
    preference.set(value)
}
```

El fallo 2 necesita decisión de producto (¿el editor escribe el ajuste, o el reproductor lee del
editor?) y prueba con reproducción real. **No se propone a ciegas.**

## Verificado en este entorno

| Comprobación | Resultado |
|---|---|
| `./gradlew :app:compileDebugKotlin` con el arreglo | **BUILD SUCCESSFUL in 1m 26s** |
| `./gradlew :app:testDebugUnitTest` | BUILD SUCCESSFUL in 24m 32s · 10 tests, 0 fallos |
| `./gradlew :domain:testDebugUnitTest` | BUILD SUCCESSFUL in 38s · 61 tests, 0 fallos |

JDK 21 · Gradle 9.3.1 · `compileSdk 36`.

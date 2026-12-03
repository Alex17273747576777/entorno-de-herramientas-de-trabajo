# El ajuste del editor de MPV se pierde en silencio: se exige un permiso que la app nunca solicita

## Reproducción

```bash
git clone --depth 1 https://github.com/Alex17273747576777/Kisara.git
cd Kisara && git log --oneline -1        # 141790c

grep -rn "MANAGE_EXTERNAL_STORAGE" app/src/main
grep -rn "isExternalStorageManager" app/src/main
grep -rn "ACTION_MANAGE_APP_ALL_FILES_ACCESS" app/src/main
grep -n -A3 "fun getMPVConfigDirectory" domain/src/main/java/tachiyomi/domain/storage/service/StorageManager.kt
```

Salida medida:

```
app/src/main/AndroidManifest.xml:12:  android:name="android.permission.MANAGE_EXTERNAL_STORAGE"
app/src/main/java/eu/kanade/presentation/more/settings/Preference.kt:179:  ...isExternalStorageManager()) {
(sin resultados)   <-- la app NUNCA solicita el permiso en ejecución
```

## El código

`app/src/main/java/eu/kanade/presentation/more/settings/Preference.kt:177`

```kotlin
if (fileName != null) {
    val storageManager: StorageManager = Injekt.get()
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R &&
        Environment.isExternalStorageManager()) {     // <-- falsa si no se concedió
        val inputFile = storageManager.getMPVConfigDirectory()?.createFile(fileName)
        inputFile?.openOutputStream()?.bufferedWriter()?.use { writer -> writer.write(value) }
        preference.set(value)                          // <-- solo se guarda DENTRO del if
    }
}
return true                                            // <-- la UI nunca se entera
```

## Por qué el permiso no hace falta aquí

`getMPVConfigDirectory()` devuelve un `UniFile` que sale de `baseDir`, y `baseDir` se resuelve desde
una **URI de árbol de SAF**:

```kotlin
// StorageManager.kt:170
fun getMPVConfigDirectory(): UniFile? =
    baseDir?.findFile(MPV_CONFIG_PATH) ?: baseDir?.createDirectory(MPV_CONFIG_PATH)

// StorageManager.kt:74
baseDir = getBaseDir(uri)
```

Escribir a través de una URI de árbol concedida por el usuario **no requiere**
`MANAGE_EXTERNAL_STORAGE`. La comprobación no protege nada: solo añade una condición que, en la
práctica, es siempre falsa.

## Efecto

El usuario abre el editor del reproductor, cambia un valor del `mpv.conf`, sale de la pantalla. El
valor **no se guarda** y **no se muestra ningún aviso**. El único aviso de que algo va mal es que la
configuración vuelve a estar como antes en la siguiente visita.

## Arreglo propuesto

Escribir siempre (SAF ya gestiona el permiso) y guardar la preferencia solo si la escritura funcionó:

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

## Verificado en este entorno

| Comprobación | Resultado |
|---|---|
| `./gradlew :app:compileDebugKotlin` con el arreglo | **BUILD SUCCESSFUL in 1m 7s** |
| `./gradlew :app:testDebugUnitTest` | BUILD SUCCESSFUL in 24m 32s · 10 tests, 0 fallos |
| `./gradlew :domain:testDebugUnitTest` | BUILD SUCCESSFUL in 38s · **61 tests, 0 fallos** |
| Diff | +13 / −4 líneas, un solo fichero |

JDK 21, `compileSdk 36`, Gradle 9.3.1.

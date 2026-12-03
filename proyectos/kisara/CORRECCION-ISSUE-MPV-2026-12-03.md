# CORRECCIÓN · mi issue del MPV tenía una afirmación falsa

*2026-12-03, misma jornada. Esto corrige `issue-mpv-permiso.md` y el §3 de
`INFORME-KISARA-TESTS-Y-HALLAZGOS`. Lo dejo escrito porque un issue con un dato falso es peor que
ninguno — es exactamente lo que la regla G24 prohíbe.*

## Qué dije mal

> «La app **nunca pide** `MANAGE_EXTERNAL_STORAGE` en ejecución: la única referencia en todo
> `app/src/main` es esa comprobación.»

**Falso.** Mi `grep` estaba limitado a `app/src/main`. El permiso **sí se solicita**, y el código está
en `domain/`:

```kotlin
// domain/src/main/java/tachiyomi/domain/storage/service/StorageManager.kt:235
private fun requestManageExternalStoragePermission(context: Context) {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
        val intent = Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION).apply {
            data = "package:${context.packageName}".toUri()
        }
        context.startActivity(intent)
    }
    ...
}
```

La lección, para el registro: **un `grep` con un ámbito estrecho produce una conclusión con ámbito
estrecho**, y la conclusión se lee como si fuera general. La búsqueda correcta habría sido
`grep -rn … . --include=*.kt` sobre todo el árbol.

## Lo que sigue siendo cierto (verificado)

El `if` de `Preference.kt` es una condición **siempre falsa en el uso normal**:

```kotlin
// SettingsDataScreen.kt:223 — así se guarda la ubicación de almacenamiento
allowAccessStorage(context, storagePref) { pickStorageLocation.launch(null) }

// StorageManager.kt:199 — si hay selector SAF, se usa el selector y NO se pide el permiso
if (isIntentAvailable(context, documentTreeIntent)) {
    pickStorageLocation()          // <- camino normal
} else {
    handleStoragePermission(...)   // <- solo si no hay selector (raro)
}
```

Es decir: `MANAGE_EXTERNAL_STORAGE` **solo se pide cuando el dispositivo no tiene selector de
documentos**. En un Android normal, nadie lo concede nunca.

Y el efecto medido en `Preference.kt`:

```kotlin
if (fileName != null) {
    if (SDK >= R && Environment.isExternalStorageManager()) {   // falso en el uso normal
        ...escribir mpv.conf...
        preference.set(value)            // <- el valor del ajuste se guarda SOLO aquí dentro
    }
}
return true                              // <- la UI dice «guardado» siempre
```

**Consecuencia real, ahora sí precisa:** hay dos caminos para escribir el `mpv.conf`:

| Camino | Qué escribe | ¿Llega al reproductor? |
|---|---|---|
| Editor de ficheros (`PlayerSettingsEditorScreenModel`) | `<carpeta base SAF>/mpv-config/` | **No lo leo en `PlayerActivity`** |
| Ajuste «MPV config» (`MPVConfPreference`) | el ajuste `pref_mpv_conf` + `mpv-config/mpv.conf` | Sí: `PlayerActivity:472` escribe el ajuste y MPV lee `filesDir` |

`PlayerActivity.setupPlayerMPV()` construye el `mpv.conf` que MPV consume desde
**`applicationContext.filesDir`** — almacenamiento interno, sin ningún permiso:

```kotlin
val mpvDir = UniFile.fromFile(applicationContext.filesDir)!!.createDirectory(MPV_DIR)!!
val mpvConfFile = mpvDir.createFile("mpv.conf")!!
advancedPlayerPreferences.mpvConf().get().let { mpvConfFile.writeText(it) }
```

**Por tanto:**

1. El ajuste «MPV config» **no se guarda** en el uso normal (la condición es falsa) → lo que el usuario
   escribe ahí se pierde, y la UI no avisa. **Esto sigue siendo el fallo real.**
2. El **editor de ficheros** escribe en la carpeta del usuario, y el reproductor **no lee de ahí**:
   guarda en un sitio y lee de otro. Es un segundo fallo distinto, y probablemente el que más confunde
   al usuario («edité el mpv.conf y no pasa nada»).

## Lo que NO hay que afirmar

Ni «el permiso es innecesario y hay que quitarlo» (falso: `ImageSaver` y las capturas del reproductor
escriben en rutas reales de `Pictures`), ni «la app nunca lo pide» (falso: se pide en un camino poco
frecuente).

## Arreglo correcto, revisado

El parche que ya escribí (`+13/−4` en `Preference.kt`) **sigue siendo válido para el fallo 1**, y su
comentario de código hay que corregirlo: no es que «la app nunca pide el permiso», es que la condición
no protege nada porque la escritura es por SAF.

Falta el **fallo 2**: hacer que el editor y el reproductor usen la misma fuente. Las dos opciones son
(a) que `setupPlayerMPV` lea también de `mpv-config/mpv.conf`, o (b) que el editor escriba el ajuste.
Eso ya toca al reproductor y necesita prueba con audio/vídeo real: **no se hace a ciegas**.

## Estado

- `Preference.kt` — parche aplicado y compilado (`BUILD SUCCESSFUL in 1m 7s`), comentario por corregir.
- Issue publicado — **hay que reescribirlo** con esta corrección antes de abrirlo en ningún sitio.

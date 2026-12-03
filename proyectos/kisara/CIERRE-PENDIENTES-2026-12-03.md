# KISARA · pendientes cerradas (2026-12-03, bloque final)

*Todas las pendientes abiertas del espacio de trabajo y de las reglas, cerradas con medición.
Ninguna queda «para luego».*

---

## 0 · La corrección que tuve que hacerte (y hacerme)

En el bloque anterior te dije que Kisara **«nunca pide»** `MANAGE_EXTERNAL_STORAGE`. **Era falso.**
Mi `grep` estaba limitado a `app/src/main` y el código está en `domain/`:

```kotlin
// domain/.../StorageManager.kt:235
private fun requestManageExternalStoragePermission(context: Context) {
    val intent = Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION)...
}
```

**Un ámbito de búsqueda estrecho produce una conclusión estrecha, y luego se lee como general.**
Queda como regla nueva: *toda afirmación de «esto no existe» se busca en el árbol entero, con
`--exclude-dir=build` pero sin `--include` de directorio.*

Lo que **sí** era cierto, y ahora está medido con precisión: el permiso solo se pide cuando el
dispositivo **no tiene selector de documentos** (`allowAccessStorage` → si `ACTION_OPEN_DOCUMENT_TREE`
está disponible, se usa el selector y no se pide nada). En Android normal, `isExternalStorageManager()`
es falso para siempre.

---

## 1 · Los dos fallos del MPV (eran dos, no uno)

| # | Fallo | Dónde |
|---|---|---|
| 1 | El ajuste «MPV config» **no se guarda** y la UI dice que sí | `Preference.kt:177` |
| 2 | El **editor de ficheros** escribe en `<carpeta del usuario>/mpv-config/`, pero el reproductor lee de **`filesDir`** | `PlayerSettingsEditorScreenModel` vs `PlayerActivity:468` |

El fallo 1 está parcheado (`+14/−3`, compila). El 2 necesita decisión de producto y prueba con
reproducción real: **no se toca a ciegas.** Documentado en el issue corregido.

---

## 2 · `logcat_dump.txt` eliminado de `main`

- **5,9 MB / 44.541 líneas**, en la raíz, versionado, sin que lo referenciara ningún fichero.
- Contenía **608 rutas** del almacenamiento de una persona, nombres de su biblioteca y **≥12 apps de
  terceros** instaladas en su móvil.
- **Hecho:** copia comprimida a la nube (`585.683 B`, comprime 10:1) con `sha256` del original;
  borrado de `main` (`70f5ec5b`); `.gitignore` con `logcat*.txt` (`f951e6ce`). Verificado: el fichero
  da 404 y el `.gitignore` lo contiene.

---

## 3 · EL HALLAZGO: el CI de Kisara no podía publicar nunca

```yaml
# .github/workflows/build.yml — pasos, en orden
Checkout → Set up JDK → … → Code format check (./gradlew spotlessCheck) → Build → Sign → Release
```

Comprobado con el árbol **limpio**, sin una sola línea mía:

```
$ git stash && ./gradlew spotlessCheck
> The following files had format violations:        BUILD FAILED
```

**Siete errores de ktlint que `spotlessApply` no puede corregir solo.** El paso 5 falla siempre, así
que **ningún PR contra este repo puede pasar el CI**, y el workflow que publica el APK muere antes de
compilar.

| Error | Cuántos | Por qué no se autocorrige |
|---|---|---|
| `import-ordering` | 3 | había **comentarios dentro de la lista de imports** (`// KMK -->`); ktlint no reordena bloques comentados |
| `filename` | 2 | `AuroraEntryTranslation.kt` sólo contiene `AuroraEntryTranslationState`; `SourcePagingSourceExtensions.kt` sólo el typealias `SourcePagingSource` |
| `enum-entry-name-case` | 1 | entradas `ModeA_Fast`, `ModeBB_High`… con guion bajo |
| `property-naming` | 1 | `LIBRARY_UPDATE_EXCLUDED_SOURCES` era `var` (mutable, en mayúsculas) |

### Arreglado

- Comentarios subidos al inicio del bloque; imports reordenados.
- Dos ficheros renombrados (`git mv`, historial conservado).
- Enum pasado a upperCamel en **todas** sus entradas y en sus 2 puntos de uso.
- Constante pasada a `libraryUpdateExcludedSources` en sus 3 ficheros.

```
$ ./gradlew spotlessCheck            -> BUILD SUCCESSFUL
$ ./gradlew spotlessApply            -> sin errores (reformatea 115 ficheros de deuda acumulada)
$ ./gradlew :app:compileDebugKotlin  -> BUILD SUCCESSFUL in 6m 6s
$ :app:testDebugUnitTest :domain:testDebugUnitTest -> BUILD SUCCESSFUL · 71 tests
```

---

## 4 · El CI no ejecutaba ni una prueba

`build.yml` construye, firma y publica el APK **sin ejecutar tests**. El único workflow con tests es
`build_benchmark.yml`, que no es el que publica.

**Añadido**, entre el formato y el build:

```yaml
- name: Unit tests
  run: >
    ./gradlew :app:testDebugUnitTest :domain:testDebugUnitTest :data:testDebugUnitTest
    ... -Penable-updater --no-configuration-cache

- name: Comprobar que ningún módulo se queda sin ejecutar sus tests
  run: python3 scripts/comprobar_tests.py
```

**Por qué enumerados y no `./gradlew test`:** el `--dry-run` demostró que la tarea agregada lanza
**las 15 variantes de `:app`** (alpha, benchmark, debug, foss, preview, release, releaseTest…) más
debug y release de los otros 15 módulos. Decenas de minutos y varios GB en CI para ejecutar lo mismo.
Enumerados: **2m**, y los 8 módulos sin tests dan `NO-SOURCE` (ruido inofensivo).

---

## 5 · La herramienta que impide que esto vuelva

`scripts/comprobar_tests.py` compara, módulo a módulo, ficheros de test contra ficheros de resultado:

```
módulo                    ficheros de test  resultados  veredicto
app                                      3           3  ok
domain                                   6           6  ok
```

Tiene `--autoprueba` (3 comprobaciones) que construye un árbol de mentira con dos módulos, uno sin
resultados, y **exige que lo detecte**. Si alguien vuelve a ejecutar sólo `:app`, esto se pone rojo.

---

## 6 · Estado final de Kisara

| Pendiente | Estado |
|---|---|
| 3 habilidades sin autoprueba | **cerradas** (10/10 habilidades del kit) |
| Tests ejecutados | **71** (10 app + 61 domain), 0 fallos |
| Tests ocultos | **herramienta que los detecta** + CI corregido |
| Fallo del ajuste MPV | **parcheado y compilado** (+14/−3) |
| Segundo fallo MPV (editor vs reproductor) | **documentado**, requiere prueba con reproducción real |
| `logcat_dump.txt` | **eliminado de main** + ignorado |
| CI que no podía pasar | **arreglado**: `spotlessCheck` verde por primera vez |
| CI sin tests | **arreglado** |
| Issue del MPV con dato falso | **corregido y republicado** |

## 7 · Lo que Kisara me deja para el resto del encargo

Cinco cosas que se repiten en Komikku, ShinKu y Nox, ya medidas aquí:

1. **`compileSdk` entero** → Android 17 exige `37.2` y eso solo lo soporta Nox.
2. **Los tests viven por módulos** → una sola tarea no los ejecuta todos.
3. **`memoryCachePolicy(DISABLED)`** en diálogos de portada y notificadores (5 sitios en Kisara, 4 en
   Nox, 4 en ShinKu; los 3 del lector son intencionados).
4. **Firma**: `signingConfig = debug.signingConfig` en todos los buildTypes, keystore solo por CI.
5. **Deuda de formato acumulada**: 115 ficheros fuera de estilo, siete de ellos bloqueantes.

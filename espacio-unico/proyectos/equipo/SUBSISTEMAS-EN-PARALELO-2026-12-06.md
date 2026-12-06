# Comparación en multi paralelo · segundo bloque: tamaño por subsistema, y qué revela

*2026-12-06. Cinco árboles medidos a la vez, contando ficheros `.kt` por subsistema. Es un censo, no
un juicio: dice dónde hay masa de código, no dónde está roto. La interpretación va marcada.*

---

## Tabla · ficheros `.kt` por subsistema

| subsistema | Kototoro | AniZen | ShinKu | kisara | Nox |
| :--- | ---: | ---: | ---: | ---: | ---: |
| descargas | 94 | 32 | 31 | 54 | 48 |
| **lector** | 637 | **3** | **1.480** | 290 | 86 |
| backup | 142 | 45 | 48 | 62 | 53 |
| base de datos | 215 | 10 | 10 | 17 | 7 |
| red | 147 | 24 | 25 | 37 | 29 |
| ajustes | 400 | 161 | 127 | 201 | 156 |
| **total `.kt`** | **4.801** | **1.335** | **1.536** | **2.847** | **1.606** |

---

## Lo que el censo dice, y lo que no

**1 · El lector de ShinKu no es «un lector»: es el proyecto.** 1.480 de sus 1.536 ficheros `.kt`
(96 %) están bajo una ruta que contiene «reader». Eso encaja con lo medido antes: es el único que
reescribió en vez de superponer capas, y lo reescribió alrededor de su propio motor. Los demás
mantienen el lector heredado y añaden encima.

**2 · AniZen tiene 3 ficheros de lector y 1.335 en total.** No es un dato malo por sí mismo —puede
delegar en una librería— pero conviene saberlo antes de proponerle nada sobre lectura: **no hay donde
ponerlo**. Un informe sobre el motor del lector en AniZen sería un informe sobre código que no tiene.

**3 · Kototoro es 3,6 veces AniZen en volumen**, con 400 ficheros de ajustes y 215 de base de datos.
Es el proyecto donde un cambio pequeño tiene más probabilidad de romper algo que no se está mirando.

**4 · El censo no mide calidad.** Un subsistema con 10 ficheros puede estar mejor que uno con 200.
Lo único que este bloque autoriza a decir es **dónde merece la pena mirar** y **dónde no hay nada
que mirar**, que en mi experiencia es la mitad del trabajo.

---

## Primer hallazgo concreto del bloque: el backup de Nox tiene cosas que sus hermanos no

Comparado `BackupCreator.kt` en los tres que comparten estructura (`AniZen 173 líneas`,
`Nox 281`, `kisara 374`). Lo que Nox tiene y AniZen no, leído del diff:

```kotlin
private val mergeGroupRepository: MergeGroupRepository = Injekt.get(),
private val entryMediaTypeRepository: EntryMediaTypeRepository = Injekt.get(),
private val mangaBackupCreator: MangaBackupCreator = MangaBackupCreator(),
private val extensionStoresBackupCreator: ExtensionStoresBackupCreator = ExtensionStoresBackupCreator(),

val nonFavoriteManga = if (options.readEntries) mangaRepository.getReadMangaNotInLibrary() else emptyList()
val libraryManga = getFavorites.await() + nonFavoriteManga
```

Tres cosas que el backup de Nox conserva y el de AniZen no:

1. **`extensionStoresBackupCreator`** — los repositorios de extensiones configurados se incluyen en el
   backup. Sin eso, restaurar en un dispositivo nuevo exige volver a añadir cada repositorio a mano.
2. **`mergeGroupRepository`** — los grupos de fusión (entradas combinadas) viajan en el backup.
3. **`getReadMangaNotInLibrary()`** — se hace copia de lo leído aunque no esté en la biblioteca, si el
   usuario lo pide.

**Lo que no puedo afirmar:** que AniZen las haya *perdido*. Puede que nunca las haya tenido, o que las
tenga en otra clase (`ExtensionStoresBackupCreator` puede existir en su árbol con otro nombre). Lo que
sí está medido es que **en ese fichero, en esas tres cosas, Nox va por delante**, y que el tamaño del
backup de kisara (374 líneas, el doble que Nox) sugiere que kisara tiene un cuarto nivel de detalle
que ninguno de los dos tiene.

**Por qué esto importa más que el subsistema de extensiones:** un backup incompleto se descubre el día
que se pierde el teléfono. Es el único fallo de esta lista cuyo coste es irreversible para el usuario.

---

## Próximo bloque, ya decidido

Por el mismo método (mismo fichero, mismo commit, tres o cinco árboles a la vez):

1. **Backup completo** — qué campos incluye cada uno y cuáles faltan, con lista, no con impresión.
2. **Descargas** — estado en base de datos vs fichero en disco, que es donde aparecen las descargas
   huérfanas.
3. **Base de datos** — número de migraciones y si alguna se repite entre proyectos con el mismo
   número y distinto contenido, que es la peor clase de herencia.

El lector queda el último a propósito: es lo más caro de medir y lo más arriesgado de proponer.

---

## Segundo hallazgo del bloque: las migraciones de base de datos

Medido contando los ficheros `.sqm` (migraciones SQL de SQLDelight) de cada árbol:

| proyecto | migraciones | rango | huecos dentro del rango |
| :--- | ---: | :--- | ---: |
| **mihon** (referencia) | 20 | 1–20 | **0** |
| **Nox** | 18 | 1–18 | **0** |
| **ShinKu** | 46 | 1–47 | **1** (falta la 4) |
| **kisara** | 111 (−, ver corrección) | 1–53 · 113–145 · 2–26 | **ninguno dentro de cada base** (ver corrección) |
| **AniZen** | 20 | **129–148** | no aplica: **no tiene 1–128** |
| **Kototoro** | 0 `.sqm` | — | usa otro esquema (94 migraciones `.kt` propias, con Room) |

**Corrección a kisara, medida en el clon en profundidad y no por API.** Escribí «111 migraciones,
rango 1–145, faltan 54–112». Era un error de método: **kisara tiene tres bases de datos separadas** y
yo sumé las tres carpetas como si fueran una serie.

```
data/src/main/sqldelight/tachiyomi/migrations ......... 53 migraciones, 1–53,  sin huecos
data/src/main/sqldelightanime/migrations .............. 33 migraciones, 113–145, empieza en 113
data/src/main/sqldelightnovel/migrations .............. 25 migraciones, 2–26,   falta la 1
```

Cada base está bien numerada por separado; lo que no se puede hacer es leerlas como una sola serie. La
de anime empieza en 113 porque **continúa la numeración de la base principal cuando se separaron**, que
es una decisión razonable. Así que kisara **no tiene huecos**: tenía un censo mal hecho por mi parte.

Lo mismo aplicado a los demás, ya verificado uno por uno: AniZen **una** base (129–148), Nox **una**
(1–18, sin huecos), ShinKu **una** (1–47, falta la 4). Sólo AniZen sigue teniendo la anomalía real de
empezar en 129.

Y la configuración de AniZen, `data/build.gradle.kts:16-23`, **no declara `schemaVersion` ni
`verifyMigrations`**:

```kotlin
sqldelight {
    databases {
        create("Database") {
            packageName.set("tachiyomi.data")
            dialect(libs.sqldelight.dialects.sql)
            schemaOutputDirectory.set(project.file("./src/main/sqldelight"))
            srcDirs.setFrom("src/main/sqldelight")
        }
    }
}
```

### Por qué esto es sólo una pregunta y no un issue

Un hueco de migraciones **no es automáticamente un fallo**. Una instalación nueva crea el esquema
completo; las migraciones sólo se aplican al actualizar. Así que un hueco es inocuo si esas versiones
nunca se publicaron, y es un fallo grave —la app no arranca o pierde datos— si un usuario tiene una
instalación de una versión dentro del hueco y actualiza.

**Lo que haría falta para confirmarlo, y que no tengo:**

1. La lista de etiquetas publicadas con su `versionCode`, para saber qué numeraciones llegaron a
   existir de verdad. kisara tiene 20 etiquetas y 111 migraciones: el desajuste no decide nada.
2. El `schemaVersion` efectivo del `.db` que genera cada build, que exige compilar. En este entorno no
   se puede (una compilación de Gradle agotó la memoria y tumbó el sandbox).
3. Un test de migración real de la versión N a la N+1.

**Y aquí me corrijo antes de publicar, que es cuando sale gratis.** Escribí «ninguno de los seis
prueba sus migraciones». Falso. Medido fichero a fichero:

| proyecto | tests de migración de base de datos |
| :--- | :--- |
| **Kototoro** | **6** — `Migration83To84Test.kt`, `SourceOriginsMigration77To78Test.kt`, `RealDataMigrationTest.kt`, `AppSettingsLegacyHomeMigrationTest.kt`, `AppSettingsNavIndicatorMigrationTest.kt` |
| ShinKu | **1** — `SourceHealthMigrationTest.kt` |
| Nox | **1** — `TranslationFontMigrationTest.kt` |
| AniZen | **0** |
| kisara | **0** |

Así que la frase correcta es: **Kototoro sí prueba sus migraciones, y ninguno de los otros cuatro tiene
cobertura de migración de la base de datos en general** (los `MigratorTest.kt` que aparecen en tres de
ellos prueban el *migrador de preferencias*, que es otra cosa: no abren una base antigua).

Es un ejemplo de libro de lo que este encargo busca: **la mejora existe, está en un proyecto, y podría
servir de plantilla para los demás.** El `Migration83To84Test.kt` de Kototoro es el patrón concreto que
propongo copiar, no inventar.

Si quiere, el siguiente trabajo es exactamente ese: escribir **un** test de migración para el
proyecto que usted elija, propuesto al original, y usarlo como plantilla para los demás. Es la clase
de cimiento que se puede poner sin tocar la arquitectura.

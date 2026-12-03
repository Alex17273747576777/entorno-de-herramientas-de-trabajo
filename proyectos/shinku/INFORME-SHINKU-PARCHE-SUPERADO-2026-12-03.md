# SHINKU · el parche previo está superado, no pendiente (medido 2026-12-03)

*Encargo: «lee el material previo de ShinKu y aplícalo». Resultado: leerlo cambió la conclusión.
Aplicarlo de verdad habría sido una regresión.*

## 1 · La respuesta

El parche `0001-feat(browse,library,extensions)…` (39 ficheros, +2.645/−553) **no está pendiente de
aplicar: ya se aplicó**, y la versión actual lo ha **superado**.

```
$ git apply --check 0001-…patch        ->  patch does not apply (2 ficheros de UI + 4 tests ya existen)
```

Pero «no aplica» no dice si falta algo o si sobra el parche. Eso hay que medirlo, y esto es lo que salió:

| Medida | Resultado |
|---|---|
| Ficheros del parche | 39 |
| **Ya íntegros en 2.8.6** | **11 / 39** |
| Líneas añadidas por el parche que **siguen ausentes** | **650** |
| Ficheros que aplican sueltos con `--3way` | **12** |
| Ficheros que fallan con `--3way` | **27** (casi todos, llamadas desde la UI) |
| Commit que lo introdujo | **`8021f27` — 2026-11-23, «Prepare ShinKu 2.8.6-preview.1»** |

## 2 · Por qué las 650 líneas «ausentes» no son trabajo pendiente

Comprobé si las clases centrales están conectadas o son código muerto. **Un fichero que existe, pasa sus
tests y nadie llama es peor que no tenerlo: parece hecho.**

| Clase | Definida | Llamada desde | Veredicto |
|---|---|---|---|
| `BrowseSelectionState` | sí | 3 (`BrowseSourceScreenModel`, `SearchScreenModel`, `FeedScreenModel`) | **CONECTADO** |
| `BrowseSelectionToolbar` | sí | 3 (`FeedScreen`, `GlobalSearchScreen`, `BrowseSourceScreen`) | **CONECTADO** |
| `BulkAddFavoritesHelper` | sí | 2 (`BrowseSourceScreenModel`, `GlobalSearchScreenModel`) | **CONECTADO** |
| `LibraryDuplicateScanner` | sí | 4 (`PersonalizedSuggestions`, `UpdatesScreenModel`, `SeriesIdentity`, `LibraryManagementScreenModel`) | **CONECTADO** |

Y las funciones que el parche añadía y que yo había dado por perdidas:

```
formatMessage   -> 5 apariciones   (existe, otra implementación)
isManualUnmerge -> 3 apariciones   (existe)
bindEnhancedTrackers -> 5 apariciones (existe)
isFullyGrouped  -> 0 apariciones   <-- única ausencia real
```

El multi-select **funciona en la app hoy**. Las 650 líneas son el diff del parche contra un árbol que ya
no es el mismo: ese código se reescribió, se movió de módulo o se factorizó de otra manera.

**Conclusión operativa: no se aplica el parche.** Aplicarlo revertiría código vivo. Lo único que queda por
mirar es `isFullyGrouped` (detección de «grupo de duplicados completo»), y es una mejora de 3 líneas, no
un parche de 39 ficheros.

## 3 · Y por fin: los tests de ShinKu corren, y pasan

Ayer esto estaba **sin medir**. Hoy sí:

```
$ ./gradlew :app:testDevDebugUnitTest
BUILD SUCCESSFUL in 29m 4s
202 actionable tasks: 143 executed, 50 from cache, 9 up-to-date
```

| | |
|---|---|
| **Tests ejecutados** | **142** |
| **Fallos** | **0** |
| **Errores** | **0** |
| Omitidos | 1 |
| Ficheros de resultado | 37 |
| Tiempo | 29m 04s |

Incluye `BulkAddFavoritesHelperTest` (3), `SourceHealthProberTest` (7), `BackupProtoStreamTest` (8),
`MigratorTest` (6). **ShinKu es el único de los cuatro proyectos que hoy tiene su suite en verde sin
tocar una línea de código.**

## 4 · Tres muros que hubo que romper para llegar ahí (y sus arreglos)

**a) La tarea no se llama como parece.**
`testDebugUnitTest` → *«ambiguous: Candidates are testDevDebugUnitTest, testFdroidDebugUnitTest»*. Hay dos
sabores. Perdí 8 minutos en un `BUILD FAILED` que no era un fallo del proyecto.

**b) El SDK de Google se publica con un nombre que Gradle no busca.**
```
Se instala:  SDK Platform 37.0 (revision 2)  ->  platforms/android-37.0/
Gradle pide: Failed to find target with hash string 'android-37'
```
El paquete dice `Platform.Version=17`, `AndroidVersion.ApiLevel=37.0` y se descomprime en `android-37.0`,
pero Gradle pide `android-37`. Se resuelve con un enlace:
`ln -s platforms/android-37.0 platforms/android-37`. **Esto va a morder a cualquiera que compile contra
Android 17**, no solo aquí.

**c) Los 100 MB del SDK habían vuelto a `/home/user`.** Ver el aviso de abajo.

## 5 · AVISO · el fallo lo causaba mi propia herramienta

`/home/user` estaba en **127 MB / 9.993 ficheros** — a un fichero y un mega de romper el turno. Dentro
había un `android-sdk` de 100 MB.

**Causa:** `habilidades/kit/montar_entorno.sh` tenía literalmente `SDK=/home/user/android-sdk`. La
herramienta que reconstruye el entorno violaba la regla que el entorno prohíbe. Cada reinicio la
recreaba y cada reinicio lo anotaba como «recaída» sin arreglar el origen.

**Hecho:** script corregido (`SDK=/var/tmp/android-sdk`, log a `/var/tmp`), copia de seguridad en
`montar_entorno.sh.bak`, sintaxis verificada. `/home/user` de vuelta a **28 MB / 220 ficheros**.

## 6 · Estado de los cuatro proyectos, hoy

| Proyecto | Tests | Estado |
|---|---|---|
| **ShinKu** | **142 pasan, 0 fallan** | **en verde** |
| Nox | 126 declarados | sin ejecutar (13/13 dependencias vivas: no hay bloqueo) |
| Kisara | 9 ficheros | sin ejecutar |
| Kototoro | 38 (1 fallo de locale, ya diagnosticado) | contraparchado |

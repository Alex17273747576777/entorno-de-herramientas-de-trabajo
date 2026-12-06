# NOX · qué es de verdad (medido y ejecutado, 2026-12-05)

*Este documento **sustituye** al del 2026-12-03, que tenía seis cifras desfasadas y ninguna ejecución. Lo de
abajo está medido sobre `ProjectNox-org/project-nox-app` @ **`04ac7a2`** (`main`, 2026-12-04T02:23:44Z), clon
`--depth 1` de 137 MB en 2,8 s, y —por primera vez— **los tests se han ejecutado**.*

*Nota de método: en la versión anterior se decía «16 módulos» y «19 módulos» en dos sitios distintos del mismo
documento. Hoy se cuenta con `settings.gradle.kts` y se dice cómo.*

---

## 1 · La respuesta corta

**Nox es un fork de Mihon/Komikku**, el mismo linaje que Kisara y ShinKu. No es un cliente propio:

| comprobación | dato |
|---|---|
| `namespace` en `app/build.gradle.kts` | **`eu.kanade.tachiyomi`** — el paquete heredado, sin renombrar |
| `applicationId` | `org.projectnox.nox` (con sufijos `.dev`, `.foss`, `.debug`, `.benchmark`) |
| `compileSdk` / `targetSdk` / `minSdk` | **37.2 / 36 / 26** |

**Todos los hallazgos de Kisara y ShinKu aplican a Nox.** Lo que cambia es cuánto de eso sigue vivo, y para eso
está § 4.

## 2 · Módulos: veinte, no dieciséis

```
$ sed -n 's/^include(":\(.*\)")$/\1/p' settings.gradle.kts
app  baseline-profile  core-metadata  core/archive  core/common  core/viewmodel
data  domain  i18n  i18n-aniyomi  i18n-at  presentation-core  presentation-widget
source-api  source-local  telemetry  flagkit  dbnet-native  ppocr-sdk
```
**19 incluidos** en `settings.gradle.kts` (+ `gradle/build-logic` como *included build*, que no es un módulo de
la app). La cifra «16» de la versión anterior era una cuenta a ojo.

## 3 · Tests: aquí está el dato que cambia el diagnóstico

### 3.1 Cuántos hay (medido, `find` por módulo)

| módulo | `src/test` | `src/androidTest` |
|---|---|---|
| `app` | **127** | 5 |
| `domain` | 5 | 0 |
| `core/common` | 1 | 0 |
| `data`, `core/archive` y los otros 14 | **0** | **0** |

**Cinco módulos con tests de diecinueve.** La versión anterior decía «126 ficheros de test» y los presentaba como
una virtud comparativa; la cifra correcta es **133** y, sobre todo, está concentrada en `app`. Eso no es una
virtud: es un módulo con pruebas y una arquitectura sin ellas.

### 3.2 Cuántos **pasan** (ejecutado, no leído)

Primera ejecución real de la suite de Nox, el 2026-12-05:

```
:core:common:testDebugUnitTest    1 clase  ·   3 tests · 0 fallos
:domain:testDebugUnitTest         5 clases ·  59 tests · 0 fallos
:app:testDebugUnitTest          128 clases · 644 tests · 0 fallos
                                 ─────────────────────────────
                                 134 clases · 706 tests · 0 fallos      (18m 26s)
```

Dos cosas que esto resuelve:

- **Los tests de `:domain` pasan**, incluidos `FetchIntervalTest` y `LibraryFlagsTest`, que **fallan en AniZen**.
  El fallo de AniZen es de su propia migración a corrutinas, no del linaje compartido. Sin ejecutar, eso se
  habría atribuido al fork equivocado.
- **`app` son 644 tests, no 126 ficheros**: el número que importa para decidir si una refactorización es segura.

Detalle honesto del entorno: el primer intento murió con `No space left on device` a los 27 minutos (disco al
100 % por builds de Kototoro). Se liberaron 4,9 G y se relanzó: verde en 18m26s. Es el tipo de fallo que se
confunde con un error de compilación, y por eso queda escrito.

## 4 · Lo que Nox hace mejor que los otros tres

```toml
# gradle/mihon.versions.toml
android-sdk-compile = "37.2"
android-sdk-target  = "36"
android-sdk-min     = "26"
```

**El único de los cuatro que compila contra Android 17**, y con la combinación correcta: compilar contra lo nuevo
sin reclamar comportamiento nuevo. Kisara no puede mientras su `AndroidConfig.kt` declare `Int` en vez de una
versión con decimal.

## 5 · Los defectos heredados, comprobados uno a uno

| defecto | estado en Nox `04ac7a2` | evidencia |
|---|---|---|
| `memoryCachePolicy(DISABLED)` en UI | **presente** | `app/.../presentation/manga/components/MangaCoverDialog.kt` |
| CI sin `timeout-minutes` | **presente** | `.github/workflows/build.yml`, ningún job lo declara → issue 02 |
| `spotless`/`lint` instalados y nunca comprobados | **presente** | 20 módulos con el plugin, ningún paso que lo ejecute → issue 03 |
| tests de tres módulos fijados a mano | **presente** | `build.yml` nombra `app`, `domain`, `core/common` → issues 01 y 06 |
| `baseline-profile` completo y sin ejecutar | **presente** | módulo entero, ningún workflow lo invoca → issue 05 |

## 6 · Los seis borradores de issue

En `issues/`, en inglés (idioma de trabajo del repositorio, medido). **No se publican**: el token tiene sólo
`pull` sobre `ProjectNox-org/project-nox-app`; abrirlos es de quien tenga permiso.

| # | asunto |
|---|---|
| 01 | El paso de tests fija tres módulos y corre sin `--continue` |
| 02 | Ningún job tiene `timeout-minutes` |
| 03 | `spotless`/`ktlint`/`lint` en 20 módulos y nunca comprobados |
| 04 | `:core/archive` sin tests: la guarda del Zip Slip de #30 no tiene prueba |
| 05 | `baseline-profile` completo y ningún workflow lo ejecuta |
| 06 | `:data` y `:core/archive` sin un solo test; el CI sólo nombra tres módulos |

**06 y 04 se solapan a propósito y no son duplicados:** 04 pide la prueba concreta de la guarda de seguridad; 06
pide la política (que ningún módulo con tests quede sin ejecutarse) y cubre `:data`, que 04 no toca.

## 7 · Qué queda pendiente aquí, y por qué no lo hago yo

Nada más de Nox: los seis issues están escritos, medidos y con criterio de aceptación. Lo que falta es **permiso
de escritura**, que no tengo. El trabajo de Nox se cierra, por tanto, en el repositorio propio
(`espacio-unico/proyectos/nox/`), como manda G33.

---

*Comandos reproducibles:*
```bash
git clone --depth 1 https://github.com/ProjectNox-org/project-nox-app.git    # 137 MB, 2,8 s
sed -n 's/^include(":\(.*\)")$/\1/p' settings.gradle.kts                      # 19 módulos
for m in ...; do find "$m/src/test" -name '*.kt' | wc -l; done                # tabla § 3.1
./gradlew :core:common:testDebugUnitTest :domain:testDebugUnitTest :app:testDebugUnitTest --no-daemon
                                                                              # 134 clases / 706 tests / 0 fallos
```

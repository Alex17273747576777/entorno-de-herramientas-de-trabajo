# AniZen · Auditoría del 2026-12-04 (con todo lo aprendido)

Fork de `salmanbappi/AniZen`, rama `master` = `62cbfd9` («chore: bump version to 0.6.2»).
`namespace = eu.kanade.tachiyomi`, `applicationId = app.anizen`, `compileSdk = 36`, 1.306 ficheros `.kt`,
16 módulos.

Esto **no** es una lista de impresiones: cada punto salió de ejecutar o de leer fichero:línea, y está
abierto como issue con reproducción, causa y criterio (#1, #2, #3).

---

## 1 · Lo medido, en una tabla

| Qué | Dato | Cómo se obtuvo |
|---|---|---|
| Workflows | 6 (`beta`, `preview`, `provenance`, `release`, `spotless`, `wiki`) | `ls .github/workflows` |
| ¿Alguno ejecuta tests? | **No, ninguno** | `grep -rn "gradlew" .github/workflows/` |
| Runs de Actions | **0** | API `actions/runs` |
| Tests declarados | **98** (`:app` 5 ficheros, `:domain` 7) | `grep -rho "@Test" … | wc -l` |
| `baseline-prof.txt` | **5.485 clases · 37.790 líneas · 3,8 MB** | `grep -c "^L"` |
| Clases del perfil con `eu/kanade` | **4.314 (79 %)** | `grep -c "eu/kanade"` |
| `config/detekt/detekt-baseline.xml` | **declarado y ausente**, y 3 workflows usan detekt | `ls config/detekt/` |
| Issues habilitados | **no** (`has_issues: false`) → `PATCH` aplicado | API |

## 2 · Los tres hallazgos que importan

### 2.1 · El semáforo está pintado de verde a mano

```
preview.yml:41     run: ./gradlew spotlessApply --no-daemon || true
spotless.yml:42    run: ./gradlew spotlessApply --no-daemon --continue || true
```

Dos workflows que se llaman «Apply Spotless» y que **no pueden fallar**. Y en todo el repositorio no hay ni
un `test`, ni un `check`, ni un `publishRelease`: solo `assembleRelease` y `assemblePreview`.

### 2.2 · El `baseline-prof.txt` optimiza firmas que no existen en este código

No es el caso fácil del renombrado: el `namespace` **sí** es `eu.kanade.tachiyomi`, así que el perfil
acierta el paquete. El fallo está en la ruta:

```
perfil:20613   HSPLeu/kanade/presentation/updates/UpdatesScreenKt;->UpdateScreen(
                 Leu/kanade/tachiyomi/ui/updates/UpdatesScreenModel$State; …
fuente:        app/src/main/java/eu/kanade/tachiyomi/ui/updates/UpdatesScreenModel.kt
               package eu.kanade.tachiyomi.ui.updates
```

El perfil dice `presentation/updates`; la clase vive en `ui/updates`. **Esa firma no resuelve.**

Y honestamente: el muestreo de 300 clases dio 286 sin fuente (95 %), pero muchas de las que no encuentro
son lambdas y sintéticas (`$2`, `$$inlined$…`) que solo existen tras compilar. **El 95 % es un techo, no un
dato.** El caso `UpdatesScreenKt` sí es un dato. La cifra de verdad se obtiene regenerando, no muestreando.

### 2.3 · `detekt` corre en 3 workflows y su baseline no está

```
build.gradle.kts:21   baseline = file("config/detekt/detekt-baseline.xml")   ← declarado
$ ls config/detekt/   detekt.yml                                            ← solo esto
```

O falla por configuración (y el mensaje despista al que manda el PR), o ignora el baseline y suelta un muro
de violaciones heredadas mezcladas con la del PR. En ningún caso el resultado dice la verdad sobre el
cambio.

## 3 · Lo que AniZen tiene mejor que los otros tres repos

Para no ser solo el que reparte: `provenance.yml` (guardián de procedencia), `detekt` **configurado de
verdad** con `config/detekt/detekt.yml`, `CHANGELOG.md`, `fastlane/` y `docs/`. ShinKu y Kototoro no tienen
`provenance`. Es el único de los cuatro con una compuerta de integridad de origen, y merece quedarse.

## 4 · Estado de la medición (honesto)

- `:domain:testDebugUnitTest` y `:app:testDebugUnitTest` se lanzaron; **`memory` de la máquina es el techo**
  (1.982 MB, y `:app` de ShinKu ya come 1,5 GB compilando). Se lanzaron en serie, no en paralelo, y los
  números que salgan se añaden al issue #1 como comentario con su XML, sin escribirlos a mano antes de
  tenerlos.
- `assembleRelease`: **no se intenta** en esta máquina. Con 2 GB, `assembleDevDebug` de Kototoro se
  abandonó a los 50 min con 0 APK; Assembly de AniZen es más grande.

## 5 · Lo que se propone (parche listo, no aplicado)

`AniZen` es un fork y la instrucción es no tocar sin permiso: el parche va escrito, no empujado.

```yaml
# .github/workflows/tests.yml  (nuevo, 22 líneas)
name: Tests
on:
  push:
    branches: [master, preview]
  pull_request:
  workflow_dispatch:

concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true

jobs:
  jvm:
    name: JVM unit tests
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-java@v4
        with: { distribution: temurin, java-version: 17 }
      - uses: gradle/actions/setup-gradle@v4
      - name: Unit tests
        run: ./gradlew :domain:testDebugUnitTest :app:testDebugUnitTest
      - name: Spotless (el que sí puede fallar)
        run: ./gradlew spotlessCheck
```

Y dos cambios de una línea: quitar `|| true` de `spotless.yml:42` y de `preview.yml:41`.

## 6 · Cuestionario (G25: dudar no es adivinar)

1. **`|| true` en spotless**: ¿se quita de los dos workflows, o se deja `preview` permisivo y solo se
   endurece `spotless.yml`? (Quitarlo de `preview` puede poner en rojo los PR que ya estaban en verde.)
2. **`baseline-prof.txt`**: mientras no se regenere, ¿se **deja** (3,8 MB, promesa falsa) o se **quita** del
   APK hasta tener uno bueno?
3. **`detekt-baseline.xml`**: ¿se genera con `./gradlew detektBaseline` y se commitea, o se quita la línea y
   se arreglan las violaciones de verdad? La primera es barata; la segunda es la que limpia.
4. **`namespace`**: ¿se queda `eu.kanade.tachiyomi` (compatible con extensiones Tachiyomi/Mihon) o se
   migra a `app.anizen`? Cambia la compatibilidad de extensiones y **no** se toca sin decisión.

## 7 · Relación con los otros tres

- **Kototoro**: cerrados los 4 issues de auditoría, 3 huecos traspasados a issues pequeños (#6, #7, #8), y
  el nightly arreglado de verdad — el run `47338205722` ya pasó el paso que llevaba días en rojo.
- **Kisara**: 4/4 cerrados con evidencia (spotless verde en 5m42s, CI verde, y el desajuste de rutas de
  `mpv.conf` demostrado en dos directorios distintos).
- **ShinKu**: el «0 runs» tiene causa raíz de disparador, y el censo del #5 se corrigió (92, no 184).
- **AniZen**: este documento. La lección de los tres anteriores aplicada aquí es la misma: **medir antes de
  abrir el issue, y abrir el issue con la línea exacta**.

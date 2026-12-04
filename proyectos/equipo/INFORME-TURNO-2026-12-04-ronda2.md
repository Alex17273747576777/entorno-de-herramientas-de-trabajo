# Informe del turno · 2026-12-04 (ronda 2)

Orden pedido: **Kototoro → Kisara → Komikku verificados → ShinKu → AniZen → Nox al final**.
Estado al cerrar esta ronda: **Nox es lo único que queda pendiente**.

---

## 1 · Kototoro · los 4 issues de auditoría cerrados, 3 huecos convertidos en issues pequeños

| # | Antes | Ahora | Prueba |
|---|---|---|---|
| **1** | abierto · tiled ×7,8 / ×26 | **cerrado (completed)** | `TilePolicy.kt:17,94,118` + `ReaderCoreIsolationGuardTest`; el presupuesto de 256 MB **no existe** → pasa a #6 |
| **2** | abierto · re-encode q85 | **cerrado (completed)** | `OUTPUT_QUALITY = 92` fijo en `ReaderSuperResolutionManager.kt:67` → pasa a #7 |
| **3** | abierto · no decodificar de más | **cerrado (completed)** | presupuesto de 64 MB con nombre (`TilePolicy.kt:47`), 256 MB ausente → #6 |
| **4** | cerrado | cerrado | — |
| **5** | abierto · política sin medir | **cerrado (completed)** | `allowHardware` aplicado en `KototoroImagePipelineAdapter.kt:555-560`; **falta el test del caso OCR** → #8 |

Nuevos, todos pequeños y con criterio de verificación: **#6** (nombrar el presupuesto de la escalera + test
que cruce los dos), **#7** (q92 → q85 con prueba de fidelidad píxel a píxel), **#8** (test de que una página
leída en CPU no se sube como textura). Y **#11**, el segundo fallo del nightly (ver abajo).

### Y el CI, arreglado de verdad — no solo reportado

- `#9` abierto con la causa raíz: `.github/workflows/nightly.yml:53  test -n "$KEYSTORE_BASE64"`.
- **PR #10** con el arreglo, **mergeado** (`fd00326`) tras ver que `Unit Tests` daba `success`
  (run `47333499852`, suite completa sobre `devel`).
- Nightly disparado a mano (`47338205722`) sobre el commit arreglado. Los pasos, leídos por API:

```
 5 Decode release keystore (degrades when the secret is absent)   success   ← antes: FAILURE
 6 Reader tests before shipping the artifact                     success   ← antes: no existía
 7 Build Nightly APK (signed)                                    skipped   ← sin secreto, correcto
 8 Build Nightly APK (unsigned, no keystore secret)              in_progress
```

**El paso que llevaba días en rojo ya está en verde y el nightly ejecuta tests antes de publicar.**

### El segundo fallo, que solo aparece cuando se arregla el primero

El run completo terminó en `failure`, pero **no en el paso que estaba roto**: murió en el 11.

```
11 Publish Nightly Release    FAILURE
   .github/workflows/nightly.yml:127   test -n "$GH_TOKEN"   ← y 0 secretos configurados
```

Es **el mismo antipatrón que #9, una capa más abajo**. Abierto **#11** con el `total_count: 0` de
`actions/secrets` como prueba, y **PR #12** con el mismo patrón aplicado a las **cuatro copias** del
`test -n "$GH_TOKEN"` (build, windows, macos, ios): aviso y `exit 0` cuando falta el token, y el APK se
queda como artifact del run.

Lección que se queda escrita: **un `test -n` sobre un secreto es una bomba de relojería, y hay que
buscarla en todo el workflow a la vez, no donde explotó.**

---

## 2 · Kisara · 4/4 cerrados (de la ronda anterior, sin cambios)

`#3` spotless verde (`5m 42s`, exit 0) · `#2` CI ejecuta 10 módulos de test · `#1` desajuste de rutas de
`mpv.conf` demostrado (`<baseDir>/mpv-config` vs `filesDir/mpv`) · `#4` comparativa con Komikku
(+104 % código, +142 % líneas, −11 ficheros de test). Ningún issue abierto en Kisara.

## 3 · Komikku · verificado, nada nuestro que cerrar

27 issues abiertos y 23 PR ajenos. No se ha escrito nada: no hay nada nuestro allí.

---

## 4 · ShinKu · sugerencias, sin tocar el repositorio

ShinKu es **fork** (`parent: Harrys-HQ/ShinKu`) y la instrucción es no modificarlo: **no se ha empujado ni
un commit**. Lo entregado es diagnóstico + parche escrito.

### 4.1 · El «0 runs» tiene causa raíz, y no es la que decía el issue #1

```
build_check.yml:2   on: [pull_request]           ← solo PR
```

Los 5 workflows están **activos** y no hay nada bloqueado (`actions.permissions.enabled: true`). Pero el
fork trabaja **sobre `main` sin abrir PRs**, así que el workflow nunca se evalúa. Y la trampa: el job se
llama «Build app» y su línea 27 es `./gradlew spotlessCheck assembleDevDebug` — **no ejecuta ni un test**
aunque se dispare.

### 4.2 · El censo del issue #5 estaba mal, y se corrigió con XML de JUnit

| | issue #5 decía | medido hoy |
|---|---|---|
| `:domain` | 184 tests | **92 tests, 0 fallos** (XML, 11 clases) |
| `:data` | «a cero» pero con `src/test` | 0 tests, **sin `src/test`** (`BUILD SUCCESSFUL in 1m 44s`) |
| `:source-api` | ídem | 0 tests, **sin `src/test`** (`BUILD SUCCESSFUL in 2m 59s`) |
| `:app` | 142 | **142 ejecutados, 0 fallos, 1 saltado** (28m 15s, XML, 37 clases) |

**Total ejecutado: 234 tests JVM, 0 fallos, 1 saltado.** El issue decía 326; el número real es 234, y ahora
sale del XML de JUnit, no de contar `@Test` a ojo. Corregido con dos comentarios en el issue (#5), no
editando a mano.

Dato de entorno: `:app` tardó **28m 15s** y usó **1.534 MB de RSS en un solo proceso de Kotlin** en esta
máquina de 1.982 MB. Es la razón por la que el workflow de tests tiene que ser **su propio job** y no un
paso más de un release.

### 4.3 · Hallazgo nuevo: 6 ramas sin integrar

Abierto **#6**: `feat/selection-management-and-optimizations` (1 adelante / 39 ficheros),
`feed-tabs-phase1` → `feed-cap-i18n` → `feed-cap-at-insert` (encadenadas: mergearlas sueltas garantiza
conflicto), `merge-groups-phase1`, `research/oom-large-mihon-restore-2026-11-10`. Entre 8 y 19 días.

### 4.4 · Entregable con cuestionario

`espacio-unico/proyectos/shinku/PLAN-SHINKU-2026-12-04.md` — parche de 3 pasos para `build_check.yml`,
corrección del censo y **4 preguntas** para decidir (G25).

---

## 5 · AniZen · con todo lo aprendido, y con los issues abiertos

`has_issues` estaba **apagado**: `PATCH {"has_issues":true}` y ya hay tres issues medidos.

| # | Hallazgo | Dato duro |
|---|---|---|
| **1** | Ninguno de los 6 workflows ejecuta una prueba | `grep -rn "gradlew" .github/workflows/` → solo `assemble*`, `detekt`, `spotlessApply`; 0 runs |
| **2** | `baseline-prof.txt` optimiza firmas de otro paquete | `perfil:20613` → `presentation/updates/UpdatesScreenKt` vs fuente `package eu.kanade.tachiyomi.ui.updates` |
| **3** | `detekt` declara un baseline inexistente y 3 workflows dependen de él | `build.gradle.kts:21` vs `ls config/detekt/` |

Y el detalle que más dice del proyecto, en #1:

```
preview.yml:41     ./gradlew spotlessApply --no-daemon || true
spotless.yml:42    ./gradlew spotlessApply --no-daemon --continue || true
```

**Dos workflows que no pueden fallar.** Un semáforo pintado de verde a mano.

Entregable completo con cuestionario de 4 preguntas:
`espacio-unico/proyectos/anizen/AUDITORIA-ANIZEN-2026-12-04.md`.

Nota honesta: el 95 % de clases del perfil sin fuente que salió del muestreo es un **techo** (muchas son
lambdas y sintéticas que solo existen tras compilar). El dato que no admite discusión es el de
`UpdatesScreenKt`.

---

## 6 · Reglas · G25 escrita y sincronizada

Añadida **G25** a `REGLAS-FORTALECIDAS-2026-12-03.md` (246 → 293 líneas): *ante una duda, cuestionario a
llenar; nunca adivinar; y no bloquear el trabajo*. Con sus cinco reglas de redacción, sus límites (no
autoriza a parar, no convierte en pregunta lo medible) y sus dos ejemplos reales de hoy.

**Sincronizada en las tres forjas** leyendo de vuelta el tamaño:

```
  github 13969 B · gitlab 13969 B · codeberg 13969 B   → VEREDICTO: SINCRONIZADO en las tres
```

Y los dos entregables nuevos, también en las tres: `PLAN-SHINKU` (7.328 B) y `AUDITORIA-ANIZEN` (6.479 B).

---

## 7 · Entorno (por si hace falta reproducir)

`2 vCPU`, `1.982 MB` RAM, `java 21.0.13.1`, `android-36`, `android-37.0` + `android-37.2`,
`gradle 8.14.3`, `AGP 8.13.2`. SDK y caché en `/var/tmp` (se borran al reiniciar; el taller se reconstruye
con `reconstruir-taller`).

- `:app` de ShinKu compila **1.534 MB de RSS en un solo proceso Kotlin** en esta máquina: con 1.982 MB
  totales, ese es el techo real, no el tiempo.
- **Android 17 en el SDK hay que enlazarlo**: el SDK instala `platforms/android-37.0` y AGP busca
  `android-37` → `ln -s android-37.0 android-37`. Sin eso: *«Failed to find target with hash string
  'android-37'»* (costó un build de 8m 23s descubrirlo).

---

## 8 · Lo que queda

**Project Nox**, y nada más. Los cuatro repos anteriores están en el estado que pediste: Kototoro con los 4
cerrados y el CI arreglado, Kisara a cero, Komikku verificado, ShinKu con sugerencias y su censo corregido,
AniZen con tres issues medidos y su cuestionario.

Dentro de Nox, lo primero será lo mismo que en los otros tres: **medir antes de abrir** (su informe dice que
es fork de Mihon/Komikku con `compileSdk 37.2`, el único de los cuatro que compila contra Android 17).

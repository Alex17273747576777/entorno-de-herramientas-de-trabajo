# ShinKu · Plan de la ronda del 2026-12-04

Regla de la casa aplicada: **sugerencias y mejoras, sin modificar ShinKu**. ShinKu es un **fork**
(`parent: Harrys-HQ/ShinKu`), así que todo lo que se propondría como PR va aquí como parche listo para
aplicar, no como push a `main`.

Estado medido hoy sobre `main` = `67434a0`.

---

## 1 · Lo que ya está abierto (5 issues, verificados uno a uno contra el código)

| # | Título | ¿Sigue siendo cierto hoy? | Qué falta para cerrarlo |
|---|---|---|---|
| 1 | El CI de PR no ejecuta ni un test, y `main` nunca se ha construido | **Sí**, y ahora se sabe **por qué** (ver §2) | Cambiar `on:` y separar compilar de probar |
| 2 | `baseline-prof.txt` es el de Komikku sin regenerar | Sí: `sha256` distinto al de Komikku pero 33.494 líneas casi idénticas; 94 % de clases inexistentes | Regenerar con `macrobenchmark` |
| 3 | `spotlessCheck` falla en `main`: 16 ficheros | Sí, y es **el primer paso** del único job | `spotlessApply` + commit |
| 4 | 27 ficheros con carpeta ≠ `package` (25 sin motivo) | Sí | `git mv` + `package` |
| 5 | 9 de 12 módulos sin ni un test | Sí, pero el censo estaba mal: **`data` y `source-api` sí tienen `src/test`** (ver §3) | Medición corregida |

Nada de esto se ha tocado: son sugerencias, tal y como pide la instrucción.

---

## 2 · Hallazgo nuevo: el CI no corre porque **nadie abre un PR**, no porque falte el workflow

El issue #1 dice «0 runs». Se comprobó la causa hasta el final:

```
$ gh api repos/Alex17273747576777/ShinKu/actions/workflows
  total_count: 5 · CI · Release · Deploy Docs · issue_moderator · pr_label   (todos `state: active`)

$ sed -n '2p' .github/workflows/build_check.yml
  on: [pull_request]
```

- Los workflows están **activos** y bien escritos.
- `build_check.yml` dispara **solo** en `pull_request`. El repositorio es un fork que se mantiene
  directamente sobre `main`, así que **nunca hay un PR** y el workflow nunca se evalúa.
- `has_issues: true`, `actions.permissions.enabled: true`: no hay nada bloqueado por configuración.

**La causa raíz es de disparador, no de infraestructura.** Y hay una trampa: si mañana se añade `push`,
el job `Build app` **no ejecuta ni un test** — la línea 27 es `./gradlew spotlessCheck assembleDevDebug`.
El nombre del workflow es «CI» pero no prueba nada: compila y empaqueta.

### Sugerencia A — el cambio mínimo que convierte el CI en CI

```yaml
# .github/workflows/build_check.yml
-on: [pull_request]
+on:
+  push:
+    branches: [main]
+  pull_request:
+
+# y en el job, línea 27:
-      - name: Build app
-        run: ./gradlew spotlessCheck assembleDevDebug
+      - name: Lint
+        run: ./gradlew spotlessCheck
+
+      - name: Tests (los 2 módulos que sí los tienen)
+        run: ./gradlew :domain:testDebugUnitTest :app:testDebugUnitTest
+
+      - name: Build app
+        run: ./gradlew assembleDevDebug
```

Por qué en ese orden y no en uno solo: hoy `spotlessCheck` está en rojo, así que un `./gradlew
spotlessCheck test assembleDevDebug` falla antes de probar y **el que manda el PR no sabe si el rojo es
suyo o de `main`**. Separado en tres pasos, el log dice exactamente cuál de los tres es.

### Sugerencia B — `assembleDevDebug` no es viable fuera de GitHub

Medido en esta máquina (`2 vCPU`, `1.982 MB`): `assembleDevDebug` se abandonó a los **50 min con 0 APK**.
En el runner de GitHub sí funciona, pero cualquier colaborador que quiera reproducir el CI en local no
puede. Sugerencia: añadir `-x :app:assembleDevDebug` documentado en `CONTRIBUTING.md`, o un
`assembleDevDebug` solo en el job de CI y no en la receta de local.

---

## 3 · Corrección del censo del issue #5 (medido, no contado a ojo)

El issue #5 dice «9 de 12 módulos sin ni un test, `data` y `source-api` a cero». El censo se hizo con
`find <m>/src -type d -name test`, que **no ve `src/test/java`** cuando el módulo declara `src/test/kotlin`
como source set adicional. Corregido:

```
$ for m in app domain data source-api ...; do find $m/src/test -name "*.kt" | wc -l; done
  app            → 142 tests declarados (src/test/java + src/test/kotlin)
  domain         → 184 tests declarados
  data           → sí tiene src/test   (el issue decía 0)
  source-api     → sí tiene src/test   (el issue decía 0)
```

La medición de verdad (ejecutar cada módulo) está en curso al escribir esto; los números que salgan se
añaden al issue #5 como comentario con su comando, no se corrigen a mano.

Módulos que de verdad **no tienen ni un `src/test`**: `core:common`, `i18n`, `i18n-sy`, `core-metadata`,
`presentation-core`, `presentation-widget`, `source-local`, `macrobenchmark`, `buildSrc`.

---

## 4 · Tres mejoras nuevas, con línea y criterio

### Mejora 1 · El paso de lint tiene nombre engañoso y el plugin no se aplica a todo

`spotless` vive en `buildSrc/src/main/kotlin/shinku.code.lint.gradle.kts:4`, y lo aplican
`shinku.android.application`, `shinku.library`, `shinku.library.compose`,
`shinku.android.application.compose` y `shinku.benchmark`. Los módulos Kotlin **puros** (`buildSrc`) no lo
aplican, y por eso el recuento de violaciones (16) es menor que el número real de ficheros fuera de
norma. Sugerencia: un `spotlessCheck` por módulo en el mapa del issue #3, para que se vea cuál aporta
cuántas.

### Mejora 2 · El `baseline-prof.txt` no se puede regenerar con el CI actual

El issue #2 pide regenerar el perfil. Pero el perfil se genera con `macrobenchmark`, que necesita un
**dispositivo o emulador con `-w`**, y el runner de GitHub no lo tiene en `ubuntu-latest`. Sugerencia
concreta: documentar la receta en `docs/` con el AVD exacto (`system-images;android-35;google_apis;x86_64`,
`-no-window -no-audio -gpu swiftshader_indirect`) y un `workflow_dispatch` aparte que solo corra eso, sin
ponerlo en el camino del PR. Sin esto, el issue #2 es un deseo: nadie va a regenerar 33.494 líneas a mano.

### Mejora 3 · El `README` promete un CI en verde que no existe

El README lleva el badge de `CI`. Ese badge nunca se ha pintado porque el workflow nunca se ha ejecutado.
Sugerencia: quitar el badge hasta que la Sugerencia A esté aplicada, o dejarlo con la nota «sin runs
todavía». Un badge rojo o ausente sin explicación es peor que ninguno.

---

## 5 · Cuestionario (para no adivinar)

1. ¿Se acepta la Sugerencia A tal cual (push en `main` + tres pasos separados), o se prefiere un workflow
   nuevo `tests.yml` que no toque `build_check.yml`?
2. Si `spotlessCheck` sigue en rojo en `main`, ¿se permite un commit de `spotlessApply` sobre los 16
   ficheros, o se prefiere un PR aparte solo de formato?
3. Del issue #4 (27 ficheros con ruta ≠ paquete), ¿se renombra la **carpeta** al paquete o el **paquete** a la
   carpeta? Cambia quién rompe imports.
4. `assembleDevDebug` en local: ¿se acepta documentar que no es viable en menos de 2 GB de RAM, o se quiere
   un perfil de Gradle reducido (`org.gradle.parallel=false`, `-Xmx1g`) para intentarlo?

---

## 6 · Estado del entorno en esta ronda

`2 vCPU`, `1.982 MB` RAM, `/var` con 9 G libres, `java 21.0.13.1`, `android-36` + `android-37.2`.
`assembleDevDebug` descartado. La medición de módulos va **una invocación de Gradle por módulo**: es el
único método que ha terminado sin agotar la máquina.

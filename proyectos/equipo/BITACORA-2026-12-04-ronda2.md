# Bitácora · ronda 2 del 2026-12-04

Añade a `INFORME-TURNO-2026-12-04-ronda2.md` lo que se supo **después** de escribirlo. Nada de esto
sustituye a ese informe: lo completa.

---

## 1 · El nightly: segundo fallo, encontrado arreglando el primero

**Cómo se supo:** disparar el nightly a mano sobre el commit ya arreglado (`fd00326`) y leer los pasos por
API, no por la consola.

```
run 47338205722 · devel/fd00326
 5 Decode release keystore (degrades…)        success
 6 Reader tests before shipping the artifact  success
 7 Build Nightly APK (signed)                 skipped
 8 Build Nightly APK (unsigned)               success      ← el APK se construye
 9 Collect APKs                               success
11 Publish Nightly Release                    FAILURE      ← nuevo
```

y la prueba de la causa:

```
$ GET /repos/…/Kototoro/actions/secrets
  total_count: 0
```

`.github/workflows/nightly.yml:127  test -n "$GH_TOKEN"` — **el mismo antipatrón que #9**, y no una vez:
`grep -c 'test -n "$GH_TOKEN"'` daba **4** (build, windows, macos, ios).

- **#11** abierto con la secuencia de pasos y el `total_count: 0`.
- **PR #12** con el guardián en las cuatro: aviso + `exit 0`, APK como artifact.
- Mergeado (`abe31109`) tras `mergeable_state: clean`.
- Nightly redisparado: `47342244155`, ya pasó los pasos 5 y 6.

**Lección que se queda:** un `test -n` sobre un secreto es una bomba de relojería; se busca en **todo** el
workflow a la vez, no donde explotó.

---

## 2 · ShinKu: los 234 tests ejecutados, con XML

```
:domain:testDebugUnitTest      → BUILD SUCCESSFUL in 1m         → 92 tests, 0 fallos, 11 clases
:app:testDevDebugUnitTest      → BUILD SUCCESSFUL in 28m 15s    → 142 tests, 0 fallos, 1 saltado, 37 clases
```

**Total 234, no 326.** El censo del issue #5 se corrigió con dos comentarios que citan el XML.

Y el dato que ordena el diseño del CI: `:app` tarda **28m 15s** y llega a **1.534 MB de RSS en un solo
proceso de Kotlin** en una máquina de 1.982 MB. Por eso el workflow de tests tiene que ser **su propio job**,
no un paso de un release.

---

## 3 · AniZen: no era «no se probó», era **«no compila»**

El primer intento de `:domain:testDebugUnitTest` no llegó a ejecutar nada:

```
> Task :domain:compileDebugUnitTestKotlin FAILED
e: …/FetchIntervalScheduledTest.kt:30:40  Suspend function 'suspend fun toAnimeUpdate(…)'
   can only be called from a coroutine or another suspend function.
e: …/FetchIntervalScheduledTest.kt:56:40  (la misma)
```

Causa con línea:

```
domain/src/main/java/tachiyomi/domain/anime/interactor/FetchInterval.kt:17   suspend fun toAnimeUpdate(
domain/src/test/java/tachiyomi/domain/anime/interactor/FetchIntervalScheduledTest.kt:17,44   fun `…`() {
```

**Abierto AniZen #4** con el `e:` completo, la línea de producción, la de test y el parche propuesto
(`= runTest` en los dos tests, más `import kotlinx.coroutines.test.runTest`).

Esto es la demostración de por qué el issue #1 de AniZen (0 workflows ejecutan tests) no es cosmético: hay un
test que **no compila** y nadie lo sabe porque nada compila los tests.

Los parches de #4 están escritos también en el clon local, en la rama `test/fetch-interval-runTest`, **sin
empujar**: el repositorio es un fork y la instrucción es sugerir.

---

## 4 · Estado del artefacto de entrega

| Pieza | Dónde | Comprobación |
|---|---|---|
| `bloque-2026-12-04-ronda2.tar.gz` | Dropbox `/respaldo-nube/` | `size: 15455` y `content_hash` devueltos por la API |
| ídem | Google Drive | `size: 15455`, id `1z69pSZankojve-w1-90tazJreevId0iI` |
| Reglas con G25 (293 líneas) | GitHub · GitLab · Codeberg | 13.969 B en las tres |
| `PLAN-SHINKU-2026-12-04.md` | las tres forjas | 7.328 B |
| `AUDITORIA-ANIZEN-2026-12-04.md` | las tres forjas | 6.479 B |
| `INFORME-TURNO-2026-12-04-ronda2.md` | las tres forjas | 8.932 B |

El `sha256` del tar es `c65aa4e168d7d8ab52fccb5cfce0b4c89fc859f9a3a3ae2c9c05d276170073ca`.

---

## 5 · Lo que queda encendido y sin cerrar

1. **Nightly `47342244155`** y **`:app` de AniZen**: los dos en ejecución al escribir esto. Sus resultados se
   añaden como comentario en #11 y en AniZen #1 respectivamente — no se anotan a mano antes de verlos.
2. **Project Nox**: lo único del encargo que queda por empezar.
3. **Cuestionarios pendientes**: ShinKu §5 (`PLAN-SHINKU`) y AniZen §6 (`AUDITORIA-ANIZEN`). No bloquean.

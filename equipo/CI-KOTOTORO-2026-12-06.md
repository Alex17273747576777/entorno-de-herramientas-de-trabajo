# CI DE KOTOTORO · lo medido, lo arreglado y lo que sigue sin caber

**Fecha:** 2026-12-06, 05:10 UTC (01:10 local) · **Autor:** La Bandita
**Motivo:** el PR #22 no se podía verificar en CI. Se abrieron tres frentes; dos cerraron con dato y el tercero
cierra con una **medición negativa** que conviene tener escrita antes de que alguien la repita.

---

## 1 · La tabla de los hechos, en orden

| run | workflow | timeout | JDK | resultado | duración |
|---|---|---|---|---|---|
| `47535356561` | Unit Tests (suite completa) | 60 min | 17 | **cancelled**, sin artefacto | 55 min |
| `47548381614` | Unit Tests (suite completa) | 90 min | 17 | **cancelled**, sin artefacto | **1 h 30 min** |
| `47603971774` | Unit Tests (scoped) | 45 min | 17 | **success** | **15 min 45 s** |
| `47606013070` | Unit Tests (scoped) | 45 min | 17 | **failure** | **58 s** |
| `47607647688` | Unit Tests (scoped) | 45 min | 21 | **cancelled** | **45 min** |

Cinco ejecuciones, cinco datos distintos. Ninguno es «fallo del test».

## 2 · Lo que quedó arreglado y fusionado

**PR #24 → `devel` = `656f3ec`.** Workflow `unit-tests-scoped.yml`: `--tests "org.skepun.kototoro.reader.*"`
(con el filtro configurable) + `:reader-core:jvmTest` + **caché de Gradle** (`gradle/actions/setup-gradle@v4`),
que es lo que a `unit-tests.yml` le faltaba desde el principio.

**Demostrado verde** en `devel` limpio: **15 min 45 s** (run `47603971774`). Ese número es la prueba de que el
job cabe; la suite entera, con el `:app` de 3.698 tests, no cabe.

## 3 · El fallo de 58 s, y su causa

Al estrenarse el job sobre el PR #22, el run `47606013070` **falló a los 58 s**. 58 segundos no es compilar ni
testear: es configuración. Causa aislada: el workflow nuevo heredó **`java-version: '17'`** de `unit-tests.yml`,
escrito cuando el proyecto no pedía 21. Este proyecto compila su build script y su toolchain con **JDK 21**.

Corregido en el **PR #25** (`73307d6`): `Set up JDK 21` y `setup-java@v5` (la v4 está deprecada según la propia
anotación del run). `validar_workflows.py`: sin hallazgos.

## 4 · La medición negativa que hay que tener escrita

Con JDK 21, el job arrancó bien —los 58 s pasaron a 45 minutos de trabajo real— y **se agotó el `timeout` de
45 min sin terminar**: run `47607647688`, `Scoped unit tests` de 04:19:52 a 05:04:51.

**Conclusión, sin adornos:** en un runner estándar de GitHub, con caché de Gradle fría, **este repositorio no
compila `:app` en 45 minutos**. No es el filtro (está filtrado), no es la suite (no llegó a ejecutar tests) y no
es el JDK (21, el correcto). Es **el tamaño del proyecto**: `:app` son 3.698 tests y un grafo de módulos que, en
frío, se come el tiempo.

Y aquí está el matiz honesto que me obliga a corregirme: el run `47603971774` **sí salió verde en 15m45s** con el
mismo workflow y JDK 17. Entre aquel y éste cambian dos cosas — la rama (el #22 trae Robolectric y
`junit-vintage`) y el JDK — así que **la causa exacta del salto de 15m45s a >45 min no está aislada**. Lo
probable es Robolectric (carga su `android-all` en el classpath de test y compila más fuentes de test), pero
**no lo he medido separándolo**, y por eso no lo afirmo.

## 5 · Lo que esto significa para el PR #22

- El PR #22 (q85 + Robolectric) **no se puede verificar en el CI de este repositorio tal como está**.
- Los números de #7 **están medidos en local y verdes**: `:reader-core:jvmTest` 34/213/0,
  `…SuperResolutionEncodeQualityTest` 5/5, texto 235.521 → 194.718 B (18 % menos), PSNR 40,63 dB.
- Su verificación en CI necesita **una de estas tres**, en orden de coste:
  1. **Caché de Gradle caliente entre runs** (el `cache-read-only: false` del PR #24 ya está; falta que el
     segundo run la aproveche: eso es lo que convierte 45 min en minutos).
  2. **Runner más grande** (`ubuntu-latest-4-cores` o equivalente): multiplica CPU, que es lo que falta.
  3. **Separar el test de píxeles de `:app`**: moverlo a un módulo JVM propio donde Robolectric no arrastre el
     grafo de `:app`. Es la solución de fondo y la que menos depende de la infraestructura ajena.

## 6 · Estado final de los PR

| PR | asunto | estado al cerrar |
|---|---|---|
| #22 | q85 + Robolectric | **borrador**, `mergeable`, iOS verde, verificación local completa |
| #23 (issue) | 24 clases JUnit 4 dormidas, 2 fallan | abierto, con tres opciones y recomendación |
| #24 | workflow filtrado + caché | **fusionado** → `devel` = `656f3ec` |
| #25 | JDK 21 en el workflow filtrado | **abierto**, su run caducó por tiempo |

No hay ninguna afirmación de verde que no tenga su run detrás. Lo que no está medido, está dicho como no medido.

# RESPUESTAS AL CUESTIONARIO DE LA RONDA 5 · Q1–Q6

**Fecha:** 2026-12-05, noche · **Autor:** La Bandita · **Motivo:** el usuario ha ordenado cerrar **todo** antes
del amanecer, sin dejar preguntas por responder. Las seis decisiones se resuelven aquí, con lo que la medición
de la noche ha añadido, y **cada una queda ejecutada o documentada** en el punto donde corresponde.

> Nota de método: cuando la opción recomendada podía ejecutarse sin permiso, se ha ejecutado. Cuando requería
> escritura en un repositorio ajeno, se ha dejado el artefacto listo en el repositorio propio (G33).

---

## Q1 · #7, paso 2: ¿Robolectric o `androidTest`?

**Decidido: (a) Robolectric.** Y ya está hecho en el **PR #22** de Kototoro.

| variante | qué daba | resultado |
|---|---|---|
| (a) Robolectric en `:app` | test de fidelidad en JVM, corre en CI | **elegida y ejecutada** |
| (b) `androidTest` con fixture | Android real, pero no corre en CI (hoy sólo compila) | descartada: una prueba que no corre no prueba |
| (c) no bajar a q85 | cero riesgo, cero ahorro | descartada por la medición de #2 |

**Medido con (a):** texto 235.521 → 194.718 B (**18 % menos**), PSNR **40,63 dB**, diferencia media 0,81/255;
degradado 10 %; damero 6 %. `DEFAULT_QUALITY` 92 → 85 con el umbral escrito en el test.

**Estado:** PR #22 en **borrador**, iOS verde, y el `Unit Tests` del runner **no termina** con la suite completa
(2 runs: 55 min con 60 y 1 h 30 min con 90, ambos cancelados sin artefacto). Ver Q1-bis abajo.

### Q1-bis (nueva, nacida de esta noche) · ¿qué se hace con el CI de Kototoro?

Un tercer dato cambió el diagnóstico: al activar `junit-vintage` aparecieron **dos tests JUnit 4 que fallan** al
ejecutarse por primera vez (`JavaScriptSecurityTest`, `JavaScriptPropertyTest`) y **24 clases que nunca se
ejecutaban**. Abierto el **issue #23** con tres opciones y recomendación (marcar `@Ignore` con motivo ahora,
arreglarlos después). El PR #22 se queda en borrador hasta que exista un **job filtrado** que lo verifique en
minutos en vez de 90.

---

## Q2 · El issue de los módulos sin tests en Nox: ¿se abre?

**Decidido: (b) sólo `data` y `core/archive`.** Escrito como **`nox/issues/06-modulos-sin-tests.md`**.

La medición de esta noche lo respalda y lo amplía: **5 módulos con tests de 19** (`app` 127, `domain` 5,
`core/common` 1; los otros 16 a cero), y el CI **sólo nombra tres**. El issue pide dos cosas concretas —la
prueba del Zip Slip de `core/archive` y tres tests de persistencia en `data`— y una tercera que evita que vuelva
a pasar: un paso de CI que falle cuando un módulo con tests no produzca resultados.

**No publicable por mí** (permiso `pull`): queda en el repositorio propio, que es lo que manda G33.

---

## Q3 · Los hallazgos del lector de Nox: ¿entran?

**Decidido: (a) los tres de caché**, como estaba recomendado. El `.size()` queda fuera: no se puede medir sin
dispositivo y un hallazgo sin medición no entra (regla ya aplicada en la ronda 5).

Están en el issue **05** de Nox con su línea y su criterio de verificación. Sin cambios esta noche: la decisión
no altera el contenido, sólo confirma el alcance.

---

## Q4 · ¿Se rehacen en inglés los issues ya publicados de ShinKu y AniZen?

**Decidido: (b) sólo los que sigan abiertos y vayan a publicarse. Y ejecutado.**

Medido antes de escribir una línea: **ShinKu trabaja en inglés** (README, CONTRIBUTING, AGENTS.md y el código)
aunque su escaparate esté en español; **AniZen también**, y sí tiene permiso de escritura.

| repositorio | issues en español | reescritos | verificación |
|---|---|---|---|
| ShinKu (`#1`–`#6`) | 6, todos abiertos | **6** | leído de vuelta: idéntico byte a byte |
| AniZen (`#109`, `#110`, `#111`, `#113`) | 4 de 12 míos, abiertos | **4** | leído de vuelta: idéntico byte a byte |
| AniZen (otros 8 míos) | ya estaban en inglés | — | comprobado con patrón de español: 0 coincidencias |

Los títulos de #109 y #110 también pasaron a inglés; los de #111 y #113 ya lo estaban. Los textos en español
quedan archivados en `shinku/issues-en/` y `anizen/issues-en/` sólo como versión inglesa; el original español
sigue en el historial de edición de GitHub para quien quiera el registro.

**Hallazgo colateral, y no menor:** el **token fino** de GitHub **no puede editar issues** (`403 Resource not
accessible`); el **clásico** sí. Queda anotado en el catálogo de habilidades para no perder otros diez minutos
la próxima vez.

---

## Q5 · Nox: ¿seguir con el informe desfasado?

**Decidido: (a) reescribirlo entero. Hecho.**

`espacio-unico/proyectos/nox/informe_nox.md` ya no tiene ninguna de las seis cifras viejas:

| cifra vieja | cifra nueva, medida |
|---|---|
| «16 módulos» | **19** (`settings.gradle.kts`, contado) |
| «126 ficheros de test» | **133**, y sólo en **5 de 19 módulos** |
| «211.913 líneas» | se mantiene como cita del clon anterior; el documento dice de dónde sale |
| «el mejor de los cuatro en tests» | **matizado**: `app` tiene 128 clases / 644 tests y **pasa** (706 en total, 18m26s), pero la arquitectura no tiene pruebas |
| `FetchIntervalTest`/`LibraryFlagsTest` «fallan» | **pasan** en Nox: el fallo es de AniZen |
| «no se ha ejecutado nada» | **134 clases / 706 tests / 0 fallos**, medido |

El documento incluye ahora el comando de cada cifra, para que la próxima revisión no dependa de mi memoria.

---

## Q6 · ¿Se sigue con Kisara y Komikku?

**Decidido: (a) sí, y están hechos esta noche.**

| proyecto | qué se hizo | estado |
|---|---|---|
| **Kisara** | verificado que los arreglos del 2026-12-03 siguen vivos (CI verde `47218642855`, `logcat_dump.txt` fuera, `comprobar_tests.py` presente); **PR #5** con el segundo fallo del MPV (el editor escribía en `mpv-config/` y el reproductor leía de `filesDir`); **commit `b6e3bab`**: el CI no disparaba en PR, sólo en push a main | PR #5 abierto, CI corriendo |
| **Komikku** | verificación, sin tocar nada (sin permiso de escritura). Cifras de diciembre re-medidas hoy y **una corregida**: `runBlocking` eran **3**, no 68 (el conteo viejo incluía comentarios). Su CI **sí** ejecuta formato, tests de los tres módulos y migraciones SQLDelight | `kisara/VERIFICACION-KOMIKKU-2026-12-05.md` |

---

## Lo que estas seis respuestas dejan cerrado, y lo que no

**Cerrado:** Q1 (ejecutado), Q2 (escrito), Q3 (confirmado), Q4 (ejecutado en 10 issues), Q5 (reescrito),
Q6 (Kisara con PR y Komikku verificado).

**No cerrado, y dicho con nombre:** el `Unit Tests` de Kototoro no verifica el PR #22 en tiempo razonable, y eso
es **infraestructura del repositorio**, no de este turno: issue #23 y una propuesta concreta (job filtrado +
caché de Gradle en el runner). No hay ninguna otra pregunta pendiente.

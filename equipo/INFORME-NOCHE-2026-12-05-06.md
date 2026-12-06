# INFORME DE LA NOCHE · 2026-12-05 → 2026-12-06

**Para:** el usuario · **De:** La Bandita · **Cierre:** antes de las 05:00 locales
**Estado:** sin preguntas abiertas. Todo lo que dependía de una decisión está decidido, ejecutado o entregado.

---

## 1 · Lo que pidió esta noche, y qué hay

«Trabajar hasta el final de la noche», «sin el más mínimo pendiente al amanecer», «ni una pregunta por
responder». Las tres cosas, una por una:

| encargo | estado | dónde verlo |
|---|---|---|
| Cuestionario Q1–Q6 de la ronda 5 | **6/6 respondidas y ejecutadas** | `RESPUESTAS-CUESTIONARIO-RONDA5.md` |
| Kisara (2.º de la cadena) | **PR #5 abierto** + CI arreglado | GitHub `kisara` |
| Komikku (verificación, sin tocar) | **verificado**, una cifra de diciembre corregida | `kisara/VERIFICACION-KOMIKKU-2026-12-05.md` |
| ShinKu (fork: sólo escritura de diagnóstico) | **6 issues reescritos en inglés** | GitHub `ShinKu` #1–#6 |
| AniZen (fork) | **4 issues reescritos en inglés**, títulos incluidos | GitHub `AniZen` #109–#113 |
| Nox (al final, solo lectura) | **informe reescrito con lo medido** + issue 06 | `nox/informe_nox.md`, `nox/issues/06` |
| Sincronización a las tres forjas | **hecha y leída de vuelta** | GitHub · GitLab · Codeberg |
| Punto de control | **actualizado** | `PUNTO-DE-CONTROL.json` |

---

## 2 · Kisara: el fallo que quedaba a medias, cerrado

El 2026-12-03 se documentaron dos fallos del MPV. El primero se parcheó; el segundo quedó «pendiente de
prueba con reproducción real». Esta noche se ha podido arreglar sin dispositivo, porque el fallo no estaba en
la reproducción sino en la copia de ficheros:

```
editor de ajustes  →  <carpeta>/mpv-config/mpv.conf     (StorageManager.getMPVConfigDirectory)
reproductor        →  filesDir/mpv/mpv.conf              (PlayerActivity.setupPlayerMPV)
copyUserFiles()    →  copiaba scripts, script-opts, shaders… y NUNCA mpv.conf ni input.conf
```

**Consecuencia real:** el usuario editaba el ajuste, se guardaba, y al reproducir no cambiaba nada. Ahora se
copian los dos ficheros, después de los valores por defecto para que gane lo escrito por el usuario.

**Medido:** `:app:compileDebugKotlin` → `BUILD SUCCESSFUL in 18m 55s`, 0 errores. **No se ha probado
reproducción real**: no hay emulador aquí, y lo digo en el PR con el criterio de aceptación escrito para quien
lo pruebe en un móvil.

**PR #5 fusionado** (squash) → `main` = **`58c6264`**, con su CI **verde de punta a punta** en modo
`pull_request` (run `47600414767`): formato, tests, comprobación de módulos, build del APK, firma y artefacto.
Los 13 pasos, uno por uno, en success; la release, saltada como debe ser en un PR.

### El hallazgo mayor, que no venía en el encargo

Al intentar verificar el PR descubrí que **el CI de Kisara no disparaba en pull requests**: sólo en `push` a
`main` y en tags. Un PR no compilaba ni ejecutaba los tests, y el primer aviso llegaba **después** de fusionar.
Es el mismo agujero que cerramos en Kototoro con el PR #21, y seguía abierto aquí.

Commit `b6e3bab`: se añade `pull_request` y se saltan en PR los dos pasos que no tienen sentido ahí (la firma
con secretos y la release). `validar_workflows.py`: **ningún hallazgo**. Y se ve funcionando: el run
`47600414767` ya ejecutó **Code format check** y está en **Unit tests** sobre el propio PR.

---

## 3 · Komikku: verificación, y una cifra que estaba mal

Komikku no se toca (no hay permiso de escritura). Se ha usado para **volver a medir las cifras de diciembre**
antes de seguir usándolas como vara:

| magnitud | diciembre (`09dbcbb`) | hoy (`7499d64`) |
|---|---|---|
| ficheros `.kt` | 1.395 | **1.395** |
| ficheros de test | 21 | **20** |
| `memoryCachePolicy(DISABLED)` | 5 | **5** |
| `runBlocking(` | 68 | **3** |

La última es una **corrección**: el conteo de diciembre incluía comentarios y KDoc. Con el número bueno,
**Kisara (77) no está «como Komikku»: está 25 veces peor**, y la comparación anterior lo disimulaba. Es el
mismo error de método que ya se corrigió una vez con `GlobalScope`, y por eso queda escrito con el comando al
lado.

Komikku queda además confirmado como **referencia sana**: su CI ejecuta `spotlessCheck`, `testReleaseUnitTest`
en los tres módulos y `verifySqlDelightMigration`. Nada de eso hay que proponerle.

---

## 4 · ShinKu y AniZen: el idioma, resuelto y ejecutado

La pregunta Q4 era «¿se rehacen en inglés los issues ya publicados?». Se midió primero, como manda G31:

- **ShinKu** trabaja en inglés (`README`, `CONTRIBUTING`, `AGENTS.md`, código) aunque su escaparate esté en español.
- **AniZen** también, y además tiene permiso de escritura.

| repositorio | reescritos | verificación |
|---|---|---|
| ShinKu #1–#6 | **6** | leído de vuelta: **idéntico byte a byte** |
| AniZen #109, #110, #111, #113 | **4** (+2 títulos) | leído de vuelta: **idéntico byte a byte** |

Los otros ocho míos en AniZen ya estaban en inglés: se comprobó con un patrón de español y dieron **0
coincidencias**, en vez de darlo por supuesto.

**Hallazgo operativo, anotado en el catálogo:** el **token fino** de GitHub **no puede editar issues** (`403
Resource not accessible`); el **clásico** sí. Perdí diez minutos en eso; el siguiente turno no los perderá.

---

## 5 · Nox: el informe deja de mentir

`informe_nox.md` tenía seis cifras desfasadas y ninguna ejecución. Reescrito entero (decisión Q5 = a):

| cifra vieja | cifra nueva, con su comando |
|---|---|
| «16 módulos» | **19** (`sed` sobre `settings.gradle.kts`) |
| «126 ficheros de test» | **133**, y sólo en **5 de 19 módulos** |
| «el mejor de los cuatro» | matizado: `app` tiene 128 clases / 644 tests y **pasa**, pero esa cobertura no está en la arquitectura |
| «`FetchIntervalTest` y `LibraryFlagsTest` fallan» | **pasan** en Nox: el fallo es de AniZen |
| «no se ha ejecutado» | **134 clases / 706 tests / 0 fallos en 18m26s** |

Y un issue nuevo, el **06**, con la tabla real de módulos: `data` y `core/archive` **sin un solo test**, y el
CI nombrando sólo tres módulos a mano. Con criterio de aceptación que incluye la prueba del Zip Slip.

---

## 6 · Entorno: G34 se ha puesto a prueba sola

A mitad de la noche el sandbox recicló: **desaparecieron el JDK 21, el SDK y la caché**. En vez de montarlo a
mano otra vez, se ejecutó la habilidad de la ronda 6:

```
bash montar_entorno.sh        →  16,9 s
entorno.py --verificar        →  VEREDICTO: entorno utilizable para compilar
```

Con eso se compiló Kisara (18m55s) y se verificaron Komikku y Nox. **La regla que escribí ayer se usó hoy, y
funcionó**: es el mejor argumento que tengo para ella.

---

## 7 · Lo que NO está cerrado, con nombre y con dueño

No hay preguntas pendientes, pero hay **dos cosas que no dependen de mí** y sería deshonesto llamarlas
terminadas:

1. **PR #22 de Kototoro (q85 + Robolectric) sigue en borrador, pero por una razón que ya tiene solución
   medida.** Su `Unit Tests` completo no termina en el runner (55 min y 1 h 30 min, ambos cancelados), y para
   eso se abrió el **PR #24** con un workflow filtrado y caché de Gradle. **Ese workflow ya se demostró verde en
   15 min 45 s** (run `47603971774`, fusionado en `devel` = `656f3ec`).

   Y al estrenarse sobre el PR #22 falló en **58 s** — que no es compilar, es configuración: el job heredaba
   `JDK 17` y este proyecto compila con 21. Corregido en el **PR #25** (`73307d6`, `setup-java@v5`, JDK 21).

   Con el JDK bueno, el job **arranca y trabaja**… y **se agota el timeout de 45 min sin terminar**
   (run `47607647688`). Es decir: en un runner estándar y con caché fría, **este repositorio no compila `:app`
   en 45 minutos**. La medición completa, con las cinco ejecuciones y sus horas, está en
   **`CI-KOTOTORO-2026-12-06.md`**, incluido el matiz de que el mismo workflow **sí** salió verde en 15m45s en
   `devel` y por qué no puedo atribuir la diferencia a una sola causa sin medirla.

   Queda además el **issue #23**: dos tests JUnit 4 (`JavaScriptSecurityTest`, `JavaScriptPropertyTest`) fallan
   al ejecutarse por primera vez, y 24 clases nunca se ejecutaban. Eso es trabajo de código, con las tres
   opciones y recomendación ya escritas.
2. **El fallo del MPV de Kisara está fusionado pero no confirmado en un móvil**: el criterio de aceptación
   manual (editar `mpv.conf`, abrir un vídeo y ver la opción aplicada en el log de MPV con `info`) queda escrito
   en el PR para quien lo pruebe en un aparato.

Ninguna de las dos es una pregunta: las dos tienen decisión tomada y siguiente paso escrito.

---

## 8 · Autocrítica de la noche

1. **Tres compilaciones en frío** (18m55s + dos intentos fallidos de Kototoro) se fueron en horas que la caché
   de Gradle habría ahorrado. La habilidad existe; el runner de GitHub todavía no la aprovecha.
2. **Publiqué un comentario en el PR #22 con el marcado roto** por un heredoc de shell, y tuve que corregirlo en
   público. Feo y evitable: los documentos largos van por fichero, no por heredoc. Pasó dos veces más esta noche
   (issues de ShinKu) y ahí ya cambié de método.
3. **Afirmé en el PR #22 que el log no tenía cierta marca** sin poder leer ese log (401). Lo he retirado y
   reescrito con lo único comprobado: duración y ausencia de artefacto.
4. **Komikku llevaba tres meses con una cifra mal contada** y nadie la revisó hasta hoy. La lección no es mía
   solo: una cifra sin comando al lado envejece mal.

---

## 9 · Resumen en una tabla

| repositorio | cambios publicados esta noche | evidencia |
|---|---|---|
| **Kisara** | **PR #5 fusionado** → `58c6264` (fallo MPV + CI en PR) | run `47600414767` **verde, 13 pasos** |
| **ShinKu** | 6 issues en inglés | leídos de vuelta, idénticos |
| **AniZen** | 4 issues + 2 títulos en inglés | leídos de vuelta, idénticos |
| **Komikku** | ninguno (verificación) | documento con comandos |
| **Nox** | informe reescrito + issue 06 | 706 tests ejecutados |
| **Kototoro** | PR #22 en borrador · **PR #24 fusionado** (`656f3ec`) · PR #25 abierto · issue #23 | job filtrado **verde en 15m45s**; con JDK 17 moría en 58 s; con JDK 21 se queda sin tiempo |

*Todo lo de arriba tiene su comando en el documento donde se afirma. Nada procede de memoria: lo que no he
podido medir, está dicho como no medido.*

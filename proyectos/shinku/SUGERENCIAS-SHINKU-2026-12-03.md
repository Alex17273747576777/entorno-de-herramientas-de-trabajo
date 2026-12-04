# SHINKU · escaneo medido y sugerencias (2026-12-03)

*Encargo: escanear ShinKu, medirlo y **sugerir** — sin modificar una línea de ShinKu. Todo lo que hay
aquí se puede reproducir con el comando que aparece al lado. Lo que no pude medir, lo digo.*

**Repo escaneado:** `Alex17273747576777/ShinKu` · HEAD **`67434a0`** («Release ShinKu 2.8.6») · `main`,
0 commits por detrás de su remoto · fork de `Harrys-HQ/ShinKu`.

---

## 0 · La conclusión en una línea

**ShinKu es el fork más sano de los cuatro que estamos mirando** (49 ficheros de test frente a 10 de Kisara
y 21 del propio Komikku), pero arrastra **dos deudas que no se ven compilando**: un *baseline profile* que
apunta a paquetes que ya no existen y un CI que nunca ha ejecutado un solo test. Las dos se arreglan sin
tocar lógica de la app.

---

## 1 · Medida contra el original (Komikku `09dbcbb` ↔ ShinKu `67434a0`)

```
$ python3 comparar.py komikku shinku
```

| | Komikku | ShinKu | lectura |
|---|---|---|---|
| ficheros `.kt` | 1.395 | **1.536** | +141 |
| líneas | 191.309 | **208.529** | +17.220 (+9 %) |
| `compileSdk` | 36 | **37** | target 36 |
| ficheros de test | **21** | **49** | **+28** |
| `runBlocking` en `src/main` | 67 | **59** | **−8** |
| `GlobalScope.launch` | 4 | 4 | **heredados, no añadidos** |
| `printStackTrace` | 8 | 8 | heredados |
| `TODO(` | 6 | **2** | −4 |
| `FIXME` | 4 | **0** | −4 |
| `Thread.sleep` | 1 | 1 | heredado |
| `memoryCachePolicy(DISABLED)` | 5 | **6** | +1 (`BaseUpdatesGridGlanceWidget.kt:134`) |

### Lo que esto significa

1. **ShinKu no hereda los defectos de Kisara.** Kisara dobló el código (+104 % de ficheros) y **perdió**
   ficheros de test (21 → 10). ShinKu creció poco (+9 % de líneas) y **multiplicó** los tests (21 → 49).
2. **Los 4 `GlobalScope.launch` no son de ShinKu.** Están en los mismos 2 ficheros que en Komikku:
   `core/common/.../CoroutinesExtensions.kt:22,33,44` y `RxCoroutineBridge.kt:75`. Es deuda heredada,
   no una regresión introducida. *(Comprobado fichero a fichero, no por nombre de clase.)*
3. **`runBlocking` baja, no sube.** 59 en `src/main` frente a 67 del original. Señal buena: no han
   resuelto la concurrencia bloqueando más hilos.

> **Corrección de método:** un patrón que atrape comentarios infla la cuenta. `\bGlobalScope\b` daba 13
> en Kisara donde hay 6 usos reales. Aquí se cuentan **usos** (`GlobalScope.launch`), nunca menciones.

---

## 2 · Sugerencia 1 (la más importante) · el *baseline profile* está muerto

**Qué es.** `app/src/main/baseline-prof.txt` es la lista de clases que ART debe compilar por adelantado
(AOT) para que la app arranque rápido. Con AGP 8.13.2 y el fichero en `src/main/`, AGP lo mete en el APK
**automáticamente**. Es lo que hace que un fork se sienta «igual de rápido» que el original.

**Qué pasa.** Ese fichero es **el de Komikku, sin regenerar**:

```
$ sha256sum komikku/app/src/main/baseline-prof.txt shinku/app/src/main/baseline-prof.txt
a6901c14…  komikku/app/src/main/baseline-prof.txt
2864365…   shinku/app/src/main/baseline-prof.txt
$ diff <(sort A) <(sort B) | grep -c '^[<>]'
21        # de 33.494 líneas: son el MISMO fichero
```

Las 21 líneas que sí cambiaron son de ExHentai. Nada más. Pero ShinKu renombró los paquetes de
`eu.kanade.tachiyomi.*` a `com.shinku.reader.*`, y **el perfil sigue pidiendo los nombres viejos**:

```
$ python3 verificar_perfil.py shinku
  clases propias declaradas en el árbol: 2248
  ficheros .kt cuya carpeta NO coincide con su package: 27
=== app/src/main/baseline-prof.txt
  clases referenciadas (totales) : 2459
  del propio producto            : 266
  que EXISTEN en el árbol        : 16   (6 %)
  que NO existen (peso muerto)   : 250  (94 %)
```

**Control contra el original, para que la cifra signifique algo** (mismo medidor, mismo comando):

| | Komikku | ShinKu |
|---|---|---|
| clases propias que el perfil pide | 266 | 266 |
| de ellas, **existen** | **158 (59 %)** | **16 (6 %)** |
| peso muerto | 108 (41 %) | **250 (94 %)** |

Komikku también tiene un 41 % de peso muerto, pero eso es normal: son clases que se borraron o
refactorizaron entre generaciones. **El 94 % de ShinKu no es normal: es un renombrado de paquetes que
dejó el perfil huérfano.** Y se puede demostrar que las clases siguen vivas, solo con otro nombre:

```
de las 250 clases «muertas», 156 existen en el árbol con otro nombre completo (mismo nombre simple).
```

**Y lo que de verdad importa:** ninguna clase nueva de ShinKu está perfilada.

```
$ grep -c "BrowseSelectionState\|BulkAddFavoritesHelper\|LibraryDuplicateScanner" shinku/app/src/main/baseline-prof.txt
0
```

**Por qué esto es una sugerencia y no una queja.** El perfil heredado no es un problema de estilo: ocupa
espacio en el APK, ART descarta lo que no encuentra, y todo el trabajo de arranque rápido que Komikku pagó
en su día **no está llegando a los usuarios de ShinKu**.

**El arreglo (dos partes, ninguna toca lógica de app):**

1. **Regenerar el perfil.** Ya tienen el generador y hasta el módulo:
   `macrobenchmark/src/main/java/com/shinku/reader/macrobenchmark/BaselineProfileGenerator.kt`.
   Falta el paso que lo conecta con la app:
   ```
   $ grep -c -i "baselineprofile" gradle/libs.versions.toml   ->  0
   ```
   Es decir: tienen el generador, pero no el plugin `androidx.baselineprofile` que copia el resultado a
   `app/src/main/baseline-prof.txt`. Añadirlo, ejecutar el generador en un dispositivo, y el perfil pasa a
   describir las clases reales de ShinKu (incluidas las suyas: Explorar con multi-selección, salud de
   fuentes, traducción).
2. **Mientras tanto**, un reemplazo textual de `eu/kanade/tachiyomi/` → `com/shinku/reader/` en el
   `.txt` recuperaría buena parte del 59 % que Komikku sí tiene, **siempre que** se verifique después con
   `verificar_perfil.py` (no a ciegas: hay 27 ficheros cuyo paquete declarado no coincide con su carpeta).

> **Cuidado con no romperlo:** `eu.kanade.tachiyomi.source.*` (la API de extensiones) **debe seguir
> llamándose así** — las extensiones de terceros compilan contra ese nombre y el `AndroidManifest` filtra
> `eu.kanade.tachiyomi.extension.ACTION_MAIN`. No es deuda: es contrato. Que el perfil apunte a
> `eu.kanade.tachiyomi.source.online.HttpSource` es **correcto**.

---

## 3 · Sugerencia 2 · el CI nunca ha ejecutado un test

**Qué se declara.** 326 `@Test` en pruebas JVM ejecutables (`:app`: 142, `:domain`: 184) más 81 en
`androidTest`. Verde medido aquí hoy: **326 ejecutados, 0 fallos** (sección 5).

**Qué se ejecuta de verdad.** Nada, porque no hay ningún run:

```
$ python3 repo_shinku.py
  actions.enabled      True
  workflows registrados: 5  (todos «active»)
$ python3 ci_shinku.py
  NINGÚN run sobre main en los últimos 15
```

Los dos workflows que hay no cubren `main`:

| Workflow | Dispara en | Qué hace |
|---|---|---|
| `CI` (`build_check.yml`) | **solo `pull_request`** | `./gradlew spotlessCheck assembleDevDebug` — **sin tests** |
| `Release Builder` (`build_push.yml`) | **solo rama `release`** | incluye `./gradlew testReleaseUnitTest testDevReleaseUnitTest` |

Es decir: el único sitio donde corren los tests es una rama que no es `main`, en un push que **nunca ha
ocurrido** (0 runs). **Un repo con 326 tests ejecutables y cero ejecuciones automáticas no está protegido:
está esperando.** Cualquier PR puede romper `:domain` (184 tests, el módulo con más pruebas) y el CI dará
verde, porque el CI de PR solo compila.

**El arreglo (una línea, sin tocar código de la app):**

```yaml
# .github/workflows/build_check.yml
- name: Unit tests
  run: ./gradlew testDevDebugUnitTest :domain:test
```

Se puede comprobar de antemano en local: es exactamente lo que estoy ejecutando aquí, y es lo que ya
sabemos que tarda ~29 min la primera vez y minutos con caché.

**Nota de honestidad sobre mi medición:** en este entorno el primer intento de `:app:testDevDebugUnitTest`
falló **por el SDK, no por ShinKu** (`Failed to find target with hash string 'android-37'`; el paquete se
instala como `platforms/android-37.0`). Se resuelve con
`ln -s platforms/android-37.0 platforms/android-37`. Eso le pasará a cualquiera que compile contra
Android 17, no solo aquí. Relanzado tras el enlace: **el resultado está en la sección 5**.

---

## 4 · Sugerencia 3 · `spotlessCheck` no pasa en `main`

```
$ ./gradlew spotlessCheck
BUILD FAILED in 12m 55s
  Violations also present in 15 other files.
  Run './gradlew spotlessApply' to fix all violations.
  SPOTLESS_EXIT=1
```

**16 ficheros** con violaciones, y con al menos una de regla (no solo de sangrado):

```
src/main/java/com/shinku/reader/presentation/updates/UpdatesUiItem.kt
    "A condition with mixed usage of '&&' and '||' is hard to read. Use parenthesis to clarify the (sub)condition."
    shortCode: standard:mixed-condition-operators
```

Y tres de los cinco informes de lint que Gradle llegó a escribir son de ficheros de la **UI principal**:
`UpdatesUiItem.kt`, `HttpPageLoader.kt` (el cargador de páginas del lector), `ExtensionsScreenModel.kt`,
`SourceHealthScreenModel.kt` y `MockupControlsTest.kt`.

**Por qué importa más de lo que parece:** el workflow `CI` de los PR ejecuta `spotlessCheck` como
primer paso. Con `main` en rojo, **cualquier PR falla en el paso 1** y el que lo manda no sabe si el
problema es suyo o de la base. Es el mismo fallo que tenía Kisara y que se cerró hace un turno.

**El arreglo:** `./gradlew spotlessApply`, revisar el diff (que sea solo formato) y commit. Sin riesgo,
porque `spotless` no toca lógica — pero **hay que revisar el diff**, no aplicarlo a ciegas: si en los 16
hay un cambio de paréntesis (`mixed-condition-operators`), ese sí cambia cómo se lee una condición.

> **Lo que descarté midiendo, y por qué.** Intenté medir el desorden de `import` como causa raíz, y salió
> **594/788 en Komikku (75 %)**. Cuando el original también sale mal, el medidor no distingue defecto de
> herencia: esa cifra está retirada y no la uso. Lo único firme es el veredicto de Gradle: 16 ficheros.

---

## 5 · Los tests, ejecutados aquí (resultado final)

```
$ ./gradlew :app:testDevDebugUnitTest      ->  BUILD SUCCESSFUL in 39m 53s   (exit 0)
$ ./gradlew :domain:test                    ->  BUILD SUCCESSFUL in 25s      (exit 0)
```

| | `:app` | `:domain` | **total** |
|---|---|---|---|
| ficheros de resultado | 37 | 22 | **59** |
| **tests ejecutados** | **142** | **184** | **326** |
| fallos | 0 | 0 | **0** |
| errores | 0 | 0 | **0** |
| omitidos | 1 | 0 | **1** |

**326 tests ejecutados, 0 fallos.** Y es la **segunda medición independiente** del mismo dato: el informe
del 2026-12-03 anterior ya daba 142 en `:app`. Hoy se reproduce exactamente: 142.

**El dato que faltaba y que nadie había publicado: `:domain` tiene 184 tests, más que `:app`.** Los más
grandes son `ChapterRecognitionTest` (34) y `GeminiApiTest` (20). Es decir, **la mitad del valor de prueba
de ShinKu vive en un módulo que el CI no toca nunca**, porque el único workflow que ejecuta tests corre en
la rama `release` y con el filtro `testReleaseUnitTest testDevReleaseUnitTest` — que sí lo incluiría, pero
esa rama no se ha construido nunca: **0 runs**.

### Lo que sigue sin poder medirse aquí (y por qué)

| Cosa | Estado |
|---|---|
| Tiempos de arranque reales, antes y después del perfil | **no medible aquí**: sin KVM, 2 vCPU, sin dispositivo. Lo que se entrega es el generador que ya tienen y la orden de ejecutarlo en un móvil. **No invento cifras de arranque.** |
| Renombrado incompleto: 27 ficheros con carpeta ≠ paquete | medido; **hay que decidir** (abajo) |

### El renombrado a medias (dato, no veredicto)

```
$ python3 verificar_perfil.py shinku
  ficheros .kt cuya carpeta NO coincide con su package: 27
    source-local/src/commonMain/kotlin/com/shinku/reader/source/local/LocalSource.kt
      package eu.kanade.tachiyomi.source.local   <-- carpeta dice ...com.shinku.reader.source.local
```

Kotlin compila igual (la carpeta es convención, no obligación), pero:
- los 27 hacen que la carpeta **mienta** sobre dónde vive la clase;
- son justo los que dejan muerto el perfil;
- el original Komikku tiene 2 casos así, y los dos son `package androidx.*` **a propósito** (extensiones
  de clases de Android). Los 25 de ShinKu no son a propósito: `com/shinku/reader/source/online/all/NHentai.kt`
  declara `package eu.kanade.tachiyomi.source.online.all`.

**Sugerencia:** no hace falta mover ficheros para arreglar el perfil, pero sí conviene **elegir una de las
dos** y dejarlo escrito: o se mueven las 25 clases a `com.shinku.reader.*` (y se actualizan las
referencias), o se acepta que `source-api`/`source-local` se quedan en `eu.kanade.tachiyomi.*` por
compatibilidad con extensiones y **se corrige la carpeta** para que no mienta. Lo que no debería quedar es
el estado actual: mitad y mitad, sin regla.

---

## 6 · Lo que NO es un problema (y así consta)

Para que nadie pierda tiempo persiguiendo fantasmas:

| Hipótesis | Veredicto | Prueba |
|---|---|---|
| El generador apunta a un `packageName` equivocado | **falso** | `macrobenchmark/build.gradle.kts` tiene `targetProjectPath = ":app"`; `com.shinku.reader.benchmark` es el `applicationId` real del sabor benchmark (`app/build.gradle.kts:106`) |
| Las extensiones se rompieron con el renombrado | **falso** | `HttpSource`, `CatalogueSource`, `SourceFactory` siguen en `eu.kanade.tachiyomi.source*`; el `-keep` de ProGuard cubre los tres prefijos |
| `eu.kanade` en `proguard-rules.pro` es deuda | **falso** | preserva la API de extensiones a propósito (`-keep class eu.kanade.tachiyomi.** { *; }`) |
| `SourceHealthProber` mide latencia con reloj de pared | **falso** | usa `measureTimeMillis`, que va sobre `nanoTime` |
| `GlobalScope` añadidos por el fork | **falso** | los 4 están en los mismos 2 ficheros que en Komikku |
| `baseline-prof.txt` no se usa | **falso** | AGP 8.13.2 lo consume desde `src/main/` sin configuración extra |

---

## 7 · Reproducir todo esto

```bash
git clone --depth 1 https://github.com/komikku-app/komikku.git komikku
git clone --depth 1 https://github.com/Alex17273747576777/ShinKu.git shinku

python3 comparar.py komikku shinku            # tabla de la sección 1
python3 localizar_riesgo.py shinku             # cada marca con fichero:línea
python3 verificar_perfil.py komikku            # control: 59 % vivo
python3 verificar_perfil.py shinku             # el hallazgo: 6 % vivo

python3 comparar.py --autoprueba               # 3 comprobaciones
python3 verificar_perfil.py --autoprueba       # 3 comprobaciones

cd shinku
./gradlew spotlessCheck                        # sección 4
./gradlew :app:testDevDebugUnitTest            # requiere ln -s platforms/android-37.0 android-37
```

**Nota sobre `verificar_perfil.py`, porque su primera versión mentía.** Dio «100 % de peso muerto»
también en Komikku, que es imposible. Fallo del medidor, en dos capas: (a) comparaba rutas con `/` contra
paquetes con `.`; (b) leía solo las líneas que empiezan por `L`, y las reglas reales empiezan por `HSPL` —
estaba midiendo un tercio del fichero. Las dos las cazó la autoprueba, no mi vista. **Un medidor que
encuentra el desastre que busca es el que hay que probar primero.**

---

## 8 · Resumen para quien tenga prisa

| # | Sugerencia | Coste | Riesgo | Se mide con |
|---|---|---|---|---|
| 1 | Regenerar el `baseline-prof.txt` (o renombrar el heredado) | medio | bajo | `verificar_perfil.py` → % vivo |
| 2 | Añadir tests al CI de PR (`testDevDebugUnitTest :domain:test`) | 1 línea | nulo | un PR de prueba fallando a propósito |
| 3 | `spotlessApply` y revisar el diff de 16 ficheros | 15 min | bajo | `spotlessCheck` en verde |
| 4 | Decidir el paquete de las 25 clases (mover o corregir carpeta) | alto | medio | `verificar_perfil.py` |

**Ninguna de las cuatro toca lógica de la app.** Y ninguna se ha aplicado: ShinKu queda exactamente como
estaba, en `67434a0`.

**Lo que ya está sano, y conviene decirlo para no equilibrar de más:** los 326 tests pasan sin tocar una
línea; `runBlocking` baja respecto al original; no han añadido ni un `GlobalScope`; `FIXME` en cero; y
`TODO(` baja de 6 a 2. La base es buena. Lo que falta es que el CI lo vigile y que el perfil de arranque
vuelva a hablar el idioma de este fork.

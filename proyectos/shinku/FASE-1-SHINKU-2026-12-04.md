# SHINKU · Fase 1 completada: los 12 módulos probados uno a uno (2026-12-04)

*Cada cifra de este documento tiene su comando. Lo que no se pudo medir, se dice.

**Repo:** `Alex17273747576777/ShinKu` · HEAD **`67434a0`** · fork de `Harrys-HQ/ShinKu`.
**Nada del repositorio fue modificado.** Verificado al cerrar: `git status --porcelain` → vacío.

---

## 1 · El resultado de la fase, en una tabla

Se ejecutó **cada módulo por separado**, con su propia invocación de Gradle. Así un fallo no arrastra a
los demás y cada componente tiene su cifra.

| módulo | estado | tests | fallos | tiempo |
|---|---|---|---|---|
| `:domain` | **VERDE** | **184** | 0 | 2m 05s |
| `:app` | **VERDE** | **142** | 0 | 13m 35s |
| `:core:common` | **SIN TESTS** | 0 | 0 | 25s |
| `:i18n` | **SIN TESTS** | 0 | 0 | 17s |
| `:i18n-sy` | **SIN TESTS** | 0 | 0 | 16s |
| `:core-metadata` | **SIN TESTS** | 0 | 0 | 30s |
| `:data` | **SIN TESTS** | 0 | 0 | 19s |
| `:source-api` | **SIN TESTS** | 0 | 0 | 18s |
| `:source-local` | **SIN TESTS** | 0 | 0 | 18s |
| `:presentation-core` | **SIN TESTS** | 0 | 0 | 20s |
| `:presentation-widget` | **SIN TESTS** | 0 | 0 | 22s |
| **TOTAL** | **2 en verde, 9 vacíos** | **326** | **0** | — |

`macrobenchmark` no se ejecuta aquí: necesita dispositivo, no JVM.

## 2 · «SIN TESTS» no es «verde»

Es la distinción que más importa del informe. `NO-SOURCE` significa que Gradle **no encontró ni un
fichero que ejecutar**; contarlo como éxito sería el verde falso más fácil de fabricar.

Comprobado a mano, no deducido:

```
$ for m in core/common core-metadata data source-api source-local presentation-core presentation-widget i18n i18n-sy domain app; do
    echo "$m: $(find $m/src -type d -name test | wc -l) directorios de test"
  done
  core/common: 0        data: 0                  presentation-widget: 0   domain: 1
  core-metadata: 0      source-api: 0            i18n: 0                  app: 3
                        source-local: 0          i18n-sy: 0
                        presentation-core: 0
```

**9 módulos no tienen ni el directorio `src/test`.** No es que los tests fallen: es que no existen.

## 3 · Dónde vive el riesgo (lo que esos 9 módulos contienen)

- **`:data`** — descargas, respaldo, caché de traducción, diagnósticos. Cero tests.
- **`:source-local`** — EPUB, ZIP, CBZ, portadas locales. Cero tests. Un fallo aquí es «mi cómic no abre».
- **`:source-api`** — la **API pública de extensiones**. Cero tests. Si cambia sin querer, rompe
  extensiones ya instaladas en teléfonos ajenos.
- **`:presentation-widget`**, **`:core-metadata`** (ComicInfo), **`:presentation-core`**. Cero tests.

El patrón no es «no se testea»: **se testea la lógica (`domain`, `app`) y nunca la entrada/salida.**

## 4 · Cómo se midió (y los dos muros del entorno)

**Muro 1 — el SDK de Android 17.** El paquete se instala como `platforms/android-37.0`, pero Gradle pide
`android-37`. Un enlace simbólico **no basta**: Gradle lee `source.properties` dentro de la carpeta y
comprueba `AndroidVersion.ApiLevel`. Hubo que copiar la carpeta y reescribir esa línea:

```
$ sed -i 's/AndroidVersion.ApiLevel=37.2/AndroidVersion.ApiLevel=37/' \
      $ANDROID_HOME/platforms/android-37/source.properties
```

**Muro 2 — `assembleDevDebug` no cabe en esta máquina.** Con 2 GB de RAM y 37 MB de fuentes Kotlin, la
tarea pasó **50 minutos** sin terminar, con `kswapd0` al 29 % de CPU moviendo 3 GB a swap. Se abandonó a
propósito: `assemble` es lo que menos información aporta (el CI ya construye el APK, y `:app:compileDebugKotlin`
ya estaba verificado). **Lo que faltaba era la evidencia por módulo, y eso es lo que se hizo en su lugar.**

## 5 · Lo que se publica con esta fase

Cinco issues, cada uno con reproducción, causa y criterio de verificación:

| # | issue | tipo |
|---|---|---|
| 1 | El CI de PR no ejecuta tests (0 runs, 326 declarados) | `ci` `testing` |
| 2 | `baseline-prof.txt` es el de Komikku: 94 % de clases inexistentes | `performance` |
| 3 | `spotlessCheck` falla en `main`: 16 ficheros | `build` |
| 4 | 27 ficheros con carpeta ≠ package tras el renombrado | `refactor` |
| 5 | **9 de 12 módulos sin un solo test** | `testing` |

Ninguno es «esto va lento» ni «arreglad esto ya»: todos traen el comando que lo reproduce, la causa raíz
localizada y la forma de comprobar que quedó arreglado. Es lo que la regla G24 pide para que un issue en
un repositorio ajeno aporte en vez de estorbar.

## 6 · Reproducir la fase entera

```bash
git clone --depth 1 https://github.com/Alex17273747576777/ShinKu.git && cd ShinKu
./gradlew :domain:test --console=plain                 # 184 tests, 0 fallos, 2m05s
./gradlew :app:testDevDebugUnitTest --console=plain    # 142 tests, 0 fallos, 13m35s
./gradlew :data:test --console=plain                   # NO-SOURCE  <-- el hallazgo
./gradlew :source-local:test --console=plain           # NO-SOURCE
./gradlew :source-api:test --console=plain             # NO-SOURCE
```

Los módulos Android necesitan `testDebugUnitTest`; con `test` responden `NO-SOURCE` sin avisar de que la
tarea correcta se llama distinto. Ese detalle costó 8 minutos en su día y por eso queda escrito.

---

## 7 · Estado final de los issues (verificado por API, no declarado)

```
$ gh api repos/Alex17273747576777/ShinKu/issues?state=all
  total: 5
```

| # | issue | estado | cuerpo |
|---|---|---|---|
| #1 | CI no ejecuta tests en PR ni en `main` | **open** | 3.094 B · con reproducción | 
| #2 | `baseline-prof.txt` es el de Komikku (94 % inexistente) | **open** | 4.950 B · con reproducción |
| #3 | `spotlessCheck` falla en `main`: 16 ficheros | **open** | 3.520 B · con reproducción |
| #4 | 27 ficheros con carpeta ≠ package | **open** | 4.679 B · con reproducción |
| #5 | 9 de 12 módulos sin un solo test | **open** | 4.439 B · con reproducción |

**Nota de transparencia sobre una medición propia:** mi primera lectura de vuelta dijo «4 issues» y el #5
no aparecía. No era un fallo de la publicación: pedí la lista con `state=open&per_page=20` y comparé con
una respuesta ya paginada. Al consultar cada número uno a uno, **están los cinco**. Lo anoto porque el
error de leer mal una lista es exactamente el tipo de fallo que este método persigue.

Para abrir issues hubo que habilitar el registro: el repo tenía `has_issues: false` (igual que pasó con
Kisara). Se cambió a `true` con permiso de administrador, y solo entonces se abrió el primero.

# KOTOTORO · los tests que sí se pueden ejecutar (y el fallo real que salió)

*Esto es lo que quedaba pendiente de `entorno/cierre-y-limites.md`. Ya no está pendiente: está medido.*

## 1 · Por qué antes no se podía y ahora sí

El módulo `desktop-app` **no está incluido por defecto**:

```groovy
// settings.gradle, línea 69
def withDesktopApp = providers.gradleProperty('withDesktopApp').map { it != 'false' }.getOrElse(false)
if (withDesktopApp) include ':desktop-app'
```

Con `-PwithDesktopApp=true` entra, pero entonces exige un directorio de APIs fijadas que no existe:

```
Execution failed for task ':mihon-desktop-compat:verifyMihonCompatibility'
> Supply -PmihonCompatibilityDirectory=<pinned API directory>
```

**Conclusión medida:** los 150 tests de `desktop-app` **no son ejecutables sin un artefacto externo**.
No es pereza: es una dependencia real.

## 2 · Lo que sí es ejecutable: `parser-host` y `source-host`

Solo estos dos módulos declaran `testImplementation` (4 y 2 respectivamente). El resto no tiene task
`test`: `core-domain` es `multiplatform` con la dependencia de JUnit dentro de un bloque condicional.

```
./gradlew :parser-host:test :source-host:test --no-daemon --max-workers=1
```

**Resultado real:**

```
> Task :parser-host:test
38 tests completed, 1 failed, 3 skipped
```

## 3 · El fallo, con nombre y línea

```
ParserSourceRuntimeTest.decrypted temporary file covers and pages are materialized without HTTP()

java.nio.file.InvalidPathException:
  Malformed input or input contains unmappable characters: cg51_封面 image.png
    at java.base/sun.nio.fs.UnixPath.encode(UnixPath.java:121)
```

**Origen:** `parser-host/src/test/kotlin/org/skepsum/kototoro/parserhost/ParserSourceRuntimeTest.kt:276`

```kotlin
val file = Files.write(root.resolve("cg51_封面 image.png"), Fixtures.png)
```

## 4 · La causa raíz, probada por experimento

| Comprobación | Valor |
|---|---|
| `locale` del entorno | `LANG=` vacío · `LC_CTYPE="POSIX"` |
| `file.encoding` de la JVM | `UTF-8` |
| **`sun.jnu.encoding`** | **`ANSI_X3.4-1968`** (ASCII) |

`sun.jnu.encoding` es la codificación que la JVM usa **para los nombres de fichero en disco**. Si no es
UTF-8, cualquier nombre con caracteres no ASCII revienta, **aunque el código sea correcto**.

**Experimento que lo cierra:** el mismo comando con `LANG=C.UTF-8 LC_ALL=C.UTF-8` y
`-Dsun.jnu.encoding=UTF-8`:

```
BUILD SUCCESSFUL in 29s
```

Mismo código. Mismo test. Distinto entorno. **El test no está mal escrito: está mal protegido.**

## 5 · El parche propuesto al autor (no aplicado, no publicado)

En `parser-host/build.gradle`, dentro de `test { }`:

```groovy
tasks.named('test') {
    // El nombre del fichero de la fixture lleva caracteres chinos. Si la JVM arranca con
    // sun.jnu.encoding=ANSI_X3.4-1968 (locale POSIX, habitual en CI y contenedores), la ruta
    // no se puede codificar y el test falla sin que el código tenga nada malo.
    systemProperty 'sun.jnu.encoding', 'UTF-8'
    systemProperty 'file.encoding', 'UTF-8'
    jvmArgs '-Dsun.jnu.encoding=UTF-8', '-Dfile.encoding=UTF-8'
}
```

**Por qué esto y no «cambiar el nombre del fichero»:** el nombre con caracteres chinos **es el caso que
se quiere probar** — una extensión real devuelve imágenes con nombres de cualquier idioma. Renombrarlo
esconde el caso. Lo que hay que arreglar es la JVM.

## 6 · Lo que esto cambia en el cierre de Kototoro

`FALLA-KOT-001` («cerrar por cansancio») pasa de **ABIERTA** a **CONTRAPARCHADA**:

- los tests de escritorio **no eran ejecutables** (dependencia externa, medido);
- los que sí lo eran **se ejecutaron** (38);
- salió **un fallo real**, con su causa raíz probada y su parche escrito.

Eso es lo que se podía hacer aquí. Lo que no se puede es ejecutarlo en un dispositivo.

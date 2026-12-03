# Los tests de Kisara no caben en una sola tarea

## Problema

`:app:testDebugUnitTest` devuelve `BUILD SUCCESSFUL` y **no ejecuta los tests de `:domain`**.

```
$ ./gradlew :app:testDebugUnitTest      -> 10 tests
$ ./gradlew :domain:testDebugUnitTest   -> 61 tests
```

Son 71 en total. Quien ejecute la primera y vea verde se deja **el 86 % de las pruebas** fuera, sin
ningún aviso: Gradle no dice «te faltan módulos», dice «éxito».

## Reproducción

```bash
git clone --depth 1 https://github.com/Alex17273747576777/Kisara.git
cd Kisara

# los ficheros que existen
find . -path '*/src/test/*' -name '*.kt' -not -path './.git/*' | wc -l     # 9

# los que corre cada tarea
./gradlew :app:testDebugUnitTest && \
  grep -c '<testcase' app/build/test-results/testDebugUnitTest/*.xml    # 10
./gradlew :domain:testDebugUnitTest && \
  grep -c '<testcase' domain/build/test-results/testDebugUnitTest/*.xml # 61
```

## Dónde están los 61

| Fichero | Tests |
|---|---|
| `domain/src/test/java/tachiyomi/domain/chapter/service/ChapterRecognitionTest.kt` | 34 |
| `domain/src/test/java/tachiyomi/domain/manga/interactor/FetchIntervalTest.kt` | 10 |
| `domain/src/test/java/tachiyomi/domain/chapter/service/MissingChaptersTest.kt` | 6 |
| `domain/src/test/java/tachiyomi/domain/library/model/LibraryFlagsTest.kt` | 5 |
| `domain/src/test/java/tachiyomi/domain/release/interactor/GetApplicationReleaseTest.kt` | 4 |
| `domain/src/test/java/tachiyomi/domain/scoring/GranularScoreCalculatorTest.kt` | 2 |

## Propuesta

Cambiar el paso de tests del workflow para que use la tarea agregada, que recorre todos los módulos:

```yaml
- name: Unit tests
  run: ./gradlew test --no-configuration-cache
```

## Verificado en este entorno

| Tarea | Resultado |
|---|---|
| `:app:testDebugUnitTest` | BUILD SUCCESSFUL in 24m 32s · **10 tests, 0 fallos, 1 omitido** |
| `:domain:testDebugUnitTest` | BUILD SUCCESSFUL in 38s · **61 tests, 0 fallos** |

JDK 21 · Gradle 9.3.1 · `compileSdk 36` · local con `LANG=C.UTF-8` y `-Dsun.jnu.encoding=UTF-8`
(sin eso, los nombres de fichero no ASCII de las fixtures rompen la JVM, como en Kototoro).

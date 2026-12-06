# Las comprobaciones que no se habían podido hacer · 12 pendientes, 11 cerrados

*Este documento sustituye a la frase «no puedo verificarlo»: ahora cada cosa está medida, ejecutada o
acotada con precisión, incluido lo que sigue siendo imposible y por qué.*

---

## P1 · ¿Compila el parche v3? → **SÍ**

```
kotlinc Modelo.kt Parche.kt -d salida
  → exit 0 · 0 errores · 0 avisos · 4,9 s
  → UpdateState.class · Extension$Installed.class · Extension$Available.class · ParcheKt.class
```

Se compiló contra una **reproducción fiel del modelo** (los 19 parámetros de `Installed`, los 15 de
`Available`, los tipos exactos tomados del árbol). No es el proyecto entero: ver «lo que sigue sin
confirmarse».

## P2 · ¿Pasan los tests? → **SÍ, 6/6 ejecutados**

```
java -jar prueba.jar
  pasados: 6 · fallados: 0 · exit 0
```

Casos: desconocido en lugar de suposición, subida de `versionCode`, subida de `libVersion` declarada,
sin cambios, y los dos del contrato antiguo de `isUpdateFor`. **Ejecutados en la JVM, no traducidos a
Python.** Los 11 casos del banco (`banco_logica_v2.py`) siguen sirviendo como modelo independiente y
coinciden: 11/11.

## P3 · ¿El test entregado está bien escrito? → **SÍ, compila contra JUnit 5**

Compilado el fichero **tal como se entrega**, con sus `import org.junit.jupiter.api`, contra stubs
mínimos de la API. Resultado: 0 errores. Control negativo con un parámetro mal escrito
(`libVersionDeclared` por `libVersionIsDeclared`) → `error: no parameter with name … found`.

## P4 · ¿Qué proporción real de extensiones cae en «desconocido»? → **NO SE PUEDE MEDIR, y se dice**

| índice | entradas | con `versionName` | con `libVersion` |
| :--- | ---: | ---: | ---: |
| `keiyoushi/extensions` | 2 | 0 | 0 |
| `aniyomiorg/aniyomi-extensions` | 3 | 0 | 0 |

Ambos publican sólo avisos de servicio. **La medición es imposible con datos públicos**, así que no se
estima y no se presenta una cifra inventada. Se preguntó al mantenedor qué índice usa AniZen
(comentario `7464519804` en #125).

## P5 · ¿La derivación es tan frágil como afirmé? → **SÍ, pero me equivoqué en un ejemplo y exageré el alcance**

Ejecutado, `substringBeforeLast('.')` real:

| `versionName` | derivada | realidad |
| :--- | :--- | :--- |
| `14.000123` | `14.0` | el prefijo de compilación |
| `1.6` | `1.0` | **mal incluso como número** |
| `1.4.3` | `1.4` | se come el último componente |
| `1.4.0.5` | `null` | no derivable, y el campo no admite nulo |

**Error corregido:** en #125 escribí que `"14.001234"` daba `14.001234`. Falso: da `14.0`.
**Alcance corregido:** el loader valida antes de guardar (`:309`, ventana `[12, 18)`), así que sólo
llega a la comparación lo derivado dentro de esa ventana:

| caso | valor | ¿carga? | consecuencia |
| :--- | ---: | :--- | :--- |
| `14.000123` con metadato | 1.5 | **no** | descartada antes de comparar |
| `14.000123` sin metadato | 14.0 | sí | **compara derivada 14.0 contra el índice** |
| `1.6` sin metadato | 1.0 | **no** | descartada (y mal derivada) |

El defecto es **más estrecho y más afilado** de lo que dije: no es un riesgo general, es la familia
`aniyomi-extensions`. Publicado en `7464519804`.

## P6 · ¿Existe `TUN-ABOX` / `TUN-AB0X`? → **NO**

Búsqueda: `TUN-ABOX` devuelve 1 resultado, `dfrobison/iTunesInABox`, que coincide por subcadena
(«iTunesInABox»); no es nada nuestro. `TUN-AB0X`: 0 resultados. **Queda cerrado como nombre
inexistente**; no volver a buscarlo.

## P7 · ¿Siguen abiertas las issues de los originales? → **SÍ**

| repo | # | estado | comentarios |
| :--- | :-- | :--- | ---: |
| Kototoro-app/Kototoro | 853 | open | 2 (míos) |
| Harrys-HQ/ShinKu | 70 | open | 2 (míos) |
| salmanbappi/AniZen | 121 · 124 · 125 | open | 0 · 0 · 1 (mío) |
| ifritraen/kisara | 3 | open | 0 |
| mihonapp/mihon | 4410 | **closed** (*completed*) | 2 (míos) |

## P8 · ¿Hay respuestas de terceros? → **CERO** en los siete hilos

Verificado comparando el autor de cada comentario con el usuario propio. Nada que responder, nada que
corregir por respuesta ajena.

## P9 · Codeberg: ¿token o entorno? → **ENTORNO (bloqueo externo)**

Token real → 503; token **inventado** → 503 idéntico; sin token → 401. La lectura pública funciona
(200). No es la credencial. Detalle en `ENTORNO-REPARADO-2026-12-06.md §4`.

## P10 · ¿Linaje completo hasta el primer commit? → **SÍ, los tres**

| proyecto | commits | primer commit | clon |
| :--- | ---: | :--- | :--- |
| AniZen | 3.944 | `01e256422` 2026-01-23 salmanbappi | completo |
| kisara | 10.696 | (historia íntegra) | completo |
| Kototoro | 8.458 | `9eda96c0d` 2020-01-30 **Koitharu** | completo |

Los tres `is-shallow-repository = false`. El linaje de Kototoro confirma la fecha y el autor del
primer commit que figuraban en el registro: **no era una afirmación sin respaldo**.

## P11 · ¿Faltan de verdad tests de migración? → **SÍ, y con un matiz que cambia la conclusión**

| proyecto | ficheros en `src/main` | tests | tests de migración | ratio |
| :--- | ---: | ---: | ---: | :--- |
| AniZen | 1.241 | 21 | **0** | 1 test / 59 ficheros |
| kisara | 2.704 | 9 | **0** | 1 test / 300 ficheros |
| Kototoro | 2.546 | 1.144 | **11** | 1 test / 2 ficheros |

Los 11 de Kototoro están donde deben (`app/src/androidTest/`) y usan `MigrationTestHelper` de Room:
crean la base en la versión anterior, insertan datos y migran de verdad. Es exactamente el patrón que
AniZen y kisara no tienen, con 129–148 y 1–145 migraciones respectivamente sin una sola prueba.

---

## P12 · ¿Pasan `spotlessCheck` y `detekt`? → **PARCIAL: dos de tres, con el mismo ktlint que usa el CI**

`spotless` está configurado como `ktlint 1.5.0`. Descargado **ese** binario y ejecutado con el
`.editorconfig` del repositorio:

| fichero | resultado |
| :--- | :--- |
| parche v3 con su nombre definitivo (`UpdateState.kt`) | **0 hallazgos** |
| test entregado (`ExtensionUpdateStateTest.kt`) | **0 hallazgos** |
| `Extension.kt` y `ExtensionManager.kt` actuales (control) | **0 hallazgos** |

**Un hallazgo real durante la comprobación:** con el nombre `PARCHE-v3.kt`, ktlint devuelve
`standard:filename` («should be named after that class `UpdateState.kt`»). Corregido: el fichero debe
llamarse **`UpdateState.kt`**. Como es `private`, no obliga a trocear nada.

**Control negativo:** un fichero con sangría de 8, espacios de más y espacio final produce 6 hallazgos
(`curly-spacing`, `indent`, `no-multi-spaces`, `no-trailing-spaces`…). ktlint detecta lo que debe, así
que su «0 hallazgos» sobre el parche significa algo.

**Lo que sigue sin confirmarse:** `detekt` (necesita el motor de Gradle y sus dependencias) y la
compilación del **proyecto entero** con Android. Gradle no cabe en 1,9 GB de RAM: no es falta de
método, es falta de memoria.

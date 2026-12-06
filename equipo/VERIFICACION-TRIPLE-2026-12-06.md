# Verificación triple · el parche del aviso fantasma de AniZen

*2026-12-06. Tres verificaciones, tres ángulos distintos, las tres documentadas con lo que se buscó,
lo que se encontró y lo que se corrigió. La regla que me he impuesto: **si una verificación no
encuentra nada, es que no se hizo bien.***

---

## Resumen del resultado

| verificación | ángulo | qué encontró | resultado |
| :--- | :--- | :--- | :--- |
| **1 · lógica** | ¿la decisión es correcta? banco ejecutable en Python contra 11 casos | **el puerto de Nox que yo mismo propuse pierde actualizaciones legítimas (3 errores de 11)** | propuesta nueva: 11/11, 0 errores graves |
| **2 · integración** | ¿encaja en el árbol? parámetros, nombres, estados, dobles evaluaciones | **2 fallos reales en mi propio test**: dos casos contradictorios y `signatureHash` ausente | corregidos y re-verificados |
| **3 · sostenibilidad** | ¿le conviene al mantenedor? reglas del repo, coste de fusión con upstream, formato | **el diseño estaba mal situado**: `Extension.kt` no tiene esa lógica en anikku; el parche generaba divergencia en el peor sitio | parche v3 **reubicado** |

**Lo que no se ha podido verificar y no se va a afirmar:** que compile, que pase `spotlessCheck`, que
pase `detekt`, ni que los tests pasen. Este entorno no puede compilar —una compilación de Gradle
agotó la memoria del sandbox y lo tumbó—. Todo lo demás está medido.

---

## Verificación 1 · la lógica, con un banco que se ejecuta

**Herramienta:** `banco_logica_v2.py` (ejecutable, 11 casos, salida por consola).
**Por qué así y no leyendo:** la lógica es aritmética pura. Transcribirla a Python y ejecutarla no
prueba el Kotlin, pero sí prueba que, dados esos números, la decisión es la correcta. Y eso es lo que
estaba mal en mi propuesta anterior.

**Primer resultado, y es contra mí:**

```
actual (AniZen)  10/11 · 1 error grave
puerto de Nox     8/11 · 3 errores graves
propuesta nueva  11/11 · 0 errores graves
```

El puerto de Nox —la «mejora que se hizo en un proyecto y no se propagó», que yo mismo propuse
propagar— **convierte falsos positivos en falsos negativos**:

| caso | instalado | disponible | Nox dice | realidad |
| :--- | :--- | :--- | :--- | :--- |
| sube `versionCode` | (14.000.123, lib 14.0) | (14.000.124, lib 1.5) | **no hay update** | sí lo hay |
| sube `libVersion` real | (14.001.000, lib 14.0) | (14.001.000, lib 14.1) | **no hay update** | sí lo hay |

En una app de lectura, perder una actualización es peor que ver un aviso de más: el usuario deja de
recibir la corrección que necesita. **Retiro la propuesta de «copiar la mejora de Nox tal cual»** que
dejé ayer en AniZen #116, kisara #3, ShinKu #70 y Mihon #4410. No la copio: la sustituyo.

**El hallazgo de fondo, que no había visto nadie:** ni AniZen ni Nox pueden representar «no lo sé».
En AniZen, `libVersion` es `Double` y no `Double?`, así que la pregunta «¿y si es desconocida?» no se
puede ni formular; por eso `ExtensionLoader.kt:296-308` **inventa** un valor deduciéndolo del
`versionName`. La comparación no es que esté mal escrita: **está comparando una cifra real con una
inventada**, y ningún orden de los operandos arregla eso.

La propuesta que sí pasa los 11 casos añade el tercer estado: `UNKNOWN` no es `false`.

---

## Verificación 2 · la integración, contra el árbol real

**Herramienta:** `verificar_kt.py` (ejecutable) + `grep` sobre el árbol descargado.
**Por qué así:** el compilador comprobaría tipos, nulabilidad e imports. No puedo usarlo, así que
compruebo mecánicamente lo que un compilador también comprueba: aridad de constructores, nombres
existentes, estados declarados y coherencia entre casos.

**Encontró dos fallos reales en mi material, no en el proyecto:**

1. **Dos tests con la misma entrada y distinto resultado esperado.** Uno afirmaba `UP_TO_DATE` y el
   siguiente `UNKNOWN` para `available(14.000.123, 1.5)` + `installed(14.000.123, 14.0, false)`. Un
   fichero así no se puede fusionar con la cara seria. Retirado el duplicado, con la nota puesta.
2. **`signatureHash` sin pasar.** El `data class Installed` tiene **19 parámetros** y `signatureHash`
   no tiene valor por defecto. Mi test no lo pasaba: no habría compilado. Corregido.

**Y un tercer fallo, de la propia herramienta:** un `regex` que había dejado de casar tras cambiar el
nombre del método devolvía «0 pares comprobados» como si fuera un éxito. Un cero que no se distingue
de un fallo es exactamente la clase de error que este proyecto lleva corrigiendo todo el día.
Arreglado; ahora comprueba 4 pares y 0 contradictorios.

**Resultado tras las correcciones:**

```
Installed: 19 parámetros declarados · Available: 15
estados declarados == estados usados: {UNKNOWN, UPDATE_AVAILABLE, UP_TO_DATE}
pares entrada→estado comprobados: 4 · contradictorios: 0
VEREDICTO: PASA las comprobaciones mecánicas (que no son compilación)
```

---

## Verificación 3 · la sostenibilidad, y aquí se cayó el diseño

**Herramienta:** lectura del `AGENTS.md` del repositorio, del informe de procedencia
`.anizen/provenance-report.md`, y comparación byte a byte con `komikku-app/anikku` (su upstream).

**Ángulo distinto a propósito:** las dos anteriores preguntaban «¿funciona?». Ésta pregunta «¿le
conviene al que lo mantiene?».

**Hallazgo que tumbó la v1:**

| fichero | AniZen | anikku (upstream) | idéntico |
| :--- | ---: | ---: | :---: |
| `Extension.kt` | 4.575 B | 2.924 B | **no, y upstream no tiene esa lógica** |
| `ExtensionLoader.kt` | 23.166 B | 18.389 B | no |
| `ExtensionManager.kt` | 24.678 B | 15.885 B | no |

En anikku, `Extension.kt` **no tiene `isUpdateFor`**: la decisión vive en `ExtensionManager.kt`. Mi
parche v1 añadía una enumeración y una función nuevas precisamente a `Extension.kt`, el fichero que
upstream ya no tiene con esa forma. Resultado: más deuda de fusión, y en el peor sitio.

El propio repositorio lo dice en `AGENTS.md`: *«Anikku rewrote its own master after 2025-04-19, so no
ancestor exists to merge from»* y hay un script `scripts/anz-upstream.sh` para gestionar exactamente
ese problema. Añadir divergencia en `Extension.kt` es trabajar contra la herramienta que el proyecto
usa para sobrevivir a la fusión.

Además, el informe de procedencia está **truncado**: lista 60 de las 619 rutas en conflicto. No puedo
concluir de él que mi parche sea inocuo. Comprobado por otra vía, `ExtensionManager.kt` y
`ExtensionLoader.kt` ya difieren de anikku, así que añadir ahí **no crea conflicto nuevo**; añadir en
`Extension.kt` sí empeora uno existente.

**Corrección aplicada: parche v3, reubicado.** Toda la lógica nueva va a `ExtensionManager.kt`, que
ya es mayoritariamente de AniZen. A `Extension.kt` sólo llegan **dos parámetros con valor por
defecto**, sin lógica.

---

## Lo que queda abierto, con nombre

1. **`spotlessCheck` y `detekt` no pasados.** Sin compilador, el formato y el análisis estático quedan
   para CI. Va escrito en la propuesta, no escondido.
2. **El campo `updateUnverifiable` es una decisión de diseño, no mía.** Dos campos nuevos en un
   `data class` de 19 parámetros es lo que menos me gusta de este parche; la alternativa (una
   enumeración en lugar del `Boolean hasUpdate`) toca más sitios. Va como opción, no como hecho.
3. **No he medido cuántas extensiones de un usuario real caen en el caso `UNKNOWN`.** Sé que existen
   las de Aniyomi (no pueden declarar el metadato); no sé qué proporción representan en una lista
   típica. Sin eso, no puedo decir cuánto mejora la experiencia: sólo que deja de mentir.

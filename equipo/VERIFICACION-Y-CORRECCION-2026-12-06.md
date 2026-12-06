# Verificación triple y corrección pública · 2026-12-06 (cierre del turno)

*Lo que este documento arregla, y lo que se rompió en el camino.*

---

## 1 · Lo que se retiró y dónde

Ayer propuse propagar la normalización de `ProjectNox-org/project-nox-app` (`ExtensionManager.kt:714-722`)
a cuatro proyectos, como «mejora existente que no se ha propagado». **Era una pista, no una solución, y
la presenté como solución.** La verificación 1 la midió y la hundió: 8/11 casos correctos, frente a 10/11
del código actual. Convierte falsos positivos en falsos negativos.

Retirada publicada, con la tabla de casos y la corrección de la propuesta, en:

| hilo | hice | comentario |
| :--- | :--- | :--- |
| `salmanbappi/AniZen#116` | retirada + propuesta nueva con el tercer estado | `7464320953` (3.609 B) |
| `Harrys-HQ/ShinKu#70` | retirada + propuesta nueva | `7464348404` (2.108 B) |
| `mihonapp/mihon#4410` | retirada + precisión sobre el cierre | `7464349747` (2.178 B) |
| `ifritraen/kisara#3` | **nada que retirar** | el cuerpo del issue ya decía «no afirmo que sea un defecto aquí» |

El caso de kisara merece constar: al ir a corregirlo encontré que el texto ya era honesto —decía
explícitamente que no afirmaba que el defecto fuera alcanzable ahí y que cerrarlo también valía—. **No
todo lo que escribí ayer estaba mal; conviene distinguirlo antes de corregir en bloque.** Si hubiera
«corregido» kisara #3 por reflejo, habría metido ruido en un hilo correcto.

En Mihon #4410 añadí además lo que el cierre de `AntsyLich` deja a la vista: el arreglo (`33e2bf67`,
`SUPPORTED_LIB_VERSIONS = listOf(1.6)`) elimina el síntoma porque hace inalcanzables las extensiones
sin `libVersion` en el manifiesto, pero `Extension.kt:41-45` sigue igual y **la invariante que lo hace
correcto vive en otro fichero**. No pedí reapertura: lo dejé como observación de diseño y lo dije.

---

## 2 · Verificación triple del parche

Detalle completo en `espacio-unico/proyectos/anizen/verificacion/VERIFICACION-TRIPLE.md`.

| # | ángulo | encontró | estado |
| :-- | :--- | :--- | :--- |
| 1 | lógica (banco ejecutable, 11 casos) | el puerto de Nox es peor que el original | propuesta 11/11, 0 errores graves |
| 2 | integración (chequeo mecánico contra el árbol) | **2 fallos en mi propio test** + 1 en mi herramienta | corregidos |
| 3 | sostenibilidad (AGENTS.md, procedencia, anikku) | **el diseño estaba en el fichero equivocado** | parche v3 reubicado |

La verificación 2 encontró dos errores reales en mi material: dos tests con la misma entrada y distinta
respuesta esperada, y `signatureHash` sin pasar en un `data class` de 19 parámetros (`:456` es el único
sitio del árbol que construye `Extension.Installed`). La verificación 3, desde otro ángulo, encontró que
en `komikku-app/anikku` `Extension.kt` **no tiene `isUpdateFor`** —la decisión vive en
`ExtensionManager.kt`—, así que mi parche habría añadido divergencia justo en el fichero que upstream ya
no tiene en esa forma. Reubicado: la lógica va a `ExtensionManager.kt` (AniZen 24.678 B vs anikku
15.885 B, ya divergente) y a `Extension.kt` sólo llegan dos parámetros con valor por defecto.

---

## 3 · Issues nuevas (sólo después de las tres verificaciones)

| repo | nº | título | tamaño |
| :--- | :--- | :--- | ---: |
| AniZen | **#124** | `libVersion` cannot be unknown: an inferred value is compared as if it were declared | 4.157 B |
| AniZen | **#125** | `ExtensionLoader` derives `libVersion` from `versionName` with `substringBeforeLast('.')` | 3.951 B |

**Por qué éstas y no otras:** las cinco issues existentes cubren la comparación y su normalización. Estas
dos cubren lo que ninguna cubría: que el tipo no puede representar «desconocido» (#124) y que la
derivación se hace con aritmética de versiones sobre una cadena cuyo formato cambia según quién la
construya (#125). Se abrieron sólo en AniZen, que es el original activo donde el defecto es alcanzable;
en Mihon lo es la decisión de diseño, y eso va como comentario en el hilo cerrado, no como issue nueva.

Cada una lleva, como se pidió: evidencia medida, explicación, propuesta grande y propuesta pequeña
—empezando por la pequeña a propósito—, y una sección explícita de **lo que no pude verificar**. Ninguna
afirma que compile.

---

## 4 · Estado del registro y un fallo que no es mío

| destino | resultado |
| :--- | :--- |
| GitHub `Alex17273747576777/entorno-de-herramientas-de-trabajo` | subido y leído de vuelta: `LINAJE-COMPLETO` 5.276 B · `AUTORIA-REAL` 5.373 B · `SUBSISTEMAS` 8.979 B |
| GitLab (mismo usuario) | subido y leído de vuelta: los tres, mismos tamaños |
| Codeberg (usuario de 13 dígitos) | **BLOQUEADO · 503 autenticado** |

El fallo de Codeberg está acotado y no es de credenciales: las mismas llamadas **sin** autenticación
responden 200 (`/api/v1/users/…`, el repositorio y su `/contents`), y **con** el token responden 503 con
cualquiera de las tres cabeceras (`token`, `Bearer`, `Token`). El 503 llega con `ratelimit: r=1973;t=600`,
es decir, el servidor sí procesa la petición y falla en la autenticación. `/api/v1/version` responde 200
y `{"version":"17.0.0-126…gitea-1.22.0"}`. Tres documentos siguen sin espejo en Codeberg; se reintentará.
**No se declara subido nada que no se haya leído de vuelta.**

---

## 5 · Lo que queda abierto

1. **Codeberg**: reintentar el espejo cuando la autenticación deje de devolver 503.
2. **`PUNTO-DE-CONTROL.json`** sigue desactualizado (2.488 B, 19:45Z).
3. **Verificar respuestas nuevas** en los siete hilos tocados hoy (5 issues + 3 comentarios de corrección):
   cero respuestas de terceros al cierre de este turno, salvo el cierre de Mihon #4410 ya analizado.
4. Sin medir: qué proporción de una biblioteca real cae en el caso `UNKNOWN`. Sé que las extensiones
   construidas con `aniyomi-extensions` sí; no sé cuánto pesan en una lista típica. Sin ese número no
   puedo afirmar cuánto mejora la experiencia, sólo que deja de mentir.

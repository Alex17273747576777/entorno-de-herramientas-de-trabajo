# Kototoro #858 · reporte de causa raíz

**Abierto:** 2026-12-07 · <https://github.com/Kototoro-app/Kototoro/issues/858> · inglés · plantilla `report_bug.yml` (5 campos) · **leído de vuelta: 6.403 caracteres, estado open**

## Lo que pedía el encargo

Reportar que Kototoro sigue fallando al poner las extensiones de Mihon y Aniyomi, con el repositorio habitual
`https://projectnox-org.github.io/`, explicando que **el mensaje cambió pero el error es el mismo**, y buscando la
causa raíz y no el mensaje.

## Lo que se midió (HTTP real, hoy)

| URL | resultado |
| :--- | :--- |
| `https://projectnox-org.github.io/` | **200** — es un sitio web |
| `https://projectnox-org.github.io/repo.json` | **404** |
| `https://projectnox-org.github.io/index.pb` | **404** |
| `https://projectnox-org.github.io/index.min.json` | **404** |
| `…/manga-extensoes/repo/index.min.json` | **200 · 615.166 B · 1.801 entradas** |
| `…/manga-extensoes/repo/index.pb` | **200 · 135.588 B** |
| `…/anime-extensoes/repo/index.pb` | **200 · 18.070 B** |

Las 1.801 entradas declaran `libVersion` 1.6 (seis, 1.4). La ventana de Kototoro es **1.2–1.9**
(`MihonExtensionLoader.kt:61-62`): **todas están dentro**. El contenido no es el problema. **La dirección sí.**

## La causa raíz, con la cadena completa

1. `fetchRepoDetails("https://projectnox-org.github.io/")`. El último segmento no es `index.pb` →
   `isProtobufIndexUrl()` falso (línea 163) → no entra por protobuf. Correcto.
2. Pide `"$baseUrl/repo.json"` (línea 182) → **404**.
3. `awaitSuccess()` lanza; el `getOrElse` (188-198) reintenta `"$baseUrl/index.pb"` (línea 198).
4. También **404**, sin más respaldo → la excepción escapa a la interfaz.
5. Y `fetchAvailableExtensions()` (línea 235) envuelve todo en `runCatching{}.getOrDefault(emptyList())`.

**Una URL sin índice se acepta como repositorio**, la app prueba tres rutas bajo ella, las tres faltan, y el usuario
ve la excepción que haya escapado. Por eso el texto cambia entre intentos y nada se arregla: **dos mensajes son dos
excepciones distintas del mismo índice ausente.**

## Lo que se marcó como hipótesis, no como medición

Que el `runCatching…getOrDefault(emptyList())` sea lo que oculta el error en la etapa de listado, o que se vea la
excepción del paso 4. **No está trazado.** Va escrito como hipótesis en el informe. Y no hay logcat: los intentos se
hicieron en un teléfono que ya no tengo en mano, y lo digo en el propio issue en vez de inventar una traza.

## Lo que este reporte demuestra del método

El reporte anterior mío en ese repositorio (#849) cayó por leer una línea sin sus llamadores. Éste se escribió al
revés: primero las medidas que cualquiera puede repetir con `curl`, luego la cadena entera línea por línea, y al
final **la única parte no verificada, señalada como tal**.

Esa es la diferencia entre un informe y una opinión con formato de informe.

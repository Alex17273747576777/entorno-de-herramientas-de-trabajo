# Auditoría U24 de comentarios de respuesta — 2026-12-31

## Alcance y método

Auditoría de solo lectura de los issues creados por `Alex17273747576777` (issues abiertos por la cuenta, sin limitar el estado actual). Se verificó la identidad con `gh api user`: login `Alex17273747576777`, ID `191147158`. No se ejecutó ninguna operación de escritura en GitHub.

La extracción se hizo con `taller-trabajo/auditoria-issues/auditar_comentarios_issues.py`, backend `graphql+rest`, estado `all`. Ventana del proceso: **2026-12-31 14:06:52–14:08:09 UTC** (10:06:52–10:08:09 AST, UTC−04:00). Se paginaron `search/issues` en orden de creación ascendente y `viewer.issues` por cursor; GraphQL recuperó comentarios anidados y páginas adicionales cuando hicieron falta. Se normalizó `created_at`/`createdAt` según la fuente. La igualdad entre el campo `comments_count` y los comentarios extraídos se comprobó para todos los issues accesibles; los IDs de comentario son únicos en el conjunto.

## Conteos reconciliados

| Fuente / métrica | Conteo | Marca temporal / lectura |
|---|---:|---|
| GraphQL `viewer.issues`, `totalCount` | 497 | 2026-12-31 14:06:52–14:08:09 UTC; `viewer` = cuenta auditada |
| GraphQL `viewer.issues`, nodos únicos obtenidos | 497 | misma ventana; paginación completa |
| REST `search/issues` (estado all), `total_count` | 483 | misma ventana; `incomplete_results=false` en las cinco páginas |
| REST `search/issues`, elementos devueltos | 480 | páginas: 97, 100, 100, 100 y 83; 0 duplicados |
| REST búsqueda estado open | `total_count` 116; 114 devueltos | misma ventana |
| REST búsqueda estado closed | `total_count` 367; 366 devueltos | misma ventana |
| GraphQL estado actual | 123 open; 374 closed | misma ventana |
| Comentarios recuperados | 564 total: 369 humanos externos, 184 del dueño, 11 bots | misma ventana; 564 IDs únicos, ningún issue difiere de `comments_count` |

La discrepancia inicial **483/480** queda explicada exactamente por tres resultados incluidos en el total de búsqueda pero omitidos de sus páginas por bloqueo 451 (HTTP 451). Por eso `483 − 480 = 3`. Las páginas no se cortaron al recibir 97 elementos en la primera página: siguieron hasta la quinta.

GraphQL ve **497**, es decir, **14 más que el total REST 483**. Son issues de dos repositorios con Issues desactivado: GraphQL conserva sus nodos, mientras las lecturas REST puntuales de los issues responden 410. Los tres 451 también aparecen en GraphQL, así que no deben sumarse otra vez al pasar de 483 a 497: `480 accesibles por búsqueda + 3 bloqueados 451 + 14 con REST 410 = 497`. No hay issues presentes solo en búsqueda y ausentes de GraphQL. La partición por estado concuerda: en open, 114 devueltos + 2 bloqueados 451 + 7 con 410 = 123; en closed, 366 + 1 + 7 = 374.

## Issues no accesibles por REST

### HTTP 451 — bloqueo legal

Los tres aparecen en GraphQL; REST respondió `451 Unavailable For Legal Reasons` tanto al sondear repositorio como issue. Sus fechas son `created_at` UTC.

- `Dark25/aniyomi-extensions#180` — open — 2024-12-23 12:03:10Z.
- `Dark25/aniyomi-extensions#167` — open — 2025-01-05 17:24:20Z.
- `yuzono/aniyomi-extensions#254` — closed (`not_planned`) — 2025-06-29 19:26:46Z.

### HTTP 410 — Issues desactivado en el repositorio

Los 14 están en los nodos de GraphQL y las consultas REST puntuales respondieron `410 Gone` (“Issues are disabled for this repo”). Los repositorios respondieron 200 al sondeo de repositorio.

- `yuzono/tachiyomi-extensions#120` — open — 2025-02-25 20:09:14Z.
- `cuong-tran/manga-repo#8` — closed (`not_planned`) — 2025-03-04 16:49:49Z.
- `cuong-tran/manga-repo#12` — closed (`not_planned`) — 2025-04-12 23:06:02Z.
- `yuzono/tachiyomi-extensions#154` — closed (`completed`) — 2025-04-25 11:38:02Z.
- `yuzono/tachiyomi-extensions#160` — closed (`not_planned`) — 2025-05-14 13:24:59Z.
- `yuzono/tachiyomi-extensions#170` — open — 2025-06-10 12:26:14Z.
- `yuzono/tachiyomi-extensions#187` — open — 2025-07-03 19:30:17Z.
- `yuzono/tachiyomi-extensions#191` — closed (`completed`) — 2025-07-04 10:57:06Z.
- `yuzono/tachiyomi-extensions#239` — open — 2025-09-18 23:17:41Z.
- `yuzono/tachiyomi-extensions#241` — open — 2025-09-22 13:23:47Z.
- `yuzono/tachiyomi-extensions#258` — closed (`duplicate`) — 2025-10-17 18:12:41Z.
- `yuzono/tachiyomi-extensions#275` — open — 2025-10-27 20:59:51Z.
- `yuzono/tachiyomi-extensions#276` — closed (`duplicate`) — 2025-10-27 21:13:25Z.
- `yuzono/tachiyomi-extensions#374` — open — 2026-02-04 17:01:25Z.

## Hallazgos sobre las respuestas del dueño

### Volumen y tiempos

- 497 issues en 55 repositorios: 123 open y 374 closed. Por año de creación: 2 en 2024, 42 en 2025 y 453 en 2026; 372 datan de noviembre y diciembre de 2026 (197 y 175 respectivamente).
- 564 comentarios: 184 del dueño, 369 humanos externos y 11 bots. Hay 193 issues sin comentarios; 304 con al menos uno; 266 recibieron un comentario humano externo y 244 tienen comentario de mantenedor. La mediana es un comentario por issue, media 1,13, percentil 90 de 3 y máximo 13.
- En los 266 issues con respuesta humana externa, la primera respuesta externa tuvo mediana de **16,48 h** (31 antes de 1 h; 152 entre 1 y 24 h; 51 entre 1 y 7 días; 18 entre 7 y 30 días; 14 después de 30 días). La media de 164,16 h está muy influida por una cola larga; el máximo fue 6469,09 h. En 244 issues con respuesta de mantenedor, la mediana fue 16,54 h.
- La métrica de primera respuesta del dueño existe en 143 issues: mediana 34,15 h, con media 1322,25 h y máximo 16158,39 h; también presenta cola larga. Son intervalos desde la creación del issue, no una medida de disponibilidad ni una promesa de servicio.

### Patrones observables (clasificación heurística y solapable)

En comentarios del dueño, las coincidencias de texto fueron: pedir/identificar información o reproducción (75), referencias a issues/PR (57), cortesía o agradecimiento (43), autocorrección/aclaración/retractación (37), duplicados (31), arreglo/merge/release (21), menciones de IA o exceso de volumen (9), fuera de ámbito (8), licencia/legal (6), triage de bot (3) y contribución/PR (2). Una respuesta puede activar varias reglas; son señales de texto, no etiquetas adjudicadas manualmente.

**Fortalezas observables:** hay ejemplos de retractación explícita, corrección de premisas y consolidación de duplicados con un destino identificable. En `komikku-app/komikku#1535`, la respuesta enlaza el issue que conserva el caso y explica qué parte cubre; en `Kototoro-app/Kototoro#849`, reconoce el error decisivo y lo corrige públicamente; en `komikku-app/komikku#1321`, retira un reporte que confundía comportamiento previsto con defecto y se disculpa por el tiempo invertido. Estos ejemplos hacen visible qué debe hacer quien reportó y preservan contexto útil.

**Oportunidades observables:** algunos comentarios son extensos (mediana del dueño 425,5 caracteres; p90 3317; máximo 10727), por lo que conviene poner primero la decisión y reducir la explicación a lo necesario. El clasificador encontró 75 comentarios relacionados con información/reproducción; en `komikku-app/komikku#669` hay preguntas concretas sobre pasos y contexto, mientras que la frase en `komikku-app/komikku#681` (“No crash log, so there is nothing for you to act on — close it”) comunica el límite de evidencia pero suena tajante y no deja una lista breve de datos requeridos. En varios casos, cerrar o retirar es una decisión razonable; la mejora universal sería separar el hecho verificable de la valoración de quien reporta y dar un siguiente paso concreto cuando aplique.

Estos ejemplos son observaciones de comentarios públicos y no un juicio global de intención o carácter. Los patrones automáticos pueden marcar falsos positivos, especialmente por texto citado dentro del comentario.

## Reglas universales propuestas — borrador

1. **Abrir con el estado y la decisión.** Indicar si se reproduce, se acepta, se descarta, se retira o se duplica, y la razón principal en una frase.
2. **Separar hechos, inferencias y dudas.** Decir qué se observó directamente, qué se deduce y qué dato falta; no presentar una hipótesis como resultado probado.
3. **Pedir evidencia accionable.** Para fallos, solicitar pasos mínimos, versión, dispositivo/entorno y registro pertinente; explicar qué pregunta resolvería cada dato.
4. **Cuando no baste la evidencia, ofrecer una salida clara.** Dejar el issue abierto para aportar datos o explicar con respeto por qué se cierra y cómo reabrir o presentar un caso reproducible, según las normas del proyecto.
5. **Al cerrar como duplicado, enlazar el issue canónico.** Resumir brevemente qué información útil se traslada y qué diferencia, si existe, queda fuera del otro hilo.
6. **Al retirar o corregir un reporte propio, decir qué cambió.** Reconocer la premisa incorrecta, corregirla sin borrar el historial y disculparse brevemente cuando la confusión haya consumido trabajo ajeno.
7. **Mantener tono neutral y centrado en el contenido.** Evitar atribuir pereza, mala fe o incompetencia; describir la falta concreta del reporte y su efecto técnico.
8. **Ser conciso y estructurado.** Decisión, motivo, evidencia y siguiente paso; usar listas solo cuando ayuden y recortar repeticiones/citas largas.
9. **No afirmar trabajo o resultados no verificados.** Para arreglos, indicar referencia verificable (PR/commit/release) y estado real; no prometer fechas sin base.
10. **Agradecer con medida y respetar idioma/contexto.** La cortesía no debe ocultar la decisión ni multiplicar párrafos ceremoniales; adaptar idioma cuando sea práctico.
11. **Explicitar límites de alcance o legales sin especular.** Citar la regla o restricción aplicable y distinguirla de una opinión sobre la propuesta.
12. **Cerrar el ciclo con una acción concreta.** Decir quién puede hacer qué a continuación y qué condición permitiría retomar el asunto; omitir una llamada a la acción si no hay ninguna.

Estas reglas son propuestas para revisión; no se han aplicado en GitHub ni a comentarios existentes.

## Limitaciones e incidencias

- `search/issues` omite tres filas 451 de los elementos retornados aunque las cuenta en `total_count`; se conservaron como no accesibles, no se inventaron comentarios.
- Hay 14 issues de repositorios con Issues desactivado: GraphQL los incluye, REST no permite leer el recurso. Sus comentarios GraphQL sí entraron en los 564 y coincidieron con `comments_count`.
- El análisis de frases es heurístico, no evaluación manual de cada uno de los 184 comentarios del dueño. Las tasas de respuesta solo describen casos con los comentarios observados y no permiten inferir causalidad.
- No se hizo una segunda enumeración mediante listas REST por repositorio; `search/issues` se reconcilió con GraphQL y las respuestas REST directas 451/410. No es necesaria para explicar la diferencia aritmética observada.
- La extracción se hizo en una ventana de unos 77 segundos. Conteos y estados describen esa lectura y podrían variar si GitHub cambia después.

## Verificación local y entrega

Suite offline: `python3 -m unittest discover -s taller-trabajo/auditoria-issues -p 'test_*.py' -v` — **6/6 OK**. Incluye paginación que continúa ante páginas cortas/filtradas, normalización de `created_at`, deduplicación, conciliación, CLI mock y guardas contra mutaciones/flags de escritura.

La comprobación de secretos se ejecutó sobre los archivos que entran en el commit; no se incluyen datos de autenticación ni el dataset temporal de la extracción. Se versionan únicamente el auditor, sus pruebas y este informe.

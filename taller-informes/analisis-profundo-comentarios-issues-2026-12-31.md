# Análisis profundo de comentarios e issues — 2026-12-31

- **Fecha y alcance:** 2026-12-31. Conclusión profunda de la solicitud U24: totalidad de comentarios existentes en la cuenta (ventana de extracción 2026-12-31T14:06:52Z–14:08:09Z), con énfasis analítico en los issues abiertos. No es una foto de la última semana: el universo cubierto es 2024-12 a 2026-12.
- **Fuentes:** informe base `taller-informes/auditoria-comentarios-issues-2026-12-31.md`, script `taller-trabajo/auditoria-issues/` (suite 6/6 OK) y volcado temporal de esa extracción (`$TMPDIR/u24-auditoria/dataset.json`, 497 issues, 564 comentarios; no versionado, igual que en la auditoría base). Los agregados de este informe se recalcularon desde ese volcado el 2026-12-31.
- **Método y advertencia:** la clasificación temática es heurística por palabras clave (solapable, no adjudicación manual comentario a comentario). Sirve para detectar volumen y patrones; los ejemplos citados son comentarios públicos y no un juicio global sobre intención o carácter.

## 1. Cobertura

| Magnitud | Valor |
|---|---|
| Issues en el universo | 497 (123 abiertos, 374 cerrados) en 55 repositorios |
| Comentarios totales | 564 (184 del dueño, 369 humanos externos, 11 bots) |
| Issues sin ningún comentario | 193; con al menos uno: 304 |
| Issues con comentario del dueño | 143 (21 de los abiertos y 122 de los cerrados) |
| Issues abiertos SIN comentario del dueño | **102 de 123 (83 %)** |
| Comentarios del dueño en issues abiertos | 30 de 184 |
| Cierre por motivo (cerrados) | completed 213, not_planned 137, duplicate 24 |

- **Concentración por proyecto (issues):** Harrys-HQ/ShinKu 94, salmanbappi/AniZen 69, Kototoro-app/Kototoro 63, komikku-app/komikku 38, Project-DeepSync/Yugen 38, PineappleTwilight/hyoukan 22. **Comentarios del dueño:** ShinKu 51, AniZen 31, Kototoro 28, komikku 26: los cuatro primeros suman 136 de 184 (74 %). El aprendizaje principal está en pocos proyectos de alto volumen, no repartido uniformemente en 55 repos.
- **Serie temporal de creación:** actividad basal 2025 (42 en todo el año) y tres oleadas en 2026: febrero (34), julio (26) y noviembre–diciembre (197 + 175 = 372). La práctica de respuesta observable es reciente y de volumen alto; las lecciones de 2024–2025 son escasas (44 issues) frente a la masa 2026.
- **Limitaciones heredadas:** 3 issues con bloqueo HTTP 451 y 14 en repos con Issues desactivado (HTTP 410) no son legibles por REST; sus comentarios sí entraron vía GraphQL y coincidieron con `comments_count`. El detalle completo está en el informe base.

## 2. Clasificación temática de los 184 comentarios del dueño

Taxonomía aplicada por palabras clave. «Tema primario» asigna cada comentario a la primera categoría coincidente según este orden de prioridad: autocorrección/retractación, duplicado canónico, arreglo/merge/release, fuera de alcance, licencia/legal, pedir información/reproducción, cierre sin evidencia, referencia a issue/PR, cortesía, contribución, triage de bot; si ninguna coincide, «otros». Las «señales» cuentan coincidencias solapables.

| Tema primario | n | Señales solapables |
|---|---|---|
| otros (notas de estado/diagnóstico sin marcador léxico claro) | 64 | — |
| referencia a issue/PR | 27 | 53 |
| arreglo, merge o release | 21 | 26 |
| duplicado canónico | 20 | 23 |
| autocorrección / retractación | 18 | 18 |
| cortesía / agradecimiento | 12 | 43 |
| pedir información o reproducción | 9 | 14 |
| cierre sin evidencia suficiente | 5 | 18 |
| fuera de alcance | 5 | 8 |
| licencia / legal | 2 | 2 |
| triage de bot | 1 | 3 |
| contribución | 0 como primario | 4 |

Lectura honesta de la tabla:

- **«Otros» (64) es la categoría mayor**: son comentarios de estado, diagnóstico o contexto que no usan marcadores de ninguna plantilla. Es la principal oportunidad de consistencia: si la apertura declara decisión y siguiente paso (regla v2 R1/R12), esa masa informe deja de depender de leer el comentario entero.
- **Pedir datos es menos frecuente como tema primario (9) de lo que sugiere el informe base (75 con regex más amplia que incluía «can you/device/version»)**. Ambas cifras son señales léxicas distintas, no adjudicaciones: lo robusto es que pedir evidencia accionable aparece en una minoría de comentarios y conviene hacerla explícita cuando se necesita (R3).
- **Duplicados y autocorrecciones suman 38 como primario**: son prácticas ya presentes y con buenos ejemplos públicos (ver §3). La mejora es de formato (siempre enlazar el canónico y decir qué se traslada), no de concepto.
- **Cierre sin evidencia (18 señales)**: cerrar por falta de datos es razonable en muchos casos; el riesgo observable es de tono y de salida para quien reportó (ejemplo del informe base: `komikku-app/komikku#681`, tajante y sin lista breve de datos requeridos).

Ejemplos públicos breves (extracto): duplicado con destino — `komikku-app/komikku#1535` «Duplicate of #1543… Closing to keep one thread»; retractación — `komikku-app/komikku#1321` retiene un reporte que confundía comportamiento previsto con defecto (informe base); corrección de error decisivo — `Kototoro-app/Kototoro#849` (informe base); petición de alcance/licencia — `komikku-app/komikku#1530` «A curated repository… is a DMCA problem».

## 3. Patrones recurrentes, tendencias y lecciones comunes

**Puntos críticos por frecuencia e impacto:**

1. **102 de 123 issues abiertos sin ningún comentario del dueño (severidad alta).** Es el mayor hueco de calidad observable: el trabajo se concentra en cerrar (374 cerrados, 122 con comentario del dueño) mucho más que en atender lo abierto (solo 21 con comentario). Un issue abierto sin respuesta envejece en silencio y quien reportó no sabe si está entendido, duplicado o descartado.
2. **Cola larga de primera respuesta propia (alta).** Primera respuesta del dueño: mediana 34,15 h en 143 issues, pero 44 tardaron más de 7 días (99 >24 h en total) y el máximo fue 16 158 h. En el subconjunto abierto la mediana sube a 65,35 h y 7 de 21 superaron los 7 días. Son intervalos desde la creación, no promesa de servicio; aun así, la cola es el patrón a vigilar (R-métricas §5).
3. **Comentarios largos (media).** Mediana del dueño 425,5 caracteres, p90 3317 y máximo 10 727; 71 de 184 superan 1000 caracteres (39 %) y solo 66 cumplen el formato breve de ≤280. Lo extenso explica bien, pero entierra la decisión: de ahí R8 (primero decisión, luego detalle).
4. **Cierres correctos con forma mejorable (media).** `not_planned` suma 137 cierres: muchos serán correctos, pero la forma observable (ejemplo komikku#681) a veces comunica el límite de evidencia sin ofrecer la lista mínima para reabrir con un caso reproducible.

**Fortalezas recurrentes a conservar:** retractación explícita sin borrar historial, duplicados cerrados enlazando el canónico y explicando qué cubre, y corrección pública de premisas erróneas. Son tres prácticas con ejemplos claros en komikku y Kototoro; las reglas v2 las codifican en vez de inventarlas.

**Tendencias:** oleadas de volumen (nov–dic 2026 concentra el 75 % de issues) con concentración en 4 proyectos; respuesta externa más rápida que la propia (mediana de primera respuesta externa 16,48 h); y desplazamiento del esfuerzo hacia cierre frente a atención de lo abierto.

## 4. Reglas universales v2

Evolución explícita de las 12 reglas borrador del informe base. Ninguna se elimina: dos se precisan con formato verificable y el resto se refuerza con su métrica. Formuladas en general (valen para cualquier proyecto/rol) y flexibles por contexto (severidad, tipo de proyecto, interlocutor).

| ID | Regla v2 | Cambio frente al borrador | Métrica de cumplimiento |
|---|---|---|---|
| R1 | Abrir con estado y decisión en la primera frase (se reproduce / se acepta / se descarta / se retira / es duplicado) y la razón principal en una frase. | Se precisa: primera frase, no primer párrafo. | % de comentarios propios cuya primera frase contiene marcador de decisión (muestra mensual). |
| R2 | Separar hechos observados, inferencias y dudas; no presentar hipótesis como probado. | Se conserva. | Muestreo: comentarios con afirmación sin evidencia localizada. |
| R3 | Pedir evidencia accionable con lista mínima (pasos, versión, entorno, registro) y qué resuelve cada dato. Si no se pide, decir qué falta en conjunto. | Se añade «si no se pide, enumerar lo que falta». | % de peticiones con lista ≥3 datos concretos. |
| R4 | Sin evidencia suficiente: dejar abierto para aportar datos o cerrar explicando cómo reabrir con caso reproducible, según normas del proyecto. Tono neutro, sin tajantez personal. | Se refuerza tono y salida de reapertura. | % de cierres sin evidencia que incluyen vía de reapertura. |
| R5 | Duplicado: enlazar el issue canónico, resumir qué se traslada y qué queda fuera. | Se conserva (práctica ya ejemplar en komikku#1535). | % de cierres duplicate con enlace canónico en el comentario. |
| R6 | Al corregir/retirar un reporte propio: decir qué premisa cambió, sin borrar historial, y disculpa breve si hubo trabajo ajeno. | Se conserva (ejemplos komikku#1321, Kototoro#849). | Existencia de al menos un caso ejemplar por trimestre; % de retractaciones preservadas. |
| R7 | Tono neutral centrado en el contenido: describir la falta concreta del reporte y su efecto técnico, sin atribuir pereza, mala fe o incompetencia. | Se conserva. | Muestreo de tono en cierres not_planned. |
| R8 | Conciso y estructurado: decisión, motivo, evidencia, siguiente paso. Objetivo ≤280 caracteres salvo justificación; recortar citas largas. | Se cuantifica (hoy solo 66/184 ≤280; 71 >1000). | % ≤280 y % >1000 (alerta si >1000 supera 40 %). |
| R9 | No afirmar trabajo no verificado: todo «arreglado» con referencia comprobable (PR/commit/release) y estado real; sin fechas sin base. | Se conserva. | % de anuncios de arreglo con referencia verificable. |
| R10 | Cortesía con medida y adaptando idioma/contexto, sin ocultar la decisión ni ceremonias largas. | Se conserva (señal de cortesía en 43 comentarios). | Muestreo mensual; longitud de la parte cortés. |
| R11 | Límites de alcance o legales explícitos, citando la regla aplicable y separando opinión de restricción. | Se conserva. | % de respuestas de alcance con cita de norma/fuente. |
| R12 | Cerrar el ciclo con acción concreta: quién hace qué después y qué condición permite retomar; omitir la llamada si no aplica. | Se conserva y se enlaza con R1/R4. | % de comentarios propios con siguiente paso explícito (muestra). |

## 5. Retroalimentación continua: diseño especificado

No implementado todavía: es la especificación para construirlo sobre el script existente (`taller-trabajo/auditoria-issues/`), en solo lectura. El sistema **nunca** publica ni edita comentarios por sí solo.

- **Fuentes y cadencia:** corrida semanal del extractor (GraphQL, como la de 2026-12-31) que guarda agregados versionados (sin volcado bruto en el repo). Cada corrida produce una foto comparable con la anterior.
- **Métricas por regla (núcleo):** abiertos sin comentario del dueño (hoy 102/123) y su antigüedad; mediana y cola (>7 días) de primera respuesta propia —total y solo abiertos—; % de comentarios >1000 caracteres; % de duplicados con enlace canónico; % de cierres sin evidencia con vía de reapertura; volumen por proyecto de los 4 focos (ShinKu, AniZen, Kototoro, komikku).
- **Alertas proactivas (umbrales sobre la foto semanal):** abiertos sin respuesta >72 h creciendo dos semanas seguidas; mediana de respuesta propia subiendo >50 % frente a las 4 semanas previas; cola >7 días por encima del 25 %; ningún comentario en el subconjunto abierto durante una semana con issues nuevos. Cada alerta dice magnitud, delta y proyecto; no es una sanción, es un aviso para decidir.
- **Reportes periódicos:** semanal (corto: foto de abiertos sin atender, tiempos, alertas disparadas) y mensual (completo: cumplimiento por regla R1–R12 con muestreo, tendencias por proyecto, decisiones propuestas). Plantilla fija de 1 página semanal y 3–4 mensual, archivada en `taller-informes/` con fecha.
- **Panel de métricas (especificación):** vistas «Abiertos sin atender» (lista con antigüedad y repo), «Tiempos» (medianas y cola por semana), «Reglas» (cumplimiento R1–R12) y «Proyectos» (volumen y respuesta por repo). Filtros por repo, estado y rango de fechas. «Tiempo real» significa actualizado tras cada corrida semanal (GitHub no ofrece otro canal razonable sin webhooks; si se añaden, el refresco pasa a por evento).
- **Bucle de ajuste:** la foto semanal propone ajustes de reglas solo cuando una métrica cruza umbral dos veces o el muestreo encuentra un patrón nuevo. Toda propuesta de cambio de regla requiere aprobación del dueño antes de aplicarla a la práctica; el sistema aprende midiendo, no actuando.

## 6. Limitaciones e incidencias

- Clasificación heurística por palabras clave, solapable y sin adjudicación manual de los 184 comentarios: los conteos temáticos son señales de volumen, no verdad etiquetada. Un muestreo manual mensual (previsto en §5) es la fuente de verdad fina.
- Sin eventos históricos de reapertura en la extracción: no se mide reapertura, solo estados y tiempos entre creación y primer comentario.
- 17 issues (3 HTTP 451 + 14 HTTP 410) solo accesibles vía GraphQL; la búsqueda REST los cuenta pero omite 3 en sus páginas (explicado en el informe base).
- El volcado bruto no se versiona (política de la auditoría base): este informe guarda agregados y referencias públicas, reproducibles re-ejecutando el script.
- Incidencia de proceso: dos intentos previos de este mismo análisis (tareas codex en paralelo y su continuación) extrajeron datos pero no escribieron el informe (solo quedó un esqueleto de encabezados, sustituido por esta versión escrita por Jarvis desde el volcado verificado).

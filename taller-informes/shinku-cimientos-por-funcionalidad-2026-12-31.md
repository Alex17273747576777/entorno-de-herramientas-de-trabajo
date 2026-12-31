# Matriz de cimientos por funcionalidad — biblioteca a gran escala

**Fecha:** 2026-12-31  
**Repositorio auditado:** `/data/user/0/ai.antialp/files/home/projects/ShinKu`  
**Rama / HEAD:** `perf/library-grid-stable-keys-2026-12-31` / `921fd12222c595b1569cd64b3c576886af17d5b3` (`921fd12`), sobre `main` `1866d8e`.  
**Método:** análisis estático de código. No se ejecutaron Gradle, builds, descargas ni pruebas. No se modificó ShinKu.

## Alcance y regla de lectura

Leí completos `taller-informes/shinku-auditoria-escala-baseline-2026-12-31.md` y `taller-informes/shinku-biblioteca-escala-propuesta-2026-12-31.md`, además de `AGENTS.md` y `CONTRIBUTING.md` de ShinKu. Las citas `ruta:líneas` de abajo son relativas a la raíz de ShinKu y se verificaron en el checkout indicado. Las etiquetas describen lo que se encontró en ese árbol, no lo que pudo haberse discutido en issues: **EXISTE** significa que el mecanismo de alcance acotado sí está; **PARCIAL**, que cubre parte; **AUSENTE**, que no se encontró el cimiento solicitado; **NO VERIFICABLE EN ESTÁTICO**, que depende de runtime, sensor o medición.

En el diff `1866d8e..HEAD` solo aparecen dos inserciones `key = { it.libraryManga.manga.id }`: compacta y cómoda. Esto confirma la resolución del Top 5 item 1 reportado como issue #155. El estado de issues/comentarios se toma del encargo: #33/#58/#71/#74/#40/#76 COMPLETED, #46 NOT_PLANNED, #61 OPEN; extensiones ya comentadas en #33 (dos), #74, #61 y #76. No se propone volver a abrir ni duplicar esos alcances.

## A. Fusión y agrupación multi-fuente

| Requisito | Veredicto | Evidencia y debilidad concreta | Refuerzo acotado / decisión |
|---|---|---|---|
| Criterios configurables por título, autor, ISBN si aplica, año, editorial e idioma | **AUSENTE** | La pertenencia persistida es `manga_id` → `group_id`; el repo agrupa IDs y no compara campos bibliográficos (`data/src/main/sqldelight/com/shinku/reader/data/merge_group.sq:18-44`, `data/src/main/java/com/shinku/reader/data/manga/MergeGroupRepositoryImpl.kt:40-72`). | Extensión ya prevista en #33: primero fixture de pares y controles explícitos por campo; no fusionar automáticamente solo por ISBN. No abrir issue duplicado. |
| Vista previa pre-fusión | **AUSENTE** | `groupManga` muta la membresía dentro de una transacción, sin contrato de preview en el repositorio (`MergeGroupRepositoryImpl.kt:40-72`). | En #33, una pantalla/estado de preview para dos entradas, antes de invocar la mutación. Diffo pequeño de UI y contrato; requiere definir valores canónicos. |
| Comparativa lado a lado con diffs | **AUSENTE** | No se persisten ni exponen diferencias/provenance por campo; la tabla solo mantiene membresía, prioridad y overrides (`merge_group.sq:11-31`). | Parte del preview de #33: componente de comparación que liste campos presentes, faltantes y procedencia; no necesita modificar matching inicial. |
| Filtros avanzados para candidatos | **AUSENTE** | El repositorio de merge solo expone lookups/membresías y no hay consulta de candidatos configurables (`MergeGroupRepositoryImpl.kt:13-29,40-72`). | DIFERIDO: definir primero qué significa candidato y medir fixture; evitar añadir filtros sobre una semántica todavía ausente. |
| Prioridad de fuente | **PARCIAL** | Hay `source_priority`, orden de miembros y selección del primer miembro por grupo al ensamblar biblioteca (`merge_group.sq:18-31,36-44`; `LibraryScreenModel.kt:750-756`). No se ve prioridad configurable por campo en este modelo. | Extensión concreta de #33: representar/editar prioridad por campo después de estabilizar preview; conservar la prioridad de miembro que ya existe. |
| Deshacer fusión | **AUSENTE** | La operación puede insertar, mover miembros y borrar un grupo absorbido en una transacción; no hay registro inverso ni API de undo (`MergeGroupRepositoryImpl.kt:40-72`). | Extensión de #33: undo de la última operación con snapshot de membresías/prioridad y overrides previos. DIFERIDO hasta diseñar persistencia de undo y compatibilidad backup. |
| Log de cambios con quién/cuándo | **AUSENTE** | El esquema de merge guarda estado actual, no actor, timestamps ni eventos (`merge_group.sq:11-31`). | Extensión de #33: log local append-only con IDs afectados, actor local y timestamp; excluir títulos/contenido. DIFERIDO por decisiones de retención y esquema/migración. |
| Agrupación jerárquica series/colecciones/etiquetas | **PARCIAL** | Categorías tienen `parent_id`, índice y `setParent` permite solo un nivel (padre raíz; no asignar padre a nodo que ya tiene hijos) (`data/src/main/sqldelight/com/shinku/reader/data/categories.sq:4-19,89-97`). La UI filtra categorías en memoria (`app/src/main/java/com/shinku/reader/ui/category/CategoryScreen.kt:81-87`). No hay árbol arbitrario ni semántica de series/etiquetas derivada de merge groups. | El cimiento de un nivel ya está cubierto por #58; la extensión nueva sería definir semántica de colecciones/etiquetas y conteos descendientes. DIFERIDO: migración y prevención de ciclos requieren diseño y pruebas de datos; no sustituir el modelo de merge por categorías sin contrato. |

## B. Duplicados con IA

| Requisito | Veredicto | Evidencia y debilidad concreta | Refuerzo acotado / decisión |
|---|---|---|---|
| Analizar metadatos y contenido | **AUSENTE** | `LibraryDuplicateScanner` agrupa por título normalizado exacto (`LibraryDuplicateScanner.kt:87-114`); el flujo no incorpora análisis de páginas/contenido ni modelo IA. | Extensión de #74: empezar con scorer explicable de metadata y fixture etiquetado. Análisis de contenido/IA DIFERIDO por coste de memoria, privacidad y rendimiento no medidos. |
| Tolerar erratas, formatos y abreviaturas | **PARCIAL** | El scanner colapsa whitespace y lowercases (`LibraryDuplicateScanner.kt:29-31`), lo que tolera caja/espacios, pero exige igualdad del título normalizado para agrupar (`:91-95`); no hay distancia fuzzy en ese camino. | Extensión de #74: sugerencias fuzzy opt-in, separadas de la agrupación exacta actual y con evidencia visible. |
| Ejecución en segundo plano y wake lock acotado | **PARCIAL** | `scanOffThread` usa `Dispatchers.Default` (`LibraryDuplicateScanner.kt:60-66`), pero el loop no tiene cancelación cooperativa visible y no se encontró wake lock vinculado al scanner. Segundo plano no equivale a trabajo durable. | El trabajo fuera del hilo UI ya está cubierto por #71. Extensión nueva: añadir cancelación/progreso cooperativos; wake lock DIFERIDO hasta requerimiento de ejecución durable y medición de batería. |
| Informe con puntuaciones de confianza | **AUSENTE** | `DuplicateScanResult` devuelve grupos e ignorados; no incluye score, evidencia ni versión de reglas/modelo (`LibraryDuplicateScanner.kt:11-24`). | En #74, informe de ranking/bandas explicables; no llamar probabilidad calibrada sin validación. |
| Revisión/validación por acción | **PARCIAL** | El scanner solo produce grupos; persistir grupo es una llamada explícita `groupManga` (`MergeGroupRepositoryImpl.kt:40-72`). No hay informe con revisión por candidato ni validación de score. | Extensión de #74: acciones por par basadas en informe, usando mutación explícita existente; no ejecutar acción por score. |
| Aplicar a todo | **AUSENTE** | No existe operación de lote de revisión en el scanner/repository citados. | DIFERIDO hasta fixture de precisión, umbral y undo de #33; el propio comentario propuesto en #74 ya lo condiciona a confirmación/undo. |
| Umbral configurable | **AUSENTE** | No hay score ni umbral en la API de `scan` (`LibraryDuplicateScanner.kt:33-38`). | Extensión de #74: selector de sensibilidad acompañado por conteo previo de candidatos. |
| Salvaguardas anti-falsos-positivos | **PARCIAL** | El scanner exacto evita fuzzy accidental, descarta grupos ya unidos y respeta pares manualmente separados (`LibraryDuplicateScanner.kt:91-114,117-139`); no ofrece scoring ni revisión estructurada. | Extensión de #74: revisión por defecto, mostrar evidencia, mantener “keep separate”, umbral y fixture falso positivo/negativo; no retirar las salvaguardas actuales. |
| Deshacer | **AUSENTE** | La agrupación cambia estado persistido, pero no hay undo transaccional visible (`MergeGroupRepositoryImpl.kt:40-72`). | Cubierto como extensión concreta de #33 y comentado en #74: conectar undo con la futura acción individual/lote. No duplicar ticket. |

## C. Perfiles de export/import

| Requisito | Veredicto | Evidencia y debilidad concreta | Refuerzo acotado / decisión |
|---|---|---|---|
| Perfiles liviano/estándar/avanzado/ultra/extremo y advertencias de batería/datos/calor/CPU | **AUSENTE** | La creación recibe `BackupOptions`; materializa los elementos y codifica, sin perfiles de recursos ni preflight térmico visible (`app/src/main/java/com/shinku/reader/data/backup/create/BackupCreator.kt:80-115`). | Extensión de #61 (abierto): perfilado solo después de medir throughput/memoria en dispositivos; el nombre de perfil sin parámetros medidos no sería funcional. |
| ETA previo y progreso porcentual | **PARCIAL** | Restore muestra progreso `progress/restoreAmount` por categoría, manga y ajustes (`app/src/main/java/com/shinku/reader/data/backup/restore/BackupRestorer.kt:139-149,189-202`); no hay ETA ni progreso por bytes/fase. En la creación revisada no aparece progreso al codificar (`BackupCreator.kt:87-115`). | #61 ya tiene comentario de perfiles/progreso. Separar la mejora pequeña: reportar fase y recuento durante create/restore, después ETA como estimación medida. |
| Pausa/cancelación con integridad preservada | **PARCIAL** | Restore llama `ensureActive()` en iteración de manga (`BackupRestorer.kt:173-185`), pero no persiste checkpoint de reanudación. La creación valida el archivo ya escrito, pero primero trunca/escribe destino (`BackupCreator.kt:104-115`); no se acredita pausa segura ni finalize atómico. | Extensión de #61/#76: escribir a temporal y validar antes de publicar; reanudar solo en límites con checkpoint probado. DIFERIDO por riesgo de corrupción/compatibilidad sin pruebas de interrupción. |
| Parámetros personalizables de velocidad y temperatura | **AUSENTE** | No se observaron parámetros de throughput/temperatura en `BackupOptions`/`BackupCreator` citados. | #61 ya contempla bounded rate/temperature settings. DIFERIDO: sensores y throttling dependen de dispositivo/Android y medición real. |
| CSV/JSON/XML e interoperabilidad | **PARCIAL** | `LibraryExporter` genera CSV de título/autor/artista en `String` y luego `ByteArray` (`app/src/main/java/com/shinku/reader/data/export/LibraryExporter.kt:17-30,35-63`). El decoder de backup reconoce JSON como formato inválido (`BackupDecoder.kt:34-47`); no se encontró XML en estas rutas. | #61 sigue OPEN y es el lugar para acordar esquema/interop; CSV actual es export de metadatos, no backup completo. JSON/XML y round-trip DIFERIDOS hasta contrato de formato y compatibilidad #41. |
| Relación con #61 y estado actual de BackupCreator/Restore | **PARCIAL** | #61 sigue OPEN según estado recibido. `BackupCreator` construye lista de mangas, objetos `Backup`, codifica el archivo completo a `ByteArray` y luego gzip (`BackupCreator.kt:80-110`). Restore sí inspecciona metadata en streaming y `forEachManga` procesa cada entrada, con máximo de mensaje 64 MiB (`BackupDecoder.kt:51-99`; `BackupProtoStream.kt:59-60,214-238,402-413`). Conserva `deferredMergedMangas` para procesarlos al final (`BackupRestorer.kt:173-186`). | No describir el restore como materialización total: ya tiene streaming por manga. Refuerzo acotado respaldado por Top 5 #4: encoder de creación a sink por registro, después de diseñar compatibilidad y validar formatos. |

## D. Diagnóstico de dispositivo antes de restore

| Requisito | Veredicto | Evidencia y debilidad concreta | Refuerzo acotado / decisión |
|---|---|---|---|
| RAM disponible, batería, temperatura CPU y velocidad de red | **AUSENTE** | `BackupRestorer` calcula tiempo transcurrido y notifica progreso/terminación; el preflight solo inspecciona contenido y fuentes/tracker (`BackupRestorer.kt:56-70`; `BackupFileValidator.kt:22-49`). No encontré colector de esas cuatro métricas ligado a restore. | **DIFERIDO**: sensores y disponibilidad varían por Android/device; levantar un diagnóstico confiable requiere dispositivo y contrato de “no disponible”, no solo inspección estática. |
| Recomendación automática de perfil | **AUSENTE** | No hay perfiles de recurso (C), por lo tanto no hay selector basado en telemetría. | DIFERIDO por dependencia de perfiles definidos/medidos en #61. |
| Registro consultable y exportable de resultados | **PARCIAL** | Restore escribe un log de errores y lo enlaza desde notificación final (`BackupRestorer.kt:61-70`; `writeErrorLog` debe revisarse al implementar el formato). Esto no equivale a historial de preflight ni a export de métricas del dispositivo. | Extensión de #76/#61: registro local sin títulos ni contenido y export explícito. DIFERIDO hasta definir privacidad y esquema de diagnóstico. |
| Enlaces de soporte/guias para anomalías | **AUSENTE** | En el flujo citado no hay resultado de diagnóstico ni enlaces asociados a anomalías; el validador solo retorna fuentes/tracker faltantes y resumen (`BackupFileValidator.kt:29-49`). | Extensión pequeña posible cuando existan códigos de diagnóstico accionables (#76); evitar enlaces genéricos sin clasificación. |
| Alertas proactivas por umbral de temperatura | **AUSENTE** | No se encontró monitor térmico asociado a restore. | DIFERIDO por sensor/polling dependiente de dispositivo, política de foreground work y evaluación térmica real. |

## E. Fiabilidad de backup

| Requisito | Veredicto | Evidencia y debilidad concreta | Refuerzo acotado / decisión |
|---|---|---|---|
| Verificación post-copia con hashes/checksums y consistencia | **PARCIAL** | Tras escribir, `BackupCreator` ejecuta `BackupFileValidator.validate` (`BackupCreator.kt:104-115`), cuyo validator inspecciona estructura, fuentes, trackers y resumen (`BackupFileValidator.kt:22-49`). No se observa manifiesto/hash de aplicación ni verificación de identidad byte a byte. | Extensión ya comentada en #76: manifiesto/checksum streaming y relectura del artefacto. Mantener separada compatibilidad/parseo de corrupción. |
| Logs detallados de progreso (%/ficheros/cuello de botella) | **PARCIAL** | Restore emite manga actual y contador/total (`BackupRestorer.kt:189-202`); no muestra bytes, fase detallada ni cuello. El creator no reporta progreso interno en el bloque de serialización/escritura (`BackupCreator.kt:87-115`). | Extensión de #76: añadir fases y recuento/total primero. Cuello/ETA solo cuando se pueda medir sin inventar precisión. |
| Reintento automático acotado, completo/consistente/recuperable | **AUSENTE** | Se capturan errores individuales de restore y continúa; el fragmento no implementa política de reintento ni clasificación transitoria (`BackupRestorer.kt:189-202`). | #76 ya propone retry solo para I/O transitorio, acotado e idempotente. DIFERIDO hasta clasificar errores y fijar checkpoint/idempotencia; no reintentar fallos de formato. |
| Historial con restauración selectiva por fecha/tipo/proyecto | **AUSENTE** | Hay log de errores y notificación final, no historial de ejecuciones ni selector por ámbito (`BackupRestorer.kt:61-70`). | Extensión de #76: primero historial local de operación/código/outcome; selección/restauración DIFERIDA por consistencia referencial y semántica de conflicto. |
| Notificación proactiva de corrupción | **PARCIAL** | Se valida el backup creado y restore informa finalización/error log (`BackupCreator.kt:114-115`; `BackupRestorer.kt:63-70`), pero no hay evidencia de alerta posterior de verificación, distinción inequívoca de corrupción ni aviso proactivo asociado. | Extensión de #76: notificar solo cuando una verificación concreta detecte corrupción; distinguir parseo, incompatibilidad, cancelación e I/O. |

## F. Escala general: validación del Top 5 previo

| Top 5 | Resultado en este checkout | Veredicto y precisión |
|---|---|---|
| 1. `key` estable en ambas grillas | `LibraryCompactGrid.kt:31-35` y `LibraryComfortableGrid.kt:30-34` ahora pasan `key = { it.libraryManga.manga.id }`. El diff con `1866d8e` contiene solo estas dos inserciones. | **YA HECHO; issue #155.** Confirma el item, no repetirlo como propuesta. No se afirma mejora de rendimiento medida. |
| 2. Evitar reconstrucción eager y consultas de descarga repetidas | `LibraryScreenModel.kt:739-778` todavía combina emisiones, crea `associateBy` cuando merge está activo, deduplica/mappea y reconstruye `LibraryItem`; con badge activo itera y llama `getDownloadCount` por entrada/merged. | **CONFIRMADO.** Acotar la propuesta a batch/query para recuentos y memoización por versión/invalidez; no asumir cache correcto sin medir ni cambiar SQL a ciegas. |
| 3. Limitar peor caso de pares ignorados del scanner | `LibraryDuplicateScanner.kt:117-139` conserva dos loops anidados sobre pares para `isGroupFullyIgnored`; `scanCandidates` agrupa por título normalizado (`:87-115`). | **CONFIRMADO.** El riesgo es solo en filtrado de grupo ignorado grande, no en toda detección. Optimizar con equivalencia de pair-ignore keys y tests de corpus; no reemplazar el matching actual. |
| 4. Creación de backup retiene el grafo y codificación completa | `BackupCreator.kt:80-110` materializa mangas/backup y `encodeToByteArray`; `MangaBackupCreator.kt:37-40,73-84` construye lista y capítulos por manga. | **CONFIRMADO.** Mantiene sustento para encoder streaming de creación. El validator posterior no elimina el pico de heap previo. |
| 5. Restore streaming con checkpoint/batches | `BackupDecoder.kt:77-99` recorre mangas en streaming; `BackupRestorer.kt:173-201` restaura una a una y retiene `deferredMergedMangas`; `MangaRestorer.kt:71-107` hace transacción por manga. | **PRECISADO.** No proponer “hacer streaming” desde cero: ya existe. La extensión sería checkpoint durable/lotes reanudables y acotar retención de merged references, si semántica permite. DIFERIDO por riesgo de atomicidad, sync e idempotencia sin compilación/pruebas. |

La matriz no contradice los items 2–4; los precisa con límites de alcance. El item 5 corrige la formulación a partir del streaming que ya está en HEAD. El item 1 quedó aplicado en el checkout solicitado y se registra como issue #155 conforme al contexto del encargo.

## Orden recomendado para las siguientes fases

1. **Preparar medición/fixtures en CI o dispositivo capaz** (biblioteca y backup), sin tocar comportamiento. Es prerrequisito para decisiones de caches, ETA, IA y perfiles; el entorno actual es estático.
2. **E, fase pequeña:** diagnósticos de restore por fase/código y checksum/manifiesto verificable para un formato, en la extensión de #76. No añadir aún select restore ni retries genéricos.
3. **F2:** perfil de memoria/latencia del flujo de biblioteca y batch de contadores en `LibraryScreenModel.kt`; medir invalidación/staleness.
4. **A:** preview explícito de dos entradas y selección de valores, reutilizando grupo/prioridad persistidos. Luego evaluar historial/undo y metadatos configurables.
5. **F3/B:** acotar pares ignorados y agregar cancelación cooperativa al scanner; después, fixture etiquetado y reporte de sugerencias. IA/wake lock y “apply all” quedan después de medir precisión y disponer de undo.
6. **F4/C/D:** streaming de creación compatible con el formato y con validación; después perfiles, diagnóstico/preflight, ETA y pausa/reanudación solo donde el destino lo garantice. Depende de #61/#41 y de medición en dispositivos.

Este orden empieza por cambios pequeños observables, pero no convierte objetivos de rendimiento del baseline en resultados: cada meta requiere datos medidos antes/después.

## Qué no tocar desde análisis estático

- **No reescribir `BackupCreator` ni transacciones de restore**: se pueden proponer sinks/batches, pero compatibilidad de backups, orden de registros, atomicidad, reanudación y recuperación ante corte requieren compilación, round-trip histórico y fault injection.
- **No activar IA/fuzzy ni auto-merge**: no hay calibración de score ni fixture real de falsos positivos; cambiar matching sin medir puede unir obras/ediciones distintas.
- **No incorporar wake locks, perfiles térmicos o alertas CPU**: disponibilidad y comportamiento de sensores, batería y foreground execution dependen de Android y del dispositivo.
- **No añadir paginación/cache a biblioteca ni hacer refactor SQL**: faltan query plans y mediciones con fixtures representativos; el baseline estático solo prueba trabajo eager O(N), no latencias/ANR.
- **No migrar jerarquía ni agregar historial de auditoría/undo persistente**: definir retención, restauración, ciclos y compatibilidad backup antes de schema changes.
- **No implementar ETA, “extremo” ni prometer CSV/JSON/XML de backup completo**: hacen falta throughput medido y contratos de esquema/loss mapping.

## Incógnitas y límites

- Los veredictos **AUSENTE** indican que no apareció una implementación en las rutas inspeccionadas; no son prueba formal de ausencia en cualquier módulo/flujo futuro.
- No se inspeccionaron issues online en esta tarea. Los estados #33/#58/#71/#74/#40/#76/#46/#61, comentarios y #155 son contexto proporcionado por el encargo; la evidencia de código es independiente.
- La rama exacta tiene dos líneas de cambio frente a `1866d8e`, ambas keys. El informe está amarrado a `921fd12`; un HEAD distinto exige revalidar citas.
- No se midieron RAM disponible, batería, temperatura, velocidad de red, duración, heap ni precisión. Nada en este informe demuestra rendimiento real a 20k/100k.
- Hay un `writeErrorLog()` usado por restore (`BackupRestorer.kt:63-70`); no se afirma aquí si el archivo se puede consultar/exportar como historial, solo que el código citado no constituye el historial preflight solicitado.
- Las fases de propuestas requieren decisiones sobre privacidad/logs, compatibilidad, esquema interoperable, retry/idempotencia, soporte de sensor y referencias merged antes de implementar.

## Resumen ejecutivo de estados

| Funcionalidad | Existe | Parcial | Ausente | No verificable en estático |
|---|---:|---:|---:|---:|
| A. Fusión/agrupación multi-fuente | 0 | 2 | 6 | 0 |
| B. Duplicados con IA | 0 | 3 | 6 | 0 |
| C. Perfiles export/import | 0 | 4 | 2 | 0 |
| D. Diagnóstico pre-restore | 0 | 1 | 4 | 0 |
| E. Fiabilidad backup | 0 | 3 | 2 | 0 |

Las cuentas resumen las filas de requisitos de cada sección; F valida cimientos previos y no es una nueva funcionalidad. “Parcial” no significa listo para escalar: identifica un componente existente con brechas explícitas.

## Resultado del refuerzo del scanner (2026-12-31, Jarvis)

La instancia codex encargada (`01a2ccc3…`) quedó inhabilitada por entregar solo progreso sin edición ni informe (protocolo de agentes, ver `reglas/REGLA-ISSUES-REPO-ORIGINAL-Y-AGENTES-2026-12-31.md`); Jarvis implementó directamente el cambio acotado y demostrable: en `LibraryDuplicateScanner.isGroupFullyIgnored` se eleva a lista previa `groupIds = entries.map { memberships[it.id] }` y el doble bucle usa `groupIds[i]/[j]` en vez de dos lookups por par (commit local `b45b52e` en rama `perf/duplicate-pair-ignore-set-2026-12-31`, apilada sobre la de keys; 1 fichero, +3/−2; sin push a ningún fork). Equivalencia: `memberships` es solo lectura durante el escaneo; claves legacy/v2 y condición sin cambios; no se parsean claves almacenadas. Verificación estática: diff revisado y casos de `LibraryDuplicateScannerTest` trazados a mano; sin compilación en este entorno (solo análisis estático). Reportado como comentario de extensión en el #74 del original. El resto de refuerzos mayores (rebuild de biblioteca, streaming de creación, restore por bloques, IA/fuzzy, perfiles y diagnóstico) quedan diferidos según «Qué no tocar desde análisis estático», a la espera de medición en dispositivo/CI capaz o de cambios triviales adicionales demostrables.

# Auditoría técnica y baseline de escala de ShinKu

**Fecha de auditoría:** 2026-12-31  
**Repositorio auditado:** `/data/user/0/ai.antialp/files/home/projects/ShinKu`  
**Alcance:** inspección de código, pruebas y documentos; sin cambios al clon.

## Estado y alcance

Se leyó primero `AGENTS.md` y `CONTRIBUTING.md` (convenciones del repo en inglés), además de `PROJECT_MEMORY.md` y `docs/project-review.md`, que `AGENTS.md` exige consultar. Estado observado: `main...origin/main`, árbol limpio; `HEAD=1866d8ef4f0e39140037dc8a71eabc68d727374b` (`1866d8e`, 2026-12-23, `docs(memory): record ShinKu 2.8.13-preview.1 release`); `origin` es `https://github.com/Harrys-HQ/ShinKu.git`. No había modificaciones ajenas sin commit. No se modificó ShinKu.

La inspección es del código en ese commit. La memoria histórica sirve como contexto y no sustituye las referencias al código actual. Citas abajo relativas a la raíz de ShinKu en formato `ruta:línea`.

## 1. Biblioteca a escala y rendimiento (#33)

### Ya resuelto

- Los grupos de fusión son persistidos; la membresía se resuelve por `manga_id` con índice y unicidad, y el repositorio expone `getGroupId`/`getMemberships` (`data/src/main/sqldelight/com/shinku/reader/data/merge_group.sq:18-44`, `data/src/main/java/com/shinku/reader/data/manga/MergeGroupRepositoryImpl.kt:13-24`). La consulta completa de membresías ordena por grupo/prioridad/ID (`merge_group.sq:43-44`).
- Hay helper único para contar una serie fusionada una vez: usa `HashSet` para los IDs de grupo; con `N` elementos y `G` membresías el filtro es O(N) promedio, memoria O(G) visto en grupos distintos (`domain/src/main/java/com/shinku/reader/domain/manga/model/MergeGroupDedup.kt:11-15`). La biblioteca lo usa y antes arma un mapa por ID para seleccionar miembro preferido (`app/src/main/java/com/shinku/reader/ui/library/LibraryScreenModel.kt:746-758`).
- `baseline-prof.txt` no existe bajo `app/src/main`; `macrobenchmark/README.md` lo presenta como destino y generador (`macrobenchmark/README.md:3-11`). Por tanto hay infraestructura de perfil, no un perfil de producción disponible en este clon.

### Huecos residuales con evidencia

- La grilla usa `items(items=items, contentType=...)`, pero no pasa `key` estable (`app/src/main/java/com/shinku/reader/presentation/library/components/LibraryCompactGrid.kt:31-34`, `LibraryComfortableGrid.kt:30-33`). Eso deja al lazy layout sin identidad explícita al reordenar/incrementar elementos. No prueba por sí solo una regresión visual, pero eleva trabajo/estado por posición.
- El flujo combinado de biblioteca vuelve a deduplicar/mapear y reconstruir `LibraryItem` para emisiones de membresía, preferencias, descarga y displays; si badge está activo pide datos de merged manga y consulta recuentos por elemento (`LibraryScreenModel.kt:739-778`). Los rows resultan perezosos al dibujar, pero el procesamiento de lista es eager O(N) por emisión y `getDownloadCount` se invoca en cada elemento. No es paginación de biblioteca en base de datos.
- Hay Paging en browse remoto (`BrowseSourceScreenModel.kt:212`, `PagingConfig(pageSize=25)`), que no implica paginación SQLDelight de la biblioteca local. El query `getLibraryManga` debe evaluarse junto a su mapper para planificar 100k, no inferirse como paginado.

### Rendimiento derivado

Modelo estático (no medición): en 20k/100k/500k miembros, dedupe común y reconstrucción por emisión hacen ~20k/100k/500k pasos O(N), más consultas/lookup de descargas asociados al estado de badge; el mapa `associateBy` y salida implican memoria O(N). La consulta `getMemberships` devuelve M filas (O(M) transferencia/materialización en Kotlin), aunque sus lecturas por ID están indexadas. Para evaluar N reales faltan mediciones en dispositivo y fixture local grande.

## 2. Fusión y jerarquía (#58, `parentId`)

- La jerarquía de categorías está limitada a un nivel: `setParent` exige padre raíz, rechaza auto-parent y rechaza asignar padre a una categoría con hijos; evita ciclos por construcción sin CTE recursiva (`data/src/main/sqldelight/com/shinku/reader/data/categories.sq:89-97`).
- `parent_id` tiene FK `ON DELETE SET NULL`, índice dedicado y trigger que despega hijos si se elimina categoría (`categories.sq:4-19`). La migración 47 añade columna e índice (`data/src/main/sqldelight/com/shinku/reader/migrations/47.sqm:1-5`).
- `getCategories` lista todas las categorías ordenadas (`categories.sq:38-45`); el UI filtra colecciones en memoria para mostrar hijas/raíces (`app/src/main/java/com/shinku/reader/ui/category/CategoryScreen.kt:83-86`). Sin profundidad configurable ni consulta recursiva. La búsqueda del padre y de hijos usa PK/índice; insertar/mover es constante más validaciones indexadas, y render/colección de categorías crece O(C), donde C es número de categorías.

**Riesgo a escala:** bajo frente a 100k mangas, porque la jerarquía indexa categorías, no miembros de biblioteca. Ciclos/profundidad arbitraria no son aceptados por el contrato actual. Añadir niveles requeriría definir manejo de ciclos y reemplazar el guard de un nivel por validación recursiva.

## 3. Duplicados (#71 y #74)

### Ya resuelto

- El escáner UI se despacha con `Dispatchers.Default` mediante `withContext` (`app/src/main/java/com/shinku/reader/ui/library/LibraryDuplicateScanner.kt:60-66`), no ejecuta el trabajo de CPU en el hilo llamador.
- El scanner agrupa en una pasada por título normalizado (`distinctBy(id)`, `groupBy(normalizeTitle(...))`) y ordena grupos/miembros (`LibraryDuplicateScanner.kt:87-115`); el substring matching antiguo no define el matching actual.
- `DuplicateTitles` normaliza NFKD, diacríticos, minúsculas, paréntesis/corchetes, tokens y sufijos de volumen; compara listas exactas de tokens y autores por intersección cuando existen (`domain/src/main/java/com/shinku/reader/domain/manga/model/DuplicateTitles.kt:16-21`, `24-56`, `78-99`, `110-113`). Está cubierto por pruebas con secuelas, volúmenes, español/diacríticos, japonés y títulos numéricos (`domain/src/test/java/com/shinku/reader/domain/manga/model/DuplicateTitlesTest.kt:8-117`).

### Huecos y falsos positivos/negativos conocidos por especificación de tests

- El scanner exacto por título tiene costo esperado O(N·L) de normalización/agrupación más sorting de cada grupo; no hace comparaciones por pares salvo `isGroupFullyIgnored`, que compara los pares de un grupo duplicado de tamaño K: O(K²) (`LibraryDuplicateScanner.kt:117-140`). En peor caso de un mismo título para N elementos son N(N−1)/2 pares. No hay buckets de autor/id para limitar ese caso.
- `normalizeTitle` solo trim/colapsa whitespace/lowercase, no quita diacríticos ni sufijos (`LibraryDuplicateScanner.kt:29-31`). El matching `DuplicateTitles` sí tiene reglas adicionales pero es otro camino; no asumir que la pantalla usa esas reglas.
- `DuplicateTitlesTest` documenta que “Naruto” vs “Naruto: Boruto”, “One Piece Party”, “Tokyo Ghoul:re” y “Berserk of Gluttony” no se marcan; que “Gantz 1/2”, `Berserk` con marca editorial y `Pokémon/Pokemon` sí se marcan (`DuplicateTitlesTest.kt:12-35`). Riesgo de falso positivo: eliminar el sufijo numérico final también hace que volúmenes/números distintos coincidan por diseño. Riesgo de falso negativo: igualdad exacta de tokens deja fuera alias, inversión de tokens, traducciones y typos; no hay matching fuzzy. Autor vacío permite coincidencia, autor presente incompatible la bloquea (`DuplicateTitles.kt:78-85`).
- No hay progreso/cancelación cooperativa dentro del loop sincrónico: `withContext` permite cancelar antes/después y durante suspensión, pero el cálculo CPU no llama `ensureActive` (`LibraryDuplicateScanner.kt:60-66`, `87-140`). En UI el costo puede seguir ocupando Default hasta terminar.

## 4. Backup, restore y export (#61, #40, #46, #76)

### Ya resuelto

- Restore usa `BackupProtoStream`: inspección y metadata procesan el payload desde `BufferedSource`, validan longitud individual máxima de 64 MiB, y `forEachManga` decodifica una entrada a la vez (`app/src/main/java/com/shinku/reader/data/backup/BackupProtoStream.kt:59-60`, `98-149`, `214-238`, `407-413`; `BackupDecoder.kt:51-99`). Esto reduce el heap frente a `decode()` que materializa el backup completo (`BackupDecoder.kt:26-47`). La retención de `deferredMergedMangas` aún crece con entradas de source merged (`BackupRestorer.kt:167-186`).
- El restore de cada manga es transaccional, incluyendo detalles y capítulos; no es una única transacción de 100k mangas (`app/src/main/java/com/shinku/reader/data/backup/restore/restorers/MangaRestorer.kt:71-107`). Los inserts/updates de capítulos de un manga se agrupan en llamadas DB, pero recorren la lista entera del manga en una transacción (`MangaRestorer.kt:180-211`, `239-257`).
- Restore emite progreso por manga/ajuste, verifica cancelación en el loop y captura error por manga para seguir (`BackupRestorer.kt:167-201`). El contador inicia como campo mutable y no se reinicia dentro de `restore`; confirmar reutilización de instancia antes de tratarlo como bug. Reintentos/reanudación persistente no se ven en este flujo.
- La validación de backup inspecciona en streaming y obtiene fuentes/tracker/resumen (`BackupFileValidator.kt:22-49`). El formato principal creado es protobuf serializado comprimido gzip con sufijo `.tachibk`, no `.bk.zip`; el creator escribe `ByteArray` íntegro antes de comprimir (`BackupCreator.kt:87-115`). La ruta general `BackupDecoder.decode` aún hace `readByteArray()` para todo el archivo y rechaza JSON como backup importable (`BackupDecoder.kt:26-47`).
- `#76` compatibilidad SY de categorías se implementa en decoder (`BackupProtoStream.kt:333-386`); `#74` es `DuplicateTitles`; `#71` es scanner single-pass/off-thread, según memoria del repo (`PROJECT_MEMORY.md:27-34`, `49`).

### Brechas residuales y límites

- Creación: se materializan mangas, capítulos por manga y toda la estructura `Backup`, luego protobuf completo `ByteArray` y finalmente gzip; heap peak escala O(B) sin comprimir más objetos de dominio (`BackupCreator.kt:80-110`; `MangaBackupCreator.kt:37-43`, `73-84`). Es el hueco más claro para OOM #40 en backups grandes, aunque no demuestra un fallo reproducido en este HEAD.
- Restore por streaming acota payload completo pero cada mensaje Manga se lee a `ByteArray` y decodifica completo; mensaje individual puede alcanzar 64 MiB (`BackupProtoStream.kt:214-238`, `402-413`). No hay checksum explícito en el código revisado. Gzip puede detectar corrupción de stream al leer, pero no es checksum de aplicación/identidad autenticada.
- `restoreSingleManga` se transacciona por manga (atómico local), sin checkpoint durable por lote ni reanudación; una interrupción deja mangas anteriores persistidos y los posteriores pendientes. Progreso en pantalla no equivale a progreso reanudable. La validación hace una pasada streaming y restore vuelve a abrir el stream para otra pasada (`BackupDecoder.kt:53-99`, `BackupRestorer.kt:74-80`, `167-186`).
- La solicitud #61 según memoria sigue abierta y necesita definir fork Usagi/esquema/fixtures; las rutas de export actuales observadas cubren backup protobuf y export CSV de biblioteca (`app/src/main/java/com/shinku/reader/data/export/LibraryExporter.kt:17-35`) y PDF de capítulo (`ChapterPdfExporter.kt:44-68`). No hallé `.bk.zip` en la ruta de backup ni importación JSON. No inferir formato objetivo de #61 sin su contrato.
- Memoria del proyecto registra #46 como cerrado `Not planned` el 7 de diciembre por falta del Tecno/backup original, con speedup previo de restore; no debe reproponerse como incidencia abierta (`PROJECT_MEMORY.md:63`). La auditoría actual no reproduce el stall.

## Baseline medible

### Constantes reales observadas

| Elemento | Valor | Evidencia |
|---|---:|---|
| Paging remoto de browse | 25 por página | `app/src/main/java/com/shinku/reader/ui/browse/source/browse/BrowseSourceScreenModel.kt:212` |
| Payload protobuf por mensaje | 64 MiB máximo | `app/src/main/java/com/shinku/reader/data/backup/BackupProtoStream.kt:59-60`, `407-413` |
| Backups automáticos retenidos | 4 | `app/src/main/java/com/shinku/reader/data/backup/create/BackupCreator.kt:176-179`, `119-123` |
| Splash máximo | 5000 ms | `app/src/main/java/com/shinku/reader/ui/main/MainActivity.kt:527` |
| Fetcher Coil | IO limitado 32; decoder 4 si low-RAM, 12 normal | `app/src/main/java/com/shinku/reader/App.kt:278-279` |
| Grupos fusión | sin batch; query completa de membresías | `data/src/main/sqldelight/com/shinku/reader/data/merge_group.sq:43-44` |
| Restore | sin tamaño de batch de mangas; una transacción por manga | `MangaRestorer.kt:71-107` |

No se encontró límite de heap de aplicación definido por código ni timeout global de restore. El máximo 64 MiB es límite de mensaje protobuf, no límite total de archivo/heap.

### Inventario de pruebas ejecutables (fuentes presentes)

Conteo de archivos `*Test.kt`, no conteo de métodos ni de casos exitosos: `app/src/test/java/com/shinku/reader` 45; `app/src/androidTest/java/com/shinku/reader` 15; `domain/src/test/java/com/shinku/reader` 15; `data/src/test/java/com/shinku/reader` 1. Relevantes:

- Fusión: `app/src/androidTest/java/com/shinku/reader/data/manga/MergeGroupRepositoryTest.kt` (1 archivo), `domain/src/test/java/com/shinku/reader/domain/manga/model/MergeGroupDedupTest.kt` (1), `domain/.../interactor/GroupMangaTest.kt` (1).
- Duplicados: `app/src/test/java/com/shinku/reader/ui/library/LibraryDuplicateScannerTest.kt` (1), `app/src/androidTest/java/com/shinku/reader/ui/library/LibraryDuplicateScanDeviceTest.kt` (1), `domain/src/test/java/com/shinku/reader/domain/manga/model/DuplicateTitlesTest.kt` (1), `domain/.../interactor/GetDuplicateLibraryMangaTest.kt` (1).
- Backup: `app/src/test/java/com/shinku/reader/data/backup/BackupContentsSummaryTest.kt`, `BackupProtoStreamTest.kt`, `CategoryUpdateCadenceTest.kt`; `app/src/androidTest/java/com/shinku/reader/data/backup/ExtensionRepoRestoreTest.kt`.

### Macrobenchmark y resultados existentes

`macrobenchmark` trae 12 escenarios de startup: cold/warm/hot × cuatro modos (None, perfil desactivado, perfil requerido, Full), 10 iteraciones (`StartupBenchmark.kt:33-89`). Reader benchmark requiere fixture por argumentos y mide frame timing + max memory en 5 iteraciones (`ReaderBenchmark.kt:23-64`). Perfil de startup recorre biblioteca/scroll, Updates, History, Browse, More y Settings (`BaselineProfileGenerator.kt:13-45`). No hay benchmark de 20k+ biblioteca ni backup.

El único artefacto identificado en `docs/benchmarks` es `discover-2026-11-03.json` (fecha en nombre; catálogo real, scope excluye DB, imágenes, AI, feeds/UI, declarado en el propio JSON). Ocho muestras old/new: first response 144–738 ms; top sources 734–1472 ms; all sources 1256–2181 ms; old peak requests 6/per-source 3, new 4/per-source 2. Los resultados nuevos registran 3/4 fallos HTTP en algunas corridas; muestras con 12 éxitos/0 fallos también existen. Por ello no atribuir causalidad ni comparar como benchmark controlado. No son resultados de biblioteca ni backup. `docs/discover-device-benchmark.md` describe el dispositivo/método y límites, pero no aporta resultados de los subsistemas aquí auditados.

### Intento acotado de ejecución

Se inspeccionó configuración: sabores `fdroid` y `dev`, build types debug/release/releaseTest/benchmark (`app/build.gradle.kts:77-123`); benchmark module selecciona `dev` (`macrobenchmark/build.gradle.kts:8-23`). Único intento: `timeout 600 ./gradlew --offline :domain:testDebugUnitTest --console=plain`. El wrapper informó que descargaba `https://services.gradle.org/distributions/gradle-8.14.3-bin.zip` pese a `--offline` (alcanzó ~50% en ~30 s); se interrumpió para no continuar una descarga grande no declarada. No hubo resultado de tests ni error final del toolchain; el bloqueo fue distribución Gradle ausente en caché, no evidencia de fallo de código. No se instaló SDK ni dependencias.

## Modelo estático de escala (no medición)

Supuesto de una fila por entrada favorita, sin explosión de capítulos ni grupos enormes:

| N entradas | Escaneo/grilla O(N) por emisión | Memoria temporal O(N) | Comparaciones pares scanner si todos comparten título |
|---:|---:|---:|---:|
| 20 000 | ~20 000 visitas | proporcional a 20k rows/map/output | 199 990 000 |
| 100 000 | ~100 000 visitas | proporcional a 100k rows/map/output | 4 999 950 000 |
| 500 000 | ~500 000 visitas | proporcional a 500k rows/map/output | 124 999 750 000 |

El último escenario es el peor caso artificial de `isGroupFullyIgnored`; el agrupamiento común no hace pares. El modelo no expresa milisegundos, ANR ni MB sin dispositivo, heap disponible, datos/covers y medición.

## Plan priorizado

### YA RESUELTO — no reproponer

1. Persistencia de merge groups y lookups por ID con índices/unicidad; helper central de dedupe.
2. Duplicados ya fuera de UI thread y scanner por agrupación single-pass; eliminación del substring matching antiguo.
3. Lectura protobuf para validación/restore por streaming con cota por mensaje y compatibilidad SY #76.
4. Jerarquía de categorías a un nivel, guardada contra ciclos y con índice de padre.

### Top 5: mejoras nuevas / huecos reales

| # | Impacto / esfuerzo / riesgo | Evidencia y cambio concreto | Objetivo verificable a 100k (meta propuesta, no baseline) | Riesgo y pruebas |
|---:|---|---|---|---|
| 1 | Alto / bajo / bajo | Dar `key={libraryItem.libraryManga.id}` a grillas compacta/cómoda (`LibraryCompactGrid.kt:31-34`, `LibraryComfortableGrid.kt:30-33`). Revisar estabilidad en agrupación y cambios de orden. | Cero identidad por índice; caída ≥20% de recomposiciones/frames lentos en scroll seeded 100k vs baseline, sin aumentar memoria >5%. | Riesgo de clave duplicada si un bug de agrupación entrega IDs repetidos; tests Compose con reorder/insert/delete y macrobenchmark seeded scroll. |
| 2 | Alto / medio / bajo | Añadir índice de `manga_id` ya está hecho; evitar reconstrucción completa redundante por emisiones: reutilizar mapas/valores derivados por versión y llevar recuentos de descarga a query batch si datos lo permiten (`LibraryScreenModel.kt:739-778`). | Cambio de categoría/preferencia procesa 100k en <250 ms p95 en dispositivo de referencia; allocations transitorias <25% menos. | Riesgo de estado stale; test de invalidez por DB/cache/membership, perf test N=20k/100k/500k. |
| 3 | Alto / medio / medio | Crear buckets por clave normalizada (más opcional autor) y deduplicar pares ignorados dentro de grupo sin nested pairs (`LibraryDuplicateScanner.kt:117-140`). Mantener `DuplicateTitles` como criterio exacto; fuzzy aparte y opt-in. | 100k únicos: <1 s en dispositivo de referencia; caso 100k mismo título acotado <2 s y sin crecimiento cuadrático; cancelación visible <250 ms. | Puede cambiar cobertura de pair ignores. Property tests de equivalencia, falsos +/- corpus, cancellation/progress tests y benchmark JVM/device. |
| 4 | Alto / alto / medio | Reescribir creación backup como encoder por registros a sink gzip (manga/chapter streaming), conservando schema/orden; evitar `Backup` entero + ByteArray (`BackupCreator.kt:80-110`, `MangaBackupCreator.kt:37-43`). | 100k mangas: heap extra p95 <256 MiB, sin OOM; archivos válidos y tiempo no peor >10% en fixture. | Compatibilidad byte/schema y fallos a mitad de escritura; round-trip fixtures viejos/nuevos, cancelación, archivo truncado, golden format, medida de heap. |
| 5 | Medio-alto / alto / medio | Restore por lotes transaccionales configurables (p.ej. 250 mangas) con checkpoint de entrada y resumen de errores; conservar stream y atomicidad por bloque (`BackupRestorer.kt:167-201`, `MangaRestorer.kt:71-107`). | 100k: progreso sin congelación >1 s, reinicio reanuda con ≤250 mangas repetidas, no perder manga ya confirmada; comparar duración/heap. | Efectos parciales y merge references; tests de crash/cancel entre bloques, idempotencia, rollback, compatibilidad de sync y benchmarks con backups representativos. |

Objetivo de baseline-profile queda como quick win de medición posterior: regenerar `baseline-prof.txt` con journeys actuales, comprobar que el artefacto aparece y medir startup/scroll; no afirmar una ganancia sin macrobenchmark pareado. El perfil existente del generador es funcional, pero el archivo de producción falta.

### Fases recomendadas y criterios de parada

1. **Fase 0, instrumentar:** obtener fixture reproducible 20k/100k/500k; medir p50/p95 de carga, scroll frame jank, allocations/heap y operaciones SQL; medir backup create/restore. Guardar modelo/dispositivo/commit. Si la fixture no representa colecciones reales, detener y acordarla antes de cambiar arquitectura.
2. **Fase 1, bajo riesgo:** claves Compose y baseline profile; añadir macrobenchmark seeded de biblioteca. Parar si p95/jank no mejora o memoria sube >5%; conservar solo cambios con resultado reproducible.
3. **Fase 2, consultas/duplicados:** batch de contadores y scanner de peor caso con cancelación. Parar si corpus de falsos positivos/negativos retrocede o p95 100k no mejora.
4. **Fase 3, backup:** streaming creator, luego restore con bloques/checkpoint. No migrar hasta round-trip de fixtures `.tachibk` históricos y fault injection; parar ante incompatibilidad de schema o pérdida de progreso.
5. **Cierre:** repetir las mismas pruebas y escenarios en dispositivo idéntico, dos o más corridas; reportar mediana/p95 y heap. Separar resultados de laboratorio de benchmarks de catálogo/network.

## Conclusión

El soporte estructural para grupos, un nivel jerárquico y lectura de backup ya es razonable. El límite de escala visible está en trabajo eager O(N) por emisión/render de la biblioteca, falta de keys estables explícitas, peor caso O(K²) de pares ignorados y backup creator que retiene el grafo más una codificación completa. No existe medición de esos caminos a 20k/100k/500k en este checkout; todos los objetivos arriba son metas propuestas y requieren benchmark controlado.

## Nota de entorno (2026-12-31, Jarvis)

Este dispositivo (entorno AntiGem con recursos limitados) **solo admite análisis estático**: no tiene capacidad para ejecutar entornos completos de aplicaciones ni builds de apps tipo Gradle/Android. Por tanto, el intento acotado de ejecución registrado en la sección de baseline no debió plantearse como vía disponible aquí y **no se repetirá** en este entorno. La baseline válida en este dispositivo es la de este informe: citas de código, constantes reales, inventario de tests/benchmarks y modelo estático de escala etiquetado como derivado. Toda medición ejecutable 20k/100k/500k (Fase 0 del plan) queda para un dispositivo o CI con capacidad, ejecutando el protocolo de escenarios descrito, y sus resultados se citarán con modelo, dispositivo y commit.

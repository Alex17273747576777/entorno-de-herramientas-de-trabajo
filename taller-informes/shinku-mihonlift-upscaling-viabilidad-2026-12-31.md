# Viabilidad estática de MihonLift para ShinKu y cierre de pendientes Psydoku

**Fecha de corte:** 2026-12-31. **Repositorio local ShinKu:** `~/projects/ShinKu`, `HEAD=b45b52e5172d7705a28a3463fddc3eb25ad8b4a1` (el hash difiere del HEAD de la auditoría baseline). **Método:** lectura estática local y GitHub API/`gh` solo lectura. No se ejecutaron Gradle, builds, pruebas, instalaciones ni descargas de toolchain o modelos. No se abrió issue ni comentario. No se usó Codeberg. Las referencias son evidencia de alcance y licencias; no se reutilizan código, assets, modelos, textos ni diseños.

## 1. Inventario de MihonLift

### 1.1 Repo y diferencia entre anuncio, árbol y release

GitHub API confirma `AlexZorzi/MihonLift`, rama `main`, licencia del repo Apache-2.0 y último push observado `2026-12-10T07:16:55Z`. README describe una app auxiliar que procesa capítulos ya descargados de Mihon/forks, respalda originales y reemplaza imágenes in-place. No es un módulo de lector que ShinKu pueda habilitar por una dependencia ligera.

La separación de evidencia importa:

| Capa | Evidencia observada | Qué acredita |
|---|---|---|
| README de `main` | Real-CUGAN SE incluido; Real-CUGAN Pro, Real-ESRGAN animevideov3, SPAN NomosUni, waifu2x CUnet, MangaJaNai e IllustrationJaNai se obtienen desde Models. Por serie y páginas a color se puede elegir modelo; preview y engine test se anuncian. | Afirmaciones del proyecto, no ejecución verificada aquí. |
| Árbol de `main` | `app/src/main/assets/realcugan-models/*.{bin,param}`, `litert-models/*.tflite`, `qnn-models/*.dlc`, manifests, `model-catalog.json`; aparecen `engine/`, `ModelStore.kt`, `PageUpscaler.kt`, UI de comparación y prueba, backends NCNN/LiteRT/QNN. | Modelo Real-CUGAN SE y estructura de implementación realmente versionados en el árbol. Los otros modelos están representados en el catálogo/runtime, pero sus packs externos no son todos archivos fuente de `main`. |
| Releases de modelos | `models-v1` y `models-v2` son prereleases separados. `models-v2` expone vía API `catalog.json` (22,593 B), `int8-check.md` (421 B) y packs ZIP con nombres/tamaños listados debajo. | Assets publicados y tamaño comprimido de cada archivo; no descargados ni abiertos. El catálogo publica tamaños descomprimidos, rutas internas y SHA-256. |
| Release de la app | `v1.0.2` tiene `MihonLift-1.0.2.apk` (227,985,434 B) y checksum (86 B); `v1.0.0` y `v1.0.1` también publican APKs grandes. | APK real en la release; no se descargó ni inspeccionó. No confundir APK con pack de modelo. |

### 1.2 Modelos, uso, runtimes y tamaño de packs publicados

Los tamaños de la tabla son bytes del ZIP de `models-v2` informados por GitHub API. Un pack inexistente se marca `—`; no se infiere soporte. Los pesos internos se declaran en `catalog.json`, pero no se expandieron ZIPs. En el catálogo constan nombres exactos de archivos internos, SHA-256 y total `unpacked`; los valores agregados abajo evitan reproducir centenares de hashes/rutas. Algunos nombres y escalas salen de README y `models`-branch README, no de medición propia.

| Modelo / tarea anunciada | Runtime y delegado declarado | Pack GPU Vulkan (bytes) | Qualcomm NPU QNN FP16 / INT8 (bytes) | LiteRT NPU (bytes) | Licencia declarada del modelo | Estado / observación |
|---|---|---:|---:|---:|---|---|
| Real-CUGAN SE, 2x, varios niveles de denoise | NCNN/Vulkan GPU; LiteRT y QNN existen como formatos para NPU. README dice que SE es el modelo integrado. CPU fallback de la app. | incluido en APK, no pack `models-v2` | `realcugan-se-qualcomm-int8.zip` 7,558,292 / — | modelos TFLite incorporados | MIT | En árbol: 5 variantes NCNN `.bin` de 2,573,648 B cada una más `.param` de 4,761 B; 5 `.tflite` de 2,595,728 B; 5 `.dlc` de 2,662,544 B. Pack INT8 está en release. |
| Real-CUGAN Pro, 2x / 3x | NCNN/Vulkan, QNN Qualcomm, LiteRT; CPU último recurso | 15,482,772 | 15,986,618 / 9,075,126 | 15,585,794 | MIT | Anunciado en README; pack en release, no pesos normales en `main`. |
| Real-ESRGAN animevideov3, 2x / 3x / 4x; README resume 2x | NCNN/Vulkan, QNN, LiteRT | 3,752,413 | 1,295,692 / 746,222 | 1,267,532 | BSD-3-Clause | Pack publicado. En el README de `models` branch, Qualcomm declara 2x FP16 e INT8, LiteRT 2x; GPU incluye escalas 2x–4x. |
| SPAN NomosUni, 2x | NCNN/Vulkan, QNN, LiteRT | 1,650,482 | 898,880 / 553,546 | 842,432 | CC BY 4.0 | Pack publicado; orientado a super-resolution general, README lo incluye entre modelos elegibles. |
| waifu2x CUnet, 2x | NCNN/Vulkan GPU; no NPU reportada | 25,020,155 | — | — | MIT | Pack GPU publicado. |
| MangaJaNai V1, manga monocromo, 2x y variantes por altura de página | NCNN/Vulkan, QNN, LiteRT (experimental en MediaTek/Tensor/Exynos) | 234,760,359 | 242,407,390 / 131,373,852 | 236,174,786 | CC BY-NC 4.0 | Pack muy grande; siete perfiles 1200p–2048p según README de `models` branch. Uso no comercial únicamente. |
| IllustrationJaNai V3 denoise, páginas color | SPAN S 2x; NCNN/Vulkan, QNN, LiteRT (LiteRT experimental fuera de Qualcomm) | 831,320 | 896,214 / 550,688 | 843,962 | CC BY-NC 4.0 | Pack publicado; README dice variante denoise para color. No comercial únicamente. |
| IllustrationJaNai V3 detail, páginas color | SPAN S 2x; NCNN/Vulkan, QNN, LiteRT (LiteRT experimental fuera de Qualcomm) | 831,308 | 896,212 / 550,686 | 843,960 | CC BY-NC 4.0 | Pack publicado; README dice variante de detalle para color. No comercial únicamente. |

Los tamaños GPU/FP16/INT8/LiteRT de tabla pertenecen a releases `models-v2`; `models-v1` también publica catálogos y packs (sin INT8 general). El catálogo público de `main` incorpora metadata de `models-v1`. La release `models-v2` declara que INT8 se comparó con FP16 en emulador HTP, peor de dos tiles, mínimo 25 dB; resultados por modelo publicados en notas (por ejemplo MangaJaNai 1200p: 27.8 dB). Es una comprobación de conversión, no benchmark de consumo, temperatura o calidad en lector.

### 1.3 Licencias, dependencias y bloqueos de redistribución

| Componente | Evidencia de licencia | Consecuencia para ShinKu |
|---|---|---|
| Código MihonLift y porciones portadas de `mihon_img_upscale` | `LICENSE`/`NOTICE`: Apache-2.0; proyecto fuente también Apache-2.0. | La licencia del repo no da licencia única a todos los componentes/models. El diseño debe ser independiente y el uso de código está fuera de esta propuesta. |
| NCNN | `NOTICE`: BSD-3-Clause. | Licencia permisiva, pero requiere decidir integración/paquete y superficie nativa. |
| LiteRT C API | `NOTICE`: Apache-2.0. | Permisiva; formatos TFLite no eliminan el coste de runtime. |
| Real-CUGAN SE/Pro y waifu2x CUnet | `NOTICE` y `models` README: MIT. | Modelo con licencia declarada permisiva. |
| Real-ESRGAN animevideov3 | `NOTICE`/`models` README: BSD-3-Clause. | Permisiva, con obligaciones de atribución/licencia. |
| SPAN NomosUni | `NOTICE`/`models` README: CC BY 4.0. | Atribución requerida y términos de licencia del modelo distintos de los del repo. |
| MangaJaNai e IllustrationJaNai | `NOTICE`, catálogo y `models` README: CC BY-NC 4.0, explícitamente solo uso no comercial. | **Bloqueante para integrarlos/redistribuirlos en ShinKu sin resolver compatibilidad con distribución y uso comercial.** Solo se documentan aquí. |
| SDK Qualcomm AI Runtime y Samsung Exynos AI LiteCore/adaptadores | `NOTICE`: propietarios, no cubiertos por Apache-2.0; README indica inyección privada/por CI. | Bloqueante práctico para una ruta universal/reproducible. No incluir ni depender de binarios vendor sin su licencia y distribución autorizada. |
| Runtime CPU, OpenCL/Vulkan | README declara CPU fallback y GPU Vulkan; releases describen backends. | CPU puede ser muy lento según README. No se desprende ruta de bajo coste garantizado. |

El `models` branch README es la fuente visible de atribución y licencia por modelo; no vi un fichero de licencia independiente por cada modelo en el subconjunto de rutas expuesto. Eso no suple auditoría de licencias aguas arriba, datasets de entrenamiento ni obligaciones del pack completo. `NOTICE` dice expresamente que cada componente conserva su licencia. Antes de cualquier inclusión de pesos debe revisarse evidencia de licencia por peso/versión y compatibilidad de distribución. Los dos modelos CC BY-NC son excluibles del piloto, pero ello no despeja por sí solo licencias y condiciones de los demás pesos/runtime.

### 1.4 Pipeline, requisitos y coste reportado

- README afirma operación offline para procesamiento: usuario elige carpeta de Mihon, la app detecta capítulos descargados, procesa cada página y escribe in-place; conserva originals bajo `MihonLift-originals/`. El flujo es biblioteca descargada, no una transformación transparente de página online del lector ShinKu.
- README anuncia selector de modelo por manga y modelo separado para páginas color, proceso automático de nuevas descargas en background, notificación de progreso, comparación live antes/después (incluso durante procesamiento) y engine test. README, no verificación funcional independiente.
- El árbol incluye `storage/LibraryScanner.kt`, `ChapterIo.kt`, `ImageFiles.kt`, `engine/PageUpscaler.kt`, `UpscaleEngine.kt`, `ModelStore.kt`, `ui/compare/CompareScreen.kt`, `EngineTestScreen.kt`, `model-catalog.json`, manifests y backends. El catálogo y manifests distinguen modelos soportados/instalados. La presencia no prueba rendimiento ni robustez.
- Requisitos declarados: Android 10+ (minSdk 29 en build file); cualquier teléfono con fallback CPU, GPU Vulkan cuando no hay NPU elegible; 64-bit arm64 para NPU; Qualcomm Snapdragon con Hexagon v69–v85 (Snapdragon 8 Gen 1+), MediaTek reciente con LiteRT NeuroPilot, Tensor G3+ (Pixel 8+) y Exynos 2500/2600. El README solo marca como probado físicamente Snapdragon 8 Elite Gen 5; los demás NPU están sin prueba física indicada. LiteRT para MangaJaNai/IllustrationJaNai se califica experimental en esos fabricantes.
- Coste medido por el propio README, no reproducido: página de 1080×1558 a 2160×3116 con Real-CUGAN SE 2x Conservative: **1.15 s NPU** frente a **3.17 s GPU Vulkan FP16 con tiles de 128 px** en POCO F9 Ultra/Snapdragon 8 Elite Gen 5. README extrapola 20 páginas a ~23 s NPU/~1 minuto GPU. CPU se califica “very slow”; no hay número CPU.
- Coste térmico/batería: **sin mediciones documentadas** en README, releases o árbol consultado. La evidencia de segundos por página y lotes de 20 páginas implica cómputo sostenido con uso de NPU/GPU y, en fallback CPU, más tiempo; cualitativamente cabe esperar más batería y calor cuanto más páginas se procesen. No hay base estática para prometer cuánto, un límite térmico, sostenibilidad de sesión o rendimiento sostenido tras throttling.
- `v1.0.2` APK de ~228 MB evidencia de forma concreta que empaquetar el sistema completo es pesado. Modelos descargables por perfil evitan meter todos los packs en app, pero añaden almacenamiento, descarga/actualización e integridad/rollback.

## 2. Mapa estático de integración en ShinKu

### 2.1 Checkout y camino de páginas

El checkout consultado es `b45b52e5172d7705a28a3463fddc3eb25ad8b4a1`; estado limpio al inspeccionar. La auditoría de escala adjunta observó otro HEAD (`1866d8e...`), así que las referencias locales de este informe son del checkout actual indicado arriba.

| Camino / extensión | Citas de este checkout | Implicación de diseño |
|---|---|---|
| Páginas remotas y scheduling | `app/src/main/java/com/shinku/reader/ui/reader/loader/HttpPageLoader.kt:43-67, 85-110, 189-216`: cola priorizada, `readerThreads`, preload dinámico; `canLoadAhead`, `performanceMode`, low-RAM intervienen en tamaño. | No meter inferencia pesada en el loader ni multiplicarla por hilos/preload. Si existe una mejora experimental, el punto de control debería ocurrir después de obtener la página, con concurrencia acotada y cancelación alineada al lifecycle. |
| Páginas descargadas | `.../loader/DownloadPageLoader.kt:34-68`: resuelve archive o directorio; páginas de directorio exponen `contentResolver.openInputStream`. | Hay dos fuentes locales; una ruta que solo asuma `File` rompe SAF/UniFile y archives. |
| CBZ/archives | `.../loader/ArchivePageLoader.kt:26-58, 65-112`: lectura directa por entrada o `CACHE_TO_DISK`; alternativa `LOAD_INTO_MEMORY` conserva `ByteArray` diferidos por página. | No duplicar capítulo ni todas sus páginas en heap. Integrar solo sobre buffer/página renderizada o una caché explícita acotada; evitar mutar archivos originales in-place. |
| Selección de vista y decode | `.../viewer/ReaderPageImageView.kt:469-518`: `BitmapDrawable` directo; `BufferedSource` usa SSIV para ruta común y Coil para low-res o long-strip por excepción; petición deshabilita memory/disk cache, pide tamaño del view y marca `allowUpscaling(aiUpscaling)`. | El punto natural de experimento de imagen es Coil/decode/render de página, con la distinción SSIV vs Coil; procesar a resolución completa puede romper tile/subsampling y superar memoria. No sustituir silenciosamente ambas rutas sin validar. |
| Decodificador | `app/src/main/java/com/shinku/reader/data/coil/TachiyomiImageDecoder.kt:54-98`: abre source, determina tamaño de destino y `sampleSize`, decodifica y puede promover a hardware bitmap. | Reescalar antes de decodificar cambia el target/memoria; un bitmap hardware no sirve a ciertas operaciones CPU y puede requerir copia ARGB_8888. Un decoder no puede asumir bitmap mutable/software. |
| Interceptor existente | `app/src/main/java/com/shinku/reader/data/coil/UpscalingInterceptor.kt:20-55, 58-99`: switch global; solo requests marcadas; excluye `MangaCover`, `Manga`, `PagePreview`; aplica escalado matricial + unsharp mask a bitmaps pequeños en `Dispatchers.Default`. | ShinKu ya tiene upscaling de imagen, pero no inferencia de modelo. No agregar un segundo interceptor de forma solapada ni eliminar salvaguardas. Un runtime AI sería sustitución/estrategia del tramo de mejora, no una característica “desde cero”. |
| Cache de transformaciones de lector | `app/src/main/java/com/shinku/reader/ui/reader/viewer/ReaderTransformCache.kt:7-15, 23-53, 56-70`: LRU thread-safe, max bytes derivado de heap/16 y acotado 4–24 MiB, key con capítulo/página/tag. | Cache existente es para buffers de transformaciones, no salida de AI ni modelos. Se debe presupuestar aparte y versionar la key por nivel/modelo/escala. |
| Dependencias | `app/build.gradle.kts:262-268`: Coil BOM/bundle, SubsamplingScaleImageView y `image.decoder`; no hay TFLite/NCNN/QNN evidenciado en esta sección. | Requiere evaluar runtime/nativo/ABI y licencias como dependencia nueva; no es un toggle que la infraestructura actual active. |

### 2.2 Ajustes y límites existentes

- Ajustes visibles actuales: `ReadingModePage.kt:91-96` zoom start; `:140` y `:232,290` crop borders por modo; zoom/pan con SubsamplingScaleImageView (`ReaderPageImageView.kt:219-239, 433-455`). El zoom es render/escala de vista, no super-resolution.
- El flag global `aiUpscaling` selecciona la ruta de bajo-res a Coil en `ReaderPageImageView.kt:475-516`; no tiene selector de modelo/runtime en el pipeline citado. `UpscalingInterceptor.kt` ejecuta una transformación Android Bitmap, no modelo ML.
- `App.kt:265-279` configura Coil: cache de memoria 25% de memoria disponible del contexto en low-RAM, 40% normal; RGB565 en low-RAM; fetcher paralelismo 32; decoder paralelismo 4 low-RAM/12 normal. Esto no es un presupuesto libre para un tensor/bitmap adicional.
- La solicitud da **512 MiB** como contexto de memoria de auditoría; la auditoría baseline adjunta precisa que no encontró un límite de heap de aplicación definido por código. Por ello 512 MiB no se presenta como contrato universal ni límite de ShinKu. En imágenes RGBA el bitmap crece con ancho×alto×4 y una salida 2x cuadruplica píxeles frente a entrada; puede coexistir con entrada, output, workspaces y preview, además de caches. Hace falta medir heap y memoria nativa en dispositivo antes de fijar un presupuesto.
- No tocar para un spike: loaders/contrato de `PageLoader`, comportamiento de archivos descargados, decode por regiones/tile de SSIV, formatos/SAF/archive ni rutas de preview/cover. Deben mantenerse intactas en una primera comparación; un modelo externo tendría que operar solo en copia/bitmap elegible, preservar cancelación y fallback a imagen original.

## 3. Veredicto por ruta

| Ruta | Veredicto | Motivo y coste cualitativo |
|---|---|---|
| Incluir MihonLift o copiar su app/pipeline/modelos tal cual | **Descartar** | App de biblioteca separada que modifica archivos descargados in-place, mientras ShinKu dibuja páginas desde loaders/streams y tiene mecanismo propio. Incompatibilidad de arquitectura, tamaño APK y licencias heterogéneas. No se reutiliza código/assets. |
| Integrar ahora un motor AI en tiempo real con uno de sus modelos | **Diferir; no elegible para triage de implementación** | Aunque hay opciones permisivas (Real-CUGAN MIT, Real-ESRGAN BSD-3, SPAN CC BY), quedan runtime/ABI, modelo exacto y redistribución por resolver; dos líneas de modelo son NC, SDK vendor es propietario; no existe medición de heap, calor o batería en ShinKu. Riesgo térmico/batería cualitativamente medio-alto en procesamiento sostenido, particularmente CPU; el README evidencia 1.15 s NPU y 3.17 s GPU/page solo en un teléfono de gama alta. |
| Evaluar control de calidad/override/caché para el upscaler existente | **Ya cubierto por #116 (planned)** | #116 documenta los niveles, override por manga y caché byte-bounded sobre `UpscalingInterceptor`; no abrir otro issue ni reemplazar su alcance por MihonLift. #19 registra jitter de upscaling y justifica la puerta de performance. |
| Documentar el inventario, runtime y bloqueos para que #116 tenga contexto futuro | **Viable como spike documental; realizado en este informe** | No cambia producto ni duplica issue. La posible mejora de calidad requiere una decisión de modelos separada cuando existan datos de licencias/benchmarks. |

## 4. Borrador de cierre/diferimiento (ENGLISH, no issue opened)

This is a proposed triage note for the MihonLift-derived integration route. It should be attached to an existing discussion only if maintainers want the record; no issue or comment has been submitted. It does not replace #116, which already covers the current upscaler's levels, per-manga override, and bounded cache and is marked planned.

### Title

`docs(reader): defer MihonLift model integration pending licensing and device benchmarks`

### Describe your suggested feature

Close the MihonLift model-integration route as deferred for now. ShinKu already has a page upscaler and planned follow-up #116 for quality levels, per-manga control, and a byte-bounded cache. MihonLift demonstrates a separate offline workflow and several model/runtime combinations, but this static review does not establish a model set that ShinKu can safely redistribute and support across its reader pipeline.

This decision does not close or supersede #116. It records why adding an AI inference backend or model catalogue is not ready for implementation triage.

### Technical proposal and steps

1. Keep #116 as the implementation track for controls and resource bounds around ShinKu's existing image transform. Do not create a duplicate upscaling-controls issue.
2. Defer any MihonLift-style model/runtime integration. Do not add model downloads, native runtimes, or model files in this phase.
3. Reopen the integration question only after a separate evidence packet contains: per-model and dataset provenance/licence review; intended redistribution and commercial-use decision; supported runtime/ABI matrix; model-pack and installed-size budget; and reproducible device measurements.
4. If those gates pass, design a ShinKu-owned page strategy that operates on an eligible reader page copy, preserves the original source, leaves cover/preview paths untouched, respects cancellation and low-RAM limits, and falls back to the current image path on unsupported hardware or errors.
5. Benchmark against the current transform on the same low-RAM and capable devices. Include tiled/subsampled pages, chapter navigation, thermal soak, battery delta, peak Java/native memory, and cold/warm model startup. Do not use MihonLift's single-device timings as ShinKu results.

### Risks and mitigation

- **Model and dataset terms:** MihonLift declares MIT (Real-CUGAN/waifu2x), BSD-3-Clause (Real-ESRGAN), CC BY 4.0 (SPAN), and CC BY-NC 4.0 (MangaJaNai/IllustrationJaNai). Exclude NC models from any redistribution proposal unless maintainers first establish compatible distribution and use terms. Verify attribution and upstream provenance for every selected model and dataset.
- **Runtime distribution:** Qualcomm AI Runtime and Samsung Exynos LiteCore are proprietary and not covered by MihonLift's Apache-2.0 repo licence. Avoid a design that requires unredistributable SDK binaries or silently promises NPU support.
- **Heat and battery:** sustained per-page inference can keep CPU/GPU/NPU active. Use device measurements, bounded work, cancellation, and a user opt-in before considering a pilot; provide an immediate fallback to the current path.
- **Memory and reader stability:** output pixels grow quadratically with scale, and decoder/model workspaces add native memory. Preserve SSIV region/tile decode and the archive/SAF pathways; reject processing when dimensions or budget exceed a measured limit.
- **Data integrity:** never overwrite the original page or chapter. Keep any derived result in a bounded cache with a key that includes model/version/scale and an explicit invalidation policy.
- **Support burden:** LiteRT non-Qualcomm NPU variants are described as experimental and only Snapdragon 8 Elite Gen 5 is listed as physically tested by MihonLift. Start with a narrow, measured device matrix if the gates ever pass.

### Success metrics

- Every proposed model has a documented licence/provenance decision, including model and training/calibration dataset terms; no unresolved NC or vendor-SDK redistribution dependency.
- On each named device, p50/p95 page latency, peak Java heap, peak native memory, battery delta, and surface temperature are recorded against the current path with device/build/model identifiers.
- No reader ANR, crash, or loss of original page in the defined test set; unsupported model/runtime/page type falls back to the existing path.
- A repeated-page navigation run demonstrates cache behavior within a byte cap, and long-strip/tiled pages retain the existing decode safety path.

### Phased pilot

1. **Gate 0 — legal and packaging:** select only candidate models with a clear licence and redistributable runtime; record APK and downloaded-storage budgets. Stop if any selected weight/dataset or runtime remains unclear.
2. **Gate 1 — offline benchmark harness:** on capable and low-RAM devices, compare candidate output/latency/memory with the current transform. No reader integration or model download UI.
3. **Gate 2 — isolated opt-in experiment:** only if Gate 0 and Gate 1 pass, test one licensed model in an isolated page-copy strategy, one page at a time, with cancellation and fallback.
4. **Gate 3 — limited reader pilot:** proceed only after thermal/battery, archive/SAF, and cache checks pass. Keep model selection offline-first and explicit; no background chapter mutation.

### Acceptance criteria

- This item is marked deferred and does not duplicate or close #116.
- No model weights, vendor SDK, runtime, or download service is added as part of this decision.
- Any later integration proposal lists exact model versions, licences, dataset provenance, runtime/ABI coverage, and redistribution status.
- Any later pilot preserves originals, leaves covers/previews and unsupported formats unchanged, respects cancellation, and falls back safely.
- Any later pilot attaches repeatable device measurements for latency, peak memory, battery, and thermal behavior.

### Contingency

If model or dataset licensing cannot be established, keep MihonLift as documentation-only reference and continue with the existing transform and #116. If proprietary runtimes cannot be redistributed, do not promise those NPUs; evaluate only a legally and technically supportable backend. If thermal, battery, or memory budgets fail on a target device, remove that device/model from scope or abandon the AI integration without changing the reader's existing path.

### Lessons / review

Review after #116 has device data or when model/runtime licensing changes. Keep MihonLift's published timings labelled as upstream, single-device evidence. Recheck open and closed ShinKu history before any future ticket so #116, #19, and #137 remain deduplicated.

### Other details

This is a static, read-only assessment. MihonLift's Apache-2.0 repository licence does not cover all included or downloadable models and vendor runtimes. No source code, model weights, assets, screenshots, or distinctive UI are proposed for reuse. No Gradle/build/toolchain/model download was performed for this review.

### Ready for triage

- [x] Scope and reason for deferral are stated.
- [x] Existing ShinKu upscaling history reviewed: #19 (jitter report, closed), #116 (levels/override/byte-bounded cache, closed as planned), and #137 (GPU image filters, closed as wontfix).
- [x] Static evidence and exact open gates are included.
- [x] No new issue or comment has been opened.
- [ ] Maintainer decision on whether to append this note to an existing issue is pending.

## 5. Pendientes inspirados por Psydoku: Range y keep-alive

| Tema | Estado real en ShinKu | Evidencia local | Dedupe / decisión |
|---|---|---|---|
| Descarga por rangos y reanudación | **Existe** para páginas con soporte del servidor; además, reanudación simple cuando hay bytes previos. No es solo feature del servidor. | `app/src/main/java/com/shinku/reader/data/download/Downloader.kt:593-605` usa chunked cuando threads >1; `:608-652` pasa `file.length()` y agrega al archivo solo para respuesta HTTP 206, reintenta 3 veces. `:688-718` hace HEAD y requiere `Accept-Ranges: bytes` + tamaño >512 KiB; si no, single-thread fallback. `:721-739` restaura progreso persistido/chunks; `:763-790` manda `Range: bytes=start-end` y valida 206. OkHttp también tiene `newCachelessCallWithProgress(... existingSize)` que agrega `Range: bytes=$existingSize-` en `core/common/src/main/kotlin/eu/kanade/tachiyomi/network/OkHttpExtensions.kt:123-147`. | No proponer rango de descarga. El fallback y límites por servidor forman parte del comportamiento existente. No confundir Range con seleccionar rango de capítulos (esa es otra función). |
| Keep-alive de descargas (servicio en background) | **No observado como feature Psydoku equivalente** en el código local inspeccionado. | No se encontró servicio `KeepAliveService`/paquete `keepalive` en `app/src/main`; descarga sí tiene notificación de pausa/reanudar pero esto no demuestra keep-alive persistente. | Psydoku README anuncia su servicio opt-in, pero no hay brecha demostrada de requisito en ShinKu. No proponerlo: batería/Android background policy requieren una necesidad concreta y mediciones. |
| Conexiones HTTP persistentes configurables | **Parcial: persistencia estándar implícita de OkHttp, sin preferencia propia configurable observada.** | `core/common/src/main/kotlin/eu/kanade/tachiyomi/network/NetworkHelper.kt:34-45` construye `OkHttpClient.Builder`, timeouts/cache y clientes compartidos; no llama `ConnectionPool(...)` ni declara `keepAlive` configurable. OkHttp por omisión administra pooling/reuso, pero no se contabiliza como ajuste de usuario. `Downloader.kt:701-703` reutiliza `source.client` para requests por chunks. | El requisito específico de ConnectionPool configurable está **ausente**; el transporte ya es compartido. No abrir issue sin una necesidad medida (handshake/latencia/socket/consumo) y definición del alcance, porque cambiar pools globalmente puede afectar extensiones/fuentes. No se confunde con keep-alive del proceso/servicio Android. |

**Cierre Psydoku:** rango HTTP ya está implementado. Keep-alive como servicio no está demostrado ni justificado en ShinKu; el pooling HTTP básico ya existe, pero sin controles de pool configurables. No se propone issue nuevo en ninguno de los dos casos. Historial próximo revisado incluye #137, #116 y #19 para imagen/upscale; no se encontró issue abierto de Range ni ConnectionPool en la lista consultada. No se atribuye a Psydoku el código local de ShinKu.

## 6. Incógnitas y límites

- Solo se consultó contenido disponible por GitHub API (README, árboles, manifests/catálogos, `NOTICE`, releases y issues); no se descargó ni inspeccionó APK, pack ZIP, pesos, runtime o datasets.
- Sizes del catálogo son metadata declarada de assets/release y algunos tamaños de árbol GitHub; no son medidas de almacenamiento tras instalación ni RAM de inferencia.
- Las licencias por modelo son las declaradas en `NOTICE`, catálogo y README de la rama `models`, no dictamen legal independiente. Procedencia completa de datasets/entrenamiento requiere revisar upstream antes de redistribución.
- No se documenta consumo térmico/batería por MihonLift. No se extrapolan sus timings de un Snapdragon 8 Elite Gen 5 a dispositivos de ShinKu.
- Los 512 MiB indicados como contexto no aparecen como límite de heap impuesto por código en la auditoría baseline. Revalidar memoria real con dispositivo/build concretos.
- La inspección local es un HEAD diferente del baseline previo; referencias de esta nota se corresponden con `b45b52e...`. GitHub historial consultado al 2026-12-31; los estados pueden cambiar después.
- La hipótesis de ausencia de `ConnectionPool` configurable está acotada al `NetworkHelper`, sus preferencias y búsquedas de código señaladas; OkHttp sí puede mantener conexiones reutilizables automáticamente.
- No se compiló ni ejecutó nada por restricción expresa de análisis estático. No se abrieron issues/comentarios.

## Consultas reproducibles (solo lectura)

```sh
gh repo view AlexZorzi/MihonLift --json name,description,licenseInfo,pushedAt,defaultBranchRef,url
gh api repos/AlexZorzi/MihonLift/git/trees/main?recursive=1
gh api repos/AlexZorzi/MihonLift/contents/README.md
gh api repos/AlexZorzi/MihonLift/contents/NOTICE
gh api repos/AlexZorzi/MihonLift/contents/app/src/main/assets/model-catalog.json
gh api repos/AlexZorzi/MihonLift/git/trees/models?recursive=1
gh release list -R AlexZorzi/MihonLift --limit 20
gh api repos/AlexZorzi/MihonLift/releases/tags/models-v2
gh issue list -R Harrys-HQ/ShinKu --state all --limit 100 --json number,title,state,labels,url
gh issue view 19 -R Harrys-HQ/ShinKu
gh issue view 116 -R Harrys-HQ/ShinKu
gh issue view 137 -R Harrys-HQ/ShinKu
```

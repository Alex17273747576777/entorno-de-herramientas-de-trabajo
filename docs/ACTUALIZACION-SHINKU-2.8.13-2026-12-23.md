# ShinKu 2.8.13-preview.1 · revisión de todos nuestros issues · 2026-12-23

**Qué es:** el repaso de los 16 issues que abrimos (o comentamos) en `Harrys-HQ/ShinKu`, con el estado en vivo del 23-dic y la verificación en el código (`1866d8e`). **Corrige afirmaciones mías anteriores** que el código desmiente.

## 1 · Implementados por el mantenedor (COMPLETED)

| Issue | Qué se implementó | Verificado en el código |
|---|---|---|
| #89 · filtros honestos | Presets de modo seguro (Off, Mixed, Safe, Adult Only), filtro de tipo de medio, «Include No Data» | `FeedContentFilterSection.kt`, `FeedContentFilter.kt`, `FeedTab.kt` (SafeMode) |
| #90 · recomendación explicable | Puntuación local con decaimiento por recencia (media vida de 30 días por defecto) | `PersonalizedSuggestions.kt` (`recencyDecay`) |
| #95 · PDF | Exportar capítulos descargados con `PdfDocument` y SAF (`CreateDocument`) | `data/export/ChapterPdfExporter.kt` |
| #75 · rendimiento del lector | Decodificación con `inSampleSize`, límites de memoria, resto de la ruta de transformación | `TachiyomiImageDecoder.kt`, `SanctuaryShareCardRenderer.kt` |
| #78 · ruta de datos | Lecturas completas de fichero y `runBlocking` corregidos | commit `1168ec78ed` (según el mantenedor) |

Los cinco salieron en **2.8.13-preview.1**. Es lo que se buscaba: que el ecosistema gane.

## 2 · Declinados (NOT_PLANNED) y su motivo

| Issue | Motivo del mantenedor | Mi lectura |
|---|---|---|
| #91 · foco de audio único + música propia | «El audio del lector sigue limitado a `AtmosphericAudioManager`» | Decisión de alcance; el diseño de neiro queda documentado por si lo retoman |
| #92 · cues de capítulo (`bgm.json`) | «Demasiado de nicho sin adopción del ecosistema» | De acuerdo con el motivo, aunque el formato ya existe en neiro |
| #93 · AMOLE y barra flotante | «Ya hay AMOLED, Monet, 10+ temas, Sanctuary y rail de tablet» | Correcto: mi propuesta no conocía el rail de tablet |
| #94 · OCR | «ShinKu ya incluye OCR on-device con ML Kit, inspección de área y traducción» | **Correcto, y mi informe se equivocaba** (ver §3) |
| #97 · TTS | «El manga es visual; OCR→TTS entre bocadillos y efectos queda fuera de alcance» | Decisión de alcance razonable |

## 3 · Corrección de mis propios datos

- **OCR:** dije «0 ficheros con OCR». Falso: existe `domain/source/interactor/TextRecognitionInteractor.kt` y una prueba `bundledOcrRecognizesSyntheticTextLocally()`. Mi `grep` buscaba la palabra «ocr» y el código usa «TextRecognition»; el patrón era demasiado estrecho. Se retira la propuesta P-1 del catálogo.
- Con #89, #90 y #95 implementados, las propuestas del informe del feed que pedían esos filtros, esa recomendación y esa exportación **ya están hechas** y no se vuelven a proponer.

## 4 · Lo que sigue abierto

- **#88 · perfil de contenido** (etiquetas propias, reglas, JSON): **abierto, sin respuesta todavía**. Es el único del bloque de feed/filtros que queda vivo, y el que habilita el resto.
- **#87 · split panels** (modo de lectura en dos paneles): abierto, 3 comentarios. No es mío, pero es del área del lector.
- **#96** se cerró como duplicado de #88.

## 5 · Lo que no se puede afirmar

- No he ejecutado 2.8.13-preview.1: lo verificado es la presencia en el código del clon actualizado, no su funcionamiento en dispositivo.
- Las citas de los comentarios del mantenedor son suyas y se recogen tal cual.

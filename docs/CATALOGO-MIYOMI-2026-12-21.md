# Catálogo de Miyomi sincronizado · propuestas derivadas · 2026-12-21

**Qué es:** la re-sincronización de los catálogos públicos de Miyomi (`miyomi.app`) y las propuestas que salen de cruzarlos con el código real de ShinKu, Kototoro y AniZen.
**Regla:** cada propuesta cita el recurso del catálogo que la inspira y la medición que la justifica. Lo no encontrado se declara, no se da por ausente.

---

## 1 · Catálogos sincronizados (API pública, hoy)

| Catálogo | Endpoint | Elementos |
|---|---|---:|
| Aplicaciones | `/api/apps` | **185** |
| Extensiones | `/api/extensions` | **67** |
| Guías | `/api/guides` | **38** |
| Preguntas frecuentes | `/api/faqs` | **15** |
| Temas | `/api/themes` | **1** |
| Avisos | `/api/notices` | **0** |
| Colaboradores | `/api/contributors` | **10** |
| Grupos | `/api/groups` | **6** |
| Blog | `/api/blog` | **21** (sin cambios desde el 19-dic) |

Cada app de Miyomi trae `repoUrl`, `upstreamUrl`, `forkOf`, `platforms`, `tags`, `compatibleWith`, `tutorials` y `socialUrls`: es la fuente de referencia que se usó para el linaje.

## 2 · Recursos de referencia del linaje (selección del catálogo)

| App | Declarada como | Por qué interesa |
|---|---|---|
| Neiro | fork de Mihon «with music and other tweaks» | la referencia del audio BGM (ya usada en la especificación) |
| Kototoro | fork de Kotatsu (manga, novelas) | es una de nuestras apps |
| AniZen | fork de Anikku (anime y películas) | es una de nuestras apps |
| ShinKu | fork de TachiyomiSY/Mihon | es una de nuestras apps |
| Usagi | lector inspirado en Kotatsu | formato de copia de seguridad (issue #61) |
| Futon · Kotatsu Redo · Kaisoku · Nyora · MIYO · DropSauce | forks de Kotatsu | rasgos que Kototoro puede comparar |
| Yomihon | «Mihon but with OCR» | OCR de página |
| Kihon | «Simple PDF exporter for Mihon» | exportación a PDF |
| Reikai · Tsundoku · Kumo · Kybio · Taihon · tankobon | forks de Mihon | ideas de biblioteca y lectura |
| Komga · Kavita · LANraragi · Suwayomi | servidores autoalojados | integraciones de biblioteca |
| Animetail · Animiru · Rayniyomi · Tadami | familia anime de Aniyomi | rasgos del cliente de vídeo |
| Mangayomi Forked | continuación comunitaria de Mangayomi | el caso del 404 de Mangayomi (publicación ya verificada) |

## 3 · Análisis estático cruzado (medido hoy)

Clones: ShinKu `5f13e55` · Kototoro `1e6857c` · AniZen `1fccdc5`. Número de ficheros `.kt` que contienen el término (sin `build/`):

| Término | ShinKu | Kototoro | AniZen | Lectura |
|---|---:|---:|---:|---|
| `pdf` | 0 | 16 | 1 | ShinKu no tiene PDF; Kototoro sí |
| `\bocr\b` | 0 | 14 | 0 | OCR existe en Kototoro |
| `\bepub\b` | 5 | 123 | 0 | Kototoro es lector de novelas |
| `webdav` | 4 | 41 | 0 | sincronización en Kototoro |
| `jellyfin` | 1 | 0 | 5 | AniZen ya integra Jellyfin |
| `komga` | 5 | 1 | 0 | ShinKu integra Komga/Kavita/Suwayomi |
| `TextToSpeech` | 0 | 5 | 0 | solo Kototoro lee en voz alta |
| `ML Kit` / `mlkit` | 10 | 7 | 0 | ShinKu ya tiene ML Kit (no para OCR de página) |
| `PdfDocument` | 0 | 3 | 0 | Kototoro escribe PDF |
| `chromecast` | 0 | 0 | 0 | ninguno emite a pantalla externa |

Este cuadro no ejecuta nada: es análisis estático de texto. No mide cobertura de pruebas (haría falta instrumentar un build, y aquí no se compila ni se ejecuta).

## 4 · Propuestas derivadas

### P-1 · OCR de página en ShinKu (reutilizando ML Kit)

**RETIRADA el 23-dic:** ShinKu ya tiene OCR on-device (`TextRecognitionInteractor.kt`, verificado en `1866d8e`). Mi búsqueda de la palabra «ocr» no lo encontró porque el código usa «TextRecognition». No se propone.
- **Referencia:** Yomihon («Mihon but with OCR») y Kototoro (14 ficheros con `ocr`).
- **Medición:** ShinKu tiene **ML Kit en 10 ficheros** pero **ninguna mención de OCR** (`\bocr\b` = 0).
- **Propuesta:** reconocimiento de texto en la página visible, con selección, copiar, traducir (el pipeline de traducción ya existe) y accesibilidad. Todo on-device.
- **Diseño:** un botón en el menú del lector; procesa solo la página actual, en segundo plano; resultado en un panel inferior; nada se envía a la red.
- **Límite:** el modelo de reconocimiento de ML Kit es un artefacto adicional; su tamaño debe medirse antes.
- **Éxito:** copiar el texto de una página real sin salir del lector.

### P-2 · Exportar un capítulo a PDF en ShinKu

**HECHA upstream el 23-dic:** ShinKu 2.8.13-preview.1 incluye `data/export/ChapterPdfExporter.kt` (issue #95). No hay nada que proponer.
- **Referencia:** Kihon y Kototoro (`PdfDocument` en 3 ficheros).
- **Medición:** ShinKu: `pdf` 0, `PdfDocument` 0.
- **Propuesta:** exportar el capítulo (o la biblioteca) a PDF con `android.graphics.pdf.PdfDocument`, sin dependencia nueva, respetando orden y calidad de página, con metadatos (título, capítulo, fecha).
- **Límite:** un PDF no es una copia de seguridad de la biblioteca (no lleva la base de datos); se dice en la UI.
- **Éxito:** el PDF se abre y tiene todas las páginas en orden.

### P-3 · Un perfil de contenido que viaje entre apps (ShinKu · Kototoro · AniZen)
- **Referencia:** ninguna del catálogo lo ofrece hoy; es una propuesta propia.
- **Medición:** `customTag`/`userTag` = 0 en los tres clones. Las tres tienen biblioteca, favoritos y filtros por fuente.
- **Propuesta:** un mismo JSON v1 (`etiquetas`, `reglas`, `pesos`) que ShinKu (issue #88), Kototoro y AniZen puedan importar y exportar, de modo que una lista blanca/negra se comparta entre apps sin enviar historial.
- **Límite:** cada app aplica solo las etiquetas que conoce; las demás se conservan al reexportar.
- **Éxito:** exportar en una app, importar en otra y ver el mismo conjunto de etiquetas.

### P-4 · Lectura en voz alta (TTS) en ShinKu y AniZen
- **Referencia:** Kototoro (5 ficheros con `TextToSpeech`).
- **Medición:** ShinKu 0 · AniZen 0.
- **Propuesta:** leer en voz alta el texto reconocido (P-1) o los subtítulos/sinopsis, con el `AudioCoordinator` del issue #91 como dueño del foco (la voz manda sobre música y ambiente).
- **Límite:** usa el motor TTS del sistema; no se empaqueta voz.
- **Éxito:** pausar la música al hablar y reanudarla al callar.

### P-5 · Servidores autoalojados en Kototoro
- **Referencia:** Komga, Kavita, LANraragi y Suwayomi del catálogo.
- **Medición:** Kototoro: `jellyfin` 0, `komga` 1; ShinKu: `komga` 5, `kavita` 6, `suwayomi` 5; AniZen ya tiene Jellyfin (5).
- **Propuesta:** añadir a Kototoro la conexión a Komga/Kavita/Suwayomi como fuente de biblioteca (misma idea que existe en ShinKu).
- **Límite:** cada servidor tiene su API y su autenticación; se hace uno a uno y con su prueba.
- **Éxito:** iniciar sesión, listar la biblioteca remota y abrir una serie.

### P-6 · Emitir a pantalla externa desde AniZen
- **Referencia:** la familia de anime del catálogo (Animetail, Animiru, Rayniyomi…).
- **Medición:** `chromecast` = 0 en los tres; AniZen es un cliente de vídeo.
- **Propuesta:** empezar por DLNA/UPnP o `MediaRouter` del sistema (sin SDK de Google Cast) para enviar el vídeo a una TV; después se decide si el Cast SDK merece la pena.
- **Límite:** DRM y subtítulos no siempre viajan; se declara qué no se emite.
- **Éxito:** reproducir un vídeo local en una TV de la red sin instalar nada en ella.

## 5 · Lo que no se pudo hacer

- **Cobertura instrumentada** (JaCoCo/llvm-cov): exige compilar y ejecutar; no se hace aquí, y no se inventa un porcentaje.
- **Ejecutar las apps** o probar las propuestas en un dispositivo: fuera de este entorno.
- **X, Facebook y Discord de Miyomi**: siguen sin ser legibles (login o contenido privado).

## 6 · Reproducir la sincronización

```bash
for e in apps extensions guides faqs themes notices stats contributors groups blog; do
  curl -s "https://miyomi.app/api/$e" -o "miyomi-$e.json"
done
```

Cada catálogo se guarda con su fecha; si mañana cambia, se vuelve a bajar y se compara.

# Revisión de Hyoukan · 2026-12-23

**Clon:** `PineappleTwilight/hyoukan` @ `88d4674` (2026-12-22, «feat(library): dedupe update notifications…»).
**Tamaño medido:** 3.567 ficheros · 2.432 `.kt` · 317.764 líneas Kotlin · versión `2.1.1` (código 231).
**Nota de nombre:** la app se llama Hyoukan desde el cambio de nombre (antes Houri), pero su `applicationId` sigue siendo `app.houri`, algo normal para no romper las actualizaciones existentes.

## 1 · El crash reportado → issue #206

Traza: `IllegalFormatConversionException: e != java.lang.String` en `String.format`, llamada desde `Preference$PreferenceItem$ListPreference` (Ajustes).

Causa localizada en `eu/kanade/presentation/more/settings/Preference.kt`:
- `ListPreference<T>` (115-117) y `ListPreference<String>` (143-145) definen
  `subtitleProvider = { v, e -> subtitle?.format(e[v]) }`.
- `String.format` interpreta cualquier `%` del subtítulo como especificador; un `%e` literal (compuesto en ejecución con datos de plugin o traducción) lanza la excepción porque el argumento es un `String`.
- No existe ningún `%e` literal en el repositorio: el subtítulo que falla se compone en ejecución.

El issue incluye la ficha del dispositivo, la traza, la causa y un arreglo propuesto (sustituir solo `%s`, o caer al subtítulo crudo si el formato falla) con criterios de aceptación.

## 2 · Revisión estática y propuestas → issue #207

| Área | Medido |
|---|---|
| Ya tiene | OCR 15 · Komga 18 / Kavita 6 / Suwayomi 5 · EPUB 35 · traducción 162 · plugins 20 · música 10 · WebDAV 3 · TTS 1 |
| Le falta | **PDF 0** · **etiquetas propias 0** |
| Escaneo propio | **108 medios** (V5 http 102 · V7 /tmp 6), **0 altos o críticos** |
| Posibles secretos | 31, con máscara: triaje privado, sin publicar valores |

Propuestas adaptadas, en orden: estabilidad del formateo, PDF, perfil de contenido interoperable (el mismo JSON que ShinKu/Kototoro/AniZen), TTS completo con foco de audio y audio unificado. No se propone nada de lo que ya tiene ni nada de anime (la app es solo de manga).

## 3 · Lo que no se midió

- No se ejecutó la app ni se reprodujo el crash en dispositivo: el análisis es estático sobre el código.
- No hay cobertura instrumentada ni pruebas de carga: sin build ni ejecución.

## 4 · Enlaces

- Crash: `https://github.com/PineappleTwilight/hyoukan/issues/206`
- Mejoras: `https://github.com/PineappleTwilight/hyoukan/issues/207`

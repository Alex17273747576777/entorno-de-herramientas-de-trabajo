# Stack multimedia y transcripción · 2026-12-20

Lo instalado para procesar vídeo, audio y otros formatos en este dispositivo, con su
licencia, su ubicación y su uso. Todo se ejecuta **en local**: nada se envía a terceros.

## Componentes

| Pieza | Versión | Licencia | Dónde |
|---|---|---|---|
| FFmpeg / ffprobe | 9.1 | LGPL/GPL según build | Termux (`pkg install ffmpeg`) |
| whisper.cpp | última de `ggml-org/whisper.cpp` | MIT | `~/projects/whisper.cpp` |
| Modelo `ggml-base.bin` | multilenguaje, ~148 MB | MIT (pesos de OpenAI Whisper publicados por ggerganov) | `~/projects/whisper.cpp/models/` |
| Modelo `ggml-small.bin` | multilenguaje, ~466 MB | idem | `~/projects/whisper.cpp/models/` |

## Uso

```bash
# 1 · metadatos del contenedor (tipo, duración, resolución, audio)
ffprobe -v error -show_entries format=duration,size:stream=codec_type,codec_name -of default=nw=1 entrada.mp4

# 2 · extraer el audio a lo que entiende el transcriptor (16 kHz mono)
ffmpeg -i entrada.mp4 -ar 16000 -ac 1 -c:a pcm_s16le audio.wav

# 3 · transcribir en español
cd ~/projects/whisper.cpp
./build/bin/whisper-cli -m models/ggml-small.bin -l es -t 4 -f audio.wav -otxt -of transcripcion
```

`-otxt` deja el texto en `transcripcion.txt`.

## Rendimiento medido

| Modelo | Audio | Tiempo de proceso | Nota |
|---|---|---:|---|
| base | 93,9 s | 2 min 56 s | transcripción completa, con errores en nombres propios |
| small | 93,9 s | 10 min 17 s | mucho más fiel: corrige nombres propios y frases (p. ej. «Gabriel García Márquez», «nos enseña») |

## Límites declarados

- No hay **diarización** (no separa quién habla) ni traducción: transcribe en el idioma que se le pide.
- La precisión depende del modelo: `base` es rápido y `small` es más fiel, a costa de tiempo.
- El vídeo original **no se toca**; solo se lee y se extrae su audio a un temporal.
- No se transcriben imágenes por sí solas: si no hay audio, `whisper` no tiene nada que oír.

## Reutilización en el taller

`manifiesto` ya mide tipo real, tamaño, SHA-256 y media de una carpeta; este stack añade la
voz a texto. Juntos cubren: identificar el contenido → ordenarlo para transiciones →
transcribir lo que se oye.

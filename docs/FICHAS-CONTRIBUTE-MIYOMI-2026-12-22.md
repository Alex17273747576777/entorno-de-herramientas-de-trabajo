# Fichas listas para la página Contribute de Miyomi · 2026-12-22

**Qué son:** los textos preparados para enviar recursos al catálogo de Miyomi, con la regla de poda aplicada. **No se ha enviado nada**: el envío exige la página Contribute con Turnstile y la cuenta del dueño.

## 1 · Regla de poda aplicada

Un fork entra como candidato solo si: (a) tiene releases propias, (b) su README explica qué cambia, (c) sigue activo y (d) no es un espejo personal.

| Repo | Release | README | Último push | Veredicto |
|---|---|---|---:|:---|
| joyeli/Yakuyomi | v0.23.0 | 30.498 B | 2026-12-21 | **PASA** |
| churchesyt/Nessuki | nessuki-v1.0.6-17 | 3.125 B | 2026-12-22 | **PASA** |
| HaoweiLi97/mihon_img_upscale | v1.3.24 | 8.208 B | 2026-12-09 | **PASA** |
| zsyou/mihon-harmony | v0.21.3-harmony.1 | 6.771 B | 2026-10-26 | **PASA** |
| paperjin/mihon-eink | v0.20.2-eink (ago) | 6.884 B | 2026-11-16 | **PASA, con reserva** (release vieja) |
| churchesyt/Nessu | **ninguna** | 14.375 B | 2026-12-22 | **NO** (a) |
| xkana-shii/komikku | v1.28.5 | 1.828 B | 2026-12-19 | **NO** (d): su README dice «Personal Komikku app» |
| Kokuuuuuun/Mihon-desktop | **ninguna** | 3.800 B | 2026-07-07 | **NO** (a y c) |

## 2 · Fichas listas para pegar

### Yakuyomi
- **Nombre:** Yakuyomi
- **Autor:** joyeli
- **Descripción corta:** Lector de manga con traducción por IA en el dispositivo: detección de texto, OCR y borrado del texto se ejecutan localmente; la traducción es opcional y usa un LLM con clave propia.
- **Descripción:** Fork de Mihon que traduce el manga mientras se descarga o se lee. La detección, el OCR y la reconstrucción de la imagen corren en el dispositivo (NCNN, CPU); la traducción, si se quiere, llama a un LLM en la nube con la clave del usuario. Incluye modo de lectura nocturna que oscurece la página. El motor de ML vive en `joyeli/yakuyomi-engine`.
- **Plataformas:** Android · **Tipos de contenido:** Manga · **Categoría sugerida:** App
- **Repo:** `https://github.com/joyeli/Yakuyomi` · **Descarga:** `https://github.com/joyeli/Yakuyomi/releases/latest`
- **Fork de:** `mihonapp/mihon` · **Upstream:** `https://github.com/mihonapp/mihon`
- **Nota para el administrador:** su licencia no está clara: GitHub declara Apache-2.0 (heredada de Mihon) pero el repo incluye `LICENSE-YAKUYOMI.md` GPL-3.0. Convendría aclararlo antes de listarlo.

### Nessuki
- **Nombre:** Nessuki
- **Autor:** churchesyt
- **Descripción corta:** Cliente Android para organizar y reproducir anime, basado en AniZen.
- **Descripción:** Cliente de anime para Android que organiza tu colección y la reproduce. Su descripción lo sitúa en la familia de AniZen; GitHub no lo marca como fork formal, así que la ficha debe decir «basado en AniZen», no «fork de».
- **Plataformas:** Android · **Tipos de contenido:** Anime
- **Repo:** `https://github.com/churchesyt/Nessuki` · **Descarga:** `https://github.com/churchesyt/Nessuki/releases/latest`

### Mihon Image Upscale
- **Nombre:** Mihon Image Upscale
- **Autor:** HaoweiLi97
- **Descripción corta:** Fork de Mihon con escalado de imagen por IA en tiempo real (Real-CUGAN, Real-ESRGAN, Waifu2x) para páginas de baja resolución.
- **Plataformas:** Android · **Tipos de contenido:** Manga
- **Repo:** `https://github.com/HaoweiLi97/mihon_img_upscale` · **Descarga:** releases · **Fork de:** `mihonapp/mihon`

### Mihon Harmony
- **Nombre:** Mihon Harmony
- **Autor:** zsyou
- **Descripción corta:** Fork de Mihon optimizado para HarmonyOS NEXT.
- **Plataformas:** Android (según el repo) · **Tipos de contenido:** Manga
- **Repo:** `https://github.com/zsyou/mihon-harmony` · **Descarga:** releases · **Fork de:** `mihonapp/mihon`

### Mihon e-ink (con reserva)
- **Nombre:** Mihon e-ink
- **Autor:** paperjin
- **Descripción corta:** Fork de Mihon pensado para pantallas de tinta electrónica.
- **Plataformas:** Android · **Tipos de contenido:** Manga
- **Repo:** `https://github.com/paperjin/mihon-eink` · **Descarga:** releases · **Fork de:** `mihonapp/mihon`
- **Reserva:** su última release es de agosto; el push, de noviembre. Se propone solo si sigue activo.

## 3 · Anomalías detectadas

- **Yakuyomi:** GitHub dice Apache-2.0 y el repo trae GPL-3.0. Dos licencias que no coinciden: hay que preguntar antes de listar.
- **Nessuki:** se describe como «basado en AniZen» pero no es un fork formal (`fork=false`).
- **El campo `category` del catálogo es inconsistente:** unas apps lo tienen vacío, otras `null` y otras `App`. No es un criterio fiable para las fichas.
- **`xkana-shii/komikku` no debe proponerse:** su propio README avisa de que se rompe cada dos actualizaciones.

## 4 · Cómo enviarlas

Por `https://miyomi.app/contribute` (Turnstile) o, si se pide, por issue en `miyomiorg/Miyomi`. Cada envío admite notas para el administrador (aquí van las anomalías). **Nada enviado todavía.**

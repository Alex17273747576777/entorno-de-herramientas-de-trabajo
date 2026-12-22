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

---

## 5 · Segunda revisión (2026-12-22): decisiones del dueño y medidas nuevas

Tras la lista completa de reglas del servidor de Discord y las indicaciones del dueño:

### Reglas de Discord que afectan al catálogo (las demás son de conducta)

- **§3.4-3.5:** Miyomi solo da soporte a su directorio y a su app; no a apps de terceros.
- **§3.1-3.2:** prohibido compartir o recomendar contenido pirateado o fuentes no autorizadas.
- **§3.3:** no se recomiendan extensiones o repositorios que no estén listados oficialmente.
- **§4.3:** aparecer en Miyomi **no** implica afiliación ni respaldo.
- **§1.5:** el inglés es el idioma de las discusiones públicas (nuestros issues van en inglés).
- **§5.3:** crítica constructiva y respetuosa.
Las demás reglas (privacidad, NSFW, spam, moderación) rigen la conducta en Discord, no la admisión de recursos.

### Decisiones del dueño registradas

- **Excluir** `mihon_img_upscale`, `mihon-eink` y `mihon-harmony`.
- **Incluir** `Nessu` como caso ejemplar.

### Lo que dicen las medidas de hoy (para que el registro sea completo)

| Repo | Releases | Commits 6 meses | README | Lectura |
|---|---:|---:|---|---|
| HaoweiLi97/mihon_img_upscale | **53** | **524** | Mejora de imagen con Vulkan GPU, NPU Qualcomm/MediaTek y giro de página | Muy activo y original: la exclusión es una **decisión**, no un resultado del filtro |
| paperjin/mihon-eink | 4 | 116 | Lector optimizado para E-Ink (Boox, Hisense, reMarkable…) | Activo: la exclusión es una **decisión** |
| zsyou/mihon-harmony | 6 | **6** | Rama no oficial para HarmonyOS (en chino) | El más débil por actividad; exclusión defendible, aunque no supera los 6 meses de inactividad |
| churchesyt/Nessu | **1** | **349** | Fork de Komikku con un rastreador para títulos manuales | **Corrijo mi veredicto anterior**: sí tiene release (mi «sin release» venía de que `releases/latest` da 404) y está muy activo |

**Conclusión honesta:** las medidas respaldan la inclusión de Nessu, y no respaldan por sí solas la exclusión de `mihon_img_upscale` ni de `mihon-eink`. Se aplican como decisión del dueño y así quedan anotadas; si en el futuro se pregunta por qué se excluyeron, la respuesta debe ser «decisión» y no «no cumplían».

---

## 6 · Ficha de Nessu, completa y lista para pegar

Datos del 2026-12-22 (API de GitHub y README del repo):

- **Nombre:** Nessu
- **Autor:** churchesyt
- **Descripción corta:** Lector de manga de código abierto basado en Komikku (linaje TachiyomiSY/Mihon) con un rastreador nuevo para títulos manuales.
- **Descripción:** Nessu es un lector de manga para Android que parte de Komikku y su linaje (TachiyomiSY, Mihon). Conserva las funciones de Komikku (entre ellas la sincronización bidireccional de progreso con rastreadores) y añade mejoras propias, como un rastreador para títulos que no están en ninguna base externa. Sus compilaciones de vista previa se firman en su propio flujo de trabajo.
- **Categoría:** App · **Tipos de contenido:** Manga · **Plataformas:** Android
- **Etiquetas:** manga, Komikku, Mihon, TachiyomiSY, rastreador
- **Versión de referencia:** `r10875` (preview, 2026-12-16)
- **Repo:** `https://github.com/churchesyt/Nessu`
- **Descarga:** `https://github.com/churchesyt/Nessu/releases`
- **Web / redes / tutoriales:** no declaradas
- **Fork de:** `komikku-app/komikku` · **Upstream:** `https://github.com/komikku-app/komikku`
- **Nota para el administrador:** hoy solo publica *previews* (su única release está marcada como prereléase), de ahí que `releases/latest` dé 404. Tiene 349 commits en los últimos seis meses y ★2. El dueño de este taller lo considera un caso ejemplar; la decisión de listarlo es de Miyomi.

---

## 7 · Ficha de Yakuyomi, completa y lista para pegar

Datos del 2026-12-22 (API de GitHub, README y código clonado @ `1c3ebcc`):

- **Nombre:** Yakuyomi
- **Autor:** joyeli
- **Descripción corta:** Lector de manga con traducción por IA en el dispositivo: detección de texto, OCR y borrado del texto se ejecutan localmente; la traducción es opcional, con un LLM y la clave del usuario.
- **Descripción:** Yakuyomi es un fork de Mihon que traduce el manga mientras se descarga o se lee. La detección del texto, el OCR y la reconstrucción de la imagen corren en el dispositivo (modelos NCNN, solo CPU); la traducción, si se activa, llama a un LLM en la nube con la clave que aporte el usuario. Permite elegir el par de idiomas e incluye un modo de lectura nocturna que oscurece las páginas. El motor de aprendizaje automático vive en un repositorio aparte, `joyeli/yakuyomi-engine`, enlazado como submódulo.
- **Categoría:** App · **Tipos de contenido:** Manga · **Plataformas:** Android
- **Etiquetas:** manga, traducción, OCR, IA local, NCNN, inpainting, Mihon
- **Versión de referencia:** `v0.23.0` (2026-10-08); hay commits posteriores sin etiqueta
- **Repo:** `https://github.com/joyeli/Yakuyomi`
- **Descarga:** `https://github.com/joyeli/Yakuyomi/releases/latest`
- **Web / redes / tutoriales:** no declaradas
- **Fork de:** `mihonapp/mihon` · **Upstream:** `https://github.com/mihonapp/mihon`
- **Nota para el administrador:** su licencia no está clara. GitHub declara Apache-2.0 (heredada de Mihon), pero el repositorio incluye `LICENSE-YAKUYOMI.md` con GPL-3.0. Conviene aclararlo con el autor antes de listarlo. Está activo (352 commits en 6 meses, push ayer) y tiene ★45.

---

## 8 · Enviados a miyomiorg/Miyomi (2026-12-22)

- **Yakuyomi:** https://github.com/miyomiorg/Miyomi/issues/99
- **Nessu:** https://github.com/miyomiorg/Miyomi/issues/100

Ambos por el canal de issue que CONTRIBUTING admite como alternativa a la página Contribute, con la comprobación oficial de duplicados hecha antes (sin coincidencias) y con las notas al administrador (licencia de Yakuyomi a aclarar; Nessu solo publica previews).

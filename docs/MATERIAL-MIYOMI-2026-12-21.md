# Material de Miyomi para publicaciones · 2026-12-21

**Para qué:** reunir lo que Miyomi publica en su sitio y en sus canales, para usarlo como material de nuestras publicaciones.
**Qué se ha hecho:** medir cada canal y recoger lo legible hoy. **No se ha publicado nada** en ninguna red: esto es la recolección, no las publicaciones.

## 1 · Canales y accesibilidad medida

| Canal | Enlace | Estado medido hoy |
|---|---|---|
| Blog del sitio | `https://miyomi.app/blog` | **LEGIBLE** por su API pública (`/api/blog`): 21 entradas |
| Telegram | `https://t.me/iitachiyomi` | **LEGIBLE** en vista pública: 19 mensajes, el último del 2026-12-19 |
| YouTube | `https://www.youtube.com/@iitachiyomi` | **LEGIBLE** por RSS: 13 vídeos, el último del 2026-04-07 |
| X (Twitter) | `https://x.com/iiTachiyomi` | **NO LEGIBLE**: responde 200, pero es una app JS con login; no se pudo extraer ningún post |
| Facebook | (enlace del sitio) | **NO LEGIBLE**: responde 200, pero el muro exige login |
| Discord | `https://discord.gg/hfYtH9hrRm` | **NO LEGIBLE**: es una invitación; el contenido no es público |
| Código y cambios | `https://github.com/miyomiorg/Miyomi` | **LEGIBLE** por API: commits fechados hasta hoy |

## 2 · Lo último del blog (API pública, medido hoy)

La API devuelve primero las entradas fijadas y después por fecha; la más reciente por fecha es la del 19-dic.

| Fecha | Título | Categoría | Enlace |
|---|---|---|---|
| 2026-12-19 | Mangayomi's GitHub Is Unavailable. What Happens to Your Library? | Apps | `https://miyomi.app/blog/mangayomi-github-discord-unavailable` |
| 2026-12-17 | What's new in Miyomi (fijada) | Updates | `https://miyomi.app/blog/whats-new-in-miyomi-december-2026` |
| 2026-12-09 | Drawing The Dragon of Kunlun: Osang97 on Gyo-ha and the Weekly Grind | Editorial | `https://miyomi.app/blog/meet-inkside` |
| 2026-12-08 | Is Asura Scans Shutting Down? What WEBTOON's Subpoenas Mean | Industrial | `https://miyomi.app/blog/asura-scans-webtoon-subpoena-shutdown` |
| 2026-10-24 | Comic Seymour Data Breach Exposes Some Members' Information | Manga Industry | `https://miyomi.app/blog/comic-seymour-data-breach-october-2026` |
| 2026-10-20 | Mihon Flagged as a Virus? Why Some Phones Show False Warnings | Community | `https://miyomi.app/blog/mihon-virus-warning-false-positive` |

Quedan 15 entradas más, todas listables con la misma API y cada una en `https://miyomi.app/blog/<slug>`.

## 3 · Telegram (vista pública, lo último del 19-dic)

Resumen propio de los últimos mensajes (no es el texto completo):

- **Mangamo** cierra después del 31-dic; los capítulos y tomos comprados con monedas podrían quedar inaccesibles.
- **Return of the Blossoming Blade**: pausa entre temporadas tras el capítulo 192 (final de la 3.ª en Corea); sin fecha para la 4.ª.
- **Nippon Sangoku** vuelve tras cinco meses sin capítulo nuevo (el 52 salió el 16-dic en MangaONE Japón).
- **Tapas** empezará a contactar a los creadores sobre sus contratos en enero, antes del cierre del 31-mar; dice que pagará los saldos restantes.
- Un **shōjo nuevo** se canceló a los dos capítulos; Nakayoshi se disculpó por cómo gestionó el caso.
- El sitio en inglés de **Hijala Scans** cerró (hacia el 14-dic) con un mensaje de despedida.

## 4 · YouTube

13 vídeos en el feed, el más reciente del **2026-04-07**: tutoriales de cómo añadir extensiones y fuentes a Mihon y sus forks, Kotatsu, Futon, etc. El canal no tiene subidas recientes: a efectos de material, sirve como archivo de tutoriales, no como noticias.

## 5 · Cambios en el código (lo más reciente, con fecha)

Commits de `main` (API de GitHub), de hoy hacia atrás:

- 2026-12-21 · «Select app screenshots in batches and enlarge the swipeable mobile gallery»
- 2026-12-20 · «Add on-demand WebP galleries with admin screenshot discovery and manual editing»
- 2026-12-20 · «Restore directory cards before paint and reuse public ratings and GitHub release summaries»
- 2026-12-20 · «Show fresh app and extension details immediately and load direct routes in parallel»
- 2026-12-19 · «Show suggested alternatives for suspended listings and capitalize Community Rating»
- 2026-12-17 · «Explain how donations fund Miyomi's directory, guides and project tools»

## 6 · Qué se puede usar y qué no

- **Usable ya, con enlace y cita:** el blog, el Telegram público, el feed de YouTube y los commits fechados.
- **No usable sin otra vía:** X y Facebook (habría que abrirlos a mano o con su API) y Discord (contenido privado).
- **Regla:** no se copia el texto entero de Miyomi; se resume y se enlaza. Y cada noticia se confirma en su fuente original antes de publicarla.

## 7 · Ideas de publicación (propuestas, no hechos)

1. «Qué cambió en Miyomi este mes»: blog + commits.
2. «Mangamo cierra: qué pasa con tu biblioteca»: confirmar con Mangamo.
3. «Tapas se cierra: qué dicen a los creadores»: confirmar con Tapas.
4. «El canal de YouTube de Miyomi, como archivo de tutoriales»: enlazar los vídeos.

## 8 · Huecos declarados

- **X, Facebook y Discord no se leyeron**: su contenido exige login o es privado.
- **No se ha verificado la exactitud de cada noticia de Miyomi**: son sus resúmenes; la fuente original hay que abrirla antes de publicar.
- **Fechas de Telegram**: tomadas del HTML público de la vista del canal.

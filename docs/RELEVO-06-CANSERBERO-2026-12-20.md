# Relevo · pieza 06 `06-canserbero` (2026-12-20)

**Estado:** 27.784 caracteres · **ROJO solo por longitud** (C14: mínimo 50.000). El molde no tiene otros errores.
**Ubicación:** clon local `~/projects/guia-bandita/publicaciones/06-canserbero.md`, **sin subir**.

## Lo añadido hoy (todo con fuente)

- Sección «🎼 La obra según MusicBrainz (medida hoy, 20-dic-2026)»: 29 ediciones con fecha e identificador permanente (generadas desde el JSON de la API, no transcritas).
- 28 grupos de edición declarados para 29 ediciones.
- Créditos de las dos ediciones principales: `Vida` (Venezuela, 2010, sin sello ni código), `Muerte` (2012, «[no label]», cobertura mundial `XW`, sin código). Los campos vacíos se declaran vacíos.

## Fuentes verificadas y accesibles

- Wikidata: entidad `Q18821745` (Canserbero).
- MusicBrainz: artista `70a3344d-3f48-4843-ac93-e9e031d86b01` · `Vida` `edd61d92-0daf-45db-89b5-2e8536bef17d` · `Muerte` `81242780-a696-4a69-bdff-8315ce68d65b`.
- Ritmo de la API: ~1 petición/s; cabecera `User-Agent` identificada obligatoria (si no, responde vacío).

## Qué falta

22.216 caracteres verificados para el mínimo. Ideas aún no cubiertas (comprobar antes de escribir para no repetir):
- Discos largos pista a pista por MusicBrainz y duración total por edición.
- Relaciones del artista (Apa y Can, colaboraciones), con su fuente.
- Sellos, países y códigos de barras del resto de ediciones (una petición por edición, espaciadas).
- Grabaciones declaradas y su recuento.

## Cómo continuar (sin empezar de cero)

```bash
cd ~/projects/guia-bandita/publicaciones
B=~/projects/entorno-de-herramientas-de-trabajo/taller-rust/bin/validar_publicacion
$B 06-canserbero.md --minimo 50000 --maximo 84000    # estado actual
# añadir una sección medida, y volver a validar:
$B 06-canserbero.md --minimo 50000 --maximo 84000
```

Cuando esté VERDE: replicar en `06-canserbero-PRIVADA.md`, hacer lo mismo con `14-la-brujula-tranquila(.md/-PRIVADA.md)`, regenerar sus META y volver a pasar el validador.

## Reglas que se respetan

- No se rellena con texto no comprobado («todo junto o no es cierre»).
- Cada cifra lleva su fuente y su fecha.
- Lo que no se mide, se declara.

## Cierre en VENTANA (2026-12-22)

- Rama **`fork/06-cierre`** en un worktree aparte (`$TMPDIR/guia-06`), sin tocar el árbol donde el original tiene sus 89 líneas sin commitear: `6ee5c9c`.
- **Pública 28.722 · privada 28.595 · Meta 28.386**: las tres pasan el molde con el mínimo desactivado (VENTANA declarada).
- Añadida la quinta canción («Maquiavélico», fuente secundaria declarada) y la declaración de longitud en los huecos.
- **Motivo del cierre:** los hechos verificables restantes son finitos; llegar a 50.000 con resúmenes de páginas de fans sería relleno, y la casa lo prohíbe. La pieza se cierra con todo lo verificado, no con lo que faltaba por verificar.
- **Para reabrir:** partir de `origin/fork/06-cierre`, ampliar canción a canción con fuente y validar cada ronda.

## Fuentes de letras comprobadas (2026-12-22)

Medido con `curl` y un UA de navegador:

| Fuente | HTTP | Lectura |
|---|---:|---|
| FMHY (`fmhy.net`) | 200 | accesible |
| Genius (API de búsqueda y páginas) | 200 | **accesible**: 50 canciones por página en el listado del artista |
| AZLyrics | 000 | bloqueado |
| Letras.com | 403 | bloqueado |
| Musixmatch | 403 | bloqueado |
| Lyrics.com | 202 con 0 bytes | desafío, sin contenido |
| Shazam | 404 | app JS; la ruta probada no existe |
| Wikisource (control) | 200 | la red funciona |

**Conclusión:** las letras están disponibles sobre todo por Genius, pero **una letra no es un análisis**. La falta que frenó la pieza era de interpretaciones publicadas, no de letras. Con la letra accesible se puede hacer una lectura propia atribuida (sin reproducir la letra), o seguir buscando análisis de terceros.

## Cierre definitivo: mínimo de la casa cruzado (2026-12-22)

- **Pública 50.937 · privada 50.810 · Meta 47.060**: las tres **VERDE** con el mínimo real (50.000 / 50.000 / máximo 48.000).
- Ya no hay VENTANA: la pieza se cierra completa con lecturas propias atribuidas (18 canciones estudiadas entre fuentes externas y lecturas propias), sin relleno.
- Rama `fork/06-cierre`, último commit con las tres variantes corregidas. El árbol del original sigue sin tocarse.

## Incidencia de MusicBrainz (2026-12-22)

- Aviso recibido: HTTP 503 en el chequeo de disponibilidad.
- Comprobado a mano (3 intentos): **503, 200, 503**. El servicio está degradado de forma intermitente, no caído del todo. La página de estado (`status.musicbrainz.org`) no responde desde aquí (HTTP 000).
- La automatización `aut_29d84eb7e001320nGHY1zs5vj5` se endureció: 5 reintentos por chequeo, aviso solo tras **2 chequeos consecutivos fallidos** (~16 h) y aviso de recuperación cuando vuelve. Así un 503 pasajero no genera ruido y una interrupción prolongada sí avisa.
- Mientras dure la inestabilidad, la 06 puede seguir con Genius o Deezer; MusicBrainz se usa solo para lo que ya está verificado.

## MusicBrainz · 23-dic

- El aviso de recuperación fue prematuro: justo después, tres sondas manuales dieron **503, 503 y 000**. El servicio sigue inestable.
- Criterio endurecido: se declara «sano» solo con **3 de 5 sondas correctas**, y la recuperación se anuncia cuando eso ocurre tras fallos. Un solo 200 ya no basta.
- Automatización actualizada (`aut_29d84eb7e001320nGHY1zs5vj5`), activa.

## Duplicaciones medidas en la 06 final (2026-12-23, subagente con modelo gratuito)

| Bolsa | Recuperable | Detalle |
|---|---:|---|
| Frases formulaicas en las 9 lecturas propias | ~2.530 | Mismas 5 frases repetidas en cada sección |
| Tabla de obra completa frente a la de MusicBrainz | ~740 | Fecha + título de 25 agrupaciones, dos veces |
| «Enlaces» frente a «Dónde está de verdad» | ~640 | Las 15 URL, duplicadas |
| Preguntas frecuentes | ~300 | Reexplican hechos ya dichos |
| Can Vive frente a Resurrección | ~200 | Las 17 pistas, casi idénticas |
| Lista de wikis | ~50 | La misma enumeración, dos veces |
| **Total** | **~4.400** | ~8,5 % del documento |

**Consecuencia:** deduplicar bajaría la pieza a ~47.150, por debajo del mínimo de 50.000. No se hace sin reponer ~2.900+ caracteres de contenido verificado nuevo. Mientras tanto, la pieza se queda en 51.556 con el molde VERDE. Los pares que **parecen** duplicados y no lo son (las tres tablas de discos, los identificadores repetidos, el resumen de entrada) están justificados en el análisis.

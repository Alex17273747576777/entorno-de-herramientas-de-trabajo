# Pieza 06 unificada · 2026-12-29

Decisión del dueño (2026-12-29): pieza nueva eligiendo lo mejor de cada copia y eliminar los duplicados anteriores. No se tocó ninguna clave (en particular, no se propone revocar la de OpenRouter).

## Reglas obedecidas (leídas, no de memoria)

- `~/projects/guia-bandita/00-REGLA-DE-LONGITUD.md`: rango de la casa **50.000–84.000** caracteres (`wc -m`). Excepción Meta medida: las versiones Meta se recortan a **48.000** quitando partes enteras del cuerpo y conservando el cierre (firma, meme, notas), declarándolo; se validan con `--minimo 0 --maximo 48000`.
- `~/projects/guia-bandita/00-POLITICA-DE-ENLACES.md`: en Meta solo enlaces seguros o citados por nombre; los riesgosos (fmhy.net, rentry.org/pgames, privateers.wiki, theindex.moe, everythingmoe.com, wotaku.wiki, ripped.guide) nunca aparecen en ninguna copia de la 06 (comprobado: 0 coincidencias).
- `00-MOLDE-MEJORADO.md`: mapa de 5–12 secciones fiel al contenido; correcciones visibles y fechadas, nunca silenciosas.
- Límites aplicados a esta unificación (los de la tarea, conformes a la regla): pública y PRIVADA ≥ 50.000 (y ≤ 84.000), META ≤ 48.000.

Nota de rango: la regla cita además un tramo Facebook de 50.000–65.000 y dice que si una pieza pasa del máximo de una plataforma «se parte para esa plataforma; no se recorta el contenido». La pieza unificada (78.825) está dentro del rango general de la casa pero por encima de ese tramo: para Facebook habría que partirla. Es la misma propiedad que ya tenían las copias del 28-dic (78.690 / 78.563); queda registrado como decisión abierta, no como defecto nuevo.

## Inventario antes (19 archivos `06-canserbero*.md`)

Caracteres = `wc -m` (Python `len` UTF-8, idéntico). SHA-256 recortado a 12.

| # | Ruta (relativa a $HOME o $TMPDIR) | Bytes | Caracteres | SHA-256 (12) |
|---|---|---:|---:|---|
| 1 | projects/guia-bandita/publicaciones/06-canserbero.md | 52868 | 51556 | 8ccef0cb504a |
| 2 | projects/guia-bandita/publicaciones/06-canserbero-PRIVADA.md | 52745 | 51429 | d8b084a6bc6f |
| 3 | projects/guia-bandita/publicaciones/06-canserbero-META.md | 48860 | 47540 | ece7b4b1f441 |
| 4 | projects/la-bandita-archivo/guia-bandita/publicaciones/06-canserbero.md | 52868 | 51556 | 8ccef0cb504a |
| 5 | projects/la-bandita-archivo/guia-bandita/publicaciones/06-canserbero-PRIVADA.md | 80459 | 78563 | f1ccddbeeec5 |
| 6 | projects/la-bandita-archivo/guia-bandita/publicaciones/06-canserbero-META.md | 48860 | 47540 | ece7b4b1f441 |
| 7 | projects/la-bandita-archivo/guia-bandita/ramas/fork-14-brujula-local/06-canserbero.md | 28521 | 27784 | dfdf796f146c |
| 8 | $TMPDIR/guia-06/publicaciones/06-canserbero.md | 52868 | 51556 | 8ccef0cb504a |
| 9 | $TMPDIR/guia-06/publicaciones/06-canserbero-PRIVADA.md | 52745 | 51429 | d8b084a6bc6f |
| 10 | $TMPDIR/guia-06/publicaciones/06-canserbero-META.md | 48860 | 47540 | ece7b4b1f441 |
| 11 | $TMPDIR/opencode/area-a-prueba/py/06-canserbero.md | 53790 | 52449 | e57a876c2b9d |
| 12 | $TMPDIR/opencode/area-a-prueba/py/06-canserbero-PRIVADA.md | 53667 | 52322 | a6681b52c605 |
| 13 | $TMPDIR/opencode/area-a-prueba/py/06-canserbero-META.md | 49490 | 48148 | 97875e668708 |
| 14 | $TMPDIR/opencode/area-a-prueba/rs/06-canserbero.md | 53790 | 52449 | e57a876c2b9d |
| 15 | $TMPDIR/opencode/area-a-prueba/rs/06-canserbero-PRIVADA.md | 53667 | 52322 | a6681b52c605 |
| 16 | $TMPDIR/opencode/area-a-prueba/rs/06-canserbero-META.md | 49490 | 48148 | 97875e668708 |
| 17 | $TMPDIR/opencode/verif06c/06-canserbero.md | 80582 | 78690 | 1967913a8299 |
| 18 | $TMPDIR/opencode/verif06c/06-canserbero-PRIVADA.md | 80459 | 78563 | f1ccddbeeec5 |
| 19 | $TMPDIR/opencode/verif06c/06-canserbero-META.md | 76049 | 74156 | c6a167cde6a1 |

Repos/ramas antes: `guia-bandita` en `fork/14-brujula` (HEAD f090a42, ahead 17, limpio); `la-bandita-archivo/guia-bandita` en `main` (HEAD 7a45a0373, limpio; su `publicaciones/06-canserbero.md` ya había sido «reconciliada a la versión limpia» quitándole 232 líneas, pero su PRIVADA quedó con el contenido completo del 28-dic: de ahí la divergencia clave); `$TMPDIR/guia-06` en `fork/06-cierre` (HEAD f090a42, limpio).

Verificación de ausencia de más copias: `find ~/projects "$TMPDIR" -name "06-canserbero*"` devolvió exactamente estas 19 rutas. En `$TMPDIR/guia-06/{publicaciones-viejas,borradores,partes,archivo-viejo}` no hay ningún `06-canserbero*` (los `06*` que allí existen son artefactos distintos: comentario fijado, preguntas frecuentes, piezas históricas de forks de lectores; no son copias de esta pieza y no se tocaron).

Hashes distintos antes: 8 contenidos únicos entre 19 archivos.

## Mapa de elementos únicos y decisión por elemento

Método: diff por secciones (`## …`) entre las copias y análisis de líneas únicas de cada archivo contra la unión de las demás (10 archivos representativos). Resultado: solo hay líneas únicas en `canon_META` (4), `verif_META` (2) y la copia local de ramas (5). Todo lo demás es contenido compartido en distintas combinaciones.

| Elemento | Dónde estaba | Decisión | Por qué |
|---|---|---|---|
| 🎙️ Cuarta canción estudiada: «De Mi Muerte» (797 car., con fuentes, 20-dic) | arch PRIVADA, verif (3), área py/rs (6). Ausente en canon (51556/51429/47540) y en local. El canon salta de Tercera a Quinta. | **Incorporada** a pública, PRIVADA y META nuevas. | Cierra el hueco de numeración. Ficha medida (pista 13 de `Muerte`, 3:42, MusicBrainz) y lecturas atribuidas declarando su debilidad («Lo que no se afirma»: sin fuente académica). Exactitud declarada, sin inventar. |
| Canciones 19-32 (14 secciones de lectura propia, 28-dic-2026; 26.255 car. en total): Decimonovena «Un Día en el Barrio» … Trigésima segunda «Epilogo» | arch PRIVADA (= verif PRIVADA) y verif pública/META. Ausentes en canon, área y local. | **Incorporadas íntegras** a pública y PRIVADA nuevas. En META **omitidas y declaradas** en la nota de recorte. | Completitud: el commit de origen (arch a0e9979f8) declara investigación en 4 lotes, auditoría independiente de las secciones 20-28 sin defectos, y con ellas Vida 17/17 y Muerte 14/14. En META son imposibles: la META regenerada sin recortar que ya existía (`verif06c`, 74.156) supera el tope de 48.000; por eso se omiten enteras y se declara, como manda la regla. No se re-consultaron hoy Genius/MusicBrainz: se reutiliza lo ya medido el 28-dic con sus limitaciones declaradas en cada sección («sin datos nuevos» se deja escrito en la propia pieza). |
| 🕳️ Huecos declarados corregido: «(resuelto el 2026-12-28: … la cuarta canción se integró ese día desde la copia del 20-dic.)» (231 car.) | arch, verif, área. En canon/local: «- Longitud por debajo del mínimo nuevo.» (134 car.) | **Incorporado**, actualizado a «resuelto el 2026-12-29 … cuarta y lecturas 19-32 … desde las copias del 20 y 28-dic». La línea del canon **descartada**. | La línea del canon es falsa: el propio canon ya medía 51.556 (> 50.000) y la pieza nueva 78.825. |
| `wc -m`: 50.937 en «🧪 Lo que se probó» | En **todas** las copias, incluida la canónica (que ya medía 51.556). | **Corregido** por re-medición a 78.825 / 78.698 / 47.576 según variante (no viene de ninguna copia). | Cifra desfasada dentro de la pieza; la regla exige medir, no estimar. Es el único número nuevo, y sale de `wc -m` sobre el archivo final. |
| Frase de unificación en «🔁 Actualización»: «Unificación editorial 2026-12-29: trío rehecho desde las copias existentes, sin datos nuevos.» | No existía. | **Añadida** a las tres variantes. | Corrección visible y fechada (molde), sin añadir datos. |
| Enlaces 🏠 «Dónde está de verdad» y 🔗 «Enlaces»: pública con URL completa (`https://…`, 15 recursos) frente a PRIVADA con 14 citados por nombre de dominio y Wikidata con URL en ambas | Patrón idéntico en canon, arch y verif (pública = verif, privada = arch). | **Conservados ambos patrones**, cada uno en su variante. | Es el diseño de la casa ya aplicado: la PRIVADA declara «14 enlace(s) se citan por nombre por no ser fuente oficial; la lista completa está en la versión pública». Ningún dominio de la lista riesgosa de la política aparece en ninguna variante. |
| 📤 Compartir sin enlaces (META) con meme, firma y notas del corte | canon META y verif META (idéntica). | **Conservada**, lista de recursos regenerada desde la sección Enlaces nueva (mismos 15 recursos, sin esquema). | Es el mecanismo de la regla para Meta: cierre completo conservado, recursos por nombre. |
| Transformación de enlaces en META (canon/verif): el script histórico borraba TLD y subdominios (`es.wikipedia.org` → `Es`, `open.spotify.com` → `Open`) y truncaba («**Fuentes:** Genius; Es», 2 líneas únicas solo en verif META) | canon META y verif META. | **Descartada** esa forma; en la META nueva solo se suprime el esquema `https://`/`http://`, conservando dominio y ruta íntegros. 0 «https://» en la META nueva. | El mangling pierde información y en verif llegó a truncar líneas (defecto). Suprimir solo el esquema cumple «sin enlaces» en Markdown conservando la cita exacta y comprobable. |
| Dos notas de recorte separadas para Meta (15-dic) | Solo en canon META (sus 4 líneas únicas, junto a 2 líneas de mapa). | **Descartada la duplicidad**; una sola nota combinada fechada 2026-12-29 (precedente: área/verif). | Sin duplicidades internas: misma declaración, una vez. |
| Mapa META truncado a la altura de Sexta/Séptima según la copia | canon META (hasta Séptima), verif/área META (hasta Sexta). | **Regenerado**: 12 entradas fieles a las primeras 12 secciones conservadas en la META nueva (molde: 5–12). | Prometer una sección ausente es fallo; el mapa nuevo solo lista secciones presentes. |
| META de área (py/rs, 48.148) | $TMPDIR/opencode/area-a-prueba/{py,rs}/***-META.md (idénticas entre sí). | **No usada como base**; incorporadas sus dos aportaciones válidas (Cuarta en META y nota de recorte única). | Incumple la regla: 48.148 > 48.000. Es la prueba de que el camino canon+Cuarta sin más recorte no cabe. |
| 5 líneas únicas de la copia local `ramas/fork-14-brujula-local` (27.784): (1) «consulta de hoy… 25 entradas» sin discrepancia; (2) «Todos los recursos citados en esta pieza:»; (3) nota pendiente de 40.000; (4) «`wc -m`: 13.440»; (5) «hay publicaciones hasta 2018» sin declarar | Solo allí. | **Descartadas todas.** | Son versiones anteriores superadas por la revisión f090a42: (1) falta la discrepancia 25 vs 28 medida después; (2) sustituida por «Enlaces de la ficha y de las fuentes principales…»; (3) falsa hoy (mínimo 50.000 desde el 15-dic); (4) era el conteo del 14-dic; (5) versión menos precisa que la canónica («declaradas hasta 2018» + aparte de entradas 2026 no confirmadas). La copia local además carece de las canciones 5-18 completas y de la 4ª y 19-32: no aporta nada aprovechable. |
| Copias idénticas (canon = arch = guia-06 en pública/META; canon PRIVADA = guia-06 PRIVADA; arch PRIVADA = verif PRIVADA; área py = área rs en las 3 variantes) | 11 de los 19 archivos. | **Descartadas como duplicadas** tras verificar que su contenido ya está incorporado en la pieza nueva. | 0 líneas únicas en la unión: nada se pierde al borrarlas. |
| «Lo que se probó», «Veredicto», índice de emojis, secciones de ficha/discografía y resto del cuerpo | Idénticos en todas las copias que los contienen. | **Conservados** tal cual de las copias base (verif para pública, arch para PRIVADA). | La unificación no reescribe el cuerpo: el diff de la pública nueva contra `verif06c` son exactamente 3 líneas (wc, Huecos, Actualización); el de la PRIVADA contra arch, las mismas 3. |

### Cómo quedó construida cada variante nueva

- **Pública** (`06-canserbero.md`): base `verif06c/06-canserbero.md` (= canon corregido f090a42 + Cuarta + 19-32 + Huecos corregido), con las 3 correcciones fechadas de arriba. No ha habido que reponer nada para llegar a 50.000: sobra (78.825).
- **PRIVADA**: base `la-bandita-archivo/.../06-canserbero-PRIVADA.md` (la copia distinta, 78.563), con las mismas 3 correcciones. Es la que aporta las secciones solo presentes en archivo.
- **META**: regenerada desde la pública nueva. Se omiten 22 secciones enteras y se declara en nota única al cierre: las 5 que ya omitía la META canónica (🪪 Ficha y alias, 📀 Obra completa, 🕯️ La muerte y sus dos fechas, 📦 Lo que una base de datos no guarda, 🎧 Playlist honesta) + 3 canciones (Séptima, Octava, Novena) + las 14 nuevas (19-32). Se conserva el cierre (Compartir con meme/firma/notas, hashtag y nota de recorte). Sin el recorte de Octava/Novena mediría 49.173 (> 48.000): se comprobó antes de borrar nada. Quedan 33 secciones `##` de 55.

## Inventario después (3 archivos: el trío canónico único)

| Ruta | Bytes | Caracteres | SHA-256 (12) | Estado vs regla |
|---|---:|---:|---|---|
| ~/projects/guia-bandita/publicaciones/06-canserbero.md | 80718 | **78825** | e35753bb953d | ≥ 50.000 y ≤ 84.000 ✓ |
| ~/projects/guia-bandita/publicaciones/06-canserbero-PRIVADA.md | 80595 | **78698** | bdeda39be52c | ≥ 50.000 y ≤ 84.000 ✓ |
| ~/projects/guia-bandita/publicaciones/06-canserbero-META.md | 48999 | **47576** | e72fdad668be | ≤ 48.000 ✓ (0 «https://») |

Medido con `wc -m` tras la escritura y coincidente con la cifra declarada dentro de cada archivo. Sin encabezados `##` duplicados (55/55/33 únicos). `find ~/projects "$TMPDIR" -name "06-canserbero*"` devuelve exactamente estas 3 rutas.

## Rutas eliminadas (16 archivos + 1 directorio vacío)

Eliminadas **solo después** de verificar el trío nuevo (caracteres dentro de regla):

1. `/data/user/0/ai.antialp/files/usr/tmp/guia-06/publicaciones/06-canserbero.md`
2. `/data/user/0/ai.antialp/files/usr/tmp/guia-06/publicaciones/06-canserbero-PRIVADA.md`
3. `/data/user/0/ai.antialp/files/usr/tmp/guia-06/publicaciones/06-canserbero-META.md`
4. `/data/user/0/ai.antialp/files/usr/tmp/opencode/area-a-prueba/py/06-canserbero.md`
5. `/data/user/0/ai.antialp/files/usr/tmp/opencode/area-a-prueba/py/06-canserbero-PRIVADA.md`
6. `/data/user/0/ai.antialp/files/usr/tmp/opencode/area-a-prueba/py/06-canserbero-META.md`
7. `/data/user/0/ai.antialp/files/usr/tmp/opencode/area-a-prueba/rs/06-canserbero.md`
8. `/data/user/0/ai.antialp/files/usr/tmp/opencode/area-a-prueba/rs/06-canserbero-PRIVADA.md`
9. `/data/user/0/ai.antialp/files/usr/tmp/opencode/area-a-prueba/rs/06-canserbero-META.md`
10. `/data/user/0/ai.antialp/files/usr/tmp/opencode/verif06c/06-canserbero.md`
11. `/data/user/0/ai.antialp/files/usr/tmp/opencode/verif06c/06-canserbero-PRIVADA.md`
12. `/data/user/0/ai.antialp/files/usr/tmp/opencode/verif06c/06-canserbero-META.md`
13. `/data/user/0/ai.antialp/files/home/projects/la-bandita-archivo/guia-bandita/publicaciones/06-canserbero.md`
14. `/data/user/0/ai.antialp/files/home/projects/la-bandita-archivo/guia-bandita/publicaciones/06-canserbero-PRIVADA.md`
15. `/data/user/0/ai.antialp/files/home/projects/la-bandita-archivo/guia-bandita/publicaciones/06-canserbero-META.md`
16. `/data/user/0/ai.antialp/files/home/projects/la-bandita-archivo/guia-bandita/ramas/fork-14-brujula-local/06-canserbero.md`
17. Directorio vacío resultante: `.../la-bandita-archivo/guia-bandita/ramas/fork-14-brujula-local/` (solo contenía el archivo 16).

No borrado, a propósito: ningún repo entero, ni `publicaciones/comentarios/06-comentario-fijado.md`, ni `partes/06-preguntas-frecuentes.md`, ni los `06*` históricos de `archivo-viejo/` (no son copias de la pieza 06-canserbero). Esos repos quedan con los 3–4 borrados **sin commitear** (evidencia: `git -C "$TMPDIR/guia-06" status` = 3 ` D`; `git -C ~/projects/la-bandita-archivo/guia-bandita status` = 4 ` D`; el repo padre `la-bandita-archivo` muestra los mismos como ` D guia-bandita/…`). Commitearlos allí o no queda como decisión del dueño/Jarvis; aquí no se forzaba nada ajeno.

## Commit

- Repo: `~/projects/guia-bandita`, rama `fork/14-brujula`.
- Commit local (sin push): **3076d77** — «06: pieza unificada desde todas las copias (78.825 / 78.698 / 47.576) - incorpora la cuarta y las canciones 19-32, META regenerada dentro del tope». 3 archivos, +578/−70. Estado: `ahead 18`, árbol limpio.

## Verificación hecha

- `wc -m` de las tres variantes contra la regla antes de borrar (78825 / 78698 / 47576).
- Diff línea a línea pública-nueva vs `verif06c` y PRIVADA-nueva vs arch: solo las 3 correcciones declaradas.
- 0 dominios riesgosos de la política en las tres variantes; META con 0 `https://`.
- Sin encabezados duplicados; firma y meme presentes en las tres.
- `find` posterior en `~/projects` y `$TMPDIR`: solo el trío canónico.

## Abierto / decisiones

- Tramo Facebook (50.000–65.000): para publicar en Facebook habría que partir la pieza (regla: no recortarla). Sin decisión tomada aquí.
- Borrados sin commitear en los repos duplicados (`guia-06` en $TMPDIR y `la-bandita-archivo/guia-bandita`): commitear el borrado allí o dejar que esas copias de repo mueran en $TMPDIR.
- No se re-consultaron hoy las fuentes (Genius/MusicBrainz): el contenido 19-32 y la 4ª se aceptan tal como fueron medidos el 20/28-dic, con sus limitaciones declaradas. Si se quiere re-medición en vivo, es trabajo aparte.

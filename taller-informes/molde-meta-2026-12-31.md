# Molde META — corrección del defecto de regeneración — 2026-12-31

Repo: `entorno-de-herramientas-de-trabajo` · Ámbito: `taller-herramientas/generar_variantes.py` + `taller-herramientas/tests/test_generar_variantes.py` + este informe.
Fuente del defecto: `~/projects/guia-bandita/INFORME-variantes-comentarios-2026-12-31.md` §M23 (guía solo lectura: no se escribió nada allí; verificado con `git status` limpio en `publicaciones/`).
Esqueleto guardado en disco al inicio de la sesión y rellenado con la evidencia medida el 2026-12-31.

## Resumen

- El defecto no era un solo fallo sino tres en cadena (ver Causa raíz): la nota de recorte no se cuenta al medir, el bucle la duplicaba en cada pasada, y el mapa se rehacía después de medir. Encima, `recortar` solo sabe borrar partes enteras desde la última hacia atrás, así que cualquier exceso pequeño se pagaba con la parte recién ganada.
- Fix mínimo solo en `generar_variantes.py` (sin tocar `recortar_meta.py`, fuera de ámbito): una sola pasada efectiva con la nota consolidada, el mapa rehecho **antes** de medir, y pelado por párrafos finales para excesos pequeños antes de borrar otra parte entera.
- Resultado medido regenerando en `$TMPDIR` desde las bases actuales de guia-bandita: 01, 03, 08 y 10 cumplen META ≤48.000 VERDE, sin perder ninguna sección presente en la META del repo y con una sola nota de recorte; 10 conserva «La Bandita 164»; 03/08 recuperan los titulares de 67/114 que el repo había perdido. Las 7 de regresión (02/04/05/07/09/11/15) reproducen **byte a byte** las META commiteadas en guia `f86692a`.

## Causa raíz (con citas script:línea)

Citas al código anterior al fix salvo indicación contraria; los números de línea nuevos se dan en §Fix.

1. **`recortar()` no cuenta su propia nota.** En `taller-herramientas/recortar_meta.py:31` el bucle mide `len(cuerpo) + len(cierre) > CAP` (48.000) y solo después, en `:58-63`, añade la nota de recorte (~260-600 car. según partes omitidas). El resultado puede salir ya por encima del tope pese a que el bucle «terminó». Medido en la 03: cuerpo+cierre ≤48.000 y total con nota 48.182.
2. **El bucle de `generar` duplicaba la nota en cada pasada.** `generar_variantes.py` (antiguo :147-151) re-llamaba a `recortar(meta)` mientras `len(meta) > 48000`, pero `recortar` toma como cierre todo lo que sigue al primer titular de cierre (`recortar_meta.py:26-29`): la nota anterior quedaba **dentro** del cierre y se añadía una nota nueva al final (`:63`). Cada nota extra (~287 car.) empujaba otra vez sobre el tope y la pasada siguiente borraba otra parte entera para compensarla — espiral: en la 01, 5 notas y 3 secciones menos (traza medida: iter1 quita §§2-7 de «La Bandita 14»; iter2 = corte de párrafo con partida multilínea; iter3/4/5 borran §8, §7 «Qué significa inestable» y §6 «Cuando cambias de una app a un fork», una por nota). En 03/08 la segunda pasada borra la parte 67/114 entera y deja 2 notas de una parte cada una, cuando el repo tiene 1 nota con las dos.
3. **`rehacer_mapa` corría después de medir.** Antiguo `generar_variantes.py:152-153`: el mapa se rehacía tras el bucle, sin volver a comprobar el tope. El mapa nuevo añade caracteres (01: +339; 03: +232; 10: +197): la 10 salía de `recortar` en 47.871 y el mapa la dejaba en 48.068 ROJA; la 01 terminaba el bucle en 47.852 y el mapa la dejaba en 48.191 ROJA.
4. **Orden de borrado «última parte primero» sin ajuste fino.** `recortar_meta.py:33-36` (y el respaldo `:45-47`) siempre borra la última parte/sección; su corte por párrafo (`:50-57`) solo actúa cuando ya no queda nada que borrar por partes. Por eso en la 10 cualquier re-recorte para arreglar 68 car. borraba justo «La Bandita 164» (1.287 car. en la base), la parte que la regeneración acababa de ganar (el repo la había omitido junto a la 165, ver su nota).
5. **La partida de párrafo de `recortar()` trae saltos de línea.** En `recortar_meta.py:56` la partida es `"…" + cuerpo[corte:].strip()[:50]` y en `:60` solo se le recortan los extremos: si el corte cae antes de un `---\n\n# La Bandita 14…`, la nota incrusta ese titular falso al final del fichero (observado en la regeneración de la 01 antes del fix).

Hipótesis descartadas al medir: no es el mapa de la pieza (los conteos antes/después del bucle lo descartan: el exceso ya existía antes de `rehacer_mapa` en 03/08 y el mapa solo suma el resto), ni un defecto de `neutraliza_dominios`/hashtags (la traza pre-recorte da 51.570/51.352/51.222/51.579 y el exceso nace en el bucle de recorte).

## Fix aplicado

Solo `taller-herramientas/generar_variantes.py` (+9/-… neto +101/-9 según `git diff --stat`):

- `:22`: se importa también `INICIO_CIERRE` de `recortar_meta` (sin modificar ese módulo).
- `:124-133` `_sin_nota_recorte`: retira la nota que `recortar()` añadió al final antes de cualquier otra medición o pasada. Invariante nueva: **ninguna pasada ve una nota anterior**, así que no puede duplicarse ni inflar el cierre.
- `:136-147` `_nota_recorte`: reconstruye la misma nota de `recortar_meta.py:58-62` (mismo texto, mismo ensamblado) con cada partida aplanada a una línea (`re.sub(r"\s+", " ", q)`): elimina el falso titular multilínea sin cambiar ni un carácter en las partidas normales de una línea.
- `:150-185` `_recortar_parrafo_final`: para un exceso pequeño, pela el último párrafo del cuerpo (antes del cierre) y lo declara como partida `…`. Nunca se lleva un titular con contenido en el mismo bloque; un titular ya suelto (sección pelada hasta quedarse sin contenido) sí se retira y se declara como partida-titular. Las peladas seguidas comparten una sola partida `…` (un solo corte de cola declarado una vez).
- `:188-219` `_ajustar_meta`: orden correcto — `recortar` una vez → quitar su nota → `rehacer_mapa` → añadir la nota consolidada → **medir con todo dentro** (≤48.000). Si sobra: primero pelar párrafos finales (exceso pequeño sin perder la parte ganada); solo si no se puede pelar, llamar otra vez a `recortar` **sin nota delante** y acumular partidas. Tope de 200 pasadas y salida honesta sin caber si `recortar` no puede quitar más (no ocurre en las 11 piezas medidas).
- `:244-245`: el antiguo bucle `:146-153` se sustituye por `meta, quitadas = _ajustar_meta(meta)`.

Qué NO se tocó y por qué: `recortar_meta.py` (fuera del ámbito exclusivo de esta tarea; su comportamiento se compensa desde `generar` sin cambiar su contrato para otros llamantes como su propio `main()`), la generación PRIVADA (verificado: las 11 PRIVADA regeneradas son byte-idénticas antes/después del fix), y ninguna pieza de guia-bandita (solo lectura; esta corrección no regenera el repo de la guía: aplicar el molde corregido allí es una pasada posterior de la casa).

## Pruebas antes / después (regeneración en $TMPDIR desde bases de guia-bandita)

Método: copias de `~/projects/guia-bandita/publicaciones/NN-*.md` a `$TMPDIR/molde-antes/` (molde original) y `$TMPDIR/molde-despues/` (molde corregido), corrida con `--forzar` en ambas; comparación de secciones `^#{1,2} ` y conteo de notas contra la META actual del repo. «Antes» reproduce exactamente las cifras del informe §M23.

| Pieza | META repo actual | Antes (molde original) | Después (molde corregido) | Secciones del repo perdidas | Notas |
|---|---|---|---|---|---|
| 01-empezar-aqui | 47.793 VERDE | 48.191 **ROJA**, pierde «6 · Cuando cambias de una app a un fork» y «7 · Qué significa inestable» | **47.793 VERDE** | ninguna (cuerpo línea a línea idéntico al repo; solo difiere el texto de la partida de párrafo dentro de la nota) | 5 → **1** |
| 03-ecosistema-open-source | 45.813 | 46.100 (solo nota duplicada, +287) | **47.911 VERDE** | ninguna; recupera el titular «La Bandita 67» y sus §§1-4 que el repo había omitido (cola pelada por párrafos) | 2 → **1** |
| 08-datos-y-verdad | 46.516 | 46.803 (solo nota duplicada, +287) | **47.972 VERDE** | ninguna; recupera «La Bandita 114» y §§1-3 que el repo había omitido | 2 → **1** |
| 10-el-taller-de-la-casa | 46.844 VERDE | 48.068 **ROJA** (+68 sobre el tope; un re-recorte borraba «La Bandita 164») | **47.978 VERDE** | ninguna; **conserva «La Bandita 164 · La bitácora del taller»** y sus §§1-3 (solo se pela el párrafo final de su §3, declarado en la nota) | 1 → **1** |

Criterio de éxito por pieza (≤48.000, sin perder secciones del repo, sin nota duplicada): **cumplido en las 4** (verificado por script sobre las regeneraciones: `TODO_CRITERIO: True`).

### Regresión 02/04/05/07/09/11/15 (META commiteadas en guia f86692a)

| Pieza | META f86692a | Tras el fix | ¿Idéntica? |
|---|---|---|---|
| 02-aprender-y-construir | 47.853 | 47.853 | **byte a byte idéntica al repo** |
| 04-ayudar-y-entender | 47.576 | 47.576 | **byte a byte idéntica al repo** |
| 05-fundamentos | 47.950 | 47.950 | **byte a byte idéntica al repo** |
| 07-shizuku-omnishizuku | 47.727 | 47.727 | **byte a byte idéntica al repo** |
| 09-aprender-a-programar | 47.760 | 47.760 | **byte a byte idéntica al repo** |
| 11-sistemas-y-hardware | 47.478 | 47.478 | **byte a byte idéntica al repo** |
| 15-grabar-llamadas | 47.697 | 47.697 | **byte a byte idéntica al repo** |

### Otras verificaciones ejecutadas

- `pytest taller-herramientas/tests/test_generar_variantes.py`: **3 passed** (nuevo; casos sintéticos de la 10 —parte ganada que sobrevive y una sola nota—, de la 01 —sin falso titular en la nota— y de integración `generar()` escribiendo META VERDE). Con el molde original el test ni siquiera importa (el helper no existía); la discriminación conductual fuerte es la tabla antes/después de arriba con las piezas reales.
- `pytest taller-herramientas/tests/`: **42 passed**. `ruff check` sobre los dos ficheros del fix: limpio. `py_compile` OK.
- PRIVADA de las 11 piezas: byte-idéntica antes/después del fix (la ruta PRIVADA no se tocó).
- `git status` en guia-bandita `publicaciones/`: limpio (solo lectura respetada).

## Escaneo de secretos (previo a commit)

Escaneo por formas reales (`ghp_…`, `github_pat_…`, `sk-…`, `glpat-…`, `PRIVATE KEY`, `AKIA…`) sobre las 3 rutas de este commit: **0 formas reales** (no se imprimió ningún valor).

## Git — commit y push

- Commit solo de `taller-herramientas/generar_variantes.py`, `taller-herramientas/tests/test_generar_variantes.py` y este informe (hay tareas paralelas en el árbol —lote H y foto FMHY— cuyos ficheros no se incluyen). `fetch` previo de `origin` (GitHub) y `gitlab` (GitLab), sin force-push; ante rechazo non-fast-forward: `pull --rebase --autostash` y reintento.
- Verificación `ls-remote`: GitHub = GitLab = HEAD (hash en la entrega del chat; este informe no puede citar el hash de su propio commit).

## Riesgos / decisiones pendientes

1. **`recortar_meta.py` sigue sin contar su nota** para quien lo llame directamente (p. ej. su propio `main()` sobre `*-META.md` ya recortados): el defecto de origen sigue allí; se compensó desde `generar_variantes.py` por el ámbito exclusivo de esta tarea. Si la casa quiere el invariante en el propio `recortar`, es una corrección separada en ese módulo (reservar el tamaño estimado de la nota dentro de su bucle).
2. **Las META de guia-bandita no se han regenerado** (solo lectura): 01 quedaría esencialmente como está (cuerpo idéntico); 03/08/10 ganarían los titulares recuperados si la casa pasa el molde corregido. Decisión de la casa, no de esta tarea.
3. El pelado por párrafos puede dejar una sección con menos párrafos de los que tenía (siempre declarado en la nota como partida `…`): es el mismo tipo de corte que ya hacía el último recurso de `recortar`, pero ahora se usa también para excesos pequeños en vez de borrar la parte entera.
4. El bucle de `_ajustar_meta` tiene tope de 200 pasadas y devuelve la mejor candidata si `recortar`/el pelado no pueden quitar más (saldría ROJA y visible en la verificación de `generar`, no silenciosa). No ocurre en ninguna de las 11 piezas medidas.

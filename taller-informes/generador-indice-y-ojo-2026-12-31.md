# Corrección generador de índice y `ojo_indices.py` — 2026-12-31

- **Fecha:** 2026-12-31
- **Ámbito:** solo `taller-herramientas/generar-indice-publicaciones.py`, `taller-herramientas/ojo_indices.py`, tests en `taller-herramientas/tests/` (`test_generar_indice.py`, `test_ojo_indices.py`) y este informe.
- **Origen:** `taller-informes/foto-publicaciones-2026-12-31.md` (M86) y `taller-informes/ojo-indices-fmhy-2026-12-31.md` (M56).
- **Base de partida:** `HEAD` `7b2b918` (`main` sincronizado en GitHub y GitLab).
- **Desviación justificada respecto a la Norma 1 (`reglas/NORMAS-PERMANENTES-2026-12-31.md`):** ambas herramientas son scripts Python preexistentes del taller (solo biblioteca estándar, sin dependencias externas). Se aplica fix mínimo en sitio para corregir los dos defectos concretos sin portar de lenguaje ni añadir bibliotecas externas.

## 1) Generador de índice: punto ciego del nº 14 duplicado

- **Causa raíz (`script:línea`, antes del fix en `7b2b918`):**
  - `taller-herramientas/generar-indice-publicaciones.py:20-23`: `re.match(r"(\d+)-", f.name)` y `n = int(m.group(1))` capturan únicamente el prefijo numérico y descartan el slug del fichero.
  - `taller-herramientas/generar-indice-publicaciones.py:14,32`: `piezas[n][tipo]` indexa solo por número y tipo de variante. Como `sorted(G.glob("*.md"))` (`:16`) procesa `14-la-brujula-tranquila*` antes que `14-lista-literaria*`, el segundo trío sobrescribe silenciosamente al primero.
  - Evidencia reproducible antes del fix (copia en `$TMPDIR/fix-indice-antes/` con `salida` redirigida):
    `16 piezas · 48 ficheros de publicación · 0 comentarios fijados (fuera del índice).`
    y solo una fila 14: `| 14 | Una lista literaria para el día a día | 50,062 VERDE | 50,177 VERDE | 46,803 VERDE | **VERDE** |`.
  - Nota relacionada de M86 (fuera de este fix mínimo): `generar-indice-publicaciones.py:16` usa `G.glob("*.md")` no recursivo, por lo que los 11 ficheros de `comentarios/` no se recorren y el contador de comentarios queda en `0`. No se cambia a recursivo para mantener el fix mínimo y evitar incluir subcarpetas ajenas.
- **Fix mínimo:**
  - Se extrae `parsear_nombre(nombre)` -> `(numero, slug, tipo)` y se encapsula la generación en `generar_indice(carpeta=G, validador=B, hoy=HOY)` con `main()` bajo `if __name__ == "__main__":` (mismo comportamiento por defecto y misma línea `salida = ...`).
  - La clave del diccionario pasa de `piezas[n][tipo]` a `piezas[(n, slug)][tipo]`.
  - Se cuenta `por_numero`; cuando un número tiene más de un trío, se añade un aviso (`> **Aviso de numeración duplicada:** 14 (2 tríos).`) y la columna `#` muestra `14 (la-brujula-tranquila)` y `14 (lista-literaria)` manteniendo el formato `01`..`16` para los números únicos.
  - El resumen impreso incluye también `ficheros`.
- **Prueba solo lectura (copia en `$TMPDIR/fix-indice-despues/`, salida redirigida, sin escribir en `guia-bandita` ni en `docs/`):**
  - Comando:
    ```bash
    sed 's|salida = .*|salida = pathlib.Path(__file__).resolve().parent / f"INDICE-DESPUES-{HOY}.md"|' \
      taller-herramientas/generar-indice-publicaciones.py > "$TMPDIR/fix-indice-despues/generar-indice-publicaciones.py"
    python3 "$TMPDIR/fix-indice-despues/generar-indice-publicaciones.py"
    ```
  - Resultado:
    - `piezas: 17 · ficheros: 51 · variantes VERDE: 50 · ROJO: 1 · piezas todas VERDE: 16`
    - `**17 piezas** · 51 ficheros de publicación · 0 comentarios fijados (fuera del índice).`
    - `> **Aviso de numeración duplicada:** 14 (2 tríos).`
    - `| 06 | Canserbero: la ficha dice esto, la música dice más | 78,825 VERDE | 78,698 VERDE | 47,576 ROJO | **ROJO** |`
    - `| 14 (la-brujula-tranquila) | La brújula tranquila: lecturas y consejos para el día | 50,648 VERDE | 50,723 VERDE | 47,341 VERDE | **VERDE** |`
    - `| 14 (lista-literaria) | Una lista literaria para el día a día | 50,062 VERDE | 50,177 VERDE | 46,803 VERDE | **VERDE** |`
    - Único fallo: `- **06 META** (06-canserbero-META.md, 47,576 car.): C22: token con forma de dominio en versión Meta: «www.allmusic.com»`.
- **Test sintético con dos tríos del mismo número:** `taller-herramientas/tests/test_generar_indice.py` (2 tests: `test_parsear_nombre` y `test_dos_trios_mismo_numero_no_se_pisan`, incluyendo un fallo `ROJO` en el primer trío `14-la-brujula-tranquila-META.md` para comprobar que no se pierde). Ambos OK.

## 2) `ojo_indices.py`: sin ruta por argumento

- **Causa raíz (`script:línea`, antes del fix en `7b2b918`):**
  - `taller-herramientas/ojo_indices.py:23-28`: `WIKI`, `ESTADO` e `INFORME` estaban fijados relativos a `RAIZ`, sin opción de ruta por argumento; solo `OJO_PROFUNDIDAD` (`2`) y `OJO_TOPE` (`1500`) se leían de entorno.
  - `taller-herramientas/ojo_indices.py:32-39`: `semillas()` leía el global `WIKI` sin parámetro.
  - `taller-herramientas/ojo_indices.py:71-110`: `main()` no tenía `argparse` ni inspeccionaba `sys.argv`.
  - Evidencia reproducible antes del fix (copia en `$TMPDIR/ojo-antes/taller-herramientas/ojo_indices.py --help`): ignoraba `--help`, ejecutaba `main()` igualmente, escribía `indices-2026-12-31.json` con `"total": 0` y salía con `EXIT=0`.
- **Fix mínimo (`--wiki`, `--profundidad`, `--tope`):**
  - Se añade `argparse` (stdlib) en `parsear_args(argv=None)` con exactamente las tres opciones solicitadas: `--wiki`, `--profundidad` y `--tope` (más `-h`/`--help` estándar de `argparse`).
  - Compatibilidad preservada: los valores por defecto siguen siendo `WIKI` (`RAIZ / "edit" / "docs" / "misc.md"`), `OJO_PROFUNDIDAD` (defecto `2`) y `OJO_TOPE` (defecto `1500`). Los valores negativos en `--profundidad` o `--tope` se rechazan con código `2`.
  - `semillas(wiki=None)` acepta la ruta por parámetro (manteniendo compatibilidad si se llama sin argumentos) y aplica `expanduser()`.
  - `main(argv=None)` crea el directorio padre de `ESTADO` e `INFORME` si no existe (`mkdir(parents=True, exist_ok=True)`), respetando los topes de profundidad y cantidad.
  - Nota: no se añaden flags ajenos (`--estado`, `--informe`, etc.) para ceñirse exactamente a lo pedido.
- **Prueba `--help`:**
  - `python3 taller-herramientas/ojo_indices.py --help` -> exit `0`, muestra exactamente `[-h] [--wiki WIKI] [--profundidad PROFUNDIDAD] [--tope TOPE]`, no ejecuta rastreo ni crea `_informes/`.
  - `OJO_PROFUNDIDAD=0 OJO_TOPE=77 python3 taller-herramientas/ojo_indices.py --help` -> confirma lectura de entorno (`actual: 0`, `actual: 77`).
- **Prueba profundidad 0 con `--wiki ~/projects/fmhy-edit/docs/misc.md`:**
  - Ruta real verificada: `/data/user/0/ai.antialp/files/home/projects/fmhy-edit/docs/misc.md` (171,701 bytes).
  - Ejecutada desde copia en `$TMPDIR/ojo-despues/taller-herramientas/ojo_indices.py` para no crear `_informes/` en el repo:
    `python3 "$TMPDIR/ojo-despues/taller-herramientas/ojo_indices.py" --wiki "$HOME/projects/fmhy-edit/docs/misc.md" --profundidad 0 --tope 1500`
  - Ventana UTC: `2026-12-31T13:59:52Z` -> `2026-12-31T14:04:16Z` (4m 25s), `EXIT=0`.
  - Conteo JSONL verificado: `prof: {0: 127}` (ninguna expansión a profundidad 1), `codigos: {'200': 123, '401': 1, '429': 1, 'error': 2}`.
  - Resumen JSON por fuente: `github` 14 (14 vivos), `fmhy` 1 (1 vivo), `codeberg` 2 (2 vivos), `otro` 110 (106 vivos, 2 muertos HTTP ≠ 200, 2 `error`). Total: **127** semillas.
  - No-200 HTTP: `[401] https://cs.rin.ru/forum/viewtopic.php?f=10&t=95461`, `[429] https://xranks.com/`.
  - Errores transitorios de red/respuesta en esta corrida (en M56 fueron 200): `https://privateers.wiki/`, `https://adminforge.de/#services`.
- **Tests sintéticos:** `taller-herramientas/tests/test_ojo_indices.py` (4 tests: `--help` sin rastreo y sin flags extra, parseo/validaciones, `semillas(wiki)` con fixture, y `profundidad=0` + `tope=1` con `medir` simulado). Todos OK.

## Suite y nube

- **Suite `taller-herramientas/tests/`:** `python3 -m unittest discover -s taller-herramientas/tests -v` -> **48 tests en 12.387s, OK** (baseline antes de los nuevos tests: 42 OK; +2 `test_generar_indice.py`, +4 `test_ojo_indices.py`).
- **Escaneo de secretos:** `grep -rnE` sobre los 5 ficheros del ámbito (2 scripts, 2 tests y este informe) buscando patrones de claves AWS/GitHub/GitLab/OpenAI/Google/Slack/PEM/Bearer y asignaciones literales de credenciales -> **0 hallazgos**.
- **Commit y remotos GitHub/GitLab:** se commitean exclusivamente los 5 ficheros del ámbito (sin incluir `taller-trabajo/auditoria-issues/`, untracked ajeno detectado en el árbol) en `main`, con push a `origin` (GitHub) y `gitlab` (GitLab). El hash exacto del commit y la verificación de ambos pushes se reportan en el mensaje de cierre (un commit no puede incluir su propio hash en un fichero commiteado).

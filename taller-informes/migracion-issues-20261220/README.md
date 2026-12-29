# migracion-issues-20261220 · copia versionada

Procedencia y evidencia de la copia, registrada el **2026-12-29** (fila M60 del
inventario maestro `taller-informes/pendientes-maestro-2026-12-29.md`).

- **Origen (no es repo git):** `~/projects/migracion-issues/` — sin `.git`
  (`git rev-parse` allí: «not a git repository»); los originales **no se han
  borrado ni modificado**, esta carpeta es una copia verbatim.
- **Fecha de los originales:** 2026-12-18 (`kisara-*`) y 2026-12-20
  (`AniZen`/`Kototoro`/`ShinKu`).
- **Método:** `cp` sin transformación + verificación `sha256sum` origen =
  destino en los 5 ficheros (OK en los 5, hashes abajo).
- **Escaneo de secretos (2026-12-29), antes de copiar:** patrones de token
  (`ghp_`/`github_pat_`, `glpat-`, `AKIA…`, clave privada, `Bearer …` con
  valor, `sk-…`, asignaciones `api_key/secret/password/token=…`) = **0
  secretos reales** en los 5 JSON y en `clasificar_candidatos.py`.
  Único roce en un grep laxo: el literal `Bearer $TOKEN` (placeholder, sin
  valor) dentro del cuerpo de un issue de `Kototoro-20261220.json`; el patrón
  estricto con valor no casa.

## Ficheros (nombre · bytes · sha256 · contenido)

| Fichero | Bytes | SHA-256 | Contenido |
|---|---:|---|---|
| `AniZen-20261220.json` | 39145 | `7019bbfc94933f4cdfe85dc97acc5cdc9b7b8ff0597c1e283ee9f5f619d4f899` | 9 issues (`#1`–`#9`, todos `CLOSED`): claves `body, closedAt, createdAt, number, state, title, url` |
| `Kototoro-20261220.json` | 39085 | `39bada8f34b19967a3ca8040f7fe285a4c370b5167ed8d4187837a03666c9455` | 13 issues (`#1, #2, #3, #4, #5, #6, #7, #8, #9, #11, #13, #16, #23`, todos `CLOSED`), mismas claves |
| `ShinKu-20261220.json` | 35946 | `0feab0670eeee6a27a07c42bde2fb80c65af97fac7d4d6d2069b6624510f7876` | 9 issues (`#1`–`#9`, todos `CLOSED`), mismas claves |
| `kisara-20261218.json` | 9422 | `82b48859889f226806cf002987251d20073153eaca3db132f985ee4fdbe7e268` | 4 issues (`#1`–`#4`, todos `CLOSED`), mismas claves |
| `kisara-traslado.json` | 634 | `9430d02b76fbd13c57e5491f9e87491bdafac8857ed280b8f1b42346b4699bfb` | 4 traslados local→nueva (`local, titulo, nueva`): `1→ifritraen/kisara#4`, `2→#5`, `3→#6`, `4→#7` |

Total copiado: 124.232 bytes en 5 JSON. Los cuerpos (`body`) se versionan tal
cual constaban en disco el 2026-12-20/18; no se ha regenerado nada desde la API.

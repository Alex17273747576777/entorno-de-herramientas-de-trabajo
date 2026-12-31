# Chequeos API 2026-12-31 (M69 + M47 + M75)

> Informe de la tarea M69+M47+M75 del maestro. Esqueleto creado primero en disco y
> rellenado sobre el mismo fichero (no se creó otro informe).
> Fecha de medición: **2026-12-31 ~13:06 UTC** (`gh` autenticado, solo lecturas; HTTP con `curl`).
> Ámbito: este informe y la actualización fechada 2026-12-31 en `docs/CHECKPOINT-ACTUAL.md`.
> No se tocaron los ficheros paralelos del árbol (`taller-herramientas/generar_variantes.py`
> modificado por la tarea del molde y los informes sin trackear foto/molde/ojo).

## M69 — CHECKPOINT-ACTUAL.md actualizado a 2026-12-31

- **Qué se hizo:** se añadió una sección nueva `## Actualización 2026-12-31 (cierre H,
  punteros al maestro 2026-12-29, chequeos API M47/M75 y automatizaciones)` en las
  **líneas 3–9** de `docs/CHECKPOINT-ACTUAL.md`, siguiendo el patrón del propio fichero
  (secciones newest-first tras el título). El histórico (sección 2026-11-27 desde la
  línea 11 y todo lo anterior) quedó **intacto, sin reescribir**: el diff de ese fichero
  es solo adición antes de la sección 2026-11-27 (total tras la edición: 284 líneas).
- **Contenido añadido:**
  - Punteros a `taller-informes/pendientes-maestro-2026-12-29.md` (**98 filas** M01…,
    recontadas hoy con `^\|\s*M\d+` sobre sus 203 líneas) y a
    `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md` (75 líneas, acta/tracker 2026-12-29).
  - Estado nube: entorno `fb5e420` con GitHub = GitLab = HEAD; `guia-bandita` en
    `f86692a` (rama `fork/14-brujula`; `ls-remote origin refs/heads/fork/14-brujula`
    = `f86692ad7bea315b726b7e3b0e70ecb1dc990b3f`, igual que el HEAD local).
  - Lote H cerrado a 31-dic, con residuales abiertos **P-01/P-02**.
  - Automatizaciones: trimestral **activa**, próxima **2027-01-01 09:00
    America/Santo_Domingo**; regresión semanal `aut_2cc33b084001XAus31f56vVTeW`
    los lunes 09:00, creada 2026-12-31; **dos automatizaciones de 8h pausadas**
    tras el fallo del 24-dic.
  - Síntesis de M47/M75 con puntero a este informe.

## M47 — kisara (actividad real) y Miyomi (licencia NOASSERTION)

Contexto del encargo: `docs/HIPER-LISTA-PENDIENTES-2026-12-25.md:57` («Comprobar actividad
real de kisara (último push 1-oct, ★2) … y aclarar la licencia NOASSERTION de Miyomi»),
y fila M47 en `taller-informes/pendientes-maestro-2026-12-29.md:92`.

### Identificación de los repos en los censos/docs del workspace (previa a `gh`)

- **kisara (upstream): `ifritraen/kisara`** — identificación consistente en varias fuentes:
  - `docs/INFORME-ECOSISTEMA-2026-12-20.md:17` y `:93`: `ifritraen/kisara | 2 ★ | Apache-2.0 | 2026-10-01`.
  - `taller-informes/migracion-issues-20261220/kisara-traslado.json`: traslados a
    `github.com/ifritraen/kisara/issues/4`…`#7`.
  - `docs/EVALUACION-YAKUYOMI-2026-12-22.md:84`: `ifritraen/kisara | 2 | 2026-10-01`.
  - Coincide exactamente con el contexto HIPER:57 (push 1-oct, ★2).
  - Distinto y separado: el fork del dueño `Alex17273747576777/kisara`
    (`taller-informes/kisara.md:8`, «Repositorio del dueño»); se midió también, como
    control, para no confundir la actividad del fork con la del upstream.
- **Miyomi: `miyomiorg/Miyomi`** — identificación consistente:
  - `taller-informes/mega-censo-2026-12-22/INFORME.md:20` y `censo.csv:12`:
    `miyomiorg/Miyomi | master | NOASSERTION | 2026-12-21`.
  - `docs/MATERIAL-MIYOMI-2026-12-21.md:16` y `docs/FICHAS-CONTRIBUTE-MIYOMI-2026-12-22.md:147-148`
    (issues #99/#100 en `miyomiorg/Miyomi`).
  - Hay forks homónimos en el censo (p. ej. `mikkiio/Miyomi`), pero el repo del censo y de
    los issues es `miyomiorg/Miyomi`; no hay ambigüedad en las fuentes del workspace.

### Medición propia con `gh` — 2026-12-31 (solo lecturas)

| Repo | pushedAt | Estrellas | Licencia (`licenseInfo` / REST) | Archivado |
|---|---|---|---|---|
| `ifritraen/kisara` | **2026-10-01T18:21:05Z** | **2** | GraphQL `apache-2.0` «Apache License 2.0»; REST `spdx_id=Apache-2.0`, `path=LICENSE` | no (`main`) |
| `Alex17273747576777/kisara` (fork del dueño, control) | 2026-12-06T03:13:56Z | 1 | `apache-2.0` | no (`main`) |
| `miyomiorg/Miyomi` | **2026-12-30T22:55:31Z** | **229** | GraphQL `licenseInfo.key=other`, `name=Other`; **REST `license.spdx_id=NOASSERTION`**, `key=other`, `path=LICENSE` | no (`master`) |

- **kisara — conclusión:** el upstream `ifritraen/kisara` sigue **sin actividad desde el
  2026-10-01** (91 días al 2026-12-31), con 2 estrellas y 6 issues abiertos (REST). La
  actividad del 2026-12-06 corresponde al fork propio `Alex17273747576777/kisara`, no al
  upstream. Antes de enviar nuevas propuestas al upstream, el chequeo de fondo sigue
  aplicando: proyecto upstream parado desde octubre.
- **Miyomi — conclusión:** `miyomiorg/Miyomi` está **activo** (push 2026-12-30, ★229,
  20 forks, 0 issues abiertos según REST), pero la licencia **sigue siendo `NOASSERTION`**:
  GitHub la clasifica como `other`/`Other` con fichero `LICENSE` presente, sin SPDX
  estándar asignado. Es decir, la duda de HIPER:57 **no se ha aclarado** a 2026-12-31;
  cualquier reutilización debería seguir tratando su licencia como no asertada por GitHub.

## M75 — Re-sondeo de repos excluidos del piloto F

Método (2026-12-31 ~13:06 UTC): `gh api repos/<repo>` + `curl -w %{http_code}` sobre
`github.com/<repo>` y `api.github.com/repos/<repo>`. Referencia previa de Jarvis
(2026-12-31 mañana): 404/404/404.

| Repo | `gh api` | `curl github.com` | `curl api.github.com` | Resultado 2026-12-31 |
|---|---|---|---|---|
| `cranci1/Sora` | HTTP 404 «Not Found» | 404 | 404 | **404 — confirmado** |
| `kodjodevf/mangayomi` | HTTP 404 «Not Found» | 404 | 404 | **404 — confirmado** |
| `kodjodevf/mihon` | HTTP 404 «Not Found» | 404 | 404 | **404 — confirmado** |

Mi medición **confirma** la de Jarvis (404/404/404), sin corrección. Como ya se indicó en
el encargo, no tiene efecto sobre el piloto F, que ya había excluido estos tres repos.

## Estado nube y commit

- Antes de este commit: `entorno-de-herramientas-de-trabajo` en `fb5e420`
  (`fb5e420e24c2c7dfc6ff603da4765acd204d4eea`) con `ls-remote origin HEAD` =
  `ls-remote gitlab HEAD` = HEAD local (GitHub = GitLab).
- Commit de esta tarea: **solo** `docs/CHECKPOINT-ACTUAL.md` y
  `taller-informes/chequeos-api-2026-12-31.md`, tras `fetch` previo; push sin force-push
  a `origin` (GitHub) y `gitlab` (GitLab) — hashes finales en el informe de entrega de
  esta tarea (verificación `ls-remote` GH = GL = HEAD registrada allí).
- Escaneo de secretos sobre el diff de esta tarea: **formas reales = 0** (búsqueda de
  prefijos típicos de tokens de plataformas y de cabeceras de claves privadas, más
  credenciales en texto: sin coincidencias reales en las líneas añadidas; el único
  identificador parecido es el id público de automatización `aut_…`, citado por
  encargo expreso).
- Trabajo paralelo no incluido ni tocado: `taller-herramientas/generar_variantes.py`
  (modificado por la tarea del molde) y los informes sin trackear
  `foto-publicaciones-2026-12-31.md`, `molde-meta-2026-12-31.md`,
  `ojo-indices-fmhy-2026-12-31.md`.

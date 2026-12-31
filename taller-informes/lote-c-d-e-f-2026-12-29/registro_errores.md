# Registro de errores · Lote C (Orden v2.1 reconstruida 2026-12-29)

> **ACLARACIÓN PROVISIONAL (visible para todos los usuarios): este documento usa un vocabulario provisional bien definido, reconstruido el 2026-12-29, vigente hasta que aparezca la Orden v2.1 oficial; si la oficial difiere, prevalece la oficial y este vocabulario se migrará.**

**Vocabulario provisional CERRADO (2026-12-29).** Campos exactos (10): `id` · `fecha` · `entidad` · `app` · `tipo` · `severidad` · `titulo` · `evidencia` · `estado` · `accion`. Enums: `tipo` ∈ {bug, error-proceso, ci, rendimiento, calidad-dato, dato-erroneo, dato-obsoleto, hueco-dato, infra, divergencia-copias, premisa-obsoleta}; `severidad` ∈ {baja, media, alta, critica}; `estado` ∈ {abierto, resuelto, documentado}. **Mapeo:** los valores ya en disco caen 1:1 en estos enums (ninguna fila renombrada); el tipo `premisa-obsoleta` de ERR-014 ya era la grafía correcta (el «premisa-obseleto» era errata del encargo, no del registro). Nota CSV: `registro_errores.csv` no admite este banner sin romper su cabecera, por lo que el banner vive aquí y en la Orden reconstruida; el CSV es la fuente de datos fila a fila.

Esquema (10 campos, fijado en la Orden reconstruida `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`): `id` · `fecha` · `entidad` · `app` · `tipo` · `severidad` · `titulo` · `evidencia` · `estado` · `accion`

Fuente CSV: `registro_errores.csv` (misma carpeta). Cada fila cita evidencia verificable (archivo:línea, commit o API con fecha).

| id | fecha | entidad | app | tipo | severidad | titulo | evidencia | estado | accion |
|---|---|---|---|---|---|---|---|---|---|
| ERR-001 | 2026-12-29 | AniZen | AniZen | bug | alta | Todas las extensiones instaladas de un repo marcadas Orphaned (Nox Anime 14.x) | ExtensionManager.kt:421,586; Extension.kt:70-76 isUpdateFor:101-103; indice analizado 302 pkgs, 0/8 presentes; issue #163 | abierto | Decidir re-trust/successor-mapping en #163; pedir prueba de reinstalacion al reportero |
| ERR-002 | 2026-12-29 | AniZen | AniZen | error-proceso | media | Issues #154 (OPDS-manga) y #159 (hide-forever paginas) abiertos presuponiendo lector manga inexistente (app solo video) | Miyomi types=Anime; presentation/ sin manga; issues cerrados con comentario de correccion | resuelto | Cerrados 2026-12-29; alcance registrado en memoria alcances-apps-2026-12-29.md |
| ERR-003 | 2026-12-24 | AniZen | AniZen | ci | alta | CI sin ejecucion de tests: 98 tests JVM declarados, 0 runs | Issue abierto #134 (verificado en lista de issues 2026-12-29) | abierto | Hacer correr suite en CI (issue ya abierto, no duplicar) |
| ERR-004 | 2026-12-24 | AniZen | AniZen | ci | media | detekt declara baseline inexistente config/detekt/detekt-baseline.xml | Issue abierto #136; build.gradle.kts:23 | abierto | Crear baseline o quitar referencia (issue ya abierto) |
| ERR-005 | 2026-12-24 | AniZen | AniZen | rendimiento | media | baseline-prof.txt de otro paquete (5.485 clases ajenas) | Issue abierto #135 | abierto | Regenerar o eliminar baseline (issue ya abierto) |
| ERR-006 | 2026-12-26 | ShinKu | ShinKu | bug | media | Subpaginas recortadas incorrectamente (reporte de tercero, v2.8.15) | Issue #106 abierto (angeousta), capturas en el issue | abierto | Mantenedor; no es regresion de esta sesion |
| ERR-007 | 2026-12-29 | Export | Hola_20261229_070628.md | calidad-dato | media | 17 salidas truncadas del tool en el export (contenido irrecuperable) | lineas 538,1500,4003,4327,4473,4682,4891,5100,5366,5575,5839,6048,6258,6276,6294,6312,6331 | documentado | Aceptado por el dueno: barrido estructural en su lugar; no reconstruible |
| ERR-008 | 2026-12-29 | Export | Hola_20261229_070628.md | calidad-dato | baja | Ids de sesion truncados en origen (ses_d40e..., ses_d424..., ses_d427...) | grep ses_ en export: 2+5+1 ocurrencias truncadas | documentado | Sesion original no reconstruible desde el export; declarado en informe final |
| ERR-009 | 2026-12-29 | Mega-censo | censo | dato-erroneo | media | Repos 404 en resumenes previos: kodjodevf/mangayomi, kodjodevf/mihon, cranci1/Sora | gh api repos/<r> = 404 los tres, verificado 2026-12-29 | resuelto | Excluidos de piloto F y de fuentes; discrepancia m1827ait moot |
| ERR-010 | 2026-12-24 | Pendientes | docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md | dato-obsoleto | baja | Memoria decia clasificacion 320/416 'sin commitear' cuando el JSON ya tenia 416 commiteados | clasificacion-candidatos-2026-12-23.json 416; commit 14c175c; re-corrida 29-dic pendientes=0 (1dfcc51) | resuelto | Dato corregido en Lote A f62f8cd |
| ERR-011 | 2026-12-29 | Lote B | censos | hueco-dato | media | Wotaku/EverythingMoe/AniPirate sin cosecha estructurada en el workspace | Busqueda en taller-informes + mega-censo: sin entradas; censos declarados vacios en 632c341 | abierto | Cosechar con fuente aprobada por el dueno antes de cualquier fila |
| ERR-012 | 2026-12-24 | Yugen | Yugen | infra | media | Clon sin .git con parches fase1+2 aplicados, sin build verificado | Parches presentes en arbol (Getsu/UI packs); .git ausente verificado 29-dic pre-fix | resuelto | Baseline git local e3f608e (2719 ficheros); build no verificable (Kotlin retirado) |
| ERR-013 | 2026-12-24 | Pieza 06 | guia-bandita | divergencia-copias | alta | Dos copias divergentes de la pieza 06 (brujula modificada vs cierre limpia) | HEADs 0f83643 vs f090a42; archivo modificado identico a cierre (diff 0) | resuelto | Fast-forward ejecutado 29-dic; deduplicacion editorial: no aplica (etiquetas estructurales) - validado VERDE x3 |
| ERR-014 | 2026-12-24 | Entorno | kotlin | premisa-obsoleta | baja | 'kotlinc/d8 ausentes' quedo como pendiente cuando las herramientas existen | which kotlinc d8 -> /usr/bin (verificado 29-dic); dueno retiro Kotlin del entorno | resuelto | Premisa cerrada por orden del dueno; no reabrir sin orden nueva |
| ERR-015 | 2026-12-22 | Sync22 | miyomi snapshot | dato-obsoleto | baja | Snapshot Miyomi sync22 del 22-dic usado como catalogo (sustituido por API viva) | api/apps 2026-12-29 = 191 apps; sync22 = foto 22-dic | resuelto | Piloto F usa API viva 29-dic; sync22 conservado solo como historico |
| ERR-016 | 2026-12-29 | Proceso | subagentes Claude | infra | media | 7 tareas de auditoria Claude fallaron: Not logged in (sin reporte escrito) | task_reply = Error: Inicio de sesion requerido (x7) | resuelto | Aceptado por el dueno: barrido estructural propio en su lugar |
| ERR-017 | 2026-12-29 | Entorno | entorno/restaurar-toolchain-kotlin.sh | error-proceso | media | Guion restaurador obsoleto para este entorno: espera /var/tmp/kc-2.3.10 x86_64 y no debe ejecutarse tal cual | taller-informes/diagnostico-kotlin-2026-12-29.md:38,184; entorno/restaurar-toolchain-kotlin.sh:11-15 | abierto | Decision del dueno: reescribir a Termux (pkg install kotlin d8 openjdk-21) o retirar con nota; no ejecutar tal cual |
| ERR-018 | 2026-12-29 | Export | Verificaci_n_del_contexto_anterior_20261229_160749.md | calidad-dato | media | 49 salidas truncadas irrecuperables en el export de 34.010 lineas (Verificaci_n 29-dic 16:07) | taller-informes/verificacion-contexto-2026-12-29.md:21,104 | documentado | Aceptado: barrido estructural de verificacion-contexto en su lugar; contenido truncado no reconstruible |
| ERR-019 | 2026-12-29 | Export | Verificaci_n_del_contexto_anterior_20261229_160749.md | calidad-dato | media | Ultima respuesta perdida: el export termina en error de proveedor (Free usage limit) | taller-informes/verificacion-contexto-2026-12-29.md:107,187,206 | documentado | Declarado en verificacion-contexto-2026-12-29; la respuesta final no existe en el export y no se inventa |
| ERR-020 | 2026-12-29 | Proceso | subagentes y chats | infra | media | Fallos de infraestructura al cargar tareas/chats: ECONNRESET, Failed to connect to 127.0.0.1:1240 y done vacio sin texto | taller-informes/verificacion-contexto-20261229-1741.md:50,64,77,156 | resuelto | Relanzadas con metodo esqueleto en disco primero y relleno por secciones; verificado en disco al reanudar |

## Barrido exhaustivo P-03 (§7.2 de la Orden reconstruida, 2026-12-29)

Barrido del workspace (`docs/` + `taller-informes/` en `.md/.csv/.txt/.json`, más los clones `~/projects/{Kototoro,ShinKu,AniZen,Yugen,fmhy-edit}` solo lectura) por términos de error (`error`, `fallo|falla`, `bug`, `404`, `truncad*`, `obsolet*`, `inexistente|no existe`, `sin verificar`, `placeholder`, `roto`, `duplicad*`, `hueco`) y lectura de los documentos rectores (REPORTE, SEGUIMIENTO, `lotes-C-H-exactos`, verificaciones de contexto ×2, diagnóstico Kotlin, HIPER-LISTA, FALLAS, fichas AniZen/ShinKu/Kototoro, ECOSISTEMA Miyomi/AniPirate, docs E/F). Resultado: **4 filas nuevas con evidencia** (ERR-017…ERR-020, arriba) y el resto descartado con motivo, sin inventar filas:

| Candidata barrida | Resultado |
|---|---|
| `docs/FALLAS-Y-CONTRAPARCHES.md` (18 entradas FALLA-001…019, sin 004) y `proyectos/cero-X/fallas/REGISTRO-DE-FALLAS.md` | Ya registradas en sus registros canónicos con contraparche; duplicarlas en C fabricaría dos fuentes de verdad |
| Issues de terceros en `ECOSISTEMA-...-2026-11-26.md` §4–§6 (FrankYomik, Shiru, LightNovelReader, AnymeX, DeepSync…) | Ya publicados como issues en sus repos externos; fuera del alcance del workspace de C |
| Kototoro #1337…#1343 (`kototoro-issues-publicados-2026-12-29.md`) | Son `[Feature]`, no errores; no duplicar |
| Aviso `jansi/libc.so.6`, `dexdump` ausente (diagnóstico Kotlin) | Cosmético sin efecto (exit 0) / no necesario, según el propio diagnóstico |
| Tabla META sin esquema en el export | Intencional en la pieza 06 unificada (`pieza06-unificada-2026-12-29.md:58`: recursos «sin esquema» por regla Meta) |
| `SECURITY.md` plantilla en el clon Yugen | Plantilla upstream sin rellenar, sin impacto en los entregables C/D; no fila |
| Errores ya resueltos en HIPER-LISTA (p. ej. bug `http://` suelto) | Ya registrados/resueltos allí; no fila nueva |

El alcance queda así declarado: 20 filas — las 16 de la sesión + 4 del barrido —; no se afirma exhaustividad sobre la Orden oficial ausente (P-01).

## Validación (script, 2026-12-29)

- Filas de datos: **20** (`ERR-001`…`ERR-020`), 10 campos por fila.
- `tipo`/`severidad`/`estado`: todos dentro del enum cerrado anterior (las 4 filas nuevas nacen ya dentro del enum; mapeo 1:1 en las 16 anteriores).
- `fecha`: ISO `AAAA-MM-DD` válida en las 20 filas.
- Conteo tras P-03: tipo {calidad-dato 4, infra 3, bug 2, ci 2, dato-obsoleto 2, error-proceso 2, rendimiento 1, dato-erroneo 1, hueco-dato 1, divergencia-copias 1, premisa-obsoleta 1}; severidad {media 13, baja 4, alta 3}; estado {resuelto 9, abierto 7, documentado 4}. Detalle y script en `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` §8.

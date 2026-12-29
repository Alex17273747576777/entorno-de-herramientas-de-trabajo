# Verificación de clasificación de candidatos · 2026-12-29

Tarea: resolver con evidencia en disco la contradicción entre
`docs/CLASIFICACION-CANDIDATOS-2026-12-23.md` (416/416) y
`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md` §0 (320/416 en disco) vs §2-P1 (416/416),
y los «96 pendientes» del historial. **No se reclasificó nada**: ya son 416/416.

## Conteo verificado (JSON en disco = JSON en HEAD)

Fuente: `taller-informes/mega-censo-2026-12-22/clasificacion-candidatos-2026-12-23.json`

Estructura: dict de **3 claves** — `fecha`, `candidatos_totales`, `clasificados`.

| Campo | Valor |
|---|---|
| `fecha` | `2026-12-29` |
| `candidatos_totales` (campo) | 416 |
| `len(clasificados)` | **416** |
| Entradas únicas por repo normalizado¹ | **416** (0 duplicados exactos y 0 normalizados) |
| Sin `clase` o sin `repo` | 0 |

¹ Normalización del script (`$TMPDIR/clasificar_candidatos.py:21-22`): minúsculas,
sin `https://`/`http://`/`www.`, sin `/` final ni `.git`.

| Clase (`clase`) | N |
|---|---:|
| `proyecto propio` | 124 |
| `inactivo` | 166 |
| `revisar` | 115 |
| `sin acceso` | 6 |
| `personal` | 5 |
| **Total** | **416/416** |

410 entradas traen metadatos completos (`estrellas, push, dias, release, licencia,
fork_de, titulo, resumen, senales, readme_bytes`); las 6 de `sin acceso` traen solo
`repo, clase, evidencia: «404 o límite de API»`.

### Huecos contra el censo: ninguno

Reproduciendo sin llamadas a la API la lógica exacta del script
(`censo-completo.json` → forks con ★≥2 no presentes en
`$TMPDIR/sync22/miyomi-{apps,extensions}.json`):

- `vistos` = **416** (416 únicos normalizados)
- En el censo y no en el JSON: **0**
- En el JSON y no en el censo: **0**
- Pendientes según el script (`vistos − ya clasificados`): **0**

## Estado git (commiteado, limpio)

`git status --porcelain` sobre el JSON y ambos docs: **vacío** (sin cambios).
HEAD actual: `bbbfe24`. El único `??` del árbol es ajeno a esta tarea
(`taller-informes/lote-c-d-e-f-2026-12-29/`), no tocado.

| Fichero | Últimos commits (`git log --oneline -5`) |
|---|---|
| JSON | `1dfcc51` censo: re-run 2026-12-29 — 416/416, 0 pendientes (solo fecha) · `14c175c` clasificacion: 416/416 cerrados · `3fe78af` 160/416 · `ca98a21` 120 · `bf28171` 40 |
| `CLASIFICACION-…23.md` | `14c175c` (cierre 416/416) · `ca98a21` · `bf28171` |
| `PENDIENTES-…24.md` | `8dbc49d` · `4f78fa5` · `14c175c` |

El re-run `1dfcc51` (2026-12-29 12:18) cambió **solo** `fecha`
(`2026-12-24` → `2026-12-29`); conteos idénticos a `14c175c`. Por eso el JSON en
disco dice hoy 2026-12-29 aunque el doc histórico cite la fecha 2026-12-24.

## Contraste con las tablas del `.md` histórico

`docs/CLASIFICACION-CANDIDATOS-2026-12-23.md` (sin editar, por diseño):

| Sección MD | Filas contadas | JSON | ¿Conjunto idéntico? |
|---|---:|---:|---|
| Proyectos propios (124) | 124 | 124 | ✅ exacto, 0 dif. |
| A revisar (115) | 115 | 115 | ✅ exacto, 0 dif. |
| Declarados personales (5) | 5 | 5 | ✅ exacto, 0 dif. |
| Sin acceso (6) — lista en línea L268, no tabla | 6 | 6 | ✅ exacto |
| Inactivos (166) — **solo prosa L270-272, sin tabla** | 0 listados | 166 | ⚠️ declarados, no enumerados en el MD; están en el JSON |

Suma MD: 124 + 115 + 5 + 6 listados + 166 inactivos declarados = **416**.

## Resolución de la contradicción (es temporal, no de fondo)

- §0 de `PENDIENTES` es una foto de **2026-12-24 12:32 AST**: «320/416 en disco vs
  160/416 en HEAD (117 inactivos, 106 propios, 86 revisar, 6 sin acceso, 5 personal)».
  160 corresponde a `3fe78af` (verificado arriba: 61/52/41/4/2).
- El cierre `14c175c` es de **2026-12-24 12:47**, 15 min después: 320 + 40 + 40 + 16
  = 416. Esos **96 = 416 − 320** son los «96 pendientes» del historial, ya ejecutados
  en ese mismo commit (JSON + doc regenerados a la vez).
- §2-P1 («HECHO 416/416: 166/124/115/6/5») y el encabezado de `CLASIFICACION`
  describen el estado **posterior** al cierre. Ambas cifras son ciertas en su
  instante; la de §0 quedó desfasada dentro del mismo fichero y no debe leerse
  como estado actual.

## Pendientes reales que quedan

**Sin clasificar: 0 / 416.** No quedaron nombres sin categoría ni fuera del censo,
así que no se ejecutó `$TMPDIR/clasificar_candidatos.py` (no reclasificar ante
416/416, según la tarea) ni se llamó a la API.

Matices que **no** son pendientes de conteo, pero quedan registrados:

1. **`sin acceso` (6)** — clasificados con evidencia débil («404 o límite de API»
   del momento de su lote; sin `push`/release/README en el JSON):
   `zainamery/hakuneko`, `Robbdeeze/NuvioMobile`,
   `tachibana-shin/aidoku-sources-next`, `lucidconviction/NuvioMobile`,
   `Robbdeeze/RobbdeezeNutz-Debrify`, `AndyScarlet233/readest`.
   Un re-sondeo API daría evidencia nueva, pero cambiaría clases: fuera de alcance
   de esta verificación.
2. **Corrección manual sin aplicar al JSON** — `xkana-shii/komikku`: el JSON y la
   tabla de propios lo dan `proyecto propio` (★29, release `v1.28.7`), pero
   §«Correcciones manuales» del MD (L276) declara que su README dice «Personal
   Komikku app» y debe quedar rechazado. Si se aplicara, propio bajaría a 123 y
   habría que decidir su clase destino. No se tocó: el propio MD advierte que
   «el JSON conserva la clase automática».
3. **Inactivos no enumerados en el MD** (166 en JSON, 0 filas en el doc): hueco
   solo de presentación del doc histórico.

## Método usado (documentado, sin inventar datos)

Reutilizado el método del script y del doc: metadatos API (último push, archivado,
licencia, fork de), última release y README; inactivo = archivado o >180 días sin
push; personal = el README lo declara; propio = tiene release e intención propia.
Esta verificación solo contó/contrastó disco+git; no hubo llamadas a la API/red.

## Conclusión

**416/416 clasificados: 124 propios, 166 inactivos, 115 a revisar, 6 sin acceso,
5 personales.** Los 96 pendientes ya se cerraron el 2026-12-24 en `14c175c`.
Docs históricos intactos; esta es la corrección/constancia nueva. Pendiente de
decisión del dueño solo si se quiere (a) re-sondar los 6 `sin acceso`, (b) aplicar
la corrección manual de `xkana-shii/komikku`, o (c) listar los 166 inactivos en
el MD.

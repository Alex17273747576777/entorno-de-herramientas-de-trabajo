# Auditoría Paso 1 del Mega-Censo — resumen KPI (2027-01-01)

> Paso 1 de la orden del dueño: auditar los ficheros versionados
> `.md/.py/.json/.yml/.sh/.txt/.cfg/.ini/.toml` de `la-bandita-archivo` y
> `entorno-de-herramientas-de-trabajo` con ruta, tamaño, fecha de
> modificación, último commit (hash, autor, fecha, mensaje), tipo y
> banderas (censo del proyecto nox / tipo de fuente / cobertura de
> formatos / project nox). Herramienta: `auditoria-paso1.sh` (solo
> git+shell+awk+grep+stat; ningún `.py` se ejecuta, Norma 1).

## Incidencia del propio script (registro transparente, RU-E6)

La primera corrida generó el TSV de `entorno` con las columnas desplazadas:
`stat -c '%s\t%Y'` emite una `\t` literal (backslash+t) en este entorno, no
un tabulador real, así que el tamaño quedaba pegado a la fecha y las
banderas se perdían (verificado: 0 banderas y ninguna fecha numérica, lo
cual era imposible). Se detuvo el proceso de `la-bandita` (SIGTERM),
se corrigió el script (`stat -c $'%s\t%Y'` y detección de banderas con
`grep -q` por término) y se rehizo `entorno` validando: 637/637 fechas
numéricas y 60 archivos con alguna bandera. Lección (R-9): el medidor se
prueba primero; una cifra absurda se contrasta contra la fuente, no se
publica.

## `entorno-de-herramientas-de-trabajo` — CERRADO

- **Archivos auditados: 637** · **Bytes totales: 19.541.763**
- Por tipo: `.md` 413, `.py` 110, `.json` 54, `.sh` 31, `.txt` 22,
  `.toml` 5, `.yml` 2, `.cfg`/`.ini` 0.
- Banderas (solapables): `project_nox` 59, `tipo` 4, `censo` 2,
  `cobertura` 2; 60 archivos con alguna bandera, 577 sin ninguna.
- **Duplicados por contenido (SHA-256): 11 hashes × 2 copias = 22 rutas**
  (`auditoria-paso1-entorno-duplicados.txt`). Patrón dominante: espejos
  internos del propio repo (`equipo/` ↔ `proyectos/equipo/`,
  `taller-herramientas/CONECTORES.md` ↔ `taller-informes/03-CONECTORES.md`,
  `bin/checkpoint.sh` espejado en `proyectos/…`, pares LEEME de
  reestructura-idiomas). Son copias deliberadas entre árboles espejo: se
  documentan, no se borran sin orden expresa (soltar con trazabilidad).
- Autores del último commit (control de conteo): la cuenta del dueño 449,
  «Arena Agent» 94, «cero-X» 92, y 2 puntuales.

## `la-bandita-archivo` — EN PROCESO (segundo plano)

Mismo script ya corregido, relanzado tras la incidencia anterior. Al
terminar se añade aquí su sección con #archivos, bytes, por tipo,
banderas y duplicados por SHA-256, y el Paso 1 se dará por cerrado.
Su TSV completo irá a `auditoria-paso1-la-bandita.tsv`. No se declara
ningún KPI de este repo hasta tener el fichero verificado en disco.

## Clasificación de directorios locales sin git (pendiente del censo)

| Directorio | Tamaño | Contenido de primer nivel | Lectura |
|---|---:|---|---|
| `audit/` | 70K | `espacio-trabajo/` | Carpeta de trabajo/auditoría sin versionar |
| `migracion-issues/` | 136K | 5 JSON (`AniZen/Kototoro/ShinKu-20261220`, `kisara-20261218`, `kisara-traslado`) | Exportaciones de issues del 2026-12-18/20, ya migradas en su día |
| `rescate-06-canserbero-la-bandita/` | 220K | 4 variantes de la pieza 06 (`-7a45a037`) + parche + README | Rescate puntual ya integrado en el repo (pieza 06 existe allí) |
| `respaldos/` | 15M | `la-bandita-archivo-2026-12-21.tar.gz` + su `.sha256` | Respaldo del 2026-12-21, obsoleto frente a HEAD actual; el respaldo vigente son los remotos GitHub+GitLab |

Ninguno se borra ni se mueve en esta fase: quedan clasificados para la
decisión del dueño en el Paso 4 (archivar con trazabilidad o versionar).

## Divergencia de ramas detectada (para el Paso 4)

`la-bandita-archivo`: GitHub tiene `main` y
`guia-bandita-historial-2026-12-31`; GitLab tiene además
`backup/pre-sync-2026-12-27`, `gh-pages` y
`mantenimiento-integridad-2026-11-10` (verificado con `ls-remote --heads`
de ambos remotos). No se borra ninguna rama sin orden expresa.

## Plantilla Feynman

- **En palabras simples:** la auditoría es pasar lista a cada papel de la
  casa con su fecha y su última firma, para saber qué hay de verdad antes
  de mover nada.
- **Ejemplo:** mi propio script falló (la fecha salía pegada al tamaño) y
  se cazó porque el resultado era imposible —0 banderas en un repo lleno
  de menciones a Nox—; se corrigió el medidor antes de seguir midiendo.
- **Lo que aún no sé / preguntas:** ¿cuántos archivos y duplicados exactos
  dará `la-bandita-archivo` al cerrar su TSV? ¿Las 3 ramas exclusivas de
  GitLab se conservan como respaldo o se alinean? Siguiente verificación:
  al terminar el proceso en segundo plano, validar su TSV (filas, fechas
  numéricas, banderas) y rellenar su sección aquí.
- **Verificado así:** `awk` sobre el TSV corregido (conteos por tipo,
  bytes y banderas reproducibles), `sha256sum` sobre los 637 ficheros de
  `entorno` para duplicados, `ls-remote --heads` en ambos remotos,
  `ls`/`du -sh` de los 4 directorios sin git. Todo el 2027-01-01.

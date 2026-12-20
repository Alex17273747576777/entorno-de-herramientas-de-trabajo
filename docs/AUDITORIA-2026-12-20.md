# Registro de auditoría · 2026-12-20

**Objeto:** el taller en `~/projects/entorno-de-herramientas-de-trabajo` y sus salidas.
**Método:** tres validaciones independientes, comparadas entre sí.

## Salidas revisadas (build · lint · suites)

| Salida | Resultado |
|---|---|
| `make todo` (compilación de las 46 herramientas) | exit 0 |
| `make pruebas` (suites de la raíz) | 47 suites OK · 0 fallos |
| `cargo build --locked` / `cargo test --locked` | OK · 11 suites OK · 0 fallos |
| `ruff check taller-herramientas lib bin` | «All checks passed!» |

Ninguna salida contiene errores ni advertencias pendientes (los binarios Cargo compilan con 0 avisos).

## Validación triple del clon

| Método | Cómo | Resultado |
|---|---|---|
| **M1 · estructural** | `git fsck --no-dangling`, árbol de trabajo, ficheros seguidos | fsck sin errores · **0** cambios sin commitear · **591** ficheros |
| **M2 · automático** | `bin/preparar-espacio-trabajo.sh --solo-verificar` (pruebas + copias canónicas) | **ESPACIO_DE_TRABAJO_LISTO** · 3 manifiestos, 24 hashes, 3 proyectos al día |
| **M3 · cruzado externo** | `comparar` contra el árbol real de GitHub (sha de blob por fichero) | **591 iguales · 0 M · 0 A · 0 D → EN LÍNEA** |

**Consistencia:** los tres métodos coinciden en 591 ficheros, sin divergencias. Ningún dato se aprueba por silencio: cada uno viene de su salida.

## Incidencias y acciones correctivas

| # | Incidencia | Acción |
|---|---|---|
| 1 | El índice del README no listaba `base64`, `portero-taller` y `tonos_200` | Corregido y subido (`7241375`) |
| 2 | Un resumen previo contaba «suites con fallo» con la columna equivocada de `awk` | Detectado y re-medido; no era un fallo real |

No se han encontrado más anomalías. No se han borrado ficheros del taller: los artefactos de compilación están ignorados por git (`taller-rust/bin/`, `taller-cargo/target/`, `.ruff_cache/`).

## Respaldos

- Copias de los issues de los espejos en `~/projects/migracion-issues/` (JSON de cada repo, guardadas antes de cualquier borrado).
- El resto del taller está versionado y empujado: el remoto es la copia de seguridad verificada (M3).

## Fase siguiente

Traslado de los issues de los espejos a sus repositorios originales, con los lotes ya preparados:
ShinKu (6 + comentarios en duplicados), Kototoro (13) y AniZen (9). `normas-de-diseno` no se toca (no es fork).

## Traslado de issues · lote ShinKu (2026-12-20)

- 6 issues trasladados al original `Harrys-HQ/ShinKu` como **#81–#86** y sus 6 espejos locales borrados.
- **3 omitidos por posible duplicado** (se conservan en local, con su respaldo JSON):
  - #5 y #7 → `#70` (ya cerrado upstream).
  - #8 → `#75` (abierto) y `#69` (cerrado).
- Respaldo completo previo al borrado: `~/projects/migracion-issues/ShinKu-20261220.json`.
- Mapa del traslado: `$TMPDIR/issues/ShinKu-traslado.json`.

## Traslado de issues · lotes Kototoro y AniZen (2026-12-20)

- **Kototoro**: 13 de 13 trasladados a `Kototoro-app/Kototoro` como **#1173–#1185** y los 13 locales borrados.
  Respaldo previo: `~/projects/migracion-issues/Kototoro-20261220.json`.
  Límite declarado: el original tiene más de 500 issues y la comprobación de duplicados leyó 500.
- **AniZen**: 8 trasladados a `salmanbappi/AniZen` como **#134–#141** y 8 locales borrados;
  **#9 omitido** por posible duplicado de **#113** (abierto) y **#101** (cerrado), conservado en local.
  Respaldo previo: `~/projects/migracion-issues/AniZen-20261220.json`.
- **Estado local**: quedan 4 issues duplicados (3 de ShinKu y 1 de AniZen) y los 3 de
  `normas-de-diseno`, que no se tocan porque ese repo no es un fork.

## Consolidación de `normas-de-diseno`

- **#3 eliminado**: era un duplicado explícito de #1 («el script se ejecutó dos veces con el mismo título»), sin contenido propio.
- Quedan **#1** (procedimiento `06-auditar-publicado.sh` para auditar una app ya publicada) y **#2** (histórico fechado del censo de Appteka + comando de diferencias): son tareas distintas, no duplicados.

## Cierre de duplicados restantes

Eliminados los 4 duplicados conservados, con su contenido respaldado en `~/projects/migracion-issues/`:
ShinKu #5 y #7 (→ #70), ShinKu #8 (→ #75/#69) y AniZen #9 (→ #113/#101).

**Estado final de los espejos: 0 issues abiertos o cerrados** en `ShinKu`, `AniZen`, `Kototoro`,
`kisara` y `entorno-de-herramientas-de-trabajo`. En `normas-de-diseno` quedan #1 y #2, que son
tareas reales y distintas (no duplicados).

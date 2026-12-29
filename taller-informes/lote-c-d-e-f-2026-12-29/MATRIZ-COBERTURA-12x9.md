# Matriz de cobertura 12×9 · Lote D (ejes provisionales reconstruidos 2026-12-29)

> **ACLARACIÓN PROVISIONAL (visible para todos los usuarios): este documento usa un vocabulario provisional bien definido, reconstruido el 2026-12-29, vigente hasta que aparezca la Orden v2.1 oficial; si la oficial difiere, prevalece la oficial y este vocabulario se migrará.**

Vocabulario **cerrado** de celda: solo `SI` · `PARCIAL` · `NO` · `SD` (SD = sin datos verificados en disco). Las referencias `#N` **no** son valores: viven en la columna `evidencia` del CSV (`MATRIZ-COBERTURA-12x9.csv`, misma carpeta) y en las notas siguientes. Ejes provisionales reconstruidos el 2026-12-29 (ver `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` §5): 12 dimensiones × 9 entidades canónicas (`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:49-50`).

| Dimension | anizen | kototoro | shinku | appteka | fmhy | wotaku | miyomi | everythingmoe | anipirate |
|---|---|---|---|---|---|---|---|---|---|
| Fuentes y contenido | SI | SI | SI | SI | SI | SD | SI | SD | SD |
| Extensiones y plugins | SI | SI | SI | SD | NO | SD | SD | SD | SD |
| Lector / reproductor | SI | SI | SI | SD | NO | SD | NO | SD | SD |
| Descargas y offline | SI | SI | SI | SD | NO | SD | NO | SD | SD |
| Sync y backup | PARCIAL | SI | PARCIAL | SD | NO | SD | SD | SD | SD |
| Trackers y seguimiento | PARCIAL | SI | PARCIAL | SD | NO | SD | SD | SD | SD |
| Descubrimiento y feed | PARCIAL | SI | PARCIAL | SI | SD | SD | PARCIAL | SD | SD |
| Personalizacion y temas | SI | SI | SI | SD | SD | SD | SD | SD | SD |
| Privacidad y seguridad | SD | SI | SD | SD | SD | SD | SD | SD | SD |
| Rendimiento | PARCIAL | PARCIAL | PARCIAL | SD | SD | SD | SD | SD | SD |
| Accesibilidad | SD | SD | SD | SD | SD | SD | SD | SD | SD |
| Documentacion y comunidad | SI | SI | SI | SI | SI | SD | PARCIAL | SD | SD |

## Conteo (108 celdas)

Después: SI 28 · PARCIAL 11 · NO 7 · SD 62 = 108. Antes (brief: 44 % SD): SI 40 · PARCIAL 5 · NO 9 · SD 48 · `#N` 6 = 108. Ver `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` §8 para el antes/después completo.

## Notas de evidencia (resumen; detalle celda a celda en el CSV)

- **Las 6 referencias `#N` salieron de la celda-valor a `evidencia`** y su celda pasa a `PARCIAL` (capacidad base presente en el clon + feature específica solicitada y abierta, verificado con `gh` el 2026-12-29): `Sync y backup` anizen (#157) y shinku (#138); `Trackers y seguimiento` anizen (#147) y shinku (#142); `Descubrimiento y feed` anizen (#153) y shinku (#139). Títulos: sync E2EE, tracker Hikka y pestaña News RSS/Atom, todos `[Feature]` OPEN.
- **Celdas degradadas a `SD` por falta de evidencia funcional en disco** (antes `SI`/`PARCIAL`/`NO` con evidencia genérica «censos B»): Privacidad anizen/shinku (los censos declaran «Sin medición de permisos/firmas»), Extensiones/Lector/Descargas/Sync de appteka (su censo solo cataloga), Descubrimiento/Personalización/Privacidad de fmhy, y Extensiones/Sync/Trackers/Personalización/Privacidad de miyomi. Rendimiento kototoro/shinku `SI`→`PARCIAL` (hay artefacto baseline en el clon, sin medición antes/después).
- **`SD` declarado se mantiene** donde no hay evidencia verificable: las 36 celdas de wotaku/everythingmoe/anipirate (sin cosecha, ERR-011), la fila Accesibilidad completa (9), Rendimiento appteka/fmhy/miyomi y el resto de `SD` del CSV. Ninguna celda `SD` se rellenó con datos inventados.
- **Contradicción resuelta:** `docs/REPORTE-ESTADO-LOTES-2026-12-29.md:23` (12:20) decía «censos B NO EXISTEN», pero el commit `632c341` (2026-12-29 13:05 -0400) sí creó los 9 censos en `taller-informes/censos-2026-12-29/`. Ojo: esos censos prueban existencia/catálogos/forks, **no** verifican por sí solos las dimensiones funcionales; por eso la evidencia por celda cita además clon/README/inventario o declara `SD`.

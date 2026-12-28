# Duplicados de `taller/` archivados (2026-12-28, fase 3 del set)

Tres herramientas existían dos veces en el repo, con un solo par Rust cada una:

| Pieza | Copia archivada (vieja) | Copia canónica que queda |
|---|---|---|
| `doctor.py` | `taller/doctor.py` (97 líneas) | `taller-herramientas/doctor.py` (96) |
| `inventario_entorno.py` | `taller/inventario_entorno.py` (111) | `taller-herramientas/inventario_entorno.py` (111) |
| `ojo_indices.py` | `taller/ojo_indices.py` (113) | `taller-herramientas/ojo_indices.py` (114) |

Las de `taller/` son las del 2026-12-17 14:58 (commits `8cb3b42`/`5321018`);
las de `taller-herramientas/` recibieron la limpieza Ruff de las 17:51 del
mismo día (`b65026e`, 61 hallazgos). Diferencias comprobadas con `diff` el
2026-12-28: un import sin usar de menos en `doctor.py`; `check=False`
explícito en `inventario_entorno.py`; y en `ojo_indices.py`, overrides por
entorno (`OJO_PROFUNDIDAD`/`OJO_TOPE`) y la hora con zona (`+00:00`) en vez
de `utcnow()+"Z"` en la copia canónica.

Paridad verificada antes de archivar (2026-12-28): `--autoprueba` de
`doctor.py` e `inventario_entorno.py` idéntica en ambas copias y contra el
par Rust (con un HOME *fixture* con las credenciales legacy en 600, que es
lo que la autoprueba de `doctor` exige); `ojo_indices.py` sin wiki produce
el mismo informe en ambas. Ningún script, Makefile ni workflow llamaba a
las rutas `taller/<pieza>.py` (solo las citaba el inventario generado).

El duplicado ya no se mantiene: si alguna vez hay que recuperar la copia
vieja, está aquí con su historial (`git log --follow`).

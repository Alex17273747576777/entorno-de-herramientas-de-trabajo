# Auditoría · entorno-de-herramientas-de-trabajo

**Fecha:** 2026-12-12 · **Clon superficial del HEAD de `main`** · **Licencia:** GPL-3.0 (2026-11-13)
**Tamaño:** 430 archivos · 22 MB

## Qué es

La caja de herramientas de La Bandita (Santo Domingo, abierta el 2026-11-08): herramientas de
medición de texto sin dependencias, más una **capa de proyectos** donde vive lo que no tiene
casa en otros repos (recetas de entorno, límites medidos, registro de fallas y de respaldos).

## Armería (`armeria/`)

| Pieza | Qué es |
|---|---|
| `R1-REGLAMENTO.md` | Reglamento por bloques A–F, **cada regla con la vez que se rompió y cómo se detecta hoy**: A (qué hacemos: sólo ayudar a proyectos ajenos, clones sólo para analizar), B (cómo se afirma: leer de vuelta, paginar linaje, medir antes de opinar, fuente por dato, control negativo), C (idioma), D (cómo se escribe un issue), E (registro), F (coste). |
| `P1-ENTORNO.md`, `P2-VERIFICACION-TRIPLE.md`, `P3-ISSUES.md`, `P4-REGISTRO.md` | Procedimientos de entorno, verificación triple, issues y registro. |
| `MATRIZ-VERSIONES.json` | Datos **medidos** por proyecto: AniZen (Gradle 8.14.3, AGP 8.13.2, JDK 17), Kototoro (Gradle 9.7.0, AGP 9.3.1, JDK 17, bytecode 11), kisara **pendiente de medir** (no se rellena por analogía). |
| `portero.py`, `ojo.py`, `activar.sh`, `LEEME.md` | Vigilante de la armería (13 comprobaciones, 0 avisos al 2026-12-07), ojo multiparalelo con sellado, activación de entorno. |
| `INDICE.md` | La promesa del repo: *«si algo no está aquí, no está en la base»*. |

## Herramientas propias

- `bin/` (5): `checkpoint.sh` (contraparche de turno caído), `compuerta-canal-y-mision.py` (las
  dos compuertas que faltaban a la vara de la-bandita-archivo), `medir-pieza` (¿la publicación
  tiene lo que dice?), `preparar-espacio-trabajo.sh`, `pruebas-descubiertas.py` (ninguna prueba
  sin quien la ejecute: había 25 pruebas huérfanas).
- `kit/` (19 herramientas Python, cada una nacida de un fallo real): `clonar.py`, `entorno.py`
  (G34, reconstruir y verificar el entorno de ejecución), `reanudar.py` (punto de control),
  `validar_workflows.py` (caza lo que PyYAML no ve)…
- `entorno/`: `medir.py`, `medir-velocidad.py`, `repositorios.json`, `activar.sh`, `reparar.sh`.
- `lib/`: `medicion.py` (motor de medición) y `auditoria.py` (repetición literal + muletillas).
- `tests/pruebas.py`: 11 pruebas sin frameworks. `Makefile` y `.github/workflows/pruebas.yml`
  como ejecutores.
- `proyectos/`: capa por proyecto con copias de herramientas y registros (la-bandita,
  la-bandita-archivo, cero-X, gltools-reborn, normas-de-diseno, kisara, shinku, feed-novedades,
  biblioteca-masiva…), `fallas-comunes/` (12 fallas del modo de trabajar: C1–C11 + C7b),
  `LICENCIAS.md` y `comprobar-copias.sh` (contraparte SHA-256 de todas las copias).
- `docs/`: bitácoras, `CHECKPOINT-ACTUAL.md` (59 KB), `FALLAS-Y-CONTRAPARCHES.md`, políticas.
- `espacio-unico/`: espejo del árbol del espacio de trabajo (equipo incluido).
- `muestras/` y `piezas/`: las 10 publicaciones auditadas + el molde y piezas publicadas.

## Reglas clave que emergen del conjunto

1. Todo se mide: nada se afirma sin fuente (fichero+línea o consulta+fecha).
2. Control negativo obligatorio: un verificador que no puede fallar no verifica.
3. Instalado ≠ en uso.
4. No se declara subido nada que no se haya leído de vuelta.
5. Un error, una issue; issues sólo tras las tres verificaciones.
6. El registro va a Drive **y** Dropbox; se registra también lo que está bien.
7. Los repos son públicos por decisión del dueño → jamás un secreto dentro.

## Hallazgos y observaciones

1. **Rutas `/home/user`** en README/armería: no existen en este dispositivo Android
   (`/data/user/0/ai.antigem/files/home`). Los scripts que las usan fallarían aquí tal cual.
2. `MATRIZ-VERSIONES.json` declara `kisara` sin medir; no debe rellenarse por analogía.
3. Hay **copias** de herramientas de otros proyectos (GPL-3.0, Apache-2.0, MIT) con contraparte
   SHA-256; `make copias` es la comprobación de integridad.
4. El repo es grande para ser "una caja": 22 MB, 430 archivos, incluye bitácoras y manuales de
   cientos de KB. La parte ejecutable es una minoría.
5. **`make prueba` FALLA en este entorno (2 fallos de 8 pruebas unittest): RESUELTO el 2026-12-12.**
   - `test_verificacion_solo_lectura`: la verificación del espacio de trabajo devolvía
     `COPIAS_ANTIGUAS` en vez de `COPIAS_OK`: 2 ficheros copiados de `normas-de-diseno/`
     (`06-auditar-reglas.sh`, `auditar_diseno_generico.py`) estaban fieles a su commit
     registrado pero **el origen avanzó**. Arreglo: se recopiaron desde el origen y el
     `MANIFIESTO.sha256` se actualizó (hashes + `# origen-commit: e345512c…`). Verificación:
     `sha256sum -c --strict` → 8 OK, 0 no-OK.
   - `test_el_arbol_real_no_tiene_pruebas_huerfanas`: `equipo/habilidades/test_guard.py`
     (prueba de pytest) no tenía destino. Arreglo: destino nuevo `make guard-tests` incluido
     en `todo` → 9 passed.
   - Verificación final: `make prueba` → **Ran 8 tests · OK**; `make pruebas-descubiertas` →
     **9 encontradas · 9 cubiertas**.

## Cobertura

Leídos a fondo: `README.md`, `armeria/INDICE.md`, `armeria/R1-REGLAMENTO.md`,
`armeria/MATRIZ-VERSIONES.json`. Inventariados: los 430 archivos (estructura por directorios
completa). Purposes of bin/ y kit/ extraídos de sus cabeceras. La lectura línea a línea de
`docs/`, `proyectos/` y `espacio-unico/` continúa por tandas en la fase 2.

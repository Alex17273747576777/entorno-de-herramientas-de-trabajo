# Plan de reintegración de `sincronizar` y `retomar`

**Fecha:** 2026-12-18 · **Estado:** ambos guiones ya migrados a Rust (`retomar` 94e053f, `sincronizar` 4713667); este documento conserva el plan, los flujos y los casos de prueba.
**Fuentes:** `taller-herramientas/sincronizar.sh` (93 líneas) y `taller-herramientas/retomar.sh` (70 líneas), leídos íntegros.

## 1. Qué hacen hoy (inventario real)

### `sincronizar.sh` · espejo de solo lectura GitHub → clon local
- Entradas: `repo | dueño/repo | todos`, opción `--verificar`.
- Estado y registro: `.sync/<repo>.json`, `.sync/sync.log`; candado `.sync/.lock` (mkdir atómico).
- Garantías: nunca escribe en el original; extrae en un temporal y **solo entonces** cambia el espejo; conserva el `.git` previo; aborta si el tarball llega corrupto o el árbol queda vacío.

### `retomar.sh` · lo primero al volver de una pausa o apagón
1. Entorno con `portero-taller.py` → `LISTO` o `CON FALLOS`.
2. Publicaciones en paralelo (`xargs -P 6`), con topes por sufijo: META `0–48000`; PRIVADA y pública `50000–84000`.
3. Con `--tareas`: relanza desacoplado lo que falte (toolchain si no hay java; espejo si su estado tiene más de 24 h).
4. Checkpoint fechado en `~/.taller-checkpoint.json`.

## 2. Diagramas de flujo

```
sincronizar (repo | dueño/repo | todos [--verificar])
  │
  ├─ ¿todos? → recorre repos.txt → se reinvoca por repo (un fallo no aborta el lote)
  ├─ valida nombre de repo ─── inválido → FALLO
  ├─ candado .sync/.lock ───── ya existe → FALLO
  ├─ gh api commits?per_page=1 → cabeza remota
  ├─ compara con .sync/<repo>.json
  │     ├─ sin cambios → salir 0
  │     └─ hay cambios
  │           ├─ --verificar → salir 1
  │           └─ tarball → temporal
  │                 ├─ descarga/corrupción → FALLO (espejo intacto)
  │                 ├─ árbol vacío       → FALLO (espejo intacto)
  │                 └─ ok → conserva .git → rm destino → mv nuevo → estado → log
  └─ trap: retira candado y temporal al salir
```

```
retomar [--tareas]
  │
  ├─ 1 · portero-taller → log → LISTO | CON FALLOS
  ├─ 2 · si existe $GUIA/publicaciones
  │        por cada *.md (sin «comentario») en paralelo (6):
  │          META → --minimo 0 --maximo 48000
  │          PRIVADA / pública → --minimo 50000 --maximo 84000
  │        → _trabajo/publicaciones-ultimo.txt
  ├─ 3 · --tareas
  │        ¿java? no → relanza toolchain (setsid nohup)
  │        ¿espejo con más de 24 h? sí → relanza espejo
  └─ 4 · checkpoint ~/.taller-checkpoint.json {fecha, entorno, publicaciones}
```

## 3. Variables de configuración (inventario)

| Variable | Guion | Efecto | Por defecto |
|---|---|---|---|
| `SYNC_DUENO` | sincronizar | dueño cuando solo se da el repo | `Alex17273747576777` |
| `GUIA_DIR` | retomar | carpeta de la guía | `$HOME/projects/guia-bandita` |
| `HOME` | ambos | base de rutas y checkpoint | la del entorno |

Herramientas Rust ya migradas que también leen el entorno (para un `.env.example` futuro):
`FORJAS_LOG`, `GITLAB_TOKEN`, `CODEBERG_TOKEN`, `ARBOL_ENTRADA`, `ARBOL_SALIDA`, `META_CAP`, `OJO_PROFUNDIDAD`, `OJO_TOPE`, `GUIA_DIR`.

Propuesta: centralizar los valores por defecto en `comun` y documentarlos en un único `.env.example`, sin secretos.

## 4. Casos de prueba (entrada · esperado · criterio de éxito)

| # | Caso | Entrada | Esperado | Éxito si |
|---|---|---|---|---|
| S1 | Sin cambios | repo ya en la cabeza | 0 · log «sin cambios» | no se toca el espejo |
| S2 | Hay cambios y se verifica | `--verificar` | 1 · log «HAY CAMBIOS» | no se escribe nada |
| S3 | Tarball corrupto | tarball truncado | 1 · FALLO | el espejo anterior sigue íntegro |
| S4 | Árbol vacío | tarball con 0 ficheros | 1 · FALLO | el espejo anterior sigue íntegro |
| S5 | Candado ocupado | `.sync/.lock` existente | 1 · FALLO | otro proceso no se pisa |
| S6 | Repo inexistente | nombre inventado | 1 · FALLO | mensaje claro, sin estado inventado |
| S7 | Lote `todos` | `repos.txt` con varios | procesa todos | un fallo no aborta el resto |
| R1 | Portero con fallos | entorno incompleto | «CON FALLOS» | checkpoint lo refleja |
| R2 | META largo | pieza META > 48000 | ROJO | se marca en el informe |
| R3 | PRIVADA corta | pieza < 50000 | ROJO | se marca |
| R4 | `--tareas` sin java | sin java | relanza solo lo declarado | nada más se lanza |
| R5 | Checkpoint | ejecución normal | JSON válido | fecha, entorno y publicaciones presentes |

Métrica por ejecución: tiempo total, ficheros perdidos (debe ser 0) y salida idéntica al guion original.

## 5. Criterios de aceptación de la migración

1. Salida y código de salida idénticos al guion original en S1–S7 y R1–R5.
2. Ningún caso deja el espejo a medias (S3 y S4 lo prueban a propósito).
3. Cero pérdida de ficheros y `.git` del espejo conservado.
4. Funciones puras con prueba unitaria: argumentos, comparación de cabezas, estado JSON, topes por sufijo.
5. Candado y temporales probados (no quedan restos tras un fallo).
6. Benchmark declarado antes/después.

## 6. Riesgos identificados

- Dependencias externas: `gh`, `jq`, `tar`, `xargs`, `setsid`, `nohup`, red y token.
- `retomar` tiene rutas del entorno anterior (`projects/audit/...`): hay que parametrizarlas.
- Borrar/mover el espejo es destructivo: solo con candado y prueba de fallo.
- `xargs -P 6` bajo proot: medir memoria y estabilidad antes de confiar.

## 7. Agenda de la revisión (contenido preparado)

1. Estado de la arquitectura: 24 herramientas Rust; `comun` y la API consolidados en `taller-cargo/src/lib.rs`.
2. Dependencias pendientes: JDK/Gradle (D3), Flutter (D2), herramientas opcionales.
3. Plan de pruebas: sección 4 de este documento.
4. Riesgos: sección 6.
5. Reparto de tareas y criterios de aceptación: sección 5.

**Nota:** no puedo asistir a una reunión ni reservar un horario (no soy una persona ni tengo calendario). El miércoles a las 09:00 queda propuesto como el corte de revisión del dueño; el documento está listo para que el equipo lo revise antes.

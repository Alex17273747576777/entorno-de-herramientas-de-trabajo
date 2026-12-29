# Reporte de Estado de Lotes · Orden de Trabajo v2.1 · Verificado 2026-12-29

Entregable **A** (plazo orden: 24-dic 14:00) — escrito el 2026-12-29 por el agente principal
desde verificación en disco de esta fecha, no desde el resumen del 24-dic. La Orden v2.1
original **no está en el repo** (solo referenciada en `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md`
§1/§5); donde el formato exacto dependía de su texto, este reporte lo declara en vez de inventarlo.

## Resumen ejecutivo

| Lote | Estado 29-dic | Evidencia |
|---|---|---|
| P1 Clasificación 416 | **HECHO** | Re-corrido `clasificar_candidatos.py` 29-dic: `ya clasificados: 416 · pendientes: 0`; commit `1dfcc51` (solo cambió `fecha`) |
| P2/Pieza 06 | **Reconciliada; decisión de deduplicación sigue del dueño** | `fork/14-brujula` es ancestro de `fork/06-cierre`; la modificación sin commitear en guia-bandita era **idéntica** a `f090a42` (diff = 0 líneas). Fast-forward ejecutado (sin pérdida); árbol limpio |
| P3 Yugen | **Preservado; build no verificado** | El parche (57 ficheros) ya estaba aplicado en el árbol (marcadores `Getsu`/UI-packs/`0.1.6` presentes). Git local inicializado, baseline `e3f608e`, 2719 ficheros. Build imposible aquí: el dueño retiró Kotlin de este entorno (29-dic) |
| P4 Re-sondeo 404 | **Resuelto hoy** | `cranci1/Sora`, `kodjodevf/mangayomi` y `kodjodevf/mihon` devuelven **404 los tres** (2026-12-29): la discrepancia del resumen queda moot — ninguno existe así |
| P6 Clave OpenRouter | **Sigue debiendo revocarla el dueño** | Sin cambio posible desde el agente; no usarla nunca (doc 23-dic: 0 claves largas en disco) |

## Entregables A–H al 29-dic

| ID | Entregable (plazo) | Estado verificado 29-dic |
|---|---|---|
| A | Reporte de Estado de Lotes (24-dic) | **Este documento** (vencido 5 días; escrito hoy con evidencia de hoy) |
| B | 9 censos `censo_<app>.md` + `censos_resumen.csv` (25-dic) | NO EXISTEN. Bases: generador `taller-herramientas/generar-censo-appteka-md.py` (+ tests), `taller-informes/fmhy-censo-2026-12-23/` (INFORME + CSVs). Faltan sus 3 verificaciones (dispositivo, descargas, reproducción de reportes) y el texto §4.6 de la Orden que fija el formato |
| C | `registro_errores.csv/.md`, 10 campos (25-dic) | NO EXISTE. **Bloqueo de formato**: los 10 nombres de campo están solo en la Orden v2.1, ausente del repo. No se inventan campos |
| D | Matriz cobertura 12×9 (25-dic) | NO EXISTE (solo `armeria/MATRIZ-VERSIONES.json`, que la propia orden declara no válido) |
| E | Arquitectura feed híbrido v1.0 (24-dic noche) | NO EXISTE. Insumo vigente: `docs/ESPECIFICACION-FEED-SHINKU-2026-12-21.md` |
| F | Piloto feed + `feed_antigem.xml` + SQLite (27-dic) | NO EXISTE. Bloqueado además por preguntas §5.2/§5.3 de la orden (fuentes aprobadas; exportación de series) |
| G | Informe optimización ≥3 antes/después (29-dic, hoy) | NO EXISTE y **no producible en este entorno**: exige mediciones antes/después (builds/benchmarks) y el dueño retiró Kotlin el 29-dic. Se declara imposible-aquí en vez de fabricar cifras |
| H | Informe cierre de ciclo (31-dic) | Futuro (vence en 2 días); pre-inventario en este reporte |

## Bloqueos que no dependen del agente

1. **Texto de la Orden v2.1 ausente del repo** — formatos exactos de B (§4.6), C (10 campos), D (12×9: ejes) viven solo ahí.
2. **§5 preguntas abiertas** (en PENDIENTES §5): borrador Appteka previo, fuentes aprobadas del piloto,
   exportación OPML/JSON de ejemplo, dispositivos/emuladores de prueba (Kotlin retirado ⇒ emuladores Android fuera de alcance aquí).
3. **P2 decisión del dueño**: deduplicar la pieza 06 dejaría ~47.150 caracteres < 50.000 mínimo; hay que reponer ~2.900 verificados antes de regenerar variantes. La reconciliación de copias ya está hecha (ver arriba); la decisión editorial sigue suya.
4. **P6**: revocar la clave OpenRouter pegada en el chat anterior (acción del dueño en su consola).

## Orden de ejecución propuesto (desde el 24-dic, actualizado)

Hecho ya: (1) P1 cerrado y commiteado · (2) reconciliación pieza 06 ejecutada (pendiente solo su decisión editorial P2) · P4 re-sondeado · P3 preservado en git.
Sigue: (3) A+B — primero hace falta el texto §4.6 o su aprobación para fijar formato; Appteka primero con el generador existente · (4) C+D tras recuperar la Orden o fijar campos/ejes por escrito · (5) E→F solo con respuestas §5.2/§5.3 · (6) G reprogramado a un entorno con toolchain · (7) H el 31-dic con este reporte como inventario previo.

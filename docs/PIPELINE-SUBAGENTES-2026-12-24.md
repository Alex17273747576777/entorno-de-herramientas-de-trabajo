# PIPELINE DE SUBAGENTES · configuración 2026-12-24

Configurado a petición del dueño en este chat. Los nombres pedidos se resolvieron hoy contra el
catálogo real de modelos (`tools.opencode.models`). **Regla de coste:** el dueño declaró el
23-dic que ninguna clave tiene crédito → se usa la variante **free** por defecto; el ID de pago
(o `…-1214`) queda registrado solo para cuando haya crédito. Ningún subagente imprime claves:
las credenciales se usan desde el entorno y el reporte dice «credencial usada: sí (no se muestra)».

## Mapa nombre pedido → ID exacto verificado hoy

| Rol pedido | ID configurado (free, por defecto) | ID alternativo registrado |
|---|---|---|
| Nemotron Super VL (visión: PDF/fotos/diseños) | `opencode/nemotron-3.5-super-vl-free` | `openrouter/nvidia/nemotron-3.5-super-vl:free` |
| Super VL (1M, lectura total del repo) | `openrouter/nvidia/nemotron-3.5-super-vl:free` | `openrouter/qwen/qwen3-vl-235b-a22b-instruct` |
| DeepSeek 1214 (arquitectura / auditoría profunda) | `opencode/deepseek-v4.1-flash-free` | `openrouter/deepseek/deepseek-v4.1-flash-1214` |
| Flint 1.1 (código + tests, tasa de error mínima) | `opencode/flint-v1.1-free` | `openrouter/recursive/flint-v1.1:free` |
| Hy4.1 Flash (frontend visual) | `opencode/hy4-flash-free` | `openrouter/tencent/hy4.1-flash` |
| MiMo (voz → transcripción en tiempo real) | `opencode/mimo-v2.6-flash-free` | `openrouter/xiaomi/mimo-v2.6-flash` |
| Muse Ember (clasificación masiva / asistencia principal) | `opencode/muse-ember-1.1-free` (= modelo de esta sesión) | `openrouter/meta/muse-ember-1.1` |
| Lightning (respuestas rápidas a casos simples) | `opencode/nemotron-3.5-lightning-free` | `openrouter/nvidia/nemotron-3.5-lightning:free` |
| Apoyo ya usado en el chat anterior (lotes en segundo plano) | — | `openrouter/z-ai/glm-5.3:free` |

Mecánica real de este entorno: la herramienta `subagent` admite `agent: explore` (solo lectura:
escaneo/clasificación/auditoría) o `agent: general` (lee y escribe: código), más `model:` con el
ID exacto (solo cuando el modelo lo pide el dueño, como hoy). Los subagentes corren en segundo
plano y devuelven su resultado a este chat; el asistente principal consolida, verifica y commitea.

## Pipeline 1 — Aplicación completa desde cero (adaptado a los censos + feed A–H)

| Paso | Agente: modelo | Entrada → Salida |
|---|---|---|
| 1. Lectura visual | explore · Nemotron Super VL free | PDF/foto/captura de la app → interpretación con citas (qué se ve, versión, textos) |
| 2. Planificación | general · DeepSeek (→1214 si hay crédito) | Interpretación → arquitectura: piezas, datos, APIs, plantilla de censo de 9 dimensiones |
| 3. Código + tests | general · Flint 1.1 free | Plan → código y pruebas unitarias; ejecuta las pruebas y pega la salida real |
| 4. Frontend visual | general · Hy4.1 Flash free | Código → interfaz con render optimizado (piloto del feed, entregable F) |
| 5. Voz → iteración | general · MiMo free | Nota de voz → transcripción literal que alimenta el siguiente ciclo (sin inventarla) |

Regla de paso: nadie avanza a su paso sin el artefacto anterior en disco; si un paso no puede
medir (sin dispositivo/build), escribe «no verificado + causa» y pasa el testigo, no inventa.

## Pipeline 2 — Soporte masivo de bajo coste (adaptado a clasificación 416 e issues)

| Paso | Agente: modelo | Tarea |
|---|---|---|
| 1. Clasificar en masa | explore · Muse Ember 1.1 free | Clasifica cada candidato/issue por prioridad y tipo con la rúbrica escrita **antes** (inactivo/propio/revisar/sin acceso/personal); salida = tabla + conteos |
| 2. Resolver lo simple | explore · Lightning free | Solo casos de la clase ya resuelta: respuesta patrón con evidencia enlazada, sin salir de la clase |
| 3. Derivar lo complejo | general · DeepSeek 1214 | Todo lo que no encaje en el paso 2, con el motivo de derivación escrito; nunca a la fuerza |

Aplicación inmediata: los **96 candidatos restantes** de la clasificación (P1). Guardarraíles:
reanudable por lotes de 40 (script existente), checkpoint tras cada lote, nada se commitea sin
conteo de vuelta (total = 416, sumando las cinco clases).

## Pipeline 3 — Auditoría de proyecto de gran escala (adaptado a Yugen/ShinKu)

| Paso | Agente: modelo | Tarea |
|---|---|---|
| 1. Visión global | explore · Super VL free | Lee repo + docs completos → mapa: módulos, flujos, contratos, estado git real |
| 2. Auditoría profunda | explore · DeepSeek (→1214 si hay crédito) | Seguridad, lógica de negocio y vulnerabilidades, módulo a módulo, con fichero:línea |
| 3. Corrección | general · Flint 1.1 free | Refactoriza solo lo confirmado en el paso 2, con su prueba; lo demás queda como hallazgo, no parche |

Aplicación inmediata: **Yugen** (parches de fase 1+2 aplicados en un clon sin `.git`: primero
restaurar la historia, después auditar el diff contra `docs/PARCHES-YUGEN-FASE*.diff`).

## Guardarraíles comunes (todos los pipelines)

1. Sin secretos en reportes, logs ni commits; la clave OpenRouter expuesta en el chat anterior
   está **prohibida** (revocarla es tarea del dueño, P6).
2. Temporales solo en `$TMPDIR` (`/data/user/0/ai.antialp/files/usr/tmp/opencode`), nunca `/tmp`.
3. Archivos adjuntos originales: jamás modificar/mover/borrar; trabajar sobre copias.
4. Nada de «terminado» sin salida de prueba pegada o artefacto localizado; lo no medible se
   declara «no verificado» con causa y siguiente paso.
5. Push a GitHub solo tras verificación de vuelta (conteos, `make prueba`, hashes según el caso).
6. **Incidente 24-dic:** `opencode/flint-v1.1-free` devolvió «Free usage limit reached» sin tocar
   ningún fichero (verificado). Fallback aplicado: reintento en la misma sesión con
   `openrouter/recursive/flint-v1.1:free`; si también falla, el agente principal ejecuta el paso
   y se anota aquí. Cuotas free por modelo: un modelo agotado no bloquea el pipeline, se degrada.

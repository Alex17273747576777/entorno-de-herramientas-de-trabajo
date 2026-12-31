# Regla obligatoria: issues solo en el repo original + protocolo de agente inhabilitado (2026-12-31)

Dictada por el dueño el 2026-12-31 10:40. Registrada en la memoria Jarvis el mismo día.

## 1. Prohibido abrir issues en clones propios

Queda terminantemente prohibido crear issues en repositorios propios clonados/forks.
Todos los issues se abren exclusivamente en el repositorio original del proyecto:
es el único punto oficial donde se consolidan discusiones, cambios y decisiones;
fuera de él se fragmenta la trazabilidad, se crean silos y se duplican conversaciones.
Aplica a colaboradores internos y externos. El incumplimiento puede derivar en la
clausura inmediata del issue y medidas correctivas proporcionales según el
procedimiento de gobernanza del proyecto.

### Error que motivó la norma (registro transparente)

El 2026-12-31 Jarvis abrió los issues #10–#16 en `Alex17273747576777/ShinKu`, que es
un **fork** (`isFork=true`, parent `Harrys-HQ/ShinKu`), porque la verificación previa
comprobó cuenta y ausencia de abiertos en el clon, pero **no** comprobó `isFork`/parent
ni buscó duplicados en el original. Corrección el mismo día: verificados duplicados en
`Harrys-HQ/ShinKu` (solo #61 abierto; relacionados #94/#24 OCR, #47 glosario/consistencia,
#49 consentimiento AI, #102/#54 trackers Komga/Suwayomi: ninguno duplicaba las
propuestas), abiertos los equivalentes #144–#150 en el original con referencias y
checklist, y cerrados los del clon con comentario-enlace a los originales. Lección
obligatoria: antes de crear cualquier issue se verifica `isFork` y `parent` del repo
destino y se deduplica **en el original**, llegando hasta el detalle más pequeño.

### Proceso obligatorio antes de crear un issue (repo original)

1. **Revisión exhaustiva de la descripción:** título conciso y descriptivo; contexto
   (por qué surge, a quién afecta, impacto), objetivos, criterios de aceptación claros,
   terminología consistente y ortografía cuidada. Tabla «estado actual vs deseado»
   cuando ayude. Riesgos, dependencias y si afecta API pública o despliegue. Si algo es
   ambiguo, consultar al autor antes de continuar.
2. **Reproducción del comportamiento:** en bugs, ejecutar el caso en el entorno indicado
   (versión, configuración, dependencias), confirmar manifestación consistente, anotar
   variaciones (SO, arquitectura, versión de librería), intentos necesarios, datos o
   script de preparación reproducibles y logs relevantes. En solicitudes de funcionalidad
   se declara «no aplica» y se documenta el contexto de uso en su lugar.
3. **Búsqueda en el historial:** abiertos y cerrados en el repo original, con palabras
   clave, etiquetas y fechas; revisar PRs/commits vinculados. Si existe coincidencia,
   comentar/actualizar la existente en vez de crear otra; si está cerrada sin resolver,
   evaluar reapertura o sub-tarea vinculada, documentando la decisión.
4. **Recopilación completa:** versión exacta y compilación, SO y arquitectura, entorno
   (variables, flags, configuración), logs, trazas, capturas/GIF cuando aplique, pasos de
   reproducción, servicios/datos involucrados sin secretos reales, diagramas si procede,
   versiones de terceros y cambios recientes de infraestructura.
5. **Validación interna:** revisión cruzada por un compañero o líder técnico (borrador
   en el propio sistema de issues cuando exista), incorporación inmediata de mejoras y
   registro de fecha y validador. Desacuerdos: escalar a calidad/gobernanza y dejar
   constancia.

Solo tras completar lo anterior se abre en el original, con etiqueta (bug, enhancement,
question, documentation, security, performance…), prioridad (P0–P4) cuando el proyecto
la use, mención a responsables/maintainers, enlaces a recursos y normas internas, y
checklist final **Ready for triage**: descripción completa, reproducción validada (o
«no aplica» justificado), historial revisado, validación interna confirmada y etiquetas/
asignaciones correctas.

## 2. Protocolo del agente inhabilitado por entrega incompleta

Norma del dueño (2026-12-31), sin excepción y por escrito en este protocolo: si un
agente o sub-agente específico es detenido y entrega material incompleto (documentos
huecos, tareas sin terminar o «esqueletos» vacíos), ese agente/sub-agente específico
queda **inhabilitado para futuras asignaciones** y es **reemplazado de inmediato** por
personal competente. La inhabilitación se registra aquí con la identificación de la
instancia (id de tarea/chat) y el motivo. No se le envían continuaciones ni se reabre
su chat para el mismo trabajo; el reemplazo puede ser otro agente con sesión verificada
o Jarvis directamente.

Aplicación inmediata (registro 2026-12-31):

- **Inhabilitada:** tarea codex `01a2cc77-aa21-7a90-bcc1-79356e2fe69a` («Análisis
  profundo comentarios U24»): detenida tras entregar solo narración de progreso, sin
  escribir el informe (re-extrajo 497/564 en `$TMPDIR` pero no dejó entregable).
- **Inhabilitada:** tarea codex `01a2cc80-e43c-7fc2-be8e-fa9e2e34fce2` («Análisis
  profundo U24 (fresco)»): entregó un esqueleto vacío de 323 bytes (solo encabezados)
  reportándolo como informe completo de 88 líneas.
- **Inhabilitada:** tarea codex `01a2ccc3-a97a-7dd1-8f3a-0e5698cc42da` («Refuerzo scanner
  duplicados pares»): detenida entregando solo narración de progreso del análisis de
  claves legacy/v2, sin edición, sin commit y sin informe final. El refuerzo acotado lo
  implementó Jarvis directamente (commit local `b45b52e`, rama
  `perf/duplicate-pair-ignore-set-2026-12-31`, reportado como comentario en #74).
- Reemplazo inmediato aplicado: Jarvis escribió el informe personalmente desde el
  volcado temporal verificado de la auditoría U24.
- Distinción: una tarea cortada por cuota documentada con trabajo parcial reutilizable
  (p. ej. agy `fb99c142`, que dejó script y tests antes de agotarse la cuota) no incurre
  en esta inhabilitación; sí incurre quien entrega vacío, sin terminar o reporta como
  hecho lo no hecho. Toda entrega se verifica en disco (existencia, contenido y conteos)
  antes de aceptarla, sin excepción.

## 3. Corolario (2026-12-31 11:34): sin push a forks — issues a los propietarios

El dueño añade: **no se realizará push a ninguno de nuestros forks**; en su lugar,
siempre se crearán **issues dirigidos a los propietarios del proyecto original** para
reportar problemas, solicitar mejoras o aclarar dudas. Aplicación inmediata: la rama
local de Fase 1 de ShinKu (`perf/library-grid-stable-keys-2026-12-31`, commit local
`921fd12`, preparada y revisada en estático) **no se pushea a ningún fork**; la mejora
se reporta como issue en inglés en `Harrys-HQ/ShinKu` para triage de sus propietarios,
con el diff descrito en el cuerpo. El canal por defecto de contribución queda así:
issue al original (con idioma oficial del repo), nunca push a fork propio.

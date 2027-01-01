# Lista de reglas universales · destilada del censo (2027-01-01)

> Destilación de todas las fuentes normativas vigentes censadas hoy
> (memoria de Jarvis + 9 archivos de `reglas/` + esquema del Mega-Censo +
> informe de verificación del chat anterior con sus ambigüedades A1-A8).
> Cada regla declara su fuente exacta; si dos fuentes parecen chocar, la
> regla incluye la resolución. Ninguna regla nueva se inventa aquí: lo
> derivado de errores verificados se marca **[antipatrón verificado]**.

## A. Jerarquía, vigencia y cambio de normas

- **RU-A1 · Las normas solo cambian por orden expresa del dueño**, con
  entrada fechada en el documento correspondiente y sincronización a
  GitHub+GitLab. Fuente: NORMAS-PERMANENTES L106-113.
- **RU-A2 · En conflicto, se registra la desviación por escrito antes de
  actuar** (no se resuelve en silencio). Fuente: FEYNMAN L65-69 y
  NORMAS Norma 1 L36-39.
- **RU-A3 · Los documentos cerrados no se reescriben**: las correcciones se
  añaden fechadas y motivadas, o como anexo; prohibido reescribir el pasado
  sin constancia (R8). Fuente: FEYNMAN L62, L68.

## B. Repositorios, sincronización e issues

- **RU-B1 · Sincronizar siempre con GitHub y GitLab.** Toda actividad queda
  respaldada en la nube (commit+push o issues); nunca solo en local. Si una
  tarea dijera «sin push», esta regla la corrige: se sube igualmente al
  cerrar. Fuente: memoria Jarvis 2026-12-29.
- **RU-B2 · Un proyecto, un repositorio de referencia; la producción vive
  dentro del repo** (G33). El taller/local es tránsito efímero de
  preparación y verificación; lo que dura más de un turno va al repo en el
  mismo turno. Fuente: REGLAS-FORTALECIDAS 2026-12-03, G33 L446-480.
- **RU-B3 · Issues solo en el repo ORIGINAL**, nunca en clones/forks
  propios. Proceso previo obligatorio de 5 pasos (revisión exhaustiva;
  reproducción o «no aplica» justificado en features; búsqueda en historial
  completo abiertos/cerrados/PRs del original; recopilación completa;
  validación interna) y checklist «Ready for triage» antes de abrir.
  Fuente: REGLA-ISSUES L28-58. (La memoria tenía este texto truncado; manda
  el archivo del repo.)
- **RU-B4 · Un issue solo si aporta** (G24): reproducción copiable, causa
  raíz con fichero:línea, criterio medible de verificación y alcance
  negativo («qué NO se pide»). Nunca quejas sin análisis ni duplicados (se
  comprueba con `state=all`). Fuente: FORTALECIDAS G24 L166-250.
- **RU-B5 · Silencio en espacio ajeno** (G32): publicar una sola vez,
  completo y validado; nada de comentarios de estado, tandas ni ruido.
  Fuente: FORTALECIDAS G32 L400-442.
- **RU-B6 · Nunca push a forks propios**: las mejoras se reportan como
  issues a los propietarios del original, en el idioma oficial de ese repo
  (README/CONTRIBUTING/plantillas mandan; trabajo interno con el dueño,
  siempre en español). Fuentes: REGLA-ISSUES corolario L92-101;
  REGLA-IDIOMA L5-19.
- **RU-B7 · Codeberg está abandonado**: nada en esa plataforma, por ninguna
  autorización; excepción expresa (2026-12-31 09:56). Su URL retirada solo
  se revertiría con orden expresa. Fuente: memoria Jarvis.

## C. Agentes, tareas y continuidad

- **RU-C1 · Sesión verificada antes de lanzar cualquier agente**: salud +
  config + modelos consultados, elección justificada y registrada en la
  misión, seguimiento por eventos sin polling, trazabilidad completa y
  cierre archivado+sincronizado. Si un agente exige login en su chat, no se
  lanza y jamás se pide la contraseña. Fuente: REGLA-SESION L5-33.
- **RU-C2 · Agente inhabilitado si entrega vacío/incompleto o reporta como
  hecho lo no hecho**; se le reemplaza de inmediato (otro agente verificado
  o Jarvis) y no se le reabre el chat para ese trabajo. Distinto: un corte
  por cuota con trabajo parcial reutilizable no inhabilita. Toda entrega se
  verifica en disco (existencia, contenido, conteos) antes de aceptarla.
  Fuente: REGLA-ISSUES L60-90. **[antipatrón verificado hoy: subagentes y
  falsos «terminado» en el chat anterior, L24882]**
- **RU-C3 · Ante una duda con consecuencias, cuestionario; nunca adivinar**
  (G25): opciones concretas con coste, trabajo que continúa en paralelo, y
  jamás preguntar lo que el repo ya responde (se mide antes). Fuente:
  FORTALECIDAS G25 L254-297. Aplicada hoy en esta misma sesión.
- **RU-C4 · Reanudación exacta** (G26): cada turno abre verificando el
  terreno (reloj, disco, clones y sus commits, procesos vivos) y el punto
  de control guardado; lo que sigue vivo se lee, no se relanza. Fuente:
  FORTALECIDAS G26 L301-352.
- **RU-C5 · Misiones para todo trabajo de varios pasos**; delegar lo grande
  o paralelo, hacer lo rápido directamente, y verificar todo «done» antes
  de aceptarlo. Sin esperas dentro del turno: los resultados vuelven como
  eventos. Fuente: guía Jarvis (command center) y práctica de hoy.

## D. Entorno limitado y herramientas

- **RU-D1 · Prohibidos Python, Kotlin, Ruby y JavaScript en entornos con
  recursos limitados**; lenguajes ligeros C/C++/Rust, validados con
  benchmarks, análisis estático, perfiles de energía y auditorías; cada
  build con informe de métricas (gráficos, estrés, energía), revisión de
  arquitectura, toolchain documentado y desviaciones solo por escrito y
  aprobadas antes de main, con registro de incidencias. Fuente: NORMAS
  Norma 1, L10-39.
- **RU-D2 · Toda herramienta nueva de este dispositivo se escribe en Rust**
  (o equivalente moderno solo si Rust no cubre el caso), con su `test-*` y
  salida de prueba en el commit. Fuente: REGLA-RUST L8-12, L35-37.
- **RU-D3 · Resolución de la tensión Python heredado vs RU-D1**: el harness
  Python existente (`make prueba`, scripts de `habilidades/kit`) es un
  oráculo transitorio deliberado, no un modelo a seguir; no se elimina de
  golpe ni se amplía: cada pieza se migra Python→Rust fase a fase con
  benchmark y paridad de salida/tiempo/memoria, y solo entonces se retira
  la versión anterior declarando cuál manda. Las apps Android del
  ecosistema (Kotlin) y el feed web quedan bajo el toolchain de su
  plataforma. Fuentes: REGLA-RUST L13-31; FORTALECIDAS (scripts Python
  históricos, 2026-12-03/04, anteriores a la Norma 1 del 2026-12-31).
- **RU-D4 · Prohibido importar bibliotecas externas en herramientas de
  trabajo**: todo desde cero sin copiar de la web; solo implementación
  propia bajo licencia abierta con algoritmos documentados, tests
  exhaustivos, changelog y repo interno de snippets aprobados;
  reutilización interna señalada (fuente/cambios/motivo), validación
  firmada por calidad y rollback por versiones. Fuente: NORMAS Norma 2,
  L41-69.
- **RU-D5 · El entorno no se hereda: se reconstruye y se verifica antes de
  compilar**, midiendo tiempo y peso de cada capa; el taller es efímero
  por diseño. Fuente: FORTALECIDAS G34 L484-563 y R-7 L100-104.

## E. Medición, verificación y aprendizaje

- **RU-E1 · Antes de cada build: leer, anotar y releer al menos 3 veces
  toda la documentación relacionada**, sección por sección; prohibido
  limitarse a primeras/últimas líneas o delegar la lectura en subagentes;
  reflexionar al menos 2 veces y validar el resumen crítico con un
  colega/supervisor. Tras el build: informe archivado con resultado,
  errores, logs, causa raíz, métricas y acciones correctivas, documentación
  actualizada y retrospectiva con actas firmadas y plan de acción. Fuente:
  NORMAS Norma 3, L71-104.
- **RU-E2 · Pasada individual siempre** (2027-01-01): medición y validador
  oficial pieza a pieza, acta publicada aunque la pieza ya esté bien;
  editar y commitear **solo** la pieza que falla, individualizadamente. La
  tarea se completa al 100 % o se reporta el bloqueo exacto con evidencia;
  jamás un «hecho» parcial. Fuente: REGLA-PASADA-INDIVIDUAL L8-22.
- **RU-E3 · Ningún cero es éxito sin conteo declarado** (R-2); **la
  autoprueba fabrica su propio caso** y no depende del defecto (R-3);
  **medir contra la fuente, no contra el modelo mental** (R-4);
  **un medidor se prueba primero** contra el caso conocido y contra el
  original como control negativo, y la cifra que no distingue se retira
  públicamente (R-9). Fuentes: FORTALECIDAS R-2/R-3/R-4/R-9.
- **RU-E4 · Cada error propio cierra con una herramienta** (R-5): si una
  tarea se hizo dos veces a mano, la tercera es un script/comando
  registrado y reutilizable; la deuda sin mecanismo queda visible, no
  olvidada. Fuente: FORTALECIDAS R-5 L71-81.
- **RU-E5 · Toda cifra viaja con su repo, su comando exacto con ruta
  absoluta y su unidad/método** (G28); si una cifra publicada era falsa, se
  corrige con comentario visible, no borrando el error. Fuente:
  FORTALECIDAS G28 L356-396.
- **RU-E6 · Aprendizaje universal con método Feynman, sin excepción en toda
  anotación nueva o ampliada**: leer, anotar, reinterpretar, analizar,
  verificar contra evidencia actual y universalizar declarando condiciones
  y límites; plantilla obligatoria «En palabras simples / Ejemplo / Lo que
  aún no sé / Verificado así»; heurísticas R1-R9 (hechos antes que
  etiquetas; problema = lección fechada; nada desde el recuerdo; soltar con
  trazabilidad; conectar antes que separar; preguntar para avanzar; servir
  a quien leerá; recomenzar a la vista; crecimiento continuo). Fuente:
  REGLA-APRENDIZAJE-FEYNMAN L29-63.
- **RU-E7 · Escaneo previo como comando, no como intención** (R-1): el
  estado del entorno se mide con un comando que emite veredicto
  (LISTO / LISTO CON AVISOS / BLOQUEADO) y línea base comparable. Fuente:
  FORTALECIDAS R-1 L8-21.

## F. Publicaciones de La Bandita

- **RU-F1 · Reglas de la casa de las piezas**: sin URLs de sitios de
  lectura (solo nombres de fuente en backticks); etiquetas de tipo de
  fuente (oficial), (fansub), (scanlation), (agregador); límites de tamaño
  META ≤48k y pública/privada 50k-84k; categorización .es. dedicado vs
  .all. general; formato y tipo de fuente son preguntas separadas (la
  anotación de formato no certifica procedencia ni autorización). Fuente:
  esquema-mega-censo §3.1 L35-40 y contenido verificado de la pieza 25.
- **RU-F2 · [antipatrón verificado] Nunca anexar bloques «universales» a
  todas las publicaciones sin verificar su pertinencia pieza por pieza.**
  Es exactamente el error retirado hoy (Cobertura en 70 piezas y Censo en
  55 no relacionadas, commits `5a7140591` y `1b07685ca`): antes de una
  edición masiva se inventaría con grep, se fija alcance por pieza, y
  después se verifica el diff archivo por archivo.
- **RU-F3 · Las excepciones se conservan con su motivo**: la sección
  integrada de la 25 pública y la variante «(enriquecimiento)» de la 27
  fueron pedidas expresamente y no son anexos; no se tocan sin orden nueva.

## G. Identidad, plataforma y memoria

- **RU-G1 · Usuarios por forja**: GitHub/GitLab
  `Alex17273747576777` (14 dígitos numéricos); Codeberg
  `Alex1727374757677` (13) está abandonado y su asimetría **no es errata**:
  no verificarla ni corregirla. Nombres canónicos: `ShinKu`, `AniZen`,
  repos ProjectNox-org `*-extensoes` (grafía portuguesa real). Fuentes:
  memoria Jarvis; FORTALECIDAS R-6 L85-96; verificación de hoy.
- **RU-G2 · Clave/API de OpenRouter: decisión cerrada del dueño** — no
  revocarla hasta acabar el trabajo en curso; no listarla como pendiente
  ni insistir en revocarla. Fuente: memoria Jarvis 2026-12-29.
- **RU-G3 · El repo manda sobre la memoria**: la nota de memoria de Jarvis
  puede truncarse o quedar obsoleta; el texto autoritativo vive en
  `reglas/` (caso verificado hoy: regla de issues). Toda memorización =
  anotar en el repo + sincronizar GH+GL + actualizar la nota con punteros.
  Fuentes: G33; hallazgo del censo de hoy.
- **RU-G4 · Idioma**: trabajo interno con el dueño, siempre en español; los
  aportes a cada repo externo, en su idioma oficial (RU-B6). Jarvis se
  refiere a sí misma en femenino. Fuentes: instrucciones permanentes del
  chat; REGLA-IDIOMA L29-31.

## H. Validación de esta lista

- **Pasadas realizadas**: (1) lectura completa de las 9 fuentes de
  `reglas/` y del esquema (164 líneas); (2) contraste cruzado fuente a
  fuente detectando duplicado FORTALECIDAS 12-03/12-04, tensión Python
  heredado vs Norma 1 (resuelta en RU-D3) y obsolescencias del esquema
  (§6.4, §4.4); (3) contraste contra la práctica verificada de hoy
  (verificación del chat anterior A1-A8 y limpieza Nox con commits
  `5a7140591`/`1b07685ca`).
- **Limitación declarada**: la validación con un colega/supervisor que
  exige la Norma 3 **no pudo hacerse**: ningún agente externo tiene sesión
  utilizable hoy (cuotas 100 % y reset en 148 h/22 días, Claude sin login,
  dsh sin saldo, opencode sin conexión al lanzar). Queda registrada como
  desviación pendiente (RU-A2): la lista se someterá a un agente verificado
  en cuanto alguno recupere sesión, antes de usarla como base de builds.

## Plantilla Feynman de esta anotación

- **En palabras simples:** estas reglas son el reglamento de la casa
  copiado en una sola lista corta: qué se puede tocar, dónde se guarda,
  cómo se mide y quién lo revisa, para no tener que acordarse de todo.
- **Ejemplo:** el error de anexar la nota Cobertura a 70 piezas se habría
  evitado con RU-F2 (inventario y pertinencia pieza por pieza antes de
  editar) y con RU-E2 (pasada individual: solo se toca lo que falla).
- **Lo que aún no sé / preguntas:** ¿cuáles son los pasos 4-5 exactos ya
  recuperados en RU-B3? (resueltos desde el archivo; la memoria truncada
  queda por reconstruir). ¿Quién validará como colega cuando un agente
  tenga sesión? ¿Yugen tendrá remoto propio? Siguiente verificación:
  validación por agente verificado y decisión sobre Yugen/directorios sin
  git.
- **Verificado así:** lectura íntegra de los 9 archivos de `reglas/` más el
  esquema y la memoria (2027-01-01); inventario git por comando con rutas
  absolutas (censo companion); commits `5a7140591` e `1b07685ca` con grep
  posterior de verificación.

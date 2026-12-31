# Seguimiento de pendientes y acta de cierre · 2026-12-29

Documento persistente en el repo (sobrevive a la conversación). Reemplaza a cualquier tracker
externo (Linear/Notion/Sheets) mientras el dueño no autorice uno: no hay credenciales para
esos servicios en este entorno, y un tracker local versionado es auditable y suficiente.

## Acta de cierre — misión "Verificar al 100% el contexto del chat anterior"

- **Estado:** cerrada 2026-12-29, 5/5 pasos, aceptada por el dueño (aceptó el barrido
  estructural propio en sustitución de la auditoría línea-por-l línea de subagentes Claude,
  que falló por falta de sesión: `Not logged in`).
- **Método ejecutado:** escaneo automatizado de las 9.107 líneas del export
  (`/data/user/0/ai.antialp/files/usr/tmp/audit_export.py`) + lectura completa de las
  6 memorias del proyecto (9–10 líneas c/u) + contraste con el entorno real.
- **Confirmación explícita entregada:** contexto reconstruido en lo estructural/factual;
  **no** reconstruido en lo semántico línea-por-línea. Irrecuperable desde el export:
  17 salidas truncadas (líneas 538, 1500, 4003, 4327, 4473, 4682, 4891, 5100, 5366, 5575,
  5839, 6048, 6258, 6276, 6294, 6312, 6331), ids de sesión truncados en origen y
  contenido entre copias repetidas (48 líneas largas ×8 no cotejadas una a una).
- **Sin pendientes en esta misión.** Lo demás son encargos separados (abajo).

## Tracker por bloque (quién desbloquea)

### Bloque A — Solo el dueño (decisiones)

| ID | Pendiente | Acción del dueño | Estado |
|---|---|---|---|
| P6 | Revocar clave OpenRouter filtrada en un chat anterior | Revocar en openrouter.ai → generar otra sin pegarla en chats (procedimiento abajo) | **Diferida por decisión del dueño (29-dic): primero terminar las demás sesiones. Riesgo aceptado por el dueño; se retoma al cerrar los bloques.** **Alineación 31-dic-2026: decisión cerrada del dueño — la clave OpenRouter NO se revoca y P6 deja de figurar como pendiente (memoria Jarvis); el procedimiento de abajo queda solo como referencia histórica.** |
| P2 | Pieza 06: ¿deduplicar o mantener duplicados? (copias ya reconciliadas por fast-forward, sin pérdida) | — | **RESUELTA sin edición (29-dic):** los párrafos repetidos son etiquetas estructurales de atribución por canción («Texto leído» ×9, «Lectura propia» ×9, «Fuente…» ×8 en 40 secciones) — quitarlas rompería la atribución que exigen las reglas. Las tres variantes ya están VERDE en el validador oficial: pública 51.556 (WhatsApp), privada 51.429 (WhatsApp), META 47.540 (archivo ≤48.000). La premisa de deduplicación del 24-dic quedó superada por el cierre `f090a42`. |

### Bloque B — Insumos para Lotes C–F (bloqueantes)

| Lote | Insumo exacto que se pide | Mensaje listo para enviar |
|---|---|---|
| C | Los **10 campos** de `registro_errores.csv/.md` de la Orden v2.1 | "Pásame el texto de la Orden v2.1 (o solo la tabla de campos de `registro_errores`: nombre y tipo de cada uno de los 10 campos). Con eso genero C en el acto desde los errores ya registrados en el workspace." |
| D | Los **ejes** de la matriz 12×9 (qué son las 12 filas y las 9 columnas) | "Pásame los ejes de la matriz 12×9 de la Orden (nombres de filas y columnas). Con eso la relleno desde los censos del Lote B (`632c341`) sin inventar dimensiones." |
| E/F | §5.2 (fuentes aprobadas del piloto) y §5.3 (exportación OPML/JSON de ejemplo o lista anonimizada) | "Respóndeme §5.2 (qué fuentes autorizas para el piloto) y §5.3 (OPML/JSON de ejemplo o anonimizado). Con eso salen la arquitectura E y el piloto F." |
| G | — | **Retirado por orden del dueño (29-dic): Kotlin fuera de este entorno.** No se toca. |
| H | Cierre de ciclo (vence 31-dic) | Se escribe el 31-dic con este tracker + Lote A (`f62f8cd`) como inventario. |

### Bloque C — Lote B: verificación incompleta (no bloqueante para C–H)

| Hecho | Estado |
|---|---|
| 9 censos + resumen | Existen (`632c341`): Appteka 1065 filas generado hoy; anizen 19 / kototoro 50 / shinku 6 forks (mega-censo 22-dic); Miyomi 191 (API viva hoy); FMHY (datos 23-dic); wotaku/everythingmoe/anipirate **declarados sin cosecha** |
| 3 verificaciones de la Orden | **Pendientes**: dispositivo, descargas, reproducción de reportes (Kotlin retirado ⇒ dispositivo/emulador fuera de alcance aquí) |
| Cosecha real Wotaku/EverythingMoe/AniPirate | **Pendiente**: no existe en el workspace; no se inventa |
| Descargas (verificación parcial 29-dic) | Suma de `download_count` de assets (API GitHub, primeras 100 releases): Kototoro **137.462**, ShinKu **6.785**, AniZen **366** (anómalo bajo: no cuenta canales tipo F-Droid/IzzyOnDroid; tratar como suelo, no total), Miyomi **0** (sitio web sin assets de release). Dispositivo y reproducción de reportes siguen pendientes (Kotlin retirado ⇒ sin build local). |

### Bloque D — GitHub (depende de mantenedores; seguimiento sin implementación nuestra)

| Repo | Issues abiertos por esta sesión | Alcance |
|---|---|---|
| ShinKu | #61, #72, #88 + #107–#143/#141/#142/#143 (series #107–#143) | Solo manga |
| AniZen | #147–#153, #155–#158, #160–#163 (#154/#159 cerrados por alcance) | Solo video |
| Yugen | #66–#84 | Mixto (video+manga+novela) |
| AniZen #163 | Bug "Orphaned" diagnosticado (causa probada: paquetes 14.x ausentes del índice 16.x de 302 paquetes; repo `ProjectNox-org/anime-extensoes`, AniZen Beta r5126 `3a907b3b5`, TECNO BG7 Android 13/HiOS V13.0.0) | Solo falta la prueba del reportero de reinstalar un paquete que sí siga en el índice |

## Procedimiento de rotación de la clave OpenRouter (P6) — referencia histórica (decisión cerrada 31-dic-2026: no revocar)

1. El dueño entra a openrouter.ai → API Keys con su cuenta (esta clave **no** se pega en ningún chat).
2. Revoca la clave filtrada (botón de la fila correspondiente; si hay duda de cuál es, revoca y reemite).
3. Crea una clave nueva y la guarda **solo** en su gestor de contraseñas.
4. Actualiza los sitios donde vivía la clave vieja (variables de entorno/servicios) por la nueva.
5. Opcional: revisa el registro de uso de OpenRouter por actividad anómala previa a la revocación.
6. El agente nunca recibe la clave: solo necesita que el dueño confirme "revocada y rotada".

## Hechos de entorno verificados 2026-12-29 (para que conste)

- Workspace completo en `/data/user/0/ai.antialp/files/home/projects/` (15 directorios proyecto,
  incluidos `ShinKu`, `AniZen`, `Yugen`, `guia-bandita`, `la-bandita-archivo`).
- `gh` conectado como `Alex17273747576777` (usado durante toda la sesión: 60+ issues creados).
- Copia `la-bandita-archivo/guia-bandita/` **existe** en disco junto a `guia-bandita/`; su relación
  exacta (migración pendiente vs. copia deliberada) queda como pregunta abierta del Bloque A/B,
  no asumida.

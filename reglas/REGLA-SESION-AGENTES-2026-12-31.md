# Regla permanente: sesión verificada antes de lanzar agentes (2026-12-31)

Dictada por el dueño el 2026-12-31 09:51. Registrada en la memoria Jarvis el mismo día.

## Prohibición

Está estrictamente prohibido lanzar tareas con agentes sin haber verificado que la
sesión del agente está iniciada y activa. Motivo inmediato: la tarea Claude
`d316ec1b` («Verificación contexto chat anterior») falló al instante con
«Not logged in · Please run /login», aunque el indicador de salud marcaba
Claude Code como «Listo»: instalado y listo **no** equivale a sesión iniciada.

## Procedimiento obligatorio antes de cada lanzamiento (`jarvis_task_start`)

1. **Sesión activa.** Comprobar con `jarvis_get_health` y
   `jarvis_get_config(area=agents)` que el agente está habilitado y operativo,
   sin alertas ni sesión expirada. Si el agente exige inicio de sesión en su
   propio chat (p. ej. Claude con `/login`), **no lanzarlo**: corresponde al
   dueño iniciar sesión en la app; Jarvis nunca pide ni guarda contraseñas.
   Si la conexión se pierde a mitad, se detiene y se reautentica antes de seguir.
2. **Agentes disponibles.** Consultar `jarvis_list_models` (y `jarvis_team_list`
   si aplica): anotar agente, modelo seleccionado, capacidades, limitaciones y
   configuración previa necesaria (variables, credenciales, dependencias).
3. **Selección justificada.** Elegir el agente más eficaz para la tarea
   (carga, compatibilidad con el entorno, modelo/recursos, tiempo estimado,
   licencias/cuota) y registrar el motivo y los criterios en la misión.
4. **Ejecución.** Lanzar solo con la sesión verificada. Confirmar que el
   disparador quedó registrado y seguir el progreso por los eventos del
   sistema (sin esperas ni sondeos dentro del turno). Registrar incidencias.
5. **Trazabilidad.** Documentar siempre objetivo, parámetros, archivos de
   entrada, impacto previsto y criterios de éxito. Nada de actuar al azar.
6. **Cierre.** Al terminar y confirmar los reportes: cerrar la tarea, archivar
   los registros en este repositorio y sincronizar GitHub + GitLab.

## Aplicación al caso que originó la regla

- Tarea Claude `d316ec1b`: fallida por falta de sesión (verificado a posteriori).
- Tarea agy `3e8e0736` (misma verificación): lanzada antes de dictarse esta
  regla; verificada en marcha el 2026-12-31 — hub de Antigravity en línea,
  agente habilitado, modelo por defecto Gemini Helium (High), ejecutando
  herramientas (scripts de extracción sobre el exportado).

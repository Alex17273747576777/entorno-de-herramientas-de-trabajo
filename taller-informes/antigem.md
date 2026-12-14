# Auditoría · antigem

**Fecha:** 2026-12-12 · **Cabeza sincronizada:** `21e75f80` (espejo) · **Versión:** 2.0.8 (versionCode 161) · **Licencia:** GPL-3.0 · **36 MB · 1.428 archivos**

## Qué es

AntiGem: espacio de trabajo de programación con IA para Android (la app en la que corre esta
conversación). Agentes Antigravity/Claude Code/OpenCode/Codex/DeepSeek, terminal Linux real,
editor de código y navegador controlable por el agente.

## Estructura

- **Lenguajes**: Kotlin 759 · Go 292 (puente `agy_ide_bridge/`) · Markdown 123 · XML 72 · Python 18 · shell 16 · JS 16.
- **Directorios**: `app/` (884) · `agy_ide_bridge/` (168) · `netcap/` (139) · `docs/` (105) · `user_docs/` (21) · `proto_generator/` (19) · `mini_app_docs/` (19) · `scripts/` (16) · `extension_docs/` (14) · `extensions/` (9) · además `termux-am/` y `termux-terminal-emulator/` (subproyectos propios).
- Rama por defecto: `standalone`.

## Reglas de la casa (leídas del propio repo)

1. **ISSUE_GUIDE.md**: un issue debe poder reproducirse; se piden versión, build, dónde corren
   los agentes, teléfono y Android, pasos, error literal, captura y logs. Sin eso se cierra.
   Un problema por issue. Se escribe en **inglés**. Nada de secretos en el issue.
2. **CONTRIBUTING.md**: orden **issue → aprobación → código**; rama desde `standalone`;
   un issue por PR; probar en teléfono real; prioridades: rendimiento, seguridad, usabilidad;
   se rechaza lo que puede ser plugin/mini app/skill/MCP.
3. **AGENTS.md** (para agentes que editan el repo): no usar emulador; etiquetar cada fila de
   Ajustes con `SearchableSetting`; no editar en silencio; explicar antes de tocar;
   no compilar release; no hacer push/commit; comprobar procesos antes de lanzar tareas.
4. **Plantilla**: 7 formularios (`bug`, `crash`, `install_setup`, `agent_problem`,
   `improvement`, `new_feature`, `other`) + `config.yml`.

## Observaciones

1. `AGENTS.md` mezcla reglas universales con un bloque condicional «solo si eres un modelo
   Gemini» (incluida la prohibición de `gradle install`): conviene que cada agente sepa qué
   parte le aplica.
2. El repo es GPL-3.0 y los repos de terceros que contiene (Termux derivative) conservan su
   procedencia.
3. No se compila ni se firma en este entorno: cualquier afirmación de compilación queda
   SIN_VERIFICAR hasta que el CI lo pruebe.

## Cobertura

Inventario completo (1.428 archivos), README, ISSUE_GUIDE, CONTRIBUTING, AGENTS y plantilla de bug leídos. La app de 884 archivos se audita por tandas si se pide una mejora concreta.

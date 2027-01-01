---
name: antigem-jarvis-ops
description: Safe AntiGem Android operations for Jarvis: verify agent sessions/quotas before delegating, enforce 1-2 concurrent tasks for 3.7 GiB RAM stability, look up installed skills and universal MCP/plugin catalogs, and keep GitHub+GitLab synchronized.
---

# AntiGem Jarvis Operations

## Before Delegating Any Task (`jarvis_task_start`)
1. Run `jarvis_get_health` and `jarvis_get_config(area="agents")`.
2. Run `jarvis_list_models` and `jarvis_get_usage`.
3. Never launch an agent without verified login or with 0% quota:
   - Prefer `agy` (Antigravity) and `claude` (when `claude auth status` confirms `loggedIn: true`).
   - Avoid `codex` when monthly quota is 100% used.
   - Avoid spawning 4 parallel OpenCode tasks on this 3.7 GiB RAM phone (causes `Step interrupted`). Keep concurrency at **1–2 lightweight tasks**.
4. Record agent choice reason in the mission, never poll in loops, and verify subagent outputs directly before accepting them.

## Local Catalogs in `entorno-de-herramientas-de-trabajo`
- Installed gallery (159 skills, 30 MCPs): `docs/GALERIA-HABILIDADES-Y-MCP-2027-01-01.md` and `.tsv`
- Universal & Marketplace catalog (177 Antigravity, 315 curated Claude, 8,360 Claude directory, Cascade MCP, universal registries): `docs/CATALOGO-UNIVERSAL-MCP-PLUGINS-SKILLS-2027-01-01.md` and TSV indices.
- Search without Python: `grep -i "<term>" docs/catalogo-*.tsv docs/galeria-*.tsv`.

## Guardrails
- Never modify original attached files under `~/.antigem/uploads/`.
- Never hand-edit `~/.gemini/config/config.json` or managed app wrappers (`/data/user/0/ai.antialp/files/usr/bin/opencode`).
- Always sync commits to both GitHub (`origin`/`github`) and GitLab (`gitlab`).
- Codeberg is permanently abandoned (2026-12-31).
- OpenRouter API key: owner decided NOT to revoke until current work finishes (closed decision).

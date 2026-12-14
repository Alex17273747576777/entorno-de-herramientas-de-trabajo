# Espacio de trabajo restaurado · espejos y credenciales

**Fecha:** 2026-12-12 · **Fuente:** `workspace-*.zip` adjunto (879 entradas, 110 MB; original intacto)

## Credenciales
- `tokens.json` del zip contiene los 4 tokens de forjas (GitHub fino, GitHub clásico, GitLab,
  Codeberg): los mismos que ya estaban guardados en `~/.config/credenciales/tokens.env` (600).
- Extraídos a `~/.config/llave-archivo/` (700). Ningún valor se imprime ni se escribe en un repo.
- `gh` ya está autenticado; el token tiene `admin/push` sobre `la-bandita-archivo` (leído, no usado).

## Sistema de espejos (`espejos/`, restaurado y ejecutado)
No es una copia de código: es un **manifiesto de estado** (HEAD, fecha, issues abiertos,
releases) + historial **JSONL** de cambios, de solo lectura sobre los originales.

- **Autoprueba: 12 comprobaciones, 0 fallos** (incluye una lectura real de GitHub: ShinKu
  HEAD `6067eaa3cd`, 7 issues).
- **Pasada real: 13 repos en 20,3 s · 10 cambios nuevos.**

### Qué cambió mientras no estábamos (desde el registro del 2026-12-10)
| Repo | Cambios |
|---|---|
| Kototoro-app/Kototoro | commits (PRs #974, #986), issues 16→18 |
| PineappleTwilight/hyoukan | release v2.0.5→v2.0.7, commit, issues 9→8 |
| NuvioMedia/NuvioMobile | issues 715→720, commits |
| AnantPlay/android | issues 2→3, release |
| anshdeepofficial1/AniDash | release v4.1.7→v4.1.8, issues 3→0, commits |
| ProjectNox-org/anime-extensoes | commits «Sync upstream» |
| Suwayomi-Tsumiru | issues 24→25 |

## Fallos de portabilidad corregidos (en la copia, propuestos al original)
1. `TOKENS` estaba fijo a `/home/user/.config/sesion/tokens.json` → ahora `ESPEJO_TOKENS`.
2. La autoprueba escribía en `/tmp/...` → ahora usa `TMPDIR` (en Android no existe `/tmp`).

## Pendiente
- Proponer al repositorio original los dos arreglos de portabilidad (issue, no PR, según Q4→B).
- `plano.py` (¿nuestros clones van al día?) contra los clones de `audit/`: **no aplicable tal cual** —
  exige que los clones tengan `.git` (lee `git remote/HEAD/commits`) y aquí son tarballs sin `.git`;
  además también fija `/home/user` y escribe en `/tmp`. La comprobación equivalente ya existe:
  `bash sincronizar.sh <repo> --verificar` (compara la cabeza remota con el estado registrado).

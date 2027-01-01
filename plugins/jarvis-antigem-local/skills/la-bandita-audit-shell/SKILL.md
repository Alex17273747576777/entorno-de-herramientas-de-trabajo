---
name: la-bandita-audit-shell
description: Audits and verifies all markdown publications in la-bandita-archivo using pure shell/awk (no Python), checking META <= 48,000 chars, public/private 50k-84k bands, C2 map entries (5-12), C4 FAQ questions (6-12), exact signature, variant completeness, and zero residual Nox Cobertura blocks.
---

# La Bandita Audit (Pure Shell / Awk)

Use this skill whenever validating or auditing `la-bandita-archivo/publicaciones/*.md`.

## Mandatory Criteria
1. **No Python on limited-resource Android environments** (Norma Permanente 1, 2026-12-31). Use `wc`, `grep`, `awk`, `sed`, `git grep`.
2. **No external libraries** (Norma Permanente 2).
3. **META size cap:** `*-META.md` must be `<= 48,000` characters measured with `wc -m` (report `wc -c` bytes alongside for transparency).
4. **Public / Private band:** `50,000–84,000` characters (`wc -m`). Shorter single-artifact pieces (e.g., pub 29) must declare their band gap honestly without padding or mixing lists.
5. **No cross-list padding:** Never mix items from two different lists just to hit a character target.
6. **Zero `Cobertura de formatos` blocks:** `git grep -in "Cobertura de formatos" publicaciones/` must return 0 hits.
7. **C2 map entries:** 5–12 entries (`^[├└]── `).
8. **C4 FAQ questions:** 6–12 questions under `## ❓ Preguntas frecuentes`.
9. **Exact signature:** `La Bandita informa a partir de fuentes fechadas.`
10. **Variant completeness:** Each number should have Public, `-META.md`, and `-PRIVADA.md` (with `25-censo-project-nox-espanol.md` as the dedicated census document).
11. **Dual remote sync:** Commit and push every change and report to both `github/main` and `gitlab/main`.

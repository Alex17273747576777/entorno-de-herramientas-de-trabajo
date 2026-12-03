# Credenciales del equipo · qué es cada una y para qué sirve

*Sin valores. Los valores están en `~/.config/sesion/tokens.json` (modo 600) y se leen con
`habilidades/kit/tokens.py`. Nunca se escriben en un fichero versionado, ni en un heredoc, ni en un commit.*

## Las cuatro, verificadas contra su API el 2026-12-03

| NOMBRE DE VARIABLE | SERVICIO | ALCANCE MEDIDO | IDENTIDAD QUE RESPONDE |
|---|---|---|---|
| `github_fino` (`github_pat_…`) | GitHub | **repos propios**: issues, PRs, workflows, `dispatch`, commits | `Alex17273747576777` · id 191147158 |
| `github_clasico` (`ghp_…`) | GitHub | repos propios **y ajenos** — es el que sirve para un tercero | `Alex17273747576777` · id 191147158 |
| `gitlab` (`glpat-…`) | GitLab | espejo de repos | `Alex17273747576777` · id 33408968 |
| `codeberg` (sha de 40) | Codeberg | espejo de repos | `Alex1727374757677` · id 1386008 |

## Para qué existe cada una, según el dueño

- **`github_fino`** → repositorios propios.
- **`github_clasico`** → repositorios **ajenos** (el caso `ifritraen/kisara`).
- **`gitlab`** y **`codeberg`** → que el trabajo no viva en un solo sitio.

## Lo que se midió y no se volverá a suponer

| Suposición | Realidad medida |
|---|---|
| «Con `issues: write` puedo abrir issues en un repo de un tercero» | **No con un token *fine-grained*: `403 Resource not accessible by personal access token`**, aunque el permiso esté concedido. GitHub lo prohíbe por diseño en repos públicos ajenos. |
| «Con `pull requests: write` puedo abrir la PR en un tercero» | Igual: `403`. |
| Leer un repo ajeno | **Sí, `200`.** |

**Conclusión operativa:** para escribir en un repo de un tercero hace falta el token **clásico** o un
usuario colaborador en ese repo. Con el fino solo se puede leer y subir ramas al fork propio.

## Reglas de manejo, no negociables

1. Nunca se imprimen en el chat, ni en un `echo`, ni en un log.
2. Nunca se escriben en un heredoc (`cat > x <<EOF` rompe la credencial y además la deja en el historial).
   Se leen con `python3 -c "import tokens; ..."` o con `GIT_ASKPASS`.
3. La sesión de git usa `GIT_ASKPASS=~/.config/sesion/askpass.sh`, que consulta el almacén; el token no
   aparece en la URL ni en `.git/config`.
4. Al cerrar turno se revisa que ningún fichero versionado contenga un patrón `github_pat_`, `ghp_`,
   `glpat-` o un sha de 40.

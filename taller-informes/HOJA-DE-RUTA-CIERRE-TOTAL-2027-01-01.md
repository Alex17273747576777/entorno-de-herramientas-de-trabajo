# Hoja de Ruta de Cierre Total — 2027-01-01

> **Propósito:** mapa único y honesto de qué quedó **100 % cerrado y respaldado** hoy y qué queda abierto para liquidar el trabajo completo sin inventar cierres ni violar ninguna regla permanente.

---

## 1. Cerrado y verificado hoy (GitHub + GitLab alineados)

1. **Verificación de contexto y cadena de archivos (`123920.md` → `171918.md` → `182937.md`):** SHA-256 verificados, 10 hallazgos (`E1`–`E10`) documentados en [`verificacion-contexto-182937-2027-01-01.md`](./verificacion-contexto-182937-2027-01-01.md).
2. **Limpieza Nox en `la-bandita-archivo`:** **`0` ocurrencias** de `Cobertura de formatos` en los 88 archivos `.md`; **`16` archivos** conservan `^## Censo del Proyecto Nox` (solo piezas relacionadas).
3. **Publicaciones `01–29` completas y auditadas (shell/awk, sin Python):**
   - **88 archivos** (`29/29` públicas, META y PRIVADA + `25-censo-project-nox-espanol.md`).
   - Pub `14` restaurada íntegra (`0f83643cd`, 3 variantes) y Pub `16` completada (`-META` y `-PRIVADA`).
   - `C2` (`5–12`) y `C4` (`6–12`) corregidos en `27-hikari`, `28` y `29`.
   - **`0` `*-META.md` > 48,000 chars**, **`0` públicas/privadas > 84,000 chars**, **`0` firmas faltantes**.
   - **Hashtags representativos** añadidos a los 87 archivos (`01-META` subido a **14 tags** tras condensar su nota de recorte).
   - `docs/mega-censo-unificado.md` y `docs/SHA256SUMS` actualizados y verificados con `sha256sum -c`.
4. **Ecosistema de plugins, habilidades y catálogos:**
   - **18 plugins habilitados** (+7 nuevos: `github`, `boost`, `egm`, `science-overview`, `context7`, `algolia-docsearch`, `jarvis-antigem-local`), **175 `SKILL.md` en disco**, **+11 agentes**, **+2 MCP remotos** (`context7`, `docsearch`).
   - Catálogos completos archivados en `entorno-de-herramientas-de-trabajo/docs/`: **177** plugins Antigravity Marketplace, **315** curados Claude Code, **8,360** directorio Claude Code, **11** esquemas MCP cacheados, **Cascade MCP** y registros universales (`registry.modelcontextprotocol.io`, `mcp.so`, `smithery.ai`, `skills.sh`).

---

## 2. Abierto y ejecutable en siguientes bloques (`COMPLETABLE AHORA` en `pendientes-maestro-2026-12-29.md`)

> Total en el maestro del 2026-12-29: **34 `COMPLETABLE AHORA` · 22 `DECISIÓN DEL DUEÑO` · 16 `LIMITADO POR ENTORNO` · 26 `HECHO`**.  
> Regla operativa en este teléfono (3.7 GiB RAM, `agy` 48.8 % restante, `claude` `loggedIn: true`): ejecutar en **lotes de 1–2 tareas ligeras en paralelo**.

### Bloque A — Publicaciones y calidad editorial (prioridad alta)
- `M20` / `M29` / `M31`: roadmap editorial `30+` (y decidir si se retoma `01–120`).
- `M27`: mover 11 comentarios a su carpeta correspondiente en `publicaciones/`.
- `M28`: catalogar/restaurar las piezas históricas (`362–367`).
- `M18` / `M19`: cosecha real Wotaku / EverythingMoe / AniPirate y cerrar las 62 celdas `SD` de `MATRIZ-COBERTURA-12x9.csv`.
- **Brechas `BAJO_50K` declaradas sin relleno:** `27-hikari`, `28` y `29` (pública y PRIVADA). Solo subir de 50k si hay **datos primarios nuevos reales** del mismo tema.
- **3 `*-META.md` con 2–4 hashtags por tope de 48,000 chars:** `19-META` (47,985 c), `20-META` (47,981 c), `21-META` (47,999 c). Sus públicas y PRIVADAS tienen los 14 completos.

### Bloque B — Herramientas, seguridad y cierre de ciclo
- `M12`: cierre formal de `lote-h-informe-cierre-2026-12-29-BORRADOR.md`.
- `M36` / `M38` / `M39` / `M40`: benchmarks Rust vs Python, memoria/petición, documentación técnica y regresión periódica.
- `M56` / `M57` / `M58`: `ojo_indices` contra `edit/docs/misc.md`, CVEs/FP-FN en `secretos`/`vulnerabilidades`, `manifiesto` con paquete PNG y `anotar_emojis`.
- `M60`: respaldar los 5 JSON de `~/projects/migracion-issues/`.
- `M43` / `M46` / `M47` / `M51`: seguimiento técnico de repos externos (`ShinKu`, `AniZen`, `Miyomi`, `kisara`).

---

## 3. Requiere decisión expresa del dueño (no ejecutar sin su sí)

1. **Ramas extra en GitLab de `la-bandita-archivo`** (conservadas intactas):
   - `backup/pre-sync-2026-12-27` (`f7cf70957`, 2026-12-03, ahead=446)
   - `gh-pages` (`479cddb4d`, 2026-11-09, ahead=1)
   - `mantenimiento-integridad-2026-11-10` (`462f29220`, 2026-11-10, ahead=345)
   *(En GitHub solo están `main` y `guia-bandita-historial-2026-12-31`.)*
2. **`M11`:** confirmar la reconstrucción de la Orden v2.1 o aportar el original.
3. **`M32`:** aportar la lista auténtica de 18 lecciones (faltan 3 frente a 15).
4. **`M62` / `M64`:** decidir el destino de los scripts Python heredados (`lib/*.py`, `ojo.py` → `ojo.rs`).
5. **`M59`:** limpieza/respaldo de modelos y derivados de `whisper.cpp`.
6. **Clave OpenRouter:** decisión **cerrada** (NO revocar hasta terminar el trabajo en curso; no volver a listar como pendiente).
7. **Codeberg:** **abandonado** permanentemente (2026-12-31).

---

## 4. Limitaciones reales del entorno (no falsificables)

- **14 MCPs con error:** 12 requieren credenciales/región GCP (`data-agent-kit-plugin` ×9, `auditmanager` ×2, `developer-knowledge` ×1); 1 requiere `dart`/`flutter`; 1 requiere `agy-node` (`science_biomolecular_structure_viewer_mcp`).
- **Agentes:** `codex` **0 %** (reset ~22 días); `opencode` detenido y cuota gratuita agotada. Activos hoy: **`agy`** (48.8 % restante) y **`claude`** (`loggedIn: true`, `jarvis_mcp` conectado).
- **Hardware / externos:** 3.7 GiB RAM, sin dispositivo físico de pruebas (`Tecno Spark 20 Pro+`), sin instancia SonarQube ni Bitbucket/Azure/Jira/glab autenticado.

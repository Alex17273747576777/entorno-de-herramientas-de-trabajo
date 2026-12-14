# Inventario de herramientas · estantería de La Bandita (actualizado 2026-12-12)

Trato de bibliotecario: cada herramienta en su estante, con su ficha, su licencia y una línea
humana de para qué sirve. Lo que no se ha medido, no se cataloga como medido.

## Estante 1 · La casa de reglas (la-bandita-archivo · MIT + CC BY-SA)
- **84 programas en `tools/`** (81 con `__main__` + 3 módulos · 26.190 líneas): medir repos,
  compuertas, sellar, publicar, diagnosticar. El catálogo explicado está en `docs/CODIGO.md`.
- **21 compuertas** G0–G19, G24, G25 en `tools/vara.py` + G20–G23 en `vara_idiomas.py`.
- **Sello encadenado**: `atestar.py` (SHA-256 con huella anterior) · `sello_reglas.py` (qué se sella).
- **Puerta de entrada**: `Makefile` con 17 destinos idempotentes (`doctor`, `verificar`, `sellar`…).

## Estante 2 · La caja de herramientas (entorno-de-herramientas-de-trabajo · GPL-3.0)
- `bin/` (5): checkpoint, compuerta-canal-y-mision, medir-pieza, preparar-espacio-trabajo,
  pruebas-descubiertas.
- `kit/` (19): clonar, entorno (G34), reanudar, validar_workflows… cada una nacida de un fallo real.
- Armería: `portero.py` (13 comprobaciones), `ojo.py`, `MATRIZ-VERSIONES.json`, reglamento R1.

## Estante 3 · Los espejos (espacio-trabajo · restaurados)
- `espejo.py` (manifiesto de estado + historial JSONL, solo lectura), `plano.py` (¿nuestros clones
  van al día?), `vigia_issues.py` (busca el commit que cierra), `comentarios.py`, `plan.py`,
  `autentico.py`, workflow `espejo-diario.yml`.
- Corrección nuestra de portabilidad: `ESPEJO_TOKENS` y `TMPDIR` (en vez de `/home/user` y `/tmp`).

## Estante 4 · Normas y habilidades (normas-de-diseno · MIT)
- 9 habilidades (`diseno-ui`, `android-compose`, `android-shell-shizuku`, `empaquetar-y-publicar-apk`,
  `pruebas-sin-dispositivo`, `datos-reales-sin-relleno`, `honestidad-tecnica`,
  `estudio-y-documentacion`, `limpieza-y-cierre`).
- `kit-base`: Tema.kt, Iconos.kt, Movimiento.kt (⚠ paquete inconsistente: `package ui`),
  diseno.md, prueba-diseno.kt.
- 9 procedimientos en `procedimientos/` + 4 suites de pruebas (39 pruebas en verde aquí).

## Estante 5 · Las apps auditadas (solo lectura, cada una con su licencia)
- **antigem** (GPL-3.0, 1.428 archivos): la app del teléfono.
- **AniZen** (Apache-2.0, 2.276): cliente anime; reglas en su AGENTS.md.
- **ShinKu** (Apache-2.0, 2.245): lector manga; zona congelada de extensiones.
- **Kototoro** (Apache-2.0, 7.146): lector multiplataforma; comunidad Nostr.
- **kisara** (Apache-2.0, 4.098): lector manga; APK inestable con causa documentada (R8).
- **orion-catalogo-audit** (GPL), **Orion-Data** (GPL), **anime/manga-extensoes** (AGPL-3.0),
  **edit** (fork FMHY), **ruta-programacion-sistemas** (⚠ sin licencia → solo consulta).

## Estante 6 · Taller propio integrado (verificado en vivo el 2026-12-13)

**En `~/projects/audit/herramientas/` (9 ficheros)** y **subidos al repositorio `entorno-de-herramientas-de-trabajo`** en `taller-herramientas/` (commit `5321018b`, leído de vuelta: 9 ficheros OK):
- `sincronizar.sh` (espejo GitHub→clon, reanudable) · `ojo_indices.py` (rastreo acotado de índices) · `clasificar_arbol.py` (árbol de 3 ramas) · `verificar_enlaces.py` (enlaces de la guía maestra) · `empujar_por_api.py` (push por API con lectura de vuelta).
- De otra sesión del taller: `doctor.py` (diagnóstico), `inventario_entorno.py` (inventario generado, nunca recordado), `empujar_carpeta.py` (subida por API) y `INVENTARIO-ENTORNO.md`.

**Medido**: `doctor.py` → LISTO · 0 errores · 0 avisos · `inventario_entorno.py` → 25 de 25 comandos presentes.

**`d8` integrado**: existe en `~/android-sdk/cmdline-tools/latest/bin/d8`, pero su shebang `/usr/bin/env` no existe en este prefijo. Ahora es función de shell en `.bashrc` → `D8 9.6.0-alpha15` funciona.

## Anotaciones del bibliotecario (huecos y avisos)
1. `ruta-programacion-sistemas` no declara licencia: no se copia nada hasta que lo haga.
2. El kit de diseño lleva un paquete distinto en `Movimiento.kt`: no se copia como está.
3. Las cifras de herramientas se cuentan desde `tools/contar_herramientas.py`, nunca de memoria.
4. Nada de esta estantería se ha compilado aquí (sin SDK Java aún): los estados de build son
   SIN_VERIFICAR salvo que un CI lo diga.

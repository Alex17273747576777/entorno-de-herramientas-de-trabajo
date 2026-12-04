# Habilidades nuevas · 2026-12-04 (ronda 3)

Tres piezas, cada una nacida de un fallo real de este mismo día. Se guardan juntas porque se usan juntas:
primero se reanuda, luego se comprueba el terreno, y antes de mergear se valida lo que GitHub va a parsear.

---

## 1 · `reanudar.py` — G26, reanudación exacta

**Problema que resolvió:** un turno se quedó sin margen de llamadas con una compilación de 28 minutos y un run
de CI en marcha. El turno siguiente podía haber empezado de cero.

**Qué hace:** un comando que mide y no supone — reloj, RAM/disco, SDK (con el enlace `android-37`), caché de
Gradle, tokens, clones vivos con su commit, **procesos vivos** (para aprovecharlos, no relanzarlos) y el
último bloque subido a la nube. Lee y escribe `PUNTO-DE-CONTROL.json` con `donde` y `pendientes`.

**Prueba de que sirve:** al abrir la ronda 3 detectó el `kotlin-compiler` de AniZen vivo con 1,4 GB sobre una
máquina de 1.982 MB. No se relanzó; terminó solo y dio **29 tests, 0 fallos**. Relanzarlo habría hecho fallar
las dos compilaciones.

```
python3 /home/user/habilidades/kit/reanudar.py
python3 /home/user/habilidades/kit/reanudar.py --escribir --donde "…" --pendiente "…"
```

---

## 2 · `validar_workflows.py` — G27, el YAML de CI se valida antes de mergear

**Problema que resolvió:** puse `continue-on-error` en un job con `uses:`; PyYAML lo acepta y **GitHub rechaza
el fichero entero** (422, «missing runs-on»). Ese merge dejó el nightly roto 20 minutos.

**Qué caza, además de lo obvio:**

| Regla | Severidad |
|---|---|
| `uses:` + `runs-on` en el mismo job | ALTA |
| `uses:` + `continue-on-error` | ALTA |
| job sin `runs-on` ni `uses` | ALTA |
| `test -n "$SECRETO"` (el patrón de #9 y #11) | MEDIA |
| `continue-on-error` en un workflow reutilizable que **otros llaman** | MEDIA (cambia el llamador) |

**Probado contra el commit que rompió el nightly** (`c00f4b3`): lo caza con nombre y línea. Contra el commit
arreglado (`d6440bf`): «ningún hallazgo». Contra kisara, ShinKu y AniZen: limpios.

```
python3 /home/user/habilidades/kit/validar_workflows.py <ruta_repo> [--json]   # exit 1 si ALTA
```

---

## 3 · G28 — una cifra no viaja sin su repo, su comando y su ruta absoluta

**Problema que resolvió:** publiqué «142 `@Test` en `:app`» en el issue de AniZen. Era el número de **ShinKu**;
AniZen tiene 29. Dos repos, la misma métrica, el mismo día → la cifra se cruzó.

**La ley:** toda cifra publicada lleva (1) el repositorio escrito, (2) el comando copiable con ruta absoluta,
(3) la unidad y el método («29 contados en fuentes» ≠ «29 ejecutados en el XML»). Y la corrección se
**publica** como comentario nuevo, no se borra el viejo: el rastro es la prueba de que el método funciona.

---

## Cómo se usan las tres en un turno nuevo

```
1. python3 habilidades/kit/reanudar.py            → ¿dónde estoy y qué sigue vivo?
2. (trabajo: medir con el comando y la ruta absoluta a la vista)
3. python3 habilidades/kit/validar_workflows.py . → antes de tocar un workflow
4. python3 habilidades/kit/reanudar.py --escribir --donde "…" --pendiente "…"
```

# Checklist de Validación de Publicaciones — Estándar Rigurosa

> **Versión:** 1.0 · **Fecha:** 2027-01-02 · **Repositorio:** `entorno-de-herramientas-de-trabajo`  
> **Propósito:** evitar falsos positivos. Ninguna publicación se marca como VERDE sin pasar cada uno de estos controles, verificados uno por uno con herramientas nativas del repositorio (sin archivos temporales, sin delegación ciega a subagentes).

---

## A. Tamaño y límites (criterios duros, medidos con `wc -m`)

| # | Control | Criterio de aceptación | Cómo medir | Resultado |
|---|---------|----------------------|------------|-----------|
| A1 | Tamaño META | **Exactamente 48.000 caracteres** (mínimo y máximo obligatorio) | `wc -m < archivo-META.md` | ☐ |
| A2 | Tamaño pública | Sin límite máximo de caracteres | `wc -m < archivo.md` | ☐ |
| A3 | Tamaño privada | Sin límite máximo de caracteres | `wc -m < archivo-PRIVADA.md` | ☐ |
| A4 | No usar archivos temporales | Todo el resultado se escribe en el repo, nunca en $TMPDIR para entrega final | Revisión de rutas de salida | ☐ |

> Si alguna pieza está por debajo de 50.000 en pública/privada, se marca como **brecha declarada** (no se rellena). Si está por encima de 84.000, se rechaza hasta recortar.

---

## B. Contenido real (no solo tamaño)

| # | Control | Criterio de aceptación | Cómo medir | Resultado |
|---|---------|----------------------|------------|-----------|
| B1 | Prosa real | Al menos 25.000 caracteres de prosa útil (sin encabezados `#`, sin relleno repetido) | `bin/medir-pieza` o equivalente shell/awk | ☐ |
| B2 | Relleno tolerado | El relleno (párrafos repetidos literalmente) no supera el 8 % | `lib/auditoria.py` | ☐ |
| B3 | No información basura | No hay datos duplicados, referencias inexistentes ni mezclas de temáticas ajenas | Lectura dirigida del archivo | ☐ |
| B4 | Estructura de encabezados | Encabezados numerados y coherentes (`#`, `##`, `###`) sin saltos de numeración | `grep -n "^#"` | ☐ |
| B5 | Firma exacta | Contiene `La Bandita informa a partir de fuentes fechadas.` | `grep -c "La Bandita informa"` | ☐ |

---

## C. Formato y presentación

| # | Control | Criterio de aceptación | Cómo medir | Resultado |
|---|---------|----------------------|------------|-----------|
| C1 | Markdown válido | El archivo se abre y renderiza sin errores de sintaxis obvios | `pandoc` o lectura visual | ☐ |
| C2 | Hashtags representativos | Al menos un hashtag propio del tema (`#LaBandita ...`) | `grep -o "#[A-Za-z]*"` | ☐ |
| C3 | Enlaces verificables | Cada URL `https://` apunta a un dominio conocido y accesible | `grep -oE "https://[^ )]+"` + verificación | ☐ |
| C4 | Sin bloques Nox ajenos | No contiene la frase "Cobertura de formatos de lectura y video" salvo en piezas relacionadas con Nox | `grep -c "Cobertura de formatos"` | ☐ |
| C5 | Sin CSS/tipografía inventada | No se mencionan estilos CSS, Roboto 14 pt, márgenes de página (esto es Markdown, no web publicada) | `grep -ciE "css|roboto|margen|tipografía"` = 0 | ☐ |

---

## D. Trazabilidad y versión

| # | Control | Criterio de aceptación | Cómo medir | Resultado |
|---|---------|----------------------|------------|-----------|
| D1 | Commit en el repo | El archivo está versionado en `entorno-de-herramientas-de-trabajo` o `la-bandita-archivo` | `git log --oneline -- archivo` | ☐ |
| D2 | Push a remotos | El commit está en `origin/main` y `gitlab/main` | `git log origin/main..main` (vacío) | ☐ |
| D3 | Sin archivos sueltos | Nada queda en $TMPDIR, /tmp o carpetas de descarga sin versionar | Revisión de rutas de trabajo | ☐ |
| D4 | Registro centralizado | Cada validación se anota en `taller-informes/AUDITORIA-RIGUROSA-*.md` | Existencia de entrada en el registro | ☐ |

---

## E. Decisión final

| Estado | Condición |
|:-------|:----------|
| **VERIFICADO** | Todos los controles A–D pasan |
| **RECHAZADO** | Algún control duro (A1–A3, B1–B5, C1–C5) falla |
| **RECHAZADO** | Algún control duro (A1–A3, B1–B5, C1–C5) falla |
| **BRECHA DECLARADA** | Solo aplica si el dueño autoriza explícitamente no cumplir algún control; se documenta con justificación escrita |

---

## Reglas de oro

1. **No confiar en el tamaño solo:** un archivo de 80.000 caracteres puede ser 90 % relleno. Se mide prosa útil.
2. **Nada en temporales:** los resultados finales viven en el repositorio y se suben a GitHub+GitLab.
3. **Verificar por uno mismo:** ninguna afirmación de un subagente se acepta sin re-comprobación directa.
4. **Registro centralizado:** cada paso queda anotado con fecha, archivo revisado, criterio aplicado y resultado.

---

**Este checklist es obligatorio para cualquier publicación nueva o re-validada. No se aceptan excepciones sin justificación escrita del dueño.**
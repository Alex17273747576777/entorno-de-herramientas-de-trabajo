# Índice de la armería

*Un documento, todos los ficheros, con tamaño y estado. Si algo no está aquí, no está en la base.*

---

## Las tres piezas

| pieza | fichero | bytes | estado |
| :--- | :--- | ---: | :--- |
| — | `LEEME.md` | 2.968 | ✅ en las 3 forjas |
| **Herramientas** | `herramientas/portero.py` | 6.203 | ✅ con autoprueba (control negativo) |
| **Herramientas** | `herramientas/MATRIZ-VERSIONES.json` | 1.775 | ✅ 3 proyectos, kisara pendiente de medir |
| **Herramientas** | `herramientas/activar.sh` | 372 | ✅ delega en `entorno/activar.sh` |
| **Reglamentos** | `reglamentos/R1-REGLAMENTO.md` | 4.698 | ✅ 8 bloques, con la historia de cada regla |
| **Procedimientos** | `procedimientos/P1-ENTORNO.md` | 2.436 | ✅ |
| **Procedimientos** | `procedimientos/P2-VERIFICACION-TRIPLE.md` | 3.042 | ✅ |
| **Procedimientos** | `procedimientos/P3-ISSUES.md` | 2.395 | ✅ |
| **Procedimientos** | `procedimientos/P4-REGISTRO.md` | 2.679 | ✅ |
| **Bitácora** | `bitacora/ESTABLECIMIENTO-2026-12-06.md` | 5.735 | ✅ los 4 fallos propios |

## El entorno (lo que la armería necesita para funcionar)

| fichero | qué hace |
| :--- | :--- |
| `/home/user/entorno/reparar.sh` | JDK 17 + kotlinc + clones. Idempotente. |
| `/home/user/entorno/activar.sh` | `JAVA_HOME` y `PATH`. **Imprescindible** o kotlinc usa el JDK 11. |
| `/home/user/entorno/verificar-entorno.sh` | 6 bloques con control negativo. |
| `/home/user/habilidades/kit/` | 19 herramientas, 9 con autoprueba. README reescrito. |

## Estado verificado (2026-12-06, 21:0x UTC)

```
python3 /home/user/armeria/herramientas/portero.py
  VEREDICTO: armería en pie · 12 comprobaciones · 0 avisos
```

**Sin avisos.** Las 19 herramientas del kit tienen autoprueba con control negativo y pasan desde un
directorio neutro; el portero falla (`exit 1`) si una se rompe, comprobado por sabotaje.

**Codeberg, resuelto**: pasó de 503 a 200 durante este turno. Los 9 documentos que estaban pendientes
están ahora en las tres forjas con tamaño coincidente, leído de vuelta. Se mantiene la lección en el
reglamento: la lectura y la escritura se prueban por separado, porque una funcionaba y la otra no.

## Lo que la armería encontró en sí misma, en un solo día

| # | fallo | cómo se detectó |
| :-- | :--- | :--- |
| 1 | `entorno.py` acusaba «JDK 21»; AniZen exige **17** | lectura del árbol + documentación de AGP |
| 2 | `verificar.py --autoprueba` pasaba o fallaba **según el directorio** | el portero, primer día |
| 3 | README del kit **vacío** (0 B) | auditoría del kit |
| 4 | `entorno/` y `entorno.py` **se solapaban** sin declararlo | auditoría del kit |

Los cuatro, corregidos y con la corrección verificada. El segundo es el más serio: un fallo intermitente
que dependía del contexto pasaba desapercibido precisamente porque siempre se llamaba desde el mismo sitio.

## Actualizado el 2026-12-07

| fichero | bytes | estado |
| :--- | ---: | :--- |
| `herramientas/ojo.py` | 10.905 | **nuevo** · ojo multi paralelo, `--sellar` / `--ver`, 8 comprobaciones |
| `herramientas/portero.py` | 8.279 | vigila ya **también** las herramientas de la armería, no sólo las 19 del kit |
| `procedimientos/P2-VERIFICACION-TRIPLE.md` | 4.929 | + «una línea no es una ruta» |
| `bitacora/ESTABLECIMIENTO-2026-12-06.md` | 13.992 | + turno 2026-12-07 |

**Portero: `13 comprobaciones · 0 avisos`.** Subió de 12 a 13 porque ahora comprueba las herramientas propias:
hasta ayer una herramienta nueva podía entrar sin que nadie la probara.

En `espacio-unico/proyectos/equipo/`: `OJO-MULTIPARALELO-2026-12-07.md` y
`RETRACTACION-KOTOTORO-849-2026-12-07.md`.

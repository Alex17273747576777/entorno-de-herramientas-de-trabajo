# Ojo índices FMHY (M56) — 2026-12-31

- **Fecha de ejecución:** 2026-12-31
- **Wiki real medido (ruta exacta):** `/data/user/0/ai.antialp/files/home/projects/fmhy-edit/docs/misc.md` (`~/projects/fmhy-edit/docs/misc.md`)
- **Fichero:** 171,701 bytes · 1,986 líneas · SHA-256 `97076125130d22d69c809b35978ddd01915b95e63b2737017b1d75e1cce820d6` (medido hoy, solo lectura)
- **Herramienta:** `taller-herramientas/ojo_indices.py` (114 líneas), ejecutada sin modificarla desde una raíz espejo en `$TMPDIR/ojo-m56p0/`: copia literal del script en `taller-herramientas/` y enlace simbólico `edit/docs/misc.md` → el wiki real. Motivo: el script fija `WIKI = <raíz>/edit/docs/misc.md`, `ESTADO = <raíz>/_informes/ojo-indices.jsonl` e `INFORME = <raíz>/_informes/indices-<fecha>.json`; en este repo `edit/` y `_informes/` no existen, así que lanzarlo tal cual en el repo daría 0 semillas. Con la raíz espejo, el script sin tocar mide el wiki real y escribe su JSONL/JSON en `$TMPDIR/ojo-m56p0/_informes/` (verificado `diff` vacío contra el original).
- **Sin ruta por argumento:** revisado el fuente — no hay `argv`/`argparse` ni `--help`/`--wiki` (pasarle `--help` ejecutaría el rastreo igual); sus únicos ajustes son las variables de entorno `OJO_PROFUNDIDAD` y `OJO_TOPE`. (El pariente Rust `taller-rust/taller-cargo/src/bin/ojo_indices.rs` sí acepta `--wiki/--estado/--informe`, pero esta corrida es la del `.py` pedido.) Hallazgo: su ruta por defecto apunta a `edit/docs/misc.md`, inexistente en este repo; por eso el método espejo. No se parcheó el script.
- **Bound explícito de esta corrida válida:** `OJO_PROFUNDIDAD=0 OJO_TOPE=1500` (tope no alcanzado: se midieron solo las semillas, profundidad 0), `HEAD` y `GET` de reserva, pausa 0,25 s por URL, timeout 12 s por petición. Tiempo de pared: 125 s (de `inicio.txt`/`fin.txt` de la corrida); primera→última URL medida según `hora` del JSONL: 122.8 s. Estado JSONL arrancado de cero (sin reusar el `ojo-indices.jsonl` viejo de 2026-12-13, que venía del wiki sintético/anterior).
- **Por qué acotada:** una primera pasada con los valores por defecto (profundidad 2) se detuvo manualmente a las 579 URLs (689,4 s entre la primera y la última medida; 127 de prof. 0, 8 de prof. 1 y 444 de prof. 2) sin llegar a escribir su JSON resumen: las 8 URLs de prof. 1 eran todas de `statscrop.com` y la expansión se convirtió en paginación de ese sitio (`.../top-sites/<miles>`), ajena a las entradas del índice. Esa pasada parcial solo se usa como evidencia del bound; las cifras de abajo salen de la corrida acotada y terminada (exit 0).
- **Sección medida:** «► Indexes» de `misc.md`. **Entradas contadas en esa sección: 127 enlaces únicos** (la lógica de `semillas()` del script: URLs entre paréntesis del bloque; también 91 líneas no vacías, 84 con enlace). Enlaces markdown en todo `misc.md`: 2,446 ocurrencias.

## Resultado de la ejecución: 127 URLs medidas en total

El rastreo terminó agotando la cola antes del tope. El script escribió `_informes/indices-2026-12-31.json` con este resumen por fuente (su propio cálculo):

| Fuente | Total | Vivos (200) | Muertos (otros códigos) |
|---|---:|---:|---:|
| codeberg | 2 | 2 | 0 |
| fmhy | 1 | 1 | 0 |
| github | 14 | 14 | 0 |
| otro | 110 | 108 | 2 |
| **Total (JSON del script)** | **127** | **125** | **2** |

- Por profundidad: prof 0: 127.
- Por código de estado (todo el rastreo): 200: 125, 401: 1, 429: 1.
- Nota del script: su JSON cuenta como «muertos» solo los códigos HTTP ≠ 200; los `error` (sin respuesta/timeout) no son ni vivos ni muertos en su resumen. Abajo se desglosan aparte. Totales recalculados aquí desde el JSONL: vivos 200 = 125, otros códigos HTTP = 2, error = 0.

## Las entradas de «► Indexes» (profundidad 0): las del wiki real

De las 127 semillas medidas en profundidad 0: **125 vivas (HTTP 200)**, 2 con código HTTP ≠ 200 y 0 en `error`. Por fuente (semillas):

| Fuente | Total | Vivos (200) | Muertos (HTTP ≠ 200) | Error |
|---|---:|---:|---:|---:|
| codeberg | 2 | 2 | 0 | 0 |
| fmhy | 1 | 1 | 0 | 0 |
| github | 14 | 14 | 0 | 0 |
| otro | 110 | 108 | 2 | 0 |

### Semillas que no responden 200 (enlaces rotos o bloqueados hoy)

- `[401]` https://cs.rin.ru/forum/viewtopic.php?f=10&t=95461 (fuente: otro)
- `[429]` https://xranks.com/ (fuente: otro)

Comparación con la corrida anterior guardada en este repo (`taller-informes/indices-2026-12-13.json` + `ojo-indices.jsonl`, 124 registros, todos prof. 0): entonces github 14/14 vivos, otro 102 vivos/3 muertos/3 error (sobre 108), fmhy 1, codeberg 1. Frente a aquella corrida, el conjunto de hoy comparte 121 semillas; añade 6 (`awesome.ecosyste.ms`, `codeberg.org/Cordoba/surge`, `cordoba.codeberg.page/surge/public-hosting.html`, `jnv.github.io/lists/`, `omeg4-dev.github.io/fmhy-android/`, `www.electronjs.org/`) y ya no contiene 3 (`ossinsight.io`, `store.app`, `www.electronjs.org/apps`); entre las comunes, 2 pasan de `error` a 200 (`discord.gg/Snackbox` y `www.statscrop.com/websites/top-sites/`). El conteo de hoy sobre el wiki real es el de arriba: 127 semillas.

## Cómo se reproduce

```bash
# raíz espejo en $TMPDIR (el script fija rutas relativas a su propia ubicación; no acepta --wiki/--help):
mkdir -p "$TMPDIR/ojo-m56p0/taller-herramientas" "$TMPDIR/ojo-m56p0/edit/docs" "$TMPDIR/ojo-m56p0/_informes"
cp taller-herramientas/ojo_indices.py "$TMPDIR/ojo-m56p0/taller-herramientas/"
ln -s ~/projects/fmhy-edit/docs/misc.md "$TMPDIR/ojo-m56p0/edit/docs/misc.md"
OJO_PROFUNDIDAD=0 OJO_TOPE=1500 python3 "$TMPDIR/ojo-m56p0/taller-herramientas/ojo_indices.py"  # bound de esta corrida
```

El JSONL de estado y el JSON resumen quedan en `$TMPDIR/ojo-m56p0/_informes/`; este informe markdown es la conversión versionada (el script original no genera markdown). El repo no se modificó para ejecutar esto: ni el script ni el wiki real fueron escritos.

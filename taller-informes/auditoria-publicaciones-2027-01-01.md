# Auditoría completa de publicaciones (`la-bandita-archivo`) — Actualizada (2027-01-01, 88 archivos)

> **Método:** verificación pura en shell/awk (`wc -m`, `wc -c`, `grep`, `awk`), sin Python (Norma Permanente 1, 2026-12-31).  
> **Detalle completo fila por fila:** [`auditoria-publicaciones-completa-2027-01-01.tsv`](./auditoria-publicaciones-completa-2027-01-01.tsv) (88 archivos `.md`).

## 1. Resumen de cumplimiento final

| Criterio | Resultado | Estado |
|---|---|---|
| Total de archivos `.md` en `publicaciones/` | **88** (29 públicas, 29 META, 29 PRIVADA, 1 censo maestro `25-censo`) | ✅ COMPLETO |
| Completitud de variantes (`01`–`29`) | **29/29 completas** (`incomplete_numbers=0`) tras restaurar `14` (`0f83643cd`) y crear `16-META`/`16-PRIVADA` | ✅ CUMPLE |
| Ocurrencias de `Cobertura de formatos` (Nox) | **0** en los 88 archivos | ✅ CUMPLE |
| Mapa de guía `C2` (5–12 entradas) | **87/87 cumplen** (`files_bad_map_C2=0`) tras ajustar `27-hikari` (16→12) y `28` (14→12) | ✅ CUMPLE |
| FAQ `C4` en `27`/`28`/`29` | **6 preguntas** en las tres variantes de `27`, `28` y `29` | ✅ CUMPLE |
| Firma exacta (`La Bandita informa a partir de fuentes fechadas.`) | **87/87 publicaciones cumplen** (`files_missing_firma=0`) | ✅ CUMPLE |
| Hashtags representativos por contexto (`#LaBandita ...`) | **87/87 publicaciones tienen hashtags propios del tema** (`files_missing_hashtags=0`; 12–15 en públicas/privadas y en META según margen ≤ 48k) | ✅ CUMPLE |
| `*-META.md` ≤ 48,000 caracteres (`wc -m`) | **29/29 cumplen** (`0 > 48,000`) | ✅ CUMPLE |
| Pública / Privada ≤ 84,000 caracteres (`wc -m`) | **0 > 84,000** (`24-PRIVADA` ajustada de 84,092 a 83959 chars) | ✅ CUMPLE |
| Archivos con `^## Censo del Proyecto Nox` | **16** (solo piezas relacionadas) | ✅ CUMPLE |

## 2. Brechas declaradas honestamente (sin relleno ni mezcla de listas)

### 2.1. Seis archivos `BAJO_50K` (banda larga 50,000–84,000)
Ninguno se rellenó con contenido ajeno (prohibido por regla del dueño):

| Archivo | Caracteres (`wc -m`) | Mapa (`C2`) | FAQ (`C4`) | Situación |
|---|---:|---:|---:|---|
| `27-hikari-video-streaming-cliente-android.md` | 31,855 | 12 | 6 | Pieza reciente (un solo proyecto); C2/C4 corregidos |
| `27-hikari-video-streaming-cliente-android-PRIVADA.md` | 33,738 | 12 | 6 | Ídem |
| `28-navegadores-android-abiertos-gecko-chromium.md` | 34,945 | 12 | 6 | Pieza reciente; C2 corregido |
| `28-navegadores-android-abiertos-gecko-chromium-PRIVADA.md` | 37,797 | 12 | 6 | Ídem |
| `29-cuando-uno-cae-seguimos-video-reflexivo.md` | 23,881 | 12 | 6 | Artefacto único de 52,46 s; brecha declarada |
| `29-cuando-uno-cae-seguimos-video-reflexivo-PRIVADA.md` | 26,014 | 12 | 6 | Ídem |

### 2.2. Nota sobre 4 archivos `*-META.md` con ≤ 5 hashtags
`01-META` (47,990 c, 5 tags), `19-META` (47,985 c, 2 tags), `20-META` (47,981 c, 2 tags) y `21-META` (47,999 c, 4 tags) se encuentran a 1–19 caracteres del tope estricto de 48,000; sus versiones pública y PRIVADA contienen los 14 hashtags completos sin recortar texto.

### 2.3. Nota sobre la publicación 14 (`14-la-brujula-tranquila`)
Restaurada íntegra en sus tres variantes desde el commit original `0f83643cd` (VERDE: pública 50,648→con hashtags, META 47,341→con hashtags ≤48k, PRIVADA 50,723→con hashtags), conservando intactas las atribuciones marcadas como dudosas/atribuidas (Napoleón, San Agustín, Rousseau, Kelvin/Drucker, Diógenes, «Askela» como hueco declarado).


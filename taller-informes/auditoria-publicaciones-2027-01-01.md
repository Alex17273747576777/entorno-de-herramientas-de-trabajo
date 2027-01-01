# Auditoría completa de publicaciones (`la-bandita-archivo`) — 2027-01-01

> **Método:** verificación pura en shell/awk (`wc -m`, `wc -c`, `grep`, `awk`), sin Python (Norma Permanente 1, 2026-12-31).  
> **Detalle completo fila por fila:** [`auditoria-publicaciones-completa-2027-01-01.tsv`](./auditoria-publicaciones-completa-2027-01-01.tsv) (83 archivos `.md`).

## 1. Resumen de cumplimiento tras correcciones

| Criterio | Resultado | Estado |
|---|---|---|
| Total de archivos `.md` en `publicaciones/` | **83** (29 públicas, 27 META, 27 PRIVADA, 1 censo maestro; nota: `16` solo tiene pública) | Verificado |
| Ocurrencias de `Cobertura de formatos` (Nox) | **0** en los 83 archivos | ✅ CUMPLE |
| Firma exacta (`La Bandita informa a partir de fuentes fechadas.`) | **0 faltantes** (82/82 publicaciones; `25-censo` es documento de datos) | ✅ CUMPLE |
| `*-META.md` ≤ 48,000 caracteres (`wc -m`) | **27/27 cumplen** (0 > 48,000 chars) | ✅ CUMPLE |
| Pública / Privada ≤ 84,000 caracteres (`wc -m`) | **0 > 84,000 chars** tras sustituir el bloque redundante de Censo en `22-PRIVADA` (83,769 c) y `24-PRIVADA` (83,878 c) | ✅ CUMPLE |
| Archivos con `^## Censo del Proyecto Nox` | **16** (solo piezas relacionadas: `13` pub+PRIVADA = 2, `22`/`24` pública = 2, `17`/`23`/`25` ×3 = 9, `27-hikari` ×3 = 3; `13/22/24-META` y `22/24-PRIVADA` enlazan a `25-censo`) | ✅ CUMPLE |

## 2. Brechas reales declaradas (sin relleno ni mezcla de listas)

### 2.1. Seis archivos `BAJO_50K` (banda larga 50,000–84,000)
Ninguno se rellenó con contenido ajeno (prohibido por regla del dueño):

| Archivo | Caracteres (`wc -m`) | Mapa (`C2`) | FAQ (`C4`) | Situación |
|---|---:|---:|---:|---|
| `27-hikari-video-streaming-cliente-android.md` | 31,281 | 16 | 4 | Pieza reciente (un solo proyecto); revisar C2/C4 si se quiere ajustar al molde |
| `27-hikari-video-streaming-cliente-android-PRIVADA.md` | 33,164 | 16 | 4 | Ídem |
| `28-navegadores-android-abiertos-gecko-chromium.md` | 34,774 | 14 | 6 | Pieza reciente; revisar C2 (14 vs 5–12) |
| `28-navegadores-android-abiertos-gecko-chromium-PRIVADA.md` | 37,626 | 14 | 6 | Ídem |
| `29-cuando-uno-cae-seguimos-video-reflexivo.md` | 23,632 | 12 | 6 | Artefacto único de 52,46 s; brecha declarada en Apéndice privado |
| `29-cuando-uno-cae-seguimos-video-reflexivo-PRIVADA.md` | 25,765 | 12 | 6 | Ídem |

### 2.2. Variante incompleta
- **Publicación 16 (`16-verificacion-de-desarrolladores.md`):** solo existe la versión pública (52,814 B); faltan `-META.md` y `-PRIVADA.md`. No se fabricaron automáticamente para no inventar variantes sin revisión.

### 2.3. Nota técnica del parser FAQ (`awk`)
El conteo automático `^\*\*¿` devolvió `0` en piezas antiguas (`01`–`24`) porque usan un formato distinto de preguntas frecuentes; las piezas `27`–`29` sí usan `**¿...?**` y quedaron contadas exactamente (`4`, `6`, `6`).

## 3. Próximos pasos recomendados
1. Ajustar `C2`/`C4` en `27-hikari` (mapa 16→12, FAQ 4→6) y `C2` en `28` (mapa 14→12) si el dueño lo autoriza.
2. Decidir si se generan `-META.md` y `-PRIVADA.md` para la publicación `16` o si queda como excepción documentada.
3. Mantener el conteo de `27`–`29` sin relleno artificial (bandas declaradas).

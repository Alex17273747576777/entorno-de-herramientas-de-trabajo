# Kisara · respaldos externos

## APK compilados

| Fichero | Tamaño | sha256 | Dónde |
|---|---|---|---|
| `app-arm64-v8a-debug.apk` | 213 MB | `fdc7fffa54cc3e20e42f5db9d41fcca136cd56225b956042deee26a8bf832983` | **solo local** — no se subió: excede el límite de 100 MB de Drive y no tiene sentido duplicarlo, se regenera con la receta |

**Nota honesta:** los APK **no están respaldados**. Pesan 187–579 MB cada uno y el límite de subida es
100 MB. La decisión consciente es: **se regeneran con `entorno/reconstruir-y-compilar.md` en 30 minutos**
en vez de ocupar cuota. Lo que sí se respalda es todo lo que no se puede regenerar: parches, informes,
capturas y actas.

## Respaldos de la sesión (Dropbox `/la-bandita/2026-12-03/`)

| Versión | Tamaño | Contenido |
|---|---|---|
| v10 | 12,47 MB | entorno + Android 17 (API 37.2) instalado |
| v11 | 12,46 MB | espacio único + ramas del PR y del runner + inventario |
| v12 | 1,09 MB | cierre Kototoro, capturas reales, renderizado ShinKu/AniZen, 12 habilidades |
| v13 | 4,30 MB | kit con `montar_entorno.sh`, 15 habilidades, capturas de 3 runs |
| `capturas-kisara-3-runs.tar.gz` | 4,25 MB | las 3 tandas de capturas del emulador |

Todos verificados con `sha256sum -c` antes de subir. Google Drive: `1fPdzwpv…`, `1RxIgdR_…`, `12r-qBYs…`.

# RECUPERACIÓN · qué se perdió y cómo se reconstruyó

*Auditoría hecha contra los hechos, no contra el recuerdo. Fecha: 2026-12-03.*

## 1 · Qué se perdió exactamente

El runtime informó:

```
This session created 5675.3 MB across 78,529 files, past the 128.0 MB / 10,000-file limit.
78,295 files were not saved.
```

**Causa raíz:** cinco clones Android dentro de `/home/user`, que es una caja de 128 MB.

| Clon | Tamaño |
|---|---|
| kisara | 568 MB (3,5 GB con build) |
| kototoro | 359 MB |
| manga-fonte-extensoes | 331 MB |
| project-nox-app | 136 MB |
| ShinKu | 113 MB |
| AniZen | 36 MB |

## 2 · Qué **no** se perdió — comprobado, no supuesto

| Activo | Cómo se comprobó | Estado |
|---|---|---|
| Dropbox `/la-bandita/2026-12-03/` | `list_folder` recursivo | **intacto**: v3–v13 + `capturas-kisara-3-runs.tar.gz` |
| Ramas del fork de Kisara | `GET /repos/Alex.../kisara/branches` | `main`, `fix/flexible-adapter-dependency`, `ci/emulator-captures` |
| Kototoro upstream | `GET /repos/Kototoro-app/Kototoro/issues?creator=...` | **2 PR fusionados, 35 issues cerrados, 0 abiertos** |
| ShinKu y AniZen | `compare` contra upstream | `identical`, 0 detrás |
| Los 8 informes de la sesión | presentes en `espacio-unico/informes/` | intactos |
| Las 3 tandas de capturas | presentes en `espacio-unico/capturas{,-v2,-v3}/` | intactas (4,7 MB) |
| El kit | `habilidades/kit/` | `montar_entorno.sh`, `cerrar-turno.sh`, `tokens.py`, `guard.py` |

## 3 · Qué se perdió de verdad (y se acepta)

| Perdido | ¿Recuperable? | Decisión |
|---|---|---|
| Los 5 APK de Kisara (187–579 MB) | sí, compilando | **no se respaldan**: se regeneran en 30 min. Escrito en `proyectos/kisara/RESPALDOS.md` |
| Los clones y sus `build/` | sí, `git clone` | desechables por diseño |
| SDK de Android + JDK 21 | sí | `montar_entorno.sh`, 1 minuto medido |
| Logs de compilación | no | no aportaban: sus conclusiones están en los informes |

## 4 · Lo que se reconstruyó en este turno

1. `proyectos/kototoro/{entorno,fallas}` — cierre, límites y las dos fallas propias.
2. `proyectos/kisara/{HERRAMIENTAS.md, RESPALDOS.md, entorno, fallas}` — parches, receta, 3 fallas.
3. `proyectos/equipo/{CHECKPOINT, HABILIDADES, ENTORNO-Y-PRESUPUESTO, CREDENCIALES, REGLAS-LEIDAS-Y-APLICADAS}`.
4. `proyectos/equipo/herramientas/` — `montar_entorno.sh`, `cerrar-turno.sh`, `tokens.py`, `guard.py`.
5. `proyectos/equipo/entorno/CAPACIDADES-MEDIDAS.md` — el escaneo de recursos de hoy.
6. Los tres espejos: **GitHub, GitLab y Codeberg** con el mismo contenido.

## 5 · Correcciones de datos que la auditoría obligó a hacer

| Dato que se dijo | Dato medido | Motivo del cambio |
|---|---|---|
| «Kototoro: 1.224 ficheros de test, 6.254 tests» | **1.018 ficheros, 4.503 `@Test`** en `src/test` | la cifra anterior contaba también `androidTest` |
| «Clonar en `/tmp`» | **clonar en `/var/tmp`** | `/tmp` es tmpfs de **992 MB**; no cabe un clon de 3,5 GB |
| «1 GB de RAM» | **1.982 MB** | medido con `free -m` |
| «El token fino puede escribir con permisos» | **no en repos públicos ajenos (`403`)**; el clásico sí | comprobado con las dos credenciales |

## 6 · La lección que se queda

Lo que se pierde no es el trabajo: es **el taller**. Por eso el taller va a `/var/tmp` (20 GB, no se
captura) y el trabajo se sube el mismo turno a tres forjas y a dos nubes. Un entorno que pierde variables
no sirve; un método que no depende de la memoria del entorno, sí.

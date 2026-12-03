# CHECKPOINT · 2026-12-03 (noche)

*Leer esto al abrir cualquier turno. Se retoma de aquí, nunca de cero.*

## Proyecto activo

**NINGUNO ABIERTO.** Kototoro se cierra en este turno. Lo siguiente que toca es **Kisara + ShinKu en
paralelo**, y después AniZen, y Nox al final.

## Hecho en este turno

| # | Hecho | Dónde queda |
|---|---|---|
| 1 | 4 tokens guardados (GitHub fino, GitHub clásico, GitLab, Codeberg), verificados contra su API | `~/.config/sesion/tokens.json` (600) · documentado en `proyectos/equipo/CREDENCIALES.md` |
| 2 | Descubierto que el token **fine-grained no escribe en repos ajenos** (`403`); el **clásico sí** | `CREDENCIALES.md` y habilidad B1 |
| 3 | Recuperado el rol de **administrador de ShinKu** (`Alex17273747576777/ShinKu`, fork de `Harrys-HQ/ShinKu`, Apache-2.0) y reconocida la FALLA-KOT-002 | `proyectos/kototoro/fallas/registro.md` |
| 4 | **Kototoro cerrado y limpiado**: recetas, fallas y límites subidos al repo de entorno | `proyectos/kototoro/` |
| 5 | **Kisara documentado**: parches, receta de compilación, 3 fallas, respaldos | `proyectos/kisara/` |
| 6 | **Presupuesto del entorno** escrito con los números de la pérdida y la regla nueva | `proyectos/equipo/ENTORNO-Y-PRESUPUESTO.md` |
| 7 | **26 habilidades** consolidadas con su comprobación | `proyectos/equipo/HABILIDADES.md` |
| 8 | Herramientas subidas: `montar_entorno.sh`, `cerrar-turno.sh`, `tokens.py`, `guard.py` | `proyectos/equipo/herramientas/` |

## Siguiente paso exacto

**1. Escaneo integral de Kisara.** En `/tmp` (nunca en `/home/user`):

```bash
bash /home/user/habilidades/kit/montar_entorno.sh
cd /tmp && git clone https://github.com/Alex17273747576777/kisara.git kisara
cd kisara && echo "sdk.dir=/home/user/android-sdk" > local.properties
```

Qué medir, en este orden:
- tamaño de cada módulo y qué hace (16 módulos)
- `libs.versions.toml`: cuántas dependencias vienen de JitPack (fuente de fragilidad)
- `proguard-rules.pro` contra el checklist `docs/r8_extension_breakage_analysis.md` del propio repo
- config de Coil/`ImageLoader` y política de caché — **comparar con ShinKu**, que lo hace bien
- qué de todo eso es aplicable a ShinKu y a Nox (mismo linaje Mihon/Komikku)

**2. ShinKu como administrador.** Tareas que el dueño ya encomendó y no se hicieron:
- `comparativa-repos-y-mejoras-shinku.md` y el parche `0001-feat-browse-library-extensions-…patch`
  ya existen en `proyectos/shinku/` del repo de entorno: **leerlos primero**.
- `proyectos/shinku-harness/` tiene `Models.kt`, `Test.kt`, `run.py`, `dependencies.sha256`: es un banco
  de pruebas ya montado. Usarlo.
- Fallas abiertas de ShinKu: 0. Estado del fork: `identical` con upstream (Release 2.8.6).

**3. Nox al final**, aplicando todo lo aprendido.

## Advertencias que no se pueden volver a ignorar

- `/home/user` = **128 MB / 10.000 ficheros**. Clonar aquí **borra el trabajo**. Usar `/tmp`.
- Cerrar cada turno con `bash habilidades/kit/cerrar-turno.sh`: mide, sube, empaqueta y limpia.
- El sandbox se ha reiniciado **tres veces** en esta sesión. Lo local es desechable por diseño.

## Lo que NO está respaldado (y se acepta a conciencia)

Los 5 APK de Kisara (187–579 MB). Se regeneran en 30 minutos con la receta de
`proyectos/kisara/entorno/reconstruir-y-compilar.md`. Está escrito y justificado en `RESPALDOS.md`.

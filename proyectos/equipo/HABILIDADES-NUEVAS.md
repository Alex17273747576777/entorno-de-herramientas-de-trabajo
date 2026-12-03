# HABILIDADES NUEVAS · nacidas de fallas de esta sesión

*Cada una con su falla de origen. Formato de la casa: síntoma → causa → regla → verificación.*

---

## H-N01 · El taller no es `/tmp`: es `/var/tmp`

- **Falla de origen:** se escribió la regla «clonar en `/tmp`» y se dio por buena sin medirla.
- **Síntoma que habría producido:** `No space left on device` a mitad de un `git clone`.
- **Causa:** `/tmp` es **tmpfs de 992 MB**; un clon de Kisara son **3,5 GB** con su `build/`.
- **Regla:** el taller va en **`/var/tmp`** (mismo `/` que tiene **20 GB**). Verificado escribiendo 300 MB.
- **Verificación:** `df -BG /var/tmp` y `dd if=/dev/zero of=/var/tmp/x bs=1M count=300`.

## H-N02 · Antes de afirmar «está sincronizado», tres lecturas

- **Falla de origen:** se dijo «sincronizado» mirando una sola fuente.
- **Regla (`CIMIENTOS/05` aplicado):** la afirmación solo vale si coinciden **API** (`compare`),
  **git local** (`rev-parse`) y **upstream** (`ls-remote`). Si una falla, se dice «sin medir».
- **Verificación:** `ShinKu` y `AniZen` dieron `identical` en las tres; `Kototoro`, `ahead=1 behind=0`.

## H-N03 · Un dato de >180 días se declara rancio, no se borra

- **Origen:** `CIMIENTOS/02` y `05`.
- **Regla:** el informe lleva fecha; si se reutiliza una cifra de otro día, se cita con su fecha.
- **Aplicación aquí:** todas las cifras de este proyecto llevan `2026-12-03`.

## H-N04 · `git commit -F fichero`, nunca heredoc

- **Origen:** L-06 de La Bandita.
- **Motivo:** el heredoc expande `$` y corrompe el mensaje.
- **Aplicación:** ya se usó así en los commits de Kisara.

## H-N05 · No hay push bueno sin comprobación por API

- **Origen:** L-05.
- **Regla:** después de cada `push`, `GET` del commit o del `compare`. Si no aparece, no hay push.
- **Aplicación:** los tres espejos se verificaron con su `sha` (`e5c88f6c` en GitHub y GitLab, `3eb4ae0e` en Codeberg).

## H-N06 · El criterio de éxito de un recorrido automático es «las capturas son distintas»

- **Falla de origen:** tres runs de CI en verde con cinco capturas de **exactamente 143.708 B**.
- **Regla:** `md5sum` de las capturas dentro del propio script; menos hashes que imágenes = recorrido roto.
- **Verificación:** implementado en `scripts/ci/capturar.sh` de la rama `ci/emulator-captures`.

## H-N07 · Un token fino no escribe en repo público ajeno; el clásico sí

- **Falla de origen:** dos `403` seguidos creyendo que era el permiso concedido.
- **Regla:** repos propios → token fino; repos ajenos → token clásico. Para leer, cualquiera.
- **Verificación:** `POST /repos/ifritraen/kisara/issues` → `403` con el fino; identidad `200` con el clásico.

## H-N08 · Registrar la falla antes de seguir, no después

- **Origen:** `ENTORNO-DE-TRABAJO/FALLAS-Y-CONTRAPARCHES`, FALLA-001…004.
- **Regla:** síntoma → causa → contraparche → estado, **antes** de proseguir.
- **Aplicación:** `proyectos/kototoro/fallas/registro.md` y `proyectos/kisara/fallas/registro.md`.

## H-N09 · Ninguna herramienta escribe en el flujo de aprobación de un tercero (G24)

- **Origen:** caso real de 17 issues con etiqueta `approved` que disparaba el bot de otra tienda.
- **Regla:** se ofrece rama y parche; **nunca** etiquetas, cierres ni comentarios automáticos en el repo de otro.

## H-N10 · Si el fallo es de raíz, se reinicia y se dice en voz alta

- **Origen:** `CIMIENTOS/06` punto 6.
- **Aplicación:** el «cierre» de Kototoro se reabrió al descubrir los 150 tests de escritorio sin ejecutar.

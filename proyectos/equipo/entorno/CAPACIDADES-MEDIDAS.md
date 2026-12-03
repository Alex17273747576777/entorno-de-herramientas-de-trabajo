# Capacidades reales del entorno · medida 2026-12-03

*Este fichero no opina: cada fila salió de un comando. Si un dato cambia, se vuelve a medir y se anota la
fecha. Manda `CIMIENTOS/01-PRECEDENCIA`: la verdad del dato por encima de la comodidad del texto.*

## 1 · La máquina

| Recurso | Valor medido | Consecuencia operativa |
|---|---|---|
| Núcleo | `Linux 6.1.189+` x86_64 | es un contenedor, no un dispositivo |
| SO | `Debian GNU/Linux 13 (trixie)` | **no es Android** |
| vCPU | **2** | `--max-workers=1` obligatorio en Gradle |
| RAM | **1.982 MB** totales (≈2 GB, no 1) | sin swap el daemon muere con `-Xmx4096m` |
| Swap | **0 al arrancar** → 8 GB tras `montar_entorno.sh` | por eso el script es el primer paso de todo turno |
| `/` | 25 GB, **20 GB libres** | aquí sí cabe un build |
| `/tmp` | **tmpfs de 992 MB** | **NO cabe un clon de Kisara (3,5 GB). Ya no se usa.** |
| `/var/tmp` | `/` → **20 GB libres, escribible** | **este es el taller**, verificado con 300 MB reales |
| `/dev/kvm` | **no existe** | sin emulador local, comprobado otra vez |
| `/dev/dri` (GPU) | **no existe** | sin renderizado por GPU local |
| Red saliente | `200` a `api.github.com` | hay red: se puede medir y publicar |

> **Corrección de una regla que yo mismo escribí ayer:** dije «clonar en `/tmp`». Estaba mal medido:
> `/tmp` es tmpfs de 1 GB. **El taller es `/var/tmp`.** La regla queda corregida aquí y en el kit.

## 2 · Herramientas

**Presentes:** `python3 3.13.18`, `git`, `curl`, `jq`, `unzip`, `zip`, `tar`, `node`, `npm`, `java`,
`javac`, `gcc`, `make`, `convert`.

**Ausentes:** `ffmpeg`, `gradle` (se usa el wrapper del proyecto), `kotlinc`, `adb`, `sdkmanager`,
`aapt2`, `apksigner`, `dart`, `flutter`, `clang`, `docker`, `podman`, `shellcheck`, `yt-dlp`.

**Consecuencia:** todo lo que necesite SDK o JDK se instala con `montar_entorno.sh` en **1 minuto**
(medido). Lo que necesite Docker, no se puede.

## 3 · SDK de Android

Estado **tras** `montar_entorno.sh`: `platforms/android-36`, `platforms/android-37.2`,
`build-tools/35.0.0|36.0.0|37.0.0`, `platform-tools`, licencias aceptadas.
**Nunca** hay emulador ni imagen de sistema: no hay `/dev/kvm`.

## 4 · Las cuatro credenciales, probadas

| Credencial | Identidad | Alcance verificado |
|---|---|---|
| `github_fino` (`github_pat_`) | `Alex17273747576777` | 13 repos con `push`, workflows y `dispatch` |
| `github_clasico` (`ghp_`) | `Alex17273747576777` | lo mismo **+ repos ajenos** (el que faltaba) |
| `gitlab` (`glpat-`) | `Alex17273747576777` | 3 proyectos, push OK |
| `codeberg` (sha40) | `Alex1727374757677` | 3 repos, push OK |

## 5 · Lo que **no** se puede hacer aquí, y ya está medido tres veces

1. Emular Android (sin KVM). **Sí en los runners de GitHub**, que exponen `/dev/kvm`.
2. Compilar con `compileSdk 37` (no existe `android-37`, solo `37.2`, y es decimal donde el build pide `Int`).
3. Ejecutar Android 17 (no hay imagen de sistema para API 37).
4. Instalar una ROM o kernel de un tercero (sin dispositivo ni bootloader).
5. Escribir issues/PRs en un repo público ajeno **con el token fino** (`403`); con el clásico, sí.
6. Guardar más de **128 MB / 10.000 ficheros** en `/home/user` (el resto se borra sin aviso).

## 6 · La secuencia correcta de un turno, ahora que está medido

```
1. bash habilidades/kit/montar_entorno.sh          # 1 min: swap + JDK + SDK + gradle.properties
2. mkdir -p /var/tmp/taller && cd /var/tmp/taller  # taller de 20 GB, no se captura
3. clonar y compilar AQUÍ, nunca en /home/user
4. los resultados (texto) al repo de entorno; los binarios a Dropbox/Drive, el mismo turno
5. bash habilidades/kit/cerrar-turno.sh            # mide, sube, empaqueta, limpia
```

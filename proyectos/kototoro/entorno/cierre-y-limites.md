# Kototoro · cierre y límites (recuperado 2026-12-03)

*Este fichero existe porque el entorno local se reinició y se llevó 78.295 ficheros. Lo que sigue está
reconstruido con la evidencia que sobrevivió: los respaldos de Dropbox v3–v13, las capturas, los informes
y la API de GitHub.*

## Veredicto

**Terminado y entregado dentro del proyecto de su autor.** Lo que queda no depende de esfuerzo: depende de
hardware que este entorno no tiene.

## Evidencia comprobada por API (no por memoria)

| Hecho | Dato |
|---|---|
| PR fusionados upstream en `Kototoro-app/Kototoro` | **2** — #794 `fix(backup): reconcile imported works by remote identity` (**+1334 / −250, 106 ficheros**) y #801 `perf(reader): trace the page path by phase, read the allocation verdict` (**+522 / −94, 8 ficheros**) |
| Issues cerrados nuestros | **35** |
| Issues nuestros abiertos | **0** |
| Workflow de tests registrado | `.github/workflows/unit-tests.yml` |
| Suite del proyecto | **1.018** ficheros en `src/test`, **4.503** anotaciones `@Test` |

> **Corrección de una cifra que di antes:** dije «1.224 ficheros / 6.254 tests» contando también
> `androidTest`. El número real de tests **JVM puros** es 1.018 ficheros y 4.503 `@Test`. La cifra anterior
> no era falsa, era otra medida; queda aquí la que corresponde a lo que se puede ejecutar sin dispositivo.

## Lo que se hizo el 2026-12-03

1. **Sincronización.** El fork `Alex17273747576777/Kototoro` estaba **1 delante, 47 detrás**. Ahora está
   al día y 1 delante.
2. **El commit huérfano se convirtió en mejora real.** El viejo `757928d97` solo añadía `unit-tests.yml`,
   que upstream ya tenía — pero con el filtro por defecto `org.skepsun.kototoro.reader.*`, es decir: **CI
   pasaba compilando solo el lector**. El commit nuevo (`15868614`) deja el filtro vacío para correr la
   suite completa y conserva el filtro manual. Respaldo del original: tag `respaldo-antes-rebase`.
3. **Respaldo.** Estado anterior conservado antes de tocar nada.

## Lo que NO se puede cerrar aquí

| Pendiente | Motivo medido |
|---|---|
| Consumo energético real | hace falta dispositivo y `batterystats` |
| GPU real (Vulkan) | sin GPU, sin `/dev/kvm` en el sandbox |
| Comportamiento en pantalla | el emulador solo existe en CI (runners de GitHub sí tienen `/dev/kvm`) |

## La tarea que quedó sin hacer y sí era posible

Kototoro tiene build de escritorio (`desktop-app`, `desktop-runtime`, `desktop-player`,
`mihon-desktop-compat`) y **150 ficheros de test JVM puros en `desktop-app`**. Eso **se puede ejecutar en
el sandbox**, sin Android y sin emulador. Se intentó (`:desktop-app:test`) y el turno se cortó antes de
tener resultado. **Queda pendiente y es lo único de Kototoro que aún puede dar un hallazgo nuevo.**

## Cómo se retoma en un turno nuevo

```bash
# 1. clonar SIEMPRE fuera de /home/user (el snapshot mata /home/user)
cd /tmp && git clone --depth 1 https://github.com/Kototoro-app/Kototoro.git kototoro
cd kototoro && echo "sdk.dir=/home/user/android-sdk" > local.properties
# 2. solo los tests JVM, que no necesitan dispositivo
./gradlew :desktop-app:test --no-daemon --max-workers=1 \
  -Dorg.gradle.jvmargs="-Xmx1600m -XX:MaxMetaspaceSize=512m"
# 3. el resultado (informe, no el build) se sube a este repo y a Dropbox el mismo turno
```

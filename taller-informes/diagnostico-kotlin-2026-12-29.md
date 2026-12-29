# Diagnóstico Kotlin (kotlinc/d8) · 2026-12-29

## Veredicto

- **kotlinc: SÍ, funcional.** Compila `TestKotlin.kt` (jar y `.class`) y el jar ejecuta imprimiendo `HolaKotlinOK`, ambos con exit 0.
- **d8: SÍ, funcional.** Convierte `TestKotlinKt.class` a un `classes.dex` válido (magic `dex\n035\0`, campo `file_size` = tamaño real), exit 0.
- **El portero ya no falla:** re-ejecutado el 29-dic (Python y binario Rust), `VEREDICTO: LISTO`, exit 0 en ambos.

No había nada que instalar ni que parchear en el portero: el log que reportaba la ausencia es **anterior a la instalación** de los paquetes. Este diagnóstico no instaló ningún paquete.

## Causa raíz

`_trabajo/portero-ultimo.log` fue escrito el **2026-12-27 07:15:54** (stat del fichero; lo genera `taller-herramientas/retomar.sh:24` redirigiendo la salida del portero). Los paquetes se instalaron **después**, según `/data/user/0/ai.antialp/files/usr/var/log/apt/history.log`:

```
Start-Date: 2026-12-28  20:32:01
Commandline: apt install kotlin -y
Install: kotlin:aarch64 (2.5.0)
End-Date: 2026-12-28  20:32:14

Start-Date: 2026-12-28  20:33:11
Commandline: apt install d8 -y
Install: d8:aarch64 (37.0.0)
End-Date: 2026-12-28  20:33:19
```

Es decir: cuando el portero corrió el 27-dic, `kotlinc` y `d8` **todavía no existían** en disco. Por eso fallaron solo esos dos: `java`, `gradle`, `aapt2` y `adb` ya estaban instalados (p. ej. la lista dpkg de `aapt2` es del 17-dic) y pasaron en la misma corrida.

### Sobre las fechas de `stat` (no son fechas de instalación)

- `/usr/bin/kotlinc` → enlace a `../opt/kotlin/bin/kotlinc`, creado el 2026-12-28 20:32 (eso sí es la instalación). El binario real indica 2026-12-02: es la fecha empaquetada dentro del paquete.
- `/usr/bin/d8` y `share/java/d8.jar` indican 2026-07-07: es la fecha de construcción del paquete preservada por dpkg, **no** la de instalación. La instalación la prueban el historial apt de arriba y las listas `/var/lib/dpkg/info/kotlin.list` (28-dic 20:32) y `d8.list` (28-dic 20:33).

## Hipótesis descartadas

1. **PATH distinto al lanzar el portero — refutada.** El portero invoca nombres desnudos (`kotlinc`, `d8`, `java`, `gradle`, `aapt2`, `adb`) y en el log del 27-dic pasaron `java`, `gradle`, `aapt2` y `adb`, que viven en el mismo `/usr/bin`. Si el PATH excluyera `/usr/bin`, habrían fallado los seis. El PATH actual incluye `/data/user/0/ai.antialp/files/usr/bin`.
2. **Ruta hardcodeada incorrecta en el portero — refutada.** `taller-herramientas/portero-taller.py:104-107` usa `{"kotlinc": "-version", "d8": "--version", ...}` vía `subprocess.run` (resuelve por PATH); `taller-rust/portero-taller.rs:171` hace lo mismo con `Command::new`. Ninguno busca en `/var/tmp` ni en rutas absolutas de compilador.
3. **El script restaurador como causa — no aplica al portero (pero ojo, ver «Pendiente»).** `entorno/restaurar-toolchain-kotlin.sh` espera kotlinc 2.3.10 en `/var/tmp/kc-2.3.10/kotlinc/bin/kotlinc` y JDK 17: es un guion del sandbox proot/Ubuntu antiguo (líneas 4-6, 12-14), no lo invoca ni el portero ni `retomar.sh`. En este entorno esa ruta no existe (`ls` → exit 2) ni es usable. No explica la falla del 27-dic, pero **no debe ejecutarse tal cual aquí**: descarga tarballs x86_64 y escribe en `/var/tmp`.

## Origen de los binarios

Ambos vienen de paquetes del sistema (`pkg`/`apt`), no de un wrapper manual ni de descarga suelta:

```
$ pkg list-installed | grep -iE 'kotlin|d8|openjdk-21/'
kotlin/stable,now 2.5.0 all [installed]
d8/stable,now 37.0.0 all [installed]
openjdk-21/stable,now 21.0.13.1 aarch64 [installed]

$ pkg show kotlin d8   (extracto)
Package: kotlin · Version: 2.5.0 · Installed-Size: 99.6 MB · Depends: openjdk-21
Package: d8     · Version: 37.0.0 · Installed-Size: 20.6 MB · Depends: openjdk-21

$ which kotlinc d8 java
/data/user/0/ai.antialp/files/usr/bin/kotlinc   → ../opt/kotlin/bin/kotlinc
/data/user/0/ai.antialp/files/usr/bin/d8        → script: exec java -cp .../share/java/d8.jar com.android.tools.r8.D8 "$@"
/data/user/0/ai.antialp/files/usr/bin/java      → /data/.../usr/etc/alternatives/java (openjdk 21.0.13.1)
```

## Evidencia · pruebas funcionales (29-dic, en `$TMPDIR/kotlin-prueba-2026-12-29`)

`$TMPDIR` = `/data/user/0/ai.antialp/files/usr/tmp`. Fichero de prueba:

```kotlin
fun main() {
    println("HolaKotlinOK")
}
```

### 1 · Versiones

```
$ kotlinc -version
Failed to load native library:jansi-2.4.0-…-libjansi.so. osinfo: Linux/arm64
java.lang.UnsatisfiedLinkError: …/libjansi.so: dlopen failed: library "libc.so.6" not found …
info: kotlinc-jvm 2.5.0 (JRE 21.0.13.1)
exit:0

$ d8 --version
D8 9.2.4-dev (build 084a89126ae0596c599143df57a654646af28313 from go/r8bot (…))
exit:0

$ java -version
openjdk version "21.0.13.1" 2026-11-17
exit:0
```

El aviso de `jansi`/`libc.so.6` **no es bloqueante**: es la librería nativa glibc de jansi intentando cargarse en el namespace Android (bionic, sin `libc.so.6`); kotlinc sigue sin ella y todo lo demás sale con exit 0, como se ve abajo. Coincide con lo ya verificado por el dueño.

### 2 · kotlinc compila un jar ejecutable y el jar corre

```
$ kotlinc "$TMPDIR/kotlin-prueba-2026-12-29/TestKotlin.kt" -include-runtime -d "$D/test.jar"
EXIT_COMPILAR_JAR:0                      (con el mismo aviso jansi en stderr)
$ ls -l "$D/test.jar"
-rw------- 5879727 …/test.jar
$ java -jar "$D/test.jar"
HolaKotlinOK
EXIT_EJECUTAR_JAR:0
```

### 3 · kotlinc produce `.class` legible

```
$ kotlinc "$D/TestKotlin.kt" -d "$D/clases"
EXIT_COMPILAR_CLASES:0
clases/TestKotlinKt.class (645 bytes) · clases/META-INF/main.kotlin_module (42 bytes)

$ javap -classpath "$D/clases" TestKotlinKt
Compiled from "TestKotlin.kt"
public final class TestKotlinKt {
  public static final void main();
  public static void main(java.lang.String[]);
}
EXIT_JAVAP:0
```

### 4 · d8 convierte la clase a DEX

Requisito medido: el directorio de salida de d8 debe existir de antemano (se creó con `mkdir -p "$D/dex"`).

```
$ d8 --output "$D/dex" "$D/clases/TestKotlinKt.class"
EXIT_D8:0
$ ls -l "$D/dex"
-rw------- 1044 …/dex/classes.dex
```

Inspección del DEX (no existe `dexdump` en el PATH — `which dexdump` → exit 1 — ni paquete en `apt-cache search dexdump`, salida vacía; se verificó por cabecera con Python):

```
tamano_bytes: 1044
magic: b'dex\n035\x00'
file_size_field_LE: 1044          ← el campo «file_size» de la cabecera coincide con el tamaño real
contiene_TestKotlinKt: True
contiene_HolaKotlinOK: True
EXIT_INSPECCION:0
```

Nota: el dueño había medido antes 908 bytes; en esta reproducción independiente con kotlinc 2.5.0 el DEX sale de **1044 bytes**. La diferencia de tamaño no cambia el veredicto (magic y `file_size` válidos, clase y cadena presentes, exit 0).

### 5 · Re-ejecución de la prueba que fallaba: el portero

```
$ python3 taller-herramientas/portero-taller.py
  ok   java 21 o superior · openjdk version "21.0.13.1" 2026-11-17
  ok   gradle en PATH · …
  ok   plataforma android instalada · android-37.0 (ApiLevel=37.0)
  ok   android.jar válido · 41 MB
  ok   kotlinc responde · Failed to load native library:jansi-2.4.0-…
  ok   d8 responde · D8 9.2.4-dev (build 084a89126ae0596c599143df57a654…)
  ok   aapt2 responde · …
  ok   adb responde · …
  … (resto ok)
VEREDICTO: LISTO · taller /data/user/0/ai.antialp/files/home/projects/entorno-de-herramientas-de-trabajo
EXIT_PORTERO:0

$ ./taller-rust/bin/portero-taller        (el binario que usa retomar.sh si existe)
  … idéntico …
VEREDICTO: LISTO · …
EXIT_PORTERO_RUST:0
```

Las 14 comprobaciones pasan en ambas implementaciones. El «kotlinc responde» muestra la primera línea de stderr (el aviso jansi) truncada a 50 caracteres: el portero marca ok porque el exit code es 0, que es el criterio correcto.

## Corrección aplicada

**Ningún cambio de código ni de paquetes.** La corrección segura y reversible era simplemente re-ejecutar la prueba que fallaba tras la instalación del 28-dic. Hecho arriba: portero Python y Rust en LISTO, exit 0.

A propósito **no** se sobrescribió `_trabajo/portero-ultimo.log`: es la evidencia del 27-dic, y regenerarlo es la pasada normal de arranque. Cuando el dueño quiera, una sola orden lo deja al día (y de paso rehace publicaciones y checkpoint):

```
bash taller-herramientas/retomar.sh
```

Esa orden sobrescribe `_trabajo/portero-ultimo.log` y `_trabajo/publicaciones-ultimo.txt` y escribe `~/.taller-checkpoint.json`; por eso no se lanzó «de paso» en este diagnóstico.

## Regla Rust

Respetada: este diagnóstico no crea ninguna herramienta nueva en el dispositivo, solo ejecuta las existentes y escribe este informe. Además, `reglas/REGLA-RUST-ENTORNOS-LIMITADOS-2026-12-24.md` (líneas 23-25) excluye explícitamente lo que no es del dispositivo: las apps Android en Kotlin usan su propio toolchain. Nada que migrar aquí.

## Pendiente / decisiones del dueño (no bloquea kotlinc/d8)

1. **`entorno/restaurar-toolchain-kotlin.sh` está obsoleto para este entorno.** Espera `/var/tmp/kc-2.3.10/…` + JDK 17 x86_64 del sandbox antiguo; aquí el toolchain es el de `pkg` (kotlin 2.5.0, d8 37.0.0, openjdk-21 aarch64) y `/var/tmp` no es usable. **No ejecutarlo tal cual.** Si se quiere conservar, hay que reescribirlo a la realidad Termux (`pkg install -y kotlin d8 openjdk-21` + comprobación con `which`/`-version`) o retirarlo con una nota de que el toolchain vive en el sistema de paquetes. Decisión del dueño; no se ha tocado.
2. **`dexdump` ausente** (PATH y `apt-cache search`: sin resultados). No hace falta: la verificación por cabecera DEX alcanza para el humo. Solo instalar algo si se necesita desensamblar DEX de forma rutinaria.
3. **El aviso `jansi … libc.so.6` en stderr de kotlinc.** Cosmético en la práctica (compila y ejecuta, exit 0), pero ensucia la primera línea que el portero captura como detalle. Si molesta, se puede ocultar/no capturar; no requiere tocar el compilador.
4. **Regenerar `_trabajo/portero-ultimo.log`** con `retomar.sh` en el próximo arranque normal (ver arriba), para que nadie vuelva a leer el log del 27-dic como estado actual.

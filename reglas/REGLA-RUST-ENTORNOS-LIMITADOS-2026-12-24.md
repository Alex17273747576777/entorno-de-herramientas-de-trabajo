# REGLA RUST EN ENTORNOS LIMITADOS · 2026-12-24

*Dictada por el dueño el 24-dic-2026. Norma de trabajo de este espacio, con su alcance preciso
para que sea ejecutable y no un eslogan.*

## La regla

1. **Toda herramienta nueva que corra en el dispositivo (entorno limitado) se escribe en Rust**
   (o derivado moderno equivalente solo si Rust no puede cubrir el caso).
   Motivo medido, no ideológico: sin GC, binarios autocontenidos, consumo de memoria acotado;
   en este taller ya hay 49 `.rs` en raíz + proyecto `taller-cargo` y 105 binarios en
   `taller-rust/bin` (53 herramientas + 52 `test-*`), con `rustc/cargo 1.100.1`.
2. **Migración Python→Rust solo fase a fase con benchmark y paridad**, como en las fases 1–3 ya
   hechas: la versión Rust corre contra la misma entrada, se comparan salida y tiempo/memoria, y
   solo entonces la Python se retira. Nada de reescribir «porque sí» ni de mantener dos copias
   sin decir cuál manda (ver la divergencia de la pieza 06 en `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md`).
3. **Sin excusas de hardware, pero con límites declarados**: si algo no cabe en este entorno
   (p. ej. compilar un APK Android completo), se declara el límite medido y se usa la vía que sí
   mide (análisis estático, CI), no se promete lo contrario.

## Alcance honesto (lo que la regla no significa)

- **No** convierte en Rust lo que no es de este dispositivo: las apps Android del ecosistema
  (Kototoro, ShinKu, AniZen, Yugen) son Kotlin; el feed web del piloto (entregable F) es web.
  Ahí manda el toolchain de cada plataforma.
- **No** elimina el harness Python existente de la noche a la mañana: `make prueba` (Python sin
  dependencias, diseño deliberado del repo) sigue siendo el oráculo de pruebas hasta que cada
  pieza tenga su par Rust verificado.
- «Compilación rápida» no se asume: en proyectos grandes Rust compila lento; se mide por
  benchmark (regla 2), no por fe. Lo que sí se garantiza al elegir Rust aquí es memoria sin GC,
  errores de memoria imposibles en tiempo de compilación y un único binario sin intérprete.

## Cómo se sabe que se cumple

- Herramienta nueva en el taller ⇒ fichero `.rs`, entrada en `taller-rust/bin` con su `test-*`,
  y salida de su prueba pegada en el commit.
- Migración ⇒ tabla antes/después (salida idéntica, tiempo, memoria) en el informe de la fase.

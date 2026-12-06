# El entorno: qué estaba roto, cómo se reparó, cómo se comprobó

*2026-12-06, tras el turno de la verificación triple. Esta etapa va antes que cualquier otra porque
todo lo que se construya encima dependía de ella.*

---

## 1 · Qué estaba roto (no lo que parecía, lo que era)

| # | defecto | cómo se detectó | gravedad |
| :-- | :--- | :--- | :--- |
| 1 | **sólo JDK 11**, y AniZen declara `jvmTarget = "17"` | `ls /usr/lib/jvm` → `jdk-11`; `build.gradle.kts:32` | alta: nada del proyecto compila |
| 2 | **ningún compilador de Kotlin** | `command -v kotlinc` → ausente | alta: todo lo que dije «no puedo verificar» venía de aquí |
| 3 | **Gradle no se puede usar**: 1,9 GB de RAM, el proceso muere y tumba el sandbox | ya ocurrió, y fue la causa de perder el trabajo | alta |
| 4 | **el clon de trabajo era superficial** (`--depth 1`) | `git rev-parse --is-shallow-repository` → `true` | media: sin historia no hay linaje ni `merge-base` |
| 5 | **el entorno se borró entero** una vez (limpieza de disco: `/var/tmp/taller` desapareció) | comandos que devolvían `exit_code:null` | alta: cada caída obligaba a redescubrir qué faltaba |
| 6 | **Codeberg: escritura bloqueada** (503 sólo autenticado) | ver §4 | media, y **no se arregla desde aquí** |

Los cinco primeros son reparables. El sexto no es nuestro y se documenta como bloqueo externo.

---

## 2 · Cómo se reparó

Todo quedó en dos scripts, para que reparar deje de ser un trabajo manual que se olvida:

- **`/home/user/entorno/reparar.sh`** — idempotente. Instala JDK 17 (Temurin, vía API de Adoptium)
  y kotlinc 2.1.20, y con `--clones` clona los cinco proyectos **completos, con historia**.
- **`/home/user/entorno/activar.sh`** — `source` para dejar `JAVA_HOME`, `java`, `kotlinc` y el kit
  en el `PATH`.
- **`/home/user/entorno/verificar-entorno.sh`** — seis bloques de comprobación, con **control
  negativo** incluido.

### Una decisión de dónde instalar, y por qué

El compilador (76 MB tras podar) vive en **`/home/user/entorno/herramientas/kotlinc`**, que sí
persiste entre turnos. El JDK (319 MB) se queda en `/var/tmp/jdk`, que **no** persiste: copiarlo
habría gastado 300 MB del espacio que se guarda para un binario que se reinstala en 4 segundos.
Si en un turno futuro `java` no está, `reparar.sh` lo repone; si `kotlinc` no está, también.

### Un detalle que casi se cuela

Tras instalar, `kotlinc -version` decía `(JRE 11+28)`: estaba corriendo sobre el JDK 11 del sistema,
no sobre el 17. **Instalado no es lo mismo que en uso.** Se corrigió en `activar.sh` exportando
`JAVA_HOME` antes de `PATH`, y ahora informa `(JRE 17.0.21.1+2)`. Si se hubiera dado por bueno el
primer resultado, la verificación habría sido sobre el JDK equivocado.

---

## 3 · Cómo se comprobó que la reparación es real

`verificar-entorno.sh` no pregunta si algo existe: **hace que trabaje**.

```
== 1 · herramientas presentes y en la versión correcta ==
  [OK]    java: openjdk version "17.0.21.1" 2026-11-17
  [OK]    kotlinc: info: kotlinc-jvm 2.1.20 (JRE 17.0.21.1+2)
  [OK]    git / python3 / curl / jq presentes
== 2 · el compilador COMPILA de verdad (no solo existe) ==
  [OK]    compila y el binario se ejecuta
== 3 · el compilador DETECTA errores (control negativo) ==
  [OK]    rechaza código inválido, como debe
== 4 · las herramientas del kit compilan como Python ==
  [OK]    los 19 ficheros del kit compilan
== 5 · los clones de trabajo ==
  [OK]    anizen: clon completo, 3944 commits
== 6 · cada forja responde con su propia prueba ==
  [OK]    github: HTTP 200
  [OK]    gitlab: HTTP 200
  [OK]    codeberg lectura: HTTP 200
  [BLOQUEADO] codeberg escritura: HTTP 503

  VEREDICTO: entorno preparado
```

**El control negativo del bloque 3 es el que da valor al resto.** Un verificador que acepta todo
no verifica; éste rechaza `val x: Int = "esto no es un Int"`, así que cuando dice «compila» lo dice
en serio. La misma prueba se hizo sobre el código real: un test con un parámetro mal escrito
(`libVersionDeclared` en lugar de `libVersionIsDeclared`) produce
`error: no parameter with name 'libVersionDeclared' found`.

---

## 4 · Codeberg: el bloqueo, acotado

No es el token, y esto está medido, no supuesto:

| prueba | resultado |
| :--- | :--- |
| `/api/v1/version` sin auth | **200** |
| repositorio y `/contents` **sin** auth | **200** (lista los 10 ficheros de `/equipo`) |
| `/api/v1/user` **sin** auth | 401 (correcto: pide autenticación) |
| `/api/v1/user` con **token real** | **503** |
| `/api/v1/user` con **token inventado** | **503** (idéntico → no es nuestro token) |
| `Authorization: Bearer` / `Basic` / `?token=` | **503** en las tres |
| POST de escritura | **503**, y el fichero **no existe** después (404): no escribió y luego falló |

La lectura pública funciona; **cualquier** petición autenticada desde este entorno recibe 503. Cuatro
documentos siguen sin espejo en Codeberg, y no se declaran subidos.

---

## 5 · Lo que el entorno reparado cambia de golpe

Esto es lo importante: no es una mejora de comodidad, es la diferencia entre afirmar y comprobar.

| antes | ahora |
| :--- | :--- |
| «el parche debería compilar» | **compila**: `kotlinc Modelo.kt Parche.kt` → 0 errores, 0 avisos |
| «los tests deberían pasar» | **pasan**: 6/6 ejecutados sobre la lógica real |
| «el test no compilaría por JUnit» | **compila** contra stubs de JUnit 5, resolviendo todos sus `import` |
| «no puedo medir la proporción real» | medido: los índices publicados están vaciados (§ ver documento de confirmaciones) |
| «el linaje no se puede paginar» | clon completo de AniZen (3.944), kisara (10.696), Kototoro (8.458) |

---

## 6 · Pendiente de esta etapa, con nombre

1. **Gradle sigue siendo inutilizable** (1,9 GB de RAM). Eso deja fuera `spotlessCheck`, `detekt` y
   la compilación del proyecto entero con sus dependencias Android. Se compensa con kotlinc sobre
   los ficheros aislados, que es lo que hacía falta para el parche, y **no** se declara verificado lo
   que kotlinc no puede ver.
2. **El JDK no persiste** entre turnos: `reparar.sh` lo repone. Es una decisión, no un olvido.
3. **Codeberg**: reintentar cuando la autenticación deje de dar 503.

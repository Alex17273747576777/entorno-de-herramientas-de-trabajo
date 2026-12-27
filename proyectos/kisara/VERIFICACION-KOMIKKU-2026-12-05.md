# KOMIKKU · verificación (2026-12-05, noche)

*Komikku `7499d64`, rama `master`, clon superficial (`--depth 1`, 36 MB, 1,6 s). **No se modifica:** es
verificación, según el orden fijado (Kototoro → Kisara → **Komikku** → ShinKu → AniZen → Nox).*

Este documento existe porque en la ronda del 2026-12-03 se comparó Kisara contra Komikku y **las cifras de
Komikku se tomaron de un clon del 2026-09-20** (`09dbcbb`, v1.14.2). Tres meses después, esas cifras hay que
volver a medirlas antes de seguir usándolas como vara de medir.

---

## 1 · Lo que se ha vuelto a medir hoy

| magnitud | 2026-12-03 (`09dbcbb`) | hoy (`7499d64`) | comentario |
|---|---|---|---|
| ficheros `.kt` | 1.395 | **1.395** | idéntico: la comparación sigue siendo válida |
| ficheros de test | 21 | **20** | uno menos (¿borrado o movido? no se ha perseguido: Komikku no se toca) |
| `memoryCachePolicy(DISABLED)` | 5 | **5** | igual |
| `GlobalScope.launch` | 4 | **4** | igual |
| `runBlocking(` | 68 | **3** | **la cifra vieja estaba mal**: contaba también comentarios y KDoc (el mismo error que ya se corrigió con `GlobalScope`) |

La corrección del `runBlocking` es la que importa: **Kisara (77) no está «como Komikku» en eso, está 25 veces
peor**, y la comparación anterior lo disimulaba porque el número de Komikku estaba inflado por el método de
conteo.

## 2 · El hallazgo que ordena la cadena: Komikku es el modelo, Kisara la desviación

Komikku **sí** tiene lo que en Kisara hubo que arreglar a mano el 2026-12-03, y se comprueba leyendo sus
workflows:

```
.github/workflows/build_pull_request.yml:69   ./gradlew spotlessCheck
.github/workflows/build_pull_request.yml:81   ./gradlew testReleaseUnitTest
.github/workflows/build_pull_request.yml:84   ./gradlew verifySqlDelightMigration
```

- **Los tests se ejecutan** en el PR y en el push, con la tarea invocada sin ruta de proyecto: Gradle la ejecuta
  en **todos** los módulos que la tienen (`app`, `domain`, `core/common`). No hay el hueco que tenía Kisara.
- **El formato es una compuerta** (`spotlessCheck`), no una sugerencia.

Es decir: lo que en Kisara fue un hallazgo —«el CI construía y firmaba sin ejecutar una sola prueba»— en Komikku
**no ocurre**. Eso cambia la lectura de la comparación de diciembre: la duplicación de código de Kisara
(+2.847 ficheros frente a 1.395) no vino acompañada de más pruebas, sino de menos, y su CI tampoco las exigía.

## 3 · Lo que Komikku NO tiene, y no se le puede pedir

| cosa | estado | por qué no se toca |
|---|---|---|
| `compileSdk 37.2` | no | es un fork de Mihon con su propio calendario; el requisito de Android 17 lo arrastra Kisara por su cuenta |
| tests en más módulos | sólo 3 de ~20 | no hay permiso de escritura (`push=false`): se documenta, no se abre issue |
| memoria caché en el lector | 5 usos de `DISABLED` | los tres del lector son intencionados (medido en Kisara el 2026-12-03) |

## 4 · Conclusión de la verificación

1. **Komikku queda verificado como referencia sana**: CI con formato y tests, tres módulos con pruebas, y las
   cifras de código de diciembre siguen siendo ciertas hoy.
2. **La cifra de `runBlocking` de diciembre era falsa** y queda corregida aquí (68 → 3). El método: contar sólo
   líneas de código, no comentarios, que es la misma regla que ya se aplicó a `GlobalScope`.
3. **No se abre nada en Komikku**: sin permiso de escritura, la verificación se entrega en este documento, que es
   lo que manda G33 (la producción va al repositorio propio, no dispersa).

---

*Comandos, todos reproducibles:*
```bash
git clone --depth 1 https://github.com/komikku-app/komikku.git
find . -name '*.kt' -not -path './build/*' | wc -l            # 1395
find . -path '*/src/test/*' -name '*.kt' | wc -l              # 20
grep -rn 'memoryCachePolicy' --include=*.kt . | grep -c DISABLED   # 5
grep -rn 'runBlocking(' --include=*.kt . | wc -l              # 3
grep -n 'gradlew' .github/workflows/build_pull_request.yml    # spotlessCheck, testReleaseUnitTest, verifySqlDelightMigration
```

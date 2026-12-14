# Guía de La Bandita · Nivel 2: de cero a aportar en un proyecto real

*Para quienes quieren adentrarse en programación e ingeniería de sistemas. Mismo respeto, misma
claridad. Cada paso se puede comprobar.*

---

## Paso 0 · Lo que necesitas

- Un teléfono Android (este) o una computadora.
- Termux o AntiGem (que ya trae Termux dentro).
- Paciencia: se aprende haciendo, no leyendo solo.

---

## Paso 1 · Primer contacto con el terminal

Un terminal es una ventana donde escribes órdenes en vez de tocar botones.

```bash
pwd            # ¿dónde estoy?
ls             # ¿qué hay aquí?
cd proyectos   # entrar en una carpeta
```

**Con Feynman:** es como un chat, pero en vez de personas, hablas con el sistema, y él responde
con texto.

---

## Paso 2 · Instalar tus herramientas

En Termux/AntiGem:

```bash
pkg install git python nodejs
```

`git` guarda versiones del código, `python` y `nodejs` ejecutan programas.

**Cómo lo compruebas:** `git --version`, `python --version`, `node --version`.

**Nota de este entorno (medida):** los binarios oficiales de algunas herramientas de Android
(x86_64) no corren en un teléfono ARM. Si algo falla con «Exec format error», no es tu culpa:
es la arquitectura. Se busca la versión para tu teléfono.

---

## Paso 3 · Clonar un proyecto

Clonar es copiar un proyecto entero de GitHub a tu máquina, con su historia.

```bash
git clone https://github.com/antigem/antigem.git
cd antigem
git log --oneline -5    # los últimos cambios
```

**Con Feynman:** es como fotocopiar un libro entero, con todas sus ediciones anotadas.

---

## Paso 4 · Medir antes de opinar

Todo dato necesita fuente. Antes de decir «este proyecto hace X», abre el archivo y míralo.

```bash
grep -rn "palabra" app/ | head      # buscar en el código
wc -l archivo.kt                   # contar líneas
sha256sum archivo.apk              # huella de un archivo
```

**Regla de la casa:** *instalado ≠ en uso*. Que una herramienta exista no significa que el
proyecto la use: se comprueba lo que hace, no lo que hay.

---

## Paso 5 · Abrir un issue que ayude (no un «no funciona»)

Un issue útil tiene, en este orden:

1. **Qué pasó** (con el texto exacto del error, copiado, no de memoria).
2. **Cómo reproducirlo** (pasos numerados).
3. **Qué esperabas**.
4. **Tu entorno**: versión de la app, teléfono, Android, dónde corre.
5. **Logs o captura**.
6. **Lo que no pudiste verificar**.

**Antes de abrirlo:** lee la guía de issues del repositorio (cada uno tiene la suya) y busca si
ya existe uno igual. Un issue mal escrito no ayuda: cansa.

**Y nunca pongas claves, tokens ni datos personales en un issue**: es público.

---

## Paso 6 · Un cambio de código, con su prueba

1. Crea una rama: `git checkout -b mi-arreglo`
2. Cambia poco y con foco: un problema, un cambio.
3. Añade una prueba que falle sin tu cambio y pase con él (se llama *prueba que muerde*).
4. Comprueba: `pytest` o `./gradlew test`.
5. Revisa tu propio diff antes de mandarlo: `git diff`.

**Con Feynman:** una prueba que nunca ha fallado no demuestra nada. Se sabotea a propósito el
código, se comprueba que la prueba falla, y se restaura.

---

## Paso 7 · Mandar el cambio

Cada proyecto tiene su regla: algunos piden PR, otros no (por ejemplo, AniZen **no** acepta
pull requests: se integra empujando a `preview`). Se lee antes de mandar.

```bash
git add -A
git commit -m "arreglo: explicación corta"
git push origin mi-arreglo
```

Y luego el issue se enlaza con el cambio: el PR dice `Closes #123`, o si no hay PR, se comenta
en el issue.

---

## Paso 8 · Verificar y no fingir

- Si no se compiló, no digas «compila».
- Si no se instaló en un teléfono, dilo: «compila y pasa pruebas, pero no lo instalé».
- Etiquetas honestas: `VERIFICADO`, `PARCIAL`, `SIN_VERIFICAR`.
- Si te equivocaste, corrígelo en el mismo hilo, no lo borres.

---

## Chuleta de comandos

| Quiero… | Comando |
|---|---|
| ver dónde estoy | `pwd` |
| listar | `ls -la` |
| buscar texto | `grep -rn "x" carpeta/` |
| contar líneas | `wc -l f` |
| huella de archivo | `sha256sum f` |
| clonar | `git clone URL` |
| ver cambios | `git diff` / `git log --oneline` |
| probar Python | `pytest -q` |
| probar Kotlin | `./gradlew test` |

---

## Cierre

Con estos ocho pasos puedes: leer un proyecto, medirlo, abrir un issue que sirva y mandar un
cambio con prueba. Lo demás es practicar.

*💓 La Bandita informa. Lo que no se midió, aquí no se escribe.*

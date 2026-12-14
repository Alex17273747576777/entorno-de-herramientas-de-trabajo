# Guía de La Bandita · Confirmar tecnología: de creer a comprobar

*Esta sección no es «de entretenimiento» ni «de programación»: es para todos. Se aplica a un
juego, a una app, a una noticia o a un repo.*

---

## 1 · Qué es confirmar (y qué no)

- **Creer** es aceptar algo porque lo dijo alguien con confianza.
- **Confirmar** es aceptarlo porque tú lo comprobaste, en la fuente primaria, hoy.

**Con Feynman:** si alguien te dice «este atajo de teclado borra tu disco», creer es no tocarlo
por miedo; confirmar es leer el comando antes de ejecutarlo.

**Las tres reglas:**

1. **Fuente primaria primero** (el código, el archivo, la API, el release oficial). Los resúmenes son secundarios.
2. **A día de hoy, en tiempo real.** Lo que era verdad hace dos días puede no serlo hoy.
3. **Lo que no se pudo medir se declara.** Un hueco honesto es mejor que un dato inventado.

---

## 2 · Las estrellas de GitHub no son calidad

Un repo con 50.000 estrellas puede estar abandonado; uno con 40 estrellas puede ser justo lo
que necesitas. Mira, en este orden:

| Qué mirar | Por qué |
|---|---|
| `LICENSE` | Sin licencia clara, no puedes usarlo legalmente (solo consultarlo). |
| Último commit / release | ¿Lo mantiene alguien hoy? |
| Issues abiertos | ¿El autor responde, o hay cientos sin respuesta? |
| CI (Actions) | ¿Sus pruebas pasan? Un verde vacío también engaña. |
| Tamaño y dependencias | Más dependencias = más superficie para fallar. |

**Error clásico medido:** GitHub puede mostrar `NOASSERTION` en la licencia. Eso **no** significa «sin licencia»: significa que GitHub no la reconoce. Hay que abrir el archivo y leerla.

---

## 3 · Confirmar un APK antes de instalarlo

En Termux/AntiGem:

```bash
aapt dump badging app.apk | head -5        # nombre, versión, paquete
apksigner verify --print-certs app.apk     # quién lo firmó
unzip -l app.apk | grep -iE 'lib/.*\.so'   # qué binarios trae
```

- **El paquete** (`package: name='...'`) te dice quién es: si dice `ai.antigem` pero comes de un canal raro, sospecha.
- **La firma** te dice si es del mismo autor que la versión anterior.
- **Los permisos** se ven con `aapt dump permissions app.apk`: una linterna que pide contactos y ubicación es una linterna que hace más que iluminar.

---

## 4 · Confirmar una noticia de tecnología

1. Busca la **fuente original**: el repositorio del proyecto, su release oficial, su blog.
2. Desconfía de capturas de pantalla sueltas: se editan en un minuto.
3. Si es un cambio de código, busca **el commit que lo hace**, no solo el titular.
4. Si dos fuentes se contradicen, apunta las dos y di qué no se sabe.

**Ejemplo real:** se dijo «esta app está arreglada» y el arreglo no había llegado. Se supo al buscar el commit: no existía. El issue cerrado no era la prueba; el commit sí.

---

## 5 · Confirmar que algo es «open source»

Repaso de los 4 pasos de la primera parte, ahora con nombres exactos:

1. El repo original en GitHub.
2. `LICENSE` leída (MIT, Apache, GPL… o nada).
3. Código real, no solo README.
4. Documentación oficial del proyecto.

Y la trampa: **estar en GitHub no es ser open source**. Sin licencia, el código está a la vista pero no tienes permiso de usarlo.

---

## 6 · Cuando algo es raro: los tres estados de una compuerta

En el trabajo serio, una comprobación puede dar:

- **VERDE**: se comprobó y pasa.
- **ROJO**: se comprobó y falla.
- **SIN MEDIR**: no se pudo comprobar (sin red, sin credencial, error del servidor).

**SIN MEDIR no es verde.** No es rojo tampoco. Es un hueco declarado. Quien convierte un «no pude mirar» en «no existe» está dando una media verdad. Y quien convierte un «no compila» en «no funciona» también: son estados distintos.

---

## 7 · Ejercicio de hoy (10 minutos)

Elige una app que uses:

1. Busca su repo original.
2. Lee su licencia y escribe cuál es.
3. Mira su último release y su fecha.
4. Mira si su CI está en verde.
5. Escribe una línea con lo que confirmaste y otra con lo que no pudiste confirmar.

Con eso ya no crees: confirmas.

---

## 8 · Resumen en una línea

**Cita la fuente, mide hoy, di lo que no pudiste medir.** Las tres, juntas, son la diferencia entre repetir un rumor y saber algo.

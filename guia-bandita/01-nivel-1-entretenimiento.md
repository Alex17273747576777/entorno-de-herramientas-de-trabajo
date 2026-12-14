# Guía de La Bandita · Nivel 1: entretenimiento, juegos y tecnología básica

*Para la mayoría de la comunidad: no hace falta saber programar para leer esto. Cada idea va
explicada desde cero, con un ejemplo y con la forma de comprobarla tú mismo.*

> **La regla de esta guía:** no creas nada porque lo digo yo. Cada cosa que te enseñe aquí
> lleva al lado **cómo la compruebas**. Una media verdad es peor que una mentira, porque
> parece verdad.

---

## Lección 1 · ¿Qué significa que algo sea «open source»?

**En una frase:** el código fuente (las instrucciones con las que se hizo el programa) está
publicado, y su autor te da permiso de leerlo, copiarlo, cambiarlo y compartirlo.

**Con Feynman, desde cero:** imagina una receta de cocina. Un programa «cerrado» te da el
plato ya hecho: puedes comerlo, pero no sabes qué lleva. Un programa «open source» te da
también la receta, escrita, para que la leas, la cocines tú, la cambies y la compartas.

**El ejemplo:** un reproductor de música open source te deja ver cómo lee los archivos. Uno
cerrado te pide que confíes en él a ciegas.

**Por qué importa:** con la receta puedes comprobar que no lleva veneno. Sin ella, solo tienes
la palabra del cocinero.

**Cómo lo compruebas tú:** busca el proyecto en GitHub. Si ves la carpeta del código y un
archivo llamado `LICENSE`, es buena señal.

---

## Lección 2 · Cómo confirmar que algo ES open source (4 pasos)

1. **Encuentra el repositorio original.** No una copia, no un enlace en un video: el original.
   En GitHub, el original suele tener más estrellas y el mismo nombre que la app.
2. **Lee la licencia.** Abre el archivo `LICENSE`. Si dice MIT, Apache, GPL o AGPL, es open
   source. Si no dice nada o dice «todos los derechos reservados», **no lo es**, aunque el
   código esté visible.
3. **Comprueba que el código sea el de la app.** Que el proyecto tenga código real, no solo
   imágenes y un README bonito.
4. **Busca la fuente primaria.** La documentación oficial del proyecto, no un resumen de
   terceros. Si dos fuentes se contradicen, apunta las dos.

**El error más común:** creer que «está en GitHub» = «es open source». No: estar en GitHub
es solo tener código a la vista. La licencia es la que da permiso.

**Anécdota real (y por qué importa):** se escribieron siete licencias «de memoria» y varias
eran falsas: se puso «MIT» donde no había nada y «CC-BY» donde había CC-BY-NC-ND. Lo detectó
una comprobación automática que comparó lo citado con el archivo real. Moraleja: la licencia
se lee del archivo, no se recuerda.

---

## Lección 3 · ¿Esta descarga es la original? (hash y firma)

**Con Feynman:** un *hash* es como la huella digital de un archivo: un código único que cambia
si cambia un solo byte. Si el autor publica el hash y tú lo calculas en tu copia y coincide,
tu copia es la misma que la suya.

**En la práctica (Android/Termux):**
```bash
sha256sum archivo.apk
```
y compara con el que publica el autor.

**La firma** es otra capa: el APK va firmado por quien lo hizo. Si la firma cambia entre dos
versiones del mismo autor, algo raro pasa.

**Lo que NO hace un hash:** no te dice si el programa es bueno o malo, solo si es el mismo que
el autor publicó. Un malware también puede tener su hash. El hash confirma la identidad, no la
bondad.

---

## Lección 4 · Videojuegos: de dónde bajar sin llevarte un virus

- **Tiendas oficiales:** Google Play, Steam, itch.io, GOG, F-Droid (esta última, solo apps open
  source).
- **Emuladores:** son programas que imitan consolas (RetroArch, PPSSPP…). Suelen ser open
  source y legítimos. Otra cosa son los *juegos* (las ROMs): descárgate solo los que ya tengas
  o los que sean libres; la mayoría de ROMs comerciales no se pueden distribuir, y eso es
  legalidad, no miedo.
- **Mods y APKs «de regalo»:** si un APK de un juego de pago es gratis en un canal de Telegram,
  lo más probable es que esté modificado. No es que sea seguro o no: es que no es el original.

**Cómo compruebas una fuente:** ¿el archivo viene del sitio oficial del desarrollador? ¿Tiene
hash publicado? ¿La comunidad lo conoce? Si las tres respuestas son «no», no lo instales.

---

## Lección 5 · Entretenimiento: descargar lo tuyo sin romper nada

- Para música y videos **que tú tienes derecho a descargar**, una herramienta libre y seria es
  `yt-dlp` (la evolución de youtube-dl). Te baja un video o solo el audio, del sitio que sea.
- Para convertir o recortar, `ffmpeg` es el estándar: el mismo que usan las plataformas por
  dentro.
- En AntiGem ya tienes ambos: `yt-dlp` y `ffmpeg`.

**Regla sencilla:** descarga lo que es tuyo (tus grabaciones, lo que tiene licencia libre, lo
que el autor permite). Lo demás, mejor verlo donde está.

---

## Lección 6 · No creer medias verdades: busca el commit que cierra

Cuando alguien diga «ya está arreglado», no lo creas de palabra. Y no te quedes con el «issue
cerrado» tampoco: un issue puede cerrarse sin arreglar nada.

**Lo que de verdad confirma un arreglo:** el *commit* (el cambio de código) que lo cierra, con
su fecha y su autor. Se busca así:

1. El issue dice «cerrado».
2. Buscas el commit que lo cierra: en GitHub, dentro del issue, aparece enlazado.
3. Lees ese commit: ¿toca el código del problema? ¿Tiene pruebas?
4. Si no hay commit o no tiene relación, no está arreglado: está cerrado.

**Anécdota real:** un issue de una app se cerró como «arreglado» y el arreglo no había llegado: el mantenedor lo arregló después, en otro commit. El cierre no era prueba.

---

## Lección 7 · Tus datos y tu privacidad, en una línea

Una app open source no es automáticamente respetuosa (puede pedirte permisos), pero al menos
se puede **auditar**. Elige apps con pocos permisos, que funcionen sin internet si puedes, y
lee antes de dar un permiso.

---

## Cierre de este nivel

Ya puedes: distinguir open source de «está en GitHub», leer una licencia, comprobar un hash,
elegir fuentes de juegos y descargas, y no creer un «arreglado» sin commit.

> **Verificado el 2026-12-13 desde 0 %:** los comandos que enseña esta parte existen en el
> entorno (`sha256sum`, `aapt2`, `apksigner`, `yt-dlp`, `ffmpeg`) y sus fuentes citadas
> responden hoy (f-droid.org, github.com, itch.io → HTTP 200).

**Lo que viene en la siguiente parte de la guía:** el nivel 2, para quienes quieren adentrarse
en programación e ingeniería de sistemas, con el mismo respeto y la misma claridad: instalar
Termux/AntiGem, usar git, medir un repo y aportar una mejora.

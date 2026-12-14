# Guía de La Bandita · Tu teléfono por dentro

*Para entender por qué las cosas pasan: por qué una app se cierra, por qué otra pide permisos, por qué una se actualiza y otra no.*

---

## 1 · Qué es Android

Android es el sistema operativo del teléfono: el programa grande que hace funcionar la pantalla, el sonido, las apps y los archivos. Está hecho sobre Linux (el mismo núcleo que usan los servidores), pero con una capa para móviles.

**Con Feynman:** Android es el edificio; las apps son los locales dentro; tú eres quien entra y sale.

---

## 2 · Qué es una app y qué es un APK

Una **app** es un programa con su pantalla. Un **APK** es la caja que la trae: un archivo comprimido con el código, los recursos (imágenes, textos) y una **firma** que dice quién lo hizo.

- Instalar un APK = abrir la caja y poner el local en el edificio.
- Actualizar una app = cambiar la caja por una nueva **firmada por el mismo autor**. Si la firma es distinta, Android no deja actualizar (te pide desinstalar): por eso importa la firma.

---

## 3 · Memoria: por qué una app se cierra sola

El teléfono tiene **RAM** (memoria de trabajo) limitada. Cuando abres muchas apps, Android cierra las que no usas para hacer sitio.

- Si una app necesita más memoria de la que hay, el sistema la mata: eso es el famoso **código 137** (señal 9) que vemos en los logs.
- No es que la app sea mala: es que no cabía.

**Ejemplo real de esta casa:** compilar un proyecto Android grande pide 4 GB de memoria de golpe, y el teléfono tiene 3,8 GB en total. El proceso de compilación se cae por eso, no por un error del código. La solución consciente es bajar la memoria pedida (por ejemplo a 768 MB) o compilar en un servidor.

---

## 4 · Almacenamiento: dónde va cada cosa

- **Almacenamiento interno** (los 200+ GB del teléfono): apps, fotos, descargas.
- **`/sdcard`**: lo que ves al conectarlo a un ordenador.
- **Carpetas del sistema** (`/data`, `/system`): no se tocan a mano; ahí viven las apps y sus datos.

En este entorno de trabajo: tu carpeta es `$HOME`, y lo temporal va a `$TMPDIR` (¡no existe `/tmp`!).

---

## 5 · Permisos: qué puede y qué no cada app

Cuando una app te pide permiso (cámara, contactos, ubicación), está pidiendo una llave.

- Una linterna que pide contactos: sospecha.
- Una app de fotos que pide ubicación: puede tener sentido, pero pregunta por qué.
- Puedes ver qué pide un APK antes de instalarlo: `aapt dump permissions app.apk`.

**Regla:** da el permiso solo si entiendes para qué lo usa.

---

## 6 · Root, Shizuku, ADB: las tres formas de «más control»

| Modo | Qué es | Riesgo |
|---|---|---|
| **Root** | Control total del sistema (el usuario `su`) | alto: pierdes garantía, cualquier app mal hecha puede romperlo todo |
| **Shizuku** | Te da permisos de `adb shell` (como un ordenador prestando su acceso) | medio: se desactiva con reiniciar |
| **ADB** | Conexión desde un ordenador o desde el propio teléfono pro |

**Lo importante:** Shizuku **no es root**. Una app que dice «modo root» cuando solo tiene Shizuku te está diciendo una media verdad.

---

## 7 · Actualizaciones: por qué importan y cuándo no

- Actualiza lo que tiene arreglos de seguridad (el sistema, el navegador, las apps que manejan tus datos).
- No actualices por moda: lee qué cambia.
- Una app open source puede quedar abandonada: si nadie responde issues ni hay commits, búscate otra.

**Cómo confirmas que una versión es la oficial:** descárgala del sitio oficial o del release del repo, y compara el hash si lo publican.

---

## 8 · Batería y calor

Un teléfono que se calienta o gasta batería raro suele ser una app que:
- mantiene la pantalla o el GPS despiertos,
- descarga sin parar,
- o compila algo pesado (como un proyecto Android).

Mira en Ajustes → Batería qué consume. Y en las tareas largas: mejor con la pantalla apagada y cargando.

---

## 9 · Resumen en cinco frases

1. Android es el edificio; las apps, los locales; el APK, la caja con firma.
2. La RAM es finita: si no cabe, el sistema mata el proceso (137).
3. Los permisos son llaves: no las des sin saber para qué.
4. Root, Shizuku y ADB no son lo mismo.
5. Se actualiza por seguridad, se confirma por hash y se mide por logs.

*💓 La Bandita informa. Lo que no se midió, aquí no se escribe.*

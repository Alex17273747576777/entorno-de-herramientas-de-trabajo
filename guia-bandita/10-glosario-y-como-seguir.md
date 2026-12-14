# Guía de La Bandita · Glosario y cómo seguir aprendiendo

*Las palabras que más se repiten en esta guía, dichas en una línea, y qué hacer cuando termines.*

---

## Glosario

- **Open source**: el código está publicado y su licencia te deja usarlo y cambiarlo.
- **Licencia**: el permiso legal del autor (MIT, Apache, GPL, AGPL…). Sin licencia, no hay permiso.
- **Repositorio (repo)**: la carpeta del proyecto en GitHub/GitLab/Codeberg, con su historia.
- **Fork**: una copia de un repo en tu cuenta, para trabajar sobre ella.
- **Clon**: la copia del repo en tu teléfono u ordenador.
- **Commit**: un cambio guardado, con su mensaje, su autor y su fecha.
- **Push**: subir tus commits al repositorio remoto.
- **Rama (branch)**: una línea de trabajo paralela (por ejemplo, `main`, `preview`).
- **Issue**: el reporte o la petición que se abre en un repo.
- **PR (pull request)**: propuesta de cambio para que el dueño la revise (no todos los repos lo aceptan).
- **Release**: una versión publicada, normalmente con su APK descargable.
- **APK**: el paquete instalable de una app Android.
- **Hash (SHA-256)**: la huella digital de un archivo; cambia si cambia un byte.
- **Firma**: quién hizo el APK; si cambia entre versiones, desconfía.
- **ADB**: conexión de depuración con el teléfono.
- **Shizuku**: permisos de `adb shell` sin root (no es root).
- **Root**: control total del sistema (riesgo alto).
- **Emulador**: programa que imita una consola o un teléfono.
- **ROM**: el archivo de un juego de una consola (solo libre o tuya).
- **Terminal**: ventana para escribir órdenes en vez de tocar botones.
- **Dependencia**: otra pieza que un programa necesita para funcionar.
- **Build/compilar**: convertir el código en la app que se instala.
- **CI**: las pruebas automáticas que corren en el servidor del repo.
- **Proot**: truco que hace creer a un Linux (Ubuntu) que corre en Android sin root.
- **Contenedor**: el «Linux dentro del teléfono» que usa AntiGem.
- **VERIFICADO / PARCIAL / SIN_VERIFICAR**: los tres estados honestos de una afirmación.
- **Shell**: el programa que lee tus órdenes y las ejecuta (bash es uno).
- **Linter**: el programa que señala errores obvios y de estilo antes de ejecutar el código.
- **PID**: el número que identifica un proceso corriendo en el sistema.
- **Socket**: la «toma» por donde dos programas hablan entre sí (por ejemplo, por la red).

---

## Cómo seguir aprendiendo sin perderse

1. **Elige un proyecto pequeño y úsalo.** Lo que se usa se entiende.
2. **Lee su README y su código**, un archivo a la vez.
3. **Cambia una cosa pequeña** y mira si rompe algo (`git diff`).
4. **Escribe una prueba** que falle sin tu cambio.
5. **Pide revisión** en el issue (no mandes un PR si el repo no los acepta).
6. **Repite con otro proyecto.**

## Las tres preguntas que te salvan siempre

- ¿Cuál es la **fuente original** de este dato?
- ¿Lo he comprobado **hoy**, o lo recuerdo de hace dos días?
- ¿Qué **no** he podido verificar, y lo estoy diciendo?

Si respondes las tres con honestidad, casi no te engañarán.

---

## Qué hacer cuando algo no funciona

1. Copia el **error exacto** (no lo describas de memoria).
2. Lee el **primer** error, no el último: el resto suelen ser consecuencias.
3. Comprende: ¿es *no compila*, *sin dependencias* o *se cuelga*? No es lo mismo.
4. Busca la causa, no el mensaje.
5. Si lo resuelves, anota qué lo resolvió: para ti, mañana.

---

## Dónde seguir leyendo en esta misma guía

- **Nivel 1** (entretenimiento) · **Nivel 2** (programación) · **Confirmar tecnología**
- **Juegos y emuladores** · **Apéndice de herramientas** · **Preguntas frecuentes**
- **Mapa de recursos** · **Tu teléfono por dentro** · **El método completo (auditar una app)**

*💓 La Bandita informa. Lo que no se midió, aquí no se escribe.*

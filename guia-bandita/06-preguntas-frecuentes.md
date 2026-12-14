# Guía de La Bandita · Preguntas frecuentes

*Respuestas cortas y honestas. Si algo no se sabe, se dice: «no se sabe todavía», con lo que sí se midió al lado.*

---

**1. ¿Es seguro instalar esta app?**
Depende de la fuente. Comprueba: (a) que venga del sitio oficial o de una tienda conocida, (b) que el paquete sea el del autor, (c) que su licencia sea clara si es open source. Si no puedes comprobar las tres, no la instales.

**2. ¿Qué es open source y por qué importa?**
El código está publicado y su autor te da permiso de usarlo y cambiarlo. Importa porque puedes **auditar** qué hace. «Está en GitHub» no lo hace open source: lo hace la licencia.

**3. ¿Qué es un APK?**
El paquete instalable de una app de Android, como un `.exe` en Windows. Se instala con un toque (o `adb install`).

**4. ¿Qué es root? ¿Y Shizuku?**
Root es control total del sistema (peligroso, pierde garantía). Shizuku **no es root**: da permisos de `adb shell` (como si un ordenador te prestara su acceso). Una app que dice «modo root» cuando en realidad usa Shizuku está mintiendo.

**5. Mi app dice «aplicado» pero no cambió nada.**
Es el peor fallo: un botón que responde «listo» sin hacer nada. Comprueba el resultado tú mismo (la configuración del sistema, el archivo, el efecto). Si no cambió, la app mintió: reporta el bug con la versión y los pasos.

**6. ¿Por qué no se instala Flutter (o alguna herramienta)?**
Porque a veces el entorno no está listo, no porque lo hagas mal. Hay que distinguir tres estados:
- **No compila** → falta algo de compilación.
- **Sin dependencias** → falta una pieza (Java, SDK…).
- **Se cuelga** → el proceso se queda sin avanzar.

No es lo mismo, y decir «no funciona» para los tres casos es una media verdad. Medido en este entorno: Flutter se cuelga dentro del contenedor tras construir su herramienta; está reportado en `antigem/antigem#305`. **Solución confirmada por el dueño de la app: borrar la caché de Gradle e instalar de nuevo** (el cuelgue era de caché/candado, no de Flutter, que corre en 2,9 s con la caché limpia).

**7. ¿Por qué la toolchain «se interrumpe»?**
Un proceso largo puede ser terminado por el sistema. No es un fallo del proyecto: es el entorno. Se relanza (es idempotente) y retoma donde se quedó. Se comprueba con el log y la línea EXIT, no con la esperanza.

**8. ¿Puedo usar `/tmp` o `/home/user`?**
En este teléfono no existen. Usa `$TMPDIR` y `$HOME`. Un script que asume `/tmp` falla aquí.

**9. ¿Cómo reporto un bug bien?**
Con: versión de la app, teléfono y Android, pasos numerados, el texto **exacto** del error (copiado), captura o log, y qué ya probaste. Un problema por issue. Y nunca pongas claves ni datos personales: el issue es público.

**10. ¿Qué es un hash y para qué sirve?**
La «huella» de un archivo: un código que cambia si cambia un byte. Sirve para saber si tu descarga es idéntica a la del autor. No dice si el programa es bueno, solo si es el mismo.

**11. ¿Cada cuánto se actualiza algo?**
Lo que puedas verificar: cada cambio real de un proyecto deja un commit con fecha. Las estrellas y las modas no son la medida; el commit y la release sí.

**12. ¿Qué hago si una app me pide permisos raros?**
Pregúntate: ¿este permiso tiene sentido para lo que la app hace? Una linterna que pide contactos, no. Puedes ver sus permisos con `aapt dump permissions app.apk`.

**13. ¿Se puede perder mi historial si uso un fork?**
Sí, si el fork cambia el `applicationId` o los modelos de respaldo. Antes de cambiar de app, haz copia de seguridad desde la original.

**14. ¿Cuánto tarda en saberse si algo funciona de verdad?**
Hasta probarlo: en un teléfono real, con la versión real, con el flujo real. «Compila» no es «funciona», y «pasa las pruebas» no es «probado en tu teléfono». Si no se probó, se dice: `SIN_VERIFICAR`.

---

*💓 La Bandita informa. Lo que no se midió, aquí no se escribe.*

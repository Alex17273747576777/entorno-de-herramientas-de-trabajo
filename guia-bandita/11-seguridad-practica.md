# Guía de La Bandita · Seguridad práctica: tus cuentas y tu teléfono

*No es paranoia: es higiene. Cinco minutos hoy te ahorran una semana de sufrimiento mañana.*

---

## 1 · La idea, con Feynman

Tu cuenta es como tu casa: si la llave es débil, no importa lo bonita que sea la puerta.
Seguridad = **una llave fuerte por puerta**, **una copia de la llave guardada**, y **una alarma** que avise si alguien entra.

- Llave fuerte: una contraseña única y larga.
- Copia guardada: un gestor de contraseñas y una copia de seguridad.
- Alarma: la verificación en dos pasos (2FA).

---

## 2 · Contraseñas: la única regla que importa

- **Una distinta por sitio.** Si un sitio se filtra, no se llevan las demás.
- **Larga mejor que complicada**: una frase de 4–5 palabras al azar (ej. `marea-azul-castillo-otra`) vale más que `P@ssw0rd1`.
- **Nunca reutilices la del correo**: el correo es la llave maestra de casi todo (recuperación de todo lo demás).
- **Guárdalas en un gestor** (KeePassDX, Bitwarden): tú recuerdas una sola, larga, y el gestor recuerda el resto.

**Cómo lo compruebas tú:** si no puedes recordar la contraseña de un sitio sin mirarla, es buena señal (la gestiona algo); si la repites en cinco sitios, mala señal.

---

## 3 · Verificación en dos pasos (2FA): actívala donde se pueda

Con 2FA, además de la contraseña, hace falta un código que cambia cada 30 segundos.

- Usa una app de códigos (Aegis, ente Auth) mejor que SMS: el SMS se puede interceptar.
- Guarda los **códigos de respaldo** en papel, apuntados fuera del teléfono.
- Prioridad: correo, banco, cuenta de GitHub, cuentas donde haya dinero o identidad.

---

## 4 · Copias de seguridad: 3-2-1

Una buena copia sigue la regla **3-2-1**:

- **3** copias de tus datos importantes.
- **2** soportes distintos (teléfono + nube, o disco + tarjeta).
- **1** fuera de casa (nube o disco en otro sitio).

Y la parte que casi nadie hace: **probar que se restaura**. Una copia que nunca se probó no es una copia: es una esperanza.

**En este teléfono:** la app del proyecto tiene scripts de respaldo y restauración de chats y proyectos (`scripts/backup_chats.sh`, `restore_chats.sh`): se usan antes de experimentar.

---

## 5 · Permisos y apps

- Instala solo de fuentes oficiales (tienda del sistema, sitio del autor, F-Droid).
- Revisa qué pide una app antes de instalarla: `aapt dump permissions app.apk`.
- Desconfía de una app de un solo uso que pide contactos, ubicación y mensajes.
- Actualiza lo que maneja tus datos: el navegador y el sistema sobre todo.

---

## 6 · El teléfono en sí

- **Bloqueo de pantalla** con PIN largo o huella algo, mejor que patrón corto.
- **Cifrado**: los Android modernos cifran por defecto; un PIN fuerte es la llave.
- **Cuidado con el cargador público** (USB): puede leer datos. Usa el tuyo o un cable «solo carga».
- **No pegues tokens ni contraseñas** en chats, issues o capturas: se quedan para siempre.

**Caso real:** en esta casa, los tokens viven en una carpeta privada (`700`) y en ficheros `600`, nunca impresos en un log ni pegados en un issue.

---

## 7 · Phishing: el ataque más común

«Su cuenta será suspendida, entre aquí» con un enlace que casi parece el oficial.

- **No entres por el enlace**: abre la app o escribe la dirección tú.
- El candado del navegador no garantiza que el sitio sea bueno (hogar en cualquier sitio).
- Si el mensaje mete prisa, desconfía más.

---

## 8 · Lista de hoy (5 minutos)

1. Contraseña única del correo, larga, guardada en el gestor. [ ]
2. 2FA en el correo y en GitHub, con códigos de respaldo en papel. [ ]
3. Una copia de tus fotos/documentos importantes fuera del teléfono. [ ]
4. Revisar las apps que tienen permisos raros. [ ]
5. Instalar tu gestor de contraseñas y empezar a mover las cuentas. [ ]

Si marcas tres de cinco hoy, ya estás mejor que la mayoría.

---

## 9 · Lo que NO hace falta

- No hace falta cambiarte el teléfono.
- No hace falta una VPN para «estar seguro» (sirve para privacidad, no es magia).
- No hace falta borrar tus apps para «estar limpio»: hace falta saber qué instalar y de dónde.

*La seguridad no es un producto que se compra: es una costumbre que se repite.*

*💓 La Bandita informa. Lo que no se midió, aquí no se escribe.*

# Serie de La Bandita · 1 · Cómo se elige una app

**Borrador de sección** · 2026-12-22 · fuentes comprobadas hoy. No es todavía una publicación cerrada (le falta el molde y las secciones de cierre), pero ya no es una lista de consejos: cada paso dice qué se mide y con qué.

---

## La regla en una línea

**Una app no se elige por su nombre ni por su logo.** Se elige por su paquete, su código, su firma, sus permisos, su actividad y su respaldo. Todo lo demás es una etiqueta que alguien puso.

## Los seis pasos

### 1 · La ficha: quién es de verdad

- **Nombre y paquete** (`com.autor.app`) no son lo mismo: dos apps pueden llamarse igual y tener paquetes distintos.
- **Autor y repositorio**: se cruza el paquete con el repositorio que declara la tienda o el catálogo. En Miyomi cada app de la familia lleva `repoUrl`, `forkOf` y `platforms`: se puede seguir el linaje sin instalar nada.
- **Ejemplo medido:** Mangayomi apuntaba a `kodjodevf/mangayomi`, que hoy responde **404**; su invitación de Discord aparece **caducada**. El nombre sigue en muchas webs; el proyecto original, no.

### 2 · El código: ¿es abierto y con licencia?

- Se busca la URL del código fuente (`source_url`) y se lee la licencia en el repositorio (`licenseInfo.spdxId` por la API de GitHub).
- **Abierto no es sinónimo de confiable**, pero sí de auditable: puedes leer qué hace.
- **Ejemplo medido:** de las apps de Appteka, **9.671** declaran código abierto (un fichero por paquete, sin duplicados). Tenerlas en cuenta es el primer filtro; no es el único.

### 3 · La firma: ¿es el APK que dice ser?

- Un APK puede llamarse igual que el original y estar modificado. La firma se comprueba con `apksigner verify --print-certs`.
- **Qué se mide:** que la huella del certificado coincida con la del release oficial del repositorio.
- Si no hay con qué comparar (el proyecto no publica su huella), se declara: no se puede afirmar que sea auténtico.

### 4 · Los permisos: ¿pide lo que necesita?

- Se leen en la ficha del sistema o con `aapt2 dump permissions`.
- **Regla práctica:** cada permiso debe explicarse por una función. Una app de lectura que pide contactos o ubicación en segundo plano está pidiendo de más.
- **Lo que NO se puede prometer:** que un permiso sea seguro por tener buena reputación el autor. Se mira el permiso, no el nombre.

### 5 · La actividad: ¿está viva?

- Fecha del último push del repositorio y de la última versión de la tienda.
- **Ejemplo medido:** kisara llevaba desde el 1 de octubre sin push; ShinKu, AniZen y Kototoro tienen actividad del 20-dic. Una app sin actividad puede seguir funcionando, pero la compatibilidad con Android nuevo deja de estar garantizada.
- Un número de descargas o de estrellas no es actividad: se mide la fecha, no la fama.

### 6 · El respaldo: antes de cambiar, guardar

- **Antes de instalar o actualizar:** exportar la biblioteca de la app y guardar aparte los capítulos o vídeos descargados (una copia de biblioteca no suele incluirlos).
- **Ejemplo medido:** Mangamo cierra el **31-dic-2026**; su comunicado avisa de que después la app, la cuenta y el contenido comprado con monedas pueden dejar de ser accesibles. El respaldo se hace antes, no después.

## Lo que se descarta (y por qué)

- **Instalar desde un espejo porque tiene el mismo logo**: el logo se copia; la firma no.
- **«Es la versión mod, con todo desbloqueado»**: nadie audita qué se le añadió.
- **Fiarse de una cita famosa que recomienda la app**: se verifica la cita y la app por separado.
- **Actualizar sin respaldar**: la actualización fallida no devuelve lo que había.

## Una nota de seguridad para el móvil

FMHY, el directorio de referencia, avisa en su guía de APKs de que algunas webs de APKs modificados listan apps con nombres falsos y recomienda instalar un bloqueador y desconfiar de subidores anónimos. Es un consejo de terceros, citado como tal, no una verificación hecha por nosotros.

## Ejercicio de hoy

Toma una app que tengas instalada y completa:
1. Paquete y repositorio: ______
2. ¿Su código es abierto? Licencia: ______
3. ¿Coincide la firma con el release oficial? ______
4. Permisos que no se explican por su función: ______
5. ¿Cuándo fue la última actualización? ______
6. ¿Tienes respaldo de sus datos? ______

Si falta alguno de los seis, ya sabes cuál es el siguiente paso antes de recomendar nada.

---

## Huecos declarados

- No se ejecutó ninguna app ni se verificó una firma en un dispositivo desde aquí: los pasos 3 y 4 se documentan como método, no como medición hecha.
- Las fuentes de FMHY y de las fichas de Miyomi/Appteka son secundarias: cada dato se fecha y se enlaza.
- Falta el cierre de la casa (FAQ, veredicto, meme, firma) para ser una publicación completa.

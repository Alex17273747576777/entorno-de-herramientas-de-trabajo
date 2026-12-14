# Guía de La Bandita · El método completo: auditar una app de principio a fin

*Un caso real, paso a paso. Al terminar, tendrás una ficha que podrías defender delante de cualquiera: con evidencia, no con opiniones.*

El caso: quieres instalar una app de Android y saber **de verdad** si es de fiar.

---

## Paso 0 · Antes de nada: ¿qué promete la app?

Escribe en una línea qué crees que hace: «un reproductor de música», «una linterna».
Esa frase es tu hipótesis. Al final la compararás con lo que haya de verdad.

**Por qué:** sin hipótesis, cualquier cosa te parece normal. Con hipótesis, ves cuando la app hace más de lo que promete.

---

## Paso 1 · El APK: identidad y firma

Con el archivo en la mano:

```bash
aapt dump badging app.apk | head -5
```

Verás algo así:

```
package: name='com.ejemplo.app' versionCode='42' versionName='1.42'
...
application-label:'Ejemplo'
```

- **El paquete** es su carné (`com.ejemplo.app`). Si el de la web oficial no coincide, no es la misma app.
- **La versión** debe coincidir con la publicada.

```bash
apksigner verify --print-certs app.apk
```

- Te dice **quién** firmó el APK. Compara con la firma de la versión anterior: si cambia, desconfía.
- **Por qué importa:** Android no deja actualizar con otra firma. Un cambio de firma es un cambio de autor.

---

## Paso 2 · Los permisos: qué llaves pide

```bash
aapt dump permissions app.apk
```

Pregúntate por cada permiso: **¿lo necesita para lo que promete?**

| Permiso | Linterna | Reproductor |
|---|---|---|
| INTERNET | raro | normal (carátulas) |
| CONTACTS | ✗ no | ✗ no |
| LOCATION | ✗ no | ✗ no (normalmente) |
| STORAGE / MEDIA | tal vez | sí |

Un permiso que no se explica es una llave que no deberías entregar.

---

## Paso 3 · El origen: ¿hay código y quién lo mantiene?

1. Busca el repo original (su web, su GitHub).
2. Lee `LICENSE`.
3. Mira: último commit, releases, issues abiertos y si contestan.
4. Mira su CI: ¿sus pruebas pasan?

**Trampa:** estar en GitHub no es ser open source. La licencia es la que da permiso.

---

## Paso 4 · Las cifras: ¿es lo que dice?

- Si publica hash, compáralo: `sha256sum app.apk`.
- Si dice «50.000 descargas», no lo creas por un número: míralo en su repo o tienda.
- Si dice «sin anuncios», pruébalo: ¿tiene red publicitaria en el APK? (`unzip -l app.apk | grep -i ads`).

---

## Paso 5 · La prueba del tiempo: ¿está viva?

Un proyecto abandonado no es lo mismo que uno activo:

| Señal | Vivo | Abandonado |
|---|---|---|
| Último commit | < 6 meses | > 2 años |
| Issues | responden | cientos sin respuesta |
| Releases | recientes | paradas |

No es un castigo al proyecto: es información para ti. Si nadie lo mantiene, sus fallos de seguridad no se arreglan.

---

## Paso 6 · El veredicto, con sus tres columnas

Escribe tu ficha:

```
App:          ...
Paquete:      ...  (¿coincide con el oficial? sí/no)
Firma:        ...  (¿misma que antes? sí/no)
Permisos:     ...  (¿coherentes? sí/no/por qué)
Licencia:     ...  (¿cuál?)
Actividad:    ...  (último commit: fecha)
Confirmado:   ...  (lo que SÍ pudiste comprobar)
NO verificado: ... (lo que no pudiste: red, firma, código...)
VEREDICTO:    VERIFICADO / PARCIAL / SIN_VERIFICAR
```

**La tercera columna es la más importante.** Un hueco honesto vale más que un dato inventado.

---

## Ejemplo real de la casa (resumido)

- Se auditó un lector de manga: paquete propio, licencia Apache-2.0, 7.146 archivos, comunidad activa.
- Se encontró que su README era heredado y desactualizado (cita 16 veces al proyecto del que sale) aunque la app tenía funciones propias.
- Y se encontró que su APK era inestable **por una causa medida**: R8 (la herramienta que comprime el APK) rompe la carga de extensiones en las versiones Beta/Estable, mientras la Alpha funciona. Eso es un hallazgo con causa, no una queja.

---

## Por qué este método y no el atajo

El atajo es: «lo vio un youtuber, lo instalo». Funciona hasta que no: un solo APK malo basta para llevarse tus cuentas.

Este método cuesta una hora la primera vez, cinco minutos después. Y no depende de mí ni de nadie: lo puede repetir cualquiera, con los mismos comandos, en cualquier teléfono.

**Casa sobre la roca:** cada dato con su fuente, cada hueco declarado. Si llueve (una app rara), la casa no cae.

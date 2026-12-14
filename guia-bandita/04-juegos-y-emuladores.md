# Guía de La Bandita · Juegos y emuladores, sin sustos

*Para la mayoría que usa el teléfono para entretenimiento. Sin tecnicismos innecesarios, con la regla de siempre: lo que no se midió, aquí no se escribe.*

---

## 1 · Tres palabras antes de empezar

- **Juego**: el programa.
- **ROM / imagen**: el archivo del juego de una consola antigua (SNES, PSP, DS…).
- **Emulador**: el programa que imita la consola para poder jugar esas ROMs en tu teléfono.

**Con Feynman:** el emulador es el traductor; la ROM es el libro; y el traductor no cambia el libro, solo lo traduce.

---

## 2 · Emuladores: qué es seguro y qué no

**Seguro y legítimo:** descargar emuladores open source de sus sitios oficiales o de F-Droid:

| Consola | Emulador | Dónde |
|---|---|---|
| Varias (retro) | RetroArch | su web oficial / F-Droid |
| PSP | PPSSPP | ppsspp.org / Play |
| DS | melonDS | su web oficial |
| GameCube/Wii | Dolphin | dolphin-emu.org |

Todos son open source y llevan años mantenidos. Instálalos de su web, no de un APK «modificado» de Telegram.

**Lo que NO es seguro:** un APK «emulador + 500 juegos de regalo». Suele ser un emulador viejo envuelto con ROMs pirata y anuncios. No lo instales.

---

## 3 · Las ROMs: la parte legal, dicha claro

Los juegos comerciales siguen teniendo dueño. Descargar la ROM de un juego que no compraste no se puede distribuir y en muchos países no se puede usar.

**Lo que sí es libre:**
- **Homebrew y juegos libres**: juegos hechos por la comunidad, gratis y legalmente distribuibles (itch.io tiene miles).
- **Tus propios volcados**: si tienes el juego físico y el cartucho, la copia personal depende del país; en algunos es legal, en otros no.
- **Juegos de código abierto**: muchos clásicos tienen remake libre (por ejemplo, clones de Doom/Quake con motores libres).

**Regla simple:** si el juego no es libre o no es tuyo, mejor comprarlo donde está a la venta.

---

## 4 · Juegos gratis sin virus, en orden de seguridad

1. **F-Droid** (solo open source).
2. **itch.io** (muchos gratis, sin anuncios).
3. **Play Store / Steam / GOG** (oficiales).
4. **Epic / Amazon Prime Gaming** (regalos oficiales cada semana).

**Y lo que se evita:** APKs de canales de Telegram que prometen «de pago, gratis». El ejemplo clásico: seis repos con el mismo `.exe` de 1.050.048 B publicado en 28 minutos por seis cuentas distintas. Seis nombres, un solo archivo. Eso no es un regalo: es el mismo binario repartido.

---

## 5 · Configurar un emulador (ejemplo con PPSSPP)

1. Instala el emulador de su web.
2. Abre la app y deja que cree su carpeta.
3. Copia tu ROM (si es tuya/legal) a la carpeta de juegos.
4. Si va lento, baja la resolución o el escalado, no subas «todos los filtros».
5. Guarda y prueba.

**Con Feynman:** es como configurar el reproductor de música: primero que suene, luego la calidad.

---

## 6 · Los mandos y la batería

- Muchos emuladores aceptan mando Bluetooth o USB.
- Subir todos los filtros a la vez calienta el teléfono y gasta batería: sube uno, prueba, y ves qué gana de verdad.

---

## 7 · Truco de confirmación: ¿este APK es del autor?

Antes de instalar un APK de un emulador:

```bash
aapt dump badging emulador.apk | head -3     # ¿el paquete es el oficial?
apksigner verify --print-certs emulador.apk  # ¿quién lo firmó?
```

Si el paquete no coincide con el oficial, o la firma es de otro autor, no es el original.

---

## 8 · Resumen

- Emulador: de su web oficial o F-Droid.
- ROM: solo libre o tuya.
- Juego «gratis de pago»: casi siempre no es el original.
- Mando y filtros: uno a uno, probando.

*💓 La Bandita informa. Lo que no se midió, aquí no se escribe.*

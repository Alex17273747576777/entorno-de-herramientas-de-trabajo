# Guía de La Bandita · Apéndice: herramientas open source que valen la pena

*Cada una con su porqué y con cómo se confirma que es open source. No es una lista de moda: es una lista de uso diario.*

---

## En el teléfono

| Herramienta | Para qué | Confirmación |
|---|---|---|
| **F-Droid** | Tienda de apps open source de Android | f-droid.org, app de código abierto |
| **Termux** | Terminal Linux en Android | github.com/termux, GPL |
| **AntiGem** | Este entorno: agentes, terminal, editor, navegador | github.com/antigem/antigem, GPL-3.0 |
| **Syncthing** | Sincronizar tus archivos entre tus aparatos, sin nube | syncthing.net, MPL-2.0 |
| **KeePassDX** | Guardar contraseñas cifradas, sin depender de un servidor | keepassdx.com, GPL |
| **Aegis** | Autenticación en dos pasos (códigos 2FA) | getaegis.app, GPL |
| **NewPipe** | Ver YouTube sin anuncios ni cuenta | newpipe.net, GPL |
| **RetroArch / PPSSPP** | Emuladores (ver la guía de juegos) | sus webs oficiales, GPL |

**Cómo lo confirmas tú:** abre la ficha en F-Droid o el repo de GitHub → lee `LICENSE` → comprueba que hay código real.

---

## Para aprender y trabajar

| Herramienta | Para qué |
|---|---|
| **git** | Guardar versiones de cualquier trabajo, no solo código |
| **python** | Empezar a programar con la sintaxis más clara |
| **ffmpeg** | Convertir, recortar y arreglar audio/video |
| **yt-dlp** | Descargar contenido que puedes descargar |
| **rg (ripgrep)** | Buscar texto en miles de archivos al instante |
| **nvim / vim** | Editar archivos en el terminal |
| **jq** | Leer y filtrar datos JSON |
| **sqlite3** | Bases de datos en un solo archivo |

Todas se instalan en Termux con `pkg install <nombre>`.

---

## En la computadora (si la tienes)

- **GIMP** (imágenes, GPL) · **Krita** (dibujo, GPL) · **Inkscape** (vectores, GPL)
- **Audacity** (audio, GPL) · **OBS Studio** (grabar pantalla, GPL-2)
- **Firefox** (navegador libre) · **LibreOffice** (oficina, MPL)
- **VS Code** (núcleo abierto, MIT; aviso: su tienda y algunos componentes de Microsoft no son libres) · **VSCodium** (la versión sin telemetría de Microsoft)

---

## Cómo elegir una herramienta (checklist)

1. ¿Tiene repo público y licencia? → si no, no es open source.
2. ¿La usa gente y tiene issues respondidos? → señal de vida.
3. ¿Pide permisos que no necesita? → desconfía.
4. ¿Funciona sin internet? → mejor.
5. ¿La puedes exportar/salir de ella con tus datos? → sino, te ata.

---

## Regla final

Una herramienta open source no es automáticamente buena, pero **es auditable**: alguien puede leer qué hace. Eso, en un teléfono que lleva tu vida, vale mucho.

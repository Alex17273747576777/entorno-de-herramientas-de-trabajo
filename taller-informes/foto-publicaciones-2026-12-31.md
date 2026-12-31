# Foto vigente de publicaciones La Bandita (M86) — 2026-12-31

- **Fecha de la foto:** 2026-12-31
- **Carpeta medida (lectura únicamente):** `/data/user/0/ai.antialp/files/home/projects/guia-bandita/publicaciones` (`~/projects/guia-bandita/publicaciones`)
- **Herramienta:** `taller-herramientas/generar-indice-publicaciones.py`, ejecutada desde una copia en `$TMPDIR/m86/` con un único cambio: la ruta de salida (en el original escribe `docs/INDICE-PUBLICACIONES-<hoy>.md` dentro de este repo). La copia escribe en `$TMPDIR/m86/INDICE-PUBLICACIONES-2026-12-31.md`. **No se escribió nada dentro de `guia-bandita`** (su `publicaciones/` solo se leyó) ni en `docs/` de este repo.
- **Validador usado por el generador:** `taller-rust/bin/validar_publicacion` (Rust), topes Meta 0–48.000 y pública/privada 50.000–84.000 caracteres.
- **Índice vigente contrastado:** `docs/INDICE-PUBLICACIONES-2026-12-27.md` (el más reciente; el de 2026-12-22 es idéntico salvo la línea de fecha, verificado línea a línea).
- **Medición independiente de apoyo:** recursiva (`rglob`) sobre los 62 ficheros reales: bytes, caracteres (`len(texto)` en UTF-8), líneas y SHA-256 completo por fichero. Salida intermedia en `$TMPDIR/m86/medicion-independiente.json` (no versionada; este informe es el registro).

## Totales (medición independiente, recursiva)

| Ámbito | Ficheros | Bytes | Caracteres |
|---|---:|---:|---:|
| Raíz de `publicaciones/` | 51 | 2,642,447 | 2,574,042 |
| `comentarios/` (subcarpeta) | 11 | 11,077 | 10,547 |
| **Total recursivo** | **62** | **2,653,524** | **2,584,589** |

## Resultado del generador (salida redirigida a `$TMPDIR`)

- 16 piezas · 48 ficheros de publicación contados por el generador · 0 comentarios fijados (según su propio conteo; ver discrepancia 3).
- Variantes VERDE: 47 · Variantes ROJO: 1 · Piezas todas VERDE: 15 · Piezas con alguna variante ROJO: 1 (la 06, por su variante META).
- Único fallo hoy: `06-canserbero-META.md` (47,576 car.) — C22: token con forma de dominio en versión Meta: www.allmusic.com. Verificado relanzando el validador sobre ese fichero (salida `ROJO`, exit 1).

## Estado por pieza: vigente (2026-12-27) frente a hoy (2026-12-31)

Caracteres y veredicto del validador según el generador. Solo cambia la pieza 06; las demás coinciden carácter a carácter con el índice vigente.

| # | Título | Pública (vigente → hoy) | Privada (vigente → hoy) | Meta (vigente → hoy) |
|---:|---|---|---|---|
| 01 | Empieza aquí | 52,596 VERDE | 52,113 VERDE | 47,793 VERDE |
| 02 | Aprender y construir | 52,508 VERDE | 52,656 VERDE | 44,814 VERDE |
| 03 | El ecosistema open source | 51,234 VERDE | 51,382 VERDE | 45,813 VERDE |
| 04 | Ayudar y entender lo que usas | 51,262 VERDE | 51,410 VERDE | 45,086 VERDE |
| 05 | Los fundamentos, explicados | 51,857 VERDE | 52,005 VERDE | 45,719 VERDE |
| 06 | Canserbero: la ficha dice esto, la música dice más | 27,784 ROJO → **78,825 VERDE** | 19,791 ROJO → **78,698 VERDE** | 19,662 VERDE → **47,576 ROJO** |
| 07 | Shizuku y OmniShizuku: el puente sin root, medido hoy | 50,738 VERDE | 50,886 VERDE | 45,682 VERDE |
| 08 | Datos y verdad: cómo no dejarse engañar por un número | 51,094 VERDE | 51,242 VERDE | 46,516 VERDE |
| 09 | Aprender a programar de verdad | 51,626 VERDE | 51,766 VERDE | 45,888 VERDE |
| 10 | El taller de la casa: herramientas que piensan | 51,393 VERDE | 51,541 VERDE | 46,844 VERDE |
| 11 | Sistemas y hardware: lo que tu teléfono hace por dentro | 51,631 VERDE | 51,739 VERDE | 45,989 VERDE |
| 12 | Tu biblioteca, para siempre | 51,136 VERDE | 51,276 VERDE | 47,444 VERDE |
| 13 | Extensiones y fuentes: el motor del contenido | 50,082 VERDE | 50,206 VERDE | 47,090 VERDE |
| 14 | Una lista literaria para el día a día | 50,062 VERDE | 50,177 VERDE | 46,803 VERDE |
| 15 | Grabar llamadas sin root: la app y la vara del consentimiento | 50,037 VERDE | 50,185 VERDE | 46,559 VERDE |
| 16 | Verificación de desarrolladores de Android: qué cambió de verdad | 50,008 VERDE | 50,148 VERDE | 36,195 VERDE |

## Discrepancias frente al índice vigente

1. **Pieza 06 entera reescrita después del índice vigente.** Sus tres ficheros tienen `mtime` 2026-12-29T16:44 (posterior a la medición del 2026-12-27):
   - Pública: 27,784 ROJO → **78,825 VERDE** (+51,041 caracteres).
   - Privada: 19,791 ROJO → **78,698 VERDE** (+58,907 caracteres).
   - Meta: 19,662 VERDE → **47,576 ROJO** (+27,914 caracteres, pero ahora falla la regla C22 por el token `www.allmusic.com`).
   - Resumen: el vigente decía 46 VERDE / 2 ROJO (ambos en la 06, por tamaño); hoy el generador dice 47 VERDE / 1 ROJO (la 06 META, por C22). El número de piezas «todas VERDE» no cambia (15), pero la causa del ROJO cambia por completo.
2. **El resto no ha cambiado.** Las piezas 01–05 y 07–16 tienen hoy exactamente los mismos caracteres y veredictos que en el índice del 2026-12-27 (contrastado fila a fila). Esto incluye que el índice 2026-12-27 y el de 2026-12-22 son idénticos salvo la fecha.
3. **El generador no ve 3 ficheros de publicación ni los comentarios (defecto preexistente, también en el vigente).** Hay dos tríos con número 14 en la raíz: `14-la-brujula-tranquila*` y `14-lista-literaria*`. El generador guarda por número y tipo (`piezas[n][tipo]`), así que el segundo trío sobrescribe al primero: por eso anuncia «48 ficheros» y «0 comentarios» cuando la medición independiente halla **51 ficheros en la raíz** y **11 ficheros en `comentarios/`** (que su `glob("*.md")` no recursivo tampoco visita). El trío invisible, validado individualmente hoy, está VERDE en sus tres variantes: pública 50,648 car., privada 50,723 car., META 47,341 car. (validador, exit 0 en los tres). El índice vigente ya tenía este mismo punto ciego (también muestra solo `lista-literaria` en la fila 14); no es un cambio de hoy, es una discrepancia entre lo que el índice afirma (48) y lo que hay (51 + 11).
4. **Conteo corregido de «qué hay» hoy:** 51 ficheros de publicación en raíz (17 tríos: 16 números, con el 14 duplicado) + 11 comentarios fijados en subcarpeta = 62 ficheros, 2,653,524 bytes, 2,584,589 caracteres en total.

> Nota de alcance: esta foto no integra ni corrige nada en `guia-bandita`; otra tarea trabaja allí. Si se quiere que el índice generado refleje los 51 ficheros, hay que corregir antes la clave del generador (número + slug) o renumerar el trío duplicado; eso es decisión del integrador.

## Tabla por fichero (medición independiente, 2026-12-31)

Bytes = tamaño en disco. Caracteres = `len(texto)` decodificado en UTF-8. SHA-256 completo del contenido binario.

| Fichero | Bytes | Caracteres | Líneas | SHA-256 |
|---|---:|---:|---:|---|
| `01-empezar-aqui-META.md` | 48,995 | 47,793 | 1,076 | `49529c5dc63802edbac7b1b56e222d572cf87aef71f57ff584ee6abbb281436d` |
| `01-empezar-aqui-PRIVADA.md` | 53,450 | 52,113 | 1,243 | `bfbb3195181499cfea0040b50402fc7af99d242de609f122d17fde1be7a7dbcb` |
| `01-empezar-aqui.md` | 53,929 | 52,596 | 1,240 | `5db9dd4b80fc7f2bb00fab3abbc350a21057079fe9c82586f2a4b43c5446a9c6` |
| `02-aprender-y-construir-META.md` | 46,066 | 44,814 | 1,256 | `dc6d136381b14403bdcf4040b883ff42ad0b54d58234fac80c90fd0bd2353c77` |
| `02-aprender-y-construir-PRIVADA.md` | 54,061 | 52,656 | 1,460 | `e68804bef6c511d3d4629d78709c029a3b09493312256ac3b0da9767337fdaa5` |
| `02-aprender-y-construir.md` | 53,909 | 52,508 | 1,457 | `9e1d5ea0fb1208bf6f3824daaaf3d25dd7b85a8682057394052293f3cafe0949` |
| `03-ecosistema-open-source-META.md` | 47,039 | 45,813 | 1,118 | `0441152ea47044124e6d601eaecf429ffa304341157af3caa2ed6b0078e26e92` |
| `03-ecosistema-open-source-PRIVADA.md` | 52,695 | 51,382 | 1,264 | `a7eec34acfc6b6c0fc766c386ee73718a2db746506ad602f8ab1d745c6dcc12b` |
| `03-ecosistema-open-source.md` | 52,543 | 51,234 | 1,261 | `24cb3d1eb453e14639a3d91107ecb87ea0c22e597bb80f712b38c6600df2ddf7` |
| `04-ayudar-y-entender-META.md` | 46,591 | 45,086 | 1,174 | `1fdeb61e1383c22e22e6206008df0ef5ec28be8a8e0550a0c04f51a6c2c60c9d` |
| `04-ayudar-y-entender-PRIVADA.md` | 53,047 | 51,410 | 1,363 | `a5bf97472a8f90da1bd41baf7b343ba9a882fdae6436fd9c12fb8cdd2d83487d` |
| `04-ayudar-y-entender.md` | 52,895 | 51,262 | 1,360 | `ae55310017774c822406c57fc63ae3c6209bbebb15066b441af82521974a3514` |
| `05-fundamentos-META.md` | 47,020 | 45,719 | 1,105 | `ab11aca6cccaf8367c40e6113731361d0e235ee6f19923e6d57c5f5bcfcd5fb1` |
| `05-fundamentos-PRIVADA.md` | 53,439 | 52,005 | 1,275 | `f6ddf7e6e393637b36da5300f58cf680ac7de6de715b5766189b7c3eba93690b` |
| `05-fundamentos.md` | 53,287 | 51,857 | 1,272 | `5729c39f8e1e5aedee1e272dfd12560eacfb7e68a9d7a3bde06faeabcabde8a8` |
| `06-canserbero-META.md` | 48,999 | 47,576 | 641 | `e72fdad668be14036c12dad3403ac872af58f01b3941a47d0aa724312a555f50` |
| `06-canserbero-PRIVADA.md` | 80,595 | 78,698 | 917 | `bdeda39be52cec1513af87e80a90e6882ae7f041e3093553b5aeb5620b0053e1` |
| `06-canserbero.md` | 80,718 | 78,825 | 914 | `e35753bb953dabd5ebea1ec729b172520d79980495f3e53b657f72e2a6e84c9c` |
| `07-shizuku-omnishizuku-META.md` | 46,786 | 45,682 | 995 | `805cc18c6b18f415ed368be2268cf4a00f6f90b6819f6e906ebc202d1dacc390` |
| `07-shizuku-omnishizuku-PRIVADA.md` | 52,134 | 50,886 | 1,144 | `1cb7637e0fed27dadc062bdf83579cbfe6512bc039c01ed749a27c3e94dd6054` |
| `07-shizuku-omnishizuku.md` | 51,982 | 50,738 | 1,141 | `59925dcee2fcefdd50391b2a2091982493e99d887e6670c9a91b45722134e5ed` |
| `08-datos-y-verdad-META.md` | 47,950 | 46,516 | 1,263 | `07f108e50c9e1c70a4e7af7bf38529e8d625185833ae3fd61ce6e6e0f303b504` |
| `08-datos-y-verdad-PRIVADA.md` | 52,792 | 51,242 | 1,391 | `f3cccd80dc9441311da384d8642d50d0ba18b7b16aec6247f6eaf207eaa30630` |
| `08-datos-y-verdad.md` | 52,640 | 51,094 | 1,388 | `81e75a65ddc60c32a37fa2ec46b654dbfbe18ff9107a8851f0dad31bd9c9f806` |
| `09-aprender-a-programar-META.md` | 46,920 | 45,888 | 1,394 | `a38c02700090616291d3369982abda28abe888a197c3d98d40bed3df01fb0b9f` |
| `09-aprender-a-programar-PRIVADA.md` | 52,913 | 51,766 | 1,570 | `32dd8220c1bad6b0d27cc7194a2dd91923ef06107c1e52d1dfac4c352f1eeebc` |
| `09-aprender-a-programar.md` | 52,769 | 51,626 | 1,567 | `4916945b1b1c5bc8c76512e44752d401f88e714d080c9a2cf1e5ef0748d7af7b` |
| `10-el-taller-de-la-casa-META.md` | 48,128 | 46,844 | 1,293 | `eb852a301ca5d78d089dce19de0b351ba4848d90c6eb3bd28e3f86391ab66ccf` |
| `10-el-taller-de-la-casa-PRIVADA.md` | 52,850 | 51,541 | 1,413 | `7395d8af5734b740871a6e9d1267754c1e72867823f5e262fcbeb6460b18c1fa` |
| `10-el-taller-de-la-casa.md` | 52,698 | 51,393 | 1,410 | `177e89ad0f349e7842669dfe0e80fd02a4189bda6153b3fbd2f1c2179e2ae0c7` |
| `11-sistemas-y-hardware-META.md` | 47,324 | 45,989 | 1,344 | `1223ad7d5f64506780c0cc7bb3eb46da1b4c5b3a9901024b4ae504414f72753f` |
| `11-sistemas-y-hardware-PRIVADA.md` | 53,178 | 51,739 | 1,518 | `b746aa859f1bf90eb6959998448cc91a91ad2b57857545b928bff02a595c04ce` |
| `11-sistemas-y-hardware.md` | 53,066 | 51,631 | 1,515 | `3c14eb85b6e46ce5cc2a00fffbc05c312f6b48b7de81f5dd0fbbc10b5a43e892` |
| `12-tu-biblioteca-META.md` | 48,533 | 47,444 | 1,332 | `258a4b72f8e902c53d8f8d61e8e7808c3e0ae6038f60b797883a892251387cc1` |
| `12-tu-biblioteca-PRIVADA.md` | 52,421 | 51,276 | 1,446 | `c6938bf07075302e0fe61e91cd5630263a35832457f2cb99bb90609465626c52` |
| `12-tu-biblioteca.md` | 52,277 | 51,136 | 1,443 | `48a0a032be6e37b22541698604fa4b5dc0606e88c2f3bc16f2830e61b611582b` |
| `13-extensiones-y-fuentes-META.md` | 48,305 | 47,090 | 1,346 | `f4c18b71359b1c3f2eabf994a3dd671b9038447b9b6776806da8d7907d2c685f` |
| `13-extensiones-y-fuentes-PRIVADA.md` | 51,434 | 50,206 | 1,399 | `fd54b27bf1af2ef7dc41bb2042edee2d970480f3e79df0675b9268b7e7681008` |
| `13-extensiones-y-fuentes.md` | 51,306 | 50,082 | 1,396 | `97070847ab449aac79d48a426d92e1edc0343c3f4b1bea0255e5845f4d332706` |
| `14-la-brujula-tranquila-META.md` | 48,718 | 47,341 | 860 | `e60aa8dd6a7c57ae33d194f25a370dc2b82932d97cd8beadd19c6626d20c7571` |
| `14-la-brujula-tranquila-PRIVADA.md` | 52,209 | 50,723 | 937 | `5a2bcf694ae660000220bb778d2ccb19efbbce4bf6009176650447ba9a3c03ab` |
| `14-la-brujula-tranquila.md` | 52,130 | 50,648 | 934 | `66b1aa059cc088dc75c5fe7bd184c3301dee9ad3eaec20958889824cf69864cc` |
| `14-lista-literaria-META.md` | 48,164 | 46,803 | 1,049 | `66000441eb2a7e64dc1f392ccdfd17b78816645bdc1fd8be7e17e891558402f4` |
| `14-lista-literaria-PRIVADA.md` | 51,634 | 50,177 | 1,121 | `6563bf8820bc1842471323f47e2bd9d46f10865f897c27ecb0591b7b6ad5a476` |
| `14-lista-literaria.md` | 51,515 | 50,062 | 1,118 | `93cc9e892f123c4b98812c89ccbb94615d908141ae6a7114150194c6b9909963` |
| `15-grabar-llamadas-META.md` | 47,866 | 46,559 | 1,321 | `8025786fdde71087c815c9108ea684cc87dd957f3aee1e26373ef6f2791c98cf` |
| `15-grabar-llamadas-PRIVADA.md` | 51,536 | 50,185 | 1,448 | `c011f4d4d64e45c71471947ebc6ffb2caba102dd4060c19875d965f2da18b951` |
| `15-grabar-llamadas.md` | 51,384 | 50,037 | 1,445 | `98c0de86f583ea60a4827c55d45af344594ea6736932d1e5f14727d185ea0171` |
| `16-verificacion-de-desarrolladores-META.md` | 37,063 | 36,195 | 905 | `246fcd1742c3f10d10f268079ec73784db9941a1e4c60e355a3ed48f6318a93e` |
| `16-verificacion-de-desarrolladores-PRIVADA.md` | 51,344 | 50,148 | 1,283 | `6eaf02bc0bb5ee03b3de6ff41837f26234763963d067444a407149540382fac6` |
| `16-verificacion-de-desarrolladores.md` | 51,200 | 50,008 | 1,280 | `bac61d757feec68b31c5c5458fa2aa4a8a69716f7c8289ea6d269ba99895ba55` |
| `comentarios/01-comentario-fijado.md` | 733 | 697 | 16 | `90a5169fc34f11effbb11462064c74ab41d85241bacbeb5c3260d73b02206d5d` |
| `comentarios/01-empezar-aqui-comentario-fijado.md` | 943 | 892 | 18 | `0069008322a2697d1c8db32dee3292fd491d582ae826aef61560c28b338edf08` |
| `comentarios/02-aprender-y-construir-comentario-fijado.md` | 1,060 | 1,011 | 17 | `67d945f45b1d3e3e7c4289721ea0506b90a57f710f348311dc78bc39613c4045` |
| `comentarios/02-comentario-fijado.md` | 833 | 793 | 16 | `511cf96ce1a02763975f7902c83a8ca4911c57be488e53d47f2c26cdb279b661` |
| `comentarios/03-comentario-fijado.md` | 915 | 874 | 16 | `c91bf7571f22c0a7e407c1806960233cfc21532462ac025837ca43b6b1f8941b` |
| `comentarios/03-ecosistema-open-source-comentario-fijado.md` | 1,061 | 1,020 | 17 | `1bbbe3e3be698b356f168542b7f652f2b0e85c7e050fdde6e0ef8f0051743b28` |
| `comentarios/04-ayudar-y-entender-comentario-fijado.md` | 1,103 | 1,056 | 16 | `24cda236041d66d792d05376f1f5005cb42ade0b3377877afa73e094bd03e3fc` |
| `comentarios/04-comentario-fijado.md` | 927 | 878 | 16 | `ced43aa102d594d8d224d11c55529a894c3fa1bd62de1c4bdf76e2d7609815e6` |
| `comentarios/05-comentario-fijado.md` | 912 | 870 | 16 | `bccb76b0cb398c0cdb762f071cf10a748c58c1b289c3c3947f504ce0e8a9b0c1` |
| `comentarios/05-fundamentos-comentario-fijado.md` | 1,097 | 1,052 | 17 | `3c3ef7aedf194dae9a52bc3c49731a488ab987603b3ec826228c2665195f7387` |
| `comentarios/06-comentario-fijado.md` | 1,493 | 1,404 | 29 | `a265468b12d932fbe8e7e0d90725d4de23259487aa71cf14117d9b12dc2ef5ba` |

## Cómo se reproduce (sin tocar el origen)

```bash
# copia del generador con la salida redirigida a $TMPDIR (único cambio: la línea `salida =`);
# el original escribe en docs/INDICE-PUBLICACIONES-<hoy>.md de este repo y tampoco escribe en guia-bandita.
python3 "$TMPDIR/m86/generar-indice-publicaciones.py"   # lee ~/projects/guia-bandita/publicaciones (solo lectura)
```

La medición independiente es un `rglob("*")` con `read_bytes()` + decodificación UTF-8 por fichero (bytes, `len(texto)`, líneas y `hashlib.sha256`), sin escribir en la carpeta medida.

# Cierre de verificación y reconstrucción (bloque 5) — 2027-01-01

> Informe final de la misión de verificación personal ordenada tras el
> cierre de pendientes: comprobar que cada publicación vigente de La
> Bandita Archivo (`la-bandita-archivo`) está bien hecha, verificar la
> organización de ambos repositorios y continuar las reconstrucciones de
> piezas viejas según lo acordado, sin accionar a ciegas. Builds
> personales de Jarvis (norma del dueño del 2027-01-01 07:50); ninguna
> publicación vigente fue modificada por la verificación.

## 1 · Contexto completo reconstruido antes de accionar

Fuente del acuerdo: `taller-informes/reconstruccion-viejas-mapa-2026-12-31.md`
en La Bandita Archivo (corpus de 367 temas viejos: 5 CON EQUIVALENTE,
157 PARCIALES, 205 SIN EQUIVALENTE) y los informes de reconstrucción ya
cerrados. Reconstruidos y descontados en las actas previas: piloto →
pieza 18 (1 SIN), bloque 1 → pieza 19 (12), bloque 2 → pieza 20 (15),
bloque 3 → pieza 21 (12) y bloque 4 → pieza 22 (15); **saldo verificado
150 SIN / 157 PARCIALES / 5 CON**. La propuesta cerrada del bloque 4 para
el siguiente paso era la biblioteca propia fuera del teléfono (pieza 26),
con la reclasificación de variantes de plataforma genealógicas como
previa de bajo coste y, como segunda opción, el bloque de descarga,
torrents y red/privacidad propuesto en el bloque 3.

## 2 · Verificación publicación por publicación

Informe archivado en La Bandita Archivo:
`taller-informes/VERIFICACION-PUBLICACIONES-2027-01-01.md`, commit
`420acdd71a586bc7a6e22a17fe819d29c9855139`, sincronizado a GitHub y
GitLab (HEADs remotos igualados tras el push).

- Ámbito: 118 ficheros `.md` de `publicaciones/` y de la copia importada
  `guia-bandita/publicaciones/`.
- Validador oficial de la casa ejecutado por Jarvis fichero a fichero:
  **39/39 META en verde** con `--minimo 0 --maximo 48000` y **79/79
  pública/PRIVADA en verde** con los valores por defecto de la casa
  (50000–84000). Ninguna fuera de rango.
- Firma textual exacta: 1 aparición en los 118. Nomenclatura limpia,
  0 hashes duplicados, inventario por número sin anomalías nuevas (la 16
  conserva su excepción asentada de solo pública en raíz).
- La compuerta actual (`tools/manual_gate.py`) marca ROJO en las 79
  pública/PRIVADA por criterios de formato endurecidos tras su escritura
  (M10 77, M13 77, M08 73, M01/M03 65, M07 64, M02 57, M11 14, M15 4,
  M06 4, M04 2). Constatado con evidencia y **sin reescribir la serie a
  ciegas**: armonizarlas no estaba acordado en ninguna acta. Las piezas
  nuevas se construyen cumpliendo ambas puertas desde la primera línea.

**Conclusión:** cada publicación vigente está bien hecha según el
contrato de validación de la serie.

## 3 · Organización de repositorios

- `la-bandita-archivo`: limpio; HEAD local = `github` = `gitlab` por
  `ls-remote` (verificado al inicio de la misión en `2aae03296` y tras
  cada commit posterior). 20390 ficheros versionados al verificar;
  `publicaciones/` 71 entradas, copia importada 49, `docs/envios/` 268.
- `entorno-de-herramientas-de-trabajo`: limpio; HEAD local = `origin` =
  `gitlab` (`c03bb08` al abrir la misión).
- Docs vivos consistentes con los cierres hasta el paso 12; la única
  discrepancia viva sigue siendo la purga de GitLab del repo remoto
  histórico `guia-bandita`, ya constatada como impedimento exacto del
  entorno en el informe de cierre de pendientes (§5 de aquel informe).

## 4 · Reconstrucción ejecutada: bloque 5, pieza 26

Pieza: **Biblioteca propia fuera del teléfono: lectores de escritorio,
servidores de libros y mesa de trabajo**, en tres variantes construidas
personalmente por Jarvis desde las filas viejas del mapa y con
verificación fresca de los 24 repositorios el 2027-01-01 (versión, push,
licencia, estrellas, archivado y descripción literal por la API pública;
sin instalar ni ejecutar programa alguno).

| Variante | Caracteres | SHA-256 | Puertas de Jarvis |
|---|---:|---|---|
| Pública | 51619 | `374d20fa247b814267e47e5eb413426581032db1b030a6897b4a0ca38c8de0e8` | Validador oficial VERDE · manual_gate VERDE (17/17) |
| META | 46366 | `e8387615fa10f88f62f444c2a6ac11289f506b2f984c7f21d14fb1ac776e2ada` | Validador oficial VERDE (≤48000), 0 dominios/URLs |
| PRIVADA | 56751 | `00d770a5116922d930e227aedd79cd9463bd339e9707a89818c1ffadbcf44a37` | Validador oficial VERDE · manual_gate VERDE (17/17) |

Acta del bloque: `la-bandita-archivo/taller-informes/reconstruccion-bloque5-pieza26-2027-01-01.md`.
Representa 8 filas viejas del mapa (El estudio, La bodega, La lectura en
tres pantallas, La mesa de trabajo, Libros, Los libros, La última puerta
del catálogo y Las puertas del lector), con control de solape contra las
piezas 01–25 y exclusiones declaradas (KOReader, Jellyfin/Immich,
Suwayomi/LANraragi ya tratados en su papel). Por honestidad contable no
se descuentan del saldo SIN hasta cubrir fila a fila sus repos restantes:
el saldo nominal permanece en 150 y queda registrado así en el acta.

Commit en La Bandita Archivo:
`0f7e08b1fd81364edc3451cfe01fd4031a3684c1` («Bloque 5 pieza 26»), con las
tres variantes, el acta y las líneas fechadas en `README.md` y
`CHANGELOG.md`; pusheado a `github` y `gitlab` con `ls-remote` de ambos
igualados al HEAD local y árbol limpio.

## 5 · Continuidad acordada (sin accionar a ciegas)

Quedan dos caminos ya razonados en las actas, a elegir por orden del
dueño o por la siguiente misión:

1. **Pieza 27 — descarga, torrents y red/privacidad en Android**, segunda
   opción propuesta ya en el bloque 3.
2. **Bloque de foto y servidores generales** de las hornadas del mapa
   (L296/L298), con control de solape contra las piezas 19 y 21.

En ambos casos el procedimiento queda fijado por esta misión: acta de
alcance con filas exactas del mapa, verificación fresca de cada repo,
build personal con ambas puertas desde la primera línea y commit
sincronizado solo tras la evidencia pieza a pieza. Las variantes de
plataforma genealógicas pendientes de reclasificación se tratan como
previa de bajo coste dentro del acta del bloque que las toque, nunca como
descuento silencioso.

## 6 · Resumen de cierre

| Frente | Estado verificado |
|---|---|
| Publicaciones vigentes | 118/118 en verde con el contrato de la serie; divergencia de la compuerta actual constatada sin reescritura |
| Organización de repos | Ambos limpios y con HEAD = GH = GL tras cada cierre de esta cadena |
| Contexto de reconstrucciones | Mapa y bloques 1–4 reconstruidos con fuentes exactas; saldo SIN 150 |
| Bloque 5 / pieza 26 | Completa en 3 variantes, doble puerta en verde donde aplica, sincronizada (`0f7e08b1f`) |
| Siguiente paso | Pieza 27 (descarga/red/privacidad) o bloque de foto/servidores, con acta de alcance previa |

Ningún valor de secreto se reproduce en este informe ni en los de esta
cadena (escaneos de patrones: 0). Los tokens citados en el chat anterior
y la clave de OpenRouter siguen bajo la decisión cerrada del dueño del
2027-01-01 07:41, sin cambios por esta misión.

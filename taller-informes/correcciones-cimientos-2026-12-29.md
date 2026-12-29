# Correcciones y cimientos — 2026-12-29

> Informe de la tarea «Correcciones, deduplicados seguros y fortalecimiento de cimientos» (2026-12-29).
> Ámbito: `docs/POLITICA-DE-ALMACENAMIENTO.md`, correcciones mínimas justificadas en `.md` y este informe.
> Fuera de ámbito (sin tocar): lotes C/D/H/Orden y piloto; de ellos solo se hacen referencias de lectura.
> Foto de la auditoría: 2026-12-29 ~18:12 (-04:00), sobre el árbol en `main` (HEAD `b373450` al empezar).

## 1. Política de almacenamiento actualizada

- `docs/POLITICA-DE-ALMACENAMIENTO.md:114-147` — sección nueva «Decisión permanente del 2026-12-29: siempre GitHub + GitLab, nunca solo local»:
  siempre los dos remotos (`origin` GitHub y `gitlab` GitLab, URLs limpias ya verificadas con `git remote -v`);
  commit + push a ambos, o registro en un *issue* si aún no es commiteable, nunca solo local;
  sin force-push; escaneo de secretos antes de publicar (0 credenciales reales, §6);
  verificación posterior con `ls-remote` de ambos remotos contra el `HEAD` local, reportando los tres hashes.
- La parte del token queda **intacta**: el `git diff` de la política es solo la sección añadida al final;
  las líneas históricas sobre el archivo del token y el *credential helper* no se cambian y no se mueve
  ninguna credencial. La propia sección nueva lo declara (punto 6): la política cita la ruta histórica
  de ese archivo tal cual estaba escrita el 8 de noviembre.

## 2. Auditoría de entregables de hoy

Universo auditado (foto ~18:12): **14** ficheros `taller-informes/*2026-12-29*.md` en el nivel superior,
incluido este informe — el esqueleto inicial decía 11; durante la auditoría aparecieron
`pendientes-maestro-2026-12-29.md` y ya estaba en árbol `auditoria-issues-2026-12-29.md`.
Reparto: 8 editables auditados en profundidad (`appteka-oss-filtrado`, `clasificacion-candidatos-verificacion`,
`diagnostico-kotlin`, `feed-arquitectura-E`, `kototoro-issues-propuesta`, `kototoro-issues-publicados`,
`pieza06-unificada`, `verificacion-contexto`), 3 prohibidas de solo lectura (`feed-piloto-F-revision`,
`lotes-C-H-exactos`, `lote-h-informe-cierre-…-BORRADOR`), 2 esqueletos de tareas paralelas en solo lectura
(`auditoria-issues`, `pendientes-maestro`; no rellenados ni commiteados aquí: su ámbito exclusivo es suyo)
y este informe. Como referencia de solo lectura, `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`.
Método: script de auditoría en `$TMPDIR` (enlaces Markdown locales, citas `archivo:línea` resueltas contra
el repo y contra los clones hermanos en `~/projects`, palabras repetidas y puntuación/tipografía objetiva),
más hashes SHA-256 (§4) y lectura de las líneas candidatas.

**Enlaces locales: 0 rotos.** Ningún enlace Markdown a ruta local apunta a una ruta inexistente
(todos los enlaces de los informes son `https://…` o el ancla interna). Las rutas entre backticks que hoy
no existen son copias temporales ya eliminadas por la propia tarea que las documenta o fuentes externas
históricas (§5), no enlaces vivos del repo.

**Citas `archivo:línea` dentro del repo: 0 fuera de rango.** Verificadas, entre otras:
`diagnostico-kotlin:13` (`taller-herramientas/retomar.sh:24`, 79 líneas; el contenido citado —redirigir
la salida del portero al log— coincide), `diagnostico-kotlin:37`
(`taller-herramientas/portero-taller.py:104-107` y `taller-rust/portero-taller.rs:171`, contenidos
coincidentes), `feed-arquitectura-E:16,113,342`
(`docs/ESPECIFICACION-FEED-SHINKU-2026-12-21.md`, 313 líneas), y las citas por basename sin directorio
que resuelven sin ambigüedad dentro del lote: las líneas 3, 6, 7, 8, 10 de
`taller-informes/lote-c-d-e-f-2026-12-29/PILOTO.md` (10 líneas) citadas en
`feed-piloto-F-revision:36-40,61,99` y `lotes-C-H-exactos:294,297`;
las líneas 3, 5, 30 de `taller-informes/lote-c-d-e-f-2026-12-29/registro_errores.md` (35 líneas) citadas en
`lote-h-…:38,141,512,606` y `lotes-C-H-exactos:52,91`; y la línea 29 de
`taller-informes/lote-c-d-e-f-2026-12-29/MATRIZ-COBERTURA-12x9.md` (31 líneas) citada en `lote-h-…:527`.
Las ~100 citas a ficheros de clones externos (ShinKu, Kototoro, Kotatsu, AniZen) no son citas *del repo*:
no se reescriben; sí se comprobaron por muestreo en los clones hermanos y cuadran
(`~/projects/AniZen/README.md` 153 líneas ⊇ `:62-65`; `Hyoukan/README.md` 214 ⊇ `:66`; `Yakuyomi/README.md` 257 ⊇ `:124`).

**Tipografía objetiva en prosa propia: 0 casos.** Palabras repetidas: solo «Man Man» en
`appteka-oss-filtrado:1094`, que es el nombre de una app censada. La puntuación rara del censo de Appteka
(p. ej. `:93`, `:197`, `:210`, `:629`, `:992`) está dentro de descripciones de repositorios ajenos
transcritas tal cual: son datos citados, no prosa propia, y no se «corrigen» (§5).

## 3. Correcciones aplicadas (archivo:línea)

1. `docs/POLITICA-DE-ALMACENAMIENTO.md:114-147` — sección permanente nueva (§1 de este informe). Único cambio
   en ese fichero: el `diff` no toca ninguna línea anterior.
2. `taller-informes/verificacion-contexto-2026-12-29.md:179` — error documental objetivo: decía
   `$TMPDIR=/…/usr/tmp/clasificar_candidatos.py` asignando la ruta del *fichero* a `$TMPDIR`, que es el
   *directorio*. Ahora: «en `/…/usr/tmp/clasificar_candidatos.py` (`$TMPDIR` es ese directorio)».
   Verificado en disco: el fichero existe, 4354 bytes, 23-dic, tal como afirmaba la fila.
3. `taller-informes/correcciones-cimientos-2026-12-29.md` — este informe: el esqueleto de 29 líneas con
   cuerpos «SD — en redacción» queda rellenado; el conteo de auditados se actualiza a la foto real (14).

Ninguna otra corrección: no se ha encontrado ningún otro enlace local roto, ninguna cita del repo con la
línea fuera de rango ni ninguna errata objetiva en prosa propia que corregir sin reescribir historia.

## 4. Duplicados por hash

- **Ámbito estricto** (`taller-informes/*2026-12-29*.md`, 14, contra `docs/*2026-12-29*.md`, 3:
  `ORDEN-V2.1-RECONSTRUIDA`, `REPORTE-ESTADO-LOTES`, `SEGUIMIENTO-Y-CIERRE`): SHA-256 de los 17, **0 grupos duplicados**.
- **Ampliado a la subcarpeta del lote B** (`taller-informes/censos-2026-12-29/`, 10 ficheros): **1 grupo duplicado exacto** —
  `taller-informes/appteka-oss-filtrado-2026-12-29.md` ≡ `taller-informes/censos-2026-12-29/censo_appteka.md`
  (mismo SHA-256 `1d5f5ea70b4c…`, 229425 bytes, 1120 líneas; ambos añadidos en el mismo commit `632c341`).
  **No se borra ninguno**: el canónico no es claro — el set de censos espera sus 10 ficheros y el informe
  con nombre propio es a la vez la pieza standalone referenciable — así que, ante la duda, queda listado
  aquí para decisión del dueño, sin tocar.

## 5. Hallazgos sin corregir (foto de su momento / prohibidos / dudosos)

- **Prohibidos por la tarea, intactos** (ni editados ni commiteados aquí): `lote-h-informe-cierre-2026-12-29-BORRADOR.md`
  (ya venía modificado por la tarea paralela que lo está editando —`git status` lo muestra `M` con 1 inserción—;
  se deja tal cual), `lotes-C-H-exactos-2026-12-29.md`, `feed-piloto-F-revision-2026-12-29.md` y, como solo lectura,
  `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`. Sus citas del repo se comprobaron válidas (§2): no hay nada que corregir.
- **Esqueletos de tareas paralelas, intactos y sin commitear**: `auditoria-issues-2026-12-29.md` (44 líneas, todo `SD`
  pendiente de `gh`) y `pendientes-maestro-2026-12-29.md` (27 líneas, aparecido durante esta auditoría,
  «alcance exclusivo: este archivo»). Rellenarlos aquí pisaría a sus tareas dueñas.
- **`appteka-oss-filtrado:3` y `:1118`**: la fuente se cita como `orion-catalogo-audit` (`datos/appteka-open-source.json`),
  proyecto externo no presente en este repo ni en `~/projects` (buscado, sin resultados). Es la declaración de
  origen histórica del censo; anotado, no reescrito.
- **`pieza06-unificada:87-105`**: rutas absolutas a copias en `$TMPDIR` y en `la-bandita-archivo` que hoy no existen
  porque la propia unificación las eliminó, como el informe documenta. Foto de su momento; no se reescribe.
- **`clasificacion-candidatos-verificacion:34-35`**: el inline code con la lista de campos se abre en una línea y
  se cierra en la siguiente. Markdown lo renderiza como un solo span; no es un error objetivo y no se toca.
- **Originales en `~/.antigem/uploads`**: solo se comprobó existencia por `stat` de la ruta citada en
  `verificacion-contexto:4`; no se han modificado.

## 6. Validación y sincronización en nube

- **Escaneo de secretos**: sobre los tres ficheros de este commit, búsqueda de credenciales con forma real
  (tokens de proveedor con su cuerpo, claves privadas y claves de nube): **0 credenciales reales**.
  Las menciones textuales históricas de patrones en `POLITICA…:47,102` (ejemplo con puntos suspensivos y
  lista de patrones a cazar) no son credenciales y quedan intactas por la instrucción de no tocar esa parte;
  el escaneo de este commit no añade ningún literal de patrón nuevo (este informe los describe sin reproducirlos).
- **Commit solo de mis archivos** (sin force-push): `docs/POLITICA-DE-ALMACENAMIENTO.md`,
  `taller-informes/verificacion-contexto-2026-12-29.md:179` (una línea) y este informe.
  Quedan fuera, intactos en el árbol: el borrador H modificado por la tarea paralela y los dos esqueletos
  ajenos sin trackear. Ningún fichero de Orden/C/D/H/piloto entra en este commit.
- **Push a GitHub (`origin`) y GitLab (`gitlab`)** de `main`, y verificación `ls-remote` de ambos remotos
  contra el `HEAD` local: los tres hashes (local = GitHub = GitLab) se reportan en el mensaje de entrega
  de esta tarea, porque el hash del commit que contiene este informe solo existe una vez creado.
- Re-auditoría tras los cambios: mismo script de §2 sobre el árbol ya editado (los enlaces locales siguen
  en 0 rotos; las citas del repo siguen en rango); el `diff` confirma que la política solo crece al final
  y que la corrección de `verificacion:179` es de una línea.

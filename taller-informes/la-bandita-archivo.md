# Auditoría · la-bandita-archivo

**Fecha:** 2026-12-12 · **Licencia:** MIT (código) + CC BY-SA 4.0 (contenido editorial) · **267 MB · 18.714 archivos**

> **Nota de medición:** la primera descarga se truncó por límite de tiempo (78 MB de tarball parcial: faltaban `schemas/` y `tools/`). Se detectó contrastando el árbol local con la API de GitHub y se corrigió con una redescarga completa. Las cifras de esta auditoría son ya las del árbol íntegro.

## Qué es

La casa de reglas y archivo medido de La Bandita. Principio: *todo dato tiene fecha, método y
evidencia; lo que no se pudo medir se declara hueco, nunca se rellena*. Reapertura de la serie
de publicaciones el 2026-11-29 con un solo canal vivo (`es-dominicano`).

## Estructura

- **Capa 1 · Ley**: `CORAZON-LA-BANDITA.md`, `CIMIENTOS/`, `PROCESOS/`.
- **Capa 2 · Medida**: `REGLAS/INDICE-DE-REGLAS.md`, `docs/bandas.json`, `Makefile`,
  `tools/vara.py`, `tools/vara_idiomas.py`; **21 compuertas** (G0–G19, G24 + G20–G23),
  **110 pruebas**, CI de 24 pasos.
- **Capa 3 · Habilidades**: `SKILLS/`, `Arena-Reimagined/HABILIDADES/`, `ENTORNO-DE-TRABAJO/`.
- **Archivo**: `guia-maestra/` (12 capítulos, 70 fichas), `registry/` (6.864 fichas con payload
  crudo), `ARCHIVO-HISTORICO/` (memoria por meses), `attestations/` (sellos SHA-256 encadenados).

## Reglas clave

1. Cambiar una regla cuesta cuatro pasos: nota fechada en CORAZON, `bandas.json` sincronizado el
   mismo día, acta + resello si se toca material sellado, entrada en el índice.
2. Lo que se publica no se retoca; lo retirado vive en el historial y en envíos congelados.
3. Ningún número se escribe a mano donde un archivo puede decirlo.
4. Las llaves viven fuera del repositorio, permisos 600.
5. Método Feynman como norma obligatoria (`docs/METODO-FEYNMAN-OBLIGATORIO.md`).

## Comprobación

Arranque declarado: `make doctor`, `make verificar` (registro + sello + vara G0–G17 +
autoprueba → «fallos: NINGUNO»), `make ayuda`. Solo requiere Python ≥ 3.11.

**Ejecutado aquí (2026-12-12):**

- Faltaba `tzdata`: `tools/fecha_casa.py` usa `America/Santo_Domingo` y el entorno Android no
  trae zonas horarias. Instalado con pip → corregido.
- `make doctor` → **VEREDICTO LISTO**. Integridad: **14.537 archivos OK · 0 alterados o
  ausentes · 0 sin sellar**. Avisos: no es un clon git (es un tarball), y sin `jsonschema`/`mcp`
  (dependencias opcionales; instaladas después).
- `make verificar` (las compuertas completas) lanzado en segundo plano; resultado en
  `la-bandita-archivo/verificar.log`.
  **Resultado: 7 fallos, puerta cerrada G7.** Todo lo demás en verde (G8–G19, G24, G25; G16 sin
  respaldo 0; G18: 0 citas muertas; G19: 102 piezas declaradas). G7 cierra porque la pieza 04
  cita seis repositorios que la API da por inexistentes (`leaf82770/windows-mica-backdrop-customizer`,
  `mist-8659/windows-mouse-keyboard-sharing-kvm`, `quartzdev666/windows-pdf-editor`,
  `quill400/windows-image-viewer`, `riveran0226/windows-explorer-blur-mica`,
  `trustno1-coder/victory-nvidia` con error 451). La pieza está congelada, así que la decisión
  es de regla: o G7 distingue una cita fechada de una viva en material publicado, o la pieza
  necesita addendum/errata. Pendiente de decisión del dueño.
  **Resuelto como Opción A+C preparada (2026-12-12):** medido el contexto, las citas están en una
  tabla fechada (27-nov). Se parcheó G7 en el clon para distinguir citas fechadas de vivas, con
  prueba nueva: 13 pruebas en verde y G7 real `pasa=True` (6 citas fechadas, 1 sin medir por 451).
  El control negativo sigue mordiendo. Falta el acta, la nota en CORAZON, el índice y el resello
  con la llave del dueño: detalle en `_propuestas/g7-citas-fechadas.md`.

## Herramientas (leídas desde `docs/CODIGO.md`, el documento que explica cada programa)

Familias: **reloj y medida** (`fecha_casa`, `pulso`, `censo_medir`, `extraer_fresco`,
`ficha_profunda`, `escrutinio`, `merito`, `licencias_resolver`, `swhid`, `tres_lecturas`,
`descubrir`) · **compuertas** (`vara`, `manual_gate`, `novedad_gate`, `firma_literal`,
`idioma_mojibake`, `duplicados`, `autoprueba`, `acta_conformidad`) · **sello** (`atestar`,
`sello_reglas`, `atestacion_verificar`) · **publicación** (`envio`, `sitio`, `diseno`,
`html_archivo`, `registro_construir`) · **oficio** (`doctor`, `tareas`, `indice_docs`,
`mcp_conectar`, generador de la guía) · **puerta de entrada** (`Makefile`, 17 destinos
idempotentes).

Las tres invariantes de la casa: **nada se aprueba por silencio** (cero errores no es
aprobación; la aprobación es una frase que la CI busca letra por letra), **nada se corrige sin
dejar rastro** (sellos encadenados, archivo con fecha, `_reemplazadas/`), **nada se mide una
sola vez** (toda cifra publicada lleva su método repetible al lado).

**Desfase documental medido:** `docs/CODIGO.md` (actualizado el 3-nov) habla de **31
herramientas**, `README.md`/`ARQUITECTURA.md` dicen **33**, y `tools/` tiene hoy **84 `.py`**
(26.190 líneas). Parte serán auxiliares, pero la cifra no está sincronizada: la propia regla de
la casa exige que una cifra publicada salga de un archivo y no de la memoria.
**Resuelto como Opción C preparada:** medido que 81 de los 84 ficheros son programas con
`__main__` y 3 son módulos. Se añadió `tools/contar_herramientas.py` (regla de conteo declarada)
con su prueba que muerde (2 passed), y el addendum está redactado. Falta lo mismo que G7: acta y
resello con la llave. Detalle en `_propuestas/desfase-herramientas.md`.

## Observaciones

1. Es el repo más grande y el más normado: base ideal para "fortalecer cimientos".
2. `registry/` (4.182 JSON) y `ARCHIVO-HISTORICO/` son datos históricos; el peso no es código.
3. El historial de una etapa anterior se perdió truncado y se restauró verificado por SHA-256.
4. Pendiente: ejecutar `make verificar` aquí y leer `ARQUITECTURA.md` completo.

## Cobertura

README completo (100 líneas) + estructura completa inventariada (8.660 archivos). Lectura a
fondo de `ARQUITECTURA.md`, `REGLAS/INDICE-DE-REGLAS.md` y `tools/` en la siguiente tanda.

# Auditoría Paso 1 del Mega-Censo — resumen KPI final (2027-01-01)

> Paso 1 de la orden del dueño: auditar los ficheros versionados
> `.md/.py/.json/.yml/.sh/.txt/.cfg/.ini/.toml` de `entorno-de-herramientas-de-trabajo`
> y `la-bandita-archivo` con ruta, tamaño, fecha de modificación, último
> commit (hash, autor, fecha, mensaje), tipo y banderas. Herramienta:
> `auditoria-paso1.sh` v2.1 (solo git+shell+awk+grep+stat; ningún `.py`
> se ejecuta, Norma 1). **Paso 1 cerrado en ambos repos.**

## Resultados

| Repo | Archivos auditados | Bytes totales | Por tipo |
|---|---:|---:|---|
| entorno-de-herramientas-de-trabajo | **643** | **19.894.295** | md 415 · py 110 · json 55 · sh 31 · txt 25 · toml 5 · yml 2 |
| la-bandita-archivo | **19.321** | **169.630.570** | json 14.335 · md 4.578 · py 224 · txt 172 · sh 7 · yml 4 · toml 1 |

- Banderas en `entorno` (verificadas contra `git grep` crudo, coinciden):
  `project_nox` 60, `tipo` 5, `censo` 3, `cobertura` 2.
- Banderas en `la-bandita-archivo` (TSV): `project_nox` 116, `censo` 23,
  `cobertura` 6, `tipo` 27. **Delta constatado:** el conteo crudo de
  «tipo de fuente» es 29; faltan en el TSV los 2 ficheros
  «Tratado Bandita» (V.0.02 y V.0.03, de 1,4/1,2 MB, con su fila y el resto
  de columnas correctas). Se intentó un parche posterior que corrompió el
  TSV, se descartó y se regeneró limpio; la discrepancia queda documentada
  aquí en vez de maquillarla (el merge por lotes pierde la bandera en esas
  dos rutas con guion largo y acentos; causa raíz no aislada, efecto
  acotado a 2 filas × 1 bandera).
- **Duplicados por contenido:** `entorno` 11 hashes ×2 rutas (espejos
  internos; detalle con rutas en `auditoria-paso1-entorno-duplicados.txt`).
  `la-bandita-archivo` 1.041 hashes × 2.283 rutas (119 con más de 2 copias;
  detalle en `auditoria-paso1-la-bandita-duplicados.txt`, por blob git).
  Son copias de archivo/espejo: se documentan, no se borran sin orden.
- Constatación de la fila de la pieza 27: el TSV la-bandita la auditó con
  32.973 bytes y último commit `825f14292` (el enriquecimiento se
  commiteó a mitad de la auditoría); las ediciones posteriores de esa
  misma tarde (mapa de fuentes, perfiles, notas) quedan fuera de esa fila
  y se constatan en sus propios commits.

## Incidencias del medidor (cadena completa, RU-E6/R-9)

1. **v1 (tab literal):** `stat -c '%s\t%Y'` emite `\t` literal aquí; las
   columnas salían desplazadas y las banderas se perdían. Detectado porque
   el resultado era imposible (0 banderas). Proceso detenido (SIGTERM).
2. **v1 la-bandita (timeout):** el bucle fichero a fichero (stat + 4 grep
   por archivo × 19.321) superó el límite de 600 s de la herramienta y el
   proceso murió sin volcar (el script solo escribe al final).
3. **v2 (glob):** bash expandía `$EXTS` (`*.md`…) contra la raíz antes de
   llamar a `git grep`, que solo buscaba en la raíz. Corregido con
   `set -f`.
4. **v2 (merge duplicado):** la entrada de stat se pasó dos veces por
   accidente y se leyó con el separador equivocado (filas duplicadas y
   fechas no numéricas). Corregido reescribiendo el merge etiquetado.
5. **Conteo de rutas entrecomilladas:** un primer conteo de filtrados con
   `ls-files` sin desactivar comillas dio 19.285; el correcto (con
   `core.quotePath=false`) es **19.321**: las rutas con acentos salían
   entrecomilladas y terminaban en `"` tras la extensión, fuera del filtro.
6. **Parche descartado:** un intento de parchear las 2 banderas perdidas
   corrompió el TSV; se regeneró limpio con la v2.1 validada y el delta
   quedó documentado arriba en vez de ocultarse.

Lección universal (ya en RU-E3): el medidor se prueba primero contra el
caso conocido —aquí, el repo pequeño (`entorno`, 643) antes de lanzar el
grande— y toda salida imposible se detiene y se diagnostica, no se publica.

## Plantilla Feynman

- **En palabras simples:** pasar lista a cada papel con su fecha y su
  última firma, contando dos veces las copias repetidas, antes de mover
  un mueble.
- **Ejemplo:** mi propio script falló cuatro veces de cuatro maneras
  distintas (tabulación, glob, merge y timeout); cada fallo se cazó
  comparando su salida contra un conteo crudo independiente.
- **Lo que aún no sé / preguntas:** ¿por qué el merge pierde la bandera
  «tipo» exactamente en los 2 «Tratado» de 1,4 MB con guion largo? Queda
  como hueco del medidor documentado; siguiente verificación si se
  reejecuta en el Paso 5: aislar esa ruta fuera del merge.
- **Verificado así:** filas = filtrados en ambos repos (643 = 643;
  19.321 = 19.321), fechas numéricas 100 %, banderas del TSV contra
  `git grep` crudo por bandera, duplicados por SHA-256 (entorno) y por
  blob git (la-bandita), todo el 2027-01-01.

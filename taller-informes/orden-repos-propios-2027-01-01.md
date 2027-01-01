# Orden de los repositorios propios — acta (2027-01-01)

> Ejecutado personalmente por la manager, sin subagentes, por orden del
> dueño (~13:41 AST): terminar la 27, ordenar los repos propios y aplicar
> enriquecimiento verdadero por lista. Esta acta cubre el segundo punto
> sobre los dos repos propios con espejo GitHub+GitLab:
> `entorno-de-herramientas-de-trabajo` y `la-bandita-archivo`.

## Estado verificado al abrir esta pasada

| Repo | HEAD de partida | Estado git | Remotos |
|---|---|---|---|
| entorno-de-herramientas-de-trabajo | `8ae8e03` | Limpio salvo `summary.json` sin trackear en la raíz | GitHub + GitLab (pushes verificados hoy) |
| la-bandita-archivo | `825f14292` (tras enriquecer la 27) | Limpio | GitHub + GitLab (pushes verificados hoy) |

## Correcciones aplicadas en esta pasada

1. **Fichero suelto de la raíz de `entorno` retirado con trazabilidad.**
   `summary.json` (43 bytes, generado el 2027-01-01 11:53, resultado
   vacío: «total_modified: 0») era un artefacto sin información en la
   raíz del repo. Se movió a `taller-informes/summary-vacio-raiz-2027-01-01.json`
   y se commitea ahí: la raíz queda limpia y el rastro, conservado.
2. **Documentación viva de `la-bandita-archivo` actualizada** siguiendo su
   propia convención (addendum fechado sin reescribir el corte anterior):
   el `README.md` declara ahora, con hashes, la limpieza Nox
   (`5a7140591`, `1b07685ca`), el enriquecimiento de la pieza 27
   (`825f14292`, con sus pendientes declarados) y la apertura del
   Mega-Censo (esquema `7845a5a81`, mega-documento en consolidación).
3. **Documentación viva de `entorno` actualizada**: el `README.md` gana la
   sección «Mega-Censo Unificado y reglas universales» con la tabla de
   piezas archivadas en `taller-informes/` y sus commits.

## Constatado, sin tocar (requiere orden expresa del dueño)

- **Duplicados por contenido:** en `entorno`, 11 hashes ×2 rutas (espejos
  internos entre `equipo/`↔`proyectos/equipo/`, `taller-herramientas`↔
  `taller-informes`, LEEME de reestructura; detalle en
  `auditoria-paso1-entorno-duplicados.txt`). En `la-bandita-archivo`,
  1.041 hashes de blob repetidos en 2.283 rutas
  (`auditoria-paso1-la-bandita-duplicados.txt`), propios de su archivo
  histórico con espejos. Ninguno se borra sin orden (soltar con
  trazabilidad, RU-E6/R4).
- **Ramas solo en GitLab** de `la-bandita-archivo`:
  `backup/pre-sync-2026-12-27` (`f7cf7095`), `gh-pages` (`479cddb`) y
  `mantenimiento-integridad-2026-11-10` (`462f292`), frente a
  `main`+`guia-bandita-historial-2026-12-31` en ambos remotos con el mismo
  hash (detalle en `ramas-la-bandita-2027-01-01.txt`). No se borra ni se
  fusiona ninguna sin orden.
- **Directorios locales sin git** (clasificados en el Paso 1): `audit`
  (70K), `migracion-issues` (136K, 5 JSON del 2026-12-18/20),
  `rescate-06-canserbero-la-bandita` (220K, rescate de la pieza 06 ya
  integrada) y `respaldos` (15M, tarball del 2026-12-21 obsoleto frente a
  los remotos). Quedan fuera de los repos por decisión pendiente, no por
  olvido.
- **`Yugen`** es un clon local sin ningún remoto (2.719 tracked): ni
  respaldo ni origen; decidir en su día si se le da remoto o se declara
  efímero. No es repo propio registrado en el mapeo del Paso 2.

## Pendiente por construcción, no por olvido

- El TSV de la auditoría Paso 1 de `la-bandita-archivo` sigue en segundo
  plano (19.285 ficheros). La pieza 27 y este `README.md` se editaron
  durante esa auditoría: al cerrarla se constatará su fila contra el
  estado final y se anotará la diferencia en el resumen del Paso 1.
- El enriquecimiento verdadero lista por lista (paso 9 de la misión) va
  pieza a pieza con su pasada individual; la 27 ya quedó enriquecida en
  su versión pública y sus variantes META/PRIVADA están declaradas como
  paso siguiente dentro de su propio paso.

## Plantilla Feynman

- **En palabras simples:** ordenar la casa es comprobar que cada cosa
  tiene sitio, que la lista de la puerta coincide con lo que hay dentro y
  que lo que sobra en el pasillo se guarda con una etiqueta, no se tira.
- **Ejemplo:** el `summary.json` vacío de la raíz no se borró a ciegas: se
  leyó (0 modificaciones), se guardó etiquetado en `taller-informes/` y la
  raíz quedó limpia con el rastro completo.
- **Lo que aún no sé / preguntas:** ¿las 3 ramas exclusivas de GitLab se
  conservan como respaldo o se alinean después del Paso 4? ¿Los espejos
  duplicados se declaran canónicos en un índice o quedan como archivo?
  Siguiente verificación: cerrar el Paso 1 y decidir con el dueño.
- **Verificado así:** `git status`/`ls-remote` de ambos repos el
  2027-01-01, lectura de los dos `README.md`, conteos de duplicados por
  SHA-256 (entorno) y por blob git (la-bandita) ya archivados.

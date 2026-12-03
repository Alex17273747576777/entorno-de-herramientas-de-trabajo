# Kototoro · fallas

Formato: síntoma → causa → contraparte → estado.

## FALLA-KOT-001 · Cerrar por cansancio en vez de por medición

- **Síntoma:** se declaró Kototoro «concluido» apoyándose en los 35 issues cerrados y 2 PR fusionados,
  sin haber ejecutado nunca sus 150 tests de escritorio, que sí se podían ejecutar sin dispositivo.
- **Causa:** se confundió «no puedo ejecutar la app» con «no puedo ejecutar nada».
- **Contraparte:** antes de cerrar un proyecto, listar **todo** lo ejecutable sin hardware
  (módulos `java-library`, `desktop-*`, `src/test`) y ejecutarlo.
- **Estado:** ABIERTA — el intento se cortó por reinicio del sandbox.

## FALLA-KOT-002 · Confundir el procedimiento de Kototoro con el de ShinKu

- **Síntoma:** el dueño encargó ShinKu como primera tarea y se ejecutó el procedimiento de Kototoro.
- **Causa:** no se comprobó contra qué repositorio se estaba trabajando antes de empezar.
- **Contraparte:** al abrir turno, escribir en el checkpoint **el nombre exacto del proyecto** y su repo
  upstream, y no cambiar de proyecto sin cerrar el anterior.
- **Estado:** ABIERTA hasta que ShinKu se trabaje de verdad.

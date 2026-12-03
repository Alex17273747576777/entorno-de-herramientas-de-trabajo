# Kisara · fallas

## FALLA-KIS-001 · Mover un workflow a `main` sin llevarse los arreglos de los que depende

- **Síntoma:** dos compilaciones fallaron con `Could not find com.github.arkon.FlexibleAdapter:flexible-adapter:c8013533`
  justo después de llevar `emulator-captures.yml` a `main` del fork.
- **Causa:** el parche de la dependencia vivía en otra rama; `main` seguía roto.
- **Contraparte:** antes de lanzar CI sobre una rama, comprobar que contiene **todas** las correcciones
  necesarias, no solo la última movida. Aplicado: `main` del fork va por `13efea162` con el arreglo + workflow.
- **Estado:** CONTRAPARCHADA.

## FALLA-KIS-002 · Un `success` de CI con un recorrido roto

- **Síntoma:** tres runs en verde con las cinco capturas de «pestaña» pesando **exactamente** 143.708 B.
  El asistente inicial se comía los toques.
- **Causa:** el criterio de éxito era «no hubo excepción», y una pantalla de asistente no es una excepción.
- **Contraparte:** comparar `md5sum` de las capturas dentro del propio script; si hay menos hashes que
  imágenes, el recorrido no avanzó. Y pulsar **por texto** (`uiautomator`), no por coordenada.
- **Estado:** CONTRAPARCHADA en el script; el asistente sigue exigiendo carpeta por SAF.

## FALLA-KIS-003 · `adb shell run-as` con scripts anidados

- **Síntoma:** `adb shell run-as <pkg> sh -c 'for f in ...; do ... done'` → `/system/bin/sh: syntax error: unexpected 'do'`.
- **Causa:** las comillas simples se colapsan al atravesar `adb shell`.
- **Contraparte:** escribir el script en un fichero, `adb push` a `/data/local/tmp`, ejecutar con
  `run-as <pkg> sh /data/local/tmp/x.sh`. Sin anidamiento.
- **Estado:** CONTRAPARCHADA en la receta; no aplicada aún al workflow.

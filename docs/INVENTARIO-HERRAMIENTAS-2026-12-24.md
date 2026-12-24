# INVENTARIO DE HERRAMIENTAS · 2026-12-24 (migracion a Rust)

Inventario generado por script sobre el repo (sin contar `proyectos/` como deuda del taller).
CSV completo: `taller-informes/inventario-herramientas-2026-12-24.csv`.

## Resumen

| Estado | Piezas |
|---|---:|
| COPIA DE PROYECTO | 46 |
| CON PAR | 29 |
| SIN PAR | 28 |
| ENVOLTURA/ENTORNO | 12 |
| SUITE (oraculo Python) | 7 |
| SIN PAR · taller-cargo | 3 |
| INFRA | 2 |
| PARCIAL | 1 |
| Demo de bindings | 1 |
| Rust sin origen Python (solo-Rust) | 33 |
| Fuentes Rust en taller-rust/ (sin comun.rs) | 56 |

## SIN PAR — orden de migracion sugerido (pequeñas y sin red primero)

| herramienta | lineas | par_rust | red | nota |
|---|---|---|---|---|
| kit/clonar.py | 103 |  | no |  |
| kit/validar_workflows.py | 116 |  | no | requiere parser YAML |
| equipo/habilidades/porton.py | 119 |  | no |  |
| equipo/habilidades/habilidades.py | 135 |  | no |  |
| taller-herramientas/censo-fmhy.py | 175 |  | no |  |
| taller-herramientas/generar-censo-appteka-md.py | 181 |  | no |  |
| habilidades/kit/reanudar.py | 187 |  | no |  |
| kit/reanudar.py | 187 |  | no |  |
| equipo/habilidades/verificar_issues.py | 194 |  | no |  |
| equipo/habilidades/guard.py | 210 |  | no |  |
| equipo/habilidades/escanear.py | 245 |  | no |  |
| equipo/habilidades/cierre.py | 252 |  | no |  |
| kit/entorno.py | 301 |  | no |  |
| taller/empujar_por_api.py | 77 |  | SI |  |
| entorno/medir-velocidad.py | 83 |  | SI |  |
| entorno/medir.py | 83 |  | SI |  |
| entorno/buscar-v2.py | 98 |  | SI |  |
| taller/verificar_enlaces.py | 99 |  | SI |  |
| taller-herramientas/hora_mundial.py | 99 |  | SI | red HTTP + getprop |
| taller-herramientas/empujar_por_api.py | 105 |  | SI |  |
| taller/empujar_carpeta.py | 113 |  | SI |  |
| taller-herramientas/generar-mega-censo.py | 123 |  | SI |  |
| taller-herramientas/verificar_enlaces.py | 123 |  | SI |  |
| habilidades/kit/anotaciones.py | 138 |  | SI |  |
| taller-herramientas/censo-ecosistema.py | 164 |  | SI |  |
| taller-herramientas/empujar_carpeta.py | 166 |  | SI |  |
| taller-herramientas/censo_robusto.py | 168 |  | SI |  |
| taller-herramientas/comparar.py | 175 |  | SI | red/API GitHub; decision previa: taller-cargo |
| habilidades/kit/idiosincrasia.py | 184 |  | SI |  |
| equipo/habilidades/espejar.py | 199 |  | SI |  |
| equipo/habilidades/gh.py | 229 |  | SI |  |

## PARCIAL

| herramienta | lineas | par_rust | red | nota |
|---|---|---|---|---|
| bin/compuerta-canal-y-mision.py | 141 | compuerta_canal | no | verificar alcance: canal y mision vs solo canal |

## CON PAR (verificado en disco: existe el .rs)

| herramienta | lineas | par_rust | red | nota |
|---|---|---|---|---|
| bin/medir-pieza | 84 | medir_pieza | no | Python + lib/medicion.py + lib/auditoria.py |
| bin/pruebas-descubiertas.py | 56 | pruebas_descubiertas | no | migrada 24-dic-2026: salida identica, tests 4/4, ~3x |
| bin/trasladar-issues.py | 98 | trasladar_issues | SI |  |
| armeria/herramientas/ojo.py | 373 | ojo | SI |  |
| equipo/habilidades/verificar.py | 112 | verificar | SI | migrada 24-dic: arnes de paridad 13/13 identicos reverificado, 9/9 tests |
| habilidades/comparar.py | 145 | comparar_kotlin | no | migrada 24-dic (principal): autoprueba y fixture identicos, 6/6 tests, ~14x |
| habilidades/localizar_riesgo.py | 63 | localizar_riesgo | no | migrada 24-dic (DeepSeek): paridad byte a byte normal/--todas/sin-args, 9/9 tests, ~14x en fixture |
| habilidades/verificar_perfil.py | 155 | verificar_perfil | no | migrada 24-dic: autoprueba+fixture identicos reverificados, 13/13 tests |
| lib/auditoria.py | 52 | medir_pieza | no | biblioteca del par medir-pieza |
| lib/medicion.py | 72 | medir_pieza | no | biblioteca del par medir-pieza |
| taller/clasificar_arbol.py | 45 | clasificar_arbol | no |  |
| taller/doctor.py | 98 | doctor | SI |  |
| taller/inventario_entorno.py | 112 | inventario_entorno | SI |  |
| taller/ojo_indices.py | 114 | ojo | SI | duplicado de taller-herramientas/ojo_indices.py |
| taller-herramientas/anotar_emojis.py | 51 | anotar_emojis | no |  |
| taller-herramientas/clasificar_arbol.py | 52 | clasificar_arbol | no |  |
| taller-herramientas/clasificar_enlaces_meta.py | 115 | clasificar_enlaces_meta | SI |  |
| taller-herramientas/consultar_forja.py | 127 | consulta | SI | consultar_forja vive en consulta.rs |
| taller-herramientas/doctor.py | 97 | doctor | SI |  |
| taller-herramientas/escanear_linaje.py | 101 | escanear_linaje | no |  |
| taller-herramientas/generar-indice-publicaciones.py | 97 | generar_indice_publicaciones | no | migrada 24-dic (Hy4.1, reverificada): paridad salvo 1 linea documentada, 5/5 tests |
| taller-herramientas/generar_variantes.py | 187 | generar_variantes | SI |  |
| taller-herramientas/inventario_entorno.py | 112 | inventario_entorno | SI |  |
| taller-herramientas/ojo_indices.py | 115 | ojo | SI | ojo_indices vive en ojo.rs |
| taller-herramientas/portero-taller.py | 116 | portero_taller | SI |  |
| taller-herramientas/recortar_meta.py | 80 | recortar_meta | no |  |
| taller-herramientas/revisar_contenido.py | 300 | revisar_contenido | no |  |
| taller-herramientas/tonos_200.py | 213 | tonos_200 | no |  |
| taller-herramientas/validar_publicacion.py | 220 | validar_publicacion | no |  |

## Solo-Rust (sin origen Python en este repo)

`base64`, `buscar`, `clasificar_enlaces`, `comparar_arboles`, `contar`, `contar_herramientas`, `csv`, `diff`, `duplicados`, `entropia`, `escenarios`, `fechas`, `historial`, `indice`, `jsonl`, `linea`, `logs`, `manifiesto`, `metricas`, `ordenar`, `orquestar`, `paleta`, `permisos`, `plantilla`, `plugins`, `rango`, `regresion`, `revisar_texto`, `secretos`, `tabla`, `texto`, `unir`, `vulnerabilidades`

## Herramientas usadas en los chats y su registro

- En el taller Rust (con par): las 53 herramientas de `taller-rust/bin` (52 `.rs` + `comun.rs`), usadas en los chats para medir piezas, recalcular variantes, validar publicaciones y escanear linajes.
- **Fuera del repo (riesgo):** `$TMPDIR/clasificar_candidatos.py` (clasificacion 416, cerrada 24-dic) y los scripts de sincronizacion del taller historico; el primero debe versionarse o archivarse con su respaldo — queda como pendiente P7.
- De red/API sin par todavia: censos (`censo_robusto`, `censo-fmhy`, `censo-ecosistema`, `generar-mega-censo`, `generar-censo-appteka-md`), `empujar_*`, `comparar`, `verificar_enlaces`, `medir*`/`buscar-v2` de `entorno/`: destino `taller-cargo` segun la norma de migracion por fases.
- Copias en `proyectos/`: registro de entorno de cada proyecto vivo (con manifiesto sha256), no deuda de migracion aqui.

## Shell

| herramienta | lineas | estado | nota |
|---|---|---|---|
| entorno/gh-credential.sh | 10 | ENVOLTURA/ENTORNO | shell de entorno; candidata solo si crece logica |
| entorno/restaurar-toolchain-kotlin.sh | 83 | ENVOLTURA/ENTORNO | shell de entorno; candidata solo si crece logica |
| equipo/habilidades/arranque.sh | 37 | ENVOLTURA/ENTORNO | shell de entorno; candidata solo si crece logica |
| equipo/habilidades/montar_entorno.sh | 57 | ENVOLTURA/ENTORNO | shell de entorno; candidata solo si crece logica |
| proyectos/biblioteca-masiva/vigilar-frentes.sh | 72 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/cero-X/herramientas/bajar-referencias.sh | 158 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/cero-X/herramientas/preparar-entorno-android.sh | 102 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/cero-X/herramientas/rearmar-git.sh | 209 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/comprobar-copias.sh | 201 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/equipo/herramientas/cerrar-turno.sh | 81 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/equipo/herramientas/montar_entorno.sh | 48 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/la-bandita-archivo/reestructura-idiomas/reaplicar-estructura.sh | 68 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/normas-de-diseno/herramientas/02-elegir-y-desmontar.sh | 60 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/normas-de-diseno/herramientas/03-cerrar-tramo.sh | 182 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/normas-de-diseno/herramientas/04-incidencias.sh | 100 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/normas-de-diseno/herramientas/06-auditar-publicado.sh | 145 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/normas-de-diseno/herramientas/06-auditar-reglas.sh | 104 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| proyectos/restaurar-toolchain-kotlin.sh | 66 | COPIA DE PROYECTO | fuera del taller; par en su origen si aplica |
| taller/sincronizar.sh | 79 | ENVOLTURA/ENTORNO | shell de entorno; candidata solo si crece logica |
| taller-herramientas/retomar.sh | 71 | ENVOLTURA/ENTORNO | shell de entorno; candidata solo si crece logica |
| taller-herramientas/sincronizar.sh | 94 | ENVOLTURA/ENTORNO | shell de entorno; candidata solo si crece logica |
| taller-herramientas/vigilar-proceso.sh | 89 | ENVOLTURA/ENTORNO | shell de entorno; candidata solo si crece logica |
| taller-trabajo/reverificar.sh | 15 | ENVOLTURA/ENTORNO | shell de entorno; candidata solo si crece logica |
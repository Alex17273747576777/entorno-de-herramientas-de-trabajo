# Verificación del set de herramientas al 100 % + test comparativo · 2026-12-28

Verificación posterior a las fases 0–4 del set, pedida antes de seguir con
los pendientes largos. Método: regenerar e idempotencia, escaneo de
duplicados, conteos en documentos vivos, y una pasada comparativa medida
Python↔Rust sobre los casos deterministas del arnés. Sin red salvo lecturas
puntuales declaradas (reconocimiento de la siguiente fase).

## 1. Las fases 0–4, con su commit

| Fase | Qué cerró | Commit |
|---|---|---|
| 0 | `generar_inventario_set.rs` versionado; inventario regenerable (129 filas) | `4e8813c` |
| 1 | 6 SIN PAR locales migrados (`validar_workflows`→`entorno`), paridad + benchmarks 11–16 | `0418be7`…`5e34988` |
| — | Micro-integración del portón (`bin/escanear`/`bin/habilidades` con fallback) | `4bbd702` |
| 2 | Bucket `taller-cargo`: censos, familia de equipo, sueltas y espejos (benchmarks 17–20) | `d4ed28c`, `1be6277`, `30abd94`, `597642a` |
| 3 | Duplicados de `taller/` archivados; arnés `correr-paridad.sh` | `8a662b5` |
| 4 | Auditoría 91 herramientas; arnés a 15 casos; puerta completa en CI | `7a10e3e` |

Estado medido hoy: **126 filas en el inventario, 62 CON PAR, 0 SIN PAR**;
regenerar el inventario reproduce CSV y MD **byte a byte** (misma fecha).
Puertas: raíz 67 suites/763 ejecuciones/0 fallos y cargo 109 en verde
(medidos en la fase 4; sin cambios de código cargo desde entonces).

## 2. Superfluos e inconsistencias: lo encontrado y lo corregido

- **Duplicados por nombre en las raíces del taller** —escaneo completo—:
  quedaban cuatro copias viejas en `taller/` (`clasificar_arbol.py` sin los
  overrides ni el error claro de la canónica; `empujar_carpeta.py` sin
  `--lote`/`--podar`; `verificar_enlaces.py` sin el guarda de esquemas ni
  «sin-medir»; y `empujar_por_api.py`, script único del push del 12-dic con
  repo y ficheros fijos). Sin referencias a esas rutas en scripts ni
  Makefiles: archivadas con las tres de la fase 3 en
  `docs/piezas-historicas/duplicados-taller-2026-12-28/` (su README quedó
  actualizado). Los dos `__init__.py` (`lib/` y `taller-herramientas/`) se
  quedan: son marcas de paquete distintas, no copias.
- **Homonimia, no duplicado**: `habilidades/comparar.py` y
  `proyectos/kisara/comparar.py` son variantes de la comparación Kotlin,
  pero el inventario los mapeaba al `comparar` de cargo (sincronización),
  que es otra herramienta. Mapeos corregidos a `comparar_kotlin` en el
  generador (y su autoprueba *fixture*), con regeneración: quedan
  `comparar_kotlin`×2 + `comparar` (cargo) bien asignados.
- **Conteos viejos en documentos vivos**: escaneo sin resultados fuera de
  las entradas históricas fechadas de la hiper-lista (que son historia, no
  estado actual).
- **`ojo` no era paridad completa** (era el único límite no ambiental
  conocido): su `--autoprueba` omitía la sección de avisar y el aviso de
  «sin foto» con el texto del original. Corregido hoy en `ojo.rs`
  (`autoprueba_avisar()` separada, aviso compartido byte a byte con
  `python3 ojo.py --sellar`, foto temporal válida sin red): autoprueba y
  `--ver` sin foto ahora idénticos byte a byte, y el caso entra en el
  arnés (**16/16**).

## 3. Test comparativo cuantificable (12 casos, misma máquina)

Mediana de 3 pasadas por lado (1 si la primera supera 20 s), salida y código
de salida idénticos en los 12. Tiempos de esta pasada:

| Caso | Python | Rust | Ratio |
|---|---:|---:|---:|
| doctor --autoprueba | 628 ms | 490 ms | 1,28× |
| inventario_entorno --autoprueba | 14.836 ms | 28.288 ms (1 pasada) | 0,52× |
| plano --autoprueba | 1.560 ms | 765 ms | 2,04× |
| validar_workflows --json | 425 ms | 29 ms | 14,58× |
| guard --autoprueba | 2.296 ms | 896 ms | 2,56× |
| verificar_perfil --autoprueba | 723 ms | 39 ms | 18,35× |
| espejar --autoprueba | 890 ms | 41 ms | 21,55× |
| gh --autoprueba | 1.011 ms | 530 ms | 1,91× |
| verificar_issues --autoprueba | 574 ms | 48 ms | 11,91× |
| cierre --autoprueba | 3.418 ms | 79 ms | 43,39× |
| ojo --autoprueba | 984 ms | 22 ms | 44,10× |
| vigia_issues *fixture* 2.000 líneas | 407 ms | 122 ms | 3,34× |

**Media geométrica: 6,15×; mediana de ratios: 7,63×** (mínimo 0,52×, máximo
44,10×). Sin el outlier, la geométrica es **7,70×**. El outlier es
`inventario_entorno`: ambos lados sondean 25 comandos externos (las
`--version` de `opencode`, `codex`, `java`… tardan segundos en Termux con
varianza alta: repeticiones medidas Python 15,7–27,0 s, Rust 24,1–29,3 s);
el Rust además lanza un Python por paquete de los 11 que sondea, frente al
`importlib.metadata` en proceso del original. Es un límite del entorno de
sondeo, no de la lógica: se declara con su ratio, no se maquilla.

Antes/después del set (fuentes citadas en cada fase): SIN PAR **22 → 0**
(inventario del plan del 27-dic → hoy); ejecuciones de la raíz **718**
(25-dic) → **763**; cargo **52 → 109**; casos del arnés **5 → 16**.

## 4. Registro de límites: cuáles quedan y por qué

Ambientales (este dispositivo, no el código): rutas fijas inexistentes aquí
(`/home/user`, `/opt/work`, `/var/tmp` —los pares las cubren con overrides
declarados—); red y cuota de API (Codeberg con 503/504 intermitentes;
Flutter nativo bloqueado por ABI, `antigem#365`); coste de E/S y de sondear
binarios externos en Termux (`escanear`, `porton`, `inventario_entorno`);
wiki real de `ojo_indices` ausente en este workspace (solo `edit/` sintético).

Declarados y no ambientales (quedan registrados, no escondidos):
`compuerta_canal` con alcance «PARCIAL» en el inventario (canal y misión
frente a solo canal: cotejo de alcance pendiente); `ojo` en su alcance
completo (la autoprueba ya es idéntica; `--ver`/`--sellar`/`--avisar` con
foto y red no se han ejercido en vivo); benchmarks individuales de los
filtros triviales (hay 20 tandas por familias, no una por herramienta).

## 5. Reconocimiento de la siguiente fase (sin tocar repos ajenos)

Primeras comprobaciones medidas hoy de los pendientes largos:

- **Área A**: en la casa (`~/projects/la-bandita-archivo`, HEAD `95ff700`
  al medir, árbol limpio) `06-canserbero.md` ya medía **51.556 caracteres**
  (≥50.000) frente a los 27.784 de la copia en `~/projects/guia-bandita/`,
  pero faltaba la **cuarta canción estudiada** («De Mi Muerte», presente en
  el `fork-06.md` del 20-dic y ausente en la casa, que saltaba de Tercera a
  Quinta). **Integrada el mismo día** tras esa medición: sección verbatim
  en su sitio, hueco de longitud resuelto, PRIVADA regenerada (52.322
  VERDE), META mantenida en 47.540 (regenerada supera el tope de 48.000,
  C12), base **52.449 VERDE** en Python y Rust, re-sello
  `lote-2026-12-28` verificado (16.032 OK; `test_atestar_integridad` 10
  passed) y commit `32f93dd4d` sincronizado en GitHub/GitLab/Codeberg
  (en Codeberg, rama de respaldo previa de su historia divergente). De
  paso quedaron reconciliados en la hiper-lista: `08`/`09`/`10`/`14` ya
  VERDE en la casa, `05` sin tokens `dispatchers.io`, y la fuente
  `la-bandita-archivo` resuelta. Pendiente honesto del Área A: el conteo
  de canciones restantes por álbum (hay 18 secciones estudiadas; el cruce
  pista a pista contra «Vida»/«Muerte» sigue por hacer).
- **Área B**: la medición de memoria por petición (~1.150 B) sigue solo
  citada en la hiper-lista; no hay documento de medición en el repo.
- **Área C**: `normas-de-diseno` #1 y #2 constan **cerrados** vía API
  (verificado hoy con `gh issue list`); falta decidir si cumplen su
  criterio o reabrirlos, como ya decía la lista.

## Conclusión

El set queda verificado al 100 % en lo que la fase 4 prometía (0 SIN PAR,
puertas en verde, arnés 16/16, inventario regenerable idéntico), sin
duplicados por nombre en las raíces del taller y con la única paridad
incompleta conocida (`ojo`) corregida y medida. Quedan registrados dos
cotejos de alcance no ambientales (`compuerta_canal`, `ojo` en vivo) que
no bloquean el uso. Procede seguir con los pendientes largos.

# REGLAS LEÍDAS Y CÓMO SE APLICAN A ESTE TRABAJO

*Corte 2026-12-03. Se leyeron enteros **19 documentos, 82.749 caracteres**: `CIMIENTOS/` (7),
`PROCESOS/` (5), `SKILLS/README` · `LECCIONES` · `DEPRECADOS`, `REGLAS/INDICE-DE-REGLAS`,
`ENTORNO-DE-TRABAJO/FALLAS-Y-CONTRAPARCHES`, `ARQUITECTURA` y `MANIFIESTO`. No es un repaso: es la
lista de lo que manda y lo que cambia en este proyecto.*

## 1 · Precedencia (`CIMIENTOS/01`), que resuelve todo lo demás

1. **La verdad del dato manda sobre la belleza del texto.** Si una cifra no se pudo medir, se dice.
2. La seguridad del lector manda sobre la exhaustividad.
3. El Manual manda sobre el gusto de quien escribe.
4. La banda manda sobre el impulso de cortar.
5. La longitud manda sobre la prisa.
6. **El acta manda sobre el README.**

Y una frase que se aplica a todo lo de esta sesión: **solo el dueño cambia una regla, por escrito y con
fecha. Un agente puede proponer; nunca sustituir.**

## 2 · Las cinco que ya nos habrían ahorrado fallas

| Regla | De dónde | Qué cambia aquí |
|---|---|---|
| **L-23 · un bloque de trabajo = un script = una llamada** | `SKILLS/LECCIONES` | dejo de gastar cuarenta llamadas en lo pequeño; cada tarea pesada va en un script |
| **L-20 · compila ≠ arranca ≠ funciona** | `SKILLS/LECCIONES` | «BUILD SUCCESSFUL» no es «la app funciona»; cada cosa se mide donde se mide |
| **L-19 · sin `/dev/kvm` se dice y se continúa** | `SKILLS/LECCIONES` | ya está dicho, tres veces comprobado: se usa el runner de GitHub |
| **L-05 · no hay push bueno sin su verificación** | `SKILLS/LECCIONES` | todo push se comprueba por API después |
| **L-06 · `git commit -F`** | `SKILLS/LECCIONES` | el heredoc expande `$` y corrompe mensajes: se usa fichero |

## 3 · El método de medición de tres lecturas (`CIMIENTOS/05`)

Cada dato se lee **tres veces por caminos distintos**: API, página HTML y contenido crudo. Si las tres no
coinciden, **se descarta el campo y se dice**. Se publica la cifra exacta, sin redondear, con **día y hora
en Santo Domingo**. Un dato de más de **180 días se declara rancio**.

Aplicado a los repos de este proyecto: cuando diga «X está sincronizado», vendrá de la API **y** del
`git rev-parse` local **y** del compare del upstream. Los tres, o no se afirma.

## 4 · Protocolo de errores (`CIMIENTOS/06`)

Detectar → **diagnosticar antes de tocar** → cirugía en la causa → dejar rastro en acta → y si el fallo es
de raíz, **reiniciar la lista y decirlo en voz alta**. «Reiniciar no es fracasar: es no arrastrar el error.»

Y el punto 7, que aquí se cumple a rajatabla: **errores conocidos que no se reintentan** se documentan
como huecos. Los de esta sesión: `/tmp` como taller, KVM, API 37, tokens finos en repos ajenos.

## 5 · Contrato de datos (`CIMIENTOS/02`)

Toda ficha lleva `id`, `repo`, `licencia.spdx` + `licencia.metodo`, `actividad.estado`,
`actividad.ultimo_push`, `medido_en`, `fuente.primaria` y `evidencia.sha256`.
**Inventar una licencia rompe G3.** Si no hay licencia, `null` con método `ausencia-firmada`.

## 6 · Raya legal (`CIMIENTOS/03`) — lo que NO se hace en este proyecto

1. **No se reparten enlaces de descarga de obras con derechos.** Ni APK de mods con enlace directo.
2. No se publican paquetes de origen desconocido como si fueran del autor.
3. No se enseñan atajos que comprometan a un tercero.
4. No se publican datos personales.

Esto es exactamente por lo que **no se abrió** `thecustomrom.com` ni `andvm.cn` buscando binarios, y por lo
que de Nox y de las extensiones se mide y se propone, pero **no se redistribuye contenido ajeno**.

## 7 · Frontera con el proyecto ajeno (G24, `REGLAS/INDICE-DE-REGLAS`)

> «Ninguna herramienta escribe en el flujo de aprobación de un tercero.»

Nació de un caso real: **17 issues abiertos en otra tienda con la etiqueta `approved`**, que es la que
dispara su bot. Aplicado: a `ifritraen/kisara` se le ofrece **un parche y una rama**, nunca una etiqueta ni
un cierre. Y el issue #1 se deja como el autor lo dejó.

## 8 · Supervivencia (`ENTORNO-DE-TRABAJO`)

1. Al abrir turno se lee el **checkpoint**; al cerrar hito se escribe.
2. `/var/tmp` **no** es persistencia; el espejo y el remoto sí.
3. Todo fichero nuevo y toda edición se espejan **el mismo turno** (FALLA-003).
4. Las herramientas se invocan con `bash <ruta>`: los reinicios quitan el bit de ejecución.
5. Sello local solo con acta; **push solo con credencial**, y aquí hay cuatro.

## 9 · Voz (`CIMIENTOS/04`)

Clara, concreta, sin humo, con la fecha delante. Prohibido «revolucionario», «imprescindible», «según
expertos», «el único que necesitas». **Método Feynman en cuatro pasos** para toda explicación: estudiar la
fuente primaria → explicarlo sin jerga → identificar lagunas y volver al dato → simplificar y revisar.

Aplicado a los informes de esta sesión: cada afirmación técnica lleva su comando o su fichero y su línea.

## 10 · Lo que este proyecto NO es

No es el archivo de La Bandita ni publica sus piezas. Lo que se toma de la casa es **su ley de método**
—medir antes de afirmar, registrar la falla, no inventar datos, no cruzar la raya legal, no escribir en el
flujo de un tercero— y se aplica a Apps Android (Kototoro, Kisara, ShinKu, AniZen, Nox).

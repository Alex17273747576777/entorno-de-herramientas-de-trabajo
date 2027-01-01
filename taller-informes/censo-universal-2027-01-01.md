# Censo universal · fase 1 (2027-01-01, ~13:09 AST)

> Primera pasada del censo ordenado por el dueño tras verificar el chat
> anterior: recopilar la información vigente de los repos GitHub+GitLab y
> del entorno local **antes** de crear herramientas nuevas, corregir las que
> fallan al ejecutarse, memorizar y volver a editar publicaciones.
> Método: solo shell/git (`ls-files`, `status`, `remote -v`, `grep`, `wc`),
> sin Python y sin recorrer `.git` ni artefactos de build (error de la
> auditoría anterior, que contó 30.842 archivos/4,96 GB incluyendo
> dependencias, en el chat verificado).

## 1. Disponibilidad de agentes en esta pasada

- `jarvis_get_health`: Claude Code «Inicio de sesión requerido» (excluido
  por la regla de sesión verificada; nunca se pide la contraseña).
- `jarvis_get_usage`: agy 100 % usado (reset en 148 h 12 m a las ~13:05);
  Codex plan free 100 % (reset en 22 días). opencode y dsh ya fallaron al
  lanzarlos en la misión anterior (conexión a 127.0.0.1:1240 y saldo
  insuficiente). **Sin agente disponible: censo ejecutado directamente.**

## 2. Inventario de repos locales (`~/projects/`)

Comando (G28: repo + comando + ruta):
`for d in ~/projects/*/; do git -C "$d" ls-files | wc -l; done` →
total tracked en repos git = **45.973** archivos.

| Repo local | HEAD | Tracked | Sucio | Remotos | Clase |
|---|---:|---:|---:|---|---|
| AniZen | `1fccdc5` | 2.588 | 0 | origin → github.com/salmanbappi/AniZen | Tercero (clon) |
| Hyoukan | `88d4674` | 3.567 | 0 | origin → github.com/PineappleTwilight/hyoukan | Tercero (clon) |
| Kototoro | `1e6857c` | 7.653 | 0 | origin → github.com/Kototoro-app/Kototoro | Tercero (clon) |
| ShinKu | `b45b52e` | 2.276 | 0 | origin → github.com/Harrys-HQ/ShinKu (upstream) | Tercero; nuestro fork de trabajo es `Alex17273747576777/ShinKu` (no es el remoto local) |
| Yakuyomi | `1c3ebcc` | 1.427 | 0 | origin → github.com/joyeli/Yakuyomi | Tercero (clon) |
| Yugen | `e3f608e` | 2.719 | 0 | **ninguno** | **Local sin remoto ⚠ (sin respaldo en nube)** |
| fmhy-edit | `0604000` | 377 | 0 | origin → github.com/fmhy/edit | Tercero (clon) |
| neiro | `dfd777f` | 1.814 | 0 | origin → github.com/hazptr/neiro | Tercero (clon) |
| whisper.cpp | `c331e9c` | 2.340 | 2 sin trackear (`build.log`, `build-config.log`) | origin → github.com/ggml-org/whisper.cpp | Tercero; logs de build locales (revisar en la fase de fallos) |
| entorno-de-herramientas-de-trabajo | `c3add97` | 808 | 1 (`summary.json` sin trackear, preexistente) | origin=GitHub + gitlab=GitLab (`Alex17273747576777/...`) | **Propio (dual GH+GL)** |
| la-bandita-archivo | `1b07685ca` | 20.404 | 0 | github + gitlab (`Alex17273747576777/...`) | **Propio (dual GH+GL)** |

Directorios **sin repo git** (solo locales, contenido no recursado en esta
pasada): `audit`, `migracion-issues`, `rescate-06-canserbero-la-bandita`,
`respaldos`. A clasificar en la siguiente pasada del censo (listado de
primer nivel, tamaño y antigüedad) antes de decidir respaldo o archivo.
En la raíz de `~/projects/` hay además `PENDIENTES-PRIORIZADOS-2026-12-17.md`
y `README.md`, no leídos en esta pasada.

## 3. Fuentes normativas censadas (leídas completas)

| Archivo (`reglas/` salvo nota) | Líneas | Contenido |
|---|---:|---|
| NORMAS-PERMANENTES-2026-12-31.md | 113 | Norma 1 lenguajes (L10-39), Norma 2 sin bibliotecas externas (L41-69), Norma 3 triple lectura previa al build (L71-104), registro (L106-113) |
| REGLA-SESION-AGENTES-2026-12-31.md | 41 | Sesión verificada en 6 pasos (L13-33) |
| REGLA-ISSUES-REPO-ORIGINAL-Y-AGENTES-2026-12-31.md | 101 | Proceso de 5 pasos + Ready for triage (L28-58), agente inhabilitado por entrega incompleta (L60-90), corolario sin push a forks (L92-101) |
| REGLA-IDIOMA-OFICIAL-REPO-2026-12-31.md | 31 | Idioma oficial por repo (L5-19) |
| REGLA-APRENDIZAJE-UNIVERSAL-FEYNMAN-2026-12-31.md | 69 | Ciclo de aprendizaje en 8 pasos (L29-40), plantilla Feynman obligatoria (L42-51), R1-R9 (L53-63) |
| REGLA-PASADA-INDIVIDUAL-2027-01-01.md | 29 | Pasada pieza a pieza siempre; editar/commitear solo lo que falla (L8-14) |
| REGLA-RUST-ENTORNOS-LIMITADOS-2026-12-24.md | 37 | Herramienta nueva de dispositivo en Rust; alcance honesto (L21-31) |
| REGLAS-FORTALECIDAS-2026-12-03.md | 563 | R-1..R-7, R-9, G24, G25, G26, G28, G32, G33, G34 (fechadas hasta 2026-12-05 dentro del archivo) |
| REGLAS-FORTALECIDAS-2026-12-04.md | 392 | Subconjunto: R-1..R-7, R-9, G24, G25, G26, G28 (sin G32-G34) |
| la-bandita-archivo/docs/esquema-mega-censo-unificado.md | 164 | Esquema v1.0-borrador (commit `ac36f927d`); reglas de la casa en §3.1 (L35-40) |

Anomalías detectadas en las fuentes (no se corrigen en esta pasada, quedan
para la fase de memoria/edición):

1. `REGLAS-FORTALECIDAS-2026-12-03.md` contiene secciones fechadas el
   2026-12-05 (G32, G33, G34) ausentes en el archivo gemelo fechado
   2026-12-04: el contenido canónico es la unión; conviene deduplicar con
   enlace cruzado en una edición posterior aprobada.
2. El esquema del Mega-Censo quedó obsoleto hoy en tres puntos: §6.4 pide
   mapear «Bitbucket/Azure DevOps» (inexistentes; rige GitHub+GitLab y
   Codeberg abandonado), §4.4 da por sentada la presencia de bloques
   Cobertura/Censo que la limpieza de hoy retiró de 70/55 piezas, y §8
   mantiene plazos 7/10/30 días del plan anterior. Además arrastra la
   errata «Diagrames» (L144).
3. En REGLA-APRENDIZAJE…FEYNMAN, la línea 22-23 parte la palabra
   «incidencia» en dos líneas («inciden/cia»): defecto cosmético de formato.
4. **Memoria de Jarvis truncada**: la nota devuelta por
   `jarvis_memory_read` termina a media frase en el paso 3 de la regla de
   issues («…(si hay coincidencia»). La fuente autoritativa completa es
   `REGLA-ISSUES-REPO-ORIGINAL-Y-AGENTES-2026-12-31.md` (pasos 4-5 en
   L44-51). Pendiente para la fase de memorización: consolidar la memoria
   sin superar el límite que la truncó, con punteros a `reglas/`.

## 4. Estado para las fases siguientes

- **Herramientas y fallos de ejecución**: punto de partida ya localizado —
  `whisper.cpp/build.log` y `build-config.log` sin trackear; el taller
  `entorno/taller-rust/bin` (53 herramientas + 52 `test-*` según la regla
  Rust L11-12) y el harness `make prueba` heredado deben auditarse pieza a
  pieza (pasada individual) antes de crear nada. Yugen requiere decisión:
  darle remoto GH+GL o declararlo local efímero.
- **Memorización**: la lista de reglas universales companion
  (`reglas-universales-2027-01-01.md`) es el texto a memorizar; la memoria
  truncada obliga a reconstruirla desde `reglas/` (el repo manda, G33).
- **Re-edición de publicaciones**: prohibido repetir el antipatrón
  verificado hoy (anexar bloques universales a todas las piezas sin
  pertinencia); cada pieza relacionada se trata en su pasada individual
  con medición antes/después y grep de verificación.

## 5. Plantilla Feynman (obligatoria en toda anotación nueva)

- **En palabras simples:** este censo es la foto del vecindario antes de
  mover un mueble: qué casas hay, cuáles tienen copia en la nube y cuáles
  están solo en el barrio.
- **Ejemplo:** gracias a contar con `git ls-files` se sabe que Yugen
  (2.719 archivos) no tiene ningún remoto: si el teléfono se reinicia, esa
  casa no tiene copia, aunque por dentro esté intacta.
- **Lo que aún no sé / preguntas:** ¿qué contienen `audit`,
  `migracion-issues`, `rescate-06-canserbero-la-bandita` y `respaldos`?
  ¿Yugen debe tener remoto propio o es clon efímero? ¿Qué dicen
  `whisper.cpp/build.log` y `build-config.log` sobre los fallos de
  ejecución? Siguiente verificación: listado de primer nivel y tamaños de
  los cuatro directorios sin git, y lectura de ambos logs.
- **Verificado así:** loops shell `git ls-files|wc -l`, `status --porcelain`,
  `remote -v`, `rev-parse --short HEAD` por repo (comandos en la misión,
  2027-01-01 ~13:09 AST); lectura completa de los 9 archivos de `reglas/`
  y del esquema (164 líneas); `jarvis_get_health`/`jarvis_get_usage`.

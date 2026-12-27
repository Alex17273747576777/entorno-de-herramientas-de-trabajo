# Habilidades nuevas · 2026-12-05 (ronda 4)

Tres piezas. Las tres nacieron de un fallo de criterio de esta misma sesión, no de una ocurrencia: una
ceguera que duró cinco turnos, una atribución de causa que resultó falsa, y un idioma que se eligió por
costumbre. Las tres están escritas, probadas y con la prueba pegada.

---

## 1 · `anotaciones.py` — G29, por qué un job quedó `cancelled`

**Problema que resolvió.** Durante cinco turnos escribí «no puedo leer los logs: HTTP 401» y ahí se acababa
la investigación. La API de logs pide permiso de administración. Pero GitHub **sí** escribe la causa cuando
es GitHub quien cancela, y lo hace en las **anotaciones del check-run**, que se leen con el token fino.

**Por qué importa más de lo que parece.** Un job `cancelled` puede ser tres cosas, con tres arreglos
distintos, y las tres se ven igual en la interfaz (el mismo `steps: []`):

| categoría | mensaje de GitHub | arreglo |
|---|---|---|
| (a) concurrencia | otro run del mismo grupo lo sustituyó | ninguno: es el comportamiento correcto |
| (b) plataforma | `The configuration 'macos-14-arm64-us-default' is not supported` | cambiar la etiqueta del runner |
| (c) capacidad | `The job was not acquired by Runner of type hosted…` / `Due to capacity constraints…` | `continue-on-error` o reintento |

**Lo que costó no tenerla.** En la ronda 3 se cambió `macos-15` por `macos-14` en la matriz leyendo sólo el
síntoma. `macos-14` no existe para ese repositorio; `macos-15` sí. La matriz quedó exactamente al revés y
el PR #17 lo corrige.

**Prueba, tal cual salió:**

```
$ anotaciones.py Alex17273747576777/Kototoro 47374198610
  job: ios / build                     anotación: The job was not acquired by Runner of type hosted…
       categoría: (c) capacidad → reintento o continue-on-error
  job: macos / build (macos-14, arm64) anotación: The configuration 'macos-14-arm64-us-default' is not supported
       categoría: (b) plataforma → cambiar de etiqueta

$ anotaciones.py --buscar Alex17273747576777/Kototoro 60
  runs examinados: 60 · jobs cancelados con causa: 4
     1× xcode-27  (c) · 1× macos-14 (b) · 2× macos-15 (c)
```

**Fallo propio durante el desarrollo, anotado porque enseña:** la primera versión murió con
`TypeError: string indices must be integers`. La API devuelve `labels` como lista de **cadenas** en los jobs
de workflow reutilizable y como lista de **objetos** en los demás. Se corrigió con `isinstance(l, dict)` y se
volvió a probar. Es el mismo tipo de defecto que G28 persigue: una estructura que cambia de forma según el
contexto.

**Lo que no hace.** No sustituye a los logs: si el job falla (no se cancela), la anotación no trae el stack
trace. Sirve para cancelaciones, que es donde el log no existe.

---

## 2 · `idiosincrasia.py` — G31, en qué idioma está el repositorio

**Problema que resolvió.** Elegí el idioma de los issues por costumbre (español, porque es el idioma en que
trabajo con el usuario) en vez de por el repo. En un repositorio cuyo trabajo está en inglés, un issue en
español es un issue que el mantenedor tiene que traducir para poder discutirlo.

**La parte que no es obvia.** Un repo puede tener **dos idiomas**: el del escaparate y el del trabajo. Nox
es exactamente eso:

| artefacto | idioma medido |
|---|---|
| `CONTRIBUTING.md` | **inglés**, íntegro |
| mensajes de commit | **inglés** (`chore(deps):`, `fix(security):`) |
| `README.md` | portugués (líneas 24-200) + inglés (202-376) |
| `CHANGELOG.md`, `PRIVACY.md`, `SECURITY.md` | portugués |

Los issues son trabajo, no escaparate. La herramienta mide los tres grupos por separado y da veredicto por
el de trabajo.

**Prueba:**

```
$ idiosincrasia.py /var/tmp/taller/nox
  escaparate  → EN      (README: PT=140 marcas, EN=217)
  trabajo     → EN      (CONTRIBUTING: PT=4, EN=35)
  docs        → PT
  plantilla   → 01_bug_report.yml: EN · 02_improvement.yml: PT · config.yml: PT
  VEREDICTO   → se escribe en EN (manda el idioma de trabajo, no el del escaparate)
```

**Fallo propio durante el desarrollo, anotado:** con un clon `--depth 1` la muestra de commits es de **un**
mensaje y el 0/1 se lee como «todos convencionales». La herramienta ahora lo avisa:
`(muestra insuficiente: el clon es --depth 1…)`, y para eso está el modo `--remoto`.

**Cómo se aplica.** Antes de escribir el primer issue de un repo se corre esto; el veredicto se pega en el
acta. Si el repo cambia de idioma, el veredicto cambia y los borradores se rehacen: **la regla es el repo.**

---

## 3 · `validar_workflows.py` — G27, segunda prueba (ya existía)

Ya estaba escrita en la ronda 3 y probada contra el commit que rompió el nightly. En esta ronda se ha
probado **contra un caso artificial que reproduce el fallo histórico**, para que la prueba no dependa de un
commit que ya no existe en la rama:

```
$ (fichero con `continue-on-error` junto a `uses:`)
  [ALTA ] _caso_malo.yml:macos: `continue-on-error` junto a `uses:`: 422, «missing runs-on»
  [MEDIA] _caso_malo.yml:macos: macos-build.yml también lo llama nightly.yml:macos, release.yml:macos:
          poner continue-on-error en el hijo relaja también esos usos
  exit: 1
```

La segunda línea es la valiosa y no la había visto: cambiar el **hijo** de un workflow reutilizable cambia el
comportamiento de **todos** los llamadores. Es la clase de efecto que se paga tres semanas después.

---

## Coste y mantenimiento

| pieza | líneas | dependencias | pruebas |
|---|---|---|---|
| `anotaciones.py` | ~150 | `tokens.py` | 3 casos reales (2 runs + 1 barrido) + 1 verde |
| `idiosincrasia.py` | ~180 | `tokens.py` (sólo `--remoto`) | 3 repos: 2 locales + 1 remoto |
| `validar_workflows.py` | (ronda 3) | ninguna | caso artificial + repo sano |

Las tres se ejecutan en menos de 15 s. El kit pasa de 19 a 21 scripts, y los 21 compilan
(`py_compile` sobre todos).

# La armería

*Nuestra propia base. Tres piezas: herramientas, reglamentos, procedimientos. Y un portero que dice
si está en pie.*

---

## Por qué existe

Durante varios turnos se exigió a los proyectos ajenos una solidez que no se aplicaba a nuestro propio
trabajo. El síntoma más claro: **se afirmó «el parche compila» sin compilador**. No fue un descuido
aislado; fue la consecuencia de no tener un sitio donde constara qué herramientas hay, qué reglas se
siguen y qué pasos se dan.

Esta carpeta es ese sitio.

## Cómo se comprueba si está en pie

```bash
python3 /home/user/armeria/herramientas/portero.py
```

Devuelve **0** si se puede trabajar y **1** si algo lo impide. Los avisos no impiden trabajar.

Y comprueba que **sabe fallar**:

```bash
python3 /home/user/armeria/herramientas/portero.py --autoprueba
```

Un portero que siempre dice «todo bien» es peor que no tener portero.

## Las tres piezas

| pieza | qué contiene | ficheros |
| :--- | :--- | :--- |
| **Herramientas** | lo que hacemos con las manos | `portero.py`, `MATRIZ-VERSIONES.json`, `activar.sh`, y todo `/home/user/habilidades/kit` |
| **Reglamentos** | qué hacemos y qué no, y cómo se afirma algo | `R1-REGLAMENTO.md` |
| **Procedimientos** | cómo se hace, paso a paso | `P1-ENTORNO` · `P2-VERIFICACION-TRIPLE` · `P3-ISSUES` · `P4-REGISTRO` |

## La regla que gobierna todas

**Una regla sin la historia de la vez que se rompió es un adorno.** Por eso el reglamento lleva, bajo
cada regla, el caso concreto que la originó. Cuando alguien quiera saltarse una, encontrará ahí lo que
costó aprenderla.

## Estado al establecerse (2026-12-06)

```
VEREDICTO: armería en pie · 12 comprobaciones · 0 avisos
```

**0 avisos.** Los dos que hubo, y cómo cerró cada uno:

1. **Codeberg 503** — se recuperó por su cuenta durante el turno; los 9 documentos pendientes están
   espejados con tamaño idéntico.
2. **9 de 19 herramientas sin autoprueba** — cerrado el 2026-12-06. Las 19 pasan desde un directorio
   neutro, cada una con control negativo, y el portero se pone en rojo (`exit 1`) si se sabotea una.
   Escribirlas encontró cuatro defectos reales, incluido uno que no era cosmético: `idiosincrasia.py`
   **no reconocía francés ni ruso**, y en nuestra propia lista de issues hay repositorios en francés.

## Lo que esta armería ya ha encontrado en sí misma

Establecerla no fue escribir documentos: fue encontrar fallos propios.

| hallazgo | gravedad |
| :--- | :--- |
| `entorno.py` acusaba a AniZen de necesitar **JDK 21**; exige **17** | acusación falsa en una herramienta de verificación |
| `verificar.py --autoprueba` **pasaba o fallaba según el directorio** desde el que se llamara | intermitente: peor que un fallo fijo, porque nadie lo ve |
| el README del kit estaba **vacío** (0 bytes) | 19 herramientas sin puerta de entrada |
| `entorno/` (nuevo) y `entorno.py` (viejo) **se solapaban** sin que ninguno lo dijera | dos fuentes de verdad para lo mismo |

Los cuatro están corregidos o declarados. El segundo se arregló pasando la ruta completa en lugar del
nombre suelto: el fallo era de contexto, no de lógica.

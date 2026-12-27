# kit · herramientas de trabajo

19 herramientas en Python. **Cada una responde a un fallo real**, no a una idea de lo que podría hacer falta.

## Por dónde empezar

```bash
python3 /home/user/armeria/herramientas/portero.py    # ¿está todo en pie? (0 = sí, 1 = no)
```

El portero es la puerta: comprueba el entorno, los clones, la matriz de versiones y las autopruebas
del kit. Si dice que no, no se trabaja.

## Qué hay aquí

| herramienta | para qué |
| :--- | :--- |
| `gh.py` | GitHub: leer, abrir, comentar, cerrar. Con autoprueba. |
| `espejar.py` | subir a GitHub + GitLab + Codeberg **y leer de vuelta** (regla B1) |
| `clonar.py` | clonar sin hacer ruido en el repositorio ajeno |
| `escanear.py` | censo de un árbol: ficheros, módulos, migraciones |
| `entorno.py` | SDK/JDK/Gradle para Android; lee la matriz de versiones |
| `verificar.py` | distingue un test que pasa de un **verde falso** |
| `verificar_issues.py` | vigilar hilos: respuestas, eventos, cierres |
| `guard.py` | comprobaciones que impiden publicar algo no medido |
| `cierre.py` | cierre ordenado de turno |
| `idiosincrasia.py` | en qué idioma está un repositorio, medido |
| `reanudar.py` | punto de control para que una interrupción no cueste un turno |
| `anotaciones.py` | por qué un job quedó `cancelled`, leído donde GitHub lo escribe |
| `porton.py` | permisos y accesos de las forjas |
| `habilidades.py` | índice de las habilidades |
| `tokens.py` | carga de credenciales |
| `abrir_issues.py` | publicación de issues en lote |
| `subir_bloque.py` | subida de bloques (sustituido por `espejar.py` para escritura) |
| `validar_workflows.py` | validar YAML de GitHub Actions |
| `test_guard.py` | pruebas del guardián |

## Convención obligatoria

**Toda herramienta nueva nace con `--autoprueba`**, y esa autoprueba lleva **control negativo**: debe
comprobar que la herramienta falla cuando tiene que fallar. Sin eso, la herramienta no entra.

Motivo, con nombre y fecha: `verificar.py --autoprueba` pasaba desde el kit y fallaba desde cualquier
otro directorio. Nadie lo vio porque siempre se llamaba desde el kit. Lo encontró el portero.

## Estado

**19 de 19 tienen autoprueba y pasan**, comprobadas desde un directorio neutro (`/tmp`), que es donde
una de ellas fallaba antes. Cada autoprueba lleva **control negativo**, y el portero de la armería
verifica que ese control sigue funcionando: sabotear una herramienta a propósito pone el portero en
rojo con `exit 1` (comprobado).

Lo que encontraron las nueve autopruebas nuevas, al escribirlas:

| herramienta | lo que apareció |
| :--- | :--- |
| `anotaciones.py` | faltaba una categoría real: «runner lost communication» no es capacidad, es infraestructura |
| `idiosincrasia.py` | **no soportaba francés ni ruso**, y en nuestra propia lista hay repositorios en francés |
| `abrir_issues.py` | mi plantilla de prueba usaba `## Plan`; la sección real es `## Arreglo propuesto` |
| `tokens.py` | el enganche de `--autoprueba` quedó detrás de `if __name__`, así que no se ejecutaba |
| `entorno.py` | el «JDK 21» inventado: ahora el número sale de la matriz y hay prueba de que no lo inventa |
| `validar_workflows.py` | — (los cuatro patrones que ya rompieron el nightly: lo caza) |
| `clonar.py`, `reanudar.py`, `subir_bloque.py` | — (el criterio de historia completa y el de subida verificada) |

## Unificación 2026-12-27

El kit vivía partido en dos carpetas (`kit/` y `habilidades/kit/`, con `reanudar.py`
duplicado). Queda **un solo kit** en `kit/`: se fusionaron aquí `anotaciones.py`,
`idiosincrasia.py`, `G30-CUESTIONARIO-DE-DECISIONES.md` y
`HABILIDADES-2026-12-05-g29-g31.md`; el `reanudar.py` duplicado se retiró (el canónico
es el de esta carpeta, con su ruta de control relativa al repo). `habilidades/` conserva
solo los originales con par Rust (`comparar.py`, `localizar_riesgo.py`, `verificar_perfil.py`).
La mayoría de las 19 herramientas de la tabla sigue viviendo en `equipo/habilidades/`,
que es donde las invocan el Makefile y el portón; esta carpeta guarda las piezas del
kit que no tienen otro destino declarado.

Ninguna de las nueve se dio por buena «porque pasa»: cada una se verificó también al revés.

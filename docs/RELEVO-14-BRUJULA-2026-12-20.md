# Relevo · pieza 14 `14-la-brujula-tranquila` (2026-12-20)

**Estado:** 44.898 caracteres · **ROJO solo por longitud** (C14: mínimo 50.000; faltan 5.102). El molde no tiene otros errores.
**Ubicación:** rama `fork/14-brujula` del clon `~/projects/guia-bandita`, subida a `origin`. `main` no se toca; la 06 sigue con cambios del original sin commitear en el mismo clon.

## Lo añadido hoy (todo con fuente)

- Nueva pieza «La Bandita 243 · Las fuentes de la brújula, una a una», con:
  - **Séneca**, *Epistulae morales* I, 2 §6: «non qui parum habet, sed qui plus cupit, pauper est» y «primus habere quod necesse est, proximus quod sat est» (traducción propia). La misma carta cita a Epicuro, lo que sostiene el vínculo con la tradición sin inventarlo.
  - **San Agustín**, *Confesiones* I,1: «fecisti nos ad te et inquietum est cor nostrum donec requiescat in te» (cierra el hueco que la 242 declaraba).
  - **Eisenhower**: la frase la citó él en 1954 atribuyéndola a un «expresidente de universidad» sin nombre; el método se llama así por la cita, no porque lo inventara.
  - **Pomodoro** (Cirillo, finales de los 80: 25 + 5, pausa larga cada cuatro) y **efecto Zeigarnik** (lo interrumpido se recuerda mejor), como fuentes secundarias declaradas.
- Mapa de la guía ampliado (12 secciones), «Lo que se probó», «Huecos declarados» (retirado San Agustín), «Actualización» y «Enlaces» sincronizados. Tiempo de lectura recalculado (37–40 min).
- Octava ronda del 21-dic: «247 · El día que no sale (plan B)», plantilla de los diez minutos en la 241, y las líneas latinas de Epicuro y Séneca en la 236.
- Séptima ronda del 21-dic: «246 · La atención, el recurso que se gasta» (Herbert Simon, 1971, verificado) y rastreo de la cita de Eisenhower en Quote Investigator.
- Sexta ronda del 21-dic: respuestas a los ejercicios 1 y 2 de la 235 desde el texto de Gutenberg (por qué iba enjaulado y qué contestó Sancho) y dos preguntas nuevas de la FAQ.
- Quinta ronda del 21-dic: comparación del capítulo LVIII en dos ediciones (Gutenberg 2000 vs CVC anotada) y psicología del locus de control / evaluación cognitiva / indefensión aprendida, con fuente secundaria declarada.
- Cuarta ronda del 21-dic: «245 · Un día con la brújula», propuesta de uso de las piezas 235–244 con la advertencia de cada una (no es una medición).
- Tercera ronda del 20-dic: «240 · Lo que la investigación mide» (regla de los 2 minutos de GTD, 66 días de media para un hábito con rango 18–254, e intenciones de implementación con su límite).
- Segunda ronda del 20-dic: nueva pieza «244 · Atribuciones, re-medidas» (el «rico» es refrán documentado; la de Napoleón no tiene fuente independiente; «Askela» sigue sin identificar).

## Fuentes verificadas y accesibles

- Séneca latino: `https://la.wikisource.org/wiki/Epistulae_morales_ad_Lucilium/Liber_I` (la página de The Latin Library está perdida: «Pagina amissa»).
- San Agustín latino: `https://www.thelatinlibrary.com/augustine/conf1.shtml`.
- Secundarias: Wikipedia es «Técnica Pomodoro» y «Efecto Zeigarnik»; Wikiquote Eisenhower y Wikipedia en «Eisenhower method» (discurso del 1954-08-19).

## Qué falta

5.102 caracteres verificados para el mínimo. Ideas aún no cubiertas (comprobar antes de escribir para no repetir):
- Cada una de las piezas 235–242 puede ganar su «detalle medido»: por ejemplo, la 237 (Napoleón) con una búsqueda de atribución en fuentes de citas, o la 241 con la distinción entre el efecto Zeigarnik y su uso práctico.
- Ampliar la 239 con el origen documentado de la matriz y no repetir lo ya dicho.
- La regla del taller: una sección nueva por ronda, validada antes de seguir.

## Cómo continuar (sin empezar de cero)

```bash
cd ~/projects/guia-bandita
git switch fork/14-brujula
B=~/projects/entorno-de-herramientas-de-trabajo/taller-rust/bin/validar_publicacion
$B publicaciones/14-la-brujula-tranquila.md --minimo 50000 --maximo 84000
# añadir una sección medida y volver a validar
```

Cuando esté VERDE: regenerar sus variantes (`generar_variantes --forzar`) y validar META (0–48.000) y PRIVADA (50.000–84.000).

## Reglas que se respetan

- No se rellena con texto no comprobado («todo junto o no es cierre»).
- Cada cifra lleva su fuente y su fecha.
- Lo que no se mide, se declara.

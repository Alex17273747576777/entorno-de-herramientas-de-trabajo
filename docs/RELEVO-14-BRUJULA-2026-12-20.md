# Pieza 14 `14-la-brujula-tranquila` · COMPLETA (2026-12-21)

**Estado medido (21-dic):**
- `14-la-brujula-tranquila.md` · **50.648 caracteres** · **VERDE** (molde completo, mínimo 50.000).
- `14-la-brujula-tranquila-PRIVADA.md` · **50.723** · **VERDE**.
- `14-la-brujula-tranquila-META.md` · **47.341** · **VERDE** (tope 48.000; 0 URLs).

**Ubicación:** rama `fork/14-brujula` del clon `~/projects/guia-bandita`, subida a `origin` (`0f83643`). `main` no se toca y la `06-canserbero.md` del original sigue con sus cambios sin commitear en el mismo clon.

## Qué se añadió (todo con fuente)

- **Séneca**, *Epistulae morales* I, 2 leída en latín: «non qui parum habet, sed qui plus cupit, pauper est», «primus habere quod necesse est, proximus quod sat est», «distringit librorum multitudo», «nusquam est qui ubique est», y las líneas sobre la pobreza y la muerte.
- **Epicuro** citado por Séneca: «honesta res est laeta paupertas».
- **San Agustín**, *Confesiones* I,1: «inquietum est cor nostrum donec requiescat in te» (hueco cerrado).
- **Herbert Simon** (1971): la información consume atención; la abundancia de información crea pobreza de atención.
- **Lally et al.** (2010): 66 días de media para la automaticidad de un hábito, rango 18–254.
- **David Allen** (GTD, 2001): la regla de los dos minutos.
- **Cirillo**: Pomodoro (25 + 5, pausa larga cada cuatro).
- **Eisenhower / Quote Investigator**: la frase la citó él en 1954 atribuyéndola a un «expresidente de universidad»; el origen es anterior y anónimo.
- **Pomodoro, Zeigarnik, locus de control (Rotter, 1954), evaluación cognitiva (Lazarus y Folkman, 1984), indefensión aprendida**: fuentes secundarias declaradas.
- Nuevas piezas: 243 (fuentes), 244 (atribuciones), 245 (un día con la brújula), 246 (la atención), 247 (plan B) y 248 (leer mucho, no muchos), más la plantilla de diez minutos y las respuestas del Quijote.

## Incidencias medidas y corregidas

- El binario `generar_variantes` estaba compilado antes del arreglo de TLD y daba un **ROJO falso** («retomar.sh»). Recompilado desde su fuente: las dos variantes salen **VERDE**. Las variantes se generan desde el código, no a mano.

## Qué queda

- Nada de la 14. La rama está lista para que el dueño del repo la fusione a `main` cuando quiera.
- Sigue pendiente la **06** (la lleva la conversación original) y su PRIVADA.

## Cómo verificar

```bash
cd ~/projects/guia-bandita
git switch fork/14-brujula
B=~/projects/entorno-de-herramientas-de-trabajo/taller-rust/bin/validar_publicacion
$B publicaciones/14-la-brujula-tranquila.md --minimo 50000 --maximo 84000
$B publicaciones/14-la-brujula-tranquila-PRIVADA.md --minimo 50000 --maximo 84000
$B publicaciones/14-la-brujula-tranquila-META.md --minimo 0 --maximo 48000
```

## Reglas que se respetaron

- No se rellenó con texto no comprobado («todo junto o no es cierre»).
- Cada cifra lleva su fuente y su fecha.
- Lo que no se mide, se declara.

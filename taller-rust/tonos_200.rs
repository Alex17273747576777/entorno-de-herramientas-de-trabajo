//! tonos_200.rs · léxico de 200 estilos de habla para clasificar textos.
//!
//! No afirma nada del mundo: es una referencia de estilo. Cada tono tiene sus marcas
//! (frases típicas) y se cuenta cuántas aparecen en el texto.
//! Qué no hace: no reescribe el texto ni decide si está bien escrito; solo mide estilo.
//!
//! Uso: tonos_200 [TEXTO.md]   (sin argumento: comprueba el léxico)

use std::process::ExitCode;

pub const TONOS_200: &[(&str, &[&str])] = &[
    ("profesional", &["estimado cliente", "segun lo acordado", "a la mayor brevedad"]),
    ("cercano", &["que tal", "nos vemos pronto", "un abrazo fuerte"]),
    ("ironico", &["vaya sorpresa", "claro que si", "como no"]),
    ("academico", &["en este sentido", "cabe senalar", "la literatura indica"]),
    ("periodistico", &["fuentes consultadas", "segun el informe", "en las ultimas horas"]),
    ("empatico", &["entiendo como te sientes", "te acompanio", "sin juzgarte"]),
    ("exhortativo", &["vamos alla", "es momento de actuar", "no lo dejes para manana"]),
    ("narrativo", &["entonces ocurrio", "tiempo despues", "cuenta la historia"]),
    ("persuasivo", &["piensalo bien", "la mejor opcion", "no encontraras otra igual"]),
    ("prudente", &["conviene esperar", "sin precipitarnos", "habria que comprobarlo"]),
    ("entusiasta", &["que gran noticia", "me encanta", "vamos con todo"]),
    ("solemne", &["en este acto", "guarde silencio", "con toda solemnidad"]),
    ("coloquial", &["oye", "que pasa", "nos vemos luego"]),
    ("tecnico", &["configuracion del sistema", "margen de error", "interfaz de usuario"]),
    ("didactico", &["por ejemplo", "paso a paso", "fijate bien"]),
    ("humoristico", &["ja ja ja", "menuda ocurrencia", "no me hagas reir"]),
    ("admirativo", &["que maravilla", "increible de verdad", "me deja sin palabras"]),
    ("afligido", &["que pena tan grande", "lo siento mucho", "me duele decirlo"]),
    ("agresivo", &["fuera de aqui", "no me provoques", "lo vas a lamentar"]),
    ("airado", &["esto es inadmisible", "basta ya", "me indigna"]),
    ("alarmado", &["cuidado con eso", "hay peligro", "no es una prueba"]),
    ("alentador", &["tu puedes", "sigue asi", "lo estas haciendo bien"]),
    ("alegre", &["que alegria", "me alegro mucho", "todo va sobre ruedas"]),
    ("aliviado", &["menos mal", "por fin respiro", "que descanso"]),
    ("amenazante", &["te arrepentiras", "no te acerques", "esto no queda asi"]),
    ("amoroso", &["te quiero", "mi vida", "con todo carino"]),
    ("analitico", &["descompongamos el problema", "causa y efecto", "los datos muestran"]),
    ("anecdotico", &["me acuerdo cuando", "una vez paso", "lo cuento de pasada"]),
    ("angustiado", &["no puedo mas", "me falta el aire", "que agobio"]),
    ("ansioso", &["y ahora que", "cuanto falta", "no aguanto la espera"]),
    ("apologetico", &["te pido perdon", "fue mi error", "asumo la responsabilidad"]),
    ("arbitrario", &["porque lo digo yo", "sin mas razon", "asi me parece a mi"]),
    ("arrogante", &["no sabes lo que dices", "yo se mejor", "mira quien habla"]),
    ("asertivo", &["pienso que", "necesito que", "digo lo que siento"]),
    ("asombrado", &["no me lo esperaba", "vaya", "quien lo diria"]),
    ("astuto", &["ya lo habia pensado", "te adelanto", "se donde quieres llegar"]),
    ("atemorizado", &["me aterra", "no quiero estar aqui", "por favor no"]),
    ("autoritario", &["hazlo ahora", "porque lo mando yo", "no se discute"]),
    ("belicoso", &["vamos a la guerra", "contraataca", "sin tregua"]),
    ("benevolente", &["no te preocupes", "te ayudare", "cuenta conmigo"]),
    ("burlon", &["anda ya", "pobrecito", "que ridiculo"]),
    ("calido", &["me alegro de verte", "siempre estas ahi", "un trato amable"]),
    ("cauto", &["quizas", "depende", "mejor mirar antes"]),
    ("cinico", &["ya nadie es sincero", "claro, por dinero", "que bonito discurso"]),
    ("compasivo", &["lo siento de verdad", "estoy contigo", "que dificil ha sido"]),
    ("conciliador", &["busquemos un acuerdo", "no hace falta discutir", "ambas partes tienen razon"]),
    ("condescendiente", &["pobrecillo", "no lo entenderias", "dejame explicartelo"]),
    ("confiado", &["seguro que sale bien", "sin duda", "lo tengo controlado"]),
    ("confuso", &["no me queda claro", "que significa eso", "me he perdido"]),
    ("contemplativo", &["mira el horizonte", "respira despacio", "todo pasa"]),
    ("controvertido", &["es discutible", "hay quien defiende lo contrario", "polemica asegurada"]),
    ("convincente", &["los hechos lo demuestran", "no hay duda", "te lo garantizo"]),
    ("cordial", &["mucho gusto", "gracias por venir", "quedo a tu disposicion"]),
    ("critico", &["esto falla", "no me convence", "hay que revisarlo"]),
    ("curioso", &["y eso por que", "cuentame mas", "que interesante"]),
    ("decepcionado", &["esperaba otra cosa", "que desilusion", "no era lo que prometiste"]),
    ("decidido", &["lo hacemos", "sin dudar", "adelante"]),
    ("defensivo", &["no es mi culpa", "yo no fui", "no me ataca"]),
    ("desafiante", &["y si te atreves", "demuestralo", "no me asusta"]),
    ("desdenoso", &["no me interesa", "que vulgar", "ni te moleste"]),
    ("desesperado", &["ya no hay salida", "por favor ayuda", "no se que hacer"]),
    ("despreocupado", &["total, para que", "relajate", "ya se vera"]),
    ("determinante", &["esto lo cambia todo", "sin esto no hay avance", "es la clave"]),
    ("diplomatico", &["con todo respeto", "cabe otra lectura", "mantengamos la calma"]),
    ("directo", &["sin rodeos", "al grano", "te lo digo claro"]),
    ("dolorido", &["me duele mucho", "que tristeza", "me rompe por dentro"]),
    ("dubitativo", &["tal vez", "no estoy seguro", "quizas si, quizas no"]),
    ("efusivo", &["que alegria tan grande", "abrazos para todos", "lo celebro"]),
    ("eficiente", &["sin perder tiempo", "al minimo coste", "directo al resultado"]),
    ("elegante", &["con distincion", "una forma exquisita", "sin estridencias"]),
    ("elocuente", &["las palabras precisas", "un discurso brillante", "habla por si mismo"]),
    ("energico", &["a por ello", "con fuerza", "no paramos"]),
    ("enfadado", &["me molesta", "esto es el colmo", "no lo aguanto"]),
    ("enigmatico", &["todo depende", "el tiempo dira", "hay algo mas"]),
    ("esperanzado", &["todo puede mejorar", "confio en ello", "hay una salida"]),
    ("esceptico", &["lo dudo", "habria que verlo", "no me lo creo"]),
    ("estricto", &["sin excepciones", "cumple la norma", "es lo que hay"]),
    ("evasivo", &["no sabria decir", "eso es otra cuestion", "depende de muchos factores"]),
    ("exagerado", &["el doble de largo", "no acaba nunca", "es enorme"]),
    ("exigente", &["no es suficiente", "aun falta", "sube el nivel"]),
    ("explicativo", &["es decir", "en otras palabras", "esto ocurre porque"]),
    ("familiar", &["carino", "en casa", "como siempre hacemos"]),
    ("fatalista", &["todo va a salir mal", "no hay remedio", "para que intentarlo"]),
    ("festivo", &["felicidades", "celebremos", "que viva la fiesta"]),
    ("firme", &["sostengo mi postura", "decision firme", "no me muevo"]),
    ("formal", &["por la presente", "atentamente", "le saludo con respeto"]),
    ("frio", &["toma los datos", "sin implicacion", "hecho"]),
    ("frustrado", &["otra vez no", "no lo consigo", "me supera"]),
    ("generoso", &["todo para ti", "no espero nada a cambio", "te doy lo que tengo"]),
    ("grave", &["es un asunto serio", "no es momento de bromas", "debo advertirte"]),
    ("grosero", &["vete al diablo", "no tienes ni idea", "a ti que te importa"]),
    ("halagador", &["eres brillante", "nadie lo haria mejor", "que talento tienes"]),
    ("humilde", &["no soy nadie especial", "me queda mucho por aprender", "es solo mi opinion"]),
    ("idealista", &["un mundo mejor es posible", "creo en la gente", "hay que intentarlo"]),
    ("imperativo", &["hazlo ya", "no lo dudes", "tienes que ir"]),
    ("incisivo", &["el fondo del asunto", "sin adornos", "lo que importa es esto"]),
    ("increible", &["no puede ser", "me cuesta creerlo", "es alucinante"]),
    ("indiferente", &["me da igual", "como quieras", "ni fu ni fa"]),
    ("indignado", &["es injusto", "no lo tolero", "deberia dar verguenza"]),
    ("informal", &["eh, tio", "sin formalismos", "a lo mejor luego"]),
    ("ingenioso", &["agudeza pura", "juego de palabras", "ocurrencia feliz"]),
    ("inquisitivo", &["quien lo dice", "de donde viene", "que hay detras"]),
    ("inspirador", &["levanta la vista", "puedes lograrlo", "empieza hoy"]),
    ("instructivo", &["primero", "luego", "presta atencion"]),
    ("intenso", &["al limite", "sin pausa", "sin respiro"]),
    ("intrigante", &["no todo es lo que parece", "algo se esconde", "sigue tirando del hilo"]),
    ("jovial", &["animo", "con buen humor", "que divertido"]),
    ("justo", &["en igualdad", "sin favoritismos", "cada uno lo suyo"]),
    ("lirico", &["la luz del alba", "un mar de sombras", "canta el corazon"]),
    ("lucido", &["con claridad", "bien pensado", "lo veo nitido"]),
    ("malhumorado", &["vale, vale", "no me molestes", "que pesado"]),
    ("maternal", &["hijo mio", "abrigate", "te cuido"]),
    ("melancolico", &["que tiempos aquellos", "nada volvera", "una tristeza dulce"]),
    ("mesurado", &["ni tanto ni tan poco", "con medida", "calma"]),
    ("minucioso", &["revisemos cada detalle", "linea por linea", "sin dejar nada"]),
    ("misterioso", &["se dice que", "nadie sabe", "entre sombras"]),
    ("moderado", &["sin exagerar", "con equilibrio", "una postura intermedia"]),
    ("modesto", &["no es para tanto", "hice lo que pude", "sin presumir"]),
    ("motivador", &["vamos", "un paso mas", "tu esfuerzo cuenta"]),
    ("mordaz", &["con retranca", "golpe bajo", "critica afilada"]),
    ("nostalgico", &["recuerdo aquellos dias", "me acuerdo de ti", "que lejos queda"]),
    ("objetivo", &["los numeros lo dicen", "sin opinion", "de hecho"]),
    ("obstinado", &["insistire", "no me rindo", "lo repetire hasta que salga"]),
    ("optimista", &["seguro que mejora", "todo saldra bien", "hay motivos para creer"]),
    ("orgulloso", &["lo consegui", "estoy satisfecho", "me siento honrado"]),
    ("paciente", &["poco a poco", "espera un momento", "no hay prisa"]),
    ("paternal", &["criatura", "te lo digo por tu bien", "aprende de mi"]),
    ("patetico", &["que pena me das", "da verguenza ajena", "no es digno"]),
    ("pesimista", &["nada saldra bien", "para que", "peor es posible"]),
    ("picante", &["con picardia", "doble sentido", "insinuacion"]),
    ("poetico", &["la luna llora", "el viento susurra", "verso a verso"]),
    ("polemico", &["provoca discusion", "no hay consenso", "opiniones enfrentadas"]),
    ("ponderado", &["tras pensarlo mucho", "en justa medida", "sin dejarse llevar"]),
    ("pragmatico", &["lo que funciona", "resultados", "vamos a lo practico"]),
    ("preciso", &["exactamente", "en concreto", "con cifras"]),
    ("preocupado", &["me inquieta", "no me gusta esto", "habra que estar atento"]),
    ("provocador", &["y tu que opinas", "atrevete", "te duele"]),
    ("puntual", &["a la hora exacta", "sin retrasos", "justo ahora"]),
    ("quejumbroso", &["siempre me pasa a mi", "que mal todo", "nadie me ayuda"]),
    ("quisquilloso", &["eso esta mal hecho", "no es exacto", "otra vez igual"]),
    ("radical", &["todo o nada", "hay que romperlo", "sin medias tintas"]),
    ("realista", &["los hechos son los hechos", "no nos enganemos", "lo que hay"]),
    ("reflexivo", &["pensemoslo", "por que sera", "hay varias lecturas"]),
    ("resignado", &["es lo que toca", "no me queda otra", "asi es la vida"]),
    ("respetuoso", &["con su permiso", "gracias", "le escucho"]),
    ("reticente", &["no se yo", "con reservas", "me cuesta aceptarlo"]),
    ("revelador", &["esto lo explica", "ahora encaja", "descubre la verdad"]),
    ("riguroso", &["metodo", "prueba", "tolerancia cero"]),
    ("romantico", &["corazon", "te extrano", "una cena a la luz de las velas"]),
    ("sarcastico", &["genial, otra vez tu", "que oportuno", "gracias por nada"]),
    ("satirico", &["mordaz retrato", "risa critica", "exagera lo real"]),
    ("seductor", &["quedate un poco mas", "me gustas", "susurro suave"]),
    ("sencillo", &["sin complicaciones", "lenguaje claro", "lo basico"]),
    ("sereno", &["con calma", "todo en orden", "respira hondo"]),
    ("severo", &["no lo repetire", "consecuencias habra", "esto es inaceptable"]),
    ("sincero", &["te lo digo de verdad", "sin mentir", "lo siento asi"]),
    ("sorprendido", &["como es posible", "no lo sabia", "vaya hallazgo"]),
    ("sosegado", &["sin sobresaltos", "con sosiego", "a tu ritmo"]),
    ("sugerente", &["figurate", "suena tentador", "y si fuera asi"]),
    ("suspicaz", &["me huele mal", "hay gato encerrado", "no me fio"]),
    ("taciturno", &["silencio", "mejor no hablo", "bah"]),
    ("tajante", &["no, y punto", "nunca jamas", "decision cerrada"]),
    ("temeroso", &["tengo miedo", "y si sale mal", "no me atrevo"]),
    ("tenso", &["cuidado", "no respiro", "que presion"]),
    ("testimonial", &["yo lo vivi", "te cuento mi caso", "fue real"]),
    ("tibio", &["ni frio ni caliente", "mas o menos", "sin entusiasmo"]),
    ("timido", &["perdon", "no quisiera molestar", "si te parece"]),
    ("tolerante", &["cada cual a su modo", "vive y deja vivir", "respeto tu opcion"]),
    ("torpe", &["uy", "se me escapo", "no lo hice bien"]),
    ("tranquilo", &["no te agobies", "todo va bien", "despacio"]),
    ("tragico", &["que desgracia", "no hay vuelta atras", "destino cruel"]),
    ("travieso", &["me voy a esconder", "jeje", "pillado"]),
    ("urgente", &["corre", "ahora mismo", "no hay tiempo"]),
    ("vacilante", &["esto...", "bueno...", "no se, no se"]),
    ("vehemente", &["lo exijo", "con todas mis fuerzas", "sin excusas"]),
    ("vulnerable", &["me cuesta decirlo", "no estoy bien", "necesito ayuda"]),
    ("zumbon", &["con guasa", "no te lo tomes a mal", "medio en broma"]),
    ("apreciativo", &["gracias de corazon", "lo valoro mucho", "muy amable"]),
    ("compungido", &["que lastima", "me pesa", "ojala no hubiera pasado"]),
    ("conmovido", &["se me eriza la piel", "que emotivo", "me llega al alma"]),
    ("displicente", &["poco importa", "que pesadez", "lo que tu digas"]),
    ("encomiastico", &["digno de elogio", "una obra maestra", "sin igual"]),
    ("epico", &["hazana", "batalla final", "leyenda viva"]),
    ("escueto", &["breve", "justo eso", "sin mas"]),
    ("exaltado", &["arriba", "no esperes", "hasta el final"]),
    ("fabulador", &["habia una vez", "imagina que", "inventemos un mundo"]),
    ("grandilocuente", &["magnifico", "colosal", "digno de la historia"]),
    ("heretico", &["contra la doctrina", "dudo del dogma", "otra verdad"]),
    ("hilarante", &["me parto", "que risa", "no puedo parar de reir"]),
    ("hiperbolico", &["descomunal", "no hay palabras", "mil por ciento"]),
    ("ilusionado", &["lo espero con ganas", "ya llega", "sueno con ello"]),
    ("imperioso", &["es obligatorio", "tiene que ser asi", "no admite espera"]),
    ("impersonal", &["se observa", "uno diria", "los datos indican"]),
    ("lapidario", &["sentencia final", "en una frase", "sin vuelta"]),
    ("laudatorio", &["merece un premio", "admirable", "que grande"]),
    ("liturgico", &["en el nombre de", "amen", "rito sagrado"]),
    ("magistral", &["con maestria", "leccion perfecta", "genio"]),
    ("notarial", &["doy fe", "consta en acta", "documento oficial"]),
    ("oracular", &["asi sera", "lo anuncio el oraculo", "secreto revelado"]),
    ("zafio", &["sin modales", "que ordinariez", "poco fino"]),
];

/// Estilos con al menos 3 marcas, de más a menos, máximo 12 (igual que la casa).
pub fn tonos_200(texto: &str) -> Vec<(String, usize)> {
    let bajo = texto.to_lowercase();
    let mut cuenta: Vec<(String, usize)> = TONOS_200
        .iter()
        .map(|(nombre, marcas)| {
            (
                nombre.to_string(),
                marcas.iter().map(|m| bajo.matches(m).count()).sum(),
            )
        })
        .filter(|(_, n)| *n >= 3)
        .collect();
    cuenta.sort_by(|a, b| b.1.cmp(&a.1)); // estable: empates conservan el orden del léxico
    cuenta.truncate(12);
    cuenta
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        let total = TONOS_200.len();
        let mut nombres: Vec<&str> = TONOS_200.iter().map(|(n, _)| *n).collect();
        nombres.sort();
        nombres.dedup();
        let duplicados = total - nombres.len();
        assert!(total == 200, "se esperaban 200 tonos, hay {total}");
        assert!(duplicados == 0, "hay {duplicados} tonos duplicados");
        println!("{total} tonos, {duplicados} duplicados");
        return ExitCode::from(0);
    }
    let Ok(texto) = std::fs::read_to_string(&args[0]) else {
        println!("no existe: {}", args[0]);
        return ExitCode::from(2);
    };
    let t = tonos_200(&texto);
    println!("{}: {} tonos con marca", args[0], t.len());
    for (tono, n) in t {
        println!("  {n:3} {tono}");
    }
    ExitCode::from(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hay_200_tonos_y_ninguno_repetido() {
        let mut nombres: Vec<&str> = TONOS_200.iter().map(|(n, _)| *n).collect();
        nombres.sort();
        nombres.dedup();
        assert_eq!(TONOS_200.len(), 200);
        assert_eq!(nombres.len(), 200);
    }

    #[test]
    fn ningun_tono_esta_vacio() {
        assert!(TONOS_200.iter().all(|(_, marcas)| !marcas.is_empty()));
    }

    #[test]
    fn las_marcas_suben_su_tono() {
        let t = tonos_200("Por ejemplo, paso a paso: fijate bien en esto.");
        let didactico = t.iter().find(|(n, _)| n == "didactico").map(|(_, c)| *c).unwrap_or(0);
        assert!(didactico >= 3, "{t:?}");
    }

    #[test]
    fn un_texto_neutro_no_devuelve_tonos() {
        assert!(tonos_200("xyz qqq").is_empty());
    }

    #[test]
    fn como_mucho_devuelve_doce() {
        let texto = TONOS_200.iter().flat_map(|(_, m)| m.iter()).cloned().collect::<Vec<_>>().join(" ");
        assert!(tonos_200(&texto).len() <= 12);
    }

    #[test]
    fn casos_de_borde_no_panican() {
        assert!(tonos_200("").is_empty());
        let enorme = "que gran noticia me encanta vamos con todo ".repeat(2000);
        assert!(!tonos_200(&enorme).is_empty());
    }

}

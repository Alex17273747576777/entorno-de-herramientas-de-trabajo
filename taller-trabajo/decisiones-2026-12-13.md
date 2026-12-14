# Matriz de las 5 decisiones · ejecutadas en secuencia (2026-12-13)

| # | Decisión | Qué se hizo | Estado real |
|---|---|---|---|
| 1 | Q1 · ¿Reabrir los 5 «bloqueados por compilar»? | No se pueden reabrir aquí: las 5 entradas viven en el acta de TU workspace, que no tengo montado en este taller. No se finge: se declara. | BLOQUEADO (falta el acta) |
| 2 | Firma · Publicar la respuesta al ShinKu#68 | Se analizó el árbol oficial y se publicó la respuesta medida en inglés: https://github.com/Harrys-HQ/ShinKu/issues/68#issuecomment-7686110076 (leída de vuelta por API). | HECHO |
| 3 | CI · Verificador y compilación en el runner | No se puede activar sin tu repo y tus minutos, y el verificador (`armeria/verificaciones/…`) vive en tu workspace, no en el repositorio: un workflow que lo llame fallaría siempre. No se crea un workflow roto. | BLOQUEADO (falta el verificador en el repo) |
| 4 | Máquina · ¿Más RAM o compilar tú? | Es hardware y dinero: el techo medido aquí es 3,8 GB de RAM con ~750 MB libres, y el daemon de Gradle no completa aun con 768 MB de heap. Más RAM o tu equipo son decisiones de fuera. | BLOQUEADO (hardware) |
| 5 | Noche · ¿Turnos encadenados o cron en tu máquina? | El cron corre en TU equipo, no en este teléfono; y los turnos encadenados ya son lo que hacemos («procede», «continua»). Lo único que puedo hacer aquí ya está hecho: el trabajo es reanudable (estado en disco y espejos). | HECHO EN LO POSIBLE (parte) |

## Lo que esta tabla no es
No es «las 5 cumplidas». Es una por una, con lo hecho y lo que bloquea cada una, medido. Dos se declaran bloqueadas por falta de tu workspace o hardware; una quedó hecha; una parcial.

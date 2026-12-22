# Modelo de escenarios para las publicaciones · 2026-12-22

**Para qué:** ordenar la idea de «cada canción nueva genera 1.000–1.500 ingresos mensuales» y ver qué implicaría, sin presentar como pronóstico lo que es un supuesto.
**Aviso que va delante:** esa cifra **no está medida**. No consta ninguna fuente de ingresos para La Bandita (es libre y gratuita; no hay cobro, publicidad ni suscripción en el material). Un flujo de caja construido sobre ella es la aritmética de un supuesto, no una proyección.

**Nota de lectura:** se interpreta «ingresos» como dinero, por las palabras que acompañan («flujo de caja», «costos de licenciamiento», «retorno»). Si significara visitas o entradas, el modelo sería otro y habría que rehacerlo.

## 1 · Supuestos explícitos (todos ajustables)

| Variable | Valor del escenario | Estado |
|---|---|---|
| Canciones nuevas por mes | 4 | ejemplo; el ritmo real de la 06 fue de 4 en una ronda, no garantizado |
| Ingreso mensual por canción | 1.000 · 1.250 · 1.500 | **supuesto del usuario, no medido** |
| Permanencia del ingreso por canción | indefinida | sin dato; en la realidad suele decaer |
| Coste de licenciamiento por canción | 0 | **sin dato**; se resta si existe |
| Costes fijos | 0 | sin dato |

## 2 · Lo que implicaría el supuesto (aritmética exacta)

Con 4 canciones nuevas al mes y cada una ingresando su tarifa cada mes:

| Horizonte | Canciones | Ingreso mensual (1.000) | Ingreso mensual (1.250) | Ingreso mensual (1.500) | Caja acumulada (1.000) | Caja (1.250) | Caja (1.500) |
|---|---:|---:|---:|---:|---:|---:|---:|
| 12 meses | 48 | 48.000 | 60.000 | 72.000 | 312.000 | 390.000 | 468.000 |
| 24 meses | 96 | 96.000 | 120.000 | 144.000 | 1.200.000 | 1.500.000 | 1.800.000 |
| 36 meses | 144 | 144.000 | 180.000 | 216.000 | 2.664.000 | 3.330.000 | 3.996.000 |

*(Cifras en la misma unidad que el supuesto. Caja acumulada = tarifa × 2·N·(N+1).)*

## 3 · Qué demuestra la tabla

- **El supuesto domina todo.** Un ±20 % en la tarifa mueve el resultado un ±20 %: no hay estructura que lo amortigüe.
- **La permanencia es la variable oculta.** Si el ingreso decae (lo normal), las cifras de caja caen mucho; no hay dato para modelarlo.
- **Las cifras resultantes son enormes** (millones en 3 años) para un proyecto gratuito: eso no valida el modelo, lo pone en duda. Antes de proyectar hay que explicar de dónde sale el primer euro.
- **El coste de licencia se resta canción a canción**: sin dato, la caja es un máximo teórico.

## 4 · Qué haría falta para que fuera un modelo y no un escenario

1. **Un mecanismo de ingreso real y medible**: quién paga y por qué (donaciones, suscripción, venta de apps, servicios…). Hoy no consta ninguno.
2. **Datos de retención y decaimiento** por canción o por publicación.
3. **Costes reales**: licencias, infraestructura, tiempo.
4. Con eso, el script de proyección con tablas de sensibilidad y revisión trimestral (el hito del plan) tendría sentido.

## 5 · Lo que sí está en marcha (y no es financiero)

- La verificación de fuentes de la 06 (MusicBrainz, Deezer, iTunes y análisis de blogs).
- El chequeo automático de disponibilidad de MusicBrainz cada 8 horas (`aut_29d84eb7e001320nGHY1zs5vj5`), que avisa si el servicio cae.

## 6 · La calculadora

`taller-rust/escenarios` reproduce estas tablas y la sensibilidad con los parámetros que se le den: `./bin/escenarios --tarifa 1250 --permanencia 12 --coste-por-cancion 100`. Sus pruebas fijan la aritmética del documento.

## 7 · Huecos declarados

- No hay dato de ingresos, costes ni retención: este documento no inventa ninguno.
- La estimación «1.000–1.500 por canción» no tiene fuente en el material; si la tiene fuera, hay que traerla y citarla.

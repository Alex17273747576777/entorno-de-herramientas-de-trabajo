# Proyectos · capa por proyecto del espacio de trabajo

*Convención heredada del 2026-11-13. Aquí vive lo que se pierde cuando un contenedor se recicla:
recetas de entorno, límites medidos de la máquina, registro de fallas y registro de respaldos.*

**Empieza por [`equipo/CHECKPOINT.md`](equipo/CHECKPOINT.md): dice qué está hecho, qué toca ahora y qué
no se puede volver a ignorar.**

## Estado al 2026-12-03 (noche)

| Proyecto | Estado | Carpeta |
|---|---|---|
| **Kototoro** | **CERRADO** — 2 PR fusionados upstream, 35 issues cerrados, workflow de tests arreglado | [`kototoro/`](kototoro/) |
| **Kisara** | **DOCUMENTADO** — parche de dependencia + runner de capturas; pendiente el escaneo integral | [`kisara/`](kisara/) |
| **ShinKu** | **ADMINISTRACIÓN ASUMIDA** — fork `identical` con upstream 2.8.6; pendiente el trabajo de fondo | [`shinku/`](shinku/) |
| **AniZen** | fork `identical` con upstream 0.6.2; sin trabajar aún | — |
| **Nox** | meta final; sin empezar | — |
| **Equipo** | presupuesto, credenciales, habilidades y herramientas | [`equipo/`](equipo/) |

## La regla que ordena todo

`/home/user` es una **caja de entrega de 128 MB / 10.000 ficheros**, no un taller. Los clones y las
compilaciones van en `/tmp`, que se borra en cada reinicio y no importa. Todo lo que no se pueda
regenerar se sube el mismo turno: al repo si es texto, a Dropbox/Drive si es binario.
Ver [`equipo/ENTORNO-Y-PRESUPUESTO.md`](equipo/ENTORNO-Y-PRESUPUESTO.md) con los números de la pérdida.

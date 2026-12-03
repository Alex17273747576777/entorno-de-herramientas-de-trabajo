# El presupuesto del entorno · la regla que se rompió

*Escrito el 2026-12-03 después de perder 78.295 ficheros. Esta es la contraparte.*

## La falla, con números

```
This session created 5675.3 MB across 78,529 files,
past the 128.0 MB / 10,000-file limit. 78,295 files were not saved.
```

| Dato | Valor |
|---|---|
| Creado en local | **5.675,3 MB** |
| Ficheros creados | **78.529** |
| Presupuesto real | **128 MB / 10.000 ficheros** |
| No guardados | **78.295** (el 99,7 %) |

## La causa, dicha sin rodeos

Se clonaron cinco repositorios Android **dentro de `/home/user`**:

| Clon | Tamaño |
|---|---|
| kisara | 568 MB |
| kototoro | 359 MB |
| mf (extensiones) | 331 MB |
| nox | 136 MB |
| shinku | 113 MB |
| anizen | 36 MB |
| **Total** | **≈ 1,5 GB, y cada build multiplica por tres** |

Un clon de Kisara con su `build/` ocupa **3,5 GB**. Eso no es un despiste: es ignorar el límite que estaba
escrito en la propia herramienta.

## La regla, ahora explícita y sin interpretación

**`/home/user` NO es un taller. Es una caja de entrega pequeña.** 128 MB y 10.000 ficheros, y todo lo que
pase de ahí **se borra sin avisar**.

Por tanto:

| Dónde | Qué va |
|---|---|
| **`/tmp`** | clones, compilaciones, SDK, JDK, APK, todo lo pesado y regenerable. **Se borra en cada reinicio y no pasa nada** |
| **`/home/user/espacio-unico/`** | **solo** texto: informes, recetas, registros, capturas (pesan MB, no GB). Objetivo: por debajo de 40 MB |
| **GitHub** (`entorno-de-herramientas-de-trabajo`) | la verdad persistente: `proyectos/<nombre>/{HERRAMIENTAS,entorno,fallas,RESPALDOS}` |
| **GitHub / GitLab / Codeberg** | los repos de código y sus ramas |
| **Dropbox / Google Drive** | lo que no cabe en un repo: capturas, binarios, paquetes |

## La secuencia obligatoria de cada turno

1. **Abrir:** leer `checkpoint.md` del repo de entorno. Retomar de ahí, nunca de cero.
2. **Trabajar:** en `/tmp`. Nunca clonar en `/home/user`.
3. **Cerrar:** `./bin/cerrar-turno.sh` — sube informes al repo, empaqueta capturas a Dropbox y Drive con
   sha256, **y después vacía `/tmp` y las copias locales pesadas**.
4. **Verificar:** `du -sh /home/user` por debajo de 40 MB y `find /home/user -type f | wc -l` por debajo de
   1.500. Si no, se limpia antes de terminar.

## Lo que esta falla costó de verdad

**Nada irrecuperable.** Y esa es la lección buena: los respaldos v10–v13 en Dropbox, el repo de entorno y
las ramas del fork sobrevivieron. Lo que se perdió fue el taller, no el trabajo.

Lo único que había que no estaba en la nube: **los 5 APK de Kisara** (187–579 MB). Se decidió no
respaldarlos porque se regeneran en 30 minutos con la receta — y así consta en `proyectos/kisara/RESPALDOS.md`.

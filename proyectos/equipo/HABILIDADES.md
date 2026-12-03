# Habilidades · índice maestro (consolidado 2026-12-03)

Cada habilidad con **la comprobación que la respalda**. Nada de «aprendí que es importante».

## A · Supervivencia del entorno

| # | Habilidad | Comprobación que la sostiene |
|---|---|---|
| A1 | **Clonar en `/tmp`, nunca en `/home/user`** | 78.295 ficheros perdidos por clonar 1,5 GB dentro del presupuesto de 128 MB |
| A2 | **`/home/user` es caja de entrega, no taller** | límite escrito: 128 MB / 10.000 ficheros |
| A3 | **Todo lo que importa se sube el mismo turno** | el reinicio se llevó 5 clones; sobrevivieron Dropbox y las ramas del fork |
| A4 | **El estado local no es persistencia: el remoto sí** | Kishu/AniZen/Kototoro sincronizados sobrevivieron al reinicio; los clones no |
| A5 | **Montar el entorno cuesta 1 minuto con script** | `montar_entorno.sh` → swap 8G + JDK21 + SDK36/37.2 + gradle.properties |

## B · GitHub, medido

| # | Habilidad | Comprobación |
|---|---|---|
| B1 | Un token **fine-grained no escribe en repo público ajeno** | `403` en issues **y** en PRs, con `200` al leer |
| B2 | Un workflow **no se puede lanzar si no está en la rama por defecto** | 0 workflows visibles y `dispatch` 404 → 7 visibles y `204` tras llevarlo a `main` |
| B3 | `merge-upstream` por API da **404**, pero `git push` al fork funciona | ShinKu 2→0, AniZen 76→0, ambos `identical` |
| B4 | Con `--depth 1` el push se rechaza; hay que clonar con historia | «use git pull before pushing» |
| B5 | El compare es `upstream/rama...usuario:fork:rama` | una barra de más devuelve 404 sin explicar |
| B6 | Descargar un artefacto de Actions: el blob **no acepta** la cabecera | `302` → `401 Server failed to authenticate` si se reenvía |
| B7 | `git diff` no ve ficheros nuevos | usar `git status`/`git add -N` |

## C · Android, medido

| # | Habilidad | Comprobación |
|---|---|---|
| C1 | **Android 17 = API 37**, y existe `37.2` pero **no** `37` | `Failed to find target with hash string 'android-37'` |
| C2 | Las plataformas con extensión son **decimales** y rompen un `Int?` | `Assignment type mismatch: actual type is 'Double'` |
| C3 | **No hay imagen de sistema para API 37** | los 4 catálogos de Google llegan a 36 |
| C4 | El sandbox **no puede emular**; el runner de GitHub **sí** | sin `/dev/kvm` aquí; `crw-rw---- root kvm` allí |
| C5 | `android-actions/setup-android@v3` falla: el SDK ya está puesto | `sdkmanager failed with exit code 1` |
| C6 | `adb shell run-as` **no admite scripts anidados** | `syntax error: unexpected 'do'` |
| C7 | **Dos capturas con el mismo tamaño no son dos pantallas** | 5 PNG de 143.708 B idénticos |
| C8 | Un `success` de CI puede esconder un recorrido roto | 3 runs verdes con el asistente sin atravesar |
| C9 | Pulsar **por texto** sobrevive a resolución e idioma; por coordenada no | asistente de Kisara |

## D · Método

| # | Habilidad | Comprobación |
|---|---|---|
| D1 | Un commit «perdido» puede estar en upstream **y mejorado a medias** | nuestro workflow corría el lector; el del autor solo eso |
| D2 | Antes de cerrar un proyecto, listar **todo** lo ejecutable sin hardware | los 150 tests de escritorio de Kototoro, nunca ejecutados |
| D3 | Leer el log del paso que falló, no culpar al paso siguiente | KVM pasó; falló el setup del SDK |
| D4 | Registrar la falla con su contraparte **antes** de proseguir | FALLA-001…004 de La Bandita |
| D5 | Toda cifra publicada deja su JSON/fuente en el árbol | regla G18 de La Bandita |

## E · Lo que NO se hace (y ya está comprobado que no se puede)

- Emular Android en este sandbox sin KVM.
- Instalar una ROM o kernel de un tercero sin dispositivo.
- Escribir en issues/PRs de un repo público ajeno con token fine-grained.
- Compilar Kisara con `compileSdk 37`.

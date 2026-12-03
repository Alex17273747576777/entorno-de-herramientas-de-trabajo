# Kisara · qué aporta y qué se copió

*Proyecto de un tercero: `ifritraen/kisara`, Apache-2.0. Aquí no se copia código suyo: se copian
**parches propios** y los hallazgos medidos.*

## Parches propios (rama, no copia)

| Rama en el fork `Alex17273747576777/kisara` | Commit | Qué hace |
|---|---|---|
| `fix/flexible-adapter-dependency` | `5e0e4cf4` | `c8013533` de JitPack (inexistente) → `eu.davidea:flexible-adapter:5.1.0` de Maven Central |
| `ci/emulator-captures` | `28e0d4c6` | workflow que instala el APK en emulador y captura pantallas |
| `main` (fork) | `13efea162` | el arreglo de dependencia **+** el workflow, para que CI funcione desde la rama por defecto |

## Medido, no supuesto

| Dato | Valor |
|---|---|
| Identidad del APK | `com.raen.kisara.dev`, `versionName 0.0.1-dev-10699`, `versionCode 12120` |
| SDK declarado | `minSdk 26`, `compileSdk 36`, `targetSdk 36` |
| Tamaño de los 5 APK | universal 578,2 · arm64-v8a 213,0 · armeabi-v7a 187,0 · x86 221,0 · x86_64 230,0 MB |
| Build local | **BUILD SUCCESSFUL in 30m 35s**, 483 tareas |
| Build en CI (emulador) | 3 runs en verde: `47140914928`, `47144302865`, `47147715877` |
| Defecto raíz | `gradle/libs.versions.toml:72` apunta a un artefacto que JitPack declara `Error — No build artifacts found` |

## Licencia y frontera

Apache-2.0 permite el parche y la propuesta. **Lo que no se hace:** escribir en issues o PRs de un
tercero sin poder hacerlo (el token fine-grained da `403` en repos públicos ajenos) ni publicar con
etiquetas que disparen automatismos de su proyecto.

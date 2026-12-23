# Yugen · análisis y plan de trabajo · 2026-12-23

**Proyecto:** `Project-DeepSync/Yugen` @ `5e22b93f48` (main, 23-dic) · GPL-3.0 · ★28.
**Tamaño medido:** 2.723 ficheros · 1.585 `.kt` · 207.264 líneas Kotlin. Base Kotatsu (`org.koitharu.kotatsu`) con integración de extensiones Mihon/Aniyomi y componentes CloudStream.
**Rol asumido:** diseño y planificación de código, y análisis. **No se compiló ni ejecutó** nada en este entorno: todo lo que sigue es lectura estática, con la línea exacta.

---

## 1 · Repositorios de extensiones: por qué rechaza el de anime

### Causa exacta (no es la URL)

`ExtensionStoreModels.kt`, `ExtensionStoreRegistryState.add()` (líneas ~113-121):

```kotlin
val duplicate = stores.any {
    normalizeExtensionStoreUrl(it.indexUrl).equals(normalizedUrl, ignoreCase = true) ||
        (fingerprint != null && it.fingerprint.equals(fingerprint, ignoreCase = true))
}
```

El anime, el manga y las novelas de Project Nox los firma el mismo autor con **la misma clave**, así que su `fingerprint` es igual. La segunda condición los declara «duplicados» aunque sus URLs sean distintas:

- `.../manga-extensoes/repo/index.pb` → se acepta (es la primera).
- `.../novel-extensoes/repo/.dist/plugins.min.json` → se acepta (otra URL, ¿otra clave?).
- `.../anime-extensoes/repo/index.min.json` → **se rechaza** porque su huella coincide con la de la primera.

La huella de firma identifica **al publicador**, no a la tienda. Un mismo publicador puede tener varias tiendas, y el código lo confunde con un duplicado.

### Arreglo propuesto

1. Rechazar **solo por URL normalizada** en `add()` y `editStore()`:

```kotlin
fun add(store: ExtensionStoreRecord): Result<ExtensionStoreRegistryState> {
    val normalizedUrl = normalizeExtensionStoreUrl(store.indexUrl)
    val duplicate = stores.any {
        normalizeExtensionStoreUrl(it.indexUrl).equals(normalizedUrl, ignoreCase = true)
    }
    return if (duplicate) Result.failure(IllegalArgumentException("Store already exists"))
    else Result.success(copy(stores = stores + store.copy(indexUrl = normalizedUrl)))
}
```

2. Usar la huella para **informar**, no para bloquear: una función `sharedSigningKey(indexUrl): List<ExtensionStoreRecord>` y un aviso en la UI («misma clave de firma que X; es normal si es el mismo publicador»).
3. Añadir pruebas en `ExternalExtensionRepoRepositoryTest` / las de `ExtensionStoreRegistryState`:
   - dos tiendas con URL distinta y **misma huella** → se aceptan las dos;
   - dos tiendas con la **misma URL** y distinta huella → se rechaza;
   - editar una tienda a otra URL existente → se rechaza.

### Por qué no basta con «aceptar todo»

La huella sigue siendo útil: si dos tiendas distintas dicen tener la misma clave, o el mismo nombre con claves distintas, es una señal para el usuario. Se muestra, no se decide por él.

---

## 2 · GitHub: de código de dispositivo a API key

### Lo que hay hoy

- `sync/backend/github/GithubSignIn.kt` (84 líneas): flujo OAuth de dispositivo con `BuildConfig.GITHUB_CLIENT_ID`, alcance `repo`, sondeo hasta obtener el token y luego `provisioner.ensure(token)`, que crea o encuentra el repo privado `deepsync-sync`.
- El token se guarda en `SecretStore` con la clave `GithubBackend.TOKEN_SECRET`.
- La UI (`sync/ui/SyncProviderUi.kt`) muestra el diálogo del código (`GithubCodeDialog`) y el VM (`SyncSettingsViewModel.kt:132`) lanza `signInWithGithub()`.

### Lo que se propone

Un segundo camino, sin quitar el primero: **pegar un token** (clásico o fine-grained).

1. **`GithubApi`**: nueva función `getUser(token): GithubUser` (`GET /user`) y captura de la cabecera `X-OAuth-Scopes` cuando exista (los *fine-grained* no la envían).
2. **`GithubSignIn`**:

```kotlin
suspend fun signInWithToken(token: String) {
    val limpio = token.trim()
    if (limpio.isEmpty()) throw GithubSignInException("El token está vacío")
    val user = api.getUser(limpio) // 401 → mensaje claro
    try {
        finish(limpio) // provisioner.ensure + SecretStore
    } catch (e: Exception) {
        throw GithubSignInException("El token no puede crear o leer el repositorio: ${e.message}")
    }
    // se guarda también el login para mostrarlo en ajustes
}
```

3. **`SyncSettingsViewModel`**: `fun signInWithGithubToken(token: String)` con la misma gestión de errores que el flujo de dispositivo (mensaje, estado de carga).
4. **UI**: en la sección de GitHub, un `OutlinedTextField` enmascarado (`PasswordVisualTransformation`) con etiqueta «Token de acceso personal», texto de ayuda y enlace a `github.com/settings/tokens`, y botón «Conectar». El botón del código queda al lado («Prefiero el código»).
5. **Seguridad**:
   - El token nunca se registra ni se muestra en claro; se guarda en `SecretStore` (el mismo que hoy).
   - Se valida con `GET /user` y se comprueba el alcance cuando la cabecera existe; con *fine-grained* se deja que el `provisioner` diga qué falta (lectura/escritura de *Contents* del repo `deepsync-sync`).
   - Un botón de «Desconectar» que borra el secreto y el estado del repo.

### Pruebas propuestas

- Token vacío → error sin tocar la red.
- Token inválido (401) → mensaje claro y no se guarda.
- Token válido → se guarda una sola vez y `provisioner` corre.
- Token válido sin permiso de repo → mensaje que nombra el permiso, sin filtrar el token.

---

## 3 · Sincronización en la nube (WebDAV · Dropbox · GitHub)

El código tiene los backends en `sync/backend/{webdav,dropbox,github,drive,onedrive}` con un `SecretStore` común y un `SyncBackendsModule`. Lo que se ve de forma estática en WebDAV (`WebDavApi.kt`):

- Compara la carpeta con `equals(FOLDER, true)` (sin distinguir mayúsculas) y trata un `PROPFIND` de profundidad 0 con timeout como error terminal.
- Reintenta solo con errores ≥ 500 y lanza `404` si la carpeta no existe.

Sin embargo, **no puedo localizar el fallo concreto sin los síntomas**: no hay ningún TODO ni error conocido escrito en el código, y no se puede ejecutar aquí. Para arreglar «varios problemas» necesito, por cada uno:

- qué backend (WebDAV: servidor, p. ej. Nextcloud; Dropbox; GitHub),
- qué acción falla (iniciar sesión, subir, bajar, restaurar, conflicto),
- el mensaje exacto o el log,
- y si pasa con una carpeta vacía o solo con datos existentes.

Con eso, el plan es: reproducir por lectura del flujo, escribir una prueba con un servidor HTTP falso (el proyecto ya tiene tests de repositorio), arreglar y probar.

---

## 4 · Plan por fases

| Fase | Entrega | Prioridad | Cómo se verifica |
|---|---|---|---|
| 1 | Arreglo de tiendas de extensiones (URL vs huella) + pruebas | **Alta** | Prueba unitaria con las tres URLs de Nox y la misma huella |
| 2 | Flujo de token de GitHub (API, VM, UI, SecretStore) + pruebas | **Alta** | Pruebas con API falsa |
| 3 · WebDAV | Diagnóstico y arreglo del síntoma concreto | Media | Prueba con servidor falso |
| 3 · Dropbox | Ídem (revisar refresco de token) | Media | Ídem |
| 3 · GitHub | Errores de sincronización sobre el repo `deepsync-sync` | Media | Ídem |
| 4 | Documentación de los flujos y del formato de token | Baja | `docs/` del proyecto |

**Responsables:** el dueño de Yugen (Víctor) decide y aprueba; yo entrego el análisis y los parches propuestos. No hay equipo humano más en este entorno.

## 5 · Lo que este entorno no permite

- Compilar ni ejecutar Yugen: no hay verificación dinámica de los arreglos.
- Ver la app en pantalla ni probar servidores reales (Nextcloud, Dropbox, GitHub).

## 6 · Siguiente paso

Con su visto bueno, entrego los parches de las fases 1 y 2 como diffs concretos sobre estos ficheros, con las pruebas escritas, y dejo las de sincronización para cuando me dé los síntomas.

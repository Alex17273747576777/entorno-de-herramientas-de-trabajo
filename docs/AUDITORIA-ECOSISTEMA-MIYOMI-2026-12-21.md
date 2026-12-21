# Auditoría del ecosistema Miyomi · 2026-12-21

**Alcance:** el catálogo público de Miyomi (185 apps) y los cinco árboles de código disponibles en este entorno: ShinKu, Kototoro, AniZen, neiro y el propio sitio Miyomi.
**Método:** análisis estático, revisión de dependencias y escáneres propios. **No se ejecutó ninguna aplicación.**
**Base de datos de métricas:** `taller-informes/ecosistema-miyomi-2026-12-21/auditoria.json` y `apps.csv` (foto fechada, regenerable).

---

## 1 · Dos niveles, dichos por delante

| Nivel | Qué cubre | Cómo |
|---|---|---|
| **1 · Catálogo completo** | Las **185 apps** del ecosistema | Metadatos de la API de Miyomi: plataformas, categoría, linaje, compatibilidades, versión y fecha |
| **2 · Código a fondo** | **5 árboles** clonados | Módulos, ficheros y líneas, tests declarados, dependencias, escaneo de seguridad y compatibilidad |

Las 180 apps restantes no se clonaron: hacerlo y auditarlas una a una es un programa por lotes, no una ronda. El registro está preparado para añadirlas con el mismo formato.

## 2 · El catálogo (medido hoy)

**185 apps · 67 extensiones · 38 guías · 15 FAQ · 1 tema · 0 avisos · 10 colaboradores · 6 grupos · 21 entradas de blog.**
Plataformas declaradas (una app puede tener varias): **Android 134 · Windows 70 · Linux 56 · iOS 40 · macOS 40 · Mac 21 · Web 14 · sin declarar 12**.
Accesible por API: el sitio, el blog, el Telegram público, el RSS de YouTube y GitHub. **No accesible:** X, Facebook y Discord (login o contenido privado).

## 3 · Auditoría individual (nivel 2)

| App | Módulos | `.kt` | Líneas Kotlin | Tests declarados | Deps | Vulnerabilidades (media) |
|---|---:|---:|---:|---:|---:|---:|
| ShinKu `5f13e55` (2.8.12) | 12 | 1.562 | 213.115 | 407 en 80 ficheros | 76 | 56 · todas V5 |
| Kototoro `1e6857c` | 16 | 5.139 | 826.973 | 7.340 en 1.524 ficheros | 153 | 315 · V5 297, V7 17, V6 1 |
| AniZen `1fccdc5` (1.1.7) | 21 | 1.601 | 203.629 | 154 en 23 ficheros | 35 | 130 · todas V5 |
| neiro `dfd777f` | — | 1.210 | 154.643 | — | 120 | 17 · todas V5 |
| Miyomi (sitio) `0c55508` | web | 370 `.ts/.tsx` | 51.779 | — | 92 npm | 3 · todas V5 |

**Funcionalidad declarada** (README y catálogo): ShinKu es un lector de manga fork de TachiyomiSY/Mihon; AniZen, un cliente de anime y películas sobre Anikku; Kototoro, un lector de manga y novelas sobre Kotatsu, multiplataforma; neiro, un Mihon «con música y otros ajustes»; Miyomi, el catálogo web del ecosistema.

**Compatibilidad Android medida:** ShinKu `minSdk 26`; AniZen `minSdk 26` y `target 36`; Kototoro declara mínimos distintos por módulo (26, 28, 31 y 33) y `target/compile 37`; neiro usa AGP 9.5.3. Kotlin 2.4.0 se midió en Kototoro.

## 4 · Interacción conjunta

Extensiones que cada app declara compatible en el catálogo:

- **ShinKu (8):** Project Nox · Yuzono Cursed · MHRepo · Keiyoushi · Suwayomi Extension · Nyora Mihon Extension Store · Kavita · TheNano.
- **AniZen (6):** SalmanBappi's Aniyomi Repo · Hollow · Secozzi · Yuzono Anime · MHRepo · Project Nox (Anime).
- **Kototoro (22):** manga, anime, novelas, CloudStream y servidores autoalojados; incluye los dos anteriores y más.
- **Compartidos por las tres:** **MHRepo** y **Project Nox**.

**Advertencia medida:** compartir un repositorio **no** garantiza que una extensión funcione en otra app. Cada familia tiene su ABI (Mihon, Aniyomi, plugins de Kotatsu). Kotatsu, la base de Kototoro, no declara ninguna extensión: las compatibilidades son de los forks.

**Linaje:** ShinKu ← TachiyomiSY/Mihon · AniZen ← Anikku · Kototoro ← Kotatsu · neiro ← Mihon.

## 5 · Seguridad estática

- **Ningún hallazgo alto o crítico** en ninguno de los cinco árboles: todas las vulnerabilidades detectadas son de severidad **media** y del catálogo heurístico propio.
- **V5** domina (todas las apps): marca `http://` sin cifrar, e incluye textos, documentación y pruebas; no todas serán un problema real.
- **Kototoro** suma **V7** (`/tmp` fijo, 17) y **V6** (`chmod 777`, 1).
- **Credenciales con forma de secreto:** ShinKu 35 · Kototoro 108 · AniZen 29 · neiro 5 · Miyomi 26. **No se imprime ningún valor** (el detector solo da máscara) y no se publican rutas: exigen triaje privado y aviso reservado a cada proyecto. Pueden ser falsos positivos de pruebas.
- **Lo que esto no es:** no es análisis dinámico, ni consulta de CVE/advisories, ni pentesting.

## 6 · Revisión de dependencias

- **Media3** (para el audio de ShinKu): Apache-2.0, `minSdk` 23 (ShinKu tiene 26), fusiona `ACCESS_NETWORK_STATE` y `WAKE_LOCK`, y `datasource-okhttp` pide OkHttp 4.12.0 frente al 5.5.1 de ShinKu: **riesgo a probar**. Detalle en `docs/SPIKE-MEDIA3-2026-12-21.md`.
- Recuento de dependencias declaradas por proyecto: ShinKu 76 · Kototoro 153 · AniZen 35 · neiro 120 · Miyomi 92 (npm).
- **No se resolvió** el árbol completo de Gradle de cada app (exigiría descargar dependencias): los conflictos de versión finos quedan como trabajo pendiente.

## 7 · Pruebas y cobertura

Los tests **declarados** están en la tabla (§3). **La cobertura no se midió**: exige compilar con instrumentación (JaCoCo/llvm-cov) y ejecutar, y este entorno no compila ni ejecuta. **No se inventa un porcentaje.** Las suites de los repos existen, pero no se ejecutaron aquí.

## 8 · Lo que este entorno NO puede hacer (y qué haría falta)

| Pedido | Estado | Qué haría falta |
|---|---|---|
| Pruebas de carga progresiva | **No posible** | Compilar y ejecutar cada app en dispositivos |
| Simulaciones de uso real | **No posible** | Dispositivo y datos de uso |
| Rendimiento en pico, latencia, CPU, memoria | **No posible** | Ejecución instrumentada |
| Base de datos «en tiempo real» | **No posible** | Un servicio que recoja métricas en vivo; aquí hay una foto fechada y regenerable |
| Unitarias, integración, regresión y estrés | **Declaradas, no ejecutadas** | Build + dispositivos |
| Cobertura de pruebas | **No medida** | Build instrumentado |
| Auditoría por pares y aprobación formal | **No disponible** | Equipo humano; la aprobación es de los responsables técnicos |
| Escaneo de vulnerabilidades de 180 apps más | **Pendiente por lotes** | Clonar y pasar el escáner, una por una |

## 9 · La base de métricas

`auditoria.json` guarda, por fecha: catálogo, plataformas, métricas de cada árbol, escaneos, compatibilidades y **los campos no medidos con su motivo**. `apps.csv` guarda las 185 apps con sus metadatos. No es «tiempo real»: es una foto con fecha que se regenera con los comandos de la sección 10 y se compara con la anterior.

## 10 · Reproducir

```bash
# catálogo
for e in apps extensions guides faqs themes notices stats contributors groups blog; do
  curl -s "https://miyomi.app/api/$e" -o "miyomi-$e.json"
done
# clones
git clone --depth 1 https://github.com/Harrys-HQ/ShinKu   ~/projects/ShinKu
git clone --depth 1 https://github.com/Kototoro-app/Kototoro ~/projects/Kototoro
git clone --depth 1 https://github.com/salmanbappi/AniZen  ~/projects/AniZen
git clone --depth 1 https://github.com/hazptr/neiro        ~/projects/neiro
# escaneos
B=~/projects/entorno-de-herramientas-de-trabajo/taller-rust/bin
$B/vulnerabilidades ~/projects/ShinKu --json vuln-ShinKu.json
$B/secretos          ~/projects/ShinKu --json sec-ShinKu.json
```

## 11 · Aprobación e issues

- Este documento es la evidencia para la revisión cruzada de los responsables técnicos; **la aprobación formal no la puedo dar yo**.
- Los seis issues ya creados (#88–#93) se abrieron antes de esta instrucción. **No se subirán issues nuevos** (las propuestas P-1…P-6 del catálogo, por ejemplo) hasta que la revisión se complete y se apruebe.
- Hallazgos de seguridad: se recomienda aviso **privado** a cada proyecto, nunca un issue público con detalles explotables.

## 12 · Segunda pasada · re-verificación (2026-12-21)

**Determinismo de los escaneos.** Se volvieron a ejecutar `vulnerabilidades` y `secretos` sobre ShinKu, Kototoro y AniZen, en paralelo con la matriz de linaje. Los **6 JSON de salida son byte a byte idénticos** a los de la primera pasada (mismos sha256, registrados en `auditoria.json`). Es decir: el resultado no depende del momento ni del orden, y la re-verificación es válida.

**Matriz de linaje** (ficheros idénticos byte a byte entre pares, por extensión):

| Par | Coincidencias |
|---|---|
| ShinKu ∩ neiro | `.xml=85 · .kt=11 · .sqm=7 · .md=1` |
| AniZen ∩ neiro | `.kt=84 · .xml=65` |
| AniZen ∩ ShinKu | `.xml=120 · .kt=7 · .sq=2` |
| Kototoro ∩ ShinKu | `.kt=2 · .xml=2` |
| Kototoro ∩ neiro | `.kt=2 · .xml=2` |
| AniZen ∩ Kototoro | `.kt=2 · .xml=1` |

**Lectura:** el linaje se ve en los números. ShinKu y neiro (ambos Mihon/Tachiyomi) comparten mucho; AniZen comparte el núcleo heredado con neiro y recursos con ShinKu; Kototoro (linaje Kotatsu) casi no comparte ficheros con ninguno. Miyomi no comparte extensiones de texto con las apps.

**Deriva de versiones entre apps** (lo que puede romper la interacción): OkHttp `5.5.1` (ShinKu) frente a `5.3.2` (AniZen); Coil `3.4.0` (Kototoro) frente a `3.7.0` (neiro); Compose BOM `2026.02.00` en ShinKu; Kotlin `2.4.0` en Kototoro; AGP `9.5.3` en neiro.

**Idiomas declarados** (`values-*`): ShinKu 7 · **Kototoro 77** · AniZen 8 · neiro 7.

**Sigue sin medirse:** carga, estrés, pico, latencia, CPU, memoria y cobertura instrumentada: exigen ejecutar las apps.

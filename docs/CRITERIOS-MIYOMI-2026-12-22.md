# Criterios de Miyomi para admitir recursos · análisis comparado

**Fecha:** 2026-12-22 · **Fuente oficial analizada:** `miyomiorg/Miyomi` @ `6d18d43` (clonado hoy), su FAQ pública y su formulario real de envío.
**Para qué:** filtrar con criterio qué propuestas nuestras son para Miyomi y cuáles no, antes de abrir más issues.

---

## 1 · Las cuatro fuentes y lo que dice cada una

| Fuente | Qué dice |
|---|---|
| **CONTRIBUTING.md** | Se puede aportar: **enviar una entrada** por la página Contribute (preferido) o abriendo un issue; **reportar problemas** (enlaces roto, datos viejos, bugs) con detalle; **código** (acuerdo por escrito con el equipo antes del PR, con typecheck, build y suite del worker). |
| **FAQ del sitio** | «¿Puedo sugerir una app o extensión que no está?» **Sí**: por Contribute, con el **enlace oficial** del proyecto y una **descripción corta**; si es extensión, **con la app con la que funciona**. Se revisan antes de aparecer. Y una advertencia: estar en Miyomi **no es una garantía de seguridad**. |
| **Código del servidor** (`worker/routes/public/submit.ts`, `lib/sanitize.ts`, `admin/submissions.ts`) | Solo tres tipos: `app`, `extension` y `guide`. Exige **Turnstile** y aplica límites por IP. El remitente **no puede fijar** `id`, `status`, `slug`, contadores, SEO, notas de moderación, fechas ni revisor: el servidor los descarta y los decide la revisión. Comprueba **duplicados** por nombre y por URL de repo contra lo aprobado vivo y contra envíos pendientes o rechazados. Al aprobar, un administrador inserta la fila como aprobada y lo registra en el log de administración. |
| **Formulario real** (`src/pages/SubmitPage.tsx`) | App: nombre, descripción corta, descripción, autor, categoría, versión, plataformas, etiquetas, tipos de contenido, `repo_url`, `download_url`, web, icono, `fork_of`, `upstream_url`, redes, tutoriales, grupos. Extensión: además idioma, tipos, `compatible_with`, `source_url`, instalación automática/manual. Y datos del remitente: nombre (opcional), contacto y notas para el administrador. |

## 2 · Interpretación comparada: dónde parecen discrepar y qué manda

1. **«Issue» o «Contribute».** CONTRIBUTING ofrece las dos vías; la FAQ y el formulario usan Contribute. Se lee «Contribute» como vía principal y el issue como canal de problema o de recurso cuando la página no baste. **No se envía una feature de una app por ninguno de los dos.**
2. **«Aprobado por el remitente».** El formulario escribe `status: pending`, pero el servidor lo trata como campo privilegiado y lo descarta: **nadie puede autoaprobarse**.
3. **«Revisado = seguro».** El propio FAQ lo desmiente: se revisa, pero **no es una garantía de seguridad**. Esa es una interpretación de la comunidad que la fuente oficial corrige.
4. **Qué es Miyomi.** Un **directorio** de apps, extensiones y guías. Sus criterios aplican a *recursos*, no a *peticiones de funciones*. Una mejora del lector se propone en el repo de la app, no aquí.

## 3 · Criterios efectivos (lista de comprobación para que entre un recurso)

- [ ] Es un **tipo válido**: app, extensión o guía.
- [ ] Tiene **nombre** y, si es app/extensión, un **enlace oficial** (repo).
- [ ] **No duplica** un recurso vivo aprobado ni un envío pendiente/rechazado con el mismo nombre o repo (lo comprueba el sistema).
- [ ] Tiene **descripción corta** clara.
- [ ] Si es extensión, declara **con qué app es compatible**.
- [ ] Pasa **Turnstile** y no abusa del límite.
- [ ] Acepta la **revisión humana**: el estado, los contadores y las notas los pone el equipo.
- [ ] No intenta fijar campos privilegiados ni metadatos fuera de `install_urls`, `git_provider` y `dev_status`.

## 4 · Filtrado de lo nuestro

### 4.1 Features de las apps → NO van a Miyomi

| Propuestas | Destino correcto | Estado |
|---|---|---|
| #88–#97 (ShinKu: perfil, filtros, recomendación, audio, OCR, PDF, TTS, UI) | `Harrys-HQ/ShinKu` | ya enviadas |
| #1197–#1198 (Kototoro: perfil, servidores) | `Kototoro-app/Kototoro` | ya enviadas |
| #142–#144 (AniZen: perfil, TTS, cast) | `salmanbappi/AniZen` | ya enviadas |

Miyomi no es el foro de estas mejoras: enviarlas allí sería ruido y las cerrarían.

### 4.2 Recursos que el catálogo no tiene → sí son para Miyomi

Del mega-censo del linaje (3.316 forks), **67 forks con ★≥2 no están en el catálogo**. Los más relevantes por nombre declarado (hay que abrir cada uno antes de proponerlo: el nombre no es prueba):

| ★ | Recurso | Fork de |
|---:|---|---|
| 281 | HaoweiLi97/mihon_img_upscale | mihon |
| 45 | joyeli/Yakuyomi | mihon |
| 29 | xkana-shii/komikku | komikku |
| 24 | mis0suppe/mihon-ds | mihon |
| 17 | farfromrefug/koma | mihon |
| 13 | MajorTanya/mihon | mihon |
| 12 | NikhilKain/yomi | mihon |
| 11 | Viel0320/komikku_img_upscale | komikku |
| 11 | MuhamadSyabitHidayattulloh/Kotatsu | Kotatsu |
| 9 | zsyou/mihon-harmony | mihon |
| 7 | paperjin/mihon-eink | mihon |
| 5 | Kokuuuuuun/Mihon-desktop | mihon |

Y los dos que usted identificó, **también ausentes del catálogo**: `churchesyt/Nessuki` (★1, cliente de anime basado en AniZen) y `churchesyt/Nessu` (★2, fork de Komikku).

**Regla de poda:** no todo fork merece una ficha. Antes de proponer uno hay que comprobar que (a) tiene releases propias, (b) su README explica qué cambia, (c) sigue activo y (d) no es un espejo personal. La lista completa está en `taller-informes/mega-censo-2026-12-22/linaje-forks.json`.

## 5 · Plan de envío (propuesto, no ejecutado)

1. Revisar los 12 primeros de la tabla y quedarse solo con los que sean proyectos distintos y mantenidos.
2. Para cada uno: ficha completa (nombre, repo, descripción corta, plataformas, categoría, fork/upstream).
3. Enviarlos por la página **Contribute** (o por issue si se pide), sin duplicar los que ya estén.
4. Añadir Nessuki y Nessu a la tanda.

**No se ha enviado nada**: enviarlo requiere la acción en su cuenta con Turnstile. Si quiere, preparo los textos de cada ficha para que solo tenga que pegarlos.

## 6 · Huecos declarados

- **Discord y Telegram**: no accesibles (login o contenido privado); sus criterios no se pudieron leer.
- La página Contribute **no se abrió en un navegador**: se analizó su código fuente real.
- Los forks candidatos no se han abierto uno a uno todavía; los ★ son de la API hoy.

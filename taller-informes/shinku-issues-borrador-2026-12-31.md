# Borradores de issues para ShinKu (no abiertos)

**Fecha:** 2026-12-31  
**Estado:** borradores listos para revisión/pegado; no se creó ningún issue.  
**Repositorio confirmado:** [`Alex17273747576777/ShinKu`](https://github.com/Alex17273747576777/ShinKu), público, rama predeterminada `main`. Confirmado con `gh repo view Alex17273747576777/ShinKu`. `gh api user` devolvió `Alex17273747576777` (nombre de perfil: Alexaindruews Santo inocencio Placencia veras).  
**Acceso a issues:** `gh issue list --repo Alex17273747576777/ShinKu --state open --limit 100` se ejecutó correctamente y no imprimió resultados: no se observaron issues abiertos. Esto no prueba que no existan issues cerrados.  
**Plantilla consultada:** `.github/ISSUE_TEMPLATE/request_feature.yml` tiene la etiqueta `Feature request`, campos “Describe your suggested feature” y “Other details”, y cuatro reconocimientos requeridos (búsqueda de duplicados, título informativo, actualización a la versión vinculada en plantilla y formulario completo). La plantilla exige afirmar que no es duplicado; verificar de nuevo justo antes de publicar y marcarlo solo si sigue siendo cierto.  
**Alcance:** ShinKu es lector de manga/cómic/imágenes. No se propone soporte de novelas ligeras, novelas visuales ni video. No se han abierto issues ni modificado el repositorio remoto.

## Verificación y deduplicación

Se ejecutó `gh search issues --repo Alex17273747576777/ShinKu --limit 50` para cada expresión indicada; GitHub no devolvió resultados en ninguna. La búsqueda se hizo sin limitar el estado, pero la búsqueda léxica puede no detectar equivalentes redactados con otros términos. La lista de abiertos también resultó vacía.

| Tema | Consultas hechas | Decisión | Evidencia / límite |
|---|---|---|---|
| I1 OCR y preferencias | `OCR translation preferences`; `vocabulary confidence` | Nuevo (sin coincidencia hallada) | Sin resultados en ambas consultas; verificar manualmente issues cerrados relacionados con OCR/traducción antes de marcar el reconocimiento de no duplicado. |
| I2 insignias y logros | `badges achievements profile`; `achievement badge` | Nuevo (sin coincidencia hallada) | Sin resultados en ambas consultas. Hyoukan existe y su descripción pública lo identifica como lector Android de manga; referencia solo conceptual: [PineappleTwilight/hyoukan](https://github.com/PineappleTwilight/hyoukan). No se inspeccionó ni reutiliza código/arte. |
| I3 claves de IA | `AI API keys provider`; `key rotation audit` | Nuevo (sin coincidencia hallada) | Sin resultados en ambas consultas. Propuesta limitada a claves/configuración para OCR y traducción de manga/cómic/imagen; no añade otros medios. |
| I4 catálogo de modelos | `model catalog`; `AniZen Kototoro` | Nuevo (sin coincidencia hallada) | Sin resultados en ambas consultas. [AniZen](https://github.com/salmanbappi/AniZen) y [Kototoro](https://github.com/Kototoro-app/Kototoro) existen; Kototoro declara manga, novela y video, pero esta propuesta excluye novela y video. No se validó aún un inventario de modelos en sus fuentes. |

**Limitación común:** no se puede certificar ausencia de duplicados/casi duplicados, especialmente en issues cerrados o con vocabulario distinto. La decisión es “nuevo según estas búsquedas”, no una garantía. Antes de enviar, abrir la búsqueda completa del repo y revisar issues cerrados, además de rellenar el reconocimiento de versión actual de la plantilla con honestidad.

---

## I1 — Preferencias persistentes y controlables para OCR y traducción de manga

**Etiquetas sugeridas:** `Feature request` (etiqueta de la plantilla); considerar `OCR`, `Translation`, `Preferences` si existen.  
**Decisión de deduplicación:** nuevo según búsquedas documentadas arriba.

### Describe your suggested feature

Al usar OCR o traducción en una página, panel o palabra, ShinKu puede volver a pedir confirmaciones o repetir decisiones que el lector ya tomó. Propongo un centro de preferencias de OCR/traducción que permita recordar una decisión, aplicarla a todo el alcance elegido y ajustar el comportamiento por proyecto y título, idioma de origen/destino y tipo de contenido de imagen (página, panel o selección de texto). El alcance de lectura es exclusivamente manga, cómic, manhua/manhwa e imágenes asociadas.

### Propuesta y pasos técnicos

1. Añadir una acción explícita “Recordar esta elección” y alcances claros: solo esta palabra, este panel, esta página, este título o este proyecto. Ofrecer “Aplicar a todo…” antes de repetir confirmaciones; mostrar el alcance antes de guardar.
2. Modelar una preferencia con proyecto/título, par de idiomas, tipo de contenido, proveedor/fuente, modo manual o automático, nivel mínimo de confianza y fecha/versión. Resolver reglas específicas antes que reglas generales y mostrar cuál regla ganó.
3. Permitir excepciones de vocabulario técnico (mantener, traducir, sugerir traducción), prioridades entre fuentes de traducción y respaldo si una fuente falla. No convertir reglas aprendidas en cambios invisibles: toda automatización debe poder desactivarse y revertirse.
4. Crear pantalla de gestión con búsqueda, filtros, edición, eliminación, importación/exportación de configuración si ya existe un mecanismo compatible, estadísticas agregadas de uso, decisiones revertibles y modo de prueba que simule qué regla aplicaría a un caso sin alterar contenido.
5. Persistir preferencias mediante la capa de datos/configuración existente; mantener compatibilidad de respaldos y migraciones. No guardar imágenes ni texto OCR adicional para estadísticas; contabilizar eventos mínimos y ofrecer borrar el historial.

### Riesgos y mitigación

- Una regla amplia puede aplicar una traducción incorrecta: alcance visible, modo prueba, umbral de confianza y deshacer por decisión.
- El OCR puede confundir vocabulario o idioma: opción manual siempre accesible y excepciones por título.
- Estadísticas pueden revelar hábitos de lectura: agregación local, minimización de datos y acción para borrar.
- Cambios de esquema pueden afectar respaldos: migración reversible y pruebas de compatibilidad.

### Métricas de éxito

- Menos confirmaciones repetidas por 100 acciones OCR/traducción frente a la línea base del piloto.
- Porcentaje de decisiones automáticas revertidas y errores reportados, segmentados por alcance, sin registrar contenido leído.
- Tiempo para localizar, probar y cambiar una regla; tasa de reglas que el usuario logra deshacer sin pérdida.

### Piloto por fases

1. **Base:** documentar flujo actual y medir confirmaciones con telemetría local agregada y opt-in.
2. **MVP:** recordar alcance por palabra/panel/página/título y botón deshacer; habilitarlo en una versión de prueba.
3. **Ampliación:** reglas por proyecto/idioma/tipo, vocabulario, prioridades y umbrales; incorporar modo prueba y estadísticas.
4. **Estabilización:** revisar métricas y accesibilidad, corregir migraciones y habilitar por defecto solo reglas que el usuario haya confirmado.

### Criterios de aceptación

- El usuario puede guardar una decisión en el alcance escogido y evitar la misma confirmación dentro de ese alcance.
- Puede inspeccionar, cambiar, borrar y revertir decisiones; el modo prueba no escribe cambios.
- Reglas específicas/generalistas tienen prioridad determinista, explicada en UI; los fallos de proveedor no bloquean edición manual.
- No se envía contenido de lectura para producir estadísticas; idioma y alcance se muestran antes de aplicar una regla.
- Las preferencias sobreviven reinicio y migración; los datos previos siguen siendo legibles.

### Contingencia

Si la automatización crea errores, desactivar aplicación automática globalmente y conservar las reglas guardadas para edición. Si falla una migración, no sobrescribir la configuración anterior y ofrecer restauración del respaldo compatible.

### Lecciones y revisión post-despliegue

Registrar qué alcances reducen fricción sin elevar reversiones, qué etiquetas de vocabulario entienden mejor los lectores y qué reglas necesitan explicación. Tras dos ciclos de versión, revisar métricas agregadas, incidencias de privacidad/migración y comentarios; publicar cambios o retirar el modo automático problemático.

### Other details

No se solicita soporte de novelas ligeras, novelas visuales ni video. Para enviar, completar los reconocimientos de la plantilla tras revisar issues abiertos y cerrados y confirmar que la instalación está en la versión requerida por la plantilla vigente.

---

## I2 — Insignias y logros adaptativos para la experiencia de lectura

**Etiquetas sugeridas:** `Feature request`; considerar `UI`, `Profile`, `Accessibility` si existen.  
**Decisión de deduplicación:** nuevo según búsquedas documentadas arriba.

### Describe your suggested feature

Propongo un sistema optativo de insignias y logros de lectura con estética geek/otaku original. Debe incluir insignias de idioma (representación de bandera o símbolo configurable) y portadas de extensiones nítidas en distintas densidades y temas, además de logros con descripción, condiciones, dificultad, progreso, animación suave y estado destacado. La referencia conceptual es el planteamiento público de Hyoukan; crear identidad visual, textos, lógica y assets propios, sin copiar código ni recursos. Solo considerar actividad de lectura de manga, cómic, manhua/manhwa e imágenes; excluir novelas ligeras, visuales y video.

### Propuesta y pasos técnicos

1. Revisar recursos visuales existentes y definir componentes con variantes vectoriales/recursos por densidad, modo claro/oscuro y fallback para pantallas Retina y de baja densidad. Evitar estirar bitmaps pequeños.
2. Definir catálogo local versionado: id, nombre, descripción accesible, categoría, dificultad, condición, umbral, icono propio, versión y estado. Mantener condiciones transparentes y sin logros que incentiven lectura compulsiva.
3. Crear evaluador idempotente de progreso basado en eventos ya disponibles; no registrar páginas/títulos leídos fuera de lo requerido. Evitar que al reinstalar/importar respaldo se otorguen logros repetidos.
4. Mostrar catálogo y progreso desde el menú principal; insignias seleccionadas en perfil y barra lateral de lectura. Ofrecer celebración emergente breve, movimiento reducido y preferencia para silenciar animaciones.
5. Implementar compartir con enlace directo solo tras definir formato seguro: mostrar vista previa, no incluir historial privado ni títulos leídos por defecto, y permitir revocar/desactivar enlaces. Si compartir requiere infraestructura no existente, dejar el enlace como exportación local verificable, no asumir un servicio remoto.

### Riesgos y mitigación

- Sobrecarga visual: opción para ocultar paneles, reducir movimiento y silenciar celebraciones.
- Privacidad al compartir: contenido mínimo, consentimiento, caducidad/revocación si hay servidor; no revelar historial.
- Densidades y temas pueden perder contraste: pruebas de contraste, escalado y alternativa textual.
- Logros pueden incentivar uso excesivo: evitar rachas punitivas, límites horarios o recompensas que penalicen pausas.

### Métricas de éxito

- Porcentaje de iconos legibles en combinaciones de densidad/tema soportadas y defectos de contraste reportados.
- Descubrimiento del catálogo, logros vistos/desbloqueados y uso de ocultar/silenciar (métricas agregadas y opt-in).
- Tasa de fallos de enlaces compartidos y reportes de exposición accidental de datos.

### Piloto por fases

1. **Diseño:** catálogo pequeño, auditoría visual y revisión de privacidad; validar recursos originales.
2. **MVP local:** progreso, detalle y exhibición en menú/perfil; sin compartir remoto.
3. **UI de lectura:** barra lateral y celebración optativa; validar rendimiento, movimiento reducido y densidades.
4. **Compartir:** prototipo de enlace con vista previa, privacidad y revocación; habilitar solo después de verificar el transporte disponible.

### Criterios de aceptación

- Catálogo explica en lenguaje claro cada condición, dificultad y progreso; desbloqueo no duplica eventos.
- Insignias e iconos de extensión se renderizan nítidos en claro/oscuro, alta y baja densidad, con fallback accesible.
- Perfil, menú y barra lateral muestran logros sin bloquear lectura; el usuario puede ocultar el panel y desactivar animación.
- Compartir presenta exactamente los datos incluidos y no añade títulos ni historial por omisión.
- Todos los textos, recompensas y eventos cubren solo manga/cómic/manhua/manhwa e imágenes.

### Contingencia

Si afecta rendimiento o accesibilidad, apagar animaciones y barra lateral mediante preferencia/flag conservando progreso. Si falla compartir o la privacidad no puede garantizarse, retirar el enlace y mantener la exhibición local.

### Lecciones y revisión post-despliegue

Tras dos versiones, revisar legibilidad por dispositivo, reportes de accesibilidad, uso de controles de privacidad y percepción de presión por rachas. Ajustar condiciones confusas y retirar insignias que revelen información personal o generen incentivos no deseados.

### Other details

Referencia de inspiración, solo lectura: [PineappleTwilight/hyoukan](https://github.com/PineappleTwilight/hyoukan). La descripción pública indica que es un lector Android de manga; no se deriva de ella ningún detalle de implementación. Propuesta de diseño y activos originales.

---

## I3 — Gestión segura de varias claves de proveedores IA para OCR/traducción

**Etiquetas sugeridas:** `Feature request`; considerar `Security`, `OCR`, `Translation` si existen.  
**Decisión de deduplicación:** nuevo según búsquedas documentadas arriba.

### Describe your suggested feature

Para OCR y traducción de manga/cómic/imágenes, propongo gestionar múltiples proveedores y varias claves por proveedor/modelo con alta, consulta enmascarada, edición, eliminación y estado visible (activa, caducada, en uso, deshabilitada). Cada clave tendría proveedor y nombre descriptivo. La configuración incluiría prioridades, rotación al agotar cuota, historial y alertas. No incluir integración para novelas ligeras, novelas visuales ni video.

### Propuesta y pasos técnicos

1. Separar metadatos de credenciales: id, proveedor, modelo, alias, estado, prioridad y fechas; la UI nunca vuelve a mostrar el secreto completo.
2. Cifrar secretos en reposo con AES-256 mediante una clave de cifrado protegida por el mecanismo seguro del sistema operativo disponible. No guardar clave maestra junto al ciphertext; si no hay almacenamiento seguro, no habilitar persistencia de secretos y explicar alternativa.
3. Exigir reautenticación con OTP o token hardware para exportar/ver operaciones sensibles y cambios de seguridad, si la plataforma y API soportan un segundo factor local verificable. Documentar que un OTP del dispositivo no es MFA contra un atacante con control del dispositivo; no prometer protección inexistente.
4. Mantener registro de auditoría local por operación (tipo, hora, id no secreto, resultado); nunca registrar claves ni texto/imagen de lectura. Permitir borrar/exportar el log con límites de retención configurables.
5. Resolver prioridad determinista por proveedor/modelo y estado. Ante cuota agotada, pasar a la siguiente clave elegible y notificar proveedor/alias usado; nunca cambiar silenciosamente de proveedor si eso cambia costos o tratamiento de datos. Permitir pausa y anulación manual.
6. Añadir filtro por proveedor/estado, historial de consumo basado en datos que el proveedor exponga, métricas de uso/costo estimado con fuente y marca de incertidumbre, y alertas de expiración configurables.
7. Exportación/importación JSON con firma o HMAC verificable y versión de esquema. No exportar secretos por defecto; exportación cifrada requiere confirmación/reautenticación. Verificar integridad antes de importar y mostrar diferencias sin aplicar.

### Riesgos y mitigación

- Robo/exposición de credenciales: cifrado con clave del sistema, UI enmascarada, exclusión de logs/backups no seguros y rotación/revocación.
- Doble factor mal representado: declarar límites de OTP/token y exigir soporte real; no inventar integración con proveedores.
- Costos y privacidad al hacer failover: consentimiento por proveedor, topes, aviso y opción de no rotar automáticamente.
- Datos de consumo incompletos: etiquetar estimación vs. dato reportado, no inventar cuota/expiración.
- Archivo de importación malicioso: esquema estricto, firma/integridad, vista previa y aplicación transaccional reversible.

### Métricas de éxito

- Porcentaje de claves con estado correcto y alertas entregadas antes del vencimiento conocido.
- Fallos de solicitud, rotaciones de cuota y cambios de proveedor inesperados; meta de cero failovers silenciosos.
- Incidentes de secretos en logs/backups (meta cero) y errores de importación detectados antes de escribir.
- Diferencia entre consumo reportado por proveedor y métricas locales, cuando ambas fuentes estén disponibles.

### Piloto por fases

1. **Diseño de amenazas:** inventariar APIs y almacenamiento seguro disponibles; definir datos que cada proveedor puede reportar.
2. **MVP:** CRUD de metadatos, secreto cifrado y enmascarado para un proveedor/modelo; sin rotación ni exportación.
3. **Control:** múltiples claves, prioridad y rotación opt-in con aviso, topes y auditoría redactada.
4. **Operación:** filtros, historial/alertas verificables y JSON firmado; revisar seguridad y recuperación antes de ampliar proveedores.

### Criterios de aceptación

- CRUD completo, alias y estados consistentes; secretos nunca aparecen completos en UI, logs, errores ni exportación predeterminada.
- Cifrado AES-256 en reposo usa clave administrada fuera de la base de datos; falla de keystore produce error seguro y no guarda en claro.
- Rotación sigue prioridad y cuota conocida, avisa antes de cambiar proveedor y puede desactivarse; no crea bucle de reintentos.
- 2FA solo se presenta como disponible donde el factor está realmente validado; auditoría registra operaciones sin credenciales ni contenido leído.
- JSON importado verifica integridad, versión y vista previa; exportación sensible requiere protección explícita.
- Todo uso se restringe a OCR/traducción de manga, cómic e imágenes.

### Contingencia

Ante fallo de keystore o sospecha de exposición, suspender solicitudes y rotación, borrar claves comprometidas del almacenamiento local y guiar al usuario a revocar/regenerar en el proveedor. Si una API no informa cuota/expiración, dejar estado como desconocido y no simular certeza.

### Lecciones y revisión post-despliegue

Tras dos versiones piloto, revisar resultados de pruebas de seguridad, compatibilidad del almacenamiento seguro, exactitud de consumo y confusiones de failover. Revalidar por proveedor antes de afirmar soporte de 2FA, cuotas o expiración; corregir documentación y retirar funciones cuya garantía no pueda sostenerse.

### Other details

No incluir claves reales en capturas, issues, archivos de ejemplo o logs. La disponibilidad concreta de OTP, token hardware, AES/keystore y métricas depende del entorno y del proveedor; validar cada integración antes de marcarla como soportada.

---

## I4 — Catálogo verificable de modelos para OCR y traducción de manga

**Etiquetas sugeridas:** `Feature request`; considerar `Documentation`, `OCR`, `Translation` si existen.  
**Decisión de deduplicación:** nuevo según búsquedas documentadas arriba.

### Describe your suggested feature

Propongo documentación mantenible para comparar modelos relevantes de OCR y traducción de manga/cómic/imágenes. Investigar AniZen y Kototoro como fuentes públicas de descubrimiento (solo lectura) y enlazar evidencia por modelo. El catálogo debe declarar “desconocido” todo dato no publicado o no reproducible; no inferir benchmarks, licencias ni requisitos. Excluir modelos/funciones para novelas ligeras, novelas visuales y video.

### Propuesta y pasos técnicos

Crear una página índice y una ficha por modelo candidato, con checklist de campos:

- nombre y fuente/versionado; tarea de imagen que resuelve y estado de mantenimiento;
- tamaño, arquitectura, latencia estimada y benchmark público reproducible, o **desconocido** con motivo;
- hardware recomendado/disponible (GPU, VRAM, CPU) y memoria medida o **desconocida**;
- licencia y restricciones con enlace a la licencia original; costo de operación y supuestos (local/nube, precio/fecha), o **desconocido**;
- casos de uso y límites para página/panel/imagen; idioma y formato de entrada/salida verificados;
- ejemplo de configuración mínimo, guía de integración, diagrama de flujo desde imagen → OCR → traducción → presentación, y referencia a tests existentes o plan de validación;
- enlaces a actualizaciones, soporte y reporte de errores upstream, con fecha de última revisión.

Mantener tabla comparativa de fortalezas, debilidades, evidencia y nivel de confianza. No copiar código, assets ni bloques extensos de documentación. Toda afirmación debe enlazar una fuente pública primaria o una medición propia identificada con entorno, fecha y método. La inclusión en catálogo no implica que ShinKu integre el modelo.

### Riesgos y mitigación

- Fuentes upstream cambian o desaparecen: fecha de revisión, enlace a commit/release cuando sea posible y etiqueta de contenido pendiente.
- Licencia, costo o rendimiento inferidos: “desconocido” por defecto y revisión humana de la fuente primaria.
- Comparativas injustas: separar pruebas propias de cifras de terceros y publicar hardware/configuración/idioma.
- Sobrepromesa de compatibilidad: diferenciar claramente “documentado”, “probado”, “integrado” y “no soportado”.
- Alcance de otros medios en los repos de referencia: filtrar estrictamente y documentar solo tareas de manga/cómic/imágenes.

### Métricas de éxito

- Porcentaje de campos respaldados por fuentes fechadas o declarados explícitamente desconocidos.
- Fichas con licencia, hardware y método revisados; tiempo desde cambio upstream hasta revisión del catálogo.
- Errores de instalación/configuración reportados y porcentaje de ejemplos reproducibles en equipos documentados.

### Piloto por fases

1. **Descubrimiento:** revisar públicamente AniZen y Kototoro, registrar URLs/commits y construir candidatos sin asumir que contienen modelos.
2. **Esquema:** acordar ficha y semáforo de evidencia; completar un candidato solo si hay fuentes suficientes.
3. **Validación:** reproducir ejemplos seguros para imágenes y registrar hardware/latencia; dejar desconocido lo no medido.
4. **Publicación y mantenimiento:** enlazar desde documentación del proyecto, asignar revisión periódica y recibir correcciones por issue.

### Criterios de aceptación

- Cada modelo tiene ficha completa o marca explícita “desconocido” con motivo para los campos sin fuente.
- Requisitos y benchmarks citan fuente, fecha y método; ninguna estimación aparece como medición.
- Tabla compara fortalezas/debilidades y evidencia con términos homogéneos; licencia remite a texto original.
- Diagrama y ejemplo muestran flujo de imagen/OCR/traducción y diferencian prueba de integración real; hay referencias a tests o se declara que no existen.
- Incluye FAQ sobre hardware, costos, licencia, privacidad, mantenimiento y cómo reportar problemas.
- Ninguna entrada ofrece novelas ligeras, novelas visuales o video como tarea compatible.

### Contingencia

Si no se puede verificar un modelo o su licencia, no recomendarlo: mantener ficha de candidato con campos desconocidos y enlaces consultados. Si benchmark no puede reproducirse, eliminar cualquier cifra propia y conservar solo la referencia atribuida, etiquetada como no verificada.

### Lecciones y revisión post-despliegue

Revisar a los 90 días y luego por ciclo de release: enlaces rotos, cambios upstream, licencias, disponibilidad de hardware y vigencia de costos. Registrar correcciones y quién/cuándo verificó. Retirar o archivar fichas obsoletas sin borrar el historial de evidencia.

### Other details

Fuentes de exploración pública, solo lectura: [AniZen](https://github.com/salmanbappi/AniZen) y [Kototoro](https://github.com/Kototoro-app/Kototoro). Confirmado únicamente que los repositorios existen; no se verificó un inventario concreto de modelos ni se afirma que esas aplicaciones integren un modelo determinado. Kototoro se describe como lector de manga, novela y video; esta propuesta toma solo el ámbito de manga e imágenes.


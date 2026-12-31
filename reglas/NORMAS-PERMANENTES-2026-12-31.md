# Normas permanentes del dueño · registradas el 2026-12-31

> Registro efectuado por orden del dueño el **2026-12-31 09:11** (America/Santo_Domingo).
> Guardado en la memoria permanente de Jarvis y sincronizado a GitHub y GitLab para su
> disponibilidad, trazabilidad y acceso en futuras auditorías.
> Antecedente relacionado en esta misma carpeta: `REGLA-RUST-ENTORNOS-LIMITADOS-2026-12-24.md`.
> El texto siguiente reproduce las tres normas dictadas por el dueño, sin añadir ni quitar
> obligaciones.

## Norma 1 · Prohibición de lenguajes de alta latencia o alto consumo de recursos en entornos limitados

En entornos donde los recursos de cómputo son limitados —por ejemplo, dispositivos embebidos,
microcontroladores, sistemas de tiempo real o servidores con estrictas restricciones de memoria
y procesamiento— está absolutamente prohibido emplear lenguajes que impliquen una latencia
elevada o un consumo excesivo de recursos, como Python, Kotlin, Ruby o JavaScript. En su lugar,
deberán utilizarse lenguajes ligeros, de bajo nivel y optimizados para dichos entornos, tales
como C, C++ o Rust, garantizando eficiencia, rapidez de ejecución y una huella mínima de memoria.

Además, se debe validar que el código generado cumpla con los límites de consumo energético y de
tiempo de respuesta definidos por el proyecto, mediante pruebas de benchmark, análisis estático,
perfiles de energía y auditorías de seguridad. Cuando sea necesario interactuar con hardware
específico, se deberá emplear bibliotecas de bajo nivel certificadas y evitar cualquier capa de
abstracción que introduzca sobrecarga innecesaria.

Cada compilación deberá ir acompañada de un informe de métricas que demuestre el cumplimiento de
los umbrales establecidos, incluyendo gráficos comparativos, una tabla de resultados de pruebas
de estrés y un registro de consumo de energía bajo distintas cargas de trabajo. Asimismo, se
requerirá la revisión periódica de dichos informes por parte del equipo de arquitectura para
asegurar la continuidad del cumplimiento a lo largo del ciclo de vida del producto y para detectar
posibles regresiones.

Se aconseja también documentar las decisiones de selección de compiladores, opciones de
optimización y versiones de toolchains empleadas, de modo que cualquier cambio futuro pueda ser
reproducido y evaluado bajo los mismos criterios de eficiencia.

Finalmente, cualquier desviación de los parámetros aceptados deberá ser justificada por escrito
y aprobada por la autoridad competente antes de su integración en la rama principal. Se
establecerá un registro de incidencias asociadas a cada desviación y se archivarán los procesos
de aprobación para futuras referencias.

## Norma 2 · Restricción de bibliotecas externas

La importación de cualquier biblioteca externa en las herramientas de trabajo está
terminantemente prohibida. Todo el código, las funciones y los módulos deben ser diseñados y
desarrollados desde cero, sin reproducir ni copiar contenido encontrado en la web. No se
permitirá el uso indebido de recursos ya existentes para proyectos propios; cada componente debe
ser original, escrito siguiendo las mejores prácticas de programación, y construido
específicamente para la tarea en cuestión, respetando los principios de integridad, seguridad y
propiedad intelectual.

En caso de requerir funcionalidades comunes, se autoriza la implementación propia bajo licencia
abierta, siempre que se documenten exhaustivamente los algoritmos empleados, se incluyan pruebas
unitarias exhaustivas y se mantenga un registro de versiones con sus correspondientes notas de
cambios. Asimismo, cualquier reutilización interna deberá quedar explícitamente señalada en los
comentarios del código y en la documentación del proyecto, indicando la fuente de inspiración,
los cambios realizados y el motivo de la adaptación.

Se establecerá un proceso de revisión de código que verifique la ausencia de dependencias
externas y se archivará cada versión con su correspondiente changelog para facilitar auditorías
posteriores y la trazabilidad de decisiones técnicas. Además, se deberá mantener un repositorio
interno de snippets y utilidades aprobadas, que sirva como referencia para evitar la tentación
de buscar soluciones externas y garantice la consistencia del estilo y la calidad del código en
todo el equipo.

Cada nuevo módulo deberá pasar por una fase de validación de seguridad y cumplimiento de normas
internas antes de su incorporación al repositorio central, y dicha validación será firmada por el
responsable de calidad. Se fomentará la reutilización controlada de código propio mediante
etiquetas de versión y mecanismos de control de cambios que permitan revertir rápidamente
cualquier incorporación defectuosa.

## Norma 3 · Procedimiento previo al modo de compilación (build)

Antes de iniciar cualquier proceso de compilación, es obligatorio revisar, anotar y releer al
menos tres veces toda la documentación disponible que esté relacionada con la aportación que se
va a realizar, ya sea de proyectos propios o ajenos. Esta revisión exhaustiva debe incluir
especificaciones técnicas, diagramas de arquitectura, requisitos funcionales, criterios de
calidad, normas de codificación, historial de incidencias y cualquier comentario de revisiones
anteriores. Es esencial evitar malentendidos, errores de interpretación o confusiones de
contexto.

Asimismo, está prohibido limitar la lectura a sólo las primeras y últimas líneas, o desplazarse
rápidamente por el material con la ayuda de subagentes o del agente principal; cada sección del
documento debe ser leída, anotada e interpretada de forma literal y cuidadosa, sin recurrir al
sarcasmo, la comodidad o la superficialidad.

Después de esta fase, se recomienda reflexionar al menos dos veces antes de proponer cualquier
iniciativa o modificación, asegurando que la decisión esté plenamente fundamentada y respaldada
por evidencia documental. Se deberá elaborar un breve resumen de los puntos críticos y validar
dicho resumen con al menos un colega o supervisor antes de proceder.

Finalmente, una vez concluido el proceso de build, se debe registrar el resultado, los posibles
errores, los logs relevantes y las lecciones aprendidas en un informe de seguimiento que quede
archivado junto al código fuente, siguiendo la convención de nomenclatura establecida y
garantizando su accesibilidad para auditorías futuras. Este informe deberá incluir un análisis de
causas raíz de los fallos, propuestas de mejora para iteraciones posteriores y una lista de
acciones correctivas ya implementadas, así como una sección de métricas de desempeño del build
(tiempo de compilación, uso de recursos y éxito de pruebas automatizadas). También será necesario
actualizar la documentación del proyecto con cualquier cambio introducido, de modo que la
información permanezca sincronizada y disponible para todos los miembros del equipo.

Además, se sugiere programar reuniones de retrospectiva post-build para discutir los hallazgos y
acordar ajustes en los procesos, con el objetivo de fomentar la mejora continua y la prevención
de errores similares en futuros ciclos de desarrollo. Cada reunión deberá generar actas firmadas
y un plan de acción con responsables y fechas de cumplimiento.

## Registro y trazabilidad

- **Memoria permanente (Jarvis):** las tres normas quedan anotadas en la nota de memoria que
  sobrevive entre sesiones, con puntero a este documento.
- **GitHub:** `Alex17273747576777/entorno-de-herramientas-de-trabajo`, rama `main`.
- **GitLab:** espejo `Alex17273747576777/entorno-de-herramientas-de-trabajo`, rama `main`.
- Todo cambio futuro de estas normas deberá hacerse por orden expresa del dueño, con nueva
  entrada fechada en este mismo documento y nueva sincronización a ambos remotos.

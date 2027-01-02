# Estructura de Carpetas y Nomenclatura — Repositorios Propios

> **Versión:** 1.0 · **Fecha:** 2027-01-02 · **Repositorio:** `entorno-de-herramientas-de-trabajo`  
> **Propósito:** definir una estructura clara y normas de nomenclatura coherentes para todos los repositorios propios, sin delegar a subagentes externos que generan huecos y esqueletos.

---

## 1. Estructura canónica de cada repositorio propio

Cada repositorio propio debe seguir esta estructura mínima:

```
<repo>/
├── .github/                # Workflows de CI/CD, plantillas de issues, PR templates
├── .gitignore              # Ignorados de Git
├── LICENSE                 # Licencia del repositorio
├── README.md               # Documentación de entrada: qué es, cómo usar, estado
├── CHANGELOG.md            # Historial de cambios fechado
├── docs/                   # Documentación técnica, especificaciones, informes
│   ├── AUDITORIA-*.md      # Informes de auditoría con fecha
│   └── ESTRUCTURA-*.md     # Documentos de estructura y normas
├── pruebas/ o tests/       # Pruebas automatizadas (sin frameworks externos pesados)
├── herramientas/ o bin/    # Scripts y herramientas propias
├── datos/ o corpus/        # Datos de entrada/salida versionados
└── MANIFIESTO.sha256       # Hashes de copias canónicas (si aplica)
```

### Reglas de estructura

| Regla | Descripción |
|:------|:------------|
| R1 | Nada vive fuera del repositorio. No se usan $TMPDIR, /tmp o carpetas de descarga para entrega final. |
| R2 | Cada informe de auditoría lleva fecha en el nombre: `AUDITORIA-YYYY-MM-DD.md`. |
| R3 | Cada checkpoint lleva fecha: `CHECKPOINT-YYYY-MM-DD.md`. |
| R4 | Los scripts de automatización viven en `herramientas/` o `bin/`, con permiso de ejecución. |
| R5 | Las pruebas viven en `pruebas/` o `tests/` y se ejecutan con `make prueba`. |
| R6 | Si hay copias canónicas de otros repos, se registran en `MANIFIESTO.sha256` y se verifican con `comprobar-copias.sh`. |

---

## 2. Normas de nomenclatura

| Elemento | Formato | Ejemplo |
|:---------|:--------|:--------|
| Archivos de informe | `DESCRIPCION-YYYY-MM-DD.md` | `AUDITORIA-PUBLICACIONES-20270102.md` |
| Archivos de checkpoint | `CHECKPOINT-YYYY-MM-DD.md` | `CHECKPOINT-20270102.md` |
| Scripts de shell | `nombre-descriptivo.sh` | `preparar-espacio-trabajo.sh` |
| Scripts de Python | `nombre_descriptivo.py` | `auditoria.py` |
| Carpetas de documentación | `docs/` con subcarpetas por tema | `docs/`, `docs/auditorias/` |
| Carpetas de pruebas | `tests/` o `pruebas/` | `tests/pruebas.py` |
| Commits | `tipo(alcance): descripción` | `docs(publicaciones): actualiza informe a 88 entradas` |

### Convenciones de commits (estilo convencional)

| Tipo | Cuándo usarlo |
|:-----|:--------------|
| `feat` | Nueva funcionalidad o archivo |
| `fix` | Corrección de error |
| `docs` | Documentación solamente |
| `test` | Añadir o modificar pruebas |
| `refactor` | Reestructuración sin cambio de comportamiento |
| `chore` | Tareas de mantenimiento (build, CI, etc.) |

Ejemplo: `docs(publicaciones): añade checklist de validación rigurosa`

---

## 3. Registro centralizado de cambios

Cada repositorio propio debe mantener un registro de cambios en su `docs/` o en el repo central (`entorno-de-herramientas-de-trabajo`):

```
REGISTRO-CAMBIOS-20270102.md
│
├── 2027-01-02 | docs(publicaciones): checklist de validación rigurosa | Alex (Jarvis)
├── 2027-01-02 | docs(publicaciones): auditoria rigurosa de 88 publicaciones | Alex (Jarvis)
├── 2027-01-02 | fix(cimientos): destino auditoria-issues en make todo | Alex (Jarvis)
└── ...
```

Entradas obligatorias por cambio:
- Fecha (YYYY-MM-DD)
- Descripción del cambio con alcance
- Autor / responsable
- Estado (aplicado, pendiente, rechazado)
- Referencia al commit

---

## 4. Proceso de validación antes de publicar

1. **Escribir el contenido** en el repositorio local (nunca en temporales).
2. **Aplicar el checklist** (`CHECKLIST-VALIDACION-PUBLICACIONES.md`) punto por punto.
3. **Documentar el resultado** en `AUDITORIA-RIGUROSA-*.md` con fecha.
4. **Commit con mensaje convencional** y push a GitHub + GitLab.
5. **Actualizar el índice estructurado** si el cambio afecta al mapa del entorno.
6. **Notificar al dueño** si hay brechas declaradas o rechazos.

---

## 5. Repositorios propios del entorno (estado actual)

| Repositorio | Ruta | Estado de estructura |
|:------------|:-----|:---------------------|
| entorno-de-herramientas-de-trabajo | `/data/user/0/ai.antialp/files/home/projects/entorno-de-herramientas-de-trabajo` | Estructura canónica cumplida |
| la-bandita-archivo | `/data/user/0/ai.antialp/files/home/projects/la-bandita-archivo` | Estructura canónica cumplida (publicaciones/, docs/, etc.) |
| Otros repos propios | Ver `docs/orden-repos-propios-2027-01-01.md` | Pendiente de alinear a este estándar |

---

**Este documento es obligatorio para cualquier trabajo futuro sobre repositorios propios. No se aceptan entregas en archivos temporales ni estructuras improvisadas.**
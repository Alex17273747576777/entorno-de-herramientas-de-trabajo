#ifndef RED_BINDINGS_H
#define RED_BINDINGS_H

/* Generado por cbindgen desde src/lib.rs · no editar a mano */

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#ifdef __cplusplus
extern "C" {
#endif

/**
 * Código numérico de una URL, o -1 si el puntero es nulo o no es UTF-8.
 *
 * # Seguridad
 * `url` debe ser un puntero válido a una cadena C terminada en NUL (o NULL).
 */
int32_t red_clasificar(const char *url);

/**
 * Nombre de la categoría, o NULL si el puntero no vale.
 *
 * # Seguridad
 * Igual que `red_clasificar`. La cadena devuelta es estática: no se libera.
 */
const char *red_categoria(const char *url);

/**
 * Versión de la biblioteca. Estática: no se libera.
 */
const char *red_version(void);

#endif  /* RED_BINDINGS_H */

#ifdef __cplusplus
}
#endif

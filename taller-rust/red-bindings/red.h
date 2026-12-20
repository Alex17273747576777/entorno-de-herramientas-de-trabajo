#ifndef RED_BINDINGS_H
#define RED_BINDINGS_H

/* red_bindings · clasificación de riesgo de URLs con ABI de C.
 * Contrato de la biblioteca del taller. Si cambia la ABI, se actualiza este fichero. */
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Clasifica una URL.
 * Devuelve 0 (seguro), 1 (revisar), 2 (alto riesgo) o -1 si el puntero es nulo
 * o el texto no es UTF-8 válido. Nunca escribe en `url`. */
int32_t red_clasificar(const char *url);

/* Nombre de la categoría: «SEGURO», «REVISAR» o «ALTO RIESGO».
 * Devuelve NULL si el puntero no vale. La cadena es estática: no se libera. */
const char *red_categoria(const char *url);

/* Versión de la biblioteca (p. ej. «1.0.0»). Estática: no se libera. */
const char *red_version(void);

#ifdef __cplusplus
}
#endif

#endif /* RED_BINDINGS_H */

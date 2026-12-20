/* demo.c · prueba real de la ABI de C contra red.h (sin bindgen: C a mano). */
#include <stdio.h>

#include "red.h"

int main(void) {
    int fallos = 0;
    struct caso {
        const char *url;
        int esperado;
    } casos[] = {
        {"https://github.com/antigem/antigem", 0},
        {"https://fmhy.net/x", 2},
        {"http://ejemplo.org", 1},
        {NULL, -1},
    };
    int total = (int)(sizeof(casos) / sizeof(casos[0]));

    printf("red_bindings %s\n", red_version());
    for (int i = 0; i < total; i++) {
        int codigo = red_clasificar(casos[i].url);
        const char *categoria = red_categoria(casos[i].url);
        printf("  %-38s -> %2d %s\n",
               casos[i].url ? casos[i].url : "(nulo)",
               codigo,
               categoria ? categoria : "(nulo)");
        if (codigo != casos[i].esperado) {
            fallos++;
        }
    }
    if (fallos) {
        printf("FALLAN %d comprobaciones\n", fallos);
        return 1;
    }
    printf("aserción: las %d comprobaciones pasan\n", total);
    return 0;
}

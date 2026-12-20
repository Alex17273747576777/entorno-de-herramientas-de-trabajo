#!/usr/bin/env python3
"""demo.py · prueba real de la ABI de C desde Python con ctypes (sin bindgen)."""
import ctypes
import pathlib
import sys


def main() -> int:
    ruta = sys.argv[1] if len(sys.argv) > 1 else str(
        pathlib.Path(__file__).resolve().parents[1] / "target" / "release" / "libred_bindings.so"
    )
    lib = ctypes.CDLL(ruta)
    lib.red_clasificar.argtypes = [ctypes.c_char_p]
    lib.red_clasificar.restype = ctypes.c_int
    lib.red_categoria.argtypes = [ctypes.c_char_p]
    lib.red_categoria.restype = ctypes.c_char_p
    lib.red_version.restype = ctypes.c_char_p

    print("red_bindings", lib.red_version().decode())
    casos = [
        (b"https://github.com/antigem/antigem", 0, b"SEGURO"),
        (b"https://fmhy.net/x", 2, b"ALTO RIESGO"),
        (b"http://ejemplo.org", 1, b"REVISAR"),
        (None, -1, None),
    ]
    fallos = 0
    for url, esperado, categoria_esperada in casos:
        codigo = lib.red_clasificar(url)
        categoria = lib.red_categoria(url)
        print(f"  {url.decode() if url else '(nulo)':38} -> {codigo:2d} {categoria.decode() if categoria else '(nulo)'}")
        if codigo != esperado or categoria != categoria_esperada:
            fallos += 1
    if fallos:
        print(f"FALLAN {fallos} comprobaciones")
        return 1
    print(f"aserción: las {len(casos)} comprobaciones pasan")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

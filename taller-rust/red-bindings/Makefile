# Makefile de red-bindings · biblioteca C y sus pruebas (C y Python).
LIB := target/release/libred_bindings.so
CC ?= gcc
CBINDGEN ?= $(HOME)/.cargo/bin/cbindgen
T := $(or $(TMPDIR),/data/user/0/ai.antialp/files/usr/tmp)
DEMO_C := $(T)/demo-red-bindings

todo: $(LIB)

$(LIB): src/lib.rs Cargo.toml ../clasificar_enlaces.rs
	cargo build --release

cabecera:
	$(CBINDGEN) --config cbindgen.toml --output red.h

# La cabecera commiteada no puede derivar de lo que cbindgen genera hoy.
# Si cbindgen no está instalado, se declara y no se finge que se verificó.
cabecera-verificada:
	@if command -v "$(CBINDGEN)" >/dev/null 2>&1; then \
	  $(CBINDGEN) --config cbindgen.toml --output $(T)/red-verificada.h >/dev/null 2>&1; \
	  diff -q red.h $(T)/red-verificada.h >/dev/null || { echo "red.h no coincide con cbindgen: ejecuta 'make cabecera'"; exit 1; }; \
	else \
	  echo "cbindgen no instalado: cabecera sin verificar (declarado)"; \
	fi

pruebas: $(LIB) cabecera-verificada
	cargo test
	$(CC) pruebas/demo.c -I. -Ltarget/release -l:libred_bindings.so -o $(DEMO_C)
	LD_LIBRARY_PATH=target/release $(DEMO_C)
	python3 pruebas/demo.py $(LIB)

limpiar:
	cargo clean
	rm -f $(DEMO_C)

.PHONY: todo cabecera cabecera-verificada pruebas limpiar

# Makefile de red-bindings · biblioteca C y sus pruebas (C y Python).
LIB := target/release/libred_bindings.so
CC ?= gcc
T := $(or $(TMPDIR),/data/user/0/ai.antialp/files/usr/tmp)
DEMO_C := $(T)/demo-red-bindings

todo: $(LIB)

$(LIB): src/lib.rs Cargo.toml ../clasificar_enlaces.rs
	cargo build --release

pruebas: $(LIB)
	cargo test
	$(CC) pruebas/demo.c -I. -Ltarget/release -l:libred_bindings.so -o $(DEMO_C)
	LD_LIBRARY_PATH=target/release $(DEMO_C)
	python3 pruebas/demo.py $(LIB)

limpiar:
	cargo clean
	rm -f $(DEMO_C)

.PHONY: todo pruebas limpiar

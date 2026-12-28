# Makefile del taller Rust · compila y prueba todas las herramientas.
BIN := bin
FUENTES := $(filter-out comun.rs,$(wildcard *.rs))
BINARIOS := $(patsubst %.rs,$(BIN)/%,$(FUENTES))

todo: $(BINARIOS)

$(BIN)/%: %.rs
	@mkdir -p $(BIN)
	@echo "  rustc -O $<"
	@rustc --edition 2021 -O $< -o $@

pruebas:
	@mkdir -p $(BIN)
	@for f in $(wildcard *.rs); do \
	  n=$$(basename $$f .rs); \
	  echo "== pruebas de $$n"; \
	  rustc --edition 2021 --test $$f -o $(BIN)/test-$$n && $(BIN)/test-$$n | grep 'test result'; \
	done
	@bash correr-paridad.sh

paridad:
	@bash correr-paridad.sh

limpiar:
	rm -rf $(BIN)

.PHONY: todo pruebas paridad limpiar

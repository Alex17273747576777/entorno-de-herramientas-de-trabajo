# Makefile del taller Rust · compila y prueba todas las herramientas.
BIN := bin
FUENTES := $(wildcard *.rs)
BINARIOS := $(patsubst %.rs,$(BIN)/%,$(FUENTES))

todo: $(BINARIOS)

$(BIN)/%: %.rs
	@mkdir -p $(BIN)
	@echo "  rustc -O $<"
	@rustc -O $< -o $@

pruebas:
	@mkdir -p $(BIN)
	@for f in $(FUENTES); do \
	  n=$$(basename $$f .rs); \
	  echo "== pruebas de $$n"; \
	  rustc --test $$f -o $(BIN)/test-$$n && $(BIN)/test-$$n | tail -1; \
	done

limpiar:
	rm -rf $(BIN)

.PHONY: todo pruebas limpiar

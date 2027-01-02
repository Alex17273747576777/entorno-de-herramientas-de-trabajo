.PHONY: prueba medir manual-tests taller-tests rust-tests pruebas-descubiertas limpiar copias copias-estrictas copias-tests entorno entorno-reporte latido todo

prueba:
	python3 tests/pruebas.py
	python3 -m unittest discover -s tests -p "test_*.py" -v

entorno:
	bash bin/preparar-espacio-trabajo.sh --solo-verificar

entorno-reporte:
	bash bin/preparar-espacio-trabajo.sh --solo-verificar --reporte-json /tmp/entorno-reporte.json


medir:
	./bin/medir-pieza muestras/p*.md --tabla

limpiar:
	find . -name __pycache__ -type d -exec rm -rf {} + 2>/dev/null; rm -f .tmp-prueba.md; true

copias:
	./proyectos/comprobar-copias.sh

copias-estrictas:
	./proyectos/comprobar-copias.sh --estricto-origen

copias-tests:
	python3 -B proyectos/gltools-reborn/herramientas/test_censo_apk.py
	python3 -B proyectos/gltools-reborn/herramientas/test_preparar_firma.py

latido:
	cd /home/user/work/cero-X-app && python3 tools/latido.py --entorno || \
		echo "latido: el proyecto no está en este equipo; la copia de herramientas/ se verifica con 'make copias'"

todo: prueba copias-estrictas copias-tests

shellcheck:
	@if command -v shellcheck >/dev/null 2>&1; then shellcheck bin/*.sh proyectos/*.sh; else echo "shellcheck no instalado; omitiendo (opcional)"; fi

# Las cuatro suites del manual de La Bandita. Existían desde antes y `make todo` no las llamaba:
# 25 comprobaciones que se ejecutaban solo si alguien se acordaba de entrar en la carpeta. Se
# comprobó con una mutación (romper la detección de la firma en vara_bandita.py) que dos de las
# cuatro la cazan, así que estaban vivas, no olvidadas.
manual-tests:
	@for f in proyectos/la-bandita/manual-v0.0.1/test_*.py; do \
		echo "== $$f"; \
		python3 -B "$$f" || exit 1; \
	done

# La prueba del guardián de equipo/habilidades es de pytest y nadie la ejecutaba
# (pruebas-descubiertas la señalaba). Se le da su destino y entra en `todo`.
guard-tests:
	@python3 -m pytest -q equipo/habilidades/test_guard.py

# Las pruebas de taller-herramientas tampoco tenían destino (pruebas-descubiertas
# las señalaba) y además importaban un paquete `herramientas` que no existe: el
# módulo vive en taller-herramientas/, que ya está en sys.path.
taller-tests:
	@python3 -B -m unittest discover -s taller-herramientas/tests -p "test_*.py" -v

auditoria-issues:
	@python3 -m unittest discover -s taller-trabajo/auditoria-issues -p "test_*.py" -v 2>/dev/null || \
		python3 -B taller-trabajo/auditoria-issues/test_auditar_comentarios_issues.py

# Y una comprobación de que no queda ninguna prueba fuera: si aparece un test_*.py que ni
# `prueba` ni `manual-tests` ejecutan, esto lo dice en vez de dejarlo criando polvo.
pruebas-descubiertas:
	@python3 -B bin/pruebas-descubiertas.py

# Las suites Rust del taller, del proyecto Cargo y de la biblioteca C/Python.
# `todo` no las llamaba: el gate canónico se quedaba a medias.
rust-tests:
	$(MAKE) -C taller-rust pruebas
	cd taller-rust/taller-cargo && cargo test --locked
	$(MAKE) -C taller-rust/red-bindings pruebas

todo: prueba copias-estrictas copias-tests manual-tests guard-tests taller-tests auditoria-issues rust-tests pruebas-descubiertas

#!/usr/bin/env bash
# correr-paridad.sh · el arnés único de paridad Python ↔ Rust sobre fixtures.
#
# Qué hace : compila los binarios que necesita y corre, para cada caso
#            determinista, el original Python y su par Rust sobre la misma
#            fixture, comparando salida, errores y código de salida byte a
#            byte. Si algo difiere, lo dice con el diff y sale 1.
# Qué no hace: no toca la red. Las herramientas de red/API ya tienen su
#            paridad viva registrada por pieza (benchmarks del plan de
#            migración) y sus fixtures en los tests unitarios; aquí solo va
#            lo que se puede comparar en cualquier máquina sin credenciales.
# Uso      : bash taller-rust/correr-paridad.sh   (también entra en
#            `make -C taller-rust pruebas`)
# Salida   : 0 todo igual · 1 algún caso distinto o no se pudo construir

set -u

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RAIZ="$(cd "$SCRIPT_DIR/.." && pwd)"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/correr-paridad.XXXXXX")" || exit 1
trap 'rm -rf "$WORK"' EXIT

fallos=0
total=0

compara() {
    # compara NOMBRE <salida_py> <exit_py> <salida_rs> <exit_rs>
    local nombre="$1" ae="$2" be="$3"
    total=$((total + 1))
    if [ "$ae" = "$be" ] && cmp -s "$WORK/a.out" "$WORK/b.out" && cmp -s "$WORK/a.err" "$WORK/b.err"; then
        echo "  ok   $nombre"
    else
        fallos=$((fallos + 1))
        echo "  FALLO $nombre (exit py=$ae rust=$be)"
        diff -u "$WORK/a.out" "$WORK/b.out" | head -20
        diff -u "$WORK/a.err" "$WORK/b.err" | head -20
    fi
}

echo "== construir binarios"
if ! make -C "$RAIZ/taller-rust" bin/doctor bin/inventario_entorno bin/validar_workflows bin/plano bin/guard bin/verificar bin/verificar_perfil bin/compuerta_canal bin/generar_inventario_set bin/comparar_kotlin bin/ojo >"$WORK/build.log" 2>&1; then
    echo "FALLO al construir los binarios de la raíz:"; cat "$WORK/build.log"; exit 1
fi
if ! (cd "$RAIZ/taller-rust/taller-cargo" && cargo build --locked --bin vigia_issues --bin cierre --bin espejar --bin gh --bin verificar_issues) >"$WORK/build-cargo.log" 2>&1; then
    echo "FALLO al construir los binarios de taller-cargo:"; cat "$WORK/build-cargo.log"; exit 1
fi

# HOME fixture para doctor: su autoprueba exige las dos rutas legacy de
# credenciales existentes con permisos 600 (en un HOME real ya no viven ahí).
FAKEHOME="$WORK/home"
mkdir -p "$FAKEHOME/.config/credenciales" "$FAKEHOME/.config/llave-archivo/.config/sesion"
printf 'x\n' > "$FAKEHOME/.config/credenciales/tokens.env"
printf 'x\n' > "$FAKEHOME/.config/llave-archivo/.config/sesion/tokens.json"
chmod 600 "$FAKEHOME/.config/credenciales/tokens.env" "$FAKEHOME/.config/llave-archivo/.config/sesion/tokens.json"

echo "== casos"

HOME="$FAKEHOME" python3 "$RAIZ/taller-herramientas/doctor.py" --autoprueba >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
HOME="$FAKEHOME" "$RAIZ/taller-rust/bin/doctor" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "doctor --autoprueba" "$ae" "$be"

python3 "$RAIZ/taller-herramientas/inventario_entorno.py" --autoprueba >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
"$RAIZ/taller-rust/bin/inventario_entorno" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "inventario_entorno --autoprueba" "$ae" "$be"

python3 "$RAIZ/espacio-trabajo/espejos/plano.py" --autoprueba >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
"$RAIZ/taller-rust/bin/plano" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "plano --autoprueba" "$ae" "$be"

(cd "$RAIZ" && python3 kit/validar_workflows.py --json) >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
(cd "$RAIZ" && taller-rust/bin/validar_workflows --json) >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "validar_workflows --json (este repo)" "$ae" "$be"

cat > "$WORK/cambios.jsonl" <<'EOF'
{"fecha": "2026-01-01T00:00:00Z", "repo": "o/r", "campo": "head", "antes": "a", "despues": "b"}
{"fecha": "2026-01-01T00:00:00Z", "repo": "o/r", "campo": "issues_abiertos", "antes": 3, "despues": 9}
{"fecha": "2026-01-01T00:00:00Z", "repo": "p/q", "campo": "issues_abiertos", "antes": 5, "despues": 2}
no-json
{"fecha": "2026-01-01T00:00:00Z", "repo": "p/q", "campo": "issues_abiertos", "antes": null, "despues": 4}
EOF
python3 "$RAIZ/espacio-trabajo/espejos/vigia_issues.py" --historial "$WORK/cambios.jsonl" --ultimos 2 >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
"$RAIZ/taller-rust/taller-cargo/target/debug/vigia_issues" --historial "$WORK/cambios.jsonl" --ultimos 2 >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "vigia_issues fixture --ultimos 2" "$ae" "$be"

python3 "$RAIZ/equipo/habilidades/guard.py" --autoprueba >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
"$RAIZ/taller-rust/bin/guard" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "guard --autoprueba" "$ae" "$be"

python3 "$RAIZ/equipo/habilidades/verificar.py" --autoprueba >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
"$RAIZ/taller-rust/bin/verificar" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "verificar --autoprueba (ambos salen 1)" "$ae" "$be"

python3 "$RAIZ/habilidades/verificar_perfil.py" --autoprueba >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
"$RAIZ/taller-rust/bin/verificar_perfil" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "verificar_perfil --autoprueba" "$ae" "$be"

python3 "$RAIZ/equipo/habilidades/espejar.py" --autoprueba >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
"$RAIZ/taller-rust/taller-cargo/target/debug/espejar" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "espejar --autoprueba" "$ae" "$be"

python3 "$RAIZ/equipo/habilidades/gh.py" --autoprueba >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
"$RAIZ/taller-rust/taller-cargo/target/debug/gh" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "gh --autoprueba" "$ae" "$be"

python3 "$RAIZ/equipo/habilidades/verificar_issues.py" --autoprueba >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
"$RAIZ/taller-rust/taller-cargo/target/debug/verificar_issues" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "verificar_issues --autoprueba" "$ae" "$be"

# cierre.py importa `tokens` desde el kit (ya no vive ahí): stub perezoso que
# lee el almacén local solo si alguien lo llama; su autoprueba usa transporte falso.
mkdir -p "$WORK/stub"
cat > "$WORK/stub/tokens.py" <<'EOF'
import json, pathlib
def leer(clave):
    try:
        return json.load(open(pathlib.Path.home() / ".config/sesion/tokens.json")).get(clave)
    except Exception:
        return None
EOF
PYTHONPATH="$WORK/stub" python3 "$RAIZ/equipo/habilidades/cierre.py" --autoprueba >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
"$RAIZ/taller-rust/taller-cargo/target/debug/cierre" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "cierre --autoprueba (con stub de tokens)" "$ae" "$be"

PYTHONPATH="$WORK/stub:$RAIZ/equipo/habilidades:$RAIZ/armeria/herramientas" python3 "$RAIZ/armeria/herramientas/ojo.py" --autoprueba >"$WORK/a.out" 2>"$WORK/a.err"; ae=$?
"$RAIZ/taller-rust/bin/ojo" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err"; be=$?
compara "ojo --autoprueba (con stub de tokens)" "$ae" "$be"

# Solo-Rust: no tienen original Python con --autoprueba comparable (el de
# compuerta lo rechaza, los otros dos nacieron en Rust); se exige salida 0
# con «0 fallos», sin comparar contra Python.
for pieza in compuerta_canal generar_inventario_set comparar_kotlin; do
    total=$((total + 1))
    if "$RAIZ/taller-rust/bin/$pieza" --autoprueba >"$WORK/b.out" 2>"$WORK/b.err" && grep -q "0 fallos" "$WORK/b.out"; then
        echo "  ok   $pieza --autoprueba (solo-Rust)"
    else
        fallos=$((fallos + 1))
        echo "  FALLO $pieza --autoprueba (solo-Rust)"; cat "$WORK/b.out" "$WORK/b.err" | head -20
    fi
done

echo "paridad: $((total - fallos))/$total casos iguales, $fallos fallos"
[ "$fallos" -eq 0 ]

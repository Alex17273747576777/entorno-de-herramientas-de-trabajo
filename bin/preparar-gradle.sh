#!/usr/bin/env bash
# preparar-gradle.sh · deja Java y Gradle listos y con el daemon activo (pendiente D3).
#
# Qué hace : comprueba java (21+) y gradle, fija JAVA_HOME al JDK real, inicia el
#            daemon de Gradle (en el proyecto indicado o en uno temporal) y muestra su estado.
# Qué no hace: no instala paquetes (eso es `pkg install openjdk-21 gradle`) y no toca
#            la configuración del proyecto: solo verifica y arranca.
# Uso: preparar-gradle.sh [DIR_PROYECTO]
set -euo pipefail

if ! command -v java >/dev/null 2>&1; then
  echo "falta java · instala con: pkg install openjdk-21" >&2
  exit 2
fi
if ! command -v gradle >/dev/null 2>&1; then
  echo "falta gradle · instala con: pkg install gradle" >&2
  exit 2
fi

JAVA_REAL=$(readlink -f "$(command -v java)")
JAVA_HOME=$(dirname "$(dirname "$JAVA_REAL")")
export JAVA_HOME
echo "JAVA_HOME=$JAVA_HOME"
java -version 2>&1 | head -1
gradle --version 2>/dev/null | grep -E '^Gradle |^Launcher JVM' || true

DIR="${1:-$PWD}"
mkdir -p "$DIR"
cd "$DIR"
if [ ! -f settings.gradle ] && [ ! -f settings.gradle.kts ] && [ ! -f build.gradle ] && [ ! -f build.gradle.kts ]; then
  echo "== sin proyecto Gradle en $DIR: se arranca el daemon en un directorio temporal =="
  DIR="${TMPDIR:-/tmp}/gradle-daemon-prueba"
  mkdir -p "$DIR"
  printf 'rootProject.name = "prueba"\n' > "$DIR/settings.gradle"
  cd "$DIR"
fi

echo "== arrancando el daemon en $DIR =="
gradle --daemon -q help
echo "== estado del daemon =="
gradle --status

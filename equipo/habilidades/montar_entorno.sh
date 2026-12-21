#!/usr/bin/env bash
# Monta el entorno de compilación Android completo desde un sandbox vacío.
# Idempotente: se puede lanzar las veces que haga falta.
# El sandbox tiene 1 GB de RAM; sin swap, Gradle muere con "daemon has disappeared".
set -uo pipefail
LOG=/var/tmp/entorno-setup.log
paso() { echo "=== [$(date +%H:%M:%S)] $*" | tee -a "$LOG"; }

paso "swap de 8 GB"
# /sbin no está en el PATH de este sandbox: `swapon` a secas da «command not found» y el script
# seguía adelante como si el swap estuviera bien. Se usa la ruta absoluta y se COMPRUEBA.
SWAPON=$(command -v swapon || echo /sbin/swapon)
if ! "$SWAPON" --show 2>/dev/null | grep /swapfile >/dev/null; then
  sudo fallocate -l 8G /swapfile 2>/dev/null || sudo dd if=/dev/zero of=/swapfile bs=1M count=8192 status=none
  sudo chmod 600 /swapfile && sudo mkswap /swapfile >/dev/null && sudo swapon /swapfile
fi
if "$SWAPON" --show 2>/dev/null | grep /swapfile >/dev/null; then
  paso "swap: activo ($("$SWAPON" --show | awk '/swapfile/{print $3}'))"
else
  paso "swap: AUSENTE — Gradle morirá con 'daemon has disappeared'"
fi

paso "JDK 21"
if [ ! -d /usr/lib/jvm/java-21-openjdk-amd64 ]; then
  sudo apt-get update -qq 2>&1 | tee -a "$LOG" >/dev/null
  sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq openjdk-21-jdk-headless unzip curl git 2>&1 | tee -a "$LOG" >/dev/null
fi
java -version 2>&1 | head -1 | tee -a "$LOG"

paso "Android SDK: cmdline-tools + platform 36 + platform 37.2 + build-tools 36 y 37"
# NUNCA dentro de /home/user: esa es la caja de entrega (128 MB / 10.000 ficheros).
SDK=/var/tmp/android-sdk
mkdir -p "$SDK/cmdline-tools"
if [ ! -x "$SDK/cmdline-tools/latest/bin/sdkmanager" ]; then
  curl -sSL -o /tmp/ct.zip https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip
  unzip -q /tmp/ct.zip -d /tmp/ct && mv /tmp/ct/cmdline-tools "$SDK/cmdline-tools/latest" && rm -rf /tmp/ct /tmp/ct.zip
fi
export JAVA_HOME=/usr/lib/jvm/java-21-openjdk-amd64 ANDROID_SDK_ROOT=$SDK ANDROID_HOME=$SDK
export PATH=$SDK/cmdline-tools/latest/bin:$SDK/platform-tools:$PATH
yes | sdkmanager --licenses >>"$LOG" 2>&1
sdkmanager --install "platform-tools" "platforms;android-36" "platforms;android-37.2" \
  "build-tools;36.0.0" "build-tools;37.0.0" >>"$LOG" 2>&1
ls "$SDK/platforms" "$SDK/build-tools" | tee -a "$LOG"

paso "Gradle: memoria ajustada al sandbox"
mkdir -p /home/user/.gradle
cat > /home/user/.gradle/gradle.properties <<'EOF'
org.gradle.jvmargs=-Xmx1600m -XX:MaxMetaspaceSize=512m
org.gradle.parallel=false
org.gradle.workers.max=1
org.gradle.daemon=false
org.gradle.caching=true
kotlin.incremental=false
EOF

paso "FIN. java=$(java -version 2>&1|head -1|cut -d'"' -f2) sdk=$(ls $SDK/platforms|tr '\n' ',')"

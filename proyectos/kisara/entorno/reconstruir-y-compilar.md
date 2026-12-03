# Kisara · reconstruir y compilar

## Regla que nació de una falla real

**Clonar en `/tmp`, nunca en `/home/user`.** El snapshot del entorno solo guarda 128 MB y 10.000 ficheros;
un clon de Kisara son 568 MB y decenas de miles de ficheros. Clonar dentro de `/home/user` **borra el
trabajo de los demás proyectos**. Costó 78.295 ficheros aprendido.

## Receta medida (30m35s, 483 tareas, 5 APK)

```bash
bash /home/user/habilidades/kit/montar_entorno.sh      # swap 8G + JDK21 + SDK36/37.2 + gradle.properties
cd /tmp && git clone https://github.com/Alex17273747576777/kisara.git kisara && cd kisara
git checkout main                                     # ya trae el arreglo de dependencia
echo "sdk.dir=/home/user/android-sdk" > local.properties
./gradlew :app:assembleDebug --no-daemon --max-workers=1 \
  -Dorg.gradle.jvmargs="-Xmx1600m -XX:MaxMetaspaceSize=512m"
```

## Límites duros, comprobados

| Intento | Resultado |
|---|---|
| `compileSdk 37` | `Failed to find target with hash string 'android-37'` — no existe la 37 entera |
| `compileSdk 37.2` | `Assignment type mismatch: actual type is 'Double', but 'Int?' was expected` |
| `targetSdk 37` | exige `compileSdk ≥ 37`, que es lo que no compila |
| Emular en el sandbox | imposible: sin `/dev/kvm`, sin flags `vmx`/`svm` |
| Emular en CI | **funciona**: los runners de GitHub sí exponen `/dev/kvm` |

## Qué se pierde al reiniciar y cómo se rearma

- **Se pierde:** el clon, el SDK, el JDK, el swap, los APK.
- **No se pierde:** las ramas del fork en GitHub, el repo de entorno, Dropbox/Drive.
- **Se rearma en:** 1 minuto el entorno (`montar_entorno.sh`) + 30 minutos el build.

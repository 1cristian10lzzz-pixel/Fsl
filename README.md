# FSL: Refugio — prototipo 3D para Android

Juego independiente de supervivencia y construccion desarrollado en Rust + Macroquad.
Este proyecto no incluye codigo ni recursos propietarios de Hytale.

## Estado de esta rama

- Renderizador voxel 3D ligero con camara en tercera persona y terreno por bloques.
- Mundo determinista 64x64 con hierba, tierra, agua, arboles, rocas y arbustos.
- Movimiento, recoleccion, hambre, salud, ciclo dia/noche y criaturas hostiles.
- Construccion de muros de madera y piedra con colisiones.
- Herramientas fabricables (hacha, pico y espada) con mejoras de recoleccion y combate.
- Armadura fabricable que reduce el daño recibido y se representa en el modelo 3D del jugador.
- Fogatas fabricables que iluminan el entorno y mantienen alejadas a las criaturas.
- Guardado local automatico, compatible con partidas antiguas.
- Controles tactiles con joystick y botones; el grupo de botones y el joystick se pueden mover por separado.

Esta rama es una version de desarrollo. No se declara terminada ni se garantiza un APK hasta que el flujo de GitHub Actions complete las pruebas y la compilacion.

## Jugar en escritorio

```sh
cargo run --release
```

WASD o flechas para moverte; E para recoger; B para activar construccion; 1 y 2 para elegir muro; F para comer; Espacio para atacar. Los botones en pantalla tambien se pueden pulsar con raton.

## Controles tactiles

- Joystick: moverse.
- USAR/COLOCAR: recoger recursos o colocar el muro seleccionado.
- MOCHILA: ver recursos y costes de construccion.
- BAYAS: comer y recuperar hambre/salud.
- MADERA/PIEDRA: seleccionar el material del muro.
- CONSTRUIR: alternar el modo de construccion.
- ATACAR: golpear criaturas cercanas.
- ARMADURA: fabrica una proteccion con 8 de madera y 6 de piedra; reduce el daño de los enemigos.
- MOVER UI (o tecla L): activa el editor de controles. Arrastra el joystick o el grupo de botones y pulsa GUARDAR UI para salir. La distribucion se guarda en la partida.

## Android ARM64

Se necesita Rust, Android SDK/NDK y cargo-apk:

```sh
rustup target add aarch64-linux-android
cargo install cargo-quad-apk --locked
cargo quad-apk build --release
```

El flujo **Android ARM64 APK** instala el NDK, ejecuta formato y tests, y empaqueta el juego con cargo-quad-apk. Si termina correctamente, publica el APK como artefacto descargable en GitHub Actions.

## Sistemas actuales y objetivos

**Ya implementados:** mundo 3D voxel basico, camara tercera persona con giro tactil y zoom por pellizco, exploracion, recoleccion, recursos, supervivencia, enemigos nocturnos, combate basico, herramientas y armadura fabricables, fogatas con zona segura, construccion de muros, inventario visual, guardado y controles movibles.

**Pendiente para una version mas completa:** durabilidad de herramientas, mas recetas y estaciones de trabajo, mas bloques y biomas diferenciados, cuevas y estructuras, animaciones, audio, mejores modelos/iluminacion, chunks optimizados, pruebas en dispositivos reales y pulido de rendimiento.

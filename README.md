# FSL: Refugio

Un juego original de supervivencia y construccion en 2D, hecho con Rust y
Macroquad para escritorio y Android. No utiliza codigo, recursos ni marcas de
Hytale.

## Jugar en escritorio

```sh
cargo run --release
```

WASD o flechas para moverte; E para recoger recursos cercanos; B para activar
el modo construccion; 1 y 2 para elegir muros de madera o piedra; clic para
colocar. F consume una baya y Espacio ataca a criaturas cercanas. Los botones
en pantalla tambien se pueden pulsar con raton.

## Controles tactiles

Usa el joystick virtual de la esquina inferior izquierda. Los botones de la
derecha sirven para recoger, abrir la mochila, comer, elegir material, alternar
el modo construccion y atacar.

## Android

Se necesita Rust con el target `aarch64-linux-android`, Android SDK/NDK y
`cargo-apk`. Configuracion inicial:

```sh
rustup target add aarch64-linux-android
cargo install cargo-apk
cargo apk build --release --target aarch64-linux-android
```

El APK se genera en `target/release/apk/fsl-refugio.apk`.

## Caracteristicas

- Mundo de bosque generado de forma determinista con claros, agua y recursos.
- Recoleccion de madera, piedra y bayas; salud, hambre y ciclo de dia/noche.
- Fabricacion y colocacion de muros de madera/piedra, con colisiones.
- Criaturas nocturnas que persiguen al jugador y pueden ser repelidas.
- Guardado local automatico al recoger, construir y recibir dano.
- Interfaz adaptable, joystick virtual y botones tactiles.

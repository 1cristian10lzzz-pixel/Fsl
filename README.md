# FSL: Refugio — supervivencia voxel 3D para Android

Juego original de supervivencia y construccion desarrollado en Rust + Macroquad.
El proyecto no incluye codigo, mapas ni recursos propietarios de otros juegos.

## Estado de esta rama

- Renderizador voxel 3D ligero con camara en tercera persona, orbita tactil y zoom por pellizco.
- Mundo determinista con praderas, musgo, rocas, arena, nieve y agua.
- Cuevas subterráneas transitables con túneles, cámaras, cristales y regreso a la superficie.
- Ruinas antiguas explorables con botín único y ubicaciones persistentes.
- Recursos basicos y minerales de cobre y hierro en el bioma rocoso.
- Supervivencia: hambre, salud, ciclo dia/noche, guardado automatico y criaturas hostiles.
- Herramientas y armadura con durabilidad, rotura y reparacion.
- Banco de trabajo para equipo avanzado y horno para fundir minerales.
- Lingotes de cobre y hierro, antorchas, fogatas y tres tipos de muros.
- Sombras, lobos y golems con comportamientos, resistencia y botines distintos.
- Renderizado optimizado con ventana de visibilidad, índice compacto de muros, nivel de detalle por distancia y antorchas subterráneas independientes.
- Mochila conectada a recetas, estaciones y fundicion.
- Guardado atomico, copia .bak, recuperacion y migracion de partidas.
- Joystick y botones tactiles movibles por separado; sensibilidad de camara ajustable.

La rama Android 3D esta en desarrollo. La compilacion y las pruebas automatizadas se validan mediante GitHub Actions. La instalacion y el rendimiento en dispositivos fisicos siguen requiriendo pruebas manuales.

## Jugar en escritorio

```sh
cargo run --release
```

WASD o flechas para moverte; E para recoger; B para activar construccion; 1, 2 o 3 para seleccionar el tipo de muro; F para comer; Espacio para atacar.

## Controles tactiles

- Joystick: moverse.
- USAR/COLOCAR: recoger recursos o colocar el muro seleccionado.
- MOCHILA: consultar materiales, fabricar, reparar equipo, colocar estaciones y fundir minerales.
- BAYAS: comer y recuperar hambre/salud.
- MATERIAL: alternar muro de madera, piedra y reforzado.
- CONSTRUIR: alternar modo de construccion.
- ATACAR: golpear criaturas cercanas.
- CAM - / CAM +: ajustar sensibilidad tactil de la camara.
- MOVER UI (o tecla L): arrastrar el joystick o el grupo de botones y guardar la distribucion.

La fundicion necesita un horno cercano; el horno necesita un banco de trabajo cercano. La espada y la armadura tambien requieren estar junto a un banco de trabajo. Los minerales de cobre y hierro requieren un pico con durabilidad disponible.

## Android ARM64

Se necesita Rust, Android SDK/NDK y cargo-apk:

```sh
rustup target add aarch64-linux-android
cargo install cargo-quad-apk --locked
cargo quad-apk build --release
```

El flujo **Android ARM64 APK** ejecuta formato y pruebas, compila el APK y valida su manifiesto y biblioteca ARM64. El artefacto se publica en GitHub Actions cuando termina correctamente.

## Pendiente

- Probar instalacion, controles y sesiones largas en telefonos reales.
- Mejorar animaciones y añadir audio original con pruebas auditivas en Android.
- Medir y ajustar consumo, memoria y rendimiento en teléfonos físicos; el renderizador actual sigue usando un mapa de 64 × 64 casillas y no es todavía un mundo infinito por chunks.
- Probar iluminación y sesiones largas en dispositivos físicos.

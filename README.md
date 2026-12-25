# TITÁN

TITÁN es un sandbox 3D original para Android, centrado en exploración, supervivencia y construcción. El código de Minefade 1.0 entregado por el usuario se usa como referencia técnica para establecer una barra de calidad más alta; TITÁN mantiene su propio producto, paquete, datos y evolución.

## Estado real

La rama contiene actualmente un prototipo 3D inicial en Rust. Aún no es un juego completo. Faltan, entre otros, chunks persistentes, renderer de mallas, colisiones, inventario, crafting, supervivencia, biomas completos, entidades, IA, guardado, multijugador y mods.

## Compilar

```sh
cargo check
cargo test
cargo run --release
```

## Android

GitHub Actions configura JDK 17, Rust, Android SDK/NDK y cargo-apk; valida el crate y sus tests antes de generar el APK ARM64. El APK solo se considerará entregable después de verificar su compilación, firma, instalación e inicio en Android.

## Reglas

- Minefade es referencia técnica, no un permiso para copiar módulos sin revisar su contrato y dependencias.
- Una sola implementación activa del generador de terreno.
- No retirar ni sustituir sistemas funcionales sin pruebas de equivalencia.
- No declarar funciones completas por existir código: deben compilarse y probarse.
- No presentar un APK vacío, roto o no verificado como entrega final.

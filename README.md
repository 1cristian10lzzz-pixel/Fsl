# TITÁN

TITÁN es un sandbox 3D original para Android, desarrollado desde cero y separado de Minefade. Su objetivo es evolucionar hacia un juego completo de exploración, supervivencia y construcción.

## Estado actual

Esta primera base contiene un prototipo 3D ejecutable: terreno determinista de bloques, cámara en primera persona, movimiento, selección de bloques y controles táctiles en pantalla para romper/colocar. **No representa todavía el juego completo**: guardado, inventario, crafting, biomas, entidades, multijugador, mods y optimización avanzada están planificados para fases posteriores.

## Ejecutar en escritorio

```sh
cargo run --release
```

Controles: WASD/flechas para moverse; Espacio/Shift para subir y bajar; Q/E para girar; R/F para inclinar la cámara; 1-3 para seleccionar bloque; clic derecho para romper. En pantalla hay controles táctiles de movimiento, romper y colocar.

## Android

El workflow de GitHub Actions compila el APK para ARM64 y publica el archivo como artefacto de la ejecución. Requiere Android SDK/NDK y el target Rust Android, instalados automáticamente por CI.

## Principios del proyecto

- Proyecto independiente; no reutiliza código ni sistemas de Minefade.
- Una sola implementación activa del generador de terreno.
- Sistemas sustituidos solo después de pruebas.
- No declarar una fase terminada sin compilación y pruebas verificables.

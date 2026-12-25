# TITÁN

TITÁN es un sandbox 3D original para Android, centrado en exploración, supervivencia y construcción. Minefade se utiliza como referencia técnica y banco de comparación; TITÁN mantiene su propio código, paquete, formato de mundo y evolución.

## Estado real

TITÁN sigue en desarrollo y todavía no es un juego completo.

### Implementado en el núcleo actual
- Terreno determinista con ruido suave de varias escalas y semilla estable.
- Chunks de 16 × 64 × 16 con almacenamiento tipado de bloques y revisión de edición.
- Movimiento del jugador con gravedad, salto y colisión AABB por ejes con subpasos.
- Raycasting voxel DDA para identificar el primer bloque y la cara correcta al romper o colocar.
- Greedy mesher CPU que fusiona caras, elimina superficies internas y permite consultar bloques vecinos para evitar costuras.
- Formato binario de mundo versionado con checksum y escritura atómica; recuperación/gestión de mundos aún pendiente.
- Pruebas unitarias para chunks, revisiones, continuidad, colisiones, raycasting, meshing y corrupción de guardados.

### Pendiente importante
- Integración del greedy mesher con el renderizador GPU y sustitución del dibujado de cubos individuales.
- Streaming asíncrono, caché de chunks y límites de memoria.
- Integración del guardado con mundos activos, autosave, recuperación y migraciones compatibles.
- Biomas, cuevas, agua, estructuras, vegetación, minerales y clima.
- Inventario, recetas, supervivencia, entidades, IA, animaciones, audio, mods y multijugador.
- UI táctil completa, optimización de GPU/CPU y pruebas de instalación e inicio en dispositivos Android reales.

## Compilar

```sh
cargo check
cargo test
cargo run --release
```

## Android

El flujo CI prepara JDK 17, Rust, Android SDK/NDK y el empaquetador específico de Macroquad. El APK solo se considera entregable cuando el build genera un archivo válido y se verifican su firma, ABI, instalación e inicio.

## Reglas de ingeniería

- Una sola implementación activa del generador de terreno.
- No cambiar IDs de bloques ni contratos de guardado una vez publicados sin migración explícita.
- No retirar sistemas funcionales hasta verificar sus sustitutos.
- Las ediciones del jugador deben sobrevivir a guardados, recargas y regeneración de chunks.
- Ninguna malla obsoleta puede reemplazar una revisión más reciente del chunk.
- No declarar funciones completas por existir código: deben compilarse y probarse.
- No presentar un APK vacío, roto o no verificado como entrega final.

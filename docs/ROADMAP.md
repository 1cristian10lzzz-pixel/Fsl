# Hoja de ruta de TITÁN

La auditoría comparativa con Minefade está en `docs/MINEFADE_TECHNICAL_BENCHMARK.md`.

## Fase 1 — Motor y cimientos
- [x] Proyecto Rust independiente y prototipo 3D inicial.
- [x] CI Android ARM64 configurada; empaquetado aún en validación.
- [x] Tipos de bloque, almacenamiento de chunks 16 × 64 × 16 y revisiones de edición.
- [x] Generación de relieve determinista y suave con semilla.
- [x] Raycasting voxel DDA para selección exacta de bloques.
- [ ] Separar núcleo de simulación, plataforma y presentación.
- [x] Greedy mesher CPU con culling de caras internas, fusión de rectángulos y consulta de bloques vecinos.
- [ ] Integrar las mallas en GPU, limitar índices por lote y evitar el dibujado individual de cubos.
- [ ] Invalidación por revisión; ninguna malla vieja puede sobrevivir a una edición.
- [ ] Pruebas de caras fantasma, caras ausentes, costuras, transparencia y límites.
- [x] Núcleo de guardado binario versionado, con checksum y reemplazo atómico probado.
- [ ] Integrar guardado/carga con mundos activos, autosave, recuperación y migraciones.
- [ ] Pruebas host y smoke test Android real.

## Fase 2 — Mecánicas
- [x] Colisiones AABB, movimiento, gravedad y salto inicial.
- [x] Romper y colocar bloques mediante selección por rayo.
- [ ] Inventario, hotbar persistente y selección táctil.
- [ ] Crafting basado en recetas y estaciones.
- [ ] Salud, hambre, daño, muerte, reaparición y progresión.

## Fase 3 — Mundo y contenido
- [ ] Un único generador procedural determinista activo, ampliado con biomas.
- [ ] Costas, ríos, cuevas, acuíferos, minerales y estructuras.
- [ ] Streaming asíncrono de chunks, prioridades, cancelación y límites de memoria.
- [ ] Vegetación y estructuras continuas entre fronteras de chunks.
- [ ] Compatibilidad de mundos guardados y conservación de ediciones del jugador.

## Fase 4 — Entidades y sistemas avanzados
- [ ] Entidades, modelos validados, esqueletos, animaciones y controladores.
- [ ] IA por estados, navegación y presupuesto de simulación por distancia.
- [ ] Agua, fluidos, clima, iluminación y audio espacial.
- [ ] Mods con manifiesto, dependencias, conflictos, permisos y rollback.
- [ ] Multijugador LAN/online con autoridad de servidor y protocolo versionado.

## Fase 5 — Android, interfaz y optimización
- [ ] UI táctil profesional, multitouch, zonas seguras y escalado.
- [ ] Perfilado de CPU/GPU/memoria, LOD, culling, batching y streaming.
- [ ] Vulkan si la matriz de dispositivos lo justifica; GLES como fallback.
- [ ] Pruebas en dispositivos de distintas capacidades y sesiones prolongadas.

## Fase 6 — Calidad y entrega
- [ ] CI reproducible, pruebas unitarias, integración, fuzzing y smoke tests.
- [ ] Verificación de firma, instalación, inicio, juego, guardado y recuperación.
- [ ] APK release ARM64 y, si es viable, otras ABI.
- [ ] Notas de versión, hashes y evidencia de pruebas.

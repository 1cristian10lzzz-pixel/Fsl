# Hoja de ruta de TITÁN

## Fase 1 — Fundamentos del motor
- [x] Proyecto Rust independiente y prototipo 3D inicial.
- [x] Terreno de bloques determinista y cámara de juego.
- [x] Movimiento básico y edición elemental de bloques.
- [ ] Sistema de chunks con límites y datos persistentes.
- [ ] Malla por chunk, greedy meshing y pruebas de caras.
- [ ] Guardado/carga versionados y recuperación ante interrupciones.
- [ ] Pruebas automatizadas y profiling en Android real.

## Fase 2 — Mecánicas
- Inventario, hotbar, minería, colocación y crafting.
- Salud, hambre, daño y progresión de supervivencia.
- Colisiones robustas y físicas de jugador.

## Fase 3 — Mundo y contenido
- Biomas, cuevas, minerales, estructuras y generación asíncrona.
- Un único generador activo; mundos antiguos conservan chunks guardados y ediciones.
- Flora, fauna, criaturas y ciclo ambiental.

## Fase 4 — Sistemas avanzados
- IA, animaciones, audio, clima, agua y efectos.
- API de mods con límites de seguridad.
- Multijugador cliente-servidor real.

## Fase 5 — Calidad y rendimiento
- Vulkan principal si la matriz de dispositivos lo permite; fallback GLES.
- Culling, LOD, greedy meshing, gestión de memoria/GPU.
- Pruebas de estrés, dispositivos Android de gama baja y estabilidad térmica.

## Fase 6 — Entrega
- QA funcional y de rendimiento.
- APK firmado de release, versionado y notas de cambios.
- Verificación de instalación, inicio, partida y guardado en dispositivos.

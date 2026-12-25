# Minefade 1.0 — auditoría de referencia técnica para TITÁN

Fuente examinada: archivo Minefade-1.0.zip proporcionado por el usuario el 25-12-2026. Este documento distingue capacidades visibles en el código de objetivos aún no implementados en TITÁN.

## Capacidades verificadas en el archivo de referencia

- Núcleo Rust con módulos separados para terreno, render, fluidos, navegación, LAN, registro de contenido, paquetes de mods y contenido de mods.
- Frontera JNI/FFI entre Android, Rust y C++.
- Renderizador de mundo y renderizador de primera persona en C++; integración GLES 3 y RmlUi.
- Mundo voxel con chunks, revisión de cambios, generación procedural, biomas, cuevas, ríos, costas, acuíferos y colocación de vegetación/estructuras entre límites de chunks.
- Sistema de entidades con carga/validación de modelos, esqueletos y controladores de animación.
- Sistema de guardado con escritura temporal, fsync y reemplazo atómico; pruebas específicas de recuperación y durabilidad.
- Sistema de mods con manifiestos, validación, paquetes y registros de contenido.
- Multijugador LAN con componentes Rust y Android.
- Amplio conjunto de pruebas automatizadas: invariantes del renderer, regresiones móviles, guardado, generación, biomas, navegación, mods, LAN, UI táctil y entrada al mundo.

La presencia de código y pruebas no demuestra por sí sola que cada función esté libre de defectos en todos los dispositivos. TITÁN debe verificar cada sistema con compilación, pruebas y ejecución real.

## Decisiones para TITÁN

TITÁN utilizará Minefade como referencia funcional y de calidad, pero conservará su identidad, paquete Android, datos de mundo y arquitectura propia. No se importará código de forma ciega ni se asumirá que un módulo está terminado por existir en Minefade.

### Diferencias de arquitectura deseadas

1. Rust como núcleo principal de simulación, mundo, chunks, generación, entidades, inventario, persistencia, red y mods.
2. Evitar una dependencia permanente de un gran motor C++ heredado. C/C++ solo se justificará en una capa de plataforma/render si las mediciones lo exigen.
3. Renderer por chunks con mallas incrementales, culling de caras, greedy meshing, revisiones por chunk y pruebas de frontera; prohibidas las caras fantasma o mallas obsoletas.
4. Generación determinista y asíncrona con un solo generador activo. Los metadatos antiguos solo sirven para compatibilidad de partidas, nunca para seleccionar un generador paralelo.
5. Guardado versionado y transaccional: archivos temporales, sincronización, reemplazo atómico, recuperación y pruebas de interrupción.
6. Multijugador con autoridad de servidor, validación de paquetes, límites de frecuencia y reconciliación; no simular una sesión LAN.
7. Mods con manifiesto versionado, dependencias, resolución de conflictos, permisos y validación antes de activar contenido.
8. UI táctil diseñada para Android: áreas seguras, multitouch, escalado, accesibilidad y pruebas de interacción.

## Matriz de paridad y superioridad

| Área | Referencia Minefade | Objetivo TITÁN |
|---|---|---|
| Renderer | GLES3, renderer de mundo y primera persona | Mallas por chunk, greedy meshing, culling, LOD y pruebas de invalidez |
| Mundo | Voxel, biomas, cuevas, ríos y estructuras | Generación determinista, streaming asíncrono, bordes sin discontinuidad y mundos extensibles |
| Persistencia | Guardado atómico y recuperación | Versionado, journal/transaction log, snapshots y pruebas de fallo |
| Entidades | Modelos, esqueletos y animación | ECS/data-oriented, animación por estados y presupuesto por distancia |
| Mods | Paquetes, registros y validación | Grafo de dependencias, sandbox/permisos, carga segura y rollback |
| LAN | Descubrimiento y sesiones | Servidor autoritativo, protocolo versionado y pruebas de pérdida/reconexión |
| Android | Kotlin + JNI + C++/Rust | Host Android mínimo y núcleo de juego Rust-first |
| Calidad | Suite amplia de regresión | CI por capas, pruebas property-based, fuzzing y smoke tests Android |

## Condición de finalización

Ninguna fila se marcará como completa hasta que exista implementación en TITÁN, pruebas automatizadas pertinentes y evidencia de ejecución. El APK de CI es un artefacto de compilación; no equivale a validación de jugabilidad en un dispositivo físico.

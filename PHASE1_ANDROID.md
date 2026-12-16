# Fases de desarrollo — FSL: Refugio

## Fase 1 — Fundacion y estabilidad Android

- [x] Configurar el paquete Android, SDK minimo y compilacion ARM64.
- [x] Crear flujo CI para formato, tests y APK ARM64.
- [x] Corregir la instalacion de NDK en el flujo.
- [x] Añadir renderizador voxel 3D y camara orbital tactil.
- [x] Guardado atomico, copia .bak y recuperacion de partidas dañadas.
- [x] Migrar partidas antiguas y validar datos de guardado.
- [x] Corregir colisiones, colocacion, enfriamiento del ataque y reaparicion.
- [x] Añadir sensibilidad de camara configurable y guardada.
- [x] Confirmar cargo fmt y cargo test en CI.
- [x] Confirmar build ARM64 y validar estructura del APK.
- [ ] Instalar y probar manualmente en un dispositivo fisico Android.

## Fase 2 — Jugabilidad y progresion

- [x] Mantener mundo, movimiento, recoleccion, hambre, salud y guardado.
- [x] Añadir biomas rocosos y de musgo, cobre y hierro extraibles.
- [x] Añadir durabilidad y reparacion de hacha, pico, espada y armadura.
- [x] Añadir banco de trabajo y horno con requisitos de proximidad.
- [x] Fundir minerales en lingotes usando combustible.
- [x] Añadir antorchas y muros reforzados.
- [x] Añadir tres tipos de criaturas con atributos y botines distintos.
- [x] Conectar las recetas a botones funcionales en la mochila.
- [x] Mostrar materiales, lingotes y estado del equipo en la interfaz.
- [x] Mantener compatibilidad y migracion de partidas de Fase 1.
- [x] Confirmar pruebas y compilacion Android de esta fase en CI.
- [ ] Probar usabilidad, rendimiento y equilibrio en varios telefonos.

## Fase 3 — Contenido, optimizacion y entrega

- [x] Añadir ruinas explorables con botín persistente de una sola vez.
- [x] Añadir entradas de cueva y red subterránea transitable con túneles, cámaras, minerales, cristales y salida.
- [x] Migrar partidas anteriores a la versión 3 sin reiniciar su progreso.
- [x] Reducir el coste de dibujado de muros y zonas iluminadas mediante índices por fotograma y mostrar una LOD visual simplificada en los bloques lejanos.
- [ ] Añadir audio original y ampliar animaciones/efectos.
- [ ] Medir consumo, memoria y rendimiento con sesiones largas en teléfonos físicos.
- [ ] Probar controles, cuevas, ruinas y guardado en dispositivos Android reales.
- [ ] Preparar firma de distribución con una clave privada del propietario y publicar notas de versión.

## Alcance

FSL es un juego original de supervivencia y construccion desarrollado en Rust + Macroquad.
No utiliza codigo, mapas ni recursos propietarios de otros juegos.

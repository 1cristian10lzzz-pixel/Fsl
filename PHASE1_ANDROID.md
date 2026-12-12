# Fase 1: base Android y preparación 3D

Esta rama prepara el proyecto FSL: Refugio para una compilación Android reproducible.
El juego que existe actualmente sigue siendo 2D; esta fase no lo presenta como un
port terminado de Hytale ni como un motor 3D ya integrado.

## Compilación Android ARM64

La acción **Android ARM64 APK** instala Rust, Java y Android NDK, ejecuta el
formateador y las pruebas, y después intenta generar el APK con cargo-apk.

- Ejecutar automáticamente al subir cambios a `main` o `android-3d-foundation`.
- También se puede iniciar manualmente desde GitHub Actions.
- Si la compilación termina correctamente, el APK aparece como artefacto
  descargable llamado `FSL-Refugio-Android-ARM64`.
- El artefacto expira a los 14 días.

## Comprobaciones locales

```sh
cargo fmt --all -- --check
cargo test --locked
rustup target add aarch64-linux-android
cargo install cargo-apk --locked
cargo apk build --release --target aarch64-linux-android
```

## Qué queda dentro de la Fase 1

- [x] Configuración Android declarada en Cargo.toml (SDK mínimo 23).
- [x] Flujo CI para formato, tests y APK ARM64.
- [ ] Confirmar el resultado real de la primera ejecución Android.
- [ ] Implementar e integrar el renderizador 3D y su cámara.
- [ ] Verificar el APK instalándolo y probándolo en un dispositivo Android.

No se marca una compilación como correcta hasta que GitHub Actions la complete.

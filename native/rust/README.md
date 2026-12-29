# zmodeler_native (Rust) — Android ARM64 native engine

```
native/rust/
  Cargo.toml        crate zmodeler_native, cdylib + rlib, jni 0.21
  src/lib.rs        module wiring + banner
  src/core.rs       Scene/Vec3/Uv/Face/Mesh, OBJ import/export, demo cube
  src/render.rs     camera (yaw/pitch/distance/pan), projection/view/mvp, vertex builder
  src/gl.rs         OpenGL ES 3 renderer with raw GLESv3 FFI (Android only)
  src/gl_stub.rs    desktop stand-in so the crate builds and tests on the host
  src/jni_bridge.rs JNI symbols for com.example.zmodeler.MainActivity
```

## Host checks (no Android SDK needed)

```sh
cd native/rust
cargo test
cargo build --release
nm -D --defined-only target/release/libzmodeler_native.so | grep Java_com_example_zmodeler
```

## Android / arm64 build (used by GitHub Actions)

```sh
export ANDROID_NDK_HOME="$ANDROID_SDK_ROOT/ndk/27.2.12479018"
cargo ndk -t arm64-v8a -o app/src/main/jniLibs build --release
```

The resulting `libzmodeler_native.so` is what `System.loadLibrary("zmodeler_native")`
loads from `MainActivity`.

## Exported JNI symbols (15)

```
Java_com_example_zmodeler_MainActivity_nativeStatus
Java_com_example_zmodeler_MainActivity_nativeOrbit / nativePan / nativeZoom
Java_com_example_zmodeler_MainActivity_nativeResetCamera
Java_com_example_zmodeler_MainActivity_nativeToggleGrid / nativeToggleWireframe
Java_com_example_zmodeler_MainActivity_nativeLoadObj / nativeSaveObj
Java_com_example_zmodeler_MainActivity_nativeSurfaceCreated / nativeSurfaceChanged / nativeDrawFrame
Java_com_example_zmodeler_MainActivity_00024ZmSurfaceView_nativeSurfaceCreated
Java_com_example_zmodeler_MainActivity_00024ZmSurfaceView_nativeSurfaceChanged
Java_com_example_zmodeler_MainActivity_00024ZmSurfaceView_nativeDrawFrame
```

The `_00024ZmSurfaceView_*` trio matches the renderer callbacks declared inside
Kotlin's `private inner class ZmSurfaceView` (JNI mangles `$` as `_00024`). The
activity-level duplicates exist for compatibility with the earlier C++ build.

## Status / limits

- Verified on host (aarch64 Linux): `cargo test` 14/14 passing, release build,
  15 JNI symbols exported.
- Not yet verified: Android device run (no Snapdragon 665 test), APK runtime,
  or GLES rendering on-device. The Android build path is the GitHub Actions job.
- Still a Wavefront OBJ reader/writer; the `.z3d` reader/writer and ZModeler
  service/plugin behavior remain unimplemented (see `CONTINUATION.md`).

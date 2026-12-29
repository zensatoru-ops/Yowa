# ZModeler2 Android Native Port (stage 2 — Rust native core)

> Mulai 2026-12-30: dokumen utama = **`Point.md`** (konteks) dan **`Contine.md`** (progres & lanjutan).

Native ARM64 Android reimplementation. The supplied original files under `runtime/zmodeler2` are retained as behavioral/reference artifacts only; PE modules are not executed by this project.

## Compatibility decision
The target is PE32 x86 with MFC80, MSVCR80, Win32/GDI/GDI+, and Direct3D-era dependencies. The project therefore uses a hybrid native reimplementation: Kotlin Android UI, **Rust** native engine (JNI + OpenGL ES 3), no Wine/Box86/Windows emulation. Exact ZModeler2 compatibility is not claimed until behavior is established from reverse-engineering evidence and user-provided fixtures.

## Current stage
- Native engine written in **Rust** (`native/rust`) built for `arm64-v8a` with `cargo-ndk`:
  - `core` — scene types + Wavefront OBJ import/export (groups, fan triangulation, negative indices, validation).
  - `render` — camera maths (orbit/pan/zoom limits) and CPU vertex building (grid + mesh, triangles or wireframe).
  - `gl` — OpenGL ES 3 renderer (raw GLESv3 bindings, ES 3.00 shaders); `gl_stub` on desktop hosts.
  - `jni_bridge` — JNI entry points for `MainActivity` (including the `ZmSurfaceView` inner-class symbols `_00024ZmSurfaceView_*`).
- Kotlin `MainActivity` with GLSurfaceView viewport, touch orbit/pan, zoom buttons, grid/wireframe toggles, OBJ open/save.
- Host-side Rust tests: `cd native/rust && cargo test` (14 tests).

## Build
Use the included GitHub Actions workflow (`.github/workflows/build.yml`): it runs `cargo test`, cross-compiles `libzmodeler_native.so` for `arm64-v8a` with `cargo-ndk`, and then builds the debug APK with Gradle. No local Android build is required.

## Legal/runtime note
The original EXE and support files are preserved as supplied. Distribute only files you are authorized to redistribute. This project does not bundle or execute Wine, Box86, Winlator, Windows emulation, or compatibility layers.

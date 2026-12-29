# ZModeler2 Android Native Port — Continuation State

> Mulai 2026-12-30: dokumen utama = **`Point.md`** (konteks) dan **`Contine.md`** (progres & lanjutan).

Last updated: 2026-12-29 (native layer ported from C++ to Rust)

## User decision

The project uses **Hybrid Native Reimplementation**. Do not use or reintroduce:

- Wine
- Box86 / Box64
- Winlator
- Windows emulation
- compatibility layers for executing the original EXE

Target: native ARM64 Android 10+, tested first on Snapdragon 665. Kotlin is used for Android UI; the native engine is written in **Rust** (decided 2026-12-29, replacing the C++20/NDK engine); rendering uses OpenGL ES 3. All builds must run through GitHub Actions because the user works from an Android phone.

## Original artifact

Location used during analysis:

```text
/root/Downloads/zmodeler2
```

Main executable:

```text
ZModeler2.exe
```

Verified facts:

- PE32 Intel 80386, unmanaged native GUI executable.
- Main EXE size: 1,208,320 bytes.
- Main EXE SHA-256: `533be700573bbc42a0761af060fb07589551a649bdbed78eb0138c5d1f23c4bc`.
- Main imports: 669 functions from 13 DLLs, including MFC80, MSVCR80, MSVCP80, USER32, GDI32, GDI+, COMCTL32, SHELL32, OLE32 and OLEAUT32.
- Main image has 3,018 PE exports; this is not a source-level public API.
- Main sections: `.text`, `.rdata`, `.data`, `.rsrc`.
- Image base: `0x400000`.
- PE data has no CLR header; this is not .NET.
- PE hardening observations: dynamic base disabled, NX compatible disabled, CFG disabled, no Authenticode table.
- Resources: 45 resources, one icon group, 16 GIF resources.

## Module inventory

There are 60 PE files in the supplied tree:

- 2 executables: `ZModeler2.exe`, `ZMAutoUpdate.exe`
- 22 filters under `Filters/` (`.zmf`)
- 21 services under `Services/` (`.zms`)
- 10 plugins under `Plugins/` (`.zmp`)
- 1 engine under `Engines/` (`D3D9.zme`)
- 4 shared modules under `Shared/` (`.zmc` and `CodeLib.zmx`)

All 60 files were checked as PE x86 modules. The 58 support files are not declarative config files; they begin with `MZ` and contain native PE sections. Most contain `.reloc`.

A generated inventory is stored at:

```text
/root/zmodeler-android/re_inventory.json
```

It contains per-file SHA-256, size, entry RVA, image base, sections, and PE data directories.

## Existing project

Project root:

```text
/root/zmodeler-android
```

Important files:

- `PORT_FEASIBILITY.md` — static recompilation decision and architecture.
- `RE_STATUS.md` — verified RE facts, current limitations, and required probes.
- `re_inventory.json` — complete PE inventory.
- `app/` — Android Gradle/Kotlin application with an OpenGL ES viewport and OBJ document picker.
- `native/rust/Cargo.toml` — crate `zmodeler_native` (cdylib + rlib), `jni = "0.21"`.
- `native/rust/src/core.rs` — scene/mesh types, demo cube, validated OBJ import/export (groups, fan triangulation, negative indices).
- `native/rust/src/render.rs` — camera maths (orbit/pan/zoom limits) and CPU vertex builder (grid + mesh, triangle/wireframe).
- `native/rust/src/gl.rs` — OpenGL ES 3 renderer via raw `GLESv3` FFI + `__android_log_print` (Android only).
- `native/rust/src/gl_stub.rs` — desktop stand-in with the same API so host builds/tests work.
- `native/rust/src/jni_bridge.rs` — 15 JNI symbols for `MainActivity` and inner class `ZmSurfaceView` (`_00024ZmSurfaceView_*`, mangled `$`), which the earlier C++ build missed.
- `native/rust/README.md` — layout, host test and cargo-ndk commands.
- The previous C++ sources (`zmodeler_core.*`, `zmodeler_native.cpp`, `CMakeLists.txt`) are removed from the tree; they remain in git history.
- `runtime/zmodeler2/` — copied original ZModeler2 files, excluding temporary `Autosave`, `Install`, and `Updates` folders.
- `.github/workflows/build.yml` — GitHub Actions Android build using JDK 17, Android SDK 35, build tools 35.0.0, and NDK 27.2.12479018.

## Implemented so far

- Native ARM64 project scaffold.
- Kotlin launcher and Android Storage Access Framework file picker.
- Rust native engine (port of the previous C++ layer):
  - `Scene`, `Mesh`, `Vec3`, `Uv`, `Face` data structures and demo cube.
  - OBJ import/export with groups, fan triangulation, negative indices, validation.
  - Camera maths and CPU vertex building (84-vertex grid, 12-triangle demo cube).
  - OpenGL ES 3 renderer with raw `GLESv3` FFI, ES 3.00 shaders, program/VBO lifecycle.
  - 15 JNI entry points, including the `ZmSurfaceView` inner-class symbols.
- 14 host-side Rust tests, all passing (`cargo test` in `native/rust`).
- GitHub Actions workflow: `cargo test` → `cargo-ndk -t arm64-v8a` → `gradle :app:assembleDebug`.
- Verified on host (aarch64 Linux): `cargo test` 14/14, `cargo check --target aarch64-linux-android`, release `libzmodeler_native.so`, 15 `Java_com_example_zmodeler_*` symbols exported.
- Verified in GitHub Actions run 52524021464 (success): `cargo test --locked` → `cargo-ndk -t arm64-v8a` → 15 JNI symbols confirmed in the Android `.so` → `:app:assembleDebug` BUILD SUCCESSFUL → artifact `zmodeler2-native-port-debug` (app-debug.apk contains `lib/arm64-v8a/libzmodeler_native.so`, 406,992 bytes).
- Not yet verified: installing/running that APK on the Snapdragon 665 device (no on-device test yet).

OBJ is only an early test fixture. It is not the final compatibility target.

## Not completed / do not claim as complete

- No complete ZModeler2 project-format reader/writer.
- No verified ZModeler2 scene graph reconstruction.
- No verified host-to-plugin ABI.
- No decompiled function map for x86 modules (Ghidra 12.2 via REA is now installed and can analyze `ZModeler2.exe`; analysis yields 9,218 procedures for the main EXE, but no per-module map has been written yet).
- Android-side build/Run of the Rust `.so` is not verified on a device yet; only host cargo tests and host JNI-symbol export are verified.
- No reconstructed Services behavior.
- No reconstructed Plugins behavior.
- No reconstructed Filters beyond filename classification.
- OpenGL ES 3 viewport is implemented with a demo cube and continuous rendering.
- Touch orbit and button-based zoom are implemented; pan and multi-touch are not yet implemented.
- No Snapdragon 665 device test yet.
- No verified APK runtime behavior yet.
- Do not claim original ZModeler2 compatibility.

## Why full static recompilation was rejected

A whole-program x86-to-ARM64 static recompilation is not reliable for this target because behavior depends on indirect calls, MFC object layouts, Win32 message processing, Windows exception handling, DLL ABI, dynamic module registration, and PE plugin loading. Binary lifting may help analyze individual functions, but it is not the implementation strategy.

## Required next actions

Continue directly, without asking for confirmation at every stage:

1. Use available tools to improve RE coverage. If no decompiler is available, build an analysis workflow in GitHub Actions using a legitimate x86-capable open-source tool; do not invent decompiler output.
2. Extract and compare imports/exports/sections for all 58 support modules.
3. Identify module initialization and registration functions from exports, strings, relocations, and imports.
4. Build a host/module contract table: initialization, service registration, commands, filters, renderer callbacks, and shared data objects.
5. Implement the first native viewport using OpenGL ES, while keeping the scene model compatible with future RE findings.
6. Add Android JNI APIs for scene loading, rendering, camera input, and document save/open.
7. Add tests for scene invariants and import/export behavior.
8. Investigate ZModeler project files using user-provided fixtures if available; do not infer a proprietary format from filenames alone.
9. Reimplement one verified service or filter at a time in native ARM64. Each one needs a test and a note tying it to RE evidence.
10. Keep GitHub Actions as the only build path requested by the user.

## Working rule

Prioritize concrete progress. Keep documentation concise, but update this file whenever a material implementation or RE fact changes. Never silently replace original behavior with generic editor behavior. Mark unknowns explicitly and do not claim a feature works until it has a passing test or device verification.

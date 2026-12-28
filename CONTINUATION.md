# ZModeler2 Android Native Port — Continuation State

Last updated: 2026-12-27

## User decision

The project uses **Hybrid Native Reimplementation**. Do not use or reintroduce:

- Wine
- Box86 / Box64
- Winlator
- Windows emulation
- compatibility layers for executing the original EXE

Target: native ARM64 Android 10+, tested first on Snapdragon 665. Kotlin is used for Android UI; C++ through Android NDK is used for the native engine; rendering starts with OpenGL ES. All builds must run through GitHub Actions because the user works from an Android phone.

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
- `native/CMakeLists.txt` — NDK/CMake configuration.
- `native/zmodeler_native.cpp` — JNI native renderer, camera controls, and OBJ bridge.
- `native/zmodeler_core.hpp` — scene/mesh types and demo scene factory.
- `native/zmodeler_core.cpp` — validated OBJ import/export implementation with groups, triangulation, and negative indices.
- `native/zmodeler_core_test.cpp` — native OBJ round-trip test.
- `runtime/zmodeler2/` — copied original ZModeler2 files, excluding temporary `Autosave`, `Install`, and `Updates` folders.
- `.github/workflows/build.yml` — GitHub Actions Android build using JDK 17, Android SDK 35, build tools 35.0.0, and NDK 27.2.12479018.

## Implemented so far

- Native ARM64 project scaffold.
- Kotlin launcher and Android Storage Access Framework file picker.
- CMake native library build wiring.
- Basic `Scene`, `Mesh`, `Vec3`, `UV`, `Face` data structures.
- OBJ import/export, including multiple meshes and triangle faces.
- Native round-trip test source.
- GitHub Actions workflow for APK build.

OBJ is only an early test fixture. It is not the final compatibility target.

## Not completed / do not claim as complete

- No complete ZModeler2 project-format reader/writer.
- No verified ZModeler2 scene graph reconstruction.
- No verified host-to-plugin ABI.
- No decompiled function map for x86 modules.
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

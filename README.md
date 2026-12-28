# ZModeler2 Android Native Port (stage 1)

Native ARM64 Android reimplementation scaffold. The supplied original files under `runtime/zmodeler2` are retained as behavioral/reference artifacts only; PE modules are not executed by this project.

## Compatibility decision
The target is PE32 x86 with MFC80, MSVCR80, Win32/GDI/GDI+, and Direct3D-era dependencies. The project therefore uses a hybrid native reimplementation: Kotlin Android UI, C++20/NDK engine, and OpenGL ES 3 viewport. Exact ZModeler2 compatibility is not claimed until behavior is established from reverse-engineering evidence and user-provided fixtures.

## Current stage
- OpenGL ES 3 native viewport with a demo cube.
- Touch orbit and zoom controls.
- OBJ import/export through Android's document picker and app cache.
- Native OBJ parser handles groups, polygon triangulation, negative indices, and validation.

## Build
Use the included GitHub Actions workflow; no local Android build is required.

## Legal/runtime note
The original EXE and support files are preserved as supplied. Distribute only files you are authorized to redistribute. This project does not bundle or execute Wine, Box86, Winlator, Windows emulation, or compatibility layers.

# Native ARM64 Port Feasibility

## Verified facts

- `ZModeler2.exe` is PE32 Intel 80386, GUI subsystem, image base `0x400000`.
- Sections: `.text` ~0xBF48B bytes, `.rdata` ~0x59628, `.data` ~0x477FC, `.rsrc` ~0x6540.
- The PE has an export directory with 3,018 exports, but this is not a source-level API: most are compiler/linker/internal symbols and does not make recompilation possible.
- Imports: 669 functions from 13 Windows DLLs, including MFC80, MSVCR80, MSVCP80, USER32, GDI32, GDI+, COMCTL32, SHELL32, OLE32/OLEAUT32 and DirectX-related functionality through the executable/runtime ecosystem.
- No CLR header: this is native unmanaged x86, not .NET.
- The 58 supplied `.zme`, `.zmf`, `.zmp`, `.zms`, `.zmc`, and `.zmx` modules all begin with `MZ`; they are Windows PE modules, not declarative plugin files. Their total size is several MB and they require the original ABI/runtime.

## Feasibility decision

### Static recompilation: not realistically available

A binary translator could theoretically lift individual x86 instructions, but a reliable whole-program static recompilation would need to recover indirect calls, exception handling, MFC object layouts, Windows message behavior, DLL contracts, plugin loading, data-driven dispatch, and self/loader assumptions. The executable has no source-level boundaries sufficient to preserve behavior automatically. Static recompilation is therefore rejected as the primary implementation path.

### Full reverse-engineering and reimplementation: technically possible, but a large rewrite

The original behavior can be reconstructed incrementally, but the supplied modules show that the application is a host plus a large native plugin ecosystem. Every PE module must be analyzed and its public behavior reimplemented or replaced. Exact compatibility cannot be promised from static inspection alone.

### Recommended path: hybrid native reimplementation

Build a clean ARM64 C++ engine with a Kotlin Android shell, while using the original files only as behavioral/reference material. Recreate the core data model, viewport, selection/editing, undo, materials/textures, and format adapters incrementally. Implement a compatibility layer only at the application abstraction level—not Windows API emulation and not execution of the EXE.

## Proposed architecture

- Kotlin: Activity, menus, document picker, settings, touch/gesture mapping, lifecycle.
- C++/NDK: scene graph, mesh buffers, transforms, materials, command/undo system, parsers, renderer.
- Rendering: OpenGL ES 3.2 first for Snapdragon 665 coverage; Vulkan optional later.
- JNI: narrow interface for document open/save, viewport commands, and frame rendering.
- Plugin replacement: versioned native C ABI (`zm_plugin_init`, capability query, import/export/tool registration). Original `.zmp/.zmf/.zms` PE files are not loadable natively; each supported plugin must be reimplemented or have a new parser/tool module.
- Storage: Android SAF URIs copied to app-controlled cache/document streams; no broad storage permission.

## Staged implementation

1. Native shell + empty scene + OpenGL ES viewport + touch orbit/pan/zoom.
2. Internal mesh format and OBJ import/export, with tests.
3. Scene graph, materials, texture loading, selection, transform tools, undo/redo.
4. ZModeler project format identification and compatible reader/writer through controlled samples.
5. Additional format adapters one at a time, validated against known files.
6. Native plugin SDK and reimplemented tools/services; do not load Windows PE modules.
7. Android device testing on Snapdragon 665, performance and memory profiling.

## Explicit limitations

Static inspection cannot prove every screen, menu, algorithm, file format, or error path. The original PE modules are opaque native code and are not source. Exact ZModeler2 compatibility requires test fixtures and observed reference behavior. This project must not claim full compatibility until each feature is verified.

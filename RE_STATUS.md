# ZModeler2 reverse-engineering status

## Scope
Target: `ZModeler2.exe` plus the 58 supplied PE modules under `runtime/zmodeler2`. This document records verified observations and prevents repeating the same binary inventory.

## Verified inventory

- Main EXE: PE32 Intel 80386, GUI subsystem, 1,208,320 bytes.
- Main image SHA-256: `533be700573bbc42a0761af060fb07589551a649bdbed78eb0138c5d1f23c4bc`.
- Main sections: `.text`, `.rdata`, `.data`, `.rsrc`.
- Main imports: 669 functions from 13 DLLs, including MFC80, MSVCR80, MSVCP80, USER32, GDI32, GDI+, COMCTL32, SHELL32, OLE32 and OLEAUT32.
- Main executable has 3,018 PE exports. Export count is not equivalent to a public source API.
- No CLR directory was observed; the main image is unmanaged native x86.
- Main hardening observations: PE32 x86, image base `0x400000`, dynamic base disabled, NX compatible disabled, CFG disabled, no Authenticode table.
- PE resources: 45 resources, 1 icon group, 16 GIF resources, language IDs 1024 and 1033.
- 58 support modules begin with `MZ` and are therefore PE modules, not declarative data files.

## Module classes from paths

- `Engines/D3D9.zme`: renderer/engine module candidate.
- `Filters/*.zmf`: format adapters. Names identify supported families, but implementation semantics are not established by filenames alone.
- `Plugins/*.zmp`: editor tool modules.
- `Services/*.zms`: host services such as viewport, render manager, materials, textures, nodes, properties, undo, menu, hotkeys, XML.
- `Shared/*.zmc` and `CodeLib.zmx`: shared native modules.

## Current RE limits

- The available provider cannot currently decompile x86 PE on this ARM64 host; Ghidra/Hopper/IDA setup is not present.
- Static headers and strings do not establish complete algorithms or UI behavior.
- The PE modules must not be treated as instructions or executed during analysis.

## Required next RE probes

1. Configure an x86-capable decompiler/provider in a separate approved environment, preferably Ghidra headless or IDA.
2. Extract exports/imports/sections for all 58 modules and compute hashes.
3. Cluster functions by import/API usage and cross-module export names.
4. Recover module initialization and registration tables.
5. Identify host-to-module ABI: initialization, service registration, commands, filters, and renderer callbacks.
6. Build format fixtures from user-provided ZModeler2 files and compare behavior against the original application.
7. Confirm every inferred behavior with disassembly, fixtures, or controlled reference observations; mark unknowns explicitly.

## Native implementation rule

The ARM64 engine must use RE-derived contracts where verified. It must not silently replace original behavior with a generic 3D editor. Each implemented subsystem should cite this document and include a compatibility test or an explicit unresolved obligation.

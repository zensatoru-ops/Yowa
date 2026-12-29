# Point.md — KONTEKS PROYEK (baca ini dulu sebelum lanjut)

Terakhir diperbarui: 2026-12-30 · repo `github.com/zensatoru-ops/Yowa` (`main`) · lokal `/root/zmodeler-android`
Dokumen pasangannya: **`Contine.md`** (progres & rencana lanjutan), `PROGRES.md`, `CONTINUATION.md`, `HANDOFF.md`.

---

## 1. Tujuan

Membuat **editor 3D native Android ARM64** hasil reimplementasi ZModeler 2 (aplikasi Windows
PE32 x86, MFC80). **Bukan emulasi**: dilarang keras Wine / Box86 / Box64 / Winlator / layer
kompatibilitas Windows. Strategi: *hybrid native reimplementation* — UI Kotlin, engine native
Rust, render OpenGL ES 3.

Target perangkat uji: vivo 1935, Android 10 (SDK 29), ABI `arm64-v8a`.
Pengguna bekerja dari HP → **semua build APK lewat GitHub Actions**, bukan lokal.

## 2. Arsitektur sekarang

```
app/src/main/java/com/example/zmodeler/
  MainActivity.kt   UI: TextView status, GLSurfaceView (ZmSurfaceView), tombol:
                    row1 Open OBJ | Save OBJ | Reset
                    row2 Grid | Wireframe | Zoom + | Zoom -
                    row3 Logs | Share logs
                    touch: 1 jari = orbit, 2 jari = pan + pinch zoom
  Diagnostics.kt    log buffer 400 baris + file filesDir/zmodeler.log,
                    crash handler -> filesDir/last-crash.txt,
                    export log -> /sdcard/Download/zmodeler-log.txt (MediaStore, API 29+)

native/rust/  (crate zmodeler_native, cdylib+rlib, jni = 0.21, Rust 1.101)
  src/core.rs       Vec3/Uv/Face/Mesh/Scene, demo_scene() kubus 12 segitiga,
                    import/export OBJ (grup o/g, fan triangulasi, index negatif, validasi)
  src/render.rs     Camera (yaw/pitch/distance/pan + clamp), projection() perspektif 45°
                    (near 0.1 far 100), view() look-at orbit, mvp(), transform_point(),
                    build_vertices() grid XZ + mesh (triangle/wireframe)
  src/gl.rs         renderer GLES3 (FFI mentah GLESv3 + __android_log_print),
                    shader ES 3.00 (uniform mvp, u_color), ring buffer log 200 baris,
                    drain_log(), state ENGINE: Mutex<Option<Engine>>
  src/gl_stub.rs    stub host (API sama) supaya `cargo test` jalan di desktop
  src/jni_bridge.rs 16 simbol JNI (MainActivity + inner class ZmSurfaceView `_00024...`)
  src/lib.rs        wiring modul

.github/workflows/build.yml  cargo test -> cargo-ndk arm64-v8a -> cek 16 simbol -> gradle APK -> upload
```

Konstanta penting: `GRID_VERTICES = 84` (21 garis × 2 arah × 2 vertex), `FIELD_OF_VIEW = PI/4`,
`NEAR = 0.1`, `FAR = 100.0`; camera default yaw 0.7, pitch 0.45, distance 5.0;
pitch clamp ±1.45, distance 1.5–30.0.

## 3. Aturan kerja (wajib)

1. **Selalu tinggalkan `Point.md` (konteks) dan `Contine.md` (progres + lanjutan)** setiap selesai kerja.
2. Jangan klaim fitur bekerja tanpa test lulus / verifikasi device. Sebut level verifikasi
   (ditulis / ter-compile / test lulus / jalan di HP).
3. Jangan mengarang output decompiler / perilaku ZModeler yang belum diketahui.
4. `runtime/zmodeler2/` hanya referensi — jangan dieksekusi. Jangan distribusikan binary proprietary.
5. Build Android hanya lewat GitHub Actions (`gh run list`, `gh run download <id> -n
   zmodeler2-native-port-debug -D <dir>`).
6. Kode Rust: `cargo fmt` sebelum commit; `cargo test --locked` + `cargo check --target
   aarch64-linux-android` sebagai gerbang lokal.

## 4. Lingkungan (HP/proot aarch64 Linux)

| Alat | Lokasi |
|---|---|
| Rust 1.101 (rustup minimal) | `~/.cargo/bin`, target `aarch64-linux-android` terpasang |
| JDK 25 Temurin | `/opt/jdk25` (`/bin/java` tetap 21) |
| Ghidra 12.2 + decompiler arm64 hasil build sendiri | `/opt/ghidra/ghidra_12.2_PUBLIC` (os/linux_arm_64/decompile) |
| REA MCP + env | `/root/.free-pi/agent/mcp.json` (GHIDRA_INSTALL_DIR, JAVA_HOME, REA_ANALYSIS_PROVIDER=ghidra, timeout 1800 s) |
| `/bin/ps` | diganti wrapper Python (sandbox tidak bisa baca /proc/uptime); aslinya `/bin/ps.orig.bak` |
| APK hasil CI | `gh run download`, artefak `zmodeler2-native-port-debug` |
| Zip source untuk AI lain | `/sdcard/Download/zmodeler-android-src-2026-12-30.zip` |

Catatan Ghidra: import pertama ±17 menit (ARM) → pakai tool timeout besar; analisis awal
ZModeler2.exe = 9.218 procedur, 4.342 string.

## 5. Fakta RE kunci (dari analisis PE/REA/Ghidra)

- Main EXE: `ZModeler2.exe`, SHA-256 `533be700573bbc42a0761af060fb07589551a649bdbed78eb0138c5d1f23c4bc`,
  PE32 x86, 1.208.320 B, base `0x400000`, 4 section (.text/.rdata/.data/.rsrc), tanpa overlay/cert/TLS,
  NX/ASLR/CFG mati, SafeSEH 1304 entri, entropy 6.39 (tidak di-pack).
- Impor 669 fungsi/13 DLL: MFC80 (410 ordinal), MSVCR80 (80), MSVCP80 (3), gdiplus (44), USER32 (61),
  KERNEL32 (40), GDI32 (9), OLEAUT32 (6), SHELL32 (5), ADVAPI32 (4), COMCTL32 (2), ole32 (2),
  VERSION (3). Tidak ada API jaringan; auto-update `CreateProcessA ./ZMAutoUpdate.exe`.
- Ekspor **3.018 simbol C++ ter-mangle**: `services::C*Service` (51 interface/impl),
  `scene::{IPolyMesh, IMeshNode, INode, IDummyNode, IBoneNode, ISkeletonNode, ILightNode, ISplineNode}`,
  `core::io::CZ3DImportExportFilter`, `core::io::CZIPStream`, `core::IModeler`, `rend::CRenderExtension`,
  vertex format `ZHeavyVertex`, `ZBlendUVVertex`, `ZVertexNUV`, `ZVertexColorNUV`.
- Resource 45: 16 GIF (ID 108–122), 10 dialog, 5 string table, 4 group cursor, 1 menu, 1 icon 32×32,
  1 bitmap, 1 VERSION, 1 MANIFEST. Versi: company `Zanoza SDT`, copyright 2002–2011.
- String penanda format: `.z3d`, chunk `VERT_DESC`/`VERTS_DATA`/`FACE_DESC`/`FACE_DATA`,
  `Invalid file signature`, `Missing class "%s" for reading compressed .z3d file` (CZIPStream),
  autosave `ZModeler/Autosave/%FILE%_autosave.z3d`, registry `Zanoza.Modeler2.3DEditor`,
  `zmRepository.xml`, source path asli `c:\documents\dev\zmodeler2\zmodeler\...`.
- 60 file PE pendukung: 2 EXE, 22 filter `.zmf` (GTA_SanAndreas_DFF, GTAIV, NFS Carbon/Shift/HP2010,
  3ds, FlatOut, Juiced2, MotoGranPri2, RaceDriverP3D, RichardBurnsRally, ConvoyPMG, BattleField2,
  ClippingPointVRT, Emergency3, LockOn, PSM), 21 `.zms` service, 10 `.zmp` plugin (UVMapping, Skeleton,
  Splines, ModifyTools, SelectTools, Lights, FFD, EditingLevels, DisplayTools, CreateTools),
  1 `Engines/D3D9.zme`, 4 `Shared/*.zmc`/`.zmx`. Inventaris: `re_inventory.json`.

## 6. Batasan yang harus diingat

- Belum ada pembaca/penulis `.z3d`; belum ada scene graph, service, plugin, filter, material/texture.
- Yang ada baru: OBJ import/export, viewport GLES3 kubus demo + grid, kontrol kamera, logging in-app.
- Kompatibilitas ZModeler 2 **belum** diklaim sama sekali.

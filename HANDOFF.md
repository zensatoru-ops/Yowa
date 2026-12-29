# HANDOFF — ZModeler2 Android Native Port (Rust/ARM64)

Dibuat: 2026-12-30 · commit `52eff2c` · repo `github.com/zensatoru-ops/Yowa` (branch `main`)

Dokumen ini untuk siapa pun (termasuk AI lain) yang melanjutkan proyek ini.
Detail lengkap ada di `PROGRES.md` dan `CONTINUATION.md`.

---

## 1. Apa proyek ini

Reimplementasi **native Android ARM64** dari ZModeler 2 (editor 3D Windows, PE32 x86, MFC80).
Bukan emulasi: **tidak** pakai Wine/Box86/Box64/Winlator. UI Kotlin + engine native **Rust** +
render **OpenGL ES 3**.

Struktur:

```
app/                     Kotlin (MainActivity.kt, Diagnostics.kt) + Gradle
native/rust/             crate zmodeler_native (Rust)
  src/core.rs            Scene/Mesh/Vec3/Uv/Face, demo cube, OBJ import/export
  src/render.rs          Camera (orbit/pan/zoom), projection/view/mvp, vertex builder
  src/gl.rs              OpenGL ES 3 renderer (raw GLESv3 FFI + android log)
  src/gl_stub.rs         stub untuk build host (desktop)
  src/jni_bridge.rs     16 simbol JNI untuk MainActivity
.github/workflows/build.yml   CI: cargo test → cargo-ndk arm64 → gradle → APK
PROGRES.md               status + fakta RE (Indonesia)
CONTINUATION.md          aturan kerja & rencana
HANDOFF.md               file ini
```

APK tidak dibuild lokal (HP tidak punya Android SDK/NDK) — **semua build lewat GitHub Actions**.

## 2. Status terverifikasi

- Host (aarch64 Linux): `cargo test --locked` → 14 test lulus; `cargo check --target
  aarch64-linux-android` OK; 16 simbol JNI ter-ekspor.
- CI hijau terakhir: run **52629899598** → APK `zmodeler2-native-port-debug` (1.247.678 B)
  berisi `lib/arm64-v8a/libzmodeler_native.so` (410.544 B).
- Di HP (vivo 1935, Android 10 / SDK 29, arm64-v8a): APK **sudah bisa dibuka** setelah
  memperbaiki crash `setEGLConfigChooser` (harus dipanggil sebelum `setRenderer`).
- Log in-app: tombol **Logs** / **Share logs** + file **`/sdcard/Download/zmodeler-log.txt`**
  (ditulis saat start, saat crash, dan saat Logs dibuka).

## 3. Yang tampil sekarang di layar (user: "tampilan macam apa ini")

UI sekarang sangat minimal (dibuat sebelum ada RE mendalam):

- `TextView` status di atas.
- `GLSurfaceView` (OpenGL ES 3) memenuhi layar: background gelap
  (`clearColor 0.07, 0.08, 0.1`), **grid 21 garis × 2 arah (84 vertex)**, lalu
  **kubus demo 12 segitiga warna biru (0.25, 0.65, 0.95)** dari `core::demo_scene()`.
- Dua baris tombol: `Open OBJ`, `Save OBJ`, `Reset` | `Grid`, `Wireframe`, `Zoom +`, `Zoom -`
  | baris ketiga: `Logs`, `Share logs`.
- Kamera: orbit 1 jari, pan 2 jari (masih kasar: pakai lastX/lastY bersama),
  zoom via tombol, default yaw 0.7 / pitch 0.45 / distance 5.0.
- Proyeksi warisan C++ lama belum benar secara geometri: `projection()` memakai
  `m[10]=-1.001, m[14]=-0.2001` dan `view()` membangun basis dari yaw/pitch
  (bukan lookAt baku). Grid digambar di dua bidang (x = const, z = const) dan
  muncul miring karena itu. **Ini kandidat utama "tampilan aneh"**.

Yang belum ada (jangan diklaim): `.z3d` reader/writer, scene graph ZModeler,
service/plugin/filter, pemilihan/editing objek, tekstur/material.

## 4. Kalau mau memperbaiki tampilan (usulan)

1. Ganti `render::projection/view` dengan perspektif + lookAt standar (FOV ~45°, near/far masuk akal)
   dan buat grid benar di bidang XZ (y = 0).
2. Tambahkan backface culling (`glEnable(GL_CULL_FACE)`) + depth test (sudah ada) + warna beda
   untuk grid/mesh.
3. Ubah absurditas pan 2 jari (Kotlin: hitung delta dari pointer 0, bukan `event.x/y` gabungan).
4. Tambahkan tes Rust untuk matriks (mis. proyeksi titik known → NDC).

## 5. Fakta RE yang sudah dikumpulkan (untuk lanjut)

- `ZModeler2.exe` SHA-256 `533be700573bbc42a0761af060fb07589551a649bdbed78eb0138c5d1f23c4bc`,
  PE32 x86, 1.208.320 B, 4 section, 669 impor/13 DLL (MFC80, MSVCR80, gdiplus, user32…),
  **3.018 ekspor C++ ter-mangle** (nama interface: `services::C*`, `scene::*`,
  `core::io::CZ3DImportExportFilter`, `rend::CRenderExtension`, vertex `ZHeavyVertex`, …),
  45 resource (16 GIF, 10 dialog), 14.228 string.
- Ghidra 12.2 (dengan decompiler arm64 hasil kompilasi sendiri) terpasang di
  `/opt/ghidra/ghidra_12.2_PUBLIC` + JDK 25 `/opt/jdk25`; REA MCP di `/root/.free-pi/agent/mcp.json`.
  Analisis awal: **9.218 procedure, 4.342 string**.
- Modul pendukung: `Engines/D3D9.zme`, 17 filter `.zmf` (GTA_SanAndreas_DFF, GTAIV, NFS*, …),
  10 plugin `.zmp`, 17 service `.zms`, 4 shared `.zmc` (lihat `re_inventory.json`).
- Marker format `.z3d`: chunk `VERT_DESC`/`FACE_DESC`/`VERTS_DATA`/`FACE_DATA`, `CZIPStream`
  untuk z3d terkompresi, registry class `Zanoza.Modeler2.3DEditor`, autosave
  `ZModeler/Autosave/%FILE%_autosave.z3d`.

## 6. Cara build / tes

```bash
# host (tanpa Android SDK)
cd native/rust && cargo test --locked && cargo check --target aarch64-linux-android

# Android (di CI; butuh NDK 27.2.12479018)
export ANDROID_NDK_HOME="$ANDROID_SDK_ROOT/ndk/27.2.12479018"
cargo ndk -t arm64-v8a -o ../../app/src/main/jniLibs build --release --locked
gradle --no-daemon :app:assembleDebug
```

Rust 1.101 (rustup) ada di `~/.cargo/bin`. NDK/SDK tidak ada di HP → push ke GitHub
dan biarkan Actions yang membuild; artefak APK di tab Actions.

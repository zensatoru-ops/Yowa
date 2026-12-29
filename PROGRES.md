# PROGRES — ZModeler2 Android Native Port (Rust / ARM64)

> Mulai 2026-12-30: dokumen utama = **`Point.md`** (konteks) dan **`Contine.md`** (progres & lanjutan).

Terakhir diperbarui: 2026-12-29
Repo: `github.com/zensatoru-ops/Yowa` (branch `main`), lokal: `/root/zmodeler-android`

---

## 1. Ringkasan status

| Item | Status |
|---|---|
| Native engine | **Rust** (bukan C++ lagi), crate `zmodeler_native` |
| Target | Android ARM64 (`arm64-v8a`), minSdk 26 |
| UI | Kotlin `MainActivity` + `GLSurfaceView` (OpenGL ES 3) |
| Uji host (aarch64 Linux) | `cargo test` → **14 passed / 0 failed** |
| Cross-check Android | `cargo check --target aarch64-linux-android` → OK |
| Build CI | GitHub Actions run **52524021464 → success** |
| Artefak APK | `zmodeler2-native-port-debug` → `app-debug.apk` berisi `lib/arm64-v8a/libzmodeler_native.so` (406,992 B) |
| Uji di HP (Snapdragon 665) | **BELUM** — belum ada verifikasi on-device |
| Format `.z3d` | **BELUM** diimplementasikan |
| Kompatibilitas ZModeler2 | **BELUM** diklaim |

Commit terakhir: `791eea4` (docs CI), sebelumnya `104d814` (fix gl.rs), `c7f9f29` (fix CI),
`b896d4c` (port Rust).

---

## 2. Struktur repo

```
/root/zmodeler-android
├── app/
│   ├── build.gradle.kts              # tanpa CMake; jniLibs arm64-v8a; ver 0.3.0 (code 2)
│   └── src/main/java/com/example/zmodeler/MainActivity.kt   # UI + GLSurfaceView
├── native/rust/                      # <== ENGINE NATIVE (Rust)
│   ├── Cargo.toml                    # cdylib + rlib, jni 0.21
│   ├── Cargo.lock                    # dipakai CI dengan --locked
│   ├── README.md
│   └── src/
│       ├── lib.rs                    # wiring modul + ENGINE_BANNER
│       ├── core.rs        (395 l)    # Scene/Mesh/Vec3/Uv/Face, demo cube, OBJ IO + 7 test
│       ├── render.rs      (228 l)    # Camera, projection/view/mvp, builder vertex + 6 test
│       ├── gl.rs          (340 l)    # GLES3 renderer, FFI GLESv3 + __android_log_print
│       ├── gl_stub.rs     (122 l)    # stub non-Android (biar host build/test jalan)
│       └── jni_bridge.rs  (169 l)    # 15 simbol JNI
├── .github/workflows/build.yml       # CI: cargo test → cargo-ndk → gradle → upload APK
├── .gitignore                        # target/, jniLibs/, app/build/
├── CONTINUATION.md / PORT_FEASIBILITY.md / RE_STATUS.md
├── re_inventory.json                 # inventaris 60 PE (sha256, section, dir)
├── PROGRES.md                        # file ini
└── runtime/zmodeler2/                # salinan file asli (referensi, TIDAK dieksekusi)
```

Perintah penting:

```bash
# tes + build host
cd /root/zmodeler-android/native/rust
cargo test --locked
cargo check --target aarch64-linux-android
cargo build --release && nm -D --defined-only target/release/libzmodeler_native.so | grep -c Java_com_example

# build Android (dipakai CI)
export ANDROID_NDK_HOME="$ANDROID_SDK_ROOT/ndk/27.2.12479018"
cargo ndk -t arm64-v8a -o ../../app/src/main/jniLibs build --release --locked

# lihat/unduh hasil CI
gh run list --limit 3
gh run download <RUN_ID> -n zmodeler2-native-port-debug -D /tmp/apkout
```

Catatan: toolchain lokal sekarang punya Rust 1.101 (`~/.cargo/bin`, rustup minimal). NDK tidak ada
di HP → build Android **hanya lewat GitHub Actions**.

---

## 3. Yang sudah jalan (terverifikasi)

- **core**: OBJ import/export — grup `o`/`g`, triangulasi fan, index negatif (`-3 -2 -1`),
  validasi (vertex/UV/face invalid, index 0, face < 3, mesh kosong), roundtrip demo cube,
  export multi-mesh dengan base offset. 7 test lulus.
- **render**: kamera identik C++ lama (default yaw 0.7, pitch 0.45, distance 5.0;
  pitch clamp ±1.45; distance 1.5–30; pan ×0.003), grid 84 vertex, wireframe 3 garis/face,
  mvp finite. 6 test lulus.
- **gl**: shader ES 3.00 (vertex `mvp`, fragment `u_color`), compile/link + log ke logcat
  (tag `ZModelerNative`), program + VBO dibuat ulang saat surface dibuat, `glViewport`
  saat ukuran berubah, draw: grid `GL_LINES` lalu mesh (`GL_TRIANGLES` / `GL_LINES`),
  state dijaga `Mutex<Option<Engine>>`, `load_obj`/`save_obj` dengan log error.
- **jni_bridge**: 15 simbol, termasuk perbaikan bug C++ lama:
  `Java_com_example_zmodeler_MainActivity_00024ZmSurfaceView_native{SurfaceCreated,SurfaceChanged,DrawFrame}`
  (Kotlin mendeklarasikan callback di inner class `ZmSurfaceView`; `$` → `_00024`),
  plus duplikat level Activity untuk kompatibilitas.
- **CI**: `cargo test --locked` → `cargo-ndk -t arm64-v8a` (working-directory `native/rust`)
  → cek jumlah simbol JNI (keluaran 16) → `gradle :app:assembleDebug` → upload artefak.
- **Diagnostik in-app (tanpa adb)** — `Diagnostics.kt` + `MainActivity`:
  - handler `Thread.setDefaultUncaughtExceptionHandler` → simpan stacktrace ke
    `filesDir/last-crash.txt`; saat app dibuka lagi crash otomatis tampil di log.
  - buffer log 400 baris + file `filesDir/zmodeler.log`; baris info device
    (`MANUFACTURER MODEL, Android x (SDK n), abis=...`) dan status `loadLibrary`.
  - tombol **Logs** (dialog monospace, bisa scroll/select, Copy, Share) dan **Share logs**
    (Intent `ACTION_SEND` teks) → log bisa dikirim ke WA/notes tanpa adb.
  - callback renderer (`onSurfaceCreated/Changed/DrawFrame`) dibungkus try/catch + log;
    operasi OBJ (`loadObj/saveObj`) juga dilog.
  - Rust: ring buffer log 200 baris (`gl.rs`), `log_error` mirror ke logcat + buffer,
    JNI `nativeDrainLog(): String` → total **16 simbol JNI**.
  - **Export otomatis**: `Diagnostics.exportLog` menulis log ke **`/sdcard/Download/zmodeler-log.txt`**
    (Android 10+ lewat MediaStore Downloads; perangkat lama ke folder download eksternal app).
    Ditulis saat `onCreate` (sebelum `loadLibrary`), saat crash, dan tiap kali Logs dibuka —
    jadi tetap ada walau app langsung FC.
  - CI run **52555547121 → success** (`app-debug.apk` 1.247.678 B, classes3.dex 33.840 B).
- **Bug crash startup diperbaiki** (dari log HP: `IllegalStateException: setRenderer has already been
  called for this instance`): `setEGLConfigChooser(...)` harus dipanggil **sebelum** `setRenderer`.
  Dipindah ke `ZmSurfaceView.init` (setEGLContextClientVersion → setEGLConfigChooser → setRenderer),
  dan di-log (`gl: EGL config chooser set ...`). CI run **52629899598 → success**.

## 4. Yang BELUM (jangan diklaim selesai)

- Install/jalankan `app-debug.apk` di Snapdragon 665; belum ada uji runtime GLES di device.
- Pembaca/penulis `.z3d` (format ZModeler2) — belum ada.
- Rekonstruksi scene graph ZModeler2, ABI host↔plugin, service, plugin, filter — belum ada.
- Pan/multi-touch sudah ada di Kotlin (`nativePan`) tapi belum diuji di device.
- Belum ada peta fungsi x86 per-modul (baru analisis awal Ghidra exe utama).

---

## 5. Fakta RE yang sudah ada (untuk lanjutan)

**Alat terpasang (di HP, host aarch64 Linux/proot):**

- JDK 25 Temurin: `/opt/jdk25` (default `/bin/java` masih 21; REA pakai `JAVA_HOME=/opt/jdk25`).
- Ghidra 12.2: `/opt/ghidra/ghidra_12.2_PUBLIC` + `GHIDRA_INSTALL_DIR`.
- Native decompiler arm64 hasil kompilasi sendiri: `Ghidra/Features/Decompiler/os/linux_arm_64/decompile`
  (rilis resmi tidak menyediakan Linux arm64).
- `/root/.free-pi/agent/mcp.json` berisi env REA: `GHIDRA_INSTALL_DIR`, `JAVA_HOME`,
  `REA_ANALYSIS_PROVIDER=ghidra`, `REA_GHIDRA_STARTUP_TIMEOUT_MS=1800000`, `GHIDRA_HEADLESS_MAXMEM=4G`.
- `/bin/ps` diganti wrapper Python (sandbox proot tidak bisa baca `/proc/uptime`);
  aslinya di `/bin/ps.orig.bak`. Hapus/rename untuk mengembalikan.
- Import Ghidra pertama ±17 menit di ARM; pakai timeout besar di tool call.

**ZModeler2.exe (SHA-256 `533be700573bbc42a0761af060fb07589551a649bdbed78eb0138c5d1f23c4bc`):**

- PE32 x86, 1,208,320 B, image base `0x400000`, 4 section (.text/.rdata/.data/.rsrc),
  tanpa overlay, tanpa sertifikat, tanpa TLS, tanpa NX/ASLR/CFG, SafeSEH 1304 entri.
- Impor 669 fungsi/13 DLL: MFC80 (410, ordinal), MSVCR80 (80), MSVCP80 (3), gdiplus (44),
  USER32 (61), KERNEL32 (40), GDI32 (9), OLEAUT32 (6), SHELL32 (5), ADVAPI32 (4),
  COMCTL32 (2), ole32 (2), VERSION (3). Tidak ada API jaringan.
- Ekspor 3.018 simbol C++ ter-mangle (nama kelas internal terbaca: `services::C*`, `scene::*`,
  `core::io::CZ3DImportExportFilter`, `rend::CRenderExtension`, `ZHeavyVertex`, dll.).
- Resource 45: 16 GIF (ID 108–122), 10 dialog, 5 string table, 4 group cursor, 1 menu,
  1 icon 32×32, 1 bitmap, 1 VERSION, 1 MANIFEST.
- 14.228 string; penanda format: `.z3d`, `ZModeler::Scene/Workspace/Compatibility`,
  `Invalid file signature`, `FACE_DATA`/`VERTS_DESC` chunk, autosave
  `ZModeler/Autosave/%FILE%_autosave.z3d`, `zmRepository.xml`, `CZIPStream` (z3d terkompresi).
- Hasil Ghidra 12.2 via REA: **9.218 procedure, 4.342 string, 6 segmen** (document
  `target-533be700573b.exe`).
- Modul pendukung (60 file PE): `Engines/D3D9.zme`, 17 filter `.zmf` (GTA_SanAndreas_DFF,
  GTAIV, NFS*, 3ds, FlatOut, Juiced2, MotoGP2, RaceDriverP3D, RichardBurnsRally, dll.),
  10 plugin `.zmp` (UVMapping, Skeleton, Splines, ModifyTools, …), 17 service `.zms`,
  4 shared `.zmc`/`.zmx`.

Inventaris lengkap: `re_inventory.json`. Laporan RE sebelumnya:
`/sdcard/Download/ZModeler_v2.8_Material_Texture_Analysis.md`,
`/sdcard/Download/ZModeler_v2.8_FULL_Material_Texture_Decompile_Report.md`.

---

## 6. Langkah berikutnya (urutan usulan)

1. **Uji APK di HP** — unduh artefak CI, install, buka app.
   Kalau FC: buka **File Manager → Download → `zmodeler-log.txt`** lalu kirim isinya
   (atau buka app lagi → tekan **Logs** → **Share logs**). Tidak perlu adb.
2. Kalau runtime OK: rapikan UI (tombol Grid/Wireframe/Zoom sudah ada), tambah pan 2 jari
   yang benar (sekarang masih pakai `lastX/lastY` untuk kedua mode).
3. **Pembaca `.z3d`** — mulai dari yang paling sederhana: walau tanpa decompile penuh,
   buat parser chunk-level `ZModeler::Scene` (3DS `VERTS_DESC`/`FACE_DESC` chunk) lalu uji
   dengan file `.z3d` asli; pakai REA (`procedure_pseudo_code` pada `CZ3DImportExportFilter`,
   `search_strings`, xrefs) untuk mengonfirmasi tata letak.
4. **Filter GTA San Andreas DFF** — modul `.zmf` adalah PE DLL; analisis dengan REA
   (import/ekspor, string, lalu pseudocode) untuk membuat pembaca DFF native Rust.
5. **Services** (MaterialsService, TexturesService, RenderManager) — definisikan kontrak
   minimal di Rust setelah bentuk datanya diketahui; tambahkan test per fitur.
6. Tambahkan test integrasi Rust (load/export `.z3d` fixture) di CI.
7. Perbarui `CONTINUATION.md`/`PROGRES.md` tiap ada perubahan material.

## 7. Aturan kerja yang masih berlaku

- Jangan pakai Wine/Box86/Box64/Winlator/emulasi Windows; ini reimplementasi hybrid native.
- Semua build Android lewat GitHub Actions (user bekerja dari HP).
- Jangan mengklaim fitur bekerja tanpa test lulus / verifikasi device.
- Jangan mengarang output decompiler; tandai yang belum diketahui secara eksplisit.
- File `runtime/zmodeler2/` hanya referensi, jangan dieksekusi.

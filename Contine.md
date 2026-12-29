# Contine.md — LANJUTAN & PROGRES

Terakhir diperbarui: 2026-12-30 · commit terakhir: lihat `git log -1`
Konteks proyek: baca **`Point.md`** dulu.

---

## 1. Status ringkas

| Area | Status | Bukti |
|---|---|---|
| Engine Rust ARM64 | OK | `cargo test --locked` → **17 lulus** |
| Type-check Android | OK | `cargo check --target aarch64-linux-android` |
| JNI | OK | 16 simbol `Java_com_example_zmodeler_*` |
| CI APK | OK | lihat tabel run di §3 |
| Jalan di HP | OK (buka, tidak FC) | vivo 1935, Android 10, log HP |
| Tampilan viewport | **diperbaiki 2026-12-30, belum diuji di HP** | `render.rs` baru + tes |
| `.z3d` / DFF / service / plugin | BELUM | — |

## 2. Perubahan sesi 2026-12-30 (yang baru dikerjakan)

Masalah dari user: "tampilan macam apa ini" — viewport terlihat miring/ngawur.

**Perbaikan di `native/rust/src/render.rs` (ditulis ulang):**
- `projection(aspect)` sekarang frustum perspektif standar: FOV 45°, near 0.1, far 100,
  `m[10]=(FAR+NEAR)/(NEAR-FAR)≈-1.002`, `m[14]=2*FAR*NEAR/(NEAR-FAR)≈-0.2002`, `m[11]=-1`.
  (Sebelumnya warisan C++: `m[10]=-1.001, m[11]=-1, m[14]=-0.2001` tanpa `m[15]` → proyeksi aneh.)
- `view(camera)` sekarang **look-at** baku: `eye = distance*(cos(pitch)sin(yaw), sin(pitch), cos(pitch)cos(yaw))`,
  target origin, up (0,1,0); `right = normalize(cross(forward, up))`, `true_up = cross(right, forward)`;
  pan ditambahkan sebagai translasi layar (`pan_x`, `pan_y`).
- `build_vertices`: grid sekarang **datar di bidang XZ (y=0)**, 21 garis per arah, 84 vertex.
  Sebelumnya digambar di dua bidang (x=konstan dan z=konstan) sehingga tampak seperti kisi miring.
- Tambahan: `Camera::eye()`, `transform_point()`, konstanta `FIELD_OF_VIEW`, `NEAR`, `FAR`.
- Tes baru/ubah: `projection_is_the_standard_frustum`, `view_puts_the_origin_in_front_of_the_camera`,
  `mvp_maps_the_origin_to_clip_space_center`, `cube_vertex_is_visible_from_the_default_camera`,
  `grid_is_flat_on_xz_and_has_eighty_four_vertices` → total **17 tes lulus**.

**Perbaikan di `native/rust/src/gl.rs`:**
- Warna beda: grid abu-abu terang (0.42, 0.44, 0.50), mesh biru (0.25, 0.65, 0.95).
  Sebelumnya satu warna untuk keduanya.

**Perbaikan di `app/.../MainActivity.kt` (input sentuh):**
- 1 jari = orbit; **2 jari = pan + pinch zoom** (sebelumnya pan pakai koordinat gabungan yang salah).
- `ACTION_POINTER_UP` memilih pointer yang masih tersisa supaya kamera tidak meloncat.
- Helper `spanOf(event)` untuk jarak dua jari; zoom = `(lastSpan - span) * 0.8`.
- Log `touch: pointer down, count=N` ke Diagnostics.

## 3. Riwayat CI (GitHub Actions, workflow `Build Android APK`)

| Run | Hasil | Catatan |
|---|---|---|
| 52522637442 | gagal | `cargo ndk` tidak menemukan Cargo.toml → `working-directory: native/rust` |
| 52523040356 | gagal | `gl.rs` error compile (log tag & return value) → diperbaiki |
| 52524021464 | sukses | APK pertama dengan engine Rust (14 tes host, 15 simbol) |
| 52553816878 | sukses | tambah Diagnostics (log in-app), 16 simbol |
| 52555547121 | sukses | log diekspor ke `/sdcard/Download/zmodeler-log.txt` |
| 52629899598 | sukses | perbaikan crash `setEGLConfigChooser` sebelum `setRenderer` |
| 52639968014 | sukses | perbaikan render (proyeksi standar, look-at, grid XZ) + pinch zoom; 17 tes host; APK 1.248.238 B |

Cara unduh artefak: `gh run download <run-id> -n zmodeler2-native-port-debug -D /tmp/apkout`.

## 4. Yang sudah terverifikasi jalan di HP (vivo 1935, Android 10 / SDK 29)

- APK terbuka (setelah fix `setEGLConfigChooser`), `loadLibrary ok: Native ARM64 engine ready — OpenGL ES 3 (Rust)`.
- Log in-app: tombol Logs/Share logs + `/sdcard/Download/zmodeler-log.txt` (dipakai untuk menemukan
  crash startup sebelumnya).
- Belum terverifikasi: tampilan viewport setelah perbaikan 2026-12-30 (menunggu uji HP berikutnya).

## 5. Langkah lanjutan (urutan prioritas)

1. **Uji APK baru di HP** — kubus biru harus tampak proporsional di atas grid datar XZ.
   Kalau masih aneh, kirim isi `Download/zmodeler-log.txt`.
2. Kalau tampilan sudah benar: tambahkan **backface culling** (cek dulu konsistensi winding 12 face
   demo cube), garis sumbu (X merah, Z biru) dan penanda grid utama.
3. **Pembaca `.z3d`** (target utama kompatibilitas):
   - mulai dari chunk `VERTS_DESC`/`VERTS_DATA`/`FACE_DESC`/`FACE_DATA` dan `CZIPStream` (z3d terkompresi);
   - pakai REA + Ghidra (`procedure_pseudo_code` untuk `CZ3DImportExportFilter`, `search_strings`,
     `xrefs`) untuk memastikan tata letak chunk; jangan menebak dari nama file;
   - tambahkan `core::z3d` di Rust + test dengan file `.z3d` asli.
4. **Filter DFF GTA San Andreas** (`Filters/GTA_SanAndreas_DFF.zmf`): analisis modul PE via REA
   → pembaca DFF di Rust → test dengan file `.dff`.
5. **Services/plugins** (MaterialsService, TexturesService, RenderManager, UVMapping, Skeleton):
   definisikan kontrak minimal setelah bentuk data diketahui; satu fitur = satu test.
6. Rapikan `MainActivity`: status bar menampilkan jumlah mesh/face, tombol "Stats", screenshot
   otomatis ke `Download/` (opsional).
7. Selalu perbarui `Point.md` + `Contine.md` (+ `PROGRES.md` bila perlu) tiap perubahan material.

## 6. Perintah cepat

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cd /root/zmodeler-android/native/rust
cargo fmt && cargo test --locked && cargo check --target aarch64-linux-android

cd /root/zmodeler-android
git add -A && git commit -m "..." && git push origin HEAD:main
gh run list --limit 1
gh run download <id> -n zmodeler2-native-port-debug -D /tmp/apkout

# zip source untuk AI lain (exclude .git/target/build/runtime)
zip -r -q /sdcard/Download/zmodeler-android-src-$(date +%F).zip \
  app/src app/build.gradle.kts native/rust/Cargo.toml native/rust/Cargo.lock \
  native/rust/README.md native/rust/src .github/workflows/build.yml \
  build.gradle.kts settings.gradle.kts gradle.properties .gitignore \
  README.md PROGRES.md CONTINUATION.md PORT_FEASIBILITY.md RE_STATUS.md \
  HANDOFF.md Point.md Contine.md re_inventory.json
```

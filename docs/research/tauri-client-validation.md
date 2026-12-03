# Validasi Klien Tauri

Tanggal catatan: **3 Desember 2026**. Ruang lingkup: milestone pertama, satu akun Muse pada shell native Windows/Linux. Dokumen ini membedakan pemeriksaan kode/build, pemuatan halaman, dan login nyata. Tidak ada hasil login atau persistensi sesi yang boleh disimpulkan dari build.

**Ringkasan:** build debug Linux dan pemuatan halaman login publik Muse lulus. Login/MFA, chat, serta persistensi sesi terautentikasi belum diuji; build/runtime Windows juga masih terblokir. Milestone pertama belum selesai.

Status: `NOT_RUN` belum diperiksa, `BLOCKED` membutuhkan lingkungan/interaksi yang belum tersedia, `PASS` sesuai observasi, `FAIL` tidak memenuhi klaim.

Versi: CLI/crate Tauri **2.13.0**, `tauri-build` **2.8.0**, dan WebKitGTK **2.52.6** pada lingkungan Linux validator. Versi Tauri mengikuti [npm](../../desktop/package.json#L10-L11) dan [lockfile](../../desktop/src-tauri/Cargo.lock#L3030-L3082); versi runtime dikonfirmasi lewat `tauri info`.

| ID | Klaim/input yang diperiksa | Pemilik | Status | Bukti/batas saat ini |
| --- | --- | --- | --- | --- |
| S1 | Shell satu akun, URL Muse, lokasi penyimpanan dan batas native sesuai sumber | Agen dokumentasi | PASS | [Main](../../desktop/src-tauri/src/main.rs#L31-L68) membuka Muse, direktori profil tetap, tanpa registrasi custom commands/plugin; tidak ada berkas capability aplikasi, dan [config](../../desktop/src-tauri/tauri.conf.json#L5-L16) tidak memberi izin command native kepada situs. Hanya pemeriksaan statis; bukan klaim semua IPC mati atau penolakan runtime sudah diuji. |
| B1 | Format Rust pada shell | Agen validasi | PASS | `cargo fmt --manifest-path desktop/src-tauri/Cargo.toml -- --check` exit 0; `tauri info` exit 0. Kompilasi tercakup B2. |
| B2 | Binary Linux debug, konfigurasi produksi, tanpa installer | Agen validasi | PASS | Perintah build di bawah exit 0; artefak `desktop/src-tauri/target/debug/muse-hub-desktop`. Bukan optimized release, installer, atau build Windows. |
| L1 | Jendela shell dan halaman login publik Muse pada Linux | Agen validasi, ditinjau koordinator | PASS | Dua peluncuran Xvfb, jendela 1200×800, hidup 25 detik masing-masing; inspector HTTP 200, judul Muse, URL `https://muse.ai/?aymh_complete=1`. Screenshot ditinjau koordinator: logo M, kolom email/mobile dan Continue terlihat. Tidak membuktikan login/chat. |
| W1 | Build/runtime dan pemuatan Muse pada Windows nyata | Pemilik repo | BLOCKED | Host Windows tidak tersedia; belum ada kompilasi/runtime Windows. |
| A1 | Login pertama/MFA, chat dapat dipakai, akun sama bertahan setelah restart pada Linux | Pemilik repo | BLOCKED | Membutuhkan login attended. Jangan mengirim password, OTP, cookie, atau token ke percakapan/log. |
| A2 | Login pertama/MFA, chat dan persistensi restart pada Windows | Pemilik repo | BLOCKED | Membutuhkan host Windows dan login attended. |
| P1 | Login yang membutuhkan popup | Agen validasi/pemilik | BLOCKED | [Handler](../../desktop/src-tauri/src/main.rs#L56-L65) menolak jendela baru; dukungan popup belum diimplementasikan. Belum terbukti login Muse membutuhkannya atau gagal karena ini. |
| N1 | View remote tidak dapat memanggil fasilitas native aplikasi | Agen validasi | NOT_RUN | Konfigurasi atau ketiadaan custom commands bukan bukti runtime lengkap. |

**Kriteria milestone selesai:** pemuatan Muse, login/chat, serta persistensi restart teramati pada kedua OS. Jika login embedded ditolak, catat langkah/error dan berhenti pada kegagalan itu. Dua akun, browser VM/takeover, dan task cloud saat PC mati adalah tahap berikut, belum tervalidasi oleh milestone ini.

## Perintah dan batas bukti Linux

Perintah aktual dari root repositori, dilaporkan validator dan ditinjau koordinator:

```sh
cargo fmt --manifest-path desktop/src-tauri/Cargo.toml -- --check
npm --prefix desktop exec -- tauri info
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 npm --prefix desktop run build -- --debug
xvfb-run -a -s '-screen 0 1280x900x24' dbus-run-session -- python3 /tmp/opencode/muse-tauri-validation/smoke.py
```

Build final exit 0 setelah percobaan awal dihentikan runner pada 120 detik (exit 143). Smoke test exit 0; proses aplikasi sengaja dihentikan dengan SIGTERM (exit -15) untuk cleanup, bukan crash atau bukti penutupan normal. Peringatan EGL/WebVTT pada lingkungan headless tercatat, tetapi halaman publik terlihat.

Profil uji terisolasi berada di `/tmp/opencode/muse-tauri-validation/data/com.musehub.desktop/profiles/default`; berkas cookie memakai inode yang sama pada kedua peluncuran. Bukti ini hanya penggunaan ulang penyimpanan anonim, bukan persistensi akun login; isi cookie tidak ditampilkan.

Ringkasan observasi dan perintah di dokumen ini adalah rekaman yang disimpan dalam repo. Artefak mentah hanya tersedia sementara pada mesin validator, di `/tmp/opencode/muse-tauri-validation/`: `validation-report.txt`, `build-result.json`, dan `screenshot-1.png`. Skrip `smoke.py` juga hanya ada di sana, bukan tooling pengujian yang sudah dipaketkan dalam repo; perintah smoke di atas tidak dapat langsung diulang dari checkout bersih. Path tersebut bukan tautan navigasi portabel dan tidak dijadikan satu-satunya rekaman hasil. Tidak ada cookie, kredensial, atau isi sesi yang disalin ke dokumentasi.

Setiap hasil tambahan mencatat versi/lingkungan, observasi, dan kondisi gagal tanpa rahasia. Ulangi hanya klaim yang terpengaruh perubahan. Rujukan: [rencana pengembangan](../architecture/tauri-migration-plan.md).

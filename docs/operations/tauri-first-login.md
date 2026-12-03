# Menjalankan Tauri dan Login Muse Pertama

Milestone ini membuka **satu akun Muse** dalam jendela native. Shell memuat `https://muse.ai` langsung; tidak perlu menjalankan backend Axum, frontend React, atau Chrome baseline. Login dan persistensi sesi nyata masih perlu dibuktikan pada Windows dan Linux. Hasil pemeriksaan dicatat di [rekaman validasi](../research/tauri-client-validation.md).

## Prasyarat

- Rust stable, Node.js, dan npm.
- Ubuntu 24.04: `build-essential`, `libssl-dev`, `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `librsvg2-dev`, serta `patchelf`; sesi desktop/GUI diperlukan untuk membuka jendela.
- Windows: toolchain Rust MSVC dan C++ Build Tools; Microsoft Edge WebView2 Runtime **101 atau lebih baru**. Shell menolak runtime yang hilang, tidak dapat diverifikasi, atau terlalu lama ([pemeriksaan kode](../../desktop/src-tauri/src/main.rs#L6-L40)).

Lihat juga [prasyarat resmi Tauri](https://v2.tauri.app/start/prerequisites/) untuk pemasangan toolchain pada OS target.

## Jalankan dari root repositori

```sh
npm --prefix desktop ci
npm --prefix desktop run dev
```

`dev` menjalankan CLI Tauri dari paket `desktop`. Perintah tambahan:

```sh
npm --prefix desktop run check
npm --prefix desktop run build
```

`check` memeriksa Rust. `build` memakai `tauri build --no-bundle`; **belum menghasilkan installer** ([scripts](../../desktop/package.json#L5-L11), [konfigurasi](../../desktop/src-tauri/tauri.conf.json#L14-L16)). Tanpa override direktori target Cargo, binary release berada di `desktop/src-tauri/target/release/muse-hub-desktop` pada Linux, atau `desktop/src-tauri/target/release/muse-hub-desktop.exe` saat dibangun di Windows. Build dilakukan pada OS masing-masing; hasil Linux tidak membuktikan Windows dapat dijalankan.

Jika sudah membangun dengan `npm --prefix desktop run build -- --debug`, jalankan **binary debug Linux dengan konfigurasi produksi** langsung dari terminal sesi desktop/GUI tanpa kompilasi ulang. Ini jenis binary yang telah diuji, bukan optimized release:

```sh
./desktop/src-tauri/target/debug/muse-hub-desktop
```

Checkout baru tetap perlu memasang dependensi dan membangun/menjalankan aplikasi; artefak build tidak disertakan dalam repo. Uji Linux sejauh ini hanya membuktikan halaman login publik tampil, bukan login atau persistensi akun ([perintah dan hasil aktual](../research/tauri-client-validation.md#perintah-dan-batas-bukti-linux)).

## Uji login dan restart

1. Jalankan aplikasi dan pastikan halaman Muse termuat. Catat OS, versi runtime, dan hasil; tampilnya jendela saja belum membuktikan halaman selesai dimuat.
2. Login sendiri melalui UI Muse, termasuk MFA bila diminta. Jangan kirim password, OTP, token, cookie, atau rekaman sesi ke percakapan/log.
3. Pastikan identitas akun benar dan chat bisa dipakai. Login akun sosial dalam browser VM adalah pengujian terpisah, bukan bagian bukti login klien ini.
4. Tutup aplikasi hingga proses berhenti. Jalankan lagi dengan perintah yang sama dan pastikan akun yang sama tetap login serta chat dapat dibuka.
5. Catat `PASS` hanya untuk observasi yang benar-benar terjadi. Bila kembali ke login, catat `FAIL` untuk persistensi beserta langkah/error yang tidak mengandung rahasia. Ulangi pada Windows dan Linux; bila host atau interaksi pengguna belum tersedia, catat `BLOCKED`.

Shell saat ini **menolak permintaan jendela/popup baru** ([handler](../../desktop/src-tauri/src/main.rs#L56-L65)). Jika login memerlukan popup, catat batas ini dan hentikan alur yang gagal. [Kebijakan Google OAuth](https://developers.google.com/identity/protocols/oauth2/policies#use-secure-browsers) juga membatasi embedded user-agent; jika otorisasi ditolak, jangan memakai perubahan user-agent atau scraping untuk menganggap login sudah teratasi. Login pada browser eksternal tidak otomatis memindahkan sesi ke shell.

## Penyimpanan profil default

Shell memakai `app_local_data_dir()` dengan identifier `com.musehub.desktop` ([config](../../desktop/src-tauri/tauri.conf.json#L3-L5), [lokasi profil](../../desktop/src-tauri/src/main.rs#L31-L65)):

| OS | Lokasi standar |
| --- | --- |
| Linux | `$XDG_DATA_HOME/com.musehub.desktop/profiles/default`; bila `XDG_DATA_HOME` tidak diatur, `~/.local/share/com.musehub.desktop/profiles/default`. |
| Windows | `%LOCALAPPDATA%\com.musehub.desktop\webview`, dengan UUID profil default tetap di kode. |

Ini data webview lokal, bukan database SQLite baseline, profil Chrome existing, atau sesi sosial di VM Muse. Menutup jendela tidak dimaksudkan menghapus profil; persistensi restart tetap perlu diuji. Lokasi standar mengikuti direktori data OS dan dapat berbeda bila lingkungan OS dikustomisasi.

## Batas bukti dan akses native

Kode tidak mendaftarkan custom commands atau plugin, dan tidak ada berkas capability aplikasi. Konfigurasi tidak memberikan izin command native kepada situs dan tidak mengaktifkan global Tauri API ([main](../../desktop/src-tauri/src/main.rs#L53-L68), [security](../../desktop/src-tauri/tauri.conf.json#L7-L12)). `capabilities: []` sendiri bukan bukti semua IPC dimatikan karena berkas capability dapat dimuat otomatis; `withGlobalTauri: false` juga bukan sakelar untuk seluruh IPC. Pembacaan sumber ini **belum membuktikan penolakan IPC runtime**. Tidak ada selector dua akun, telemetri job, atau dispatch otomatis dalam milestone ini.

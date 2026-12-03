# Mengelola Akun dan Login Muse di Tauri

Klien membuka dashboard lokal dengan jendela `https://muse.ai` terpisah untuk setiap akun. Tidak perlu menjalankan Axum, React/Vite, atau Chrome baseline. Hasil pengujian lokal, packaging, dan autentikasi nyata dibedakan di [rekaman validasi](../research/tauri-client-validation.md); implementasi baru belum berarti login Muse sudah lulus.

## Prasyarat

- Rust stable, Node.js, dan npm.
- Ubuntu 24.04: `build-essential`, `libssl-dev`, `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `librsvg2-dev`, serta `patchelf`; sesi desktop/GUI diperlukan untuk membuka jendela.
- Windows: toolchain Rust MSVC dan C++ Build Tools; Microsoft Edge WebView2 Runtime **101 atau lebih baru**. Klien menolak runtime yang hilang, tidak dapat diverifikasi, atau terlalu lama ([pemeriksaan kode](../../desktop/src-tauri/src/windows.rs)).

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

`check` memeriksa Rust. `build` memakai `tauri build --no-bundle`, jadi tidak membuat installer ([scripts](../../desktop/package.json)). Tanpa override direktori target Cargo, binary release berada di `desktop/src-tauri/target/release/muse-hub-desktop` pada Linux atau `desktop/src-tauri/target/release/muse-hub-desktop.exe` pada Windows. Build dilakukan pada OS masing-masing; hasil Linux tidak membuktikan Windows.

Untuk binary debug dengan konfigurasi produksi (bukan optimized release), jalankan `npm --prefix desktop run build -- --debug`, kemudian pada terminal Linux GUI:

```sh
./desktop/src-tauri/target/debug/muse-hub-desktop
```

Artefak build tidak disertakan dalam checkout. Jangan gunakan binary berfitur `test-fixture` sebagai klien produksi; bangun ulang tanpa fitur tersebut untuk penggunaan Muse.

## Operasi dashboard

1. Startup membuka dashboard saja, bukan otomatis membuka/login semua akun. Profil awal bernama **Akun utama** tetap tersedia.
2. Isi **Nama akun** lalu **Tambah akun**. Nama adalah label lokal 1–60 karakter, bukan email/password Muse. Penambahan akun membuat metadata, bukan akun baru di layanan Muse.
3. Buka akun untuk membuat jendela Muse, atau fokuskan kembali jendela yang sudah terbuka. Indikator **terbuka** hanya berarti jendela ada, bukan sedang login atau menjalankan task cloud.
4. Ubah nama untuk mengganti label. Tutup akun menutup jendela utama dan popup terkait; **Tutup semua** menutup semua kelompok akun tanpa menghapus profil. Hub tidak mengirim perintah pembatalan task ke Muse; kelanjutan pekerjaan cloud mengikuti layanan Muse dan belum diuji pada klien ini.
5. **Arsipkan** menutup kelompok jendela dan menyembunyikan akun dari daftar utama. Profil/cookie tetap disimpan; arsip bukan logout atau penghapusan sesi. Aktifkan **Tampilkan akun diarsipkan**, lalu pulihkan untuk memakai akun lagi. Akun diarsipkan tidak bisa dibuka sebelum dipulihkan.

Popup dibuat sebagai jendela native terkait dalam profil akun yang sama dan mempertahankan opener. Menutup induk menutup kelompok popup; **jangan tutup jendela akun saat alur login popup masih diperlukan**. Kode ini bukan bukti seluruh alur OAuth Muse/Google sudah kompatibel.

Menekan **X pada dashboard** meminta aplikasi menutup seluruh kelompok akun/popup terlebih dahulu, kemudian dashboard. Tunggu penutupan normal selesai; tidak wajib menekan **Tutup semua** sebelumnya. Jika kelompok jendela gagal ditutup, dashboard tetap tersedia untuk menampilkan error dan mencoba kembali. [Alur shutdown](../../desktop/src-tauri/src/main.rs) dengan akun/popup terbuka lulus fixture Linux; ini bukan bukti semua race shutdown telah diuji.

## Uji login dan restart

1. Buka satu akun dari dashboard dan pastikan halaman Muse termuat. Catat OS, versi runtime, dan hasil; jendela terlihat belum membuktikan halaman selesai dimuat.
2. Login sendiri melalui UI Muse, termasuk MFA bila diminta. Jangan kirim password, OTP, token, cookie, atau rekaman sesi ke percakapan/log.
3. Pastikan identitas akun benar dan chat bisa dipakai. Login akun sosial dalam browser VM adalah pengujian terpisah, bukan bagian bukti login klien ini.
4. Tutup dashboard dan tunggu proses berhenti normal, lalu jalankan lagi. Buka akun yang sama; pastikan tetap login dan chat dapat dibuka. **Tutup semua** boleh dipakai sebelumnya, tetapi bukan syarat menutup aplikasi.
5. Bila tersedia, ulangi dengan akun Muse kedua; switch/logout A tidak boleh mengubah sesi B. Jangan menganggap dua label lokal adalah bukti dua login nyata.
6. Catat `PASS` hanya untuk observasi yang terjadi. Jika kembali ke login, catat kegagalan persistensi dan langkah/error tanpa rahasia. Ulangi pada Windows/Linux; host atau interaksi yang belum tersedia tetap `BLOCKED`.

[Kebijakan Google OAuth](https://developers.google.com/identity/protocols/oauth2/policies#use-secure-browsers) membatasi embedded user-agent. Bila otorisasi/popup ditolak, catat reproduksi dan bedakan batas penyedia dari masalah klien; jangan menyimpulkan berhasil lewat penggantian user-agent atau scraping. Login browser eksternal tidak otomatis memindahkan sesi ke klien.

## Metadata dan lokasi profil

Klien memakai `app_local_data_dir()` dengan identifier `com.musehub.desktop` ([config](../../desktop/src-tauri/tauri.conf.json), [metadata](../../desktop/src-tauri/src/accounts.rs), [profil](../../desktop/src-tauri/src/windows.rs)):

| OS | Lokasi standar |
| --- | --- |
| Linux | Root `$XDG_DATA_HOME/com.musehub.desktop`, atau `~/.local/share/com.musehub.desktop` bila variabel tidak diatur. Profil awal `profiles/default`; akun baru `profiles/<uuid>`. |
| Windows | Root `%LOCALAPPDATA%\com.musehub.desktop`; akun memakai `webview` bersama dengan UUID `profile_identifier` berbeda dan stabil. |

Pada root tersebut, `accounts.json` versi 1 menyimpan UUID/nama/flag arsip dan ditulis atomik. `accounts.lock` dikunci selama proses hidup; direktori `dashboard` terpisah dari profil Muse. UUID profil awal tetap `5b9e6a7f-2032-4d19-a86f-d32a6b4219c5` agar lokasi default sebelumnya tidak berubah. Ini bukan database SQLite/Chrome baseline atau sesi sosial VM. Lokasi standar dapat berbeda jika lingkungan OS dikustomisasi.

Jika muncul error lock, tutup instance lain dan pastikan proses telah berhenti; jangan menghapus lock saat aplikasi masih berjalan. Data rusak, UUID duplikat, atau skema tak didukung menghentikan pembacaan, bukan mereset metadata. Catat pesan error dan lokasi tanpa menyertakan isi profil/kredensial; jangan menghapus profil sebagai langkah troubleshooting umum. Kegagalan tulis/izin/ruang disk perlu diselesaikan sebelum mengulang perubahan.

## Pengujian pengembangan tanpa RDP

```sh
npm --prefix desktop run test:ui
npm --prefix desktop run test:native
```

Fixture integrasi native Linux memerlukan Python 3, Xvfb (`xvfb-run`), DBus (`dbus-run-session`), libX11, `libxtst6` (XTest), dan `ffmpeg`, selain dependensi native aplikasi. Dari root repositori:

```sh
npm --prefix desktop run build -- --debug --features test-fixture --config src-tauri/tauri.test.conf.json
xvfb-run -a -s '-screen 0 1366x900x24' dbus-run-session -- npm --prefix desktop run test:headless -- --binary src-tauri/target/debug/muse-hub-desktop
```

Skrip memakai server HTTP loopback dan profil baru terisolasi, membuat rekaman/screenshot di direktori sementara unik `muse-multiaccount-validation-*` pada temp sistem. Gunakan `--output <direktori-baru>` untuk memilih lokasi bukti. Perintah npm berjalan dari `desktop`, sehingga argumen binary eksplisit di atas relatif ke direktori itu. Cold restart menggunakan penutupan jendela normal; cleanup paksa saat gagal bukan bukti persistensi.

Harness mengirim input keyboard native melalui XTest untuk mengaktifkan popup sebagai interaksi pengguna, sesuai kebijakan WebKit. Ini tidak melonggarkan kebijakan popup produksi dan tidak membuktikan keberhasilan OAuth penyedia.

Fitur `test-fixture` serta `tauri.test.conf.json` hanya untuk pengujian. `MUSE_HUB_TEST_URL`/`MUSE_HUB_TEST_DRIVER` diabaikan build produksi tanpa fitur itu; pengujian produksi mengonfirmasi override ini tidak dipakai. Fixture dua profil, cold restart normal, popup/opener, dan penolakan IPC remote lulus pada Linux. Marker sintetis **bukan** login Muse/MFA, OAuth penyedia, atau task cloud. Tes tidak membaca sesi pengguna nyata; [rekaman validasi](../research/tauri-client-validation.md) merinci cakupan dan batasnya.

## Packaging percobaan

Pada OS masing-masing:

```sh
# Linux
npm --prefix desktop run bundle -- --bundles deb
# Windows
npm --prefix desktop run bundle -- --bundles nsis
```

Output normal berada di `desktop/src-tauri/target/release/bundle/` tanpa override Cargo. Build paket release Linux/NSIS versi sebelumnya sudah lulus CI pada commit `f7ddd49`; instalasi OS serta runtime Windows belum diuji. Paket lokal yang diperiksa memakai **konfigurasi produksi debug**, melalui `npm --prefix desktop run bundle -- --debug --bundles deb`, dengan output `desktop/src-tauri/target/debug/bundle/deb/Muse Hub_0.1.0_amd64.deb`. Artefak build tidak disertakan dalam repo; ukuran/hash dan run remote tercatat di [rekaman validasi](../research/tauri-client-validation.md). Build fixture tidak digunakan sebagai paket distribusi.

Workflow baru menambahkan pemeriksaan install/launch pada runner GitHub-hosted yang sekali pakai. Skripnya menolak host pengembangan dan runner pribadi; pemasangan paket mengubah sistem runner. Hasil baru dicatat setelah run selesai. Lihat [workflow GitHub dan rilis](github-workflows.md) untuk artefak, checksum, serta batas distribusi preview.

## Batas bukti dan akses native

Dashboard lokal mendapat permissions commands eksplisit ([capability](../../desktop/src-tauri/capabilities/dashboard.json), [AppManifest](../../desktop/src-tauri/build.rs)); handler memeriksa label/URL lokal ([commands](../../desktop/src-tauri/src/commands.rs)). View Muse dan popup tidak diberi authority IPC tersebut; fixture remote/popup ditolak engine ACL pada uji Linux. Navigasi produksi hanya HTTPS selain bootstrap `about:blank` popup; origin aplikasi/IPC lokal dan skema file/data/javascript ditolak. HTTP loopback khusus fixture. Tidak ada API privat Muse, DOM auto-submit produksi, status login/cloud otomatis, atau eksekutor queue lokal. Halaman login publik Muse telah diperiksa secara visual pada build produksi Linux; autentikasi belum diuji.

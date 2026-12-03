# Validasi Klien Tauri

## Pemeriksaan Kesiapan Repo Publik, 4 Desember 2026

**Hasil lokal:** format dan Clippy tanpa warning lulus. Rust tests lulus 13/13 pada konfigurasi default dan 13/13 pada fitur fixture; setelah perbaikan lint, binary fixture dibangun ulang dan pengujian native dua fase lulus dalam 35 detik. Kedua fase ditutup normal melalui `WM_DELETE_WINDOW`, exit 0, tanpa jendela native tersisa. Unit test UI 16/16 dan self-check Python 8/8 juga lulus.

Actionlint/ShellCheck, pemeriksaan tautan lokal, deteksi perubahan CI, gate `ci`, serta validasi versi rilis lulus pemeriksaan lokal. Teks GPL v3 cocok dengan salinan sistem dan metadata paket memakai `GPL-3.0-only`. Gitleaks tidak menemukan secret dalam 16 commit riwayat maupun snapshot working tree. Cargo audit dan npm audit melaporkan nol kerentanan; Cargo audit mencatat peringatan pemeliharaan `RUSTSEC-2026-0543` untuk `chrono 0.4.45`, bukan kerentanan yang diabaikan.

Bukti sementara tersimpan pada mesin validator di `/tmp/opencode/muse-ci-verification/final.QCTnim/`, `/tmp/opencode/muse-ci-verification/rust-final.lIFDnS/` (`commands.tsv`, `headless/result.json`), dan `/tmp/opencode/muse-fixer-clippy.log`. Ringkasan ini menjadi rekaman portabel; direktori tersebut tidak didistribusikan sebagai artefak produk.

**CI remote sebelumnya:** [run 47176685610](https://github.com/latifangren/Muse-Hubxd/actions/runs/47176685610) pada commit `f7ddd49432bf5d7677c7702c559ee602080fc602` selesai sukses untuk Ubuntu 24.04 dan Windows. Kedua job menjalankan Rust tests dan build paket produksi release (`.deb`/NSIS); Linux juga menjalankan fixture WebKitGTK. Run tersebut tidak memasang paket atau membuka aplikasi Windows, dan tidak mencakup perubahan workflow maupun perbaikan Clippy pada checkout ini.

Workflow baru menambahkan smoke install/launch pada runner GitHub-hosted. Validasi sintaks dan guard lokalnya sudah lulus; eksekusi instalasi serta workflow rilis baru masih `NOT_RUN`. Tidak ada installer yang dijalankan pada host pengembangan. Login/MFA/chat, persistensi akun Muse terautentikasi, dan task cloud tetap `BLOCKED` oleh kebutuhan akun/layanan nyata.

## Validasi Multiakun Linux, 4 Desember 2026

**Hasil:** fungsi lokal multiakun lulus unit test dan fixture native Linux; dashboard produksi serta halaman login publik Muse tampil dan paket `.deb` debug berhasil dibuat. Build/packaging remote Linux dan Windows tercatat pada bagian kesiapan repo di atas. Instalasi paket, autentikasi Muse, layanan cloud, dan runtime Windows belum terverifikasi. Fixture menggunakan akun/marker sintetis, bukan kredensial Muse. Koordinator meninjau hasil serta lima screenshot; hasil shell satu akun di bagian historis tetap terpisah.

| ID | Klaim/input | Pemilik | Status | Batas bukti saat ini |
| --- | --- | --- | --- | --- |
| M1 | Metadata, validasi input, tulis atomik, lock, file rusak tanpa reset | Agen implementasi/validasi | PASS | 13 test Rust pada konfigurasi default dan 13 pada fitur fixture lulus. Cold restart native juga berhasil memakai kembali metadata dan lock. Sumber: [AccountStore](../../desktop/src-tauri/src/accounts.rs). |
| M2 | Dashboard tambah/ubah nama/arsip/pulihkan serta indikator jendela | Agen implementasi/validasi | PASS | 16 test UI dan interaksi DOM dashboard pada fixture lulus; dashboard produksi terisi dan terlihat pada screenshot. `isOpen` tetap hanya status jendela. |
| M3 | Build klien produksi debug dan build khusus fixture | Agen validasi | PASS | Build fixture exit 0; build/package produksi debug exit 0. Produksi mengabaikan URL/driver fixture: `overrideIgnored=true`, `canaryRequests=[]`; dashboard ditutup normal exit 0. Bukan optimized release. |
| M4 | Isolasi cookie/localStorage dua profil dan cold restart | Agen validasi | PASS | Cookie awal kosong, marker A/B berbeda dan tetap sesuai profil setelah restart. Dua peluncuran native exit 0; cleanup paksa kosong. Pembukaan bersamaan tidak membuat root akun ganda. Bukan persistensi autentikasi Muse. |
| M5 | Popup/opener dan penutupan kelompok | Agen validasi | PASS | Popup langsung, nested, dan bootstrap blank memakai marker profil yang sama; handshake/postMessage lulus. Tutup root, tombol tutup akun, buka ulang, Tutup semua, dan X dashboard membersihkan jendela sesuai fixture. Arsip dengan popup aktif hanya diperiksa dari kode, belum uji runtime khusus. |
| M6 | Commands remote/popup ditolak ACL native | Agen validasi | PASS | Setiap command yang dicoba dari fixture remote/popup ditolak engine ACL; dashboard lokal tetap berfungsi. [Capability](../../desktop/src-tauri/capabilities/dashboard.json), [AppManifest](../../desktop/src-tauri/build.rs), dan [guard](../../desktop/src-tauri/src/commands.rs) membatasi akses. Race queued-open saat shutdown belum diuji deterministik; guard-nya hanya diperiksa dari sumber. |
| M7 | Pembuatan paket `.deb` Linux debug | Agen validasi | PASS | Bundle exit 0; `dpkg-deb --info` dan `--contents` exit 0. Identitas artefak di bawah. |
| M8 | Instalasi paket Linux pada OS | Agen validasi | NOT_RUN | Inspeksi isi paket dan menjalankan binary build bukan uji instalasi paket. |
| L2 | Halaman Muse publik pada klien multiakun saat ini | Agen validasi, ditinjau koordinator | PASS | Klik native Buka Muse membuka Akun utama; screenshot memperlihatkan logo Meta/Muse, kolom mobile/email, dan Continue. Form tidak dikirim. Dashboard ditutup normal, exit 0. Inspector gagal membaca URL; URL akhir tidak diverifikasi langsung. |
| W2 | Rust tests dan packaging Windows versi sebelumnya | GitHub Actions | PASS | Run remote di atas lulus pada commit `f7ddd49`; bukan bukti instalasi atau runtime, dan belum menguji checkout ini. |
| W3 | Instalasi, runtime, dan isolasi sesi Windows | Agen validasi/pemilik | BLOCKED | Belum dijalankan pada host Windows. Smoke installer workflow baru masih menunggu eksekusi. |
| A3 | Login Muse/MFA, chat, restart terautentikasi, switch/logout dua akun | Pemilik repo | BLOCKED | Memerlukan akun nyata dan observasi masing-masing OS. Fixture tidak menggantikan pengujian ini. |
| C1 | Browser VM/takeover, login sosial, upload/download, task cloud saat PC mati | Pemilik repo | BLOCKED | Memerlukan akun/layanan nyata; belum diuji. |

## Bukti dan Perintah Multiakun

Perintah final dari root repositori, dilaporkan validator dan ditinjau koordinator:

```sh
xvfb-run -a -s '-screen 0 1366x900x24' dbus-run-session -- python3 desktop/tests/headless_smoke.py --output /tmp/opencode/muse-multiaccount-final-nF1aVfR8/headless
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 npm --prefix desktop run bundle -- --debug --bundles deb
```

Fixture native exit 0 dalam 35,09 detik: dua fase berakhir normal dengan exit 0, tanpa jendela native tersisa atau SIGTERM/SIGKILL (`cleanup=[]`). Fase pertama menutup dashboard saat akun dan popup masih terbuka; fase kedua membuktikan cold restart, marker persisten, dan lock yang telah dilepas. Screenshot dashboard, akun/popup, dan restart diperiksa koordinator. Ini input sintetis dan tidak membuktikan OAuth penyedia.

Hasil 13+13 test Rust, 16 test UI, build fixture, format Rust, dan pemeriksaan sintaks menggunakan bukti sebelumnya dengan hash sumber/build yang dicocokkan ulang; bukan semuanya dijalankan ulang pada run ketiga. Self-check fixture 6/6 dan pemeriksaan AST Python juga lulus. Dua percobaan harness sebelumnya diperbaiki pada aktivasi popup melalui user gesture XTest dan pemetaan judul/ID window native; itu bukan kegagalan autentikasi Muse. Bug penutupan dashboard yang teridentifikasi juga diperbaiki dan alur shutdown normal di atas telah lulus.

Paket debug produksi selesai dalam 56,16 detik: `desktop/src-tauri/target/debug/bundle/deb/Muse Hub_0.1.0_amd64.deb`, **5.568.642 byte**, SHA-256 `ba5176143d316c0850eccd318c7483451d04a2e100226c070516d41658d22359`. Ini artefak debug lokal, terpisah dari paket release hasil CI remote di atas; instalasi OS belum diuji. Workflow draft release baru belum dijalankan.

Pemeriksaan publik tambahan memakai binary produksi yang sama, tanpa rebuild: satu klik XTest pada Buka Muse membuka jendela Akun utama. Koordinator melihat halaman login Muse pada screenshot; tidak ada login yang dikirim. Perintah `xvfb-run -a -s '-screen 0 1366x900x24' dbus-run-session -- python3 /tmp/opencode/muse-public-final-Gj9LptkI/public-smoke.py` exit 0 dalam 15,08 detik; OCR exit 0. Penutupan dashboard menghasilkan exit 0 tanpa jendela aplikasi tersisa atau cleanup paksa. Inspector menutup koneksi, sehingga pemeriksaan ini membuktikan render publik, bukan pembacaan URL akhir atau autentikasi.

Ringkasan ini adalah bukti yang disimpan dalam repo. Artefak mentah sementara berada di `/tmp/opencode/muse-multiaccount-final-nF1aVfR8/`, termasuk `commands.jsonl`, `reused-evidence.json`, hasil headless/produksi, dan screenshot. Bukti publik tambahan berada di `/tmp/opencode/muse-public-final-Gj9LptkI/`, termasuk `result.json`, `commands.jsonl`, dan `muse-public.png`. Path dan skrip pemeriksaan publik tersebut hanya pada mesin validator dan bukan tautan/tooling portabel; tidak ada log besar, cookie, atau kredensial yang disalin ke repo.

Perintah pengujian untuk checkout baru dan packaging ada di [panduan](../operations/tauri-first-login.md). Fixture memakai fitur `test-fixture` serta konfigurasi terpisah; build produksi tidak memakai URL/driver pengujian. Tidak perlu RDP interaktif untuk fixture Linux, tetapi penggunaan klien/login nyata tetap memerlukan GUI. Hasil lokal ini tidak menggantikan A3/C1/W3 yang masih terblokir.

## Rekaman Historis Shell Satu Akun (Commit `61fab1c`)

Bagian di bawah mempertahankan hasil sebelumnya, bukan laporan pengujian ulang implementasi multiakun.

Tanggal catatan: **3 Desember 2026**. Ruang lingkup: milestone pertama, satu akun Muse pada shell native Windows/Linux. Dokumen ini membedakan pemeriksaan kode/build, pemuatan halaman, dan login nyata. Tidak ada hasil login atau persistensi sesi yang boleh disimpulkan dari build.

**Ringkasan:** build debug Linux dan pemuatan halaman login publik Muse lulus. Login/MFA, chat, serta persistensi sesi terautentikasi belum diuji; build/runtime Windows juga masih terblokir. Milestone pertama belum selesai.

Status: `NOT_RUN` belum diperiksa, `BLOCKED` membutuhkan lingkungan/interaksi yang belum tersedia, `PASS` sesuai observasi, `FAIL` tidak memenuhi klaim.

Versi saat pemeriksaan historis: CLI/crate Tauri **2.13.0**, `tauri-build` **2.8.0**, dan WebKitGTK **2.52.6** pada lingkungan Linux validator. Versi runtime dikonfirmasi lewat `tauri info`; nomor baris sumber saat itu tidak digunakan untuk merujuk implementasi yang telah berubah.

| ID | Klaim/input yang diperiksa | Pemilik | Status | Bukti/batas saat ini |
| --- | --- | --- | --- | --- |
| S1 | Shell satu akun, URL Muse, lokasi penyimpanan dan batas native sesuai sumber saat itu | Agen dokumentasi | PASS | Snapshot shell membuka Muse dengan direktori tetap, tanpa registrasi custom commands/plugin atau berkas capability. Hanya pemeriksaan statis saat itu; bukan klaim semua IPC mati atau penolakan runtime telah diuji. Implementasi multiakun sekarang mempunyai commands/capability dashboard. |
| B1 | Format Rust pada shell | Agen validasi | PASS | `cargo fmt --manifest-path desktop/src-tauri/Cargo.toml -- --check` exit 0; `tauri info` exit 0. Kompilasi tercakup B2. |
| B2 | Binary Linux debug, konfigurasi produksi, tanpa installer | Agen validasi | PASS | Perintah build di bawah exit 0; artefak `desktop/src-tauri/target/debug/muse-hub-desktop`. Bukan optimized release, installer, atau build Windows. |
| L1 | Jendela shell dan halaman login publik Muse pada Linux | Agen validasi, ditinjau koordinator | PASS | Dua peluncuran Xvfb, jendela 1200×800, hidup 25 detik masing-masing; inspector HTTP 200, judul Muse, URL `https://muse.ai/?aymh_complete=1`. Screenshot ditinjau koordinator: logo M, kolom email/mobile dan Continue terlihat. Tidak membuktikan login/chat. |
| W1 | Build/runtime dan pemuatan Muse pada Windows nyata | Pemilik repo | BLOCKED | Host Windows tidak tersedia; belum ada kompilasi/runtime Windows. |
| A1 | Login pertama/MFA, chat dapat dipakai, akun sama bertahan setelah restart pada Linux | Pemilik repo | BLOCKED | Membutuhkan login attended. Jangan mengirim password, OTP, cookie, atau token ke percakapan/log. |
| A2 | Login pertama/MFA, chat dan persistensi restart pada Windows | Pemilik repo | BLOCKED | Membutuhkan host Windows dan login attended. |
| P1 | Login yang membutuhkan popup pada shell lama | Agen validasi/pemilik | BLOCKED | Handler saat itu menolak jendela baru. Dukungan kelompok popup kini diimplementasikan, tetapi alur login penyedia masih belum terverifikasi. |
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

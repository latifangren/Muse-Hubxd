# Muse Hub

Muse Hub ditujukan sebagai klien native ringan **Tauri 2 untuk Windows dan Linux** untuk mengelola beberapa akun Muse dengan sesi lokal terpisah dan persisten. Pekerjaan dijalankan di cloud VM Muse, bukan oleh antrean atau Chrome lokal Hub.

**Implementasi saat ini:** dashboard lokal untuk menambah, mengganti nama, membuka/menutup, mengarsipkan, dan memulihkan akun. Setiap akun memiliki profil sesi dan kelompok jendela sendiri. Nama akun hanyalah label lokal; login tetap dilakukan di situs Muse. Proyek masih prototipe, bukan layanan yang sudah deploy.

> **Status Linux:** dashboard, unit test, isolasi storage fixture, popup, penolakan IPC remote, cold restart normal, dan tampilan halaman login publik Muse lulus. Paket `.deb` debug berhasil dibuat, belum diuji instalasinya. Login/MFA/chat, sesi Muse terautentikasi, layanan cloud, dan Windows belum terverifikasi. Lihat [rekaman validasi](docs/research/tauri-client-validation.md).

## Menjalankan Shell Tauri

Siapkan Rust, Node.js/npm, dan prasyarat native OS pada [panduan login pertama](docs/operations/tauri-first-login.md). Dari root repositori:

```sh
npm --prefix desktop ci
npm --prefix desktop run dev
```

Dashboard HTML/CSS/JavaScript terpaket tidak memerlukan Vite, React, atau backend Axum berjalan. `npm --prefix desktop run check` memeriksa Rust; `npm --prefix desktop run build` membangun binary native tanpa installer. Perintah uji headless dan packaging ada di [panduan penggunaan](docs/operations/tauri-first-login.md). Pengembangan/pengujian fixture Linux tidak memerlukan RDP; penggunaan aplikasi dan login nyata tetap memerlukan GUI.

Fungsi lokal sudah diuji di Linux tanpa RDP; pembuktian Muse nyata, instalasi paket, dan Windows tetap terpisah. Lihat [Rencana Pengembangan Tauri](docs/architecture/tauri-migration-plan.md) dan [ADR 0001](docs/decisions/0001-tauri-native-client.md).

## Arah Produk dan Batas MVP

| Sasaran | Status |
| --- | --- |
| Pengelolaan akun dan profil terpisah | Unit test, dashboard native, isolasi cookie/localStorage fixture, dan cold restart Linux lulus. |
| Login/chat dan sesi bertahan setelah restart | Login nyata dan persistensi terautentikasi menunggu pengujian pemilik; tidak dapat disimpulkan dari fixture. |
| Browser VM/takeover dan task cloud saat klien offline | Belum diuji dalam shell. Task harus diserahkan ke Muse dan dependensinya dapat dijangkau cloud. |
| Dashboard dan view sesuai kebutuhan | Dashboard lokal tersedia; jendela akun baru dibuka saat diminta. Indikator “terbuka” bukan status login. Belum ada ukuran RAM terverifikasi. |
| Paket native | `.deb` debug Linux berhasil dibuat dan diperiksa; instalasi, optimized release, dan Windows belum diuji. |

Rust/React dan planner, riwayat, serta review baseline dapat dipakai ulang nanti; belum terintegrasi dengan dashboard native. Tidak ada DOM autosubmit, API privat, atau dispatch/scheduler otomatis. Review Hub hanya metadata persetujuan lokal, bukan kontrol eksekusi cloud. Login Muse lokal berbeda dari login sosial di VM; VM tidak mewarisi `localhost`, file lokal, atau sesi Chrome. Lihat [arsitektur dan MVP aktif](docs/architecture/mvp-plan.md).

## Dokumentasi

- [Panduan akun dan login Tauri](docs/operations/tauri-first-login.md): prasyarat, dashboard, lokasi profil, uji headless, dan langkah login/restart.
- [Validasi klien Tauri](docs/research/tauri-client-validation.md): bukti build/runtime serta pengujian yang belum selesai.
- [Arsitektur dan MVP Tauri](docs/architecture/mvp-plan.md): arah produk, komponen, batas kepercayaan, serta arsip rancangan Chrome.
- [Roadmap historis Chrome](docs/architecture/implementation-roadmap.md): fase kerja dan hasil implementasi sebelumnya, bukan rencana aktif.
- [Indeks dokumentasi dan referensi](docs/README.md): daftar dokumen dan catatan referensi proyek.

## Menjalankan Baseline Web Chrome

Prototipe web lama tetap tersedia, tetapi tidak diperlukan untuk shell Tauri. API-nya belum memiliki autentikasi; pertahankan bind loopback dan jangan expose ke LAN/internet. Task queue/review mencatat pekerjaan, bukan menjalankan atau menahan aksi di situs eksternal.

Prasyarat: Rust stable dan Node.js dengan npm.

```sh
# Terminal 1: API dan server frontend hasil build
cargo run --manifest-path backend/Cargo.toml

# Terminal 2: mode pengembangan frontend dengan proxy API
npm --prefix frontend run dev
```

Mode pengembangan tersedia di `http://127.0.0.1:5173`; server aplikasi berjalan di `http://127.0.0.1:38741`. Untuk menyajikan UI production dari backend, jalankan `npm --prefix frontend install`, `npm --prefix frontend run build`, lalu buka `http://127.0.0.1:38741`. SQLite dan profil buatan Hub disimpan di direktori data lokal pengguna. `MUSE_HUB_DATA_DIR` mengubah lokasi data Hub, `MUSE_HUB_BIND` mengubah alamat bind, `MUSE_HUB_CHROME_PATH` memilih executable Chrome, dan `MUSE_HUB_CHROME_USER_DATA_DIR` memilih root data Chrome untuk penemuan profil existing. Tanpa override terakhir, Hub memakai lokasi root Chrome standar sistem.

## Struktur Repositori

```text
desktop/ui/                     dashboard HTML/CSS/JavaScript terpaket
desktop/src-tauri/src/          metadata akun, commands lokal, dan kelompok jendela Tauri
desktop/tests/                  unit test UI dan fixture/headless native
backend/src/api/                route dan handler per resource: profiles, tasks, reviews
backend/src/profiles/           orkestrasi profil, integrasi Chrome, dan deteksi proses
backend/src/storage.rs          direktori data dan koneksi database
frontend/src/App.tsx            shell aplikasi dan navigasi
frontend/src/features/          halaman, komponen, dan gaya per fitur
frontend/src/shared/            API client, tipe, dan helper bersama
frontend/src/styles.css         token visual dan layout global
migrations/                     skema dan migrasi database lokal (SQLite)
docs/                           arsitektur, keputusan, riset, dan operasional
```

Kode baru sebaiknya masuk ke modul domain atau fitur yang memilikinya. Simpan di modul `shared` hanya bila dipakai oleh lebih dari satu fitur; hindari menambah logika produk ke entry point.

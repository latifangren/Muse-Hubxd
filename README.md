# Muse Hub

[![CI](https://github.com/latifangren/Muse-Hubxd/actions/workflows/desktop.yml/badge.svg?branch=initial-muse-hub)](https://github.com/latifangren/Muse-Hubxd/actions/workflows/desktop.yml)
[![Security](https://github.com/latifangren/Muse-Hubxd/actions/workflows/security.yml/badge.svg?branch=initial-muse-hub)](https://github.com/latifangren/Muse-Hubxd/actions/workflows/security.yml)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)

**Satu dashboard untuk beberapa akun Muse, dengan profil sesi terpisah.** Muse Hub adalah klien desktop komunitas berbasis **Tauri 2 dan Rust** untuk Windows dan Linux. Dashboard HTML/CSS/JavaScript memakai webview sistem operasi, tanpa membundel Electron.

Proyek independen ini tidak berafiliasi dengan penyedia Muse. Login dilakukan melalui situs Muse; nama akun pada dashboard hanya label lokal. Arah produk adalah mengakses pekerjaan pada cloud Muse, sementara Hub mengelola jendela dan profil di perangkat Anda.

![Dashboard Muse Hub dengan tiga label akun sintetis](docs/assets/dashboard.png)

*Tampilan aplikasi native Linux dari fixture pengujian. Harness A/B adalah label sintetis, bukan akun Muse yang sudah login.*

## Fitur saat ini

- Tambah dan ubah nama akun, arsipkan, lalu pulihkan tanpa menghapus profil sesi.
- Buka setiap akun dalam kelompok jendela tersendiri, termasuk popup terkait.
- Tutup satu akun atau semua jendela; profil disimpan untuk pemakaian berikutnya.
- Kelola akun melalui dashboard lokal; halaman Muse dan popup tidak mendapat izin commands native dashboard.

## Progres pengembangan

**Status: preview pengembangan.** Fungsi lokal multiakun sudah diuji di Linux. Build dan packaging Linux/Windows versi sebelumnya lulus CI; instalasi, runtime Windows, dan login Muse nyata masih perlu dibuktikan.

| Bagian | Progres dan batas bukti |
| --- | --- |
| Dashboard dan metadata akun | Selesai; unit test dan interaksi dashboard pada fixture Linux lulus. |
| Isolasi profil dan restart | Cookie/localStorage sintetis dua profil tetap terpisah setelah restart normal di Linux. |
| Popup dan akses native | Popup/opener, penutupan kelompok, dan penolakan IPC remote lulus fixture Linux. |
| Halaman Muse publik | Berhasil tampil pada binary produksi Linux; form login tidak dikirim. |
| Paket Linux | `.deb` debug diperiksa lokal; build paket release versi sebelumnya lulus CI. Instalasi belum diuji. |
| Windows | Rust tests dan build installer NSIS versi sebelumnya lulus CI; instalasi, runtime, dan isolasi sesi belum diuji. |
| Login, MFA, dan chat Muse | Belum diuji dengan akun nyata, termasuk persistensi sesi terautentikasi. |
| Task cloud saat klien ditutup | Belum diuji. Hub tidak menyediakan eksekutor task atau indikator status cloud. |
| CI, audit, dan rilis | Workflow tersedia; hasil run setelah perubahan dapat dilihat melalui badge di atas. |

[Run CI sebelumnya](https://github.com/latifangren/Muse-Hubxd/actions/runs/47176685610) menguji commit `f7ddd49`; hasil itu tidak mencakup perubahan workflow pada checkout ini. [Rekaman validasi](docs/research/tauri-client-validation.md) memuat bukti dan batas setiap klaim. Prioritas berikutnya adalah menjalankan CI baru, membuktikan instalasi kedua OS, lalu menguji login nyata dan sesi setelah restart. Belum ada benchmark RAM yang terverifikasi.

## Mulai mengembangkan

Siapkan Rust stable, Node.js 22/npm, dan dependensi native pada [panduan penggunaan](docs/operations/tauri-first-login.md). Windows memerlukan C++ Build Tools dan WebView2 Runtime 101 atau lebih baru. Dari root repositori:

```sh
npm --prefix desktop ci
npm --prefix desktop run dev
```

Dashboard terpaket tidak memerlukan Vite, React, atau backend Axum berjalan. Penggunaan aplikasi dan login nyata memerlukan GUI; fixture Linux dapat diuji tanpa RDP.

```sh
npm --prefix desktop run test:ui
npm --prefix desktop run test:native -- --locked
python3 desktop/tests/fixtures/selfcheck.py
npm --prefix desktop run build -- -- --locked
```

`build` menghasilkan binary tanpa installer. Cara membangun `.deb`/NSIS, menguji fixture native, serta lokasi data akun tersedia pada [panduan penggunaan](docs/operations/tauri-first-login.md). Distribusi awal disiapkan sebagai draft preview melalui [alur rilis](docs/operations/github-workflows.md); jangan memakai binary `test-fixture` untuk akun nyata.

## Berkontribusi dan melaporkan masalah

Baca [panduan kontribusi](CONTRIBUTING.md), gunakan [template issue](https://github.com/latifangren/Muse-Hubxd/issues/new/choose), dan sertakan OS, versi aplikasi, serta langkah reproduksi. Untuk temuan keamanan, ikuti [SECURITY.md](SECURITY.md). Jangan lampirkan cookie, token, OTP, atau direktori profil akun.

## Dokumentasi

- [Panduan akun dan login Tauri](docs/operations/tauri-first-login.md): prasyarat, dashboard, lokasi profil, uji headless, dan langkah login/restart.
- [Validasi klien Tauri](docs/research/tauri-client-validation.md): bukti build/runtime serta pengujian yang belum selesai.
- [Workflow GitHub dan rilis](docs/operations/github-workflows.md): CI, audit, artefak, dan langkah maintainer.
- [Arsitektur dan MVP Tauri](docs/architecture/mvp-plan.md): arah produk, komponen, batas kepercayaan, serta arsip rancangan Chrome.
- [Roadmap historis Chrome](docs/architecture/implementation-roadmap.md): fase kerja dan hasil implementasi sebelumnya, bukan rencana aktif.
- [Indeks dokumentasi dan referensi](docs/README.md): daftar dokumen dan catatan referensi proyek.

## Baseline historis

`backend/`, `frontend/`, dan `migrations/` menyimpan prototipe Axum/React/Chrome sebelumnya. Planner, antrean, dan review baseline belum terintegrasi dengan klien native dan tidak mengeksekusi task Muse. Gunakan [roadmap historis](docs/architecture/implementation-roadmap.md) untuk konteksnya. API baseline belum memiliki autentikasi dan tetap ditujukan untuk loopback.

## Struktur Repositori

```text
desktop/ui/                     dashboard HTML/CSS/JavaScript terpaket
desktop/src-tauri/src/          metadata akun, commands lokal, dan kelompok jendela Tauri
desktop/tests/                  unit test UI dan fixture/headless native
.github/                        CI, audit, rilis, dan template kontribusi
scripts/ci/                     pemeriksaan pendukung workflow
backend/, frontend/, migrations/ baseline historis web/Chrome
docs/                           arsitektur, keputusan, riset, dan operasional
```

## Lisensi

Kode proyek memakai **GNU General Public License v3.0 only**, dengan identifier SPDX `GPL-3.0-only`. Teks lengkap tersedia di [LICENSE](LICENSE). Dependensi pihak ketiga tetap mengikuti lisensinya masing-masing.

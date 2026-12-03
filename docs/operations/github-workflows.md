# Workflow GitHub dan rilis

Muse Hub memisahkan pemeriksaan perubahan, audit keamanan, dan pembuatan draft release. Workflow tersedia sebagai kode; badge dan halaman Actions menunjukkan hasil eksekusi yang sebenarnya. Build/packaging versi sebelumnya sudah lulus CI Linux dan Windows, sebagaimana dicatat pada [rekaman validasi](../research/tauri-client-validation.md). Workflow baru, instalasi paket, dan runtime Windows masih menunggu eksekusi.

## Pemeriksaan perubahan

[Workflow CI](../../.github/workflows/desktop.yml) berjalan pada push branch, pull request, dan permintaan manual. Job `Quick checks` menjalankan format Rust, unit test UI, self-check fixture Python, pemeriksaan tautan dokumentasi, dan actionlint.

Deteksi perubahan memilih apakah tes native diperlukan. Perubahan dokumentasi yang teridentifikasi tetap menjalankan quick checks; Linux/Windows dapat dilewati. Jika dasar perbandingan Git tidak tersedia, workflow menjalankan tes native. Job akhir **`ci`** hanya lulus bila quick checks dan seluruh pekerjaan yang diperlukan berhasil. Kegagalan atau pembatalan tidak dianggap lulus.

Matriks native menjalankan Rust tests dengan lockfile, Clippy, build paket produksi, dan smoke install/launch pada runner GitHub-hosted yang sekali pakai. Linux juga menjalankan fixture isolasi cookie/localStorage, popup, IPC, dan restart melalui WebKitGTK/Xvfb. Smoke paket membuka dashboard lokal dari binary yang sudah terpasang, lalu meminta penutupan normal. Tes tersebut tidak login ke Muse.

Cache npm dan Rust mengurangi unduhan/kompilasi berulang. Actions dipatok ke commit SHA; [Dependabot](../../.github/dependabot.yml) mengajukan pembaruan Actions, Cargo desktop, dan npm desktop. Baseline Axum/React historis tidak menjadi persyaratan merge desktop.

## Audit keamanan

[Workflow Security](../../.github/workflows/security.yml) berjalan pada push, pull request, jadwal mingguan, dan permintaan manual. Gitleaks memeriksa riwayat Git tanpa mencetak temuan ke log publik. Cargo audit dan npm audit memeriksa dependensi desktop dari lockfile. Temuan perlu ditinjau dan diselesaikan; workflow tidak menambahkan pengecualian otomatis.

Pelaporan kerentanan mengikuti [SECURITY.md](../../SECURITY.md). Direktori profil, cookie, token, dan file autentikasi tidak boleh menjadi artefak CI.

## Artefak

| Artefak Actions | Isi |
| --- | --- |
| `muse-hub-Linux` | Satu paket produksi `.deb` amd64 setelah smoke paket berhasil. |
| `muse-hub-Windows` | Satu installer produksi NSIS x64 setelah smoke installer berhasil. |
| `muse-hub-headless-evidence` | Ringkasan JSON, event JSONL, log, dan screenshot fixture sintetis Linux. |
| `muse-hub-package-evidence-Linux` | Ringkasan dan log instalasi/peluncuran dashboard Linux. |
| `muse-hub-package-evidence-Windows` | Ringkasan dan log instalasi/peluncuran dashboard Windows. |

Bukti diunggah juga saat langkah pengujian gagal, jika berkas sudah tersedia. Paket hanya diunggah setelah pemeriksaan sebelumnya berhasil. Build fixture dan direktori sesi tidak termasuk paket distribusi. Batas kompatibilitas Linux yang diuji adalah runner Ubuntu 24.04; dukungan distro lebih lama belum dibuktikan.

## Menyiapkan draft release

[Workflow Release draft](../../.github/workflows/release.yml) menerima tag `vMAJOR.MINOR.PATCH`. Eksekusi manual juga harus memilih tag yang sudah ada, bukan branch. Sebelum membuat tag, maintainer menyamakan versi produk pada:

- `desktop/package.json` dan entri root `desktop/package-lock.json`;
- `desktop/src-tauri/Cargo.toml` dan entri paket desktop pada `desktop/src-tauri/Cargo.lock`;
- `desktop/src-tauri/tauri.conf.json`.

Periksa versi dari root repositori sebelum membuat tag, misalnya untuk versi saat ini:

```sh
python3 scripts/ci/check_release_version.py v0.1.0
```

Workflow memeriksa kecocokan tag dengan tiga manifest produk, menjalankan ulang CI lengkap pada commit tag yang sama, lalu mengambil artefak dari run tersebut. Sebelum menyiapkan draft, workflow memastikan tag remote masih menunjuk ke commit yang diuji.

Draft berisi `.deb`, installer NSIS, dan `SHA256SUMS` dengan nama aset stabil. Hanya job pembuat draft mendapat `contents: write`; job pemeriksaan menggunakan izin baca. Workflow tidak memakai fitur `test-fixture` untuk paket produksi. Versi `0.x` diberi status prerelease; paket awal belum ditandatangani.

Maintainer meninjau hasil CI dan Security, checksum, catatan rilis, serta batas dukungan OS sebelum menerbitkan draft secara manual. Pembuatan tag, push, dan penerbitan rilis merupakan tindakan maintainer yang terpisah dari perubahan file workflow ini. Auto-update belum disediakan.

## Pemeriksaan lokal

```sh
python3 scripts/ci/check_docs.py
python3 desktop/tests/fixtures/selfcheck.py
npm --prefix desktop run test:ui
cargo fmt --manifest-path desktop/src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path desktop/src-tauri/Cargo.toml --locked --all-targets --all-features -- -D warnings
```

Pemeriksa tautan berjalan tanpa jaringan dan memvalidasi path serta anchor lokal; status URL eksternal tidak diperiksa. actionlint memvalidasi YAML dan ekspresi workflow. Instalasi paket dilakukan melalui skrip [Linux](../../desktop/tests/package_smoke.py) dan [Windows](../../desktop/tests/package_smoke.ps1) di runner GitHub-hosted. Kedua skrip menolak host biasa dan runner pribadi karena pemasangan mengubah sistem. Pada Windows, metadata Tauri tetap memakai Known Folder akun runner; skrip hanya mengizinkan data aplikasi baru pada akun disposable, lalu membersihkannya.

## Pengaturan repositori

Setelah workflow baru berjalan pada default branch, maintainer dapat mewajibkan check **`ci`** melalui ruleset atau branch protection. Wajibkan check Security yang dipilih setelah hasil pertamanya ditinjau. Jangan mewajibkan nama job lama yang sudah tidak dihasilkan workflow.

Aktifkan Private vulnerability reporting serta fitur pemindaian secret yang tersedia pada pengaturan GitHub. Perubahan file di repositori tidak otomatis mengaktifkan pengaturan tersebut. Lisensi proyek adalah [GPL-3.0-only](../../LICENSE); status build atau badge tidak menggantikan [rekaman validasi produk](../research/tauri-client-validation.md).

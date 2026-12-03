# Berkontribusi ke Muse Hub

Pengembangan aktif berada di `desktop/`: klien Tauri 2 dengan backend Rust dan dashboard HTML/CSS/JavaScript. Folder `backend/`, `frontend/`, dan `migrations/` merupakan baseline historis; perubahan desktop tidak perlu menghidupkan stack tersebut.

## Menyiapkan lingkungan

Gunakan Node.js 22, npm, Rust stable, Python 3.11 atau lebih baru, serta dependensi native pada [panduan penggunaan](docs/operations/tauri-first-login.md). Dari root repositori:

```sh
npm --prefix desktop ci
npm --prefix desktop run dev
```

Windows memerlukan toolchain MSVC/C++ dan WebView2. Linux memakai WebKitGTK 4.1; Xvfb, DBus, XTest, dan ffmpeg diperlukan untuk fixture headless.

## Memeriksa perubahan

Jalankan pemeriksaan sesuai area perubahan. Untuk kode desktop:

```sh
cargo fmt --manifest-path desktop/src-tauri/Cargo.toml -- --check
npm --prefix desktop run test:ui
python3 desktop/tests/fixtures/selfcheck.py
cargo test --manifest-path desktop/src-tauri/Cargo.toml --locked
cargo clippy --manifest-path desktop/src-tauri/Cargo.toml --locked --all-targets --all-features -- -D warnings
```

Untuk perubahan profil, popup, IPC, atau lifecycle, jalankan juga [fixture native Linux](docs/operations/tauri-first-login.md#pengujian-pengembangan-tanpa-rdp). Fixture memakai data sintetis dan tidak memerlukan login Muse. Skrip pemasangan paket CI hanya boleh dijalankan pada runner GitHub-hosted yang sekali pakai, bukan pada komputer pengembangan atau runner pribadi.

Perubahan dokumentasi diperiksa oleh fast checks CI. Perbarui klaim progres hanya jika ada bukti yang sesuai; build Windows bukan bukti login Muse, dan marker fixture bukan sesi terautentikasi.

## Mengajukan pull request

Fork repositori, buat branch perubahan, lalu arahkan PR ke default branch `initial-muse-hub`. Jelaskan masalah, perilaku yang dihasilkan, pemeriksaan yang dilakukan, serta batas pengujian. Jaga perubahan tetap fokus dan sertakan langkah reproduksi untuk perbaikan bug.

Gunakan template issue untuk bug atau usulan fitur. Hindari screenshot identitas akun, isi chat pribadi, cookie, token, file `.env`, dan direktori profil. Temuan keamanan mengikuti [SECURITY.md](SECURITY.md).

Kode proyek menggunakan [GPL-3.0-only](LICENSE). Pastikan kode dan aset yang disumbangkan dapat didistribusikan dengan lisensi tersebut; pertahankan pemberitahuan lisensi dependensi pihak ketiga.

Panduan workflow, artefak, dan rilis untuk maintainer tersedia di [workflow GitHub](docs/operations/github-workflows.md).

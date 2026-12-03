# 1. Tauri 2 untuk klien native Windows dan Linux

## Status

Accepted, 2026-12-03. Pengambil keputusan: **Pemilik repo**, melalui persetujuan “ok cocok tauri 2”. Implementasi migrasi belum dimulai; status ini menerima pilihan framework, bukan menyatakan kompatibilitas Muse sudah terbukti.

## Context

Muse Hub mempunyai baseline Rust/Axum, React/TypeScript, SQLite, profil Chrome, planner, aktivitas, dan review. Pemilik ingin klien multiakun Muse untuk Windows/Linux yang tidak perlu mempertahankan banyak profil Chrome lokal saat pekerjaan berlangsung di cloud Muse.

Sumber resmi Muse menyebut komputer cloud persisten dan pekerjaan yang dapat berlanjut saat aplikasi ditutup. Hal itu tidak membuktikan login melalui setiap webview, sesi sosial bertahan setelah reset, atau eksekusi nonstop tanpa batas. [Riset terdahulu](../research/muse-native-client-and-cloud-browser.md) menyimpan sumber primer dan batas klaim. Kode saat ini masih [binary server yang menyajikan aset](../../backend/src/main.rs#L17-L38), belum aplikasi Tauri.

## Decision

Gunakan **Tauri 2** sebagai framework klien native Muse Hub untuk **Windows dan Linux**, mempertahankan Rust dan React sebagai fondasi. Target pengembangan berikutnya mengikuti [rencana migrasi](../architecture/tauri-migration-plan.md), dimulai dengan bukti dua akun terisolasi serta kelanjutan task cloud sebelum migrasi penuh.

Pilihan ini paling sesuai dengan stack yang sudah ada dan memakai webview OS. Tauri 2.13 menjadi versi minimum yang direncanakan untuk API profil Windows yang diteliti; versi aktual dikunci saat implementasi. Strategi sesi dan kompatibilitas tetap perlu diuji terpisah di Windows/WebView2 serta Linux/WebKitGTK.

Alternatif serius yang dipertimbangkan:

- **Wry langsung:** engine sama dan kontrol lebih rendah tingkatnya, tetapi lifecycle, IPC, dan distribusi membutuhkan integrasi lebih banyak tanpa bukti keuntungan RAM.
- **Dioxus Desktop:** memakai Wry/Tao dan UI Rust; memerlukan perpindahan dari React tanpa keuntungan engine browser.
- **Electron:** pola multiakun tersedia dalam proyek pembanding, tetapi pemilik memilih menghindari Electron; tidak ada klaim perbandingan RAM terukur.
- **CEF:** membawa Chromium dapat membantu jika WebKitGTK gagal, dengan biaya bundle/update. Hanya dipertimbangkan kembali setelah kegagalan kompatibilitas dapat direproduksi.

## Consequences

React, logika Rust, dan metadata SQLite dapat menjadi fondasi; batas layanan binary saat ini tetap perlu dirapikan, bukan dipindahkan tanpa perubahan. Dibutuhkan pengujian login/OAuth, isolasi akun, tampilan/takeover VM, dan distribusi pada dua engine OS. Runtime dan proses renderer tetap membutuhkan resource; keputusan ini tidak menjamin RAM tertentu.

Sesi Chrome lama, login Muse pada klien, dan login sosial di VM merupakan penyimpanan berbeda. Data lama dipertahankan; migrasi akun bersifat aditif dan tidak memindahkan cookie. Planner/review lokal tidak otomatis mengirim task atau menghentikan aksi cloud. Manfaat PC mati hanya berlaku pada pekerjaan yang sudah diserahkan dan dependensi yang tersedia dari cloud.

Jika pembuktian gagal, migrasi penuh ditahan dan kegagalannya diisolasi sebelum meninjau alternatif. Riset lama serta roadmap Chrome tetap menjadi rekam baseline; rencana Tauri menjadi acuan pengembangan berikutnya. Bukti runtime, pemulihan data, dan penanggung jawabnya ditentukan dalam rencana migrasi, bukan dianggap selesai oleh ADR ini.

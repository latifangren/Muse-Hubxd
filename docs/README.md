# Dokumentasi Muse Hub

Muse Hub adalah prototipe klien Tauri Windows/Linux untuk beberapa akun Muse dengan profil terpisah. Dashboard, fixture native multiakun Linux, halaman login publik Muse, dan pembuatan `.deb` debug lulus pemeriksaan lokal. Build/packaging versi sebelumnya lulus CI Linux dan Windows; instalasi paket, autentikasi Muse, cloud, dan runtime Windows belum terverifikasi. Rincian cakupan ada di rekaman validasi. Gunakan dokumen aktif berikut, bukan fase Chrome historis.

## Acuan Aktif

- [Arsitektur dan MVP Tauri](architecture/mvp-plan.md): arah produk, implementasi vs target, batas akses native/cloud, serta arsip rancangan Chrome.
- [Rencana Pengembangan Tauri](architecture/tauri-migration-plan.md): status pengembangan lokal, validasi fixture, dan pembuktian Muse yang masih terbuka.
- [Panduan Akun dan Login Tauri](operations/tauri-first-login.md): penggunaan dashboard, profil, pengujian tanpa RDP, packaging, dan pemeriksaan sesi.
- [Validasi Klien Tauri](research/tauri-client-validation.md): hasil pemeriksaan kode/build/runtime dan status login nyata pada kedua OS.
- [Workflow GitHub dan Rilis](operations/github-workflows.md): pemeriksaan PR, audit, artefak, draft release, dan pengaturan maintainer.
- [ADR 0001: Tauri 2 untuk Klien Native](decisions/0001-tauri-native-client.md): keputusan framework yang diterima pemilik repo pada 3 Desember 2026.

## Riset dan Riwayat

- [Klien Muse Ringan dan Browser Cloud](research/muse-native-client-and-cloud-browser.md): sumber primer pemilihan framework, isolasi akun, dan batas eksekusi cloud; keputusan Tauri sudah diterima.
- [Perbandingan Chrome/Electron](research/muse-hub-vs-muse-multi-account-windows.md): snapshot baseline sebelum arah Tauri; rekomendasi lama bukan pekerjaan aktif.
- [Roadmap Historis Chrome](architecture/implementation-roadmap.md): fase dan hasil implementasi prototipe web; bukti sebelumnya tetap dipertahankan.
- [Baseline Validasi Chrome](research/workspace-orchestration-baseline.md): catatan/rencana pengujian browser lokal, bukan bukti runtime Tauri.

## Struktur Direktori

- `architecture/`: rancangan sistem dan spesifikasi teknis modul.
- `decisions/`: catatan keputusan arsitektur resmi (Architecture Decision Records / ADR).
- `research/`: catatan hasil riset teknis dan validasi alur kerja.
- `operations/`: panduan menjalankan klien dan pemeriksaan operasional.

## Referensi Eksplorasi Baseline

Referensi berikut berasal dari eksplorasi lama, bukan dependensi, jalur integrasi resmi Muse, atau persyaratan MVP Tauri:

- [MusangAPI / GemuseAPI](https://github.com/Gebang-Studio/MusangAPI): referensi gateway akun Muse.ai dan otomasi sesi.
- [rust-anything](https://github.com/erkamyaman/rust-anything): referensi struktur organisasi kode Rust.
- [OpenBot](https://github.com/nightly-labs/openbot): referensi workspace agent lokal dan pola interaksi melalui antarmuka; bukan basis kode atau dependensi Muse Hub.
- Google AI Studio: referensi platform riset eksternal dan eksperimen agen.

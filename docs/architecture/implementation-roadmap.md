# Roadmap Implementasi Muse Hub

**Status:** Fase 1 selesai; Fase 2 berikutnya. Fase dijalankan berurutan; setiap fase berakhir dengan kriteria yang bisa diperiksa sebelum scope berikutnya dimulai.

## Prinsip dan keputusan kerja

- Muse Hub adalah workspace orchestrator lokal. Pemilik tetap memberi instruksi langsung ke Muse; Hub mengelola profil browser, antrean tugas, catatan progres, dan review manual.
- Backend Rust (Axum/Tokio) menyajikan API dan frontend TypeScript (React/Vite) dari satu origin saat dipaketkan. SQLite menyimpan data lokal.
- Default jaringan adalah `127.0.0.1`; jangan bind ke LAN atau internet tanpa keputusan keamanan terpisah.
- Default data aplikasi dan profil Chrome berada di direktori data pengguna, bukan di repo, karena browser profile berisi sesi login. `.gitignore` tetap mengecualikan data lokal.
- Dashboard task dimulai sebagai daftar/tabel ringkas. Ini keputusan kerja awal yang mudah diubah sebelum UI berkembang.
- Muse Hub tidak mengambil alih browser lewat CDP, tidak mengirim instruksi ke Muse, dan tidak mengklaim telemetri VM. Status task adalah catatan manual atau laporan agen; status browser hanya liveness proses yang benar-benar dapat diperiksa.

## Fase 0 — Validasi asumsi operasional

**Tujuan:** mengurangi risiko integrasi browser sebelum memperluas fitur. Fase ini berjalan paralel dengan fondasi aplikasi bila hasilnya tidak mengubah desain inti.

- T0.1–T0.3: uji dua profil dan akun, isolasi sesi/profile lock, serta instalasi ekstensi di profil baru.
- T0.4: dokumentasikan pemblokiran navigasi Muse dengan membedakan percobaan awal yang diblokir dari refresh manual yang berhasil. Jangan menyimpulkan blokir permanen tanpa uji ulang yang terkontrol.
- T0.5: catat satu alur tugas attended dan batas observabilitasnya.
- T0.6: pastikan web surface yang dipakai dapat dibuka oleh agen.
- T0.7: uji apakah Muse dapat membuka dan menggunakan UI lokal Hub. Keputusan ini menentukan apakah task queue dapat diperbarui agen melalui browser.

**Keluaran:** `docs/research/workspace-orchestration-baseline.md` berisi status, bukti, dan batas tiap uji.

## Fase 1 — Fondasi aplikasi dan penyimpanan (selesai)

**Tujuan:** aplikasi lokal dapat berjalan end-to-end dengan UI, API, dan SQLite.

- Scaffold workspace Rust/Axum dan React/TypeScript/Vite.
- API health check dan API baca/tulis minimum untuk profil, task, serta review.
- Migrasi SQLite untuk `profiles`, `tasks`, dan `reviews`; foreign keys aktif dan data awal yang tidak mengandung akun/kredensial.
- Dalam mode development, Vite mem-proxy API ke backend. Untuk build, backend menyajikan aset statis dari origin yang sama.
- Database disimpan di direktori data pengguna dengan override konfigurasi yang jelas.

**Selesai jika:** backend dapat dimulai di loopback, migrasi berjalan, UI dimuat dari backend, dan pengguna dapat melihat serta menambahkan task yang tersimpan setelah restart.

**Hasil Fase 1:** Backend Axum/Tokio, tiga tabel SQLite dan migrasi, API health/profiles/tasks/reviews, serta UI task planner sudah tersedia. Frontend berhasil dibangun; endpoint API berhasil menerima dan membaca data pada database sementara; task yang ditambahkan dari UI tetap tampil setelah server direstart. Pemeriksaan `cargo check` dan `npm audit` berhasil tanpa masalah; database sementara pengujian dihapus.

## Fase 2 — Chrome Profile Manager

- Temukan atau minta lokasi executable Chrome secara eksplisit; jangan menebak path yang salah secara diam-diam.
- CRUD metadata profil dan direktori data terisolasi (`--user-data-dir`).
- Validasi path agar direktori profil tidak dihapus/ditimpa oleh aksi yang tidak diminta.
- Luncurkan Chrome tanpa `--remote-debugging-port`; pantau proses yang diluncurkan oleh Hub.
- UI membuat profil, meluncurkan profil, dan menampilkan status liveness.

**Selesai jika:** dua profil terpisah bisa dibuat dan diluncurkan, sesi tetap terisolasi, dan status aktif berasal dari proses yang terpantau.

## Fase 3 — Task Planner, Queue, dan Review Gate

- Lengkapi daftar task, filter/status, catatan progres, profil/surface terkait, dan tautan artefak.
- Catat sumber perubahan status (`manual`, `agent_reported`, `observed`) dan riwayat aktivitas.
- Tambahkan permintaan review, pratinjau konten, approve/reject, dan jejak audit.
- Validasi tugas tidak bisa ditandai `done` melalui keputusan review yang masih pending jika alur memerlukan persetujuan.

**Selesai jika:** alur `planned` sampai `done` dapat dicatat dan aksi yang memerlukan review memiliki keputusan serta catatan yang persisten.

## Fase 4 — Penggunaan attended dan penyempurnaan

- Hubungkan task dengan tautan cepat untuk membuka profil dan web surface terkait.
- Uji alur penuh bersama pemilik: rencana -> buka profil/surface -> Muse mengerjakan melalui chat -> catat hasil -> review manual.
- Sempurnakan onboarding, error states, backup/restore metadata, dan dokumentasi operasi berdasarkan hasil penggunaan.

**Selesai jika:** satu alur kerja nyata dapat dijalankan dan ditinjau dari Hub tanpa mengklaim kontrol atau observabilitas yang tidak tersedia.

## Fase 5 — Rilis lokal

- Sediakan build release untuk target OS yang dipakai, konfigurasi data directory, dan panduan instalasi/pembaruan.
- Periksa dependency dan lisensi, backup data lokal, serta perilaku upgrade migrasi.
- Dokumentasikan batasan yang tersisa dan prosedur pemulihan.

**Selesai jika:** build bersih dapat dijalankan pada mesin target dan data bertahan saat aplikasi diperbarui.

## Hal yang sengaja ditunda

- Akun Muse kedua sebagai syarat aplikasi; ini eksperimen validasi, bukan kebutuhan fondasi.
- Kontrol CDP/DOM, gateway API, konektor agen otomatis, task terjadwal, sinkronisasi cloud, multi-user, serta akses LAN/internet.
- Penghapusan otomatis direktori profil atau data pengguna.

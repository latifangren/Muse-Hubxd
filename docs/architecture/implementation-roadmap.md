# Arsip Roadmap Baseline Chrome

> **Rekam baseline Chrome:** Fase dan hasil di bawah mendeskripsikan prototipe Chrome sebelumnya, bukan bukti pemakaian nyata. Pemilik mengonfirmasi belum pernah deploy/login Muse. Pengembangan berikutnya mengikuti [Rencana Pengembangan Tauri](tauri-migration-plan.md) dan keputusan framework [ADR 0001](../decisions/0001-tauri-native-client.md). Shell Tauri satu akun sudah tersedia; lihat [validasi klien](../research/tauri-client-validation.md) untuk hasil build/runtime dan status login. Hasil pengujian baseline di bawah tetap dipertahankan.

**Status baseline saat dicatat:** implementasi Fase 1–3 selesai; sebagian verifikasi akun nyata belum dilakukan. Fase 4–5 dan langkah yang masih direncanakan di bawah adalah rencana lama yang tidak dilanjutkan sebagai gerbang Tauri. Pengembangan aktif memakai [MVP Tauri](mvp-plan.md) dan [rencana pengembangan](tauri-migration-plan.md), bukan kewajiban backup/restore atau setup Chrome di arsip ini.

## Prinsip dan keputusan kerja baseline (historis)

- Struktur kode mengikuti batas fitur dan tanggung jawab: handler API dipisah per resource; logika browser berada di modul profil; halaman frontend dan state lokalnya dikelompokkan per fitur; klien API, tipe, dan helper bersama tetap di `shared`. Entry point hanya merakit aplikasi dan navigasi. Tambahkan logika baru pada modul pemilik fitur, dan pindahkan ke shared hanya bila digunakan lintas fitur.

- Muse Hub adalah workspace orchestrator lokal. Pemilik tetap memberi instruksi langsung ke Muse; Hub mengelola profil browser, antrean tugas, catatan progres, dan review manual.
- Backend Rust (Axum/Tokio) menyajikan API dan frontend TypeScript (React/Vite) dari satu origin saat dipaketkan. SQLite menyimpan data lokal.
- Default jaringan adalah `127.0.0.1`; jangan bind ke LAN atau internet tanpa keputusan keamanan terpisah.
- Database dan workspace profil buatan Hub berada di direktori data pengguna, bukan di repo. Profil Chrome existing tetap berada di lokasi asalnya; Hub hanya menyimpan referensi path dan metadata profil. `.gitignore` tetap mengecualikan data lokal.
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

## Fase 2 — Chrome Profile Manager (implementasi selesai; uji profil existing dengan metadata sintetis)

- Temukan executable Chrome melalui lokasi standar OS atau `PATH`; `MUSE_HUB_CHROME_PATH` dapat mengaturnya secara eksplisit.
- Temukan root profil Chrome standar atau gunakan `MUSE_HUB_CHROME_USER_DATA_DIR`. Baca nama folder dari `Local State` → `profile.info_cache`; kandidat hanya ditampilkan bila foldernya ada langsung di bawah root tersebut.
- Buat, tampilkan, dan ubah metadata workspace managed di `MuseHub/profiles/<uuid>`. Hub tidak menyediakan aksi untuk menghapus data profil.
- Daftarkan profil existing dengan menyimpan referensi folder/root di lokasi asalnya. Hub tidak menyalin, memindahkan, atau menghapus data profil; Chrome tetap dapat memperbarui data sesi saat berjalan.
- Sebelum impor dan peluncuran, temukan ulang kandidat serta verifikasi root dan folder profil. Chrome dibuka dengan `--user-data-dir=<root>` dan `--profile-directory=<folder>` untuk existing, tanpa `--remote-debugging-port`.
- Status `active` hanya ditampilkan bila argumen proses cocok. Workspace managed yang tidak aktif ditampilkan `closed`; untuk existing yang tidak dapat diverifikasi ditampilkan `not_tracked`.
- UI mendukung penemuan, pendaftaran, pengubahan metadata, dan peluncuran profil existing, serta pembuatan dan peluncuran workspace managed.

**Hasil validasi:** UI menemukan dua profil dari `Local State` sintetis, satu profil berhasil didaftarkan melalui UI, dan keduanya tampil sebagai profil existing. Endpoint menolak duplikasi; peluncuran profil uji menggunakan root/folder terpilih dan tidak membuka port debugging. Profil existing setelah proses ditutup tampil `Not tracked` sesuai batas observabilitas. Database dan Chrome uji memakai direktori sementara.

**Batas validasi:** Belum diuji dengan akun Chrome/Muse nyata atau sesi login pengguna; uji synthetic hanya membuktikan penemuan metadata, pendaftaran, dan jalur peluncuran. Chrome dapat mengunci profil yang sedang dipakai proses lain. Pemasangan ekstensi Muse tetap manual per profil.

**Selesai jika:** managed profiles dapat dibuat/diluncurkan terpisah; profil existing dapat ditemukan, direferensikan tanpa menyalin data, dan diluncurkan dengan root serta folder yang benar; status UI membedakan proses aktif yang terverifikasi dari existing yang tidak terlacak.

## Fase 3 — Task Planner, Queue, dan Review Gate (implementasi selesai)

- Tambahkan pencarian dan filter task berdasarkan status/profil, pengaitan profil dan surface, serta pengeditan konteks, catatan progres, dan tautan artefak.
- Catat setiap pembuatan task, perubahan detail/status, serta keputusan review pada tabel aktivitas. Sumber status dibatasi ke `manual`, `agent_reported`, atau `observed`.
- Tambahkan permintaan review dengan pratinjau konten, approve/reject, catatan reviewer, waktu keputusan, dan daftar review yang masih menunggu.
- Satu task hanya boleh memiliki satu review pending. Permintaan review memindahkan task ke `awaiting_review`; keputusan review mengembalikannya ke `in_progress` bila task masih `awaiting_review` ([batas pada kode](../../backend/src/api/reviews.rs#L123-L128)).
- Backend menolak perubahan langsung ke `awaiting_review` tanpa permintaan review dan menolak `done` selama masih ada review pending.
- UI menyediakan pengubahan status task dan mengirimkan sumber status yang dipilih. Hub tidak mengeksekusi task atau aksi review secara otomatis.

**Hasil Fase 3:** Migrasi `0002_task_activity.sql`, API update task/status, activity log, dan keputusan review, serta UI queue/filter/editor/riwayat/Review Gate tersedia. `cargo check` dan `npm --prefix frontend run build` lulus tanpa warning. Smoke test pada database sementara membuktikan: permintaan review mengubah status menjadi `awaiting_review`; percobaan `done` saat pending ditolak HTTP 409; satu task tidak dapat membuat review pending kedua; keputusan approve maupun reject tersimpan beserta catatan dan mengembalikan task ke `in_progress`; setelah review diselesaikan, task dapat ditandai `done`. API/UI menampilkan activity log sesuai event; database sementara dibersihkan.

**Selesai jika:** alur `planned` ke `in_progress`, review pending, keputusan approve/reject, lalu `done` dapat dicatat; seluruhnya bertahan di SQLite; dan server menolak menandai task selesai jika ada review pending.


## Fase 4 — Penggunaan attended dan penyempurnaan (status saat baseline dihentikan)

- Aksi cepat pada detail task membuka profil terhubung dan dapat membuka web surface menggunakan profil itu. Tanpa profil terkait, surface dibuka di tab browser baru.
- Tampilan profil memperbarui status proses setiap tiga detik selama halaman aktif dan saat jendela Hub kembali terlihat. Status menjelaskan proses Chrome, bukan visibilitas jendelanya. Saat proses masih hidup, tombol membuka jendela Chrome baru.
- Berikutnya, uji alur penuh bersama pemilik: rencana -> buka profil/surface -> Muse mengerjakan melalui chat -> catat hasil -> review manual.
- Setelah uji tersebut, sempurnakan onboarding, error states, backup/restore metadata, dan dokumentasi operasi berdasarkan penggunaan nyata.

**Status:** Aksi cepat profil/surface, polling liveness, dan aksi membuka jendela baru saat proses aktif telah ditambahkan. Alur attended end-to-end, backup/restore metadata, dan penyempurnaan operasional belum diverifikasi.

**Selesai jika:** satu alur kerja nyata dapat dijalankan dan ditinjau dari Hub tanpa mengklaim kontrol atau observabilitas yang tidak tersedia.

## Fase 5 — Rilis lokal (rencana lama)

- Sediakan build release untuk target OS yang dipakai, konfigurasi data directory, dan panduan instalasi/pembaruan.
- Periksa dependency dan lisensi, backup data lokal, serta perilaku upgrade migrasi.
- Dokumentasikan batasan yang tersisa dan prosedur pemulihan.

**Selesai jika:** build bersih dapat dijalankan pada mesin target dan data bertahan saat aplikasi diperbarui.

## Hal yang sengaja ditunda pada baseline

- Akun Muse kedua sebagai syarat aplikasi; ini eksperimen validasi, bukan kebutuhan fondasi.
- Kontrol CDP/DOM, gateway API, konektor agen otomatis, task terjadwal, sinkronisasi cloud, multi-user, serta akses LAN/internet.
- Penghapusan otomatis direktori profil atau data pengguna.

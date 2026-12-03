# Rencana Pengembangan Klien Tauri

Target produk adalah klien multiakun Muse dengan sesi lokal terpisah; pekerjaan dijalankan oleh cloud Muse. Komponen dan batas produk dirangkum di [arsitektur/MVP aktif](mvp-plan.md). Dokumen ini menetapkan urutan pembuktiannya.

**Arah disepakati:** Tauri 2 untuk Windows/Linux ([ADR 0001](../decisions/0001-tauri-native-client.md)). **Koreksi ruang lingkup:** pemilik mengonfirmasi proyek belum pernah deploy atau login Muse nyata. Ini pengembangan prototipe; backup, kompatibilitas data pengguna lama, dan pemulihan versi lama bukan prasyarat pengiriman pertama. Skema SQLite dapat disesuaikan selama prototipe.

Shell Tauri satu akun kini tersedia di [`desktop/`](../../desktop/package.json); baseline Chrome tetap terpisah. [Roadmap lama](implementation-roadmap.md) merekam hasil sebelumnya, bukan bukti login Tauri. Tahap 1 telah lulus build debug Linux dan tampilan halaman login publik; login/chat, persistensi sesi terautentikasi, serta build/runtime Windows masih menunggu validasi ([bukti](../research/tauri-client-validation.md)). Tahap 2 dan seterusnya belum dikerjakan. **Kriteria hasil pertama: satu akun Muse dapat login dan sesinya bertahan setelah aplikasi direstart di Windows dan Linux.**

## 1. Buktikan satu akun

Shell awal memakai Tauri 2.13.0 dan membuka Muse sebagai webview eksternal tingkat atas dengan penyimpanan profil tetap ([kode](../../desktop/src-tauri/src/main.rs#L31-L68)). Belum ada dashboard, custom commands, plugin, atau berkas capability aplikasi; situs tidak diberi izin command native, tetapi penolakan IPC runtime belum diuji. Popup baru ditolak pada implementasi ini; kebutuhan login Muse terhadap popup belum dibuktikan. Login pertama/MFA dilakukan pemilik secara attended sesuai [panduan](../operations/tauri-first-login.md). **Lulus:** halaman dan chat bisa dipakai, lalu restart aplikasi mempertahankan akun yang sama pada kedua OS. Bila login/OAuth gagal, isolasi masalah sebelum menambah fitur ([riset kompatibilitas](../research/muse-native-client-and-cloud-browser.md#isolasi-akun-dan-hambatan-login)).

## 2. Pisahkan dua akun

Gunakan dua akun berbeda yang disediakan pemilik. Windows memakai UUID `profile_identifier` stabil per akun dengan direktori data bersama; periksa runtime WebView2 101+ dan tolak versi yang mengabaikan isolasi. Linux memakai `data_directory` berbeda per akun. **Lulus:** berpindah, restart, tutup/buka view, dan logout A tidak menukar atau mengeluarkan B. Bila akun kedua belum tersedia, status tahap ini terblokir; satu akun bukan bukti isolasi.

## 3. Buktikan browser cloud dan kelanjutan task

Uji tampilan/streaming VM termasuk WebRTC bila digunakan, takeover, login situs, popup, upload, dan download. Login sosial di VM berbeda dari login Muse pada klien. Serahkan task terbatas lewat chat, tutup klien/matikan PC, periksa artefak dan waktu hasil dari perangkat lain, lalu reconnect. **Lulus:** hasil dan sesi sesuai skenario yang dicatat. Pisahkan masalah penyedia dari shell; hasil ini bukan jaminan nonstop 24 jam. Dependensi lokal seperti Remotion/file tetap memerlukan ketersediaan; queue lokal bukan eksekutor cloud ([batas cloud](../research/muse-native-client-and-cloud-browser.md#yang-dipakai-ulang-dan-yang-berubah)).

## 4. Rapikan dashboard akun minimum

Pakai ulang React dan bagian Rust yang berguna. Backend baseline berupa [binary dengan modul internal](../../backend/src/main.rs#L1-L38), terpisah dari shell; integrasi tetap perlu disesuaikan, bukan kewajiban membawa Axum ke paket. Commands memanggil layanan, bukan SQL dari UI; hindari backend/database ganda. SQLite direncanakan menyimpan metadata akun dan planner opsional; shell pertama belum memakai SQLite, dan cookie/token tetap milik engine.

Dashboard cukup memilih akun serta membuka/menutup view sesuai kebutuhan. **Lulus:** sesi tetap setelah view ditutup, keadaan view lokal tidak diklaim sebagai login atau task cloud aktif, dan resource seluruh pohon proses tercatat saat idle, satu/dua view aktif, serta setelah ditutup. Menutup view berbeda dari menghapus akun/data. Planner, riwayat, dan review ditambahkan hanya setelah alur akun terbukti; review Hub tetap catatan lokal, bukan penahan aksi cloud.

## 5. Paket percobaan Windows/Linux

Paketkan aset dan dokumentasikan prasyarat runtime serta lokasi data prototipe. **Lulus:** instalasi percobaan, buka/tutup, restart, dan alur akun inti bekerja pada kedua OS. Tidak ada kewajiban konversi database/profil lama atau backup/restore sebelum pengiriman pertama. Pengukuran tambahan banyak view hanya dilakukan bila dibutuhkan; tidak menetapkan angka RAM tanpa bukti.

## Pemilik validasi dan batas pekerjaan

Agen implementasi menjalankan build/typecheck relevan dan pemeriksaan perilaku yang berubah. Agen validasi memeriksa runtime Linux saat GUI tersedia. Pemilik menangani Windows nyata, login/MFA/takeover, dan observasi perangkat lain. Build CI tidak membuktikan login; lingkungan/akun yang tidak tersedia diberi `BLOCKED`, bukan `PASS`.

Bukti dan status pemeriksaan ada di [validasi klien Tauri](../research/tauri-client-validation.md): klaim, penanggung jawab, input/versi, observasi, dan status tanpa rahasia. Kegagalan tahap inti diselesaikan sebelum tahap berikut. Token scraping, statistik tambahan, scheduling, autodispatch, dan konversi sesi Chrome ditunda. Kode shell tersedia; tahap login nyata belum dinyatakan lulus.

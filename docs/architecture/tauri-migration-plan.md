# Rencana Pengembangan Klien Tauri

Target produk adalah klien multiakun Muse dengan sesi lokal terpisah; pekerjaan dijalankan oleh cloud Muse. Komponen dan batas produk dirangkum di [arsitektur/MVP aktif](mvp-plan.md). Dokumen ini menetapkan urutan pembuktiannya.

**Arah disepakati:** Tauri 2 untuk Windows/Linux ([ADR 0001](../decisions/0001-tauri-native-client.md)). **Koreksi ruang lingkup:** pemilik mengonfirmasi proyek belum pernah deploy atau login Muse nyata. Ini pengembangan prototipe; backup, kompatibilitas data pengguna lama, dan pemulihan versi lama bukan prasyarat pengiriman pertama. Skema SQLite dapat disesuaikan selama prototipe.

Klien di [`desktop/`](../../desktop/package.json) memiliki dashboard lokal, metadata JSON, pengelolaan profil/jendela multiakun, dan popup terkait. Unit test, fixture native Linux, dashboard produksi, tampilan halaman login publik Muse, serta pembuatan `.deb` debug lulus. Build/packaging versi sebelumnya lulus CI Linux/Windows; instalasi paket, autentikasi/layanan Muse, serta runtime Windows belum terverifikasi. [Roadmap Chrome](implementation-roadmap.md) tetap historis. **Fungsi lokal yang diuji tanpa RDP terpisah dari kompatibilitas layanan Muse yang memerlukan akun nyata.** Rincian ada di [rekaman validasi](../research/tauri-client-validation.md).

## 1. Validasi fungsi lokal tanpa RDP

Implementasi Tauri 2.13.0 memaketkan dashboard statis tanpa React/Vite/Axum. **Lulus:** 13 test Rust default, 13 dengan fitur fixture, 16 UI, serta fixture native Xvfb/DBus. Operasi dashboard, isolasi cookie/localStorage setelah cold restart, popup/opener, penutupan kelompok, dan penolakan commands remote/popup teramati. Input sintetis dan terisolasi; hasil ini bukan login Muse. Perintah ada di [panduan](../operations/tauri-first-login.md).

## 2. Buktikan autentikasi Muse nyata

Pemilik login/MFA secara attended pada satu akun, memakai chat, menutup normal dan memulai ulang aplikasi, lalu memeriksa akun yang sama. Setelah itu gunakan dua akun berbeda: switch, logout A, dan restart tidak boleh menukar/mengeluarkan B. Windows memakai UUID `profile_identifier` stabil dalam direktori data bersama dan gate WebView2 101+; Linux memakai direktori berbeda per akun. **Lulus hanya dari observasi nyata pada kedua OS.** Popup native sudah dikelola, tetapi kebijakan OAuth embedded atau kebutuhan situs masih dapat menghalangi login. Kegagalan dicatat tanpa scraping token, perubahan user-agent sebagai jalan pintas, atau asumsi transfer cookie browser eksternal. Host/akun yang tidak tersedia tetap `BLOCKED`.

## 3. Buktikan browser cloud dan kelanjutan task

Uji tampilan/streaming VM termasuk WebRTC bila digunakan, takeover, login situs, popup, upload, dan download. Login sosial di VM berbeda dari login Muse pada klien. Serahkan task terbatas lewat chat, tutup klien/matikan PC, periksa artefak dan waktu hasil dari perangkat lain, lalu reconnect. **Lulus:** hasil dan sesi sesuai skenario yang dicatat. Pisahkan masalah penyedia dari shell; hasil ini bukan jaminan nonstop 24 jam. Dependensi lokal seperti Remotion/file tetap memerlukan ketersediaan; queue lokal bukan eksekutor cloud ([batas cloud](../research/muse-native-client-and-cloud-browser.md#yang-dipakai-ulang-dan-yang-berubah)).

## 4. Periksa lifecycle dan resource

Dashboard dan metadata JSON atomik/lock sudah diuji. Fixture membuktikan startup dashboard, pembukaan tanpa root ganda, operasi arsip/pulihkan, penutupan kelompok popup, serta X dashboard dengan akun/popup masih terbuka: dua peluncuran berakhir normal exit 0 dan lock dapat dipakai ulang. Commands remote/popup ditolak ACL native. Race queued-open saat shutdown dan arsip dengan popup aktif belum diuji khusus; jangan memperluas cakupan hasil ke semua interleaving.

Ukur seluruh pohon proses saat idle, satu/dua akun terbuka, dan setelah ditutup bila dibutuhkan untuk keputusan kapasitas; belum ada angka RAM terverifikasi. “Terbuka” hanya keadaan jendela, bukan login atau task cloud. Planner/riwayat/review serta React/Rust baseline boleh dipakai ulang nanti, tetapi tidak perlu diintegrasikan untuk membuktikan klien akun. Review Hub tetap metadata lokal, bukan penahan aksi cloud.

## 5. Paket percobaan Windows/Linux

**Lulus lokal Linux:** `.deb` debug produksi berhasil dibuat dan diperiksa dengan `dpkg-deb`; dashboard produksi tampil, menolak override fixture, dan ditutup normal exit 0. **Lulus CI versi sebelumnya:** Rust tests dan build paket release `.deb`/NSIS pada commit `f7ddd49`, sebagaimana dicatat pada rekaman validasi. **Belum diuji:** instalasi OS, runtime Windows, serta workflow baru yang menambahkan smoke installer. Binary fixture tidak didistribusikan sebagai klien produksi. Tidak ada kewajiban konversi profil lama atau backup/restore sebagai gerbang prototipe.

## Pemilik validasi dan batas pekerjaan

Agen implementasi menjalankan build dan pemeriksaan perilaku yang berubah. Agen validasi memeriksa runtime Linux melalui fixture Xvfb/DBus tanpa RDP. Pemilik menangani Windows nyata, login/MFA/takeover, dan observasi perangkat lain. Build CI tidak membuktikan login; lingkungan/akun yang tidak tersedia diberi `BLOCKED`, bukan `PASS`.

Bukti ada di [validasi klien Tauri](../research/tauri-client-validation.md), terpisah antara unit/fixture, build/package, dan layanan nyata. Pengembangan lokal dapat berlanjut tanpa menunggu RDP; jika login/cloud gagal nantinya, pisahkan masalah klien dari penyedia. Token scraping, statistik tambahan, scheduling, autodispatch, serta konversi sesi Chrome tetap ditunda. Hasil Linux lokal tidak berarti seluruh produk atau login nyata telah lulus.

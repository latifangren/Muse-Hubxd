# Baseline Validasi dan Riset Ruang Kerja (Tahap 0)

Dokumen ini mendokumentasikan rencana dan catatan pengujian praktis (Tahap 0) untuk memvalidasi asumsi operasional profil browser Chrome dan alur kerja agen sebelum implementasi backend Rust dan frontend TypeScript.

## Matriks Pengujian Tahap 0

| Kode Uji | Fokus Pengujian | Pertanyaan yang Ingin Dijawab | Status | Catatan dan Temuan |
| --- | --- | --- | --- | --- |
| **T0.1** | Dua Profil × Dua Akun Muse | Apakah ekstensi Muse dapat dipasang dan login di profil kedua, serta bergantian bekerja tanpa konflik sesi? | Direncanakan | Perlu verifikasi jendela profil aktif dan biaya peralihan antar-jendela. |
| **T0.2** | Isolasi Sesi & Profile Lock | Apakah sesi login (misalnya Facebook atau Google) terisolasi penuh pada `--user-data-dir` terpisah, dan bagaimana perilaku Chrome saat profil yang sama dibuka dua kali? | Direncanakan | Memastikan tidak ada session leak dan mengevaluasi penanganan lockfile browser. |
| **T0.3** | Instalasi Ekstensi Profil Baru | Bagaimana alur pemasangan ekstensi Muse di profil baru dan langkah mana yang membutuhkan interaksi manual? | Direncanakan | Menentukan apakah setup profil baru dapat dibuat semi-otomatis atau memerlukan panduan setup pengguna. |
| **T0.4** | Investigasi Blokir muse.ai di Profil Utama | Ekstensi atau aturan mana yang memicu error `ERR_BLOCKED_BY_CLIENT` di profil utama? | Terverifikasi | Terkonfirmasi: saat Muse diminta membuka `https://muse.ai` di Chrome, muncul error `chrome-error://chromewebdata/` dengan pesan "muse.ai is blocked - This page has been blocked by an extension (ERR_BLOCKED_BY_CLIENT)". Ini membuktikan agen tidak dapat mengakses domain internal muse.ai dari browser yang dikendalikannya. |
| **T0.5** | Baseline Tugas Attended | Bagaimana alur instruksi chat -> eksekusi browser -> Review Gate manual sebelum aksi berisiko? | Direncanakan | Mencatat secara jujur informasi yang teramati dan yang tidak teramati selama pengerjaan tugas. |
| **T0.6** | Sanity Check Web Surface | Apakah agen Muse dapat membuka dan melihat surface eksternal (`openbot.run/app`, Remotion lokal, Google AI Studio) di tab browser? | Direncanakan | Memposisikan alat luar sebagai surface web standar, bukan dependensi kode. |
| **T0.7** | Akses Web UI Lokal oleh Muse | Apakah agen Muse di Chrome dapat membuka `http://localhost:<port>` dan berinteraksi dengan antarmuka web lokal? | Direncanakan | Menentukan apakah antrean tugas di Muse Hub nantinya dapat dibaca dan diperbarui langsung oleh agen melalui browser. |

## Kesimpulan Sementara
Pengujian Tahap 0 difokuskan murni pada validasi mekanika browser lokal dan alur kerja attended bersama pemilik repo, tanpa membangun gateway API atau konektor otomatis yang belum terverifikasi.

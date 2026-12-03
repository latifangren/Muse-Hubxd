# Arsip Baseline Validasi Chrome (Tahap 0)

> **Ruang lingkup historis:** matriks di bawah adalah catatan/rencana prototipe Chrome sebelum arah Tauri. Status “Direncanakan” bukan pekerjaan aktif atau syarat pengiriman shell. Observasi navigasi Chrome tidak membuktikan login Muse nyata di Tauri. Acuan sekarang: [MVP Tauri](../architecture/mvp-plan.md), [rencana pengembangan](../architecture/tauri-migration-plan.md), dan [validasi klien](tauri-client-validation.md).

Dokumen ini mendokumentasikan rencana dan catatan pengujian praktis (Tahap 0) untuk memvalidasi asumsi operasional profil browser Chrome dan alur kerja agen sebelum implementasi backend Rust dan frontend TypeScript.

## Matriks Pengujian Tahap 0

| Kode Uji | Fokus Pengujian | Pertanyaan yang Ingin Dijawab | Status | Catatan dan Temuan |
| --- | --- | --- | --- | --- |
| **T0.1** | Dua Profil × Dua Akun Muse | Apakah ekstensi Muse dapat dipasang dan login di profil kedua, serta bergantian bekerja tanpa konflik sesi? | Direncanakan | Perlu verifikasi jendela profil aktif dan biaya peralihan antar-jendela. |
| **T0.2** | Isolasi Sesi & Profile Lock | Apakah sesi login (misalnya Facebook atau Google) terisolasi penuh pada `--user-data-dir` terpisah, dan bagaimana perilaku Chrome saat profil yang sama dibuka dua kali? | Direncanakan | Memastikan tidak ada session leak dan mengevaluasi penanganan lockfile browser. |
| **T0.3** | Instalasi Ekstensi Profil Baru | Bagaimana alur pemasangan ekstensi Muse di profil baru dan langkah mana yang membutuhkan interaksi manual? | Direncanakan | Menentukan apakah setup profil baru dapat dibuat semi-otomatis atau memerlukan panduan setup pengguna. |
| **T0.4** | Investigasi Blokir muse.ai di Profil Utama | Apa yang terjadi saat agen memulai navigasi ke muse.ai, dan apakah perilaku itu tetap terjadi setelah refresh manual? | Terverifikasi Sebagian | Saat Muse memulai navigasi ke `https://muse.ai`, Chrome menampilkan `ERR_BLOCKED_BY_CLIENT`. Owner kemudian me-refresh tab secara manual dan halaman termuat normal. Kode sumber ekstensi resmi Muse (`jnakhhjmpmoohbjgfccbccfoifnmbdjd`, v2.1.23) memang mendaftarkan rule `chrome.declarativeNetRequest` beraksi `BLOCK` untuk tab yang dikendalikan, dengan target yang mencakup `muse.ai`, `production.museai.com`, `museai.com`, `agent.meta.ai`, `hatch.meta.ai`, `hatch.club`, `hatch.ecto1.ai`, `mail.google.com`, serta URL port `:9222`. Hasil refresh menunjukkan blokir awal bukan bukti bahwa domain selalu tidak dapat diakses; cakupan dan pemicunya belum dipastikan. |
| **T0.5** | Baseline Tugas Attended | Bagaimana alur instruksi chat -> eksekusi browser -> Review Gate manual sebelum aksi berisiko? | Direncanakan | Mencatat secara jujur informasi yang teramati dan yang tidak teramati selama pengerjaan tugas. |
| **T0.6** | Sanity Check Web Surface | Apakah agen Muse dapat membuka dan melihat surface eksternal (`openbot.run/app`, Remotion lokal, Google AI Studio) di tab browser? | Direncanakan | Memposisikan alat luar sebagai surface web standar, bukan dependensi kode. |
| **T0.7** | Akses Web UI Lokal oleh Muse | Apakah agen Muse di Chrome dapat membuka `http://localhost:<port>` dan berinteraksi dengan antarmuka web lokal? | Direncanakan | Menentukan apakah antrean tugas di Muse Hub nantinya dapat dibaca dan diperbarui langsung oleh agen melalui browser. |

## Kesimpulan Saat Baseline Disusun
Pengujian Tahap 0 difokuskan murni pada validasi mekanika browser lokal dan alur kerja attended bersama pemilik repo, tanpa membangun gateway API atau konektor otomatis yang belum terverifikasi.

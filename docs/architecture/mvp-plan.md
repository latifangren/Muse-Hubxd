# Rencana Arsitektur Muse Hub

**Proposal arsitektur dan ruang lingkup sistem untuk ditinjau sebelum implementasi.**

| Parameter | Keterangan |
| --- | --- |
| **Status** | Draft diselaraskan (berdasarkan validasi operasional dan tinjauan teknis) |
| **Owner** | Pemilik repo |
| **Scope** | Workspace orchestrator, manajemen profil Chrome lokal, antrean tugas, dan review gate |
| **Related** | [Indeks dokumentasi](../README.md) |
| **Audience** | Pemilik repo dan kontributor awal |

---

## 1. Ringkasan Eksekutif

Muse Hub adalah aplikasi web self-hosted yang dirancang sebagai pusat manajemen ruang kerja (workspace orchestrator), pengelola profil browser Chrome lokal, dan antrean tugas terarah untuk agen Muse.ai. Pelaksana tugas utama adalah akun Muse.ai pengguna yang beroperasi di browser desktop melalui ekstensi Chrome resmi dan berinteraksi langsung melalui chat bersama pemilik repo.

Peran utama Muse Hub disederhanakan menjadi tiga pilar:
1. **Chrome Profile Manager:** Mengelola dan meluncurkan profil Chrome dengan direktori data terisolasi (`--user-data-dir`) untuk persona akun sosial (Facebook, Instagram) dan surface kerja/riset (Google AI Studio, Remotion, OpenBot web UI).
2. **Task Planner & Queue:** Menyediakan antarmuka lokal untuk merencanakan, mengantrekan, dan mencatat progres tugas yang didelegasikan pemilik ke Muse, lengkap dengan pencatatan URL surface dan artefak hasil.
3. **Review Gate:** Menyediakan titik verifikasi dan persetujuan manual pemilik sebelum aksi sensitif atau berdampak eksternal (misalnya mempublikasikan konten ke media sosial) dieksekusi.

Aplikasi dibangun sebagai satu binary mandiri dengan backend Rust (Axum, Tokio, SQLite) dan frontend web TypeScript (Vite, React, dan CSS) yang disajikan dari satu origin lokal.

---

## 2. Fakta Terverifikasi dan Batas Informasi

| Kategori | Hal yang Diketahui | Sumber dan Bukti |
| --- | --- | --- |
| Pengujian langsung alur kerja | Ekstensi Chrome Muse.ai mampu mengendalikan browser desktop pengguna secara live dan membuka tab GitHub, Facebook, serta Google AI Studio sesuai instruksi chat. | Pengujian langsung melalui alat browser pada tab Chrome aktif. |
| Lingkungan runtime Muse | Akun Muse.ai pengguna memiliki lingkungan runtime Linux dengan spesifikasi yang dilaporkan 2 core, 8GB RAM, dan 100GB disk. | Informasi pemilik repo; batasan lingkungan internal tidak dijadikan dependensi logika backend Muse Hub. |
| Sifat OpenBot dan tool eksternal | OpenBot berjalan pada PC lain pengguna (Ubuntu Server) dengan antarmuka web (`openbot.run/app`). Layanan seperti Remotion dan Google AI Studio juga dapat diakses via web. | Konfirmasi pemilik repo; seluruh layanan ini diposisikan sebagai web surface di Chrome yang dapat dibuka dan dioperasikan agen, bukan dependensi kode atau target interop MVP. |
| Pengabaian proxy eksternal | Port lokal seperti 18611 (plugin proxy pihak ketiga pengubah chat ke format OpenAI) dipastikan tidak relevan dan diabaikan dari arsitektur inti Muse Hub. | Konfirmasi pemilik repo; Muse Hub tidak membutuhkan API gateway atau reverse-engineered proxy. |
| Mode interaksi agen | Instruksi tugas diberikan oleh pemilik melalui obrolan chat dengan Muse, bukan melalui injeksi DOM sintetis atau perintah remote CDP otomatis dari Hub. | Keputusan operasional yang disepakati pemilik repo dan Muse. |
| Pengamatan observabilitas | Status proses browser yang dapat dipantau andal di tingkat sistem operasi adalah keberadaan PID dan liveness proses. Status tugas alur kerja dicatat berdasarkan laporan manusia atau agen, bukan telemetri otomatis yang dibuat-buat. | Prinsip observabilitas jujur hasil evaluasi teknis. |

---

## 3. Tujuan dan Bukan Tujuan

### Tujuan Sistem
- Mengelola direktori profil Chrome (`UserDataDir`) agar sesi login tiap akun (FB, IG, marketplace, AI Studio, GitHub) terisolasi penuh dan tidak saling menimpa cookie.
- Menyediakan antarmuka lokal untuk membuat profil, meluncurkan browser, dan memantau status hidup proses browser (PID).
- Menyediakan antarmuka Task Planner & Queue untuk menyusun rencana kerja, mencatat status tugas (planned, in-progress, awaiting-review, done, failed, cancelled), serta menyimpan catatan hasil dan tautan artefak.
- Menyediakan Review Gate untuk memberi persetujuan manual (approve/reject) sebelum aksi berisiko dijalankan di web surface.
- Memungkinkan Muse membuka dashboard Hub via web lokal (`http://localhost:<port>`) di Chrome untuk membaca antrean tugas atau memperbarui catatan progres secara langsung.
- Menyimpan seluruh konfigurasi profil, antrean tugas, dan riwayat persetujuan secara lokal di database SQLite.

### Bukan Tujuan Sistem
- Membangun gateway API atau reverse-engineered proxy OpenAI-compatible.
- Mengirimkan perintah klik atau ketik sintetis tanpa pengawasan langsung pemilik.
- Membuka port remote debugging Chrome (`--remote-debugging-port`) secara default yang berpotensi membuka kendali tanpa autentikasi.
- Mengakses telemetri internal atau log VM Muse di luar apa yang dapat diamati di browser dan sistem operasi lokal.
- Membangun arsitektur microservice terdistribusi yang rumit.

---

## 4. Pilihan Arsitektur Utama

> **Why & What: Satu Layanan Self-Hosted (Rust + TypeScript + SQLite)**
>
> **What:** Backend Rust mengelola proses Chrome lokal, melayani REST API, mengelola database SQLite, dan menyajikan aset statis frontend web dari satu port lokal.
>
> **Why:** Menjalankan satu binary lokal menyederhanakan instalasi di mesin pengguna, menghindari masalah CORS antar-layanan, dan memberikan akses native ke sistem operasi untuk manajemen proses Chrome.
>
> **Alternatif:** Memisahkan backend Rust dan frontend Node.js secara mandiri. Pilihan ini ditolak karena menambah kerumitan konfigurasi port dan dependensi ganda.
>
> **Fallback:** Frontend tetap dibangun sebagai aset statis standar (Vite dist) sehingga dapat dipisahkan jika di masa depan dibutuhkan arsitektur terpisah.

> **Why & What: Pemisahan Profil Browser Berbasis Direktori Lokal**
>
> **What:** Setiap persona atau peruntukan akun menggunakan direktori data terpisah melalui argumen `--user-data-dir` pada Chrome.
>
> **Why:** Menjamin isolasi penuh sesi login Facebook, Instagram, Google AI Studio, dan akun lainnya tanpa risiko konflik cookie atau logout massal.
>
> **Alternatif:** Menggunakan profile switcher bawaan Chrome dalam satu data-dir tunggal. Pilihan ini ditolak karena rentan bentrok proses (profile lock) dan sulit dikontrol secara terprogram.
>
> **Fallback:** Mendukung Chromium portabel jika instalasi Chrome default memiliki batasan kebijakan sistem.

> **Why & What: Pembedaan Status Tercatat vs Teramati**
>
> **What:** Model data tugas menyertakan atribut sumber status (`source: manual | observed`) untuk membedakan apakah perubahan status dicatat oleh manusia/agen atau terdeteksi oleh sistem liveness proses.
>
> **Why:** Menjaga kejujuran sistem agar dashboard tidak pernah memalsukan telemetri yang sebenarnya tidak didukung jalur resmi.
>
> **Alternatif:** Menampilkan status otomatis berdasarkan tebakan aktivitas jaringan. Pilihan ini ditolak karena menghasilkan informasi semu yang menyesatkan pengguna.

> **Why & What: Pengamanan Peluncuran Browser Tanpa Port Debugging Default**
>
> **What:** Profil Chrome diluncurkan tanpa membuka `--remote-debugging-port` secara default.
>
> **Why:** Menghilangkan risiko keamanan control-plane CDP tanpa autentikasi di mesin lokal, karena Muse Hub fokus pada manajemen profil dan task queue, bukan kontrol CDP jarak jauh.
>
> **Alternatif:** Membuka port debugging pada setiap profil. Pilihan ini ditolak demi keamanan dan kesederhanaan.
>
> **Fallback:** Parameter port debugging dapat diaktifkan opsional di masa depan hanya jika pengujian lanjutan membutuhkannya.

---

## 5. Komponen Inti Sistem

1. **Chrome Profile Manager**
   - Mengelola direktori data terpisah di bawah direktori data pengguna Muse Hub (`MuseHub/profiles/<uuid>`), dengan nama folder yang dibuat aplikasi.
   - Menyimpan metadata profil: nama, tujuan, path data, dan PID terakhir yang diamati. Direktori profil tidak dapat dihapus melalui Hub.
   - Menemukan Chrome melalui jalur instalasi standar atau `PATH`; pengguna dapat menetapkan executable dengan `MUSE_HUB_CHROME_PATH`.
   - Meluncurkan Chrome tanpa `--remote-debugging-port` dan menampilkan status berdasarkan PID serta argumen `--user-data-dir` yang cocok.

2. **Task Planner & Queue**
   - Menyusun daftar tugas terstruktur: judul, profil target, surface web/URL terkait, prioritas, dan catatan detail.
   - Mengelola alur status tugas: `planned` -> `in-progress` -> `awaiting-review` -> `done` (atau `failed` / `cancelled`).
   - Mencatat log aktivitas dan tautan artefak yang dihasilkan selama pengerjaan.

3. **Review Gate**
   - Antarmuka persetujuan untuk setiap aksi yang membutuhkan konfirmasi pemilik (misalnya: draf postingan media sosial, penghapusan data, atau eksekusi perintah penting).
   - Mencatat riwayat persetujuan: siapa yang menyetujui, catatan review, dan stempel waktu.

4. **Unified Workspace Dashboard**
   - Menyajikan kartu profil Chrome untuk peluncuran sekali klik.
   - Menampilkan papan antrean tugas dan panel review yang sedang menunggu tindakan.
   - Dapat diakses oleh pemilik repo maupun dibuka oleh Muse di Chrome lokal (`http://localhost:<port>`).

---

## 6. Model Data Inti (SQLite)

1. **Tabel `profiles`**
   - `id`: integer primary key.
   - `name`: nama unik profil (misal: "Social Media Manager", "AI Studio Research").
   - `data_dir_path`: path absolut direktori `--user-data-dir`.
   - `purpose`: catatan tujuan penggunaan profil.
   - `required_extensions`: daftar ekstensi yang wajib terpasang.
   - `last_known_pid`: PID proses terakhir untuk pengecekan liveness.
   - `created_at`, `updated_at`: stempel waktu.

2. **Tabel `tasks`**
   - `id`: integer primary key.
   - `title`: ringkasan tugas.
   - `profile_id`: relasi ke tabel `profiles` (opsional).
   - `target_surface_url`: URL web surface yang digunakan (misal link AI Studio atau media sosial).
   - `status`: enum status (`planned`, `in_progress`, `awaiting_review`, `done`, `failed`, `cancelled`).
   - `status_source`: penanda sumber perubahan (`manual`, `agent_reported`, `observed`).
   - `notes`: catatan instruksi dan konteks pengerjaan.
   - `artifact_url`: tautan ke artefak atau hasil kerja yang dibuat.
   - `created_at`, `updated_at`: stempel waktu.

3. **Tabel `reviews`**
   - `id`: integer primary key.
   - `task_id`: relasi ke tabel `tasks`.
   - `action_type`: jenis aksi yang membutuhkan review (misal: `publish_post`, `execute_command`).
   - `payload_preview`: ringkasan teks atau konten yang akan dieksekusi.
   - `status`: status persetujuan (`pending`, `approved`, `rejected`).
   - `reviewer_notes`: catatan masukan dari pemilik saat review.
   - `reviewed_at`, `created_at`: stempel waktu.

---

## 7. Tahapan Implementasi

Rencana fase operasional, hasil setiap fase, keputusan kerja awal, dan kriteria penyelesaian dipelihara di [Roadmap Implementasi](implementation-roadmap.md). Rincian validasi Tahap 0 di bawah ini menjadi matriks uji dan dicatat hasilnya di dokumen baseline.

### Tahap 0: Validasi Mekanika Profil dan Alur Kerja Attended
Tahap ini berupa program pengujian singkat (1-2 hari) untuk memastikan asumsi dasar di lapangan:
- **T0.1 — Dua Profil × Dua Akun Muse:** Pasang ekstensi Muse di profil kedua (profil terpisah), login dengan akun Muse kedua, dan verifikasi bahwa interaksi dapat berjalan bergantian tanpa konflik sesi.
- **T0.2 — Isolasi Sesi & Profile Lock Chrome:** Uji login akun media sosial berbeda di dua profil dengan `--user-data-dir` terpisah, sekaligus amati perilaku singleton Chrome jika profil yang sama dibuka dua kali.
- **T0.3 — Instalasi Ekstensi ke Profil Baru:** Dokumentasikan alur manual pemasangan ekstensi Muse di profil fresh untuk mengetahui langkah yang memerlukan interaksi pengguna.
- **T0.4 — Investigasi Blokir muse.ai di Profil Utama:** Identifikasi ekstensi penyebab error `ERR_BLOCKED_BY_CLIENT` di profil utama agar profil operasional Muse tidak terganggu.
- **T0.5 — Baseline Tugas Attended:** Lakukan satu siklus tugas nyata (Owner instruksi di chat -> Muse eksekusi di tab browser -> Review Gate oleh owner sebelum aksi sensitif -> catat observasi hasil).
- **T0.6 — Sanity Check Web Surface:** Buka `openbot.run/app`, Remotion lokal, dan Google AI Studio di tab Chrome untuk mengonfirmasi bahwa seluruhnya dapat diakses agen sebagai surface web standar.
- **T0.7 — Akses Web UI Lokal oleh Muse:** Uji kemampuan Muse membuka dan berinteraksi dengan antarmuka web lokal (`http://localhost:<port>`) guna memastikan apakah Muse dapat membaca dan memperbarui task queue secara langsung.
- **Keluaran:** Dokumen riset di `docs/research/workspace-orchestration-baseline.md`.

### Tahap 1: Fondasi Layanan dan Penyimpanan
- Inisialisasi backend Rust dengan Axum dan Tokio.
- Inisialisasi frontend TypeScript dengan Vite dan React.
- Setup database SQLite dengan migrasi untuk tabel `profiles`, `tasks`, dan `reviews`, beserta data contoh awal.
- Implementasikan server berkas statis agar Rust menyajikan build frontend dari satu origin lokal.
- **Selesai jika:** Layanan Rust berjalan di localhost, menyajikan dashboard frontend, dan sukses membaca serta menulis data profil/tugas ke SQLite.

### Tahap 2: Manajemen Profil Chrome
- Implementasikan fungsi Rust untuk membuat folder profil dan meluncurkan proses Chrome dengan argumen `--user-data-dir`.
- Tambahkan pelacakan proses liveness menggunakan PID untuk mendeteksi kapan jendela browser terbuka dan tertutup.
- Sediakan antarmuka dashboard untuk menambah profil, memilih direktori, dan tombol peluncur profil sekali klik.
- **Selesai jika:** Pengguna dapat membuat dua profil berbeda dari UI dan meluncurkannya secara independen dengan status aktif/non-aktif yang akurat.

### Tahap 3: Task Planner, Queue, dan Review Gate
- Bangun antarmuka kanban atau daftar tugas untuk merencanakan dan mengantrekan pekerjaan.
- Implementasikan panel Review Gate di frontend untuk persetujuan manual draf aksi.
- Sediakan endpoint REST yang mudah diakses (dan jika relevan dapat dibuka oleh Muse di browser lokal) untuk memperbarui status dan catatan tugas.
- **Selesai jika:** Siklus pencatatan tugas dari `planned` hingga `done` dan persetujuan aksi melalui Review Gate berfungsi penuh di UI.

### Tahap 4: Penyempurnaan Alur Kolaborasi
- Dukung pencatatan alur tugas berantai (misal riset di AI Studio, pengolahan bahan, dan draf publikasi).
- Sediakan integrasi tampilan tab atau tautan cepat ke web surface (OpenBot, Remotion, media sosial) langsung dari kartu tugas terkait.
- Uji alur kerja end-to-end secara attended bersama pemilik repo.

---

## 8. Keamanan dan Perlindungan Data

1. **Isolasi Kredensial Browser:**
   Sesi login (cookie, storage lokal, dan token) tetap tersimpan di dalam direktori profil Chrome lokal pengguna. Backend Muse Hub tidak membaca atau mengekspor cookie mentah secara langsung.
2. **Penyimpanan Lokal:**
   Seluruh data konfigurasi, antrean tugas, dan riwayat review tersimpan pada mesin lokal di database SQLite. Tidak ada pengiriman data ke server pihak ketiga di luar layanan resmi yang diakses pengguna.
3. **Penyaringan Log:**
   Sistem dilarang mencatat token rahasia, kunci API eksternal, atau informasi sesi pribadi ke dalam file log.
4. **Keamanan Jaringan Browser:**
   Chrome diluncurkan tanpa port debugging CDP terbuka secara default untuk mencegah potensi kendali tanpa autentikasi di jaringan lokal.

---

## 9. Kriteria Penerimaan MVP

- Pengguna dapat menjalankan satu aplikasi binary Muse Hub di mesin lokal.
- Pengguna dapat membuat dan membuka minimal dua profil Chrome terisolasi langsung dari dashboard Muse Hub.
- Status proses browser (aktif atau tidak aktif berdasarkan PID) tampil akurat di antarmuka.
- Pengguna dapat membuat antrean rencana tugas, memilih profil dan URL web surface terkait, serta memperbarui statusnya.
- Alur persetujuan aksi di Review Gate berfungsi untuk menyetujui atau menolak draf aksi.
- Riwayat tugas, status review, dan konfigurasi profil tersimpan secara persisten di database SQLite.

---

## 10. Pertanyaan Terbuka untuk Pemilik Repo

1. Di mana lokasi folder default yang paling nyaman di komputermu untuk menyimpan direktori profil Chrome (misalnya di dalam subfolder proyek `data/profiles/` atau di direktori pengguna `AppData/Local/MuseHub/`)?
2. Bagaimana preferensi tampilan utama untuk Task Planner: model papan kartu (kanban board) atau model daftar tabel terstruktur?
3. Untuk pengujian awal Tahap 0, apakah profil pengujian kedua ingin langsung menggunakan profil yang sudah ada (misal akun Google lain) atau membuat profil kosong baru?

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
1. **Chrome Profile Manager:** Mengelola profil Chrome buatan Hub dengan direktori data terisolasi (`--user-data-dir`) dan mendaftarkan profil Chrome existing di lokasi aslinya agar sesi login yang sudah ada tetap digunakan. Keduanya dapat dipakai untuk persona akun sosial (Facebook, Instagram) dan surface kerja/riset (Google AI Studio, Remotion, OpenBot web UI).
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
| Penemuan profil Chrome existing | Hub dapat membaca nama profil dari `Local State` Chrome dan mendaftarkan folder profil yang ditemukan tanpa menyalin atau menghapus datanya. Pengujian memakai metadata profil sintetis; sesi akun pengguna belum diuji melalui fitur impor. | Pemeriksaan API dan alur UI pada root Chrome sementara. |

---

## 3. Tujuan dan Bukan Tujuan

### Tujuan Sistem
- Menyediakan dua pilihan profil Chrome: membuat workspace terisolasi milik Hub, atau mendaftarkan profil existing di lokasi Chrome yang sudah dipakai agar sesi login tetap tersedia.
- Menyediakan antarmuka lokal untuk menemukan, mendaftarkan, meluncurkan, dan mengubah metadata profil; Hub tidak menyalin atau menghapus data profil existing.
- Memantau liveness proses Chrome. Untuk profil existing yang tidak dapat dicocokkan secara meyakinkan dari argumen proses, tampilkan `Not tracked` alih-alih menyatakan profil tertutup.
- Menyediakan antarmuka Task Planner & Queue untuk menyusun rencana kerja, mencatat status tugas (planned, in-progress, awaiting-review, done, failed, cancelled), serta menyimpan catatan hasil dan tautan artefak.
- Menyediakan Review Gate untuk memberi checkpoint persetujuan manual pemilik atas draf aksi (misalnya publikasi konten). Review Gate mencatat keputusan di Hub; ia tidak memblokir atau mengendalikan eksekusi pada situs eksternal.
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
> **What:** Hub mendukung workspace terisolasi di bawah direktori datanya sendiri dan profil Chrome existing di dalam root data Chrome pengguna. Profil existing diluncurkan dengan `--user-data-dir=<root>` serta `--profile-directory=<folder>`.
>
> **Why:** Memakai profil existing menjaga sesi yang sudah disimpan Chrome sehingga pengguna tidak perlu membuat sesi baru hanya untuk mendaftarkannya di Hub. Workspace terisolasi tetap tersedia untuk pemisahan tambahan. Pilihan ini tidak menjamin pemisahan identitas akun di sisi layanan web.
>
> **Alternatif:** Menyalin profil existing ke direktori terkelola. Pilihan ini ditolak karena menyalin sesi sensitif dan membuat status sesi salinan berbeda dari profil yang digunakan pengguna.
>
> **Batasan:** Chrome dapat mengunci profil saat sedang digunakan. Hub tidak menyalin, memindahkan, atau menghapus data existing; Chrome sendiri tetap dapat memperbarui file sesi ketika diluncurkan.

> **Why & What: Pembedaan Status Tercatat vs Teramati**
>
> **What:** Model data tugas menyertakan sumber status (`manual`, `agent_reported`, `observed`) untuk membedakan catatan pemilik, laporan agen, dan pengamatan sistem.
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
   - Membuat workspace terisolasi di bawah direktori data pengguna Muse Hub (`MuseHub/profiles/<uuid>`) atau mendaftarkan profil existing dari root data Chrome.
   - Membaca nama profil existing dari `Local State` (`profile.info_cache`) saja. Pengguna dapat mengatur root nonstandar dengan `MUSE_HUB_CHROME_USER_DATA_DIR`; root standar OS digunakan bila tidak ada override.
   - Menyimpan metadata sumber (`managed` atau `existing`), nama, tujuan, folder profil, root Chrome, path data, dan PID terakhir yang diamati. Hub tidak menyalin, memindahkan, atau menghapus data profil existing.
   - Menemukan Chrome melalui jalur instalasi standar atau `PATH`; pengguna dapat menetapkan executable dengan `MUSE_HUB_CHROME_PATH`.
   - Meluncurkan Chrome tanpa `--remote-debugging-port`. Workspace managed memakai `--user-data-dir`; profil existing memakai `--user-data-dir` root dan `--profile-directory` terpilih.
   - Menampilkan status `active` jika proses cocok dengan lokasi profil. Workspace managed dapat menunjukkan `closed`; profil existing menunjukkan `not_tracked` bila detail proses tidak cukup untuk memastikan status.
   - Membuka surface task dengan mengirim URL HTTP(S) ke profil terhubung, termasuk saat profil sudah berjalan.

2. **Task Planner & Queue**
   - Menyusun task terstruktur: judul, profil, surface web/URL terkait, catatan progres, dan tautan artefak.
   - Menggunakan status `planned`, `in_progress`, `awaiting_review`, `done`, `failed`, atau `cancelled`; sumber status dicatat sebagai `manual`, `agent_reported`, atau `observed`.
   - Mencatat log aktivitas. `awaiting_review` hanya dicapai melalui permintaan review; status `done` ditolak selama masih ada review pending.

3. **Review Gate**
   - Menyimpan status review, pratinjau, catatan keputusan, dan stempel waktu. Dalam MVP lokal satu pemilik, keputusan ini adalah catatan/checkpoint; Hub tidak dapat memaksa situs eksternal menunggu persetujuan.

4. **Unified Workspace Dashboard**
   - Menyajikan kartu profil Chrome untuk peluncuran sekali klik.
   - Menampilkan papan antrean tugas dan panel review yang sedang menunggu tindakan.
   - Detail task menyediakan aksi cepat untuk membuka profil dan surface yang terkait. Tanpa profil terkait, surface dibuka di tab baru.
   - UI lokal satu origin untuk task queue, status review, dan peluncuran profil. Akses atau interaksi langsung oleh Muse dari Chrome lokal belum diverifikasi dan termasuk pemeriksaan T0.7.

---

## 6. Model Data Inti (SQLite)

1. **Tabel `profiles`**
   - `id`: integer primary key.
   - `name`: nama tampilan profil (misal: "Social Media Manager", "AI Studio Research").
   - `storage_kind`: `managed` untuk workspace buatan Hub atau `existing` untuk profil Chrome di lokasi asalnya.
   - `data_dir_path`: path absolut direktori data managed atau folder profil existing yang didaftarkan.
   - `user_data_root_path`: root data Chrome untuk profil existing; kosong untuk managed.
   - `chrome_profile_directory`: nama folder Chrome seperti `Default` atau `Profile 1`.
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

4. **Tabel `task_activity`**
   - `id`, `task_id`, `activity_type`: identitas, task terkait, dan jenis event.
   - `from_status`, `to_status`: perubahan status jika event berkaitan dengan status.
   - `source`: asal status (`manual`, `agent_reported`, `observed`).
   - `details`, `created_at`: catatan event dan stempel waktu.

   Satu task hanya dapat memiliki satu review pending pada satu waktu; constraint SQLite menegakkan aturan ini.

---

## 7. Tahapan Implementasi

Rencana fase yang menjadi sumber kebenaran, termasuk hasil verifikasi dan kriteria selesai, ada di [Roadmap Implementasi](implementation-roadmap.md). Ringkasannya:

- **Fase 0 — Validasi operasional:** menguji isolasi profil, ekstensi Muse, akses web surface, serta batas alur attended. Sebagian pemeriksaan dua akun masih tertunda.
- **Fase 1 — Fondasi:** layanan Rust/Axum, UI React/TypeScript, API lokal, dan SQLite. Selesai.
- **Fase 2 — Chrome Profile Manager:** workspace terisolasi buatan Hub, penemuan/proses Chrome, dan pendaftaran profil existing. Implementasi pendaftaran profil existing sudah diuji dengan metadata sintetis; login akun pengguna dan persistensi sesinya belum diuji melalui alur impor.
- **Fase 3 — Task Planner dan Review Gate:** queue, activity log, edit task, dan keputusan review. Selesai.
- **Fase 4 — Penggunaan attended:** jalankan satu alur nyata bersama pemilik, lalu rapikan onboarding dan operasi berdasarkan hasilnya.
- **Fase 5 — Rilis lokal:** build target, panduan instalasi/pembaruan, dan pemulihan data.

Muse Hub tetap mencatat pekerjaan dan membuka browser profile/surface; pemilik memberi instruksi ke Muse melalui chat. Hub belum mengorkestrasi agen atau menjalankan rangkaian task otomatis.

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
5. **Batas API lokal:**
   API MVP belum memiliki autentikasi dan hanya aman untuk bind loopback (`127.0.0.1`). Jangan expose ke LAN atau internet; Review Gate tidak menjadi kontrol akses teknis pada situs eksternal.

---

## 9. Kriteria Penerimaan MVP

- Pengguna dapat menjalankan satu aplikasi binary Muse Hub di mesin lokal.
- Pengguna dapat membuat workspace Chrome terisolasi atau menemukan dan mendaftarkan profil existing dari dashboard tanpa menyalin datanya.
- Pengguna dapat membuka profil existing memakai root data dan folder profil Chrome yang sama.
- Status proses browser tidak melebih-lebihkan kepastian; profil existing dapat ditandai `Not tracked` jika proses tidak dapat dicocokkan.
- Pemilik dapat membuat task, mengaitkannya ke profil/surface, mengubah catatan, dan menyimpan tautan artefak.
- Pemilik dapat merekam sumber perubahan status, melihat activity log, dan meminta review dengan pratinjau konten.
- Pemilik dapat approve/reject review dengan catatan; semua keputusan tersimpan dengan waktu di SQLite.
- Backend menolak status `done` saat review task masih pending. Review Gate mencatat keputusan tetapi tidak mengontrol aksi di layanan web eksternal.

---

## 10. Validasi Operasional yang Masih Terbuka

1. Uji melalui UI/API memakai metadata profil sintetis berhasil menemukan dan mendaftarkan profil existing. Perlu uji attended dengan profil Chrome nyata untuk memastikan sesi login yang sudah ada dapat digunakan; Chrome juga dapat mengunci profil bila sedang dibuka.
2. Dapatkah Muse membaca dan memperbarui UI lokal Muse Hub dari browser? Sampai uji T0.7 dilakukan, perubahan status tetap dicatat oleh pemilik melalui UI.

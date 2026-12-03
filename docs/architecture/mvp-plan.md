# Arsitektur dan MVP Klien Tauri

**Arah aktif, 3 Desember 2026:** klien native ringan untuk mengelola beberapa akun Muse pada Windows/Linux, dengan sesi lokal persisten yang terpisah. Eksekusi pekerjaan berada di cloud VM Muse, bukan pada Chrome lokal yang diorkestrasi Hub. Tauri 2 telah diterima dalam [ADR 0001](../decisions/0001-tauri-native-client.md).

Proyek masih prototipe dan belum pernah deploy atau login Muse nyata menurut konfirmasi pemilik. Tidak ada kebutuhan migrasi data pengguna, kompatibilitas skema lama, atau backup/rollback sebagai gerbang pengiriman pertama. Rust, React, dan logika baseline dipakai ulang bila membantu; tidak perlu menulis ulang semuanya atau memasukkan seluruh baseline ke shell.

## Implementasi saat ini

| Bagian | Status dan batas |
| --- | --- |
| Klien native | [`desktop/`](../../desktop/package.json) memakai Tauri 2.13.0 dan dashboard HTML/CSS/JavaScript terpaket dari `desktop/ui`, tanpa bundler atau server frontend. |
| Akun lokal | Tambah/ubah nama/arsip/pulihkan; metadata JSON versi 1 ditulis atomik dan dilindungi lock selama proses hidup. Nama akun bukan kredensial atau bukti login. |
| Jendela/sesi | Dibuka sesuai permintaan, satu jendela utama per UUID; pembukaan ulang memfokuskan jendela. Popup terkait memakai profil dan kelompok akun yang sama. Persistensi autentikasi Muse belum terbukti. |
| Validasi | 13 test Rust default, 13 fixture, 16 UI, serta fixture native Linux lulus: isolasi storage, cold restart, popup/opener, shutdown normal, dan ACL remote. Dashboard produksi dan halaman login publik Muse tampil; `.deb` debug diperiksa lokal. Build/packaging versi sebelumnya lulus CI Linux/Windows; instalasi, autentikasi Muse, layanan cloud, dan runtime Windows belum terverifikasi. |
| Baseline web | Rust/Axum, React, SQLite, profil Chrome, planner, history, dan review tetap terpisah dan belum terintegrasi dengan dashboard native. |

Sumber: [entry point](../../desktop/src-tauri/src/main.rs), [metadata](../../desktop/src-tauri/src/accounts.rs), [jendela](../../desktop/src-tauri/src/windows.rs), dan [rekaman validasi](../research/tauri-client-validation.md). Operasi akun, lokasi data, serta pengujian tanpa RDP ada di [panduan penggunaan](../operations/tauri-first-login.md).

## Arsitektur target dan batas kepercayaan

- **Dashboard tepercaya:** aset lokal mengakses delapan commands pengelolaan akun/jendela. [Capability dashboard](../../desktop/src-tauri/capabilities/dashboard.json) hanya untuk window lokal `dashboard`; [AppManifest](../../desktop/src-tauri/build.rs) menetapkan permissions commands. [Guard](../../desktop/src-tauri/src/commands.rs) juga memeriksa label dan URL lokal. Percobaan commands dari fixture remote/popup ditolak ACL engine pada uji Linux; ini bukan bukti autentikasi Muse.
- **View Muse/popup remote:** webview eksternal tingkat atas tanpa izin command native dashboard. Navigasi produksi mengizinkan HTTPS, menolak origin aplikasi/IPC lokal serta skema file/data/javascript; `about:blank` hanya untuk bootstrap popup. HTTP loopback hanya tersedia pada mode fixture pengujian. Tidak ada plugin, scraping kredensial, atau injeksi otomasi ke situs Muse produksi.
- **Pemisahan akun:** Windows memakai `profile_identifier` UUID stabil berbeda per akun dalam direktori data bersama, dengan gate WebView2 101+. Linux memakai `data_directory` berbeda per akun. Profil default lama tetap memakai UUID `5b9e6a7f-2032-4d19-a86f-d32a6b4219c5` dan direktori Linux `profiles/default`; akun baru memakai `profiles/<uuid>`. Popup terkait mempertahankan opener dan profil akun; menutup induk menutup popup kelompok tersebut.
- **Data/lifecycle:** `accounts.json` berisi UUID, nama, dan flag arsip, bukan cookie/token; `accounts.lock` mencegah proses lain memakai metadata yang sama. Data rusak/skema tidak didukung menghasilkan error, bukan reset otomatis. Arsip menutup jendela dan menyembunyikan akun tanpa menghapus profil; restore tidak otomatis membuka akun. Startup hanya membuka dashboard; X dashboard menutup kelompok akun/popup sebelum dashboard dan proses berakhir. Alur shutdown dengan kelompok terbuka lulus fixture; race queued-open saat shutdown dan arsip dengan popup aktif belum diuji khusus. SQLite baseline tidak dipakai klien ini; `profiles`/`tasks.profile_id` lama tetap profil Chrome ([skema](../../migrations/0001_initial.sql)).
- **Cloud Muse:** sesi Muse lokal, profil Chrome lama, dan login sosial di browser VM adalah tiga tempat berbeda. Tidak ada pemindahan cookie otomatis. Task harus sudah diserahkan melalui chat Muse agar manfaat kerja cloud berlaku; dependensi lokal/`localhost` tetap harus tersedia atau dapat dijangkau dari cloud. Queue SQLite bukan eksekutor atau scheduler cloud.
- **Status/review:** view terbuka atau proses hidup tidak membuktikan login atau job cloud aktif. Status autentikasi/hasil memerlukan konfirmasi pengguna atau bukti penyedia yang didukung. Review Hub hanya catatan lokal dan guard status, bukan penahan aksi cloud atau pengganti persetujuan Sentinel Muse.

Rincian sumber penyedia, kebijakan OAuth embedded, dan batas klaim ada pada [riset klien/cloud](../research/muse-native-client-and-cloud-browser.md). Tidak ada jaminan RAM tertentu, pekerjaan nonstop, atau persistensi sosial setelah reset VM.

## Ruang lingkup MVP aktif

Penerimaan dibagi antara fungsi lokal yang dapat diuji headless dan layanan eksternal yang memerlukan akun nyata ([rencana pengembangan](tauri-migration-plan.md)):

1. Metadata, operasi dashboard, isolasi cookie/localStorage fixture, cold restart, popup/opener/cleanup, serta penolakan IPC remote diuji pada native webview dengan Xvfb/DBus. Test fixture bukan bukti autentikasi Muse.
2. Login Muse/MFA dan chat, persistensi sesi nyata, logout/switch dua akun, serta alur OAuth/popup penyedia dibuktikan terpisah pada Windows/Linux. Build CI saja tidak membuktikannya.
3. Browser VM/takeover, upload/download, dan kelanjutan task cloud saat PC mati memerlukan akun nyata; tidak disimulasikan sebagai hasil layanan Muse.
4. `.deb` debug Linux telah dibuat dan diperiksa. Build paket release Linux/Windows versi sebelumnya lulus CI; instalasi serta runtime Windows belum diuji. Hasil setiap checkout dipisahkan pada rekaman validasi. Pengukuran resource seluruh pohon proses belum tersedia; jangan menarik angka RAM dari ukuran paket.

Pengembangan lokal tidak memerlukan RDP; pengguna akhir tetap membutuhkan GUI untuk memakai klien dan login. Popup native sudah dikelola, tetapi keberhasilan alur OAuth Muse belum terbukti. DOM autosubmit, API privat, token scraping, scheduling/autodispatch, konversi profil lama, dan statistik tambahan tetap di luar MVP. Planner/history/review baseline belum diintegrasikan.

## Arsip rancangan Chrome

**Bagian berikut mempertahankan rancangan baseline sebelum arah Tauri diterima.** Tujuan, fase, klaim pengujian, dan pemeriksaan terbukanya bersifat historis, bukan persyaratan MVP aktif. Catatan observasi lama tidak membuktikan login Muse nyata pada shell Tauri. Hasil baseline tersimpan di [roadmap historis](implementation-roadmap.md) dan [matriks Chrome](../research/workspace-orchestration-baseline.md).

### 1. Ringkasan Eksekutif

Muse Hub adalah aplikasi web self-hosted yang dirancang sebagai pusat manajemen ruang kerja (workspace orchestrator), pengelola profil browser Chrome lokal, dan antrean tugas terarah untuk agen Muse.ai. Pelaksana tugas utama adalah akun Muse.ai pengguna yang beroperasi di browser desktop melalui ekstensi Chrome resmi dan berinteraksi langsung melalui chat bersama pemilik repo.

Peran utama Muse Hub disederhanakan menjadi tiga pilar:
1. **Chrome Profile Manager:** Mengelola profil Chrome buatan Hub dengan direktori data terisolasi (`--user-data-dir`) dan mendaftarkan profil Chrome existing di lokasi aslinya agar sesi login yang sudah ada tetap digunakan. Keduanya dapat dipakai untuk persona akun sosial (Facebook, Instagram) dan surface kerja/riset (Google AI Studio, Remotion, OpenBot web UI).
2. **Task Planner & Queue:** Menyediakan antarmuka lokal untuk merencanakan, mengantrekan, dan mencatat progres tugas yang didelegasikan pemilik ke Muse, lengkap dengan pencatatan URL surface dan artefak hasil.
3. **Review Gate:** Merencanakan checkpoint verifikasi manual sebelum aksi sensitif (misalnya publikasi konten). Implementasi baseline hanya mencatat persetujuan dan menjaga status lokal, bukan menahan eksekusi di situs eksternal.

Rancangan baseline menargetkan satu binary mandiri dengan backend Rust (Axum, Tokio, SQLite) dan frontend web TypeScript (Vite, React, dan CSS) pada satu origin lokal. Implementasinya masih membaca aset dari `frontend/dist`, bukan menanamkannya dalam binary ([server baseline](../../backend/src/main.rs#L29-L31)).

---

### 2. Fakta Terverifikasi dan Batas Informasi (catatan saat disusun)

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

### 3. Tujuan dan Bukan Tujuan

#### Tujuan Sistem
- Menyediakan dua pilihan profil Chrome: membuat workspace terisolasi milik Hub, atau mendaftarkan profil existing di lokasi Chrome yang sudah dipakai agar sesi login tetap tersedia.
- Menyediakan antarmuka lokal untuk menemukan, mendaftarkan, meluncurkan, dan mengubah metadata profil; Hub tidak menyalin atau menghapus data profil existing.
- Memantau liveness proses Chrome. Untuk profil existing yang tidak dapat dicocokkan secara meyakinkan dari argumen proses, tampilkan `Not tracked` alih-alih menyatakan profil tertutup.
- Menyediakan antarmuka Task Planner & Queue untuk menyusun rencana kerja, mencatat status tugas (planned, in-progress, awaiting-review, done, failed, cancelled), serta menyimpan catatan hasil dan tautan artefak.
- Menyediakan Review Gate untuk memberi checkpoint persetujuan manual pemilik atas draf aksi (misalnya publikasi konten). Review Gate mencatat keputusan di Hub; ia tidak memblokir atau mengendalikan eksekusi pada situs eksternal.
- Memungkinkan Muse membuka dashboard Hub via web lokal (`http://localhost:<port>`) di Chrome untuk membaca antrean tugas atau memperbarui catatan progres secara langsung.
- Menyimpan seluruh konfigurasi profil, antrean tugas, dan riwayat persetujuan secara lokal di database SQLite.

#### Bukan Tujuan Sistem
- Membangun gateway API atau reverse-engineered proxy OpenAI-compatible.
- Mengirimkan perintah klik atau ketik sintetis tanpa pengawasan langsung pemilik.
- Membuka port remote debugging Chrome (`--remote-debugging-port`) secara default yang berpotensi membuka kendali tanpa autentikasi.
- Mengakses telemetri internal atau log VM Muse di luar apa yang dapat diamati di browser dan sistem operasi lokal.
- Membangun arsitektur microservice terdistribusi yang rumit.

---

### 4. Pilihan Arsitektur Utama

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

### 5. Komponen Inti Sistem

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
    - Mencatat log aktivitas. `awaiting_review` hanya dicapai melalui permintaan review; status `done` ditolak selama masih ada review pending. Keputusan review mengembalikan task ke `in_progress` hanya jika statusnya masih `awaiting_review` ([kode](../../backend/src/api/reviews.rs#L123-L128)).

3. **Review Gate**
   - Menyimpan status review, pratinjau, catatan keputusan, dan stempel waktu. Dalam MVP lokal satu pemilik, keputusan ini adalah catatan/checkpoint; Hub tidak dapat memaksa situs eksternal menunggu persetujuan.

4. **Unified Workspace Dashboard**
   - Menyajikan kartu profil Chrome untuk peluncuran sekali klik.
   - Menampilkan papan antrean tugas dan panel review yang sedang menunggu tindakan.
   - Detail task menyediakan aksi cepat untuk membuka profil dan surface yang terkait. Tanpa profil terkait, surface dibuka di tab baru.
   - UI lokal satu origin untuk task queue, status review, dan peluncuran profil. Akses atau interaksi langsung oleh Muse dari Chrome lokal belum diverifikasi dan termasuk pemeriksaan T0.7.

---

### 6. Model Data Inti (SQLite)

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

### 7. Tahapan Implementasi

Rencana fase Chrome dan hasil yang dicatat saat itu ada di [Roadmap Historis](implementation-roadmap.md). Ringkasan berikut tidak menjadi acuan pengembangan Tauri:

- **Fase 0 — Validasi operasional:** menguji isolasi profil, ekstensi Muse, akses web surface, serta batas alur attended. Sebagian pemeriksaan dua akun masih tertunda.
- **Fase 1 — Fondasi:** layanan Rust/Axum, UI React/TypeScript, API lokal, dan SQLite. Selesai.
- **Fase 2 — Chrome Profile Manager:** workspace terisolasi buatan Hub, penemuan/proses Chrome, dan pendaftaran profil existing. Implementasi pendaftaran profil existing sudah diuji dengan metadata sintetis; login akun pengguna dan persistensi sesinya belum diuji melalui alur impor.
- **Fase 3 — Task Planner dan Review Gate:** queue, activity log, edit task, dan keputusan review. Selesai.
- **Fase 4 — Penggunaan attended:** jalankan satu alur nyata bersama pemilik, lalu rapikan onboarding dan operasi berdasarkan hasilnya.
- **Fase 5 — Rilis lokal:** build target, panduan instalasi/pembaruan, dan pemulihan data.

Muse Hub tetap mencatat pekerjaan dan membuka browser profile/surface; pemilik memberi instruksi ke Muse melalui chat. Hub belum mengorkestrasi agen atau menjalankan rangkaian task otomatis.

---

### 8. Keamanan dan Perlindungan Data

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

### 9. Kriteria Penerimaan MVP Chrome

- Pengguna dapat menjalankan satu aplikasi binary Muse Hub di mesin lokal.
- Pengguna dapat membuat workspace Chrome terisolasi atau menemukan dan mendaftarkan profil existing dari dashboard tanpa menyalin datanya.
- Pengguna dapat membuka profil existing memakai root data dan folder profil Chrome yang sama.
- Status proses browser tidak melebih-lebihkan kepastian; profil existing dapat ditandai `Not tracked` jika proses tidak dapat dicocokkan.
- Pemilik dapat membuat task, mengaitkannya ke profil/surface, mengubah catatan, dan menyimpan tautan artefak.
- Pemilik dapat merekam sumber perubahan status, melihat activity log, dan meminta review dengan pratinjau konten.
- Pemilik dapat approve/reject review dengan catatan; semua keputusan tersimpan dengan waktu di SQLite.
- Backend menolak status `done` saat review task masih pending. Review Gate mencatat keputusan tetapi tidak mengontrol aksi di layanan web eksternal.

---

### 10. Validasi Operasional Chrome yang Belum Selesai Saat Itu

1. Uji melalui UI/API memakai metadata profil sintetis berhasil menemukan dan mendaftarkan profil existing. Perlu uji attended dengan profil Chrome nyata untuk memastikan sesi login yang sudah ada dapat digunakan; Chrome juga dapat mengunci profil bila sedang dibuka.
2. Dapatkah Muse membaca dan memperbarui UI lokal Muse Hub dari browser? Sampai uji T0.7 dilakukan, perubahan status tetap dicatat oleh pemilik melalui UI.

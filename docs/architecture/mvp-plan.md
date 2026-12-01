# Rencana Arsitektur Muse Hub

**Proposal arsitektur dan ruang lingkup sistem untuk ditinjau sebelum implementasi.**

| Parameter | Keterangan |
| --- | --- |
| **Status** | Draft (menunggu tinjauan pemilik repo) |
| **Owner** | Pemilik repo |
| **Scope** | Mission control multi-agent, manajemen profil Chrome, dan orkestrasi task |
| **Related** | [Indeks dokumentasi](../README.md) |
| **Audience** | Pemilik repo dan kontributor awal |

---

## 1. Ringkasan Eksekutif

Muse Hub adalah aplikasi web self-hosted yang dirancang sebagai pusat kendali (mission control) untuk mengelola agen Muse.ai dan profil browser Chrome lokal. Menurut informasi pemilik repo, akun Muse.ai yang digunakan memiliki lingkungan runtime Linux tersendiri (2 vCPU, 8GB RAM, 100GB disk) serta akses kendali ke browser desktop melalui ekstensi Chrome.

Peran utama Muse Hub adalah:
1. Mengelola beberapa profil Chrome terisolasi untuk persona akun sosial (Facebook, Instagram, dan platform lain) serta akun riset (Google AI Studio, GitHub).
2. Mendistribusikan instruksi kerja ke beberapa agen Muse secara paralel atau berantai.
3. Memfasilitasi kolaborasi lintas model dan platform, misalnya mengambil hasil riset dari Google AI Studio lalu memproses atau memvalidasinya di VM Linux Muse.
4. Memantau status eksekusi task, utilisasi VM, dan aktivitas tab browser dari satu antarmuka terpadu.

Fondasi teknis yang diusulkan adalah backend Rust untuk performa dan keandalan manajemen proses lokal, serta frontend TypeScript untuk antarmuka interaktif.

---

## 2. Fakta Terverifikasi dan Batas Informasi

| Kategori | Hal yang Diketahui | Sumber dan Bukti |
| --- | --- | --- |
| Pengujian langsung | Ekstensi Chrome Muse.ai mampu mengendalikan browser desktop pengguna secara live dan membuka tab GitHub, Facebook, serta Google AI Studio sesuai instruksi obrolan. | Pengujian langsung melalui alat browser pada tab Chrome aktif. |
| Lingkungan runtime Muse | Akun Muse.ai pengguna memiliki lingkungan VM Linux dengan spesifikasi yang dilaporkan 2 core, 8GB RAM, dan 100GB disk. | Pengamatan dan informasi dari pemilik repo; batas dan ketersediaan lingkungan belum diverifikasi secara independen. |
| OpenBot sebagai referensi | OpenBot berjalan pada PC lain pengguna yang memakai Ubuntu Server. Pemilik repo menyatakan OpenBot dan Muse dapat dibuka dan dikendalikan melalui tab Chrome; OpenBot mungkin dapat memakai MCP browser use untuk mengakses Muse jika dipasang. | Informasi pemilik repo; alur dua arah dan dukungan MCP tersebut masih perlu diuji. OpenBot hanya referensi, bukan dependensi atau basis kode Muse Hub. |
| Layanan proxy eksternal | Layanan jembatan OpenAI-compatible seperti plugin proxy atau gateway pengubah format diabaikan dari arsitektur inti Muse Hub. | Arahan pemilik repo; Muse Hub fokus pada orkestrasi profil browser dan alur kerja agen. |
| Keputusan pemilik repo | Backend menggunakan Rust, frontend menggunakan TypeScript, aplikasi self-hosted dibangun mandiri, dan browser Chrome menjadi bagian inti alur kerja. | Arahan pemilik repo dalam sesi diskusi. |
| Proposal sistem | Membangun manajemen profil Chrome, orkestrasi task, antrean tugas, dan dashboard pemantauan. | Rekomendasi rancangan untuk ditinjau. |

Muse Hub tidak bergantung pada API gateway atau proxy reverse-engineered eksternal. Agen utama (Muse.ai) beroperasi langsung di browser pengguna lewat ekstensi resmi, sehingga interaksi berpusat pada penyiapan profil browser dan pencatatan task.

---

## 3. Tujuan dan Bukan Tujuan

### Tujuan Sistem
- Mengelola direktori profil Chrome (`UserDataDir`) agar sesi login tiap akun (FB, IG, marketplace, AI Studio) terisolasi dan tidak saling menimpa cookie.
- Menyediakan antarmuka terpadu untuk meluncurkan profil Chrome dengan parameter dan ekstensi yang sesuai.
- Mengorkestrasi task untuk agen Muse, dengan interaksi melalui browser sebagai salah satu jalur yang akan divalidasi.
- Memantau status task yang diketahui Muse Hub dan tab browser terkait; akses ke log VM agen bergantung pada kemampuan konektor yang nantinya tervalidasi.
- Mendukung orkestrasi alur lintas platform (contoh: riset di AI Studio, eksekusi kode di VM Muse, posting hasil ke media sosial).
- Menyimpan konfigurasi profil, catatan task, dan riwayat aktivitas secara lokal di database SQLite.

### Bukan Tujuan Sistem
- Menggantikan ekstensi resmi Muse.ai dengan otomasi headless tanpa browser.
- Melewati sistem autentikasi atau melanggar ketentuan layanan platform pihak ketiga.
- Menyediakan bot spam otomatis yang berjalan tanpa kendali dan persetujuan pengguna.
- Membangun arsitektur microservice terdistribusi rumit di tahap awal.

---

## 4. Pilihan Arsitektur Utama

> **Why & What: Satu Layanan Self-Hosted (Rust + TypeScript)**
>
> **What:** Backend Rust mengelola proses Chrome lokal, database SQLite, dan gateway komunikasi agen, sekaligus menyajikan aset frontend web dari satu origin.
>
> **Why:** Menjalankan satu proses binary menyederhanakan instalasi lokal di mesin pengguna, menghindari kendala CORS antar-layanan, dan memberikan akses native ke sistem operasi untuk manajemen proses Chrome.
>
> **Alternatif:** Memisahkan backend Rust dan frontend Node.js secara mandiri. Pilihan ini ditolak karena menambah overhead konfigurasi port dan dependensi runtime ganda.
>
> **Fallback:** Frontend tetap dibangun sebagai aset statis standar sehingga dapat dipisahkan jika di masa depan diperlukan deployment terdistribusi.

> **Why & What: Pemisahan Profil Browser Berbasis Direktori Lokal**
>
> **What:** Setiap persona atau akun menggunakan direktori data terpisah via argumen `--user-data-dir` pada Chrome.
>
> **Why:** Menjamin isolasi penuh sesi login Facebook, Instagram, Google AI Studio, dan GitHub tanpa risiko konflik sesi atau logout massal.
>
> **Alternatif:** Menggunakan profile switcher bawaan Chrome dalam satu data-dir. Pilihan ini lebih rentan terhadap bentrok proses dan sulit dikontrol secara terprogram melalui flag command line.
>
> **Fallback:** Menggunakan instance Chromium portabel jika instalasi Chrome utama memiliki restriksi sistem.

---

## 5. Komponen Inti Sistem

1. **Chrome Profile Manager**
   - Bertanggung jawab membuat, mencatat, dan meluncurkan profil Chrome dengan direktori data tersendiri.
   - Mengatur parameter peluncuran seperti port debugging lokal dan direktori ekstensi jika diperlukan.
   - Memantau status proses browser (apakah aktif, berhenti, atau mengalami kegagalan).

2. **Agent Task Orchestrator**
   - Mengelola task dan adapter per jenis agen atau antarmuka yang benar-benar tersedia.
   - Untuk Muse, mengevaluasi interaksi melalui UI browser yang dikendalikan pengguna.
   - Memperlakukan OpenBot sebagai agen eksternal yang mungkin diakses melalui UI browser; dukungan MCP browser use di OpenBot dan koordinasi dua arah belum diverifikasi.
   - Mengumpulkan hasil yang terlihat atau dapat diterima melalui jalur tervalidasi. Tidak mengasumsikan API OpenBot atau akses ke log VM.

3. **Task & Collaboration Pipeline**
   - Mengatur urutan eksekusi tugas multi-langkah (misal: tahap 1 riset materi di Google AI Studio, tahap 2 olah script di VM Muse, tahap 3 review hasil sebelum posting).
   - Menyediakan mekanisme verifikasi pengguna sebelum aksi sensitif dijalankan di media sosial.

4. **Unified Monitoring Dashboard**
   - Menampilkan status langsung semua profil Chrome dan agen yang terhubung.
   - Menampilkan streaming log dan progres task melalui Server-Sent Events (SSE) atau WebSocket.
   - Menyediakan antarmuka chat langsung ke agen untuk instruksi ad-hoc.

---

## 6. Struktur Repositori

```text
backend/
  src/
    api/              handler rute HTTP dan streaming SSE
    browser/          manajemen proses dan profil Chrome
    agents/           konektor dan dispatcher akun Muse
    pipeline/         orkestrasi task dan alur kolaborasi
    storage/          model database SQLite dan repositori data
frontend/
  src/
    components/       komponen UI (kartu profil, monitor task, log viewer)
    views/            halaman utama (dashboard, profil, task pipeline, settings)
    services/         klien API HTTP dan streaming event
docs/
  architecture/       rencana dan spesifikasi sistem
  decisions/          catatan keputusan arsitektur (ADR)
  research/           catatan analisis teknis dan pengujian
  operations/         panduan setup lingkungan dan profil
migrations/           skema database lokal
```

---

## 7. Tahapan Implementasi

### Tahap 0: Validasi Alur Browser dan Batas Agen
- Dokumentasikan alur yang sudah dicoba untuk membuka dan mengendalikan UI Muse melalui Chrome.
- Uji apakah OpenBot pada Ubuntu Server dapat membuka atau mengendalikan UI Muse memakai MCP browser use, jika MCP tersebut dipasang dan dikonfigurasi.
- Uji arah sebaliknya: apakah agen Muse dapat menyelesaikan task terbatas melalui UI OpenBot di tab Chrome.
- Catat batas observabilitas, kebutuhan sesi login, dan konfirmasi pengguna untuk aksi berdampak.
- Jangan mengandalkan API pihak ketiga atau proxy reverse-engineered sebelum kontraknya diverifikasi secara eksplisit. Fokus utama tetap pada alur browser resmi.
- **Keluaran:** Catatan di `docs/research/browser-agent-interoperability.md` yang memisahkan hasil uji dari asumsi.

### Tahap 1: Fondasi Layanan dan Penyimpanan
- Buat proyek backend Rust (Axum, Tokio) dan aplikasi frontend TypeScript (Vite).
- Setup database SQLite untuk menyimpan daftar profil Chrome, metadata akun Muse, dan riwayat task.
- **Selesai jika:** Layanan Rust dapat dijalankan, menyajikan frontend dari satu origin, dan membaca serta menulis ke SQLite lokal.

### Tahap 2: Manajemen Profil Chrome
- Implementasikan pembuatan direktori profil Chrome dan peluncuran proses browser dengan argumen `--user-data-dir`.
- Sediakan endpoint API dan antarmuka untuk menambah profil, meluncurkan browser, dan mengecek status hidup proses.
- **Selesai jika:** Pengguna dapat membuat dua profil berbeda (misal: "Marketing FB" dan "AI Research") dan membukanya secara independen dari UI Muse Hub.

### Tahap 3: Orkestrasi Agen Melalui Jalur Tervalidasi
- Implementasikan satu adapter awal berdasarkan hasil Tahap 0. Jalur awal dapat berupa kontrol UI browser jika alur itu terbukti dapat diandalkan.
- Tampilkan status yang benar-benar diketahui aplikasi; jangan menyiratkan akses ke log internal VM jika konektor tidak menyediakannya.
- Buat endpoint streaming (SSE) untuk menyalurkan status task Muse Hub ke antarmuka.
- **Selesai jika:** Pengguna dapat memulai task terbatas dari dashboard dan melihat hasil atau status yang bisa diverifikasi melalui jalur yang diuji.

### Tahap 4: Orkestrasi Kolaborasi Multi-Agent
- Buat fitur pipeline kerja yang memungkinkan output dari satu task (misal hasil riset Google AI Studio) diteruskan sebagai input ke task agen berikutnya di VM Muse.
- Sediakan panel review sebelum aksi akhir dijalankan pada sesi media sosial.
- **Selesai jika:** Alur kerja multi-langkah berhasil dijalankan dari awal hingga akhir dengan status tercatat di dashboard.

---

## 8. Keamanan dan Perlindungan Data

1. **Isolasi Kredensial Browser:**
   Sesi login (cookie dan token) tetap tersimpan di dalam direktori profil Chrome lokal pengguna. Backend Muse Hub tidak membaca atau mengekspor cookie mentah tersebut secara langsung tanpa kebutuhan eksplisit.
2. **Penyimpanan Lokal:**
   Seluruh data konfigurasi dan riwayat task disimpan pada mesin lokal dalam file database SQLite. Tidak ada data yang dikirim ke server pihak ketiga selain komunikasi langsung ke layanan resmi yang digunakan pengguna.
3. **Penyaringan Log:**
   Log sistem dilarang mencetak token rahasia, kunci API (misal kunci Gemini/OpenAI), atau informasi sesi pribadi.

---

## 9. Kriteria Penerimaan MVP

- Pengguna dapat menjalankan satu aplikasi binary Muse Hub di mesin lokal.
- Pengguna dapat membuat dan membuka minimal dua profil Chrome terisolasi langsung dari dashboard.
- Pengguna dapat menghubungkan minimal dua akun agen Muse yang berbeda.
- Pengguna dapat mengirimkan satu instruksi tugas ke akun agen terpilih dan menerima status real-time di antarmuka.
- Status proses browser dan agen (aktif atau tidak aktif) tampil akurat di dashboard.
- Riwayat tugas dan konfigurasi profil tetap tersimpan saat aplikasi dimulai ulang.

---

## 10. Pertanyaan Terbuka untuk Pemilik Repo

1. Apakah alur MVP sebaiknya memprioritaskan interaksi melalui UI browser Muse, dengan OpenBot sebagai referensi untuk kemungkinan interaksi lintas-agent melalui UI browser juga?
2. Bagaimana bentuk antarmuka utama yang paling kamu sukai: model papan tugas (kanban task pipeline), dashboard monitoring metrik/log, atau multi-chat tab?
3. Apakah ada profil Chrome khusus yang ingin dijadikan uji coba pertama (misalnya profil riset Google AI Studio atau profil media sosial)?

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

Muse Hub adalah aplikasi web self-hosted yang dirancang sebagai pusat kendali (mission control) untuk mengelola multi-agent Muse.ai dan profil browser Chrome lokal. Setiap akun Muse.ai beroperasi sebagai agen mandiri yang memiliki lingkungan runtime Linux tersendiri (2 vCPU, 8GB RAM, 100GB disk) serta akses kendali ke browser desktop pengguna melalui ekstensi Chrome.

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
| Pengujian langsung | Ekstensi Chrome Muse.ai mampu mengendalikan browser desktop pengguna secara live, mendeteksi sesi aktif, dan membuka tab GitHub, Facebook, serta Google AI Studio sesuai instruksi obrolan. | Pengujian langsung melalui alat browser pada tab Chrome aktif (Skyla AI). |
| Lingkungan runtime agen | Setiap akun Muse.ai memiliki lingkungan VM Linux mandiri dengan spesifikasi teramati 2 core, 8GB RAM, 100GB disk, serta mampu menjalankan bash, instalasi dependensi (Ghidra, EarnApp), dan kompilasi kode. | Riwayat aktivitas sistem pada panel akun Muse.ai pengguna. |
| Layanan lokal yang sudah ada | Terdapat layanan gateway web lokal pada port 18611 (`muse-web`) dan beberapa instans browser terpisah (`[Chrome]` dan `[Chrome 2]`). | Daftar tab browser aktif pada lingkungan lokal pengguna. |
| Fitur platform eksternal | Google AI Studio menyediakan model frontier Gemini 4, alat eksekusi kode, grounding pencarian web, serta agen otonom (Antigravity Agent dan Deep Research). | Pemeriksaan langsung pada tab Google AI Studio pengguna. |
| Keputusan pemilik repo | Backend menggunakan Rust, frontend menggunakan TypeScript, berjalan self-hosted, repositori dibangun mandiri dari nol, dan browser Chrome menjadi bagian inti alur kerja. | Arahan pemilik repo dalam sesi diskusi. |
| Proposal sistem | Membangun tiga modul utama: Manajer Profil Chrome, Dispatcher Multi-Agent, dan Dashboard Monitoring Real-Time. | Rekomendasi perancangan untuk memenuhi kebutuhan multi-agent. |

Keterangan mengenai API internal Muse.ai dan gateway lokal port 18611 masih perlu dipetakan kontrak endpoint-nya sebelum modul komunikasi agen ditulis.

---

## 3. Tujuan dan Bukan Tujuan

### Tujuan Sistem
- Mengelola direktori profil Chrome (`UserDataDir`) agar sesi login tiap akun (FB, IG, marketplace, AI Studio) terisolasi dan tidak saling menimpa cookie.
- Menyediakan antarmuka terpadu untuk meluncurkan profil Chrome dengan parameter dan ekstensi yang sesuai.
- Mengirimkan instruksi task ke satu atau beberapa akun Muse secara terpusat.
- Memantau status pengerjaan task, log eksekusi dari VM agen, dan tab browser yang sedang dibuka.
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

2. **Agent Swarm Dispatcher**
   - Mengelola koneksi ke masing-masing akun Muse.ai (misalnya melalui jembatan gateway lokal port 18611 atau sesi browser).
   - Memetakan akun Muse tertentu ke profil Chrome yang relevan.
   - Mendistribusikan instruksi kerja ke agen yang dituju dan mengumpulkan respons balik.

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

### Tahap 0: Validasi Antarmuka Gateway dan Ekstensi
- Petakan cara kerja gateway lokal port 18611 (`muse-web`) dan mekanisme komunikasi ekstensi Chrome.
- Tentukan metode pengiriman pesan terbaik: apakah melalui HTTP API gateway lokal, WebSocket, atau perantara browser.
- **Keluaran:** Dokumen riset di `docs/research/agent-gateway-spec.md` yang memuat kontrak komunikasi agen yang dapat diandalkan.

### Tahap 1: Fondasi Layanan dan Penyimpanan
- Buat proyek backend Rust (Axum, Tokio) dan aplikasi frontend TypeScript (Vite).
- Setup database SQLite untuk menyimpan daftar profil Chrome, metadata akun Muse, dan riwayat task.
- **Selesai jika:** Layanan Rust dapat dijalankan, menyajikan frontend dari satu origin, dan membaca serta menulis ke SQLite lokal.

### Tahap 2: Manajemen Profil Chrome
- Implementasikan pembuatan direktori profil Chrome dan peluncuran proses browser dengan argumen `--user-data-dir`.
- Sediakan endpoint API dan antarmuka untuk menambah profil, meluncurkan browser, dan mengecek status hidup proses.
- **Selesai jika:** Pengguna dapat membuat dua profil berbeda (misal: "Marketing FB" dan "AI Research") dan membukanya secara independen dari UI Muse Hub.

### Tahap 3: Dispatcher dan Pemantau Aktivitas Agen
- Hubungkan backend ke gateway agen Muse untuk mengirim pesan dan menerima event progres.
- Buat endpoint streaming (SSE) untuk menyalurkan status task dan aktivitas agen ke antarmuka web.
- **Selesai jika:** Pengguna dapat mengirim instruksi dari dashboard Muse Hub ke satu akun Muse dan melihat log eksekusi kembali secara real-time.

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

1. Apakah integrasi ke akun-akun Muse sebaiknya memprioritaskan gateway lokal port 18611 (`muse-web`) yang sudah berjalan di komputermu, atau mengontrol sesi web browser langsung?
2. Bagaimana bentuk antarmuka utama yang paling kamu sukai: model papan tugas (kanban task pipeline), dashboard monitoring metrik/log, atau multi-chat tab?
3. Apakah ada profil Chrome khusus yang ingin dijadikan uji coba pertama (misalnya profil riset Google AI Studio atau profil media sosial)?

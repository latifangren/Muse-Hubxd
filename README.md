# Muse Hub

Muse Hub adalah aplikasi web self-hosted yang dirancang sebagai pusat manajemen ruang kerja (workspace orchestrator), pengelola profil browser Chrome lokal, dan antrean tugas terarah untuk agen Muse.ai. Agen pelaksana utama adalah akun Muse.ai pengguna yang beroperasi di browser desktop melalui ekstensi Chrome resmi.

> **Status:** Fase 1–3 selesai; Fase 4 berlangsung. Muse Hub menyediakan fondasi lokal, pengelolaan profil Chrome buatan Hub maupun profil Chrome yang sudah ada, task queue, riwayat aktivitas, Review Gate, dan aksi untuk membuka surface task melalui profil terkait. Impor profil existing menyimpan lokasinya dan memakai sesi Chrome di tempat. Login akun, pemasangan ekstensi, serta alur attended nyata masih perlu diuji manual.

## Arah Sistem

- Backend: Rust (manajemen proses browser lokal, REST API, dan server statis).
- Frontend: TypeScript (dashboard pengelola profil, antrean rencana tugas, dan review gate).
- Target: aplikasi web self-hosted satu binary untuk penggunaan lokal.
- Fokus utama: memakai profil Chrome existing agar sesi login tetap tersedia, menyediakan profil terisolasi buatan Hub bila diperlukan, mencatat antrean tugas (task queue), dan menyediakan gerbang persetujuan manual (review gate) sebelum aksi berdampak.
- Surface eksternal: OpenBot (di server Ubuntu), Google AI Studio, dan Remotion diperlakukan sebagai surface web di tab Chrome yang dioperasikan agen.

## Dokumentasi

- [Rencana arsitektur dan MVP](docs/architecture/mvp-plan.md): ruang lingkup produk dan komponen inti.
- [Roadmap implementasi](docs/architecture/implementation-roadmap.md): fase kerja, hasil yang dituju, dan kriteria penyelesaian.
- [Indeks dokumentasi dan referensi](docs/README.md): daftar dokumen dan catatan referensi proyek.

## Menjalankan Lokal

Prasyarat: Rust stable dan Node.js dengan npm.

```powershell
# Terminal 1: API dan server frontend hasil build
cargo run --manifest-path backend/Cargo.toml

# Terminal 2: mode pengembangan frontend dengan proxy API
npm --prefix frontend run dev
```

Mode pengembangan tersedia di `http://127.0.0.1:5173`; server aplikasi berjalan di `http://127.0.0.1:38741`. Untuk menyajikan UI production dari backend, jalankan `npm --prefix frontend install`, `npm --prefix frontend run build`, lalu buka `http://127.0.0.1:38741`. SQLite dan profil buatan Hub disimpan di direktori data lokal pengguna. `MUSE_HUB_DATA_DIR` mengubah lokasi data Hub, `MUSE_HUB_BIND` mengubah alamat bind, `MUSE_HUB_CHROME_PATH` memilih executable Chrome, dan `MUSE_HUB_CHROME_USER_DATA_DIR` memilih root data Chrome untuk penemuan profil existing. Tanpa override terakhir, Hub memakai lokasi root Chrome standar sistem.

## Struktur Repositori

```text
backend/src/api/                route dan handler per resource: profiles, tasks, reviews
backend/src/profiles/           orkestrasi profil, integrasi Chrome, dan deteksi proses
backend/src/storage.rs          direktori data dan koneksi database
frontend/src/App.tsx            shell aplikasi dan navigasi
frontend/src/features/          halaman, komponen, dan gaya per fitur
frontend/src/shared/            API client, tipe, dan helper bersama
frontend/src/styles.css         token visual dan layout global
migrations/                     skema dan migrasi database lokal (SQLite)
docs/                           arsitektur, keputusan, riset, dan operasional
```

Kode baru sebaiknya masuk ke modul domain atau fitur yang memilikinya. Simpan di modul `shared` hanya bila dipakai oleh lebih dari satu fitur; hindari menambah logika produk ke entry point.

# Muse Hub

Muse Hub adalah aplikasi web self-hosted yang dirancang sebagai pusat manajemen ruang kerja (workspace orchestrator), pengelola profil browser Chrome lokal, dan antrean tugas terarah untuk agen Muse.ai. Agen pelaksana utama adalah akun Muse.ai pengguna yang beroperasi di browser desktop melalui ekstensi Chrome resmi.

> **Status:** Fase 1 selesai: backend lokal, SQLite, dan dashboard task planner berjalan; berikutnya Fase 2 membangun Chrome Profile Manager.

## Arah Sistem

- Backend: Rust (manajemen proses browser lokal, REST API, dan server statis).
- Frontend: TypeScript (dashboard pengelola profil, antrean rencana tugas, dan review gate).
- Target: aplikasi web self-hosted satu binary untuk penggunaan lokal.
- Fokus utama: isolasi profil Chrome terpisah (`--user-data-dir`), pencatatan antrean tugas (task queue), dan gerbang persetujuan manual (review gate) sebelum aksi berdampak dieksekusi.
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

Mode pengembangan tersedia di `http://127.0.0.1:5173`; server aplikasi berjalan di `http://127.0.0.1:38741`. Untuk menyajikan UI production dari backend, jalankan `npm --prefix frontend install`, `npm --prefix frontend run build`, lalu buka `http://127.0.0.1:38741`. SQLite disimpan di direktori data lokal pengguna. `MUSE_HUB_DATA_DIR` dan `MUSE_HUB_BIND` dapat dipakai untuk mengubah lokasi data atau alamat bind.

## Struktur Repositori

```text
backend/       layanan Rust untuk manajemen profil, task queue, dan API
frontend/      aplikasi web TypeScript untuk dashboard ruang kerja
migrations/    skema dan migrasi database lokal (SQLite)
docs/          rencana arsitektur, keputusan (ADR), riset, dan operasional
```

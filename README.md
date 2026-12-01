# Muse Hub

Muse Hub adalah aplikasi web self-hosted yang dirancang sebagai pusat manajemen ruang kerja (workspace orchestrator), pengelola profil browser Chrome lokal, dan antrean tugas terarah untuk agen Muse.ai. Agen pelaksana utama adalah akun Muse.ai pengguna yang beroperasi di browser desktop melalui ekstensi Chrome resmi.

> **Status:** tahap perencanaan arsitektur. Rencana MVP telah diselaraskan dengan kapabilitas agen dan model workspace orchestrator lokal.

## Arah Sistem

- Backend: Rust (manajemen proses browser lokal, REST API, dan server statis).
- Frontend: TypeScript (dashboard pengelola profil, antrean rencana tugas, dan review gate).
- Target: aplikasi web self-hosted satu binary untuk penggunaan lokal.
- Fokus utama: isolasi profil Chrome terpisah (`--user-data-dir`), pencatatan antrean tugas (task queue), dan gerbang persetujuan manual (review gate) sebelum aksi berdampak dieksekusi.
- Surface eksternal: OpenBot (di server Ubuntu), Google AI Studio, dan Remotion diperlakukan sebagai surface web di tab Chrome yang dioperasikan agen.

## Dokumentasi

- [Rencana arsitektur dan MVP](docs/architecture/mvp-plan.md): proposal arsitektur sistem, komponen inti, dan tahapan implementasi.
- [Indeks dokumentasi dan referensi](docs/README.md): daftar dokumen dan catatan referensi proyek.

## Struktur Repositori

```text
backend/       layanan Rust untuk manajemen profil, task queue, dan API
frontend/      aplikasi web TypeScript untuk dashboard ruang kerja
migrations/    skema dan migrasi database lokal (SQLite)
docs/          rencana arsitektur, keputusan (ADR), riset, dan operasional
```

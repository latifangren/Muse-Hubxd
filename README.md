# Muse Hub

Muse Hub adalah aplikasi web self-hosted yang dirancang sebagai pusat kendali (mission control) untuk mengelola profil browser Chrome lokal dan mengorkestrasi multi-agent Muse.ai. Setiap akun Muse beroperasi sebagai agen mandiri yang memiliki lingkungan runtime Linux tersendiri (2 vCPU, 8GB RAM, 100GB disk) serta akses kendali ke browser desktop melalui ekstensi Chrome.

> **Status:** tahap perencanaan arsitektur. Rencana MVP telah disesuaikan dengan kapabilitas agen dan menunggu tinjauan pemilik repo.

## Arah Sistem

- Backend: Rust (manajemen proses browser lokal, gateway agen, dan API server).
- Frontend: TypeScript (dashboard kendali profil, pemantau aktivitas, dan pipeline tugas).
- Target: aplikasi web self-hosted untuk penggunaan lokal.
- Fokus utama: manajemen profil Chrome terisolasi (media sosial, platform AI) dan orkestrasi task agen Muse.

## Dokumentasi

- [Rencana arsitektur dan MVP](docs/architecture/mvp-plan.md): proposal arsitektur sistem, komponen inti, dan tahapan implementasi.
- [Indeks dokumentasi dan referensi](docs/README.md): daftar dokumen dan catatan referensi proyek.

## Struktur Repositori

```text
backend/       layanan Rust untuk manajemen profil, gateway agen, dan API
frontend/      aplikasi web TypeScript untuk mission control
migrations/    skema dan migrasi database lokal (SQLite)
docs/          rencana arsitektur, keputusan (ADR), riset, dan operasional
```

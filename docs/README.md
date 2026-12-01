# Dokumentasi Muse Hub

Dokumen di dalam direktori ini mencakup rancangan arsitektur, catatan riset, dan panduan operasional Muse Hub.

## Dokumen Rencana

- [Arsitektur dan Ruang Lingkup MVP](architecture/mvp-plan.md): proposal workspace orchestrator, manajemen profil Chrome lokal, antrean tugas, dan review gate.
- [Roadmap Implementasi](architecture/implementation-roadmap.md): urutan fase, hasil, asumsi awal, dan kriteria selesai.
- [Catatan Riset dan Baseline Validasi](research/workspace-orchestration-baseline.md): rencana dan hasil validasi mekanika profil browser serta pengujian alur kerja attended.

## Struktur Direktori

- `architecture/`: rancangan sistem dan spesifikasi teknis modul.
- `decisions/`: catatan keputusan arsitektur resmi (Architecture Decision Records / ADR).
- `research/`: catatan hasil riset teknis dan validasi alur kerja.
- `operations/`: panduan konfigurasi profil browser dan pemeliharaan deployment.

## Referensi Terkait

- [MusangAPI / GemuseAPI](https://github.com/Gebang-Studio/MusangAPI): referensi gateway akun Muse.ai dan otomasi sesi.
- [rust-anything](https://github.com/erkamyaman/rust-anything): referensi struktur organisasi kode Rust.
- [OpenBot](https://github.com/nightly-labs/openbot): referensi workspace agent lokal dan pola interaksi melalui antarmuka; bukan basis kode atau dependensi Muse Hub.
- Google AI Studio: referensi platform riset eksternal dan eksperimen agen.

# Riset klien Muse ringan dan browser cloud

> **Tindak lanjut riset:** Tauri 2 sudah diterima dalam [ADR 0001](../decisions/0001-tauri-native-client.md). Dashboard multiakun dan fixture native Linux sudah lulus; build/packaging versi sebelumnya lulus CI Linux/Windows. Instalasi, runtime Windows, login/chat, serta persistensi akun Muse belum diuji. Gunakan [MVP aktif](../architecture/mvp-plan.md), [rencana pengembangan](../architecture/tauri-migration-plan.md), dan [validasi klien](tauri-client-validation.md) untuk bukti setiap checkout. Alternatif serta rencana uji di bawah merekam pertimbangan saat riset, bukan pemilihan framework yang masih terbuka atau backlog wajib. React/Axum tidak diperlukan klien saat ini; pengukuran banyak view, kompatibilitas data lama, dan konversi sesi bukan gerbangnya.

**[Rekomendasi] Untuk Windows dan Linux, Tauri 2 paling masuk akal bagi baseline Rust + React ini.** Wry langsung adalah alternatif lebih rendah tingkatnya dengan mesin webview yang sama; belum ada bukti akan memakai RAM lebih sedikit. Pemindahan pekerjaan ke cloud Muse juga masuk akal untuk tujuan PC tidak terus menyala, karena dokumentasi resmi menyebut pekerjaan dapat berlanjut saat aplikasi ditutup. Kelayakan login dan tampilan VM Muse dalam webview tetap harus dibuktikan sebelum migrasi.

Tanggal pemeriksaan: **3 Desember 2026**. Saat disusun, laporan ini adalah masukan riset sebelum persetujuan arsitektur; keputusan dan implementasi sesudahnya dirujuk di atas. [Laporan sebelumnya](muse-hub-vs-muse-multi-account-windows.md) tetap mencatat perbandingan Chrome/Electron saat diperiksa.

## Yang sudah dikonfirmasi tentang cloud Muse

**[Fakta sumber resmi]** [Homepage Muse][muse-home] menyebut VM Linux persisten dan terisolasi, dengan browser lengkap dan komputer cloud per pengguna. [Dokumen keamanan][muse-security], bagian Browser/Clients, menjelaskan browser Chromium terkini, login situs melalui UI klien menuju penyimpanan kredensial VM, serta pengambilalihan manual yang menjeda agen. Klien web/mobile terhubung ke VM; artikel itu juga membahas subagen, cron, dan persetujuan Sentinel yang menghentikan eksekusi saat menunggu keputusan.

Artikel [desain Muse][muse-design], bagian Background work, secara eksplisit menyatakan tugas dapat dikerjakan di latar belakang saat aplikasi ditutup, termasuk jadwal/event. **[Inferensi]** Pekerjaan yang sudah dijalankan atau dijadwalkan oleh layanan cloud tidak membutuhkan PC pengguna terus menyala. Ini tidak membuat planner SQLite lokal menjadi penjadwal cloud, dan tidak menjamin semua pekerjaan berjalan 24 jam tanpa intervensi.

**[Laporan pengguna]** Muse mengatakan browser VM dapat login Facebook/sosial lain. Hal ini selaras dengan kemampuan login browser yang dijelaskan resmi, tetapi keberhasilan tiap situs/MFA masih harus diuji. Konektor Facebook/Instagram resmi merupakan jalur API terpisah dari login manual browser. Spesifikasi 2 CPU/8 GB/100 GB, timeout/sleep, batas numerik konkurensi, dan pemulihan cookie setelah reset VM belum terverifikasi. Backup VM berkelanjutan bukan jaminan pemulihan setiap cookie; [ketentuan §16][muse-terms] juga tidak menjamin ketersediaan tanpa putus.

## Framework yang paling sesuai

| Kandidat | Penilaian untuk proyek ini |
| --- | --- |
| **Tauri 2** | **[Rekomendasi utama]** Pertahankan Rust dan dashboard React, gunakan webview OS: WebView2 di Windows, WebKitGTK di Linux. API profil/penyimpanan tersedia, tetapi strateginya berbeda per OS ([API builder][tauri-builder], [profil Tauri 2.13][tauri-profile]). |
| **Wry langsung** | Tauri memakai Wry ([dependensi rilis][tauri-wry]). **[Penilaian]** Integrasi langsung membutuhkan pengelolaan jendela, lifecycle, komunikasi host, dan distribusi sendiri. Mesin webview tetap sama; belum ada bukti keuntungan RAM. |
| **Dioxus Desktop** | Memakai Wry/Tao dan VirtualDom Rust ([implementasi resmi][dioxus-desktop]). **[Penilaian]** Layak bila ingin UI Rust, tetapi baseline ini perlu migrasi React tanpa keuntungan mesin browser dibanding Tauri. |
| **CEF** | Framework embedding Chromium ([sumber resmi][cef]). **[Alternatif bersyarat]** Pertimbangkan jika WebKitGTK Linux menjadi penghalang kompatibilitas; membawa Chromium menambah beban bundle dan pemeliharaan update. |

Ukuran executable kecil tidak menghapus proses renderer browser. **[Usulan]** Simpan banyak akun, tetapi buka webview hanya saat diperlukan. Menyembunyikan view saja tidak sama dengan membebaskan proses; penutupan/penghancuran view perlu diuji bersama persistensi sesi. Tidak ada angka RAM atau klaim Tauri selalu lebih ringan pada runtime dalam riset ini.

## Isolasi akun dan hambatan login

Di **Windows**, `profile_identifier` pada Tauri 2.13 memakai UUID profil terpisah; direktori data yang sama dapat dipakai bersama agar proses browser digunakan ulang. Fitur ini membutuhkan WebView2 runtime 101+, dan versi lama mengabaikannya ([API/source][tauri-profile]). Dokumentasi Microsoft membedakan [profil dalam satu direktori][webview-profiles] dari [kelompok proses berdasarkan direktori][webview-processes]; satu direktori terpisah per akun memiliki konsekuensi proses berbeda.

Di **Linux**, `profile_identifier` tidak didukung. Tauri 2.13 mendeklarasikan dependensi Wry 0.58.2; sumber versi itu menunjukkan direktori data/cache dan cookie persisten untuk konteks WebKitGTK ([dependensi][tauri-wry], [konteks Linux][wry-linux]). **[Usulan]** Gunakan `data_directory` berbeda per akun dan buktikan cookie/storage tidak tertukar. Jadi “satu profil per akun” tidak berarti konfigurasi identik untuk kedua OS.

**[Risiko kompatibilitas terverifikasi]** [Kebijakan Google OAuth][google-oauth] melarang alur otorisasi pada embedded user-agent yang dikendalikan aplikasi. Bila login Muse memakai jalur tersebut, itu dapat menjadi penghalang kelayakan. Login lewat browser eksternal tidak otomatis memindahkan cookie ke webview; jangan menganggap penggantian user-agent menyelesaikannya. Jalur login Muse, popup, MFA, dan reconnect harus diuji pada kedua OS.

**[Usulan batas akses]** Buka Muse sebagai webview eksternal tingkat atas (`WebviewUrl::External`), bukan iframe dashboard. Dashboard lokal boleh memiliki native capability terbatas; view Muse remote tidak diberi izin native. Tauri mendokumentasikan pembatasan per window/webview dan akses remote melalui [capabilities][tauri-capabilities].

## Yang dipakai ulang dan yang berubah

**[Fakta baseline saat riset]** Hub meluncurkan Chrome dari OS dan membuka surface secara lokal ([backend](../../backend/src/profiles/mod.rs#L213-L248), [UI](../../frontend/src/features/tasks/TasksPage.tsx#L118-L142)). **[Penilaian]** Host Rust, UI React task/review, SQLite, catatan, artefak, serta activity log layak dipakai ulang bila diperlukan ([halaman](../../frontend/src/App.tsx#L45-L50), [skema task/review](../../migrations/0001_initial.sql#L14-L39), [aktivitas](../../migrations/0002_task_activity.sql#L1-L14)). Axum semula dipertimbangkan untuk pembuktian; shell pertama sekarang tidak memerlukannya. Keputusan integrasi berikutnya mengikuti kebutuhan, bukan kewajiban membawa seluruh backend ([server baseline](../../backend/src/main.rs#L25-L38)).

Pisahkan tiga tempat sesi: **profil Chrome lama**, **login Muse di webview lokal**, dan **login sosial pada browser VM Muse**. Ketiganya tidak otomatis saling mengonversi. Pertahankan data lama; lakukan login normal pada tempat baru. `tasks.profile_id` sekarang menunjuk profil Chrome, dan jenis profil hanya `managed`/`existing`, sehingga hubungan akun baru perlu dirancang jika migrasi nanti disetujui ([relasi](../../migrations/0001_initial.sql#L14-L18), [jenis profil](../../migrations/0003_existing_chrome_profiles.sql#L1-L13)).

Review Hub masih catatan persetujuan lokal: ia menolak status `done` selama pending, bukan menghentikan aksi cloud ([guard](../../backend/src/api/tasks.rs#L161-L183), [keputusan](../../backend/src/api/reviews.rs#L102-L145)). Persetujuan Sentinel resmi merupakan mekanisme berbeda. Integrasi dispatch/progres cloud belum ada ([batas produk](../architecture/mvp-plan.md#arsitektur-target-dan-batas-kepercayaan)).

**[Implikasi arsitektur]** Browser VM tidak langsung mewarisi `localhost`, sesi Chrome, atau file yang hanya ada di PC pengguna. Jika workflow memakai Remotion lokal atau layanan/file di PC yang dimatikan, komponen itu perlu tersedia di tempat lain atau memiliki jalur akses terpisah. Manfaat PC mati berlaku untuk task yang sudah diserahkan ke Muse beserta dependensi yang dapat dijangkau cloud; antrean SQLite lokal tidak otomatis terkirim, dan aksi yang bergantung pada proses Hub lokal tetap memerlukan proses tersebut hidup ([batas orkestrasi dan cloud](../architecture/mvp-plan.md#arsitektur-target-dan-batas-kepercayaan)).

## Pilihan Framework Saat Riset (Keputusan Kini: Tauri 2)

1. **[Rekomendasi] Tauri 2.** Pilihan paling sesuai untuk melanjutkan Rust + React di Windows/Linux. Gunakan setelah alur login, isolasi sesi, dan tampilan VM lulus pembuktian; belum ada keputusan migrasi pada tahap riset ini.

2. **[Alternatif] Wry langsung.** Pilih bila kebutuhan lifecycle/integrasi khusus benar-benar memerlukan kendali lebih rendah tingkatnya dan biaya pengelolaan jendela, IPC, serta distribusi bisa dibenarkan. Jangan memilihnya hanya karena mengharapkan RAM lebih rendah.

3. **[Alternatif] Dioxus Desktop.** Pilih bila ada tujuan eksplisit memindahkan UI ke Rust. Untuk baseline React sekarang, biaya migrasinya belum memberi manfaat yang terbukti; kompatibilitas Muse masih bergantung pada keluarga webview yang sama.

**[Cadangan]** CEF baru relevan bila kegagalan WebKitGTK Linux dapat direproduksi dan Chromium menyelesaikannya, dengan biaya bundle/update/runtime yang diterima. Jika login embedded memang tidak didukung penyedia, pertahankan web Muse standar untuk verifikasi; mengganti engine belum tentu menyelesaikan kebijakan login.

## Usulan Pembuktian Saat Riset

**[Rencana uji, belum dijalankan]** Mulai dari web Muse yang tersedia sekarang. Jalankan task cloud terbatas, tutup klien lalu matikan PC; periksa artefak/waktu dari perangkat lain dan reconnect. Catat persistensi login sosial setelah task baru, reconnect, logout, serta reset VM bila tersedia. Satu hasil sukses tidak membuktikan SLA atau sesi bertahan selamanya.

Jika pembuatan calon shell kemudian disetujui, **kriteria penerimaannya** di kedua OS: dua akun tidak tertukar setelah restart/logout salah satu; login, MFA, takeover VM, upload/download, popup dan streaming/tampilan VM (termasuk WebRTC bila digunakan) berfungsi; hasil cloud dapat dibuka kembali. Ukur RAM seluruh pohon proses pada 1/3/10 view aktif serta setelah view ditutup. Bedakan banyak akun tersimpan dari banyak view aktif dan bandingkan skenario yang sama.

## Metode dan sumber

Pembacaan kode lokal dan sumber primer resmi oleh tim riset; kedua aplikasi belum diuji dalam shell kandidat. Tidak ada prototipe, perubahan kode/config/roadmap/data, test aplikasi, commit, atau push. Fakta penyedia, laporan pengguna, inferensi, dan rekomendasi dibedakan di atas; daftar uji merupakan kriteria penerimaan, bukan hasil pengujian.

[muse-home]: https://muse.ai/
[muse-security]: https://muse.ai/blog/security-and-safety-for-ai-agents-our-approach-with-muse
[muse-design]: https://muse.ai/blog/how-we-designed-muse
[muse-terms]: https://muse.ai/terms
[tauri-builder]: https://docs.rs/tauri/2.13.0/tauri/webview/struct.WebviewWindowBuilder.html#method.profile_identifier
[tauri-profile]: https://github.com/tauri-apps/tauri/blob/tauri-v2.13.0/crates/tauri/src/webview/mod.rs#L1287
[tauri-wry]: https://github.com/tauri-apps/tauri/blob/tauri-v2.13.0/crates/tauri-runtime-wry/Cargo.toml
[wry-linux]: https://github.com/tauri-apps/wry/blob/wry-v0.58.2/src/webkitgtk/web_context.rs#L32-L47
[dioxus-desktop]: https://github.com/DioxusLabs/dioxus/tree/main/packages/desktop
[cef]: https://github.com/chromiumembedded/cef
[webview-profiles]: https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/multi-profile-support
[webview-processes]: https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model
[google-oauth]: https://developers.google.com/identity/protocols/oauth2/policies#use-secure-browsers
[tauri-capabilities]: https://v2.tauri.app/security/capabilities/

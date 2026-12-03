# Kebijakan keamanan

Muse Hub masih berupa preview pengembangan. Perbaikan keamanan difokuskan pada kode desktop di default branch; belum ada komitmen dukungan versi lama atau batas waktu respons.

## Melaporkan kerentanan

Jangan unggah detail eksploitasi yang belum ditangani, token, cookie, OTP, identitas akun, atau direktori profil ke issue publik.

Jika tab **Security** menyediakan **Report a vulnerability**, gunakan pelaporan privat GitHub. Bila tombol itu belum tersedia, buat issue singkat yang meminta jalur komunikasi privat tanpa menyertakan detail kerentanan atau data akun. Maintainer perlu menyediakan jalur tersebut sebelum laporan teknis dibagikan. Proyek tidak mencantumkan alamat email keamanan khusus.

Sertakan versi aplikasi, OS/runtime, langkah reproduksi minimal dengan profil sintetis, dampak, dan log yang sudah disensor melalui jalur privat yang disepakati. Hindari mengirim data autentikasi asli.

## Ruang lingkup

Batas akses IPC, isolasi profil akun, navigasi webview, penyimpanan metadata, serta workflow distribusi termasuk ruang lingkup proyek. Masalah pada layanan Muse sendiri dilaporkan melalui kanal resmi penyedia layanan. Fixture otomatis tidak membuktikan keamanan seluruh alur login atau layanan cloud.

## Pengaturan maintainer

Aktifkan **Private vulnerability reporting** melalui pengaturan Security GitHub agar pelapor dapat memakai tombol privat. Dokumen ini tidak berarti pengaturan tersebut sudah aktif. Jalankan workflow audit dan tinjau temuannya sebelum rilis; jangan melampirkan direktori profil atau kredensial sebagai artefak CI.

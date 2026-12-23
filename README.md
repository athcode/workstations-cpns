# Workstations CPNS v1.0.0

Aplikasi desktop Windows x64 native berbasis Rust untuk persiapan Seleksi Kompetensi Dasar (SKD) CPNS 2026. Berjalan 100% lokal dan offline tanpa WebView2, Node.js, maupun dependensi peramban.

## Fitur Utama

- **Simulasi CAT SKD CPNS 2026 (KepmenPANRB No. 674/2026)**: Tersedia 226+ butir soal terverifikasi (TWK, TIU, TKP), dukungan ambang batas Formasi Umum, Cumlaude, dan Disabilitas, timer ujian, serta grafis Figural native.
- **Ruang Belajar PDF & Video Lokal**: Mendukung penautan banyak folder materi (Folder Materi) serta penambahan file satuan (PDF, MP4, MKV, WEBM, MOV, AVI, MP3, M4A, WAV, OGG) secara read-only.
- **Coret-Coretan (D)**: Kanvas vektor ringan non-blocking untuk hitungan cepat TIU di ruang belajar maupun saat Simulasi CAT.
- **Catatan Studi & OCR Tulisan Tangan Lokal**: Catatan berbasis timestamp video/halaman PDF dilengkapi pengenalan tulisan tangan offline (TrOCR).

## Cara Unduh dan Menjalankan

1. Unduh arsip Workstations-CPNS-v1.0.0-Windows-x64.zip dari halaman **Releases** (1.0.0).
2. Ekstrak seluruh isi arsip ZIP ke satu folder di PC Anda (misalnya C:\Workstations-CPNS). Jangan menjalankan Workstations CPNS.exe langsung dari jendela preview ZIP.
3. Jalankan Workstations CPNS.exe. Jika Windows SmartScreen menampilkan peringatan saat pertama kali dijalankan, klik **More info** lalu pilih **Run anyway**.
4. Klik tombol **Sumber** di bilah navigasi atas untuk menautkan folder materi belajar atau file PDF/Video/Audio satuan secara read-only.

## Verifikasi Checksum (Opsional)

Anda dapat memverifikasi keutuhan arsip ZIP menggunakan PowerShell terhadap berkas SHA256SUMS.txt:

```powershell
Get-FileHash .\Workstations-CPNS-v1.0.0-Windows-x64.zip -Algorithm SHA256
```

SHA-256 (1.0.0): `d91c92bd40c555dad09ec92d400d4fb99e8e23e5267b2add4b2d131c3c8fdbf8`

## Catatan Integritas dan Privasi

- Aplikasi berjalan sepenuhnya lokal/offline dan tidak mengirim data pengguna ke server eksternal.
- Semua file materi belajar diakses secara read-only; tombol **Lepas** di aplikasi hanya menghapus entri daftar dan tidak pernah menghapus file asli di komputer Anda.
- Jangan mengubah, menyunting, atau menghapus berkas CREDITS.txt maupun CARA-PAKAI.txt di folder aplikasi agar validasi integritas tetap aktif.

## Kredit

made with hearts by Athillah (SLeepyKOALA)

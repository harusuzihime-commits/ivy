# Naskah video promo Ivy

Durasi: sekitar 52 detik, 1920 x 1080, 30 fps.
Suara: Gemini TTS (suara "Puck"), bahasa Indonesia, nada semangat dan ramah. Dibuat dengan `python buat_suara.py`.
Gaya: neo-brutalism Ivy (hitam #0A0A0A, stabilo #D4FF1E, ungu #9B5CFF, pink #FFA6CF, latar #E9E9E6), garis tebal, bayangan keras, huruf Impact. Pergantian adegan memakai sapuan tiga balok warna.
Semua gambar aplikasi adalah rekaman layar asli dari build uji Ivy (`D:\Rust\target-ivy\debug\ivy.exe`).

| # | Adegan | Yang tampil | Teks di layar | Voiceover |
|---|---|---|---|---|
| 1 | Pembuka | Kartu hitam, tiga baris besar | MASIH LAYOUT BAJU / SATU PER SATU / DI COREL? + stiker CAPEK, KAN? | Masih bikin layout baju satu per satu di Corel? Capek, kan? |
| 2 | Cover | Rekaman cover pembuka IVY lalu Beranda | stiker KENALIN, IVY! | Kenalin, Ivy! Asisten marketing buat tim baju kamu. |
| 3 | Beranda | Kursor menyorot kartu (kartu terangkat), sidebar diciutkan | 01 — BERANDA: SEMUA ALAT SATU LAYAR. | Semua alat kerja ada di satu layar. Rapi, cepat, dan enak dipakai. |
| 4 | Antrian | Dua folder job (LC3442, LC3443) masuk lewat "Pilih folder", klik Proses semua, progres dipercepat 80x, LC3442 selesai | 02 — ANTRIAN: BANYAK JOB, SEKALI KLIK. | Masukkan banyak folder job sekaligus, klik Proses semua. Layout semua ukuran dan mockup jadi sendiri. |
| 5 | Layout pola | Pilih mentahan, mockup depan dan belakang terpasang sendiri, "Mencocokkan", lalu zoom halus dan PAS | 03 — LAYOUT POLA: POLA TERPETA OTOMATIS. | Mentahan, mockup depan, mockup belakang? Ivy memetakan polanya otomatis. Zoom halus sampai ke detail. |
| 6 | Upscale | Motif kecil 260 px diperbesar 4x (1,3 detik), garis pembanding digeser | 04 — UPSCALE: KECIL JADI TAJAM. | Gambar mentahan kecil? Perbesar pakai AI, langsung di komputer kamu. |
| 7 | Vector | Motif jadi vector 7 warna, warna latar ungu diganti hijau, garis pembanding digeser | 05 — VECTOR: PNG JADI SVG. WARNA BEBAS. | Butuh vector? Ubah PNG jadi SVG, warnanya bisa kamu ganti. |
| 8 | Penutup | Latar stabilo, logo IVY., tagline, deretan fitur | KERJA TIM MARKETING JADI LEBIH RINGAN. | Ivy. Kerja tim marketing jadi lebih ringan! |

Catatan:
- Tidak ada harga, tanggal rilis, testimoni, atau angka yang tidak berasal dari aplikasi.
- Folder job dimasukkan lewat tombol "Pilih folder", bukan diseret, karena alat otomasi tidak boleh menyeret dari File Explorer. Kotak "Seret folder atau gambar ke sini" tetap terlihat di layar.

## Cara membuat ulang

1. Isi `GEMINI_API_KEY` di lingkungan, lalu `python buat_suara.py` (menulis `video/public/suara/*.wav` dan `video/src/durasi.json`).
2. `cd video` lalu `npx remotion render IvyPromo out/ivy-promo.mp4`.
3. `video/node_modules` adalah junction ke `D:\Auto Tiktok\remotion-edit\node_modules`. Hapus dengan `rmdir`, jangan hapus isinya.

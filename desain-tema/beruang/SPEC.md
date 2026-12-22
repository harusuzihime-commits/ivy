# Tema "Beruang Hutan": Pos Jaga Tepi Danau
Arah A dari REFERENSI.md (baca bagian 2, 3A, 4, 5, 6; semuanya berlaku).
Luar ruang, pagi berkabut di tepi danau, pandangan datar ke samping, rasa poster taman nasional cetak saring yang digambar halus. Dingin, lapang, sunyi.
Cahaya dari kanan atas (matahari rendah di balik kabut).
Penghuni: SATU beruang cokelat besar (bulu bertekstur cukil), tidur di tepi air pada jalur atas kanan. Harus terasa berat, hangat, dan bernyawa; bukan boneka, bukan kucing.
Bidang x 250-700, y 20-80 (judul halaman) polos berkabut supaya tulisan gelap terbaca.
Aturan bersama: ../PANDUAN-TEMA.md; bila berbeda, panduan yang menang (tanpa path/canvas/clip gerak: semua gambar muncul lewat opasitas/skala/geser/putar).
Isi panel pratinjau netral terang supaya warna motif tidak menipu.
Huruf: judul halaman dan logo IVY memakai IvyBeruang (hanya 26 px ke atas); semua judul kecil Nunito 800; isi Nunito; jalur Consolas.
Global: `window.Beruang`, awalan kelas `b-`. Contoh yang sudah jadi dan disetujui rasanya: ../penjahit dan ../laut (struktur DOM, API, atribut gerak). Jangan meniru rupanya.
Penanda menu: bila selebar menu, gambarnya diletakkan DI BAWAH tulisan butir; bila kecil (di bawah 100 px), boleh duduk di tepi kanan butir.
Panel: hiasan kaki paling tebal 14 px, dan panel harus tetap bagus setinggi 100 px (dipakai juga untuk kartu pendek tanpa judul).
Tombol utama harus bagus untuk lebar 90 sampai 260 px, kotak isian untuk tinggi 34 sampai 170 px.
Baju: aset/baju-beruang.svg (72x72) = baju kemeja motif khas tema, dipakai di judul halaman dan pratinjau.
## Pembagian
- Grup A (alat/beruang/umum.py + gen_a.py, komponen/kontrol.js/.css, aset a-* dan baju-beruang.svg): tombolUtama, tombolKecil, ukuran, pilihan, centang, slider, isian, pilihanTurun, angka, info
- Grup B (alat/beruang/gen_b.py, komponen/ruang.js/.css, aset b-*): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar
- umum.py ditulis Grup A lebih dulu; Grup B memakai tanpa mengubah.

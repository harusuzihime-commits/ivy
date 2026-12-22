# Tema "Stasiun Alien": Halte Jemput Fajar
Arah A dari REFERENSI.md (baca bagian 2, 3A, 4, 5, 6; semuanya berlaku).
Halte antarplanet di padang asing saat fajar, gaya Googie 1960. File yang diekspor = kiriman yang dijemput piring terbang. Langit terbuka, cakrawala rendah.
Cahaya dari kiri bawah (matahari di cakrawala), pinggir benda bawah hangat, atas lilac.
Penghuni: Pip (kurir bulat persik-mint, satu antena) dan SATU piring terbang. Hanya mereka.
Teks redup di atas langit memakai tinta nila, bukan tinta pudar. Bidang x 250-700, y 20-80 langit polos.
Tanpa neon, tanpa bintang bertabur, tanpa kesan layar atau panel elektronik (itu wilayah tema Saku).
Aturan bersama: ../PANDUAN-TEMA.md; bila berbeda, panduan yang menang (tanpa path/canvas/clip gerak: semua gambar muncul lewat opasitas/skala/geser/putar).
Isi panel pratinjau netral terang supaya warna motif tidak menipu.
Huruf: judul halaman dan logo IVY memakai IvyAlien (hanya 26 px ke atas); semua judul kecil Nunito 800; isi Nunito; jalur Consolas.
Global: `window.Alien`, awalan kelas `a-`. Contoh yang sudah jadi dan disetujui rasanya: ../penjahit dan ../laut (struktur DOM, API, atribut gerak). Jangan meniru rupanya.
Penanda menu: bila selebar menu, gambarnya diletakkan DI BAWAH tulisan butir; bila kecil (di bawah 100 px), boleh duduk di tepi kanan butir.
Panel: hiasan kaki paling tebal 14 px, dan panel harus tetap bagus setinggi 100 px (dipakai juga untuk kartu pendek tanpa judul).
Tombol utama harus bagus untuk lebar 90 sampai 260 px, kotak isian untuk tinggi 34 sampai 170 px.
Baju: aset/baju-alien.svg (72x72) = baju kemeja motif khas tema, dipakai di judul halaman dan pratinjau.
## Pembagian
- Grup A (alat/alien/umum.py + gen_a.py, komponen/kontrol.js/.css, aset a-* dan baju-alien.svg): tombolUtama, tombolKecil, ukuran, pilihan, centang, slider, isian, pilihanTurun, angka, info
- Grup B (alat/alien/gen_b.py, komponen/ruang.js/.css, aset b-*): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar
- umum.py ditulis Grup A lebih dulu; Grup B memakai tanpa mengubah.

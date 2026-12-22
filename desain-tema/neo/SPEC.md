# Tema "Neo Brutalism": Dinding Pasak
Arah A dari REFERENSI.md (baca bagian 2, 3A, 4, 5, 6; semuanya berlaku). Ini tema BAWAAN Ivy dan wajah asli aplikasinya: garis hitam tebal, bayangan keras,
stabilo #D4FF1E, ungu #9B5CFF. Orang lama harus langsung mengenalinya, tetapi sekarang semuanya benda sungguhan: balok cat tebal, pasak, papan pasak.
Warna DATAR dan garis tegas. Bahan hanya terlihat dari sisi balok, satu garis kilap tipis, dan lubang pasak. Tanpa gradasi, tanpa bayangan lembut.
Penghuni: Si Stabi (spidol stabilo gemuk bertutup ungu). Hanya satu, di jalur atas kanan.
Paling lega dari semua tema: latar nyaris kosong, hiasan hanya 3 bentuk balok di pojok atas kanan dan pojok bawah kanan.
Aturan bersama: ../PANDUAN-TEMA.md; bila berbeda, panduan yang menang (tanpa path/canvas/clip gerak: semua gambar muncul lewat opasitas/skala/geser/putar).
Isi panel pratinjau netral terang supaya warna motif tidak menipu.
Huruf: judul halaman dan logo IVY memakai IvyNeo = Impact bawaan Windows, huruf besar semua (hanya 26 px ke atas); semua judul kecil Nunito 800; isi Nunito; jalur Consolas.
Global: `window.Neo`, awalan kelas `n-`. Contoh yang sudah jadi dan disetujui rasanya: ../penjahit dan ../laut (struktur DOM, API, atribut gerak). Jangan meniru rupanya.
Penanda menu: bila selebar menu, gambarnya diletakkan DI BAWAH tulisan butir; bila kecil (di bawah 100 px), boleh duduk di tepi kanan butir.
Panel: hiasan kaki paling tebal 14 px, dan panel harus tetap bagus setinggi 100 px (dipakai juga untuk kartu pendek tanpa judul).
Tombol utama harus bagus untuk lebar 90 sampai 260 px, kotak isian untuk tinggi 34 sampai 170 px.
Baju: aset/baju-neo.svg (72x72) = baju kemeja motif khas tema, dipakai di judul halaman dan pratinjau.
## Pembagian
- Grup A (alat/neo/umum.py + gen_a.py, komponen/kontrol.js/.css, aset a-* dan baju-neo.svg): tombolUtama, tombolKecil, ukuran, pilihan, centang, slider, isian, pilihanTurun, angka, info
- Grup B (alat/neo/gen_b.py, komponen/ruang.js/.css, aset b-*): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar
- umum.py ditulis Grup A lebih dulu; Grup B memakai tanpa mengubah.

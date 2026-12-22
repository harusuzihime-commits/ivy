# Tema "Dasar Laut": Jendela Palung
Arah A dari REFERENSI.md (baca bagian 2, 3A, 4, dan aturan warna pendar; semuanya berlaku). Aturan bersama: ../PANDUAN-TEMA.md.
Berdiri di galeri akuarium remang di depan jendela raksasa ke laut dalam: hening, luas, bercahaya sedikit.
Palet: palung #071A2E, air #0F4C6B, kaca laut #E6F4F1, tinta #0B2233, pendar #59E3D0, karang #FF8A6B, teks redup #466071.
Cahaya dari kanan atas. Pendar hanya di atas alas gelap. Isi panel pratinjau netral terang supaya warna motif tidak menipu.
Huruf: judul IvyLaut (16 px ke atas), isi Nunito (sudah ada), kode Consolas.
Penghuni hanya tiga: ubur-ubur lentera, gurita kecil, satu kawanan ikan. Makhluk harus digambar halus dan bernyawa (kaca tiup, pendar), bukan kartun datar.
Global: `window.Laut`, awalan kelas `l-`.
## Pembagian
- Grup A (alat/laut/umum.py + gen_a.py, komponen/kontrol.js/.css, aset a-*): tombolUtama, tombolKecil, ukuran, pilihan, centang, slider, isian, pilihanTurun, angka, info
- Grup B (alat/laut/gen_b.py, komponen/ruang.js/.css, aset b-*): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar
- umum.py ditulis Grup A lebih dulu; Grup B memakai tanpa mengubah.

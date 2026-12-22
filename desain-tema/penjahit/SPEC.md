# Tema "Meja Penjahit": Meja Potong Pagi
Arah A dari REFERENSI.md (baca bagian 2, 3A, 4; semuanya berlaku). Aturan bersama: ../PANDUAN-TEMA.md, ini mengalahkan tabel kalau berbeda (tanpa path/canvas: benang dan jahitan = gambar yang muncul lewat opasitas/skala).
Meja potong linen dilihat dari atas, cahaya jendela pagi dari kiri atas. Satu tokoh hidup: Si Jarum dengan seutas benang bata.
Palet: linen #E6DCC8, kertas #FBF6EA, tinta #2A2723, walnut #6B4A32, alas sage #5E7A68, benang bata #B5432F, teks redup #6B6052.
Judul halaman (x 250-700, y 20-80) di atas bidang polos dengan kontras minimal 4,5:1. Isi panel pratinjau netral terang.
Huruf: judul IvyPenjahit (16 px ke atas), isi Nunito, kode Consolas.
Global: `window.Penjahit`, awalan kelas `p-`.
## Pembagian
- Grup A (alat/penjahit/umum.py + gen_a.py, komponen/kontrol.js/.css, aset a-*): tombolUtama, tombolKecil, ukuran, pilihan, centang, slider, isian, pilihanTurun, angka, info
- Grup B (alat/penjahit/gen_b.py, komponen/ruang.js/.css, aset b-*): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar
- umum.py ditulis Grup A lebih dulu; Grup B memakai tanpa mengubah.

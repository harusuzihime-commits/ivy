# Tema "Gelap Gulita": Jaga Malam di Rumah Tua
Arah A dari REFERENSI.md (baca bagian 2, 3A, 4, 5, 6; semuanya berlaku).
Lorong rumah tua lewat tengah malam: gelap hangat, satu sumber cahaya lilin, sunyi, sedikit ganjil. Seram yang halus: yang membuat merinding adalah hal yang diam.
Tidak ada darah, tengkorak, kejutan, atau kedip cepat. Tidak ada biru atau pendar (itu wilayah tema Laut).
Ini satu-satunya tema berpanel GELAP: tulisan tulang di panel cokelat-anggur berlis kuningan kusam (lis #8A6E5A wajib). Cahaya dari lilin di atas kanan.
Tulisan harus tetap paling jelas dari semuanya; gelap hanya suasana. Bidang x 250-700, y 20-80 dinding polos.
Aturan bersama: ../PANDUAN-TEMA.md; bila berbeda, panduan yang menang (tanpa path/canvas/clip gerak: semua gambar muncul lewat opasitas/skala/geser/putar).
Isi panel pratinjau abu netral polos (#2F2C2A) supaya warna motif tidak menipu.
Huruf: judul halaman dan logo IVY memakai IvyGelap (hanya 26 px ke atas); semua judul kecil Nunito 800; isi Nunito; jalur Consolas.
Global: `window.Gelap`, awalan kelas `g-`. Contoh yang sudah jadi dan disetujui rasanya: ../penjahit dan ../laut (struktur DOM, API, atribut gerak). Jangan meniru rupanya.
Penanda menu: bila selebar menu, gambarnya diletakkan DI BAWAH tulisan butir; bila kecil (di bawah 100 px), boleh duduk di tepi kanan butir.
Panel: hiasan kaki paling tebal 14 px, dan panel harus tetap bagus setinggi 100 px (dipakai juga untuk kartu pendek tanpa judul).
Tombol utama harus bagus untuk lebar 90 sampai 260 px, kotak isian untuk tinggi 34 sampai 170 px.
Baju: aset/baju-gelap.svg (72x72) = baju kemeja motif khas tema, dipakai di judul halaman dan pratinjau.
## Pembagian
- Grup A (alat/gelap/umum.py + gen_a.py, komponen/kontrol.js/.css, aset a-* dan baju-gelap.svg): tombolUtama, tombolKecil, ukuran, pilihan, centang, slider, isian, pilihanTurun, angka, info
- Grup B (alat/gelap/gen_b.py, komponen/ruang.js/.css, aset b-*): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar
- umum.py ditulis Grup A lebih dulu; Grup B memakai tanpa mengubah.

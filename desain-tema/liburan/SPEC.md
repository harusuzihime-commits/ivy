# Tema "Pinguin Liburan" (id `liburan`, `window.Liburan`, awalan kelas `l-`)
Sumber rasa: video user (cuplikan: scratchpad/vid/d2fe04.jpg dan vid/b-*.jpg). Tiru BAHASA gambarnya, jangan menyalin gambarnya satu per satu. Beda dari tema Stiker: di sini kartunya abu-putih tenang, hitam pekat dan jingga tiket yang dominan, dan ceritanya perjalanan: bandara, tiket, ombak.
Warna: latar #FFFFFF, kartu #F0F1F6, hitam papan #15161C, jingga tiket #F2602C, kuning matahari #FBCB3C, langit #BFE4FB, laut #3D97E0 dan #1C66B4, pink kamera #F78FBF, hijau #3FC97E. Tulisan #15161C, redup #595C6B.
Benda = gambar bergaris tinta #15161C 3 px, tepi putih potong, bayangan jatuh lembut. Tokoh: pinguin gembul bersyal kain motif jingga-kuning (ciri Ivy).
Huruf: judul halaman dan logo IVY = IvyLiburan: huruf PAPAN JADWAL BANDARA (split-flap). Tiap glif = keping persegi membulat hitam lebar tetap dengan huruf kapital tebal DILUBANGI di tengahnya dan garis lipatan tipis mendatar di tengah keping; huruf kecil sama dengan kapital; spasi = celah kosong. Dibuat sendiri lewat alat/mesin_font.py atau fontTools. Lainnya Nunito 800/600; jalur Consolas.
## Komponen
- Panel: kartu #F0F1F6 sudut 16 px rata, tanpa garis tepi; hiasan maksimal satu titik (mis. stempel paspor pudar di sudut kanan judul). Aset `b-panel-muka.svg`.
- Tombol utama: boarding pass jingga dengan takik bulat kiri-kanan dan kode batang di potongan kanan; tulisan #15161C (kontras 4,5+). Sentuh: potongan kanan miring sedikit; tekan: potongan tiket sobek turun 4 px dan berputar. Mati: abu.
- Tombol kecil: pil putih. Chip ukuran: KURSI pesawat dilihat dari atas, biru muda; sentuh naik; aktif = kursi jingga/hitam tulisan jelas (huruf ukuran harus terbaca, 36 px); mati abu.
- Pilihan: rak abu seperti sakelar mode terbang, penanda = pil hitam dengan pesawat kecil di ujungnya yang meluncur; tulisan aktif putih.
- Centang: lingkaran putih, aktif jingga bertanda centang (skala). Slider: rel hitam di atas putih, knop = MUKA yang berubah dari sedih, biasa, senyum, tertawa mengikuti nilai (aset lain per n0/n25/n50/n75/n100). Angka: pil putih dengan tombol bulat hitam + dan putih −.
- Isian: kartu putih bergaris tipis. Pilihan turun: baris papan jadwal hitam, tulisan putih, panah kuning.
- Kotak gambar: kamera polaroid pink bermuka mungil, fotonya keluar sedikit; sentuh: foto keluar lebih panjang. Yang kecil: hanya bingkai foto.
- Info: pin peta. Jalur: label koper. Lencana: stempel paspor. Pesan: halaman paspor berstempel hijau / merah.
- PROGRES (bintangnya tema): pinguin berselancar di atas ombak; laut di belakangnya terisi dari kiri mengikuti nilai, pinguin + papan geser ke kanan, buih di ujung papan, bendera pantai di ujung kanan. Harus terbaca di lebar 200 sampai 700, tinggi seperti progres neo.
- Menu kiri: hitam #15161C, ikon garis putih 2 px yang rapi, aktif = pil kuning tulisan hitam, ikon hitam; papan judul grup = keping papan jadwal kecil.
- Latar: putih bersih. Penghuni hanya di pita atas kanan (x dari kanan sampai 420 px, y 0..95): jendela langit membulat berisi laut berlapis + pinguin berselancar; pesawat melintas dengan jejak putus-putus. santai: ombak kecil; kerja: ombak tinggi + pesawat lewat; selesai: matahari besar + pinguin mengangkat tangan; masalah: langit abu, hujan, pinguin berpayung; sepi: malam, pinguin tidur di pelampung.
- baju-liburan.svg 72x72: kemeja pantai jingga bermotif daun.
## Pembagian
- Grup A (alat/liburan/umum.py + gen_a.py, font IvyLiburan.ttf ke desain-tema/font dan assets/tema, komponen/kontrol.js/.css, aset a-* dan baju-liburan.svg): tombolUtama, tombolKecil, ukuran, pilihan, centang, slider, isian, pilihanTurun, angka, info
- Grup B (alat/liburan/gen_b.py, komponen/ruang.js/.css, aset b-*, index.html): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar
- umum.py ditulis Grup A lebih dulu (5 menit pertama); Grup B memakai tanpa mengubah.

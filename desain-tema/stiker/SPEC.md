# Tema "Lembar Stiker" (id `stiker`, `window.Stiker`, awalan kelas `s-`)
Sumber rasa: video user (cuplikan: scratchpad/vid/d5e4e7.jpg dan vid/a-*.jpg). Tiru BAHASA gambarnya, jangan menyalin gambarnya satu per satu; semua benda di sini benda toko baju.
Dunia: selembar stiker lucu. Setiap benda = stiker potong: garis tinta tebal #1E1B33, tepi putih tebal mengikuti bentuk, bayangan lembut tipis di bawah. Isi rata warna permen, satu kilau putih kecil, muka mungil (dua titik + senyum + pipi merah muda).
Bidang besar rata dan bersih (kartu permen sudut 18 px, TANPA garis tepi, tanpa bayangan). Yang tebal hanya stikernya. Ini kontras utamanya.
Warna: latar #E6E6EC, tinta #1E1B33, putih kertas #FCFCFE. Permen: biru #8FD0FA, kuning #F8D44C, pink #F68DC2, hijau #93EBB0, jingga #F5AA7A, ungu #C0A5FB, limau #C5F26B, koral #F58989.
Huruf: judul halaman dan logo IVY = IvyStiker (buatan sendiri lewat alat/mesin_font.py: gembul, membulat, counter kecil, seperti huruf balon; angka tetap polos terbaca); lainnya Nunito 800/600; jalur Consolas.
## Komponen
- Panel: `s-panel-muka-0.svg` (putih kertas) + varian warna `s-panel-muka-1..6.svg` (biru, kuning, pink, hijau, jingga, ungu; bentuk identik, hanya warna). Aset diamnya `-0`. Ivy yang memilih varian. Tulis `ivy.json` = {"varian":{"s-panel-muka-0":["s-panel-muka-1",...,"s-panel-muka-6"]}}. Judul panel tinta; hiasan maksimal satu stiker kecil di sudut kanan judul. Isi panel tanpa bidang tambahan.
- Semua kontrol harus enak dilihat di atas putih MAUPUN di atas keenam permen: dasar kontrol = putih, tulisan tinta, aktif = pil tinta dengan tulisan putih (seperti pil "Dad" di video).
- Tombol utama: stiker pink pekat #E8408F tepi putih, tulisan putih tebal bergaris tinta tidak perlu; kontras minimal 4,5 (gelapkan pink bila perlu). Sentuh: ujung kanan bawah stiker terkelupas sedikit (aset) dan miring 1 derajat; tekan: menempel rata, bayangan hilang.
- Tombol kecil: pil putih, sentuh terangkat. Chip ukuran: pil putih, aktif pil tinta. Pilihan: rak putih susu + penanda pil tinta yang meluncur.
- Centang: lingkaran putus-putus tempat stiker; aktif = bintang emas bermuka ditempel (skala dari 1.4 ke 1).
- Slider: rel pita ukur kuning bergaris cm, knop = kancing baju besar bermuka. Angka: kotak putih, tombol +/-.
- Kotak gambar: kotak putih garis putus-putus tempat stiker, di tengahnya stiker kaos kosong bermuka; sentuh: kaos melompat kecil.
- Info: gelembung stiker kecil "i". Jalur: label tinta. Lencana: stiker bintang/limau. Pesan: kartu hijau bintang / koral awan menangis.
- PROGRES (bintangnya tema): anjing dachshund bersweater garis biru-krem di atas pita ukur kuning. Kepala+kaki depan geser ke kanan mengikuti nilai, badan sweater = ubin garis yang memanjang, ekor+kaki belakang diam di kiri. Pada nilai 0 anjingnya pendek, 1 memenuhi pita. Harus terbaca di lebar 200 sampai 700, tinggi seperti progres neo.
- Menu kiri: papan putih kertas, 12 ikon = stiker mini berwarna (masing-masing benda beda: rumah, antrean kertas, kaos pola, gantungan baju, kalender PO, pena vector, kaca pembesar, map, toko, palet, surat, awan update), tulisan tinta; aktif = pil tinta tulisan putih; papan judul grup polos; penanda = bintang kecil atau pil.
- Latar: abu pucat bersih. Penghuni hanya di pita atas kanan (x dari kanan sampai 420 px, y 0..95) dan tepi bawah tipis: awan bermuka, gulungan kain, gunting, mesin jahit kecil. santai: awan senyum + matahari mengintip; kerja: mesin jahit berjalan, gulungan memutar; selesai: bintang emas dan konfeti stiker; masalah: awan gelap tetes air; sepi: awan tidur + bulan.
- baju-stiker.svg 72x72: stiker kaos bermuka bergaris.
## Pembagian
- Grup A (alat/stiker/umum.py + gen_a.py, font IvyStiker.ttf ke desain-tema/font dan assets/tema, komponen/kontrol.js/.css, aset a-* dan baju-stiker.svg): tombolUtama, tombolKecil, ukuran, pilihan, centang, slider, isian, pilihanTurun, angka, info
- Grup B (alat/stiker/gen_b.py, komponen/ruang.js/.css, aset b-* dan s-panel-muka-*, index.html, ivy.json): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar
- umum.py ditulis Grup A lebih dulu (5 menit pertama); Grup B memakai tanpa mengubah.

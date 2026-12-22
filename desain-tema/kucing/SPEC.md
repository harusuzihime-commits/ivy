# Geng Kucing 2: "Rumah Kucing"

Ivy = aplikasi desktop tim marketing baju (Rust/egui). Tema ini membuat setiap kontrol terasa seperti benda di rumah
kucing. Fungsi dan susunan halaman TIDAK berubah. Halaman contoh ini HTML; sesudah disetujui, aset yang sama dipakai egui.

## Aturan teknis (wajib, supaya bisa dipindah ke egui)
1. Semua rupa kontrol berasal dari file SVG di `aset/`, satu file per lapisan/kondisi. Nama: `<komponen>-<lapisan atau kondisi>.svg`.
   Kondisi: diam, sentuh, tekan, aktif, mati. Kalau cuma beda posisi, pakai lapisan yang sama dan gerakkan.
2. SVG dirender resvg: boleh gradient, pattern, clipPath, mask, feGaussianBlur, feTurbulence, feDropShadow, feComposite.
   Tidak boleh <text>, foreignObject, CSS/`<style>`, animasi SMIL, gambar luar, mix-blend-mode CSS.
3. Benda yang melar dibuat 9-slice: beri `data-slice="atas kanan bawah kiri"` (px) di elemen <svg> akar, dan tengahnya aman dilar.
   Di HTML pakai border-image dengan nilai yang sama.
4. Gerak hanya translate, rotate, scale, opacity, tukar gambar, dan path yang digambar ulang lewat JS/canvas (benang).
   Bukan filter CSS, bukan box-shadow CSS, bukan gradient CSS pada kontrol.
5. Tekan 55-70 ms, lepas 220-320 ms dengan pantulan kecil. Hormati prefers-reduced-motion. Keyboard: fokus terlihat, Enter/Spasi/panah jalan.
6. Tanpa pustaka luar, tanpa CDN. Semua gambar buatan sendiri. Jangan menyalin aset dari situs/produk lain.

## Cahaya dan bahan
- Cahaya dari KIRI ATAS, hangat. Tiap benda punya: warna dasar, gradasi lembut, tepi terang kiri-atas, tepi gelap kanan-bawah,
  sisi tebal di bawah (benda punya tinggi), bayangan jatuh lembut ke kanan-bawah, dan tekstur bahan yang halus.
- Garis luar kartun hitam TIDAK dipakai. Bentuk dibaca dari cahaya. Rasa: mainan/miniatur kerajinan tangan, rapi, bukan realistis penuh.
- Bahan: kardus bergelombang (panel), tali sisal (kolom isian), felt/kain bantalan (tombol), kuningan (lonceng), enamel (mangkuk),
  benang wol (slider), kertas label (area baca), kayu birch (rak/menu).

## Warna
tinta #2B2233 | kardus #D8A468, sisi #A9743C, terang #EBC08A | kertas #FFF9EE | dinding #3C8580, gelap #245A58
bantalan pink #F29AA8, sisi #C4637A | felt oranye #F2913D, sisi #B85F1C | wol merah #E2483D | kuningan #E9B43C, gelap #A8741A
kucing: hitam #2B2233, oranye #F2913D, putih #FFF6EA | redup #6A5F72
Teks isi: "Segoe UI" 14-15px warna tinta, kontras minimal 4.5:1. Judul: font `../../assets/tema/IvyKucing.ttf` (nama IvyKucing).
Tekstur tidak boleh lewat di belakang teks kecil dengan kontras kuat.

## Komponen
| Komponen | Benda | Gerak khas |
|---|---|---|
| tombol-utama | bantalan kaki kucing (felt oranye, 4 bantalan jari di atas, label di bantalan besar) | sentuh: jari merekah; tekan: empuk memipih; lepas: cakar keluar sekejap |
| tombol-kecil | kaleng/pouch camilan felt dengan jahitan | tekan: penyok, lepas: membal |
| ukuran (chip S..4XL) | liontin nama kalung kucing; terpilih = lonceng kuningan | lonceng berayun teredam saat dipilih |
| pilihan (tab 2-3 pilihan) | rak kayu dengan bantal; kucing kecil tidur di pilihan aktif | kucing melompat pindah ke pilihan baru |
| centang | kotak kertas + cap kaki tinta | cap turun, menekan, terangkat, tinta tertinggal |
| slider | bola wol di atas alur kayu, benang terulur di jalur yang sudah lewat | bola berputar sesuai jarak, ekor benang bergoyang lalu diam |
| isian | papan garukan sisal berbingkai, area ketik kertas | fokus: tiga bekas cakar muncul di bingkai |
| pilihan-turun | kotak kardus kecil bertutup | buka: tutup kardus terangkat, daftar keluar dari dalam |
| panel | kardus bergelombang dengan selotip dan label kertas | sekali-sekali telinga/mata mengintip dari lubang; ikut kursor |
| menu kiri | tiang panjat kucing: rak bertingkat; menu aktif = papan ditarik keluar | kucing hitam pindah rak ke menu aktif |
| progres | mangkuk enamel + kibble mengisi, kucing makan | kibble jatuh; selesai: mangkuk penuh, kucing kenyang |

## Kontrak kode halaman contoh
- Skrip biasa (bukan module, karena dibuka lewat file://): `komponen/<grup>.js` + `komponen/<grup>.css`.
- Tiap komponen mendaftar: `Kucing.<nama> = (wadah, opsi) => ({ el, nilai(), atur(v) })`, dengan
  `window.Kucing = window.Kucing || {}` di awal file. `wadah` = elemen tempat dipasang; `opsi.ubah(v)` dipanggil saat berubah.
- CSS dibatasi awalan kelas `.k-<nama>`. Tidak menyentuh body/html/:root.
- Aset dirujuk relatif dari halaman `desain-tema/kucing/index.html`: `aset/...`.
- Tiap grup punya halaman uji sendiri `uji-<grup>.html` yang menampilkan semua kondisi berdampingan (?kondisi beku) dan versi hidup.
- Nama dan opsi:
  - tombolUtama {teks, mati, klik}; tombolKecil {teks, mati, klik}; ukuran {daftar, aktif, banyak(bool)}; pilihan {daftar, aktif}
  - centang {teks, aktif}; slider {min, maks, nilai, satuan}; isian {contoh, nilai, lebar}; pilihanTurun {daftar, aktif}
  - panel {judul, selotip(bool), intip(bool)} -> juga .isi (elemen isi); menuKiri {daftar:[{id,teks,ikon,grup}], aktif}; progres {nilai 0..1, teks}
- Ukuran: tombol utama tinggi 44, kecil 32, chip 34, slider 30, isian 34. Panel menyesuaikan isi. Jendela acuan 1280x800.

## Latar (arahan user)
- Tidak harus fotorealistis, tapi tidak boleh flat. Ilustrasi berlapis bergaya miniatur, bahan dan cahayanya sama dengan kontrol.
- Hidup dan interaktif: lapisan bergeser halus mengikuti kursor (kedalaman), cahaya bergerak, benda bereaksi saat disentuh.
- `latar/ruang.jpg` hanya acuan warna, cahaya, dan komposisi; bukan aset jadi.
- Aset: `aset/latar-<lapisan>.svg`, kanvas 1600x1000, tiap lapisan transparan kecuali yang paling belakang.
- Tengah tetap tenang, panel dan teks selalu lebih menonjol. Judul halaman ada di kiri atas (x 250-700, y 20-80): di situ harus gelap dan polos.

## Geng-nya (arahan user: dasar, bukan batas; kembangkan sebagus mungkin)
Latar dihuni 4-5 kucing dengan sifat berbeda di antara buku, rak, dan benang. Mereka memperhatikan pemakai DAN pekerjaannya.
- Oyen (oranye, usil): paling cepat mengikuti kursor, menepuk kursor yang lewat dekat.
- Item (hitam, pengawas): duduk di rak atas, mata mengikuti kursor pelan, paling peduli pekerjaan.
- Mochi (putih, pemalas): tidur di tumpukan buku, membuka satu mata kalau didekati.
- Belang (calico, kutu buku): membaca buku, membalik halaman, mengintip dari atas buku.
- Kecil (abu, penakut): bersembunyi di kardus, tinggal mata yang terlihat, muncul kalau kursor diam lama.
Tidak semua bergerak bersamaan: perhatian berpindah bergiliran dengan jeda berbeda, supaya terasa hidup dan tidak mengganggu.
API: `Kucing.latar(wadah).suasana(nama)` dengan nama: `santai`, `kerja` (antrian berjalan: semua menoleh ke bilah progres),
`selesai` (bersorak sebentar), `masalah` (telinga turun, menoleh ke pesan error), `sepi` (pemakai diam > 60 detik: satu per satu tertidur).

## Status dan kejutan tambahan (gaya disetujui user 22 Des 2026; aktivitas di luar arahan boleh ditambah)
Dikerjakan saat penyatuan, sesudah semua grup selesai. Semuanya terikat kejadian nyata di Ivy, bukan hiasan acak:
- file diseret ke jendela: telinga geng tegak, kardus panel membuka tutupnya; dijatuhkan: "hap", tutup menutup;
- ekspor selesai: cap kaki tercetak di label kertas panel;
- job pertama hari itu: kucing meregang di menu; lewat jam 17: lampu menyala dan sinar jendela berubah jingga;
- mengetik di kolom isian: ekor yang menjuntai di atas panel ikut mengetuk;
- tombol yang sama diklik berkali-kali: Oyen menoleh curiga.
Aturan: paling banyak satu kejutan dalam satu waktu, tidak menutup tulisan, tidak menunda klik, mati bersama saklar "Hiasan bergerak".

## Susunan TERKUNCI (arahan user: jangan bikin user bingung)
- Letak, urutan, tulisan, ukuran area klik, dan jumlah kontrol sama persis dengan Ivy sekarang. Hanya rupa dan gerak yang berubah.
- Acuan: `promo/tema-kucing.jpg` (halaman Layout pola) dan halaman yang sama di Ivy dev. Lebar menu, kolom, dan jarak mengikuti itu.
- Tidak boleh menambah, membuang, atau memindah menu dan tombol. Hiasan tidak boleh terlihat seperti tombol dan tidak menerima klik.
- Menu kiri dari atas: logo IVY + tombol ciutkan, "Asisten tim marketing", TOKO AKTIF + pilihan toko, KERJA, GAMBAR, lalu versi di paling bawah.

## Komponen tambahan (grup "isi": komponen/isi.js, komponen/isi.css)
| Komponen | Benda | Gerak khas |
|---|---|---|
| kotakGambar {teks, ket, tinggi, besar(bool), klik, seret} | kardus kecil terbuka dengan ikon baju; atur({gambar}) mengganti isinya dengan foto | berkas melayang di atasnya: tutup terbuka, dua telinga muncul; dijatuhkan: tutup menutup |
| angka {nilai, langkah, desimal, min, maks} | label kaleng makanan dengan roda angka, bisa diseret kiri-kanan dan diketik | digit bergulung |
| info {teks} | lonceng/koin kuningan kecil bertanda "i", 22 px | bergoyang, balon keterangan dari kertas |
| jalur {teks} | label pengiriman kardus, huruf mono, dipotong di depan dengan "…" | - |
| pemisah {} | seutas benang wol tipis dengan simpul | - |
| lencana {teks} | potongan washi tape | - |
| pesan {teks, jenis: "biasa"/"masalah"} | kertas tempel; masalah: ada bekas cakar | jatuh menempel |

## Huruf (arahan user: huruf boleh diganti supaya cocok dengan aset, tapi harus jelas dan berhubungan)
Tiap tema punya tiga peran huruf, semuanya disertakan di Ivy dan lisensinya boleh dipakai komersial (SIL OFL atau buatan sendiri):
1. JUDUL: huruf khas tema (kucing: IvyKucing). Hanya untuk ukuran 16 px ke atas, tidak untuk angka penting atau kode.
2. ISI: huruf terbaca yang satu rasa dengan bahannya. Dipakai untuk menu, tombol, label, keterangan, dan angka.
3. KODE: mono yang membedakan 0/O, 1/l/I, 5/S, 8/B. Dipakai untuk kode produk, jalur folder, dan ukuran piksel.
Syarat ISI: terbaca di 12 px, 0/O dan 1/l/I beda, tebal 400-700 tersedia, lebar tidak lebih dari +6% dari Segoe UI
(supaya susunan tidak bergeser), huruf besar-kecil biasa untuk kalimat.

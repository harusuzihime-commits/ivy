# Tema "Saku": mesin meja kerja
Sumber gaya: kit milik user, `SakuKit.zip` (index.html, material.css, panel.js). User minta kit ini jadi salah satu tema Ivy.
Ivy tetap Ivy: ambil bahan, warna, dan rasa tekannya. Jangan pakai nama/logo "Saku", "OpenBot", atau gambar di Bandingkan.html.

## Yang sama dengan tema kucing
Baca `../kucing/SPEC.md` untuk: Aturan teknis, Kontrak kode, Susunan TERKUNCI, Komponen tambahan, dan Huruf. Semua itu berlaku di sini dengan perubahan:
- API sama persis (`Kucing.<nama>` menjadi `Saku.<nama>`), supaya `index.html` cukup mengganti nama. Kelas CSS diawali `s-` (contoh `.s-panel`).
- Ukuran luar tiap komponen dan posisi menu sama dengan versi kucing yang sekarang (lihat komponen/*.css di folder kucing).
- Rupa tetap dari `aset/*.svg` yang dibangkitkan skrip di `alat/saku/`. CSS hanya menata dan menggerakkan. TANPA feTurbulence (halaman turun ke ~1 fps); butiran halus pakai titik vektor.
- Hindari CSS filter, box-shadow, dan gradient pada kontrol; bayangannya digambar di SVG.
- Kurva di path SVG ditulis eksplisit (satu perintah C per segmen, pakai koma). Uji di mesin gambar Ivy:
  `/d/Rust/target-ivy/debug/ivy.exe --uji-svg <folder svg> <folder png>` lalu bandingkan dengan Chrome.

## Bahan dan cahaya
Cahaya dari kiri atas. Badan plastik doff berbutir halus, tepi atas terang, tepi bawah gelap, tebal terlihat.
Dasar #151517, meja #19191A, gading #EBE8DF, oranye #FF6825, ungu #C7A9F9, gelap #2B2A2F, tinta #242328, LED kuning #FFE98A.
Oranye hanya untuk aksi utama dan yang aktif. Ungu hanya untuk pilihan sekunder. Sisanya gading dan gelap.
Tekan 55 ms turun, lepas 240 ms dengan sedikit pantulan. Area klik diam, hanya tutupnya (cap) yang bergerak.

## Lega (arahan user: tema kucing "kadang terlalu penuh")
Satu detail mesin per area. Kontrol yang diam terlihat tenang; lampu, kabel, dan gerak muncul karena sentuhan atau pekerjaan.
Sekrup maksimal dua per panel. Tidak ada tulisan hiasan tambahan.

## Komponen
| Komponen | Benda | Gerak |
|---|---|---|
| menuKiri | Badan gelap; menu diam = teks + LED mati kecil. Menu aktif = tombol gading yang tertekan dengan LED menyala | Satu kabel oranye di tepi kiri mencolok ke menu aktif; saat pindah, ujungnya berayun ke soket baru (pegas teredam) |
| panel | Pelat badan mesin, judul tercetak. opsi `rupa`: 'gading' (kiri, kanan) atau 'layar' (pratinjau: bingkai gelap, isi netral terang supaya warna motif tetap benar) | Kilau tipis mengikuti kursor |
| tombolUtama | Tutup oranye tebal di ceruk hitam + LED | Turun, LED menyala |
| tombolKecil | Tutup gading atau ungu, lebih tipis | Turun |
| ukuran | Tujuh tutup kecil di satu ceruk; aktif = turun + LED | Turun berurutan rapi |
| pilihan | Sakelar geser dua/tiga posisi | Tutup meluncur dan mengunci |
| centang | Tombol kunci kotak kecil dengan LED | Klik masuk/keluar |
| slider | Fader dengan garis ukur | Tutup fader ikut jari |
| isian | Slot kertas label di bingkai gelap | Tepi menyala saat fokus |
| pilihanTurun | Slot dengan struk; daftar keluar sebagai kertas struk bergerigi | Kertas tercetak turun |
| kotakGambar | Slot kartrid; foto masuk sebagai kartrid | Kartrid meluncur masuk dan mengunci |
| angka | Jendela angka balik (flip) dengan roda gerigi di kiri dan kanan; tetap bisa diketik | Digit yang berubah saja yang membalik |
| info | Tombol bulat kecil; balon = layar kecil gelap | Tekan |
| jalur | Pita label cetak | Tarik sedikit saat disentuh |
| pemisah | Alur tipis di plastik | Diam |
| pesan | Struk kecil keluar dari slot | Tercetak |
| progres | Layar titik kecil + persen angka balik; denyut cahaya berjalan di kabel | Selesai: layar tersenyum |

## Latar dan yang hidup
Meja gelap tenang dengan butiran dan cahaya lampu meja yang bergeser halus mengikuti kursor. Di kanan atas halaman (tempat rak kucing) ada satu
layar titik panjang berisi wajah piksel asli buatan kita: mata melirik kursor, berkedip, mengantuk kalau sepi, serius saat kerja, senang saat selesai,
bingung saat ada masalah. `Saku.latar(wadah,opsi)` mengembalikan `suasana(nama)` seperti versi kucing. Wajah jangan meniru bentuk wajah di kit persis.
Ide tambahan yang boleh: jam di layar saat sepi, wajah mengikuti ketikan, kabel bergoyang kalau disenggol.

## Pembagian file
- Grup A (alat/saku/gen_a.py, komponen/kontrol.js/.css): tombolUtama, tombolKecil, ukuran, pilihan, centang, slider, isian, pilihanTurun, angka, info
- Grup B (alat/saku/gen_b.py, komponen/ruang.js/.css): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar
- Resep bahan bersama: alat/saku/umum.py (ditulis Grup A lebih dulu; Grup B memakainya, tidak mengubahnya). Awalan aset: a- dan b-.

# Panduan bersama semua tema Ivy
`alat/kulit.py <id>` membaca halaman contoh tiap tema dan mengubah lapisan DOM menjadi data untuk Ivy (egui). Jadi halaman contoh ADALAH sumbernya.
Yang tidak bisa dibaca alat itu tidak akan muncul di Ivy.

## Wajib supaya terbaca
1. Setiap rupa = `<img src="aset/x.svg">` atau elemen dengan `background-image`/`border-image` dari `aset/`. DILARANG: canvas, `<svg>` inline,
   mask, clip-path, filter, box-shadow, gradient CSS, feTurbulence, feGaussianBlur, teks di dalam SVG, `border`/warna latar CSS sebagai rupa.
2. Keadaan dibekukan lewat `opsi.kondisi`: 'sentuh','tekan','aktif','fokus','mati'. Hasil diamnya langsung benar tanpa menunggu interaksi.
   Item di dalam komponen (chip, opsi, butir menu) memakai kelas `is-sentuh`, `is-tekan`, `is-aktif`, `is-fokus`, `is-mati`.
3. Gerak antar keadaan hanya geser, skala, putar, opasitas, dan ganti aset. Keadaan berubah halus karena Ivy menginterpolasi nilainya.
4. Nilai: `slider` dan `progres` harus benar bila dibuat langsung dengan `nilai` 0, 25, 50, 75, 100 (slider) atau 0..1 (progres).
5. Latar: `latar(wadah,{suasana})` menampilkan suasana itu seketika. Semua penghuni adalah lapisan `<img>`; posisinya mengikuti lebar/tinggi
   wadah secara linear (jangkar kiri/kanan/atas/bawah, atau penuh). Suasana: santai, kerja, selesai, masalah, sepi.
6. Gerak hidup ditulis sebagai atribut pada elemen, dan JS halaman contoh membaca atribut yang sama:
   - `data-para="10"`: paralaks, geser maksimum px mengikuti kursor
   - `data-lirik="2"`: geser maksimum px ke arah kursor (pupil, kepala)
   - `data-kedip="4.3"`: kelopak: hanya terlihat sekejap tiap 4,3 detik. `data-kedip="-4.3"`: kebalikannya (mata terbuka, hilang sekejap)
   - `data-gerak="jenis besar periode fase"`: ngapung (px naik-turun), geser (px kiri-kanan), ayun (derajat, di transform-origin), denyut (faktor
     skala, mis. 0.04), pudar (0..1 opasitas berkurang), lewat (px jarak tempuh, sekali per periode). Boleh dua, pisahkan dengan `;`
   - `data-tari="..."`: format sama, hanya hidup saat antrian bekerja
7. Nama elemen: awalan kelas = huruf awal id tema (`s-`, `l-`, `p-`, ...). Butir menu `.X-menuKiri__butir`, papan judul grup `.X-menuKiri__papan`,
   penanda yang pindah ke menu aktif `.X-menuKiri__penanda`, latar menu `.X-menuKiri__alas` (berisi semua lapisan badan menu yang diam).

## Susunan terkunci
Posisi, urutan, tulisan, dan jumlah kontrol sama dengan `kucing/index.html`. Ukuran luar komponen sama dengan kucing. Tujuh chip S..4XL muat di 274 px.

## Lega
Satu detail per area. Menu diam = ikon + teks polos. Panel hampir polos. Tidak ada makhluk di dalam kolom kanan. Teks kontras minimal 4,5:1, minimal 12,5 px.

## Uji
- Mesin gambar Ivy: `/d/Rust/target-ivy/debug/ivy.exe --uji-svg <folder svg> <folder png>`, bandingkan dengan Chrome. Tulis kurva path dengan koma.
- `py -3.12 alat/kulit.py <id>` harus selesai dengan `gagal: []` (memperbarui assets/kulit/<id>.zip).
- Satu browser headless, satu ukuran, skrip cek di bawah satu menit. Tidak menjalankan cargo, tidak commit, tidak mengunduh.
- Jangan mengirim nama toko, nama user, atau isi proyek ke layanan luar (termasuk lewat alamat URL).

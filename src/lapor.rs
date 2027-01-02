//! Catatan error, tanda crash, laporan ke GitHub Issues, dan catatan "apa yang baru".
//!
//! Token laporan (fine-grained, hanya Issues: tulis di repo ivy) dibaca saat build dari
//! variabel lingkungan IVY_TOKEN_LAPOR dan disamarkan oleh build.rs; tidak pernah ada di kode sumber.

use anyhow::{Context, Result, bail};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

use crate::update;

/// Tanggal rilis tiap versi, untuk riwayat perubahan di halaman Tentang.
pub const TANGGAL: &[(&str, &str)] = &[
    ("1.8.3", "2 Jan 2027"),
    ("1.8.2", "2 Jan 2027"),
    ("1.8.1", "2 Jan 2027"),
    ("1.8.0", "31 Des 2026"),
    ("1.7.0", "31 Des 2026"),
    ("1.6.0", "31 Des 2026"),
    ("1.5.1", "28 Des 2026"),
    ("1.5.0", "28 Des 2026"),
    ("1.4.5", "26 Des 2026"),
    ("1.4.4", "24 Des 2026"),
    ("1.4.3", "24 Des 2026"),
    ("1.4.2", "23 Des 2026"),
    ("1.4.1", "22 Des 2026"),
    ("1.4.0", "22 Des 2026"),
    ("1.3.1", "22 Des 2026"),
    ("1.3.0", "22 Des 2026"),
    ("1.2.9", "22 Des 2026"),
    ("1.2.8", "19 Des 2026"),
    ("1.2.7", "19 Des 2026"),
    ("1.2.6", "19 Des 2026"),
    ("1.2.5", "19 Des 2026"),
    ("1.2.4", "18 Des 2026"),
    ("1.2.3", "18 Des 2026"),
    ("1.2.2", "18 Des 2026"),
    ("1.2.1", "18 Des 2026"),
    ("1.2.0", "18 Des 2026"),
    ("1.1.0", "18 Des 2026"),
    ("0.1.9", "18 Des 2026"),
    ("0.1.8", "18 Des 2026"),
    ("0.1.7", "18 Des 2026"),
    ("0.1.6", "18 Des 2026"),
    ("0.1.5", "18 Des 2026"),
    ("0.1.4", "17 Des 2026"),
];

/// Catatan perubahan per versi: tampil sekali setelah update, dan selalu bisa dibuka di halaman Tentang.
pub const APA_BARU: &[(&str, &[&str])] = &[
    (
        "1.8.3",
        &[
            "Layout Pola: nama folder ekspor bisa diganti untuk tiap gambar. Ivy mengingatnya, dan mockup gambar itu ikut masuk ke folder yang sama.",
            "Lokasi hasil bisa dipindah langsung dari halaman Layout Pola lewat tombol Ganti lokasi.",
        ],
    ),
    (
        "1.8.2",
        &[
            "Layout Pola: enam tombol rata seperti Align di Corel. Gambar langsung pas ke tepi kiri, kanan, atas, bawah, atau tengah panel yang dipilih.",
            "Huruf cepatnya sama dengan Corel: L kiri, R kanan, T atas, B bawah, C tengah kiri-kanan, E tengah atas-bawah.",
        ],
    ),
    (
        "1.8.1",
        &[
            "Vector, Halftone, Upscale, dan Konversi: sesudah selesai langsung terlihat hasilnya tersimpan di mana, lengkap dengan tombol Buka folder hasil dan Buka hasilnya.",
            "Folder simpannya sekarang terlihat dari awal dan bisa diganti sebelum memilih gambar.",
            "Upscale di komputer tanpa kartu grafis yang cocok langsung memakai cara biasa, tanpa error berulang.",
        ],
    ),
    (
        "1.8.0",
        &[
            "Muka kucing sekarang ikut kegiatannya: panik waktu diangkat, senyum merona waktu dielus, menggeram waktu marah, mengedip waktu melet, dan seterusnya.",
            "Pet bisa tarung: pasang kuda-kuda, saling cakar, bergumul di awan debu, lalu yang kalah terpental dan pusing.",
            "Pet bisa romantis: mendekat, tempel pipi, saling jilat, lalu tidur berdampingan atau joget bareng.",
            "Keduanya muncul sesekali kalau kucingnya dua atau lebih, atau lewat klik kanan: Ajak tarung dan Ajak romantis.",
            "Lempar kucing kencang ke samping: kadang dia nempel gepeng di tepi layar, lalu merosot pelan-pelan.",
            "Tiga isian suara baru: Tarung, Romantis, dan Nempel di tembok.",
        ],
    ),
    (
        "1.7.0",
        &[
            "Pet tidak hilang lagi saat Ivy ada di depan, saat Ivy diminimalkan lalu dibuka, atau saat ikon di taskbar disorot.",
            "Kucing bisa ditaruh di atas panel Ivy. Kalau jendela tempatnya bertengger ditutup sebentar, dia melompat balik waktu jendelanya dibuka lagi.",
            "Mainan pet: squishy, bola benang, tikus, dan ikan. Bisa dipencet, dilempar, penyet di tembok, dan dikejar kucing.",
            "Kucingnya juga bisa dilempar, dan gepeng kalau kena tepi layar.",
            "Pergantian gerakan kucing jauh lebih halus: berdiri dulu, berbalik badan, baru lanjut.",
            "Suara pet buatan sendiri: rekam atau unggah suara untuk 14 kejadian. Bawaannya tetap hening.",
        ],
    ),
    (
        "1.6.0",
        &[
            "Menu baru: Pet. Delapan kucing 3D (Ivy, Oyen, Boba, Bimbim, Momo, Cimoy, Keju, Moka) yang hidup di atas taskbar dan jendela lain, dengan 32 gerakan. Bisa dielus, diklik, diangkat, dan disuruh lewat klik kanan. Nyalakan di menu Pet.",
            "Pet muncul besar dan melambai kalau komputer didiamkan. Waktunya bisa diatur atau dimatikan. Antrian selesai: mereka ikut senang.",
            "Menu baru: Halftone & DTF. Sembilan bentuk raster, dan mode DTF yang melubangi warna kaos jadi transparan.",
            "Vector: hasilnya lebih bersih, garisnya bisa ditampilkan, dan warnanya bisa diganti dengan klik langsung di gambar.",
            "Layout Pola: logo bisa ditempel di tiap panel.",
            "Warna yang dipilih di Layout Pola sekarang sama dengan hasil ekspornya.",
            "Tampilan lebih rapi saat jendela Ivy dikecilkan: pratinjau selalu di tengah dan menunya melipat sendiri.",
        ],
    ),
    (
        "1.5.1",
        &[
            "Kalender lebih rapi: isinya hanya tanggal yang penting untuk jualan, dan kotaknya diberi warna supaya langsung terlihat. Kapan menyiapkan motif, menaikkan produk, dan ganti dekorasi ada di popup detailnya.",
            "Klik tanggal mana saja untuk popup detail: jadwal tiap musim, dekorasi, ide motif, dan tugasnya.",
            "Hari yang tidak berpengaruh ke jualan baju tidak ditulis lagi di kalender. Angkanya tetap merah kalau libur.",
            "Rencana tahunan diringkas jadi 12 kartu grand tema dalam satu layar. Catatan sendiri ditulis di tab Catatan.",
            "Pola baru 28 Desember untuk Koko, Slim Fit dan Kemeja Slim Fit, dewasa dan anak. Lengan panjang sekarang tanpa manset.",
            "Kerah Koko dan Slim Fit sekarang terisi motif, tidak lagi putih polos. Dua kerah Kemeja Slim Fit Panjang juga sudah searah.",
            "Kursor hewan: enam warna kucing, shiba, kelinci atau hamster yang mengejar mouse, menepuk saat klik, berguling saat scroll, ikut mengetik, tidur saat ditinggal, dan bisa diangkat. Ada juga penunjuk laser, titik hitam, dan efek klik. Nyalakan di menu Tampilan.",
            "Mockup: motif bisa dicermin kiri-kanan atau atas-bawah, untuk semua bagian sekaligus atau satu bagian saja.",
            "Layout Pola: di Susunan cetak, depan kanan dan kiri sekarang bergeser bareng seperti di Editorial. Mau satu sisi saja? Hilangkan centang 'Depan kanan & kiri bareng'.",
        ],
    ),
    (
        "1.5.0",
        &[
            "Menu baru: Kalender. Libur nasional, cuti bersama, tanggal kembar dan hari penting 2027 sudah terisi, termasuk cutoff rekap penjualan tiap tanggal 26 dan gajian di akhir bulan. Tugas dan acara sendiri bisa ditambah di tanggalnya.",
            "Rencana tahunan: tema promo dan ide motif tiap bulan, bisa diubah. Tugas persiapannya bisa dibuat otomatis dengan jadwal mundur.",
            "Tugas dan catatan, lengkap dengan ringkasannya di Beranda.",
            "Sesudah update, demo fitur baru langsung jalan di layar. Muncul sekali saja; bisa diulang dari Tentang & update.",
        ],
    ),
    (
        "1.4.5",
        &[
            "Antrian: panel belakang tidak lagi mengambil motif dari file bernama mirip. Sebelumnya, belakang XLP72 bisa memakai gambar XLP722, XLP72(2) atau XLP72 2 yang ada di folder yang sama.",
            "Kalau motif belakang memang beda, beri nama berakhiran bel, blk atau back, misalnya \"XLP72 bel\". Nama file yang dipakai tertulis di log antrian.",
            "Di Layout Pola dan Mockup, \"XLP72 2\" tetap dianggap motif belakang; \"XLP722\" dan \"XLP72(2)\" tidak lagi.",
            "Kalau pernah ekspor lewat Antrian, cek lagi panel belakangnya sebelum dicetak.",
        ],
    ),
    (
        "1.4.4",
        &[
            "Layout: panel polos dengan warna Latar sekarang selalu sama antara layar dan hasil ekspor. Sebelumnya, di motif yang dua warnanya hampir seimbang, lengan bisa hitam di layar tapi putih di file cetak.",
            "Kalau pernah ekspor dengan warna Latar, cek lagi filenya sebelum dicetak.",
        ],
    ),
    (
        "1.4.3",
        &[
            "Pola Kemeja Lebar diperbarui (Revisi dan Anak, biasa dan hemat): lengan lebih sempit, kerah disesuaikan. Setelan desain lama tetap terpakai.",
            "Pola Kemeja Lebar lama dan Kemeja Lebar Lekuk dihapus. Kemeja Lebar dewasa dan anak sekarang satu pilihan Model.",
            "Tema baru: Anime. Tombol jaket kulit bergesper emas dan bola voli, gambar latarnya kamu pilih sendiri.",
            "Saat Ivy dipasang atau diperbarui, sekarang ada bilah progres sampai Ivy terbuka lagi.",
            "Update tidak langsung menyerah kalau antivirus sedang memeriksa file pemasang. Ivy menunggu lalu mencoba lagi.",
            "Kalau update tetap gagal, Ivy menyebut alasannya dan ada tombol Unduh lewat browser.",
        ],
    ),
    (
        "1.4.2",
        &[
            "Dua tema baru: Lembar Stiker dan Pinguin Liburan. Pilih di menu Tampilan.",
            "Mockup: bayangan PSD tidak lagi menghitam atau menutup seluruh gambar, dan lebih banyak efek Photoshop yang didukung.",
            "Mockup dan Layout jauh lebih ringan, terutama di PC lama. Gambar besar dibuka tanpa membuat Ivy macet, dan motif langsung mengikuti selagi kamu menggeser bagian baju.",
            "Ekspor dan antrian lebih cepat: beberapa ukuran dikerjakan sekaligus, kualitas file tetap sama persis.",
            "Halaman Toko memeriksa PSD mockup dan memberi tahu kalau tampilannya bisa beda dari Photoshop.",
            "Mencocokkan motif dengan foto mockup acuan lebih cepat.",
            "Upscale memberi tahu kalau AI tidak bisa jalan di PC itu. Sebelumnya diam-diam memakai cara biasa.",
            "Cek update tidak lagi salah bilang sudah versi terbaru saat GitHub membatasi pengecekan. Ivy juga mengecek ulang tiap 2 jam selama dipakai.",
            "Unduhan update punya bilah progres dengan persen dan ukuran. Kalau terputus, ada tombol Coba lagi.",
            "Riwayat perubahan semua versi bisa dibuka kapan saja di Tentang & update.",
        ],
    ),
    (
        "1.4.1",
        &[
            "Layout Pola: gambar yang dicermin sekarang sama di semua ukuran, termasuk pola hemat. Sebelumnya cermin kanan-kiri bisa jadi atas-bawah di potongan yang diputar di kain.",
            "Depan kanan & kiri tidak lagi meleset jauh di ukuran lain kalau gambarnya diputar miring.",
            "Plaket Koko dan Slim Fit ukuran besar tidak lagi terbalik arah.",
            "Pernah menyetel satu ukuran khusus karena cerminnya terbalik? Cek lagi ukuran itu sebelum ekspor.",
        ],
    ),
    (
        "1.4.0",
        &[
            "Tujuh tema digambar ulang dari nol, ditambah tema baru Neo V.2. Tampilan bawaan Ivy tetap seperti biasa. Tombol, menu, slider, kotak gambar dan latarnya punya bentuk dan gerak sendiri di tiap tema itu.",
            "Latarnya hidup dan ikut suasana kerja: ada kucing, beruang, gurita, alien dan lilin yang bereaksi saat antrian jalan, selesai atau gagal.",
            "Huruf judul dan tulisan isi di tema-tema itu memakai huruf yang lebih jelas dibaca.",
            "Di tema-tema itu, menu kiri menciut sendiri saat jendela kecil supaya halaman tidak berdesakan.",
            "Kaca Hujan, Warung Malam, Mesin Dingdong dan Kerajaan Jamur dibuang, begitu juga menu Wallpaper. Yang memakainya kembali ke Neo Brutalism.",
            "PC terasa berat? Matikan Hiasan bergerak di menu Tampilan.",
        ],
    ),
    (
        "1.3.1",
        &["Lapor & saran bisa kirim foto: pilih gambar, tempel dengan Ctrl+V, atau seret ke halamannya. Sampai 5 foto, dikecilkan otomatis, dan tidak terlihat publik."],
    ),
    (
        "1.3.0",
        &[
            "Tampilan Ivy bisa diganti: 10 tema baru, dari Geng Kucing sampai Stasiun Alien. Buka menu Tampilan atau tombol Ganti tampilan di Beranda.",
            "Bisa pakai wallpaper sendiri, diredupkan atau diburamkan. Ukuran tampilan bisa kecil, normal atau besar.",
            "PC terasa berat? Matikan Hiasan bergerak di menu Tampilan. Punya ide tema? Tekan Request tema.",
        ],
    ),
    (
        "1.2.9",
        &[
            "Mockup: background, bayangan, dan hiasan di luar baju sekarang mengikuti gambar Photoshop-nya, jadi tidak lagi hilang atau putih. Simpan PSD dengan pilihan Maximize Compatibility menyala.",
            "Layout Pola: kotak kode menyesuaikan panjang kodenya, tidak lagi kepanjangan.",
        ],
    ),
    (
        "1.2.8",
        &[
            "Layout Pola: pelapis Kemeja Lebar Revisi ukuran 3XL dan 4XL, serta plaket Koko Anak 3XL, tidak lagi terbalik. Motifnya sekarang tegak sama seperti ukuran lain.",
        ],
    ),
    (
        "1.2.7",
        &[
            "Popup Apa yang baru sekarang bisa di-scroll, jadi tombol Mantap selalu kelihatan walau update dari versi lama sekali. Bisa juga ditutup dengan Esc.",
        ],
    ),
    (
        "1.2.6",
        &[
            "Vector dan Upscale ditata ulang: setelan di kiri, pratinjau besar di kanan, tidak lagi terpotong di pinggir jendela.",
            "Vector: jumlah warna bisa dipilih 4, 6, 8, 12, 16 atau Bebas (bawaan 8), jadi hasilnya lebih bersih untuk Corel dan sablon.",
            "Pratinjau bisa di-zoom dengan roda mouse atau tombol + dan -. Sisi vector tetap tajam saat di-zoom, plus info jumlah warna, bentuk dan ukuran file.",
            "Banyak file sekaligus: daftar file dengan status masing-masing, klik untuk melihat pratinjaunya.",
            "Upscale lebih cepat: pratinjau hanya memproses potongan tengah, dan banyak file diproses AI dalam sekali jalan.",
        ],
    ),
    (
        "1.2.5",
        &[
            "Layout Pola: Cermin kiri-kanan dan atas-bawah sekarang hanya membalik motif di dalam panel. Bentuk polanya tetap tegak di layar.",
        ],
    ),
    (
        "1.2.4",
        &[
            "Layout Pola: depan kanan dan depan kiri sekarang bisa beda, misalnya satu bermotif dan satu polos. Geser, putar dan skala keduanya tetap menyambung.",
            "Warna Latar untuk panel polos sekarang memakai warna yang paling banyak di mentahan, bukan warna pojok gambar.",
        ],
    ),
    (
        "1.2.3",
        &[
            "Layout Pola: 14 pola baru, yaitu Kemeja Lebar, Kemeja Lebar Lekuk, Kemeja Slim Fit, Slim Fit dan Koko, untuk dewasa dan anak, lengan pendek dan panjang, plus versi hemat.",
            "Pilih pola cukup dengan ketuk: Model, Usia, Lengan, Versi. Pilihan yang tidak tersedia tampil pudar.",
            "Pola lama Templates Lookcool, Templates Exelpe, Pola 120 dan Default dihapus.",
        ],
    ),
    (
        "1.2.2",
        &[
            "Layout Pola: tombol Ekspor sekarang memasukkan layout ke antrian dan langsung bisa dipakai lagi, jadi bisa lanjut ke motif berikutnya tanpa menunggu.",
            "Antrian dikerjakan satu per satu di latar; progresnya tampil di bawah tombol Ekspor dan di halaman Antrian.",
        ],
    ),
    (
        "1.2.1",
        &[
            "Mockup: lengan, kerah atau bagian lain bisa diblok satu warna polos (misalnya lengan hitam), lipatan kain tetap ada.",
            "Pratinjau mockup jauh lebih cepat saat menggeser motif, sekitar 1 detik.",
        ],
    ),
    (
        "1.2.0",
        &[
            "Halaman Mockup baru: gambar di kiri, pratinjau langsung di tengah, pengaturan dan simpan di kanan.",
            "Badan, lengan, kerah dan kelim dikenali otomatis dan bisa digeser atau diperbesar sendiri-sendiri.",
            "Pratinjau bisa ganti depan atau belakang. Kalau motif belakang kosong, belakang memakai motif depan.",
            "PSD mockup depan+belakang dalam 1 file didukung, hasilnya 3 gambar.",
            "Mentahan 2 untuk bagian belakang di Layout Pola, terpasang otomatis kalau ada file \"<nama> 2\" atau \"<nama> bel\".",
            "Drop shadow dan Brightness/Contrast di PSD mockup ikut tampil.",
            "Mockup dengan motif besar jauh lebih cepat.",
        ],
    ),
    (
        "1.1.0",
        &[
            "Hasil ekspor sekarang sama persis dengan yang kamu atur di layar, semua ukuran.",
            "Warna mentahan CMYK dipakai apa adanya, termasuk hitamnya, tidak diubah lagi.",
            "Ukuran 4XL diperbaiki.",
        ],
    ),
    (
        "0.1.9",
        &[
            "Pelapis di hasil ekspor sekarang sama dengan yang tampil di layar.",
            "Kerah kanan dan kiri bisa diatur terpisah.",
            "Panel polos bisa diberi warna: ambil dari gambar, roda warna, atau kode hex.",
            "Tulisan KANAN / KIRI di ujung bawah lengan.",
            "Lapor & saran sudah bisa terkirim; catatan error bisa dikirim otomatis (dengan izinmu).",
        ],
    ),
    (
        "0.1.8",
        &[
            "Editorial: depan kanan dan kiri tidak tertukar lagi setelah skala diubah.",
            "Ubah skala, putar, cermin atau geser salah satu depan, pasangannya ikut berubah.",
        ],
    ),
    (
        "0.1.7",
        &[
            "Ukuran 4XL untuk Kemeja Lebar Revisi & Hemat.",
            "Editorial: depan kanan dan kiri menyatu jadi satu badan depan dan digeser bersama; panel lain disusun di bawah.",
            "Peringatan gambar kecil sekarang dihitung dari ukuran mentahan asli.",
        ],
    ),
    (
        "0.1.6",
        &[
            "Layout pola tampil editorial: panel ditegakkan, depan dan belakang berjajar rapat dengan kelim sejajar. Hasil ekspor tetap susunan cetak.",
            "Pilihan Tampilan Editorial / Susunan cetak di panel kanan Layout.",
            "Gambar mentahan besar (di atas 50 MB) sekarang bisa dibuka.",
        ],
    ),
    (
        "0.1.5",
        &[
            "Lapor & saran: kirim keluhan atau ide langsung dari Ivy, catatan error ikut terlampir.",
            "Ivy mencatat error dan crash sendiri, jadi masalah bisa dilacak.",
            "Kartu \"Apa yang baru\" seperti ini muncul sekali setiap habis update.",
        ],
    ),
    (
        "0.1.4",
        &[
            "Antrian job: seret banyak folder / gambar sekaligus, layout semua ukuran + mockup jadi otomatis.",
            "Mockup depan/belakang jadi acuan: skala, posisi dan cermin dipetakan otomatis.",
            "Tampilan baru: cover, sidebar ciut, animasi halus, Layout tiga kolom dengan zoom.",
        ],
    ),
];

const TOKEN_SAMAR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/token_lapor.bin"));
const KUNCI: &[u8] = b"ivy-lapor-samar";

const TOKEN_FOTO_SAMAR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/token_foto.bin"));
/// Foto laporan: repo privat terpisah, supaya motif yang belum rilis tidak terlihat publik.
const REPO_FOTO: &str = "harusuzihime-commits/ivy-foto";
pub const MAKS_FOTO: usize = 5;

fn buka_samaran(samar: &[u8]) -> Option<String> {
    let t: Vec<u8> = samar.iter().enumerate().map(|(i, b)| b ^ KUNCI[i % KUNCI.len()]).collect();
    String::from_utf8(t).ok().filter(|s| !s.trim().is_empty())
}

fn token() -> Option<String> {
    buka_samaran(TOKEN_SAMAR)
}

pub fn bisa_foto() -> bool {
    bisa_kirim_langsung() && buka_samaran(TOKEN_FOTO_SAMAR).is_some()
}

pub fn bisa_kirim_langsung() -> bool {
    token().is_some()
}

pub fn folder_log() -> PathBuf {
    crate::data::folder_data().join("log")
}

fn file_log() -> PathBuf {
    folder_log().join("ivy.log")
}

fn tanda_crash() -> PathBuf {
    folder_log().join("crash.txt")
}

/// Sembunyikan nama pengguna Windows di jalur file sebelum dicatat / dikirim.
fn samarkan(s: &str) -> String {
    let mut s = s.to_string();
    if let Ok(u) = std::env::var("USERPROFILE") {
        if !u.is_empty() {
            s = s.replace(&u, "%USERPROFILE%");
            s = s.replace(&u.replace('\\', "/"), "%USERPROFILE%");
        }
    }
    s
}

/// Tulis satu baris ke log (dipotong kalau sudah lebih dari 1 MB).
pub fn catat(teks: impl AsRef<str>) {
    let dir = folder_log();
    let _ = std::fs::create_dir_all(&dir);
    let f = file_log();
    if std::fs::metadata(&f).map(|m| m.len() > 1_000_000).unwrap_or(false) {
        let _ = std::fs::rename(&f, dir.join("ivy.lama.log"));
    }
    if let Ok(mut h) = std::fs::OpenOptions::new().create(true).append(true).open(&f) {
        let waktu = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(h, "[{waktu}] v{} {}", update::VERSI, samarkan(teks.as_ref()));
    }
}

/// Pasang penangkap crash: dicatat ke log dan ditandai supaya saat dibuka lagi Ivy menawarkan laporan.
pub fn pasang_penangkap() {
    let lama = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let tempat = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let pesan = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "tanpa pesan".into());
        let thread = std::thread::current().name().unwrap_or("?").to_string();
        let teks = format!("CRASH di {tempat} (thread {thread}): {pesan}");
        catat(&teks);
        let _ = std::fs::write(tanda_crash(), samarkan(&teks));
        lama(info);
    }));
    catat(format!("Ivy dibuka ({} {})", std::env::consts::OS, std::env::consts::ARCH));
}

/// Kalau sesi sebelumnya crash: kembalikan keterangannya (sekali saja).
pub fn ambil_crash() -> Option<String> {
    let f = tanda_crash();
    let t = std::fs::read_to_string(&f).ok()?;
    let _ = std::fs::remove_file(&f);
    Some(t)
}

/// Baris-baris terakhir log.
pub fn ekor_log(n: usize) -> String {
    let t = std::fs::read_to_string(file_log()).unwrap_or_default();
    let baris: Vec<&str> = t.lines().collect();
    baris[baris.len().saturating_sub(n)..].join("\n")
}

fn diam(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

/// Susun isi laporan (markdown).
pub fn susun(jenis: &str, isi: &str, pemakai: &str, toko: &str, log: Option<&str>) -> String {
    let mut s = format!("{}\n\n---\n- Jenis: {jenis}\n- Versi Ivy: {}\n- Windows: {}\n", isi.trim(), update::VERSI, std::env::consts::ARCH);
    if !pemakai.trim().is_empty() {
        s += &format!("- Dari: {}\n", pemakai.trim());
    }
    if !toko.trim().is_empty() {
        s += &format!("- Toko: {}\n", toko.trim());
    }
    if let Some(l) = log.filter(|l| !l.trim().is_empty()) {
        s += &format!("\n<details><summary>Catatan error terakhir</summary>\n\n```\n{}\n```\n</details>\n", samarkan(l));
    }
    s
}

/// Kirim laporan sebagai issue. Kembali: alamat issue.
pub fn kirim(judul: &str, isi: &str) -> Result<String> {
    let Some(tok) = token() else { bail!("Ivy versi ini belum punya kunci laporan") };
    let foto = daftar_foto(isi);
    let mut isi = isi.to_string();
    for (n, nama) in foto.iter().enumerate() {
        let url = unggah_foto(nama).with_context(|| format!("foto {} belum terkirim", n + 1))?;
        isi = isi.replace(&penanda(nama), &format!("[Foto {}]({url})", n + 1));
    }
    let badan = serde_json::json!({ "title": judul, "body": isi });
    let v = panggil("POST", &format!("https://api.github.com/repos/{}/issues", update::REPO), &tok, &badan)?;
    match v.get("html_url").and_then(|u| u.as_str()) {
        Some(u) => {
            for f in foto {
                let _ = std::fs::remove_file(folder_foto().join(f));
            }
            Ok(u.to_string())
        }
        None => bail!("GitHub menolak: {}", pesan_tolak(&v)),
    }
}

fn pesan_tolak(v: &serde_json::Value) -> &str {
    v.get("message").and_then(|m| m.as_str()).unwrap_or("tanpa keterangan")
}

fn panggil(cara: &str, url: &str, tok: &str, badan: &serde_json::Value) -> Result<serde_json::Value> {
    static NO: AtomicUsize = AtomicUsize::new(0);
    let tmp = std::env::temp_dir().join(format!("ivy-lapor-{}-{}.json", std::process::id(), NO.fetch_add(1, Ordering::Relaxed)));
    std::fs::write(&tmp, badan.to_string())?;
    let out = diam(Command::new("curl.exe").args([
        "-sS",
        "--max-time",
        "90",
        "-X",
        cara,
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: Ivy",
        "-H",
        &format!("Authorization: Bearer {tok}"),
        "--data-binary",
    ]))
    .arg(format!("@{}", tmp.display()))
    .arg(url)
    .output()
    .context("curl.exe tidak bisa dijalankan");
    let _ = std::fs::remove_file(&tmp);
    serde_json::from_slice(&out?.stdout).context("jawaban GitHub tidak terbaca (cek internet)")
}

// ------------------------------------------------------------------ foto laporan
// Foto disimpan dulu di PC (data/log/foto) dan ditulis sebagai penanda di isi laporan; kirim() mengunggahnya
// lalu mengganti penanda dengan tautan. Dengan begitu laporan yang tertunda tetap membawa fotonya.

fn folder_foto() -> PathBuf {
    folder_log().join("foto")
}

fn penanda(nama: &str) -> String {
    format!("{{{{foto:{nama}}}}}")
}

/// Nama foto buatan simpan_foto() yang disebut di isi laporan (nama lain diabaikan).
fn daftar_foto(isi: &str) -> Vec<String> {
    let mut v: Vec<String> = isi
        .split("{{foto:")
        .skip(1)
        .filter_map(|p| p.split_once("}}").map(|(n, _)| n.to_string()))
        .filter(|n| n.ends_with(".jpg") && n[..n.len() - 4].bytes().all(|b| b.is_ascii_digit() || b == b'-'))
        .filter(|n| folder_foto().join(n).is_file())
        .collect();
    v.dedup();
    v.truncate(MAKS_FOTO);
    v
}

/// Kecilkan foto (sisi terpanjang 1600 px) dan simpan sebagai JPG. Kembali: nama berkas.
pub fn simpan_foto(img: image::DynamicImage) -> Result<String> {
    static NO: AtomicUsize = AtomicUsize::new(0);
    let img = if img.width().max(img.height()) > 1600 { img.resize(1600, 1600, image::imageops::FilterType::Triangle) } else { img };
    // bagian transparan jadi putih, bukan hitam
    let a = img.to_rgba8();
    let rgb = image::RgbImage::from_fn(a.width(), a.height(), |x, y| {
        let p = a.get_pixel(x, y).0;
        let k = p[3] as u32;
        image::Rgb([0, 1, 2].map(|i| ((p[i] as u32 * k + 255 * (255 - k)) / 255) as u8))
    });
    let nama = format!("{}-{}-{}.jpg", chrono::Local::now().format("%Y%m%d-%H%M%S%3f"), std::process::id(), NO.fetch_add(1, Ordering::Relaxed));
    std::fs::create_dir_all(folder_foto())?;
    let mut f = std::io::BufWriter::new(std::fs::File::create(folder_foto().join(&nama))?);
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut f, 85).encode_image(&rgb)?;
    f.flush()?;
    Ok(nama)
}

/// Buang foto lebih dari sehari yang tidak dipakai laporan tertunda (laporannya batal dikirim).
fn bersihkan_foto() {
    let antre = std::fs::read_to_string(file_antre()).unwrap_or_default();
    for f in std::fs::read_dir(folder_foto()).into_iter().flatten().flatten() {
        let nama = f.file_name().to_string_lossy().into_owned();
        let tua = f.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() > 86_400);
        if tua && nama.ends_with(".jpg") && !antre.contains(&nama) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

pub fn buang_foto(nama: &str) {
    let _ = std::fs::remove_file(folder_foto().join(nama));
}

/// Tambahan isi laporan untuk foto-foto yang dilampirkan.
pub fn susun_foto(nama: &[String]) -> String {
    if nama.is_empty() {
        return String::new();
    }
    format!("\n**Foto** (hanya bisa dibuka pemilik repo)\n{}\n", nama.iter().map(|n| format!("- {}", penanda(n))).collect::<Vec<_>>().join("\n"))
}

fn unggah_foto(nama: &str) -> Result<String> {
    let Some(tok) = buka_samaran(TOKEN_FOTO_SAMAR) else { bail!("Ivy versi ini belum punya kunci foto") };
    let data = std::fs::read(folder_foto().join(nama))?;
    let jalur = format!("{}/{nama}", nama.get(..6).unwrap_or("lain"));
    let badan = serde_json::json!({ "message": format!("Foto laporan {nama}"), "content": base64(&data) });
    let v = panggil("PUT", &format!("https://api.github.com/repos/{REPO_FOTO}/contents/{jalur}"), &tok, &badan)?;
    let sudah = pesan_tolak(&v).contains("\"sha\" wasn't supplied"); // sudah terunggah di percobaan sebelumnya
    if v.get("content").is_none() && !sudah {
        bail!("GitHub menolak: {}", pesan_tolak(&v));
    }
    Ok(format!("https://github.com/{REPO_FOTO}/blob/main/{jalur}"))
}

/// Versi dev: coba unggah satu foto tanpa membuat laporan publik.
#[cfg(debug_assertions)]
pub fn uji_foto(jalur: &str) -> Result<String> {
    let nama = simpan_foto(image::open(jalur)?)?;
    let r = unggah_foto(&nama).and_then(|_| unggah_foto(&nama)); // dua kali: percobaan ulang harus tetap lolos
    buang_foto(&nama);
    r
}

fn base64(d: &[u8]) -> String {
    const H: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(d.len().div_ceil(3) * 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { H[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

fn kode_url(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            _ => o += &format!("%{b:02X}"),
        }
    }
    o
}

/// Cadangan tanpa kunci: buka halaman issue baru di browser (perlu masuk GitHub).
pub fn alamat_manual(judul: &str, isi: &str) -> String {
    let isi: String = isi.chars().take(5000).collect();
    format!("https://github.com/{}/issues/new?title={}&body={}", update::REPO, kode_url(judul), kode_url(&isi))
}

/// Buka alamat web di browser bawaan.
pub fn buka_url(url: &str) {
    let _ = diam(&mut Command::new("rundll32")).args(["url.dll,FileProtocolHandler", url]).spawn();
}

// ------------------------------------------------------------------ kirim otomatis (dengan izin)

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static IZIN: AtomicBool = AtomicBool::new(false);
static PENGIRIM: Mutex<(String, String)> = Mutex::new((String::new(), String::new()));
static HITUNG: Mutex<Option<HashMap<String, u32>>> = Mutex::new(None);

/// Dipanggil aplikasi saat dibuka / setelan berubah.
pub fn atur_kirim_otomatis(izin: bool, pemakai: &str, toko: &str) {
    // versi percobaan tidak ikut melapor ke GitHub
    IZIN.store(izin && bisa_kirim_langsung() && !cfg!(debug_assertions), Ordering::Relaxed);
    *PENGIRIM.lock().unwrap() = (pemakai.to_string(), toko.to_string());
}

fn file_terkirim() -> PathBuf {
    folder_log().join("terkirim.txt")
}

/// Kunci pengelompokan: pesan tanpa angka & jalur file, supaya error yang sama dikirim sekali.
fn kunci(teks: &str) -> String {
    let t: String = teks.chars().filter(|c| !c.is_ascii_digit()).collect();
    let t = t.split([':', '\\', '/']).next().unwrap_or(&t).trim().to_string();
    let k: String = format!("v{} {}", update::VERSI, t).chars().take(120).collect();
    k
}

fn sudah_terkirim(k: &str) -> bool {
    std::fs::read_to_string(file_terkirim()).map(|t| t.lines().any(|l| l == k)).unwrap_or(false)
}

fn tandai_terkirim(k: &str) {
    let _ = std::fs::create_dir_all(folder_log());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file_terkirim()) {
        let _ = writeln!(f, "{k}");
    }
}

/// Kirim di latar (sekali per jenis masalah per versi), hanya kalau pemakai mengizinkan.
pub fn kirim_otomatis(jenis: &str, ringkas: &str) {
    if !IZIN.load(Ordering::Relaxed) {
        return;
    }
    let k = kunci(ringkas);
    if sudah_terkirim(&k) {
        return;
    }
    tandai_terkirim(&k);
    let (pemakai, toko) = PENGIRIM.lock().unwrap().clone();
    let judul: String = format!("[Otomatis] {jenis}: {}", samarkan(ringkas)).chars().take(110).collect();
    let isi = susun(&format!("Otomatis ({jenis})"), "Dikirim otomatis oleh Ivy.", &pemakai, &toko, Some(&ekor_log(30)));
    std::thread::spawn(move || {
        if let Err(e) = kirim(&judul, &isi) {
            catat(format!("Kirim otomatis gagal: {e:#}"));
            simpan_antre(&judul, &isi);
        }
    });
}

/// Catat error; kalau error yang sama muncul 3 kali di sesi ini, kirim otomatis.
pub fn error(teks: impl AsRef<str>) {
    let t = teks.as_ref();
    catat(t);
    let k = kunci(t);
    let n = {
        let mut g = HITUNG.lock().unwrap();
        let m = g.get_or_insert_with(HashMap::new);
        let n = m.entry(k).or_insert(0);
        *n += 1;
        *n
    };
    if n == 3 {
        kirim_otomatis("Error berulang", t);
    }
}

// ------------------------------------------------------------------ antrean laporan yang gagal terkirim

fn file_antre() -> PathBuf {
    folder_log().join("antre_laporan.json")
}

fn baca_antre() -> Vec<(String, String)> {
    std::fs::read_to_string(file_antre()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Simpan laporan yang gagal dikirim, dicoba lagi saat Ivy dibuka berikutnya.
pub fn simpan_antre(judul: &str, isi: &str) {
    let mut v = baca_antre();
    v.push((judul.to_string(), isi.to_string()));
    let _ = std::fs::create_dir_all(folder_log());
    let _ = std::fs::write(file_antre(), serde_json::to_string(&v).unwrap_or_default());
}

pub fn jumlah_antre() -> usize {
    baca_antre().len()
}

/// Coba kirim ulang semua laporan yang tertunda (di latar).
pub fn kirim_antre() {
    bersihkan_foto();
    if !bisa_kirim_langsung() {
        return;
    }
    std::thread::spawn(|| {
        let v = baca_antre();
        if v.is_empty() {
            return;
        }
        let mut sisa = Vec::new();
        for (j, i) in v {
            match kirim(&j, &i) {
                Ok(u) => catat(format!("Laporan tertunda terkirim: {u}")),
                Err(e) => {
                    catat(format!("Laporan tertunda belum terkirim: {e:#}"));
                    sisa.push((j, i));
                }
            }
        }
        let _ = std::fs::write(file_antre(), serde_json::to_string(&sisa).unwrap_or_default());
    });
}

#[cfg(test)]
mod tes {
    use super::*;
    #[test]
    fn base64_benar() {
        for (a, b) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(a.as_bytes()), b);
        }
    }
}

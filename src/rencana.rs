//! Halaman Kalender: event 2027, rencana tahunan, tugas dan catatan. Tersimpan di data/rencana.json (hanya di PC ini).

use crate::tema;
use crate::tur;
use chrono::{Datelike, Duration, NaiveDate};
use eframe::egui::{self, Color32, RichText, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const BULAN: [&str; 12] = ["Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September", "Oktober", "November", "Desember"];
const HARI: [&str; 7] = ["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu"];

const TINGGI_SEL: f32 = 104.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Jenis {
    Libur,
    Cuti,
    Promo,
    Momen,
    Rutin,
    /// awal satu tahap musim jualan
    Musim,
    Sendiri,
}

impl Jenis {
    fn nama(self) -> &'static str {
        match self {
            Jenis::Libur => "Hari besar",
            Jenis::Cuti => "Cuti bersama",
            Jenis::Promo => "Promo",
            Jenis::Momen => "Momen",
            Jenis::Rutin => "Rutin",
            Jenis::Musim => "Jadwal",
            Jenis::Sendiri => "Acaramu",
        }
    }
    fn warna(self) -> Color32 {
        match self {
            Jenis::Libur => tema::pink(),
            Jenis::Cuti => tema::pal().lunak,
            Jenis::Promo => tema::stabilo(),
            Jenis::Momen | Jenis::Musim => tema::ungu_muda(),
            Jenis::Rutin => tema::ungu_muda().lerp_to_gamma(tema::hijau(), 0.6),
            Jenis::Sendiri => tema::hijau(),
        }
    }
}

/// Libur nasional & cuti bersama 2027: SKB 3 Menteri No. 1205/2026, 3/2026 dan 2/2026 (Setneg, 15 Sep 2026).
/// Isra Mikraj memang dua kali: tahun Hijriah lebih pendek dari tahun Masehi.
const RESMI_2027: &[(u32, u32, Jenis, &str)] = &[
    (1, 1, Jenis::Libur, "Tahun Baru 2027"),
    (1, 5, Jenis::Libur, "Isra Mikraj"),
    (2, 5, Jenis::Cuti, "Cuti bersama Imlek"),
    (2, 6, Jenis::Libur, "Tahun Baru Imlek"),
    (2, 8, Jenis::Momen, "Awal Ramadan (perkiraan)"),
    (3, 8, Jenis::Libur, "Hari Suci Nyepi"),
    (3, 9, Jenis::Cuti, "Cuti bersama Idulfitri"),
    (3, 10, Jenis::Libur, "Idulfitri 1448 H"),
    (3, 11, Jenis::Libur, "Idulfitri 1448 H, hari kedua"),
    (3, 12, Jenis::Cuti, "Cuti bersama Idulfitri"),
    (3, 15, Jenis::Cuti, "Cuti bersama Idulfitri"),
    (3, 25, Jenis::Cuti, "Cuti bersama Wafat Yesus Kristus"),
    (3, 26, Jenis::Libur, "Wafat Yesus Kristus"),
    (3, 28, Jenis::Libur, "Paskah"),
    (5, 1, Jenis::Libur, "Hari Buruh"),
    (5, 6, Jenis::Libur, "Kenaikan Yesus Kristus"),
    (5, 17, Jenis::Libur, "Iduladha 1448 H"),
    (5, 18, Jenis::Cuti, "Cuti bersama Iduladha"),
    (5, 19, Jenis::Cuti, "Cuti bersama Waisak"),
    (5, 20, Jenis::Libur, "Hari Raya Waisak"),
    (6, 1, Jenis::Libur, "Hari Lahir Pancasila"),
    (6, 6, Jenis::Libur, "Tahun Baru Islam 1449 H"),
    (8, 15, Jenis::Libur, "Maulid Nabi"),
    (8, 17, Jenis::Libur, "Hari Kemerdekaan"),
    (11, 26, Jenis::Promo, "Black Friday"),
    (12, 24, Jenis::Cuti, "Cuti bersama Natal"),
    (12, 25, Jenis::Libur, "Natal"),
    (12, 26, Jenis::Libur, "Isra Mikraj"),
];

/// Libur bertanggal tetap, untuk tahun yang SKB-nya belum dimasukkan.
const LIBUR_TETAP: &[(u32, u32, &str)] = &[(1, 1, "Tahun Baru"), (5, 1, "Hari Buruh"), (6, 1, "Hari Lahir Pancasila"), (8, 17, "Hari Kemerdekaan"), (12, 25, "Natal")];

/// Hari besar yang berpengaruh ke jualan baju. Libur lain hanya angkanya yang merah.
const PENTING: &[&str] = &["Tahun Baru", "Tahun Baru 2027", "Tahun Baru Imlek", "Awal Ramadan (perkiraan)", "Idulfitri 1448 H", "Iduladha 1448 H", "Hari Raya Waisak", "Hari Kemerdekaan", "Black Friday", "Natal"];

const MOMEN: &[(u32, u32, &str)] = &[
    (2, 14, "Valentine"),
    (4, 21, "Hari Kartini"),
    (7, 23, "Hari Anak Nasional"),
    (9, 4, "Hari Pelanggan Nasional"),
    (10, 2, "Hari Batik Nasional"),
    (10, 22, "Hari Santri"),
    (11, 12, "Hari Ayah"),
    (12, 22, "Hari Ibu"),
];

/// Semua libur/cuti resmi pada satu tanggal, termasuk yang tidak ada kaitannya dengan jualan.
fn libur(d: NaiveDate) -> Vec<(Jenis, &'static str)> {
    let k = (d.month(), d.day());
    if d.year() == 2027 {
        RESMI_2027.iter().filter(|a| (a.0, a.1) == k).map(|a| (a.2, a.3)).collect()
    } else {
        LIBUR_TETAP.iter().filter(|a| (a.0, a.1) == k).map(|a| (Jenis::Libur, a.2)).collect()
    }
}

/// Satu musim jualan. Tahapnya dihitung mundur dari hari H:
/// siapkan (motif, layout, foto) -> naikkan produk -> puncak jualan -> habiskan stok & turunkan dekorasi.
struct Musim {
    nama: &'static str,
    /// hari H
    h: (i32, u32, u32),
    /// mulai siapkan, mulai naik, mulai puncak, puncak berakhir (hari SEBELUM H), selesai (hari SESUDAH H)
    tahap: [i64; 5],
    /// rentang dekorasi toko: tidak pernah bertabrakan dengan musim lain
    dekor: ((i32, u32, u32), (i32, u32, u32)),
    dekorasi: &'static str,
    motif: &'static str,
    catatan: &'static str,
}

/// Patokan: Ramadhan Fashion Sale Shopee 2026 mulai +-54 hari sebelum Lebaran; dekorasi Imlek mal dari Januari
/// sampai +-H+5. Selebihnya aturan kerja Ivy: 60/30/14/3 hari, Lebaran lebih panjang, musim kecil lebih pendek.
const MUSIM: &[Musim] = &[
    Musim { nama: "Natal & Tahun Baru", h: (2026, 12, 25), tahap: [60, 30, 14, 4, 8], dekor: ((2026, 11, 25), (2027, 1, 2)), dekorasi: "Merah, hijau tua, emas. Pita, bintang, pohon cemara.", motif: "Natal, bintang, pohon cemara, rumah jahe.", catatan: "Sesudah 25 Desember ganti pesan promo ke Tahun Baru, lalu turunkan semua dekorasi Natal." },
    Musim { nama: "Imlek", h: (2027, 2, 6), tahap: [60, 30, 14, 3, 1], dekor: ((2027, 1, 3), (2027, 2, 7)), dekorasi: "Merah dan emas. Lampion, bunga plum, angpau.", motif: "Bunga plum, burung bangau, awan, merah dan emas.", catatan: "Ganti dekorasi Natal ke Imlek di awal Januari. Tahun 2027 Ramadan mulai dua hari sesudah Imlek, jadi koleksi Lebaran harus disiapkan bersamaan." },
    Musim { nama: "Ramadan & Lebaran", h: (2027, 3, 10), tahap: [90, 45, 21, 7, 14], dekor: ((2027, 2, 8), (2027, 3, 15)), dekorasi: "Krem, hijau tua, emas. Bulan sabit, ketupat, lentera.", motif: "Motif halus dua warna: olive-burgundy, krem-cokelat tua, butter yellow, navy. Seragam keluarga.", catatan: "Musim terbesar. Baju Lebaran dicari sejak sebelum puasa dan memuncak saat THR turun. Cek batas kirim ekspedisi sebelum H-7." },
    Musim { nama: "Iduladha", h: (2027, 5, 17), tahap: [45, 21, 14, 3, 3], dekor: ((2027, 4, 26), (2027, 5, 20)), dekorasi: "Hijau, putih, cokelat tanah. Bersih, tidak ramai.", motif: "Bordir tiruan, daun halus, warna bumi. Untuk liburannya: kartu pos dan pantai.", catatan: "Libur 17-20 Mei menyambung dengan Waisak, cocok digabung dengan koleksi jalan-jalan." },
    Musim { nama: "Libur sekolah", h: (2027, 6, 19), tahap: [45, 21, 14, 3, 8], dekor: ((2027, 5, 29), (2027, 6, 27)), dekorasi: "Biru laut, kuning, oranye. Pantai, koper, kacamata.", motif: "Jeruk, pantai, pohon kelapa, hewan lucu. Setelan ayah dan anak.", catatan: "Tanggalnya perkiraan, cek kalender sekolah di daerah pembelimu." },
    Musim { nama: "Back to school", h: (2027, 7, 12), tahap: [45, 21, 14, 3, 5], dekor: ((2027, 6, 28), (2027, 7, 17)), dekorasi: "Biru, kuning, putih. Buku, papan tulis, garis-garis.", motif: "Geometrik kecil, garis bowling retro, kemeja kuliah dan kerja.", catatan: "Tanggalnya perkiraan. Promo 7.7 jatuh di tengah puncaknya." },
    Musim { nama: "Kemerdekaan", h: (2027, 8, 17), tahap: [60, 30, 14, 3, 5], dekor: ((2027, 7, 18), (2027, 8, 22)), dekorasi: "Merah putih. Bendera, umbul-umbul, lomba 17-an.", motif: "Merah putih, burung dan flora Nusantara.", catatan: "Pesanan seragam panitia dan kantor biasanya datang lebih awal, siapkan ukuran lengkap." },
    Musim { nama: "Hari Pelanggan & 9.9", h: (2027, 9, 9), tahap: [45, 21, 9, 0, 1], dekor: ((2027, 8, 23), (2027, 9, 10)), dekorasi: "Warna merek toko. Voucher dan ucapan terima kasih.", motif: "Retro 60-70an: karat, mustard, olive.", catatan: "Voucher khusus pembeli lama tanggal 4, lanjut promo 9.9." },
    Musim { nama: "Hari Batik", h: (2027, 10, 2), tahap: [60, 21, 10, 2, 5], dekor: ((2027, 9, 11), (2027, 10, 7)), dekorasi: "Cokelat sogan, indigo, krem. Kain batik dan tenun.", motif: "Batik modern, tenun, paisley besar.", catatan: "Pembelinya banyak dari kantor dan sekolah untuk dipakai tanggal 2 Oktober." },
    Musim { nama: "11.11 & Hari Ayah", h: (2027, 11, 12), tahap: [60, 30, 11, 1, 1], dekor: ((2027, 10, 13), (2027, 11, 13)), dekorasi: "Hitam, merah, kuning promo. Kado untuk ayah.", motif: "Benda kecil: kamera tua, piringan hitam, kopi, mobil klasik.", catatan: "11.11 dan Hari Ayah berurutan. Black Friday 26 November untuk menghabiskan stoknya." },
    Musim { nama: "Natal & Tahun Baru", h: (2027, 12, 25), tahap: [60, 30, 14, 4, 8], dekor: ((2027, 11, 25), (2028, 1, 2)), dekorasi: "Merah, hijau tua, emas. Pita, bintang, pohon cemara.", motif: "Natal, bintang, pohon cemara, rumah jahe.", catatan: "12.12 jatuh di awal puncaknya. Sesudah 25 Desember ganti pesan promo ke Tahun Baru." },
];

const TAHAP: [(&str, &str, &str); 4] = [
    ("Siapkan", "siapkan motif", "Desain motif, layout, mockup, dan foto produk harus selesai di tahap ini."),
    ("Naikkan produk", "naikkan produk", "Upload koleksinya, pasang banner, daftar promo marketplace."),
    ("Puncak jualan", "puncak", "Jaga stok dan ukuran, iklan paling kencang, kirim secepatnya."),
    ("Beres-beres", "habiskan stok", "Diskon sisa stok, catat motif yang paling laku, lalu turunkan dekorasi."),
];

fn tgl(t: (i32, u32, u32)) -> NaiveDate {
    NaiveDate::from_ymd_opt(t.0, t.1, t.2).unwrap()
}

fn warna_tahap(i: usize) -> Color32 {
    [tema::ungu_muda(), tema::hijau(), tema::stabilo(), tema::pal().lunak][i]
}

impl Musim {
    fn hari_h(&self) -> NaiveDate {
        tgl(self.h)
    }
    /// (awal, akhir) tiap tahap, bersambung tanpa celah.
    fn rentang(&self) -> [(NaiveDate, NaiveDate); 4] {
        let h = self.hari_h();
        let m = |n: i64| h - Duration::days(n);
        let [a, b, c, e, z] = self.tahap;
        [(m(a), m(b + 1)), (m(b), m(c + 1)), (m(c), m(e)), (m(e - 1), h + Duration::days(z))]
    }
    fn tahap_pada(&self, d: NaiveDate) -> Option<usize> {
        self.rentang().iter().position(|r| (r.0..=r.1).contains(&d))
    }
    fn dekor(&self) -> (NaiveDate, NaiveDate) {
        (tgl(self.dekor.0), tgl(self.dekor.1))
    }
}

fn rentang_teks(a: NaiveDate, b: NaiveDate) -> String {
    if a == b { tgl_pendek(a) } else { format!("{} - {}", tgl_pendek(a), tgl_pendek(b)) }
}

/// Event bawaan yang berguna untuk jualan pada satu tanggal.
pub fn acara(d: NaiveDate) -> Vec<(Jenis, String)> {
    let (b, h) = (d.month(), d.day());
    let mut v: Vec<(Jenis, String)> = Vec::new();
    v.extend(libur(d).into_iter().filter(|a| PENTING.contains(&a.1)).map(|(j, n)| (j, if n.starts_with("Idulfitri") { "Lebaran".into() } else { n.trim_end_matches(" 1448 H").replace("Tahun Baru Imlek", "Imlek") })));
    v.extend(MOMEN.iter().filter(|a| (a.0, a.1) == (b, h)).map(|a| (Jenis::Momen, a.2.to_string())));
    if b == h {
        v.push((Jenis::Promo, if b == 12 { "12.12 Harbolnas".into() } else { format!("Promo {b}.{b}") }));
    }
    if h == 26 {
        v.push((Jenis::Rutin, "Cutoff, download rekap penjualan".into()));
    }
    if (d + Duration::days(1)).day() == 1 {
        v.push((Jenis::Rutin, "Gajian".into()));
    }
    v
}

/// (grand tema, tanggal utamanya, warna kartu) tiap bulan 2027.
const RENCANA_2027: [(&str, &str, [u8; 3]); 12] = [
    ("Promo Tahun Baru", "1 Jan", [190, 214, 255]),
    ("Imlek, mulai Ramadan", "6 dan 8 Feb", [255, 178, 168]),
    ("Lebaran & THR", "10 Mar", [178, 230, 190]),
    ("Sale habis Lebaran", "4.4", [255, 214, 140]),
    ("Iduladha & Waisak", "17 dan 20 Mei", [214, 232, 160]),
    ("Libur sekolah", "Mulai 19 Jun", [160, 226, 240]),
    ("Back to school", "12 Jul", [255, 226, 128]),
    ("Promo Merdeka", "17 Agu", [255, 170, 170]),
    ("Hari Pelanggan", "4 Sep dan 9.9", [255, 194, 222]),
    ("Hari Batik", "2 Okt", [232, 200, 164]),
    ("Hari Ayah & Black Friday", "12 dan 26 Nov", [204, 192, 250]),
    ("Natal & Tahun Baru", "25 Des", [168, 222, 190]),
];

/// Gambar kecil tiap bulan, digambar di kotak 48 x 48 yang berpusat di `c`.
fn gambar_bulan(p: &egui::Painter, b: usize, c: egui::Pos2, k: f32) {
    let v = |x: f32, y: f32| c + Vec2::new(x, y) * k;
    let tinta = Color32::from_rgb(30, 27, 46);
    let g = Stroke::new(2.0 * k, tinta);
    let (putih, merah, kuning, hijau, biru) = (Color32::from_rgb(255, 253, 247), Color32::from_rgb(232, 72, 72), Color32::from_rgb(255, 200, 60), Color32::from_rgb(70, 170, 110), Color32::from_rgb(80, 130, 230));
    let segi = |t: &[(f32, f32)], w: Color32| {
        p.add(egui::Shape::convex_polygon(t.iter().map(|q| v(q.0, q.1)).collect(), w, g));
    };
    let kotak = |x0: f32, y0: f32, x1: f32, y1: f32, r: f32, w: Color32| {
        p.rect(egui::Rect::from_min_max(v(x0, y0), v(x1, y1)), r * k, w, g, egui::StrokeKind::Middle);
    };
    let garis = |a: (f32, f32), z: (f32, f32)| {
        p.line_segment([v(a.0, a.1), v(z.0, z.1)], g);
    };
    let bulat = |x: f32, y: f32, r: f32, w: Color32| {
        p.circle(v(x, y), r * k, w, g);
    };
    match b {
        // kembang api
        0 => {
            for i in 0..10 {
                let a = i as f32 * std::f32::consts::TAU / 10.0;
                let (s, t) = a.sin_cos();
                garis((t * 8.0, s * 8.0), (t * 16.0, s * 16.0));
                p.circle_filled(v(t * 20.0, s * 20.0), 2.8 * k, [merah, kuning, biru][i % 3]);
            }
            bulat(0.0, 0.0, 4.0, kuning);
        }
        // lampion
        1 => {
            garis((0.0, -22.0), (0.0, -14.0));
            p.add(egui::epaint::EllipseShape { center: v(0.0, -1.0), radius: Vec2::new(17.0, 13.0) * k, fill: merah, stroke: g, angle: 0.0 });
            p.add(egui::epaint::EllipseShape { center: v(0.0, -1.0), radius: Vec2::new(7.0, 13.0) * k, fill: Color32::TRANSPARENT, stroke: g, angle: 0.0 });
            kotak(-7.0, -17.0, 7.0, -13.0, 1.0, kuning);
            kotak(-7.0, 11.0, 7.0, 15.0, 1.0, kuning);
            for x in [-4.0, 0.0, 4.0] {
                garis((x, 15.0), (x, 22.0));
            }
        }
        // ketupat
        2 => {
            segi(&[(0.0, -19.0), (17.0, -1.0), (0.0, 17.0), (-17.0, -1.0)], hijau);
            for n in [-6.0, 0.0, 6.0] {
                garis((n - 8.5, n * 1.06 + 8.0), (n + 8.5, n * 1.06 - 10.0));
                garis((n - 8.5, -n * 1.06 - 10.0), (n + 8.5, -n * 1.06 + 8.0));
            }
            garis((0.0, 17.0), (-6.0, 23.0));
            garis((0.0, 17.0), (6.0, 23.0));
        }
        // label harga
        3 => {
            segi(&[(-20.0, -12.0), (7.0, -12.0), (20.0, 0.0), (7.0, 12.0), (-20.0, 12.0)], merah);
            bulat(10.0, 0.0, 3.0, putih);
            p.text(v(-7.0, 0.0), egui::Align2::CENTER_CENTER, "%", tema::f_tebal(17.0 * k), putih);
        }
        // teratai
        4 => {
            for (x, l) in [(-13.0, 9.0), (13.0, 9.0), (0.0, 0.0)] {
                let w = if x == 0.0 { putih } else { Color32::from_rgb(255, 160, 200) };
                segi(&[(x * 0.35, 14.0), (x - 8.0, 2.0 + l * 0.2), (x * 1.3, -17.0 + l), (x + 8.0, 2.0 + l * 0.2)], w);
            }
            garis((-20.0, 17.0), (20.0, 17.0));
        }
        // matahari dan ombak
        5 => {
            for i in 0..8 {
                let (s, t) = (i as f32 * std::f32::consts::TAU / 8.0).sin_cos();
                garis((t * 13.0, -4.0 + s * 13.0), (t * 18.0, -4.0 + s * 18.0));
            }
            bulat(0.0, -4.0, 9.5, kuning);
            for y in [15.0, 21.0] {
                let t: Vec<_> = (0..=24).map(|i| { let x = -20.0 + i as f32 * 40.0 / 24.0; v(x, y + (x * 0.62).sin() * 1.8) }).collect();
                p.add(egui::Shape::line(t, Stroke::new(2.6 * k, biru)));
            }
        }
        // tas sekolah
        6 => {
            kotak(-6.0, -21.0, 6.0, -11.0, 5.0, Color32::TRANSPARENT);
            kotak(-15.0, -15.0, 15.0, 19.0, 8.0, biru);
            kotak(-10.0, 3.0, 10.0, 15.0, 3.0, kuning);
            garis((-10.0, -5.0), (10.0, -5.0));
            garis((0.0, 3.0), (0.0, 8.0));
        }
        // bendera
        7 => {
            garis((-15.0, -21.0), (-15.0, 22.0));
            segi(&[(-15.0, -19.0), (18.0, -19.0), (18.0, -7.0), (-15.0, -7.0)], merah);
            segi(&[(-15.0, -7.0), (18.0, -7.0), (18.0, 5.0), (-15.0, 5.0)], putih);
        }
        // hati
        8 => {
            let t: Vec<_> = (0..40).map(|i| { let a = (i as f32 + 0.5) * std::f32::consts::TAU / 40.0; v(16.0 * a.sin().powi(3) * 1.15, -(13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()) * 1.15) }).collect();
            let mut m = egui::Mesh::default();
            m.colored_vertex(v(0.0, 0.0), merah);
            for (i, q) in t.iter().enumerate() {
                m.colored_vertex(*q, merah);
                m.add_triangle(0, i as u32 + 1, (i as u32 + 1) % 40 + 1);
            }
            p.add(egui::Shape::mesh(m));
            p.add(egui::Shape::closed_line(t, g));
            p.circle_filled(v(-8.0, -7.0), 3.0 * k, putih);
        }
        // kawung batik
        9 => {
            kotak(-19.0, -19.0, 19.0, 19.0, 4.0, Color32::from_rgb(128, 74, 40));
            for a in [45.0f32, 135.0, 225.0, 315.0] {
                let (s, t) = a.to_radians().sin_cos();
                p.add(egui::epaint::EllipseShape { center: v(t * 10.5, s * 10.5), radius: Vec2::new(8.0, 4.6) * k, fill: Color32::from_rgb(250, 226, 176), stroke: Stroke::new(1.5 * k, tinta), angle: a.to_radians() });
            }
            p.circle_filled(v(0.0, 0.0), 2.4 * k, kuning);
        }
        // dasi
        10 => {
            segi(&[(-3.5, -11.0), (3.5, -11.0), (9.0, 13.0), (0.0, 22.0), (-9.0, 13.0)], biru);
            segi(&[(-7.0, -21.0), (7.0, -21.0), (3.5, -11.0), (-3.5, -11.0)], biru);
            garis((-5.0, -2.0), (4.6, -6.0));
            garis((-7.4, 8.0), (6.8, 3.0));
        }
        // pohon cemara
        _ => {
            kotak(-3.5, 13.0, 3.5, 22.0, 1.0, Color32::from_rgb(150, 92, 52));
            segi(&[(0.0, -4.0), (18.0, 14.0), (-18.0, 14.0)], hijau);
            segi(&[(0.0, -11.0), (14.0, 4.0), (-14.0, 4.0)], hijau);
            segi(&[(0.0, -18.0), (10.0, -5.0), (-10.0, -5.0)], hijau);
            bulat(0.0, -19.0, 3.6, kuning);
            for (x, y, w) in [(-7.0, 9.0, merah), (6.0, 9.0, kuning), (1.0, 0.0, merah)] {
                p.circle_filled(v(x, y), 2.3 * k, w);
            }
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
struct Tugas {
    id: u64,
    teks: String,
    /// "2027-03-10", kosong = tanpa tanggal
    tanggal: String,
    selesai: bool,
    /// tugas persiapan buatan Ivy, supaya tidak dibuat dua kali
    asal: String,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
struct Catatan {
    id: u64,
    judul: String,
    isi: String,
    warna: u8,
    beranda: bool,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
struct AcaraSendiri {
    id: u64,
    tanggal: String,
    nama: String,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
struct IsiBulan {
    tema: String,
    rencana: String,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
struct Isi {
    nomor: u64,
    tugas: Vec<Tugas>,
    catatan: Vec<Catatan>,
    acara: Vec<AcaraSendiri>,
    /// "2027-03" -> rencana tulisan pemakai dari versi 1.5.0 (sekarang rencananya tetap, tulisannya tetap ditampilkan)
    bulan: BTreeMap<String, IsiBulan>,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Tab {
    #[default]
    Kalender,
    Rencana,
    Tugas,
    Catatan,
}

enum Buangan {
    Tugas(Vec<Tugas>),
    Catatan(Catatan),
    Acara(AcaraSendiri),
}

pub struct HalRencana {
    berkas: PathBuf,
    isi: Isi,
    pub tab: Tab,
    /// tanggal 1 dari bulan yang tampil
    bulan: NaiveDate,
    pilih: NaiveDate,
    isian: String,
    isian_beranda: String,
    tenggat: usize,
    /// perubahan belum ditulis sejak
    ubah: Option<f64>,
    galat: String,
    buangan: Option<(Buangan, f64)>,
    /// tur: contoh mengetik mulai detik ini (tidak mengubah data)
    demo: Option<f64>,
    /// popup rincian tanggal `pilih`
    detail: bool,
}

const KETIK: &str = "Cek foto koleksi Imlek";
const TANGGAL_TUR: NaiveDate = NaiveDate::from_ymd_opt(2027, 1, 13).unwrap();

fn hari_ini() -> NaiveDate {
    #[cfg(debug_assertions)]
    if let Some(d) = std::env::var("IVY_HARI").ok().and_then(|t| baca_tgl(&t)) {
        return d;
    }
    chrono::Local::now().date_naive()
}

fn baca_tgl(t: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(t, "%Y-%m-%d").ok()
}

fn awal_bulan(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap()
}

fn geser_bulan(d: NaiveDate, n: i32) -> NaiveDate {
    let t = d.year() * 12 + d.month0() as i32 + n;
    NaiveDate::from_ymd_opt(t.div_euclid(12), t.rem_euclid(12) as u32 + 1, 1).unwrap_or(d)
}

pub fn tgl_pendek(d: NaiveDate) -> String {
    format!("{} {}", d.day(), &BULAN[d.month0() as usize][..3])
}

pub fn tgl_panjang(d: NaiveDate) -> String {
    format!("{}, {} {} {}", HARI[d.weekday().num_days_from_monday() as usize], d.day(), BULAN[d.month0() as usize], d.year())
}

fn jarak(d: NaiveDate, kini: NaiveDate) -> String {
    match (d - kini).num_days() {
        0 => "Hari ini".into(),
        1 => "Besok".into(),
        n if n < 0 => format!("Lewat {} hari", -n),
        n => format!("{n} hari lagi"),
    }
}

/// Teks satu baris, dipotong dengan "…" kalau tidak muat.
fn sebaris(p: &egui::Painter, teks: &str, f: egui::FontId, warna: Color32, lebar: f32) -> std::sync::Arc<egui::Galley> {
    let mut j = egui::text::LayoutJob::simple_singleline(teks.to_string(), f, warna);
    j.wrap = egui::text::TextWrapping::truncate_at_width(lebar.max(8.0));
    p.layout_job(j)
}

/// Tombol silang kecil.
fn silang(ui: &mut egui::Ui, ket: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
    let w = if resp.hovered() { tema::merah() } else { tema::redup() };
    let k = egui::Rect::from_center_size(r.center(), Vec2::splat(8.0));
    ui.painter().line_segment([k.left_top(), k.right_bottom()], Stroke::new(2.0, w));
    ui.painter().line_segment([k.right_top(), k.left_bottom()], Stroke::new(2.0, w));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(ket).clicked()
}

/// Kolom sejajar; satu kolom kalau sempit.
fn kolom(ui: &mut egui::Ui, n: usize, isi: impl FnOnce(&mut [egui::Ui])) {
    ui.spacing_mut().item_spacing.x = 12.0;
    ui.columns(n, isi);
}

/// Panel di dalam `kolom`: isinya rata kiri biasa (kolom bawaan egui meratakan teks kiri-kanan).
fn panel(ui: &mut egui::Ui, warna: Color32, isi: impl FnOnce(&mut egui::Ui)) {
    ui.vertical(|ui| tema::kotak_warna(ui, warna, isi));
}

impl HalRencana {
    pub fn baru(data: &Path) -> HalRencana {
        let berkas = data.join("rencana.json");
        let mut galat = String::new();
        let isi = match std::fs::read_to_string(&berkas) {
            Ok(t) => serde_json::from_str(&t).unwrap_or_else(|e| {
                // jangan sampai catatan lama tertimpa: file yang tak terbaca disimpan dulu
                let cadangan = data.join(format!("rencana-rusak-{}.json", chrono::Local::now().format("%Y%m%d-%H%M%S")));
                let _ = std::fs::copy(&berkas, &cadangan);
                crate::lapor::error(format!("rencana.json tidak terbaca: {e}"));
                galat = format!("Rencana lama tidak terbaca. Salinannya disimpan di {}.", cadangan.display());
                Isi::default()
            }),
            Err(_) => Isi::default(),
        };
        let kini = hari_ini();
        HalRencana { berkas, isi, tab: Tab::default(), bulan: awal_bulan(kini), pilih: kini, isian: String::new(), isian_beranda: String::new(), tenggat: 0, ubah: None, galat, buangan: None, demo: None, detail: { #[cfg(debug_assertions)] { std::env::var_os("IVY_DETAIL").is_some() } #[cfg(not(debug_assertions))] { false } } }
    }

    fn id(&mut self) -> u64 {
        self.isi.nomor += 1;
        self.isi.nomor
    }

    fn berubah(&mut self, ui: &egui::Ui) {
        self.ubah.get_or_insert(ui.input(|i| i.time));
    }

    /// Tulis perubahan paling lambat 0,8 detik kemudian; `segera` = saat Ivy ditutup.
    pub fn simpan(&mut self, ctx: &egui::Context, segera: bool) {
        let Some(t) = self.ubah else { return };
        if !segera && ctx.input(|i| i.time) - t < 0.8 {
            ctx.request_repaint_after(std::time::Duration::from_millis(820));
            return;
        }
        let sementara = self.berkas.with_extension("json.tmp");
        let r = serde_json::to_string_pretty(&self.isi).map_err(std::io::Error::other).and_then(|t| std::fs::write(&sementara, t)).and_then(|_| std::fs::rename(&sementara, &self.berkas));
        self.ubah = None;
        match r {
            Ok(_) => self.galat.clear(),
            Err(e) => {
                self.galat = format!("Rencana belum tersimpan: {e}");
                crate::lapor::error(&self.galat);
            }
        }
    }

    fn tambah_tugas(&mut self, teks: &str, tanggal: Option<NaiveDate>, asal: &str) {
        let id = self.id();
        self.isi.tugas.push(Tugas { id, teks: teks.trim().into(), tanggal: tanggal.map(|d| d.to_string()).unwrap_or_default(), selesai: false, asal: asal.into() });
    }

    /// Acara pada satu tanggal: bawaan + buatan pemakai (dengan id-nya).
    fn acara_hari(&self, d: NaiveDate) -> Vec<(Jenis, String, Option<u64>)> {
        let k = d.to_string();
        let mut v: Vec<_> = acara(d).into_iter().map(|(j, n)| (j, n, None)).collect();
        v.extend(self.isi.acara.iter().filter(|a| a.tanggal == k).map(|a| (Jenis::Sendiri, a.nama.clone(), Some(a.id))));
        v
    }

    /// Yang perlu diingat berikutnya: event dan awal tiap tahap musim.
    fn terdekat(&self, dari: NaiveDate, n: usize) -> Vec<(NaiveDate, Jenis, String)> {
        let mut v = Vec::new();
        for i in 0..400 {
            let d = dari + Duration::days(i);
            v.extend(self.acara_hari(d).into_iter().map(|(j, nama, _)| (d, j, nama)));
            for m in MUSIM {
                if let Some(t) = m.rentang().iter().position(|r| r.0 == d) {
                    v.push((d, Jenis::Musim, format!("{}: {}", m.nama, TAHAP[t].1)));
                }
            }
            if v.len() >= n {
                break;
            }
        }
        v.truncate(n);
        v
    }

    /// Tugas belum selesai, yang paling mendesak dulu; tanpa tanggal di belakang.
    fn urutan(&self) -> Vec<u64> {
        let mut v: Vec<&Tugas> = self.isi.tugas.iter().filter(|t| !t.selesai).collect();
        v.sort_by_key(|t| (t.tanggal.is_empty(), t.tanggal.clone(), t.id));
        v.iter().map(|t| t.id).collect()
    }

    /// Perintah tur fitur.
    pub fn tur(&mut self, aksi: &str, waktu: f64) {
        self.demo = None;
        if aksi != "ketik" {
            self.detail = false;
        }
        match aksi {
            "januari" => {
                self.tab = Tab::Kalender;
                self.bulan = tgl((2027, 1, 1));
            }
            "ketuk" => {
                self.pilih = TANGGAL_TUR;
                self.detail = true;
            }
            "ketik" => self.demo = Some(waktu),
            "tab-rencana" => self.tab = Tab::Rencana,
            "tab-tugas" => self.tab = Tab::Tugas,
            "tab-catatan" => self.tab = Tab::Catatan,
            "selesai" => {
                let kini = hari_ini();
                self.tab = Tab::Kalender;
                self.bulan = awal_bulan(kini);
                self.pilih = kini;
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------ halaman

    pub fn tampil(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            tema::pilihan(ui, &mut self.tab, &[(Tab::Kalender, "Kalender"), (Tab::Rencana, "Rencana tahunan"), (Tab::Tugas, "Tugas"), (Tab::Catatan, "Catatan")]);
            tur::tandai(ui.ctx(), "kal-tab", ui.min_rect());
        });
        ui.add_space(12.0);
        if !self.galat.is_empty() {
            tema::label_latar(ui, RichText::new(&self.galat).color(tema::merah()));
        }
        self.pita_urung(ui);
        match self.tab {
            Tab::Kalender => self.hal_kalender(ui),
            Tab::Rencana => self.hal_rencana(ui),
            Tab::Tugas => self.hal_tugas(ui),
            Tab::Catatan => self.hal_catatan(ui),
        }
        ui.add_space(20.0);
        if self.detail {
            self.popup_detail(ui.ctx());
        }
    }

    /// Yang baru dihapus masih bisa dikembalikan selama 8 detik.
    fn pita_urung(&mut self, ui: &mut egui::Ui) {
        let now = ui.input(|i| i.time);
        let Some((b, t)) = &self.buangan else { return };
        if now - t > 8.0 {
            self.buangan = None;
            return;
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
        let teks = match b {
            Buangan::Tugas(v) if v.len() > 1 => format!("{} tugas dihapus.", v.len()),
            Buangan::Tugas(_) => "Tugas dihapus.".into(),
            Buangan::Catatan(_) => "Catatan dihapus.".into(),
            Buangan::Acara(_) => "Acara dihapus.".to_string(),
        };
        let mut urung = false;
        ui.horizontal(|ui| {
            tema::label_latar(ui, RichText::new(teks));
            urung = tema::tombol(ui, "Urungkan");
        });
        ui.add_space(6.0);
        if urung {
            match self.buangan.take().unwrap().0 {
                Buangan::Tugas(v) => self.isi.tugas.extend(v),
                Buangan::Catatan(c) => self.isi.catatan.push(c),
                Buangan::Acara(a) => self.isi.acara.push(a),
            }
            self.berubah(ui);
        }
    }

    fn hal_kalender(&mut self, ui: &mut egui::Ui) {
        let lebar = ui.available_width();
        if lebar > 860.0 {
            let kanan = 330.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.allocate_ui_with_layout(Vec2::new(lebar - kanan - 10.0, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| self.kisi(ui));
                ui.allocate_ui_with_layout(Vec2::new(kanan, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| self.samping(ui));
            });
        } else {
            self.kisi(ui);
            ui.add_space(8.0);
            self.samping(ui);
        }
    }

    fn kisi(&mut self, ui: &mut egui::Ui) {
        let kini = hari_ini();
        let r = ui.scope(|ui| tema::kotak(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tema::kap(&format!("{} {}", BULAN[self.bulan.month0() as usize], self.bulan.year()))).font(tema::f_judul(28.0)).color(tema::warna_teks()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if tema::tombol(ui, "Berikutnya") {
                        self.bulan = geser_bulan(self.bulan, 1);
                    }
                    if tema::tombol(ui, "Hari ini") {
                        self.bulan = awal_bulan(kini);
                        self.pilih = kini;
                    }
                    if tema::tombol(ui, "Sebelumnya") {
                        self.bulan = geser_bulan(self.bulan, -1);
                    }
                });
            });
            ui.add_space(6.0);
            let lb = ui.available_width() / 7.0;
            let (k, _) = ui.allocate_exact_size(Vec2::new(lb * 7.0, 20.0), Sense::hover());
            for (i, h) in HARI.iter().enumerate() {
                let w = if i == 6 { tema::merah() } else { tema::redup() };
                ui.painter().text(egui::pos2(k.left() + lb * i as f32 + 6.0, k.center().y), egui::Align2::LEFT_CENTER, if lb < 74.0 { &h[..3] } else { h }, tema::f_tebal(12.0), w);
            }
            let mulai = self.bulan - Duration::days(self.bulan.weekday().num_days_from_monday() as i64);
            let akhir = geser_bulan(self.bulan, 1);
            let baris = ((akhir - mulai).num_days() as usize).div_ceil(7);
            let (k, _) = ui.allocate_exact_size(Vec2::new(lb * 7.0, TINGGI_SEL * baris as f32), Sense::hover());
            for b in 0..baris {
                let r = egui::Rect::from_min_size(k.min + Vec2::new(0.0, TINGGI_SEL * b as f32), Vec2::new(lb * 7.0, TINGGI_SEL));
                self.minggu(ui, mulai + Duration::days(7 * b as i64), r, kini);
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for j in [Jenis::Libur, Jenis::Promo, Jenis::Momen, Jenis::Rutin, Jenis::Sendiri] {
                    tema::lencana(ui, j.nama(), j.warna());
                }
            });
            if self.bulan.year() != 2027 {
                ui.label(RichText::new("Jadwal musim dan libur yang lengkap baru ada untuk 2027.").small().color(tema::redup()));
            }
        }));
        tur::tandai(ui.ctx(), "kal-kisi", r.response.rect);
    }

    /// Satu baris minggu: kotak tanggal dengan event hari itu saja.
    fn minggu(&mut self, ui: &mut egui::Ui, awal: NaiveDate, r: egui::Rect, kini: NaiveDate) {
        let lb = r.width() / 7.0;
        for i in 0..7usize {
            let d = awal + Duration::days(i as i64);
            let s = egui::Rect::from_min_size(r.min + Vec2::new(lb * i as f32, 0.0), Vec2::new(lb, r.height())).shrink(2.0);
            if d == TANGGAL_TUR {
                tur::tandai(ui.ctx(), "kal-tanggal", s);
            }
            // teks event boleh dua baris; yang tidak muat dihitung sebagai "+n"
            let o = if d.month() == self.bulan.month() { 1.0 } else { 0.45 };
            let mut isi = self.acara_hari(d);
            // yang paling penting di atas; warnanya mengisi seluruh kotak
            isi.sort_by_key(|a| [Jenis::Libur, Jenis::Promo, Jenis::Sendiri, Jenis::Momen].iter().position(|j| *j == a.0).unwrap_or(9));
            let isian = isi.first().map(|a| a.0.warna());
            let tinta = if isian.is_some() && o == 1.0 { tema::hitam() } else { tema::warna_teks().gamma_multiply(o) };
            let baris = if isi.len() > 2 { 1 } else { 2 };
            let mut y = s.top() + 26.0;
            let mut gambar = Vec::new();
            for (j, n, _) in &isi {
                let mut t = egui::text::LayoutJob::simple(n.replace("Cutoff, download rekap penjualan", "Cutoff rekap").replace(" (perkiraan)", ""), tema::f_tebal(12.0), tinta, s.width() - 20.0);
                t.wrap.max_rows = baris;
                let g = ui.painter().layout_job(t);
                if y + g.size().y > s.bottom() - 2.0 {
                    break;
                }
                let h = g.size().y;
                gambar.push((y, j.warna().gamma_multiply(o), g));
                y += h + 4.0;
            }
            if self.sel(ui, d, s, kini, isi.len() - gambar.len(), isian) {
                self.pilih = d;
                self.detail = true;
            }
            for (n, (y, warna, g)) in gambar.into_iter().enumerate() {
                let p = ui.painter();
                let mut x = s.left() + 9.0;
                // event kedua dan seterusnya membawa warnanya sendiri
                if n > 0 && Some(warna) != isian {
                    p.rect(egui::Rect::from_min_size(egui::pos2(x, y + 4.0), Vec2::splat(8.0)), 2.0, warna, Stroke::new(1.0, tinta), egui::StrokeKind::Inside);
                    x += 12.0;
                }
                p.galley(egui::pos2(x, y), g, tinta);
            }
        }
    }

    /// Satu kotak tanggal; true = diketuk.
    fn sel(&self, ui: &mut egui::Ui, d: NaiveDate, s: egui::Rect, kini: NaiveDate, lebih: usize, isian: Option<Color32>) -> bool {
        let resp = ui.interact(s.expand(2.0), ui.id().with(("sel", d.num_days_from_ce())), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let kunci = d.to_string();
        let tugas = self.isi.tugas.iter().filter(|t| !t.selesai && t.tanggal == kunci).count();
        let dalam = d.month() == self.bulan.month();
        let dipilih = d == self.pilih;
        let redup = if dalam { 1.0 } else { 0.35 };
        let libur = d.weekday().num_days_from_monday() == 6 || libur(d).iter().any(|a| a.0 == Jenis::Libur && !a.1.starts_with("Awal"));
        let p = ui.painter_at(s.expand(1.0));
        let r = tema::pal().rk;
        let alas = if dipilih { tema::stabilo().gamma_multiply(0.3) } else if resp.hovered() { tema::pal().lunak } else { Color32::TRANSPARENT };
        let garis = if dipilih { Stroke::new(tema::tebal(), tema::hitam()) } else { Stroke::new(1.0, tema::redup().gamma_multiply(0.35 * redup)) };
        p.rect(s, r, alas, garis, egui::StrokeKind::Inside);
        if let Some(w) = isian {
            // warna penuh supaya tanggal penting langsung terlihat; dipilih = bingkai tebal
            let w = if resp.hovered() { w.lerp_to_gamma(tema::hitam(), 0.08) } else { w };
            p.rect(s, r, w.gamma_multiply(if dalam { 1.0 } else { 0.25 }), if dipilih { garis } else { Stroke::new(1.0, tema::hitam().gamma_multiply(0.35 * redup)) }, egui::StrokeKind::Inside);
        }
        // angka tanggal; hari ini berlatar gelap
        let a = s.min + Vec2::new(15.0, 12.0);
        let warna = if libur { tema::merah() } else if isian.is_some() && dalam { tema::hitam() } else { tema::warna_teks() };
        if d == kini {
            p.rect_filled(egui::Rect::from_center_size(a, Vec2::new(24.0, 18.0)), r.min(6), tema::hitam());
            p.text(a, egui::Align2::CENTER_CENTER, d.day(), tema::f_tebal(13.0), tema::putih());
        } else {
            p.text(a, egui::Align2::CENTER_CENTER, d.day(), tema::f_tebal(13.0), warna.gamma_multiply(redup));
        }
        let mut ket = Vec::new();
        if tugas > 0 {
            ket.push(format!("{tugas} tugas"));
        }
        if lebih > 0 {
            ket.push(format!("+{lebih}"));
        }
        p.text(egui::pos2(s.right() - 6.0, a.y), egui::Align2::RIGHT_CENTER, ket.join("  "), egui::FontId::proportional(10.5), tema::redup());
        resp.clicked()
    }

    /// Panel samping: tahap yang sedang berjalan hari ini dan yang berikutnya.
    fn samping(&mut self, ui: &mut egui::Ui) {
        let kini = hari_ini();
        tema::kotak(ui, |ui| {
            tema::sub(ui, "Kerjakan sekarang");
            for m in MUSIM {
                let Some(t) = m.tahap_pada(kini) else { continue };
                ui.horizontal(|ui| {
                    tema::lencana(ui, TAHAP[t].0, warna_tahap(t));
                    ui.add(egui::Label::new(RichText::new(m.nama).font(tema::f_tebal(14.0)).color(tema::warna_teks())).truncate());
                });
                ui.label(RichText::new(format!("Sampai {}. {}", tgl_pendek(m.rentang()[t].1), TAHAP[t].2)).small().color(tema::redup()));
                ui.add_space(4.0);
            }
            if let Some(m) = MUSIM.iter().find(|m| (m.dekor().0..=m.dekor().1).contains(&kini)) {
                ui.label(RichText::new(format!("Dekorasi toko: {} sampai {}.", m.nama, tgl_pendek(m.dekor().1))).color(tema::warna_teks()));
            }
        });
        ui.add_space(6.0);
        tema::kotak(ui, |ui| {
            tema::sub(ui, "Berikutnya");
            for (d, j, n) in self.terdekat(kini + Duration::days(1), 7) {
                if self.baris_event(ui, d, j, &n, kini) {
                    self.pilih = d;
                    self.bulan = awal_bulan(d);
                    self.detail = true;
                }
            }
        });
    }

    /// Popup rincian satu tanggal: event, tahap tiap musim, dekorasi, ide motif, dan tugas.
    fn popup_detail(&mut self, ctx: &egui::Context) {
        let (d, kini) = (self.pilih, hari_ini());
        let kulit = crate::kulit::ada("panel").is_some();
        let bingkai = egui::Frame::new().fill(tema::putih()).stroke(tema::tepi()).corner_radius(if kulit { tema::sudut() } else { 0.into() }).shadow(tema::bayangan(8)).inner_margin(24);
        let tinggi = (ctx.content_rect().height() - 250.0).max(160.0);
        let mut tutup = false;
        let r = egui::Modal::new(egui::Id::new("detail-tanggal")).frame(bingkai).show(ctx, |ui| {
            let _alas = tema::Alas::panel(ui);
            ui.set_width(780.0f32.min(ctx.content_rect().width() - 90.0));
            ui.horizontal(|ui| {
                ui.label(RichText::new(tema::kap(&tgl_panjang(d))).font(tema::f_judul(26.0)).color(tema::hitam()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| tutup = silang(ui, "Tutup"));
            });
            let merah: Vec<&str> = libur(d).into_iter().filter(|a| !PENTING.contains(&a.1)).map(|a| a.1).collect();
            let mut ket = jarak(d, kini);
            if !merah.is_empty() {
                ket += &format!(". Tanggal merah atau cuti: {}", merah.join(", "));
            }
            ui.label(RichText::new(ket).color(tema::redup()));
            ui.add_space(8.0);
            egui::ScrollArea::vertical().id_salt(("detail", d)).max_height(tinggi).auto_shrink([false, true]).show(ui, |ui| {
                self.isi_detail(ui, d);
            });
            ui.add_space(12.0);
            tutup |= tema::tombol_warna(ui, true, "Tutup", tema::stabilo());
        });
        tur::tandai(ctx, "kal-detail", r.response.rect);
        if tutup || r.should_close() {
            self.detail = false;
            self.isian.clear();
        }
    }

    fn isi_detail(&mut self, ui: &mut egui::Ui, d: NaiveDate) {
        for (j, n, id) in self.acara_hari(d) {
            ui.horizontal(|ui| {
                tema::lencana(ui, j.nama(), j.warna());
                ui.label(RichText::new(n).font(tema::f_tebal(15.0)));
                if let Some(i) = id.filter(|_| silang(ui, "Hapus acara")).and_then(|id| self.isi.acara.iter().position(|a| a.id == id)) {
                    self.buangan = Some((Buangan::Acara(self.isi.acara.remove(i)), ui.input(|i| i.time)));
                    self.berubah(ui);
                }
            });
        }
        let mut ada = false;
        for m in MUSIM {
            let Some(t) = m.tahap_pada(d) else { continue };
            ada = true;
            ui.add_space(8.0);
            egui::Frame::new().fill(warna_tahap(t).gamma_multiply(0.28)).stroke(Stroke::new(1.5, tema::hitam())).corner_radius(tema::pal().rk).inner_margin(14).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tema::kap(m.nama)).font(tema::f_judul(20.0)));
                    let h = m.hari_h();
                    let n = (h - d).num_days();
                    ui.label(RichText::new(if n > 0 { format!("{}, H-{n}", tgl_pendek(h)) } else if n == 0 { "Hari H".into() } else { format!("{}, H+{}", tgl_pendek(h), -n) }).color(tema::redup()));
                });
                ui.label(TAHAP[t].2);
                ui.add_space(6.0);
                let dua = ui.available_width() > 560.0;
                kolom(ui, if dua { 2 } else { 1 }, |k| {
                // garis waktu empat tahap; yang sedang berjalan ditebalkan
                k[0].vertical(|ui| {
                for (i, (a, b)) in m.rentang().into_iter().enumerate() {
                    ui.horizontal(|ui| {
                        let (q, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        let garis = Stroke::new(1.5, tema::hitam());
                        ui.painter().circle(q.center(), 6.0, if i == t { tema::hitam() } else { warna_tahap(i) }, garis);
                        let f = if i == t { tema::f_tebal(14.0) } else { egui::FontId::proportional(14.0) };
                        let (q, _) = ui.allocate_exact_size(Vec2::new(122.0, 18.0), Sense::hover());
                        ui.painter().text(q.left_center(), egui::Align2::LEFT_CENTER, rentang_teks(a, b), f.clone(), tema::hitam());
                        ui.label(RichText::new(TAHAP[i].0).font(f));
                    });
                }
                });
                let akhir = k.len() - 1;
                k[akhir].vertical(|ui| {
                let (a, b) = m.dekor();
                for (k, v) in [(format!("Dekorasi {}", rentang_teks(a, b)), m.dekorasi), ("Ide motif".into(), m.motif)] {
                    ui.label(RichText::new(k).font(tema::f_tebal(13.0)));
                    ui.label(v);
                    ui.add_space(3.0);
                }
                });
                });
                ui.add_space(4.0);
                ui.label(RichText::new(m.catatan).color(tema::redup()));
            });
        }
        if !ada {
            ui.add_space(4.0);
            ui.label(RichText::new("Tidak ada musim yang sedang disiapkan di tanggal ini.").color(tema::redup()));
        }
        ui.add_space(12.0);
        tema::sub(ui, "Tugas tanggal ini");
        let kunci = d.to_string();
        let ids: Vec<u64> = self.isi.tugas.iter().filter(|t| t.tanggal == kunci).map(|t| t.id).collect();
        for id in ids {
            self.baris_tugas(ui, id, false);
        }
        // contoh saat tur: tampil saja, tidak disimpan
        let lama = self.demo.map(|t| ui.input(|i| i.time) - t);
        let mut contoh = lama.map(|t| KETIK.chars().take((t / 0.055) as usize).collect::<String>());
        if lama.is_some() {
            ui.ctx().request_repaint();
        }
        let teks = contoh.as_mut().unwrap_or(&mut self.isian);
        let resp = tema::isian(ui, egui::TextEdit::singleline(teks).hint_text("Tulis tugas atau acara").desired_width(ui.available_width() - 8.0).id_salt("kal-isian"));
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.add_space(4.0);
        let (mut t, mut a) = (enter, false);
        ui.horizontal(|ui| {
            t |= tema::tombol(ui, "Jadikan tugas");
            a = tema::tombol(ui, "Jadikan acara");
        });
        if self.demo.is_none() && (t || a) && !self.isian.trim().is_empty() {
            let teks = std::mem::take(&mut self.isian);
            if a {
                let id = self.id();
                self.isi.acara.push(AcaraSendiri { id, tanggal: kunci, nama: teks.trim().into() });
            } else {
                self.tambah_tugas(&teks, Some(d), "");
            }
            self.berubah(ui);
            if enter {
                resp.request_focus();
            }
        }
    }

    fn baris_event(&self, ui: &mut egui::Ui, d: NaiveDate, j: Jenis, nama: &str, kini: NaiveDate) -> bool {
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(r, tema::pal().rk, tema::pal().lunak);
        }
        let t = egui::Rect::from_min_size(r.min + Vec2::new(2.0, 4.0), Vec2::new(54.0, 22.0));
        p.rect_filled(t, tema::pal().rk.min(6), j.warna());
        p.text(t.center(), egui::Align2::CENTER_CENTER, tgl_pendek(d), tema::f_tebal(12.0), tema::hitam());
        let h = p.layout_no_wrap(jarak(d, kini), egui::FontId::proportional(12.0), tema::redup());
        let g = sebaris(p, nama, egui::FontId::proportional(14.0), tema::warna_teks(), r.width() - 72.0 - h.size().x);
        p.galley(egui::pos2(t.right() + 8.0, r.center().y - g.size().y / 2.0), g, tema::warna_teks());
        p.galley(egui::pos2(r.right() - h.size().x - 2.0, r.center().y - h.size().y / 2.0), h, tema::redup());
        resp.clicked()
    }

    /// Satu tugas: centang, tanggal, hapus.
    fn baris_tugas(&mut self, ui: &mut egui::Ui, id: u64, tanggal: bool) {
        let Some(i) = self.isi.tugas.iter().position(|t| t.id == id) else { return };
        let kini = hari_ini();
        let (mut ubah, mut hapus) = (false, false);
        let t = &mut self.isi.tugas[i];
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                hapus = silang(ui, "Hapus tugas");
                if let Some(d) = baca_tgl(&t.tanggal).filter(|_| tanggal) {
                    let w = if t.selesai { tema::redup() } else if d < kini { tema::merah() } else { tema::redup() };
                    ui.label(RichText::new(if t.selesai { tgl_pendek(d) } else { if ui.max_rect().width() < 420.0 { if d == kini { "Hari ini".into() } else { tgl_pendek(d) } } else { format!("{}, {}", tgl_pendek(d), jarak(d, kini).to_lowercase()) } }).small().color(w));
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ubah = tema::centang(ui, &mut t.selesai, "").changed();
                    // satu baris; teks panjang dipotong dan utuhnya muncul saat disorot kursor
                    let teks = RichText::new(&t.teks).color(if t.selesai { tema::redup() } else { tema::warna_teks() });
                    let l = ui.add(egui::Label::new(teks).truncate().selectable(false).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand);
                    if l.clicked() {
                        t.selesai = !t.selesai;
                        ubah = true;
                    }
                });
            });
        });
        if hapus {
            let t = self.isi.tugas.remove(i);
            self.buangan = Some((Buangan::Tugas(vec![t]), ui.input(|i| i.time)));
        }
        if ubah || hapus {
            self.berubah(ui);
        }
    }

    /// Satu tahun dalam satu layar: satu kartu per bulan. Kartunya diketuk = buka kalendernya.
    fn hal_rencana(&mut self, ui: &mut egui::Ui) {
        let kini = hari_ini();
        let lebar = ui.available_width() - 8.0;
        let n = if lebar > 860.0 { 4 } else if lebar > 600.0 { 3 } else { 2 };
        let sela = 14.0;
        let lb = (lebar - sela * (n - 1) as f32) / n as f32;
        let tg = 136.0;
        let baris = 12usize.div_ceil(n);
        let (k, _) = ui.allocate_exact_size(Vec2::new(lebar, (tg + sela) * baris as f32), Sense::hover());
        for b in 0..12 {
            let q = k.min + Vec2::new((lb + sela) * (b % n) as f32, (tg + sela) * (b / n) as f32);
            self.kartu_bulan(ui, b, egui::Rect::from_min_size(q, Vec2::new(lb, tg)), kini);
        }
        tur::tandai(ui.ctx(), "kal-bulan", k);
        // tulisan pemakai dari versi 1.5.0 tetap bisa dibaca
        let lama: Vec<String> = self.isi.bulan.iter().filter_map(|(k, i)| {
            let b: usize = k.get(5..)?.parse().ok()?;
            let t = format!("{} {}", i.tema, i.rencana).trim().to_string();
            (!t.is_empty()).then(|| format!("{}: {t}", BULAN.get(b.wrapping_sub(1)).unwrap_or(&"")))
        }).collect();
        if !lama.is_empty() {
            tema::kotak(ui, |ui| {
                tema::sub(ui, "Tulisanmu sebelumnya");
                for t in lama {
                    ui.label(t);
                }
            });
        }
    }

    fn kartu_bulan(&mut self, ui: &mut egui::Ui, b: usize, r: egui::Rect, kini: NaiveDate) {
        let (judul, kapan, w) = RENCANA_2027[b];
        let sekarang = kini.year() == 2027 && kini.month0() as usize == b;
        let resp = ui.interact(r, ui.id().with(("bulan", b)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        // terangkat sedikit saat disorot
        let naik = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
        let r = r.translate(Vec2::new(0.0, -3.0 * naik));
        let p = ui.painter();
        let tinta = Color32::from_rgb(30, 27, 46);
        let warna = Color32::from_rgb(w[0], w[1], w[2]);
        let rk = tema::pal().rk;
        p.add(tema::bayangan(4).as_shape(r, rk));
        p.rect(r, rk, warna, Stroke::new(if sekarang { 3.5 } else { tema::tebal() }, tinta), egui::StrokeKind::Inside);
        // piringan terang di balik gambarnya
        let c = egui::pos2(r.right() - 44.0, r.top() + 44.0);
        p.circle_filled(c, 33.0, Color32::from_white_alpha(120));
        gambar_bulan(p, b, c, 1.0 + 0.08 * naik);
        p.text(r.min + Vec2::new(16.0, 14.0), egui::Align2::LEFT_TOP, BULAN[b][..3].to_uppercase(), tema::f_judul(30.0), tinta);
        if sekarang {
            let g = p.layout_no_wrap("Bulan ini".into(), tema::f_tebal(11.5), Color32::WHITE);
            let q = egui::Rect::from_min_size(r.min + Vec2::new(16.0, 52.0), g.size() + Vec2::new(14.0, 6.0));
            p.rect_filled(q, rk.min(8), tinta);
            p.galley(q.min + Vec2::new(7.0, 3.0), g, Color32::WHITE);
        }
        let g = sebaris(p, judul, tema::f_tebal(15.5), tinta, r.width() - 30.0);
        p.galley(egui::pos2(r.left() + 16.0, r.bottom() - 52.0), g, tinta);
        p.text(egui::pos2(r.left() + 16.0, r.bottom() - 13.0), egui::Align2::LEFT_BOTTOM, kapan, egui::FontId::proportional(13.0), tinta.gamma_multiply(0.8));
        if resp.clicked() {
            self.bulan = tgl((2027, b as u32 + 1, 1));
            self.tab = Tab::Kalender;
        }
    }

    fn hal_tugas(&mut self, ui: &mut egui::Ui) {
        let kini = hari_ini();
        let r = ui.scope(|ui| tema::kotak(ui, |ui| {
            tema::sub(ui, "Tugas baru");
            let mut tambah = false;
            let resp = tema::isian(ui, egui::TextEdit::singleline(&mut self.isian).id_salt("tugas-isian").hint_text("Contoh: siapkan foto koleksi Imlek").desired_width((ui.available_width() - 8.0).min(620.0)));
            tambah |= resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let enter = tambah;
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (i, n) in ["Tanpa tanggal", "Hari ini", "Besok", "Minggu depan"].iter().enumerate() {
                    if tema::chip(ui, n, self.tenggat == i) {
                        self.tenggat = i;
                    }
                }
                tambah |= tema::tombol(ui, "Tambah");
                tema::info(ui, "Untuk tanggal lain, ketuk tanggalnya di tab Kalender lalu tulis tugasnya di sana.");
            });
            if tambah && !self.isian.trim().is_empty() {
                let teks = std::mem::take(&mut self.isian);
                let d = [None, Some(0), Some(1), Some(7)][self.tenggat].map(|n| kini + Duration::days(n));
                self.tambah_tugas(&teks, d, "");
                self.berubah(ui);
                if enter {
                    resp.request_focus();
                }
            }
        }));
        tur::tandai(ui.ctx(), "kal-tugas", r.response.rect);
        ui.add_space(6.0);
        let ids = self.urutan();
        if ids.is_empty() {
            tema::kotak(ui, |ui| {
                ui.label(RichText::new("Belum ada tugas. Tulis satu di atas, atau buat otomatis dari tab Rencana tahunan.").color(tema::redup()));
            });
        }
        let kelompok = |t: &Tugas| match baca_tgl(&t.tanggal) {
            Some(d) if d < kini => 0,
            Some(d) if d == kini => 1,
            Some(_) => 2,
            None => 3,
        };
        for (g, nama) in ["Terlambat", "Hari ini", "Mendatang", "Tanpa tanggal"].iter().enumerate() {
            let ini: Vec<u64> = ids.iter().copied().filter(|id| self.isi.tugas.iter().any(|t| t.id == *id && kelompok(t) == g)).collect();
            if ini.is_empty() {
                continue;
            }
            tema::kotak(ui, |ui| {
                tema::sub(ui, &format!("{nama} ({})", ini.len()));
                for id in ini {
                    self.baris_tugas(ui, id, true);
                }
            });
            ui.add_space(4.0);
        }
        let beres: Vec<u64> = self.isi.tugas.iter().filter(|t| t.selesai).map(|t| t.id).collect();
        if !beres.is_empty() {
            tema::kotak(ui, |ui| {
                let mut bersih = false;
                ui.horizontal(|ui| {
                    tema::sub(ui, &format!("Selesai ({})", beres.len()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| bersih = tema::tombol(ui, "Hapus yang selesai"));
                });
                for id in beres.iter().rev().take(20) {
                    self.baris_tugas(ui, *id, true);
                }
                if bersih {
                    let (b, s): (Vec<Tugas>, Vec<Tugas>) = std::mem::take(&mut self.isi.tugas).into_iter().partition(|t| t.selesai);
                    self.isi.tugas = s;
                    self.buangan = Some((Buangan::Tugas(b), ui.input(|i| i.time)));
                    self.berubah(ui);
                }
            });
        }
    }

    fn warna_catatan(n: u8) -> Color32 {
        [tema::stabilo(), tema::pink(), tema::ungu_muda(), tema::hijau(), tema::putih()][n as usize % 5]
    }

    fn hal_catatan(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if tema::tombol_utama(ui, true, "Catatan baru") {
                let id = self.id();
                self.isi.catatan.insert(0, Catatan { id, warna: (id % 4) as u8, ..Default::default() });
                self.berubah(ui);
            }
            tema::info(ui, "Tersimpan sendiri di komputer ini. Centang \"Beranda\" supaya catatannya tampil di halaman depan.");
        });
        ui.add_space(8.0);
        if self.isi.catatan.is_empty() {
            tema::kotak(ui, |ui| {
                ui.label(RichText::new("Belum ada catatan. Cocok untuk ide motif, nomor penting, atau hasil rapat.").color(tema::redup()));
            });
            return;
        }
        let lebar = ui.available_width();
        let n = if lebar > 1020.0 { 3 } else if lebar > 660.0 { 2 } else { 1 };
        let (mut ubah, mut hapus) = (false, None);
        for baris in self.isi.catatan.chunks_mut(n) {
            kolom(ui, n, |k| {
                for (ui, c) in k.iter_mut().zip(baris) {
                    panel(ui, Self::warna_catatan(c.warna), |ui| {
                        let w = ui.available_width() - 8.0;
                        ubah |= tema::isian(ui, egui::TextEdit::singleline(&mut c.judul).id_salt(("judul", c.id)).font(tema::f_tebal(16.0)).hint_text("Judul").desired_width(w)).changed();
                        ubah |= tema::isian(ui, egui::TextEdit::multiline(&mut c.isi).id_salt(("isi", c.id)).hint_text("Tulis di sini").desired_rows(6).desired_width(w)).changed();
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ubah |= tema::centang(ui, &mut c.beranda, "Beranda").changed();
                            if tema::tombol(ui, "Warna") {
                                c.warna = (c.warna + 1) % 5;
                                ubah = true;
                            }
                            if silang(ui, "Hapus catatan") {
                                hapus = Some(c.id);
                            }
                        });
                    });
                }
            });
            ui.add_space(4.0);
        }
        if let Some(i) = hapus.and_then(|id| self.isi.catatan.iter().position(|c| c.id == id)) {
            self.buangan = Some((Buangan::Catatan(self.isi.catatan.remove(i)), ui.input(|i| i.time)));
            ubah = true;
        }
        if ubah {
            self.berubah(ui);
        }
    }

    // ------------------------------------------------------------------ Beranda

    /// Ringkasan di Beranda: event terdekat, tugas, catatan. true = buka halaman Kalender.
    pub fn ringkas(&mut self, ui: &mut egui::Ui) -> bool {
        let kini = hari_ini();
        let mut buka = None;
        let n = if ui.available_width() > 860.0 { 3 } else { 1 };
        let r = ui.scope(|ui| kolom(ui, n, |k| {
            let akhir = k.len() - 1;
            let tinggi = if n == 3 { 150.0 } else { 0.0 };
            let kepala = |ui: &mut egui::Ui, judul: &str| {
                let mut b = false;
                ui.horizontal(|ui| {
                    tema::sub(ui, judul);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| b = tema::tombol(ui, "Buka"));
                });
                b
            };
            panel(&mut k[0], tema::putih(), |ui| {
                ui.set_min_height(tinggi);
                if kepala(ui, "Event terdekat") {
                    buka = Some(Tab::Kalender);
                }
                for (d, j, nama) in self.terdekat(kini, 3) {
                    if self.baris_event(ui, d, j, &nama, kini) {
                        self.pilih = d;
                        self.bulan = awal_bulan(d);
                        self.detail = true;
                        buka = Some(Tab::Kalender);
                    }
                }
            });
            panel(&mut k[1.min(akhir)], tema::putih(), |ui| {
                ui.set_min_height(tinggi);
                let ids = self.urutan();
                if kepala(ui, &if ids.is_empty() { "Tugas".to_string() } else { format!("Tugas ({})", ids.len()) }) {
                    buka = Some(Tab::Tugas);
                }
                for id in ids.iter().take(3) {
                    self.baris_tugas(ui, *id, true);
                }
                if ids.len() < 3 {
                    let resp = tema::isian(ui, egui::TextEdit::singleline(&mut self.isian_beranda).id_salt("tugas-beranda").hint_text("Tulis tugas, lalu Enter").desired_width(ui.available_width() - 8.0));
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.isian_beranda.trim().is_empty() {
                        let t = std::mem::take(&mut self.isian_beranda);
                        self.tambah_tugas(&t, None, "");
                        self.berubah(ui);
                        resp.request_focus();
                    }
                }
            });
            let c = self.isi.catatan.iter().find(|c| c.beranda).cloned();
            panel(&mut k[2.min(akhir)], c.as_ref().map_or(tema::putih(), |c| Self::warna_catatan(c.warna)), |ui| {
                ui.set_min_height(tinggi);
                let judul = c.as_ref().map(|c| c.judul.trim()).filter(|j| !j.is_empty()).unwrap_or("Catatan");
                let judul: String = if judul.chars().count() > 18 { judul.chars().take(17).chain(['…']).collect() } else { judul.into() };
                if kepala(ui, &judul) {
                    buka = Some(Tab::Catatan);
                }
                match &c {
                    Some(c) => {
                        let mut j = egui::text::LayoutJob::simple(c.isi.clone(), egui::FontId::proportional(14.0), tema::hitam(), ui.available_width());
                        j.wrap.max_rows = 5;
                        ui.label(j);
                    }
                    None => {
                        ui.label(RichText::new("Centang \"Beranda\" di salah satu catatan supaya tampil di sini.").color(tema::redup()));
                    }
                }
            });
        }));
        tur::tandai(ui.ctx(), "beranda-ringkas", r.response.rect);
        if let Some(t) = buka {
            self.tab = t;
        }
        buka.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(b: u32, h: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, b, h).unwrap()
    }

    #[test]
    fn jumlah_libur_resmi() {
        let n = |j: Jenis| RESMI_2027.iter().filter(|a| a.2 == j).count();
        assert_eq!((n(Jenis::Libur), n(Jenis::Cuti)), (18, 8));
        // hari menurut Setneg: 1 = Senin
        for (b, h, w) in [(1, 1, 5), (1, 5, 2), (2, 6, 6), (3, 8, 1), (3, 10, 3), (5, 17, 1), (5, 20, 4), (8, 17, 2), (12, 26, 7), (11, 26, 5)] {
            assert_eq!(d(b, h).weekday().number_from_monday(), w, "{b}/{h}");
        }
    }

    #[test]
    fn musim_rapi() {
        for m in MUSIM {
            let r = m.rentang();
            assert!(r.iter().all(|x| x.0 <= x.1), "{} terbalik", m.nama);
            assert!(r.windows(2).all(|w| w[0].1 + Duration::days(1) == w[1].0), "{} bercelah", m.nama);
            assert!(m.dekor().0 <= m.hari_h() && m.hari_h() <= m.dekor().1, "dekorasi {}", m.nama);
        }
        // satu dekorasi pada satu waktu
        assert!(MUSIM.windows(2).all(|w| w[0].dekor().1 < w[1].dekor().0));
        // tidak pernah lebih dari yang muat di kotak tanggal
        for i in 0..366 {
            let t = d(1, 1) + Duration::days(i);
            let n = MUSIM.iter().filter(|m| m.tahap_pada(t).is_some()).count();
            assert!(n <= 3, "{t}: {n} musim");
        }
    }

    #[test]
    fn hanya_yang_penting() {
        assert!(acara(d(1, 5)).is_empty() && acara(d(8, 15)).is_empty() && acara(d(3, 26)).len() == 1);
        assert_eq!(acara(d(2, 6))[0].1, "Imlek");
        assert_eq!(acara(d(3, 10))[0].1, "Lebaran");
        assert_eq!(libur(d(1, 5))[0].1, "Isra Mikraj");
    }

    #[test]
    fn cutoff_dan_gajian() {
        let ada = |t: NaiveDate, n: &str| acara(t).iter().any(|a| a.1.starts_with(n));
        for b in 1..=12 {
            let akhir = geser_bulan(d(b, 1), 1) - Duration::days(1);
            assert!(ada(akhir, "Gajian") && ada(d(b, 26), "Cutoff"), "bulan {b}");
            let n = (1..=akhir.day()).filter(|h| ada(d(b, *h), "Gajian")).count();
            assert_eq!(n, 1);
        }
        assert!(ada(d(2, 28), "Gajian") && ada(NaiveDate::from_ymd_opt(2028, 2, 29).unwrap(), "Gajian"));
    }

    #[test]
    fn bulan_dan_jarak() {
        assert_eq!(geser_bulan(d(1, 1), -1), NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
        assert_eq!(geser_bulan(d(12, 1), 1), NaiveDate::from_ymd_opt(2028, 1, 1).unwrap());
        assert_eq!(jarak(d(3, 10), d(3, 9)), "Besok");
    }

    #[test]
    fn simpan_dan_buka_lagi() {
        let f = std::env::temp_dir().join(format!("ivy-rencana-{}", std::process::id()));
        std::fs::create_dir_all(&f).unwrap();
        let ctx = egui::Context::default();
        let mut h = HalRencana::baru(&f);
        h.tambah_tugas("  Uji \"kutip\" & é ", Some(d(3, 10)), "");
        let id = h.id();
        h.isi.catatan.push(Catatan { id, judul: "A".into(), isi: "baris 1\nbaris 2".into(), warna: 2, beranda: true });
        h.isi.bulan.insert("2027-03".into(), IsiBulan { tema: String::new(), rencana: "x".into() });
        h.ubah = Some(0.0);
        h.simpan(&ctx, true);
        assert!(h.galat.is_empty(), "{}", h.galat);
        assert_eq!(HalRencana::baru(&f).isi, h.isi);
        // file rusak: disalin dulu, tidak hilang
        std::fs::write(f.join("rencana.json"), "{rusak").unwrap();
        assert!(!HalRencana::baru(&f).galat.is_empty());
        let ada = std::fs::read_dir(&f).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("rencana-rusak-"));
        assert!(ada);
        std::fs::remove_dir_all(&f).unwrap();
    }
}

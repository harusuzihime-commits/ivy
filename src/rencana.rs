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

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Jenis {
    Libur,
    Cuti,
    Promo,
    Momen,
    Rutin,
    Sendiri,
}

impl Jenis {
    fn nama(self) -> &'static str {
        match self {
            Jenis::Libur => "Libur",
            Jenis::Cuti => "Cuti bersama",
            Jenis::Promo => "Promo",
            Jenis::Momen => "Momen",
            Jenis::Rutin => "Rutin",
            Jenis::Sendiri => "Acaramu",
        }
    }
    fn warna(self) -> Color32 {
        match self {
            Jenis::Libur => tema::pink(),
            Jenis::Cuti => tema::pal().lunak,
            Jenis::Promo => tema::stabilo(),
            Jenis::Momen => tema::ungu_muda(),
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

const MOMEN: &[(u32, u32, &str)] = &[
    (2, 14, "Valentine"),
    (4, 21, "Hari Kartini"),
    (7, 23, "Hari Anak Nasional"),
    (9, 4, "Hari Pelanggan Nasional"),
    (10, 2, "Hari Batik Nasional"),
    (10, 22, "Hari Santri"),
    (10, 28, "Hari Sumpah Pemuda"),
    (11, 12, "Hari Ayah"),
    (11, 25, "Hari Guru"),
    (12, 22, "Hari Ibu"),
    (12, 31, "Malam Tahun Baru"),
];

/// Semua event bawaan pada satu tanggal.
pub fn acara(d: NaiveDate) -> Vec<(Jenis, String)> {
    let (b, h) = (d.month(), d.day());
    let mut v: Vec<(Jenis, String)> = Vec::new();
    if d.year() == 2027 {
        v.extend(RESMI_2027.iter().filter(|a| (a.0, a.1) == (b, h)).map(|a| (a.2, a.3.to_string())));
    } else {
        v.extend(LIBUR_TETAP.iter().filter(|a| (a.0, a.1) == (b, h)).map(|a| (Jenis::Libur, a.2.to_string())));
    }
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

/// (tema, isi rencana, ide motif, tanggal puncak, nama puncak) per bulan 2027.
const RENCANA_2027: [(&str, &str, &str, (u32, u32), &str); 12] = [
    ("Promo Tahun Baru", "Diskon awal tahun. Mulai naikkan koleksi Imlek dan warna Lebaran.", "Garis lebar, abstrak sapuan kuas, biru terang.", (1, 31), "Gajian Januari"),
    ("Imlek & mulai Ramadan", "Imlek 6 Feb, lalu ganti ke koleksi Ramadan. Lebaran datang cepat tahun ini.", "Bunga plum dan burung bangau, merah dan emas. Untuk Ramadan: krem, cokelat, navy.", (2, 6), "Imlek"),
    ("Lebaran & THR", "Puncak belanja akhir Februari sampai minggu pertama Maret. Cek jadwal libur ekspedisi.", "Motif halus dua warna: olive-burgundy, krem-cokelat tua, butter yellow.", (3, 10), "Lebaran"),
    ("Sale habis Lebaran", "Habiskan stok koleksi Lebaran, lalu kenalkan motif baru.", "Tropis lukisan tangan, daun besar.", (4, 4), "4.4"),
    ("Iduladha & Waisak", "Libur berdekatan 17-20 Mei, cocok untuk koleksi jalan-jalan.", "Pemandangan ala kartu pos, pantai, pohon kelapa.", (5, 17), "Iduladha"),
    ("Libur sekolah", "Koleksi liburan keluarga, ayah dan anak seragam.", "Buah jeruk, pantai, hewan lucu.", (6, 19), "Libur sekolah"),
    ("Back to school", "Promo 7.7 dan kemeja santai untuk kuliah atau kerja.", "Geometrik kecil, garis bowling retro.", (7, 7), "7.7"),
    ("Promo Merdeka", "Diskon angka 17 dan 8. Siapkan sebelum libur panjang.", "Merah putih, burung dan flora Nusantara.", (8, 17), "17 Agustus"),
    ("Hari Pelanggan", "Voucher untuk pembeli lama, lanjut promo 9.9.", "Retro 60-70an: karat, mustard, olive.", (9, 9), "9.9"),
    ("Hari Batik", "Naikkan motif batik modern sebelum 2 Oktober.", "Batik modern, tenun, paisley besar.", (10, 2), "Hari Batik"),
    ("Hari Ayah & Black Friday", "Kado ayah 12 Nov, promo 11.11, lalu Black Friday 26 Nov.", "Kamera tua, piringan hitam, kopi: motif benda kecil.", (11, 11), "11.11"),
    ("Natal & Tahun Baru", "Koleksi Natal siap sejak November. Tutup tahun dengan 12.12.", "Natal, bintang, pohon cemara, rumah jahe.", (12, 12), "12.12"),
];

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
    /// "2027-03" -> rencana yang sudah diubah pemakai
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
    pesan: String,
    /// tur: contoh mengetik mulai detik ini (tidak mengubah data)
    demo: Option<f64>,
}

const KETIK: &str = "Siapkan motif Lebaran";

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
        HalRencana { berkas, isi, tab: Tab::default(), bulan: awal_bulan(kini), pilih: kini, isian: String::new(), isian_beranda: String::new(), tenggat: 0, ubah: None, galat, buangan: None, pesan: String::new(), demo: None }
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

    /// Event penting berikutnya (tanpa cuti bersama).
    fn terdekat(&self, dari: NaiveDate, n: usize) -> Vec<(NaiveDate, Jenis, String)> {
        let mut v = Vec::new();
        for i in 0..400 {
            let d = dari + Duration::days(i);
            for (j, nama, _) in self.acara_hari(d) {
                if j != Jenis::Cuti {
                    v.push((d, j, nama));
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
        match aksi {
            "maret" => {
                self.tab = Tab::Kalender;
                self.bulan = NaiveDate::from_ymd_opt(2027, 3, 1).unwrap();
            }
            "ketuk" => self.pilih = NaiveDate::from_ymd_opt(2027, 3, 10).unwrap(),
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
                ui.allocate_ui_with_layout(Vec2::new(kanan, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| self.rincian(ui));
            });
        } else {
            self.kisi(ui);
            ui.add_space(8.0);
            self.rincian(ui);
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
            let tg = 76.0;
            let (k, _) = ui.allocate_exact_size(Vec2::new(lb * 7.0, tg * baris as f32), Sense::hover());
            for i in 0..baris * 7 {
                let d = mulai + Duration::days(i as i64);
                let s = egui::Rect::from_min_size(k.min + Vec2::new(lb * (i % 7) as f32, tg * (i / 7) as f32), Vec2::new(lb, tg)).shrink(2.0);
                if d == NaiveDate::from_ymd_opt(2027, 3, 10).unwrap() {
                    tur::tandai(ui.ctx(), "kal-tanggal", s);
                }
                if self.sel(ui, d, s, kini) {
                    self.pilih = d;
                    if d.month() != self.bulan.month() {
                        self.bulan = awal_bulan(d);
                    }
                }
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for j in [Jenis::Libur, Jenis::Cuti, Jenis::Promo, Jenis::Momen, Jenis::Rutin, Jenis::Sendiri] {
                    tema::lencana(ui, j.nama(), j.warna());
                }
            });
            if self.bulan.year() != 2027 {
                ui.label(RichText::new("Daftar libur resmi yang lengkap baru ada untuk 2027. Tahun lain hanya libur bertanggal tetap.").small().color(tema::redup()));
            }
        }));
        tur::tandai(ui.ctx(), "kal-kisi", r.response.rect);
    }

    /// Satu kotak tanggal; true = diketuk.
    fn sel(&self, ui: &mut egui::Ui, d: NaiveDate, s: egui::Rect, kini: NaiveDate) -> bool {
        let resp = ui.interact(s, ui.id().with(("sel", d.num_days_from_ce())), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let acara = self.acara_hari(d);
        let kunci = d.to_string();
        let tugas = self.isi.tugas.iter().filter(|t| !t.selesai && t.tanggal == kunci).count();
        let dalam = d.month() == self.bulan.month();
        let dipilih = d == self.pilih;
        let redup = if dalam { 1.0 } else { 0.35 };
        let libur = d.weekday().num_days_from_monday() == 6 || acara.iter().any(|a| a.0 == Jenis::Libur);
        let p = ui.painter_at(s.expand(1.0));
        let r = tema::pal().rk;
        let alas = if dipilih { tema::stabilo().gamma_multiply(0.45) } else if resp.hovered() { tema::pal().lunak } else { Color32::TRANSPARENT };
        let garis = if dipilih { Stroke::new(tema::tebal(), tema::hitam()) } else { Stroke::new(1.0, tema::redup().gamma_multiply(0.35 * redup)) };
        p.rect(s, r, alas, garis, egui::StrokeKind::Inside);
        // angka tanggal; hari ini berlatar gelap
        let a = s.min + Vec2::new(15.0, 13.0);
        let warna = if libur { tema::merah() } else { tema::warna_teks() };
        if d == kini {
            p.rect_filled(egui::Rect::from_center_size(a, Vec2::new(24.0, 18.0)), r.min(6), tema::hitam());
            p.text(a, egui::Align2::CENTER_CENTER, d.day(), tema::f_tebal(13.0), tema::putih());
        } else {
            p.text(a, egui::Align2::CENTER_CENTER, d.day(), tema::f_tebal(13.0), warna.gamma_multiply(redup));
        }
        if tugas > 0 {
            p.text(egui::pos2(s.right() - 6.0, a.y), egui::Align2::RIGHT_CENTER, format!("{tugas} tugas"), egui::FontId::proportional(10.5), tema::redup());
        }
        for (i, (j, n, _)) in acara.iter().take(2).enumerate() {
            let b = egui::Rect::from_min_size(egui::pos2(s.left() + 4.0, s.top() + 25.0 + 23.0 * i as f32), Vec2::new(s.width() - 8.0, 20.0));
            p.rect_filled(b, r.min(4), j.warna().gamma_multiply(redup));
            let sisa = if i == 1 && acara.len() > 2 { format!("{n} +{}", acara.len() - 2) } else { n.clone() };
            let g = sebaris(&p, &sisa, egui::FontId::proportional(11.5), tema::hitam().gamma_multiply(redup.max(0.6)), b.width() - 8.0);
            p.galley(egui::pos2(b.left() + 4.0, b.center().y - g.size().y / 2.0), g, tema::hitam());
        }
        let resp = if acara.is_empty() { resp } else { resp.on_hover_text(acara.iter().map(|a| a.1.as_str()).collect::<Vec<_>>().join("\n")) };
        resp.clicked()
    }

    fn rincian(&mut self, ui: &mut egui::Ui) {
        let (d, kini) = (self.pilih, hari_ini());
        let r = ui.scope(|ui| tema::kotak(ui, |ui| {
            tema::sub(ui, &tgl_panjang(d));
            ui.label(RichText::new(jarak(d, kini)).color(tema::redup()));
            ui.add_space(6.0);
            let acara = self.acara_hari(d);
            for (j, n, id) in &acara {
                ui.horizontal(|ui| {
                    tema::lencana(ui, j.nama(), j.warna());
                    ui.add(egui::Label::new(n).wrap());
                    if let Some(id) = id {
                        if silang(ui, "Hapus acara") {
                            if let Some(i) = self.isi.acara.iter().position(|a| a.id == *id) {
                                self.buangan = Some((Buangan::Acara(self.isi.acara.remove(i)), ui.input(|i| i.time)));
                                self.berubah(ui);
                            }
                        }
                    }
                });
            }
            let kunci = d.to_string();
            let ids: Vec<u64> = self.isi.tugas.iter().filter(|t| t.tanggal == kunci).map(|t| t.id).collect();
            if acara.is_empty() && ids.is_empty() && self.demo.is_none() {
                ui.label(RichText::new("Belum ada apa-apa di tanggal ini.").color(tema::redup()));
            }
            for id in ids {
                self.baris_tugas(ui, id, false);
            }
            // contoh saat tur: tampil saja, tidak disimpan
            let lama = self.demo.map(|t| ui.input(|i| i.time) - t);
            let mut contoh = lama.map(|t| KETIK.chars().take((t / 0.055) as usize).collect::<String>());
            if lama.is_some_and(|t| t > 2.0) {
                ui.horizontal(|ui| {
                    tema::centang(ui, &mut false, KETIK);
                    tema::lencana(ui, "Contoh", tema::hijau());
                });
                contoh = Some(String::new());
            }
            if lama.is_some() {
                ui.ctx().request_repaint();
            }
            ui.add_space(8.0);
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
        }));
        tur::tandai(ui.ctx(), "kal-rincian", r.response.rect);
        ui.add_space(6.0);
        tema::kotak(ui, |ui| {
            tema::sub(ui, "Event berikutnya");
            for (d, j, n) in self.terdekat(kini, 6) {
                if self.baris_event(ui, d, j, &n, kini) {
                    self.pilih = d;
                    self.bulan = awal_bulan(d);
                }
            }
        });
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

    fn hal_rencana(&mut self, ui: &mut egui::Ui) {
        let kini = hari_ini();
        ui.horizontal_wrapped(|ui| {
            tema::label_latar(ui, RichText::new("Rencana 2027. Semua isinya bisa kamu ubah.").color(tema::pal().redup_latar));
            tema::info(ui, "\"Buat tugas persiapan\" menambah tiga tugas: desain motif 45 hari, layout dan mockup 30 hari, lalu upload dan daftar promo 14 hari sebelum puncak promonya.");
        });
        if !self.pesan.is_empty() {
            tema::label_latar(ui, RichText::new(&self.pesan).font(tema::f_tebal(13.0)));
        }
        ui.add_space(6.0);
        let lebar = ui.available_width();
        let n = if lebar > 1020.0 { 3 } else if lebar > 660.0 { 2 } else { 1 };
        let bulan: Vec<usize> = (0..12).collect();
        for (bi, baris) in bulan.chunks(n).enumerate() {
            let r = ui.scope(|ui| kolom(ui, n, |k| {
                for (ui, &b) in k.iter_mut().zip(baris) {
                    self.kartu_bulan(ui, b, kini);
                }
            }));
            if bi == 0 {
                tur::tandai(ui.ctx(), "kal-bulan", r.response.rect);
            }
            ui.add_space(4.0);
        }
    }

    fn kartu_bulan(&mut self, ui: &mut egui::Ui, b: usize, kini: NaiveDate) {
        let (tema_, rencana, motif, puncak, nama_puncak) = RENCANA_2027[b];
        let kunci = format!("2027-{:02}", b + 1);
        let mut isi = self.isi.bulan.get(&kunci).cloned().unwrap_or(IsiBulan { tema: tema_.into(), rencana: rencana.into() });
        let sebelum = isi.clone();
        let sekarang = kini.year() == 2027 && kini.month0() as usize == b;
        let puncak = NaiveDate::from_ymd_opt(2027, puncak.0, puncak.1).unwrap();
        let mut buat = false;
        panel(ui, tema::putih(), |ui| {
            ui.horizontal(|ui| {
                tema::sub(ui, BULAN[b]);
                if sekarang {
                    tema::lencana(ui, "Bulan ini", tema::stabilo());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if tema::tombol(ui, "Buka") {
                        self.bulan = NaiveDate::from_ymd_opt(2027, b as u32 + 1, 1).unwrap();
                        self.pilih = puncak;
                        self.tab = Tab::Kalender;
                    }
                });
            });
            let w = ui.available_width() - 8.0;
            tema::isian(ui, egui::TextEdit::singleline(&mut isi.tema).id_salt(("tema", b)).font(tema::f_tebal(15.0)).hint_text("Tema promo").desired_width(w));
            tema::isian(ui, egui::TextEdit::multiline(&mut isi.rencana).id_salt(("rencana", b)).hint_text("Rencana bulan ini").desired_rows(3).desired_width(w));
            ui.add_space(4.0);
            ui.label(RichText::new("Ide motif").font(tema::f_tebal(12.0)).color(tema::redup()));
            ui.label(RichText::new(motif).small().color(tema::warna_teks()));
            ui.add_space(6.0);
            let punya: Vec<bool> = self.isi.tugas.iter().filter(|t| t.asal == kunci).map(|t| t.selesai).collect();
            if !punya.is_empty() {
                let s = punya.iter().filter(|x| **x).count();
                ui.label(RichText::new(format!("Persiapan: {s} dari {} tugas selesai", punya.len())).font(tema::f_tebal(13.0)).color(tema::warna_teks()));
            } else if puncak < kini {
                ui.label(RichText::new(format!("{nama_puncak} sudah lewat.")).color(tema::redup()));
            } else {
                buat = tema::tombol(ui, "Buat tugas persiapan");
            }
        });
        if isi != sebelum {
            self.isi.bulan.insert(kunci.clone(), isi);
            self.berubah(ui);
        }
        if buat {
            for (h, apa) in [(45, "Desain motif"), (30, "Layout dan mockup"), (14, "Upload dan daftar promo")] {
                self.tambah_tugas(&format!("{apa}: {nama_puncak}"), Some((puncak - Duration::days(h)).max(kini)), &kunci);
            }
            self.pesan = format!("3 tugas persiapan {nama_puncak} ditambahkan ke tab Tugas.");
            self.berubah(ui);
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

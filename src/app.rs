//! Tampilan Ivy (egui, native).

use crate::alat;
use crate::data::{self, Setelan, Toko};
use crate::mockup;
use crate::update;
use crate::layout::{self, Atur, AturPanel, IsiTepi, Mentahan, Pelukis, Pola, Sumber, Susunan};
use crate::po;
use crate::tema;
use eframe::egui::{self, Color32, RichText, Sense, Stroke, Vec2};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

// ------------------------------------------------------------------ pekerjaan latar belakang

#[derive(Default)]
pub struct Kerja {
    pub jalan: bool,
    pub progres: f32,
    pub log: Vec<String>,
}

type Tugas = Arc<Mutex<Kerja>>;

fn mulai(t: &Tugas, ctx: &egui::Context, f: impl FnOnce(&Tugas) + Send + 'static) {
    {
        let mut k = t.lock().unwrap();
        if k.jalan {
            return;
        }
        k.jalan = true;
        k.progres = 0.0;
        k.log.clear();
    }
    let t2 = t.clone();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        f(&t2);
        t2.lock().unwrap().jalan = false;
        ctx.request_repaint();
    });
}

fn catat(t: &Tugas, s: impl Into<String>) {
    t.lock().unwrap().log.push(s.into());
}

fn tampil_tugas(ui: &mut egui::Ui, t: &Tugas) {
    let k = t.lock().unwrap();
    if k.jalan {
        ui.add(egui::ProgressBar::new(k.progres).show_percentage().animate(true));
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
    }
    if !k.log.is_empty() {
        ui.add_space(8.0);
        egui::ScrollArea::vertical().max_height(220.0).stick_to_bottom(true).id_salt(ui.next_auto_id()).show(ui, |ui| {
            for l in &k.log {
                let warna = if l.starts_with("GAGAL") { tema::MERAH } else { ui.visuals().text_color() };
                ui.label(RichText::new(l).color(warna).monospace());
            }
        });
    }
}

// ------------------------------------------------------------------ halaman

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hal {
    Asisten,
    Layout,
    Mockup,
    Po,
    Vector,
    Upscale,
    Konversi,
    Toko,
    Corel,
    Tentang,
}

pub struct App {
    data: PathBuf,
    setelan: Setelan,
    hal: Hal,
    layout: HalLayout,
    po: HalPo,
    vector: HalAlat,
    upscale: HalAlat,
    mockup: HalAlat,
    mockup_toko: String,
    konversi: HalAlat,
    set_vector: alat::SetelanVector,
    set_upscale: alat::SetelanUpscale,
    set_konversi: alat::SetelanKonversi,
    pesan: String,
    update: update::Bersama,
    /// popup update sudah ditutup ("Nanti") untuk sesi ini
    popup_nanti: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext) -> App {
        tema::pasang(&cc.egui_ctx);
        let data = data::folder_data();
        let setelan = Setelan::muat(&data);
        let app = App {
            data,
            setelan,
            hal: Hal::Asisten,
            layout: HalLayout::default(),
            po: HalPo::default(),
            vector: HalAlat::default(),
            upscale: HalAlat::default(),
            mockup: HalAlat::default(),
            mockup_toko: String::new(),
            konversi: HalAlat::default(),
            set_vector: Default::default(),
            set_upscale: Default::default(),
            set_konversi: Default::default(),
            pesan: String::new(),
            update: Default::default(),
            popup_nanti: false,
        };
        // cek versi baru sekali saat dibuka (versi rilis saja)
        if !cfg!(debug_assertions) {
            update::cek_latar(&app.update, &cc.egui_ctx);
        }
        app
    }

    fn simpan_setelan(&mut self) {
        self.pesan = match self.setelan.simpan(&self.data) {
            Ok(_) => "Setelan tersimpan.".into(),
            Err(e) => format!("Gagal menyimpan setelan: {e}"),
        };
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("IVY").font(tema::f_judul(44.0)).color(tema::PUTIH));
            let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
            ui.painter().rect_filled(r.translate(Vec2::new(0.0, 8.0)), 0.0, tema::STABILO);
        });
        ui.label(RichText::new("Asisten tim marketing").color(Color32::from_rgb(0x9A, 0x9A, 0x9A)));
        ui.add_space(16.0);

        // toko aktif
        ui.label(RichText::new("TOKO AKTIF").font(tema::f_tebal(11.0)).color(Color32::from_rgb(0x8A, 0x8A, 0x8A)));
        let nama: Vec<String> = self.setelan.toko.iter().map(|t| t.nama.clone()).collect();
        let mut aktif = self.setelan.toko_aktif.min(nama.len() - 1);
        ui.scope(|ui| {
            ui.visuals_mut().override_text_color = Some(tema::HITAM);
            egui::ComboBox::from_id_salt("toko-aktif")
                .selected_text(RichText::new(&nama[aktif]).font(tema::f_tebal(14.0)))
                .width(ui.available_width() - 4.0)
                .show_ui(ui, |ui| {
                    for (i, n) in nama.iter().enumerate() {
                        ui.selectable_value(&mut aktif, i, n);
                    }
                });
        });
        if aktif != self.setelan.toko_aktif {
            self.setelan.toko_aktif = aktif;
            self.layout.kotor = true;
            self.simpan_setelan();
        }
        ui.add_space(14.0);

        let grup = [
            ("KERJA", vec![(Hal::Asisten, "Beranda"), (Hal::Layout, "Layout pola"), (Hal::Mockup, "Mockup"), (Hal::Po, "Ganti PO")]),
            ("GAMBAR", vec![(Hal::Vector, "Vector"), (Hal::Upscale, "Upscale"), (Hal::Konversi, "Konversi & nama")]),
            ("PENGATURAN", vec![(Hal::Toko, "Toko"), (Hal::Tentang, "Tentang & update")]),
        ];
        for (judul, isi) in grup {
            ui.label(RichText::new(judul).font(tema::f_tebal(11.0)).color(Color32::from_rgb(0x8A, 0x8A, 0x8A)));
            ui.add_space(2.0);
            for (h, t) in isi {
                if tema::item_nav(ui, t, ikon_hal(h).0, self.hal == h) {
                    self.hal = h;
                }
            }
            ui.add_space(10.0);
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.add_space(12.0);
            ui.label(RichText::new(format!("Versi {}", env!("CARGO_PKG_VERSION"))).small().color(Color32::from_rgb(0x8A, 0x8A, 0x8A)));
            if let update::Status::Ada(r) = &*self.update.lock().unwrap() {
                ui.label(RichText::new(format!("Versi {} tersedia", r.versi)).small().color(tema::STABILO));
            }
            if !self.pesan.is_empty() {
                ui.label(RichText::new(&self.pesan).small().color(tema::STABILO));
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.popup_update(ui.ctx());
        egui::Panel::left("nav")
            .exact_size(236.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(tema::HITAM).inner_margin(egui::Margin::symmetric(16, 0)))
            .show(ui, |ui| {
                ui.visuals_mut().override_text_color = Some(tema::PUTIH);
                self.sidebar(ui)
            });
        egui::CentralPanel::default_margins()
            .frame(egui::Frame::new().fill(tema::LATAR).inner_margin(egui::Margin { left: 32, right: 28, top: 24, bottom: 16 }))
            .show(ui, |ui| match self.hal {
            Hal::Asisten => {
                egui::ScrollArea::vertical().show(ui, |ui| self.hal_asisten(ui));
            }
            Hal::Layout => {
                let toko = self.setelan.toko().clone();
                self.layout.tampil(ui, &self.data, &toko)
            }
            Hal::Mockup => {
                egui::ScrollArea::vertical().show(ui, |ui| self.hal_mockup(ui));
            }
            Hal::Po => {
                egui::ScrollArea::vertical().show(ui, |ui| self.po.tampil(ui, &mut self.setelan, &self.data));
            }
            Hal::Vector => {
                egui::ScrollArea::vertical().show(ui, |ui| self.hal_vector(ui));
            }
            Hal::Upscale => {
                egui::ScrollArea::vertical().show(ui, |ui| self.hal_upscale(ui));
            }
            Hal::Konversi => {
                egui::ScrollArea::vertical().show(ui, |ui| self.hal_konversi(ui));
            }
            Hal::Toko => {
                egui::ScrollArea::vertical().show(ui, |ui| self.hal_toko(ui));
            }
            Hal::Corel => hal_belum(
                ui,
                Hal::Corel,
                "Engine Corel",
                "Membuat layout lewat CorelDRAW 2022 ke atas: buka template .cdr, isi tiap panel, lalu ekspor JPG CMYK. \
                 Juga untuk mengambil bentuk pola dari template .cdr baru.",
                "Sementara ini pakai Layout pola. Bentuk pola yang dipakai diambil dari template Corel yang sama, \
                 jadi hasilnya mengikuti template itu.",
            ),
            Hal::Tentang => {
                let ctx = ui.ctx().clone();
                hal_tentang(ui, &self.update, &ctx);
            }
        });
    }
}

/// Unduh dan pasang versi baru di latar belakang; Ivy menutup diri saat installer mulai.
fn mulai_update(st: &update::Bersama, ctx: &egui::Context, r: &update::Rilis) {
    let r = r.clone();
    let (st2, ctx2) = (st.clone(), ctx.clone());
    *st.lock().unwrap() = update::Status::Mengunduh;
    std::thread::spawn(move || match update::unduh_dan_pasang(&r) {
        Ok(_) => ctx2.send_viewport_cmd(egui::ViewportCommand::Close),
        Err(e) => {
            *st2.lock().unwrap() = update::Status::Gagal(e.to_string());
            ctx2.request_repaint();
        }
    });
}

impl App {
    /// Popup saat ada versi baru (sekali per sesi, bisa ditunda).
    fn popup_update(&mut self, ctx: &egui::Context) {
        let status = self.update.lock().unwrap().clone();
        let (judul, isi, bisa) = match &status {
            update::Status::Ada(r) if !self.popup_nanti => (format!("UPDATE {}", r.versi), r.catatan.clone(), true),
            update::Status::Mengunduh => ("MENGUPDATE…".to_string(), "Mengunduh versi baru. Ivy akan tertutup lalu terbuka lagi sendiri.".to_string(), false),
            _ => return,
        };
        egui::Modal::new(egui::Id::new("popup-update"))
            .frame(
                egui::Frame::new()
                    .fill(tema::STABILO)
                    .stroke(Stroke::new(tema::TEBAL, tema::HITAM))
                    .shadow(egui::Shadow { offset: [6, 6], blur: 0, spread: 0, color: tema::HITAM })
                    .inner_margin(24),
            )
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(RichText::new(judul).font(tema::f_judul(34.0)).color(tema::HITAM));
                ui.label(RichText::new(format!("Kamu memakai versi {}. Versi baru sudah tersedia.", update::VERSI)).color(tema::HITAM));
                if !isi.trim().is_empty() {
                    ui.add_space(6.0);
                    ui.label(RichText::new(isi.trim()).color(tema::HITAM));
                }
                ui.add_space(14.0);
                if bisa {
                    ui.horizontal(|ui| {
                        if tema::tombol_warna(ui, true, "Update sekarang", tema::PUTIH) {
                            if let update::Status::Ada(r) = &status {
                                mulai_update(&self.update, ctx, r);
                            }
                        }
                        if tema::tombol(ui, "Nanti") {
                            self.popup_nanti = true;
                        }
                    });
                } else {
                    ui.spinner();
                }
            });
    }
}

fn hal_tentang(ui: &mut egui::Ui, st: &update::Bersama, ctx: &egui::Context) {
    tema::kepala_ikon(ui, Some(ikon_hal(Hal::Tentang)), "Tentang & update", "Ivy memperbarui dirinya sendiri dari GitHub.");
    ui.set_max_width(720.0);
    tema::kotak(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("IVY {}", update::VERSI)).font(tema::f_judul(30.0)));
            tema::lencana(ui, "Gratis & terbuka", tema::HIJAU);
        });
        ui.label("Asisten tim marketing: layout pola tanpa Corel, ganti PO, upscale AI, vector, konversi.");
        tema::jalur(ui, &format!("github.com/{}", update::REPO));
    });
    ui.add_space(8.0);
    let status = st.lock().unwrap().clone();
    let warna = match status {
        update::Status::Ada(_) => tema::STABILO,
        update::Status::Gagal(_) => tema::PINK,
        _ => tema::PUTIH,
    };
    tema::kotak_warna(ui, warna, |ui| {
        tema::sub(ui, "Update");
        match &status {
            update::Status::Belum => {
                ui.label("Belum dicek.");
            }
            update::Status::Mengecek => {
                ui.label("Mengecek versi terbaru…");
            }
            update::Status::Terbaru => {
                ui.label("Ivy sudah versi terbaru.");
            }
            update::Status::Mengunduh => {
                ui.label("Mengunduh dan memasang. Ivy akan tertutup lalu terbuka lagi sendiri.");
            }
            update::Status::Gagal(e) => {
                ui.label(format!("Gagal mengecek: {e}"));
            }
            update::Status::Ada(r) => {
                ui.label(RichText::new(format!("Versi {} tersedia.", r.versi)).font(tema::f_tebal(15.0)));
                if !r.catatan.trim().is_empty() {
                    ui.label(RichText::new(r.catatan.trim()).color(tema::HITAM));
                }
                ui.add_space(6.0);
                if tema::tombol_utama(ui, true, "Update sekarang") {
                    mulai_update(st, ctx, r);
                }
            }
        }
        ui.add_space(6.0);
        if !matches!(status, update::Status::Mengecek | update::Status::Mengunduh) && tema::tombol(ui, "Cek update") {
            update::cek_latar(st, ctx);
        }
    });
}

fn hal_belum(ui: &mut egui::Ui, h: Hal, judul: &str, rencana: &str, sekarang: &str) {
    tema::kepala_ikon(ui, Some(ikon_hal(h)), judul, "");
    ui.horizontal(|ui| tema::lencana(ui, "Menyusul", tema::PINK));
    ui.add_space(10.0);
    ui.set_max_width(720.0);
    tema::kotak(ui, |ui| {
        tema::sub(ui, "Rencananya");
        ui.label(rencana);
    });
    ui.add_space(8.0);
    tema::kotak_warna(ui, tema::STABILO, |ui| {
        tema::sub(ui, "Untuk sekarang");
        ui.label(sekarang);
    });
}

fn ikon_hal(h: Hal) -> (tema::Ikon, Color32) {
    use tema::Ikon::*;
    match h {
        Hal::Asisten => (Beranda, tema::STABILO),
        Hal::Layout => (Kaos, tema::STABILO),
        Hal::Mockup => (Gambar, tema::PINK),
        Hal::Po => (Kalender, tema::PINK),
        Hal::Vector => (Pena, tema::UNGU_MUDA),
        Hal::Upscale => (Perbesar, tema::HIJAU),
        Hal::Konversi => (Tukar, tema::STABILO),
        Hal::Toko => (Toko, tema::UNGU_MUDA),
        Hal::Corel => (Gir, tema::PINK),
        Hal::Tentang => (Info, tema::HIJAU),
    }
}

fn pilih_gambar(multi: bool) -> Vec<PathBuf> {
    let d = rfd::FileDialog::new().add_filter("Gambar", &alat::EKSTENSI_GAMBAR);
    if multi { d.pick_files().unwrap_or_default() } else { d.pick_file().into_iter().collect() }
}

// ------------------------------------------------------------------ Asisten

impl App {
    fn hal_asisten(&mut self, ui: &mut egui::Ui) {
        let sapa = if self.setelan.pemakai.is_empty() { "HALO.".to_string() } else { format!("HALO, {}.", self.setelan.pemakai.to_uppercase()) };
        ui.label(RichText::new(sapa).font(tema::f_judul(60.0)).color(tema::HITAM));
        ui.horizontal(|ui| {
            ui.label(RichText::new("Kerja untuk toko").color(tema::REDUP));
            tema::lencana(ui, &self.setelan.toko().nama, tema::UNGU_MUDA);
        });
        ui.add_space(22.0);

        let kartu = [
            (Hal::Layout, "Layout pola", "Gambar mentahan jadi layout semua ukuran. Geser motif per panel, ekspor JPG CMYK 300 DPI.", tema::STABILO),
            (Hal::Mockup, "Mockup", "Pasang motif ke mockup PSD toko. Tekstur dan bayangan kain tetap dari PSD.", tema::PINK),
            (Hal::Po, "Ganti PO", "Ubah PO / tidak PO di file mass update Shopee dan TikTok, massal atau dari data penjualan.", tema::PUTIH),
            (Hal::Vector, "Vector", "Gambar PNG/JPG jadi SVG yang bisa dibuka di Corel.", tema::PUTIH),
            (Hal::Upscale, "Upscale", "Perbesar mentahan kecil 2x, 3x atau 4x.", tema::PUTIH),
            (Hal::Konversi, "Konversi & nama", "Ubah format, ukuran dan nama banyak file sekaligus.", tema::PUTIH),
            (Hal::Toko, "Toko", "Atur pola, folder hasil dan mockup tiap toko.", tema::UNGU_MUDA),
        ];
        let kolom = if ui.available_width() > 900.0 { 3 } else { 2 };
        let lebar = (ui.available_width() - 20.0 * (kolom as f32 - 1.0)) / kolom as f32;
        let g = tema::GESER as f32;
        for baris in kartu.chunks(kolom) {
            let (baris_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 180.0 + g), Sense::hover());
            for (i, (h, judul, isi, warna)) in baris.iter().enumerate() {
                let x = baris_rect.min.x + i as f32 * (lebar + 20.0);
                let kotak = egui::Rect::from_min_size(egui::pos2(x, baris_rect.min.y), Vec2::new(lebar - g, 180.0));
                let id = ui.id().with(("kartu", *judul));
                let resp = ui.interact(kotak, id, Sense::click());
                let ditekan = resp.is_pointer_button_down_on();
                let k = if ditekan { kotak.translate(Vec2::splat(g)) } else { kotak };
                let p = ui.painter();
                if !ditekan {
                    p.rect_filled(kotak.translate(Vec2::splat(g)), 2.0, tema::HITAM);
                }
                let isi_warna = if resp.hovered() && *warna == tema::PUTIH { Color32::from_rgb(0xF6, 0xFF, 0xD6) } else { *warna };
                p.rect(k, 2.0, isi_warna, Stroke::new(tema::TEBAL, tema::HITAM), egui::StrokeKind::Inside);
                let pad = 18.0;
                let (ik, warna_ik) = ikon_hal(*h);
                let ubin = egui::Rect::from_min_size(k.min + Vec2::new(pad, pad), Vec2::splat(40.0));
                tema::ubin_ikon(p, ubin, ik, if *warna == tema::PUTIH { warna_ik } else { tema::PUTIH });
                let panah = egui::Rect::from_min_size(egui::pos2(k.max.x - pad - 30.0, k.min.y + pad), Vec2::splat(30.0));
                p.rect_filled(panah, 0.0, if resp.hovered() { tema::UNGU } else { tema::HITAM });
                p.text(panah.center(), egui::Align2::CENTER_CENTER, "↗", tema::f_tebal(17.0), tema::PUTIH);
                p.text(egui::pos2(k.min.x + pad, k.min.y + 72.0), egui::Align2::LEFT_TOP, judul.to_uppercase(), tema::f_judul(26.0), tema::HITAM);
                let galley = p.layout(isi.to_string(), egui::FontId::proportional(13.5), Color32::from_rgb(0x2A, 0x2A, 0x2A), k.width() - 2.0 * pad);
                p.galley(egui::pos2(k.min.x + pad, k.min.y + 108.0), galley, tema::HITAM);
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    self.hal = *h;
                }
            }
            ui.add_space(20.0 - g);
        }

        ui.add_space(6.0);
        ui.columns(2, |c| {
            tema::kotak(&mut c[0], |ui| {
                tema::sub(ui, "Sudah bisa dipakai");
                ui.add_space(4.0);
                for t in [
                    "Layout pola tanpa Corel + geser per panel",
                    "Ganti PO massal Shopee / TikTok",
                    "PO pintar dari laporan penjualan Shopee",
                    "Upscale AI (Real-ESRGAN, di komputer sendiri)",
                    "Mockup dari PSD toko, otomatis setelah layout",
                    "Vector, konversi & ganti nama",
                    "Profil per toko",
                ] {
                    tema::status(ui, true, t);
                }
            });
            tema::kotak(&mut c[1], |ui| {
                tema::sub(ui, "Menyusul");
                ui.add_space(4.0);
                for t in [
                    "Tambah pola baru (koko, dll)",
                    "Alur otomatis mentahan sampai mockup",
                ] {
                    tema::status(ui, false, t);
                }
            });
        });
    }
}

// ------------------------------------------------------------------ Layout

const DPI_PRATINJAU: f64 = 18.0;

#[derive(Default)]
struct HalLayout {
    jalur: Option<PathBuf>,
    mentahan: Option<Arc<Mentahan>>,
    sumber_prev: Option<Sumber>,
    size: String,
    pilih: BTreeMap<String, bool>,
    atur: HashMap<String, AturPanel>,
    panel: Option<String>,
    tex: Option<egui::TextureHandle>,
    sus: Option<Susunan>,
    kotor: bool,
    galat: String,
    cache_pola: HashMap<String, Arc<Pola>>,
    tugas: Tugas,
    /// set pola yang sedang dipakai (bawaan: set milik toko)
    set: String,
}

fn baca_config(data: &Path, toko: &Toko) -> anyhow::Result<serde_json::Value> {
    let p = data.join(&toko.config);
    let t = std::fs::read_to_string(&p).map_err(|_| anyhow::anyhow!("Config tidak ada: {}", p.display()))?;
    Ok(serde_json::from_str(&t)?)
}

fn isi_tepi(toko: &Toko) -> IsiTepi {
    match toko.isi_tepi.as_str() {
        "kosong" => IsiTepi::Kosong,
        "cermin" => IsiTepi::Cermin,
        _ => IsiTepi::Ulang,
    }
}

fn file_bawaan(data: &Path, set: &str) -> PathBuf {
    data.join("pola").join(set).join("atur_bawaan.json")
}

fn file_atur(hasil: &Path, nama: &str) -> PathBuf {
    hasil.join(nama).join(format!("{nama}_atur.json"))
}

impl HalLayout {
    /// Kunci tempat menyimpan geseran dari seret mouse.
    fn kunci(&self) -> String {
        let nama = self.panel.clone().unwrap_or_default();
        if self.atur.get(&self.size).map(|m| m.contains_key(&nama)).unwrap_or(false) { self.size.clone() } else { SEMUA.to_string() }
    }

    fn pola(&mut self, data: &Path, size: &str) -> anyhow::Result<Arc<Pola>> {
        let key = format!("{}/{size}", self.set);
        if let Some(p) = self.cache_pola.get(&key) {
            return Ok(p.clone());
        }
        let p = Arc::new(Pola::baca(&layout::jalur_pola(data, &self.set, size))?);
        self.cache_pola.insert(key, p.clone());
        Ok(p)
    }

    /// Setelan panel: dari ekspor gambar ini sebelumnya, kalau tidak ada pakai bawaan set pola.
    fn muat_atur(&self, data: &Path, toko: &Toko, nama: &str) -> HashMap<String, AturPanel> {
        let baca = |p: PathBuf| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok());
        baca(file_atur(&toko.folder_hasil(data), nama)).or_else(|| baca(file_bawaan(data, &self.set))).unwrap_or_default()
    }

    fn buka(&mut self, p: PathBuf, toko: &Toko, data: &Path) {
        match layout::muat_mentahan(&p) {
            Ok(m) => {
                self.sumber_prev = Some(m.sumber_rgba(1400));
                self.atur = self.muat_atur(data, toko, &m.nama);
                self.mentahan = Some(Arc::new(m));
                self.jalur = Some(p);
                self.kotor = true;
                self.galat.clear();
            }
            Err(e) => self.galat = e.to_string(),
        }
    }

    fn render_pratinjau(&mut self, ctx: &egui::Context, data: &Path, toko: &Toko) {
        self.kotor = false;
        let (Some(m), Some(_)) = (&self.mentahan, &self.sumber_prev) else { return };
        let nama = m.nama.clone();
        let size = self.size.clone();
        let siap = (|| -> anyhow::Result<_> {
            let pola = self.pola(data, &size)?;
            let config = baca_config(data, toko)?;
            let (cfg, acuan) = layout::siapkan_set(data, &self.set, &toko.set_pola, &config, &pola, &size)?;
            let acuan = match acuan { Some(u) => Some(self.pola(data, &u)?), None => None };
            Ok((pola, cfg, acuan))
        })();
        let hasil = (|| -> anyhow::Result<(Susunan, Vec<u8>)> {
            let (pola, cfg, acuan) = siap?;
            let atur = atur_efektif(&self.atur, &size);
            let kode = format!("{nama} - {size}");
            let src = self.sumber_prev.as_ref().unwrap();
            let sus = layout::susun(&layout::Masukan {
                pola: &pola,
                cfg: &cfg,
                atur: &atur,
                src_w: src.w,
                src_h: src.h,
                dpi: DPI_PRATINJAU,
                kode: &kode,
                acuan: acuan.as_deref(),
            })?;
            let buf = layout::render_utuh(&Pelukis {
                sus: &sus,
                src,
                tinta: layout::TINTA_RGB,
                tepi: isi_tepi(toko),
                kubik: false,
            });
            Ok((sus, buf))
        })();
        match hasil {
            Ok((sus, buf)) => {
                let img = egui::ColorImage::from_rgba_unmultiplied([sus.cw, sus.ch], &buf);
                match &mut self.tex {
                    Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                    None => self.tex = Some(ctx.load_texture("pratinjau", img, egui::TextureOptions::LINEAR)),
                }
                self.sus = Some(sus);
                self.galat.clear();
            }
            Err(e) => {
                self.sus = None;
                self.galat = e.to_string();
            }
        }
    }

    fn tampil(&mut self, ui: &mut egui::Ui, data: &Path, toko: &Toko) {
        let semua_set = data::set_pola_tersedia(data);
        if !semua_set.contains(&self.set) {
            self.set = toko.set_pola.clone();
            self.kotor = true;
        }
        let folder_pola = data.join("pola").join(&self.set);
        let mut ukuran = layout::ukuran_tersedia(&folder_pola);
        if !toko.ukuran.is_empty() {
            ukuran.retain(|u| toko.ukuran.contains(u));
        }
        if !ukuran.contains(&self.size) {
            self.size = if ukuran.contains(&"L".to_string()) { "L".into() } else { ukuran.first().cloned().unwrap_or_default() };
            self.kotor = true;
        }
        for u in &ukuran {
            self.pilih.entry(u.clone()).or_insert(true);
        }

        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Layout)), "Layout pola", "Mesin tanpa Corel. Atur posisi motif di satu ukuran, ukuran lain ikut.");
        ui.horizontal(|ui| {
            if tema::tombol_utama(ui, true, "Pilih gambar mentahan") {
                if let Some(p) = pilih_gambar(false).into_iter().next() {
                    self.buka(p, toko, data);
                }
            }
            let set_lama = self.set.clone();
            egui::ComboBox::from_id_salt("set-pola").width(260.0).selected_text(RichText::new(&self.set).font(tema::f_tebal(13.0))).show_ui(ui, |ui| {
                for s in &semua_set {
                    ui.selectable_value(&mut self.set, s.clone(), s);
                }
            });
            if self.set != set_lama {
                self.kotor = true;
                if let Some(n) = self.mentahan.as_ref().map(|m| m.nama.clone()) {
                    self.atur = self.muat_atur(data, toko, &n);
                }
            }
            if let Some(m) = &self.mentahan {
                tema::jalur(ui, &m.nama);
                tema::lencana(ui, &format!("{} x {} px", m.w, m.h), tema::UNGU_MUDA);
            }
        });
        if ukuran.is_empty() {
            ui.colored_label(tema::MERAH, format!("Set pola '{}' tidak punya file ukuran di {}", self.set, folder_pola.display()));
            return;
        }

        let ctx = ui.ctx().clone();
        if self.kotor {
            self.render_pratinjau(&ctx, data, toko);
        }

        // dua kolom: pratinjau (kiri) dan setelan (kanan, bisa di-scroll)
        ui.add_space(4.0);
        let area = egui::Rect::from_min_max(ui.cursor().min, ui.max_rect().max);
        let lebar_kanan = 340.0;
        let kanan = egui::Rect::from_min_max(egui::pos2(area.max.x - lebar_kanan, area.min.y), egui::pos2(area.max.x - tema::GESER as f32, area.max.y - tema::GESER as f32));
        let kiri = egui::Rect::from_min_max(area.min, egui::pos2(kanan.min.x - 20.0, area.max.y));
        ui.scope_builder(egui::UiBuilder::new().max_rect(kanan), |ui| {
            egui::Frame::new()
                .fill(tema::PUTIH)
                .stroke(Stroke::new(tema::TEBAL, tema::HITAM))
                .shadow(egui::Shadow { offset: [tema::GESER, tema::GESER], blur: 0, spread: 0, color: tema::HITAM })
                .inner_margin(16)
                .show(ui, |ui| {
                    ui.set_min_size(Vec2::new(kanan.width() - 32.0, kanan.height() - 32.0));
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.panel_kanan(ui, data, toko, &ukuran));
                });
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(kiri), |ui| {

            if !self.galat.is_empty() {
                ui.colored_label(tema::MERAH, &self.galat);
            }
            let (Some(tex), Some(sus)) = (&self.tex, &self.sus) else {
                ui.add_space(12.0);
                let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width() - 8.0, (ui.available_height() - 8.0).max(200.0)), Sense::hover());
                let p = ui.painter();
                p.rect(r, 2.0, tema::PUTIH, Stroke::new(tema::TEBAL, tema::HITAM), egui::StrokeKind::Inside);
                let ubin = egui::Rect::from_center_size(r.center() - Vec2::new(0.0, 50.0), Vec2::splat(72.0));
                p.rect_filled(ubin.translate(Vec2::splat(5.0)), 1.0, tema::HITAM);
                tema::ubin_ikon(p, ubin, tema::Ikon::Kaos, tema::STABILO);
                p.text(r.center() + Vec2::new(0.0, 20.0), egui::Align2::CENTER_CENTER, "BELUM ADA GAMBAR", tema::f_judul(26.0), tema::HITAM);
                p.text(r.center() + Vec2::new(0.0, 50.0), egui::Align2::CENTER_CENTER, "Pilih gambar mentahan. Setelah muncul, klik panel lalu seret untuk menggeser motifnya.", egui::FontId::proportional(14.0), tema::REDUP);
                return;
            };
            let avail = ui.available_size();
            let s = (avail.x / sus.cw as f32).min(avail.y / sus.ch as f32).max(0.05);
            let size = Vec2::new(sus.cw as f32 * s, sus.ch as f32 * s);
            let resp = ui.add(egui::Image::new(tex).fit_to_exact_size(size).sense(Sense::click_and_drag()));
            let rect = resp.rect;
            let ke_layar = |p: (f64, f64)| rect.min + Vec2::new(p.0 as f32 * s, p.1 as f32 * s);
            let ke_kanvas = |p: egui::Pos2| (((p.x - rect.min.x) / s) as f64, ((p.y - rect.min.y) / s) as f64);

            // pilih panel dengan klik / mulai seret
            if resp.clicked() || resp.drag_started() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let (x, y) = ke_kanvas(pos);
                    let kena = sus.tempel.iter().rev().find(|t| di_dalam(&t.poly, x, y)).map(|t| t.nama.clone());
                    if kena.is_some() || resp.clicked() {
                        self.panel = kena;
                    }
                }
            }
            if resp.dragged() {
                if let Some(nama) = &self.panel {
                    let d = resp.drag_delta();
                    let kunci = self.kunci();
                    let awal = atur_efektif(&self.atur, &self.size).get(nama).copied().unwrap_or_default();
                    let a = self.atur.entry(kunci).or_default().entry(nama.clone()).or_insert(awal);
                    // geseran di layar -> arah ukuran acuan (panel bisa diputar di ukuran ini)
                    let rel = sus.tempel.iter().find(|t| &t.nama == nama).map(|t| t.putar_acuan).unwrap_or(0.0).to_radians();
                    let (gx, gy) = ((d.x / s) as f64 / sus.ppc, -(d.y / s) as f64 / sus.ppc);
                    a.dx += rel.cos() * gx + rel.sin() * gy;
                    a.dy += -rel.sin() * gx + rel.cos() * gy;
                    self.kotor = true;
                    ctx.request_repaint();
                }
            }
            // garis tepi panel terpilih
            let painter = ui.painter_at(rect);
            for t in &sus.tempel {
                let aktif = self.panel.as_deref() == Some(t.nama.as_str());
                let diatur = atur_efektif(&self.atur, &self.size).contains_key(&t.nama);
                if !aktif && !diatur {
                    continue;
                }
                let warna = if aktif { tema::UNGU } else { tema::MAGENTA_GARIS };
                for sub in &t.poly {
                    let pts: Vec<egui::Pos2> = sub.iter().map(|p| ke_layar(*p)).collect();
                    painter.add(egui::Shape::closed_line(pts, Stroke::new(if aktif { 2.5 } else { 1.5 }, warna)));
                }
            }
            if resp.hovered() {
                if let Some(pos) = resp.hover_pos() {
                    let (x, y) = ke_kanvas(pos);
                    if let Some(t) = sus.tempel.iter().rev().find(|t| di_dalam(&t.poly, x, y)) {
                        resp.on_hover_text(&t.nama);
                    }
                }
            }
        });
    }

    fn panel_kanan(&mut self, ui: &mut egui::Ui, data: &Path, toko: &Toko, ukuran: &[String]) {
        tema::sub(ui, "Ukuran");
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for u in ukuran {
                if tema::chip(ui, u, self.size == *u) && self.size != *u {
                    self.size = u.clone();
                    self.kotor = true;
                }
            }
        });
        tema::pemisah(ui);
        tema::sub(ui, "Panel");
        let panel_list: Vec<String> = self.sus.as_ref().map(|s| {
            let mut v: Vec<String> = Vec::new();
            for t in &s.tempel {
                if !v.contains(&t.nama) {
                    v.push(t.nama.clone());
                }
            }
            v
        }).unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for n in &panel_list {
                let label = n.trim_matches(|c| c == '<' || c == '>').replace('_', " ");
                if tema::chip(ui, &label, self.panel.as_deref() == Some(n)) {
                    self.panel = Some(n.clone());
                }
            }
        });
        if let Some(nama) = self.panel.clone() {
            let size = self.size.clone();
            ui.add_space(8.0);
            tema::label(ui, "Berlaku untuk");
            let pakai_khusus = self.atur.get(&size).map(|m| m.contains_key(&nama)).unwrap_or(false);
            let mut khusus = pakai_khusus;
            tema::pilihan(ui, &mut khusus, &[(false, "Semua ukuran"), (true, &format!("Hanya {size}"))]);
            if khusus != pakai_khusus {
                if khusus {
                    // mulai dari setelan semua ukuran
                    let a = self.atur.get(SEMUA).and_then(|m| m.get(&nama)).copied().unwrap_or_default();
                    self.atur.entry(size.clone()).or_default().insert(nama.clone(), a);
                } else if let Some(m) = self.atur.get_mut(&size) {
                    m.remove(&nama);
                }
                self.kotor = true;
            }
            ui.label(RichText::new(if khusus {
                format!("Perubahan hanya untuk ukuran {size}.")
            } else {
                "Atur sekali, semua ukuran ikut. Ukuran yang punya setelan sendiri tidak ikut berubah.".to_string()
            }).small().color(tema::REDUP));
            let kunci = if khusus { size.clone() } else { SEMUA.to_string() };
            let peta = self.atur.entry(kunci).or_default();
            let mut a = peta.get(&nama).copied().unwrap_or_default();
            let lama = a;
            ui.add_space(6.0);
            egui::Grid::new("atur").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
                tema::label(ui, "Geser kanan (cm)");
                ui.add(egui::DragValue::new(&mut a.dx).speed(0.1).fixed_decimals(1));
                ui.end_row();
                tema::label(ui, "Geser atas (cm)");
                ui.add(egui::DragValue::new(&mut a.dy).speed(0.1).fixed_decimals(1));
                ui.end_row();
                tema::label(ui, "Putar (°)");
                ui.add(egui::DragValue::new(&mut a.putar).speed(1.0).range(-360.0..=360.0));
                ui.end_row();
                tema::label(ui, "Skala");
                ui.add(egui::DragValue::new(&mut a.skala).speed(0.01).range(0.2..=5.0).fixed_decimals(2));
                ui.end_row();
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut a.balik_h, "Cermin kiri-kanan");
                ui.checkbox(&mut a.balik_v, "atas-bawah");
            });
            ui.horizontal(|ui| {
                if tema::tombol(ui, "Putar 90°") {
                    a.putar = (a.putar + 90.0) % 360.0;
                }
                if tema::tombol(ui, "Reset panel") {
                    a = Atur::default();
                }
            });
            if a != lama {
                if a == Atur::default() {
                    peta.remove(&nama);
                } else {
                    peta.insert(nama.clone(), a);
                }
                self.kotor = true;
            }
            ui.horizontal(|ui| {
                if tema::tombol(ui, "Reset semua panel") {
                    self.atur.clear();
                    self.kotor = true;
                }
                if tema::tombol(ui, "Jadikan bawaan set") {
                    let _ = std::fs::write(file_bawaan(data, &self.set), serde_json::to_string_pretty(&self.atur).unwrap_or_default());
                }
            });
            let _ = ukuran;
        } else {
            ui.label(RichText::new("Klik panel di pratinjau atau pilih di atas untuk mengatur posisinya.").color(tema::REDUP));
        }
        if let Some(sus) = &self.sus {
            tema::pemisah(ui);
            for c in &sus.catatan {
                // gambar terlalu kecil untuk cetak? beri saran upscale
                let dpi: Option<f32> = c.split("~").nth(1).and_then(|t| t.split_whitespace().next()).and_then(|n| n.parse().ok());
                if let Some(d) = dpi.filter(|d| *d < 100.0) {
                    tema::kotak_warna(ui, tema::PINK, |ui| {
                        ui.label(RichText::new("GAMBAR KECIL UNTUK CETAK").font(tema::f_tebal(13.0)));
                        ui.label(format!("Ketajamannya sekitar {d:.0} DPI di kain. Perbesar dulu di Upscale (2x sampai 4x) supaya hasil cetak tidak pecah."));
                    });
                }
                let warna = if c.starts_with("Celah") || c.starts_with("Peringatan") { Color32::from_rgb(0xB8, 0x5C, 0x00) } else { tema::REDUP };
                ui.label(RichText::new(c).small().color(warna));
            }
        }
        tema::pemisah(ui);
        tema::sub(ui, "Ekspor siap cetak");
        ui.label(RichText::new("JPG CMYK, 300 DPI, profil Japan Color 2001 Coated").small().color(tema::REDUP));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for u in ukuran {
                let v = self.pilih.entry(u.clone()).or_insert(true);
                if tema::chip(ui, u, *v) {
                    *v = !*v;
                }
            }
        });
        let hasil = toko.folder_hasil(data);
        ui.add_space(4.0);
        tema::jalur(ui, &hasil.display().to_string());
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let siap = self.mentahan.is_some() && !self.tugas.lock().unwrap().jalan;
            if tema::tombol_utama(ui, siap, "Ekspor") {
                self.ekspor(ui.ctx(), data, toko, ukuran);
            }
            if tema::tombol(ui, "Buka folder") {
                data::buka_folder(&hasil);
            }
        });
        tampil_tugas(ui, &self.tugas);
    }

    fn ekspor(&mut self, ctx: &egui::Context, data: &Path, toko: &Toko, ukuran: &[String]) {
        let Some(m) = self.mentahan.clone() else { return };
        let sizes: Vec<String> = ukuran.iter().filter(|u| self.pilih.get(*u).copied().unwrap_or(false)).cloned().collect();
        let atur = self.atur.clone();
        let data = data.to_path_buf();
        let toko = toko.clone();
        let set = self.set.clone();
        let hasil = toko.folder_hasil(&data);
        // simpan setelan panel supaya bisa dibuka lagi
        if let Some(p) = file_atur(&hasil, &m.nama).parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(file_atur(&hasil, &m.nama), serde_json::to_string_pretty(&atur).unwrap_or_default());
        mulai(&self.tugas, ctx, move |t| {
            let jalan = || -> anyhow::Result<()> {
                catat(t, "Menyiapkan warna CMYK…");
                let warna = layout::Warna::baru(&data.join("profiles").join("JapanColor2001Coated.icc"))?;
                let src = m.sumber_cmyk(&warna)?;
                let config = baca_config(&data, &toko)?;
                let n = sizes.len().max(1) as f32;
                for (i, size) in sizes.iter().enumerate() {
                    let mulai_t = std::time::Instant::now();
                    let pola = Pola::baca(&layout::jalur_pola(&data, &set, size))?;
                    let (cfg, acuan) = layout::siapkan_set(&data, &set, &toko.set_pola, &config, &pola, size)?;
                    let acuan = match acuan { Some(u) => Some(Pola::baca(&layout::jalur_pola(&data, &set, &u))?), None => None };
                    let a = &atur_efektif(&atur, size);
                    let kode = format!("{} - {size}", m.nama);
                    let sus = layout::susun(&layout::Masukan {
                        pola: &pola,
                        cfg: &cfg,
                        atur: a,
                        src_w: src.w,
                        src_h: src.h,
                        dpi: 300.0,
                        kode: &kode,
                        acuan: acuan.as_ref(),
                    })?;
                    let out = hasil.join(&m.nama).join(format!("{}_{size}.jpg", m.nama));
                    let p = Pelukis { sus: &sus, src: &src, tinta: layout::TINTA_CMYK, tepi: isi_tepi(&toko), kubik: true };
                    let tt = t.clone();
                    let i0 = i as f32;
                    layout::simpan_jpg_cmyk(&p, 300, &warna.icc, &out, &move |f| {
                        tt.lock().unwrap().progres = (i0 + f) / n;
                    })?;
                    catat(t, format!("OK  {size}: {} ({:.0} dtk)", out.display(), mulai_t.elapsed().as_secs_f32()));
                }
                let motif = mockup::Motif { rgb: m.rgb.clone(), w: m.w, h: m.h };
                for (sisi, psd) in daftar_mockup(&toko) {
                    catat(t, format!("Membuat mockup {sisi}…"));
                    let out = hasil.join(&m.nama).join(format!("{}_mockup_{sisi}.jpg", m.nama));
                    match mockup::buat(&psd, &motif, &out) {
                        Ok(h) => {
                            catat(t, format!("OK  mockup {sisi}: {}", out.display()));
                            for p in &h.peringatan {
                                catat(t, format!("    ! {p}"));
                            }
                        }
                        Err(e) => catat(t, format!("GAGAL mockup {sisi}: {e:#}")),
                    }
                }
                Ok(())
            };
            if let Err(e) = jalan() {
                catat(t, format!("GAGAL: {e}"));
            } else {
                catat(t, "Selesai.");
            }
        });
    }
}

/// Kunci setelan panel yang berlaku untuk semua ukuran.
const SEMUA: &str = "*";

/// Setelan panel untuk satu ukuran: setelan "semua ukuran", ditimpa setelan khusus ukuran itu.
fn atur_efektif(atur: &HashMap<String, AturPanel>, size: &str) -> AturPanel {
    let mut hasil = atur.get(SEMUA).cloned().unwrap_or_default();
    if let Some(k) = atur.get(size) {
        for (n, a) in k {
            hasil.insert(n.clone(), *a);
        }
    }
    hasil
}

fn di_dalam(poly: &[Vec<(f64, f64)>], x: f64, y: f64) -> bool {
    let mut dalam = false;
    for sub in poly {
        let n = sub.len();
        for i in 0..n {
            let (a, b) = (sub[i], sub[(i + 1) % n]);
            if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                dalam = !dalam;
            }
        }
    }
    dalam
}

// ------------------------------------------------------------------ Ganti PO

#[derive(Default)]
struct HalPo {
    pintar: bool,
    jalur: Vec<PathBuf>,
    butir: Vec<po::Butir>,
    hari: u32,
    laporan: Vec<po::Laporan>,
    galat: String,
    penjualan: Option<PathBuf>,
    setelan: po::Setelan,
    ranking: Vec<po::Peringkat>,
}

impl HalPo {
    fn muat_ulang(&mut self) {
        self.butir = po::muat(&self.jalur);
        self.laporan.clear();
        self.ranking.clear();
    }

    fn folder_hasil(&self) -> Option<PathBuf> {
        self.jalur.first().and_then(|p| p.parent()).map(|d| d.join("HASIL"))
    }

    fn tampil(&mut self, ui: &mut egui::Ui, setelan: &mut Setelan, _data: &Path) {
        if self.hari == 0 {
            self.hari = 3;
        }
        let mut s = std::mem::take(&mut self.setelan);
        let s = &mut s;
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Po)), "Ganti PO", "File mass update Shopee dan TikTok. File asli tidak diubah, hasilnya masuk folder HASIL di sebelah file.");
        tema::pilihan(ui, &mut self.pintar, &[(false, "Massal"), (true, "Pintar dari penjualan")]);
        ui.add_space(14.0);

        tema::kotak(ui, |ui| {
            tema::langkah(ui, 1, "Pilih file");
            ui.horizontal(|ui| {
                if tema::tombol(ui, "Tambah file") {
                    let mut d = rfd::FileDialog::new().add_filter("Excel / Zip", &["xlsx", "zip"]);
                    if !setelan.folder_po_terakhir.is_empty() {
                        d = d.set_directory(&setelan.folder_po_terakhir);
                    }
                    if let Some(f) = d.pick_files() {
                        if let Some(p) = f.first().and_then(|p| p.parent()) {
                            setelan.folder_po_terakhir = p.display().to_string();
                        }
                        for p in f {
                            if !self.jalur.contains(&p) {
                                self.jalur.push(p);
                            }
                        }
                        self.muat_ulang();
                    }
                }
                if tema::tombol(ui, "Ambil satu folder") {
                    if let Some(d) = rfd::FileDialog::new().pick_folder() {
                        self.jalur = po::cari_file(&d);
                        self.muat_ulang();
                    }
                }
                if !self.jalur.is_empty() && tema::tombol(ui, "Kosongkan") {
                    self.jalur.clear();
                    self.muat_ulang();
                }
            });
            ui.add_space(8.0);
            if self.butir.is_empty() {
                ui.label(RichText::new("Belum ada file. Tambahkan file mass update dari Shopee (.xlsx) atau TikTok (.xlsx / .zip).").color(tema::REDUP));
            } else {
                egui::ScrollArea::vertical().max_height(240.0).id_salt("po-daftar").show(ui, |ui| {
                    egui::Grid::new("po-tabel").striped(true).num_columns(6).spacing([18.0, 8.0]).show(ui, |ui| {
                        tema::kepala_tabel(ui, &["File", "Platform", "Toko", "Produk", "Variasi", "Status sekarang"]);
                        for b in &self.butir {
                            ui.label(&b.label);
                            if let Some(i) = &b.info {
                                tema::lencana(ui, &i.platform, if i.platform == "Shopee" { tema::PINK } else { tema::UNGU_MUDA });
                                ui.label(RichText::new(&i.merek).font(tema::f_tebal(13.0)));
                                ui.label(i.produk.to_string());
                                ui.label(i.variasi.to_string());
                                ui.label(i.status());
                            } else {
                                ui.colored_label(tema::MERAH, b.galat.clone().unwrap_or_default());
                                for _ in 0..4 {
                                    ui.label("");
                                }
                            }
                            ui.end_row();
                        }
                    });
                });
            }
        });
        ui.add_space(12.0);
        let ada = self.butir.iter().any(|b| b.buku.is_some());

        if !self.pintar {
            tema::kotak(ui, |ui| {
                tema::langkah(ui, 2, "Pilih jadi apa");
                ui.horizontal(|ui| {
                    tema::label(ui, "PO berapa hari");
                    ui.add(egui::DragValue::new(&mut self.hari).range(3..=30).suffix(" hari"));
                    ui.label(RichText::new("Shopee 3 sampai 30 hari, TikTok 3 sampai 15 hari.").color(tema::REDUP));
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if tema::tombol_utama(ui, ada, &format!("Jadikan PO {} hari", self.hari)) {
                        if let Some(h) = self.folder_hasil() {
                            self.laporan = po::proses_massal(&self.butir, self.hari, &h);
                        }
                    }
                    if tema::tombol_warna(ui, ada, "Jadikan tidak PO", tema::PINK) {
                        if let Some(h) = self.folder_hasil() {
                            self.laporan = po::proses_massal(&self.butir, 0, &h);
                        }
                    }
                });
            });
        } else {
            tema::kotak(ui, |ui| {
                tema::langkah(ui, 2, "Laporan penjualan & aturan");
                ui.label(RichText::new("Variasi Shopee diurutkan dari jumlah terjual, pengunjung dan CTR. Yang teratas dijadikan PO, sisanya tidak PO.").color(tema::REDUP));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if tema::tombol(ui, "Pilih laporan penjualan") {
                        self.penjualan = rfd::FileDialog::new().add_filter("Excel", &["xlsx"]).pick_file();
                        self.ranking.clear();
                    }
                    match &self.penjualan {
                        Some(p) => tema::jalur(ui, &p.file_name().unwrap().to_string_lossy()),
                        None => {
                            ui.label(RichText::new("File parentskudetail…xlsx dari Shopee").color(tema::REDUP));
                        }
                    }
                });
                ui.add_space(6.0);
                egui::Grid::new("po-pintar").num_columns(2).spacing([18.0, 10.0]).show(ui, |ui| {
                    tema::label(ui, "Yang dijadikan PO");
                    ui.add(egui::DragValue::new(&mut s.target_pct).range(1.0..=100.0).suffix(" % teratas"));
                    ui.end_row();
                    tema::label(ui, "PO berapa hari");
                    ui.add(egui::DragValue::new(&mut s.hari_po).range(3..=30).suffix(" hari"));
                    ui.end_row();
                    tema::label(ui, "Bobot terjual / pengunjung / CTR");
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut s.w_qty).range(0.0..=100.0));
                        ui.add(egui::DragValue::new(&mut s.w_vis).range(0.0..=100.0));
                        ui.add(egui::DragValue::new(&mut s.w_ctr).range(0.0..=100.0));
                    });
                    ui.end_row();
                });
                ui.add_space(8.0);
                let s = s.clone();
                ui.horizontal(|ui| {
                    if tema::tombol_warna(ui, ada && self.penjualan.is_some(), "Hitung urutan", tema::UNGU_MUDA) {
                        match po::rangking(&self.butir, self.penjualan.as_ref().unwrap(), &s) {
                            Ok(r) => {
                                self.ranking = r;
                                self.galat.clear();
                            }
                            Err(e) => self.galat = e.to_string(),
                        }
                    }
                    if tema::tombol_utama(ui, !self.ranking.is_empty(), "Simpan hasil") {
                        if let Some(h) = self.folder_hasil() {
                            self.laporan = po::proses_pintar(&self.butir, &self.ranking, s.hari_po, &h);
                        }
                    }
                });
                if !self.ranking.is_empty() {
                    let po_n = self.ranking.iter().filter(|r| r.po).count();
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        tema::lencana(ui, &format!("{po_n} PO"), tema::STABILO);
                        tema::lencana(ui, &format!("{} tidak PO", self.ranking.len() - po_n), tema::PINK);
                        ui.label(RichText::new(format!("dari {} variasi", self.ranking.len())).color(tema::REDUP));
                    });
                    egui::ScrollArea::vertical().max_height(260.0).id_salt("po-rank").show(ui, |ui| {
                        egui::Grid::new("rank").striped(true).spacing([18.0, 6.0]).show(ui, |ui| {
                            tema::kepala_tabel(ui, &["#", "Produk", "Variasi", "Terjual", "Pengunjung", "CTR", "Skor", "Jadi"]);
                            for (i, r) in self.ranking.iter().enumerate().take(300) {
                                ui.label((i + 1).to_string());
                                ui.label(r.nama.chars().take(40).collect::<String>());
                                ui.label(&r.variasi);
                                ui.label(format!("{:.0}", r.qty));
                                ui.label(format!("{:.0}", r.visitors));
                                ui.label(format!("{:.2}%", r.ctr * 100.0));
                                ui.label(format!("{:.1}", r.skor * 100.0));
                                if r.po {
                                    tema::lencana(ui, &format!("PO {}", s.hari_po), tema::STABILO);
                                } else {
                                    tema::lencana(ui, "tidak PO", tema::PINK);
                                }
                                ui.end_row();
                            }
                        });
                    });
                }
            });
        }

        if !self.galat.is_empty() || !self.laporan.is_empty() {
            ui.add_space(12.0);
            tema::kotak(ui, |ui| {
                ui.horizontal(|ui| {
                    tema::sub(ui, "Hasil");
                    if let Some(h) = self.folder_hasil() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if tema::tombol(ui, "Buka folder HASIL") {
                                data::buka_folder(&h);
                            }
                        });
                    }
                });
                if !self.galat.is_empty() {
                    ui.colored_label(tema::MERAH, &self.galat);
                }
                for l in &self.laporan {
                    ui.horizontal_wrapped(|ui| match &l.hasil {
                        Some(n) => {
                            tema::lencana(ui, "ok", tema::HIJAU);
                            ui.label(RichText::new(n).font(tema::f_tebal(13.5)));
                            ui.label(RichText::new(format!("{}  ·  dari {}", l.pesan, l.label)).color(tema::REDUP));
                        }
                        None => {
                            tema::lencana(ui, "gagal", tema::PINK);
                            ui.label(&l.label);
                            ui.colored_label(tema::MERAH, &l.pesan);
                        }
                    });
                }
            });
        }
        self.setelan = s.clone();
    }
}

// ------------------------------------------------------------------ mockup

/// Mockup PSD toko yang sudah diisi: (sisi, jalur).
fn daftar_mockup(toko: &Toko) -> Vec<(&'static str, PathBuf)> {
    [("depan", &toko.mockup_depan), ("belakang", &toko.mockup_belakang)]
        .into_iter()
        .filter(|(_, p)| !p.trim().is_empty())
        .map(|(s, p)| (s, PathBuf::from(p.trim())))
        .collect()
}

impl App {
    fn hal_mockup(&mut self, ui: &mut egui::Ui) {
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Mockup)), "Mockup", "Motif dipasang ke smart object di PSD mockup toko. Tekstur, lipatan dan bayangan kain tetap dari PSD.");
        let toko = self.setelan.toko().clone();
        // folder hasil ikut toko aktif, kecuali diganti manual
        let bawaan = toko.folder_hasil(&self.data);
        if self.mockup_toko != toko.nama {
            self.mockup_toko = toko.nama.clone();
            self.mockup.keluar = Some(bawaan);
        }
        self.mockup.pilih_file(ui, "IVY_MOCKUP");
        let psd = daftar_mockup(&toko);
        let mut jalan = false;
        tema::kotak(ui, |ui| {
            tema::langkah(ui, 2, &format!("Mockup toko {}", toko.nama));
            if psd.is_empty() {
                ui.colored_label(tema::MERAH, "Toko ini belum punya file mockup. Isi \"Mockup depan\" dan \"Mockup belakang\" (PSD/PSB) di halaman Toko.");
                if tema::tombol(ui, "Buka halaman Toko") {
                    self.hal = Hal::Toko;
                }
            } else {
                for (sisi, p) in &psd {
                    ui.horizontal(|ui| {
                        tema::label(ui, sisi);
                        tema::jalur(ui, &p.display().to_string());
                        if !p.exists() {
                            ui.colored_label(tema::MERAH, "file tidak ditemukan");
                        }
                    });
                }
                ui.label(RichText::new("Hasil disimpan ke <folder>/<nama gambar>/<nama>_mockup_depan.jpg. Setelah ekspor layout, mockup juga dibuat otomatis.").small().color(tema::REDUP));
            }
            ui.add_space(10.0);
            jalan = !psd.is_empty() && self.mockup.tombol(ui, "Buat mockup");
            tampil_tugas(ui, &self.mockup.tugas);
        });
        if jalan {
            self.mockup.jalankan(ui.ctx(), "IVY_MOCKUP", move |p, out, _| {
                let motif = mockup::Motif::dari_file(p)?;
                let nama = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
                let mut akhir = out.to_path_buf();
                let mut catatan = Vec::new();
                for (sisi, psd) in &psd {
                    akhir = out.join(&nama).join(format!("{nama}_mockup_{sisi}.jpg"));
                    let h = mockup::buat(psd, &motif, &akhir)?;
                    catatan.extend(h.peringatan.into_iter().map(|p| format!("{sisi}: {p}")));
                }
                if !catatan.is_empty() {
                    anyhow::bail!("mockup jadi, tapi ada bagian PSD yang belum didukung: {}", catatan.join("; "));
                }
                Ok(akhir)
            });
        }
    }
}

// ------------------------------------------------------------------ alat gambar

#[derive(Default)]
struct HalAlat {
    file: Vec<PathBuf>,
    keluar: Option<PathBuf>,
    tugas: Tugas,
}

impl HalAlat {
    fn pilih_file(&mut self, ui: &mut egui::Ui, nama_folder: &str) {
        tema::kotak(ui, |ui| {
            tema::langkah(ui, 1, "Pilih gambar");
            ui.horizontal(|ui| {
                if tema::tombol(ui, "Pilih gambar") {
                    let f = pilih_gambar(true);
                    if !f.is_empty() {
                        self.file = f;
                    }
                }
                if tema::tombol(ui, "Ambil satu folder") {
                    if let Some(d) = rfd::FileDialog::new().pick_folder() {
                        self.file = alat::gambar_di(&d);
                    }
                }
                if self.file.is_empty() {
                    ui.label(RichText::new("Belum ada gambar.").color(tema::REDUP));
                } else {
                    tema::lencana(ui, &format!("{} file", self.file.len()), tema::STABILO);
                }
            });
            let bawaan = self.file.first().and_then(|p| p.parent()).map(|d| d.join(nama_folder));
            if let Some(k) = self.keluar.clone().or(bawaan) {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    tema::label(ui, "Simpan ke");
                    tema::jalur(ui, &k.display().to_string());
                    if tema::tombol(ui, "Ganti") {
                        self.keluar = rfd::FileDialog::new().pick_folder();
                    }
                    if tema::tombol(ui, "Buka") {
                        data::buka_folder(&k);
                    }
                });
            }
        });
        ui.add_space(12.0);
    }

    fn folder_keluar(&self, nama: &str) -> Option<PathBuf> {
        self.keluar.clone().or_else(|| self.file.first().and_then(|p| p.parent()).map(|d| d.join(nama)))
    }

    fn jalankan<F>(&self, ctx: &egui::Context, nama: &str, f: F)
    where
        F: Fn(&Path, &Path, usize) -> anyhow::Result<PathBuf> + Send + 'static,
    {
        let Some(out) = self.folder_keluar(nama) else { return };
        let file = self.file.clone();
        mulai(&self.tugas, ctx, move |t| {
            let n = file.len().max(1);
            for (i, p) in file.iter().enumerate() {
                let w = std::time::Instant::now();
                match f(p, &out, i) {
                    Ok(o) => catat(t, format!("OK  {} ({:.1} dtk)", o.file_name().unwrap().to_string_lossy(), w.elapsed().as_secs_f32())),
                    Err(e) => catat(t, format!("GAGAL {}: {e}", p.display())),
                }
                t.lock().unwrap().progres = (i + 1) as f32 / n as f32;
            }
            catat(t, "Selesai.");
        });
    }

    fn tombol(&self, ui: &mut egui::Ui, teks: &str) -> bool {
        let siap = !self.file.is_empty() && !self.tugas.lock().unwrap().jalan;
        tema::tombol_utama(ui, siap, teks)
    }
}

impl App {
    fn hal_vector(&mut self, ui: &mut egui::Ui) {
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Vector)), "Vector", "Gambar PNG/JPG jadi SVG yang bisa dibuka di Corel.");
        self.vector.pilih_file(ui, "IVY_VECTOR");
        let s = &mut self.set_vector;
        let mut jalan = false;
        tema::kotak(ui, |ui| {
            tema::langkah(ui, 2, "Setelan");
            tema::label(ui, "Jenis gambar");
            tema::pilihan(ui, &mut s.gaya, &[
                (alat::GayaVector::Warna, "Desain berwarna"),
                (alat::GayaVector::HitamPutih, "Logo / garis"),
                (alat::GayaVector::Foto, "Foto"),
            ]);
            ui.add_space(10.0);
            egui::Grid::new("vec").num_columns(2).spacing([18.0, 10.0]).show(ui, |ui| {
                tema::label(ui, "Buang bintik kecil");
                ui.add(egui::Slider::new(&mut s.buang_bintik, 0..=32).suffix(" px"));
                ui.end_row();
                tema::label(ui, "Ketelitian warna");
                ui.add(egui::Slider::new(&mut s.presisi_warna, 1..=8));
                ui.end_row();
                tema::label(ui, "Batas jumlah warna");
                ui.add(egui::Slider::new(&mut s.maks_warna, 0..=64)).on_hover_text("0 = bebas");
                ui.end_row();
                tema::label(ui, "Bentuk garis");
                tema::pilihan(ui, &mut s.halus, &[(true, "Halus"), (false, "Tajam")]);
                ui.end_row();
            });
            ui.add_space(10.0);
            jalan = self.vector.tombol(ui, "Jadikan SVG");
            tampil_tugas(ui, &self.vector.tugas);
        });
        if jalan {
            let s = self.set_vector.clone();
            self.vector.jalankan(ui.ctx(), "IVY_VECTOR", move |p, out, _| alat::vectorkan(p, out, &s));
        }
    }

    fn hal_upscale(&mut self, ui: &mut egui::Ui) {
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Upscale)), "Upscale", "Perbesar mentahan yang kecil sebelum dilayout. Pakai AI di komputer ini, tanpa internet.");
        self.upscale.pilih_file(ui, "IVY_UPSCALE");
        let folder_ai = self.data.parent().unwrap_or(&self.data).join("ai");
        let ada_ai = alat::ai_tersedia(&folder_ai);
        let s = &mut self.set_upscale;
        s.folder_ai = folder_ai;
        let mut jalan = false;
        tema::kotak(ui, |ui| {
            tema::langkah(ui, 2, "Setelan");
            egui::Grid::new("ups").num_columns(2).spacing([18.0, 10.0]).show(ui, |ui| {
                tema::label(ui, "Mesin");
                tema::pilihan(ui, &mut s.mesin, &[("ai".to_string(), "AI desain"), ("ai-detail".to_string(), "AI detail"), ("biasa".to_string(), "Biasa")]);
                ui.end_row();
                ui.label("");
                ui.label(RichText::new(match (ada_ai, s.mesin.as_str()) {
                    (false, m) if m != "biasa" => "File AI tidak ditemukan di folder ai, otomatis pakai cara biasa.",
                    (_, "ai") => "Cocok untuk motif desain/ilustrasi. Sekitar 15 detik per gambar.",
                    (_, "ai-detail") => "Lebih detail untuk motif mirip foto. Bisa 2 menit per gambar.",
                    _ => "Paling cepat, hasil lebih lembut.",
                }).small().color(tema::REDUP));
                ui.end_row();
                tema::label(ui, "Perbesar");
                tema::pilihan(ui, &mut s.kali, &[(2, "2x"), (3, "3x"), (4, "4x")]);
                ui.end_row();
                tema::label(ui, "Format");
                tema::pilihan(ui, &mut s.format, &[("png".to_string(), "PNG"), ("jpg".to_string(), "JPG")]);
                ui.end_row();
                if s.mesin == "biasa" {
                    tema::label(ui, "Pertajam");
                    ui.checkbox(&mut s.pertajam, "Tambah ketajaman setelah diperbesar");
                    ui.end_row();
                }
            });
            ui.add_space(10.0);
            jalan = self.upscale.tombol(ui, "Perbesar");
            tampil_tugas(ui, &self.upscale.tugas);
        });
        if jalan {
            let s = self.set_upscale.clone();
            self.upscale.jalankan(ui.ctx(), "IVY_UPSCALE", move |p, out, _| alat::upscale(p, out, &s));
        }
    }

    fn hal_konversi(&mut self, ui: &mut egui::Ui) {
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Konversi)), "Konversi & nama", "Ubah format, perkecil ukuran, dan ganti nama banyak file sekaligus. File asli tidak diubah.");
        self.konversi.pilih_file(ui, "IVY_KONVERSI");
        let s = &mut self.set_konversi;
        let mut jalan = false;
        let n_file = self.konversi.file.len();
        let contoh = self.konversi.file.first().map(|p| p.file_stem().unwrap().to_string_lossy().to_string());
        tema::kotak(ui, |ui| {
            tema::langkah(ui, 2, "Setelan");
            egui::Grid::new("konv").num_columns(2).spacing([18.0, 10.0]).show(ui, |ui| {
                tema::label(ui, "Format tujuan");
                tema::pilihan(ui, &mut s.format, &[
                    ("jpg".to_string(), "JPG"),
                    ("png".to_string(), "PNG"),
                    ("webp".to_string(), "WEBP"),
                    ("bmp".to_string(), "BMP"),
                    ("tiff".to_string(), "TIFF"),
                    (String::new(), "Tetap"),
                ]);
                ui.end_row();
                tema::label(ui, "Kualitas JPG");
                ui.add(egui::Slider::new(&mut s.kualitas_jpg, 50..=100));
                ui.end_row();
                tema::label(ui, "Sisi terpanjang");
                ui.add(egui::DragValue::new(&mut s.sisi_maks).speed(10).range(0..=20000).suffix(" px")).on_hover_text("0 = ukuran tetap");
                ui.end_row();
                tema::label(ui, "Pola nama");
                ui.add(egui::TextEdit::singleline(&mut s.pola_nama).desired_width(320.0).hint_text("contoh: LC-{no}_{nama}   kosong = nama asli"));
                ui.end_row();
                tema::label(ui, "Nomor mulai");
                ui.add(egui::DragValue::new(&mut s.no_mulai).range(0..=100000));
                ui.end_row();
            });
            if let Some(asli) = &contoh {
                let lebar = (s.no_mulai + n_file).to_string().len().max(2);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    tema::label(ui, "Contoh");
                    tema::jalur(ui, asli);
                    ui.label("→");
                    tema::jalur(ui, &alat::nama_baru(&s.pola_nama, asli, s.no_mulai, lebar));
                });
            }
            ui.add_space(10.0);
            jalan = self.konversi.tombol(ui, "Konversi");
            tampil_tugas(ui, &self.konversi.tugas);
        });
        if jalan {
            let s = self.set_konversi.clone();
            let lebar = (s.no_mulai + n_file).to_string().len().max(2);
            self.konversi.jalankan(ui.ctx(), "IVY_KONVERSI", move |p, out, i| alat::konversi(p, out, &s, s.no_mulai + i, lebar));
        }
    }

    fn hal_toko(&mut self, ui: &mut egui::Ui) {
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Toko)), "Toko", "Tiap toko bisa punya set pola, setelan layout, folder hasil dan mockup sendiri.");
        tema::kotak(ui, |ui| {
            ui.horizontal(|ui| {
                tema::label(ui, "Nama kamu");
                ui.add(egui::TextEdit::singleline(&mut self.setelan.pemakai).desired_width(240.0).hint_text("dipakai untuk sapaan di beranda"));
            });
        });
        ui.add_space(12.0);
        let set_pola = data::set_pola_tersedia(&self.data);
        let configs = data::config_tersedia(&self.data);
        let mut hapus = None;
        let n = self.setelan.toko.len();
        let aktif = self.setelan.toko_aktif;
        for (i, t) in self.setelan.toko.iter_mut().enumerate() {
            tema::kotak_warna(ui, if i == aktif { Color32::from_rgb(0xFA, 0xFF, 0xE4) } else { tema::PUTIH }, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                    tema::ubin_ikon(ui.painter(), r, tema::Ikon::Toko, if i == aktif { tema::STABILO } else { tema::UNGU_MUDA });
                    ui.label(RichText::new(t.nama.to_uppercase()).font(tema::f_judul(24.0)));
                    if i == aktif {
                        tema::lencana(ui, "aktif", tema::STABILO);
                    }
                    if n > 1 {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if tema::tombol(ui, "Hapus") {
                                hapus = Some(i);
                            }
                        });
                    }
                });
                ui.add_space(8.0);
                egui::Grid::new(("tk", i)).num_columns(2).spacing([18.0, 10.0]).show(ui, |ui| {
                    tema::label(ui, "Nama toko");
                    ui.add(egui::TextEdit::singleline(&mut t.nama).desired_width(320.0));
                    ui.end_row();
                    tema::label(ui, "Set pola");
                    egui::ComboBox::from_id_salt(("pola", i)).width(320.0).selected_text(&t.set_pola).show_ui(ui, |ui| {
                        for s in &set_pola {
                            ui.selectable_value(&mut t.set_pola, s.clone(), s);
                        }
                    });
                    ui.end_row();
                    tema::label(ui, "Setelan layout");
                    egui::ComboBox::from_id_salt(("cfg", i)).width(320.0).selected_text(&t.config).show_ui(ui, |ui| {
                        for s in &configs {
                            ui.selectable_value(&mut t.config, s.clone(), s);
                        }
                    });
                    ui.end_row();
                    tema::label(ui, "Isi tepi panel");
                    tema::pilihan(ui, &mut t.isi_tepi, &[("ulang".to_string(), "Ulang (seamless)"), ("cermin".to_string(), "Cermin"), ("kosong".to_string(), "Putih")]);
                    ui.end_row();
                    tema::label(ui, "Folder hasil");
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut t.folder_hasil).desired_width(320.0).hint_text("kosong = folder hasil bawaan"));
                        if tema::tombol(ui, "Pilih") {
                            if let Some(d) = rfd::FileDialog::new().pick_folder() {
                                t.folder_hasil = d.display().to_string();
                            }
                        }
                    });
                    ui.end_row();
                    for (label, field) in [("Mockup depan", &mut t.mockup_depan), ("Mockup belakang", &mut t.mockup_belakang)] {
                        tema::label(ui, label);
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(field).desired_width(320.0).hint_text("file PSD/PSB mockup"));
                            if tema::tombol(ui, "Pilih") {
                                if let Some(p) = rfd::FileDialog::new().add_filter("Photoshop", &["psd", "psb"]).pick_file() {
                                    *field = p.display().to_string();
                                }
                            }
                        });
                        ui.end_row();
                    }
                    tema::label(ui, "Catatan");
                    ui.add(egui::TextEdit::multiline(&mut t.catatan).desired_width(320.0).desired_rows(2));
                    ui.end_row();
                });
            });
            ui.add_space(12.0);
        }
        if let Some(i) = hapus {
            self.setelan.toko.remove(i);
            self.setelan.toko_aktif = 0;
        }
        ui.horizontal(|ui| {
            if tema::tombol_warna(ui, true, "+ Tambah toko", tema::UNGU_MUDA) {
                let mut t = Toko::bawaan();
                t.nama = format!("Toko {}", self.setelan.toko.len() + 1);
                self.setelan.toko.push(t);
            }
            if tema::tombol_utama(ui, true, "Simpan") {
                self.simpan_setelan();
                self.layout.kotor = true;
            }
        });
    }
}

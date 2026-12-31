//! Tampilan Ivy (egui, native).

use crate::alat;
use crate::antrian;
use crate::kulit;
use crate::lapor;
use crate::logo;
use crate::antrian::jenis_mockup;
use crate::data::{self, Setelan, Toko};
use crate::mockup;
use crate::suara;
use crate::update;
use crate::layout::{self, Atur, AturPanel, IsiTepi, Mentahan, Pelukis, Pola, Sumber, Susunan};
use crate::po;
use crate::rencana;
use crate::tema;
use crate::tema_hidup;
use crate::tema_kulit;
use crate::tur;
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
    /// keterangan langkah yang sedang jalan
    pub sedang: String,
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
    let s = s.into();
    let k = s.to_lowercase();
    if k.contains("gagal") || k.contains("error") || k.contains("galat") {
        lapor::error(&s);
    }
    t.lock().unwrap().log.push(s);
}

fn tampil_tugas(ui: &mut egui::Ui, t: &Tugas) {
    let k = t.lock().unwrap();
    if k.jalan {
        ui.add_space(6.0);
        tema::progres(ui, k.progres, &k.sedang);
    }
    if !k.log.is_empty() {
        ui.add_space(8.0);
        egui::ScrollArea::vertical().max_height(220.0).stick_to_bottom(true).id_salt(ui.next_auto_id()).show(ui, |ui| {
            for l in &k.log {
                let warna = if l.starts_with("GAGAL") { tema::merah() } else { ui.visuals().text_color() };
                ui.label(RichText::new(l).color(warna).monospace());
            }
        });
    }
}

// ------------------------------------------------------------------ halaman

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hal {
    Asisten,
    Kalender,
    Antrian,
    Layout,
    Mockup,
    Po,
    Vector,
    Halftone,
    Upscale,
    Konversi,
    Toko,
    Corel,
    Tentang,
    Lapor,
    Tampilan,
    Pet,
}

pub struct App {
    data: PathBuf,
    setelan: Setelan,
    hal: Hal,
    layout: HalLayout,
    antrian: Arc<Mutex<antrian::Antrian>>,
    antrian_set: String,
    antrian_ukuran: HashMap<String, bool>,
    po: HalPo,
    rencana: rencana::HalRencana,
    tur: Option<tur::Tur>,
    /// tur sesudah update sudah dijalankan; Some(true) = ditonton sampai selesai
    tur_update: Option<bool>,
    vector: HalAlat,
    halftone: HalAlat,
    prat_ht: PratHalftone,
    prat_vec: PratVector,
    upscale: HalAlat,
    prat_ups: PratUpscale,
    mockup: HalAlat,
    mockup_toko: String,
    mk: HalMockup,
    konversi: HalAlat,
    set_vector: alat::SetelanVector,
    set_ht: crate::halftone::Setelan,
    set_upscale: alat::SetelanUpscale,
    set_konversi: alat::SetelanKonversi,
    pesan: String,
    update: update::Bersama,
    /// popup update sudah ditutup ("Nanti") untuk sesi ini
    popup_nanti: bool,
    /// animasi: cover pembuka, perpindahan halaman, sidebar ciut
    cover_mulai: Option<f64>,
    cover_selesai: bool,
    kucing: crate::kucing::Kucing,
    pet: crate::pet::Kandang,
    suara_galat: Option<String>,
    pet_tex: HashMap<&'static str, egui::TextureHandle>,
    hal_sejak: f64,
    hal_terakhir: Hal,
    ciut: bool,
    sempit: bool,
    ciut_sendiri: bool,
    isian_nama: String,
    lapor: HalLapor,
    /// keterangan crash sesi sebelumnya (ditawarkan untuk dilaporkan)
    crash: Option<String>,
    /// versi lama sebelum update -> tampilkan "apa yang baru"
    apa_baru: Option<String>,
    /// popup izin kirim catatan error otomatis sedang tampil
    izin_tanya: bool,
    suasana: Option<(&'static str, f64)>,
    antri_tadi: bool,
    sorak: Option<f64>,
    galat_latar: String,
}

#[derive(Default)]
struct HalLapor {
    jenis: usize,
    judul: String,
    isi: String,
    tanpa_log: bool,
    foto: Vec<(String, egui::TextureHandle)>,
    galat_foto: String,
    hasil: Arc<Mutex<Option<Result<String, String>>>>,
    jalan: bool,
    selesai: Option<Result<String, String>>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext) -> App {
        tema::pasang(&cc.egui_ctx);
        let data = data::folder_data();
        let setelan = Setelan::muat(&data);
        let rencana = rencana::HalRencana::baru(&data);
        let mut app = App {
            rencana,
            tur: None,
            tur_update: None,
            data,
            setelan,
            hal: Hal::Asisten,
            layout: HalLayout::default(),
            antrian: Default::default(),
            antrian_set: String::new(),
            antrian_ukuran: HashMap::new(),
            po: HalPo::default(),
            vector: HalAlat::default(),
            halftone: HalAlat::default(),
            prat_ht: PratHalftone::default(),
            prat_vec: PratVector::default(),
            upscale: HalAlat::default(),
            prat_ups: PratUpscale::default(),
            mockup: HalAlat::default(),
            mockup_toko: String::new(),
            mk: HalMockup::default(),
            konversi: HalAlat::default(),
            set_vector: Default::default(),
            set_ht: Default::default(),
            set_upscale: Default::default(),
            set_konversi: Default::default(),
            pesan: String::new(),
            update: Default::default(),
            popup_nanti: false,
            cover_mulai: None,
            cover_selesai: false,
            kucing: Default::default(),
            pet: Default::default(),
            suara_galat: None, pet_tex: HashMap::new(),
            hal_sejak: 0.0,
            hal_terakhir: Hal::Asisten,
            ciut: false,
            sempit: false,
            ciut_sendiri: false,
            isian_nama: String::new(),
            lapor: HalLapor::default(),
            crash: lapor::ambil_crash(),
            izin_tanya: false,
            suasana: None,
            antri_tadi: false,
            sorak: None,
            galat_latar: String::new(),
            apa_baru: None,
        };
        let mut app = app;
        #[cfg(debug_assertions)]
        {
            if let Ok(t) = std::env::var("IVY_TEMA") {
                app.setelan.tampilan.tema = t;
            }
            if let Ok(t) = std::env::var("IVY_LATAR") {
                app.setelan.tampilan.latar_gambar = t;
            }
            app.hal = match std::env::var("IVY_HAL").as_deref() {
                Ok("kalender") => Hal::Kalender,
                Ok("tampilan") => Hal::Tampilan,
                Ok("pet") => Hal::Pet,
                Ok("antrian") => Hal::Antrian,
                Ok("layout") => Hal::Layout,
                Ok("upscale") => Hal::Upscale,
                Ok("lapor") => Hal::Lapor,
                Ok("mockup") => Hal::Mockup,
                Ok("po") => Hal::Po,
                Ok("vector") => Hal::Vector,
                Ok("halftone") => Hal::Halftone,
                Ok("konversi") => Hal::Konversi,
                Ok("toko") => Hal::Toko,
                Ok("tentang") => Hal::Tentang,
                _ => app.hal,
            };
            app.sorak = std::env::var("IVY_SORAK").is_ok().then_some(5.0);
            app.ciut = std::env::var("IVY_CIUT").is_ok();
            app.kucing.galeri_buka = std::env::var("IVY_GALERI").is_ok();
            app.kucing.galeri_sorot = app.kucing.galeri_buka;
            if let Ok(p) = std::env::var("IVY_PET") {
                app.setelan.pet = crate::data::Pet { aktif: true, hewan: p.split(',').map(str::to_string).collect(), sapa: std::env::var("IVY_PET_UJI").is_err() as usize, ..Default::default() };
            }
            if let Ok(p) = std::env::var("IVY_KUCING") {
                app.setelan.tampilan.kursor = crate::data::Kursor { kucing: true, hewan: std::env::var("IVY_HEWAN").unwrap_or("abu".into()), ukuran: 1, penunjuk: p.parse().unwrap_or(1), efek: true };
            }
            app.setelan.tampilan.tanpa_animasi |= std::env::var("IVY_DIAM").is_ok();
        }
        app.terapkan_tampilan(&cc.egui_ctx);
        lapor::kirim_antre();
        lapor::atur_kirim_otomatis(app.setelan.kirim_otomatis == Some(true), &app.setelan.pemakai, &app.setelan.toko().nama);
        if let Some(ket) = &app.crash {
            if app.setelan.kirim_otomatis == Some(true) {
                lapor::kirim_otomatis("Crash", ket.trim());
                app.crash = None;
            }
        }
        // habis update? tampilkan "apa yang baru" sekali (pemakai lama tanpa catatan versi juga)
        let lama = app.setelan.versi_terakhir.clone();
        if lama != update::VERSI {
            if !app.setelan.pemakai.trim().is_empty() && (lama.is_empty() || update::lebih_baru(update::VERSI, &lama)) {
                app.apa_baru = Some(lama);
            }
            app.setelan.versi_terakhir = update::VERSI.to_string();
            let _ = app.setelan.simpan(&app.data);
        }
        if cfg!(debug_assertions) && std::env::var("IVY_BARU").is_ok() {
            app.apa_baru = Some("1.3.0".into());
        }
        // uji: mulai tur di langkah ke-n / buka tab tertentu
        #[cfg(debug_assertions)]
        {
            if let Some(n) = std::env::var("IVY_TUR").ok().and_then(|t| t.parse::<usize>().ok()) {
                app.tur = tur::Tur::baru(tur::langkah("").into_iter().skip(n).collect());
            }
            if let Ok(t) = std::env::var("IVY_TAB") {
                app.rencana.tur(&t, 0.0);
            }
        }
        // cek versi baru sekali saat dibuka (versi rilis saja)
        if !cfg!(debug_assertions) || std::env::var("IVY_VERSI_UJI").is_ok() {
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

    fn sidebar(&mut self, ui: &mut egui::Ui, ciut: f32) {
        let abu = tema::side_redup();
        let tampak = (1.0 - ciut * 2.0).clamp(0.0, 1.0);
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            if ciut < 0.5 && matches!(tema::pal().id, "stiker" | "anime") {
                // tulisannya duduk di tengah stiker kuning
                let (r, _) = ui.allocate_exact_size(Vec2::new(100.0, 38.0), Sense::hover());
                ui.painter().text(egui::pos2(ui.max_rect().left() + 47.0, r.center().y + 1.0), egui::Align2::CENTER_CENTER, "IVY", tema::f_judul(38.0), tema::side_teks().gamma_multiply(tampak));
            } else if ciut < 0.5 {
                ui.label(RichText::new("IVY").font(tema::f_judul(44.0)).color(tema::side_teks().gamma_multiply(tampak)));
                let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                ui.painter().rect_filled(r.translate(Vec2::new(0.0, 8.0)), if kulit::ada("alas").is_some() { 4.0 } else { 0.0 }, tema::side_aksen());
            }
            // tombol ciutkan / lebarkan
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(k) = kulit::ada("ciut") {
                    if tema_kulit::ciut(ui, &k, ciut).on_hover_text(if self.ciut { "Lebarkan menu" } else { "Ciutkan menu" }).clicked() {
                        self.ciut = !self.ciut;
                    }
                    return;
                }
                let (r, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.15);
                let p = ui.painter();
                p.rect(r, 2.0, tema::side_lunak().lerp_to_gamma(tema::side_aksen(), h), Stroke::new(1.5, tema::side_teks().lerp_to_gamma(tema::side(), h)), egui::StrokeKind::Inside);
                // panah berputar mengikuti keadaan
                let a = std::f32::consts::PI * ciut;
                let c = r.center();
                let rot = |x: f32, y: f32| c + Vec2::new(x * a.cos() - y * a.sin(), x * a.sin() + y * a.cos());
                let w = tema::side_teks().lerp_to_gamma(tema::side(), h);
                for dx in [-3.0, 3.0] {
                    p.line_segment([rot(dx + 3.0, -6.0), rot(dx - 3.0, 0.0)], Stroke::new(2.0, w));
                    p.line_segment([rot(dx - 3.0, 0.0), rot(dx + 3.0, 6.0)], Stroke::new(2.0, w));
                }
                if resp.on_hover_text(if self.ciut { "Lebarkan menu" } else { "Ciutkan menu" }).clicked() {
                    self.ciut = !self.ciut;
                }
            });
        });
        if tampak > 0.0 {
            ui.label(RichText::new("Asisten tim marketing").color(tema::side_redup().gamma_multiply(tampak)));
        }
        ui.add_space(16.0);

        // toko aktif
        if ciut < 0.5 {
            ui.label(RichText::new("TOKO AKTIF").font(tema::f_tebal(11.0)).color(abu.gamma_multiply(tampak)));
            let nama: Vec<String> = self.setelan.toko.iter().map(|t| t.nama.clone()).collect();
            let mut aktif = self.setelan.toko_aktif.min(nama.len() - 1);
            ui.scope(|ui| {
                ui.multiply_opacity(tampak);
                ui.visuals_mut().override_text_color = Some(tema::hitam());
                let lb = ui.available_width() - 4.0;
                tema::turun(ui, "toko-aktif", lb, &nama[aktif], |ui| {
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
        } else {
            ui.add_space(32.0);
        }

        let grup = [
            ("KERJA", vec![(Hal::Asisten, "Beranda"), (Hal::Kalender, "Kalender"), (Hal::Antrian, "Antrian"), (Hal::Layout, "Layout pola"), (Hal::Mockup, "Mockup"), (Hal::Po, "Ganti PO")]),
            ("GAMBAR", vec![(Hal::Vector, "Vector"), (Hal::Halftone, "Halftone & DTF"), (Hal::Upscale, "Upscale"), (Hal::Konversi, "Konversi & nama")]),
            ("PENGATURAN", vec![(Hal::Toko, "Toko"), (Hal::Tampilan, "Tampilan"), (Hal::Pet, "Pet"), (Hal::Lapor, "Lapor & saran"), (Hal::Tentang, "Tentang & update")]),
        ];
        let sisa = (ui.available_height() - if self.antrian.lock().unwrap().jalan { 110.0 } else { 70.0 }).max(120.0);
        egui::ScrollArea::vertical().id_salt("menu-samping").max_height(sisa).auto_shrink([false, true]).show(ui, |ui| {
        if matches!(tema::pal().id, "stiker" | "liburan" | "anime") {
            ui.add_space(5.0); // papan judul pertama lebih tinggi dari tulisannya, jangan terpotong
        }
        for (judul, isi) in grup {
            if ciut < 0.5 {
                if let Some(k) = kulit::ada("papan") {
                    tema_kulit::papan(ui, &k, judul, tampak);
                } else {
                    ui.label(RichText::new(judul).font(tema::f_tebal(11.0)).color(abu.gamma_multiply(tampak)));
                }
            } else {
                let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), Sense::hover());
                ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(1.0, tema::side_lunak()));
            }
            ui.add_space(2.0);
            for (h, t) in isi {
                let y = ui.cursor().top();
                if tema::item_nav(ui, t, ikon_hal(h).0, self.hal == h, ciut) {
                    self.hal = h;
                }
                if h == Hal::Kalender {
                    let r = egui::Rect::from_min_max(egui::pos2(ui.max_rect().left(), y), egui::pos2(ui.max_rect().right(), ui.cursor().top() - ui.spacing().item_spacing.y));
                    tur::tandai(ui.ctx(), "nav-kalender", r.intersect(ui.clip_rect()));
                    if self.tur.is_some() && !ui.clip_rect().contains_rect(r) {
                        ui.scroll_to_rect(r, None);
                    }
                }
            }
            ui.add_space(10.0);
        }
        });
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.add_space(12.0);
            let (jalan, (sel, tot)) = {
                let a = self.antrian.lock().unwrap();
                (a.jalan, a.hitung())
            };
            if jalan {
                let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width() - 4.0, 34.0), Sense::click());
                let p = ui.painter();
                p.rect_filled(r, 0.0, tema::side_lunak());
                let f = if tot > 0 { sel as f32 / tot as f32 } else { 0.0 };
                let mut isi = r.shrink(4.0);
                isi.set_width(isi.width() * f.max(0.02));
                p.rect_filled(isi, 0.0, tema::side_aksen());
                // garis berjalan tanda masih bekerja
                let t = ui.input(|i| i.time) as f32;
                let x = r.left() + (t * 90.0).rem_euclid(r.width());
                p.rect_filled(egui::Rect::from_min_size(egui::pos2(x, r.bottom() - 3.0), Vec2::new(18.0, 3.0)).intersect(r), 0.0, tema::side_teks());
                let teks = if ciut < 0.5 { format!("ANTRIAN {sel}/{tot}") } else { format!("{sel}/{tot}") };
                p.text(r.left_center() + Vec2::new(8.0, 0.0), egui::Align2::LEFT_CENTER, teks, tema::f_tebal(11.0), if f > 0.35 { tema::side() } else { tema::side_teks() });
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(30));
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.hal = Hal::Antrian;
                }
            }
            if ciut < 0.5 {
                ui.label(RichText::new(format!("Versi {}", env!("CARGO_PKG_VERSION"))).small().color(abu));
                if let update::Status::Ada(r) = &*self.update.lock().unwrap() {
                    ui.label(RichText::new(format!("Versi {} tersedia", r.versi)).small().color(tema::side_aksen()));
                }
                if !self.pesan.is_empty() {
                    ui.label(RichText::new(&self.pesan).small().color(tema::side_aksen()));
                }
            }
        });
    }

    /// Latar halaman: titik-titik halus + bayangan dari sidebar.
    fn latar(ui: &egui::Ui) {
        let r = ui.max_rect().expand2(Vec2::new(40.0, 30.0));
        let m = ui.max_rect();
        if tema_hidup::latar(ui, egui::Rect::from_min_max(m.min - Vec2::new(32.0, 24.0), m.max + Vec2::new(28.0, 16.0))) {
            return;
        }
        let p = ui.painter();
        let titik = Color32::from_rgb(0xD3, 0xD3, 0xCC);
        let jarak = 26.0;
        let mut y = (r.top() / jarak).floor() * jarak;
        while y < r.bottom() {
            let mut x = (r.left() / jarak).floor() * jarak;
            while x < r.right() {
                p.rect_filled(egui::Rect::from_center_size(egui::pos2(x, y), Vec2::splat(2.0)), 0.0, titik);
                x += jarak;
            }
            y += jarak;
        }
        let kiri = ui.max_rect().left() - 32.0;
        for i in 0..18 {
            let a = (1.0 - i as f32 / 18.0).powi(2) * 0.22;
            p.rect_filled(egui::Rect::from_min_max(egui::pos2(kiri + i as f32, r.top()), egui::pos2(kiri + i as f32 + 1.0, r.bottom())), 0.0, Color32::from_black_alpha((a * 255.0) as u8));
        }
    }

    /// Layar pembuka: huruf IVY naik satu per satu, lalu tirai hitam tergulung ke atas.
    fn cover(&mut self, ctx: &egui::Context, now: f64) {
        if self.cover_selesai {
            return;
        }
        let t0 = *self.cover_mulai.get_or_insert(now);
        let t = (now - t0) as f32;
        const LAMA: f32 = 1.9;
        if t > LAMA {
            self.cover_selesai = true;
            return;
        }
        let layar = ctx.content_rect();
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("cover")));
        let keluar = mulus_io(((t - 1.25) / 0.6).clamp(0.0, 1.0));
        let tirai = layar.translate(Vec2::new(0.0, -keluar * layar.height()));
        // pita stabilo menyusul tirai
        if keluar > 0.0 {
            let pita = egui::Rect::from_min_max(tirai.left_bottom(), egui::pos2(tirai.right(), tirai.bottom() + 90.0 * (1.0 - keluar) + 10.0));
            p.rect_filled(pita, 0.0, tema::side_aksen());
        }
        p.rect_filled(tirai, 0.0, tema::side());
        let c = tirai.center();
        let huruf = ["I", "V", "Y"];
        let jendela = egui::Rect::from_center_size(c + Vec2::new(0.0, -12.0), Vec2::new(420.0, 150.0));
        let pj = p.with_clip_rect(jendela);
        for (i, h) in huruf.iter().enumerate() {
            let a = mulus(((t - 0.12 - i as f32 * 0.1) / 0.45).clamp(0.0, 1.0));
            let x = c.x - 95.0 + i as f32 * 82.0;
            pj.text(egui::pos2(x, c.y - 12.0 + (1.0 - a) * 140.0), egui::Align2::CENTER_CENTER, *h, tema::f_judul(132.0), tema::side_teks());
        }
        // kotak stabilo meletup
        let k = pegas(((t - 0.5) / 0.4).clamp(0.0, 1.0));
        if k > 0.0 {
            p.rect_filled(egui::Rect::from_center_size(egui::pos2(c.x + 158.0, c.y + 30.0), Vec2::splat(30.0 * k)), 0.0, tema::side_aksen());
        }
        let a = mulus(((t - 0.7) / 0.4).clamp(0.0, 1.0));
        let garis = 260.0 * a;
        p.rect_filled(egui::Rect::from_min_size(egui::pos2(c.x - garis / 2.0, c.y + 76.0), Vec2::new(garis, 3.0)), 0.0, tema::side_aksen());
        p.text(c + Vec2::new(0.0, 100.0 + (1.0 - a) * 12.0), egui::Align2::CENTER_CENTER, "ASISTEN TIM MARKETING", tema::f_tebal(14.0), tema::side_teks().gamma_multiply(a));
        ctx.request_repaint();
    }

    /// Pertama kali dibuka: kenalan dulu (nama dan toko).
    fn kenalan(&mut self, ctx: &egui::Context) {
        if !self.cover_selesai || !self.setelan.pemakai.trim().is_empty() {
            return;
        }
        let mut selesai = false;
        egui::Modal::new(egui::Id::new("kenalan"))
            .frame(App::bingkai_popup(tema::stabilo()))
            .show(ctx, |ui| {
                ui.set_width(460.0);
                ui.label(RichText::new("HALO! AKU IVY.").font(tema::f_judul(40.0)).color(tema::hitam()));
                ui.label(RichText::new("Asisten tim marketing: layout pola, mockup, upscale, vector, ganti PO. Kenalan dulu ya.").color(tema::hitam()));
                ui.add_space(14.0);
                tema::label(ui, "Namamu");
                let r = tema::isian(ui, egui::TextEdit::singleline(&mut self.isian_nama).desired_width(f32::INFINITY).font(tema::f_tebal(18.0)).hint_text("mis. Lufky"));
                if !r.has_focus() && self.isian_nama.is_empty() {
                    r.request_focus();
                }
                ui.add_space(10.0);
                tema::label(ui, "Kerja untuk toko");
                ui.horizontal_wrapped(|ui| {
                    for i in 0..self.setelan.toko.len() {
                        let n = self.setelan.toko[i].nama.clone();
                        if tema::chip(ui, &n, self.setelan.toko_aktif == i) {
                            self.setelan.toko_aktif = i;
                        }
                    }
                });
                ui.add_space(16.0);
                let siap = !self.isian_nama.trim().is_empty();
                let enter = siap && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if tema::tombol_warna(ui, siap, "Mulai kerja", tema::putih()) || enter {
                    selesai = true;
                }
            });
        if selesai {
            self.setelan.pemakai = self.isian_nama.trim().to_string();
            self.simpan_setelan();
            self.hal_sejak = ctx.input(|i| i.time);
        }
    }
}

impl App {
    /// Halaman Lapor & saran: masuk ke GitHub Issues repo ivy.
    /// Lampiran foto laporan: pilih, Ctrl+V, atau seret.
    fn lapor_foto(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut masuk: Vec<Result<image::DynamicImage, String>> = Vec::new();
        let buka = |p: &Path| image::open(p).map_err(|_| format!("{} bukan gambar yang bisa dibaca.", p.file_name().unwrap_or_default().to_string_lossy()));
        if !self.lapor.jalan {
            ctx.input(|i| {
                for f in &i.raw.dropped_files {
                    if !f.path().as_os_str().is_empty() {
                        masuk.push(buka(f.path()));
                    }
                }
                for e in &i.events {
                    if let egui::Event::PasteImage(g) = e {
                        let rgba: Vec<u8> = g.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
                        if let Some(b) = image::RgbaImage::from_raw(g.size()[0] as u32, g.size()[1] as u32, rgba) {
                            masuk.push(Ok(b.into()));
                        }
                    }
                }
            });
        }
        #[cfg(debug_assertions)]
        if let Some(f) = std::env::var("IVY_FOTO").ok().filter(|_| self.lapor.foto.is_empty() && self.lapor.galat_foto.is_empty()) {
            masuk.extend(f.split(';').map(|p| buka(Path::new(p))));
        }
        tema::label(ui, "Foto (boleh kosong)");
        let mut buang = None;
        ui.horizontal_wrapped(|ui| {
            for (i, (_, t)) in self.lapor.foto.iter().enumerate() {
                let s = t.size_vec2();
                let (r, _) = ui.allocate_exact_size(Vec2::new((s.x * 84.0 / s.y).clamp(40.0, 180.0), 84.0), Sense::hover());
                let k = (r.width() / s.x).min(r.height() / s.y);
                let p = ui.painter();
                p.rect_filled(r, 0.0, tema::lunak());
                p.image(t.id(), egui::Rect::from_center_size(r.center(), s * k), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                p.rect_stroke(r, 0.0, Stroke::new(1.5, tema::hitam()), egui::StrokeKind::Inside);
                let x = egui::Rect::from_min_size(r.right_top() + Vec2::new(-22.0, 2.0), Vec2::splat(20.0));
                let rx = ui.interact(x, ui.id().with(("buang-foto", i)), Sense::click()).on_hover_text("Buang foto ini");
                ui.painter().rect(x, 1.0, if rx.hovered() { tema::pink() } else { tema::putih() }, Stroke::new(1.5, tema::hitam()), egui::StrokeKind::Inside);
                ui.painter().text(x.center(), egui::Align2::CENTER_CENTER, "×", tema::f_tebal(13.0), tema::hitam());
                if rx.clicked() && !self.lapor.jalan {
                    buang = Some(i);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            if self.lapor.foto.len() < lapor::MAKS_FOTO && tema::tombol(ui, "Tambah foto") && !self.lapor.jalan {
                masuk.extend(pilih_gambar(true).iter().map(|p| buka(p)));
            }
            ui.label(RichText::new("Bisa juga tempel screenshot dengan Ctrl+V, atau seret gambar ke sini. Fotonya tidak terlihat publik.").small().color(tema::redup()));
        });
        if let Some(i) = buang {
            let (nama, _) = self.lapor.foto.remove(i);
            lapor::buang_foto(&nama);
        }
        if !masuk.is_empty() {
            self.lapor.galat_foto.clear();
        }
        for m in masuk {
            if self.lapor.foto.len() >= lapor::MAKS_FOTO {
                self.lapor.galat_foto = format!("Paling banyak {} foto per laporan.", lapor::MAKS_FOTO);
                break;
            }
            let hasil = m.and_then(|g| {
                let k = g.thumbnail(360, 168).to_rgba8();
                let nama = lapor::simpan_foto(g).map_err(|e| format!("Foto tidak bisa disimpan: {e:#}"))?;
                Ok((nama, egui::ColorImage::from_rgba_unmultiplied([k.width() as usize, k.height() as usize], k.as_raw())))
            });
            match hasil {
                Ok((nama, k)) => {
                    let t = ctx.load_texture(&nama, k, egui::TextureOptions::LINEAR);
                    self.lapor.foto.push((nama, t));
                }
                Err(e) => self.lapor.galat_foto = e,
            }
        }
        if !self.lapor.galat_foto.is_empty() {
            ui.colored_label(tema::merah(), &self.lapor.galat_foto);
        }
    }

    fn hal_lapor(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        tema::kepala_ikon(
            ui,
            Some(ikon_hal(Hal::Lapor)),
            "Lapor & saran",
            "Laporan masuk ke daftar GitHub Issues repo ivy, yang bisa dilihat publik. Foto disimpan terpisah dan tidak terlihat publik. Jangan tulis password, nomor rekening atau data pribadi pembeli.",
        );
        let selesai = self.lapor.hasil.lock().unwrap().take();
        if let Some(r) = selesai {
            self.lapor.jalan = false;
            if r.is_ok() {
                self.lapor.judul.clear();
                self.lapor.isi.clear();
                self.lapor.foto.clear();
            }
            self.lapor.selesai = Some(r);
        }
        ui.set_max_width(760.0);
        tema::kotak(ui, |ui| {
            tema::sub(ui, "Jenis");
            ui.horizontal(|ui| {
                for (i, j) in ["Masalah / error", "Saran", "Minta fitur"].iter().enumerate() {
                    if tema::chip(ui, j, self.lapor.jenis == i) {
                        self.lapor.jenis = i;
                    }
                }
            });
            ui.add_space(10.0);
            tema::label(ui, "Judul singkat");
            tema::isian(ui, egui::TextEdit::singleline(&mut self.lapor.judul).desired_width(f32::INFINITY).hint_text(match self.lapor.jenis {
                0 => "mis. Ekspor layout XL berhenti di 60%",
                1 => "mis. Tombol ekspor sebaiknya di atas",
                _ => "mis. Tambah pola koko",
            }));
            ui.add_space(8.0);
            tema::label(ui, "Ceritakan");
            tema::isian(ui, 
                egui::TextEdit::multiline(&mut self.lapor.isi)
                    .desired_width(f32::INFINITY)
                    .desired_rows(7)
                    .hint_text("Apa yang kamu lakukan, apa yang terjadi, dan apa yang seharusnya terjadi."),
            );
            ui.add_space(8.0);
            if lapor::bisa_foto() || cfg!(debug_assertions) {
                self.lapor_foto(ui);
                ui.add_space(8.0);
            }
            let log = lapor::ekor_log(60);
            if self.lapor.jenis == 0 {
                let mut lampir = !self.lapor.tanpa_log;
                tema::centang(ui, &mut lampir, "Lampirkan catatan error terakhir (nama pengguna Windows disamarkan)");
                self.lapor.tanpa_log = !lampir;
                if lampir {
                    egui::CollapsingHeader::new("Lihat yang ikut terkirim").id_salt("lapor-log").show(ui, |ui| {
                        egui::ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                            ui.label(RichText::new(if log.trim().is_empty() { "(belum ada catatan)" } else { &log }).monospace().small());
                        });
                    });
                }
            }
            ui.add_space(10.0);
            let siap = !self.lapor.judul.trim().is_empty() && !self.lapor.jalan;
            ui.horizontal(|ui| {
                let label_kirim = if lapor::bisa_kirim_langsung() { "Kirim laporan" } else { "Kirim lewat GitHub" };
                if tema::tombol_utama(ui, siap, label_kirim) {
                    let jenis = ["Masalah", "Saran", "Fitur"][self.lapor.jenis];
                    let judul = format!("[{jenis}] {}", self.lapor.judul.trim());
                    let lampiran = (self.lapor.jenis == 0 && !self.lapor.tanpa_log).then_some(log.as_str());
                    let isi = lapor::susun(jenis, &self.lapor.isi, &self.setelan.pemakai, &self.setelan.toko().nama, lampiran);
                    let foto: Vec<String> = self.lapor.foto.iter().map(|f| f.0.clone()).collect();
                    let isi = isi + &lapor::susun_foto(&foto);
                    if lapor::bisa_kirim_langsung() {
                        self.lapor.jalan = true;
                        self.lapor.selesai = None;
                        let keluar = self.lapor.hasil.clone();
                        let ctx2 = ctx.clone();
                        std::thread::spawn(move || {
                            let r = lapor::kirim(&judul, &isi).map_err(|e| format!("{e:#}"));
                            if let Err(e) = &r {
                                lapor::catat(format!("Kirim laporan gagal: {e}"));
                                lapor::simpan_antre(&judul, &isi);
                            }
                            *keluar.lock().unwrap() = Some(r);
                            ctx2.request_repaint();
                        });
                    } else {
                        // cadangan: buka halaman issue baru di browser (perlu masuk GitHub)
                        lapor::buka_url(&lapor::alamat_manual(&judul, &isi));
                        self.lapor.selesai = Some(Ok(String::new()));
                    }
                }
                if self.lapor.jalan {
                    ui.spinner();
                    ui.label("Mengirim…");
                }
            });
            match &self.lapor.selesai {
                Some(Ok(u)) if !u.is_empty() => {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        tema::lencana(ui, "Terkirim", tema::hijau());
                        ui.label("Terima kasih. Laporanmu sudah masuk.");
                        if tema::tombol(ui, "Lihat laporan") {
                            lapor::buka_url(u);
                        }
                    });
                }
                Some(Ok(_)) => {
                    ui.add_space(6.0);
                    ui.label(RichText::new("Halaman GitHub terbuka di browser. Masuk ke GitHub lalu klik Submit new issue.").color(tema::redup()));
                }
                Some(Err(e)) => {
                    ui.add_space(6.0);
                    ui.colored_label(tema::merah(), format!("Belum terkirim: {e}. Laporanmu disimpan dan dikirim ulang otomatis saat Ivy dibuka lagi."));
                }
                None => {}
            }
        });
        ui.add_space(6.0);
        tema::kotak(ui, |ui| {
            ui.horizontal(|ui| {
                tema::sub(ui, "Catatan error di PC ini");
                tema::info(ui, "Ivy mencatat error dan crash sendiri. Catatan ini hanya ada di komputer ini sampai kamu mengirim laporan.");
            });
            let log = lapor::ekor_log(12);
            if log.trim().is_empty() {
                ui.label(RichText::new("Belum ada catatan.").color(tema::redup()));
            } else {
                ui.label(RichText::new(log).monospace().small());
            }
            ui.add_space(4.0);
            if lapor::bisa_kirim_langsung() {
                let mut izin = self.setelan.kirim_otomatis == Some(true);
                if tema::centang(ui, &mut izin, "Kirim catatan error otomatis (crash / error berulang)").changed() {
                    self.setelan.kirim_otomatis = Some(izin);
                    self.simpan_setelan();
                }
            }
            if tema::tombol(ui, "Buka folder catatan") {
                let _ = std::fs::create_dir_all(lapor::folder_log());
                data::buka_folder(&lapor::folder_log());
            }
        });
    }

    fn bingkai_popup(warna: Color32) -> egui::Frame {
        let k = kulit::ada("panel").is_some();
        egui::Frame::new()
            .fill(if k { tema::putih() } else { warna })
            .stroke(tema::tepi())
            .corner_radius(if k { tema::sudut() } else { 0 })
            .shadow(tema::bayangan(8))
            .inner_margin(26)
    }

    /// Sesi sebelumnya crash: tawarkan untuk melapor.
    fn popup_crash(&mut self, ctx: &egui::Context) {
        let Some(ket) = self.crash.clone() else { return };
        let mut tutup = false;
        egui::Modal::new(egui::Id::new("popup-crash")).frame(App::bingkai_popup(tema::pink())).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(RichText::new("IVY TADI TERTUTUP MENDADAK").font(tema::f_judul(30.0)).color(tema::hitam()));
            ui.label(RichText::new("Maaf. Kirim laporan supaya bisa diperbaiki? Catatan error ikut terlampir.").color(tema::hitam()));
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if tema::tombol_warna(ui, true, "Laporkan", tema::putih()) {
                    self.lapor.jenis = 0;
                    self.lapor.tanpa_log = false;
                    if self.lapor.judul.is_empty() {
                        self.lapor.judul = "Ivy tertutup mendadak".into();
                    }
                    if self.lapor.isi.is_empty() {
                        self.lapor.isi = format!("Ivy tertutup sendiri.\n\nKeterangan: {}\n\nSaat itu aku sedang: ", ket.trim());
                    }
                    self.hal = Hal::Lapor;
                    tutup = true;
                }
                if tema::tombol(ui, "Nanti") {
                    tutup = true;
                }
            });
        });
        if tutup {
            self.crash = None;
        }
    }

    /// Sekali saja: izin kirim catatan error otomatis.
    fn popup_izin(&mut self, ctx: &egui::Context) {
        if self.setelan.kirim_otomatis.is_some() || !lapor::bisa_kirim_langsung() {
            return;
        }
        let mut pilih = None;
        egui::Modal::new(egui::Id::new("popup-izin")).frame(App::bingkai_popup(tema::putih())).show(ctx, |ui| {
            ui.set_width(480.0);
            ui.label(RichText::new("KIRIM CATATAN ERROR OTOMATIS?").font(tema::f_judul(28.0)).color(tema::hitam()));
            ui.label(RichText::new(
                "Kalau Ivy tertutup mendadak atau error yang sama muncul berulang, catatannya dikirim sendiri supaya cepat diperbaiki. \
                 Isinya versi Ivy, namamu, toko, dan catatan error (nama pengguna Windows disamarkan). \
                 Laporan masuk ke GitHub Issues yang bisa dilihat publik. Bisa diubah kapan saja di Lapor & saran.",
            ).color(tema::hitam()));
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if tema::tombol_warna(ui, true, "Izinkan", tema::stabilo()) {
                    pilih = Some(true);
                }
                if tema::tombol(ui, "Jangan") {
                    pilih = Some(false);
                }
            });
        });
        if let Some(p) = pilih {
            self.setelan.kirim_otomatis = Some(p);
            self.simpan_setelan();
        }
    }

    /// Demo fitur baru: tur hanya memindah halaman dan memberi contoh, tidak mengubah data.
    fn jalankan_tur(&mut self, ctx: &egui::Context) {
        let Some(t) = &mut self.tur else { return };
        let p = t.tampil(ctx);
        let now = ctx.input(|i| i.time);
        for a in std::iter::once(p.hal).chain(p.aksi.iter().map(|a| a.strip_prefix("hal:").unwrap_or(a))) {
            match a {
                "" => {}
                "beranda" => self.hal = Hal::Asisten,
                "kalender" => self.hal = Hal::Kalender,
                "tampilan" => self.hal = Hal::Tampilan,
                "pet" => self.hal = Hal::Pet,
                "mockup" => self.hal = Hal::Mockup,
                "layout" => self.hal = Hal::Layout,
                "halftone" => self.hal = Hal::Halftone,
                "vector" => self.hal = Hal::Vector,
                "kucing-galeri" => {
                    self.kucing.galeri_buka = true;
                    self.kucing.galeri_sorot = true;
                }
                _ => self.rencana.tur(a, now),
            }
        }
        if p.selesai {
            if self.apa_baru.is_some() {
                self.tur_update = Some(p.tuntas);
            }
            self.rencana.tur("selesai", now);
            self.kucing.galeri_buka = false;
            self.hal = Hal::Asisten;
            self.tur = None;
        }
    }

    /// Sekali setelah update: apa yang baru.
    fn popup_apa_baru(&mut self, ctx: &egui::Context) {
        if self.crash.is_some() || self.tur.is_some() || self.tur_update.is_none() {
            return;
        }
        // demonya sudah ditonton: cukup ringkasannya; dilewati atau tanpa demo: keterangan lengkap
        let tuntas = self.tur_update == Some(true);
        let Some(lama) = self.apa_baru.clone() else { return };
        let mut tutup = false;
        // daftar bisa panjang kalau melompat banyak versi: dibatasi setinggi layar dan bisa di-scroll
        let tinggi_daftar = (ctx.content_rect().height() - 260.0).max(120.0);
        let resp = egui::Modal::new(egui::Id::new("popup-apa-baru")).frame(App::bingkai_popup(tema::stabilo())).show(ctx, |ui| {
            ui.set_width(500.0);
            ui.label(RichText::new(if tuntas { format!("RINGKASAN {}", update::VERSI) } else { format!("APA YANG BARU DI {}", update::VERSI) }).font(tema::f_judul(32.0)).color(tema::hitam()));
            ui.add_space(6.0);
            egui::ScrollArea::vertical().id_salt("apa-baru-gulir").max_height(tinggi_daftar).auto_shrink([false, true]).show(ui, |ui| {
            if tuntas {
                for l in tur::langkah(if lama.is_empty() { "0" } else { &lama }) {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                        ui.painter().rect_filled(r, 2.0, tema::hitam());
                        let t = |x: f32, y: f32| r.min + Vec2::new(x, y);
                        ui.painter().add(egui::Shape::line(vec![t(4.0, 9.5), t(7.5, 13.0), t(14.0, 5.5)], egui::Stroke::new(2.0, tema::stabilo())));
                        ui.label(RichText::new(l.judul).font(tema::f_tebal(15.0)).color(tema::hitam()));
                    });
                    ui.add_space(2.0);
                }
                ui.add_space(6.0);
                ui.label(RichText::new("Catatan lengkap dan ulangan demonya ada di Tentang & update.").color(tema::hitam()));
            }
            for (versi, isi) in lapor::APA_BARU.iter().filter(|_| !tuntas) {
                // semua versi di antara versi lama dan sekarang
                if update::lebih_baru(versi, update::VERSI) || (!lama.is_empty() && !update::lebih_baru(versi, &lama)) {
                    continue;
                }
                if *versi != update::VERSI {
                    ui.label(RichText::new(format!("Versi {versi}")).font(tema::f_tebal(12.0)).color(tema::hitam()));
                }
                butir_catatan(ui, isi);
                ui.add_space(4.0);
            }
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                tutup |= tema::tombol_warna(ui, true, "Mantap", tema::putih());
                if tema::tombol(ui, "Kirim saran") {
                    self.lapor.jenis = 1;
                    self.hal = Hal::Lapor;
                    tutup = true;
                }
            });
        });
        // Esc atau klik di luar popup juga menutup
        if resp.should_close() {
            tutup = true;
        }
        if tutup {
            self.apa_baru = None;
        }
    }
}

/// Warna yang paling banyak di gambar (dikelompokkan kasar), terang ke gelap.
fn palet_gambar(m: &Mentahan) -> Vec<[u8; 3]> {
    let n = m.rw * m.rh;
    let langkah = (n / 60_000).max(1);
    let mut kotak: HashMap<(u8, u8, u8), (HashMap<[u8; 3], u32>, u32)> = HashMap::new();
    for i in (0..n).step_by(langkah) {
        let (r, g, b) = (m.rgb[i * 3], m.rgb[i * 3 + 1], m.rgb[i * 3 + 2]);
        let e = kotak.entry((r / 32, g / 32, b / 32)).or_default();
        *e.0.entry([r, g, b]).or_default() += 1;
        e.1 += 1;
    }
    let mut v: Vec<_> = kotak.into_values().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    let mut hasil: Vec<[u8; 3]> = Vec::new();
    for (isi, _) in v {
        // warna yang benar-benar ada di gambar, bukan rata-ratanya
        let Some((w, _)) = isi.into_iter().max_by_key(|(w, n)| (*n, *w)) else { continue };
        // lewati yang terlalu mirip warna yang sudah ada
        if hasil.iter().all(|h| h.iter().zip(w.iter()).map(|(x, y)| (*x as i32 - *y as i32).abs()).sum::<i32>() > 60) {
            hasil.push(w);
        }
        if hasil.len() == 10 {
            break;
        }
    }
    hasil
}

/// Nama panel untuk layar: <KERAH_1> -> KERAH KANAN, <DEPAN_KIRI> -> DEPAN KIRI.
fn nama_panel(n: &str) -> String {
    match n {
        "<KERAH_1>" => "KERAH KANAN".into(),
        "<KERAH_2>" => "KERAH KIRI".into(),
        _ => n.trim_matches(|c| c == '<' || c == '>').replace('_', " "),
    }
}

/// Depan kanan & kiri diatur bareng: perubahan salah satu ikut ke pasangannya
/// (geser ditambahkan selisihnya, skala/putar/cermin disalin; polos diatur sendiri per sisi).
fn samakan_depan(atur: &mut HashMap<String, layout::AturPanel>, sebelum: &HashMap<String, layout::AturPanel>) {
    const PASANG: [(&str, &str); 2] = [("<DEPAN_KANAN>", "<DEPAN_KIRI>"), ("<DEPAN_KIRI>", "<DEPAN_KANAN>")];
    let kunci: Vec<String> = atur.keys().chain(sebelum.keys()).cloned().collect();
    for k in kunci {
        for (a, b) in PASANG {
            // ukuran yang baru dibuat khusus berangkat dari setelan semua ukuran
            let umum = |n: &str| sebelum.get(SEMUA).and_then(|m| m.get(n)).copied().unwrap_or_default();
            let lama = sebelum.get(&k).and_then(|m| m.get(a)).copied();
            let baru = atur.get(&k).and_then(|m| m.get(a)).copied();
            let lama_b = sebelum.get(&k).and_then(|m| m.get(b)).copied();
            let baru_b = atur.get(&k).and_then(|m| m.get(b)).copied();
            if lama == baru || lama_b != baru_b {
                continue; // a tidak berubah, atau b sudah ikut diubah
            }
            let m = atur.entry(k.clone()).or_default();
            match baru {
                None => {
                    m.remove(b);
                }
                Some(n) => {
                    let o = lama.unwrap_or_else(|| umum(a));
                    let mut p = lama_b.unwrap_or_else(|| umum(b));
                    p.dx += n.dx - o.dx;
                    p.dy += n.dy - o.dy;
                    p.skala = n.skala;
                    p.putar = n.putar;
                    p.balik_h = n.balik_h;
                    p.balik_v = n.balik_v;
                    // polos & warnanya sengaja tidak ikut: depan kanan & kiri boleh beda
                    // (mis. satu bermotif, satu polos)
                    p.sumber = n.sumber;
                    m.insert(b.to_string(), p);
                }
            }
            break;
        }
    }
}

fn mulus_io(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}

/// Naik melewati 1 lalu kembali (efek pegas).
fn pegas(t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    let (c1, c3) = (1.70158f32, 2.70158f32);
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.rencana.simpan(&egui::Context::default(), true);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        if self.cover_selesai {
            update::cek_berkala(&self.update, &ctx);
            self.popup_update(&ctx);
        }
        if self.hal != self.hal_terakhir {
            self.hal_terakhir = self.hal;
            self.hal_sejak = now;
        }
        // jendela sempit: menu ciut sendiri supaya kolom tengah kebagian tempat, dan kembali saat lebar lagi
        let sempit = ctx.content_rect().width() < 1150.0;
        if sempit != self.sempit {
            if sempit {
                self.ciut_sendiri = !self.ciut;
                self.ciut = true;
            } else if self.ciut_sendiri {
                self.ciut = false;
            }
            self.sempit = sempit;
        }
        let ciut = ctx.animate_bool_with_time(egui::Id::new("nav-ciut"), self.ciut, 0.28);
        let ciut = mulus_io(ciut);
        egui::Panel::left("nav")
            .exact_size(if kulit::ada("alas").is_some() { 230.0 - 166.0 * ciut } else { 236.0 - 166.0 * ciut })
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(tema::side()).inner_margin(egui::Margin::symmetric((16.0 - 6.0 * ciut) as i8, 0)))
            .show(ui, |ui| {
                ui.visuals_mut().override_text_color = Some(tema::side_teks());
                tema_kulit::alas_menu(ui, ciut);
                self.sidebar(ui, ciut)
            });
        // perpindahan halaman: muncul memudar sambil naik, garis stabilo menyapu di atas
        let e = mulus(((now - self.hal_sejak) / 0.34) as f32);
        if e < 1.0 {
            ctx.request_repaint();
        }
        egui::CentralPanel::default_margins()
            .frame(egui::Frame::new().fill(tema::latar()).inner_margin(egui::Margin { left: 32, right: 28, top: 24, bottom: 16 }))
            .show(ui, |ui| {
            App::latar(ui);
            let _alas = tema::Alas::latar(ui);
            if e < 1.0 {
                let r = ui.max_rect();
                let lebar = (r.width() + 60.0) * mulus_io(e.min(1.0));
                ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(r.left() - 32.0, r.top() - 24.0), Vec2::new(lebar, 5.0)), 0.0, tema::stabilo().gamma_multiply(1.0 - e * 0.6));
            }
            ui.multiply_opacity(e);
            ui.add_space((1.0 - e) * 26.0);
            match self.hal {
            Hal::Asisten => {
                egui::ScrollArea::vertical().id_salt("beranda").auto_shrink([false, false]).show(ui, |ui| self.hal_asisten(ui));
            }
            Hal::Kalender => {
                egui::ScrollArea::vertical().id_salt("kalender").auto_shrink([false, false]).show(ui, |ui| {
                    tema::kepala_ikon(ui, Some(ikon_hal(Hal::Kalender)), "Kalender", "Event 2027, rencana promo, tugas dan catatan. Tersimpan di komputer ini.");
                    self.rencana.tampil(ui);
                });
            }
            Hal::Antrian => {
                egui::ScrollArea::vertical().show(ui, |ui| self.hal_antrian(ui));
            }
            Hal::Layout => {
                let toko = self.setelan.toko().clone();
                self.layout.aq = Some(self.antrian.clone());
                self.layout.tampil(ui, &self.data, &toko)
            }
            Hal::Mockup => {
                let toko = self.setelan.toko().clone();
                if self.mk.tampil(ui, &self.data, &toko) {
                    self.hal = Hal::Toko;
                }
            }
            Hal::Po => {
                egui::ScrollArea::vertical().show(ui, |ui| self.po.tampil(ui, &mut self.setelan, &self.data));
            }
            Hal::Vector => self.hal_vector(ui),
            Hal::Halftone => self.hal_halftone(ui),
            Hal::Upscale => self.hal_upscale(ui),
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
            Hal::Pet => {
                egui::ScrollArea::vertical().id_salt("pet").auto_shrink([false, false]).show(ui, |ui| self.hal_pet(ui));
            }
            Hal::Tampilan => {
                egui::ScrollArea::vertical().id_salt("tampilan").auto_shrink([false, false]).show(ui, |ui| self.hal_tampilan(ui));
            }
            Hal::Tentang => {
                let ctx = ui.ctx().clone();
                egui::ScrollArea::vertical().id_salt("tentang").auto_shrink([false, false]).show(ui, |ui| hal_tentang(ui, &self.update, &ctx));
            }
            Hal::Lapor => {
                egui::ScrollArea::vertical().id_salt("lapor").auto_shrink([false, false]).show(ui, |ui| self.hal_lapor(ui));
            }
        }
        });
        // antrian baru saja tuntas: bersorak sesuai tema
        let (jalan, (sel, tot)) = {
            let a = self.antrian.lock().unwrap();
            (a.jalan, a.hitung())
        };
        tema_hidup::atur_misi(sel, tot);
        let diam = ctx.input(|i| i.pointer.time_since_last_movement().min(i.pointer.time_since_last_click()));
        // begitu antrian berhenti, suasananya bertahan sebentar supaya sempat terlihat
        if self.antri_tadi && !jalan && tot > 0 {
            self.suasana = Some((if sel == tot { "selesai" } else { "masalah" }, now + 9.0));
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(9.1));
        }
        let paksa = if cfg!(debug_assertions) { std::env::var("IVY_SUASANA").ok() } else { None };
        tema_hidup::atur_suasana(match paksa.as_deref() {
            Some("kerja") => "kerja",
            Some("selesai") => "selesai",
            Some("masalah") => "masalah",
            Some("sepi") => "sepi",
            Some(_) => "santai",
            None if jalan => "kerja",
            None => match self.suasana {
                Some((s, sampai)) if now < sampai => s,
                _ if diam > 60.0 => "sepi",
                _ => "santai",
            },
        });
        if self.antri_tadi && !jalan && tot > 0 && sel == tot {
            self.sorak = Some(now);
        }
        use crate::kucing::Kabar;
        let kabar = match (jalan, self.antri_tadi && tot > 0) {
            (true, _) => Kabar::Bekerja,
            (_, true) if sel == tot => Kabar::Beres,
            (_, true) => Kabar::Masalah,
            _ => Kabar::Tidak,
        };
        self.antri_tadi = jalan;
        if let Some(t0) = self.sorak {
            if !tema::animasi() || !tema_hidup::sorak(&ctx, (now - t0) as f32) {
                self.sorak = None;
            }
        }
        self.kenalan(&ctx);
        if self.cover_selesai && !self.setelan.pemakai.trim().is_empty() {
            lapor::atur_kirim_otomatis(self.setelan.kirim_otomatis == Some(true), &self.setelan.pemakai, &self.setelan.toko().nama);
            self.popup_crash(&ctx);
            self.popup_apa_baru(&ctx);
            // sesudah update: demonya langsung jalan, popup tulisannya menyusul setelah selesai atau dilewati
            if let Some(lama) = self.apa_baru.as_deref().filter(|_| self.crash.is_none() && self.tur_update.is_none()) {
                self.tur = tur::Tur::baru(tur::langkah(if lama.is_empty() { "0" } else { lama }));
                self.tur_update = Some(false);
            }
            let ulang = egui::Id::new("tur-ulang");
            if ctx.data_mut(|d| d.remove_temp::<bool>(ulang)).is_some() {
                self.tur = tur::Tur::baru(tur::langkah(""));
            }
            if self.crash.is_none() {
                if self.tur.is_some() {
                    self.jalankan_tur(&ctx);
                } else if self.apa_baru.is_none() {
                    self.popup_izin(&ctx);
                }
            }
        }
        self.rencana.simpan(&ctx, false);
        self.cover(&ctx, now);
        if self.cover_selesai {
            self.kucing.tampil(&ctx, &self.setelan.tampilan.kursor, kabar);
            // kabarnya dibaca langsung dari antrian: tetap sampai walau Ivy sedang diminimalkan
            let (antrian, ingat) = (self.antrian.clone(), Mutex::new((false, crate::pet::Kabar::Tidak)));
            let kabar_pet = move || {
                use crate::pet::Kabar::*;
                let mut g = ingat.lock().unwrap();
                if let Ok(a) = antrian.try_lock() {
                    let (sel, tot) = a.hitung();
                    if a.jalan {
                        *g = (true, Tidak);
                    } else if g.0 {
                        *g = (false, if tot > 0 && sel == tot { Beres } else { Masalah });
                    }
                }
                g.1
            };
            let panel = ctx.data_mut(|d| d.remove_temp::<Vec<egui::Rect>>(egui::Id::new(tema_hidup::ALAS_PET))).unwrap_or_default();
            if self.setelan.pet.aktif { self.pet.alas(&panel, ctx.pixels_per_point()) }
            suara::atur(&self.data, &self.setelan.pet.suara);
            if suara::ambil_hasil(&mut self.setelan.pet.suara) { self.simpan_setelan() }
            if self.pet.atur(&self.data, &mut self.setelan.pet, kabar_pet, &ctx) {
                self.simpan_setelan();
            }
        }
    }
}

/// Unduh dan pasang versi baru di latar belakang; Ivy menutup diri saat installer mulai.
fn mulai_update(st: &update::Bersama, ctx: &egui::Context, r: &update::Rilis) {
    let r = r.clone();
    let (st2, ctx2) = (st.clone(), ctx.clone());
    *st.lock().unwrap() = update::Status::Mengunduh { versi: r.versi.clone(), turun: 0, total: 0 };
    std::thread::spawn(move || {
        let tulis = |s: update::Status| {
            *st2.lock().unwrap() = s;
            ctx2.request_repaint();
        };
        let hasil = update::unduh_dan_pasang(
            &r,
            |turun, total| tulis(update::Status::Mengunduh { versi: r.versi.clone(), turun, total }),
            || tulis(update::Status::Memasang { versi: r.versi.clone() }),
        );
        match hasil {
            Ok(_) => ctx2.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(e) => {
                lapor::error(format!("Update gagal: {e:#}"));
                tulis(update::Status::GagalUnduh(r.clone(), e.to_string()));
            }
        }
    });
}

/// Bilah unduhan update: persen dan MB.
fn bilah_update(ui: &mut egui::Ui, status: &update::Status) {
    let mb = |b: u64| b as f64 / 1_048_576.0;
    match status {
        update::Status::Mengunduh { turun, total, .. } if *total > 0 => {
            let f = (*turun as f32 / *total as f32).clamp(0.0, 1.0);
            tema::progres(ui, f, &format!("{:.1} dari {:.1} MB", mb(*turun), mb(*total)));
        }
        update::Status::Mengunduh { .. } => tema::progres(ui, 0.0, "Menghubungi GitHub..."),
        _ => tema::progres(ui, 1.0, "Memasang..."),
    }
}

impl App {
    /// Popup saat ada versi baru (sekali per sesi, bisa ditunda).
    fn popup_update(&mut self, ctx: &egui::Context) {
        let status = self.update.lock().unwrap().clone();
        // versi baru yang ketahuan saat antrian jalan menunggu dulu: update menutup Ivy
        if matches!(status, update::Status::Ada(_)) && self.antrian.lock().unwrap().jalan {
            return;
        }
        if cfg!(debug_assertions) && std::env::var("IVY_UPDATE_LANGSUNG").is_ok() {
            if let update::Status::Ada(r) = &status {
                mulai_update(&self.update, ctx, r);
            }
        }
        let (judul, isi, bisa) = match &status {
            update::Status::Ada(r) if !self.popup_nanti => (format!("UPDATE {}", r.versi), r.catatan.clone(), true),
            update::Status::Mengunduh { versi, .. } | update::Status::Memasang { versi } => (
                format!("UPDATE KE {versi}"),
                "Setelah unduhan selesai, Ivy tertutup sebentar lalu terbuka lagi sendiri.".to_string(),
                false,
            ),
            update::Status::GagalUnduh(_, e) if !self.popup_nanti => ("UPDATE GAGAL".to_string(), format!("Versi baru belum terpasang: {e}."), true),
            _ => return,
        };
        egui::Modal::new(egui::Id::new("popup-update"))
            .frame(App::bingkai_popup(tema::stabilo()))
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(RichText::new(judul).font(tema::f_judul(34.0)).color(tema::hitam()));
                if matches!(status, update::Status::Ada(_)) {
                    ui.label(RichText::new(format!("Kamu memakai versi {}. Versi baru sudah tersedia.", update::VERSI)).color(tema::hitam()));
                }
                if !isi.trim().is_empty() {
                    ui.add_space(6.0);
                    // melompat banyak versi = catatan panjang: tombol harus tetap kelihatan
                    let tinggi = (ctx.content_rect().height() - 300.0).max(120.0);
                    egui::ScrollArea::vertical().id_salt("catatan-update").max_height(tinggi).auto_shrink([false, true]).show(ui, |ui| {
                        ui.label(RichText::new(isi.trim()).color(tema::hitam()));
                    });
                }
                ui.add_space(14.0);
                if bisa {
                    ui.horizontal(|ui| {
                        let gagal = matches!(status, update::Status::GagalUnduh(..));
                        if tema::tombol_warna(ui, true, if gagal { "Coba lagi" } else { "Update sekarang" }, tema::putih()) {
                            if let update::Status::Ada(r) | update::Status::GagalUnduh(r, _) = &status {
                                mulai_update(&self.update, ctx, r);
                            }
                        }
                        if gagal && tema::tombol(ui, "Unduh lewat browser") {
                            lapor::buka_url(&update::halaman_rilis());
                        }
                        if tema::tombol(ui, "Nanti") {
                            self.popup_nanti = true;
                        }
                    });
                } else {
                    bilah_update(ui, &status);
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
            tema::lencana(ui, "Gratis & terbuka", tema::hijau());
        });
        ui.label("Asisten tim marketing: layout pola tanpa Corel, ganti PO, upscale AI, vector, konversi.");
        tema::jalur(ui, &format!("github.com/{}", update::REPO));
    });
    ui.add_space(8.0);
    let status = st.lock().unwrap().clone();
    let warna = match status {
        update::Status::Ada(_) => tema::stabilo(),
        update::Status::Gagal(_) | update::Status::GagalUnduh(..) => tema::pink(),
        _ => tema::putih(),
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
                let menit = update::umur_cek().map_or(0, |u| u.as_secs() / 60);
                let kapan = match menit {
                    0 => "baru saja".to_string(),
                    1..60 => format!("{menit} menit lalu"),
                    _ => format!("{} jam lalu", menit / 60),
                };
                ui.label(format!("Ivy sudah versi terbaru. Dicek {kapan}."));
            }
            update::Status::Mengunduh { .. } | update::Status::Memasang { .. } => {
                ui.label("Setelah unduhan selesai, Ivy tertutup sebentar lalu terbuka lagi sendiri.");
                bilah_update(ui, &status);
            }
            update::Status::GagalUnduh(r, e) => {
                ui.label(format!("Versi {} belum terpasang: {e}.", r.versi));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if tema::tombol_utama(ui, true, "Coba lagi") {
                        mulai_update(st, ctx, r);
                    }
                    if tema::tombol(ui, "Unduh lewat browser") {
                        lapor::buka_url(&update::halaman_rilis());
                    }
                });
            }
            update::Status::Gagal(e) => {
                ui.label(format!("Belum tahu ada versi baru atau tidak: {e}."));
            }
            update::Status::Ada(r) => {
                ui.label(RichText::new(format!("Versi {} tersedia.", r.versi)).font(tema::f_tebal(15.0)));
                if !r.catatan.trim().is_empty() {
                    ui.label(RichText::new(r.catatan.trim()).color(tema::hitam()));
                }
                ui.add_space(6.0);
                if tema::tombol_utama(ui, true, "Update sekarang") {
                    mulai_update(st, ctx, r);
                }
            }
        }
        ui.add_space(6.0);
        if !matches!(status, update::Status::Mengecek | update::Status::Mengunduh { .. } | update::Status::Memasang { .. }) && tema::tombol(ui, "Cek update") {
            update::cek_latar(st, ctx);
        }
    });
    ui.add_space(8.0);
    riwayat_versi(ui);
    ui.add_space(14.0);
}

fn butir_catatan(ui: &mut egui::Ui, isi: &[&str]) {
    for t in isi {
        ui.horizontal_wrapped(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
            ui.painter().rect_filled(r.translate(Vec2::new(0.0, 4.0)), 0.0, tema::hitam());
            ui.label(RichText::new(*t).color(tema::hitam()));
        });
    }
}

/// Semua versi dan perubahannya; ketuk satu versi untuk membuka atau menutup catatannya.
fn riwayat_versi(ui: &mut egui::Ui) {
    let id = egui::Id::new("riwayat-versi");
    let mut buka: usize = ui.data(|d| d.get_temp(id)).unwrap_or(0);
    tema::kotak(ui, |ui| {
        tema::sub(ui, "Riwayat perubahan");
        ui.label(RichText::new("Ketuk versinya untuk melihat apa saja yang berubah.").color(tema::redup()));
        if !tur::langkah("").is_empty() && tema::tombol(ui, "Ulangi demo fitur terbaru") {
            ui.data_mut(|d| d.insert_temp(egui::Id::new("tur-ulang"), true));
        }
        ui.add_space(4.0);
        for (i, (versi, isi)) in lapor::APA_BARU.iter().enumerate() {
            let terbuka = buka == i;
            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            let p = ui.painter();
            if i > 0 {
                p.line_segment([r.left_top(), r.right_top()], Stroke::new(1.0, tema::redup().gamma_multiply(0.35)));
            }
            let warna = if resp.hovered() && !terbuka { tema::redup() } else { tema::hitam() };
            // segitiga: ke bawah = terbuka, ke kanan = tertutup
            let c = r.left_center() + Vec2::new(7.0, 0.0);
            let titik = if terbuka { [(-5.0, -3.0), (5.0, -3.0), (0.0, 4.0)] } else { [(-3.0, -5.0), (4.0, 0.0), (-3.0, 5.0)] };
            p.add(egui::Shape::convex_polygon(titik.iter().map(|&(x, y)| c + Vec2::new(x, y)).collect(), warna, Stroke::NONE));
            let ini = if *versi == update::VERSI { "  (yang kamu pakai)" } else { "" };
            p.text(r.left_center() + Vec2::new(22.0, 0.0), egui::Align2::LEFT_CENTER, format!("Versi {versi}{ini}"), tema::f_tebal(14.0), warna);
            if let Some((_, tgl)) = lapor::TANGGAL.iter().find(|x| x.0 == *versi) {
                p.text(r.right_center(), egui::Align2::RIGHT_CENTER, tgl, tema::f_tebal(12.0), tema::redup());
            }
            if resp.clicked() {
                buka = if terbuka { usize::MAX } else { i };
            }
            if terbuka {
                butir_catatan(ui, isi);
                ui.add_space(8.0);
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id, buka));
}

impl App {
    /// Pasang tema, animasi dan ukuran sesuai setelan.
    fn terapkan_tampilan(&mut self, ctx: &egui::Context) {
        let t = &self.setelan.tampilan;
        tema::pakai(ctx, &t.tema, !t.tanpa_animasi);
        ctx.set_zoom_factor([0.9, 1.0, 1.12][t.ukuran.min(2)] * std::env::var("IVY_SKALA").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(1.0));
        self.galat_latar = tema_hidup::atur_dinding(ctx, &t.latar_gambar, t.latar_redup, t.latar_buram).err().unwrap_or_default();
    }

    fn hal_pet(&mut self, ui: &mut egui::Ui) {
        use crate::pet::JENIS;
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Pet)), "Pet", "Kucing yang hidup di layar komputermu, di atas taskbar dan di atas jendela lain. Tetap ada walau Ivy diminimalkan, dan pulang saat Ivy ditutup.");
        let mut ubah = false;
        tema::kotak(ui, |ui| {
            let s = &mut self.setelan.pet;
            ui.horizontal(|ui| {
                if tema::centang(ui, &mut s.aktif, "Keluarkan pet ke layar").changed() {
                    if s.hewan.is_empty() { s.hewan.push("ivy".into()) }
                    ubah = true;
                }
                if s.aktif {
                    ui.add_space(10.0);
                    if tema::tombol(ui, "Panggil ke sini") {
                        self.pet.panggil();
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                tema::label(ui, "Ukuran");
                ubah |= tema::pilihan(ui, &mut s.ukuran, &[(0, "Kecil"), (1, "Sedang"), (2, "Besar")]);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                tema::label(ui, "Muncul besar kalau layar didiamkan");
                ubah |= tema::pilihan(ui, &mut s.sapa, &[(0, "Tidak"), (1, "1 menit"), (2, "3 menit"), (3, "5 menit")]);
            });
            ui.label(RichText::new("Satu kucing nongol besar dari bawah layar, melambai dan mengetuk kaca. Hilang sendiri begitu mouse atau keyboard disentuh.").color(tema::redup()));
        });
        ui.add_space(12.0);
        let k = tema::kotak(ui, |ui| {
            tema::sub(ui, "Pilih kucingnya");
            ui.label(RichText::new("Boleh lebih dari satu, nanti mereka main bareng. Makin banyak makin berat, satu atau dua sudah ramai. Klik namanya untuk mengganti nama.").color(tema::redup()));
            ui.add_space(8.0);
            let sela = 12.0;
            let kolom = ((ui.available_width() + sela) / 190.0).floor().clamp(2.0, 8.0);
            let kolom = if (5.0..8.0).contains(&kolom) { 4.0 } else { kolom };
            let lebar = ((ui.available_width() + sela) / kolom - sela - 1.0).floor().min(230.0);
            let s = &mut self.setelan.pet;
            for baris in JENIS.chunks(kolom as usize) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = sela;
                    for j in baris {
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(lebar, 206.0), Sense::click());
                        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                        let pakai = s.aktif && s.hewan.iter().any(|h| h == j.id);
                        let hv = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.14);
                        let tepi = if pakai { Stroke::new(3.0, tema::ungu()) } else { Stroke::new(1.0 + hv, tema::hitam().gamma_multiply(0.35 + 0.65 * hv)) };
                        ui.painter().rect(r, 8.0, tema::lunak(), tepi, egui::StrokeKind::Inside);
                        if !self.pet_tex.contains_key(j.id) {
                            if let Some(img) = crate::pet::contoh(&self.data, j.id) {
                                self.pet_tex.insert(j.id, ui.ctx().load_texture(j.id, ke_warna(img), egui::TextureOptions::LINEAR));
                            }
                        }
                        if let Some(t) = self.pet_tex.get(j.id) {
                            let g = egui::Rect::from_center_size(r.center_top() + Vec2::new(0.0, 76.0 - 4.0 * hv), Vec2::splat(166.0));
                            ui.painter().image(t.id(), g, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                        }
                        // nama bisa diketik langsung di kartunya, kecuali Ivy
                        let rn = egui::Rect::from_center_size(r.center_bottom() - Vec2::new(0.0, 38.0), Vec2::new(lebar - 24.0, 24.0));
                        if j.id == "ivy" {
                            ui.painter().text(rn.center() + Vec2::new(0.0, 2.0), egui::Align2::CENTER_CENTER, j.nama, tema::f_tebal(15.0), tema::hitam());
                        } else {
                            let mut n = s.nama.get(j.id).cloned().unwrap_or_else(|| j.nama.into());
                            let e = ui.new_child(egui::UiBuilder::new().max_rect(rn)).put(rn, egui::TextEdit::singleline(&mut n).id(egui::Id::new(("pet-nama", j.id))).frame(egui::Frame::NONE).background_color(Color32::TRANSPARENT).font(tema::f_tebal(15.0)).text_color(tema::hitam()).horizontal_align(egui::Align::Center).vertical_align(egui::Align::Center).hint_text(j.nama).char_limit(14)).on_hover_text("Klik untuk ganti namanya");
                            if e.changed() { s.nama.insert(j.id.into(), n); }
                            let garis = if e.has_focus() { tema::ungu() } else { tema::hitam().gamma_multiply(if e.hovered() { 0.6 } else { 0.22 }) };
                            ui.painter().hline(rn.center().x - 36.0..=rn.center().x + 36.0, rn.bottom() - 1.0, Stroke::new(1.0, garis));
                            if e.lost_focus() {
                                if s.nama.get(j.id).is_some_and(|n| n.trim().is_empty() || n.trim() == j.nama) { s.nama.remove(j.id); }
                                ubah = true;
                            }
                        }
                        ui.painter().text(r.center_bottom() - Vec2::new(0.0, 11.0), egui::Align2::CENTER_BOTTOM, j.sifat, egui::FontId::proportional(12.5), tema::redup_panel());
                        if pakai {
                            let c = r.right_top() + Vec2::new(-18.0, 18.0);
                            ui.painter().circle_filled(c, 10.0, tema::ungu());
                            ui.painter().line(vec![c + Vec2::new(-4.5, 0.5), c + Vec2::new(-1.2, 3.8), c + Vec2::new(4.8, -3.4)], Stroke::new(2.2, Color32::WHITE));
                        }
                        if resp.clicked() {
                            if pakai {
                                s.hewan.retain(|h| h != j.id);
                            } else {
                                // semua sedang disembunyikan: mulai dari yang diklik ini saja
                                if !s.aktif { s.hewan.clear() }
                                s.hewan.push(j.id.into());
                                s.aktif = true;
                            }
                            ubah = true;
                        }
                    }
                });
                ui.add_space(sela);
            }
            ui.min_rect()
        });
        tur::tandai(ui.ctx(), "pet-pilih", k);
        ui.add_space(12.0);
        let k = tema::kotak(ui, |ui| {
            ui.horizontal(|ui| {
                tema::sub(ui, "Mainan");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if tema::tombol(ui, "Simpan semua mainan") { self.pet.simpan_mainan() }
                });
            });
            ui.label(RichText::new("Klik untuk mengeluarkannya. Tekan lalu ayunkan untuk melempar; kucing di dekatnya akan mengejar.").color(tema::redup()));
            ui.add_space(8.0);
            let sela = 12.0;
            let lebar = ((ui.available_width() + sela) / 4.0 - sela - 1.0).floor().min(230.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = sela;
                for (i, m) in crate::pet::MAINAN.iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(lebar, 142.0), Sense::click());
                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    let hv = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.14);
                    ui.painter().rect(r, 8.0, tema::lunak(), Stroke::new(1.0 + hv, tema::hitam().gamma_multiply(0.35 + 0.65 * hv)), egui::StrokeKind::Inside);
                    if !self.pet_tex.contains_key(m.nama) {
                        if let Some(img) = crate::pet::contoh_mainan(i) {
                            self.pet_tex.insert(m.nama, ui.ctx().load_texture(m.nama, ke_warna(img), egui::TextureOptions::LINEAR));
                        }
                    }
                    if let Some(t) = self.pet_tex.get(m.nama) {
                        // ditekan: penyet
                        let q = ui.ctx().animate_bool_with_time(resp.id.with("penyet"), resp.is_pointer_button_down_on(), 0.09);
                        let g = egui::Rect::from_center_size(r.center_top() + Vec2::new(0.0, 48.0 - 4.0 * hv + 14.0 * q), Vec2::new(92.0 * (1.0 + 0.2 * q), 92.0 * (1.0 - 0.32 * q)));
                        ui.painter().image(t.id(), g, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                    }
                    ui.painter().text(r.center_bottom() - Vec2::new(0.0, 30.0), egui::Align2::CENTER_BOTTOM, m.nama, tema::f_tebal(15.0), tema::hitam());
                    ui.painter().text(r.center_bottom() - Vec2::new(0.0, 11.0), egui::Align2::CENTER_BOTTOM, m.sifat, egui::FontId::proportional(12.5), tema::redup_panel());
                    if resp.clicked() {
                        let s = &mut self.setelan.pet;
                        if !s.aktif {
                            if s.hewan.is_empty() { s.hewan.push("ivy".into()) }
                            s.aktif = true;
                            ubah = true;
                        }
                        self.pet.mainan(i);
                    }
                }
            });
            ui.min_rect()
        });
        tur::tandai_gulir(ui, "pet-mainan", k);
        ui.add_space(12.0);
        ubah |= self.suara_pet(ui);
        ui.add_space(12.0);
        let k = tema::kotak(ui, |ui| {
            tema::sub(ui, "Cara mainnya");
            for (a, b) in [
                ("Gosok mouse di badannya", "dia keenakan"),
                ("Klik", "dia lompat, muter, melet, atau malah kaget"),
                ("Tekan lalu geser", "dia terangkat. Lepas di atas jendela lain atau di atas panel Ivy, dia duduk di sana. Jendelanya diminimalkan lalu dibuka lagi, dia balik ke tempatnya"),
                ("Ayunkan lalu lepas", "dia terlempar. Kalau kencang ke samping, kadang nempel di tepi layar lalu merosot pelan-pelan"),
                ("Jatuhkan dari tinggi", "gepeng, kadang pingsan sebentar"),
                ("Dua kucing atau lebih", "sesekali tarung atau romantis sendiri. Mau langsung? Klik kanan salah satu, pilih Ajak tarung atau Ajak romantis"),
                ("Klik kanan", "18 tingkah di Ajak main, keluarkan mainan, coba sapaan besar, suruh tidur, panggil, atau sembunyikan"),
            ] {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(a).font(tema::f_tebal(13.5)));
                    ui.label(RichText::new(b).color(tema::redup()));
                });
            }
            ui.add_space(4.0);
            ui.label(RichText::new("Antrian selesai: semuanya ikut senang. Ada yang gagal: mereka kaget. Saat ada aplikasi layar penuh, mereka sembunyi sendiri.").color(tema::redup()));
            ui.min_rect()
        });
        tur::tandai_gulir(ui, "pet-cara", k);
        ui.add_space(14.0);
        if ubah {
            self.simpan_setelan();
        }
    }

    /// Suara buatan sendiri, satu per kejadian. true = setelannya berubah.
    fn suara_pet(&mut self, ui: &mut egui::Ui) -> bool {
        let mut ubah = false;
        let merekam = suara::merekam();
        let k = tema::kotak(ui, |ui| {
            tema::sub(ui, "Suara");
            ui.label(RichText::new(format!("Bawaannya hening. Isi yang kamu mau: rekam sendiri (paling lama {:.0} detik) atau unggah berkas mp3, m4a, wav, wma. Semuanya tersimpan di komputer ini saja.", suara::TERLAMA)).color(tema::redup()));
            ui.add_space(6.0);
            let s = &mut self.setelan.pet.suara;
            ui.horizontal(|ui| {
                ubah |= tema::centang(ui, &mut s.aktif, "Nyalakan suara").changed();
                ui.add_space(14.0);
                tema::label(ui, "Volume");
                let r = tema::geser(ui, &mut s.volume, 0.0..=100.0, 0, "%");
                ubah |= r.drag_stopped() || r.lost_focus();
            });
            if let Some(g) = self.suara_galat.clone().or_else(suara::galat) {
                ui.label(RichText::new(g).color(tema::merah()));
            }
            ui.add_space(6.0);
            for j in suara::SLOT.iter() {
                let isi = s.berkas.get(j.id).map(|b| b.1.clone());
                let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 50.0), Sense::hover());
                ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, tema::hitam().gamma_multiply(0.12)));
                let p = ui.painter().with_clip_rect(r.with_max_x(r.right() - 330.0));
                p.text(r.left_center() - Vec2::new(0.0, 1.0), egui::Align2::LEFT_BOTTOM, j.judul, tema::f_tebal(14.5), tema::hitam());
                p.text(r.left_center() + Vec2::new(0.0, 2.0), egui::Align2::LEFT_TOP, isi.as_deref().unwrap_or(j.kapan), egui::FontId::proportional(12.5), if isi.is_some() { tema::hitam() } else { tema::redup_panel() });
                let mut e = ui.new_child(egui::UiBuilder::new().id_salt(j.id).max_rect(r).layout(egui::Layout::right_to_left(egui::Align::Center)));
                match &merekam {
                    Some((id, detik, keras)) if id == j.id => {
                        if tema::tombol(&mut e, "Selesai") { suara::selesai() }
                        e.label(RichText::new(format!("{detik:.1} dtk")).color(tema::hitam()));
                        let (b, _) = e.allocate_exact_size(Vec2::new(120.0, 10.0), Sense::hover());
                        e.painter().rect_filled(b, 5.0, tema::hitam().gamma_multiply(0.12));
                        e.painter().rect_filled(b.with_max_x(b.left() + b.width() * keras.sqrt()), 5.0, tema::merah());
                    }
                    Some(_) => {}
                    None => {
                        if isi.is_some() && tema::tombol(&mut e, "Hapus") {
                            suara::hapus(s, j.id);
                            ubah = true;
                        }
                        if tema::tombol(&mut e, if isi.is_some() { "Ganti" } else { "Unggah" }) {
                            if let Some(f) = rfd::FileDialog::new().add_filter("Audio", &suara::EKSTENSI).pick_file() {
                                self.suara_galat = suara::unggah(s, j.id, &f).err().map(|e| e.to_string());
                                if self.suara_galat.is_none() { suara::coba(j.id) }
                                ubah = true;
                            }
                        }
                        if tema::tombol(&mut e, "Rekam") {
                            self.suara_galat = None;
                            suara::rekam(j.id);
                        }
                        if isi.is_some() && tema::tombol(&mut e, "Putar") { suara::coba(j.id) }
                    }
                }
            }
            if merekam.is_some() { ui.ctx().request_repaint_after(std::time::Duration::from_millis(50)) } else { ui.ctx().request_repaint_after(std::time::Duration::from_millis(400)) }
            ui.min_rect()
        });
        tur::tandai_gulir(ui, "pet-suara", k.with_max_y(k.bottom().min(k.top() + 330.0)));
        ubah
    }

    fn hal_tampilan(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Tampilan)), "Tampilan", "Tema hanya mengubah rupa Ivy: warna, tombol, hiasan dan huruf judul. Susunan menu dan hasil ekspor tetap sama.");
        let mut ubah = false;
        tema::kotak(ui, |ui| {
            let t = tema::waktu(&ctx);
            let f = if tema::animasi() { ((t * 0.14).fract() * 1.15).min(1.0) } else { 0.6 };
            tema::progres(ui, f, "contoh bilah progres");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if tema::tombol_utama(ui, true, "Coba tekan") {
                    self.sorak = Some(ctx.input(|i| i.time));
                }
                tema::tombol_warna(ui, true, "Tombol lain", tema::putih());
                tema::tombol(ui, "Tombol kecil");
            });
        });
        ui.add_space(10.0);
        tema::kotak(ui, |ui| {
            tema::sub(ui, "Kursor hewan");
            ubah |= self.kucing.kartu(ui, &mut self.setelan.tampilan.kursor);
        });
        ui.add_space(10.0);
        if tema::pal().id == "anime" {
            tema::kotak(ui, |ui| {
                tema::sub(ui, "Gambar latar");
                let t = &mut self.setelan.tampilan;
                ui.horizontal(|ui| {
                    if tema::tombol(ui, "Pilih gambar latar") {
                        if let Some(p) = pilih_gambar(false).into_iter().next() {
                            t.latar_gambar = p.display().to_string();
                            ubah = true;
                        }
                    }
                    if !t.latar_gambar.is_empty() && tema::tombol(ui, "Pakai latar bawaan") {
                        t.latar_gambar.clear();
                        ubah = true;
                    }
                });
                let nama = Path::new(&t.latar_gambar).file_name().map(|n| n.to_string_lossy().to_string());
                ui.label(RichText::new(nama.unwrap_or_else(|| "Sekarang memakai pantai bawaan. Gambar yang kamu pilih hanya dipakai di PC ini.".into())).color(tema::redup()));
                if !self.galat_latar.is_empty() {
                    ui.colored_label(tema::merah(), &self.galat_latar);
                }
                if !t.latar_gambar.is_empty() {
                    egui::Grid::new("latar-pilihan").num_columns(2).show(ui, |ui| {
                        for (nama, v, maks) in [("Redupkan", &mut t.latar_redup, 0.8f32), ("Buramkan", &mut t.latar_buram, 1.0)] {
                            ui.label(nama);
                            let r = tema::geser(ui, v, 0.0..=maks, 2, "");
                            ubah |= r.drag_stopped() || (r.changed() && !r.dragged());
                            ui.end_row();
                        }
                    });
                }
            });
            ui.add_space(10.0);
        }
        tema::kotak(ui, |ui| {
            tema::sub(ui, "Tema");
            ui.add_space(6.0);
            let lebar = ui.available_width();
            let kolom = (lebar / 236.0).floor().clamp(2.0, 5.0);
            let jarak = 14.0;
            let lb = ((lebar - jarak * (kolom - 1.0) - 4.0) / kolom).floor();
            for baris in (0..tema::PALET.len()).collect::<Vec<_>>().chunks(kolom as usize) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = jarak;
                    for &i in baris {
                        let dipakai = std::ptr::eq(tema::pal(), &tema::PALET[i]);
                        if tema_hidup::kartu_tema(ui, i, dipakai, Vec2::new(lb, 168.0)) && !dipakai {
                            self.setelan.tampilan.tema = tema::PALET[i].id.to_string();
                            ubah = true;
                        }
                    }
                });
                ui.add_space(6.0);
            }
            ui.horizontal(|ui| {
                if tema::tombol(ui, "Request tema") {
                    self.lapor.jenis = 2;
                    self.lapor.judul = "Request tema: ".into();
                    self.hal = Hal::Lapor;
                }
                ui.label(RichText::new("Punya ide tema lain? Ceritakan, nanti dibuatkan lewat update.").color(tema::redup()));
            });
        });
        ui.add_space(10.0);
        tema::kotak(ui, |ui| {
            tema::sub(ui, "Gerak & ukuran");
            let t = &mut self.setelan.tampilan;
            let mut gerak = !t.tanpa_animasi;
            if tema::centang(ui, &mut gerak, "Hiasan bergerak (matikan kalau PC terasa berat)").changed() {
                t.tanpa_animasi = !gerak;
                ubah = true;
            }
            ui.add_space(4.0);
            ubah |= tema::pilihan(ui, &mut t.ukuran, &[(0, "Kecil"), (1, "Normal"), (2, "Besar")]);
        });
        ui.add_space(14.0);
        if ubah {
            self.terapkan_tampilan(&ctx);
            self.simpan_setelan();
        }
    }
}

fn hal_belum(ui: &mut egui::Ui, h: Hal, judul: &str, rencana: &str, sekarang: &str) {
    tema::kepala_ikon(ui, Some(ikon_hal(h)), judul, "");
    ui.horizontal(|ui| tema::lencana(ui, "Menyusul", tema::pink()));
    ui.add_space(10.0);
    ui.set_max_width(720.0);
    tema::kotak(ui, |ui| {
        tema::sub(ui, "Rencananya");
        ui.label(rencana);
    });
    ui.add_space(8.0);
    tema::kotak_warna(ui, tema::stabilo(), |ui| {
        tema::sub(ui, "Untuk sekarang");
        ui.label(sekarang);
    });
}

/// Bingkai kotak gambar yang sudah terisi: di tema berkulit tipis dan netral supaya warna motif tidak terganggu.
fn bingkai_foto(p: &egui::Painter, r: egui::Rect, isi: Color32) {
    let k = kulit::ada("foto").is_some();
    p.rect(r, if k { 8.0 } else { 2.0 }, isi, Stroke::new(if k { 1.0 } else { tema::tebal() }, if k { tema::hitam().gamma_multiply(0.35) } else { tema::hitam() }), egui::StrokeKind::Inside);
}

fn ikon_hal(h: Hal) -> (tema::Ikon, Color32) {
    use tema::Ikon::*;
    match h {
        Hal::Asisten => (Beranda, tema::stabilo()),
        Hal::Kalender => (Agenda, tema::ungu_muda()),
        Hal::Antrian => (Folder, tema::hijau()),
        Hal::Layout => (Kaos, tema::stabilo()),
        Hal::Mockup => (Gambar, tema::pink()),
        Hal::Po => (Kalender, tema::pink()),
        Hal::Vector => (Pena, tema::ungu_muda()),
        Hal::Halftone => (Titik, tema::pink()),
        Hal::Upscale => (Perbesar, tema::hijau()),
        Hal::Konversi => (Tukar, tema::stabilo()),
        Hal::Toko => (Toko, tema::ungu_muda()),
        Hal::Corel => (Gir, tema::pink()),
        Hal::Tentang => (Info, tema::hijau()),
        Hal::Lapor => (Pesan, tema::pink()),
        Hal::Tampilan => (Kuas, tema::ungu_muda()),
        Hal::Pet => (Tapak, tema::stabilo()),
    }
}

/// Bentuk raster halftone. "Titik acak" hanya untuk motif: sebarannya tidak cukup rapat untuk sablon.
fn pilih_raster(ui: &mut egui::Ui, nilai: &mut crate::halftone::Bentuk, acak: bool) {
    use crate::halftone::Bentuk::*;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
        for (b, nama) in [(Titik, "Titik"), (Garis, "Garis"), (Gelombang, "Gelombang"), (Silang, "Silang"), (Kotak, "Kotak"), (Wajik, "Wajik"), (Lingkaran, "Lingkaran"), (Acak, "Titik acak"), (Butir, "Butiran")] {
            if (b != Acak || acak) && tema::chip(ui, nama, *nilai == b) {
                *nilai = b;
            }
        }
    });
}

fn pilih_gambar(multi: bool) -> Vec<PathBuf> {
    let d = rfd::FileDialog::new().add_filter("Gambar", &alat::EKSTENSI_GAMBAR);
    if multi { d.pick_files().unwrap_or_default() } else { d.pick_file().into_iter().collect() }
}

// ------------------------------------------------------------------ Asisten

impl App {
    fn hal_asisten(&mut self, ui: &mut egui::Ui) {
        let now = ui.input(|i| i.time);
        let masuk = |tunda: f64| mulus(((now - self.hal_sejak - tunda) / 0.4) as f32);
        let jam = chrono::Local::now();
        let salam = match jam.format("%H").to_string().parse::<u32>().unwrap_or(9) {
            4..=10 => "Selamat pagi",
            11..=14 => "Selamat siang",
            15..=17 => "Selamat sore",
            _ => "Selamat malam",
        };
        let nama = if self.setelan.pemakai.trim().is_empty() { "kawan".to_string() } else { self.setelan.pemakai.trim().to_string() };
        let lebar = ui.available_width();

        // ---------- pita sapaan
        let tinggi = 168.0;
        let (r, _) = ui.allocate_exact_size(Vec2::new(lebar, tinggi + 8.0), Sense::hover());
        let kotak = egui::Rect::from_min_size(r.min, Vec2::new(lebar - 8.0, tinggi));
        let p = ui.painter();
        let k = kulit::ada("panel").is_some();
        if !k {
            p.rect_filled(kotak.translate(Vec2::splat(8.0)), tema::pal().r.min(8), tema::bayang());
            p.rect(kotak, tema::pal().r.min(8), tema::side(), Stroke::new(tema::tebal(), tema::side()), egui::StrokeKind::Inside);
        }
        // blok stabilo melebar dari kiri
        let a = masuk(0.0);
        let mut blok = kotak.shrink(10.0);
        blok.set_width(blok.width() * (0.62 * mulus_io(a)));
        if k {
            // sisi kanan dibiarkan terbuka: di sana penghuni temanya
            blok = kotak;
            blok.set_width(kotak.width() * 0.62);
            p.extend(tema_hidup::bentuk_panel_di(p.ctx(), blok, None, false));
        } else {
            p.rect_filled(blok, if tema::pal().jenis == tema::Tema::Neo { 0 } else { tema::pal().r.min(6) }, tema::stabilo());
        }
        let pj = p.with_clip_rect(kotak.shrink(10.0));
        pj.text(kotak.min + Vec2::new(30.0, 34.0), egui::Align2::LEFT_CENTER, format!("{salam},"), tema::f_tebal(16.0), tema::hitam().gamma_multiply(a));
        let a2 = masuk(0.08);
        pj.text(kotak.min + Vec2::new(28.0, 92.0 + (1.0 - a2) * 60.0), egui::Align2::LEFT_CENTER, format!("{}.", tema::kap(&nama)), tema::f_judul(70.0), tema::hitam());
        let a3 = masuk(0.18);
        pj.text(
            kotak.min + Vec2::new(30.0, 142.0),
            egui::Align2::LEFT_CENTER,
            rencana::tgl_panjang(jam.date_naive()).to_uppercase(),
            tema::f_tebal(12.0),
            tema::hitam().gamma_multiply(a3 * 0.7),
        );
        // sisi kanan: toko aktif + antrian
        let (sel, tot) = self.antrian.lock().unwrap().hitung();
        let kanan = egui::pos2(kotak.right() - if k { 14.0 } else { 30.0 }, kotak.top() + if k { 94.0 } else { 40.0 });
        let terang = if tema::pal().jenis == tema::Tema::Penjahit { tema::pal().panel } else { tema::pal().judul };
        let (w1, w2) = if k { (terang, terang) } else { (tema::side_teks(), tema::side_aksen()) };
        let naik = if k { 0.72 } else { 1.0 };
        let kanan = if tema::alas_gelap().is_some() { kanan - Vec2::new(14.0, 16.0) } else { kanan };
        if let Some(w) = tema::alas_gelap() {
            let l = pj.layout_no_wrap(tema::kap(&self.setelan.toko().nama), tema::f_judul(34.0 * naik), Color32::WHITE).size().x.max(130.0);
            pj.rect_filled(egui::Rect::from_min_max(kanan + Vec2::new(-l - 18.0, -18.0), kanan + Vec2::new(12.0, 78.0 * naik + 18.0)), 9.0, w.gamma_multiply(a3));
        }
        pj.text(kanan, egui::Align2::RIGHT_CENTER, "TOKO AKTIF", tema::f_tebal(11.0), w1.gamma_multiply(if k { 0.85 } else { 0.6 }).gamma_multiply(a3));
        pj.text(kanan + Vec2::new(0.0, 34.0 * naik + (1.0 - a3) * 20.0), egui::Align2::RIGHT_CENTER, tema::kap(&self.setelan.toko().nama), tema::f_judul(34.0 * naik), w1.gamma_multiply(a3));
        let antri = if tot == 0 { "ANTRIAN KOSONG".to_string() } else { format!("ANTRIAN {sel}/{tot} SELESAI") };
        pj.text(kanan + Vec2::new(0.0, 78.0 * naik), egui::Align2::RIGHT_CENTER, antri, tema::f_tebal(12.0), w2.gamma_multiply(a3));
        if a < 1.0 || a3 < 1.0 {
            ui.ctx().request_repaint();
        }
        ui.add_space(20.0);

        // ---------- tombol cepat
        ui.horizontal(|ui| {
            if tema::tombol_utama(ui, true, "Mulai antrian") {
                self.hal = Hal::Antrian;
            }
            if tema::tombol_warna(ui, true, "Layout satu gambar", tema::putih()) {
                self.hal = Hal::Layout;
            }
            if tema::tombol(ui, "Ganti tampilan") {
                self.hal = Hal::Tampilan;
            }
            tema::info(ui, "Antrian: banyak folder job sekaligus, langsung jadi layout semua ukuran + mockup. Layout satu gambar: atur posisi motif per panel dengan tangan.");
        });
        ui.add_space(14.0);
        if self.rencana.ringkas(ui) {
            self.hal = Hal::Kalender;
        }
        ui.add_space(14.0);

        // ---------- kartu alat
        let kartu = [
            (Hal::Antrian, "Antrian", "Seret banyak folder job. Layout semua ukuran dan mockup jadi sekaligus.", tema::stabilo()),
            (Hal::Layout, "Layout pola", "Atur posisi motif per panel, ukuran lain ikut. Ekspor JPG CMYK 300 DPI.", tema::putih()),
            (Hal::Mockup, "Mockup", "Pasang motif ke mockup PSD toko. Tekstur dan bayangan kain tetap dari PSD.", tema::pink()),
            (Hal::Po, "Ganti PO", "Ubah PO / tidak PO di file mass update Shopee dan TikTok.", tema::putih()),
            (Hal::Vector, "Vector", "Gambar PNG/JPG jadi SVG, warna bisa diganti.", tema::ungu_muda()),
            (Hal::Halftone, "Halftone & DTF", "Gambar jadi titik atau garis. Juga titik transparan untuk sablon DTF.", tema::stabilo()),
            (Hal::Upscale, "Upscale", "Perbesar mentahan kecil 2x, 3x atau 4x dengan AI.", tema::putih()),
            (Hal::Konversi, "Konversi & nama", "Ubah format, ukuran dan nama banyak file sekaligus.", tema::putih()),
            (Hal::Toko, "Toko", "Atur pola, folder hasil dan mockup tiap toko.", tema::hijau()),
        ];
        let kolom = if lebar > 1150.0 { 4 } else if lebar > 760.0 { 3 } else { 2 };
        let jarak = 18.0;
        let lb = (lebar - jarak * (kolom as f32 - 1.0)) / kolom as f32;
        let g = tema::GESER as f32;
        let tk = 150.0;
        for (bi, baris) in kartu.chunks(kolom).enumerate() {
            let (baris_rect, _) = ui.allocate_exact_size(Vec2::new(lebar, tk + g), Sense::hover());
            for (i, (h, judul, isi, warna)) in baris.iter().enumerate() {
                let n = bi * kolom + i;
                let m = masuk(0.12 + n as f64 * 0.045);
                if m <= 0.0 {
                    continue;
                }
                let x = baris_rect.min.x + i as f32 * (lb + jarak);
                let dasar = egui::Rect::from_min_size(egui::pos2(x, baris_rect.min.y + (1.0 - m) * 30.0), Vec2::new(lb - g, tk));
                let id = ui.id().with(("kartu", *judul));
                let resp = ui.interact(dasar, id, Sense::click());
                let hv = ui.ctx().animate_bool_with_time(id, resp.hovered(), 0.16);
                let tk_ = ui.ctx().animate_bool_with_time(id.with("t"), resp.is_pointer_button_down_on(), 0.06);
                let angkat = 4.0 * hv * (1.0 - tk_);
                let k = dasar.translate(Vec2::splat(g * tk_ - angkat));
                let p = ui.painter();
                let alfa = m;
                if tema::pal().jenis != tema::Tema::Neo || kulit::ada("panel").is_some() {
                    let w = (*warna != tema::putih() || hv > 0.0).then(|| if *warna == tema::putih() { tema::putih().lerp_to_gamma(tema::stabilo(), 0.25 * hv) } else { *warna });
                    p.extend(tema_hidup::bentuk_panel_di(p.ctx(), k, w, false));
                } else {
                p.rect_filled(dasar.translate(Vec2::splat(g)), 2.0, tema::bayang().gamma_multiply(alfa));
                let isi_warna = if *warna == tema::putih() { tema::putih().lerp_to_gamma(tema::putih().lerp_to_gamma(tema::stabilo(), 0.2), hv) } else { *warna };
                p.rect(k, 2.0, isi_warna.gamma_multiply(alfa), Stroke::new(tema::tebal(), tema::hitam().gamma_multiply(alfa)), egui::StrokeKind::Inside);
                }
                let pad = 16.0;
                let (ik, warna_ik) = ikon_hal(*h);
                let ubin = egui::Rect::from_min_size(k.min + Vec2::new(pad, pad), Vec2::splat(36.0));
                tema::ubin_ikon(p, ubin, ik, if *warna == tema::putih() { warna_ik } else { tema::putih() });
                // panah meluncur saat hover
                let panah = egui::Rect::from_min_size(egui::pos2(k.max.x - pad - 28.0, k.min.y + pad), Vec2::splat(28.0));
                p.rect_filled(panah, if tema::pal().jenis == tema::Tema::Neo { 0 } else { tema::pal().rk }, tema::hitam().lerp_to_gamma(tema::ungu(), hv));
                p.text(panah.center() + Vec2::new(2.0 * hv, -2.0 * hv), egui::Align2::CENTER_CENTER, "↗", tema::f_tebal(16.0), tema::putih());
                p.text(egui::pos2(k.min.x + pad, k.min.y + 64.0), egui::Align2::LEFT_TOP, tema::kap(judul), tema::f_judul(23.0), tema::hitam());
                let galley = p.layout(isi.to_string(), egui::FontId::proportional(13.0), tema::hitam(), k.width() - 2.0 * pad);
                p.galley(egui::pos2(k.min.x + pad, k.min.y + 96.0), galley, tema::hitam());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    self.hal = *h;
                }
                if m < 1.0 || (hv > 0.0 && hv < 1.0) {
                    ui.ctx().request_repaint();
                }
            }
            ui.add_space(jarak - g);
        }
    }
}

// ------------------------------------------------------------------ Layout

const DPI_PRATINJAU: f64 = 18.0;

#[derive(Default)]
struct HalLayout {
    /// warna dominan mentahan (kunci: nama|ukuran)
    palet: Option<(String, Vec<[u8; 3]>)>,
    /// false = tampilan editorial (panel tegak & badan berjajar); true = persis seperti hasil cetak
    tampil_cetak: bool,
    /// susunan cetak: depan kanan & kiri digeser sendiri-sendiri (bawaan: bareng)
    pisah_depan: bool,
    jalur: Option<PathBuf>,
    mentahan: Option<Arc<Mentahan>>,
    sumber_prev: Option<Sumber>,
    /// gambar yang sedang dibuka di latar: nomor urut + hasilnya (yang terakhir diminta yang dipakai)
    muatan: Arc<Mutex<Option<(u64, anyhow::Result<Muatan>)>>>,
    muat_no: u64,
    memuat: bool,
    /// lama melukis satu pratinjau penuh (detik); PC lambat memakai pratinjau lebih kasar selagi diseret
    lama_lukis: f64,
    /// mentahan kedua (mis. motif belakang beda), dipakai panel yang memilih sumber 2
    mentahan2: Option<Arc<Mentahan>>,
    /// antrian bersama (diisi App): tombol Ekspor memasukkan job ke sini
    aq: Option<Arc<Mutex<antrian::Antrian>>>,
    pesan_antrian: Option<(String, f64)>,
    sumber_prev2: Option<Sumber>,
    sumber_besar2: Arc<Mutex<Option<Arc<layout::Sumber>>>>,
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
    /// gambar kecil mentahan untuk kolom kiri
    tex_mentahan: Option<egui::TextureHandle>,
    buka_sejak: f64,
    /// kanvas: zoom (1 = pas layar) dan geser, sasaran + yang tampil (dianimasikan)
    zoom: f32,
    zoom_tampil: f32,
    geser: Vec2,
    geser_tampil: Vec2,
    seret_kanvas: bool,
    /// render tajam di latar: hasil (versi, susunan, piksel, dpi)
    tajam: Arc<Mutex<Option<(u64, Option<(Susunan, Vec<u8>)>, f64)>>>,
    tajam_jalan: bool,
    tajam_target: Option<(f64, bool)>,
    versi: u64,
    dpi_tekstur: f64,
    diubah_pada: f64,
    sumber_besar: Arc<Mutex<Option<Arc<layout::Sumber>>>>,
    /// mockup acuan depan / belakang
    acuan: [Option<PathBuf>; 2],
    tex_acuan: [Option<egui::TextureHandle>; 2],
    peta: Arc<Mutex<Option<Result<HashMap<String, AturPanel>, String>>>>,
    peta_log: Arc<Mutex<Vec<String>>>,
    peta_jalan: bool,
    peta_terakhir: Option<String>,
    peta_galat: Option<String>,
    /// logo yang ditempel di panel, yang sedang dipilih, dan yang sedang diseret: nomor potongan, ubah ukuran?,
    /// dan jarak tengah logo dari kursor dalam cm, karena resolusi kanvas turun selama diseret (saat ubah ukuran: lebar per jarak kursor)
    logo: Vec<logo::Logo>,
    logo_pilih: Option<usize>,
    logo_seret: Option<(usize, bool, (f64, f64))>,
    rak_logo: logo::Rak,
    logo_nomor: u64,
}

/// Gambar yang selesai dibuka di latar.
enum Muatan {
    Satu { p: PathBuf, m: Mentahan, prev: Sumber, dua: Option<anyhow::Result<(Mentahan, Sumber)>>, acuan: [Option<PathBuf>; 2] },
    Dua(Mentahan, Sumber),
}

/// Buka mentahan untuk layar: cukup versi 3200 px, ekspor membaca file aslinya lagi.
fn muat_layar(p: &Path) -> anyhow::Result<(Mentahan, Sumber)> {
    let mut m = layout::muat_mentahan(p)?;
    m.ringkas(layout::SISI_LAYAR);
    let prev = m.sumber_rgba(1400);
    Ok((m, prev))
}

fn baca_config(data: &Path, toko: &Toko) -> anyhow::Result<serde_json::Value> {
    let p = data.join(&toko.config);
    let t = std::fs::read_to_string(&p).map_err(|_| anyhow::anyhow!("Config tidak ada: {}", p.display()))?;
    Ok(serde_json::from_str(&t)?)
}

fn isi_tepi(toko: &Toko) -> IsiTepi {
    match toko.isi_tepi.as_str() {
        // "ulang" lama dianggap cermin: cermin = ulang bercermin, sambungan tidak terlihat
        "kosong" => IsiTepi::Kosong,
        "ubin" => IsiTepi::Ulang,
        _ => IsiTepi::Cermin,
    }
}

fn file_bawaan(data: &Path, set: &str) -> PathBuf {
    data.join("pola").join(set).join("atur_bawaan.json")
}

fn file_atur(hasil: &Path, nama: &str) -> PathBuf {
    hasil.join(nama).join(format!("{nama}_atur.json"))
}

/// Logo yang ditempel di layout gambar ini.
fn file_logo(hasil: &Path, nama: &str) -> PathBuf {
    hasil.join(nama).join(format!("{nama}_logo.json"))
}

impl HalLayout {
    /// Editorial menampilkan depan kanan & kiri menyatu, jadi selalu bareng; di susunan cetak bisa dipisah.
    fn depan_bareng(&self) -> bool {
        !self.tampil_cetak || !self.pisah_depan
    }

    /// Kunci tempat menyimpan geseran dari seret mouse.
    fn kunci(&self) -> String {
        let nama = self.panel.clone().unwrap_or_default();
        if self.atur.get(&self.size).map(|m| m.contains_key(&nama)).unwrap_or(false) { self.size.clone() } else { SEMUA.to_string() }
    }

    /// Set yang tampil di layar: set HEMAT diperlihatkan dengan set biasanya (lebih mudah dibaca).
    fn set_layar(&self, data: &Path) -> String {
        layout::set_tampilan(data, &self.set).unwrap_or_else(|| self.set.clone())
    }

    fn pola(&mut self, data: &Path, set: &str, size: &str) -> anyhow::Result<Arc<Pola>> {
        let key = format!("{set}/{size}");
        if let Some(p) = self.cache_pola.get(&key) {
            return Ok(p.clone());
        }
        let p = Arc::new(Pola::baca(&layout::jalur_pola(data, set, size))?);
        self.cache_pola.insert(key, p.clone());
        Ok(p)
    }

    /// Setelan panel: dari ekspor gambar ini sebelumnya, kalau tidak ada pakai bawaan set pola.
    fn muat_atur(&self, data: &Path, toko: &Toko, nama: &str) -> HashMap<String, AturPanel> {
        let baca = |p: PathBuf| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok());
        baca(file_atur(&toko.folder_hasil(data), nama)).or_else(|| baca(file_bawaan(data, &self.set_layar(data)))).unwrap_or_default()
    }

    /// Buka mentahan di latar; `acuan` = mockup acuan yang dipakai kalau folder gambar tidak punya sendiri.
    fn buka(&mut self, ctx: &egui::Context, p: PathBuf, acuan: [Option<PathBuf>; 2]) {
        self.muat(ctx, move || {
            let (m, prev) = muat_layar(&p)?;
            let dua = cari_mentahan2(&p).map(|p2| muat_layar(&p2));
            Ok(Muatan::Satu { p, m, prev, dua, acuan })
        });
    }

    fn muat(&mut self, ctx: &egui::Context, kerja: impl FnOnce() -> anyhow::Result<Muatan> + Send + 'static) {
        self.muat_no += 1;
        self.memuat = true;
        let (no, keluar, ctx) = (self.muat_no, self.muatan.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(kerja)).unwrap_or_else(|_| Err(anyhow::anyhow!("gambar rusak atau memori tidak cukup")));
            let mut k = keluar.lock().unwrap();
            if k.as_ref().is_none_or(|(n, _)| *n < no) {
                *k = Some((no, r));
            }
            ctx.request_repaint();
        });
    }

    /// Pasang gambar yang selesai dibuka.
    fn terima_muatan(&mut self, ctx: &egui::Context, toko: &Toko, data: &Path) {
        if !self.memuat {
            return;
        }
        let Some((no, r)) = self.muatan.lock().unwrap().take() else { return };
        if no != self.muat_no {
            return;
        }
        self.memuat = false;
        match r {
            Ok(Muatan::Satu { p, m, prev, dua, acuan }) => {
                self.sumber_prev = Some(prev);
                self.tex_mentahan = None;
                self.sumber_besar = Default::default();
                self.zoom = 1.0;
                self.geser = Vec2::ZERO;
                self.acuan = [None, None];
                self.tex_acuan = [None, None];
                // pencocokan gambar sebelumnya (kalau masih jalan) tidak boleh mengubah gambar ini
                self.peta = Default::default();
                self.peta_log = Default::default();
                self.peta_jalan = false;
                self.peta_terakhir = None;
                // mockup DEPAN / BELAKANG di folder yang sama ikut terpasang
                for f in p.parent().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path()) {
                    if f == p || !alat::adalah_gambar(&f) {
                        continue;
                    }
                    if let Some(i) = jenis_mockup(&f) {
                        self.acuan[i].get_or_insert(f);
                    }
                }
                for (a, lama) in self.acuan.iter_mut().zip(acuan) {
                    if a.is_none() {
                        *a = lama;
                    }
                }
                self.atur = self.muat_atur(data, toko, &m.nama);
                self.logo = logo::baca(&file_logo(&toko.folder_hasil(data), &m.nama));
                #[cfg(debug_assertions)]
                if let Ok(p) = std::env::var("IVY_LOGO") {
                    self.logo = logo::baca(Path::new(&p));
                }
                (self.logo_pilih, self.logo_seret) = (None, None);
                self.mentahan = Some(Arc::new(m));
                self.mentahan2 = None;
                self.sumber_prev2 = None;
                self.sumber_besar2 = Default::default();
                self.jalur = Some(p);
                self.kotor = true;
                self.galat.clear();
                self.buka_sejak = ctx.input(|i| i.time);
                match dua {
                    Some(Ok((m2, prev2))) => self.pasang_mentahan2(m2, prev2),
                    Some(Err(e)) => self.galat = format!("Mentahan 2: {e:#}"),
                    None => {}
                }
            }
            Ok(Muatan::Dua(m, prev)) => self.pasang_mentahan2(m, prev),
            Err(e) => {
                lapor::error(format!("Buka mentahan gagal: {e:#}"));
                self.galat = format!("{e:#}");
            }
        }
    }

    /// Pasang mentahan 2. Kalau belum ada panel yang memakainya, panel belakang otomatis memakai mentahan 2.
    fn pasang_mentahan2(&mut self, m: Mentahan, prev: Sumber) {
        self.sumber_prev2 = Some(prev);
        self.sumber_besar2 = Default::default();
        self.mentahan2 = Some(Arc::new(m));
        let dipakai = self.atur.values().any(|ap| ap.values().any(|a| a.sumber == 1));
        if !dipakai {
            let semua = self.atur.entry(SEMUA.to_string()).or_default();
            for n in ["<BELAKANG>", "<BELAKANG_ATAS>"] {
                semua.entry(n.to_string()).or_default().sumber = 1;
            }
        }
        self.kotor = true;
    }

    fn render_pratinjau(&mut self, ctx: &egui::Context, data: &Path, toko: &Toko) {
        self.kotor = false;
        self.versi += 1;
        // PC lambat: selagi diseret pakai pratinjau lebih kasar supaya tetap mengikuti tangan;
        // begitu dilepas, versi tajamnya menyusul sendiri
        let dpi = if self.lama_lukis > 0.04 && ctx.input(|i| i.pointer.any_down()) { 10.0 } else { DPI_PRATINJAU };
        self.dpi_tekstur = dpi;
        self.diubah_pada = ctx.input(|i| i.time);
        let mulai = std::time::Instant::now();
        let (Some(m), Some(_)) = (&self.mentahan, &self.sumber_prev) else { return };
        let nama = m.nama.clone();
        let size = self.size.clone();
        let siap = (|| -> anyhow::Result<_> {
            let set = self.set_layar(data);
            let pola = self.pola(data, &set, &size)?;
            let config = baca_config(data, toko)?;
            let (cfg, acuan) = layout::siapkan_set(data, &set, &toko.set_pola, &config, &pola, &size)?;
            let acuan = match acuan { Some((s, u)) => Some(self.pola(data, &s, &u)?), None => None };
            Ok((pola, cfg, acuan))
        })();
        let logo = self.rak_logo.siap(ctx, &self.logo);
        let hasil = (|| -> anyhow::Result<(Susunan, Vec<u8>)> {
            let (pola, cfg, acuan) = siap?;
            let atur = atur_efektif(&self.atur, &size);
            let kode = format!("{nama} - {size}");
            let src = self.sumber_prev.as_ref().unwrap();
            let src2 = self.sumber_prev2.as_ref();
            let sus = layout::susun(&layout::Masukan {
                pola: &pola,
                cfg: &cfg,
                atur: &atur,
                src_w: src.w,
                src_h: src.h,
                dpi,
                kode: &kode,
                acuan: acuan.as_deref(),
            })?;
            let sus = if !self.tampil_cetak { layout::tata_editorial(&sus) } else { sus };
            let buf = layout::render_utuh(&Pelukis {
                sus: &sus,
                src,
                src2,
                tinta: layout::TINTA_RGB,
                tepi: isi_tepi(toko),
                kubik: false,
                logo: &logo,
            });
            Ok((sus, buf))
        })();
        match hasil {
            Ok((sus, buf)) => {
                self.pasang_tekstur(ctx, &sus, &buf);
                self.lama_lukis = mulai.elapsed().as_secs_f64() * (DPI_PRATINJAU / dpi).powi(2);
                self.sus = Some(sus);
                self.galat.clear();
            }
            Err(e) => {
                self.sus = None;
                if self.galat != e.to_string() {
                    lapor::error(format!("Pratinjau layout gagal: {e:#}"));
                }
                self.galat = e.to_string();
            }
        }
    }

    fn pasang_tekstur(&mut self, ctx: &egui::Context, sus: &Susunan, buf: &[u8]) {
        let img = egui::ColorImage::from_rgba_unmultiplied([sus.cw, sus.ch], buf);
        let opsi = egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear));
        match &mut self.tex {
            Some(t) => t.set(img, opsi),
            None => self.tex = Some(ctx.load_texture("pratinjau", img, opsi)),
        }
    }

    /// Render ulang pratinjau setajam layar di latar (tidak membuat aplikasi tersendat).
    fn minta_tajam(&mut self, ctx: &egui::Context, data: &Path, toko: &Toko, dpi: f64) {
        let Some(m) = self.mentahan.clone() else { return };
        let size = self.size.clone();
        let siap = (|| -> anyhow::Result<_> {
            let set = self.set_layar(data);
            let pola = self.pola(data, &set, &size)?;
            let config = baca_config(data, toko)?;
            let (cfg, acuan) = layout::siapkan_set(data, &set, &toko.set_pola, &config, &pola, &size)?;
            let acuan = match acuan { Some((s, u)) => Some(self.pola(data, &s, &u)?), None => None };
            Ok((pola, cfg, acuan))
        })();
        let Ok((pola, cfg, acuan)) = siap else { return };
        let atur = atur_efektif(&self.atur, &size);
        let kode = format!("{} - {size}", m.nama);
        let tepi = isi_tepi(toko);
        let versi = self.versi;
        let editorial = !self.tampil_cetak;
        let keluar = self.tajam.clone();
        let cache = self.sumber_besar.clone();
        let cache2 = self.sumber_besar2.clone();
        let m2 = self.mentahan2.clone();
        let logo = self.rak_logo.siap(ctx, &self.logo);
        let ctx = ctx.clone();
        self.tajam_jalan = true;
        std::thread::spawn(move || {
            let src = {
                let mut c = cache.lock().unwrap();
                c.get_or_insert_with(|| Arc::new(m.sumber_rgba(3200))).clone()
            };
            let src2: Option<Arc<layout::Sumber>> = m2.map(|m2| {
                let mut c = cache2.lock().unwrap();
                c.get_or_insert_with(|| Arc::new(m2.sumber_rgba(3200))).clone()
            });

            let hasil = layout::susun(&layout::Masukan {
                pola: &pola,
                cfg: &cfg,
                atur: &atur,
                src_w: src.w,
                src_h: src.h,
                dpi,
                kode: &kode,
                acuan: acuan.as_deref(),
            });
            if let Ok(sus) = hasil {
                let sus = if editorial { layout::tata_editorial(&sus) } else { sus };
                let buf = layout::render_utuh(&Pelukis { sus: &sus, src: &src, src2: src2.as_deref(), tinta: layout::TINTA_RGB, tepi, kubik: false, logo: &logo });
                *keluar.lock().unwrap() = Some((versi, Some((sus, buf)), dpi));
            } else {
                *keluar.lock().unwrap() = Some((versi, None, dpi));
            }
            ctx.request_repaint();
        });
    }

    /// Petakan setelan panel dari mockup acuan (di latar).
    fn mulai_peta(&mut self, ctx: &egui::Context, data: &Path, toko: &Toko) {
        let Some(m) = self.mentahan.clone() else { return };
        let (data, toko, set) = (data.to_path_buf(), toko.clone(), self.set.clone());
        let acuan = self.acuan.clone();
        let dasar = self.atur.clone();
        let (keluar, log) = (self.peta.clone(), self.peta_log.clone());
        log.lock().unwrap().clear();
        self.peta_jalan = true;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let tulis = |t: String| {
                log.lock().unwrap().push(t);
                ctx.request_repaint();
            };
            let r = atur_dari_acuan(&data, &toko, &set, &m, acuan[0].as_deref(), acuan[1].as_deref(), dasar, &tulis).map_err(|e| e.to_string());
            *keluar.lock().unwrap() = Some(r);
            ctx.request_repaint();
        });
    }

    fn tampil(&mut self, ui: &mut egui::Ui, data: &Path, toko: &Toko) {
        let semua_set = data::set_pola_tersedia(data);
        if !semua_set.contains(&self.set) {
            self.set = if semua_set.contains(&toko.set_pola) { toko.set_pola.clone() } else { data::SET_BAWAAN.to_string() };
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

        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Layout)), "Layout pola", "Mesin tanpa Corel. Atur posisi motif di satu ukuran, ukuran lain ikut. Klik panel di pratinjau lalu seret untuk menggeser motifnya. Gambar juga bisa diseret dari Explorer ke halaman ini.");
        // seret gambar dari Explorer ke halaman ini
        let jatuh: Vec<PathBuf> = ui.ctx().input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        let mut mentah_baru = None;
        for p in jatuh.into_iter().chain(gambar_uji()).filter(|p| alat::adalah_gambar(p)) {
            match jenis_mockup(&p) {
                Some(i) => {
                    self.acuan[i] = Some(p);
                    self.tex_acuan[i] = None;
                }
                None => mentah_baru = Some(p),
            }
        }
        if let Some(p) = mentah_baru {
            let simpan = self.acuan.clone();
            self.buka(ui.ctx(), p, simpan);
        }
        self.terima_muatan(&ui.ctx().clone(), toko, data);
        if ukuran.is_empty() {
            tema::label_latar(ui, RichText::new(format!("Set pola '{}' tidak punya file ukuran di {}", self.set, folder_pola.display())).color(tema::merah()));
            return;
        }
        let ctx = ui.ctx().clone();
        if self.logo_nomor != self.rak_logo.nomor() {
            self.logo_nomor = self.rak_logo.nomor();
            self.kotor = true;
        }
        if self.kotor {
            self.render_pratinjau(&ctx, data, toko);
        }

        // tiga kolom: gambar & set (kiri), pratinjau (tengah), setelan (kanan, bisa di-scroll)
        let area = egui::Rect::from_min_max(ui.cursor().min, ui.max_rect().max);
        let g = tema::GESER as f32;
        let (lebar_kiri, lebar_kanan) = lebar_kolom(area.width(), 330.0);
        let kanan = egui::Rect::from_min_max(egui::pos2(area.max.x - lebar_kanan, area.min.y), egui::pos2(area.max.x - g, area.max.y - g));
        let kolom_kiri = egui::Rect::from_min_max(area.min, egui::pos2(area.min.x + lebar_kiri - g, area.max.y - g));
        let kiri = egui::Rect::from_min_max(egui::pos2(kolom_kiri.max.x + g + 18.0, area.min.y), egui::pos2(kanan.min.x - 18.0, area.max.y));
        ui.scope_builder(egui::UiBuilder::new().id_salt("layout-kiri").max_rect(kolom_kiri), |ui| self.kolom_kiri(ui, data, toko, &semua_set, kolom_kiri));
        {
            let p = ui.painter();
            tema::panel(&p, kanan);
        }
        let dalam_kanan = egui::Rect::from_min_max(kanan.min + Vec2::splat(16.0), kanan.max - Vec2::new(6.0, 10.0));
        ui.scope_builder(egui::UiBuilder::new().id_salt("layout-kanan").max_rect(dalam_kanan), |ui| {
            let _alas = tema::Alas::panel(ui);
            egui::ScrollArea::vertical().id_salt("kolom-kanan-layout").auto_shrink([false, false]).max_height(dalam_kanan.height()).show(ui, |ui| {
                ui.set_width(dalam_kanan.width() - 14.0);
                let sebelum = self.atur.clone();
                self.panel_kanan(ui, data, toko, &ukuran);
                if self.depan_bareng() && self.atur != sebelum {
                    samakan_depan(&mut self.atur, &sebelum);
                    self.kotor = true;
                }
                ui.add_space(10.0);
            });
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(kiri), |ui| {

            if !self.galat.is_empty() {
                ui.colored_label(tema::merah(), &self.galat);
            }
            let (Some(tex), Some(sus)) = (&self.tex, &self.sus) else {
                ui.add_space(12.0);
                let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width() - 8.0, (ui.available_height() - 8.0).max(200.0)), Sense::hover());
                let p = ui.painter();
                kulit::panel_putih();
                tema::panel(p, r);
                let ubin = egui::Rect::from_center_size(r.center() - Vec2::new(0.0, 50.0), Vec2::splat(72.0));
                if kulit::ada("panel").is_none() {
                    p.rect_filled(ubin.translate(Vec2::splat(5.0)), 1.0, tema::bayang());
                }
                tema::ubin_ikon(p, ubin, tema::Ikon::Kaos, tema::stabilo());
                p.text(r.center() + Vec2::new(0.0, 20.0), egui::Align2::CENTER_CENTER, tema::kap("Belum ada gambar"), tema::f_judul(if kulit::ada("panel").is_some() { 25.0 } else { 26.0 }), tema::hitam());
                let mut job = egui::text::LayoutJob::simple("Pilih gambar di kolom kiri, atau seret file gambar ke sini.".into(), egui::FontId::proportional(14.0), tema::redup_panel(), (r.width() - if kulit::ada("panel").is_some() { 32.0 } else { 4.0 }).max(80.0));
                job.halign = egui::Align::Center;
                let g = p.layout_job(job);
                p.galley(r.center() + Vec2::new(0.0, 41.0), g, tema::redup_panel());
                return;
            };
            let ctx2 = ui.ctx().clone();
            let now = ctx2.input(|i| i.time);
            let dt = ctx2.input(|i| i.stable_dt).min(0.05);
            let area = ui.available_rect_before_wrap();
            let pas = ((area.width() - 8.0) / sus.cw as f32).min((area.height() - 60.0) / sus.ch as f32).max(0.01);
            let resp = ui.interact(area, ui.id().with("kanvas"), Sense::click_and_drag());

            // zoom: roda mouse / cubit, berpusat di kursor
            let mut faktor = 1.0f32;
            if resp.hovered() {
                let (gulir, cubit) = ctx2.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
                faktor = (gulir * 0.0025).exp() * cubit;
            }
            let pusat = area.center() - Vec2::new(0.0, 26.0);
            let zoom_ke = |z_baru: f32, titik: egui::Pos2, zoom: &mut f32, geser: &mut Vec2| {
                let z_baru = z_baru.clamp(0.4, 12.0);
                let k = (titik - pusat - *geser) / *zoom;
                *geser = titik - pusat - k * z_baru;
                *zoom = z_baru;
            };
            if (faktor - 1.0).abs() > 1e-4 {
                let titik = resp.hover_pos().unwrap_or(pusat);
                zoom_ke(self.zoom * faktor, titik, &mut self.zoom, &mut self.geser);
            }
            if resp.double_clicked() {
                self.zoom = 1.0;
                self.geser = Vec2::ZERO;
            }
            // animasi halus menuju sasaran
            let k = 1.0 - (-dt * 16.0).exp();
            self.zoom_tampil += (self.zoom - self.zoom_tampil) * k;
            self.geser_tampil += (self.geser - self.geser_tampil) * k;
            if (self.zoom - self.zoom_tampil).abs() > 1e-3 || (self.geser - self.geser_tampil).length() > 0.3 {
                ctx2.request_repaint();
            } else {
                self.zoom_tampil = self.zoom;
                self.geser_tampil = self.geser;
            }
            let s = pas * self.zoom_tampil;
            let size = Vec2::new(sus.cw as f32 * s, sus.ch as f32 * s);
            let rect = egui::Rect::from_center_size(pusat + self.geser_tampil, size);
            let ke_layar = |p: (f64, f64)| rect.min + Vec2::new(p.0 as f32 * s, p.1 as f32 * s);
            let ke_kanvas = |p: egui::Pos2| (((p.x - rect.min.x) / s) as f64, ((p.y - rect.min.y) / s) as f64);

            let kanvas_p = ui.painter_at(area);
            let muncul = mulus(((now - self.buka_sejak) / 0.45) as f32);
            if muncul < 1.0 {
                ctx2.request_repaint();
            }
            kanvas_p.add(tema::bayangan(6).as_shape(rect, 0.0));
            kanvas_p.image(tex.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE.gamma_multiply(muncul.max(0.05)));
            kanvas_p.rect_stroke(rect, 0.0, Stroke::new(1.5, tema::hitam()), egui::StrokeKind::Outside);

            // logo di kanvas: (nomor logo, nomor potongan, peta kanvas -> logo)
            let letak: Vec<(usize, usize, layout::Affine)> = self
                .logo
                .iter()
                .enumerate()
                .filter_map(|(i, l)| Some((i, l, self.rak_logo.ambil(&ctx2, &l.berkas)?.ok()?.aspek())))
                .flat_map(|(i, l, a)| sus.tempel.iter().enumerate().filter(|(_, t)| t.panel_logo == l.panel).map(move |(k, t)| (i, k, logo::peta(l, t, a))))
                .collect();
            let kena_logo = |pos: egui::Pos2| {
                let (x, y) = ke_kanvas(pos);
                letak.iter().rev().find(|(_, k, m)| {
                    let (u, v) = m.apply(x, y);
                    (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) && di_dalam(&sus.tempel[*k].poly, x, y)
                }).map(|(i, k, _)| (*i, *k))
            };
            let terpilih = self.logo_pilih;
            // pegangan di sudut kanan bawah logo terpilih = ubah ukuran
            let kena_pegangan = |pos: egui::Pos2| {
                letak.iter().find(|(i, _, m)| terpilih == Some(*i) && ke_layar(logo::sudut(m)[2]).distance(pos) < 14.0).map(|(i, k, _)| (*i, *k))
            };

            // seret: di atas logo = geser logo; di atas panel = geser motif; di luar panel / tombol kanan / tengah = geser kanvas
            if resp.drag_started() {
                self.seret_kanvas = !ctx2.input(|i| i.pointer.primary_down()) || ctx2.input(|i| i.key_down(egui::Key::Space));
                self.logo_seret = None;
                if let (false, Some(pos)) = (self.seret_kanvas, ctx2.input(|i| i.pointer.press_origin())) {
                    let (ukur, biasa) = (kena_pegangan(pos), kena_logo(pos));
                    if let Some((i, k)) = ukur.or(biasa) {
                        self.logo_pilih = Some(i);
                        let c = letak.iter().find(|(j, q, _)| *j == i && *q == k).map(|(_, _, m)| m.inv().apply(0.5, 0.5)).unwrap_or_default();
                        let (x, y) = ke_kanvas(pos);
                        let pegang = if ukur.is_some() { (self.logo[i].lebar * sus.ppc / (x - c.0).hypot(y - c.1).max(1e-3), 0.0) } else { ((c.0 - x) / sus.ppc, (c.1 - y) / sus.ppc) };
                        self.logo_seret = Some((k, ukur.is_some(), pegang));
                    }
                }
                if let (None, Some(pos)) = (self.logo_seret, resp.interact_pointer_pos()) {
                    let (x, y) = ke_kanvas(pos);
                    let kena = sus.tempel.iter().rev().find(|t| di_dalam(&t.poly, x, y)).map(|t| t.nama.clone());
                    if kena.is_none() {
                        self.seret_kanvas = true;
                    } else if !self.seret_kanvas {
                        self.panel = kena;
                    }
                }
            }
            if resp.clicked() {
                let pilih = resp.interact_pointer_pos().and_then(|p| kena_logo(p));
                self.logo_pilih = pilih.map(|p| p.0);
                if let (None, Some(pos)) = (pilih, resp.interact_pointer_pos()) {
                    let (x, y) = ke_kanvas(pos);
                    self.panel = sus.tempel.iter().rev().find(|t| di_dalam(&t.poly, x, y)).map(|t| t.nama.clone());
                }
            }
            if resp.dragged() {
                let d = resp.drag_delta();
                if self.seret_kanvas {
                    self.geser += d;
                    self.geser_tampil += d;
                } else if let Some((k, ukur, pegang)) = self.logo_seret {
                    let isi = self.logo_pilih.and_then(|i| letak.iter().find(|(j, q, _)| *j == i && *q == k));
                    if let (Some((i, _, m)), Some(pos)) = (isi, resp.interact_pointer_pos()) {
                        let l = &mut self.logo[*i];
                        let c = m.inv().apply(0.5, 0.5);
                        // selalu dari posisi kursor, bukan jumlah geseran: menabrak batas tidak membuatnya meleset
                        let (x, y) = ke_kanvas(pos);
                        if ukur {
                            l.lebar = (pegang.0 * (x - c.0).hypot(y - c.1) / sus.ppc).clamp(0.5, 150.0);
                        } else {
                            // pindah panel begitu kursornya masuk ke panel lain
                            let tuju = sus.tempel.iter().rposition(|t| di_dalam(&t.poly, x, y)).unwrap_or(k);
                            let t = &sus.tempel[tuju];
                            let (px, py) = t.tegak.apply(x + pegang.0 * sus.ppc, y + pegang.1 * sus.ppc);
                            (l.x, l.y) = ((px / t.luas.0).clamp(-0.5, 0.5), (py / t.luas.1).clamp(-0.5, 0.5));
                            l.panel = t.panel_logo.clone();
                            self.logo_seret = Some((tuju, false, pegang));
                        }
                        self.kotor = true;
                        ctx2.request_repaint();
                    }
                } else if let Some(nama) = self.panel.clone() {
                    let mut sasaran = vec![nama.clone()];
                    if self.depan_bareng() && (nama == "<DEPAN_KANAN>" || nama == "<DEPAN_KIRI>") {
                        let lain = if nama == "<DEPAN_KANAN>" { "<DEPAN_KIRI>" } else { "<DEPAN_KANAN>" };
                        if sus.tempel.iter().any(|t| t.nama == lain) {
                            sasaran.push(lain.to_string());
                        }
                    }
                    let kunci = self.kunci();
                    // geseran di layar -> arah ukuran acuan (panel bisa diputar di ukuran ini). Dihitung dari panel
                    // yang dipegang: di susunan cetak pasangannya bisa terpasang dengan putaran lain
                    let tp = sus.tempel.iter().find(|t| t.nama == nama);
                    let rel = tp.map(|t| t.putar_acuan).unwrap_or(0.0).to_radians();
                    // layar editorial ditegakkan: kembalikan ke arah kanvas asli (q^T)
                    let q = tp.map(|t| t.tampil).unwrap_or([1.0, 0.0, 0.0, 1.0]);
                    let (lx, ly) = ((d.x / s) as f64, (d.y / s) as f64);
                    let (lx, ly) = (q[0] * lx + q[2] * ly, q[1] * lx + q[3] * ly);
                    let (gx, gy) = (lx / sus.ppc, -ly / sus.ppc);
                    for nama in &sasaran {
                        let awal = atur_efektif(&self.atur, &self.size).get(nama).copied().unwrap_or_default();
                        let a = self.atur.entry(kunci.clone()).or_default().entry(nama.clone()).or_insert(awal);
                        a.dx += rel.cos() * gx + rel.sin() * gy;
                        a.dy += -rel.sin() * gx + rel.cos() * gy;
                    }
                    self.kotor = true;
                    ctx2.request_repaint();
                }
            }
            if resp.dragged() && self.seret_kanvas {
                ctx2.set_cursor_icon(egui::CursorIcon::Grabbing);
            }
            // garis tepi panel terpilih
            for t in &sus.tempel {
                let depan = |n: &str| n == "<DEPAN_KANAN>" || n == "<DEPAN_KIRI>";
                let aktif = self.panel.as_deref().is_some_and(|n| n == t.nama || self.depan_bareng() && depan(n) && depan(&t.nama));
                let diatur = atur_efektif(&self.atur, &self.size).contains_key(&t.nama);
                if !aktif && !diatur {
                    continue;
                }
                let warna = if aktif { tema::ungu() } else { tema::magenta_garis() };
                for sub in &t.poly {
                    let pts = tepi_rapi(sub.iter().map(|p| ke_layar(*p)));
                    kanvas_p.add(egui::Shape::closed_line(pts, Stroke::new(if aktif { 2.5 } else { 1.5 }, warna)));
                }
            }
            // bingkai logo terpilih + pegangan ukurannya
            for (_, _, m) in letak.iter().filter(|(i, _, _)| self.logo_pilih == Some(*i)) {
                let p = logo::sudut(m).map(&ke_layar);
                kanvas_p.add(egui::Shape::closed_line(p.to_vec(), Stroke::new(3.5, Color32::WHITE)));
                kanvas_p.add(egui::Shape::closed_line(p.to_vec(), Stroke::new(1.5, tema::ungu())));
                kanvas_p.circle(p[2], 7.0, Color32::WHITE, Stroke::new(2.5, tema::ungu()));
            }
            let di_logo = resp.hover_pos().filter(|_| !resp.dragged()).and_then(|p| kena_pegangan(p).map(|_| true).or(kena_logo(p).map(|_| false)));
            if let Some(ukur) = di_logo {
                ctx2.set_cursor_icon(if ukur { egui::CursorIcon::ResizeNwSe } else { egui::CursorIcon::Move });
            } else if let Some(pos) = resp.hover_pos() {
                let (x, y) = ke_kanvas(pos);
                if let Some(t) = sus.tempel.iter().rev().find(|t| di_dalam(&t.poly, x, y)) {
                    if !resp.dragged() {
                        ctx2.set_cursor_icon(egui::CursorIcon::Grab);
                    }
                    let nama = t.nama.clone();
                    resp.clone().on_hover_text(nama_panel(&nama));
                }
            }

            // bilah zoom mengambang di bawah
            let bilah = egui::Rect::from_center_size(egui::pos2(area.center().x, area.bottom() - 24.0), Vec2::new(300f32.min(area.width() - 10.0), 40.0));
            let pb = ui.painter().clone();
            kulit::panel_putih();
            tema::panel(&pb, bilah);
            let tombol_bilah = |ui: &mut egui::Ui, r: egui::Rect, teks: &str, id: &str| -> bool {
                let rr = ui.interact(r, ui.id().with(id), Sense::click());
                let h = ui.ctx().animate_bool_with_time(rr.id, rr.hovered(), 0.12);
                ui.painter().rect_filled(r.shrink(3.0), 1.0, tema::putih().lerp_to_gamma(tema::stabilo(), h));
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, teks, tema::f_tebal(15.0), tema::hitam());
                if rr.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                rr.clicked()
            };
            let w = 46.0;
            let r1 = egui::Rect::from_min_size(bilah.min, Vec2::new(w, 40.0));
            let r3 = egui::Rect::from_min_size(bilah.min + Vec2::new(bilah.width() - 2.0 * w - 30.0, 0.0), Vec2::new(w, 40.0));
            let r2 = egui::Rect::from_min_max(egui::pos2(r1.max.x, bilah.min.y), egui::pos2(r3.min.x, bilah.max.y));
            let r4 = egui::Rect::from_min_max(egui::pos2(r3.max.x, bilah.min.y), bilah.max);
            if tombol_bilah(ui, r1, "−", "z-") {
                zoom_ke(self.zoom / 1.4, pusat, &mut self.zoom, &mut self.geser);
            }
            if tombol_bilah(ui, r2, &format!("{:.0}%", self.zoom_tampil * 100.0), "z0") {
                self.zoom = 1.0;
                self.geser = Vec2::ZERO;
            }
            if tombol_bilah(ui, r3, "+", "z+") {
                zoom_ke(self.zoom * 1.4, pusat, &mut self.zoom, &mut self.geser);
            }
            if tombol_bilah(ui, r4, "PAS", "zp") {
                self.zoom = 1.0;
                self.geser = Vec2::ZERO;
            }
            for x in [r1.max.x, r3.min.x, r3.max.x] {
                pb.line_segment([egui::pos2(x, bilah.min.y + 8.0), egui::pos2(x, bilah.max.y - 8.0)], Stroke::new(1.5, tema::hitam()));
            }

            // butuh render lebih tajam? (px layar per cm kain)
            let ppp = ctx2.pixels_per_point() as f64;
            let dpi_layar = s as f64 * ppp * sus.ppc * 2.54;
            let dpi_mau = dpi_layar.clamp(DPI_PRATINJAU, 72.0);
            let tenang = !resp.dragged() && (self.zoom - self.zoom_tampil).abs() < 0.01 && now - self.diubah_pada > 0.25;
            self.tajam_target = Some((dpi_mau, tenang));
        });

        // hasil render tajam masuk
        let masuk = self.tajam.lock().unwrap().take();
        if let Some((v, hasil, dpi)) = masuk {
            self.tajam_jalan = false;
            if v == self.versi {
                if let Some((sus, buf)) = hasil {
                    self.pasang_tekstur(&ctx, &sus, &buf);
                    self.sus = Some(sus);
                    self.dpi_tekstur = dpi;
                }
            }
        }
        if let Some((mau, tenang)) = self.tajam_target.take() {
            if tenang && !self.tajam_jalan && !self.kotor && mau > self.dpi_tekstur * 1.2 + 1.0 {
                // bulatkan supaya tidak render ulang terus untuk selisih kecil
                let dpi = (mau / 6.0).ceil() * 6.0;
                self.minta_tajam(&ctx, data, toko, dpi.min(72.0));
            } else if !tenang && mau > self.dpi_tekstur * 1.2 + 1.0 {
                ctx.request_repaint_after(std::time::Duration::from_millis(120));
            }
        }
        if self.tajam_jalan {
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }
    }

    fn kolom_kiri(&mut self, ui: &mut egui::Ui, data: &Path, toko: &Toko, semua_set: &[String], area: egui::Rect) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let p = ui.painter().clone();
        tema::panel(&p, area);
        let dalam = area.shrink(14.0);
        ui.scope_builder(egui::UiBuilder::new().max_rect(dalam), |ui| {
            let _alas = tema::Alas::panel(ui);
          egui::ScrollArea::vertical().id_salt("kolom-kiri-layout").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(dalam.width() - 10.0);
            let dalam = egui::Rect::from_min_size(dalam.min, Vec2::new(dalam.width() - 10.0, dalam.height()));
            tema::sub(ui, "Gambar mentahan");
            ui.add_space(4.0);
            // ubin gambar: klik untuk memilih, berkedip stabilo saat file diseret di atas halaman
            let tinggi = (dalam.width() * 0.85).min(dalam.height() * 0.34).max(120.0);
            let (r, resp) = ui.allocate_exact_size(Vec2::new(dalam.width(), tinggi), Sense::click());
            let melayang = ctx.input(|i| !i.raw.hovered_files.is_empty());
            let h = ctx.animate_bool_with_time(resp.id, resp.hovered() || melayang, 0.18);
            let pp = ui.painter();
            let kosong = self.mentahan.is_none();
            let k_foto = kulit::ada("foto");
            if k_foto.is_none() || !kosong {
                bingkai_foto(pp, r, tema::lunak().lerp_to_gamma(tema::stabilo(), h * if melayang { 1.0 } else { 0.35 }));
            }
            if self.tex_mentahan.is_none() {
                if let Some(sp) = &self.sumber_prev {
                    // gambar kecil saja: cukup untuk kolom ini
                    let skala = (360.0 / sp.w.max(sp.h) as f32).min(1.0);
                    let (tw, th) = ((sp.w as f32 * skala).max(1.0) as u32, (sp.h as f32 * skala).max(1.0) as u32);
                    if let Some(img) = image::RgbaImage::from_raw(sp.w as u32, sp.h as u32, sp.px.clone()) {
                        let kecil = image::imageops::thumbnail(&img, tw, th);
                        let ci = egui::ColorImage::from_rgba_unmultiplied([tw as usize, th as usize], kecil.as_raw());
                        self.tex_mentahan = Some(ctx.load_texture("mentahan-kecil", ci, egui::TextureOptions::LINEAR));
                    }
                }
            }
            match (&self.tex_mentahan, &self.mentahan) {
                (Some(t), Some(_)) => {
                    let ts = t.resolution_vec2();
                    let s = ((r.width() - 16.0) / ts.x).min((r.height() - 16.0) / ts.y);
                    let m = mulus(((now - self.buka_sejak) / 0.4) as f32);
                    let ukur = ts * s * (0.92 + 0.08 * m);
                    let kotak = egui::Rect::from_center_size(r.center(), ukur);
                    pp.image(t.id(), kotak, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE.gamma_multiply(m));
                    pp.rect_stroke(kotak, 0.0, Stroke::new(1.5, tema::hitam()), egui::StrokeKind::Outside);
                    if h > 0.01 {
                        let lab = egui::Rect::from_center_size(r.center_bottom() - Vec2::new(0.0, 22.0), Vec2::new(128.0, 26.0));
                        pp.rect(lab, 1.0, tema::hitam().gamma_multiply(h), Stroke::NONE, egui::StrokeKind::Inside);
                        pp.text(lab.center(), egui::Align2::CENTER_CENTER, "GANTI GAMBAR", tema::f_tebal(11.0), tema::stabilo().gamma_multiply(h));
                    }
                    if m < 1.0 {
                        ctx.request_repaint();
                    }
                }
                _ if k_foto.is_some() => tema_kulit::foto(ui, k_foto.as_ref().unwrap(), r, &resp, melayang, "Pilih gambar", "klik, atau seret file ke sini"),
                _ => {
                    let naik = (now as f32 * 2.4).sin() * 3.0 * h;
                    let ubin = egui::Rect::from_center_size(r.center() - Vec2::new(0.0, 22.0 + naik), Vec2::splat(54.0));
                    if kulit::ada("panel").is_none() {
                        pp.rect_filled(ubin.translate(Vec2::splat(4.0)), 1.0, tema::bayang());
                    }
                    tema::ubin_ikon(pp, ubin, tema::Ikon::Kaos, tema::stabilo());
                    pp.text(r.center() + Vec2::new(0.0, 28.0), egui::Align2::CENTER_CENTER, "PILIH GAMBAR", tema::f_judul(20.0), tema::hitam());
                    pp.text(r.center() + Vec2::new(0.0, 50.0), egui::Align2::CENTER_CENTER, "klik, atau seret file ke sini", egui::FontId::proportional(12.5), tema::redup_panel());
                    if h > 0.0 {
                        ctx.request_repaint();
                    }
                }
            }
            if self.memuat {
                pita_sibuk(&ctx, &ui.painter().clone(), egui::Rect::from_min_max(egui::pos2(r.min.x, r.max.y - 34.0), r.max), "MEMBUKA GAMBAR…");
            }
            if resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                if let Some(p) = pilih_gambar(false).into_iter().next() {
                    self.buka(&ctx, p, [None, None]);
                }
            }
            ui.add_space(6.0);
            if let Some(m) = &self.mentahan {
                // nama panjang dipotong satu baris; lengkapnya saat kursor diarahkan
                let lebar = ui.available_width();
                let mut teks = m.nama.clone();
                let font = tema::f_kode(19.0);
                while teks.chars().count() > 4 && ui.painter().layout_no_wrap(teks.clone() + "…", font.clone(), tema::hitam()).size().x > lebar {
                    teks.pop();
                }
                if teks != m.nama {
                    teks.push('…');
                }
                ui.add(egui::Label::new(RichText::new(teks).font(font).color(tema::hitam())).sense(Sense::hover())).on_hover_text(self.jalur.as_ref().map(|j| j.display().to_string()).unwrap_or_default());
                tema::lencana(ui, &format!("{} x {} px", m.w, m.h), tema::ungu_muda());
            } else {
                ui.label(RichText::new("Kode diambil dari nama file.").color(tema::redup()));
            }
            ui.add_space(12.0);

            // ---------- mentahan 2
            ui.horizontal(|ui| {
                tema::sub(ui, "Mentahan 2");
                tema::info(ui, "Tidak wajib. Untuk motif belakang yang beda dari depan. Panel belakang otomatis memakai mentahan 2; panel lain bisa dipindah di setelan panel (Gambar: Mentahan 1 / 2). File \"<nama> 2\" atau \"<nama> bel\" di folder yang sama terpasang sendiri.");
            });
            ui.horizontal(|ui| {
                match &self.mentahan2 {
                    Some(m2) => {
                        tema::lencana(ui, &m2.nama, tema::ungu_muda());
                        if tema::tombol(ui, "Hapus") {
                            self.mentahan2 = None;
                            self.sumber_prev2 = None;
                            *self.sumber_besar2.lock().unwrap() = None;
                            self.kotor = true;
                        }
                    }
                    None => {
                        if tema::tombol(ui, "Pilih mentahan 2") && self.mentahan.is_some() {
                            if let Some(p) = rfd::FileDialog::new().add_filter("Gambar", &["jpg", "jpeg", "png", "tif", "tiff", "webp", "bmp"]).pick_file() {
                                self.muat(&ctx, move || muat_layar(&p).map(|(m, prev)| Muatan::Dua(m, prev)));
                            }
                        }
                    }
                }
            });
            ui.add_space(12.0);

            // ---------- mockup acuan
            ui.horizontal(|ui| {
                tema::sub(ui, "Mockup acuan");
                tema::info(ui, "Tidak wajib. Begitu dipasang, Ivy langsung mencocokkan skala, posisi motif dan cermin belakang dengan foto mockup. Mockup di folder yang sama (nama berisi DEPAN / BELAKANG) terpasang sendiri. Bisa juga diseret ke halaman ini.");
            });
            let lebar_slot = (ui.available_width() - 10.0) / 2.0;
            let mut ganti: Option<usize> = None;
            let mut hapus: Option<usize> = None;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for i in 0..2 {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(lebar_slot, lebar_slot * 1.1), Sense::click());
                    let h = ctx.animate_bool_with_time(resp.id, resp.hovered(), 0.15);
                    let pp = ui.painter();
                    if self.tex_acuan[i].is_none() {
                        if let Some(f) = &self.acuan[i] {
                            if let Ok(img) = crate::layout::buka_gambar(f) {
                                let k = img.thumbnail(240, 240).to_rgba8();
                                let ci = egui::ColorImage::from_rgba_unmultiplied([k.width() as usize, k.height() as usize], k.as_raw());
                                self.tex_acuan[i] = Some(ctx.load_texture(format!("acuan{i}"), ci, egui::TextureOptions::LINEAR));
                            }
                        }
                    }
                    let isi = self.acuan[i].is_some();
                    let latar = if isi { tema::putih() } else { tema::lunak() };
                    let k_foto = kulit::ada("foto_kecil").filter(|_| !isi);
                    if let Some(k) = &k_foto {
                        tema_kulit::foto(ui, k, r, &resp, false, if i == 0 { "Depan" } else { "Belakang" }, "");
                    } else {
                        bingkai_foto(pp, r, latar.lerp_to_gamma(tema::stabilo(), h * 0.5));
                    }
                    let label = if i == 0 { "DEPAN" } else { "BELAKANG" };
                    match &self.tex_acuan[i] {
                        Some(t) if isi => {
                            let ts = t.resolution_vec2();
                            let sk = ((r.width() - 12.0) / ts.x).min((r.height() - 34.0) / ts.y);
                            let kotak = egui::Rect::from_center_size(r.center() - Vec2::new(0.0, 10.0), ts * sk);
                            pp.image(t.id(), kotak, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                        }
                        _ if k_foto.is_some() => {}
                        _ => {
                            pp.text(r.center() - Vec2::new(0.0, 14.0), egui::Align2::CENTER_CENTER, "+", tema::f_judul(34.0), tema::hitam().lerp_to_gamma(tema::ungu(), h));
                        }
                    }
                    let pita = egui::Rect::from_min_max(egui::pos2(r.min.x, r.max.y - 24.0), r.max).shrink(2.0);
                    pp.rect_filled(pita, 0.0, if isi { tema::hitam() } else { Color32::TRANSPARENT });
                    if k_foto.is_none() {
                    pp.text(pita.center(), egui::Align2::CENTER_CENTER, label, tema::f_tebal(11.0), if isi { tema::stabilo() } else { tema::redup_panel() });
                    }
                    if isi && h > 0.05 {
                        let x = egui::Rect::from_min_size(egui::pos2(r.max.x - 24.0, r.min.y + 4.0), Vec2::splat(20.0));
                        let rx = ui.interact(x, resp.id.with("x"), Sense::click());
                        ui.painter().rect(x, 1.0, if rx.hovered() { tema::pink() } else { tema::putih() }, Stroke::new(1.5, tema::hitam()), egui::StrokeKind::Inside);
                        ui.painter().text(x.center(), egui::Align2::CENTER_CENTER, "×", tema::f_tebal(14.0), tema::hitam());
                        if rx.clicked() {
                            hapus = Some(i);
                            continue;
                        }
                    }
                    if resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let resp = resp.on_hover_text(self.acuan[i].as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| format!("Klik untuk memilih mockup {}", label.to_lowercase())));
                    if resp.clicked() {
                        ganti = Some(i);
                    }
                }
            });
            if let Some(i) = hapus {
                self.acuan[i] = None;
                self.tex_acuan[i] = None;
            }
            if let Some(i) = ganti {
                if let Some(p) = pilih_gambar(false).into_iter().next() {
                    self.acuan[i] = Some(p);
                    self.tex_acuan[i] = None;
                }
            }
            ui.add_space(6.0);
            // hasil pemetaan
            let hasil = self.peta.lock().unwrap().take();
            if let Some(r) = hasil {
                self.peta_jalan = false;
                match r {
                    Ok(a) => {
                        self.atur = a;
                        self.kotor = true;
                        self.peta_galat = None;
                    }
                    Err(e) => self.peta_galat = Some(format!("Mockup tidak bisa dipetakan: {e}")),
                }
            }
            // petakan otomatis setiap mentahan / mockup acuan berganti
            let kunci_peta = self.mentahan.as_ref().map(|m| format!("{}|{:?}|{}", m.nama, self.acuan, self.set));
            if self.mentahan.is_some() && self.acuan.iter().any(|a| a.is_some()) && !self.peta_jalan && !self.memuat && kunci_peta != self.peta_terakhir {
                self.peta_terakhir = kunci_peta;
                self.mulai_peta(&ctx, data, toko);
            }
            if self.peta_jalan {
                let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::hover());
                pita_sibuk(&ctx, ui.painter(), r, "MENCOCOKKAN…");
            } else if let Some(e) = self.peta_galat.clone() {
                ui.colored_label(tema::merah(), e);
            }
            ui.add_space(14.0);
            tema::sub(ui, "Set pola");
            let set_lama = self.set.clone();
            pilih_set_tap(ui, &mut self.set, semua_set);
            if self.set != set_lama {
                self.kotor = true;
                if let Some(n) = self.mentahan.as_ref().map(|m| m.nama.clone()) {
                    self.atur = self.muat_atur(data, toko, &n);
                }
            }
            let tampil = self.set_layar(data);
            if tampil != self.set {
                ui.horizontal(|ui| {
                    tema::lencana(ui, "Tampil BIASA", tema::stabilo());
                    tema::info(ui, &format!("Layar memakai pola '{tampil}' supaya mudah dibaca. Hasil ekspor tetap disusun '{}'. Arah motif tiap panel sama.", self.set));
                });
            }
          });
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
        ui.horizontal(|ui| {
            tema::sub(ui, "Tampilan");
            tema::info(ui, "Editorial: panel ditegakkan dan badan depan + belakang dijajarkan rapat supaya motif gampang disamakan. Hasil ekspor tetap susunan cetak.");
        });
        let lama = self.tampil_cetak;
        let r = ui.scope(|ui| tema::pilihan(ui, &mut self.tampil_cetak, &[(false, "Editorial"), (true, "Susunan cetak")]));
        tur::tandai(ui.ctx(), "layout-tampilan", r.response.rect);
        if lama != self.tampil_cetak {
            self.kotor = true;
            self.versi += 1;
            self.zoom = 1.0;
            self.geser = Vec2::ZERO;
        }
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
                let label = nama_panel(n);
                if tema::chip(ui, &label, self.panel.as_deref() == Some(n)) {
                    self.panel = Some(n.clone());
                }
            }
        });
        if self.panel.as_deref().is_some_and(|n| n.starts_with("<DEPAN_K")) && panel_list.iter().filter(|n| n.starts_with("<DEPAN_K")).count() == 2 {
            ui.add_space(8.0);
            if self.tampil_cetak {
                let mut bareng = !self.pisah_depan;
                ui.horizontal(|ui| {
                    tema::centang(ui, &mut bareng, "Depan kanan & kiri bareng");
                    tema::info(ui, "Geser, putar, skala dan cermin berlaku untuk dua sisi depan sekaligus, jadi motifnya tetap menyambung. Hilangkan centangnya untuk mengatur satu sisi saja.");
                });
                self.pisah_depan = !bareng;
            } else {
                ui.label(RichText::new("Depan kanan & kiri bergerak bareng. Mau satu sisi saja? Pindah ke Susunan cetak.").small().color(tema::redup()));
            }
        }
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
            }).small().color(tema::redup()));
            let kunci = if khusus { size.clone() } else { SEMUA.to_string() };
            // warna yang sering muncul di gambar, untuk panel polos
            if let Some(m) = &self.mentahan {
                let id = format!("{}|{}x{}", m.nama, m.w, m.h);
                if self.palet.as_ref().map(|p| &p.0) != Some(&id) {
                    self.palet = Some((id, palet_gambar(m)));
                }
            }
            let palet = self.palet.as_ref().map(|p| p.1.clone()).unwrap_or_default();
            let peta = self.atur.entry(kunci).or_default();
            let mut a = peta.get(&nama).copied().unwrap_or_default();
            let lama = a;
            ui.add_space(6.0);
            egui::Grid::new("atur").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
                tema::label(ui, "Geser kanan (cm)");
                tema::angka(ui, &mut a.dx, 0.1, None, Some(1), "");
                ui.end_row();
                tema::label(ui, "Geser atas (cm)");
                tema::angka(ui, &mut a.dy, 0.1, None, Some(1), "");
                ui.end_row();
                tema::label(ui, "Putar (°)");
                tema::angka(ui, &mut a.putar, 1.0, Some(-360.0..=360.0), None, "");
                ui.end_row();
                tema::label(ui, "Skala");
                tema::angka(ui, &mut a.skala, 0.01, Some(0.2..=5.0), Some(2), "");
                ui.end_row();
            });
            ui.horizontal(|ui| {
                tema::centang(ui, &mut a.balik_h, "Cermin kiri-kanan");
                tema::centang(ui, &mut a.balik_v, "atas-bawah");
            });
            if self.mentahan2.is_some() {
                ui.horizontal(|ui| {
                    tema::label(ui, "Gambar");
                    tema::pilihan(ui, &mut a.sumber, &[(0u8, "Mentahan 1"), (1u8, "Mentahan 2")]);
                });
            }
            tema::centang(ui, &mut a.polos, "Polos (tanpa motif, satu warna)");
            if a.polos {
                ui.add_space(4.0);
                tema::label(ui, "Warna dari gambar");
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    // kotak pertama: warna latar mentahan (otomatis)
                    let (r, rr) = ui.allocate_exact_size(Vec2::new(64.0, 28.0), Sense::click());
                    ui.painter().rect(r, 0.0, tema::putih(), Stroke::new(if a.warna.is_none() { 3.0 } else { 1.5 }, tema::hitam()), egui::StrokeKind::Inside);
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "Latar", tema::f_tebal(12.0), tema::hitam());
                    if rr.on_hover_text("Warna latar mentahan (warna yang paling banyak di gambar)").clicked() {
                        a.warna = None;
                    }
                    for w in &palet {
                        let (r, rr) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                        let dipilih = a.warna == Some(*w);
                        ui.painter().rect(r, 0.0, Color32::from_rgb(w[0], w[1], w[2]), Stroke::new(if dipilih { 3.0 } else { 1.5 }, tema::hitam()), egui::StrokeKind::Inside);
                        if rr.on_hover_text(format!("#{:02X}{:02X}{:02X}", w[0], w[1], w[2])).clicked() {
                            a.warna = Some(*w);
                        }
                    }
                });
                ui.add_space(6.0);
                tema::label(ui, "Pilih sendiri");
                // titik di roda = warna yang benar-benar dipakai, juga saat "Latar" yang terpilih
                let asal = if a.sumber == 1 { self.mentahan2.as_ref().or(self.mentahan.as_ref()) } else { self.mentahan.as_ref() };
                let mut w = a.warna.unwrap_or_else(|| asal.map_or([255; 3], |m| m.latar()));
                if tema::roda_warna(ui, &mut w) {
                    a.warna = Some(w);
                }
            }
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
                    let _ = std::fs::write(file_bawaan(data, &self.set_layar(data)), serde_json::to_string_pretty(&self.atur).unwrap_or_default());
                }
            });
            let _ = ukuran;
        } else {
            ui.label(RichText::new("Klik panel di pratinjau atau pilih di atas untuk mengatur posisinya.").color(tema::redup()));
        }
        if self.mentahan.is_some() || tur::dicari(ui.ctx(), "layout-logo") {
            tema::pemisah(ui);
            let r = ui.scope(|ui| self.kartu_logo(ui));
            tur::tandai_gulir(ui, "layout-logo", r.response.rect);
        }
        if let Some(sus) = &self.sus {
            tema::pemisah(ui);
            // pratinjau memakai gambar yang diperkecil: hitung ulang dari ukuran mentahan asli
            let asli = self.mentahan.as_ref().map(|m| (m.w, m.h)).unwrap_or((sus.src_w, sus.src_h));
            let f = asli.0 as f32 / sus.src_w.max(1) as f32;
            for c in &sus.catatan {
                let c = &if c.starts_with("Gambar ") {
                    c.replacen(&format!("{}x{} px", sus.src_w, sus.src_h), &format!("{}x{} px", asli.0, asli.1), 1)
                } else {
                    c.clone()
                };
                // gambar terlalu kecil untuk cetak? beri saran upscale
                let dpi: Option<f32> = c.split("~").nth(1).and_then(|t| t.split_whitespace().next()).and_then(|n| n.parse::<f32>().ok()).map(|d| d * f);
                let c = &match dpi {
                    Some(d) if c.starts_with("Gambar ") => format!("{} (~{d:.0} DPI efektif)", c.split(" (~").next().unwrap_or(c)),
                    _ => c.clone(),
                };
                if let Some(d) = dpi.filter(|d| *d < 100.0) {
                    tema::kotak_warna(ui, tema::pink(), |ui| {
                        ui.label(RichText::new("GAMBAR KECIL UNTUK CETAK").font(tema::f_tebal(13.0)));
                        ui.label(format!("Ketajamannya sekitar {d:.0} DPI di kain. Perbesar dulu di Upscale (2x sampai 4x) supaya hasil cetak tidak pecah."));
                    });
                }
                let warna = if c.starts_with("Celah") || c.starts_with("Peringatan") { tema::jingga() } else { tema::redup() };
                ui.label(RichText::new(c).small().color(warna));
            }
        }
        tema::pemisah(ui);
        tema::sub(ui, "Ekspor siap cetak");
        ui.label(RichText::new("JPG CMYK, 300 DPI, profil Japan Color 2001 Coated").small().color(tema::redup()));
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
            let siap = self.mentahan.is_some();
            if tema::tombol_utama(ui, siap, "Ekspor") {
                self.ekspor(ui.ctx(), data, toko, ukuran);
            }
            if tema::tombol(ui, "Buka folder") {
                data::buka_folder(&hasil);
            }
        });
        tampil_tugas(ui, &self.tugas);
        // status antrian ekspor: langsung kelihatan tanpa pindah halaman
        if let Some(aq) = &self.aq {
            let a = aq.lock().unwrap();
            let jalan = a.jobs.iter().find(|j| j.status == antrian::Status::Jalan).map(|j| (j.kode.clone(), j.progres, j.langkah.clone()));
            let tunggu = a.jobs.iter().filter(|j| j.status == antrian::Status::Menunggu && j.dari_layout.is_some()).count();
            let gagal: Vec<String> = a.jobs.iter().filter(|j| j.dari_layout.is_some()).filter_map(|j| match &j.status {
                antrian::Status::Gagal(e) => Some(format!("{}: {e}", j.kode)),
                _ => None,
            }).collect();
            drop(a);
            if let Some((t, _)) = &self.pesan_antrian {
                ui.add_space(6.0);
                ui.label(RichText::new(t).color(tema::hitam()));
            }
            if let Some((kode, f, langkah)) = jalan {
                ui.add_space(4.0);
                tema::progres(ui, f, &format!("Antrian: {kode} · {langkah}"));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(400));
            }
            if tunggu > 0 {
                ui.label(RichText::new(format!("{tunggu} layout lagi menunggu di antrian. Hasilnya masuk folder toko.")).small().color(tema::redup()));
            }
            for g in gagal.iter().rev().take(3) {
                ui.colored_label(tema::merah(), format!("GAGAL {g}"));
            }
        }
    }

    /// Tempel logo atau gambar kecil di panel; digeser dan diperbesar langsung di pratinjau.
    fn kartu_logo(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            tema::sub(ui, "Tempel logo");
            tema::info(ui, "Taruh logo, tulisan, atau gambar kecil di atas motif. Seret logonya untuk memindah, juga ke panel lain. Tarik bulatan di sudutnya untuk mengubah ukuran. Lebarnya sama di semua ukuran baju, posisinya mengikuti besar panel. Pakai PNG transparan supaya latarnya tidak ikut. Di kerah dan pelapis, logo muncul di kedua potongannya.");
        });
        if tema::tombol(ui, "Tambah logo") {
            for p in pilih_gambar(true) {
                let ada = |n: &str| self.sus.as_ref().is_some_and(|s| s.tempel.iter().any(|t| t.nama == n));
                let panel = self.panel.clone().filter(|n| ada(n)).or_else(|| ["<DEPAN_KIRI>", "<DEPAN>", "<BELAKANG>"].iter().find(|n| ada(n)).map(|n| n.to_string()));
                let Some(panel) = panel else { continue };
                self.logo.push(logo::Logo { berkas: p, panel, x: 0.0, y: 0.0, lebar: 10.0, putar: 0.0 });
                self.logo_pilih = Some(self.logo.len() - 1);
                self.kotor = true;
            }
        }
        if self.logo.is_empty() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for (i, l) in self.logo.iter().enumerate() {
                let nama: String = l.berkas.file_stem().unwrap_or_default().to_string_lossy().chars().take(18).collect();
                if tema::chip(ui, &nama, self.logo_pilih == Some(i)) {
                    self.logo_pilih = Some(i);
                }
            }
        });
        let Some(i) = self.logo_pilih.filter(|i| *i < self.logo.len()) else {
            ui.label(RichText::new("Klik logo di pratinjau untuk mengaturnya.").small().color(tema::redup()));
            return;
        };
        let lama = self.logo[i].clone();
        let mut l = lama.clone();
        match self.rak_logo.ambil(ui.ctx(), &l.berkas) {
            Some(Err(e)) => {
                ui.colored_label(tema::merah(), e);
            }
            Some(Ok(_)) => {}
            None => {
                ui.label(RichText::new("Membuka gambar…").small().color(tema::redup()));
            }
        }
        let luas = self.sus.as_ref().and_then(|s| s.tempel.iter().find(|t| t.panel_logo == l.panel)).map(|t| t.luas);
        match luas {
            Some(_) => ui.label(RichText::new(format!("Menempel di {}", nama_panel(&l.panel))).small().color(tema::redup())),
            None => ui.colored_label(tema::merah(), format!("Pola ini tidak punya panel {}", nama_panel(&l.panel))),
        };
        egui::Grid::new("atur-logo").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            tema::label(ui, "Lebar (cm)");
            tema::angka(ui, &mut l.lebar, 0.1, Some(0.5..=150.0), Some(1), "");
            ui.end_row();
            tema::label(ui, "Putar (°)");
            tema::angka(ui, &mut l.putar, 1.0, Some(-360.0..=360.0), None, "");
            ui.end_row();
            if let Some((w, h)) = luas {
                let (mut x, mut y) = (l.x * w, -l.y * h);
                tema::label(ui, "Kanan dari tengah (cm)");
                if tema::angka(ui, &mut x, 0.1, None, Some(1), "").changed() {
                    l.x = (x / w).clamp(-0.5, 0.5);
                }
                ui.end_row();
                tema::label(ui, "Atas dari tengah (cm)");
                if tema::angka(ui, &mut y, 0.1, None, Some(1), "").changed() {
                    l.y = (-y / h).clamp(-0.5, 0.5);
                }
                ui.end_row();
            }
        });
        let mut hapus = false;
        ui.horizontal_wrapped(|ui| {
            if tema::tombol(ui, "Tengahkan") {
                (l.x, l.y) = (0.0, 0.0);
            }
            if tema::tombol(ui, "Gandakan") {
                let mut g = l.clone();
                g.y = (g.y + 0.15).min(0.5);
                self.logo.push(g);
                self.kotor = true;
            }
            hapus = tema::tombol(ui, "Hapus logo");
        });
        if l != lama {
            self.logo[i] = l;
            self.kotor = true;
        }
        if hapus {
            self.logo.remove(i);
            self.logo_pilih = None;
            self.kotor = true;
        }
    }

    fn ekspor(&mut self, ctx: &egui::Context, data: &Path, toko: &Toko, ukuran: &[String]) {
        let Some(m) = self.mentahan.clone() else { return };
        let Some(aq) = self.aq.clone() else { return };
        let sizes: Vec<String> = ukuran.iter().filter(|u| self.pilih.get(*u).copied().unwrap_or(false)).cloned().collect();
        let hasil = toko.folder_hasil(data);
        // simpan setelan panel supaya bisa dibuka lagi
        if let Some(p) = file_atur(&hasil, &m.nama).parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(file_atur(&hasil, &m.nama), serde_json::to_string_pretty(&self.atur).unwrap_or_default());
        logo::simpan(&file_logo(&hasil, &m.nama), &self.logo);
        let isi = antrian::JobLayout {
            atur: self.atur.clone(),
            logo: self.logo.clone(),
            mentahan2: self.mentahan2.as_ref().map(|m2| m2.jalur.clone()),
            ukuran: sizes,
            set: self.set.clone(),
            toko: toko.clone(),
        };
        let waktu = ctx.input(|i| i.time);
        let depan = aq.lock().unwrap().tambah_layout(m.nama.clone(), m.jalur.clone(), isi, waktu);
        mulai_antrian(&aq, ctx, data.to_path_buf(), None);
        let teks = if depan == 0 {
            format!("{} masuk antrian dan langsung dikerjakan. Silakan lanjut layout berikutnya.", m.nama)
        } else {
            format!("{} masuk antrian (ada {depan} di depannya). Silakan lanjut layout berikutnya.", m.nama)
        };
        self.pesan_antrian = Some((teks, waktu));
    }
}

/// Satu mentahan -> layout CMYK semua ukuran + mockup PSD toko. Dipakai halaman Layout dan Antrian.
#[allow(clippy::too_many_arguments)]
pub fn ekspor_satu(
    data: &Path,
    toko: &Toko,
    set: &str,
    sizes: &[String],
    m: &layout::Mentahan,
    m2: Option<&layout::Mentahan>,
    atur: &HashMap<String, AturPanel>,
    logo: &[logo::Logo],
    log: &dyn Fn(String),
    progres: &(dyn Fn(f32) + Sync),
) -> anyhow::Result<()> {
    let hasil = toko.folder_hasil(data);
    log("Menyiapkan warna CMYK…".into());
    let warna = layout::Warna::baru(&data.join("profiles").join("JapanColor2001Coated.icc"))?;
    let src = m.sumber_cmyk(&warna)?;
    let src2 = match m2 {
        Some(m2) => {
            log(format!("Mentahan 2: {}", m2.nama));
            Some(m2.sumber_cmyk(&warna)?)
        }
        None => None,
    };
    let siap_logo = logo::siap_cetak(logo, &warna)?;
    if !logo.is_empty() && !daftar_mockup(toko).is_empty() {
        log("Catatan: logo tercetak di layout, tapi belum ikut di gambar mockup.".into());
    }
    let config = baca_config(data, toko)?;
    // bagian mockup dihitung satu langkah
    let n = sizes.len() as f32 + if daftar_mockup(toko).is_empty() { 0.0 } else { 1.0 };
    let n = n.max(1.0);
    // beberapa ukuran sekaligus; tiap file ditulis sendiri-sendiri, jadi isinya tidak berubah
    let inti = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2);
    let serentak = if cfg!(debug_assertions) && std::env::var("IVY_SATU").is_ok() { 1 } else if inti <= 4 { 2 } else { 3 }.min(sizes.len());
    let bagian = Mutex::new(vec![0f32; sizes.len()]);
    let maju = |i: usize, f: f32| {
        let mut b = bagian.lock().unwrap();
        b[i] = f;
        progres(b.iter().sum::<f32>() / n);
    };
    let kerjakan = |i: usize, size: &str, log: &dyn Fn(String)| -> anyhow::Result<()> {
        let mulai_t = std::time::Instant::now();
        let pola = Pola::baca(&layout::jalur_pola(data, set, size))?;
        let (cfg, acuan) = layout::siapkan_set(data, set, &toko.set_pola, &config, &pola, size)?;
        let acuan = match acuan { Some((s, u)) => Some(Pola::baca(&layout::jalur_pola(data, &s, &u))?), None => None };
        let a = &atur_efektif(atur, size);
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
        let mut sus = sus;
        // hasil ekspor disamakan persis dengan yang tampil di layar
        if let Some(t) = layout::susun_tampilan(data, set, &toko.set_pola, &config, size, a, src.w, src.h, 300.0, &kode) {
            layout::ikut_tampilan(&mut sus, &t);
        }
        for c in &sus.catatan {
            if c.starts_with("Tidak cocok") {
                log(format!("{size}: {c}"));
            }
        }
        for l in logo.iter().filter(|l| !sus.tempel.iter().any(|t| t.panel_logo == l.panel)) {
            log(format!("{size}: panel {} tidak ada, logonya tidak ditempel", nama_panel(&l.panel)));
        }
        let mut gambar = vec![(m, &src)];
        gambar.extend(m2.zip(src2.as_ref()));
        layout::warna_ke_cmyk(&mut sus, &warna, &gambar);
        let out = hasil.join(&m.nama).join(format!("{}_{size}.jpg", m.nama));
        let p = Pelukis { sus: &sus, src: &src, src2: src2.as_ref(), tinta: layout::TINTA_CMYK, tepi: isi_tepi(toko), kubik: true, logo: &siap_logo };
        
        layout::simpan_jpg_cmyk(&p, 300, &warna.icc, &out, &|f| maju(i, f))?;
        log(format!("OK  {size}: {} ({:.0} dtk)", out.display(), mulai_t.elapsed().as_secs_f32()));
        Ok(())
    };
    let (giliran, batal) = (std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicBool::new(false));
    std::thread::scope(|sc| {
        use std::sync::atomic::Ordering::SeqCst;
        let (kirim, terima) = std::sync::mpsc::channel::<String>();
        let pekerja: Vec<_> = (0..serentak)
            .map(|_| {
                let (kirim, kerjakan, giliran, batal) = (kirim.clone(), &kerjakan, &giliran, &batal);
                sc.spawn(move || -> anyhow::Result<()> {
                    while !batal.load(SeqCst) {
                        let i = giliran.fetch_add(1, SeqCst);
                        let Some(size) = sizes.get(i) else { break };
                        let r = kerjakan(i, size, &|s| {
                            let _ = kirim.send(s);
                        });
                        if r.is_err() {
                            batal.store(true, SeqCst);
                            return r;
                        }
                    }
                    Ok(())
                })
            })
            .collect();
        drop(kirim);
        for s in terima {
            log(s);
        }
        pekerja.into_iter().try_for_each(|p| p.join().unwrap_or_else(|_| Err(anyhow::anyhow!("ekspor berhenti mendadak"))))
    })?;
    let motif = mockup::Motif::dari_rgb(&m.rgb, m.rw, m.rh);
    let motif2 = m2.map(|m| mockup::Motif::dari_rgb(&m.rgb, m.rw, m.rh));
    for (sisi, psd) in daftar_mockup(toko) {
        let nm = sisi.nama();
        log(format!("Membuat mockup {nm}…"));
        let jadi = mockup::Mockup::buka(&psd)
            .and_then(|mut mk| mockup::render_sisi(&mut mk, sisi, &motif, motif2.as_ref(), [Default::default(); 2]))
            .and_then(|(h, potong)| mockup::simpan_sisi(&h, potong, &hasil.join(&m.nama), &m.nama, sisi).map(|p| (h, p)));
        match jadi {
            Ok((h, p)) => {
                for f in p {
                    log(format!("OK  mockup {nm}: {}", f.display()));
                }
                for c in &h.peringatan {
                    log(format!("    ! {c}"));
                }
            }
            Err(e) => log(format!("GAGAL mockup {nm}: {e:#}")),
        }
    }
    progres(1.0);
    Ok(())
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
                ui.label(RichText::new("Belum ada file. Tambahkan file mass update dari Shopee (.xlsx) atau TikTok (.xlsx / .zip).").color(tema::redup()));
            } else {
                egui::ScrollArea::vertical().max_height(240.0).id_salt("po-daftar").show(ui, |ui| {
                    egui::Grid::new("po-tabel").striped(true).num_columns(6).spacing([18.0, 8.0]).show(ui, |ui| {
                        tema::kepala_tabel(ui, &["File", "Platform", "Toko", "Produk", "Variasi", "Status sekarang"]);
                        for b in &self.butir {
                            ui.label(&b.label);
                            if let Some(i) = &b.info {
                                tema::lencana(ui, &i.platform, if i.platform == "Shopee" { tema::pink() } else { tema::ungu_muda() });
                                ui.label(RichText::new(&i.merek).font(tema::f_tebal(13.0)));
                                ui.label(i.produk.to_string());
                                ui.label(i.variasi.to_string());
                                ui.label(i.status());
                            } else {
                                ui.colored_label(tema::merah(), b.galat.clone().unwrap_or_default());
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
                    tema::angka(ui, &mut self.hari, 1.0, Some(3..=30), None, " hari");
                    ui.label(RichText::new("Shopee 3 sampai 30 hari, TikTok 3 sampai 15 hari.").color(tema::redup()));
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if tema::tombol_utama(ui, ada, &format!("Jadikan PO {} hari", self.hari)) {
                        if let Some(h) = self.folder_hasil() {
                            self.laporan = po::proses_massal(&self.butir, self.hari, &h);
                        }
                    }
                    if tema::tombol_warna(ui, ada, "Jadikan tidak PO", tema::pink()) {
                        if let Some(h) = self.folder_hasil() {
                            self.laporan = po::proses_massal(&self.butir, 0, &h);
                        }
                    }
                });
            });
        } else {
            tema::kotak(ui, |ui| {
                tema::langkah(ui, 2, "Laporan penjualan & aturan");
                ui.label(RichText::new("Variasi Shopee diurutkan dari jumlah terjual, pengunjung dan CTR. Yang teratas dijadikan PO, sisanya tidak PO.").color(tema::redup()));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if tema::tombol(ui, "Pilih laporan penjualan") {
                        self.penjualan = rfd::FileDialog::new().add_filter("Excel", &["xlsx"]).pick_file();
                        self.ranking.clear();
                    }
                    match &self.penjualan {
                        Some(p) => tema::jalur(ui, &p.file_name().unwrap().to_string_lossy()),
                        None => {
                            ui.label(RichText::new("File parentskudetail…xlsx dari Shopee").color(tema::redup()));
                        }
                    }
                });
                ui.add_space(6.0);
                egui::Grid::new("po-pintar").num_columns(2).spacing([18.0, 10.0]).show(ui, |ui| {
                    tema::label(ui, "Yang dijadikan PO");
                    tema::angka(ui, &mut s.target_pct, 1.0, Some(1.0..=100.0), None, " % teratas");
                    ui.end_row();
                    tema::label(ui, "PO berapa hari");
                    tema::angka(ui, &mut s.hari_po, 1.0, Some(3..=30), None, " hari");
                    ui.end_row();
                    tema::label(ui, "Bobot terjual / pengunjung / CTR");
                    ui.horizontal(|ui| {
                        tema::angka(ui, &mut s.w_qty, 1.0, Some(0.0..=100.0), None, "");
                        tema::angka(ui, &mut s.w_vis, 1.0, Some(0.0..=100.0), None, "");
                        tema::angka(ui, &mut s.w_ctr, 1.0, Some(0.0..=100.0), None, "");
                    });
                    ui.end_row();
                });
                ui.add_space(8.0);
                let s = s.clone();
                ui.horizontal(|ui| {
                    if tema::tombol_warna(ui, ada && self.penjualan.is_some(), "Hitung urutan", tema::ungu_muda()) {
                        match po::rangking(&self.butir, self.penjualan.as_ref().unwrap(), &s) {
                            Ok(r) => {
                                self.ranking = r;
                                self.galat.clear();
                            }
                            Err(e) => { lapor::error(format!("Ganti PO gagal: {e:#}")); self.galat = e.to_string() }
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
                        tema::lencana(ui, &format!("{po_n} PO"), tema::stabilo());
                        tema::lencana(ui, &format!("{} tidak PO", self.ranking.len() - po_n), tema::pink());
                        ui.label(RichText::new(format!("dari {} variasi", self.ranking.len())).color(tema::redup()));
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
                                    tema::lencana(ui, &format!("PO {}", s.hari_po), tema::stabilo());
                                } else {
                                    tema::lencana(ui, "tidak PO", tema::pink());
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
                    ui.colored_label(tema::merah(), &self.galat);
                }
                for l in &self.laporan {
                    ui.horizontal_wrapped(|ui| match &l.hasil {
                        Some(n) => {
                            tema::lencana(ui, "ok", tema::hijau());
                            ui.label(RichText::new(n).font(tema::f_tebal(13.5)));
                            ui.label(RichText::new(format!("{}  ·  dari {}", l.pesan, l.label)).color(tema::redup()));
                        }
                        None => {
                            tema::lencana(ui, "gagal", tema::pink());
                            ui.label(&l.label);
                            ui.colored_label(tema::merah(), &l.pesan);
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
fn daftar_mockup(toko: &Toko) -> Vec<(mockup::Sisi, PathBuf)> {
    [(mockup::Sisi::Depan, &toko.mockup_depan), (mockup::Sisi::Belakang, &toko.mockup_belakang), (mockup::Sisi::Gabungan, &toko.mockup_gabungan)]
        .into_iter()
        .filter(|(_, p)| !p.trim().is_empty())
        .map(|(s, p)| (s, PathBuf::from(p.trim())))
        .collect()
}

impl App {
    // halaman Mockup: lihat HalMockup
}


// ------------------------------------------------------------------ Mockup (live view)

/// (nomor versi, gambar cepat selama digeser?, hasil)
type HasilMockup = (u64, bool, Result<(egui::ColorImage, (u32, u32), Option<Vec<mockup::Bagian>>), String>);

/// Pita "sedang bekerja" dengan kilasan yang berjalan.
fn pita_sibuk(ctx: &egui::Context, pp: &egui::Painter, r: egui::Rect, teks: &str) {
    pp.rect(r, 2.0, tema::hitam(), Stroke::new(tema::tebal(), tema::hitam()), egui::StrokeKind::Inside);
    let t = ctx.input(|i| i.time) as f32;
    let x = r.min.x + (t * 0.9).fract() * (r.width() + 60.0) - 60.0;
    pp.with_clip_rect(r).rect_filled(egui::Rect::from_min_size(egui::pos2(x, r.min.y), Vec2::new(60.0, r.height())), 0.0, tema::ungu());
    pp.text(r.center(), egui::Align2::CENTER_CENTER, teks, tema::f_tebal(12.0), tema::stabilo());
    ctx.request_repaint();
}

/// Halaman Mockup: kiri gambar, tengah live view (klik bagian lalu seret/gulir), kanan posisi & simpan.
#[derive(Default)]
struct HalMockup {
    motif: [Option<PathBuf>; 2],
    dimuat: [Option<Arc<mockup::Motif>>; 2],
    tex_motif: [Option<egui::TextureHandle>; 2],
    /// motif yang selesai dibuka di latar: (kolom, nomor urut, file, hasil)
    #[allow(clippy::type_complexity)]
    muatan: Arc<Mutex<Vec<(usize, u64, PathBuf, Result<Arc<mockup::Motif>, String>)>>>,
    muat_no: [u64; 2],
    memuat: [bool; 2],
    /// PSD yang tampil: indeks di daftar_mockup toko
    pilih: usize,
    /// posisi seluruh motif per PSD (depan, belakang, gabungan) x motif (depan, belakang)
    pn: [[mockup::Penempatan; 2]; 3],
    /// geser tambahan per layer smart object, per PSD
    geser: [HashMap<usize, mockup::Penempatan>; 3],
    /// warna polos per layer smart object, per PSD
    warna: [HashMap<usize, [u8; 3]>; 3],
    /// bagian terpilih (nama); None = semua
    bagian_pilih: Option<String>,
    bagian: Arc<Vec<mockup::Bagian>>,
    tex: Option<egui::TextureHandle>,
    ukuran_psd: (u32, u32),
    versi: u64,
    hasil: Arc<Mutex<Option<HasilMockup>>>,
    jalan: bool,
    kotor: bool,
    cache: Arc<Mutex<Option<(PathBuf, mockup::Mockup)>>>,
    /// salinan kecil PSD untuk gambar langsung selama digeser; dilanjutkan gambar tajam setelah dilepas
    cache_cepat: Arc<Mutex<Option<(PathBuf, mockup::Mockup)>>>,
    /// PSD yang salinan kecilnya sudah siap dipakai
    cepat_siap: Arc<Mutex<Option<PathBuf>>>,
    jalan_cepat: bool,
    perlu_tajam: bool,
    terakhir_ubah: Option<std::time::Instant>,
    galat: Option<String>,
    seret: Option<Option<String>>,
    log: Arc<Mutex<Vec<String>>>,
    menyimpan: Arc<std::sync::atomic::AtomicBool>,
    toko: String,
}

fn indeks_sisi(s: mockup::Sisi) -> usize {
    match s {
        mockup::Sisi::Depan => 0,
        mockup::Sisi::Belakang => 1,
        mockup::Sisi::Gabungan => 2,
    }
}

fn nama_sisi(s: mockup::Sisi) -> &'static str {
    match s {
        mockup::Sisi::Depan => "Depan",
        mockup::Sisi::Belakang => "Belakang",
        mockup::Sisi::Gabungan => "Depan + belakang",
    }
}

/// Buka salinan kecil PSD; ukurannya diturunkan sampai cukup cepat digambar terus-menerus di PC ini.
fn siapkan_cepat(psd: &Path, sisi: mockup::Sisi, m1: &mockup::Motif, m2: Option<&mockup::Motif>, pn: [mockup::Penempatan; 2], cache: &Mutex<Option<(PathBuf, mockup::Mockup)>>, siap: &Mutex<Option<PathBuf>>) {
    let mut c = cache.lock().unwrap();
    if siap.lock().unwrap().as_deref() == Some(psd) {
        return;
    }
    *siap.lock().unwrap() = None;
    for sisi_maks in [800, 560, 400] {
        let Ok(mut mk) = mockup::Mockup::buka_kecil(psd, sisi_maks) else { return };
        // yang pertama mengisi simpanan, yang kedua baru mewakili kecepatan saat digeser
        if mockup::render_sisi(&mut mk, sisi, m1, m2, pn).is_err() {
            return;
        }
        let mut p2 = pn;
        p2.iter_mut().for_each(|p| p.dx += 0.01);
        let t = std::time::Instant::now();
        if mockup::render_sisi(&mut mk, sisi, m1, m2, p2).is_err() {
            return;
        }
        *c = Some((psd.to_path_buf(), mk));
        if t.elapsed().as_secs_f32() < 0.06 {
            break;
        }
    }
    *siap.lock().unwrap() = Some(psd.to_path_buf());
}

impl HalMockup {
    /// Buka motif di latar; gambar "<nama> 2" di folder yang sama ikut jadi motif belakang.
    fn pasang_motif(&mut self, ctx: &egui::Context, i: usize, p: PathBuf) {
        self.muat_no[i] += 1;
        self.memuat[i] = true;
        let cari = i == 0 && self.motif[1].is_none() && !self.memuat[1];
        let (no, keluar, ctx) = (self.muat_no[i], self.muatan.clone(), ctx.clone());
        std::thread::spawn(move || {
            let buka = |p: &Path| {
                std::panic::catch_unwind(|| mockup::Motif::dari_file(p)).unwrap_or_else(|_| Err(anyhow::anyhow!("gambar rusak atau memori tidak cukup"))).map(Arc::new).map_err(|e| format!("{e:#}"))
            };
            let r = buka(&p);
            let dua = if cari && r.is_ok() { cari_mentahan2(&p) } else { None };
            keluar.lock().unwrap().push((i, no, p, r));
            ctx.request_repaint();
            if let Some(p2) = dua {
                let r2 = buka(&p2);
                // nomor 0 = pasangan otomatis, hanya dipakai kalau motif belakang belum diisi
                keluar.lock().unwrap().push((1, 0, p2, r2));
                ctx.request_repaint();
            }
        });
    }

    fn terima_motif(&mut self) {
        let masuk = std::mem::take(&mut *self.muatan.lock().unwrap());
        for (i, no, p, r) in masuk {
            if no == 0 {
                if self.motif[1].is_some() || self.memuat[1] || self.motif[0].as_ref().and_then(|m| cari_mentahan2(m)).as_ref() != Some(&p) {
                    continue;
                }
            } else if no != self.muat_no[i] {
                continue;
            } else {
                self.memuat[i] = false;
            }
            match r {
                Ok(m) => {
                    self.dimuat[i] = Some(m);
                    self.motif[i] = Some(p);
                    self.tex_motif[i] = None;
                    self.kotor = true;
                    self.galat = None;
                }
                Err(e) => self.galat = Some(e),
            }
        }
    }

    /// Render live view di latar (PSD disimpan di cache supaya tidak dibaca ulang).
    /// `cepat` = gambar kecil selama digeser; ukuran & daftar bagian tetap milik gambar tajam.
    fn render(&mut self, ctx: &egui::Context, psd: PathBuf, sisi: mockup::Sisi, cepat: bool) {
        let Some(m1) = self.dimuat[0].clone() else { return };
        let m2 = self.dimuat[1].clone();
        let si = indeks_sisi(sisi);
        let pn = self.pn[si];
        let geser = self.geser[si].clone();
        let warna = self.warna[si].clone();
        // bagian baju cukup dihitung sekali per PSD
        let perlu_bagian = !cepat && self.bagian.is_empty();
        self.versi += 1;
        let versi = self.versi;
        let keluar = self.hasil.clone();
        let cache = if cepat { self.cache_cepat.clone() } else { self.cache.clone() };
        let (cache_cepat, cepat_siap) = (self.cache_cepat.clone(), self.cepat_siap.clone());
        let ctx = ctx.clone();
        self.jalan = true;
        self.jalan_cepat = cepat;
        self.perlu_tajam = cepat;
        self.kotor = false;
        std::thread::spawn(move || {
            let r = (|| -> anyhow::Result<_> {
                let mut c = cache.lock().unwrap();
                if c.as_ref().map(|(p, _)| p != &psd).unwrap_or(true) {
                    // pratinjau dihitung pada ukuran layar; ekspor tetap ukuran penuh
                    let inti = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2);
                    *c = None;
                    *c = Some((psd.clone(), mockup::Mockup::buka_kecil(&psd, if inti <= 4 { 1200 } else { 1600 })?));
                }
                let mk = &mut c.as_mut().unwrap().1;
                mk.geser_layer = geser;
                mk.warna_layer = warna;
                let (h, _) = mockup::render_sisi(mk, sisi, &m1, m2.as_deref(), pn)?;
                let bagian = if perlu_bagian { Some(mk.bagian(sisi)?) } else { None };
                let img = image::RgbImage::from_raw(h.w, h.h, h.rgb).ok_or_else(|| anyhow::anyhow!("hasil rusak"))?;
                Ok((ke_warna(image::DynamicImage::ImageRgb8(img).to_rgba8()), (h.w, h.h), bagian))
            })()
            .map_err(|e| format!("{e:#}"));
            let sukses = r.is_ok();
            {
                // gambar tajam yang telat tidak boleh menimpa gambar geser yang lebih baru
                let mut k = keluar.lock().unwrap();
                if k.as_ref().is_none_or(|(v, ..)| *v < versi) {
                    *k = Some((versi, cepat, r));
                }
            }
            ctx.request_repaint();
            if sukses && !cepat && cepat_siap.lock().unwrap().as_ref() != Some(&psd) {
                siapkan_cepat(&psd, sisi, &m1, m2.as_deref(), pn, &cache_cepat, &cepat_siap);
            }
        });
    }

    fn simpan_semua(&mut self, ctx: &egui::Context, data: &Path, toko: &Toko) {
        let Some(m1) = self.dimuat[0].clone() else { return };
        let m2 = self.dimuat[1].clone();
        let nama = self.motif[0].as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "mockup".into());
        let folder = toko.folder_hasil(data).join(&nama);
        let daftar = daftar_mockup(toko);
        let pn = self.pn;
        let geser = self.geser.clone();
        let warna = self.warna.clone();
        let log = self.log.clone();
        let jalan = self.menyimpan.clone();
        jalan.store(true, std::sync::atomic::Ordering::SeqCst);
        log.lock().unwrap().clear();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            for (sisi, psd) in daftar {
                let nm = sisi.nama();
                log.lock().unwrap().push(format!("Membuat mockup {nm}…"));
                ctx.request_repaint();
                let si = indeks_sisi(sisi);
                let r = mockup::Mockup::buka(&psd)
                    .and_then(|mut mk| {
                        mk.geser_layer = geser[si].clone();
                        mk.warna_layer = warna[si].clone();
                        mockup::render_sisi(&mut mk, sisi, &m1, m2.as_deref(), pn[si])
                    })
                    .and_then(|(h, potong)| mockup::simpan_sisi(&h, potong, &folder, &nama, sisi));
                let mut l = log.lock().unwrap();
                match r {
                    Ok(fs) => fs.iter().for_each(|f| l.push(format!("OK  {}", f.file_name().unwrap_or_default().to_string_lossy()))),
                    Err(e) => {
                        lapor::error(format!("Mockup {nm}: {e:#}"));
                        l.push(format!("GAGAL {nm}: {e:#}"));
                    }
                }
            }
            log.lock().unwrap().push("Selesai.".into());
            jalan.store(false, std::sync::atomic::Ordering::SeqCst);
            ctx.request_repaint();
        });
    }

    /// geser satu bagian (semua layernya) atau seluruh motif
    fn ubah(&mut self, si: usize, bagian: &Option<String>, f: impl Fn(&mut mockup::Penempatan)) {
        match bagian.as_ref().and_then(|n| self.bagian.iter().find(|b| &b.nama == n)) {
            Some(b) => {
                for l in &b.layer {
                    f(self.geser[si].entry(*l).or_default());
                }
            }
            None => {
                for p in self.pn[si].iter_mut() {
                    f(p);
                }
            }
        }
        self.kotor = true;
        self.terakhir_ubah = Some(std::time::Instant::now());
    }

    fn nilai(&self, si: usize, bagian: &Option<String>) -> mockup::Penempatan {
        match bagian.as_ref().and_then(|n| self.bagian.iter().find(|b| &b.nama == n)) {
            Some(b) => b.layer.first().and_then(|l| self.geser[si].get(l)).copied().unwrap_or_default(),
            None => self.pn[si][0],
        }
    }

    /// true = minta pindah ke halaman Toko
    fn tampil(&mut self, ui: &mut egui::Ui, data: &Path, toko: &Toko) -> bool {
        let mut ke_toko = false;
        if self.toko != toko.nama {
            self.toko = toko.nama.clone();
            self.pilih = 0;
            self.bagian = Default::default();
            self.bagian_pilih = None;
            self.kotor = true;
        }
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Mockup)), "Mockup", "Motif dipasang ke PSD mockup toko. Klik bagian baju di pratinjau (badan, lengan, kerah) lalu seret untuk menggeser, gulir untuk memperbesar. Tepi motif dicerminkan supaya tidak ada yang kosong.");
        let ctx = ui.ctx().clone();
        let jatuh: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        for p in jatuh.into_iter().chain(gambar_uji()).filter(|p| alat::adalah_gambar(p)) {
            let i = if self.motif[0].is_some() && cari_mentahan2(self.motif[0].as_ref().unwrap()).as_ref() == Some(&p) { 1 } else { 0 };
            self.pasang_motif(&ctx, i, p);
        }
        self.terima_motif();
        let daftar = daftar_mockup(toko);
        if self.pilih >= daftar.len() {
            self.pilih = 0;
        }
        if let Some((v, cepat, r)) = self.hasil.lock().unwrap().take() {
            if v == self.versi {
                self.jalan = false;
                match r {
                    Ok((img, ..)) if cepat => {
                        if let Some(t) = &mut self.tex {
                            t.set(img, egui::TextureOptions::LINEAR);
                        }
                    }
                    Ok((img, ukuran, bagian)) => {
                        match &mut self.tex {
                            Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                            None => self.tex = Some(ctx.load_texture("mockup-live", img, egui::TextureOptions::LINEAR)),
                        }
                        self.ukuran_psd = ukuran;
                        if let Some(b) = bagian {
                            self.bagian = Arc::new(b);
                        }
                        if let Some(n) = &self.bagian_pilih {
                            if !self.bagian.iter().any(|b| &b.nama == n) {
                                self.bagian_pilih = None;
                            }
                        }
                        self.galat = None;
                    }
                    Err(e) => self.galat = Some(e),
                }
            }
        }
        let menekan = ctx.input(|i| i.pointer.any_down());
        // selama digeser / digulir: gambar kecil yang langsung mengikuti; begitu berhenti: gambar tajam
        let bergerak = menekan || self.terakhir_ubah.is_some_and(|t| t.elapsed().as_secs_f32() < 0.2);
        if let Some((sisi, psd)) = daftar.get(self.pilih).cloned() {
            let cepat = bergerak && self.tex.is_some() && !self.bagian.is_empty() && self.cepat_siap.lock().unwrap().as_ref() == Some(&psd);
            if self.kotor && (!self.jalan || (cepat && !self.jalan_cepat)) {
                self.render(&ctx, psd, sisi, cepat);
            } else if self.perlu_tajam && !self.jalan {
                if !bergerak {
                    self.render(&ctx, psd, sisi, false);
                } else if !menekan {
                    ctx.request_repaint_after(std::time::Duration::from_millis(60));
                }
            }
        }

        let area = egui::Rect::from_min_max(ui.cursor().min, ui.max_rect().max);
        let g = tema::GESER as f32;
        let (lebar_kiri, lebar_kanan) = lebar_kolom(area.width(), 320.0);
        let kiri = egui::Rect::from_min_max(area.min, egui::pos2(area.min.x + lebar_kiri - g, area.max.y - g));
        let kanan = egui::Rect::from_min_max(egui::pos2(area.max.x - lebar_kanan, area.min.y), egui::pos2(area.max.x - g, area.max.y - g));
        let tengah = egui::Rect::from_min_max(egui::pos2(kiri.max.x + g + 18.0, area.min.y), egui::pos2(kanan.min.x - 18.0, area.max.y - g));
        let bingkai = |ui: &egui::Ui, r: egui::Rect| {
            let p = ui.painter();
            tema::panel(&p, r);
        };

        // ---------- kiri: gambar
        bingkai(ui, kiri);
        let dalam_kiri = kiri.shrink(14.0);
        ui.scope_builder(egui::UiBuilder::new().id_salt("mockup-kiri").max_rect(dalam_kiri), |ui| {
            let _alas = tema::Alas::panel(ui);
            egui::ScrollArea::vertical().id_salt("mockup-kiri-s").auto_shrink([false, false]).show(ui, |ui| {
                let lebar = dalam_kiri.width() - 8.0;
                ui.set_max_width(lebar);
                for (i, judul, ket) in [
                    (0usize, "Motif depan", "Gambar mentahan utama. Kalau motif belakang kosong, semua mockup (depan & belakang) memakai gambar ini."),
                    (1, "Motif belakang", "Tidak wajib. Untuk belakang yang motifnya beda. File \"<nama> 2\" / \"<nama> bel\" di folder yang sama terpasang sendiri."),
                ] {
                    ui.horizontal(|ui| {
                        tema::sub(ui, judul);
                        tema::info(ui, ket);
                    });
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(lebar, 118.0), Sense::click());
                    let pp = ui.painter();
                    let k_foto = kulit::ada("foto_kecil").filter(|_| self.dimuat[i].is_none());
                    if k_foto.is_none() {
                        bingkai_foto(pp, r, if resp.hovered() { tema::stabilo() } else { tema::lunak() });
                    }
                    if self.tex_motif[i].is_none() {
                        if let Some(m) = &self.dimuat[i] {
                            let k = (240.0 / m.w.max(m.h) as f32).min(1.0);
                            let (tw, th) = ((m.w as f32 * k).max(1.0) as u32, (m.h as f32 * k).max(1.0) as u32);
                            if let Some(img) = image::RgbImage::from_raw(m.w as u32, m.h as u32, m.rgb.clone()) {
                                let kecil = image::imageops::thumbnail(&img, tw, th);
                                let rgba = image::DynamicImage::ImageRgb8(kecil).to_rgba8();
                                self.tex_motif[i] = Some(ctx.load_texture(format!("motif-{i}"), ke_warna(rgba), egui::TextureOptions::LINEAR));
                            }
                        }
                    }
                    match &self.tex_motif[i] {
                        Some(t) => {
                            let ts = t.size_vec2();
                            let s = ((r.width() - 16.0) / ts.x).min((r.height() - 16.0) / ts.y);
                            let kotak = egui::Rect::from_center_size(r.center(), ts * s);
                            pp.image(t.id(), kotak, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                        }
                        None => {
                            let teks = if i == 1 && self.dimuat[0].is_some() { "SAMA DENGAN DEPAN" } else { "+ PILIH GAMBAR" };
                            if let Some(k) = &k_foto {
                                let t = if i == 1 && self.dimuat[0].is_some() { "Sama dengan depan" } else { "Pilih gambar" };
                                tema_kulit::foto(ui, k, r, &resp, false, t, "");
                            } else {
                                pp.text(r.center(), egui::Align2::CENTER_CENTER, teks, tema::f_judul(17.0), tema::hitam());
                            }
                        }
                    }
                    if self.memuat[i] {
                        pita_sibuk(&ctx, ui.painter(), egui::Rect::from_min_max(egui::pos2(r.min.x, r.max.y - 30.0), r.max), "MEMBUKA GAMBAR…");
                    }
                    if resp.clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("Gambar", &["jpg", "jpeg", "png", "tif", "tiff", "webp", "bmp"]).pick_file() {
                            self.pasang_motif(&ctx, i, p);
                        }
                    }
                    if let Some(p) = self.motif[i].clone() {
                        ui.horizontal(|ui| {
                            if i == 1 && tema::tombol(ui, "Hapus") {
                                self.motif[1] = None;
                                self.dimuat[1] = None;
                                self.tex_motif[1] = None;
                                self.kotor = true;
                            }
                            ui.add(egui::Label::new(RichText::new(p.file_name().unwrap_or_default().to_string_lossy()).small().color(tema::redup())).truncate());
                        });
                    }
                    ui.add_space(12.0);
                }
                tema::sub(ui, "PSD mockup toko");
                if daftar.is_empty() {
                    ui.colored_label(tema::merah(), "Toko ini belum punya PSD mockup.");
                }
                for (sisi, p) in &daftar {
                    let ada = p.exists();
                    ui.horizontal(|ui| {
                        tema::label(ui, nama_sisi(*sisi));
                        if !ada {
                            ui.colored_label(tema::merah(), "tidak ditemukan");
                        }
                    });
                    ui.add(egui::Label::new(RichText::new(p.file_name().unwrap_or_default().to_string_lossy()).small().color(tema::redup())).truncate());
                }
                ui.add_space(6.0);
                if tema::tombol(ui, "Atur PSD di halaman Toko") {
                    ke_toko = true;
                }
            });
        });

        // ---------- tengah: tab sisi + live view
        kulit::panel_putih();
        bingkai(ui, tengah);
        let dalam = tengah.shrink(12.0);
        let tab_tinggi = 34.0;
        ui.scope_builder(egui::UiBuilder::new().id_salt("mockup-tab").max_rect(egui::Rect::from_min_size(dalam.min, Vec2::new(dalam.width(), tab_tinggi))), |ui| {
            let _alas = tema::Alas::panel(ui);
            ui.horizontal(|ui| {
                for (n, (sisi, _)) in daftar.iter().enumerate() {
                    if tema::chip(ui, nama_sisi(*sisi), self.pilih == n) && self.pilih != n {
                        self.pilih = n;
                        self.bagian_pilih = None;
                        self.bagian = Default::default();
                        self.kotor = true;
                    }
                }
                if self.jalan && !self.jalan_cepat {
                    ui.label(RichText::new("memperbarui…").small().color(tema::redup()));
                }
            });
        });
        let kanvas = egui::Rect::from_min_max(dalam.min + Vec2::new(0.0, tab_tinggi + 6.0), dalam.max);
        let resp = ui.interact(kanvas, ui.id().with("mockup-live"), Sense::click_and_drag());
        let sisi_aktif = daftar.get(self.pilih).map(|d| d.0);
        match (&self.tex, sisi_aktif) {
            (Some(t), Some(sisi)) if self.dimuat[0].is_some() => {
                let si = indeks_sisi(sisi);
                // ukuran tetap dari gambar tajam supaya baju tidak bergoyang saat berganti gambar
                let ts = Vec2::new(self.ukuran_psd.0.max(1) as f32, self.ukuran_psd.1.max(1) as f32);
                let s = (kanvas.width() / ts.x).min((kanvas.height() - 22.0) / ts.y);
                let kotak = egui::Rect::from_center_size(kanvas.center() - Vec2::new(0.0, 11.0), ts * s);
                let p = ui.painter_at(kanvas);
                p.image(t.id(), kotak, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                let kpsd = kotak.width() / self.ukuran_psd.0.max(1) as f32;
                let ke_psd = |q: egui::Pos2| (((q.x - kotak.min.x) / kpsd) as f64, ((q.y - kotak.min.y) / kpsd) as f64);
                // bagian terkecil yang kena lebih dulu (kerah di atas badan)
                let daftar_bagian = self.bagian.clone();
                let di = |q: egui::Pos2| -> Option<String> {
                    let (x, y) = ke_psd(q);
                    daftar_bagian.iter().rev().find(|b| b.kena(x, y)).map(|b| b.nama.clone())
                };
                let ke_layar = |k: &[f64; 4]| egui::Rect::from_min_max(kotak.min + Vec2::new(k[0] as f32, k[1] as f32) * kpsd, kotak.min + Vec2::new(k[2] as f32, k[3] as f32) * kpsd);
                if resp.clicked() {
                    self.bagian_pilih = resp.interact_pointer_pos().and_then(|q| di(q));
                }
                if resp.drag_started() {
                    let b = resp.interact_pointer_pos().and_then(|q| di(q));
                    self.bagian_pilih = b.clone();
                    self.seret = Some(b);
                }
                if let (Some(b), true) = (self.seret.clone(), resp.dragged()) {
                    let d = resp.drag_delta() / kpsd;
                    let slot = b.as_ref().and_then(|n| daftar_bagian.iter().find(|x| &x.nama == n)).map(|x| x.ukuran_slot).unwrap_or((self.ukuran_psd.0 as f64, self.ukuran_psd.1 as f64));
                    self.ubah(si, &b, |pn| {
                        pn.dx += d.x as f64 / slot.0;
                        pn.dy += d.y as f64 / slot.1;
                    });
                }
                if resp.drag_stopped() {
                    self.seret = None;
                }
                let hover = resp.hover_pos().and_then(|q| di(q));
                if std::env::var("IVY_DEBUG").is_ok() {
                    if let Some(q) = resp.hover_pos() {
                        let (x, y) = ke_psd(q);
                        p.text(kanvas.left_top() + Vec2::new(4.0, 40.0), egui::Align2::LEFT_TOP, format!("{x:.0},{y:.0} psd {:?} n {} {:?}", self.ukuran_psd, daftar_bagian.len(), hover), egui::FontId::proportional(12.0), tema::merah());
                    }
                }
                if std::env::var("IVY_DEBUG").is_ok() {
                    if let Some(q) = resp.hover_pos() {
                        let (x, y) = ke_psd(q);
                        p.text(kanvas.left_top() + Vec2::new(4.0, 40.0), egui::Align2::LEFT_TOP, format!("{x:.0},{y:.0} psd {:?} n {} {:?}", self.ukuran_psd, daftar_bagian.len(), hover), egui::FontId::proportional(12.0), tema::merah());
                    }
                }
                if resp.hovered() {
                    let gulir = ctx.input(|x| x.smooth_scroll_delta.y);
                    if gulir.abs() > 0.1 {
                        let b = hover.clone();
                        self.ubah(si, &b, |pn| pn.skala = (pn.skala * (gulir as f64 * 0.002).exp()).clamp(0.2, 5.0));
                    }
                }
                for b in daftar_bagian.iter() {
                    if Some(&b.nama) == self.bagian_pilih.as_ref() {
                        p.rect_stroke(ke_layar(&b.kotak), 0.0, Stroke::new(2.5, tema::ungu()), egui::StrokeKind::Outside);
                    } else if Some(&b.nama) == hover.as_ref() {
                        p.rect_stroke(ke_layar(&b.kotak), 0.0, Stroke::new(1.5, tema::ungu().gamma_multiply(0.6)), egui::StrokeKind::Outside);
                    }
                }
                if let Some(n) = &hover {
                    if let Some(q) = resp.hover_pos() {
                        p.text(q + Vec2::new(14.0, -14.0), egui::Align2::LEFT_BOTTOM, n, tema::f_tebal(13.0), tema::ungu());
                    }
                }
                p.text(egui::pos2(kanvas.center().x, kanvas.max.y - 4.0), egui::Align2::CENTER_BOTTOM, "Klik bagian baju · seret geser · gulir skala", egui::FontId::proportional(13.0), tema::redup_panel());
            }
            _ => {
                let p = ui.painter_at(kanvas);
                let teks = if self.dimuat[0].is_none() {
                    "Pilih motif di kolom kiri, atau seret file gambar ke sini."
                } else if daftar.is_empty() {
                    "Isi PSD mockup toko di halaman Toko."
                } else {
                    "Menyiapkan pratinjau…"
                };
                p.text(kanvas.center() - Vec2::new(0.0, 14.0), egui::Align2::CENTER_CENTER, tema::kap("Pratinjau mockup"), tema::f_judul(if kulit::ada("panel").is_some() { 24.0 } else { 26.0 }), tema::hitam());
                p.text(kanvas.center() + Vec2::new(0.0, 18.0), egui::Align2::CENTER_CENTER, teks, egui::FontId::proportional(14.0), tema::redup_panel());
            }
        }
        if let Some(e) = &self.galat {
            ui.painter().text(kanvas.left_top() + Vec2::new(6.0, 6.0), egui::Align2::LEFT_TOP, e, egui::FontId::proportional(13.0), tema::merah());
        }

        // ---------- kanan: posisi & simpan
        bingkai(ui, kanan);
        let dalam_kanan = kanan.shrink(16.0);
        ui.scope_builder(egui::UiBuilder::new().id_salt("mockup-kanan").max_rect(dalam_kanan), |ui| {
            let _alas = tema::Alas::panel(ui);
            egui::ScrollArea::vertical().id_salt("mockup-kanan-s").auto_shrink([false, false]).show(ui, |ui| {
                let lebar = dalam_kanan.width() - 10.0;
                ui.set_max_width(lebar);
                if let Some(sisi) = sisi_aktif {
                    let si = indeks_sisi(sisi);
                    tema::sub(ui, "Bagian");
                    ui.horizontal_wrapped(|ui| {
                        if tema::chip(ui, "Semua", self.bagian_pilih.is_none()) {
                            self.bagian_pilih = None;
                        }
                        let nama: Vec<String> = self.bagian.iter().map(|b| b.nama.clone()).collect();
                        for n in nama {
                            if tema::chip(ui, &n, self.bagian_pilih.as_ref() == Some(&n)) {
                                self.bagian_pilih = Some(n);
                            }
                        }
                    });
                    ui.add_space(10.0);
                    let b = self.bagian_pilih.clone();
                    let lama = self.nilai(si, &b);
                    let mut v = lama;
                    ui.spacing_mut().slider_width = lebar - 70.0;
                    tema::label(ui, "Geser kiri - kanan");
                    tema::geser(ui, &mut v.dx, -0.5..=0.5, 2, "");
                    tema::label(ui, "Geser atas - bawah");
                    tema::geser(ui, &mut v.dy, -0.5..=0.5, 2, "");
                    tema::label(ui, "Skala");
                    tema::geser(ui, &mut v.skala, 0.3..=3.0, 2, "");
                    ui.add_space(4.0);
                    let r = ui.horizontal(|ui| {
                        tema::centang(ui, &mut v.balik_h, "Cermin kiri-kanan");
                        tema::centang(ui, &mut v.balik_v, "atas-bawah");
                    });
                    tur::tandai(ui.ctx(), "mockup-cermin", r.response.rect);
                    if v != lama {
                        self.ubah(si, &b, |p| {
                            p.balik_h = v.balik_h;
                            p.balik_v = v.balik_v;
                            p.dx += v.dx - lama.dx;
                            p.dy += v.dy - lama.dy;
                            p.skala *= v.skala / lama.skala.max(1e-6);
                        });
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if tema::tombol(ui, "Reset bagian ini") {
                            self.ubah(si, &b, |p| *p = mockup::Penempatan::default());
                        }
                        if tema::tombol(ui, "Reset semua") {
                            self.pn[si] = Default::default();
                            self.geser[si].clear();
                            self.warna[si].clear();
                            self.kotor = true;
                        }
                    });
                    // warna polos per bagian
                    if let Some(bg) = b.as_ref().and_then(|n| self.bagian.iter().find(|x| &x.nama == n)).cloned() {
                        ui.add_space(12.0);
                        tema::label(ui, "Warna polos");
                        let lama_w = bg.layer.iter().find_map(|l| self.warna[si].get(l)).copied();
                        let mut aktif = lama_w.is_some();
                        let mut w = lama_w.unwrap_or([0, 0, 0]);
                        ui.horizontal_wrapped(|ui| {
                            tema::centang(ui, &mut aktif, "Blok satu warna");
                            if aktif {
                                ui.color_edit_button_srgb(&mut w);
                                for (n, c) in [("Hitam", [0u8, 0, 0]), ("Putih", [255, 255, 255])] {
                                    if tema::tombol(ui, n) {
                                        w = c;
                                    }
                                }
                            }
                        });
                        if aktif {
                            ui.horizontal(|ui| {
                                tema::label(ui, "Hex");
                                let mut hx = format!("{:02X}{:02X}{:02X}", w[0], w[1], w[2]);
                                if tema::isian(ui, egui::TextEdit::singleline(&mut hx).desired_width(80.0)).changed() {
                                    let t = hx.trim().trim_start_matches('#');
                                    if t.len() == 6 {
                                        if let Ok(v) = u32::from_str_radix(t, 16) {
                                            w = [(v >> 16) as u8, (v >> 8) as u8, v as u8];
                                        }
                                    }
                                }
                            });
                        }
                        let baru = aktif.then_some(w);
                        if baru != lama_w {
                            for l in &bg.layer {
                                match baru {
                                    Some(c) => {
                                        self.warna[si].insert(*l, c);
                                    }
                                    None => {
                                        self.warna[si].remove(l);
                                    }
                                }
                            }
                            self.kotor = true;
                        }
                    }
                    ui.add_space(12.0);
                }
                tema::pemisah(ui);
                tema::sub(ui, "Simpan");
                let nama = self.motif[0].as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                let folder = toko.folder_hasil(data).join(&nama);
                if kulit::ada("jalur").is_some() {
                    tema::jalur(ui, &folder.display().to_string());
                } else {
                    ui.add(egui::Label::new(RichText::new(folder.display().to_string()).small().monospace()).truncate());
                }
                ui.label(RichText::new("Semua PSD toko disimpan sekaligus. PSD depan+belakang juga dipotong jadi file depan & belakang.").small().color(tema::redup()));
                ui.add_space(6.0);
                let sibuk = self.menyimpan.load(std::sync::atomic::Ordering::SeqCst);
                ui.horizontal(|ui| {
                    if tema::tombol_utama(ui, self.dimuat[0].is_some() && !daftar.is_empty() && !sibuk, if sibuk { "Menyimpan…" } else { "Simpan mockup" }) {
                        self.simpan_semua(&ctx, data, toko);
                    }
                    if tema::tombol(ui, "Buka folder") {
                        let _ = std::process::Command::new("explorer").arg(if folder.exists() { folder.clone() } else { toko.folder_hasil(data) }).spawn();
                    }
                });
                for l in self.log.lock().unwrap().iter() {
                    let warna = if l.starts_with("GAGAL") { tema::merah() } else { tema::redup() };
                    ui.add(egui::Label::new(RichText::new(l).small().color(warna)).wrap());
                }
            });
        });
        ke_toko
    }
}

// ------------------------------------------------------------------ banding sebelum/sesudah

/// (pojok kiri atas 0..1, lebar bagian 0..1, lebar px, tinggi px) -> gambar bagian itu
type PembuatBagian = dyn Fn((f32, f32), f32, u32, u32) -> anyhow::Result<image::RgbaImage> + Send + Sync;

/// Tempat yang disisakan untuk panel ganti warna di samping gambar.
const LEBAR_PANEL_WARNA: f32 = 254.0;

/// Penampil sebelum/sesudah: geser garis untuk membandingkan, scroll untuk zoom, klik dua kali = ukuran awal.
#[derive(Default)]
struct Banding {
    kunci: Option<(PathBuf, PathBuf)>,
    muat: Arc<Mutex<Option<Result<(egui::ColorImage, egui::ColorImage), String>>>>,
    memuat: bool,
    tex: Option<(egui::TextureHandle, egui::TextureHandle)>,
    galat: Option<String>,
    pos: f32,
    zoom: f32,
    pusat: Vec2,
    /// sisi B bisa digambar ulang (vector, halftone): bagian yang terlihat dibuat setajam layar
    ulang: Option<Arc<PembuatBagian>>,
    /// mulai zoom berapa sisi B digambar ulang
    ulang_mulai: f32,
    tajam: Option<(egui::TextureHandle, (f32, f32), f32)>,
    tajam_kunci: Option<(i32, i32, i32, u32, u32)>,
    tajam_slot: Arc<Mutex<Option<(image::RgbaImage, (f32, f32), f32)>>>,
    tajam_jalan: bool,
    /// klik gambar = pilih bentuk (halaman Vector), bukan memindah garis pembanding
    bisa_klik: bool,
    /// klik terakhir: titik di layar dan titik di gambar (0..1)
    klik: Option<(egui::Pos2, [f32; 2])>,
    /// titik di gambar yang sedang ditunjuk kursor
    tunjuk: Option<[f32; 2]>,
    /// garis tepi (0..1) yang disorot: bentuk terpilih, lalu bentuk yang ditunjuk
    sorot: Vec<Vec<[f32; 2]>>,
    sorot_tunjuk: Vec<Vec<[f32; 2]>>,
    /// kotak gambar di layar, dan bingkai tempatnya
    kotak: Option<egui::Rect>,
    bingkai: Option<egui::Rect>,
    /// panel warna sedang terbuka: sisakan tempat di kanan bingkai supaya gambarnya tidak tertutup
    ada_panel: bool,
}

fn ke_warna(img: image::RgbaImage) -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}

impl Banding {
    fn pasang(&mut self, ctx: &egui::Context, a: egui::ColorImage, b: egui::ColorImage) {
        match &mut self.tex {
            Some((ta, tb)) => {
                ta.set(a, egui::TextureOptions::LINEAR);
                tb.set(b, egui::TextureOptions::LINEAR);
            }
            None => {
                self.tex = Some((ctx.load_texture("banding-a", a, egui::TextureOptions::LINEAR), ctx.load_texture("banding-b", b, egui::TextureOptions::LINEAR)));
                self.pos = 0.5;
                self.zoom = 1.0;
                self.pusat = Vec2::splat(0.5);
            }
        }
        self.galat = None;
    }

    /// Pasang SVG untuk sisi B (None = sisi B gambar biasa).
    fn set_svg(&mut self, svg: Option<String>) {
        self.set_ulang(svg.map(|t| Arc::new(move |u: (f32, f32), w: f32, ow: u32, oh: u32| alat::raster_svg_bagian(&t, u, w, ow, oh)) as Arc<PembuatBagian>), 1.3);
    }

    fn set_ulang(&mut self, f: Option<Arc<PembuatBagian>>, mulai: f32) {
        self.ulang = f;
        self.ulang_mulai = mulai;
        self.tajam = None;
        self.tajam_kunci = None;
    }

    /// Muat pasangan file (di latar belakang). Hasil SVG digambar ulang jadi piksel.
    fn muat_file(&mut self, ctx: &egui::Context, a: &Path, b: &Path) {
        let k = (a.to_path_buf(), b.to_path_buf());
        if self.kunci.as_ref() == Some(&k) {
            return;
        }
        self.kunci = Some(k);
        self.memuat = true;
        let (a, b, slot, ctx) = (a.to_path_buf(), b.to_path_buf(), self.muat.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = (|| -> anyhow::Result<(egui::ColorImage, egui::ColorImage)> {
                let ia = alat::buka_kecil(&a, 2000)?;
                let ib = if b.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg")) {
                    let svg = std::fs::read_to_string(&b)?;
                    alat::raster_svg(&svg, ia.width(), ia.height())?
                } else {
                    alat::buka_kecil(&b, 2600)?
                };
                Ok((ke_warna(ia), ke_warna(ib)))
            })();
            *slot.lock().unwrap() = Some(r.map_err(|e| e.to_string()));
            ctx.request_repaint();
        });
    }

    fn tampil(&mut self, ui: &mut egui::Ui, label_a: &str, label_b: &str, tinggi_maks: f32) {
        let r = self.muat.lock().unwrap().take();
        if let Some(r) = r {
            self.memuat = false;
            match r {
                Ok((a, b)) => self.pasang(ui.ctx(), a, b),
                Err(e) => self.galat = Some(e),
            }
        }
        if let Some(e) = &self.galat {
            ui.colored_label(tema::merah(), e);
        }
        let Some((ta, tb)) = &self.tex else {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tinggi_maks), Sense::hover());
            if kulit::ada("foto").is_some() {
                bingkai_foto(ui.painter(), rect, tema::lunak());
            } else {
                ui.painter().rect(rect, 0.0, tema::lunak(), Stroke::new(1.5, tema::hitam()), egui::StrokeKind::Inside);
            }
            let teks = if self.memuat { "Memuat pratinjau…" } else { "Hasil akan tampil di sini untuk dibandingkan." };
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, teks, tema::f_tebal(14.0), tema::redup());
            if self.memuat {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
            }
            return;
        };
        // bingkai mengisi seluruh kotak; gambar di tengahnya, dan saat di-zoom memakai seluruh bingkai
        let ukuran = ta.size_vec2();
        let (bingkai, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tinggi_maks), Sense::hover());
        let mut dalam = bingkai.shrink(tema::tebal());
        let muat = |d: egui::Rect| ukuran * (d.width() / ukuran.x).min(d.height() / ukuran.y);
        if self.ada_panel && dalam.width() > 460.0 && dalam.width() - muat(dalam).x * self.zoom.max(1.0) < 2.0 * LEBAR_PANEL_WARNA {
            dalam.max.x -= LEBAR_PANEL_WARNA;
        }
        let dasar = muat(dalam);
        self.bingkai = Some(bingkai);
        // zoom dengan scroll, mengikuti posisi kursor
        if ui.rect_contains_pointer(bingkai) {
            let (halus, mentah, cubit) = ui.input(|i| {
                let mentah: f32 = i
                    .raw
                    .events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::MouseWheel { unit, delta, .. } => Some(match unit {
                            egui::MouseWheelUnit::Point => delta.y,
                            egui::MouseWheelUnit::Line => delta.y * 40.0,
                            egui::MouseWheelUnit::Page => delta.y * 400.0,
                        }),
                        _ => None,
                    })
                    .sum();
                (i.smooth_scroll_delta.y, mentah, i.zoom_delta())
            });
            let mut dy = if halus != 0.0 { halus } else { mentah };
            if (cubit - 1.0).abs() > 1e-3 {
                dy = cubit.ln() / 0.004;
            }
            if dy != 0.0 {
                if let Some(p) = ui.ctx().pointer_hover_pos() {
                    let titik = self.pusat + (p - dalam.center()) / (dasar * self.zoom);
                    self.zoom = (self.zoom * (dy * 0.004).exp()).clamp(1.0, 24.0);
                    self.pusat = titik - (p - dalam.center()) / (dasar * self.zoom);
                }
            }
        }
        // penuh = ukuran seluruh gambar di layar, rect = bagian yang terlihat, u0 & ww = bagian itu dalam 0..1
        let penuh = dasar * self.zoom;
        let ww = (dalam.size() / penuh).min(Vec2::splat(1.0));
        self.pusat = self.pusat.clamp(ww / 2.0, Vec2::splat(1.0) - ww / 2.0);
        let u0 = self.pusat - ww / 2.0;
        let rect = egui::Rect::from_center_size(dalam.center(), penuh * ww);
        let resp = ui.interact(rect, ui.id().with("banding"), Sense::click_and_drag());
        if resp.double_clicked() && !self.bisa_klik {
            self.zoom = 1.0;
            self.pusat = Vec2::splat(0.5);
        }
        if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) {
            let d = resp.drag_delta() / rect.size() * ww;
            self.pusat -= d;
        } else if let Some(p) = resp.interact_pointer_pos() {
            if resp.dragged_by(egui::PointerButton::Primary) || (resp.clicked() && !self.bisa_klik) {
                self.pos = ((p.x - rect.min.x) / rect.width()).clamp(0.0, 1.0);
            }
        }
        self.kotak = Some(rect);
        let ke_gambar = |q: egui::Pos2| {
            let f = u0 + (q - rect.min) / rect.size() * ww;
            [f.x, f.y]
        };
        if resp.clicked() && self.bisa_klik {
            if let Some(q) = resp.interact_pointer_pos() {
                self.klik = Some((q, ke_gambar(q)));
                // yang diklik sisi asli: buka sisi hasilnya supaya warna barunya kelihatan
                if q.x < rect.min.x + rect.width() * self.pos {
                    self.pos = 0.0;
                }
            }
        }
        self.tunjuk = None;
        if resp.hovered() {
            let q = resp.hover_pos();
            let di_garis = q.is_some_and(|q| (q.x - rect.min.x - rect.width() * self.pos).abs() < 14.0);
            if self.bisa_klik && !di_garis && !resp.dragged() {
                self.tunjuk = q.map(ke_gambar);
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            } else {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
        }
        let p = ui.painter_at(bingkai.expand(6.0));
        p.add(tema::bayangan(4).as_shape(bingkai, 0.0));
        p.rect_filled(bingkai, 0.0, tema::lunak());
        let xs = rect.min.x + rect.width() * self.pos;
        let uv = |f0: f32, f1: f32| egui::Rect::from_min_max(egui::pos2(u0.x + f0 * ww.x, u0.y), egui::pos2(u0.x + f1 * ww.x, u0.y + ww.y));
        p.image(ta.id(), egui::Rect::from_min_max(rect.min, egui::pos2(xs, rect.max.y)), uv(0.0, self.pos), Color32::WHITE);
        p.image(tb.id(), egui::Rect::from_min_max(egui::pos2(xs, rect.min.y), rect.max), uv(self.pos, 1.0), Color32::WHITE);
        // vector tajam: gambar ulang bagian yang terlihat dari SVG
        if let Some(r) = self.tajam_slot.lock().unwrap().take() {
            self.tajam_jalan = false;
            let (img, u, w) = r;
            let tex = ui.ctx().load_texture("banding-tajam", ke_warna(img), egui::TextureOptions::LINEAR);
            self.tajam = Some((tex, u, w));
        }
        if let Some(buat) = self.ulang.clone() {
            if self.zoom > self.ulang_mulai {
                let ppp = ui.ctx().pixels_per_point();
                // potongannya sebanding gambar: cukup besar untuk menutup sisi terpanjang yang terlihat
                let w = ww.x.max(ww.y);
                let ut = u0.min(Vec2::splat(1.0 - w)).max(Vec2::ZERO);
                let besar = penuh * w * ppp;
                let besar = besar * (2400.0 / besar.max_elem()).min(1.0);
                let (ow, oh) = ((besar.x as u32).max(1), (besar.y as u32).max(1));
                let kunci = ((ut.x * 2000.0) as i32, (ut.y * 2000.0) as i32, (w * 4000.0) as i32, ow, oh);
                if self.tajam_kunci != Some(kunci) && !self.tajam_jalan {
                    self.tajam_kunci = Some(kunci);
                    self.tajam_jalan = true;
                    let (slot, ctx, u, w) = (self.tajam_slot.clone(), ui.ctx().clone(), (ut.x, ut.y), w);
                    std::thread::spawn(move || {
                        if let Ok(img) = buat(u, w, ow, oh) {
                            *slot.lock().unwrap() = Some((img, u, w));
                        } else {
                            *slot.lock().unwrap() = None;
                        }
                        ctx.request_repaint();
                    });
                }
                if self.tajam_jalan {
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
                }
                if let Some((tex, tu, tw)) = &self.tajam {
                    // pakai hanya kalau jendela gambar tajam menutup bagian yang terlihat
                    let b0 = (u0.x + self.pos * ww.x, u0.y);
                    let b1 = (u0.x + ww.x, u0.y + ww.y);
                    let e = 1e-3;
                    if b0.0 >= tu.0 - e && b0.1 >= tu.1 - e && b1.0 <= tu.0 + tw + e && b1.1 <= tu.1 + tw + e {
                        let uvt = egui::Rect::from_min_max(
                            egui::pos2((b0.0 - tu.0) / tw, (b0.1 - tu.1) / tw),
                            egui::pos2((b1.0 - tu.0) / tw, (b1.1 - tu.1) / tw),
                        );
                        p.image(tex.id(), egui::Rect::from_min_max(egui::pos2(xs, rect.min.y), rect.max), uvt, Color32::WHITE);
                    }
                }
            }
        }
        let ps = p.with_clip_rect(rect);
        for (garis, lapis) in [(&self.sorot_tunjuk, &[(2.0, Color32::WHITE)][..]), (&self.sorot, &[(4.5, Color32::WHITE), (2.0, Color32::BLACK)][..])] {
            for (tebal, warna) in lapis {
                for g in garis.iter() {
                    let titik = tepi_rapi(g.iter().map(|q| rect.min + (egui::vec2(q[0], q[1]) - u0) / ww * rect.size()));
                    ps.add(egui::Shape::closed_line(titik, Stroke::new(*tebal, *warna)));
                }
            }
        }
        p.rect_stroke(bingkai, 0.0, Stroke::new(tema::tebal(), tema::hitam()), egui::StrokeKind::Inside);
        // garis + pegangan
        p.line_segment([egui::pos2(xs, rect.min.y), egui::pos2(xs, rect.max.y)], Stroke::new(4.0, tema::hitam()));
        p.line_segment([egui::pos2(xs, rect.min.y), egui::pos2(xs, rect.max.y)], Stroke::new(2.0, tema::stabilo()));
        let knob = egui::Rect::from_center_size(egui::pos2(xs, rect.center().y), Vec2::new(26.0, 40.0));
        p.rect(knob, 2.0, tema::stabilo(), Stroke::new(2.0, tema::hitam()), egui::StrokeKind::Inside);
        p.text(knob.center(), egui::Align2::CENTER_CENTER, "◀▶", tema::f_tebal(10.0), tema::hitam());
        let chip = |pos: egui::Pos2, al: egui::Align2, t: &str, warna: Color32| {
            let g = p.layout_no_wrap(t.to_uppercase(), tema::f_tebal(11.0), tema::hitam());
            let r = al.anchor_size(pos, g.size() + Vec2::new(12.0, 6.0));
            p.rect(r, 1.0, warna, Stroke::new(1.5, tema::hitam()), egui::StrokeKind::Inside);
            p.galley(r.min + Vec2::new(6.0, 3.0), g, tema::hitam());
        };
        chip(rect.min + Vec2::new(10.0, 10.0), egui::Align2::LEFT_TOP, label_a, tema::putih());
        chip(egui::pos2(rect.max.x - 10.0, rect.min.y + 10.0), egui::Align2::RIGHT_TOP, label_b, tema::stabilo());
        if self.zoom > 1.01 {
            chip(egui::pos2(rect.min.x + 10.0, rect.max.y - 10.0), egui::Align2::LEFT_BOTTOM, &format!("zoom {:.0}x", self.zoom), tema::ungu_muda());
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let mut z = None;
            if tema::tombol(ui, "−") {
                z = Some(self.zoom / 1.5);
            }
            ui.label(RichText::new(format!("{:.0}%", self.zoom * 100.0)).font(tema::f_tebal(12.0)));
            if tema::tombol(ui, "+") {
                z = Some(self.zoom * 1.5);
            }
            if tema::tombol(ui, "Pas") {
                z = Some(1.0);
                self.pusat = Vec2::splat(0.5);
            }
            if let Some(z) = z {
                self.zoom = z.clamp(1.0, 24.0);
            }
            if ui.available_width() > 170.0 {
                tema::label_latar(ui, RichText::new(if self.bisa_klik { "Klik gambar = ganti warna." } else { "Scroll untuk zoom." }).small().color(tema::redup()));
            }
        });
    }
}

#[derive(Clone)]
enum StatusFile {
    Menunggu,
    Jalan(f32),
    Selesai(PathBuf),
    Gagal(String),
}

/// Ringkas: progres + 3 baris log terakhir (kotak simpan di bawah kolom kiri).
fn tampil_tugas_ringkas(ui: &mut egui::Ui, t: &Tugas) {
    let k = t.lock().unwrap();
    if k.jalan {
        ui.add_space(6.0);
        tema::progres(ui, k.progres, &k.sedang);
    }
    for l in k.log.iter().rev().take(3).collect::<Vec<_>>().into_iter().rev() {
        let warna = if l.starts_with("GAGAL") { tema::merah() } else { tema::redup() };
        ui.label(RichText::new(l).small().color(warna));
    }
}

/// Lebar kolom kiri & kanan halaman tiga kolom. Di jendela kecil ikut menyusut supaya gambar di tengah tidak terjepit.
fn lebar_kolom(area: f32, kanan: f32) -> (f32, f32) {
    let f = |a: f32, b: f32| ((area - a) / (b - a)).clamp(0.0, 1.0);
    (200.0 + 50.0 * f(820.0, 990.0), 282.0 + (kanan - 282.0) * f(860.0, 940.0))
}

/// Titik garis tepi tanpa titik yang berhimpit: titik berhimpit membuat garisnya punya duri di sudut.
fn tepi_rapi(titik: impl Iterator<Item = egui::Pos2>) -> Vec<egui::Pos2> {
    let mut v: Vec<egui::Pos2> = Vec::new();
    for p in titik {
        if v.last().is_none_or(|q| q.distance(p) > 0.8) {
            v.push(p);
        }
    }
    while v.len() > 3 && v[0].distance(v[v.len() - 1]) <= 0.8 {
        v.pop();
    }
    v
}

/// Tata letak halaman alat (Vector, Upscale): kolom kiri setelan yang bisa di-scroll dengan kotak simpan
/// tetap di bawahnya, kanan kotak pratinjau mengisi sisa layar. Tidak ada yang keluar jendela.
fn tata_alat<T>(
    ui: &mut egui::Ui,
    st: &mut T,
    id: &str,
    kiri: impl FnOnce(&mut egui::Ui, &mut T),
    bawah: impl FnOnce(&mut egui::Ui, &mut T),
    kanan: impl FnOnce(&mut egui::Ui, &mut T),
) {
    let area = egui::Rect::from_min_max(ui.cursor().min, ui.max_rect().max);
    let g = tema::GESER as f32;
    let lebar_kiri = 410f32.min(area.width() * 0.45);
    let kolom_kiri = egui::Rect::from_min_max(area.min, egui::pos2(area.min.x + lebar_kiri, area.max.y - g - 6.0));
    let kolom_kanan = egui::Rect::from_min_max(egui::pos2(kolom_kiri.max.x + 30.0, area.min.y), egui::pos2(area.max.x - g - 8.0, area.max.y - g - 6.0));
    ui.scope_builder(egui::UiBuilder::new().id_salt((id, "kiri")).max_rect(kolom_kiri), |ui| {
        ui.set_clip_rect(kolom_kiri.expand2(Vec2::new(tema::GESER as f32 + 2.0, 4.0)));
        ui.spacing_mut().slider_width = 150.0;
        let id_b = egui::Id::new((id, "tinggi-bawah"));
        let tb: f32 = ui.ctx().data(|d| d.get_temp(id_b)).unwrap_or(120.0);
        egui::ScrollArea::vertical()
            .id_salt((id, "gulir"))
            .max_height((kolom_kiri.height() - tb - 14.0).max(140.0))
            .max_width(lebar_kiri)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_width(lebar_kiri - 24.0);
                kiri(ui, st);
            });
        ui.add_space(10.0);
        let y0 = ui.cursor().min.y;
        ui.scope(|ui| {
            ui.set_width(lebar_kiri - 24.0);
            bawah(ui, st);
        });
        let h = ui.cursor().min.y - y0;
        ui.ctx().data_mut(|d| d.insert_temp(id_b, h));
    });
    {
        let p = ui.painter();
        tema::panel(&p, kolom_kanan);
    }
    let dalam = kolom_kanan.shrink(16.0);
    ui.scope_builder(egui::UiBuilder::new().id_salt((id, "kanan")).max_rect(dalam), |ui| {
            let _alas = tema::Alas::panel(ui);
        ui.set_clip_rect(dalam.expand(8.0));
        kanan(ui, st);
    });
}

/// Baris judul pratinjau: nama file terpilih + tombol pindah file.
fn kepala_pratinjau(ui: &mut egui::Ui, judul: &str, file: &[PathBuf], pilih: &mut usize, sibuk: Option<&str>) {
    ui.horizontal(|ui| {
        tema::sub(ui, judul);
        if let Some(t) = sibuk {
            ui.spinner();
            ui.label(RichText::new(t).color(tema::redup()));
        }
        if file.len() > 1 {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if tema::tombol(ui, "▶") {
                    *pilih = (*pilih + 1) % file.len();
                }
                ui.label(format!("{} / {}", (*pilih).min(file.len() - 1) + 1, file.len()));
                if tema::tombol(ui, "◀") {
                    *pilih = (*pilih + file.len() - 1) % file.len();
                }
            });
        }
    });
    if let Some(f) = file.get(*pilih) {
        ui.label(RichText::new(f.file_name().unwrap_or_default().to_string_lossy()).font(tema::f_tebal(13.0)));
    }
    ui.add_space(6.0);
}

// ------------------------------------------------------------------ pratinjau vector

/// Pratinjau vector langsung: gambar pertama dikecilkan, divectorkan di latar, lalu bisa diganti warnanya.
#[derive(Default)]
struct PratVector {
    kunci: String,
    jalan: bool,
    slot: Arc<Mutex<Option<Result<(image::RgbaImage, String, Vec<alat::Bentuk>), String>>>>,
    asli: Option<image::RgbaImage>,
    file: PathBuf,
    svg: String,
    bentuk: Vec<alat::Bentuk>,
    titik: Vec<alat::TitikWarna>,
    tampilan: alat::TampilVector,
    /// bentuk yang sedang diganti warnanya
    pilih: Option<PilihBentuk>,
    palet: Vec<([u8; 3], usize)>,
    ganti: Vec<([u8; 3], [u8; 3])>,
    banding: Banding,
}

struct PilihBentuk {
    nomor: usize,
    /// titik klik di layar: kotak warnanya muncul di dekat sini
    layar: egui::Pos2,
    /// titik di dalam bentuk (0..1)
    pos: [f32; 2],
    /// true = hanya bentuk ini, false = semua yang warnanya sama
    satu: bool,
}

impl PratVector {
    /// Semua warna hasil dengan penggantinya. Yang tidak diganti ikut didaftar supaya tidak terbawa warna mirip.
    fn peta(&self) -> Vec<([u8; 3], [u8; 3])> {
        if self.ganti.is_empty() {
            return Vec::new();
        }
        let baru = |c: &[u8; 3]| self.ganti.iter().find(|(a, _)| a == c).map_or(*c, |g| g.1);
        let mut v = self.ganti.clone();
        v.extend(self.palet.iter().filter(|(c, _)| !self.ganti.iter().any(|(a, _)| a == c)).map(|(c, _)| (*c, baru(c))));
        v
    }

    fn khusus(&self) -> HashMap<usize, [u8; 3]> {
        let t: Vec<_> = self.titik.iter().filter(|t| t.berkas == self.file).cloned().collect();
        alat::cari_titik(&self.bentuk, &t)
    }

    /// Pasang warna baru untuk bentuk terpilih (None = kembali ke warna asli).
    fn warnai(&mut self, baru: Option<[u8; 3]>) {
        let Some(p) = &self.pilih else { return };
        let asal = self.bentuk[p.nomor].warna;
        let (nomor, pos, satu) = (p.nomor, p.pos, p.satu);
        let (file, bentuk) = (self.file.clone(), &self.bentuk);
        // warna khusus bentuk ini selalu diganti; "semua" juga menimpa yang pernah diganti satu-satu
        self.titik.retain(|t| t.berkas != file || !alat::kena(bentuk, t.pos[0], t.pos[1]).is_some_and(|i| i == nomor || (!satu && bentuk[i].warna == asal)));
        if satu {
            if let Some(baru) = baru {
                self.titik.push(alat::TitikWarna { berkas: file, pos, asal, baru });
            }
        } else {
            self.ganti.retain(|(a, _)| *a != asal);
            if let Some(b) = baru.filter(|b| *b != asal) {
                self.ganti.push((asal, b));
            }
        }
    }

    /// Klik di gambar -> pilih bentuk, sorot tepinya, dan tampilkan kotak ganti warnanya.
    fn pilih_warna(&mut self, ui: &mut egui::Ui) {
        if let Some((layar, pos)) = self.banding.klik.take() {
            let satu = self.pilih.as_ref().is_some_and(|p| p.satu);
            self.pilih = alat::kena(&self.bentuk, pos[0], pos[1]).map(|nomor| PilihBentuk { nomor, layar, pos: alat::titik_dalam(&self.bentuk, nomor, pos), satu });
        }
        let garis = |i: usize| self.bentuk[i].garis.iter().cloned();
        let tunjuk = self.banding.tunjuk.and_then(|q| alat::kena(&self.bentuk, q[0], q[1]));
        self.banding.sorot_tunjuk = tunjuk.into_iter().flat_map(garis).collect();
        self.banding.ada_panel = self.pilih.is_some();
        let Some(p) = &self.pilih else {
            self.banding.sorot.clear();
            return;
        };
        let (nomor, mut satu, layar) = (p.nomor, p.satu, p.layar);
        let asal = self.bentuk[nomor].warna;
        self.banding.sorot = if satu { garis(nomor).collect() } else { (0..self.bentuk.len()).filter(|i| self.bentuk[*i].warna == asal).flat_map(garis).collect() };
        let kini = self.khusus().get(&nomor).copied().unwrap_or_else(|| self.ganti.iter().find(|(a, _)| *a == asal).map_or(asal, |g| g.1));
        let mut warna = kini;
        let (mut tutup, mut asli) = (ui.input(|i| i.key_pressed(egui::Key::Escape)), false);
        // di kanan gambar kalau muat, supaya gambarnya tidak tertutup
        let kotak = self.banding.kotak.unwrap_or(egui::Rect::NOTHING);
        let batas = ui.ctx().content_rect().shrink(8.0);
        let bingkai = self.banding.bingkai.unwrap_or(kotak);
        let di = if kotak.right() + LEBAR_PANEL_WARNA - 6.0 < bingkai.right() {
            egui::pos2(kotak.right() + 12.0, kotak.top() + 10.0)
        } else if layar.x > bingkai.center().x {
            // tidak muat: di sisi seberang yang diklik
            egui::pos2(bingkai.left() + 10.0, bingkai.top() + 10.0)
        } else {
            egui::pos2(bingkai.right() - 244.0, bingkai.top() + 10.0)
        };
        egui::Area::new(egui::Id::new("vector-warna")).order(egui::Order::Foreground).fixed_pos(di).constrain_to(batas).show(ui.ctx(), |ui| {
            egui::Frame::new().fill(tema::putih()).stroke(Stroke::new(tema::tebal(), tema::hitam())).corner_radius(4.0).inner_margin(12.0).show(ui, |ui| {
                let _alas = tema::Alas::panel(ui);
                ui.set_width(204.0);
                ui.spacing_mut().slider_width = 130.0;
                tema::centang(ui, &mut satu, "Bentuk ini saja");
                ui.add_space(2.0);
                // warna yang sudah ada di gambar, sekali klik
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(5.0);
                    for (c, _) in self.palet.iter().take(14) {
                        let (r, rr) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                        ui.painter().rect(r, 0.0, Color32::from_rgb(c[0], c[1], c[2]), Stroke::new(if warna == *c { 3.0 } else { 1.5 }, tema::hitam()), egui::StrokeKind::Inside);
                        if rr.on_hover_text(format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])).clicked() {
                            warna = *c;
                        }
                    }
                });
                tema::roda_warna(ui, &mut warna);
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    asli = tema::tombol(ui, "Warna asli");
                    tutup |= tema::tombol(ui, "Tutup");
                });
            });
        });
        if let Some(p) = &mut self.pilih {
            p.satu = satu;
        }
        if asli || warna != kini {
            self.warnai((!asli).then_some(warna));
            self.gambar_ulang(ui.ctx());
        }
        if tutup {
            self.pilih = None;
        }
    }

    fn perbarui(&mut self, ctx: &egui::Context, file: &Path, s: &alat::SetelanVector) {
        let r = self.slot.lock().unwrap().take();
        if let Some(r) = r {
            self.jalan = false;
            match r {
                Ok((asli, svg, bentuk)) => {
                    self.bentuk = bentuk;
                    self.pilih = None;
                    self.banding.bisa_klik = true;
                    self.palet = alat::palet(&svg);
                    self.asli = Some(asli);
                    self.svg = svg;
                    self.gambar_ulang(ctx);
                }
                Err(e) => self.banding.galat = Some(e),
            }
        }
        let kunci = format!("{}|{:?}|{}|{}|{}|{}", file.display(), s.gaya, s.buang_bintik, s.presisi_warna, s.halus, s.maks_warna);
        if kunci == self.kunci || self.jalan {
            return;
        }
        self.kunci = kunci;
        self.jalan = true;
        self.file = file.to_path_buf();
        // gambar lama tidak boleh diklik selagi yang baru dibuat
        self.pilih = None;
        self.bentuk.clear();
        let (f, s, slot, ctx) = (file.to_path_buf(), s.clone(), self.slot.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = (|| -> anyhow::Result<(image::RgbaImage, String, Vec<alat::Bentuk>)> {
                let img = alat::buka_kecil(&f, 900)?;
                let svg = alat::svg_dari(img.clone(), &s)?;
                let bentuk = alat::bentuk(&svg)?;
                Ok((img, svg, bentuk))
            })();
            *slot.lock().unwrap() = Some(r.map_err(|e| e.to_string()));
            ctx.request_repaint();
        });
    }

    fn gambar_ulang(&mut self, ctx: &egui::Context) {
        let Some(asli) = &self.asli else { return };
        let svg = alat::warnai(&self.svg, &self.peta(), &self.khusus());
        let cara = self.tampilan;
        match alat::raster_svg(&alat::bergaris(&svg, cara, 1.3 / asli.width() as f32), asli.width(), asli.height()) {
            Ok(v) => {
                self.banding.pasang(ctx, ke_warna(asli.clone()), ke_warna(v));
                if cara == alat::TampilVector::Warna {
                    self.banding.set_svg(Some(svg));
                } else {
                    // tebal garisnya tetap walau di-zoom
                    self.banding.set_ulang(Some(Arc::new(move |u, w, ow, oh| alat::raster_svg_bagian(&alat::bergaris(&svg, cara, 1.5 * w / ow as f32), u, w, ow, oh))), 0.0);
                }
            }
            Err(e) => self.banding.galat = Some(e.to_string()),
        }
    }
}

/// Pratinjau upscale cepat: potongan tengah gambar terpilih diperbesar dengan setelan sekarang.
#[derive(Default)]
struct PratUpscale {
    kunci: String,
    jalan: bool,
    slot: Arc<Mutex<Option<Result<(image::RgbaImage, image::RgbaImage), String>>>>,
    banding: Banding,
}

impl PratUpscale {
    fn perbarui(&mut self, ctx: &egui::Context, file: &Path, s: &alat::SetelanUpscale) {
        let r = self.slot.lock().unwrap().take();
        if let Some(r) = r {
            self.jalan = false;
            match r {
                Ok((a, b)) => self.banding.pasang(ctx, ke_warna(a), ke_warna(b)),
                Err(e) => self.banding.galat = Some(e),
            }
        }
        let kunci = format!("{}|{}|{}|{}", file.display(), s.mesin, s.kali, s.pertajam);
        if kunci == self.kunci || self.jalan {
            return;
        }
        self.kunci = kunci;
        self.jalan = true;
        let (f, s, slot, ctx) = (file.to_path_buf(), s.clone(), self.slot.clone(), ctx.clone());
        std::thread::spawn(move || {
            let kerja = std::env::temp_dir().join("ivy_pratinjau_upscale");
            let r = alat::pratinjau_upscale(&f, &s, &kerja).map_err(|e| e.to_string());
            *slot.lock().unwrap() = Some(r);
            ctx.request_repaint();
        });
    }
}

// ------------------------------------------------------------------ pratinjau halftone

#[derive(Default)]
struct PratHalftone {
    file: PathBuf,
    asli: Option<Arc<image::RgbaImage>>,
    kunci: Option<(crate::halftone::Setelan, bool)>,
    jalan: bool,
    slot: Arc<Mutex<Option<Result<HasilHalftone, String>>>>,
    /// lihat hasil DTF di atas papan catur, bukan warna kaos
    papan: bool,
    banding: Banding,
}

struct HasilHalftone {
    file: PathBuf,
    asli: Arc<image::RgbaImage>,
    b: image::RgbaImage,
    siap: Arc<crate::halftone::Siap>,
    alas: Option<[u8; 3]>,
}

impl PratHalftone {
    fn perbarui(&mut self, ctx: &egui::Context, file: &Path, s: &crate::halftone::Setelan) {
        let r = self.slot.lock().unwrap().take();
        if let Some(r) = r {
            self.jalan = false;
            match r {
                Ok(h) => {
                    let a = if h.asli.width().max(h.asli.height()) > 1400 { image::DynamicImage::ImageRgba8((*h.asli).clone()).thumbnail(1400, 1400).to_rgba8() } else { (*h.asli).clone() };
                    self.banding.pasang(ctx, ke_warna(a), ke_warna(h.b));
                    let (siap, alas) = (h.siap, h.alas);
                    self.banding.set_ulang(Some(Arc::new(move |u, w, ow, oh| siap.layar(u, w, ow, oh, alas))), 1.01);
                    self.asli = Some(h.asli);
                    self.file = h.file;
                }
                Err(e) => self.banding.galat = Some(e),
            }
        }
        let kunci = (s.clone(), self.papan);
        if self.jalan || (self.kunci.as_ref() == Some(&kunci) && self.file == file) || (self.banding.galat.is_some() && self.kunci.as_ref() == Some(&kunci)) {
            return;
        }
        let sama = self.file == file;
        if !sama {
            self.asli = None;
        }
        self.kunci = Some(kunci);
        self.jalan = true;
        let (f, s, slot, ctx, asli) = (file.to_path_buf(), s.clone(), self.slot.clone(), ctx.clone(), self.asli.clone());
        let alas = if s.mode == crate::halftone::Mode::Dtf && !self.papan { Some(s.kaos) } else { None };
        std::thread::spawn(move || {
            let r = (|| -> anyhow::Result<HasilHalftone> {
                let asli = match asli {
                    Some(a) => a,
                    None => Arc::new(alat::buka_kecil(&f, 2400)?),
                };
                let siap = Arc::new(crate::halftone::siapkan((*asli).clone(), &s));
                let k = 1400.0 / asli.width().max(asli.height()) as f32;
                let (w, h) = (((asli.width() as f32 * k) as u32).max(1), ((asli.height() as f32 * k) as u32).max(1));
                let b = siap.layar((0.0, 0.0), 1.0, w, h, alas)?;
                Ok(HasilHalftone { file: f, asli, b, siap, alas })
            })();
            *slot.lock().unwrap() = Some(r.map_err(|e| format!("{e:#}")));
            ctx.request_repaint();
        });
    }
}

// ------------------------------------------------------------------ alat gambar

#[derive(Default)]
struct HalAlat {
    file: Vec<PathBuf>,
    keluar: Option<PathBuf>,
    tugas: Tugas,
    /// pasangan (asli, hasil) yang sudah jadi, untuk dibandingkan
    hasil: Arc<Mutex<Vec<(PathBuf, PathBuf)>>>,
    lihat: usize,
    banding: Banding,
    /// status per file (urut sama dengan `file`)
    status: Arc<Mutex<Vec<StatusFile>>>,
    /// file yang sedang dilihat di pratinjau
    pilih: usize,
}

impl HalAlat {
    fn pilih_file(&mut self, ui: &mut egui::Ui, nama_folder: &str) {
        tema::kotak(ui, |ui| {
            tema::langkah(ui, 1, "Pilih gambar");
            ui.horizontal_wrapped(|ui| {
                if tema::tombol(ui, "Pilih gambar") {
                    let f = pilih_gambar(true);
                    if !f.is_empty() {
                        self.ganti_file(f);
                    }
                }
                if tema::tombol(ui, "Ambil satu folder") {
                    if let Some(d) = rfd::FileDialog::new().pick_folder() {
                        self.ganti_file(alat::gambar_di(&d));
                    }
                }
                if self.file.is_empty() {
                    ui.label(RichText::new("Belum ada gambar.").color(tema::redup()));
                } else {
                    tema::lencana(ui, &format!("{} file", self.file.len()), tema::stabilo());
                }
            });
            self.daftar(ui);
            let bawaan = self.file.first().and_then(|p| p.parent()).map(|d| d.join(nama_folder));
            if let Some(k) = self.keluar.clone().or(bawaan) {
                ui.add_space(6.0);
                tema::label(ui, "Simpan ke");
                tema::jalur(ui, &k.display().to_string());
                ui.add_space(4.0);
                ui.horizontal(|ui| {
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

    fn ganti_file(&mut self, f: Vec<PathBuf>) {
        *self.status.lock().unwrap() = vec![StatusFile::Menunggu; f.len()];
        self.file = f;
        self.pilih = 0;
        self.hasil.lock().unwrap().clear();
    }

    /// Daftar file dengan status; klik untuk melihat di pratinjau.
    fn daftar(&mut self, ui: &mut egui::Ui) {
        if self.file.is_empty() {
            return;
        }
        let st = self.status.lock().unwrap().clone();
        ui.add_space(8.0);
        egui::ScrollArea::vertical().id_salt("daftar-file").max_height(176.0).auto_shrink([false, true]).show(ui, |ui| {
            for (i, f) in self.file.iter().enumerate() {
                let (teks, warna) = match st.get(i).cloned().unwrap_or(StatusFile::Menunggu) {
                    StatusFile::Menunggu => ("menunggu".to_string(), tema::redup()),
                    StatusFile::Jalan(p) => (format!("{:.0}%", p * 100.0), tema::ungu()),
                    StatusFile::Selesai(_) => ("selesai".to_string(), tema::hitam()),
                    StatusFile::Gagal(_) => ("gagal".to_string(), tema::merah()),
                };
                let aktif = i == self.pilih;
                let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
                let isi = if aktif { tema::stabilo() } else if resp.hovered() { tema::lunak() } else { tema::putih() };
                ui.painter().rect(r, 0.0, isi, Stroke::new(1.0, if aktif { tema::hitam() } else { tema::lunak() }), egui::StrokeKind::Inside);
                let nama = f.file_name().unwrap_or_default().to_string_lossy().to_string();
                let mut job = egui::text::LayoutJob::simple_singleline(nama, egui::FontId::proportional(13.0), tema::hitam());
                job.wrap = egui::text::TextWrapping { max_width: r.width() - 96.0, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
                let g1 = ui.painter().layout_job(job);
                ui.painter().galley(egui::pos2(r.min.x + 8.0, r.center().y - g1.size().y / 2.0), g1, tema::hitam());
                ui.painter().text(egui::pos2(r.max.x - 8.0, r.center().y), egui::Align2::RIGHT_CENTER, teks, tema::f_tebal(11.0), warna);
                if resp.clicked() {
                    self.pilih = i;
                }
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
        });
    }

    fn folder_keluar(&self, nama: &str) -> Option<PathBuf> {
        self.keluar.clone().or_else(|| self.file.first().and_then(|p| p.parent()).map(|d| d.join(nama)))
    }

    fn jalankan<F>(&self, ctx: &egui::Context, nama: &str, f: F)
    where
        F: Fn(&Path, &Path, usize, &dyn Fn(f32)) -> anyhow::Result<PathBuf> + Send + 'static,
    {
        let Some(out) = self.folder_keluar(nama) else { return };
        let file = self.file.clone();
        let hasil = self.hasil.clone();
        hasil.lock().unwrap().clear();
        let status = self.status.clone();
        *status.lock().unwrap() = vec![StatusFile::Menunggu; file.len()];
        let ctx2 = ctx.clone();
        mulai(&self.tugas, ctx, move |t| {
            let n = file.len().max(1);
            for (i, p) in file.iter().enumerate() {
                let w = std::time::Instant::now();
                let nama = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                {
                    let mut k = t.lock().unwrap();
                    k.sedang = format!("{} / {n}  {nama}", i + 1);
                    k.progres = i as f32 / n as f32;
                }
                let tt = t.clone();
                let c2 = ctx2.clone();
                let st2 = status.clone();
                st2.lock().unwrap()[i] = StatusFile::Jalan(0.0);
                let lapor = move |f: f32| {
                    tt.lock().unwrap().progres = (i as f32 + f.clamp(0.0, 1.0)) / n as f32;
                    st2.lock().unwrap()[i] = StatusFile::Jalan(f.clamp(0.0, 1.0));
                    c2.request_repaint();
                };
                match f(p, &out, i, &lapor) {
                    Ok(o) => {
                        catat(t, format!("OK  {} ({:.1} dtk)", o.file_name().unwrap().to_string_lossy(), w.elapsed().as_secs_f32()));
                        status.lock().unwrap()[i] = StatusFile::Selesai(o.clone());
                        hasil.lock().unwrap().push((p.clone(), o));
                    }
                    Err(e) => {
                        status.lock().unwrap()[i] = StatusFile::Gagal(e.to_string());
                        catat(t, format!("GAGAL {}: {e}", p.display()));
                    }
                }
                t.lock().unwrap().progres = (i + 1) as f32 / n as f32;
            }
            catat(t, "Selesai.");
        });
    }

    /// Upscale semua file sekaligus (AI: satu kali jalan untuk semua file).
    fn jalankan_upscale(&self, ctx: &egui::Context, s: alat::SetelanUpscale) {
        let Some(out) = self.folder_keluar("IVY_UPSCALE") else { return };
        let file = self.file.clone();
        let hasil = self.hasil.clone();
        hasil.lock().unwrap().clear();
        let status = self.status.clone();
        *status.lock().unwrap() = vec![StatusFile::Menunggu; file.len()];
        let ctx2 = ctx.clone();
        mulai(&self.tugas, ctx, move |t| {
            let n = file.len().max(1);
            let w = std::time::Instant::now();
            t.lock().unwrap().sedang = format!("0 / {n}");
            let (st, tt, c2) = (status.clone(), t.clone(), ctx2.clone());
            let lapor = move |i: usize, f: f32| {
                let jumlah: f32 = {
                    let mut sv = st.lock().unwrap();
                    if let Some(x) = sv.get_mut(i) {
                        *x = StatusFile::Jalan(f.clamp(0.0, 1.0));
                    }
                    sv.iter().map(|x| match x {
                        StatusFile::Jalan(p) => *p,
                        StatusFile::Menunggu => 0.0,
                        _ => 1.0,
                    }).sum()
                };
                let mut k = tt.lock().unwrap();
                k.progres = jumlah / n as f32;
                k.sedang = format!("{:.0} / {n} file", jumlah.floor());
                c2.request_repaint();
            };
            let r = alat::upscale_banyak(&file, &out, &s, &lapor);
            for (i, (p, r)) in file.iter().zip(r).enumerate() {
                match r {
                    Ok(o) => {
                        catat(t, format!("OK  {}", o.file_name().unwrap_or_default().to_string_lossy()));
                        status.lock().unwrap()[i] = StatusFile::Selesai(o.clone());
                        hasil.lock().unwrap().push((p.clone(), o));
                    }
                    Err(e) => {
                        status.lock().unwrap()[i] = StatusFile::Gagal(e.to_string());
                        catat(t, format!("GAGAL {}: {e}", p.display()));
                    }
                }
            }
            t.lock().unwrap().progres = 1.0;
            catat(t, format!("Selesai dalam {:.0} dtk.", w.elapsed().as_secs_f32()));
        });
    }

    fn tombol(&self, ui: &mut egui::Ui, teks: &str) -> bool {
        let siap = !self.file.is_empty() && !self.tugas.lock().unwrap().jalan;
        tema::tombol_utama(ui, siap, teks)
    }
}

impl App {
    fn hal_vector(&mut self, ui: &mut egui::Ui) {
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Vector)), "Vector", "Gambar PNG/JPG jadi SVG yang bisa dibuka di Corel. Mesin vtracer, jalan di komputer ini.");
        ui.add_space(8.0);
        let ctx = ui.ctx().clone();
        #[cfg(debug_assertions)]
        if self.vector.file.is_empty() {
            if let Some(p) = gambar_uji() {
                self.vector.ganti_file(vec![p]);
            }
        }
        // pratinjau otomatis dari gambar yang dipilih, ikut setelan
        if let Some(f) = self.vector.file.get(self.vector.pilih).cloned() {
            self.prat_vec.perbarui(&ctx, &f, &self.set_vector);
        }
        let mut jalan = false;
        tata_alat(
            ui,
            self,
            "vector",
            |ui, a| {
                a.vector.pilih_file(ui, "IVY_VECTOR");
                let s = &mut a.set_vector;
                tema::kotak(ui, |ui| {
                    tema::langkah(ui, 2, "Setelan");
                    tema::label(ui, "Jenis gambar");
                    tema::pilihan(ui, &mut s.gaya, &[
                        (alat::GayaVector::Warna, "Desain"),
                        (alat::GayaVector::HitamPutih, "Logo / garis"),
                        (alat::GayaVector::Foto, "Foto"),
                    ]);
                    if s.gaya != alat::GayaVector::HitamPutih {
                        ui.add_space(12.0);
                        tema::label(ui, "Jumlah warna");
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            for (n, t) in [(crate::bersih::OTOMATIS, "Otomatis"), (2, "2"), (3, "3"), (4, "4"), (6, "6"), (8, "8"), (12, "12"), (16, "16"), (0, "Bebas")] {
                                if tema::chip(ui, t, s.maks_warna == n) {
                                    s.maks_warna = n;
                                }
                            }
                        });
                        ui.label(
                            RichText::new("Otomatis = Ivy menghitung sendiri warna utamanya. Makin sedikit makin bersih, cocok untuk sablon dan Corel. Bebas = semua gradasi ikut jadi warna.")
                                .small()
                                .color(tema::redup()),
                        );
                    }
                    ui.add_space(12.0);
                    egui::Grid::new("vec").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                        tema::label(ui, "Buang bintik");
                        tema::geser(ui, &mut s.buang_bintik, 0..=32, 0, " px");
                        ui.end_row();
                        if s.maks_warna == 0 && s.gaya != alat::GayaVector::HitamPutih {
                            tema::label(ui, "Ketelitian warna");
                            tema::geser(ui, &mut s.presisi_warna, 1..=8, 0, "");
                            ui.end_row();
                        }
                        tema::label(ui, "Bentuk garis");
                        tema::pilihan(ui, &mut s.halus, &[(true, "Halus"), (false, "Tajam")]);
                        ui.end_row();
                    });
                });
                ui.add_space(12.0);
                // warna hasil
                let k = tema::kotak(ui, |ui| {
                    tema::langkah(ui, 3, "Warna");
                    let ctx = ui.ctx().clone();
                    let pv = &mut a.prat_vec;
                    if pv.palet.is_empty() {
                        ui.label(RichText::new("Pilih gambar dulu: warna hasil vector muncul di sini dan bisa diganti.").color(tema::redup()));
                    } else {
                        ui.label(RichText::new("Klik kotak warna di sini, atau klik langsung gambarnya. Berlaku juga saat disimpan.").small().color(tema::redup()));
                        ui.add_space(6.0);
                        let mut ubah = false;
                        ui.horizontal_wrapped(|ui| {
                            for (asal, _) in pv.palet.iter().take(32) {
                                let mut c = pv.ganti.iter().find(|(a, _)| a == asal).map(|(_, b)| *b).unwrap_or(*asal);
                                if ui.color_edit_button_srgb(&mut c).changed() {
                                    pv.ganti.retain(|(a, _)| a != asal);
                                    if c != *asal {
                                        pv.ganti.push((*asal, c));
                                    }
                                    ubah = true;
                                }
                            }
                        });
                        if !pv.ganti.is_empty() || pv.titik.iter().any(|t| t.berkas == pv.file) {
                            ui.add_space(6.0);
                            if tema::tombol(ui, "Kembalikan warna asli") {
                                pv.ganti.clear();
                                let file = pv.file.clone();
                                pv.titik.retain(|t| t.berkas != file);
                                ubah = true;
                            }
                        }
                        if ubah {
                            pv.gambar_ulang(&ctx);
                        }
                    }
                    ui.min_rect()
                });
                tur::tandai_gulir(ui, "vec-warna", k);
            },
            |ui, a| {
                tema::kotak(ui, |ui| {
                    let n = a.vector.file.len();
                    let teks = if n > 1 { format!("Jadikan SVG ({n} file)") } else { "Jadikan SVG".to_string() };
                    jalan = a.vector.tombol(ui, &teks);
                    tampil_tugas_ringkas(ui, &a.vector.tugas);
                });
            },
            |ui, a| {
                let sibuk = a.prat_vec.jalan.then_some("membuat vector…");
                kepala_pratinjau(ui, "Pratinjau", &a.vector.file, &mut a.vector.pilih, sibuk);
                let pv = &mut a.prat_vec;
                if !pv.svg.is_empty() {
                    if tema::pilihan(ui, &mut pv.tampilan, &[(alat::TampilVector::Warna, "Warna"), (alat::TampilVector::WarnaGaris, "+ Garis"), (alat::TampilVector::Garis, "Garis saja")]) {
                        pv.gambar_ulang(&ctx);
                    }
                    ui.add_space(6.0);
                }
                let t = (ui.available_height() - 92.0).max(120.0);
                pv.banding.tampil(ui, "Asli", "Vector", t);
                pv.pilih_warna(ui);
                if !a.prat_vec.svg.is_empty() {
                    let bentuk = a.prat_vec.svg.matches("<path").count();
                    ui.label(
                        RichText::new(format!(
                            "{} warna, {} bentuk, sekitar {} KB (dihitung dari pratinjau 900 px)",
                            a.prat_vec.palet.len(),
                            bentuk,
                            a.prat_vec.svg.len() / 1024
                        ))
                        .font(tema::f_tebal(12.0)),
                    );
                }
            },
        );
        if jalan {
            let mut s = self.set_vector.clone();
            s.ganti_warna = self.prat_vec.peta();
            s.ganti_titik = self.prat_vec.titik.clone();
            self.vector.jalankan(ui.ctx(), "IVY_VECTOR", move |p, out, _, _f| alat::vectorkan(p, out, &s));
        }
    }

    fn hal_halftone(&mut self, ui: &mut egui::Ui) {
        use crate::halftone::{self, Bentuk, Mode};
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Halftone)), "Halftone & DTF", "Gambar jadi raster: titik, garis, kotak, gelombang, butiran dan lainnya. Untuk sablon DTF, warna kaos dilubangi jadi raster transparan. Hasilnya PNG 300 DPI.");
        ui.add_space(8.0);
        let ctx = ui.ctx().clone();
        #[cfg(debug_assertions)]
        if self.halftone.file.is_empty() {
            if let Some(p) = gambar_uji() {
                self.halftone.ganti_file(vec![p]);
                if std::env::var("IVY_DTF").is_ok() {
                    self.set_ht.mode = Mode::Dtf;
                }
            }
        }
        if let Some(f) = self.halftone.file.get(self.halftone.pilih).cloned() {
            self.prat_ht.perbarui(&ctx, &f, &self.set_ht);
        }
        let (mut jalan, mut ke_layout) = (false, None);
        tata_alat(
            ui,
            self,
            "halftone",
            |ui, a| {
                a.halftone.pilih_file(ui, "IVY_HALFTONE");
                let s = &mut a.set_ht;
                let k = tema::kotak(ui, |ui| {
                    tema::langkah(ui, 2, "Jenis hasil");
                    tema::pilihan(ui, &mut s.mode, &[(Mode::Seni, "Halftone"), (Mode::Dtf, "Raster DTF")]);
                    ui.label(RichText::new(match s.mode {
                        Mode::Seni => "Motif bergaya raster. Bisa langsung dipakai jadi mentahan layout.",
                        Mode::Dtf => "Warna kaos jadi tembus pandang, gradasinya jadi raster. Sablon lebih tipis dan tidak kaku.",
                    }).small().color(tema::redup()));
                    ui.min_rect()
                });
                tur::tandai(ui.ctx(), "ht-jenis", k);
                ui.add_space(12.0);
                let redup = |ui: &mut egui::Ui, t: &str| ui.label(RichText::new(t).small().color(tema::redup()));
                if s.mode == Mode::Seni {
                    tema::kotak(ui, |ui| {
                        tema::langkah(ui, 3, "Raster");
                        tema::label(ui, "Bentuk");
                        pilih_raster(ui, &mut s.bentuk, true);
                        ui.add_space(10.0);
                        egui::Grid::new("ht").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                            tema::label(ui, "Jarak");
                            tema::geser(ui, &mut s.jarak, 0.8..=15.0, 1, " mm");
                            ui.end_row();
                            if !matches!(s.bentuk, Bentuk::Lingkaran | Bentuk::Butir) {
                                tema::label(ui, "Putar");
                                tema::geser(ui, &mut s.putar, 0.0..=180.0, 0, "°");
                                ui.end_row();
                            }
                            tema::label(ui, "Terang");
                            tema::geser(ui, &mut s.terang, -50.0..=50.0, 0, "");
                            ui.end_row();
                            tema::label(ui, "Kontras");
                            tema::geser(ui, &mut s.kontras, -40.0..=50.0, 0, "");
                            ui.end_row();
                            tema::label(ui, "Lebar cetak");
                            tema::geser(ui, &mut s.lebar_seni, 5.0..=150.0, 0, " cm");
                            ui.end_row();
                        });
                    });
                    ui.add_space(12.0);
                    tema::kotak(ui, |ui| {
                        tema::langkah(ui, 4, "Warna");
                        tema::label(ui, "Raster mengisi bagian");
                        tema::pilihan(ui, &mut s.balik, &[(false, "Gelap"), (true, "Terang")]);
                        ui.add_space(10.0);
                        tema::label(ui, "Warna raster");
                        ui.horizontal(|ui| {
                            tema::pilihan(ui, &mut s.warna_asli, &[(false, "Satu warna"), (true, "Warna asli")]);
                            if !s.warna_asli {
                                ui.color_edit_button_srgb(&mut s.tinta);
                            }
                        });
                        ui.add_space(10.0);
                        tema::label(ui, "Latar");
                        ui.horizontal(|ui| {
                            tema::pilihan(ui, &mut s.transparan, &[(false, "Warna"), (true, "Transparan")]);
                            if !s.transparan {
                                ui.color_edit_button_srgb(&mut s.latar);
                            }
                        });
                        if !s.warna_asli && !s.transparan {
                            ui.add_space(10.0);
                            if tema::tombol(ui, "Tukar warna raster dan latar") {
                                std::mem::swap(&mut s.tinta, &mut s.latar);
                            }
                        }
                    });
                } else {
                    tema::kotak(ui, |ui| {
                        tema::langkah(ui, 3, "Warna kaos");
                        ui.horizontal_wrapped(|ui| {
                            for (nama, w) in [("Hitam", [0, 0, 0]), ("Putih", [255, 255, 255]), ("Navy", [24, 32, 66]), ("Merah", [176, 24, 36]), ("Abu", [150, 152, 156])] {
                                let (r, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                                let aktif = s.kaos == w;
                                ui.painter().rect(r, 6.0, Color32::from_rgb(w[0], w[1], w[2]), Stroke::new(if aktif { 3.5 } else { 1.0 }, if aktif { tema::ungu() } else { tema::redup() }), egui::StrokeKind::Inside);
                                if resp.on_hover_text(nama).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    s.kaos = w;
                                }
                            }
                            ui.color_edit_button_srgb(&mut s.kaos);
                        });
                        ui.add_space(6.0);
                        if let Some(img) = &a.prat_ht.asli {
                            if tema::tombol(ui, "Samakan dengan latar gambar") {
                                if let Some(w) = halftone::warna_latar(img) {
                                    s.kaos = w;
                                }
                            }
                        }
                        redup(ui, "Warna ini yang dilubangi. Pakai warna kaos aslinya; kalau latar gambarnya sedikit beda, samakan dulu.");
                    });
                    ui.add_space(12.0);
                    tema::kotak(ui, |ui| {
                        tema::langkah(ui, 4, "Raster");
                        tema::label(ui, "Bentuk");
                        pilih_raster(ui, &mut s.raster, false);
                        ui.add_space(10.0);
                        tema::label(ui, "Kerapatan (LPI)");
                        tema::pilihan(ui, &mut s.lpi, &[(20, "20"), (25, "25"), (30, "30"), (35, "35"), (40, "40"), (45, "45")]);
                        redup(ui, "Makin kecil angkanya, rasternya makin besar dan mudah menempel.");
                        ui.add_space(10.0);
                        egui::Grid::new("dtf").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                            tema::label(ui, "Jangkauan");
                            tema::geser(ui, &mut s.jangkauan, 5.0..=100.0, 0, "%");
                            ui.end_row();
                            tema::label(ui, "Tebal raster");
                            tema::geser(ui, &mut s.berat, -50.0..=50.0, 0, "");
                            ui.end_row();
                            tema::label(ui, "Lebar cetak");
                            tema::geser(ui, &mut s.lebar_dtf, 3.0..=60.0, 1, " cm");
                            ui.end_row();
                        });
                        redup(ui, "Jangkauan kecil: hanya warna yang mirip kaos jadi titik, sisanya tetap penuh.");
                    });
                }
            },
            |ui, a| {
                tema::kotak(ui, |ui| {
                    let n = a.halftone.file.len();
                    let teks = if n > 1 { format!("Simpan PNG ({n} file)") } else { "Simpan PNG".to_string() };
                    ui.horizontal_wrapped(|ui| {
                        jalan = a.halftone.tombol(ui, &teks);
                        let jadi = match a.halftone.status.lock().unwrap().get(a.halftone.pilih) {
                            Some(StatusFile::Selesai(o)) => Some(o.clone()),
                            _ => None,
                        };
                        if let Some(o) = jadi {
                            if a.set_ht.mode == Mode::Seni && tema::tombol(ui, "Pakai di Layout") {
                                ke_layout = Some(o);
                            }
                        }
                    });
                    tampil_tugas_ringkas(ui, &a.halftone.tugas);
                });
            },
            |ui, a| {
                let sibuk = a.prat_ht.jalan.then_some("membuat titik…");
                kepala_pratinjau(ui, "Pratinjau", &a.halftone.file, &mut a.halftone.pilih, sibuk);
                let dtf = a.set_ht.mode == Mode::Dtf;
                if dtf {
                    ui.horizontal(|ui| {
                        tema::label(ui, "Lihat di atas");
                        tema::pilihan(ui, &mut a.prat_ht.papan, &[(false, "Warna kaos"), (true, "Transparan")]);
                    });
                    ui.add_space(6.0);
                }
                let t = (ui.available_height() - 92.0).max(120.0);
                a.prat_ht.banding.tampil(ui, "Asli", if dtf { "DTF" } else { "Halftone" }, t);
                if let Some(img) = &a.prat_ht.asli {
                    let (w, h) = a.set_ht.ukuran(img.width(), img.height());
                    ui.label(
                        RichText::new(format!("Hasil {:.0} x {:.0} cm, {w} x {h} px, 300 DPI", a.set_ht.lebar_cm(), h as f64 / halftone::DPI * 2.54)).font(tema::f_tebal(12.0)),
                    );
                }
            },
        );
        if jalan {
            let s = self.set_ht.clone();
            self.halftone.jalankan(ui.ctx(), "IVY_HALFTONE", move |p, out, _, f| halftone::buat(p, out, &s, f));
        }
        if let Some(p) = ke_layout {
            self.layout.buka(&ctx, p, [None, None]);
            self.hal = Hal::Layout;
        }
    }

    fn hal_upscale(&mut self, ui: &mut egui::Ui) {
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Upscale)), "Upscale", "Perbesar mentahan yang kecil sebelum dilayout. Pakai AI di komputer ini, tanpa internet.");
        ui.add_space(8.0);
        let folder_ai = self.data.parent().unwrap_or(&self.data).join("ai");
        let ada_ai = alat::ai_tersedia(&folder_ai);
        self.set_upscale.folder_ai = folder_ai;
        let ctx = ui.ctx().clone();
        // pratinjau: hasil yang sudah jadi kalau ada, selain itu potongan kecil yang diperbesar cepat
        let pilih = self.upscale.file.get(self.upscale.pilih).cloned();
        let jadi = match self.upscale.status.lock().unwrap().get(self.upscale.pilih) {
            Some(StatusFile::Selesai(o)) => Some(o.clone()),
            _ => None,
        };
        if let (Some(f), None) = (&pilih, &jadi) {
            self.prat_ups.perbarui(&ctx, f, &self.set_upscale);
        }
        let mut jalan = false;
        tata_alat(
            ui,
            self,
            "upscale",
            |ui, a| {
                a.upscale.pilih_file(ui, "IVY_UPSCALE");
                let s = &mut a.set_upscale;
                tema::kotak(ui, |ui| {
                    tema::langkah(ui, 2, "Setelan");
                    tema::label(ui, "Mesin");
                    tema::pilihan(ui, &mut s.mesin, &[("ai".to_string(), "AI desain"), ("ai-detail".to_string(), "AI detail"), ("biasa".to_string(), "Biasa")]);
                    ui.label(RichText::new(match (ada_ai, s.mesin.as_str()) {
                        (false, m) if m != "biasa" => "File AI tidak ditemukan di folder ai, otomatis pakai cara biasa.",
                        (_, "ai") => "Cocok untuk motif desain/ilustrasi. Banyak file diproses sekali jalan, jadi lebih cepat.",
                        (_, "ai-detail") => "Lebih detail untuk motif mirip foto, tapi jauh lebih lambat.",
                        _ => "Paling cepat, hasil lebih lembut.",
                    }).small().color(tema::redup()));
                    if ada_ai && s.mesin != "biasa" && alat::ai_gagal() {
                        ui.label(RichText::new("AI tidak bisa jalan di PC ini, jadi hasilnya dibuat dengan cara biasa. Coba perbarui driver kartu grafis, atau upscale di PC lain.").small().color(tema::merah()));
                    }
                    ui.add_space(10.0);
                    egui::Grid::new("ups").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                        tema::label(ui, "Perbesar");
                        tema::pilihan(ui, &mut s.kali, &[(2, "2x"), (3, "3x"), (4, "4x")]);
                        ui.end_row();
                        tema::label(ui, "Format");
                        tema::pilihan(ui, &mut s.format, &[("png".to_string(), "PNG"), ("jpg".to_string(), "JPG")]);
                        ui.end_row();
                        if s.mesin == "biasa" {
                            tema::label(ui, "Pertajam");
                            tema::centang(ui, &mut s.pertajam, "Tambah ketajaman");
                            ui.end_row();
                        }
                    });
                });
            },
            |ui, a| {
                tema::kotak(ui, |ui| {
                    let n = a.upscale.file.len();
                    let teks = if n > 1 { format!("Perbesar ({n} file)") } else { "Perbesar".to_string() };
                    jalan = a.upscale.tombol(ui, &teks);
                    tampil_tugas_ringkas(ui, &a.upscale.tugas);
                });
            },
            |ui, a| {
                let sibuk = (jadi.is_none() && a.prat_ups.jalan).then_some("membuat pratinjau…");
                kepala_pratinjau(ui, "Pratinjau", &a.upscale.file, &mut a.upscale.pilih, sibuk);
                let t = (ui.available_height() - 92.0).max(120.0);
                match (&pilih, &jadi) {
                    (Some(f), Some(o)) => {
                        a.upscale.banding.muat_file(ui.ctx(), f, o);
                        a.upscale.banding.tampil(ui, "Asli", "Upscale", t);
                    }
                    _ => {
                        a.prat_ups.banding.tampil(ui, "Asli", "Hasil", t);
                        if pilih.is_some() {
                            ui.label(
                                RichText::new("Pratinjau potongan tengah 320 px supaya cepat. Gambar penuh diproses saat tombol Perbesar.")
                                    .small()
                                    .color(tema::redup()),
                            );
                        }
                    }
                }
            },
        );
        if jalan {
            let s = self.set_upscale.clone();
            self.upscale.jalankan_upscale(ui.ctx(), s);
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
                tema::geser(ui, &mut s.kualitas_jpg, 50..=100, 0, "");
                ui.end_row();
                tema::label(ui, "Sisi terpanjang");
                tema::angka(ui, &mut s.sisi_maks, 10.0, Some(0..=20000), None, " px").on_hover_text("0 = ukuran tetap");
                ui.end_row();
                tema::label(ui, "Pola nama");
                tema::isian(ui, egui::TextEdit::singleline(&mut s.pola_nama).desired_width(320.0).hint_text("contoh: LC-{no}_{nama}   kosong = nama asli"));
                ui.end_row();
                tema::label(ui, "Nomor mulai");
                tema::angka(ui, &mut s.no_mulai, 1.0, Some(0..=100000), None, "");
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
            self.konversi.jalankan(ui.ctx(), "IVY_KONVERSI", move |p, out, i, _f| alat::konversi(p, out, &s, s.no_mulai + i, lebar));
        }
    }

    fn hal_toko(&mut self, ui: &mut egui::Ui) {
        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Toko)), "Toko", "Tiap toko bisa punya set pola, setelan layout, folder hasil dan mockup sendiri.");
        tema::kotak(ui, |ui| {
            ui.horizontal(|ui| {
                tema::label(ui, "Nama kamu");
                tema::isian(ui, egui::TextEdit::singleline(&mut self.setelan.pemakai).desired_width(240.0).hint_text("dipakai untuk sapaan di beranda"));
            });
        });
        ui.add_space(12.0);
        let set_pola = data::set_pola_tersedia(&self.data);
        let configs = data::config_tersedia(&self.data);
        let mut hapus = None;
        let n = self.setelan.toko.len();
        let aktif = self.setelan.toko_aktif;
        for (i, t) in self.setelan.toko.iter_mut().enumerate() {
            tema::kotak_warna(ui, if i == aktif { tema::putih().lerp_to_gamma(tema::stabilo(), 0.12) } else { tema::putih() }, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                    tema::ubin_ikon(ui.painter(), r, tema::Ikon::Toko, if i == aktif { tema::stabilo() } else { tema::ungu_muda() });
                    ui.label(RichText::new(tema::kap(&t.nama)).font(tema::f_judul(24.0)));
                    if i == aktif {
                        tema::lencana(ui, "aktif", tema::stabilo());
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
                    tema::isian(ui, egui::TextEdit::singleline(&mut t.nama).desired_width(320.0));
                    ui.end_row();
                    tema::label(ui, "Set pola");
                    let kini = t.set_pola.clone();
                    tema::turun(ui, ("pola", i), 320.0, &kini, |ui| {
                        for s in &set_pola {
                            ui.selectable_value(&mut t.set_pola, s.clone(), s);
                        }
                    });
                    ui.end_row();
                    tema::label(ui, "Setelan layout");
                    let kini = t.config.clone();
                    tema::turun(ui, ("cfg", i), 320.0, &kini, |ui| {
                        for s in &configs {
                            ui.selectable_value(&mut t.config, s.clone(), s);
                        }
                    });
                    ui.end_row();
                    tema::label(ui, "Isi tepi panel");
                    tema::pilihan(ui, &mut t.isi_tepi, &[("cermin".to_string(), "Cermin (seamless)"), ("ubin".to_string(), "Ulang biasa"), ("kosong".to_string(), "Putih")]);
                    ui.end_row();
                    tema::label(ui, "Folder hasil");
                    ui.horizontal(|ui| {
                        tema::isian(ui, egui::TextEdit::singleline(&mut t.folder_hasil).desired_width(320.0).hint_text("kosong = folder hasil bawaan"));
                        if tema::tombol(ui, "Pilih") {
                            if let Some(d) = rfd::FileDialog::new().pick_folder() {
                                t.folder_hasil = d.display().to_string();
                            }
                        }
                    });
                    ui.end_row();
                    for (label, field) in [("Mockup depan", &mut t.mockup_depan), ("Mockup belakang", &mut t.mockup_belakang), ("Mockup depan+belakang (1 PSD)", &mut t.mockup_gabungan)] {
                        tema::label(ui, label);
                        ui.horizontal(|ui| {
                            tema::isian(ui, egui::TextEdit::singleline(field).desired_width(320.0).hint_text("file PSD/PSB mockup"));
                            if tema::tombol(ui, "Pilih") {
                                if let Some(p) = rfd::FileDialog::new().add_filter("Photoshop", &["psd", "psb"]).pick_file() {
                                    *field = p.display().to_string();
                                }
                            }
                        });
                        ui.end_row();
                        if let Some((baik, teks)) = cek_psd(ui.ctx(), field) {
                            ui.label("");
                            ui.add(egui::Label::new(RichText::new(teks).small().color(if baik { tema::redup_panel() } else { tema::merah() })).wrap());
                            ui.end_row();
                        }
                    }
                    tema::label(ui, "Catatan");
                    tema::isian(ui, egui::TextEdit::multiline(&mut t.catatan).desired_width(320.0).desired_rows(2));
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
            if tema::tombol_warna(ui, true, "+ Tambah toko", tema::ungu_muda()) {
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

// ------------------------------------------------------------------ Antrian

/// Periksa PSD mockup di latar (sekali per file, satu per satu) dan jelaskan hasilnya. None = kolom belum berisi file PSD.
fn cek_psd(ctx: &egui::Context, jalur: &str) -> Option<(bool, String)> {
    type Simpan = HashMap<(PathBuf, Option<std::time::SystemTime>), Option<(bool, String)>>;
    static HASIL: std::sync::LazyLock<Mutex<Simpan>> = std::sync::LazyLock::new(Default::default);
    static GILIR: Mutex<()> = Mutex::new(());
    if jalur.trim().is_empty() {
        return None;
    }
    let p = PathBuf::from(jalur.trim());
    let psd = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("psd") || e.eq_ignore_ascii_case("psb"));
    let Some(info) = std::fs::metadata(&p).ok().filter(|m| m.is_file()) else {
        return psd.then(|| (false, "File tidak ditemukan.".into()));
    };
    if !psd {
        return Some((false, "Harus file PSD atau PSB.".into()));
    }
    let kunci = (p.clone(), info.modified().ok());
    let mut h = HASIL.lock().unwrap();
    if let Some(r) = h.get(&kunci) {
        return Some(r.clone().unwrap_or((true, "Memeriksa PSD…".into())));
    }
    h.insert(kunci.clone(), None);
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let _satu = GILIR.lock().unwrap_or_else(|e| e.into_inner());
        let r = std::panic::catch_unwind(|| periksa_psd(&p)).unwrap_or_else(|_| (false, "PSD rusak atau tidak bisa dibaca.".into()));
        HASIL.lock().unwrap().insert(kunci, Some(r));
        ctx.request_repaint();
    });
    Some((true, "Memeriksa PSD…".into()))
}

pub fn periksa_psd(p: &Path) -> (bool, String) {
    let (selisih, catatan) = match mockup::Mockup::buka_kecil(p, 1000).and_then(|mut m| Ok((m.cek_mirip()?, m.peringatan.clone()))) {
        Ok(r) => r,
        Err(e) => return (false, format!("Tidak bisa dipakai: {e:#}")),
    };
    let beda = selisih.is_some_and(|s| s > BATAS_BEDA_PSD);
    if beda || !catatan.is_empty() {
        let mut t = String::from(if beda { "Tampilannya beda dari Photoshop. Cek dulu di halaman Mockup sebelum dipakai." } else { "Bisa dipakai, tapi ada bagian yang mungkin sedikit beda dari Photoshop:" });
        for c in catatan.iter().take(3) {
            t += &format!("\n- {c}");
        }
        if catatan.len() > 3 {
            t += &format!("\n- dan {} lagi", catatan.len() - 3);
        }
        return (false, t);
    }
    (true, if selisih.is_some() { "PSD aman, tampilannya sama dengan Photoshop.".into() } else { "PSD bisa dipakai. Disimpan tanpa Maximize Compatibility, jadi tidak bisa dibandingkan dengan Photoshop.".into() })
}

/// Selisih rata-rata (0..255) yang masih dianggap sama dengan Photoshop.
const BATAS_BEDA_PSD: f32 = 2.0;

/// Setelan panel untuk sebuah mentahan: simpanan ekspor sebelumnya, kalau tidak ada bawaan set (set tampilan untuk HEMAT).
fn atur_untuk(data: &Path, toko: &Toko, set: &str, nama: &str) -> HashMap<String, AturPanel> {
    let baca = |p: PathBuf| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok());
    let tampil = layout::set_tampilan(data, set).unwrap_or_else(|| set.to_string());
    baca(file_atur(&toko.folder_hasil(data), nama)).or_else(|| baca(file_bawaan(data, &tampil))).unwrap_or_default()
}

fn mulus(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Garis putus-putus yang berjalan (semut berbaris) di sekeliling kotak.
fn garis_jalan(p: &egui::Painter, r: egui::Rect, fase: f32, warna: Color32) {
    let (d, g) = (14.0f32, 8.0f32);
    let sisi = [(r.left_top(), r.right_top()), (r.right_top(), r.right_bottom()), (r.right_bottom(), r.left_bottom()), (r.left_bottom(), r.left_top())];
    let mut jarak = -fase.rem_euclid(d + g);
    for (a, b) in sisi {
        let v = b - a;
        let pj = v.length();
        let u = v / pj;
        let mut s = jarak;
        while s < pj {
            let s0 = s.max(0.0);
            let s1 = (s + d).min(pj);
            if s1 > s0 {
                p.line_segment([a + u * s0, a + u * s1], Stroke::new(2.5, warna));
            }
            s += d + g;
        }
        jarak = s - pj;
    }
}

impl App {
    fn hal_antrian(&mut self, ui: &mut egui::Ui) {
        let data = self.data.clone();
        let toko = self.setelan.toko().clone();
        let ctx = ui.ctx().clone();
        let now = ui.input(|i| i.time);
        let semua_set = data::set_pola_tersedia(&data);
        if !semua_set.contains(&self.antrian_set) {
            self.antrian_set = if semua_set.contains(&toko.set_pola) { toko.set_pola.clone() } else { data::SET_BAWAAN.to_string() };
        }
        let mut ukuran = layout::ukuran_tersedia(&data.join("pola").join(&self.antrian_set));
        if !toko.ukuran.is_empty() {
            ukuran.retain(|u| toko.ukuran.contains(u));
        }
        for u in &ukuran {
            self.antrian_ukuran.entry(u.clone()).or_insert(true);
        }

        tema::kepala_ikon(ui, Some(ikon_hal(Hal::Antrian)), "Antrian", "Masukkan banyak job sekaligus. Ivy membuat layout semua ukuran dan mockup, satu per satu.");

        // file yang dijatuhkan ke jendela
        let jatuh: Vec<PathBuf> = ui.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        let jatuh: Vec<PathBuf> = jatuh.into_iter().chain(gambar_uji()).collect();
        if !jatuh.is_empty() {
            let n = self.antrian.lock().unwrap().tambah(&jatuh, now);
            self.pesan = format!("{n} job masuk antrian.");
        }
        let melayang = ui.input(|i| !i.raw.hovered_files.is_empty());

        // ---------- kotak unggah
        let lebar = ui.available_width().min(1100.0);
        let (r, resp) = ui.allocate_exact_size(Vec2::new(lebar, 200.0), Sense::click());
        let hidup = ctx.animate_bool_with_time(egui::Id::new("unggah-hidup"), melayang || resp.hovered(), 0.22);
        let tekan = ctx.animate_bool_with_time(egui::Id::new("unggah-tekan"), resp.is_pointer_button_down_on(), 0.08);
        let geser = 4.0 + 4.0 * hidup - 3.0 * tekan;
        let kotak = r.shrink2(Vec2::new(0.0, 4.0)).translate(Vec2::splat(-(geser - 4.0)));
        let p = ui.painter();
        if kulit::ada("panel").is_some() {
            p.extend(tema_hidup::bentuk_panel_di(p.ctx(), kotak, None, true));
            garis_jalan(p, kotak.shrink(20.0), (now as f32) * if melayang { 60.0 } else { 0.0 }, tema::redup_panel().lerp_to_gamma(tema::ungu(), hidup).gamma_multiply(0.7));
        } else {
            p.rect_filled(kotak.translate(Vec2::splat(geser)), 0.0, tema::bayang());
            let isi = tema::putih().lerp_to_gamma(tema::stabilo(), hidup);
            p.rect_filled(kotak, 0.0, isi);
            p.rect_stroke(kotak, 0.0, Stroke::new(tema::tebal(), tema::hitam()), egui::StrokeKind::Inside);
            garis_jalan(p, kotak.shrink(12.0), (now as f32) * if melayang { 60.0 } else { 14.0 }, tema::hitam());
        }
        // ikon folder mengambang
        let ayun = (now as f32 * 2.4).sin() * (2.0 + 4.0 * hidup);
        let ik = egui::Rect::from_center_size(kotak.center() + Vec2::new(0.0, -34.0 + ayun), Vec2::splat(54.0 + 10.0 * hidup));
        tema::ubin_ikon(p, ik, tema::Ikon::Folder, tema::ungu_muda().lerp_to_gamma(tema::putih(), hidup));
        let judul = if melayang { tema::kap("Lepaskan di sini") } else { tema::kap("Seret folder atau gambar ke sini") };
        p.text(kotak.center() + Vec2::new(0.0, 22.0), egui::Align2::CENTER_CENTER, judul, tema::f_judul(if kulit::ada("panel").is_some() { 22.0 } else { 26.0 }), tema::hitam());
        p.text(
            kotak.center() + Vec2::new(0.0, 52.0),
            egui::Align2::CENTER_CENTER,
            "Folder job (mentahan + DEPAN + BELAKANG) atau mentahan saja. Kode = nama file. Klik untuk memilih folder.",
            egui::FontId::proportional(13.0),
            tema::redup_panel(),
        );
        ctx.request_repaint_after(std::time::Duration::from_millis(if melayang || hidup > 0.0 { 16 } else { 50 }));
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            if let Some(fs) = rfd::FileDialog::new().pick_folders() {
                let n = self.antrian.lock().unwrap().tambah(&fs, now);
                self.pesan = format!("{n} job masuk antrian.");
            }
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if tema::tombol(ui, "Pilih folder") {
                if let Some(fs) = rfd::FileDialog::new().pick_folders() {
                    self.antrian.lock().unwrap().tambah(&fs, now);
                }
            }
            if tema::tombol(ui, "Pilih gambar mentahan") {
                let fs = pilih_gambar(true);
                self.antrian.lock().unwrap().tambah(&fs, now);
            }
        });
        ui.add_space(14.0);

        // ---------- setelan + tombol proses
        let (jalan, (sel, tot), ada_tunggu) = {
            let a = self.antrian.lock().unwrap();
            (a.jalan, a.hitung(), a.jobs.iter().any(|j| j.status == antrian::Status::Menunggu))
        };
        tema::kotak(ui, |ui| {
            ui.set_width(lebar - 30.0);
            ui.horizontal_wrapped(|ui| {
                tema::label(ui, "Set pola");
                let kini = self.antrian_set.clone();
                tema::turun(ui, "antrian-set", 240.0, &kini, |ui| {
                    for s in &semua_set {
                        ui.selectable_value(&mut self.antrian_set, s.clone(), s);
                    }
                });
                ui.add_space(12.0);
                tema::label(ui, "Ukuran");
                for u in &ukuran {
                    let v = self.antrian_ukuran.get(u).copied().unwrap_or(true);
                    if tema::chip(ui, u, v) {
                        self.antrian_ukuran.insert(u.clone(), !v);
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if tema::tombol_utama(ui, !jalan && ada_tunggu, if jalan { "Sedang jalan…" } else { "Proses semua" }) {
                    let sizes: Vec<String> = ukuran.iter().filter(|u| self.antrian_ukuran.get(*u).copied().unwrap_or(true)).cloned().collect();
                    proses_antrian(&self.antrian, &ctx, data.clone(), toko.clone(), self.antrian_set.clone(), sizes);
                }
                if tema::tombol(ui, "Bersihkan yang selesai") {
                    self.antrian.lock().unwrap().jobs.retain(|j| !matches!(j.status, antrian::Status::Selesai));
                }
                if tot > 0 {
                    tema::lencana(ui, &format!("{sel} / {tot} selesai"), if sel == tot { tema::hijau() } else { tema::ungu_muda() });
                }
                if tema::tombol(ui, "Buka folder hasil") {
                    let _ = std::process::Command::new("explorer").arg(toko.folder_hasil(&data)).spawn();
                }
            });
        });
        ui.add_space(14.0);

        // ---------- kartu job
        let jobs = self.antrian.lock().unwrap().jobs.clone();
        if jobs.is_empty() {
            tema::label_latar(ui, RichText::new("Antrian kosong. Seret folder job ke kotak di atas.").color(tema::redup()));
        }
        let mut hapus = None;
        for j in &jobs {
            let e = mulus(((now - j.muncul) / 0.38) as f32);
            if e <= 0.0 {
                continue;
            }
            ui.scope(|ui| {
                ui.multiply_opacity(e);
                ui.horizontal(|ui| {
                    ui.add_space((1.0 - e) * 60.0);
                    let warna = match &j.status {
                        antrian::Status::Menunggu => tema::ungu_muda(),
                        antrian::Status::Jalan => tema::stabilo(),
                        antrian::Status::Selesai => tema::hijau(),
                        antrian::Status::Gagal(_) => tema::pink(),
                    };
                    egui::Frame::new()
                        .fill(tema::putih())
                        .stroke(tema::tepi())
                        .shadow(tema::bayangan(tema::GESER))
                        .inner_margin(egui::Margin { left: 0, right: 14, top: 0, bottom: 0 })
                        .corner_radius(tema::sudut())
                        .show(ui, |ui| {
                            let _alas = tema::Alas::panel(ui);
                            ui.set_width(lebar - 80.0);
                            ui.horizontal(|ui| {
                                // pita status di kiri
                                let (pita, _) = ui.allocate_exact_size(Vec2::new(14.0, 58.0), Sense::hover());
                                let sd = tema::sudut();
                                ui.painter().rect_filled(pita, egui::CornerRadius { nw: sd, sw: sd, ne: 0, se: 0 }, warna);
                                if j.status == antrian::Status::Jalan {
                                    let y = pita.top() + (pita.height() - 12.0) * (0.5 + 0.5 * (now as f32 * 5.0).sin());
                                    ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(pita.left(), y), Vec2::new(14.0, 12.0)), 0.0, tema::hitam());
                                }
                                ui.add_space(8.0);
                                ui.vertical(|ui| {
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(&j.kode).font(tema::f_kode(22.0)).color(tema::hitam()));
                                        let acuan = |ui: &mut egui::Ui, ada: bool, t: &str| {
                                            tema::lencana(ui, t, if ada { tema::hijau() } else { tema::lunak() });
                                        };
                                        acuan(ui, j.depan.is_some(), if j.depan.is_some() { "Acuan depan" } else { "Tanpa acuan depan" });
                                        acuan(ui, j.belakang.is_some(), if j.belakang.is_some() { "Acuan belakang" } else { "Tanpa acuan belakang" });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if j.status != antrian::Status::Jalan && tema::tombol(ui, "Hapus") {
                                                hapus = Some(j.id);
                                            }
                                            let st = match &j.status {
                                                antrian::Status::Menunggu => "Menunggu".to_string(),
                                                antrian::Status::Jalan => format!("{:.0}%", j.progres * 100.0),
                                                antrian::Status::Selesai => "Selesai".to_string(),
                                                antrian::Status::Gagal(_) => "Gagal".to_string(),
                                            };
                                            ui.label(RichText::new(st).font(tema::f_tebal(13.0)).color(tema::hitam()));
                                        });
                                    });
                                    match &j.status {
                                        antrian::Status::Jalan => tema::progres(ui, j.progres, &j.langkah),
                                        antrian::Status::Gagal(e) => {
                                            ui.label(RichText::new(e).color(tema::merah()));
                                        }
                                        _ => {
                                            ui.label(RichText::new(j.mentahan.display().to_string()).small().color(tema::redup()));
                                        }
                                    }
                                    ui.add_space(8.0);
                                });
                            });
                        });
                });
            });
            ui.add_space(10.0);
        }
        if let Some(id) = hapus {
            self.antrian.lock().unwrap().jobs.retain(|j| j.id != id);
        }
        let log = self.antrian.lock().unwrap().log.clone();
        if !log.is_empty() {
            ui.add_space(6.0);
            egui::CollapsingHeader::new(RichText::new("Catatan proses").font(tema::f_tebal(13.0))).show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(220.0).stick_to_bottom(true).show(ui, |ui| {
                    for l in &log {
                        let w = if l.contains("GAGAL") { tema::merah() } else { tema::hitam() };
                        ui.label(RichText::new(l).monospace().color(w));
                    }
                });
            });
        }
    }
}

/// Menu tap set pola: Model, Usia, Lengan, Versi. Pilihan yang tidak ada pasangannya tampil pudar;
/// mengetuknya pindah ke set terdekat yang punya pilihan itu.
fn pilih_set_tap(ui: &mut egui::Ui, set: &mut String, semua: &[String]) {
    let ciri: Vec<data::CiriSet> = semua.iter().map(|s| data::ciri_set(s)).collect();
    let Some(kini) = ciri.iter().find(|c| &c.nama == set).cloned().or_else(|| ciri.first().cloned()) else { return };
    let mut model: Vec<String> = Vec::new();
    for c in &ciri {
        if !model.contains(&c.model) {
            model.push(c.model.clone());
        }
    }
    // skor kedekatan: atribut yang baru diketuk wajib sama, sisanya sebanyak mungkin sama
    let cari = |syarat: &dyn Fn(&data::CiriSet) -> bool| -> Option<String> {
        ciri.iter()
            .filter(|c| syarat(c))
            .max_by_key(|c| (c.model == kini.model) as u8 * 8 + (c.anak == kini.anak) as u8 * 4 + (c.panjang == kini.panjang) as u8 * 2 + (c.hemat == kini.hemat) as u8)
            .map(|c| c.nama.clone())
    };
    let ada_persis = |m: &str, anak: bool, panjang: bool, hemat: bool| ciri.iter().any(|c| c.model == m && c.anak == anak && c.panjang == panjang && c.hemat == hemat);
    let mut baru: Option<String> = None;
    let baris = |ui: &mut egui::Ui, judul: &str, isi: &mut dyn FnMut(&mut egui::Ui)| {
        ui.label(RichText::new(judul).small().color(tema::redup()));
        ui.horizontal_wrapped(|ui| isi(ui));
        ui.add_space(4.0);
    };
    let chip = |ui: &mut egui::Ui, teks: &str, aktif: bool, ada: bool| -> bool {
        if ada || aktif {
            tema::chip(ui, teks, aktif)
        } else {
            tema::chip_pudar(ui, teks)
        }
    };
    baris(ui, "Model", &mut |ui| {
        for m in &model {
            let ada = ada_persis(m, kini.anak, kini.panjang, kini.hemat);
            if chip(ui, m, *m == kini.model, ada) && *m != kini.model {
                baru = cari(&|c| c.model == *m);
            }
        }
    });
    let pilihan = |ui: &mut egui::Ui, a: (&str, &str), nilai: bool, cocok: &dyn Fn(&data::CiriSet, bool) -> bool, ada: &dyn Fn(bool) -> bool, baru: &mut Option<String>| {
        for (i, t) in [a.0, a.1].into_iter().enumerate() {
            let v = i == 1;
            if chip(ui, t, nilai == v, ada(v)) && nilai != v {
                *baru = cari(&|c| c.model == kini.model && cocok(c, v)).or_else(|| cari(&|c| cocok(c, v)));
            }
        }
    };
    baris(ui, "Usia", &mut |ui| {
        pilihan(ui, ("Dewasa", "Anak"), kini.anak, &|c, v| c.anak == v, &|v| ada_persis(&kini.model, v, kini.panjang, kini.hemat), &mut baru)
    });
    baris(ui, "Lengan", &mut |ui| {
        pilihan(ui, ("Pendek", "Panjang"), kini.panjang, &|c, v| c.panjang == v, &|v| ada_persis(&kini.model, kini.anak, v, kini.hemat), &mut baru)
    });
    baris(ui, "Versi", &mut |ui| {
        pilihan(ui, ("Biasa", "Hemat"), kini.hemat, &|c, v| c.hemat == v, &|v| ada_persis(&kini.model, kini.anak, kini.panjang, v), &mut baru)
    });
    ui.label(RichText::new(&kini.nama).small().monospace().color(tema::redup()));
    if let Some(b) = baru {
        *set = b;
    }
}

/// Kerjakan job "Menunggu" satu per satu di latar belakang. `semua` = tombol "Proses semua" (job biasa ikut);
/// tanpa itu hanya job dari Layout Pola yang dikerjakan.
fn proses_antrian(aq: &Arc<Mutex<antrian::Antrian>>, ctx: &egui::Context, data: PathBuf, toko: Toko, set: String, sizes: Vec<String>) {
    mulai_antrian(aq, ctx, data, Some((toko, set, sizes)));
}

fn mulai_antrian(aq: &Arc<Mutex<antrian::Antrian>>, ctx: &egui::Context, data: PathBuf, semua: Option<(Toko, String, Vec<String>)>) {
    {
        let mut a = aq.lock().unwrap();
        if let Some(b) = semua {
            a.proses_semua = true;
            a.bawaan = Some(b);
        }
        if a.jalan {
            return;
        }
        a.jalan = true;
    }
    let (aq, ctx) = (aq.clone(), ctx.clone());
    std::thread::spawn(move || loop {
        let (job, bawaan) = {
            let mut a = aq.lock().unwrap();
            let semua = a.proses_semua;
            let bawaan = a.bawaan.clone();
            match a.jobs.iter_mut().find(|j| j.status == antrian::Status::Menunggu && (semua || j.dari_layout.is_some())) {
                Some(j) => {
                    j.status = antrian::Status::Jalan;
                    j.progres = 0.0;
                    (j.clone(), bawaan)
                }
                None => {
                    a.jalan = false;
                    a.proses_semua = false;
                    ctx.request_repaint();
                    break;
                }
            }
        };
        let id = job.id;
        let ubah = |f: &dyn Fn(&mut antrian::Job)| {
            let mut a = aq.lock().unwrap();
            if let Some(j) = a.jobs.iter_mut().find(|j| j.id == id) {
                f(j);
            }
            ctx.request_repaint();
        };
        let kode = job.kode.clone();
        let log = |s: String| {
            let mut a = aq.lock().unwrap();
            a.log.push(format!("[{kode}] {s}"));
            if let Some(j) = a.jobs.iter_mut().find(|j| j.id == id) {
                j.langkah = s.trim().chars().take(70).collect();
            }
        };
        let (aq2, ctx2) = (aq.clone(), ctx.clone());
        let prog = move |f: f32| {
            if let Some(j) = aq2.lock().unwrap().jobs.iter_mut().find(|j| j.id == id) {
                j.progres = f;
            }
            ctx2.request_repaint();
        };
        let hasil = match (&job.dari_layout, &bawaan) {
            (Some(k), _) => kerjakan_dari_layout(&data, &job, k, &log, &prog),
            (None, Some((toko, set, sizes))) => kerjakan_job(&data, toko, set, sizes, &job, &log, &prog),
            (None, None) => Err(anyhow::anyhow!("setelan antrian belum ada, tekan Proses semua")),
        };
        match hasil {
            Ok(_) => {
                log("Selesai.".into());
                ubah(&|j| {
                    j.status = antrian::Status::Selesai;
                    j.progres = 1.0;
                });
            }
            Err(e) => {
                log(format!("GAGAL: {e:#}"));
                lapor::error(format!("Antrian {} gagal: {e:#}", job.kode));
                let pesan = format!("{e:#}");
                ubah(&|j| j.status = antrian::Status::Gagal(pesan.clone()));
            }
        }
    });
}

/// Job dari tombol Ekspor Layout Pola: setelan panel, ukuran & set yang dipilih saat itu.
fn kerjakan_dari_layout(
    data: &Path,
    job: &antrian::Job,
    k: &antrian::JobLayout,
    log: &dyn Fn(String),
    prog: &(dyn Fn(f32) + Sync),
) -> anyhow::Result<()> {
    log("Membuka mentahan…".into());
    let m = layout::muat_mentahan(&job.mentahan)?;
    let m2 = match &k.mentahan2 {
        Some(p) => Some(layout::muat_mentahan(p)?),
        None => None,
    };
    ekspor_satu(data, &k.toko, &k.set, &k.ukuran, &m, m2.as_ref(), &k.atur, &k.logo, log, prog)
}

/// Satu job antrian: buka mentahan, petakan dari mockup acuan (kalau ada), lalu ekspor.
pub fn kerjakan_job(
    data: &Path,
    toko: &Toko,
    set: &str,
    sizes: &[String],
    job: &antrian::Job,
    log: &dyn Fn(String),
    prog: &(dyn Fn(f32) + Sync),
) -> anyhow::Result<()> {
    log("Membuka mentahan…".into());
    let m = layout::muat_mentahan(&job.mentahan)?;
    let mut atur = atur_untuk(data, toko, set, &m.nama);
    if job.depan.is_some() || job.belakang.is_some() {
        log("Memetakan dari mockup acuan…".into());
        atur = atur_dari_acuan(data, toko, set, &m, job.depan.as_deref(), job.belakang.as_deref(), atur, log)?;
        // simpan supaya bisa dibuka dan dirapikan di halaman Layout
        let f = file_atur(&toko.folder_hasil(data), &m.nama);
        if let Some(p) = f.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(f, serde_json::to_string_pretty(&atur).unwrap_or_default());
    } else {
        log("Tanpa mockup acuan: motif menutup panel dengan rasio pas.".into());
    }
    let m2 = match cari_belakang(&job.mentahan, false) {
        Some(p) => {
            log(format!("Motif belakang dari file {}", p.file_name().unwrap_or_default().to_string_lossy()));
            Some(layout::muat_mentahan(&p)?)
        }
        None => None,
    };
    if m2.is_some() {
        // antrian: panel belakang memakai mentahan 2 bila belum diatur
        if !atur.values().any(|ap| ap.values().any(|a| a.sumber == 1)) {
            let semua = atur.entry(SEMUA.to_string()).or_default();
            for n in ["<BELAKANG>", "<BELAKANG_ATAS>"] {
                semua.entry(n.to_string()).or_default().sumber = 1;
            }
        }
    }
    let logo = logo::baca(&file_logo(&toko.folder_hasil(data), &m.nama));
    ekspor_satu(data, toko, set, sizes, &m, m2.as_ref(), &atur, &logo, log, prog)
}

/// Mentahan kedua di folder yang sama: "<nama> 2", "<nama> bel", "<nama>_back", dst.
/// Dipakai halaman yang menampilkan hasilnya (Layout Pola, Mockup).
fn cari_mentahan2(utama: &Path) -> Option<PathBuf> {
    cari_belakang(utama, true)
}

/// `angka` = "<nama> 2" ikut dianggap motif belakang. Antrian otomatis tidak memakainya: di folder berisi
/// banyak desain, file bernomor bisa desain lain dan tidak ada yang melihat hasilnya sebelum diekspor.
fn cari_belakang(utama: &Path, angka: bool) -> Option<PathBuf> {
    let a = utama.file_stem()?.to_string_lossy().trim().to_lowercase();
    let dir = utama.parent()?;
    let mut calon: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|f| f != utama && alat::adalah_gambar(f) && jenis_mockup(f).is_none())
        .filter(|f| akhiran_belakang(&a, &f.file_stem().map(|s| s.to_string_lossy().trim().to_lowercase()).unwrap_or_default(), angka))
        .collect();
    calon.sort();
    calon.into_iter().next()
}

/// Apakah `b` = `a` + tanda motif belakang. "XLP722" dan "XLP72(2)" (unduhan ganda) bukan pasangan "XLP72".
fn akhiran_belakang(a: &str, b: &str, angka: bool) -> bool {
    let Some(sisa) = b.strip_prefix(a) else { return false };
    let isi = sisa.trim_matches([' ', '_', '-', '(', ')']);
    match isi {
        "bel" | "blk" | "belakang" | "back" => true,
        "2" | "b" => angka && sisa.starts_with([' ', '_', '-']) && !sisa.contains('('),
        _ => false,
    }
}

/// Setelan panel dari mockup acuan: satu skala untuk semua panel, geser badan depan & belakang,
/// belakang cermin / polos mengikuti foto. Angka disimpan di arah ukuran acuan set tampilan.
#[allow(clippy::too_many_arguments)]
fn atur_dari_acuan(
    data: &Path,
    toko: &Toko,
    set: &str,
    m: &Mentahan,
    depan: Option<&Path>,
    belakang: Option<&Path>,
    dasar: HashMap<String, AturPanel>,
    log: &dyn Fn(String),
) -> anyhow::Result<HashMap<String, AturPanel>> {
    use crate::cocok;
    let cek = |p: Option<&Path>, nama: &str| -> (Option<cocok::Hasil>, String) {
        let Some(p) = p else { return (None, String::new()) };
        match cocok::cocokkan(&m.rgb, m.rw, m.rh, p) {
            Ok(h) => {
                let v = if h.polos { "polos" } else if h.yakin { "cocok" } else { "kurang yakin" };
                let t = format!("Acuan {nama}: {v}. {}", h.alasan);
                (Some(h), t)
            }
            Err(e) => (None, format!("Acuan {nama} gagal dibaca: {e:#}")),
        }
    };
    let (hd, hb) = std::thread::scope(|sc| {
        let d = sc.spawn(|| cek(depan, "depan"));
        let b = cek(belakang, "belakang");
        (d.join().unwrap_or((None, "Acuan depan gagal dibaca".into())), b)
    });
    [hd.1, hb.1].into_iter().filter(|t| !t.is_empty()).for_each(log);
    let (hd, hb) = (hd.0, hb.0);

    let tampil = layout::set_tampilan(data, set).unwrap_or_else(|| set.to_string());
    let u = layout::ukuran_acuan(&data.join("pola").join(&tampil)).ok_or_else(|| anyhow::anyhow!("set {tampil} tidak punya ukuran"))?;
    let pola = Pola::baca(&layout::jalur_pola(data, &tampil, &u))?;
    let config = baca_config(data, toko)?;
    let (cfg, _) = layout::siapkan_set(data, &tampil, &toko.set_pola, &config, &pola, &u)?;
    let mut hasil = dasar;
    let mut semua = hasil.get(SEMUA).cloned().unwrap_or_default();
    let sus = layout::susun(&layout::Masukan {
        pola: &pola,
        cfg: &cfg,
        atur: &semua,
        src_w: m.w,
        src_h: m.h,
        dpi: 10.0,
        kode: "",
        acuan: None,
    })?;
    let cari = |n: &str| sus.tempel.iter().find(|t| t.nama == n);
    // ukuran badan di kain = panel belakang di arah gambar
    let (wb, hb_) = cari("<BELAKANG>").map(|t| if t.mm[0].abs() > 0.5 { t.ukuran } else { (t.ukuran.1, t.ukuran.0) }).unwrap_or((61.0, 79.0));

    if let Some(h) = &hb {
        if let Some(e) = cari("<BELAKANG>").map(|_| semua.entry("<BELAKANG>".to_string()).or_default()) {
            e.polos = h.polos;
            if h.polos {
                log("Belakang polos di mockup: panel belakang diisi warna latar.".into());
            }
        }
    }
    let pilih = [hd.as_ref(), hb.as_ref()].into_iter().flatten().filter(|h| h.yakin).max_by(|a, b| (a.skor - a.skor_lain).total_cmp(&(b.skor - b.skor_lain)));
    let Some(acuan) = pilih else {
        log("Mockup acuan tidak bisa dipakai untuk posisi: dipakai posisi bawaan.".into());
        hasil.insert(SEMUA.to_string(), semua);
        return Ok(hasil);
    };
    let k = acuan.lebar_kanvas * wb / sus.seni.0;
    log(format!("Skala motif {:.2}x (lebar kanvas di kain {:.1} cm).", k, acuan.lebar_kanvas * wb));
    let mut nama: Vec<String> = sus.tempel.iter().map(|t| t.nama.clone()).collect();
    nama.dedup();
    for n in &nama {
        semua.entry(n.clone()).or_default().skala = k;
    }
    let geser = |g: [f64; 4], p: (f64, f64)| (g[0] * p.0 + g[1] * p.1, g[2] * p.0 + g[3] * p.1);
    if let Some(h) = hd.as_ref().filter(|h| h.yakin) {
        let p = (h.pusat_x * wb, (0.5 - h.pusat_y) * hb_);
        for n in ["<DEPAN_KANAN>", "<DEPAN_KIRI>", "<DEPAN>"] {
            if let Some(t) = cari(n) {
                let (dx, dy) = geser(t.mm, p);
                let e = semua.entry(n.to_string()).or_default();
                e.dx = dx;
                e.dy = dy;
            }
        }
        if h.cermin && h.cermin_pasti {
            log("Catatan: foto depan tampak tercermin; badan depan tidak dicermin.".into());
        }
    }
    if let Some(h) = hb.as_ref().filter(|h| h.yakin && !h.polos) {
        if let Some(t) = cari("<BELAKANG>") {
            let mut mm = t.mm;
            let sekarang = mm[0] * mm[3] - mm[1] * mm[2] < 0.0;
            let mau = if h.cermin_pasti { h.cermin } else { sekarang };
            let e = semua.entry("<BELAKANG>".to_string()).or_default();
            if mau != sekarang {
                e.balik_h = !e.balik_h;
                mm[0] = -mm[0];
                mm[1] = -mm[1];
            }
            // kain -> halaman: gambar dicermin dulu bila foto menampilkan cerminan
            let g = if mau { [-mm[0], mm[1], -mm[2], mm[3]] } else { mm };
            let (dx, dy) = geser(g, (h.pusat_x * wb, (0.5 - h.pusat_y) * hb_));
            e.dx = dx;
            e.dy = dy;
            log(format!("Belakang {}.", if mau { "dicermin" } else { "tidak dicermin" }));
        }
    }
    hasil.insert(SEMUA.to_string(), semua);
    Ok(hasil)
}

/// Versi tes: gambar dari IVY_GAMBAR dimasukkan sekali, seolah diseret ke jendela.
fn gambar_uji() -> Option<PathBuf> {
    static SUDAH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !cfg!(debug_assertions) || SUDAH.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    std::env::var_os("IVY_GAMBAR").map(PathBuf::from)
}

#[cfg(test)]
mod uji_depan {
    use super::*;

    #[test]
    fn rencana_depan_bareng() {
        let (ka, ki) = ("<DEPAN_KANAN>".to_string(), "<DEPAN_KIRI>".to_string());
        let mut dasar: HashMap<String, AturPanel> = HashMap::new();
        dasar.entry(SEMUA.into()).or_default().insert(ka.clone(), Atur { dx: 1.0, ..Default::default() });
        dasar.entry(SEMUA.into()).or_default().insert(ki.clone(), Atur { dx: 3.0, polos: true, ..Default::default() });
        // digeser + dicermin: selisih geser ikut, polos milik sisi kiri tetap
        let mut a = dasar.clone();
        let p = a.get_mut(SEMUA).unwrap().get_mut(&ka).unwrap();
        p.dx = 2.5;
        p.balik_h = true;
        samakan_depan(&mut a, &dasar);
        let b = a[SEMUA][&ki];
        assert!(b.dx == 4.5 && b.balik_h && b.polos);
        // "Hanya L" pada satu sisi: pasangannya ikut khusus dengan setelan lamanya sendiri
        let mut a = dasar.clone();
        let v = a[SEMUA][&ka];
        a.entry("L".into()).or_default().insert(ka.clone(), v);
        samakan_depan(&mut a, &dasar);
        let b = a["L"][&ki];
        assert!(b.dx == 3.0 && b.polos);
    }
}

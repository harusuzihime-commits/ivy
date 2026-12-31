//! Kursor hidup: kucing yang mengejar mouse, penunjuk laser atau titik, dan efek klik.
//! Hanya menggambar di lapisan paling atas; klik tetap diterima halaman di bawahnya.

use crate::data::Kursor;
use crate::kucing_gambar::{self as gambar, Aksi, Karakter, Keadaan, Pose, KARAKTER};
use crate::tema;
use eframe::egui::{self, Color32, CursorIcon, LayerId, Order, Pos2, Rect, Stroke, TextureHandle, Vec2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::time::Duration;

/// Sisi kanvas (titik layar) untuk pilihan kecil, sedang, besar.
const UKURAN: [f32; 3] = [100.0, 132.0, 172.0];

/// Gerakan, namanya, dan cara memunculkannya.
const NAMA: [(Aksi, &str, &str); 23] = [
    (Aksi::Lari, "Lari", "Geser mouse jauh-jauh"),
    (Aksi::Jalan, "Jalan", "Geser mouse sedikit"),
    (Aksi::TepukKiri, "Tepuk kiri", "Klik di mana saja"),
    (Aksi::TepukKanan, "Tepuk kanan", "Klik sekali lagi"),
    (Aksi::TepukDua, "Tepuk dua kaki", "Klik dua kali cepat"),
    (Aksi::Pusing, "Pusing", "Klik cepat 6 kali"),
    (Aksi::Guling, "Berguling", "Putar scroll mouse"),
    (Aksi::Seret, "Dorong bola", "Tekan mouse lalu geser jauh"),
    (Aksi::Angkat, "Diangkat", "Tekan hewannya, lalu geser"),
    (Aksi::Mendarat, "Mendarat", "Lepas setelah diangkat"),
    (Aksi::Dengkur, "Manja", "Klik hewannya"),
    (Aksi::Ketik, "Ikut mengetik", "Ketik apa saja"),
    (Aksi::Sibuk, "Ikut kerja", "Muncul saat antrian jalan"),
    (Aksi::Senang, "Senang", "Muncul saat antrian selesai"),
    (Aksi::Meong, "Bersuara", "Muncul kalau ada antrian gagal"),
    (Aksi::Diam, "Berdiri", "Mouse baru berhenti"),
    (Aksi::Duduk, "Duduk", "Diamkan mouse 2 detik"),
    (Aksi::Makan, "Makan", "Diamkan, muncul bergantian"),
    (Aksi::Intai, "Mengintai", "Diamkan, muncul bergantian"),
    (Aksi::Terkam, "Menerkam", "Sesudah mengintai"),
    (Aksi::Rebah, "Rebahan", "Diamkan mouse 24 detik"),
    (Aksi::Tidur, "Tidur", "Diamkan mouse 32 detik"),
    (Aksi::Regang, "Meregang", "Gerakkan mouse saat dia tidur"),
];

/// Pose yang sedang tampil, dengan perpindahan halus dari gerakan sebelumnya.
struct Badan {
    kar: &'static Karakter,
    aksi: Aksi,
    mulai: f64,
    dari: Pose,
    kini: Pose,
    fase: f32,
    gulir: f32,
    tekstur: Option<TextureHandle>,
}

impl Badan {
    fn baru() -> Badan {
        Badan { kar: gambar::karakter("abu"), aksi: Aksi::Diam, mulai: 0.0, dari: Pose::default(), kini: Pose::default(), fase: 0.0, gulir: 0.0, tekstur: None }
    }

    fn ganti(&mut self, a: Aksi, now: f64) {
        // putaran penuh dibuang supaya badan tidak berputar balik saat berpindah gerakan
        self.dari = self.kini;
        for v in [&mut self.dari.putar, &mut self.dari.guling] {
            *v = (*v + PI).rem_euclid(TAU) - PI;
        }
        self.gulir = 0.0;
        self.aksi = a;
        self.mulai = now;
    }

    fn umur(&self, now: f64) -> f32 {
        (now - self.mulai) as f32
    }

    /// Satu gambar diam yang mewakili gerakannya. Mulai dibiarkan 0 sebagai tanda sedang diam.
    fn diamkan(&mut self, p: &egui::Painter, a: Aksi, sisi: f32) {
        self.aksi = a;
        self.mulai = 0.0;
        self.fase = 0.1;
        self.gulir = match a {
            Aksi::Guling => 2.2,
            Aksi::Angkat => 0.25,
            _ => 0.0,
        };
        let t = match a {
            Aksi::Senang => 0.3,
            Aksi::Pusing => 1.8,
            Aksi::TepukKiri | Aksi::TepukKanan | Aksi::TepukDua => 0.22,
            _ => a.lama().map_or(1.0, |l| (l * 0.5).max(0.25)),
        };
        self.lukis(p, t as f64, sisi, hadap_contoh(a), [0.0, 0.0]);
    }

    /// Gambar dengan titik pijak di `kaki`.
    fn tampil(&mut self, p: &egui::Painter, now: f64, kaki: Pos2, sisi: f32, hadap: f32, lirik: [f32; 2], alfa: f32) {
        self.lukis(p, now, sisi, hadap, lirik);
        self.pasang(p, kaki, sisi, alfa);
    }

    fn lukis(&mut self, p: &egui::Painter, now: f64, sisi: f32, hadap: f32, lirik: [f32; 2]) {
        let t = self.umur(now);
        let f = (t / 0.2).clamp(0.0, 1.0);
        self.kini = self.dari.campur(gambar::pose(self.aksi, t, self.fase, self.gulir), f * f * (3.0 - 2.0 * f));
        let ppp = p.ctx().pixels_per_point();
        let n = ((sisi * ppp).round() as usize).clamp(48, 320);
        let isi = gambar::lukis(&Keadaan { kar: self.kar, aksi: self.aksi, t, hadap, lirik, fase: self.fase }, &self.kini, n);
        let isi = egui::ColorImage::from_rgba_premultiplied([n, n], &isi);
        match &mut self.tekstur {
            Some(x) => x.set(isi, egui::TextureOptions::LINEAR),
            None => self.tekstur = Some(p.ctx().load_texture("kucing", isi, egui::TextureOptions::LINEAR)),
        }
    }

    fn pasang(&self, p: &egui::Painter, kaki: Pos2, sisi: f32, alfa: f32) {
        let Some(tekstur) = &self.tekstur else { return };
        let ppp = p.ctx().pixels_per_point();
        let n = tekstur.size()[0];
        let skala = sisi / (gambar::SETENGAH * 2.0);
        let q = kaki - Vec2::new(gambar::SETENGAH, gambar::PIJAK) * skala;
        let q = Pos2::new((q.x * ppp).round() / ppp, (q.y * ppp).round() / ppp);
        let r = Rect::from_min_size(q, Vec2::splat(n as f32 / ppp));
        p.image(tekstur.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE.gamma_multiply(alfa));
    }
}

fn hadap_contoh(a: Aksi) -> f32 {
    match a {
        Aksi::Jalan | Aksi::Lari | Aksi::Seret | Aksi::Terkam => 0.4,
        Aksi::Angkat => FRAC_PI_2,
        _ => 1.05,
    }
}

pub struct Kucing {
    badan: Badan,
    contoh: Badan,
    contoh_ke: usize,
    pos: Pos2,
    laju: f32,
    hadap: f32,
    mengejar: bool,
    muncul: bool,
    /// detik terakhir ada kegiatan di jendela
    sibuk: f64,
    gulir_akhir: f64,
    sisa_gulir: f32,
    pilihan: Vec<Badan>,
    galeri: Vec<Badan>,
    pub galeri_buka: bool,
    pub galeri_sorot: bool,
    /// di aplikasi Ivy Pet: hanya hewan dan ukurannya
    pub desktop: bool,
    ketik_akhir: f64,
    klik: Vec<(Pos2, f64)>,
    jejak: Vec<(Pos2, f64)>,
    mouse: Option<Pos2>,
    /// titik tekan di badan kucing, dan apakah di bawahnya tulisan
    pegang: Option<(Pos2, bool)>,
    ayun: f32,
    ayun_laju: f32,
    kiri: bool,
    ulah: usize,
    alfa: f32,
}

impl Default for Kucing {
    fn default() -> Kucing {
        Kucing { badan: Badan::baru(), contoh: Badan::baru(), contoh_ke: 0, pos: Pos2::ZERO, laju: 0.0, hadap: 1.0, mengejar: false, muncul: false, sibuk: 0.0, gulir_akhir: -9.0, sisa_gulir: 0.0, pilihan: vec![], galeri: vec![], galeri_buka: false, galeri_sorot: false, desktop: false, ketik_akhir: -9.0, klik: vec![], jejak: vec![], mouse: None, pegang: None, ayun: 0.0, ayun_laju: 0.0, kiri: true, ulah: 0, alfa: 1.0 }
    }
}

/// Kabar dari antrian untuk si kucing.
#[derive(Clone, Copy, PartialEq)]
pub enum Kabar { Tidak, Bekerja, Beres, Masalah }

impl Kucing {
    pub fn desktop() -> Kucing { Kucing { desktop: true, ..Default::default() } }
    /// Dipanggil paling akhir tiap gambar.
    pub fn tampil(&mut self, ctx: &egui::Context, s: &Kursor, kabar: Kabar) {
        let now = ctx.input(|i| i.time);
        let (mouse, tekan, turun, ganda, gulir, ketik, fokus) = ctx.input(|i| {
            let ketik = i.events.iter().any(|e| matches!(e, egui::Event::Text(_) | egui::Event::Key { pressed: true, .. }));
            (i.pointer.latest_pos(), i.pointer.any_pressed(), i.pointer.any_down(), i.pointer.button_double_clicked(egui::PointerButton::Primary), {
                // dibaca dari kejadian aslinya: daftar yang bisa digulir sudah menghabiskan smooth_scroll_delta
                i.events.iter().map(|e| match e {
                    egui::Event::MouseWheel { unit, delta, .. } => (delta.y + delta.x) * match unit { egui::MouseWheelUnit::Point => 1.0, egui::MouseWheelUnit::Line => 40.0, egui::MouseWheelUnit::Page => 400.0 },
                    _ => 0.0,
                }).sum::<f32>()
            }, ketik, i.focused)
        });
        let p = ctx.layer_painter(LayerId::new(Order::Debug, egui::Id::new("kursor-hidup")));
        let gerak = tema::animasi();
        if tekan {
            if let Some(m) = mouse {
                self.klik.push((m, now));
            }
        }
        self.klik.retain(|k| now - k.1 < 2.0);
        if mouse.is_some() && mouse != self.mouse || tekan || ketik || gulir != 0.0 {
            self.sibuk = now;
        }
        if s.kucing && gerak {
            self.kucing(ctx, &p, s, kabar, mouse, (tekan, turun, ganda), gulir, ketik, fokus, now);
        } else {
            self.muncul = false;
            self.badan.tekstur = None;
        }
        self.mouse = mouse.or(self.mouse);
        if s.efek && gerak {
            for &(q, t0) in &self.klik {
                letup(&p, q, (now - t0) as f32 / 0.42, s.penunjuk);
            }
            if self.klik.iter().any(|k| now - k.1 < 0.42) {
                ctx.request_repaint();
            }
        }
        self.penunjuk(ctx, &p, s, mouse, turun, now);
    }

    fn penunjuk(&mut self, ctx: &egui::Context, p: &egui::Painter, s: &Kursor, mouse: Option<Pos2>, turun: bool, now: f64) {
        let Some(m) = mouse.filter(|_| s.penunjuk > 0) else {
            self.jejak.clear();
            return;
        };
        let ikon = ctx.output(|o| o.cursor_icon);
        // kursor ketik dan pengubah ukuran tetap dari Windows: bentuknya memberi tahu gunanya
        if !matches!(ikon, CursorIcon::Default | CursorIcon::PointingHand | CursorIcon::Grab | CursorIcon::Grabbing) {
            self.jejak.clear();
            return;
        }
        ctx.set_cursor_icon(CursorIcon::None);
        let bisa_klik = ikon != CursorIcon::Default;
        let besar = if turun { 0.75 } else if bisa_klik { 1.25 } else { 1.0 };
        if s.penunjuk == 1 {
            let merah = Color32::from_rgb(255, 38, 60);
            if tema::animasi() {
                if self.jejak.last().is_none_or(|j| j.0 != m) {
                    self.jejak.push((m, now));
                }
                self.jejak.retain(|j| now - j.1 < 0.14);
                for w in self.jejak.windows(2) {
                    let a = 1.0 - ((now - w[1].1) / 0.14) as f32;
                    p.line_segment([w[0].0, w[1].0], Stroke::new(5.0 * a, merah.gamma_multiply(0.45 * a)));
                }
                if self.jejak.len() > 1 {
                    ctx.request_repaint();
                }
            }
            for (r, a) in [(13.0, 0.10), (9.5, 0.16), (6.5, 0.32)] {
                p.circle_filled(m, r * besar, merah.gamma_multiply(a));
            }
            p.circle_filled(m, 4.2 * besar, merah);
            p.circle_filled(m, 1.9 * besar, Color32::from_rgb(255, 235, 235));
        } else {
            p.circle_filled(m, 6.4 * besar, Color32::WHITE);
            p.circle_filled(m, 4.8 * besar, Color32::BLACK);
        }
        if bisa_klik {
            let w = if s.penunjuk == 1 { Color32::from_rgb(255, 38, 60) } else { Color32::BLACK };
            p.circle_stroke(m, 12.0, Stroke::new(3.4, Color32::WHITE));
            p.circle_stroke(m, 12.0, Stroke::new(1.8, w));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn kucing(&mut self, ctx: &egui::Context, p: &egui::Painter, s: &Kursor, kabar: Kabar, mouse: Option<Pos2>, (tekan, turun, ganda): (bool, bool, bool), gulir: f32, ketik: bool, fokus: bool, now: f64) {
        use Aksi::*;
        let sisi = UKURAN[s.ukuran.min(2)];
        self.badan.kar = gambar::karakter(&s.hewan);
        let skala = sisi / 120.0;
        let layar = ctx.content_rect();
        let dt = ctx.input(|i| i.unstable_dt).min(0.05);
        let m = mouse.or(self.mouse).unwrap_or(layar.center());
        if !self.muncul {
            self.muncul = true;
            self.pos = m + Vec2::new(60.0, 60.0) * skala;
            self.sibuk = now;
            self.badan.ganti(Senang, now);
        }
        // berdiri di samping penunjuk, tidak pernah tepat di bawahnya
        let pinggir = 34.0 * skala;
        let mut arah = if self.pos.x < m.x { -1.0 } else { 1.0 };
        if m.x + arah * 58.0 * skala < layar.left() + pinggir {
            arah = 1.0;
        } else if m.x + arah * 58.0 * skala > layar.right() - pinggir {
            arah = -1.0;
        }
        let tuju = Pos2::new(m.x + arah * 58.0 * skala, (m.y + 34.0 * skala).clamp(layar.top() + 62.0 * skala, layar.bottom() - 12.0 * skala));
        let sela = tuju - self.pos;
        let jauh = sela.length();
        let a = self.badan.aksi;
        let umur = self.badan.umur(now);
        let selesai = a.lama().is_some_and(|l| umur >= l);
        let mut baru = a;
        let mut putar_badan = 0.0;

        if gulir.abs() > 0.1 {
            self.gulir_akhir = now;
            self.sisa_gulir = (self.sisa_gulir + gulir * 0.03).clamp(-9.0, 9.0);
        }
        if ketik {
            self.ketik_akhir = now;
        }
        // kucing tidak menahan klik: ketukan tetap sampai ke halaman, hanya tekan-lalu-geser yang mengangkatnya
        let muka = self.pos - Vec2::new(0.0, 34.0 * skala);
        let di_badan = Rect::from_center_size(muka, Vec2::new(54.0, 76.0) * skala).contains(m);
        let ikon = ctx.output(|o| o.cursor_icon);
        if !turun {
            self.pegang = None;
        } else if tekan && di_badan {
            self.pegang = Some((m, ikon == CursorIcon::Text));
        }
        if a == Angkat {
            ctx.set_cursor_icon(CursorIcon::Grabbing);
            if ctx.dragged_id().is_some() {
                ctx.stop_dragging();
            }
        } else if let Some((q, tulisan)) = self.pegang.filter(|p| p.0.distance(m) > 7.0) {
            // geseran milik kanvas atau penggeser tetap didahulukan
            if ctx.dragged_id().is_none() || tulisan {
                ctx.stop_dragging();
                self.ayun = 0.0;
                self.ayun_laju = 0.0;
                baru = Angkat;
            }
            if baru != Angkat || q == m {
                self.pegang = None;
            }
        } else if di_badan && !turun && ikon == CursorIcon::Default {
            ctx.set_cursor_icon(CursorIcon::Grab);
        }
        let diangkat = baru == Angkat && turun;
        let menggulir = now - self.gulir_akhir < 0.55;
        let diam = (now - self.sibuk) as f32;

        if jauh > 52.0 * skala && !menggulir && self.pegang.is_none() && !di_badan {
            self.mengejar = true;
        }
        if jauh < 4.0 || menggulir || di_badan || diangkat || a == Angkat || a == Pusing && !selesai {
            self.mengejar = false;
        }
        // yang wajib dituntaskan dulu sebelum mengejar lagi
        let tertahan = match a {
            Pusing | Senang | Mendarat => !selesai,
            Regang if umur < 0.7 => true,
            _ => false,
        };
        let ramai = self.klik.iter().filter(|k| now - k.1 < 1.4).count();
        if diangkat {
            let vx = ctx.input(|i| i.pointer.velocity().x) / (900.0 * skala);
            self.ayun_laju += ((vx.clamp(-1.0, 1.0) - self.ayun) * 90.0 - self.ayun_laju * 7.0) * dt;
            self.ayun = (self.ayun + self.ayun_laju * dt).clamp(-1.2, 1.2);
        } else if a == Angkat {
            baru = Mendarat;
        } else if ramai >= 6 && a != Pusing {
            self.klik.clear();
            baru = Pusing;
        } else if kabar == Kabar::Beres {
            baru = Senang;
        } else if kabar == Kabar::Masalah {
            baru = Meong;
        } else if menggulir && !tertahan {
            baru = Guling;
            let putar = self.sisa_gulir * (1.0 - (-dt * 7.0).exp());
            self.sisa_gulir -= putar;
            putar_badan = putar;
        } else if (tekan || ganda) && !self.mengejar && !tertahan {
            self.kiri = !self.kiri;
            baru = if di_badan { Dengkur } else if ganda { TepukDua } else if self.kiri { TepukKiri } else { TepukKanan };
            if baru == a {
                self.badan.ganti(baru, now);
            }
        } else if self.mengejar && !tertahan {
            // baru bangun: meregang sebentar sebelum berangkat
            baru = if a == Tidur && umur > 4.0 { Regang } else if turun { Seret } else if self.laju > 230.0 * skala { Lari } else { Jalan };
        } else if now - self.ketik_akhir < 0.9 && !tertahan {
            baru = Ketik;
        } else if selesai || a == Ketik || matches!(a, Jalan | Lari | Seret | Guling) {
            baru = if a == Intai { Terkam } else { Diam };
        } else if a.lama().is_none() {
            baru = if kabar == Kabar::Bekerja {
                Sibuk
            } else if diam > 32.0 {
                Tidur
            } else if diam > 24.0 {
                Rebah
            } else if a == Duduk && umur > 5.0 && diam > 5.0 {
                self.ulah += 1;
                [Regang, Makan, Dengkur, Intai, Meong][self.ulah % 5]
            } else if diam > 1.6 {
                Duduk
            } else if matches!(a, Tidur | Rebah | Sibuk) {
                Diam
            } else {
                a
            };
        }
        if baru != a {
            self.badan.ganti(baru, now);
        }
        let a = self.badan.aksi;
        self.badan.gulir += putar_badan;
        if a != Guling {
            self.sisa_gulir = 0.0;
        }
        if a == Angkat {
            self.badan.gulir = self.ayun;
            let tuju = m + Vec2::new(0.0, 56.0 * skala);
            self.pos += (tuju - self.pos) * (1.0 - (-dt * 28.0).exp());
        }

        // laju mengikuti jarak, naik turunnya dihaluskan
        let ingin = if self.mengejar && matches!(a, Jalan | Lari | Seret) { (jauh * 5.5).clamp(70.0 * skala, 1500.0) } else { 0.0 };
        self.laju += (ingin - self.laju) * (1.0 - (-dt * 12.0).exp());
        if ingin > 0.0 {
            let langkah = (self.laju * dt).min(jauh);
            self.pos += sela / jauh.max(0.01) * langkah;
            let panjang = if a == Lari { 95.0 } else { 34.0 } * skala;
            self.badan.fase = (self.badan.fase + (langkah / panjang).min(dt * 3.4)).fract();
        }
        if self.badan.aksi != Angkat {
            self.pos.x = self.pos.x.clamp(layar.left() + 20.0 * skala, layar.right() - 20.0 * skala);
            self.pos.y = self.pos.y.clamp(layar.top() + 40.0 * skala, layar.bottom() - 12.0 * skala);
        }
        // hadap: searah lari, atau serong ke penonton di sisi penunjuk
        let ingin_hadap = if ingin > 0.0 {
            (sela.y * 2.0).atan2(sela.x)
        } else if matches!(a, Pusing | Senang | Angkat | Mendarat) {
            FRAC_PI_2
        } else if m.x > self.pos.x {
            0.95
        } else {
            PI - 0.95
        };
        let putar = (ingin_hadap - self.hadap + PI).rem_euclid(TAU) - PI;
        self.hadap += putar * (1.0 - (-dt * 11.0).exp());

        let muka = self.pos - Vec2::new(0.0, 34.0 * skala);
        // sedang mengetik: melihat ke keyboard
        let m = if a == Ketik { self.pos + Vec2::new(0.0, 60.0) } else { m };
        let v = (m - muka) / (90.0 * skala);
        let lirik = [-v.x.clamp(-1.0, 1.0), -v.y.clamp(-1.0, 1.0)];
        // saat menggeser sesuatu kucingnya menembus pandang supaya kerjaan tetap terlihat
        // menembus pandang kalau menutupi tombol yang mau diklik
        let tertutup = di_badan && ikon == CursorIcon::PointingHand;
        // menipis hanya selama sesuatu di halaman sedang digeser; klik biasa tidak mengubahnya
        let menggeser = turun && self.pegang.is_none() && ctx.dragged_id().is_some() && ctx.input(|i| i.pointer.is_decidedly_dragging() && i.pointer.press_origin().is_some_and(|q| q.distance(m) > 7.0));
        let alfa = ctx.animate_value_with_time(egui::Id::new("kucing-alfa"), if a != Angkat && (menggeser || tertutup) { 0.4 } else { 1.0 }, 0.15);
        self.alfa = alfa;
        self.badan.tampil(p, now, self.pos, sisi, self.hadap, lirik, alfa);

        // hemat: makin tenang makin jarang digambar; tidur pulas berhenti sama sekali
        if ingin > 0.0 || self.laju > 5.0 || matches!(a, Angkat | Mendarat | TepukKiri | TepukKanan | TepukDua | Terkam) || menggulir || putar.abs() > 0.02 || self.badan.umur(now) < 0.3 {
            ctx.request_repaint();
        } else if fokus && a == Tidur {
            if self.badan.umur(now) < 25.0 {
                ctx.request_repaint_after(Duration::from_millis(125));
            }
        } else if fokus {
            ctx.request_repaint_after(Duration::from_millis(if matches!(a, Sibuk | Ketik) || a.lama().is_some() { 33 } else { 80 }));
        }
    }

    /// Kartu di halaman Tampilan: contoh gerakan dan pilihannya. true = ada yang diubah.
    pub fn kartu(&mut self, ui: &mut egui::Ui, s: &mut Kursor) -> bool {
        let mut ubah = false;
        let now = ui.input(|i| i.time);
        let kar = gambar::karakter(&s.hewan);
        if self.contoh.kar.id != kar.id {
            self.galeri.clear();
            self.contoh.tekstur = None;
        }
        self.contoh.kar = kar;
        let r = ui.horizontal(|ui| {
            let (r, resp) = ui.allocate_exact_size(Vec2::new(190.0, 176.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 8.0, tema::lunak());
            // hemat: diputar hanya selama disorot mouse
            let putar = tema::animasi() && resp.hovered();
            if putar {
                let a = NAMA[self.contoh_ke % NAMA.len()].0;
                if self.contoh.mulai == 0.0 {
                    self.contoh.ganti(a, now);
                } else if self.contoh.umur(now) > a.lama().unwrap_or(2.4) {
                    self.contoh_ke += 1;
                    self.contoh.ganti(NAMA[self.contoh_ke % NAMA.len()].0, now);
                }
            }
            let (a, nama, cara) = NAMA[self.contoh_ke % NAMA.len()];
            if putar {
                let dt = ui.input(|i| i.unstable_dt).min(0.05);
                self.contoh.fase = (self.contoh.fase + dt * if a == Aksi::Lari { 2.2 } else { 1.5 }).fract();
                self.contoh.gulir = if a == Aksi::Angkat { (now as f32 * 4.0).sin() * 0.6 } else { self.contoh.gulir + dt * 5.0 };
                self.contoh.lukis(ui.painter(), now, 160.0, hadap_contoh(a), [0.0, 0.0]);
                ui.ctx().request_repaint_after(Duration::from_millis(33));
            } else if self.contoh.mulai != 0.0 || self.contoh.tekstur.is_none() {
                self.contoh.diamkan(ui.painter(), a, 160.0);
            }
            self.contoh.pasang(&ui.painter().with_clip_rect(r.intersect(ui.clip_rect())), Pos2::new(r.center().x, r.bottom() - 66.0), 160.0, 1.0);
            keterangan(ui, r, nama, if self.desktop { "" } else { cara });
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ubah |= tema::centang(ui, &mut s.kucing, "Hewan yang mengejar mouse").changed();
                ui.add_space(4.0);
                ubah |= tema::pilihan(ui, &mut s.ukuran, &[(0, "Kecil"), (1, "Sedang"), (2, "Besar")]);
                if self.desktop { return }
                ui.add_space(8.0);
                ui.label("Penunjuk mouse");
                ubah |= tema::pilihan(ui, &mut s.penunjuk, &[(0, "Panah biasa"), (1, "Laser"), (2, "Titik hitam")]);
                ui.add_space(4.0);
                ubah |= tema::centang(ui, &mut s.efek, "Efek saat mengeklik").changed();
            });
        });
        ui.add_space(8.0);
        let r2 = ui.scope(|ui| self.pilih_hewan(ui, s, now));
        ubah |= r2.inner;
        crate::tur::tandai(ui.ctx(), "kursor-kartu", r.response.rect.union(r2.response.rect));
        if !tema::animasi() {
            ui.label(egui::RichText::new("Hewan, galeri, dan efek klik butuh \"Hiasan bergerak\" menyala.").color(tema::redup()));
        }
        if self.desktop { return ubah }
        ui.add_space(8.0);
        if tema::tombol(ui, if self.galeri_buka { "Tutup daftar gerakan" } else { "Lihat semua gerakan dan caranya" }) {
            self.galeri_buka = !self.galeri_buka;
        }
        if self.galeri_buka {
            self.galeri(ui, now);
        } else {
            self.galeri.clear();
        }
        ubah
    }

    /// Deretan hewan yang bisa dipilih; yang disorot mouse ikut bergerak.
    fn pilih_hewan(&mut self, ui: &mut egui::Ui, s: &mut Kursor, now: f64) -> bool {
        if self.pilihan.is_empty() {
            self.pilihan.extend(KARAKTER.iter().map(|k| Badan { kar: gambar::karakter(k.id), aksi: Aksi::Duduk, mulai: now - 1.0, dari: gambar::pose(Aksi::Duduk, 0.6, 0.0, 0.0), ..Badan::baru() }));
        }
        let sela = 8.0;
        let kolom = ((ui.available_width() + sela) / 104.0).floor().clamp(1.0, 9.0);
        let lebar = ((ui.available_width() + sela) / kolom - sela).floor().min(130.0);
        let mut ubah = false;
        for baris in self.pilihan.chunks_mut(kolom as usize) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = sela;
                for b in baris {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(lebar, 112.0), egui::Sense::click());
                    let dipakai = s.hewan == b.kar.id;
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    ui.painter().rect(r, 8.0, tema::lunak(), if dipakai { Stroke::new(3.0, tema::ungu()) } else if resp.hovered() { Stroke::new(1.5, tema::hitam()) } else { Stroke::NONE }, egui::StrokeKind::Inside);
                    if b.tekstur.is_none() || resp.hovered() && tema::animasi() {
                        let t = if b.tekstur.is_none() { b.mulai + 0.6 } else { now };
                        b.lukis(ui.painter(), t, 116.0, 1.05, [0.0, 0.0]);
                        if resp.hovered() {
                            ui.ctx().request_repaint_after(Duration::from_millis(33));
                        }
                    }
                    b.pasang(&ui.painter().with_clip_rect(r.intersect(ui.clip_rect())), Pos2::new(r.center().x - 4.0, r.bottom() - 32.0), 116.0, 1.0);
                    ui.painter().text(r.center_bottom() - Vec2::new(0.0, 6.0), egui::Align2::CENTER_BOTTOM, b.kar.nama, tema::f_tebal(12.5), tema::hitam());
                    if resp.clicked() && !dipakai {
                        s.hewan = b.kar.id.to_string();
                        self.badan.ganti(Aksi::Senang, now);
                        ubah = true;
                    }
                }
            });
            ui.add_space(4.0);
        }
        ubah
    }

    /// Semua gerakan sekaligus, masing-masing dengan cara memunculkannya.
    fn galeri(&mut self, ui: &mut egui::Ui, now: f64) {
        ui.add_space(6.0);
        ui.label("Nyalakan hewannya, lalu coba satu per satu. Arahkan mouse ke kotaknya untuk melihat contoh gerakannya.");
        ui.add_space(4.0);
        if self.galeri.is_empty() {
            let kar = self.contoh.kar;
            self.galeri.extend(NAMA.iter().map(|_| Badan { kar, ..Badan::baru() }));
        }
        let gerak = tema::animasi();
        let dt = ui.input(|i| i.unstable_dt).min(0.05);
        // gambar diam pertama dicicil supaya halaman tidak tersendat
        let mut jatah = 4;
        let sela = 10.0;
        let kolom = ((ui.available_width() + sela) / 172.0).floor().max(1.0);
        let lebar = ((ui.available_width() + sela) / kolom - sela).floor();
        let mut letak = Rect::NOTHING;
        for (b, baris) in NAMA.chunks(kolom as usize).enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = sela;
                for (k, &(a, nama, cara)) in baris.iter().enumerate() {
                    let i = b * kolom as usize + k;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(lebar, 146.0), egui::Sense::hover());
                    letak = letak.union(r);
                    if !ui.is_rect_visible(r) {
                        continue;
                    }
                    ui.painter().rect_filled(r, 8.0, tema::lunak());
                    let g = &mut self.galeri[i];
                    if gerak && resp.hovered() {
                        let jeda = if matches!(a, Aksi::TepukKiri | Aksi::TepukKanan | Aksi::TepukDua | Aksi::Meong | Aksi::Dengkur) { Aksi::Duduk } else { Aksi::Diam };
                        // gerakan pendek diselingi jeda supaya awal dan akhirnya terbaca
                        if g.mulai == 0.0 || g.aksi != a && g.umur(now) > 0.6 {
                            g.ganti(a, now);
                        } else if g.aksi == a && a != jeda && a.lama().is_some_and(|l| g.umur(now) > l) {
                            g.ganti(jeda, now);
                        }
                        g.fase = (g.fase + dt * if a == Aksi::Lari { 2.2 } else { 1.5 }).fract();
                        g.gulir = if a == Aksi::Angkat { (now as f32 * 4.0).sin() * 0.6 } else { g.gulir + dt * 5.0 };
                        g.lukis(ui.painter(), now, 122.0, hadap_contoh(a), [0.0, 0.0]);
                        ui.ctx().request_repaint_after(Duration::from_millis(33));
                    } else if g.mulai != 0.0 || g.tekstur.is_none() {
                        if jatah == 0 {
                            ui.ctx().request_repaint();
                        } else {
                            jatah -= 1;
                            g.diamkan(ui.painter(), a, 122.0);
                        }
                    }
                    g.pasang(&ui.painter().with_clip_rect(r.intersect(ui.clip_rect())), Pos2::new(r.center().x - 4.0, r.bottom() - 62.0), 122.0, 1.0);
                    keterangan(ui, r, nama, cara);
                }
            });
        }
        crate::tur::tandai(ui.ctx(), "kucing-galeri", letak);
        if std::mem::take(&mut self.galeri_sorot) {
            ui.scroll_to_rect(letak, Some(egui::Align::Center));
        }
    }
}

/// Nama gerakan dan cara memunculkannya, di dasar kotak contoh.
fn keterangan(ui: &egui::Ui, r: Rect, nama: &str, cara: &str) {
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let cara = p.layout(cara.to_owned(), egui::FontId::proportional(12.0), tema::redup_panel(), r.width() - 12.0);
    p.text(Pos2::new(r.center().x, r.bottom() - 34.0), egui::Align2::CENTER_BOTTOM, nama, tema::f_tebal(13.0), tema::hitam());
    for (i, b) in cara.rows.iter().enumerate() {
        p.text(Pos2::new(r.center().x, r.bottom() - 32.0 + 14.0 * i as f32), egui::Align2::CENTER_TOP, b.text(), egui::FontId::proportional(12.0), tema::redup_panel());
    }
}

/// Efek klik: cincin melebar dan percikan, `f` 0..1.
fn letup(p: &egui::Painter, q: Pos2, f: f32, penunjuk: usize) {
    if !(0.0..1.0).contains(&f) {
        return;
    }
    let w = match penunjuk {
        1 => Color32::from_rgb(255, 38, 60),
        2 => Color32::BLACK,
        _ => tema::ungu(),
    };
    let keluar = 1.0 - (1.0 - f).powi(3);
    let sisa = 1.0 - f;
    p.circle_stroke(q, 6.0 + 20.0 * keluar, Stroke::new(5.0 * sisa, Color32::WHITE.gamma_multiply(0.7 * sisa)));
    p.circle_stroke(q, 6.0 + 20.0 * keluar, Stroke::new(2.8 * sisa, w.gamma_multiply(sisa)));
    for i in 0..7 {
        let v = Vec2::angled(i as f32 * TAU / 7.0 - FRAC_PI_2);
        let (a, b) = (q + v * (13.0 + 19.0 * keluar), q + v * (16.0 + 19.0 * keluar + 7.0 * sisa));
        p.line_segment([a, b], Stroke::new(4.4 * sisa, Color32::WHITE.gamma_multiply(0.7 * sisa)));
        p.line_segment([a, b], Stroke::new(2.4 * sisa, w.gamma_multiply(sisa)));
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use egui::{Event, Modifiers, PointerButton::Primary};

    struct Main { ctx: egui::Context, k: Kucing, t: f64, lihat: Vec<Aksi>, kanvas: bool }
    impl Main {
        fn maju(&mut self, detik: f64, kabar: Kabar, mut ev: Vec<Event>) {
            let s = Kursor { kucing: true, hewan: "hamster".into(), ukuran: 1, penunjuk: 1, efek: true };
            let akhir = self.t + detik;
            loop {
                self.t += 1.0 / 30.0;
                let r = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 700.0))), time: Some(self.t), events: std::mem::take(&mut ev), ..Default::default() };
                let mut o = self.ctx.clone().run_ui(r, |ui| {
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| ui.allocate_exact_size(Vec2::new(1100.0, 5000.0), if self.kanvas { egui::Sense::drag() } else { egui::Sense::hover() }));
                    self.k.tampil(ui.ctx(), &s, kabar)
                });
                o.textures_delta.clear();
                if self.lihat.last() != Some(&self.k.badan.aksi) { self.lihat.push(self.k.badan.aksi); }
                if self.t >= akhir { break; }
            }
        }
        fn klik(&mut self, q: Pos2) {
            for pressed in [true, false] { self.maju(0.01, Kabar::Tidak, vec![Event::PointerButton { pos: q, button: Primary, pressed, modifiers: Modifiers::NONE }]); }
        }
        fn ambil(&mut self) -> Vec<Aksi> { std::mem::take(&mut self.lihat) }
    }

    #[test]
    fn kucing_menanggapi_mouse() {
        use Aksi::*;
        let mut m = Main { ctx: egui::Context::default(), k: Kucing::default(), t: 0.0, lihat: vec![], kanvas: false };
        let (a, b) = (Pos2::new(200.0, 300.0), Pos2::new(1000.0, 400.0));
        m.maju(3.0, Kabar::Tidak, vec![Event::PointerMoved(a)]);
        m.ambil();
        m.maju(4.0, Kabar::Tidak, vec![Event::PointerMoved(b)]);
        let l = m.ambil();
        println!("kejar {l:?}");
        assert!(l.contains(&Lari) && l.last() == Some(&Duduk));
        assert!((m.k.pos - b).length() < 90.0);
        m.klik(b);
        m.maju(0.6, Kabar::Tidak, vec![]);
        let l = m.ambil();
        println!("klik {l:?}");
        assert!(l.contains(&TepukKiri) || l.contains(&TepukKanan));
        m.maju(1.0, Kabar::Tidak, vec![]);
        m.klik(b);
        m.klik(b);
        m.maju(0.6, Kabar::Tidak, vec![]);
        assert!(m.ambil().contains(&TepukDua));
        m.maju(1.5, Kabar::Tidak, vec![]);
        for _ in 0..7 { m.klik(b); }
        m.maju(4.0, Kabar::Tidak, vec![]);
        assert!(m.ambil().contains(&Pusing));
        m.maju(0.6, Kabar::Tidak, vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: Vec2::new(0.0, -200.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Modifiers::NONE }]);
        assert!(m.ambil().contains(&Guling));
        m.maju(1.0, Kabar::Tidak, vec![Event::PointerButton { pos: b, button: Primary, pressed: true, modifiers: Modifiers::NONE }]);
        m.maju(1.5, Kabar::Tidak, vec![Event::PointerMoved(a)]);
        assert!(m.ambil().contains(&Seret));
        m.maju(0.1, Kabar::Tidak, vec![Event::PointerButton { pos: a, button: Primary, pressed: false, modifiers: Modifiers::NONE }]);
        m.maju(3.0, Kabar::Bekerja, vec![]);
        assert!(m.ambil().contains(&Sibuk));
        m.maju(0.01, Kabar::Beres, vec![]);
        m.maju(3.0, Kabar::Tidak, vec![]);
        assert!(m.ambil().contains(&Senang));
        m.maju(60.0, Kabar::Tidak, vec![]);
        let l = m.ambil();
        println!("ditinggal {l:?}");
        assert!(l.contains(&Rebah) && l.last() == Some(&Tidur));
        m.maju(4.0, Kabar::Tidak, vec![Event::PointerMoved(b)]);
        println!("bangun {:?}", m.ambil());
        // diangkat, lalu dilepas
        let badan = m.k.pos - Vec2::new(0.0, 30.0);
        let diam = m.k.pos;
        m.maju(2.0, Kabar::Tidak, vec![Event::PointerMoved(badan)]);
        assert!((m.k.pos - diam).length() < 12.0, "kucing menghindar saat mau diangkat");
        m.maju(0.1, Kabar::Tidak, vec![Event::PointerButton { pos: badan, button: Primary, pressed: true, modifiers: Modifiers::NONE }]);
        let atas = Pos2::new(500.0, 200.0);
        m.maju(0.8, Kabar::Tidak, vec![Event::PointerMoved(atas)]);
        assert!((m.k.pos - atas).length() < 80.0);
        m.maju(0.8, Kabar::Tidak, vec![Event::PointerButton { pos: atas, button: Primary, pressed: false, modifiers: Modifiers::NONE }]);
        let l = m.ambil();
        println!("angkat {l:?}");
        assert!(l.contains(&Angkat) && l.contains(&Mendarat));
        m.maju(0.8, Kabar::Tidak, vec![Event::Text("a".into())]);
        assert!(m.ambil().contains(&Ketik));
        m.maju(4.0, Kabar::Tidak, vec![]);
        // ditekan lama tanpa digeser: tetap jelas; baru menipis saat kanvas digeser
        m.kanvas = true;
        m.maju(4.0, Kabar::Tidak, vec![Event::PointerMoved(a)]);
        m.maju(1.5, Kabar::Tidak, vec![Event::PointerButton { pos: a, button: Primary, pressed: true, modifiers: Modifiers::NONE }]);
        assert!(m.k.alfa == 1.0, "memudar saat diklik: {}", m.k.alfa);
        m.maju(0.6, Kabar::Tidak, vec![Event::PointerMoved(a + Vec2::new(90.0, 0.0))]);
        assert!(m.k.alfa < 0.5, "tidak menipis saat menggeser: {}", m.k.alfa);
        m.maju(4.0, Kabar::Tidak, vec![Event::PointerButton { pos: a + Vec2::new(90.0, 0.0), button: Primary, pressed: false, modifiers: Modifiers::NONE }]);
        assert!(m.k.alfa == 1.0);
        // mouse keluar jendela: tetap di tempat
        let q = m.k.pos;
        m.maju(2.0, Kabar::Tidak, vec![Event::PointerGone]);
        assert!((m.k.pos - q).length() < 1.0);
    }
}

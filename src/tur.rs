//! Tur fitur baru: sesudah update, layar digelapkan, bagian yang baru disorot dan didemokan dengan kursor contoh.
//! Jalan sendiri sekali per versi, tanpa ditanya; bisa diulang dari Tentang & update.
//!
//! Setiap rilis yang menambah atau mengubah fitur: tambahkan langkahnya di TUR, lalu tandai() bagian layarnya.

use crate::tema;
use crate::update;
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};

pub struct Langkah {
    /// halaman yang dibuka lebih dulu (kosong = tetap)
    pub hal: &'static str,
    /// perintah sebelum menyorot
    pub awal: &'static str,
    /// nama bagian layar yang disorot (lihat `tandai`)
    pub sorot: &'static str,
    /// tujuan kursor contoh (kosong = tanpa kursor)
    pub tunjuk: &'static str,
    /// yang terjadi saat kursor contoh mengetuk
    pub aksi: &'static str,
    pub judul: &'static str,
    pub isi: &'static str,
}

/// Lama satu langkah sebelum maju sendiri: cukup untuk gerak contohnya dan membaca isinya.
fn lama(l: &Langkah) -> f32 {
    4.0 + l.isi.split_whitespace().count() as f32 * 0.28
}

/// Terbaru di atas.
const TUR: &[(&str, &[Langkah])] = &[
    (
        "1.8.3",
        &[
            Langkah { hal: "layout", awal: "", sorot: "layout-folder", tunjuk: "", aksi: "", judul: "Folder ekspor bisa diganti", isi: "Tulis nama folder yang kamu mau sebelum menekan Ekspor. Mau pindah tempat, misalnya ke drive D? Tekan Ganti lokasi." },
        ],
    ),
    (
        "1.8.2",
        &[
            Langkah { hal: "layout", awal: "", sorot: "layout-rata", tunjuk: "", aksi: "", judul: "Ratakan gambar seperti di Corel", isi: "Klik panelnya, lalu pilih rata kiri, tengah, kanan, atas, atau bawah. Bisa juga lewat keyboard: L, R, T, B, C, dan E." },
        ],
    ),
    (
        "1.8.1",
        &[
            Langkah { hal: "vector", awal: "", sorot: "vec-simpan", tunjuk: "", aksi: "", judul: "Hasilnya gampang dicari", isi: "Sesudah selesai, lokasi hasilnya muncul di sini bersama tombol Buka folder hasil dan Buka hasilnya. Sama juga di Halftone, Upscale, dan Konversi." },
        ],
    ),
    (
        "1.8.0",
        &[
            Langkah { hal: "pet", awal: "", sorot: "pet-cara", tunjuk: "", aksi: "", judul: "Kucing lebih ekspresif, bisa tarung dan romantis", isi: "Mukanya sekarang ikut kegiatannya. Keluarkan dua kucing atau lebih. Sesekali mereka berantem atau mesra sendiri. Mau langsung lihat? Klik kanan salah satu kucing, lalu pilih Ajak tarung atau Ajak romantis." },
        ],
    ),
    (
        "1.7.0",
        &[
            Langkah { hal: "pet", awal: "", sorot: "pet-mainan", tunjuk: "", aksi: "", judul: "Mainan untuk kucing", isi: "Klik salah satu untuk mengeluarkannya. Pencet supaya penyet, atau tekan lalu ayunkan untuk melempar. Kucing di dekatnya akan mengejar. Kucingnya sendiri juga bisa dilempar atau ditaruh di atas panel Ivy." },
            Langkah { hal: "pet", awal: "", sorot: "pet-suara", tunjuk: "", aksi: "", judul: "Suara buatan sendiri", isi: "Pilih kejadiannya, lalu rekam suaramu atau unggah berkas audio. Yang tidak diisi tetap hening." },
        ],
    ),
    (
        "1.6.0",
        &[
            Langkah { hal: "pet", awal: "", sorot: "pet-pilih", tunjuk: "", aksi: "", judul: "Menu baru: Pet", isi: "Delapan kucing 3D yang hidup di layar komputermu: jalan-jalan di atas taskbar dan jendela lain, bisa dielus, diangkat, dan disuruh joget lewat klik kanan. Klik kartunya untuk mengeluarkannya. Namanya boleh diganti, kecuali Ivy." },
            Langkah { hal: "halftone", awal: "", sorot: "ht-jenis", tunjuk: "", aksi: "", judul: "Halftone & DTF", isi: "Gambar jadi titik, garis, kotak, gelombang, butiran dan lainnya. Untuk sablon DTF, warna kaosnya dilubangi jadi raster transparan." },
            Langkah { hal: "vector", awal: "", sorot: "vec-warna", tunjuk: "", aksi: "", judul: "Ganti warna hasil vector", isi: "Klik langsung warnanya di gambar atau di sini, lalu pilih warna penggantinya. Garis vectornya juga bisa ditampilkan." },
            Langkah { hal: "layout", awal: "", sorot: "layout-logo", tunjuk: "", aksi: "", judul: "Tempel logo di Layout Pola", isi: "Pasang logo atau tulisan di panel yang kamu pilih, lalu atur letak dan ukurannya. Ikut tercetak saat diekspor." },
        ],
    ),
    (
        "1.5.1",
        &[
            Langkah { hal: "kalender", awal: "januari", sorot: "kal-kisi", tunjuk: "kal-tanggal", aksi: "", judul: "Kalender lebih rapi", isi: "Tanggal yang penting untuk jualan sekarang berwarna penuh: hari besar, promo, cutoff, dan gajian. Klik tanggal mana saja untuk detailnya." },
            Langkah { hal: "kalender", awal: "ketuk", sorot: "kal-detail", tunjuk: "", aksi: "", judul: "Detail tiap tanggal", isi: "Apa yang harus disiapkan, waktunya ganti dekorasi, dan ide motifnya ada di sini. Tugas untuk tanggal itu juga ditulis di sini." },
            Langkah { hal: "kalender", awal: "tab-rencana", sorot: "kal-bulan", tunjuk: "", aksi: "", judul: "Grand tema setahun", isi: "Dua belas bulan dalam satu layar. Klik bulannya untuk membuka kalendernya." },
            Langkah { hal: "mockup", awal: "", sorot: "mockup-cermin", tunjuk: "", aksi: "", judul: "Cermin motif di mockup", isi: "Balik motif kiri-kanan atau atas-bawah langsung di mockup. Pilih Semua untuk seluruh baju, atau klik satu bagian saja." },
            Langkah { hal: "layout", awal: "", sorot: "layout-tampilan", tunjuk: "", aksi: "", judul: "Depan kanan & kiri bareng", isi: "Sekarang di Susunan cetak pun dua sisi depan bergeser bersama, jadi motifnya tetap menyambung. Bisa dipisah lewat centang di bawah daftar panel." },
            Langkah { hal: "tampilan", awal: "", sorot: "kursor-kartu", tunjuk: "", aksi: "", judul: "Kursor hewan", isi: "Pilih kucing, shiba, kelinci atau hamster yang mengejar mouse, menepuk saat kamu klik, ikut mengetik, dan bisa diangkat dengan tekan lalu geser. Penunjuknya bisa diganti laser atau titik hitam. Nyalakan di sini kalau mau." },
            Langkah { hal: "tampilan", awal: "kucing-galeri", sorot: "kucing-galeri", tunjuk: "", aksi: "", judul: "Cara memainkannya", isi: "Semua gerakannya beserta caranya, misalnya putar scroll supaya dia berguling. Arahkan mouse ke kotaknya untuk melihat contohnya. Daftar ini bisa dibuka lagi kapan saja dari menu Tampilan." },
        ],
    ),
    (
        "1.5.0",
        &[
            Langkah { hal: "beranda", awal: "", sorot: "nav-kalender", tunjuk: "nav-kalender", aksi: "hal:kalender", judul: "Menu baru: Kalender", isi: "Kalender 2027, rencana tahunan, tugas dan catatan sekarang ada di Ivy." },
            Langkah { hal: "kalender", awal: "tab-catatan", sorot: "kal-tab", tunjuk: "", aksi: "", judul: "Tugas dan catatan", isi: "Tab Tugas mengurutkan yang paling mendesak. Tab Catatan untuk ide dan hal penting lainnya." },
            Langkah { hal: "beranda", awal: "", sorot: "beranda-ringkas", tunjuk: "", aksi: "", judul: "Ringkasannya di Beranda", isi: "Jadwal terdekat, tugas mendesak dan satu catatan pilihanmu tampil setiap kali Ivy dibuka." },
        ],
    ),
];

/// Langkah tur untuk versi sesudah `lama` (kosong = semua yang ada di versi terbaru).
pub fn langkah(lama: &str) -> Vec<&'static Langkah> {
    // melompati beberapa versi: diputar dari yang paling lama
    TUR.iter()
        .enumerate()
        .rev()
        .filter(|(i, (v, _))| !update::lebih_baru(v, update::VERSI) && if lama.is_empty() { *i == 0 } else { update::lebih_baru(v, lama) })
        .flat_map(|(_, (_, l))| l.iter())
        .collect()
}

/// Catat letak satu bagian layar pada gambar ini, supaya bisa disorot.
pub fn tandai(ctx: &egui::Context, nama: &str, r: Rect) {
    let n = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(("tur", nama)), (n, r)));
}

/// Bagian ini sedang disorot tur?
pub fn dicari(ctx: &egui::Context, nama: &str) -> bool {
    let kini = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, &'static str)>(egui::Id::new("tur-dicari"))).is_some_and(|(n, t)| t == nama && kini <= n + 2)
}

/// Seperti `tandai`, untuk bagian di kolom yang bisa digulir: digulirkan dulu supaya kelihatan saat disorot.
pub fn tandai_gulir(ui: &egui::Ui, nama: &str, r: Rect) {
    if dicari(ui.ctx(), nama) && !ui.clip_rect().contains_rect(r.shrink(4.0)) {
        ui.scroll_to_rect(r, Some(egui::Align::Center));
    }
    tandai(ui.ctx(), nama, r.intersect(ui.clip_rect()));
}

fn letak(ctx: &egui::Context, nama: &str) -> Option<Rect> {
    let (n, r): (u64, Rect) = ctx.data(|d| d.get_temp(egui::Id::new(("tur", nama))))?;
    let r = r.intersect(ctx.content_rect().shrink(4.0));
    (n == ctx.cumulative_pass_nr() && r.width() > 8.0 && r.height() > 8.0).then_some(r)
}

pub struct Tur {
    langkah: Vec<&'static Langkah>,
    i: usize,
    /// detik langkah ini mulai (None = belum dimulai)
    mulai: Option<f64>,
    ditekan: bool,
    /// detik yang sudah berjalan menuju langkah berikutnya (berhenti saat balonnya disorot kursor)
    jalan: f32,
    dari: Option<Rect>,
    kini: Option<Rect>,
    kursor: Pos2,
    tinggi: f32,
}

#[derive(Default)]
pub struct Perintah {
    pub hal: &'static str,
    pub aksi: Vec<&'static str>,
    pub selesai: bool,
    /// ditonton sampai langkah terakhir, bukan dilewati
    pub tuntas: bool,
}

fn halus(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Tur {
    pub fn baru(langkah: Vec<&'static Langkah>) -> Option<Tur> {
        (!langkah.is_empty()).then_some(Tur { langkah, i: 0, mulai: None, ditekan: false, jalan: 0.0, dari: None, kini: None, kursor: Pos2::ZERO, tinggi: 170.0 })
    }

    fn ke(&mut self, i: usize) {
        self.i = i;
        self.mulai = None;
        self.ditekan = false;
        self.jalan = 0.0;
        self.dari = self.kini;
    }

    /// Digambar paling akhir, di atas segalanya. Selama tur, klik ke halaman di bawahnya ditahan.
    pub fn tampil(&mut self, ctx: &egui::Context) -> Perintah {
        let mut keluar = Perintah::default();
        let now = ctx.input(|i| i.time);
        let l = self.langkah[self.i];
        let layar = ctx.content_rect();
        if self.mulai.is_none() {
            self.mulai = Some(now);
            keluar.hal = l.hal;
            keluar.aksi.push(l.awal);
            if self.i == 0 {
                self.kursor = layar.center();
            }
            // kotak isian di bawahnya jangan ikut menerima ketikan
            ctx.memory_mut(|m| if let Some(f) = m.focused() { m.surrender_focus(f) });
        }
        let gerak = tema::animasi();
        let t = if gerak { (now - self.mulai.unwrap()) as f32 } else { 10.0 };
        ctx.request_repaint_after(std::time::Duration::from_millis(if gerak { 16 } else { 200 }));

        let kini = ctx.cumulative_pass_nr();
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("tur-dicari"), (kini, l.sorot)));
        // sorotan meluncur dari bagian sebelumnya
        let tuju = letak(ctx, l.sorot).map(|r| r.expand(6.0).intersect(layar.shrink(3.0)));
        let sorot = tuju.map(|b| {
            let a = self.dari.unwrap_or(Rect::from_center_size(b.center(), layar.size()));
            let f = halus(t / 0.4);
            Rect::from_min_max(a.min.lerp(b.min, f), a.max.lerp(b.max, f))
        });
        self.kini = sorot.or(self.kini);

        let (mut maju, mut mundur, mut tutup) = (false, false, false);
        // tetap di atas popup yang sedang didemokan
        ctx.move_to_top(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("tur-fitur")));
        egui::Area::new(egui::Id::new("tur-fitur")).order(egui::Order::Foreground).fixed_pos(layar.min).constrain(false).show(ctx, |ui| {
            // mengetuk bagian yang disorot sama dengan "Lanjut"
            ui.allocate_rect(layar, Sense::click_and_drag());
            let ketuk = ctx.input(|i| i.pointer.primary_clicked().then(|| i.pointer.interact_pos()).flatten());
            let p = ui.painter().clone();
            let gelap = Color32::from_black_alpha(if self.i == 0 { (165.0 * halus(t / 0.3)) as u8 } else { 165 });
            match sorot {
                Some(s) => {
                    for r in [
                        Rect::from_min_max(layar.min, egui::pos2(layar.right(), s.top())),
                        Rect::from_min_max(egui::pos2(layar.left(), s.bottom()), layar.max),
                        Rect::from_min_max(egui::pos2(layar.left(), s.top()), s.left_bottom()),
                        Rect::from_min_max(s.right_top(), egui::pos2(layar.right(), s.bottom())),
                    ] {
                        p.rect_filled(r, 0.0, gelap);
                    }
                    let denyut = if gerak { (t * 3.2).sin() * 0.5 + 0.5 } else { 0.5 };
                    p.rect_stroke(s, 3.0, Stroke::new(3.0, tema::stabilo()), egui::StrokeKind::Outside);
                    p.rect_stroke(s.expand(4.0 + 5.0 * denyut), 5.0, Stroke::new(2.0, tema::stabilo().gamma_multiply(0.6 * (1.0 - denyut))), egui::StrokeKind::Outside);
                }
                None => {
                    p.rect_filled(layar, 0.0, gelap);
                }
            }
            // balon keterangan di sisi yang muat
            let lb = 350.0f32.min(layar.width() - 24.0);
            let (w, h) = (lb + 6.0, self.tinggi);
            let pos = match tuju {
                Some(s) => {
                    let y = s.center().y - h / 2.0;
                    let x = s.center().x - w / 2.0;
                    let calon = [egui::pos2(s.right() + 18.0, y), egui::pos2(x, s.bottom() + 18.0), egui::pos2(x, s.top() - h - 18.0), egui::pos2(s.left() - w - 18.0, y)];
                    let muat = layar.shrink(8.0);
                    let jepit = |q: Pos2, tegak: bool| if tegak { egui::pos2(q.x.clamp(muat.left(), (muat.right() - w).max(muat.left())), q.y) } else { egui::pos2(q.x, q.y.clamp(muat.top(), (muat.bottom() - h).max(muat.top()))) };
                    calon
                        .iter()
                        .enumerate()
                        .map(|(i, q)| jepit(*q, i == 1 || i == 2))
                        .find(|q| muat.contains_rect(Rect::from_min_size(*q, Vec2::new(w, h))))
                        // tidak ada sisi yang muat: di pojok kanan bawah, menutupi sesedikit mungkin
                        .unwrap_or(egui::pos2(muat.right() - w, muat.bottom() - h))
                }
                None => layar.center() - Vec2::new(w, h) / 2.0,
            };
            let muncul = halus((t - 0.15) / 0.25);
            let mut b = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos + Vec2::new(0.0, (1.0 - muncul) * 10.0), Vec2::new(lb, 10.0))).layout(egui::Layout::top_down(egui::Align::Min)));
            b.multiply_opacity(muncul);
            let r = egui::Frame::new().fill(tema::putih()).stroke(tema::tepi()).corner_radius(tema::sudut()).shadow(tema::bayangan(6)).inner_margin(18).show(&mut b, |ui| {
                ui.visuals_mut().override_text_color = Some(tema::hitam());
                ui.set_width(lb - 36.0);
                ui.horizontal(|ui| {
                    tema::lencana(ui, "Baru", tema::stabilo());
                    ui.label(RichText::new(format!("{} dari {}", self.i + 1, self.langkah.len())).small().color(tema::redup()));
                });
                ui.label(RichText::new(tema::kap(l.judul)).font(tema::f_judul(24.0)).color(tema::hitam()));
                ui.label(l.isi);
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let akhir = self.i + 1 == self.langkah.len();
                    maju = tema::tombol_warna(ui, true, if akhir { "Selesai" } else { "Lanjut" }, tema::stabilo());
                    if self.i > 0 {
                        mundur = tema::tombol(ui, "Kembali");
                    }
                    if !akhir {
                        tutup = tema::tombol(ui, "Lewati");
                    }
                });
            });
            let kotak = r.response.rect;
            self.tinggi = kotak.height();
            // mengetuk bagian yang disorot sama dengan "Lanjut"
            maju |= ketuk.zip(tuju).is_some_and(|(q, s)| s.contains(q) && !kotak.contains(q));
            // maju sendiri, kecuali langkah terakhir yang menunggu "Selesai"
            if self.i + 1 < self.langkah.len() {
                if !ctx.pointer_latest_pos().is_some_and(|q| kotak.contains(q)) {
                    self.jalan += ctx.input(|i| i.unstable_dt).min(0.25);
                }
                let f = (self.jalan / lama(l)).min(1.0);
                let g = Rect::from_min_size(egui::pos2(kotak.left() + 18.0, kotak.bottom() - 10.0), Vec2::new((kotak.width() - 36.0) * f, 4.0));
                b.painter().rect_filled(g, 2.0, tema::ungu());
                maju |= f >= 1.0;
            }

            // kursor contoh: meluncur, mengetuk, lalu aksinya terjadi
            if !l.tunjuk.is_empty() && !self.ditekan {
                if let Some(q) = letak(ctx, l.tunjuk) {
                    let f = halus((t - 0.7) / 0.9);
                    let c = self.kursor.lerp(q.center(), f);
                    let tekan = ((t - 1.7) / 0.35).clamp(0.0, 1.0);
                    if tekan > 0.0 {
                        p.circle_stroke(c, 6.0 + 22.0 * tekan, Stroke::new(3.0 * (1.0 - tekan), tema::stabilo()));
                    }
                    let s = 1.0 - 0.15 * (tekan * std::f32::consts::PI).sin();
                    let v = |x: f32, y: f32| c + Vec2::new(x, y) * s;
                    let badan = [v(0.0, 0.0), v(0.0, 22.0), v(5.5, 17.0), v(15.5, 15.5)];
                    p.add(egui::Shape::convex_polygon(badan.to_vec(), Color32::WHITE, Stroke::new(2.0, Color32::BLACK)));
                    if t > 2.05 {
                        self.kursor = q.center();
                        self.ditekan = true;
                        keluar.aksi.push(l.aksi);
                    }
                }
            } else if !self.ditekan && t > 0.7 {
                self.ditekan = true;
                keluar.aksi.push(l.aksi);
            }
        });
        ctx.input(|i| {
            maju |= i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::Enter);
            mundur |= i.key_pressed(egui::Key::ArrowLeft) && self.i > 0;
            tutup |= i.key_pressed(egui::Key::Escape);
        });
        if tutup || (maju && self.i + 1 == self.langkah.len()) {
            keluar.selesai = true;
            keluar.tuntas = !tutup;
        } else if maju {
            // belum sempat dicontohkan: hasilnya tetap dipakai langkah berikutnya
            if !self.ditekan {
                keluar.aksi.push(l.aksi);
            }
            self.ke(self.i + 1);
        } else if mundur {
            self.ke(self.i - 1);
        }
        keluar
    }
}

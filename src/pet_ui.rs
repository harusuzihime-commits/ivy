//! Halaman Pet: dipakai Ivy dan Ivy Pet.

use crate::{suara, tema, tur};
use eframe::egui::{self, Color32, RichText, Sense, Stroke, Vec2};
use std::collections::HashMap;
use std::path::Path;

#[derive(Default)]
pub struct HalPet {
    pub kandang: crate::pet::Kandang,
    /// di aplikasi Ivy Pet: tanpa keterangan tentang antrian dan panel Ivy
    pub saja: bool,
    tex: HashMap<&'static str, egui::TextureHandle>,
    galat: Option<String>,
}

fn ke_warna(img: image::RgbaImage) -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}

impl HalPet {
    pub fn saja(kandang: crate::pet::Kandang) -> HalPet { HalPet { kandang, saja: true, ..Default::default() } }
    /// true = setelannya berubah.
    pub fn isi(&mut self, ui: &mut egui::Ui, data: &Path, s: &mut crate::data::Pet) -> bool {
        use crate::pet::JENIS;
        let mut ubah = false;
        tema::kotak(ui, |ui| {
            ui.horizontal(|ui| {
                if tema::centang(ui, &mut s.aktif, "Keluarkan pet ke layar").changed() {
                    if s.hewan.is_empty() { s.hewan.push("ivy".into()) }
                    ubah = true;
                }
                if s.aktif {
                    ui.add_space(10.0);
                    if tema::tombol(ui, "Panggil ke sini") {
                        self.kandang.panggil();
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
                        if !self.tex.contains_key(j.id) {
                            if let Some(img) = crate::pet::contoh(data, j.id) {
                                self.tex.insert(j.id, ui.ctx().load_texture(j.id, ke_warna(img), egui::TextureOptions::LINEAR));
                            }
                        }
                        if let Some(t) = self.tex.get(j.id) {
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
                    if tema::tombol(ui, "Simpan semua mainan") { self.kandang.simpan_mainan() }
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
                    if !self.tex.contains_key(m.nama) {
                        if let Some(img) = crate::pet::contoh_mainan(i) {
                            self.tex.insert(m.nama, ui.ctx().load_texture(m.nama, ke_warna(img), egui::TextureOptions::LINEAR));
                        }
                    }
                    if let Some(t) = self.tex.get(m.nama) {
                        // ditekan: penyet
                        let q = ui.ctx().animate_bool_with_time(resp.id.with("penyet"), resp.is_pointer_button_down_on(), 0.09);
                        let g = egui::Rect::from_center_size(r.center_top() + Vec2::new(0.0, 48.0 - 4.0 * hv + 14.0 * q), Vec2::new(92.0 * (1.0 + 0.2 * q), 92.0 * (1.0 - 0.32 * q)));
                        ui.painter().image(t.id(), g, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                    }
                    ui.painter().text(r.center_bottom() - Vec2::new(0.0, 30.0), egui::Align2::CENTER_BOTTOM, m.nama, tema::f_tebal(15.0), tema::hitam());
                    ui.painter().text(r.center_bottom() - Vec2::new(0.0, 11.0), egui::Align2::CENTER_BOTTOM, m.sifat, egui::FontId::proportional(12.5), tema::redup_panel());
                    if resp.clicked() {
                                    if !s.aktif {
                            if s.hewan.is_empty() { s.hewan.push("ivy".into()) }
                            s.aktif = true;
                            ubah = true;
                        }
                        self.kandang.mainan(i);
                    }
                }
            });
            ui.min_rect()
        });
        tur::tandai_gulir(ui, "pet-mainan", k);
        ui.add_space(12.0);
        ubah |= self.suara(ui, &mut s.suara);
        ui.add_space(12.0);
        let k = tema::kotak(ui, |ui| {
            tema::sub(ui, "Cara mainnya");
            for (a, b) in [
                ("Gosok mouse di badannya", "dia keenakan"),
                ("Klik", "dia lompat, muter, melet, atau malah kaget"),
                ("Tekan lalu geser", if self.saja { "dia terangkat. Lepas di atas jendela lain, dia duduk di sana. Jendelanya diminimalkan lalu dibuka lagi, dia balik ke tempatnya" } else { "dia terangkat. Lepas di atas jendela lain atau di atas panel Ivy, dia duduk di sana. Jendelanya diminimalkan lalu dibuka lagi, dia balik ke tempatnya" }),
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
            ui.label(RichText::new(if self.saja { "Saat ada aplikasi layar penuh, mereka sembunyi sendiri." } else { "Antrian selesai: semuanya ikut senang. Ada yang gagal: mereka kaget. Saat ada aplikasi layar penuh, mereka sembunyi sendiri." }).color(tema::redup()));
            ui.min_rect()
        });
        tur::tandai_gulir(ui, "pet-cara", k);
        ui.add_space(14.0);
        ubah
    }

    /// Suara buatan sendiri, satu per kejadian. true = setelannya berubah.
    fn suara(&mut self, ui: &mut egui::Ui, s: &mut suara::Setelan) -> bool {
        let mut ubah = false;
        let merekam = suara::merekam();
        let k = tema::kotak(ui, |ui| {
            tema::sub(ui, "Suara");
            ui.label(RichText::new(format!("Bawaannya hening. Isi yang kamu mau: rekam sendiri (paling lama {:.0} detik) atau unggah berkas mp3, m4a, wav, wma. Semuanya tersimpan di komputer ini saja.", suara::TERLAMA)).color(tema::redup()));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ubah |= tema::centang(ui, &mut s.aktif, "Nyalakan suara").changed();
                ui.add_space(14.0);
                tema::label(ui, "Volume");
                let r = tema::geser(ui, &mut s.volume, 0.0..=100.0, 0, "%");
                ubah |= r.drag_stopped() || r.lost_focus();
            });
            if let Some(g) = self.galat.clone().or_else(suara::galat) {
                ui.label(RichText::new(g).color(tema::merah()));
            }
            ui.add_space(6.0);
            for j in suara::SLOT.iter().filter(|j| !self.saja || !matches!(j.id, "beres" | "gagal")) {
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
                                self.galat = suara::unggah(s, j.id, &f).err().map(|e| e.to_string());
                                if self.galat.is_none() { suara::coba(j.id) }
                                ubah = true;
                            }
                        }
                        if tema::tombol(&mut e, "Rekam") {
                            self.galat = None;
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
}

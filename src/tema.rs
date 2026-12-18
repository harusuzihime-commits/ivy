//! Tampilan Ivy: neo-brutalism.
//! Garis hitam tebal, bayangan keras tanpa blur, sudut hampir siku, sidebar hitam,
//! aksen ungu + hijau stabilo, judul kapital tebal yang rapat (Impact).

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, RichText, Sense, Shadow,
    Stroke, TextStyle, Vec2,
};
use std::sync::Arc;

pub const HITAM: Color32 = Color32::from_rgb(0x0A, 0x0A, 0x0A);
pub const ABU_GELAP: Color32 = Color32::from_rgb(0x1C, 0x1C, 0x1C); // hover di sidebar
pub const LATAR: Color32 = Color32::from_rgb(0xE9, 0xE9, 0xE6); // latar halaman
pub const PUTIH: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const REDUP: Color32 = Color32::from_rgb(0x55, 0x55, 0x55); // teks sekunder
pub const UNGU: Color32 = Color32::from_rgb(0x9B, 0x5C, 0xFF);
pub const UNGU_MUDA: Color32 = Color32::from_rgb(0xE6, 0xD9, 0xFF);
pub const STABILO: Color32 = Color32::from_rgb(0xD4, 0xFF, 0x1E);
pub const HIJAU: Color32 = Color32::from_rgb(0x7D, 0xF0, 0x9B);
pub const PINK: Color32 = Color32::from_rgb(0xFF, 0xA6, 0xCF);
pub const MAGENTA_GARIS: Color32 = Color32::from_rgb(0xFF, 0x3D, 0x9A);
pub const MERAH: Color32 = Color32::from_rgb(0xE0, 0x3A, 0x2F);

pub const TEBAL: f32 = 2.0;
pub const GESER: i8 = 4; // jarak bayangan keras

pub fn f_judul(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("judul".into()))
}
pub fn f_tebal(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("tebal".into()))
}

fn muat_font(fonts: &mut FontDefinitions, nama: &str, file: &str) -> bool {
    match std::fs::read(std::path::Path::new("C:/Windows/Fonts").join(file)) {
        Ok(b) => {
            fonts.font_data.insert(nama.into(), Arc::new(FontData::from_owned(b)));
            true
        }
        Err(_) => false,
    }
}

pub fn pasang(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let dasar: Vec<String> = fonts.families[&FontFamily::Proportional].clone();
    let mut keluarga = |nama: &str, file: &[(&str, &str)]| -> Vec<String> {
        let mut v: Vec<String> = file.iter().filter(|(n, f)| muat_font(&mut fonts, n, f)).map(|(n, _)| n.to_string()).collect();
        let _ = nama;
        v.extend(dasar.iter().cloned());
        v
    };
    let isi = keluarga("isi", &[("segoe", "segoeui.ttf"), ("simbol", "seguisym.ttf")]);
    let tebal = keluarga("tebal", &[("segoe-b", "segoeuib.ttf"), ("simbol", "seguisym.ttf")]);
    let judul = keluarga("judul", &[("impact", "impact.ttf"), ("segoe-b", "segoeuib.ttf")]);
    fonts.families.insert(FontFamily::Proportional, isi);
    fonts.families.insert(FontFamily::Name("tebal".into()), tebal);
    fonts.families.insert(FontFamily::Name("judul".into()), judul);
    ctx.set_fonts(fonts);

    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, f_judul(30.0)),
            (TextStyle::Body, FontId::proportional(14.5)),
            (TextStyle::Button, f_tebal(13.5)),
            (TextStyle::Small, FontId::proportional(12.0)),
            (TextStyle::Monospace, FontId::monospace(12.5)),
        ]
        .into();
        s.spacing.item_spacing = Vec2::new(10.0, 8.0);
        s.spacing.button_padding = Vec2::new(14.0, 7.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.window_margin = Margin::same(16);

        let v = &mut s.visuals;
        *v = egui::Visuals::light();
        v.text_options.color_transfer_function = egui::epaint::FontColorTransferFunction::Off;
        v.panel_fill = LATAR;
        v.window_fill = PUTIH;
        v.extreme_bg_color = PUTIH;
        v.faint_bg_color = Color32::from_rgb(0xF4, 0xF4, 0xF1);
        v.override_text_color = Some(HITAM);
        v.hyperlink_color = UNGU;
        v.warn_fg_color = Color32::from_rgb(0xB8, 0x5C, 0x00);
        v.error_fg_color = MERAH;
        v.selection.bg_fill = UNGU_MUDA;
        v.selection.stroke = Stroke::new(TEBAL, HITAM);
        v.window_corner_radius = CornerRadius::same(2);
        v.menu_corner_radius = CornerRadius::same(2);
        v.window_stroke = Stroke::new(TEBAL, HITAM);
        v.window_shadow = Shadow { offset: [GESER, GESER], blur: 0, spread: 0, color: HITAM };
        v.popup_shadow = Shadow { offset: [GESER, GESER], blur: 0, spread: 0, color: HITAM };
        let r = CornerRadius::same(2);
        let garis = Stroke::new(TEBAL, HITAM);
        let w = &mut v.widgets;
        for (wv, isi, lemah) in [
            (&mut w.noninteractive, PUTIH, PUTIH),
            (&mut w.inactive, PUTIH, PUTIH),
            (&mut w.hovered, STABILO, STABILO),
            (&mut w.active, UNGU, UNGU),
            (&mut w.open, PUTIH, PUTIH),
        ] {
            wv.bg_fill = isi;
            wv.weak_bg_fill = lemah;
            wv.bg_stroke = garis;
            wv.fg_stroke = Stroke::new(1.5, HITAM);
            wv.corner_radius = r;
            wv.expansion = 0.0;
        }
        w.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0xBB, 0xBB, 0xB5));
        // rel slider & latar kontrol: abu supaya terlihat di atas kotak putih
        w.inactive.bg_fill = Color32::from_rgb(0xD9, 0xD9, 0xD3);
        w.noninteractive.bg_fill = Color32::from_rgb(0xD9, 0xD9, 0xD3);
        v.slider_trailing_fill = true;
        s.spacing.slider_rail_height = 10.0;
        s.spacing.slider_width = 260.0;
    });
}

/// Kotak putih bergaris tebal dengan bayangan keras.
pub fn kotak<R>(ui: &mut egui::Ui, isi: impl FnOnce(&mut egui::Ui) -> R) -> R {
    kotak_warna(ui, PUTIH, isi)
}

pub fn kotak_warna<R>(ui: &mut egui::Ui, warna: Color32, isi: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(warna)
        .stroke(Stroke::new(TEBAL, HITAM))
        .corner_radius(CornerRadius::same(2))
        .shadow(Shadow { offset: [GESER, GESER], blur: 0, spread: 0, color: HITAM })
        .inner_margin(Margin::same(16))
        .outer_margin(Margin { left: 0, top: 0, right: GESER, bottom: GESER })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            isi(ui)
        })
        .inner
}

/// Judul halaman besar, kapital, dengan ubin ikon di kiri.
pub fn kepala(ui: &mut egui::Ui, judul: &str, penjelas: &str) {
    kepala_ikon(ui, None, judul, penjelas)
}

pub fn kepala_ikon(ui: &mut egui::Ui, ik: Option<(Ikon, Color32)>, judul: &str, penjelas: &str) {
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        if let Some((ik, warna)) = ik {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
            let r = egui::Rect::from_min_size(r.min, Vec2::splat(48.0));
            ui.painter().rect_filled(r.translate(Vec2::splat(4.0)), 1.0, HITAM);
            ubin_ikon(ui.painter(), r, ik, warna);
            ui.add_space(6.0);
        }
        ui.label(RichText::new(judul.to_uppercase()).font(f_judul(40.0)).color(HITAM));
        if !penjelas.is_empty() {
            info(ui, penjelas);
        }
    });
    ui.add_space(14.0);
}

/// Tombol "i" kecil: arahkan kursor untuk membaca penjelasan.
pub fn info(ui: &mut egui::Ui, teks: &str) {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.16);
    let k = egui::Rect::from_center_size(r.center() - Vec2::splat(1.5 * h), Vec2::splat(22.0 + 2.0 * h));
    let p = ui.painter();
    p.rect_filled(egui::Rect::from_center_size(r.center() + Vec2::splat(2.0), Vec2::splat(22.0)), 11.0, HITAM);
    p.rect(k, 12.0, PUTIH.lerp_to_gamma(STABILO, h), Stroke::new(TEBAL, HITAM), egui::StrokeKind::Inside);
    p.text(k.center(), egui::Align2::CENTER_CENTER, "i", f_judul(15.0), HITAM);
    resp.on_hover_ui(|ui| {
        ui.set_max_width(340.0);
        ui.label(RichText::new(teks).color(HITAM));
    });
}

/// Judul kecil di dalam kotak.
pub fn sub(ui: &mut egui::Ui, teks: &str) {
    ui.label(RichText::new(teks.to_uppercase()).font(f_judul(19.0)).color(HITAM));
}

/// Tombol besar bergaris tebal dengan bayangan keras. Tekan = bayangan hilang.
pub fn tombol_warna(ui: &mut egui::Ui, aktif: bool, teks: &str, warna: Color32) -> bool {
    let galley = ui.painter().layout_no_wrap(teks.to_uppercase(), f_tebal(14.0), HITAM);
    let ukuran = Vec2::new(galley.size().x + 36.0, 40.0);
    let g = GESER as f32;
    let (rect, resp) = ui.allocate_exact_size(ukuran + Vec2::splat(g), if aktif { Sense::click() } else { Sense::hover() });
    let badan = egui::Rect::from_min_size(rect.min, ukuran);
    let ditekan = resp.is_pointer_button_down_on();
    let h = ui.ctx().animate_bool_with_time(resp.id, aktif && resp.hovered(), 0.14);
    let t = ui.ctx().animate_bool_with_time(resp.id.with("t"), ditekan, 0.06);
    // hover: badan naik sedikit, bayangan memanjang; tekan: badan turun menutup bayangan
    let angkat = 2.0 * h * (1.0 - t);
    let badan = badan.translate(Vec2::splat(g * t - angkat));
    let p = ui.painter();
    p.rect_filled(egui::Rect::from_min_size(rect.min + Vec2::splat(g), ukuran), 2.0, HITAM);
    let isi = if !aktif { Color32::from_rgb(0xD0, 0xD0, 0xCB) } else { warna.lerp_to_gamma(Color32::WHITE, 0.25 * h) };
    p.rect(badan, 2.0, isi, Stroke::new(TEBAL, HITAM), egui::StrokeKind::Inside);
    let warna_teks = if aktif { HITAM } else { REDUP };
    p.galley_with_override_text_color(badan.center() - galley.size() / 2.0, galley, warna_teks);
    if aktif && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    aktif && resp.clicked()
}

pub fn tombol_utama(ui: &mut egui::Ui, aktif: bool, teks: &str) -> bool {
    tombol_warna(ui, aktif, teks, STABILO)
}

/// Label kecil berlatar warna (seperti "PAID" / "NEW" di referensi).
pub fn lencana(ui: &mut egui::Ui, teks: &str, warna: Color32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(teks.to_uppercase(), f_tebal(11.0), HITAM);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + Vec2::new(14.0, 6.0), Sense::hover());
    ui.painter().rect(rect, 1.0, warna, Stroke::new(1.5, HITAM), egui::StrokeKind::Inside);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, HITAM);
    resp
}

/// Item menu di sidebar hitam.
pub fn item_nav(ui: &mut egui::Ui, teks: &str, ik: Ikon, aktif: bool, ciut: f32) -> bool {
    let lebar = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(lebar, 34.0), Sense::click());
    let ctx = ui.ctx().clone();
    let h = ctx.animate_bool_with_time(resp.id, resp.hovered(), 0.16);
    let a = ctx.animate_bool_with_time(resp.id.with("aktif"), aktif, 0.22);
    let p = ui.painter();
    // latar hover meluncur dari kiri
    if h > 0.0 && a < 1.0 {
        let mut r = rect;
        r.set_width(rect.width() * h);
        p.rect_filled(r, 2.0, ABU_GELAP.gamma_multiply(1.0 - a));
    }
    if a > 0.0 {
        let r = rect.shrink2(Vec2::new(rect.width() * (1.0 - a) * 0.5, 0.0));
        p.rect_filled(r.translate(Vec2::splat(3.0 * a)), 2.0, STABILO.gamma_multiply(a));
        p.rect(r, 2.0, UNGU.gamma_multiply(a), Stroke::new(TEBAL, HITAM.gamma_multiply(a)), egui::StrokeKind::Inside);
    }
    // penanda stabilo di kiri saat hover
    if h > 0.0 && !aktif {
        p.rect_filled(egui::Rect::from_min_size(rect.min, Vec2::new(4.0 * h, rect.height())), 0.0, STABILO);
    }
    let redup = Color32::from_rgb(0xB0, 0xB0, 0xB0);
    let warna = redup.lerp_to_gamma(PUTIH, h.max(a));
    let geser = 5.0 * h * (1.0 - a);
    let x_ikon = if ciut > 0.5 { rect.center().x } else { rect.min.x + 20.0 + geser };
    let kotak = egui::Rect::from_center_size(egui::pos2(x_ikon, rect.center().y), Vec2::splat(18.0));
    ikon(p, kotak, ik, if !aktif { warna.lerp_to_gamma(STABILO, h) } else { PUTIH }, 1.8);
    let alfa = (1.0 - ciut * 2.0).clamp(0.0, 1.0);
    if alfa > 0.0 {
        p.with_clip_rect(rect).text(egui::pos2(rect.min.x + 40.0 + geser, rect.center().y), egui::Align2::LEFT_CENTER, teks.to_uppercase(), f_tebal(12.5), warna.gamma_multiply(alfa));
    }
    if h > 0.0 {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let resp = if ciut > 0.5 { resp.on_hover_text(teks) } else { resp };
    resp.clicked()
}

/// Titik status + teks.
pub fn status(ui: &mut egui::Ui, siap: bool, teks: &str) {
    ui.horizontal(|ui| {
        lencana(ui, if siap { "siap" } else { "belum" }, if siap { HIJAU } else { PINK });
        ui.label(teks);
    });
}

// ------------------------------------------------------------------ ikon
// Satu set ikon gambar sendiri: garis tebal, ujung siku, cocok dengan gaya brutal.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ikon {
    Beranda,
    Kaos,
    Kalender,
    Pena,
    Perbesar,
    Tukar,
    Toko,
    Gir,
    Info,
    Folder,
    Gambar,
    Pesan,
}

pub fn ikon(p: &egui::Painter, r: egui::Rect, ik: Ikon, warna: Color32, tebal: f32) {
    use egui::pos2;
    let s = r.width().min(r.height()) / 24.0; // desain di kisi 24x24
    let o = r.center() - Vec2::splat(12.0 * s);
    let t = |x: f32, y: f32| pos2(o.x + x * s, o.y + y * s);
    let st = Stroke::new(tebal, warna);
    let garis = |pts: Vec<egui::Pos2>| p.add(egui::Shape::line(pts, st));
    let tutup = |pts: Vec<egui::Pos2>| p.add(egui::Shape::closed_line(pts, st));
    let kotak = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_stroke(egui::Rect::from_min_max(t(x0, y0), t(x1, y1)), 0.0, st, egui::StrokeKind::Middle)
    };
    match ik {
        Ikon::Pesan => {
            tutup(vec![t(3.0, 4.0), t(21.0, 4.0), t(21.0, 16.0), t(11.0, 16.0), t(6.0, 20.5), t(6.0, 16.0), t(3.0, 16.0)]);
            garis(vec![t(7.0, 8.5), t(17.0, 8.5)]);
            garis(vec![t(7.0, 12.0), t(14.0, 12.0)]);
        }
        Ikon::Beranda => {
            tutup(vec![t(3.0, 11.0), t(12.0, 3.5), t(21.0, 11.0), t(21.0, 21.0), t(3.0, 21.0)]);
            kotak(9.5, 14.0, 14.5, 21.0);
        }
        Ikon::Kaos => {
            tutup(vec![
                t(8.0, 3.5), t(10.0, 5.5), t(14.0, 5.5), t(16.0, 3.5), t(22.0, 7.0), t(19.5, 11.5),
                t(17.5, 10.5), t(17.5, 21.0), t(6.5, 21.0), t(6.5, 10.5), t(4.5, 11.5), t(2.0, 7.0),
            ]);
        }
        Ikon::Kalender => {
            kotak(3.0, 5.0, 21.0, 21.0);
            garis(vec![t(3.0, 10.0), t(21.0, 10.0)]);
            garis(vec![t(8.0, 2.5), t(8.0, 7.0)]);
            garis(vec![t(16.0, 2.5), t(16.0, 7.0)]);
            garis(vec![t(8.0, 15.5), t(11.0, 18.0), t(16.0, 13.0)]);
        }
        Ikon::Pena => {
            let kurva = egui::epaint::CubicBezierShape::from_points_stroke(
                [t(4.0, 19.0), t(8.0, 4.0), t(16.0, 20.0), t(20.0, 5.0)],
                false,
                Color32::TRANSPARENT,
                st,
            );
            p.add(kurva);
            for (x, y) in [(4.0, 19.0), (20.0, 5.0)] {
                p.rect_filled(egui::Rect::from_center_size(t(x, y), Vec2::splat(5.0 * s)), 0.0, warna);
            }
        }
        Ikon::Perbesar => {
            kotak(3.0, 13.0, 11.0, 21.0);
            garis(vec![t(3.0, 9.0), t(3.0, 3.0), t(21.0, 3.0), t(21.0, 21.0), t(15.0, 21.0)]);
            garis(vec![t(10.0, 14.0), t(17.0, 7.0)]);
            garis(vec![t(12.0, 7.0), t(17.0, 7.0), t(17.0, 12.0)]);
        }
        Ikon::Tukar => {
            garis(vec![t(3.0, 8.0), t(20.0, 8.0)]);
            garis(vec![t(15.5, 3.5), t(20.0, 8.0), t(15.5, 12.5)]);
            garis(vec![t(21.0, 16.0), t(4.0, 16.0)]);
            garis(vec![t(8.5, 11.5), t(4.0, 16.0), t(8.5, 20.5)]);
        }
        Ikon::Toko => {
            tutup(vec![t(2.5, 9.0), t(4.5, 3.5), t(19.5, 3.5), t(21.5, 9.0)]);
            garis(vec![t(4.0, 9.0), t(4.0, 21.0), t(20.0, 21.0), t(20.0, 9.0)]);
            kotak(9.5, 14.0, 14.5, 21.0);
        }
        Ikon::Gir => {
            p.circle_stroke(t(12.0, 12.0), 3.5 * s, st);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let (sn, cs) = a.sin_cos();
                garis(vec![t(12.0 + cs * 6.5, 12.0 + sn * 6.5), t(12.0 + cs * 9.5, 12.0 + sn * 9.5)]);
            }
            p.circle_stroke(t(12.0, 12.0), 6.5 * s, st);
        }
        Ikon::Info => {
            kotak(3.0, 3.0, 21.0, 21.0);
            p.rect_filled(egui::Rect::from_center_size(t(12.0, 7.5), Vec2::splat(3.0 * s)), 0.0, warna);
            garis(vec![t(12.0, 11.0), t(12.0, 17.5)]);
        }
        Ikon::Folder => {
            tutup(vec![t(2.5, 5.0), t(9.0, 5.0), t(11.0, 7.5), t(21.5, 7.5), t(21.5, 20.0), t(2.5, 20.0)]);
        }
        Ikon::Gambar => {
            kotak(3.0, 4.0, 21.0, 20.0);
            garis(vec![t(3.0, 17.0), t(9.0, 11.0), t(13.0, 15.0), t(16.0, 12.0), t(21.0, 17.0)]);
            p.circle_filled(t(16.0, 8.5), 1.8 * s, warna);
        }
    }
}

/// Ikon di kotak berwarna bergaris hitam (untuk kartu & kepala halaman).
pub fn ubin_ikon(p: &egui::Painter, r: egui::Rect, ik: Ikon, isi: Color32) {
    p.rect(r, 1.0, isi, Stroke::new(TEBAL, HITAM), egui::StrokeKind::Inside);
    ikon(p, r.shrink(r.width() * 0.2), ik, HITAM, 2.0);
}

/// Ikon aplikasi (RGBA): kotak stabilo bergaris hitam, huruf "I" hitam dengan bayangan ungu.
pub fn ikon_app(n: u32) -> Vec<u8> {
    let mut v = vec![0u8; (n * n * 4) as usize];
    let f = n as f32 / 32.0;
    let di = |x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32| x >= x0 * f && x < x1 * f && y >= y0 * f && y < y1 * f;
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let huruf = |dx: f32| {
                di(fx, fy, 10.0 + dx, 7.0 + dx, 22.0 + dx, 11.0 + dx)
                    || di(fx, fy, 14.0 + dx, 7.0 + dx, 18.0 + dx, 25.0 + dx)
                    || di(fx, fy, 10.0 + dx, 21.0 + dx, 22.0 + dx, 25.0 + dx)
            };
            let c: [u8; 4] = if !di(fx, fy, 1.0, 1.0, 31.0, 31.0) {
                [0, 0, 0, 0]
            } else if !di(fx, fy, 3.0, 3.0, 29.0, 29.0) {
                [10, 10, 10, 255]
            } else if huruf(0.0) {
                [10, 10, 10, 255]
            } else if huruf(2.0) {
                [0x9B, 0x5C, 0xFF, 255]
            } else {
                [0xD4, 0xFF, 0x1E, 255]
            };
            let i = ((y * n + x) * 4) as usize;
            v[i..i + 4].copy_from_slice(&c);
        }
    }
    v
}

// ------------------------------------------------------------------ kontrol kecil

/// Deretan tab bergaris (seperti ALL / WOMEN / MEN di referensi). Yang terpilih hitam penuh.
pub fn pilihan<T: PartialEq + Clone>(ui: &mut egui::Ui, nilai: &mut T, opsi: &[(T, &str)]) -> bool {
    let mut berubah = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (v, teks) in opsi {
            let aktif = *nilai == *v;
            let galley = ui.painter().layout_no_wrap(teks.to_uppercase(), f_tebal(12.5), HITAM);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(galley.size().x + 28.0, 34.0), Sense::click());
            let isi = if aktif { HITAM } else if resp.hovered() { STABILO } else { PUTIH };
            ui.painter().rect(rect, 0.0, isi, Stroke::new(TEBAL, HITAM), egui::StrokeKind::Inside);
            ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, if aktif { PUTIH } else { HITAM });
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() && !aktif {
                *nilai = v.clone();
                berubah = true;
            }
            // garis tumpuk: geser 2px supaya garis antar tab tidak dobel
            ui.add_space(-TEBAL);
        }
    });
    berubah
}

/// Tombol sekunder: putih, garis tebal, bayangan kecil.
pub fn tombol(ui: &mut egui::Ui, teks: &str) -> bool {
    let galley = ui.painter().layout_no_wrap(teks.to_string(), f_tebal(13.0), HITAM);
    let ukuran = Vec2::new(galley.size().x + 24.0, 32.0);
    let (rect, resp) = ui.allocate_exact_size(ukuran + Vec2::splat(3.0), Sense::click());
    let badan = egui::Rect::from_min_size(rect.min, ukuran);
    let ditekan = resp.is_pointer_button_down_on();
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.14);
    let t = ui.ctx().animate_bool_with_time(resp.id.with("t"), ditekan, 0.06);
    let angkat = 1.5 * h * (1.0 - t);
    let badan = badan.translate(Vec2::splat(3.0 * t - angkat));
    let p = ui.painter();
    p.rect_filled(egui::Rect::from_min_size(rect.min + Vec2::splat(3.0), ukuran), 1.0, HITAM);
    p.rect(badan, 1.0, PUTIH.lerp_to_gamma(STABILO, h), Stroke::new(TEBAL, HITAM), egui::StrokeKind::Inside);
    p.galley(badan.center() - galley.size() / 2.0, galley, HITAM);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Label kolom kecil tebal.
pub fn label(ui: &mut egui::Ui, teks: &str) {
    ui.label(RichText::new(teks).font(f_tebal(13.0)).color(HITAM));
}

/// Judul langkah bernomor di dalam kotak (untuk alur berurutan).
pub fn langkah(ui: &mut egui::Ui, no: u32, teks: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
        ui.painter().rect_filled(r, 0.0, HITAM);
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, no.to_string(), f_judul(16.0), STABILO);
        ui.label(RichText::new(teks.to_uppercase()).font(f_judul(19.0)).color(HITAM));
    });
    ui.add_space(6.0);
}

/// Baris kepala tabel: latar hitam, teks putih.
pub fn kepala_tabel(ui: &mut egui::Ui, kolom: &[&str]) {
    for k in kolom {
        ui.label(RichText::new(k.to_uppercase()).font(f_tebal(11.5)).color(REDUP));
    }
    ui.end_row();
}

/// Jalur file/folder dalam kotak abu bergaris.
pub fn jalur(ui: &mut egui::Ui, teks: &str) {
    egui::Frame::new()
        .fill(Color32::from_rgb(0xF4, 0xF4, 0xF1))
        .stroke(Stroke::new(1.0, HITAM))
        .inner_margin(Margin::symmetric(8, 4))
        .show(ui, |ui| {
            // jalur panjang dipotong di depan, lengkapnya saat kursor di atasnya
            let maks = ((ui.available_width() - 20.0) / 7.5).max(12.0) as usize;
            let n = teks.chars().count();
            let tampil = if n > maks { format!("…{}", teks.chars().skip(n - maks + 1).collect::<String>()) } else { teks.to_string() };
            ui.add(egui::Label::new(RichText::new(tampil).monospace().color(HITAM)).truncate()).on_hover_text(teks);
        });
}

/// Chip kecil yang bisa dipilih (ukuran, nama panel). Terpilih = ungu.
pub fn chip(ui: &mut egui::Ui, teks: &str, aktif: bool) -> bool {
    let galley = ui.painter().layout_no_wrap(teks.to_uppercase(), f_tebal(12.0), HITAM);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new((galley.size().x + 18.0).max(34.0), 28.0), Sense::click());
    let isi = if aktif { UNGU } else if resp.hovered() { STABILO } else { PUTIH };
    ui.painter().rect(rect, 1.0, isi, Stroke::new(TEBAL, HITAM), egui::StrokeKind::Inside);
    ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, if aktif { PUTIH } else { HITAM });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Chip pilihan yang belum ada pasangannya: pudar, tetap bisa diketuk.
pub fn chip_pudar(ui: &mut egui::Ui, teks: &str) -> bool {
    let redup = Color32::from_gray(170);
    let galley = ui.painter().layout_no_wrap(teks.to_uppercase(), f_tebal(12.0), redup);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new((galley.size().x + 18.0).max(34.0), 28.0), Sense::click());
    let isi = if resp.hovered() { STABILO } else { PUTIH };
    ui.painter().rect(rect, 1.0, isi, Stroke::new(TEBAL, redup), egui::StrokeKind::Inside);
    ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, if resp.hovered() { HITAM } else { redup });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Garis pemisah hitam tipis.
pub fn pemisah(ui: &mut egui::Ui) {
    ui.add_space(10.0);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), TEBAL), Sense::hover());
    ui.painter().rect_filled(r, 0.0, HITAM);
    ui.add_space(10.0);
}

/// Bilah progres tegas: kotak hitam, isi stabilo, persen + keterangan di tengah.
pub fn progres(ui: &mut egui::Ui, f: f32, teks: &str) {
    let lebar = ui.available_width().min(560.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(lebar, 30.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect.translate(Vec2::splat(3.0)), 0.0, HITAM);
    p.rect_filled(rect, 0.0, PUTIH);
    let f = f.clamp(0.0, 1.0);
    let isi = egui::Rect::from_min_size(rect.min, Vec2::new(rect.width() * f, rect.height()));
    p.rect_filled(isi, 0.0, STABILO);
    // garis miring bergerak supaya terlihat hidup walau persen belum berubah
    let t = ui.input(|i| i.time) as f32;
    let jarak = 14.0;
    let geser = (t * 30.0) % jarak;
    let mut x = isi.min.x - jarak + geser;
    while x < isi.max.x {
        let a = egui::pos2(x.max(isi.min.x), isi.max.y);
        let b = egui::pos2((x + 10.0).min(isi.max.x), isi.min.y);
        if b.x > a.x {
            p.line_segment([a, b], Stroke::new(2.0, Color32::from_rgba_unmultiplied(0, 0, 0, 28)));
        }
        x += jarak;
    }
    p.rect_stroke(rect, 0.0, Stroke::new(TEBAL, HITAM), egui::StrokeKind::Inside);
    let tulisan = format!("{:.0}%   {}", f * 100.0, teks);
    p.text(rect.center(), egui::Align2::CENTER_CENTER, tulisan.to_uppercase(), f_tebal(12.5), HITAM);
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
}

/// Roda warna: sudut = warna, jarak dari tengah = kepekatan; bilah di bawah = terang-gelap; kode hex.
pub fn roda_warna(ui: &mut egui::Ui, rgb: &mut [u8; 3]) -> bool {
    use egui::ecolor::Hsva;
    let mut ubah = false;
    let mut hsv = Hsva::from_srgb(*rgb);
    let d = 168.0;
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(d), Sense::click_and_drag());
    let c = r.center();
    let rad = d / 2.0 - 4.0;
    let p = ui.painter();
    // cakram: kipas segitiga, tengah putih -> tepi warna penuh (pada terang saat ini)
    let n = 96;
    let mut mesh = egui::Mesh::default();
    let tengah: Color32 = Hsva::new(0.0, 0.0, hsv.v, 1.0).into();
    mesh.colored_vertex(c, tengah);
    for i in 0..=n {
        let h = i as f32 / n as f32;
        let a = h * std::f32::consts::TAU;
        let col: Color32 = Hsva::new(h, 1.0, hsv.v, 1.0).into();
        mesh.colored_vertex(c + Vec2::new(a.cos(), -a.sin()) * rad, col);
    }
    for i in 0..n as u32 {
        mesh.add_triangle(0, 1 + i, 2 + i);
    }
    p.add(egui::Shape::mesh(mesh));
    p.circle_stroke(c, rad, Stroke::new(TEBAL, HITAM));
    if let Some(pos) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.clicked() {
            let v = pos - c;
            let mut h = (-v.y).atan2(v.x) / std::f32::consts::TAU;
            if h < 0.0 {
                h += 1.0;
            }
            hsv.h = h;
            hsv.s = (v.length() / rad).clamp(0.0, 1.0);
            if hsv.v < 0.05 {
                hsv.v = 1.0;
            }
            ubah = true;
        }
    }
    // penanda posisi
    let a = hsv.h * std::f32::consts::TAU;
    let titik = c + Vec2::new(a.cos(), -a.sin()) * rad * hsv.s;
    p.circle(titik, 7.0, Color32::from(hsv), Stroke::new(2.5, HITAM));
    p.circle_stroke(titik, 9.0, Stroke::new(1.5, PUTIH));
    ui.horizontal(|ui| {
        ui.label("Terang");
        if ui.add(egui::Slider::new(&mut hsv.v, 0.0..=1.0).show_value(false)).changed() {
            ubah = true;
        }
    });
    if ubah {
        let s = hsv.to_srgb();
        *rgb = [s[0], s[1], s[2]];
    }
    ui.horizontal(|ui| {
        let (sw, _) = ui.allocate_exact_size(Vec2::new(34.0, 22.0), Sense::hover());
        ui.painter().rect(sw, 0.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]), Stroke::new(1.5, HITAM), egui::StrokeKind::Inside);
        let mut hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
        let lama = hex.clone();
        ui.add(egui::TextEdit::singleline(&mut hex).desired_width(86.0).font(egui::TextStyle::Monospace));
        if hex != lama {
            let t = hex.trim().trim_start_matches('#');
            if t.len() == 6 {
                if let Ok(v) = u32::from_str_radix(t, 16) {
                    *rgb = [(v >> 16) as u8, (v >> 8) as u8, v as u8];
                    ubah = true;
                }
            }
        }
    });
    ubah
}

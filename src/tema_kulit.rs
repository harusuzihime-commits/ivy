//! Kontrol Ivy yang rupanya diambil dari kulit tema (kulit.rs). Dipanggil lewat tema.rs; tema tanpa kulit memakai cara lama.

use crate::kulit::{self, Bobot, Kulit};
use crate::tema::{self, *};
use eframe::egui::{self, Align2, Color32, FontId, Rect, Response, Sense, Shape, Ui, Vec2, emath::Numeric, pos2, vec2};
use std::ops::RangeInclusive;

fn huruf(f: f32) -> FontId {
    f_tebal(f)
}

/// Alas komponen; selama gambarnya belum siap dirender, bidang polos supaya kontrol tetap terlihat.
fn alas(ui: &Ui, k: &Kulit, nama: &str, r: Rect, b: Bobot) -> Vec<Shape> {
    if k.siap(nama) {
        k.bentuk(ui.ctx(), nama, r, b)
    } else {
        let _ = k.bentuk(ui.ctx(), nama, r, b); // tetap minta teksturnya
        let c = pal();
        vec![Shape::rect_filled(r.shrink(2.0), 8.0, if nama == "utama" { c.tombol } else { c.lunak })]
    }
}

fn tangan(ui: &Ui, resp: &Response, hidup: bool) {
    if hidup && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

pub fn tombol(ui: &mut Ui, k: &Kulit, nama: &str, aktif: bool, teks: &str) -> bool {
    let kp = k.komponen(nama).unwrap();
    let f = huruf(kp.teks.first().map_or(14.0, |t| t.f));
    let g = ui.painter().layout_no_wrap(teks.to_string(), f, Color32::PLACEHOLDER);
    // tombol tema Anime diapit bola dan gesper
    let tepi = if nama == "utama" && pal().id == "anime" { 39.0 } else if nama == "utama" { 30.0 } else { 23.0 };
    let min = if nama == "utama" { 126.0 } else { 76.0 };
    let (r, resp) = ui.allocate_exact_size(vec2((g.size().x + tepi * 2.0).max(min), kp.ukuran[1]), if aktif { Sense::click() } else { Sense::hover() });
    let b = Bobot::dari(ui.ctx(), &resp, aktif, false);
    ui.painter().extend(alas(ui, k, nama, r, b));
    if let Some((t, _, w)) = k.teks(nama, 0, r, b) {
        ui.painter().galley_with_override_text_color(pos2(t.center().x, t.center().y) - g.size() / 2.0, g, w);
    }
    tangan(ui, &resp, aktif);
    aktif && resp.clicked()
}

pub fn chip(ui: &mut Ui, k: &Kulit, teks: &str, aktif: bool, pudar: bool) -> bool {
    let kp = k.komponen("chip").unwrap();
    let f = huruf(kp.teks.first().map_or(12.5, |t| t.f));
    let g = ui.painter().layout_no_wrap(teks.to_string(), f, Color32::PLACEHOLDER);
    if g.size().x > 30.0 {
        return chip_panjang(ui, teks, aktif, pudar);
    }
    ui.spacing_mut().item_spacing.x = 3.0;
    let (r, resp) = ui.allocate_exact_size(vec2((g.size().x + 14.0).max(kp.ukuran[0]), kp.ukuran[1]), Sense::click());
    let mut b = Bobot::dari(ui.ctx(), &resp, true, aktif);
    b.mati = if pudar && !resp.hovered() { 0.6 } else { 0.0 };
    rak_chip(ui, k, r);
    ui.painter().extend(alas(ui, k, "chip", r, b));
    if let Some((t, _, w)) = k.teks("chip", 0, r, b) {
        ui.painter().galley_with_override_text_color(pos2(r.center().x, t.center().y) - g.size() / 2.0, g, w);
    }
    tangan(ui, &resp, true);
    resp.clicked()
}

/// Chip bertulisan panjang (nama panel, toko, jenis laporan): sengaja polos, gambarnya hanya muat label pendek.
fn chip_panjang(ui: &mut Ui, teks: &str, aktif: bool, pudar: bool) -> bool {
    let c = pal();
    let g = ui.painter().layout_no_wrap(teks.to_string(), huruf(13.0), Color32::PLACEHOLDER);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 22.0, 30.0), Sense::click());
    let b = Bobot::dari(ui.ctx(), &resp, true, aktif);
    let isi = c.lunak.lerp_to_gamma(c.muda, b.sentuh).lerp_to_gamma(c.kuat, b.aktif);
    let q = r.translate(vec2(0.0, b.tekan - b.sentuh * (1.0 - b.tekan)));
    ui.painter().rect_filled(r.translate(vec2(0.0, 2.0)), c.rk, c.bayang.gamma_multiply(0.28));
    ui.painter().rect(q, c.rk, isi, egui::Stroke::new(1.0, c.tinta.gamma_multiply(0.35)), egui::StrokeKind::Inside);
    let w = if pudar && !resp.hovered() { c.redup } else { c.tinta }.lerp_to_gamma(c.panel, b.aktif);
    ui.painter().galley_with_override_text_color(q.center() - g.size() / 2.0, g, w);
    tangan(ui, &resp, true);
    resp.clicked()
}

/// Penyangga satu baris chip: memanjang setiap ada chip baru di baris yang sama.
fn rak_chip(ui: &Ui, k: &Kulit, r: Rect) {
    let id = ui.id().with("rak-chip");
    let n = ui.ctx().cumulative_frame_nr();
    let lama = ui.data(|d| d.get_temp::<(u64, egui::layers::ShapeIdx, Rect)>(id)).filter(|(f, _, q)| *f == n && (q.top() - r.top()).abs() < 2.0 && r.left() >= q.right() && r.left() - q.right() < 30.0);
    let (idx, q) = match lama {
        Some((_, i, q)) => (i, q.union(r)),
        None => (ui.painter().add(Shape::Noop), r),
    };
    ui.data_mut(|d| d.insert_temp(id, (n, idx, q)));
    ui.painter().set(idx, Shape::Vec(k.bentuk(ui.ctx(), "chip_rak", q.expand2(vec2(6.0, 3.0)), Bobot::default())));
}

pub fn pilihan<T: PartialEq + Clone>(ui: &mut Ui, k: &Kulit, nilai: &mut T, opsi: &[(T, &str)]) -> bool {
    let kp = k.komponen("opsi").unwrap();
    let f = huruf(kp.teks.first().map_or(14.0, |t| t.f));
    let g: Vec<_> = opsi.iter().map(|(_, t)| ui.painter().layout_no_wrap(t.to_string(), f.clone(), Color32::PLACEHOLDER)).collect();
    let l = g.iter().map(|g| g.size().x + 32.0).fold(100.0, f32::max);
    let (tepi, sela) = k.komponen("opsi_rak").map_or((12.0, 5.0), |r| (r.letak[0], r.letak[1]));
    let rak = k.komponen("opsi_rak").map_or(64.0, |r| r.ukuran[1]);
    let lebar = tepi * 2.0 + l * opsi.len() as f32 + sela * (opsi.len() as f32 - 1.0);
    // ruang sempit: opsi dirapatkan, bukan keluar panel
    let muat = ui.available_width().max(180.0);
    let l = if lebar > muat { l - (lebar - muat) / opsi.len() as f32 } else { l };
    let (r, _) = ui.allocate_exact_size(vec2(lebar.min(muat), rak), Sense::hover());
    k.lukis(ui.painter(), "opsi_rak", r, Bobot::default());
    // penanda yang duduk di pilihan aktif: kenop meluncur di bawah tulisan, penghuni melompat di atas bantalnya
    let di = |v: &T| opsi.iter().position(|(o, _)| *o == *v);
    let penanda = |ui: &Ui, i: Option<usize>| {
        if let (Some(n), Some(i)) = (k.komponen("opsi_penanda"), i) {
            let id = ui.id().with(("penanda", r.min.x as i32, r.min.y as i32));
            let tuju = i as f32 * (l + sela);
            let x = ui.ctx().animate_value_with_time(id, tuju, 0.28);
            let jauh = ((x - tuju).abs() / (l + sela).max(1.0)).min(1.0);
            let lompat = if n.makhluk() { (jauh * std::f32::consts::PI).sin() * 10.0 } else { 0.0 };
            k.lukis(ui.painter(), "opsi_penanda", Rect::from_min_size(pos2(r.left() + tepi + x, r.top() - lompat), vec2(l, n.ukuran[1])), Bobot::default());
        }
    };
    let makhluk = k.komponen("opsi_penanda").is_some_and(|n| n.makhluk());
    if !makhluk {
        penanda(ui, di(nilai));
    }
    let mut berubah = false;
    for (i, ((v, _), g)) in opsi.iter().zip(g).enumerate() {
        let q = Rect::from_min_size(pos2(r.left() + tepi + i as f32 * (l + sela), r.top()), vec2(l, kp.ukuran[1]));
        let resp = ui.interact(q, ui.id().with(("opsi", r.min.x as i32, r.min.y as i32, i)), Sense::click());
        let aktif = *nilai == *v;
        let b = Bobot::dari(ui.ctx(), &resp, true, aktif);
        ui.painter().extend(alas(ui, k, "opsi", q, b));
        if let Some((t, _, w)) = k.teks("opsi", 0, q, b) {
            ui.painter().galley_with_override_text_color(pos2(q.center().x, t.center().y) - g.size() / 2.0, g, w);
        }
        tangan(ui, &resp, !aktif);
        if resp.clicked() && !aktif {
            *nilai = v.clone();
            berubah = true;
        }
    }
    if makhluk {
        penanda(ui, di(nilai));
    }
    berubah
}

pub fn centang(ui: &mut Ui, k: &Kulit, nilai: &mut bool, teks: &str) -> Response {
    let kp = k.komponen("centang").unwrap();
    let kiri = 40.0;
    let g = ui.painter().layout(teks.to_string(), TextStyleIsi.di(ui), warna_teks(), (ui.available_width() - kiri).max(60.0));
    let (r, mut resp) = ui.allocate_exact_size(vec2(kiri + g.size().x + 4.0, kp.ukuran[1].max(g.size().y)), Sense::click());
    if resp.clicked() {
        *nilai = !*nilai;
        resp.mark_changed();
    }
    let b = Bobot::dari(ui.ctx(), &resp, ui.is_enabled(), *nilai);
    let q = Rect::from_min_size(pos2(r.left(), r.center().y - kp.ukuran[1] / 2.0), vec2(kp.ukuran[0], kp.ukuran[1]));
    ui.painter().extend(alas(ui, k, "centang", q, b));
    ui.painter().galley(pos2(r.left() + kiri, r.center().y - g.size().y / 2.0), g, warna_teks());
    tangan(ui, &resp, true);
    resp
}

struct TextStyleIsi;
impl TextStyleIsi {
    fn di(&self, ui: &Ui) -> FontId {
        egui::TextStyle::Body.resolve(ui.style())
    }
}

/// Jalankan widget egui biasa di atas alas bergambar: rupanya transparan, fungsinya utuh.
fn di_atas<R>(ui: &mut Ui, isi: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.extreme_bg_color = Color32::TRANSPARENT;
        v.text_edit_bg_color = Some(Color32::TRANSPARENT);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
            w.bg_fill = Color32::TRANSPARENT;
            w.weak_bg_fill = Color32::TRANSPARENT;
            w.bg_stroke = egui::Stroke::NONE;
        }
        isi(ui)
    })
    .inner
}

pub fn angka<N: Numeric>(ui: &mut Ui, k: &Kulit, nilai: &mut N, laju: f64, batas: Option<RangeInclusive<N>>, desimal: Option<usize>, akhiran: &str) -> Response {
    let kp = k.komponen("angka").unwrap();
    let tombol = matches!(pal().id, "stiker" | "liburan" | "anime");
    let jarak = batas.as_ref().map_or((f64::MIN, f64::MAX), |b| (b.start().to_f64(), b.end().to_f64()));
    let langkah = if N::INTEGRAL { 1.0 } else { desimal.map_or(laju, |n| 10f64.powi(-(n as i32))) }.max(1e-6);
    let (r, _) = ui.allocate_exact_size(vec2(kp.ukuran[0], kp.ukuran[1]), Sense::hover());
    let i = ui.painter().add(Shape::Noop);
    let w = k.teks("angka", 0, r, Bobot::default()).map(|t| t.2);
    let resp = di_atas(ui, |ui| {
        ui.style_mut().override_font_id = Some(huruf(14.5));
        ui.visuals_mut().override_text_color = w;
        ui.visuals_mut().selection.bg_fill = pal().kuat.gamma_multiply(0.45);
        let mut d = egui::DragValue::new(nilai).speed(laju).suffix(akhiran);
        if let Some(b) = batas {
            d = d.range(b);
        }
        if let Some(n) = desimal {
            d = d.fixed_decimals(n);
        }
        ui.put(r.shrink2(vec2(if tombol { 31.0 } else { 18.0 }, 3.0)), d)
    });
    let mut resp = resp;
    if tombol {
        // tombol - dan +: ketuk satu langkah, tahan untuk terus berjalan
        for (arah, q) in [(-1.0, Rect::from_min_max(r.min, pos2(r.left() + 31.0, r.bottom()))), (1.0, Rect::from_min_max(pos2(r.right() - 31.0, r.top()), r.max))] {
            let t = ui.interact(q, resp.id.with(arah as i32), Sense::click_and_drag());
            tangan(ui, &t, true);
            let lama = ui.input(|i| i.pointer.press_start_time().map_or(0.0, |s| i.time - s));
            let tahan = t.is_pointer_button_down_on() && lama > 0.45;
            if tahan {
                ui.ctx().request_repaint();
            }
            if (t.clicked() && lama <= 0.45) || tahan {
                let (a, z) = jarak;
                let v = nilai.to_f64() + arah * langkah;
                let v = ((v / langkah).round() * langkah).clamp(a, z);
                if v != nilai.to_f64() {
                    *nilai = N::from_f64(v);
                    resp.mark_changed();
                }
            }
        }
    }
    let b = Bobot::dari(ui.ctx(), &resp, ui.is_enabled(), false);
    ui.painter().set(i, Shape::Vec(alas(ui, k, "angka", r, b)));
    resp
}

pub fn geser<N: Numeric>(ui: &mut Ui, k: &Kulit, nilai: &mut N, batas: RangeInclusive<N>, desimal: usize, akhiran: &str) -> Response {
    let kp = k.komponen("slider").unwrap();
    let (a, z) = (batas.start().to_f64(), batas.end().to_f64());
    ui.horizontal(|ui| {
        let lebar = 200f32.min((ui.available_width() - 142.0).max(80.0));
        let (r, mut resp) = ui.allocate_exact_size(vec2(lebar, kp.ukuran[1]), Sense::click_and_drag());
        let tepi = 14.0;
        if let Some(p) = resp.interact_pointer_pos() {
            let f = ((p.x - r.left() - tepi) / (r.width() - tepi * 2.0)).clamp(0.0, 1.0) as f64;
            let mut v = a + f * (z - a);
            let s = 10f64.powi(desimal as i32);
            v = (v * s).round() / s;
            if v != nilai.to_f64() {
                *nilai = N::from_f64(v);
                resp.mark_changed();
            }
        }
        let f = (((*nilai).to_f64() - a) / (z - a).max(1e-9)).clamp(0.0, 1.0) as f32;
        // halaman contoh menyisakan tempat angka di kanan rel; di Ivy angkanya kontrol sendiri
        let sisa = kp.sisa_kanan();
        k.lukis_nilai(ui.painter(), "slider", Rect::from_min_size(r.min, r.size() + vec2(sisa, 0.0)), f, Bobot::dari(ui.ctx(), &resp, ui.is_enabled(), false));
        tangan(ui, &resp, true);
        let d = angka(ui, k, nilai, (z - a) / 200.0, Some(batas), Some(desimal), akhiran);
        resp | d
    })
    .inner
}

/// Kotak isian: alas bergambar, isinya TextEdit egui biasa.
pub fn isian(ui: &mut Ui, k: &Kulit, t: egui::TextEdit<'_>) -> Response {
    let i = ui.painter().add(Shape::Noop);
    let resp = di_atas(ui, |ui| ui.add(t.margin(egui::Margin::symmetric(18, 8))));
    let r = resp.rect;
    let mut b = Bobot::dari(ui.ctx(), &resp, ui.is_enabled(), resp.has_focus());
    b.fokus = 0.0;
    b.tekan = 0.0;
    ui.painter().set(i, Shape::Vec(alas(ui, k, "isian", r, b)));
    resp
}

/// Pilihan turun: tombol bergambar + daftar egui (keyboard dan gulirnya tetap dari egui).
pub fn turun(ui: &mut Ui, k: &Kulit, id: impl std::hash::Hash + std::fmt::Debug, lebar: f32, teks: &str, isi: impl FnOnce(&mut Ui)) {
    let kp = k.komponen("turun").unwrap();
    let (r, resp) = ui.allocate_exact_size(vec2(lebar.min(ui.available_width()), kp.ukuran[1]), Sense::click());
    let resp = resp.with_new_rect(r);
    let id = ui.id().with(id);
    let buka = egui::Popup::is_id_open(ui.ctx(), id);
    let mut b = Bobot::dari(ui.ctx(), &resp, ui.is_enabled(), false);
    b.aktif = 0.0;
    ui.painter().extend(alas(ui, k, "turun", r, b));
    if let Some((t, f, w)) = k.teks("turun", 0, r, b) {
        // nama panjang dipotong sebelum panahnya
        let mut j = egui::text::LayoutJob::simple_singleline(teks.to_string(), huruf(f), w);
        j.wrap = egui::text::TextWrapping::truncate_at_width(r.right() - 42.0 - t.left());
        let g = ui.painter().layout_job(j);
        ui.painter().galley(pos2(t.left(), t.center().y - g.size().y / 2.0), g, w);
    }
    tangan(ui, &resp, true);
    let _ = buka;
    egui::Popup::menu(&resp).id(id).width(r.width()).show(|ui| {
        ui.visuals_mut().override_text_color = Some(pal().tinta);
        egui::ScrollArea::vertical().max_height(300.0).show(ui, isi);
    });
}

pub fn info(ui: &mut Ui, k: &Kulit, teks: &str) {
    let kp = k.komponen("info").unwrap();
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
    let q = Rect::from_center_size(r.center(), vec2(kp.ukuran[0], kp.ukuran[1]));
    let b = Bobot::dari(ui.ctx(), &resp, true, false);
    ui.painter().extend(alas(ui, k, "info", q, b));
    resp.on_hover_ui(|ui| {
        ui.set_max_width(340.0);
        ui.label(egui::RichText::new(teks).color(hitam()));
    });
}

pub fn jalur(ui: &mut Ui, k: &Kulit, teks: &str) {
    let kp = k.komponen("jalur").unwrap();
    let lebar = ui.available_width().min(420.0);
    let (r, resp) = ui.allocate_exact_size(vec2(lebar, kp.ukuran[1]), Sense::hover());
    let b = Bobot::dari(ui.ctx(), &resp, true, false);
    ui.painter().extend(alas(ui, k, "jalur", r, b));
    let Some((t, f, w)) = k.teks("jalur", 0, r, b) else { return };
    let font = FontId::monospace(f.min(13.0));
    let satu = ui.painter().layout_no_wrap("0".into(), font.clone(), w).size().x.max(1.0);
    let kiri = t.left() - r.left();
    let maks = ((r.width() - kiri - 12.0) / satu).max(8.0) as usize;
    let n = teks.chars().count();
    let tampil = if n > maks { format!("…{}", teks.chars().skip(n - maks + 1).collect::<String>()) } else { teks.to_string() };
    ui.painter().text(pos2(t.left(), t.center().y), Align2::LEFT_CENTER, tampil, font, w);
    resp.on_hover_text(teks);
}

pub fn pemisah(ui: &mut Ui, k: &Kulit) {
    let kp = k.komponen("pemisah").unwrap();
    ui.add_space(3.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), kp.ukuran[1]), Sense::hover());
    k.lukis(ui.painter(), "pemisah", r, Bobot::default());
    ui.add_space(3.0);
}

/// Menu samping: rak per keadaan + penanda (penghuni) yang pindah ke menu aktif.
pub fn item_nav(ui: &mut Ui, k: &Kulit, teks: &str, ik: Ikon, aktif: bool, ciut: f32) -> bool {
    let nama = if ciut > 0.5 && k.komponen("butir_ciut").is_some() { "butir_ciut" } else { "butir" };
    let kp = k.komponen(nama).unwrap();
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    let q = if ciut > 0.5 { Rect::from_center_size(r.center(), vec2(kp.ukuran[0], kp.ukuran[1])) } else { Rect::from_min_size(r.min, vec2(kp.ukuran[0].min(r.width()), kp.ukuran[1])) };
    let b = Bobot::dari(ui.ctx(), &resp, true, aktif);
    let p = ui.painter();
    // penanda selebar menu (kapsul) di bawah tulisan; penghuni kecil duduk di atas raknya
    let lebar = k.komponen("penanda").is_some_and(|x| x.ukuran[0] > 100.0);
    if aktif && ciut < 0.5 && lebar {
        penanda(ui, k, r);
    }
    let id = match ik {
        Ikon::Beranda => "beranda",
        Ikon::Folder => "antrian",
        Ikon::Kaos => "pola",
        Ikon::Gambar => "mockup",
        Ikon::Kalender => "po",
        Ikon::Pena => "vector",
        Ikon::Perbesar => "upscale",
        Ikon::Tukar => "konversi",
        Ikon::Toko => "toko",
        Ikon::Pesan => "lapor",
        Ikon::Kuas => "tampilan",
        Ikon::Agenda => "agenda",
        Ikon::Titik => "halftone",
        Ikon::Tapak => "pet",
        _ => "tentang",
    };
    // menu ciut: penanda selebar menu tidak muat, diganti bantalan sewarna di belakang ikon
    if aktif && ciut >= 0.5 && lebar {
        p.rect_filled(Rect::from_center_size(q.center(), vec2(42.0, 34.0)), 12.0, warna_penanda());
    }
    k.lukis_menu(p, nama, q, b, id);
    let (t, f, w) = k.teks("butir", 0, q, b).unwrap_or((q, 13.5, side_teks()));
    // tema belum punya gambar untuk menu ini: ikon garis sewarna tulisannya
    if matches!(ik, Ikon::Agenda | Ikon::Titik | Ikon::Tapak) {
        let c = if ciut > 0.5 { q.center() } else { pos2(q.left() + (t.left() - q.left()) * 0.52, t.center().y) };
        let w = if ciut > 0.5 && aktif && !lebar { side_teks() } else { w };
        tema::ikon(p, Rect::from_center_size(c, vec2(19.0, 19.0)), ik, w, 1.8);
    }
    let alfa = (1.0 - ciut * 2.0).clamp(0.0, 1.0);
    if alfa > 0.0 {
        p.with_clip_rect(r.expand(4.0).intersect(ui.clip_rect())).text(pos2(t.left(), t.center().y), Align2::LEFT_CENTER, teks, huruf(f), w.gamma_multiply(alfa));
    }
    if aktif && alfa > 0.0 && !lebar {
        penanda(ui, k, r);
    }
    tangan(ui, &resp, true);
    let resp = if ciut > 0.5 { resp.on_hover_text(teks) } else { resp };
    resp.clicked()
}

fn warna_penanda() -> Color32 {
    match tema::pal().id {
        "laut" => Color32::from_rgb(0xD8, 0xF3, 0xEC),
        "beruang" => Color32::from_rgb(0x2A, 0x4A, 0x3C),
        "gelap" => Color32::from_rgb(0x5A, 0x3B, 0x2A),
        _ => tema::stabilo(),
    }
}

fn penanda(ui: &Ui, k: &Kulit, r: Rect) {
    if k.komponen("penanda").is_some() {
        let id = egui::Id::new("penanda-menu");
        let y = ui.ctx().animate_value_with_time(id, r.top(), 0.32);
        let kp = k.komponen("penanda").unwrap();
        let (u, d) = (kp.ukuran, kp.letak);
        // lompatan melengkung ke menu baru
        let jauh = (y - r.top()).abs().min(90.0) / 90.0;
        let q = Rect::from_min_size(pos2(r.left() - 16.0 + d[0] + if d[0] > 100.0 { jauh * 6.0 } else { 0.0 }, y + r.height() / 2.0 + d[1]), vec2(u[0], u[1]));
        let p = ui.ctx().layer_painter(ui.layer_id()).with_clip_rect(ui.clip_rect().expand2(vec2(16.0, 0.0)));
        k.lukis(&p, "penanda", q, Bobot::default());
    }
}

/// Papan judul grup menu.
pub fn papan(ui: &mut Ui, k: &Kulit, teks: &str, alfa: f32) {
    let kp = k.komponen("papan").unwrap();
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), kp.ukuran[1] + 4.0), Sense::hover());
    let r = Rect::from_min_size(r.min - vec2(16.0, 0.0), vec2(230.0, r.height()));
    ui.scope(|ui| {
        ui.multiply_opacity(alfa);
        let Some((t, f, w)) = k.teks("papan", 0, r, Bobot::default()) else { return k.lukis(ui.painter(), "papan", r, Bobot::default()) };
        let g = ui.painter().layout_no_wrap(teks.to_string(), huruf(f), w);
        // pelat yang memeluk tulisan ikut memanjang sesuai kata aslinya
        k.lukis_ubah(ui.painter(), "papan", r, |q| {
            if q.left() < t.left() && q.right() > t.right() && q.width() < t.width() + 40.0 {
                q.max.x += g.size().x - t.width();
            }
        });
        ui.painter().galley(pos2(t.left(), t.center().y - g.size().y / 2.0), g, w);
    });
}

pub fn progres(ui: &mut Ui, k: &Kulit, f: f32, teks: &str) {
    let kp = k.komponen("progres").unwrap();
    let f = f.clamp(0.0, 1.0);
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width().min(420.0), kp.ukuran[1]), Sense::hover());
    // nilai yang ditampilkan mengejar nilai asli supaya tidak meloncat
    let f = ui.ctx().animate_value_with_time(resp.id, f, 0.35);
    k.lukis_nilai(ui.painter(), "progres", r, f, Bobot::default());
    for (i, t) in [format!("{:.0}%", f * 100.0), teks.to_string()].into_iter().enumerate() {
        if let Some((q, u, w)) = k.teks_nilai("progres", i, r, f) {
            let g = ui.painter().layout(t, huruf(u), w, r.width());
            ui.painter().galley(q.center() - g.size() / 2.0, g, w);
        }
    }
    if tema::animasi() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }
}

/// Badan menu samping, digambar di bawah isinya.
pub fn alas_menu(ui: &Ui, ciut: f32) {
    let Some(k) = kulit::ada("alas") else { return };
    k.terima(ui.ctx());
    let r = ui.clip_rect();
    let r = Rect::from_min_max(pos2(ui.max_rect().left() - (16.0 - 6.0 * ciut), r.top()), pos2(ui.max_rect().right() + (16.0 - 6.0 * ciut), r.bottom()));
    let p = ui.painter().with_clip_rect(r);
    k.lukis(&p, if ciut > 0.5 { "alas_ciut" } else { "alas" }, r, Bobot::default());
}

/// Tombol ciut / lebarkan menu. `ciut` 0..1 memutar gambarnya.
pub fn ciut(ui: &mut Ui, k: &Kulit, ciut: f32) -> Response {
    let kp = k.komponen("ciut").unwrap();
    let (r, resp) = ui.allocate_exact_size(vec2(kp.ukuran[0], kp.ukuran[1]), Sense::click());
    let b = Bobot::dari(ui.ctx(), &resp, true, false);
    let mut v = k.bentuk(ui.ctx(), "ciut", r, b);
    let c = r.center();
    let (s, o) = (std::f32::consts::PI * ciut).sin_cos();
    for m in &mut v {
        if let Shape::Mesh(m) = m {
            for t in &mut std::sync::Arc::make_mut(m).vertices {
                let d = t.pos - c;
                t.pos = c + vec2(d.x * o - d.y * s, d.x * s + d.y * o);
            }
        }
    }
    ui.painter().extend(v);
    tangan(ui, &resp, true);
    resp
}

/// Kotak pilih gambar yang masih kosong. `aktif` = ada file melayang di atas jendela.
pub fn foto(ui: &Ui, k: &Kulit, r: Rect, resp: &Response, aktif: bool, teks: &str, ket: &str) {
    let nama = if ket.is_empty() { "foto_kecil" } else { "foto" };
    let b = Bobot::dari(ui.ctx(), resp, true, aktif);
    ui.painter().extend(alas(ui, k, nama, r, b));
    for (i, t) in [teks, ket].into_iter().enumerate().filter(|x| !x.1.is_empty()) {
        if let Some((q, f, w)) = k.teks(nama, i, r, b) {
            let font = if i == 0 { huruf(f) } else { FontId::proportional(f) };
            ui.painter().text(pos2(r.center().x, q.center().y), Align2::CENTER_CENTER, t, font, w);
        }
    }
}

//! Bagian tema yang hidup: latar, maskot, tombol, bilah progres, dan sorak selesai.
//! Aset SVG buatan sendiri (assets/tema) dijadikan tekstur sekali, lalu digerakkan lewat painter.

use crate::tema::{self, *};
use crate::tema_aset::*;
use eframe::egui::{
    self, Color32, CornerRadius, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureId, TextureOptions, Vec2, pos2, vec2,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

thread_local! {
    static TEX: RefCell<HashMap<(usize, u32), TextureHandle>> = RefCell::new(HashMap::new());
    static MISI: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

thread_local! {
    static SUASANA: Cell<&'static str> = const { Cell::new("santai") };
}
pub fn suasana() -> &'static str {
    SUASANA.get()
}
pub fn atur_suasana(s: &'static str) {
    SUASANA.set(s);
}

pub fn atur_misi(selesai: usize, total: usize) {
    MISI.set((selesai, total));
}

// ------------------------------------------------------------------ aset

fn raster(svg: &str, lebar: u32) -> Option<egui::ColorImage> {
    use resvg::{tiny_skia, usvg};
    let pohon = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default()).ok()?;
    let s = pohon.size();
    let k = lebar as f32 / s.width();
    let (w, h) = (lebar.max(1), (s.height() * k).ceil().max(1.0) as u32);
    let mut pm = tiny_skia::Pixmap::new(w, h)?;
    resvg::render(&pohon, tiny_skia::Transform::from_scale(k, k), &mut pm.as_mut());
    Some(egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], pm.data()))
}

fn tekstur(ctx: &egui::Context, svg: &'static str, lebar: u32) -> Option<(TextureId, Vec2)> {
    TEX.with_borrow_mut(|m| {
        let kunci = (svg.as_ptr() as usize, lebar);
        if !m.contains_key(&kunci) {
            let t = ctx.load_texture(format!("tema-{}-{lebar}", kunci.0), raster(svg, lebar)?, TextureOptions::LINEAR);
            m.insert(kunci, t);
        }
        m.get(&kunci).map(|t| (t.id(), t.size_vec2()))
    })
}

fn uv_penuh() -> Rect {
    Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0))
}

/// Gambar SVG di dalam `r`, diputar `sudut` radian di titik `poros`.
fn tempel(p: &Painter, svg: &'static str, r: Rect, sudut: f32, poros: Pos2, tint: Color32) {
    let px = (r.width() * p.ctx().pixels_per_point()).ceil().max(1.0) as u32;
    let Some((id, _)) = tekstur(p.ctx(), svg, px.div_ceil(16) * 16) else { return };
    let mut m = egui::Mesh::with_texture(id);
    m.add_rect_with_uv(r, uv_penuh(), tint);
    if sudut != 0.0 {
        m.rotate(egui::emath::Rot2::from_angle(sudut), poros);
    }
    p.add(Shape::mesh(m));
}

/// Gambar SVG selebar `lebar`, berpusat di `c`; `banding` = tinggi / lebar.
fn sprit(p: &Painter, svg: &'static str, c: Pos2, lebar: f32, banding: f32, sudut: f32) {
    tempel(p, svg, Rect::from_center_size(c, vec2(lebar, lebar * banding)), sudut, c, Color32::WHITE);
}

pub fn ikon_tema(p: &Painter, r: Rect) {
    if let Some(s) = tema::pal().ikon {
        tempel(p, s, r, 0.0, r.center(), Color32::WHITE);
    }
}

/// Ikon kemeja bergambar, motifnya ikut tema (alat/baju_tema.py).
pub fn baju(p: &Painter, r: Rect) {
    let svg = match tema::pal().jenis {
        Tema::Neo if tema::pal().id == "balok" => include_str!("../assets/tema/baju-balok.svg"),
        Tema::Saku if tema::pal().id == "stiker" => include_str!("../assets/tema/baju-stiker.svg"),
        Tema::Saku if tema::pal().id == "liburan" => include_str!("../assets/tema/baju-liburan.svg"),
        Tema::Saku if tema::pal().id == "anime" => include_str!("../assets/tema/baju-anime.svg"),
        Tema::Neo | Tema::Saku => include_str!("../assets/tema/baju-neo.svg"),
        Tema::Kucing => include_str!("../assets/tema/baju-kucing.svg"),
        Tema::Beruang => include_str!("../assets/tema/baju-beruang.svg"),
        Tema::Gelap => include_str!("../assets/tema/baju-gelap.svg"),
        Tema::Laut => include_str!("../assets/tema/baju-laut.svg"),
        Tema::Penjahit => include_str!("../assets/tema/baju-penjahit.svg"),
        Tema::Alien => include_str!("../assets/tema/baju-alien.svg"),
    };
    tempel(p, svg, r, 0.0, r.center(), Color32::WHITE);
}

fn warna(h: u32) -> Color32 {
    let [r, g, b, a] = h.to_be_bytes();
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn kursor(ctx: &egui::Context) -> Option<Pos2> {
    ctx.input(|i| i.pointer.latest_pos())
}

/// Mata yang melirik ke kursor. `buka` 0..1.
fn mata(p: &Painter, c: Pos2, r: Vec2, putih: Color32, biji: Vec2, hitam: Color32, gerak: f32, buka: f32) {
    p.add(Shape::ellipse_filled(c, vec2(r.x, r.y * buka.max(0.08)), putih));
    if buka > 0.4 {
        let v = kursor(p.ctx()).map(|k| k - c).unwrap_or(Vec2::ZERO);
        let g = v.normalized() * (v.length() / 60.0).min(1.0) * gerak;
        p.add(Shape::ellipse_filled(c + g, vec2(biji.x, biji.y * buka), hitam));
    }
}

fn kedip(t: f32, benih: f32) -> f32 {
    if (t + benih).rem_euclid(4.3) > 4.12 { 0.08 } else { 1.0 }
}

/// Satu pemandangan: gambar diam + bagian bergerak + mata.
fn adegan(p: &Painter, a: &Pemandangan, asal: Pos2, k: f32, lebar_asli: f32, tex: u32, t: f32, gerak_dulu: bool) {
    let dasar = |p: &Painter| {
        if let Some((id, s)) = tekstur(p.ctx(), a.svg, tex) {
            p.image(id, Rect::from_min_size(asal, vec2(lebar_asli * k, lebar_asli * k * s.y / s.x)), uv_penuh(), Color32::WHITE);
        }
    };
    if !gerak_dulu {
        dasar(p);
    }
    for g in a.gerak {
        let mut r = Rect::from_min_size(asal + vec2(g.x, g.y) * k, vec2(g.w, g.h) * k);
        let mut sudut = 0.0;
        match g.jenis {
            Jenis::Goyang => sudut = 0.1 * ((t + g.tunda) * 1.57).sin(),
            Jenis::Ayun => sudut = 0.26 * (t * 2.6).sin(),
            Jenis::Ngapung => r = r.translate(vec2(0.0, -7.0 * k * (1.0 - (t * 1.26).cos()))),
            Jenis::Lewat => r = r.translate(vec2((((t + g.tunda) / g.lama.max(1.0)).fract() * 1660.0 - 160.0) * k, 0.0)),
        }
        tempel(p, g.svg, r, sudut, r.min + r.size() * vec2(g.poros.0, g.poros.1), Color32::WHITE);
    }
    if gerak_dulu {
        dasar(p);
    }
    for m in a.mata {
        mata(p, asal + vec2(m.x, m.y) * k, vec2(m.rx, m.ry) * k, warna(m.warna), vec2(m.bx, m.by) * k, warna(m.biji), m.gerak * k, kedip(t, m.x * 0.7));
    }
}

// ------------------------------------------------------------------ latar

fn acak(i: usize, j: u32) -> f32 {
    let x = (i as u32).wrapping_mul(747_796_405).wrapping_add(j.wrapping_mul(2_891_336_453)).wrapping_add(277_803_737);
    let x = (x ^ (x >> 15)).wrapping_mul(2_246_822_519);
    ((x ^ (x >> 13)) % 10_000) as f32 / 10_000.0
}

/// Butiran melayang: daun, gelembung, bintang, debu.
fn butiran(p: &Painter, r: Rect, t: f32) {
    let (n, laju) = match tema::pal().jenis {
        Tema::Beruang => (22, 0.05),
        Tema::Gelap => (40, -0.012),
        Tema::Laut => (26, -0.07),
        Tema::Alien => (90, 0.0),
        _ => return,
    };
    for i in 0..n {
        let (a, b, s, f) = (acak(i, 1), acak(i, 2), 0.4 + 0.6 * acak(i, 3), acak(i, 4) * 6.28);
        let y = r.top() - 20.0 + (b + t * laju * s).rem_euclid(1.0) * (r.height() + 40.0);
        let c = pos2(r.left() + a * r.width(), y);
        match tema::pal().jenis {
            Tema::Beruang => {
                let c = c + vec2(40.0 * (t * 0.7 + f).sin(), 0.0);
                let q = (t * 1.4 + f).sin() * 1.4;
                let (u, v) = (vec2(q.cos(), q.sin()) * 9.0 * s, vec2(-q.sin(), q.cos()) * 4.5 * s);
                let w = [0xf0a028ff, 0xd9602bff, 0x9fc45aff][i % 3];
                p.add(Shape::convex_polygon(vec![c - u, c - u * 0.3 - v, c + u * 0.4 - v * 0.8, c + u, c + u * 0.4 + v * 0.8, c - u * 0.3 + v], warna(w), Stroke::NONE));
            }
            Tema::Gelap => {
                p.circle_filled(c + vec2(12.0 * (t + f).sin(), 0.0), 0.9, Color32::from_white_alpha((50.0 * s) as u8));
            }
            Tema::Laut => {
                p.circle_stroke(c + vec2(9.0 * (t + f).sin(), 0.0), 7.0 * s, Stroke::new(1.4, Color32::from_rgba_unmultiplied(230, 253, 255, 150)));
            }
            _ => {
                let u = 2.4 * s;
                p.rect_filled(Rect::from_min_size(c, Vec2::splat(u)), 0.0, Color32::from_white_alpha((230.0 * (0.4 + 0.5 * (t * 1.5 + f).sin().abs())) as u8));
            }
        }
    }
}

/// Gambar latar pilihan pemakai (tema Anime saja). File dibaca dari PC ini dan tidak pernah disalin atau dikirim.
struct Dinding {
    kunci: String,
    tex: TextureHandle,
    redup: f32,
}
thread_local! {
    static DINDING: std::cell::RefCell<Option<Dinding>> = const { std::cell::RefCell::new(None) };
}

/// Muat gambar latar (sekali per file dan tingkat buram). Kosong = latar bawaan tema.
pub fn atur_dinding(ctx: &egui::Context, jalur: &str, redup: f32, buram: f32) -> Result<(), String> {
    if jalur.is_empty() || tema::pal().id != "anime" {
        DINDING.set(None);
        return Ok(());
    }
    let kunci = format!("{jalur}|{buram:.2}");
    if DINDING.with_borrow_mut(|d| d.as_mut().filter(|d| d.kunci == kunci).map(|d| d.redup = redup).is_some()) {
        return Ok(());
    }
    DINDING.set(None);
    // isi file yang menentukan jenisnya, karena gambar dari internet sering salah akhiran
    let img = image::ImageReader::open(jalur)
        .and_then(|r| r.with_guessed_format())
        .map_err(|e| e.to_string())
        .and_then(|r| r.decode().map_err(|e| e.to_string()))
        .map_err(|e| format!("Gambar latar tidak bisa dibuka, jadi dipakai latar bawaan: {e}"))?;
    let maks = if buram > 0.01 { 960 } else { 1920 };
    let img = if img.width().max(img.height()) > maks { img.resize(maks, maks, image::imageops::FilterType::Triangle) } else { img };
    let mut img = img.to_rgb8();
    if buram > 0.01 {
        img = image::imageops::fast_blur(&img, 1.0 + buram * 20.0);
    }
    let c = egui::ColorImage::from_rgb([img.width() as usize, img.height() as usize], img.as_raw());
    DINDING.set(Some(Dinding { kunci, tex: ctx.load_texture("latar-pilihan", c, TextureOptions::LINEAR), redup }));
    Ok(())
}

/// Gambar pilihan memenuhi jendela; bagian atas sedikit lebih gelap supaya judul halaman selalu terbaca.
fn lukis_dinding(p: &Painter, r: Rect) -> bool {
    DINDING.with_borrow(|d| {
        let Some(d) = d else { return false };
        let u = d.tex.size_vec2();
        let k = (r.width() / u.x).max(r.height() / u.y);
        p.image(d.tex.id(), Rect::from_center_size(r.center(), u * k), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        let gelap = |a: f32| Color32::from_rgba_unmultiplied(18, 17, 28, (a.clamp(0.0, 1.0) * 255.0) as u8);
        p.rect_filled(r, 0.0, gelap(d.redup));
        let mut m = egui::Mesh::default();
        for (y, a) in [(0.0, 0.72), (70.0, 0.62), (150.0, 0.0)] {
            m.colored_vertex(pos2(r.left(), r.top() + y), gelap(a));
            m.colored_vertex(pos2(r.right(), r.top() + y), gelap(a));
        }
        for i in [0, 2] {
            m.add_triangle(i, i + 1, i + 2);
            m.add_triangle(i + 1, i + 3, i + 2);
        }
        p.add(Shape::mesh(m));
        true
    })
}

/// Latar halaman penuh. true = sudah digambar (Neo memakai titik-titik lama).
pub fn latar(ui: &egui::Ui, r: Rect) -> bool {
    let ctx = ui.ctx().clone();
    let t = tema::waktu(&ctx);
    let p = ui.painter().with_clip_rect(r);
    let c = tema::pal();
    if let Some(k) = crate::kulit::ada("latar") {
        k.terima(&ctx);
        p.rect_filled(r, 0.0, c.latar);
        if c.id == "anime" && lukis_dinding(&p, ctx.content_rect()) {
            tema::minta_gerak(&ctx);
            return true;
        }
        k.latar(&p, ctx.content_rect(), suasana());
        tema::minta_gerak(&ctx);
        return true;
    }
    let Some(a) = c.pemandangan else { return false };
    let k = (r.width() / 1280.0).max(r.height() / 800.0);
    let asal = pos2(r.center().x - 640.0 * k, r.bottom() - 800.0 * k);
    adegan(&p, a, asal, k, 1280.0, 1600, t, false);
    if tema::animasi() {
        butiran(&p, r, t);
    }
    // senter mengikuti kursor
    if c.jenis == Tema::Gelap {
        if let Some(k) = kursor(&ctx) {
            for i in 0..14 {
                p.circle_filled(k, 210.0 - i as f32 * 14.0, Color32::from_rgba_unmultiplied(120, 100, 135, 7));
            }
        }
    }
    tema::minta_gerak(&ctx);
    true
}

// ------------------------------------------------------------------ panel

fn putus(titik: &[Pos2], s: Stroke, a: f32, b: f32) -> Vec<Shape> {
    Shape::dashed_line(titik, s, a, b)
}

fn keliling(r: Rect) -> [Pos2; 5] {
    [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()]
}

/// Seperti `bentuk_panel`, dari kulit tema kalau ada. Di sana kartu tidak diwarnai: bahannya sudah berwatak.
pub fn bentuk_panel_di(ctx: &egui::Context, r: Rect, isi: Option<Color32>, lega: bool) -> Vec<Shape> {
    if !lega { ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<Rect>>(egui::Id::new(ALAS_PET)).push(r)) }
    if let Some(k) = crate::kulit::ada("panel") {
        if k.siap("panel") {
            return k.bentuk_panel(ctx, r, false, lega);
        }
        k.bentuk_panel(ctx, r, false, lega);
    }
    bentuk_panel(r, isi)
}

/// Panel yang tampil di bingkai ini: tepi atasnya bisa dipijak pet.
pub const ALAS_PET: &str = "alas-pet";

/// Bentuk kotak isi sesuai tema. `isi` None = warna panel biasa.
pub fn bentuk_panel(r: Rect, isi: Option<Color32>) -> Vec<Shape> {
    let c = tema::pal();
    let w = isi.unwrap_or(c.panel);
    let cr = CornerRadius::same(c.r);
    let garis = Stroke::new(tebal(), c.tinta);
    let g = GESER as f32;
    let mut v = Vec::new();
    let mut dasar = |geser: Vec2, garis: Stroke| {
        v.push(Shape::rect_filled(r.translate(geser), cr, c.bayang));
        v.push(egui::epaint::RectShape::new(r, cr, w, garis, StrokeKind::Inside).into());
    };
    match c.jenis {
        Tema::Neo => dasar(Vec2::splat(g), garis),
        Tema::Kucing | Tema::Saku => dasar(vec2(0.0, g), garis),
        Tema::Gelap => {
            v.push(Shape::rect_filled(r, cr, if isi.is_some() { w } else { Color32::from_rgba_unmultiplied(12, 11, 15, 212) }));
            v.push(Shape::rect_stroke(r, cr, Stroke::new(1.0, warna(0x3a3443ff)), StrokeKind::Inside));
        }
        Tema::Beruang => {
            dasar(vec2(0.0, 5.0), Stroke::new(2.5, warna(0x5b3216ff)));
            let mut y = r.top() + 46.0;
            while y < r.bottom() - 8.0 {
                v.push(Shape::line_segment([pos2(r.left() + 3.0, y), pos2(r.right() - 3.0, y)], Stroke::new(1.5, Color32::from_rgba_unmultiplied(120, 70, 25, 70))));
                y += 46.0;
            }
            for x in [r.left() + 9.0, r.right() - 9.0] {
                v.push(Shape::circle_filled(pos2(x, r.top() + 9.0), 3.0, warna(0x5b3216ff)));
            }
        }
        Tema::Laut => dasar(vec2(0.0, 6.0), Stroke::NONE),
        Tema::Penjahit => {
            dasar(vec2(0.0, 4.0), Stroke::NONE);
            v.extend(putus(&keliling(r.shrink(6.0)), Stroke::new(1.6, warna(0xe2475bff)), 7.0, 5.0));
        }
        Tema::Alien => {
            let q = 16f32.min(r.height() / 3.0);
            let titik = vec![pos2(r.left() + q, r.top()), r.right_top(), pos2(r.right(), r.bottom() - q), pos2(r.right() - q, r.bottom()), r.left_bottom(), pos2(r.left(), r.top() + q)];
            v.push(Shape::convex_polygon(titik, w, Stroke::new(1.5, Color32::from_rgba_unmultiplied(168, 255, 92, 90))));
        }
    }
    v
}

pub fn panel(p: &Painter, r: Rect) {
    p.extend(bentuk_panel_di(p.ctx(), r, None, true));
}

// ------------------------------------------------------------------ kepala halaman

/// Maskot duduk di tepi atas panel pertama, plus misi antrian di sebelahnya. `y` = tepi atas panel.
pub fn hias_kepala(ui: &egui::Ui, y: f32, maks: f32) {
    let c = tema::pal();
    let Some(a) = c.maskot.filter(|_| crate::kulit::ada("latar").is_none()) else { return };
    let r = ui.max_rect();
    if r.width() < 620.0 {
        return;
    }
    let t = tema::waktu(ui.ctx());
    let x = (r.right() - 190.0).min(r.left() + maks);
    // maskot boleh sedikit keluar dari batas isi halaman
    let p = ui.ctx().layer_painter(ui.layer_id()).with_clip_rect(ui.clip_rect().expand(40.0));
    let mut p = p;
    p.set_opacity(ui.opacity());
    adegan(&p, a, pos2(x, y - c.alas_maskot), 1.0, 150.0, (150.0 * ui.ctx().pixels_per_point()).ceil() as u32, t, matches!(c.jenis, Tema::Kucing));
    let (sel, tot) = MISI.get();
    if tot > 0 && r.width() > 900.0 {
        let k = Rect::from_min_size(pos2(x - 262.0, y - 62.0), vec2(240.0, 50.0));
        p.extend(bentuk_panel(k, None));
        p.text(k.min + vec2(14.0, 17.0), egui::Align2::LEFT_CENTER, "MISI HARI INI", f_tebal(11.0), c.tinta);
        p.text(pos2(k.right() - 14.0, k.top() + 17.0), egui::Align2::RIGHT_CENTER, format!("{sel}/{tot} job"), f_tebal(11.0), c.tinta);
        let n = tot.min(12);
        let lb = (k.width() - 28.0 + 4.0) / n as f32;
        for i in 0..n {
            let q = Rect::from_min_size(pos2(k.left() + 14.0 + i as f32 * lb, k.top() + 29.0), vec2(lb - 4.0, 9.0));
            p.rect_filled(q, c.rk.min(4), if (i + 1) * tot <= sel * n { c.kuat } else { c.tinta.gamma_multiply(0.2) });
        }
    }
}

// ------------------------------------------------------------------ tombol

fn oval(r: Rect, atas: u8, bawah: u8) -> (Rect, CornerRadius) {
    (r, CornerRadius { nw: atas, ne: atas, sw: bawah, se: bawah })
}

pub fn tombol_tema(ui: &mut egui::Ui, aktif: bool, teks: &str, warnaisi: Color32, besar: bool) -> bool {
    let c = tema::pal();
    let j = c.jenis;
    let utama = besar && warnaisi == c.aksen;
    let font = if besar {
        f_judul(if j == Tema::Gelap { 22.0 } else { 20.0 })
    } else if j == Tema::Gelap {
        f_tebal(13.0)
    } else {
        f_judul(17.0)
    };
    let (mut isi, mut tinta) = if utama { (c.tombol, c.tombol_teks) } else { (if warnaisi == c.panel { c.muda } else { warnaisi }, c.tinta) };
    if !aktif {
        (isi, tinta) = (c.lunak, c.redup);
    }
    let galley = ui.painter().layout_no_wrap(if besar { teks.to_uppercase() } else { teks.to_string() }, font, tinta);
    let (pad, tinggi) = if besar { (20.0, 40.0) } else { (12.0, 30.0) };
    let muka = if !besar { 0.0 } else { match j { Tema::Kucing => 32.0, Tema::Gelap => 26.0, Tema::Penjahit => 28.0, _ => 0.0 } };
    let (atas, bawah): (f32, f32) = match (j, besar) {
        (Tema::Kucing | Tema::Laut | Tema::Alien, true) => (12.0, if j == Tema::Alien { 12.0 } else { 5.0 }),
        (Tema::Beruang, true) => (15.0, 5.0),
        (Tema::Kucing, false) => (5.0, 3.0),
        (Tema::Alien, false) => (1.0, 6.0),
        _ => (1.0, 4.0),
    };
    let ukuran = vec2(galley.size().x + pad * 2.0 + muka, tinggi);
    let (rect, resp) = ui.allocate_exact_size(ukuran + vec2(0.0, atas + bawah), if aktif { Sense::click() } else { Sense::hover() });
    let ctx = ui.ctx().clone();
    let h = ctx.animate_bool_with_time(resp.id, aktif && resp.hovered(), 0.18);
    let t = ctx.animate_bool_with_time(resp.id.with("t"), resp.is_pointer_button_down_on(), 0.06);
    let now = tema::waktu(&ctx);
    let tekan = 3.0;
    let mut b = Rect::from_min_size(rect.min + vec2(0.0, atas + tekan * t), ukuran);
    let p = ui.painter().clone();
    let garis = |w: f32, h: u32| Stroke::new(w, if aktif { warna(h) } else { c.redup.gamma_multiply(0.6) });
    let terang = isi.lerp_to_gamma(Color32::WHITE, 0.18 * h);
    let bayang = |p: &Painter, cr: CornerRadius, w: Color32| {
        p.rect_filled(Rect::from_min_size(rect.min + vec2(0.0, atas + 4.0), ukuran), cr, w);
    };
    match j {
        Tema::Kucing => {
            let (_, cr) = oval(b, (tinggi / 2.0) as u8, (tinggi / 2.0) as u8);
            let k = if besar { 0.85 } else { 0.5 };
            let o = b.left_top() + vec2(if besar { 8.0 } else { 9.0 }, -13.0 * k);
            let g = 5.0 * h;
            let s = garis(if besar { 2.5 } else { 1.8 }, 0x2b2233ff);
            for q in [[(2.0, 30.0), (6.0 - g, 2.0), (25.0, 20.0)], [(46.0, 30.0), (42.0 + g, 2.0), (23.0, 20.0)]] {
                p.add(Shape::convex_polygon(q.iter().map(|(x, y)| o + vec2(*x, *y) * k).collect(), terang, s));
            }
            bayang(&p, cr, c.bayang);
            p.rect(b, cr, terang, s, StrokeKind::Inside);
            if besar {
                let m = b.left_top() + vec2(28.0, 0.0);
                for dx in [-7.5, 7.5] {
                    let e = m + vec2(dx, 15.0);
                    if t > 0.5 {
                        p.line(vec![e + vec2(-5.0, -1.0), e + vec2(-2.0, 2.0), e + vec2(2.0, 2.0), e + vec2(5.0, -1.0)], Stroke::new(2.2, c.tinta));
                    } else {
                        mata(&p, e, Vec2::splat(5.2), Color32::WHITE, Vec2::splat(3.2), c.tinta, 1.7, kedip(now, rect.left() * 0.013));
                    }
                }
                sprit(&p, S_MUKAKUCING, m + vec2(0.0, 25.0), 43.0, 16.0 / 48.0, 0.0);
            }
        }
        Tema::Beruang => {
            let cr = CornerRadius::same(7);
            if besar && aktif {
                let q = p.with_clip_rect(Rect::from_min_max(b.min - vec2(0.0, 60.0), pos2(b.right(), b.top() + 8.0)).intersect(p.clip_rect().expand(14.0)));
                sprit(&q, S_BERUANG, b.left_top() + vec2(36.0, 7.0 - 15.0 * h + 22.0 * t), 46.0, 64.0 / 72.0, 0.04 * (now * 3.0).sin() * h);
            }
            bayang(&p, cr, warna(0x4a2610ff));
            p.rect(b, cr, terang, garis(2.2, 0x4a2610ff), StrokeKind::Inside);
            let mut y = b.top() + 10.0;
            while y < b.bottom() - 5.0 {
                p.line_segment([pos2(b.left() + 4.0, y), pos2(b.right() - 4.0, y + 1.5)], Stroke::new(1.0, Color32::from_black_alpha(26)));
                y += 9.0;
            }
            for y in [b.top() + 7.0, b.bottom() - 7.0] {
                p.circle_filled(pos2(b.left() + 7.0, y), 1.9, warna(0x4a2610ff));
            }
        }
        Tema::Gelap => {
            let merah = isi.lerp_to_gamma(warna(0x9a1019ff), h);
            let (l, r, a, q) = (b.left(), b.right(), b.top(), b.bottom());
            p.add(Shape::convex_polygon(vec![pos2(l, a), pos2(r - 7.0, a), pos2(r, a + 8.0), pos2(r - 4.0, q), pos2(l + 7.0, q), pos2(l, q - 9.0)], merah, Stroke::new(1.0, warna(0x4b4454ff).lerp_to_gamma(warna(0xff4b3aff), h))));
            if h > 0.0 {
                tinta = tinta.lerp_to_gamma(Color32::WHITE, h);
            }
            if besar {
                let e = b.left_center() + vec2(24.0, 0.0);
                p.add(Shape::ellipse_filled(e, vec2(11.0, 0.9 + 7.0 * h), warna(0xff3b2eff)));
                if h > 0.4 {
                    let v = kursor(&ctx).map(|k| (k - e).normalized() * 3.0).unwrap_or_default();
                    p.add(Shape::ellipse_filled(e + vec2(v.x, 0.0), vec2(1.8, 6.5 * h), Color32::BLACK));
                }
            }
        }
        Tema::Laut => {
            let (_, cr) = oval(b, 5, 18);
            bayang(&p, cr, c.bayang);
            if besar {
                let n = (b.width() / 17.0).round().max(3.0);
                let lb = b.width() / n;
                let naik = 8.0 * h * (1.0 - t);
                p.rect_filled(Rect::from_min_max(b.left_top() + vec2(5.0, -naik - 4.0), b.right_top() + vec2(-5.0, 6.0)), 2.0, warna(0x5b1626ff));
                if h > 0.3 {
                    p.circle_filled(b.center_top() + vec2(0.0, -2.0), 4.5 * h, Color32::WHITE);
                }
                let kulit = isi.lerp_to_gamma(Color32::WHITE, 0.22);
                p.rect_filled(Rect::from_min_max(b.left_top() + vec2(3.0, -naik - 5.0), b.right_top() + vec2(-3.0, 1.0 - naik)), 3.0, kulit);
                for i in 0..n as usize {
                    let q = (i as f32 + 0.5) / n;
                    p.circle_filled(pos2(b.left() + (i as f32 + 0.5) * lb, b.top() - 3.0 - naik - 4.0 * (q * 3.14).sin()), lb * 0.56, kulit);
                }
            }
            p.rect_filled(b, cr, terang);
            let mut x = b.left() + 14.0;
            while x < b.right() - 9.0 {
                p.line_segment([pos2(x, b.top() + 2.0), pos2(x, b.bottom() - 3.0)], Stroke::new(1.6, Color32::from_black_alpha(18)));
                x += 15.0;
            }
        }
        Tema::Penjahit => {
            let cr = CornerRadius::same((tinggi / 2.0) as u8);
            bayang(&p, cr, c.bayang);
            p.rect_filled(b, cr, terang);
            let q = b.shrink(4.0);
            let jahit = if utama { Color32::from_white_alpha(190) } else { c.tinta.gamma_multiply(0.45) };
            let s = q.height() / 2.0;
            for y in [q.top(), q.bottom()] {
                p.extend(putus(&[pos2(q.left() + s * 0.6, y), pos2(q.right() - s * 0.6, y)], Stroke::new(1.4, jahit), 5.0, 4.0));
            }
            if besar {
                let r = 31.0 - 5.0 * t;
                sprit(&p, S_KANCING, b.left_center() + vec2(22.0, 0.0), r, 1.0, 3.1416 * h);
            }
        }
        Tema::Alien => {
            if besar && aktif {
                let e = b.right_top() + vec2(-26.0, 3.0 - 13.0 * h);
                p.line_segment([e, pos2(e.x, b.top() + 6.0)], Stroke::new(5.0, isi));
                mata(&p, e, Vec2::splat(8.0), Color32::WHITE, Vec2::splat(4.4), warna(0x2a0f55ff), 3.2, kedip(now, rect.left() * 0.01));
            }
            for i in 0..((b.width() / if besar { 24.0 } else { 34.0 }) as usize) {
                let x = b.left() + 14.0 + i as f32 * if besar { 24.0 } else { 34.0 } + 6.0 * acak(i, 5);
                let l = (if besar { 5.0 + 8.0 * acak(i, 6) } else { 3.0 + 3.0 * acak(i, 6) }) * (1.0 + 0.5 * h) + 1.2 * (now * 2.0 + i as f32).sin();
                if x < b.right() - 10.0 {
                    p.rect_filled(Rect::from_min_max(pos2(x - 3.0, b.bottom() - 6.0), pos2(x + 3.0, b.bottom() + l)), 3.0, isi);
                }
            }
            let s = (tinggi * 0.45) as u8;
            let cr = CornerRadius { nw: s, ne: s - (4.0 * h) as u8, sw: s - 5, se: s - 3 + (3.0 * h) as u8 };
            p.rect_filled(b, cr, terang);
            p.rect_filled(Rect::from_min_size(b.min + vec2(11.0, 4.0), vec2(b.width() * 0.4, 4.0)), 2.0, Color32::from_white_alpha(80));
        }
        Tema::Neo | Tema::Saku => {}
    }
    let pusat = b.center() + vec2(muka / 2.0, 0.0);
    p.galley_with_override_text_color(pusat - galley.size() / 2.0, galley, tinta);
    if aktif && resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        if tema::animasi() && matches!(j, Tema::Beruang | Tema::Alien) {
            ctx.request_repaint_after(std::time::Duration::from_millis(33));
        }
    }
    aktif && resp.clicked()
}

fn p_tetes(p: &Painter, c: Pos2, r: f32, w: Color32) {
    p.circle_filled(c, r, w);
    p.add(Shape::convex_polygon(vec![c + vec2(-r * 0.9, -r * 0.4), c + vec2(0.0, -r * 2.3), c + vec2(r * 0.9, -r * 0.4)], w, Stroke::NONE));
}

// ------------------------------------------------------------------ progres

/// Bilah progres bercerita: setinggi 48 px + keterangan di bawahnya.
pub fn progres_tema(ui: &mut egui::Ui, f: f32, teks: &str) {
    let lebar = ui.available_width().min(560.0);
    let (rect, _) = ui.allocate_exact_size(vec2(lebar, 68.0), Sense::hover());
    let p = ui.painter().clone();
    let c = tema::pal();
    let t = tema::waktu(ui.ctx());
    let f = f.clamp(0.0, 1.0);
    let k = 0.62;
    let (l, w) = (rect.left(), rect.width());
    let y0 = rect.top();
    let jalan = f > 0.0 && f < 1.0;
    let y = |v: f32| y0 + v * k;
    let tabung = Rect::from_min_max(pos2(l, y(36.0)), pos2(l + w, y(72.0)));
    let gelombang = |isi: Color32, atas: f32, amp: f32, laju: f32| {
        let ujung = l + w * f;
        let mut m = egui::Mesh::default();
        let n = 40;
        for i in 0..=n {
            let x = l + (ujung - l) * i as f32 / n as f32;
            m.colored_vertex(pos2(x, y(atas) + ((x - l) * 0.045 + t * laju).sin() * amp), isi);
            m.colored_vertex(pos2(x, tabung.bottom()), isi);
            if i > 0 {
                let b = i as u32 * 2;
                m.add_triangle(b - 2, b - 1, b);
                m.add_triangle(b - 1, b, b + 1);
            }
        }
        Shape::mesh(m)
    };
    match c.jenis {
        Tema::Kucing => {
            let x = l + 44.0 + f * (w - 92.0);
            let (isi, tepi) = (warna(0xff9a4dff), c.tinta);
            let ekor: Vec<Pos2> = (0..9).map(|i| { let q = i as f32 / 8.0; pos2(l + 28.0 - 22.0 * (q * 1.5).sin() + 4.0 * q, y(46.0) - 26.0 * q + 5.0 * q * (t * 5.0).sin()) }).collect();
            p.line(ekor.clone(), Stroke::new(10.0, tepi));
            p.line(ekor, Stroke::new(6.0, isi));
            let g = if jalan { 3.0 * (t * 14.0).sin() } else { 0.0 };
            for q in [l + 32.0 + g, x - 10.0 - g] {
                p.rect(Rect::from_min_size(pos2(q, y(54.0)), vec2(9.0, 14.0)), 4.0, isi, Stroke::new(2.0, tepi), StrokeKind::Inside);
            }
            p.rect(Rect::from_min_max(pos2(l + 22.0, y(28.0)), pos2(x + 6.0, y(64.0))), 11.0, isi, Stroke::new(2.0, tepi), StrokeKind::Inside);
            let mut q = l + 44.0;
            while q < x - 16.0 {
                p.add(Shape::convex_polygon(vec![pos2(q, y(31.0)), pos2(q + 9.0, y(31.0)), pos2(q + 4.5, y(45.0))], warna(0xd9702aff), Stroke::NONE));
                q += 22.0;
            }
            sprit(&p, S_KUCING, pos2(x + 12.0, y(36.0)), 52.0, 80.0 / 88.0, if jalan { 0.05 * (t * 7.0).sin() } else { 0.0 });
        }
        Tema::Beruang | Tema::Laut => {
            let (dasar, tepi, w1, w2) = match c.jenis {
                Tema::Beruang => (0xfff1d3ff, 0x5b3216ff, 0xf79c0cff, 0xffb81cff),
                _ => (0xd3f0eeff, 0x07304eff, 0x0f8fa3ff, 0x19a7b8ff),
            };
            p.rect_filled(tabung, 11.0, warna(dasar));
            let q = p.with_clip_rect(tabung.shrink(1.0).intersect(p.clip_rect()));
            q.add(gelombang(warna(w1), 43.0, 2.0, 4.0));
            q.add(gelombang(warna(w2), 49.0, 2.0, 5.2));
            for i in 0..8 {
                let u = (t * 0.45 + i as f32 / 8.0).fract();
                q.circle_filled(pos2(l + 10.0 + i as f32 / 8.0 * w * f, tabung.bottom() - u * 18.0), 1.5 + (i % 3) as f32 * 0.7, Color32::from_white_alpha(150));
            }
            p.rect_stroke(tabung, 11.0, Stroke::new(2.0, warna(tepi)), StrokeKind::Inside);
            let x = l + 18.0 + f * (w - 36.0);
            match c.jenis {
                Tema::Beruang => {
                    let jejak: Vec<Pos2> = (0..9).map(|i| pos2((x - 56.0 + i as f32 * 5.0).max(l), y(18.0) + 4.0 * (i as f32 * 0.9 + t * 3.0).sin())).collect();
                    p.extend(putus(&jejak, Stroke::new(1.3, c.tinta), 2.0, 4.0));
                    sprit(&p, S_LEBAH, pos2(x, y(15.0) + 4.0 * (t * 3.0).sin()), 25.0, 1.0, 0.12 * (t * 25.0).sin());
                }
                _ => {
                    let d = (t * 4.0).sin();
                    for i in 0..5 {
                        let x = x - 9.0 + i as f32 * 4.5;
                        p.line((0..5).map(|n| pos2(x + n as f32 * 0.9 * (t * 5.0 + i as f32 + n as f32 * 0.6).sin(), y(24.0) + n as f32 * (4.0 + d * 0.5))).collect::<Vec<_>>(), Stroke::new(2.0, warna(0xe0568aff)));
                    }
                    sprit(&p, S_UBUR, pos2(x, y(18.0) + d * 2.0), 36.0 + d * 2.0, 0.75, 0.0);
                }
            }
        }
        Tema::Gelap => {
            let n = (w / 40.0) as usize;
            for i in 0..n {
                let b = (f * n as f32 - i as f32).clamp(0.0, 1.0);
                let o = pos2(l + (i as f32 + 0.5) * w / n as f32, y(42.0));
                let kd = kedip(t, i as f32 * 0.93);
                p.add(Shape::Ellipse(egui::epaint::EllipseShape { center: o, radius: vec2(16.0, (11.0 * b * kd).max(0.8)), fill: if b > 0.1 { warna(0xefe9dcff) } else { c.lunak }, stroke: Stroke::new(1.0, warna(0x5a5264ff)), angle: 0.0 }));
                if b > 0.5 && kd > 0.5 {
                    let o = o + vec2(4.5 * (t * 0.9).sin(), 0.0);
                    p.circle_filled(o, 6.5, warna(0xd81f2aff));
                    p.add(Shape::ellipse_filled(o, vec2(1.8, 5.5), Color32::BLACK));
                }
            }
        }
        Tema::Penjahit => {
            let naik = |x: f32| y(44.0) + 8.0 * ((x - l) / 25.0).sin();
            let garis = |a: f32, b: f32| -> Vec<Pos2> { let n = ((b - a) / 5.0).max(1.0) as usize; (0..=n).map(|i| { let x = a + (b - a) * i as f32 / n as f32; pos2(x, naik(x)) }).collect() };
            let x = l + 4.0 + f * (w - 46.0);
            p.extend(putus(&garis(l + 4.0, l + w - 4.0), Stroke::new(1.5, c.redup.gamma_multiply(0.6)), 2.0, 4.0));
            if f > 0.0 {
                p.extend(putus(&garis(l + 4.0, x), Stroke::new(4.5, warna(0xe2475bff)), 11.0, 5.0));
            }
            let a = 0.3 * ((x - l) / 25.0).cos() + if jalan { 0.12 * (t * 12.0).sin() } else { 0.0 };
            let ujung = pos2(x, naik(x));
            tempel(&p, S_JARUM, Rect::from_min_size(ujung - vec2(5.0, 4.0), vec2(37.0, 37.0 * 12.0 / 56.0)), a, ujung, Color32::WHITE);
        }
        Tema::Alien => {
            let x = l + 30.0 + f * (w - 60.0);
            let n = (w / 40.0) as usize;
            for i in 0..n {
                let q = l + 20.0 + i as f32 * (w - 40.0) / (n - 1).max(1) as f32;
                let d = (f * n as f32 - i as f32).clamp(0.0, 1.0);
                if d < 1.0 {
                    sprit(&p, S_BERKAS, pos2(q, y(66.0) - 20.0 * d), 19.0 * (1.0 - 0.6 * d), 1.0, 3.5 * d);
                }
            }
            if jalan {
                p.add(Shape::convex_polygon(vec![pos2(x - 8.0, y(24.0)), pos2(x + 8.0, y(24.0)), pos2(x + 22.0, y(78.0)), pos2(x - 22.0, y(78.0))], Color32::from_rgba_unmultiplied(168, 255, 92, (75.0 + 22.0 * (t * 18.0).sin()) as u8), Stroke::NONE));
            }
            sprit(&p, S_UFO, pos2(x, y(18.0) + 2.0 * (t * 3.0).sin()), 58.0, 50.0 / 96.0, 0.06 * (t * 2.0).sin());
        }
        Tema::Neo | Tema::Saku => {}
    }
    p.text(pos2(rect.center().x, rect.bottom() - 8.0), egui::Align2::CENTER_CENTER, format!("{:.0}%   {teks}", f * 100.0), f_tebal(12.5), tema::warna_teks());
    if tema::animasi() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
    }
}

// ------------------------------------------------------------------ sorak & kartu tema

/// Stempel "MEONG!" dsb. setelah antrian selesai. `t` detik sejak selesai; true = masih tampil.
pub fn sorak(ctx: &egui::Context, t: f32) -> bool {
    let c = tema::pal();
    let t = t.max(0.0);
    if t > 2.6 {
        return false;
    }
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("sorak")));
    let o = ctx.content_rect().center();
    let masuk = (t / 0.22).min(1.0);
    let k = 1.0 + 1.1 * (1.0 - masuk).powi(2);
    let al = masuk * ((2.6 - t) / 0.4).clamp(0.0, 1.0);
    let sudut = -0.1;
    let g = p.layout_no_wrap(c.sorak.to_string(), f_judul(78.0 * k), c.tombol_teks);
    let r = Rect::from_center_size(o, g.size() + vec2(64.0, 30.0));
    let rot = egui::emath::Rot2::from_angle(sudut);
    let titik = |r: Rect| keliling(r)[..4].iter().map(|q| o + rot * (*q - o)).collect::<Vec<_>>();
    p.add(Shape::convex_polygon(titik(r.translate(Vec2::splat(7.0))), c.bayang.gamma_multiply(al), Stroke::NONE));
    p.add(Shape::convex_polygon(titik(r), c.tombol.gamma_multiply(al), Stroke::new(3.0, c.tinta.gamma_multiply(al))));
    let asal = o + rot * (-g.size() / 2.0);
    let mut s = egui::epaint::TextShape::new(asal, g, c.tombol_teks);
    s.angle = sudut;
    s.opacity_factor = al;
    p.add(s);
    for i in 0..28 {
        let a = i as f32 / 28.0 * 6.283 + acak(i, 1);
        let d = (90.0 + 420.0 * acak(i, 2)) * (1.0 - (-2.2 * t).exp());
        let w = [c.aksen, c.kuat, c.pink, c.hijau][i % 4];
        p.circle_filled(o + vec2(a.cos() * d * 1.3, a.sin() * d * 0.8 + 90.0 * t * t), 4.0 + 6.0 * acak(i, 3), w.gamma_multiply(al));
    }
    ctx.request_repaint();
    true
}

fn kartu_gambar(id: &str) -> Option<&'static [u8]> {
    Some(match id {
        "kucing" => include_bytes!("../assets/kulit/kucing.jpg"),
        "saku" => include_bytes!("../assets/kulit/saku.jpg"),
        "laut" => include_bytes!("../assets/kulit/laut.jpg"),
        "penjahit" => include_bytes!("../assets/kulit/penjahit.jpg"),
        "beruang" => include_bytes!("../assets/kulit/beruang.jpg"),
        "alien" => include_bytes!("../assets/kulit/alien.jpg"),
        "gelap" => include_bytes!("../assets/kulit/gelap.jpg"),
        "balok" => include_bytes!("../assets/kulit/balok.jpg"),
        "stiker" => include_bytes!("../assets/kulit/stiker.jpg"),
        "liburan" => include_bytes!("../assets/kulit/liburan.jpg"),
        "anime" => include_bytes!("../assets/kulit/anime.jpg"),
        _ => return None,
    })
}

/// Potret tema memenuhi kartu, membesar sedikit saat disentuh.
fn kartu_lukis(p: &Painter, id: &str, jpg: &'static [u8], r: Rect, h: f32) {
    let kunci = egui::Id::new(("kartu-tema", id));
    let t: Option<TextureHandle> = p.ctx().data(|d| d.get_temp(kunci));
    let t = t.or_else(|| {
        let g = image::load_from_memory(jpg).ok()?.to_rgba8();
        let c = egui::ColorImage::from_rgba_unmultiplied([g.width() as usize, g.height() as usize], g.as_raw());
        let t = p.ctx().load_texture(format!("kartu-{id}"), c, TextureOptions::LINEAR);
        p.ctx().data_mut(|d| d.insert_temp(kunci, t.clone()));
        Some(t)
    });
    let Some(t) = t else { return };
    let u = t.size_vec2();
    let s = (r.width() / u.x).max(r.height() / u.y) * (1.0 + 0.06 * h);
    p.image(t.id(), Rect::from_min_size(pos2(r.center().x - u.x * s / 2.0, r.top()), u * s), uv_penuh(), Color32::WHITE);
}

/// Kartu pilihan tema: potongan pemandangan, maskot, dan nama dengan huruf temanya.
pub fn kartu_tema(ui: &mut egui::Ui, i: usize, dipakai: bool, ukuran: Vec2) -> bool {
    let c = &PALET[i];
    let (r, resp) = ui.allocate_exact_size(ukuran, Sense::click());
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.16);
    let p = ui.painter().with_clip_rect(r.expand(3.0).intersect(ui.clip_rect()));
    let gbr = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - 52.0));
    let q = p.with_clip_rect(gbr.intersect(ui.clip_rect()));
    q.rect_filled(gbr, 0.0, c.latar);
    let t = if h > 0.0 { tema::waktu(ui.ctx()) } else { 0.0 };
    if let Some(g) = kartu_gambar(c.id) {
        kartu_lukis(&q, c.id, g, gbr, h);
    } else if let Some(a) = c.pemandangan {
        let k = gbr.width() / 1000.0 * (1.0 + 0.06 * h);
        adegan(&q, a, pos2(gbr.center().x - 700.0 * k, gbr.bottom() - 800.0 * k), k, 1280.0, 480, t, false);
    } else {
        for y in 0..(gbr.height() / 14.0) as usize {
            for x in 0..(gbr.width() / 14.0) as usize {
                q.rect_filled(Rect::from_min_size(gbr.min + vec2(x as f32, y as f32) * 14.0, Vec2::splat(2.0)), 0.0, Color32::from_gray(0xC4));
            }
        }
        for (n, w) in [c.aksen, c.kuat, c.pink].into_iter().enumerate() {
            let b = Rect::from_min_size(gbr.min + vec2(26.0 + n as f32 * 44.0, 34.0 + n as f32 * 12.0), vec2(58.0, 38.0));
            q.rect_filled(b.translate(Vec2::splat(4.0)), 0.0, c.tinta);
            q.rect(b, 0.0, w, Stroke::new(2.0, c.tinta), StrokeKind::Inside);
        }
    }
    let kaki = Rect::from_min_max(pos2(r.left(), gbr.bottom()), r.max);
    p.rect_filled(kaki, 0.0, c.panel);
    if let Some(m) = c.maskot.filter(|_| kartu_gambar(c.id).is_none()) {
        adegan(&p, m, pos2(r.right() - 112.0, gbr.bottom() - c.alas_maskot * 0.68), 0.68, 150.0, 150, t, c.jenis == Tema::Kucing);
    }
    p.text(kaki.min + vec2(12.0, 18.0), egui::Align2::LEFT_CENTER, c.nama.to_uppercase(), egui::FontId::new(if i == 0 { 19.0 } else { 14.5 }, egui::FontFamily::Name(c.id.into())), c.tinta);
    p.text(kaki.min + vec2(12.0, 38.0), egui::Align2::LEFT_CENTER, c.ket, egui::FontId::proportional(11.5), c.redup);
    let tepi = if dipakai { Stroke::new(4.0, tema::pal().kuat) } else { Stroke::new(1.0 + 1.5 * h, tema::warna_teks()) };
    p.rect_stroke(r, 0.0, tepi, StrokeKind::Outside);
    if dipakai {
        let b = Rect::from_min_size(r.min + vec2(8.0, 8.0), vec2(66.0, 22.0));
        p.rect_filled(b, 4.0, tema::pal().kuat);
        p.text(b.center(), egui::Align2::CENTER_CENTER, "DIPAKAI", f_tebal(11.0), tema::pal().panel);
    }
    if h > 0.0 && tema::animasi() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

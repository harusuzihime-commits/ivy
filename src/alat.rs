//! Alat gambar: vector (raster -> SVG), upscale, konversi format & ganti nama massal.

use crate::bersih;
use anyhow::{Context, Result, anyhow};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const EKSTENSI_GAMBAR: [&str; 8] = ["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff", "gif"];

pub fn gambar_di(folder: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| adalah_gambar(p))
        .collect();
    v.sort();
    v
}

pub fn adalah_gambar(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| EKSTENSI_GAMBAR.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false)
}

fn buka(p: &Path) -> Result<image::DynamicImage> {
    crate::layout::buka_gambar(p)
        .with_context(|| format!("Gambar tidak bisa dibuka: {}", p.display()))
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "gambar".into())
}

// ------------------------------------------------------------------ vector

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GayaVector {
    /// warna penuh, cocok untuk desain/ilustrasi
    Warna,
    /// hitam putih, cocok untuk logo garis/tulisan
    HitamPutih,
    /// foto (lebih kasar, file lebih kecil)
    Foto,
}

#[derive(Clone, Debug)]
pub struct SetelanVector {
    pub gaya: GayaVector,
    /// bintik lebih kecil dari ini (px) dibuang
    pub buang_bintik: usize,
    /// ketelitian warna 1..8
    pub presisi_warna: i32,
    /// kurva halus (spline) atau sudut tajam (poligon)
    pub halus: bool,
    /// jumlah warna hasil (0 = bebas). Gambar dikurangi dulu ke sekian warna (k-means) sebelum di-trace.
    pub maks_warna: usize,
    /// ganti warna hasil: (warna asal, warna baru); dicocokkan ke warna terdekat
    pub ganti_warna: Vec<([u8; 3], [u8; 3])>,
    /// ganti warna satu bentuk saja
    pub ganti_titik: Vec<TitikWarna>,
}

/// Warna baru untuk satu bentuk. Bentuknya dikenali dari titik di dalamnya: hasil simpan dijiplak dari gambar
/// ukuran penuh, jadi nomor bentuknya tidak sama dengan di pratinjau.
#[derive(Clone, Debug)]
pub struct TitikWarna {
    pub berkas: PathBuf,
    /// 0..1 dari lebar & tinggi gambar
    pub pos: [f32; 2],
    pub asal: [u8; 3],
    pub baru: [u8; 3],
}

impl Default for SetelanVector {
    fn default() -> Self {
        SetelanVector { gaya: GayaVector::Warna, buang_bintik: 4, presisi_warna: 6, halus: true, maks_warna: bersih::OTOMATIS, ganti_warna: Vec::new(), ganti_titik: Vec::new() }
    }
}

pub fn vectorkan(masuk: &Path, keluar_dir: &Path, s: &SetelanVector) -> Result<PathBuf> {
    let svg = svg_dari(buka(masuk)?.to_rgba8(), s)?;
    let titik: Vec<_> = s.ganti_titik.iter().filter(|t| t.berkas == masuk).cloned().collect();
    let khusus = if titik.is_empty() { Default::default() } else { cari_titik(&bentuk(&svg)?, &titik) };
    if khusus.len() < titik.len() {
        crate::lapor::catat(&format!("{}: {} bentuk yang diganti warnanya tidak ketemu", stem(masuk), titik.len() - khusus.len()));
    }
    let svg = warnai(&svg, &s.ganti_warna, &khusus);
    std::fs::create_dir_all(keluar_dir)?;
    let out = keluar_dir.join(format!("{}.svg", stem(masuk)));
    std::fs::write(&out, svg)?;
    Ok(out)
}

/// Gambar -> teks SVG.
pub fn svg_dari(img: image::RgbaImage, s: &SetelanVector) -> Result<String> {
    let (lebar, tinggi) = img.dimensions();
    // warna dibatasi dulu: noise JPG dan tepi halus tidak jadi warna sendiri
    let siap = if s.gaya != GayaVector::HitamPutih && s.maks_warna > 0 {
        bersih::siapkan(img, s.maks_warna)
    } else {
        let (img, kali) = if s.gaya == GayaVector::Foto { bersih::ubah_besar(img, 1.0) } else { bersih::besarkan(img) };
        bersih::Siap { img, kali, palet: Vec::new() }
    };
    let (w, h) = (siap.img.width() as usize, siap.img.height() as usize);
    let mut cfg = match s.gaya {
        GayaVector::Warna => vtracer::Config::from_preset(vtracer::Preset::Poster),
        GayaVector::HitamPutih => vtracer::Config::from_preset(vtracer::Preset::Bw),
        GayaVector::Foto => vtracer::Config::from_preset(vtracer::Preset::Photo),
    };
    cfg.filter_speckle = (s.buang_bintik as f32 * siap.kali).round() as usize;
    cfg.length_threshold = (4.0 * siap.kali as f64).clamp(3.5, 10.0);
    if s.gaya == GayaVector::HitamPutih {
        cfg.binary_threshold = bersih::ambang(&siap.img);
    } else {
        cfg.color_precision = s.presisi_warna.clamp(1, 8);
    }
    cfg.mode = if s.halus { vtracer::FitMode::Spline } else { vtracer::FitMode::Polygon };
    cfg.max_colors = None;
    if s.halus {
        // titik kurva yang tidak perlu dibuang, jadi mudah diedit di Corel
        cfg.simplify = Some((0.25 * siap.kali as f64).max(0.25));
    }
    if !siap.palet.is_empty() {
        // garis tipis tetap jadi bentuk sendiri
        cfg.layer_difference = 1;
        cfg.color_precision = 8;
        cfg.palette = siap.palet.iter().map(|c| vtracer::Color::new(c[0], c[1], c[2])).collect();
    }
    #[cfg(debug_assertions)]
    if let Ok(v) = std::env::var("IVY_VEK") {
        for (k, v) in v.split(',').filter_map(|p| p.split_once('=')) {
            let f: f64 = v.parse().unwrap_or(0.0);
            match k {
                "sudut" => cfg.corner_threshold = f as i32,
                "panjang" => cfg.length_threshold = f,
                "lapis" => cfg.layer_difference = f as i32,
                "bintik" => cfg.filter_speckle = f as usize,
                "sederhana" => cfg.simplify = Some(f).filter(|f| *f > 0.0),
                "sambung" => cfg.splice_threshold = f as i32,
                "potong" => cfg.hierarchical = vtracer::Hierarchical::Cutout,
                _ => {}
            }
        }
    }
    let ci = vtracer::ColorImage { pixels: siap.img.into_raw(), width: w, height: h };
    let svg = cfg
        .build()
        .map_err(|e| anyhow!("Setelan vector salah: {e}"))?
        .to_svg(&ci)
        .map_err(|e| anyhow!("Vector gagal: {e}"))?
        .to_string();
    // ukuran halaman tetap ukuran gambar aslinya walau dijiplak dari versi besar
    Ok(svg.replacen(&format!("width=\"{w}\" height=\"{h}\""), &format!("width=\"{lebar}\" height=\"{tinggi}\" viewBox=\"0 0 {w} {h}\""), 1))
}

fn hex(s: &str) -> Option<[u8; 3]> {
    if s.len() < 6 {
        return None;
    }
    let b = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
    Some([b(0)?, b(2)?, b(4)?])
}

/// Warna isi di SVG, urut dari yang paling banyak dipakai.
pub fn palet(svg: &str) -> Vec<([u8; 3], usize)> {
    let mut m: std::collections::HashMap<[u8; 3], usize> = std::collections::HashMap::new();
    for (i, _) in svg.match_indices("fill=\"#") {
        if let Some(c) = svg.get(i + 7..i + 13).and_then(hex) {
            *m.entry(c).or_default() += 1;
        }
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v
}

pub fn jarak_warna(a: &[u8; 3], b: &[u8; 3]) -> i32 {
    (0..3).map(|k| (a[k] as i32 - b[k] as i32).pow(2)).sum()
}

/// Ganti warna isi SVG. `khusus` (nomor bentuk -> warna) menang; sisanya memakai pasangan dengan warna asal
/// terdekat (jarak <= 40). Pasangan yang asal = barunya menjaga warna mirip di sebelahnya supaya tidak ikut berubah.
pub fn warnai(svg: &str, peta: &[([u8; 3], [u8; 3])], khusus: &HashMap<usize, [u8; 3]>) -> String {
    let mut out = String::with_capacity(svg.len());
    let mut sisa = svg;
    let mut n = 0;
    while let Some(i) = sisa.find("fill=\"#") {
        n += sisa[..i].matches("<path").count();
        out.push_str(&sisa[..i + 7]);
        let kode = sisa.get(i + 7..i + 13).unwrap_or("");
        let baru = khusus.get(&n.wrapping_sub(1)).copied().or_else(|| {
            let c = hex(kode)?;
            let (a, b) = peta.iter().min_by_key(|(a, _)| jarak_warna(a, &c))?;
            (a != b && jarak_warna(a, &c) <= 40 * 40).then_some(*b)
        });
        match baru {
            Some(b) => out.push_str(&format!("{:02X}{:02X}{:02X}", b[0], b[1], b[2])),
            None => out.push_str(kode),
        }
        sisa = sisa.get(i + 13..).unwrap_or("");
    }
    out.push_str(sisa);
    out
}

/// Satu bentuk vector: garis tepinya (0..1 dari lebar & tinggi gambar) dan warna isinya.
pub struct Bentuk {
    pub warna: [u8; 3],
    kotak: [f32; 4],
    pub garis: Vec<Vec<[f32; 2]>>,
    ganjil: bool,
}

impl Bentuk {
    fn memuat(&self, x: f32, y: f32) -> bool {
        let k = &self.kotak;
        if x < k[0] || y < k[1] || x > k[2] || y > k[3] {
            return false;
        }
        let mut putar = 0;
        for g in &self.garis {
            for i in 0..g.len() {
                let (a, b) = (g[i], g[(i + 1) % g.len()]);
                if (a[1] <= y) != (b[1] <= y) && x < a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                    putar += if b[1] > a[1] { 1 } else { -1 };
                }
            }
        }
        if self.ganjil { putar % 2 != 0 } else { putar != 0 }
    }
}

/// Semua bentuk di SVG, urut seperti di file (yang belakangan menutupi yang duluan).
pub fn bentuk(svg: &str) -> Result<Vec<Bentuk>> {
    use resvg::{tiny_skia::PathSegment, usvg};
    let n = svg.matches("<path").count();
    let mut hasil: Vec<Bentuk> = (0..n).map(|_| Bentuk { warna: [0; 3], kotak: [2.0, 2.0, -1.0, -1.0], garis: Vec::new(), ganjil: false }).collect();
    // usvg boleh membuang bentuk kosong, jadi nomornya dititipkan di id
    let mut teks = String::with_capacity(svg.len() + n * 12);
    for (i, b) in svg.split("<path").enumerate() {
        if i > 0 {
            teks.push_str(&format!("<path id=\"n{}\"", i - 1));
        }
        teks.push_str(b);
    }
    let tree = usvg::Tree::from_str(&teks, &usvg::Options::default(), &usvg::Resolvers::default()).map_err(|e| anyhow!("SVG tidak terbaca: {e}"))?;
    let (w, h) = (tree.size().width(), tree.size().height());
    fn telusuri(g: &usvg::Group, f: &mut dyn FnMut(&usvg::Path)) {
        for c in g.children() {
            match c {
                usvg::Node::Group(g) => telusuri(g, f),
                usvg::Node::Path(p) => f(p),
                _ => {}
            }
        }
    }
    telusuri(tree.root(), &mut |p| {
        let Some(b) = p.id().strip_prefix('n').and_then(|i| i.parse::<usize>().ok()).and_then(|i| hasil.get_mut(i)) else { return };
        let Some(isi) = p.fill() else { return };
        if let usvg::Paint::Color(c) = isi.paint() {
            b.warna = [c.red, c.green, c.blue];
        }
        b.ganjil = isi.rule() == usvg::FillRule::EvenOdd;
        let Some(jalur) = p.data().clone().transform(p.abs_transform()) else { return };
        let mut g: Vec<[f32; 2]> = Vec::new();
        for s in jalur.segments() {
            let a = g.last().map(|a| [a[0] * w, a[1] * h]).unwrap_or_default();
            match s {
                PathSegment::MoveTo(p) => {
                    if g.len() > 2 {
                        b.garis.push(std::mem::take(&mut g));
                    }
                    g.clear();
                    g.push([p.x / w, p.y / h]);
                }
                PathSegment::LineTo(p) => g.push([p.x / w, p.y / h]),
                PathSegment::QuadTo(c, p) => {
                    for t in [0.25, 0.5, 0.75, 1.0f32] {
                        let q = 1.0 - t;
                        let f = |a: f32, c: f32, p: f32| q * q * a + 2.0 * q * t * c + t * t * p;
                        g.push([f(a[0], c.x, p.x) / w, f(a[1], c.y, p.y) / h]);
                    }
                }
                PathSegment::CubicTo(c, d, p) => {
                    let n = (((c.x - a[0]).hypot(c.y - a[1]) + (d.x - c.x).hypot(d.y - c.y) + (p.x - d.x).hypot(p.y - d.y)) / w.max(h) * 300.0).sqrt().ceil().clamp(2.0, 24.0) as usize;
                    for i in 1..=n {
                        let t = i as f32 / n as f32;
                        let q = 1.0 - t;
                        let f = |a: f32, c: f32, d: f32, p: f32| q * q * q * a + 3.0 * q * q * t * c + 3.0 * q * t * t * d + t * t * t * p;
                        g.push([f(a[0], c.x, d.x, p.x) / w, f(a[1], c.y, d.y, p.y) / h]);
                    }
                }
                PathSegment::Close => {}
            }
        }
        if g.len() > 2 {
            b.garis.push(g);
        }
        for q in b.garis.iter().flatten() {
            b.kotak = [b.kotak[0].min(q[0]), b.kotak[1].min(q[1]), b.kotak[2].max(q[0]), b.kotak[3].max(q[1])];
        }
    });
    Ok(hasil)
}

/// Bentuk paling atas (yang terlihat) di titik ini.
pub fn kena(b: &[Bentuk], x: f32, y: f32) -> Option<usize> {
    b.iter().rposition(|b| b.memuat(x, y))
}

/// Titik yang terlihat dan paling jauh dari tepi, supaya tetap kena walau tepi hasil simpan sedikit bergeser.
pub fn titik_dalam(b: &[Bentuk], i: usize, klik: [f32; 2]) -> [f32; 2] {
    let k = b[i].kotak;
    let jauh = |p: [f32; 2]| b.iter().skip(i).flat_map(|b| b.garis.iter().flatten()).map(|q| (q[0] - p[0]).hypot(q[1] - p[1])).fold(f32::MAX, f32::min);
    const N: usize = 14;
    (0..N * N)
        .map(|n| [k[0] + (k[2] - k[0]) * ((n % N) as f32 + 0.5) / N as f32, k[1] + (k[3] - k[1]) * ((n / N) as f32 + 0.5) / N as f32])
        .filter(|p| kena(b, p[0], p[1]) == Some(i))
        .chain([klik])
        .map(|p| (jauh(p), p))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(klik, |v| v.1)
}

/// Titik ganti warna -> nomor bentuk. Warna asalnya harus cocok; kalau meleset sedikit, dicari di sekitarnya.
pub fn cari_titik(b: &[Bentuk], titik: &[TitikWarna]) -> HashMap<usize, [u8; 3]> {
    titik
        .iter()
        .filter_map(|t| {
            let cocok = |x: f32, y: f32| kena(b, x, y).filter(|i| jarak_warna(&b[*i].warna, &t.asal) <= 40 * 40);
            let sekitar = (1..=3).flat_map(|r| (0..8).map(move |a| (r as f32 * 0.0015, a as f32 * std::f32::consts::FRAC_PI_4)));
            let i = cocok(t.pos[0], t.pos[1]).or_else(|| sekitar.into_iter().find_map(|(r, a)| cocok(t.pos[0] + r * a.cos(), t.pos[1] + r * a.sin())))?;
            Some((i, t.baru))
        })
        .collect()
}

/// Cara pratinjau menampilkan vector.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum TampilVector {
    #[default]
    Warna,
    WarnaGaris,
    Garis,
}

/// SVG untuk layar dengan garis tepi tiap bentuk. `tebal` dalam bagian dari lebar gambar.
pub fn bergaris(svg: &str, cara: TampilVector, tebal: f32) -> String {
    if cara == TampilVector::Warna {
        return svg.to_string();
    }
    let lebar = svg.split("viewBox=\"0 0 ").nth(1).and_then(|s| s.split(' ').next()).and_then(|s| s.parse::<f32>().ok()).unwrap_or(1000.0);
    let warna = if cara == TampilVector::Garis { "#101010" } else { "#FF1FC7" };
    let svg = svg.replacen("<svg ", &format!("<svg stroke=\"{warna}\" stroke-width=\"{}\" stroke-linejoin=\"round\" ", tebal * lebar), 1);
    if cara == TampilVector::WarnaGaris {
        return svg;
    }
    // isi putih, bukan kosong: tepi bentuk yang tertutup tidak ikut kelihatan
    let mut out = String::with_capacity(svg.len());
    for (i, b) in svg.split("fill=\"#").enumerate() {
        if i == 0 {
            out.push_str(b);
        } else {
            out.push_str("fill=\"#FFFFFF");
            out.push_str(b.get(6..).unwrap_or(""));
        }
    }
    out
}

/// Gambar SVG jadi piksel RGBA (latar putih) selebar `w` x `h`.
pub fn raster_svg(svg: &str, w: u32, h: u32) -> Result<image::RgbaImage> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default()).map_err(|e| anyhow!("SVG tidak terbaca: {e}"))?;
    let mut pm = tiny_skia::Pixmap::new(w.max(1), h.max(1)).ok_or_else(|| anyhow!("ukuran pratinjau salah"))?;
    pm.fill(tiny_skia::Color::WHITE);
    let sz = tree.size();
    let ts = tiny_skia::Transform::from_scale(w as f32 / sz.width(), h as f32 / sz.height());
    resvg::render(&tree, ts, &mut pm.as_mut());
    let px: Vec<u8> = pm.pixels().iter().flat_map(|p| {
        let c = p.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    }).collect();
    image::RgbaImage::from_raw(w.max(1), h.max(1), px).ok_or_else(|| anyhow!("pratinjau gagal"))
}

/// Gambar sebagian SVG (jendela u0..u0+ww dalam koordinat 0..1) ke ukuran out_w x out_h:
/// dipakai pratinjau zoom supaya garis vector tetap tajam.
pub fn raster_svg_bagian(svg: &str, u0: (f32, f32), ww: f32, out_w: u32, out_h: u32) -> Result<image::RgbaImage> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default()).map_err(|e| anyhow!("SVG tidak terbaca: {e}"))?;
    let (w, h) = (out_w.max(1), out_h.max(1));
    let mut pm = tiny_skia::Pixmap::new(w, h).ok_or_else(|| anyhow!("ukuran pratinjau salah"))?;
    pm.fill(tiny_skia::Color::WHITE);
    let sz = tree.size();
    let sx = w as f32 / (ww * sz.width());
    let sy = h as f32 / (ww * sz.height());
    let ts = tiny_skia::Transform::from_row(sx, 0.0, 0.0, sy, -u0.0 * sz.width() * sx, -u0.1 * sz.height() * sy);
    resvg::render(&tree, ts, &mut pm.as_mut());
    let px: Vec<u8> = pm.pixels().iter().flat_map(|p| {
        let c = p.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    }).collect();
    image::RgbaImage::from_raw(w, h, px).ok_or_else(|| anyhow!("pratinjau gagal"))
}

/// Buka gambar dan kecilkan sampai sisi terpanjang <= maks (untuk pratinjau).
pub fn buka_kecil(p: &Path, maks: u32) -> Result<image::RgbaImage> {
    let img = buka(p)?;
    let img = if img.width().max(img.height()) > maks { img.resize(maks, maks, image::imageops::FilterType::Triangle) } else { img };
    Ok(img.to_rgba8())
}

// ------------------------------------------------------------------ upscale

#[derive(Clone, Debug)]
pub struct SetelanUpscale {
    pub kali: u32,
    /// pertajam sedikit setelah diperbesar
    pub pertajam: bool,
    /// format keluar: "png" atau "jpg"
    pub format: String,
    /// mesin: "ai" (Real-ESRGAN, cepat, cocok desain), "ai-detail" (lebih detail, lambat), "biasa"
    pub mesin: String,
    /// folder berisi realesrgan-ncnn-vulkan.exe dan models/
    pub folder_ai: PathBuf,
}

impl Default for SetelanUpscale {
    fn default() -> Self {
        SetelanUpscale { kali: 2, pertajam: true, format: "png".into(), mesin: "ai".into(), folder_ai: PathBuf::new() }
    }
}

/// Apakah upscale AI tersedia di folder ini.
pub fn ai_tersedia(folder_ai: &Path) -> bool {
    folder_ai.join("realesrgan-ncnn-vulkan.exe").exists()
}

/// AI terakhir kali gagal jalan di PC ini (tidak ada GPU Vulkan, driver lama, memori GPU habis).
static AI_GAGAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn ai_gagal() -> bool {
    AI_GAGAL.load(std::sync::atomic::Ordering::Relaxed)
}

/// PC ini tidak punya kartu grafis yang bisa menjalankan AI: tidak perlu dicoba lagi sampai Ivy dibuka ulang.
static TANPA_GPU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Coba AI; kalau gagal, sekali lagi dengan petak kecil (GPU bermemori sedikit).
fn upscale_ai(masuk: &Path, out: &Path, s: &SetelanUpscale, progres: &dyn Fn(f32)) -> Result<()> {
    use std::sync::atomic::Ordering::Relaxed;
    anyhow::ensure!(!TANPA_GPU.load(Relaxed), "tidak ada kartu grafis untuk AI");
    let mut r = upscale_ai_petak(masuk, out, s, None, progres);
    if r.as_ref().is_err_and(|e| e.to_string().contains("invalid gpu device")) {
        // keadaan PC-nya, bukan kerusakan: cukup dicatat, tidak dikirim sebagai laporan error
        TANPA_GPU.store(true, Relaxed);
        AI_GAGAL.store(true, Relaxed);
        crate::lapor::catat("Upscale AI: tidak ada kartu grafis yang cocok, memakai cara biasa");
        return r;
    }
    if r.is_err() {
        r = upscale_ai_petak(masuk, out, s, Some(100), progres);
    }
    AI_GAGAL.store(r.is_err(), std::sync::atomic::Ordering::Relaxed);
    if let Err(e) = &r {
        crate::lapor::error(format!("{e:#}"));
    }
    r
}

/// Upscale AI lewat Real-ESRGAN ncnn-vulkan (GPU via Vulkan). Gagal -> pemanggil kembali ke cara biasa.
fn upscale_ai_petak(masuk: &Path, out: &Path, s: &SetelanUpscale, petak: Option<u32>, progres: &dyn Fn(f32)) -> Result<()> {
    let exe = s.folder_ai.join("realesrgan-ncnn-vulkan.exe");
    // model detail hanya ada 4x: perbesar 4x lalu kecilkan ke target
    let (model, skala) = if s.mesin == "ai-detail" { ("realesrgan-x4plus", 4) } else { ("realesr-animevideov3", s.kali.clamp(2, 4)) };
    let sementara = out.with_extension("ai.png");
    let mut cmd = std::process::Command::new(&exe);
    cmd.current_dir(&s.folder_ai)
        .arg("-i").arg(masuk)
        .arg("-o").arg(&sementara)
        .arg("-n").arg(model)
        .arg("-s").arg(skala.to_string())
        .arg("-m").arg(s.folder_ai.join("models"));
    if let Some(p) = petak {
        cmd.arg("-t").arg(p.to_string()).arg("-j").arg("1:1:1");
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // tanpa jendela konsol
    }
    // Real-ESRGAN menulis progres "12.34%" ke stderr: baca selagi jalan
    use std::io::Read;
    cmd.stderr(std::process::Stdio::piped()).stdout(std::process::Stdio::null());
    let mut anak = cmd.spawn()?;
    let mut err = anak.stderr.take().unwrap();
    let mut log = String::new();
    let mut buf = [0u8; 256];
    let mut baris = String::new();
    while let Ok(n) = err.read(&mut buf) {
        if n == 0 {
            break;
        }
        for ch in String::from_utf8_lossy(&buf[..n]).chars() {
            if ch == '\n' || ch == '\r' {
                if let Some(v) = baris.trim().strip_suffix('%').and_then(|v| v.trim().replace(',', ".").parse::<f32>().ok()) {
                    progres((v / 100.0).clamp(0.0, 1.0) * 0.95);
                } else if !baris.trim().is_empty() {
                    log = baris.clone();
                }
                baris.clear();
            } else {
                baris.push(ch);
            }
        }
    }
    let status = anak.wait()?;
    if !status.success() || !sementara.exists() {
        let _ = std::fs::remove_file(&sementara);
        anyhow::bail!("upscale AI gagal: {log}");
    }
    let mut img = buka(&sementara)?;
    let _ = std::fs::remove_file(&sementara);
    let src = image::image_dimensions(masuk)?;
    let (w, h) = (src.0 * s.kali, src.1 * s.kali);
    if img.width() != w || img.height() != h {
        img = img.resize_exact(w, h, image::imageops::FilterType::Lanczos3);
    }
    simpan(&img, out, 95)
}

pub fn upscale(masuk: &Path, keluar_dir: &Path, s: &SetelanUpscale, progres: &dyn Fn(f32)) -> Result<PathBuf> {
    std::fs::create_dir_all(keluar_dir)?;
    let out = keluar_dir.join(format!("{}_x{}.{}", stem(masuk), s.kali, s.format));
    if s.mesin.starts_with("ai") && ai_tersedia(&s.folder_ai) && upscale_ai(masuk, &out, s, progres).is_ok() {
        progres(1.0);
        return Ok(out);
    }
    progres(0.1);
    let img = buka(masuk)?;
    let (w, h) = (img.width() * s.kali, img.height() * s.kali);
    let mut big = img.resize_exact(w, h, image::imageops::FilterType::Lanczos3);
    if s.pertajam {
        big = big.unsharpen(0.8 * s.kali as f32 / 2.0, 2);
    }
    simpan(&big, &out, 95)?;
    Ok(out)
}

/// Pratinjau cepat: potongan tengah (sisi <= 320 px) dari gambar asli diperbesar dengan setelan yang sama.
/// Hasil: (potongan asli, potongan hasil).
pub fn pratinjau_upscale(masuk: &Path, s: &SetelanUpscale, kerja: &Path) -> Result<(image::RgbaImage, image::RgbaImage)> {
    let img = buka(masuk)?;
    let sisi = 320.min(img.width()).min(img.height()).max(1);
    let (x, y) = ((img.width() - sisi) / 2, (img.height() - sisi) / 2);
    let potong = img.crop_imm(x, y, sisi, sisi);
    std::fs::create_dir_all(kerja)?;
    let sumber = kerja.join("pratinjau_asli.png");
    potong.save(&sumber)?;
    let mut s2 = s.clone();
    s2.format = "png".into();
    let out = upscale(&sumber, kerja, &s2, &|_| {})?;
    let hasil = buka(&out)?.to_rgba8();
    let _ = std::fs::remove_file(&out);
    let _ = std::fs::remove_file(&sumber);
    Ok((potong.to_rgba8(), hasil))
}

/// Upscale banyak file: kalau AI tersedia, semua file diproses dalam SATU kali jalan Real-ESRGAN
/// (model dimuat sekali), lalu diukur ulang ke target. `lapor(i, progres_file)` dipanggil per file.
/// Hasil per file, urut sama dengan `files`.
pub fn upscale_banyak(files: &[PathBuf], keluar_dir: &Path, s: &SetelanUpscale, lapor: &(dyn Fn(usize, f32) + Sync)) -> Vec<Result<PathBuf>> {
    let pakai_ai = s.mesin.starts_with("ai") && ai_tersedia(&s.folder_ai) && files.len() > 1 && !TANPA_GPU.load(std::sync::atomic::Ordering::Relaxed);
    if pakai_ai {
        if let Ok(v) = upscale_ai_folder(files, keluar_dir, s, lapor) {
            if v.iter().any(|r| r.is_ok()) {
                return v;
            }
        }
    }
    files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            lapor(i, 0.0);
            let r = upscale(f, keluar_dir, s, &|p| lapor(i, p));
            lapor(i, 1.0);
            r
        })
        .collect()
}

fn upscale_ai_folder(files: &[PathBuf], keluar_dir: &Path, s: &SetelanUpscale, lapor: &(dyn Fn(usize, f32) + Sync)) -> Result<Vec<Result<PathBuf>>> {
    std::fs::create_dir_all(keluar_dir)?;
    let kerja = keluar_dir.join(".ivy_sementara");
    let (masuk_dir, hasil_dir) = (kerja.join("masuk"), kerja.join("hasil"));
    let _ = std::fs::remove_dir_all(&kerja);
    std::fs::create_dir_all(&masuk_dir)?;
    std::fs::create_dir_all(&hasil_dir)?;
    // salinan bernomor (nama file asli bisa berisi karakter yang tidak disukai Real-ESRGAN)
    for (i, f) in files.iter().enumerate() {
        let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase();
        let ext = if ["png", "jpg", "jpeg", "webp"].contains(&ext.as_str()) { ext } else { "png".into() };
        let tujuan = masuk_dir.join(format!("{i:05}.{ext}"));
        if ext == "png" && !f.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
            buka(f)?.save(&tujuan)?;
        } else if std::fs::hard_link(f, &tujuan).is_err() {
            std::fs::copy(f, &tujuan)?;
        }
    }
    let exe = s.folder_ai.join("realesrgan-ncnn-vulkan.exe");
    let (model, skala) = if s.mesin == "ai-detail" { ("realesrgan-x4plus", 4) } else { ("realesr-animevideov3", s.kali.clamp(2, 4)) };
    let mut cmd = std::process::Command::new(&exe);
    cmd.current_dir(&s.folder_ai)
        .arg("-i").arg(&masuk_dir)
        .arg("-o").arg(&hasil_dir)
        .arg("-n").arg(model)
        .arg("-s").arg(skala.to_string())
        .arg("-f").arg("png")
        .arg("-m").arg(s.folder_ai.join("models"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.stderr(std::process::Stdio::null()).stdout(std::process::Stdio::null());
    let mut anak = cmd.spawn()?;
    let n = files.len();
    let mut hasil: Vec<Option<Result<PathBuf>>> = (0..n).map(|_| None).collect();
    // file selesai dari Real-ESRGAN langsung diukur ulang & disimpan selagi yang lain jalan
    let mut selesai_proses = false;
    let mut ukuran_lalu: Vec<u64> = vec![0; n];
    loop {
        if !selesai_proses {
            selesai_proses = anak.try_wait()?.is_some();
        }
        let mut sisa = false;
        for i in 0..n {
            if hasil[i].is_some() {
                continue;
            }
            let jadi = hasil_dir.join(format!("{i:05}.png"));
            // file dianggap jadi kalau ukurannya tidak berubah sejak cek sebelumnya, atau prosesnya sudah selesai
            let ukuran = std::fs::metadata(&jadi).map(|m| m.len()).unwrap_or(0);
            let stabil = ukuran > 0 && ukuran == ukuran_lalu[i];
            ukuran_lalu[i] = ukuran;
            if ukuran > 0 && (stabil || selesai_proses) {
                let r = (|| -> Result<PathBuf> {
                    let mut img = buka(&jadi)?;
                    let src = image::image_dimensions(&files[i])?;
                    let (w, h) = (src.0 * s.kali, src.1 * s.kali);
                    if img.width() != w || img.height() != h {
                        img = img.resize_exact(w, h, image::imageops::FilterType::Lanczos3);
                    }
                    let out = keluar_dir.join(format!("{}_x{}.{}", stem(&files[i]), s.kali, s.format));
                    simpan(&img, &out, 95)?;
                    Ok(out)
                })();
                if r.is_err() && !selesai_proses {
                    sisa = true; // mungkin masih ditulis: coba lagi nanti
                    continue;
                }
                let _ = std::fs::remove_file(&jadi);
                lapor(i, 1.0);
                hasil[i] = Some(r);
            } else if selesai_proses {
                hasil[i] = Some(Err(anyhow!("upscale AI tidak menghasilkan file")));
                lapor(i, 1.0);
            } else {
                sisa = true;
                if i == hasil.iter().position(|h| h.is_none()).unwrap_or(0) {
                    lapor(i, 0.5);
                }
            }
        }
        if !sisa {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    let _ = std::fs::remove_dir_all(&kerja);
    Ok(hasil.into_iter().map(|h| h.unwrap_or_else(|| Err(anyhow!("tidak diproses")))).collect())
}

fn simpan(img: &image::DynamicImage, out: &Path, kualitas: u8) -> Result<()> {
    let ext = out.extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase();
    if ext == "jpg" || ext == "jpeg" {
        let f = std::io::BufWriter::new(std::fs::File::create(out)?);
        let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(f, kualitas);
        image::DynamicImage::ImageRgb8(img.to_rgb8()).write_with_encoder(enc)?;
    } else {
        img.save(out)?;
    }
    Ok(())
}

// ------------------------------------------------------------------ konversi & ganti nama

#[derive(Clone, Debug)]
pub struct SetelanKonversi {
    /// format tujuan: png, jpg, webp, bmp, tiff. Kosong = tetap.
    pub format: String,
    pub kualitas_jpg: u8,
    /// pola nama: {nama} {no} {tgl}. Kosong = nama asli.
    pub pola_nama: String,
    pub no_mulai: usize,
    /// sisi terpanjang maksimal (0 = tidak diubah)
    pub sisi_maks: u32,
}

impl Default for SetelanKonversi {
    fn default() -> Self {
        SetelanKonversi { format: "jpg".into(), kualitas_jpg: 92, pola_nama: String::new(), no_mulai: 1, sisi_maks: 0 }
    }
}

pub fn nama_baru(pola: &str, asli: &str, no: usize, lebar_no: usize) -> String {
    if pola.trim().is_empty() {
        return asli.to_string();
    }
    pola.replace("{nama}", asli)
        .replace("{no}", &format!("{no:0lebar_no$}"))
        .replace("{tgl}", &chrono::Local::now().format("%Y%m%d").to_string())
}

pub fn konversi(masuk: &Path, keluar_dir: &Path, s: &SetelanKonversi, no: usize, lebar_no: usize) -> Result<PathBuf> {
    let mut img = buka(masuk)?;
    if s.sisi_maks > 0 && img.width().max(img.height()) > s.sisi_maks {
        img = img.resize(s.sisi_maks, s.sisi_maks, image::imageops::FilterType::Lanczos3);
    }
    let ext = if s.format.is_empty() {
        masuk.extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase()
    } else {
        s.format.clone()
    };
    std::fs::create_dir_all(keluar_dir)?;
    let mut out = keluar_dir.join(format!("{}.{ext}", nama_baru(&s.pola_nama, &stem(masuk), no, lebar_no)));
    let mut n = 2;
    while out.exists() {
        out = keluar_dir.join(format!("{}_{n}.{ext}", nama_baru(&s.pola_nama, &stem(masuk), no, lebar_no)));
        n += 1;
    }
    let img = if ext == "jpg" || ext == "jpeg" { image::DynamicImage::ImageRgb8(img.to_rgb8()) } else { img };
    simpan(&img, &out, s.kualitas_jpg)?;
    Ok(out)
}

#[cfg(test)]
mod rencana_klik {
    use super::*;

    const SVG: &str = "<svg width=\"100\" height=\"100\" viewBox=\"0 0 200 200\">\n<path d=\"M0,0L200,0L200,200L0,200Z\" fill=\"#FBFEFD\"/>\n<path d=\"M0,0L80,0L80,80L0,80Z\" fill=\"#F6F2DF\" transform=\"translate(20,20)\"/>\n<path d=\"M0,0L40,0L40,40L0,40Z\" fill=\"#F6F2DF\" transform=\"translate(140,140)\"/></svg>";

    #[test]
    fn klik_kena_bentuk_teratas() {
        let b = bentuk(SVG).unwrap();
        assert_eq!(b.len(), 3);
        assert_eq!(kena(&b, 0.3, 0.3), Some(1));
        assert_eq!(kena(&b, 0.8, 0.8), Some(2));
        assert_eq!(kena(&b, 0.6, 0.6), Some(0));
        let t = titik_dalam(&b, 1, [0.11, 0.11]);
        assert!((t[0] - 0.3).abs() < 0.05 && (t[1] - 0.3).abs() < 0.05, "{t:?}");
    }

    #[test]
    fn warna_mirip_tidak_ikut_berubah() {
        let (putih, krem, merah) = ([0xFB, 0xFE, 0xFD], [0xF6, 0xF2, 0xDF], [255, 0, 0]);
        let s = warnai(SVG, &[(putih, merah), (krem, krem)], &HashMap::new());
        assert_eq!((s.matches("#FF0000").count(), s.matches("#F6F2DF").count()), (1, 2));
        // satu bentuk saja
        let t = TitikWarna { berkas: PathBuf::new(), pos: [0.8, 0.8], asal: krem, baru: merah };
        let k = cari_titik(&bentuk(SVG).unwrap(), &[t]);
        let s = warnai(SVG, &[], &k);
        assert!(s.contains("#F6F2DF\" transform=\"translate(20,20)") && s.contains("#FF0000\" transform=\"translate(140,140)"));
        assert_eq!(bergaris(SVG, TampilVector::Garis, 0.01).matches("#FFFFFF").count(), 3);
    }
}

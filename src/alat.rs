//! Alat gambar: vector (raster -> SVG), upscale, konversi format & ganti nama massal.

use anyhow::{Context, Result, anyhow};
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
    image::ImageReader::open(p)?
        .with_guessed_format()?
        .decode()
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
    /// batasi jumlah warna (0 = bebas)
    pub maks_warna: usize,
    /// ganti warna hasil: (warna asal, warna baru); dicocokkan ke warna terdekat
    pub ganti_warna: Vec<([u8; 3], [u8; 3])>,
}

impl Default for SetelanVector {
    fn default() -> Self {
        SetelanVector { gaya: GayaVector::Warna, buang_bintik: 4, presisi_warna: 6, halus: true, maks_warna: 0, ganti_warna: Vec::new() }
    }
}

pub fn vectorkan(masuk: &Path, keluar_dir: &Path, s: &SetelanVector) -> Result<PathBuf> {
    let svg = ganti_warna(&svg_dari(buka(masuk)?.to_rgba8(), s)?, &s.ganti_warna);
    std::fs::create_dir_all(keluar_dir)?;
    let out = keluar_dir.join(format!("{}.svg", stem(masuk)));
    std::fs::write(&out, svg)?;
    Ok(out)
}

/// Gambar -> teks SVG.
pub fn svg_dari(img: image::RgbaImage, s: &SetelanVector) -> Result<String> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let ci = vtracer::ColorImage { pixels: img.into_raw(), width: w, height: h };
    let mut cfg = match s.gaya {
        GayaVector::Warna => vtracer::Config::from_preset(vtracer::Preset::Poster),
        GayaVector::HitamPutih => vtracer::Config::from_preset(vtracer::Preset::Bw),
        GayaVector::Foto => vtracer::Config::from_preset(vtracer::Preset::Photo),
    };
    cfg.filter_speckle = s.buang_bintik;
    if s.gaya != GayaVector::HitamPutih {
        cfg.color_precision = s.presisi_warna.clamp(1, 8);
    }
    cfg.mode = if s.halus { vtracer::FitMode::Spline } else { vtracer::FitMode::Polygon };
    cfg.max_colors = (s.maks_warna > 0).then_some(s.maks_warna);
    let svg = cfg
        .build()
        .map_err(|e| anyhow!("Setelan vector salah: {e}"))?
        .to_svg(&ci)
        .map_err(|e| anyhow!("Vector gagal: {e}"))?;
    Ok(svg.to_string())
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

/// Ganti warna isi SVG: tiap warna memakai pasangan dengan warna asal terdekat (jarak <= 40).
pub fn ganti_warna(svg: &str, peta: &[([u8; 3], [u8; 3])]) -> String {
    if peta.is_empty() {
        return svg.to_string();
    }
    let mut out = String::with_capacity(svg.len());
    let mut sisa = svg;
    while let Some(i) = sisa.find("fill=\"#") {
        out.push_str(&sisa[..i + 7]);
        let kode = sisa.get(i + 7..i + 13).unwrap_or("");
        let baru = hex(kode).and_then(|c| {
            peta.iter()
                .map(|(a, b)| ((0..3).map(|k| (a[k] as i32 - c[k] as i32).pow(2)).sum::<i32>(), b))
                .filter(|(d, _)| *d <= 40 * 40)
                .min_by_key(|(d, _)| *d)
                .map(|(_, b)| *b)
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

/// Upscale AI lewat Real-ESRGAN ncnn-vulkan (GPU via Vulkan). Gagal -> pemanggil kembali ke cara biasa.
fn upscale_ai(masuk: &Path, out: &Path, s: &SetelanUpscale, progres: &dyn Fn(f32)) -> Result<()> {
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

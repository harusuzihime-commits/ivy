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
}

impl Default for SetelanVector {
    fn default() -> Self {
        SetelanVector { gaya: GayaVector::Warna, buang_bintik: 4, presisi_warna: 6, halus: true, maks_warna: 8, ganti_warna: Vec::new() }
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
pub fn svg_dari(mut img: image::RgbaImage, s: &SetelanVector) -> Result<String> {
    // kurangi warna dulu: noise JPG & gradasi halus tidak jadi warna sendiri, hasil persis N warna
    let palet = if s.gaya != GayaVector::HitamPutih && s.maks_warna > 0 {
        let p = palet_kmeans(&img, s.maks_warna);
        petakan_warna(&mut img, &p);
        p
    } else {
        Vec::new()
    };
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
    if palet.is_empty() {
        cfg.max_colors = None;
    } else {
        cfg.color_precision = 8;
        cfg.palette = palet.iter().map(|c| vtracer::Color::new(c[0], c[1], c[2])).collect();
        cfg.max_colors = None;
    }
    let svg = cfg
        .build()
        .map_err(|e| anyhow!("Setelan vector salah: {e}"))?
        .to_svg(&ci)
        .map_err(|e| anyhow!("Vector gagal: {e}"))?;
    Ok(svg.to_string())
}

/// Palet n warna dengan k-means (k-means++ awal, sampel maks 40 rb piksel tidak transparan).
pub fn palet_kmeans(img: &image::RgbaImage, n: usize) -> Vec<[u8; 3]> {
    let total = (img.width() * img.height()) as usize;
    let langkah = (total / 40_000).max(1);
    let raw = img.as_raw();
    let sampel: Vec<[f32; 3]> = (0..total)
        .step_by(langkah)
        .filter(|&i| raw[i * 4 + 3] > 127)
        .map(|i| [raw[i * 4] as f32, raw[i * 4 + 1] as f32, raw[i * 4 + 2] as f32])
        .collect();
    if sampel.is_empty() {
        return Vec::new();
    }
    let jarak = |a: &[f32; 3], b: &[f32; 3]| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2);
    // k-means++ deterministik: pusat berikutnya = sampel terjauh dari pusat yang sudah ada (dibobot acak tetap)
    let mut acak: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut berikut = || {
        acak ^= acak << 13;
        acak ^= acak >> 7;
        acak ^= acak << 17;
        (acak >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut pusat: Vec<[f32; 3]> = vec![sampel[sampel.len() / 2]];
    let mut dmin: Vec<f32> = sampel.iter().map(|p| jarak(p, &pusat[0])).collect();
    while pusat.len() < n.min(sampel.len()) {
        let jumlah: f64 = dmin.iter().map(|&d| d as f64).sum();
        if jumlah <= 0.0 {
            break;
        }
        let mut t = berikut() * jumlah;
        let mut pilih = sampel.len() - 1;
        for (i, &d) in dmin.iter().enumerate() {
            t -= d as f64;
            if t <= 0.0 {
                pilih = i;
                break;
            }
        }
        let c = sampel[pilih];
        for (d, p) in dmin.iter_mut().zip(&sampel) {
            *d = d.min(jarak(p, &c));
        }
        pusat.push(c);
    }
    for _ in 0..12 {
        let mut jum = vec![[0f64; 4]; pusat.len()];
        for p in &sampel {
            let k = (0..pusat.len()).min_by(|&a, &b| jarak(p, &pusat[a]).total_cmp(&jarak(p, &pusat[b]))).unwrap();
            jum[k][0] += p[0] as f64;
            jum[k][1] += p[1] as f64;
            jum[k][2] += p[2] as f64;
            jum[k][3] += 1.0;
        }
        let mut geser = 0f32;
        for (c, j) in pusat.iter_mut().zip(&jum) {
            if j[3] > 0.0 {
                let b = [(j[0] / j[3]) as f32, (j[1] / j[3]) as f32, (j[2] / j[3]) as f32];
                geser = geser.max(jarak(c, &b));
                *c = b;
            }
        }
        if geser < 1.0 {
            break;
        }
    }
    let mut v: Vec<[u8; 3]> = pusat.iter().map(|c| [c[0].round() as u8, c[1].round() as u8, c[2].round() as u8]).collect();
    v.sort();
    v.dedup();
    v
}

/// Ganti tiap piksel dengan warna palet terdekat (dibagi ke beberapa thread).
pub fn petakan_warna(img: &mut image::RgbaImage, palet: &[[u8; 3]]) {
    if palet.is_empty() {
        return;
    }
    let lebar = img.width() as usize * 4;
    let n_thr = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).clamp(1, 8);
    let baris_per = (img.height() as usize).div_ceil(n_thr).max(1);
    let buf: &mut [u8] = img;
    std::thread::scope(|sc| {
        for potong in buf.chunks_mut(baris_per * lebar) {
            sc.spawn(move || {
                let mut ingat: std::collections::HashMap<[u8; 3], [u8; 3]> = std::collections::HashMap::new();
                for px in potong.chunks_exact_mut(4) {
                    let c = [px[0], px[1], px[2]];
                    let t = *ingat.entry(c).or_insert_with(|| {
                        *palet
                            .iter()
                            .min_by_key(|p| (0..3).map(|k| (p[k] as i32 - c[k] as i32).pow(2)).sum::<i32>())
                            .unwrap()
                    });
                    px[0] = t[0];
                    px[1] = t[1];
                    px[2] = t[2];
                    px[3] = if px[3] > 127 { 255 } else { 0 };
                }
            });
        }
    });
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

/// Coba AI; kalau gagal, sekali lagi dengan petak kecil (GPU bermemori sedikit).
fn upscale_ai(masuk: &Path, out: &Path, s: &SetelanUpscale, progres: &dyn Fn(f32)) -> Result<()> {
    let r = upscale_ai_petak(masuk, out, s, None, progres).or_else(|_| upscale_ai_petak(masuk, out, s, Some(100), progres));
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
    let pakai_ai = s.mesin.starts_with("ai") && ai_tersedia(&s.folder_ai) && files.len() > 1;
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

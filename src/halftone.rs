//! Halftone (gambar jadi titik/garis/lingkaran) dan titik transparan untuk sablon DTF.
//! Semua ukuran dalam mm di hasil cetak, jadi pratinjau dan file jadinya selalu sama susunannya.

use anyhow::{Context, Result, anyhow, ensure};
use std::path::{Path, PathBuf};

pub const DPI: f64 = 300.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// motif bergaya titik/garis
    Seni,
    /// warna kaos dilubangi jadi titik transparan
    Dtf,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bentuk {
    Titik,
    Garis,
    Lingkaran,
    Acak,
    Kotak,
    Wajik,
    Gelombang,
    Silang,
    /// butiran halus tanpa pola, seperti cetakan pasir
    Butir,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Setelan {
    pub mode: Mode,
    // seni
    pub bentuk: Bentuk,
    /// jarak antar titik/garis (mm)
    pub jarak: f32,
    pub putar: f32,
    /// -50..50
    pub terang: f32,
    pub kontras: f32,
    /// tinta mengisi bagian terang gambar, bukan yang gelap
    pub balik: bool,
    pub warna_asli: bool,
    pub tinta: [u8; 3],
    pub latar: [u8; 3],
    pub transparan: bool,
    /// lebar hasil cetak (cm)
    pub lebar_seni: f32,
    // dtf
    pub raster: Bentuk,
    pub kaos: [u8; 3],
    pub lpi: u32,
    /// 5..100: seberapa jauh dari warna kaos masih berupa titik
    pub jangkauan: f32,
    /// -50..50
    pub berat: f32,
    pub lebar_dtf: f32,
}

impl Default for Setelan {
    fn default() -> Self {
        Setelan {
            mode: Mode::Seni,
            bentuk: Bentuk::Titik,
            jarak: 3.0,
            putar: 45.0,
            terang: 0.0,
            kontras: 10.0,
            balik: false,
            warna_asli: false,
            tinta: [20, 20, 24],
            latar: [255, 255, 255],
            transparan: false,
            lebar_seni: 60.0,
            raster: Bentuk::Titik,
            kaos: [0, 0, 0],
            lpi: 35,
            jangkauan: 70.0,
            berat: 0.0,
            lebar_dtf: 28.0,
        }
    }
}

impl Setelan {
    pub fn lebar_cm(&self) -> f64 {
        (if self.mode == Mode::Seni { self.lebar_seni } else { self.lebar_dtf }) as f64
    }

    /// Hasilnya punya bagian tembus pandang.
    pub fn tembus(&self) -> bool {
        self.mode == Mode::Dtf || self.transparan
    }

    /// Ukuran file jadi (px) untuk gambar w x h.
    pub fn ukuran(&self, w: u32, h: u32) -> (u32, u32) {
        let ow = (self.lebar_cm() / 2.54 * DPI).round().max(16.0);
        (ow as u32, (ow * h as f64 / w.max(1) as f64).round().max(1.0) as u32)
    }

    fn sel_mm(&self) -> f64 {
        if self.mode == Mode::Seni { self.jarak.max(0.3) as f64 } else { 25.4 / self.lpi.max(10) as f64 }
    }
}

/// Gambar yang sudah disiapkan; tinggal digambar bagian mana pun, sebesar apa pun.
pub struct Siap {
    s: Setelan,
    /// piksel RGBA (seni: sudah dikali alfa dan dikecilkan sampai setara jarak titik)
    img: image::RgbaImage,
    lebar: f64,
    tinggi: f64,
    /// seni: cakupan -> jari-jari; dtf: tinggi bukit -> cakupan yang dibutuhkan
    tabel: Vec<f32>,
}

/// Luas lingkaran berjari-jari r di dalam kotak 1 x 1.
fn luas(r: f64) -> f64 {
    let penuh = std::f64::consts::PI * r * r;
    if r <= 0.5 {
        penuh
    } else if r >= std::f64::consts::FRAC_1_SQRT_2 {
        1.0
    } else {
        penuh - 4.0 * (r * r * (0.5 / r).acos() - 0.5 * (r * r - 0.25).sqrt())
    }
}

fn acak(i: i64, j: i64) -> (f64, f64) {
    let mut h = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    ((h & 0xffff) as f64 / 65535.0 - 0.5, (h >> 16 & 0xffff) as f64 / 65535.0 - 0.5)
}

pub fn siapkan(mut img: image::RgbaImage, s: &Setelan) -> Siap {
    let (w, h) = img.dimensions();
    let lebar = s.lebar_cm() * 10.0;
    let tinggi = lebar * h as f64 / w.max(1) as f64;
    let (img, tabel) = match s.mode {
        Mode::Seni => {
            for p in img.pixels_mut().filter(|p| p[3] < 255) {
                let a = p[3] as u32;
                for c in 0..3 {
                    p[c] = (p[c] as u32 * a / 255) as u8;
                }
            }
            // dua contoh per sel sudah cukup, sekaligus meratakan isi selnya
            let nw = ((lebar / s.sel_mm() * 2.0).ceil() as u32).clamp(8, w.max(8));
            if nw < w {
                let nh = ((nw as f64 * h as f64 / w as f64).round() as u32).max(1);
                img = image::imageops::thumbnail(&img, nw, nh);
            }
            let t = (0..=256)
                .map(|i| {
                    let (mut a, mut b) = (0.0, std::f64::consts::FRAC_1_SQRT_2);
                    for _ in 0..24 {
                        let m = (a + b) / 2.0;
                        if luas(m) < i as f64 / 256.0 { a = m } else { b = m }
                    }
                    b as f32
                })
                .collect();
            (img, t)
        }
        Mode::Dtf => {
            let (ow, oh) = s.ukuran(w, h);
            if ow < w {
                img = image::imageops::thumbnail(&img, ow, oh);
            }
            // peringkat tinggi bukit di satu sel, supaya cakupan 30% benar-benar 30%
            let n = 256;
            let mut hitung = vec![0u32; 1025];
            for y in 0..n {
                for x in 0..n {
                    hitung[(bukit(s.raster, (x as f64 + 0.5) / n as f64, (y as f64 + 0.5) / n as f64) * 1024.0) as usize] += 1;
                }
            }
            let mut jum = 0;
            let mut t = vec![0f32; 1025];
            for i in (0..1025).rev() {
                t[i] = (jum as f32 + hitung[i] as f32 * 0.5) / (n * n) as f32;
                jum += hitung[i];
            }
            (img, t)
        }
    };
    Siap { s: s.clone(), img, lebar, tinggi, tabel }
}

/// Urutan terisinya satu sel raster: 1 = paling dulu bertinta. (u, v) = posisi dalam satuan sel.
fn bukit(b: Bentuk, u: f64, v: f64) -> f64 {
    use std::f64::consts::TAU;
    let sisi = |t: f64| (t - t.floor() - 0.5).abs() * 2.0;
    match b {
        Bentuk::Titik | Bentuk::Acak => 0.5 + 0.25 * ((u * TAU).cos() + (v * TAU).cos()),
        Bentuk::Garis | Bentuk::Lingkaran | Bentuk::Gelombang => 1.0 - sisi(v),
        Bentuk::Kotak => 1.0 - sisi(u).max(sisi(v)),
        Bentuk::Wajik => 1.0 - (sisi(u) + sisi(v)) / 2.0,
        Bentuk::Silang => 1.0 - sisi(u).min(sisi(v)),
        Bentuk::Butir => 0.5,
    }
    .clamp(0.0, 1.0)
}

/// Lengkung garis gelombang: geseran garis (sel) di posisi `u` (sel).
fn ombak(u: f64) -> f64 {
    0.45 * (u * std::f64::consts::TAU / 7.0).sin()
}

const SISI_BUTIR: usize = 64;

/// Urutan tinta butiran 0..1: tiap butir baru jatuh di celah paling longgar, jadi sebarannya merata tanpa pola.
fn butir(i: i64, j: i64) -> f32 {
    static PETA: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    let peta = PETA.get_or_init(|| {
        let n = SISI_BUTIR;
        let mut padat: Vec<f32> = (0..n * n).map(|k| (acak(k as i64, 7).0 + 0.5) as f32 * 0.01).collect();
        let mut out = vec![0f32; n * n];
        for urut in 0..n * n {
            let k = (0..n * n).min_by(|&a, &b| padat[a].total_cmp(&padat[b])).unwrap();
            out[k] = (urut as f32 + 0.5) / (n * n) as f32;
            padat[k] = f32::MAX;
            for dy in -8i32..=8 {
                for dx in -8i32..=8 {
                    let q = (k / n + (n as i32 + dy) as usize) % n * n + (k % n + (n as i32 + dx) as usize) % n;
                    if padat[q] < f32::MAX {
                        padat[q] += (-((dx * dx + dy * dy) as f32) / 4.5).exp();
                    }
                }
            }
        }
        out
    });
    peta[j.rem_euclid(SISI_BUTIR as i64) as usize * SISI_BUTIR + i.rem_euclid(SISI_BUTIR as i64) as usize]
}

impl Siap {
    /// Ambil warna halus (0..1) di posisi mm.
    fn ambil(&self, x: f64, y: f64) -> [f32; 4] {
        let (w, h) = self.img.dimensions();
        let fx = (x / self.lebar * w as f64 - 0.5).clamp(0.0, (w - 1) as f64);
        let fy = (y / self.tinggi * h as f64 - 0.5).clamp(0.0, (h - 1) as f64);
        let (x0, y0) = (fx as usize, fy as usize);
        let (x1, y1) = ((x0 + 1).min(w as usize - 1), (y0 + 1).min(h as usize - 1));
        let (tx, ty) = ((fx - x0 as f64) as f32, (fy - y0 as f64) as f32);
        let d = self.img.as_raw();
        let p = |x: usize, y: usize| &d[(y * w as usize + x) * 4..][..4];
        let (a, b, c, e) = (p(x0, y0), p(x1, y0), p(x0, y1), p(x1, y1));
        std::array::from_fn(|i| {
            let at = a[i] as f32 + (b[i] as f32 - a[i] as f32) * tx;
            let bw = c[i] as f32 + (e[i] as f32 - c[i] as f32) * tx;
            (at + (bw - at) * ty) / 255.0
        })
    }

    /// Kepadatan tinta 0..1 dan warna aslinya di satu tempat.
    fn padat(&self, x: f64, y: f64) -> (f32, [f32; 3]) {
        // sel di luar gambar tidak bertinta (tepinya tetap rapi)
        let sel = self.s.sel_mm();
        if x < -sel || y < -sel || x > self.lebar + sel || y > self.tinggi + sel {
            return (0.0, [0.0; 3]);
        }
        let c = self.ambil(x, y);
        if c[3] < 0.01 {
            return (0.0, [0.0; 3]);
        }
        let rgb = [c[0] / c[3], c[1] / c[3], c[2] / c[3]];
        let l = 0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2];
        let k = ((self.s.kontras + 50.0) / 50.0).powi(2);
        let l = ((l - 0.5) * k + 0.5 + self.s.terang / 100.0).clamp(0.0, 1.0);
        let d = (if self.s.balik { l } else { 1.0 - l }) * c[3];
        (if d < 0.02 { 0.0 } else { d }, rgb)
    }

    fn jari(&self, d: f32) -> f64 {
        let f = d.clamp(0.0, 1.0) * 256.0;
        let i = (f as usize).min(255);
        (self.tabel[i] + (self.tabel[i + 1] - self.tabel[i]) * (f - i as f32)) as f64
    }

    /// Satu titik cetak: warna dan kepekatan. `px` = lebar satu contoh (mm).
    fn titik(&self, x: f64, y: f64, px: f64, keras: bool) -> ([f32; 3], f32) {
        let s = &self.s;
        let sel = s.sel_mm();
        if s.mode == Mode::Dtf {
            return self.titik_dtf(x, y);
        }
        let tepi = |v: f64| {
            let a = (v / px + 0.5).clamp(0.0, 1.0) as f32;
            if keras { if a >= 0.5 { 1.0 } else { 0.0 } } else { a }
        };
        let (cx, cy) = (self.lebar / 2.0, self.tinggi / 2.0);
        let (sn, cs) = (s.putar as f64).to_radians().sin_cos();
        let (dx, dy) = (x - cx, y - cy);
        let (mut a, mut warna) = (0f32, [0f32; 3]);
        match s.bentuk {
            Bentuk::Titik | Bentuk::Acak => {
                let (u, v) = ((dx * cs + dy * sn) / sel, (-dx * sn + dy * cs) / sel);
                let (iu, iv) = (u.floor() as i64, v.floor() as i64);
                let goyang = if s.bentuk == Bentuk::Acak { 0.5 } else { 0.0 };
                let batas = if goyang > 0.0 { 1.07 } else { 0.7072 };
                for j in iv - 1..=iv + 1 {
                    for i in iu - 1..=iu + 1 {
                        let (gx, gy) = if goyang > 0.0 { acak(i, j) } else { (0.0, 0.0) };
                        let (pu, pv) = (i as f64 + 0.5 + gx * goyang, j as f64 + 0.5 + gy * goyang);
                        let jarak = ((u - pu).powi(2) + (v - pv).powi(2)).sqrt();
                        if (jarak - batas) * sel > px {
                            continue;
                        }
                        let (d, c) = self.padat(cx + (pu * cs - pv * sn) * sel, cy + (pu * sn + pv * cs) * sel);
                        if d <= 0.0 {
                            continue;
                        }
                        let mut r = self.jari(d);
                        if goyang > 0.0 {
                            // bagian paling gelap tertutup penuh walau titiknya bergoyang
                            r += (1.07 - 0.7072) * ((d as f64 - 0.8) / 0.2).clamp(0.0, 1.0);
                        }
                        let t = tepi((r - jarak) * sel);
                        if t > a {
                            (a, warna) = (t, c);
                        }
                    }
                }
            }
            Bentuk::Kotak | Bentuk::Wajik => {
                let (u, v) = ((dx * cs + dy * sn) / sel, (-dx * sn + dy * cs) / sel);
                let (iu, iv) = (u.floor() as i64, v.floor() as i64);
                let n = if s.bentuk == Bentuk::Wajik { 1 } else { 0 };
                for j in iv - n..=iv + n {
                    for i in iu - n..=iu + n {
                        let (pu, pv) = (i as f64 + 0.5, j as f64 + 0.5);
                        let (du, dv) = ((u - pu).abs(), (v - pv).abs());
                        if du + dv > 1.05 && n == 1 {
                            continue;
                        }
                        let (d, c) = self.padat(cx + (pu * cs - pv * sn) * sel, cy + (pu * sn + pv * cs) * sel);
                        if d <= 0.0 {
                            continue;
                        }
                        let f = d.min(1.0) as f64;
                        let dalam = if n == 0 {
                            f.sqrt() / 2.0 - du.max(dv)
                        } else {
                            let r = if f <= 0.5 { (f / 2.0).sqrt() } else { 1.0 - ((1.0 - f) / 2.0).sqrt() };
                            (r - du - dv) * std::f64::consts::FRAC_1_SQRT_2
                        };
                        let t = if d > 0.99 && i == iu && j == iv { 1.0 } else { tepi(dalam * sel) };
                        if t > a {
                            (a, warna) = (t, c);
                        }
                    }
                }
            }
            Bentuk::Silang => {
                let (u, v) = ((dx * cs + dy * sn) / sel, (-dx * sn + dy * cs) / sel);
                for (pu, pv) in [(u, v.floor() + 0.5), (u.floor() + 0.5, v)] {
                    let (d, c) = self.padat(cx + (pu * cs - pv * sn) * sel, cy + (pu * sn + pv * cs) * sel);
                    if d > 0.0 {
                        let lebar = 1.0 - (1.0 - d.min(1.0) as f64).sqrt();
                        let t = if d > 0.99 { 1.0 } else { tepi((lebar / 2.0 - (u - pu).abs().max((v - pv).abs())) * sel) };
                        if t > a {
                            (a, warna) = (t, c);
                        }
                    }
                }
            }
            Bentuk::Butir => {
                // butir kecil: beberapa per jarak, tegak lurus supaya tepinya rapi
                let g = sel / 4.0;
                let (i, j) = ((x / g).floor(), (y / g).floor());
                let (d, c) = self.padat((i + 0.5) * g, (j + 0.5) * g);
                if d > butir(i as i64, j as i64) {
                    (a, warna) = (1.0, c);
                }
            }
            Bentuk::Garis | Bentuk::Gelombang => {
                let u = dx * cs + dy * sn;
                let geser = if s.bentuk == Bentuk::Gelombang { ombak(u / sel) } else { 0.0 };
                let v = (-dx * sn + dy * cs) / sel + geser;
                let tengah = v.floor() + 0.5;
                let (v, pv) = (v - geser, tengah - geser);
                let (d, c) = self.padat(cx + u * cs - pv * sel * sn, cy + u * sn + pv * sel * cs);
                if d > 0.0 {
                    (a, warna) = (if d > 0.99 { 1.0 } else { tepi((d as f64 / 2.0 - (v - pv).abs()) * sel) }, c);
                }
            }
            Bentuk::Lingkaran => {
                let r = (dx * dx + dy * dy).sqrt();
                let pr = (r / sel).floor() + 0.5;
                let f = if r > 1e-6 { pr * sel / r } else { 0.0 };
                let (d, c) = self.padat(cx + dx * f, cy + dy * f);
                if d > 0.0 {
                    (a, warna) = (if d > 0.99 { 1.0 } else { tepi((d as f64 / 2.0 - (r / sel - pr).abs()) * sel) }, c);
                }
            }
        }
        (if s.warna_asli { warna } else { s.tinta.map(|c| c as f32 / 255.0) }, a)
    }

    /// Warna C dipecah jadi tinta F sebanyak `p` di atas kaos K: C = p.F + (1-p).K.
    /// Dilihat dari jauh campurannya kembali jadi C, tapi kaosnya yang mengisi sela titik.
    fn titik_dtf(&self, x: f64, y: f64) -> ([f32; 3], f32) {
        let s = &self.s;
        let c = self.ambil(x, y);
        let k = s.kaos.map(|v| v as f32 / 255.0);
        let mut p = 0f32;
        for i in 0..3 {
            let d = c[i] - k[i];
            p = p.max(if d > 0.0 { d / (1.0 - k[i]).max(1e-3) } else { -d / k[i].max(1e-3) });
        }
        let p = (p.min(1.0) / (s.jangkauan / 100.0).clamp(0.05, 1.0)).min(1.0);
        if p < 0.03 {
            return ([0.0; 3], 0.0);
        }
        let f = std::array::from_fn(|i| (k[i] + (c[i] - k[i]) / p).clamp(0.0, 1.0));
        let cakup = p.powf(2f32.powf(-s.berat / 50.0)) * c[3];
        if cakup >= 0.985 {
            return (f, 1.0);
        }
        if cakup < 0.03 {
            return ([0.0; 3], 0.0);
        }
        let sel = s.sel_mm();
        if s.raster == Bentuk::Butir {
            let g = sel / 2.5;
            return (f, if cakup > butir((x / g).floor() as i64, (y / g).floor() as i64) { 1.0 } else { 0.0 });
        }
        let q = std::f64::consts::FRAC_1_SQRT_2 / sel;
        let (u, mut v) = ((x + y) * q, (y - x) * q);
        match s.raster {
            Bentuk::Gelombang => v += ombak(u),
            Bentuk::Lingkaran => v = (x - self.lebar / 2.0).hypot(y - self.tinggi / 2.0) / sel,
            _ => {}
        }
        let b = bukit(s.raster, u, v) * 1024.0;
        (f, if cakup > self.tabel[b as usize] { 1.0 } else { 0.0 })
    }

    /// Gambar bagian mulai `u` selebar `uu` (pecahan 0..1 dari gambar) jadi ow x oh piksel RGBA.
    pub fn gambar(&self, u: (f64, f64), uu: (f64, f64), ow: u32, oh: u32, halus: u32) -> Vec<u8> {
        let mut out = vec![0u8; ow as usize * oh as usize * 4];
        let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).saturating_sub(1).clamp(1, 8);
        let per = (oh as usize).div_ceil(n).max(1);
        let ss = halus.max(1);
        let px = self.lebar * uu.0 / ow as f64 / ss as f64;
        let (tembus, keras) = (self.s.tembus(), self.s.tembus() && ss == 1);
        let latar = self.s.latar.map(|c| c as f32 / 255.0);
        std::thread::scope(|sc| {
            for (ti, bagian) in out.chunks_mut(per * ow as usize * 4).enumerate() {
                sc.spawn(move || {
                    for (r, baris) in bagian.chunks_mut(ow as usize * 4).enumerate() {
                        for (x, p) in baris.chunks_exact_mut(4).enumerate() {
                            let (mut jr, mut ja) = ([0f32; 3], 0f32);
                            for sy in 0..ss {
                                for sx in 0..ss {
                                    let fx = u.0 + (x as f64 + (sx as f64 + 0.5) / ss as f64) / ow as f64 * uu.0;
                                    let fy = u.1 + ((ti * per + r) as f64 + (sy as f64 + 0.5) / ss as f64) / oh as f64 * uu.1;
                                    let (c, a) = self.titik(fx * self.lebar, fy * self.tinggi, px, keras);
                                    for i in 0..3 {
                                        jr[i] += c[i] * a + if tembus { 0.0 } else { latar[i] * (1.0 - a) };
                                    }
                                    ja += if tembus { a } else { 1.0 };
                                }
                            }
                            if ja > 0.0 {
                                for i in 0..3 {
                                    p[i] = (jr[i] / ja * 255.0).round() as u8;
                                }
                                p[3] = (ja / (ss * ss) as f32 * 255.0).round() as u8;
                            }
                        }
                    }
                });
            }
        });
        out
    }

    /// Bagian gambar untuk layar, sudah ditaruh di atas kaos atau papan catur.
    /// `alas` None = papan catur (tembus pandang).
    pub fn layar(&self, u: (f32, f32), uu: f32, ow: u32, oh: u32, alas: Option<[u8; 3]>) -> Result<image::RgbaImage> {
        let asli = self.lebar / 25.4 * DPI * uu as f64;
        let ss = (asli / ow as f64).ceil().clamp(1.0, 3.0) as u32;
        let mut b = self.gambar((u.0 as f64, u.1 as f64), (uu as f64, uu as f64), ow, oh, ss.max(2));
        if self.s.tembus() {
            for (i, p) in b.chunks_exact_mut(4).enumerate() {
                let (x, y) = (i as u32 % ow, i as u32 / ow);
                let k = alas.unwrap_or(if (x / 12 + y / 12) % 2 == 0 { [255; 3] } else { [214, 216, 222] });
                let a = p[3] as u32;
                for c in 0..3 {
                    p[c] = ((p[c] as u32 * a + k[c] as u32 * (255 - a)) / 255) as u8;
                }
                p[3] = 255;
            }
        }
        image::RgbaImage::from_raw(ow, oh, b).ok_or_else(|| anyhow!("pratinjau gagal"))
    }
}

/// Warna tepi gambar yang paling sering muncul: tebakan warna latarnya.
pub fn warna_latar(img: &image::RgbaImage) -> Option<[u8; 3]> {
    let (w, h) = img.dimensions();
    let mut m: std::collections::HashMap<[u8; 3], (u32, [u32; 3])> = Default::default();
    let mut tambah = |x: u32, y: u32| {
        let p = img.get_pixel(x, y);
        if p[3] > 200 {
            let e = m.entry([p[0] >> 4, p[1] >> 4, p[2] >> 4]).or_default();
            e.0 += 1;
            for c in 0..3 {
                e.1[c] += p[c] as u32;
            }
        }
    };
    for x in 0..w {
        tambah(x, 0);
        tambah(x, h - 1);
    }
    for y in 0..h {
        tambah(0, y);
        tambah(w - 1, y);
    }
    m.into_values().max_by_key(|e| e.0).map(|(n, j)| j.map(|c| ((c + n / 2) / n) as u8))
}

/// Buat file jadi: PNG 300 DPI, ditulis sepotong-sepotong supaya hemat RAM.
pub fn buat(masuk: &Path, keluar: &Path, s: &Setelan, progres: &dyn Fn(f32)) -> Result<PathBuf> {
    let img = crate::layout::buka_gambar(masuk).with_context(|| format!("Gambar tidak bisa dibuka: {}", masuk.display()))?.to_rgba8();
    let (ow, oh) = s.ukuran(img.width(), img.height());
    ensure!(ow as u64 * oh as u64 <= 900_000_000, "Ukuran cetaknya terlalu besar. Kecilkan lebar cetak.");
    let k = siapkan(img, s);
    std::fs::create_dir_all(keluar)?;
    let nama = format!("{}_{}", masuk.file_stem().unwrap_or_default().to_string_lossy(), if s.mode == Mode::Dtf { "DTF" } else { "HALFTONE" });
    let mut out = keluar.join(format!("{nama}.png"));
    let mut n = 2;
    while out.exists() {
        out = keluar.join(format!("{nama}_{n}.png"));
        n += 1;
    }
    let sementara = out.with_extension("sementara");
    let tulis = || -> Result<()> {
        use std::io::Write;
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&sementara)?), ow, oh);
        e.set_color(if s.tembus() { png::ColorType::Rgba } else { png::ColorType::Rgb });
        e.set_depth(png::BitDepth::Eight);
        e.set_compression(png::Compression::Fast);
        let ppm = (DPI / 0.0254).round() as u32;
        e.set_pixel_dims(Some(png::PixelDimensions { xppu: ppm, yppu: ppm, unit: png::Unit::Meter }));
        let mut w = e.write_header()?;
        let mut st = w.stream_writer()?;
        let mut y = 0;
        while y < oh {
            let t = 256.min(oh - y);
            let b = k.gambar((0.0, y as f64 / oh as f64), (1.0, t as f64 / oh as f64), ow, t, 1);
            if s.tembus() {
                st.write_all(&b)?;
            } else {
                st.write_all(&b.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect::<Vec<u8>>())?;
            }
            y += t;
            progres(y as f32 / oh as f32);
        }
        st.finish()?;
        Ok(())
    };
    let r = tulis().and_then(|_| Ok(std::fs::rename(&sementara, &out)?));
    if r.is_err() {
        let _ = std::fs::remove_file(&sementara);
    }
    r.map(|_| out)
}

#[cfg(test)]
mod rencana_halftone {
    use super::*;

    fn rata(img: image::RgbaImage, s: &Setelan) -> (f64, Vec<u8>) {
        let k = siapkan(img, s);
        let b = k.gambar((0.0, 0.0), (1.0, 1.0), 600, 600, 1);
        (b.chunks_exact(4).map(|p| p[3] as f64 / 255.0).sum::<f64>() / 360000.0, b)
    }

    /// Cakupan tinta harus sesuai gelap-terang gambarnya, untuk semua bentuk.
    #[test]
    fn cakupan_sesuai() {
        for bentuk in [Bentuk::Titik, Bentuk::Garis, Bentuk::Lingkaran, Bentuk::Kotak, Bentuk::Wajik, Bentuk::Gelombang, Bentuk::Silang, Bentuk::Butir] {
            for g in [25u8, 128, 230] {
                let s = Setelan { bentuk, kontras: 0.0, transparan: true, lebar_seni: 5.08, jarak: 2.0, ..Default::default() };
                let (a, _) = rata(image::RgbaImage::from_pixel(100, 100, image::Rgba([g, g, g, 255])), &s);
                let harap = 1.0 - g as f64 / 255.0;
                assert!((a - harap).abs() < 0.04, "{bentuk:?} {g}: {a:.3} harusnya {harap:.3}");
            }
        }
    }

    /// DTF: warna kaos hilang total, campuran titik + kaos kembali ke warna asal, tanpa piksel setengah tembus.
    #[test]
    fn dtf_kembali_ke_warna_asal() {
        for raster in [Bentuk::Titik, Bentuk::Garis, Bentuk::Lingkaran, Bentuk::Kotak, Bentuk::Wajik, Bentuk::Gelombang, Bentuk::Silang, Bentuk::Butir] {
        for (kaos, c) in [([0u8, 0, 0], [120u8, 70, 40]), ([255, 255, 255], [200, 220, 240]), ([20, 40, 90], [90, 60, 130])] {
            let s = Setelan { mode: Mode::Dtf, raster, kaos, jangkauan: 100.0, lebar_dtf: 5.08, ..Default::default() };
            let (_, b) = rata(image::RgbaImage::from_pixel(100, 100, image::Rgba([c[0], c[1], c[2], 255])), &s);
            assert!(b.chunks_exact(4).all(|p| p[3] == 0 || p[3] == 255));
            for i in 0..3 {
                let r = b.chunks_exact(4).map(|p| if p[3] > 0 { p[i] } else { kaos[i] } as f64).sum::<f64>() / 360000.0;
                assert!((r - c[i] as f64).abs() < 6.0, "{raster:?} kaos {kaos:?} saluran {i}: {r:.1} harusnya {}", c[i]);
            }
            let (a, _) = rata(image::RgbaImage::from_pixel(100, 100, image::Rgba([kaos[0], kaos[1], kaos[2], 255])), &s);
            assert_eq!(a, 0.0);
        }
        }
    }
}

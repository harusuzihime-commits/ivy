//! Menyiapkan gambar untuk vector: diperbesar supaya lengkungnya halus, warnanya dibatasi, dan tepi halus
//! antar warna dikembalikan ke salah satu warnanya. Tanpa ini, tiap tepi jadi serpihan warna campuran.

use std::collections::HashMap;

/// Jumlah warna ditentukan sendiri dari gambarnya.
pub const OTOMATIS: usize = 99;
const BATAS_OTOMATIS: usize = 24;

/// Setelah disiapkan: gambar, berapa kali diperbesar, dan paletnya.
pub struct Siap {
    pub img: image::RgbaImage,
    pub kali: f32,
    pub palet: Vec<[u8; 3]>,
}

fn oklab(c: [u8; 3]) -> [f32; 3] {
    let l = c.map(|v| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    let a = (0.412_221_47 * l[0] + 0.536_332_54 * l[1] + 0.051_445_995 * l[2]).cbrt();
    let b = (0.211_903_5 * l[0] + 0.680_699_5 * l[1] + 0.107_396_96 * l[2]).cbrt();
    let d = (0.088_302_46 * l[0] + 0.281_718_85 * l[1] + 0.629_978_7 * l[2]).cbrt();
    [
        0.210_454_26 * a + 0.793_617_8 * b - 0.004_072_047 * d,
        1.977_998_5 * a - 2.428_592_2 * b + 0.450_593_7 * d,
        0.025_904_037 * a + 0.782_771_77 * b - 0.808_675_77 * d,
    ]
}

fn jarak(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

fn bagi_baris<T: Send>(data: &mut [T], lebar: usize, kerja: impl Fn(usize, &mut [T]) + Sync) {
    let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).saturating_sub(1).clamp(1, 8);
    let per = (data.len() / lebar).div_ceil(n).max(1);
    std::thread::scope(|sc| {
        for (i, p) in data.chunks_mut(per * lebar).enumerate() {
            let kerja = &kerja;
            sc.spawn(move || p.chunks_mut(lebar).enumerate().for_each(|(r, b)| kerja(i * per + r, b)));
        }
    });
}

/// Piksel yang tetangganya sewarna (bukan tepi).
fn rata(img: &image::RgbaImage, batas: i32) -> Vec<bool> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let d = img.as_raw();
    let mut out = vec![false; w * h];
    bagi_baris(&mut out, w, |y, baris| {
        let (ya, yb) = (y.saturating_sub(1), (y + 1).min(h - 1));
        for (x, o) in baris.iter_mut().enumerate() {
            let (xa, xb) = (x.saturating_sub(1), (x + 1).min(w - 1));
            *o = (0..4).all(|k| {
                let p = |x: usize, y: usize| d[(y * w + x) * 4 + k] as i32;
                let v = [p(x, y), p(xa, y), p(xb, y), p(x, ya), p(x, yb)];
                v.iter().max().unwrap() - v.iter().min().unwrap() <= batas
            });
        }
    });
    out
}

/// Warna-warna utama gambar, dihitung dari bagian yang rata saja.
fn cari_palet(img: &image::RgbaImage, rata: &[bool], n: usize) -> Vec<[u8; 3]> {
    let d = img.as_raw();
    let kumpul = |semua: bool| {
        let mut m: HashMap<[u8; 3], [f64; 4]> = HashMap::new();
        for (i, r) in rata.iter().enumerate() {
            if (*r || semua) && d[i * 4 + 3] > 127 {
                let p = [d[i * 4], d[i * 4 + 1], d[i * 4 + 2]];
                let e = m.entry(p.map(|v| v >> 3)).or_default();
                (0..3).for_each(|k| e[k] += p[k] as f64);
                e[3] += 1.0;
            }
        }
        m
    };
    let mut m = kumpul(false);
    // gambar yang seluruhnya bertekstur: pakai semua piksel
    if m.values().map(|e| e[3]).sum::<f64>() < rata.len() as f64 * 0.02 {
        m = kumpul(true);
    }
    let total: f64 = m.values().map(|e| e[3]).sum();
    let mut isi: Vec<([u8; 3], [f64; 4])> = m.into_iter().filter(|(_, e)| e[3] >= total * 1e-5).collect();
    isi.sort_by(|a, b| b.1[3].total_cmp(&a.1[3]).then(a.0.cmp(&b.0)));
    if isi.is_empty() {
        return Vec::new();
    }
    let lab: Vec<[f32; 3]> = isi.iter().map(|(_, e)| oklab([0, 1, 2].map(|k| (e[k] / e[3]).round() as u8))).collect();
    // akar jumlah: warna kecil (mata, aksen) tetap kebagian tempat
    let bobot: Vec<f32> = isi.iter().map(|(_, e)| (e[3] / total).sqrt() as f32).collect();
    let k = if n == OTOMATIS { BATAS_OTOMATIS } else { n }.min(lab.len());
    let mut pusat = vec![lab[0]];
    let mut dekat: Vec<f32> = lab.iter().map(|c| jarak(c, &pusat[0])).collect();
    while pusat.len() < k {
        let (i, v) = dekat.iter().zip(&bobot).map(|(d, b)| d * b).enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        if v <= 0.0 {
            break;
        }
        pusat.push(lab[i]);
        let c = lab[i];
        dekat.iter_mut().zip(&lab).for_each(|(d, p)| *d = d.min(jarak(p, &c)));
    }
    let milik = |pusat: &[[f32; 3]]| -> Vec<usize> { lab.iter().map(|c| (0..pusat.len()).min_by(|&a, &b| jarak(c, &pusat[a]).total_cmp(&jarak(c, &pusat[b]))).unwrap()).collect() };
    for _ in 0..16 {
        let mut j = vec![[0f32; 4]; pusat.len()];
        for ((c, b), i) in lab.iter().zip(&bobot).zip(milik(&pusat)) {
            (0..3).for_each(|k| j[i][k] += c[k] * b);
            j[i][3] += b;
        }
        for (p, j) in pusat.iter_mut().zip(&j).filter(|(_, j)| j[3] > 0.0) {
            *p = [j[0] / j[3], j[1] / j[3], j[2] / j[3]];
        }
    }
    // gabungkan warna yang nyaris sama, juga serpihan warna yang luasnya tidak berarti
    let mut kel: Vec<[f64; 4]> = vec![[0.0; 4]; pusat.len()];
    for ((_, e), i) in isi.iter().zip(milik(&pusat)) {
        (0..4).for_each(|k| kel[i][k] += e[k]);
    }
    kel.retain(|e| e[3] > 0.0);
    let warna = |e: &[f64; 4]| [0, 1, 2].map(|k| (e[k] / e[3]).round() as u8);
    let batas = if n == OTOMATIS { 0.03f32 } else { 0.02 };
    while kel.len() > 1 {
        let l: Vec<_> = kel.iter().map(|e| oklab(warna(e))).collect();
        let (mut min, mut a, mut b) = (f32::MAX, 0, 0);
        for i in 0..l.len() {
            for j in i + 1..l.len() {
                let kecil = kel[i][3].min(kel[j][3]) < total * 0.0005;
                // di warna gelap OKLab terlalu peka terhadap noise: beda beberapa angka RGB tetap dianggap sama
                let (p, q) = (warna(&kel[i]), warna(&kel[j]));
                let rgb = (0..3).map(|k| (p[k] as f32 - q[k] as f32).powi(2)).sum::<f32>().sqrt() / 24.0 * batas;
                let d = jarak(&l[i], &l[j]).sqrt().min(rgb) * if kecil { 0.5 } else { 1.0 };
                if d < min {
                    (min, a, b) = (d, i, j);
                }
            }
        }
        if min > batas {
            break;
        }
        let e = kel.remove(b);
        (0..4).for_each(|k| kel[a][k] += e[k]);
    }
    kel.sort_by(|a, b| b[3].total_cmp(&a[3]));
    kel.iter().map(warna).collect()
}

/// `warna` = jumlah warna paling banyak, atau OTOMATIS.
pub fn siapkan(img: image::RgbaImage, warna: usize) -> Siap {
    // warna diambil dari gambar aslinya: hasil pembesaran punya bayangan gelap/terang palsu di sekitar tepi
    let palet = cari_palet(&img, &rata(&img, 24), warna);
    let (img, kali) = besarkan(img);
    let (w, h) = (img.width() as usize, img.height() as usize);
    let rt = rata(&img, 20);
    if palet.is_empty() {
        return Siap { img, kali, palet };
    }
    let lab: Vec<_> = palet.iter().map(|c| oklab(*c)).collect();
    let rgb: Vec<[f32; 3]> = palet.iter().map(|c| c.map(|v| v as f32)).collect();
    let d = img.as_raw();
    let terdekat = |c: [u8; 3], ingat: &mut HashMap<[u8; 3], u8>| {
        *ingat.entry(c.map(|v| v >> 1)).or_insert_with(|| {
            let l = oklab(c);
            (0..lab.len()).min_by(|&a, &b| jarak(&l, &lab[a]).total_cmp(&jarak(&l, &lab[b]))).unwrap() as u8
        })
    };
    const TEPI: u8 = 254;
    const BENING: u8 = 255;
    let mut label = vec![TEPI; w * h];
    bagi_baris(&mut label, w, |y, baris| {
        let mut ingat = HashMap::new();
        for (x, o) in baris.iter_mut().enumerate() {
            let i = y * w + x;
            if d[i * 4 + 3] <= 127 {
                *o = BENING;
            } else if rt[i] {
                *o = terdekat([d[i * 4], d[i * 4 + 1], d[i * 4 + 2]], &mut ingat);
            }
        }
    });
    // tepi: campuran dua warna rata di dekatnya -> ambil yang porsinya lebih besar
    let r = (kali * 1.6).ceil() as i64 + 1;
    let mut akhir = label.clone();
    bagi_baris(&mut akhir, w, |y, baris| {
        let mut ingat = HashMap::new();
        for (x, o) in baris.iter_mut().enumerate() {
            if *o != TEPI {
                continue;
            }
            let mut ada = 0u64;
            for yy in (y as i64 - r).max(0)..=(y as i64 + r).min(h as i64 - 1) {
                for xx in (x as i64 - r).max(0)..=(x as i64 + r).min(w as i64 - 1) {
                    let l = label[yy as usize * w + xx as usize];
                    if l < 64 {
                        ada |= 1 << l;
                    }
                }
            }
            let i = (y * w + x) * 4;
            let c = [d[i] as f32, d[i + 1] as f32, d[i + 2] as f32];
            let calon: Vec<usize> = (0..rgb.len().min(64)).filter(|k| ada >> k & 1 == 1).collect();
            let (mut min, mut pilih) = (f32::MAX, None);
            for (n, &a) in calon.iter().enumerate() {
                let q = jarak(&c, &rgb[a]);
                if q < min {
                    (min, pilih) = (q, Some(a));
                }
                for &b in &calon[n + 1..] {
                    let ab = [0, 1, 2].map(|k| rgb[b][k] - rgb[a][k]);
                    let pj: f32 = ab.iter().map(|v| v * v).sum();
                    let t = ((0..3).map(|k| (c[k] - rgb[a][k]) * ab[k]).sum::<f32>() / pj.max(1.0)).clamp(0.0, 1.0);
                    let q = (0..3).map(|k| (c[k] - rgb[a][k] - ab[k] * t).powi(2)).sum::<f32>();
                    if q < min {
                        (min, pilih) = (q, Some(if t < 0.5 { a } else { b }));
                    }
                }
            }
            *o = match pilih {
                Some(k) if min < 34.0 * 34.0 => k as u8,
                _ => terdekat([d[i], d[i + 1], d[i + 2]], &mut ingat),
            };
        }
    });
    // ratakan gerigi: tiap piksel ikut warna terbanyak di sekitarnya
    let rm = if kali >= 2.0 { 2i64 } else { 1 };
    for _ in 0..if kali >= 2.0 { 2 } else { 1 } {
        let lama = akhir.clone();
        bagi_baris(&mut akhir, w, |y, baris| {
            for (x, o) in baris.iter_mut().enumerate() {
                let i = y * w + x;
                let beda = |j: usize| lama[j] != lama[i];
                if !(x > 0 && beda(i - 1) || x + 1 < w && beda(i + 1) || y > 0 && beda(i - w) || y + 1 < h && beda(i + w)) {
                    continue;
                }
                let mut n: [(u8, u8); 25] = [(0, 0); 25];
                let mut m = 0;
                for yy in (y as i64 - rm).max(0)..=(y as i64 + rm).min(h as i64 - 1) {
                    for xx in (x as i64 - rm).max(0)..=(x as i64 + rm).min(w as i64 - 1) {
                        let l = lama[yy as usize * w + xx as usize];
                        match n[..m].iter_mut().find(|e| e.0 == l) {
                            Some(e) => e.1 += 1,
                            None => {
                                n[m] = (l, 1);
                                m += 1;
                            }
                        }
                    }
                }
                let (mut l, mut b) = (lama[i], n[..m].iter().find(|e| e.0 == lama[i]).map_or(0, |e| e.1));
                for e in &n[..m] {
                    if e.1 > b {
                        (l, b) = *e;
                    }
                }
                *o = l;
            }
        });
    }
    let mut img = img;
    bagi_baris(&mut img, w * 4, |y, baris| {
        for (x, p) in baris.chunks_exact_mut(4).enumerate() {
            match akhir[y * w + x] {
                BENING => p.copy_from_slice(&[0; 4]),
                k => {
                    let c = palet[k as usize];
                    p.copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
            }
        }
    });
    Siap { img, kali, palet }
}

/// Gambar kecil diperbesar 2-3 kali supaya garisnya mengikuti lengkung asli, bukan tangga piksel.
/// Yang sangat besar dikecilkan: penjumlah warna di vtracer meluap di atas 16,8 juta piksel (warnanya jadi ngaco).
pub fn besarkan(img: image::RgbaImage) -> (image::RgbaImage, f32) {
    let sisi = img.width().max(img.height());
    ubah_besar(img, if sisi <= 1100 { 3.0 } else if sisi <= 1900 { 2.0 } else { 1.0 })
}

pub fn ubah_besar(img: image::RgbaImage, kali: f32) -> (image::RgbaImage, f32) {
    let (w, h) = img.dimensions();
    let kali = kali.min((16.0e6 / (w as f32 * h as f32)).sqrt());
    if kali == 1.0 {
        return (img, 1.0);
    }
    let (nw, nh) = (((w as f32 * kali).round() as u32).max(1), ((h as f32 * kali).round() as u32).max(1));
    let saring = if kali > 1.0 { image::imageops::FilterType::CatmullRom } else { image::imageops::FilterType::Triangle };
    (image::imageops::resize(&img, nw, nh, saring), kali)
}

/// Batas terang untuk gambar hitam putih (Otsu).
pub fn ambang(img: &image::RgbaImage) -> u8 {
    let mut n = [0f64; 256];
    for p in img.pixels().filter(|p| p[3] > 127) {
        n[((p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000) as usize] += 1.0;
    }
    let (total, jum): (f64, f64) = (n.iter().sum(), n.iter().enumerate().map(|(i, v)| i as f64 * v).sum());
    let (mut wa, mut ja, mut besar, mut t) = (0.0, 0.0, 0.0, 128.0);
    let mut sama = 1.0;
    for i in 0..255 {
        wa += n[i];
        ja += i as f64 * n[i];
        if wa == 0.0 || wa == total {
            continue;
        }
        let v = wa * (total - wa) * (ja / wa - (jum - ja) / (total - wa)).powi(2);
        if v > besar * 1.000001 {
            (besar, t, sama) = (v, i as f64 + 1.0, 1.0);
        } else if v >= besar * 0.999999 {
            // dataran di antara dua warna: ambil tengahnya
            t += i as f64 + 1.0;
            sama += 1.0;
        }
    }
    (t / sama) as u8
}

#[cfg(test)]
mod rencana_vector {
    use super::*;

    /// Lingkaran merah di atas biru dengan tepi halus: hasilnya tetap dua warna, tanpa ungu di tepinya.
    #[test]
    fn tepi_halus_tidak_jadi_warna_baru() {
        let img = image::RgbaImage::from_fn(200, 200, |x, y| {
            let t = (((x as f32 - 100.0).hypot(y as f32 - 100.0) - 60.0) / 3.0 + 0.5).clamp(0.0, 1.0);
            image::Rgba([(220.0 * (1.0 - t)) as u8, 20, (200.0 * t) as u8, 255])
        });
        let s = siapkan(img, OTOMATIS);
        assert_eq!(s.palet.len(), 2, "{:?}", s.palet);
        let merah = s.img.pixels().filter(|p| p[0] > 128).count() as f32 / s.img.pixels().len() as f32 * 40000.0;
        assert!((merah / (std::f32::consts::PI * 3600.0) - 1.0).abs() < 0.02, "{merah}");
    }
}

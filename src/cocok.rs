//! Mencari di mana gambar mentahan "duduk" pada badan kemeja di foto mockup (depan / belakang).
//! Port dari cocok_mockup.py (AgentCorel), dengan skala seragam (gambar tidak diregangkan).
//!
//! Hasil dalam satuan badan mockup:
//! - lebar_kanvas  lebar mentahan dalam LEBAR BADAN (diukur di dekat kelim)
//! - pusat_x       pusat mentahan dari garis tengah badan, dalam lebar badan (+ kanan di foto)
//! - pusat_y       pusat mentahan dari puncak badan (kerah), dalam tinggi badan (+ ke bawah)
//! - cermin        mentahan tampil tercermin di foto ini

use anyhow::{Context, Result};
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct Hasil {
    pub cermin: bool,
    pub cermin_pasti: bool,
    pub lebar_kanvas: f64,
    pub tinggi_kanvas: f64,
    pub pusat_x: f64,
    pub pusat_y: f64,
    pub skor: f64,
    pub skor_lain: f64,
    pub yakin: bool,
    /// badan di foto polos (tidak ada motif untuk dicocokkan)
    pub polos: bool,
    pub alasan: String,
}

const SISI_MOCKUP: u32 = 1000;
const SISI_KASAR: usize = 160;
const SISI_HALUS: usize = 320;

// ------------------------------------------------------------------ gambar kecil

/// Perkecil RGB dengan rata-rata kotak (tanpa menyalin gambar besar).
pub fn kecil_rgb(px: &[u8], w: usize, h: usize, sisi: usize) -> (Vec<u8>, usize, usize) {
    let f = (sisi as f64 / w.max(h) as f64).min(1.0);
    let (dw, dh) = (((w as f64 * f).round() as usize).max(1), ((h as f64 * f).round() as usize).max(1));
    let mut acc = vec![0u64; dw * 3];
    let mut cnt = vec![0u32; dw];
    let mut out = vec![0u8; dw * dh * 3];
    let xmap: Vec<usize> = (0..w).map(|x| (x * dw / w).min(dw - 1)).collect();
    let mut baris = 0usize;
    for y in 0..h {
        let ty = (y * dh / h).min(dh - 1);
        if ty != baris {
            simpan_baris(&mut out, &mut acc, &mut cnt, baris, dw);
            baris = ty;
        }
        let r = &px[y * w * 3..(y + 1) * w * 3];
        for x in 0..w {
            let tx = xmap[x];
            acc[tx * 3] += r[x * 3] as u64;
            acc[tx * 3 + 1] += r[x * 3 + 1] as u64;
            acc[tx * 3 + 2] += r[x * 3 + 2] as u64;
            cnt[tx] += 1;
        }
    }
    simpan_baris(&mut out, &mut acc, &mut cnt, baris, dw);
    (out, dw, dh)
}

fn simpan_baris(out: &mut [u8], acc: &mut [u64], cnt: &mut [u32], y: usize, dw: usize) {
    for x in 0..dw {
        let n = cnt[x].max(1) as u64;
        for c in 0..3 {
            out[(y * dw + x) * 3 + c] = (acc[x * 3 + c] / n) as u8;
            acc[x * 3 + c] = 0;
        }
        cnt[x] = 0;
    }
}

fn abu(px: &[u8]) -> Vec<f32> {
    px.chunks_exact(3).map(|p| 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32).collect()
}

fn cermin_x(g: &[f32], w: usize, h: usize) -> Vec<f32> {
    let mut o = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            o[y * w + x] = g[y * w + (w - 1 - x)];
        }
    }
    o
}

fn kabur(g: &[f32], w: usize, h: usize, sigma: f32) -> Vec<f32> {
    if sigma <= 0.0 {
        return g.to_vec();
    }
    let r = (sigma * 3.0).ceil() as i64;
    let k: Vec<f32> = (-r..=r).map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp()).collect();
    let jml: f32 = k.iter().sum();
    let k: Vec<f32> = k.iter().map(|v| v / jml).collect();
    let mut t = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut s = 0.0;
            for (i, kv) in k.iter().enumerate() {
                let xx = (x as i64 + i as i64 - r).clamp(0, w as i64 - 1) as usize;
                s += kv * g[y * w + xx];
            }
            t[y * w + x] = s;
        }
    }
    let mut o = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut s = 0.0;
            for (i, kv) in k.iter().enumerate() {
                let yy = (y as i64 + i as i64 - r).clamp(0, h as i64 - 1) as usize;
                s += kv * t[yy * w + x];
            }
            o[y * w + x] = s;
        }
    }
    o
}

/// Ubah ukuran abu-abu dengan rata-rata area (untuk mengecilkan templat).
fn ubah_ukuran(g: &[f32], w: usize, h: usize, dw: usize, dh: usize) -> Vec<f32> {
    let mut o = vec![0f32; dw * dh];
    let (fx, fy) = (w as f64 / dw as f64, h as f64 / dh as f64);
    for y in 0..dh {
        let (y0, y1) = ((y as f64 * fy) as usize, (((y + 1) as f64 * fy).ceil() as usize).min(h).max((y as f64 * fy) as usize + 1));
        for x in 0..dw {
            let (x0, x1) = ((x as f64 * fx) as usize, (((x + 1) as f64 * fx).ceil() as usize).min(w).max((x as f64 * fx) as usize + 1));
            let mut s = 0.0;
            for yy in y0..y1 {
                for xx in x0..x1 {
                    s += g[yy * w + xx];
                }
            }
            o[y * dw + x] = s / ((y1 - y0) * (x1 - x0)) as f32;
        }
    }
    o
}

// ------------------------------------------------------------------ siluet kemeja

fn saring(m: &[u8], w: usize, h: usize, r: usize, maks: bool) -> Vec<u8> {
    // filter min/max persegi (2r+1), terpisah baris lalu kolom; tepi tidak dihitung
    let mut t = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let (a, b) = (x.saturating_sub(r), (x + r).min(w - 1));
            let row = &m[y * w + a..=y * w + b];
            t[y * w + x] = if maks { *row.iter().max().unwrap() } else { *row.iter().min().unwrap() };
        }
    }
    let mut o = vec![0u8; w * h];
    for y in 0..h {
        let (a, b) = (y.saturating_sub(r), (y + r).min(h - 1));
        for x in 0..w {
            let mut v = if maks { 0 } else { 1 };
            for yy in a..=b {
                let p = t[yy * w + x];
                if maks { v = v.max(p) } else { v = v.min(p) }
            }
            o[y * w + x] = v;
        }
    }
    o
}

/// Label komponen terhubung (8 arah). Kembali (label, daftar (luas, x0, y0, x1, y1)).
fn komponen(m: &[u8], w: usize, h: usize) -> (Vec<u32>, Vec<(usize, usize, usize, usize, usize)>) {
    let mut lab = vec![0u32; w * h];
    let mut info = Vec::new();
    let mut tumpuk = Vec::new();
    for i in 0..w * h {
        if m[i] == 0 || lab[i] != 0 {
            continue;
        }
        let id = info.len() as u32 + 1;
        let (mut n, mut x0, mut y0, mut x1, mut y1) = (0, usize::MAX, usize::MAX, 0, 0);
        lab[i] = id;
        tumpuk.push(i);
        while let Some(p) = tumpuk.pop() {
            let (x, y) = (p % w, p / w);
            n += 1;
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    let (xx, yy) = (x as i64 + dx, y as i64 + dy);
                    if xx < 0 || yy < 0 || xx >= w as i64 || yy >= h as i64 {
                        continue;
                    }
                    let q = yy as usize * w + xx as usize;
                    if m[q] != 0 && lab[q] == 0 {
                        lab[q] = id;
                        tumpuk.push(q);
                    }
                }
            }
        }
        info.push((n, x0, y0, x1, y1));
    }
    (lab, info)
}

/// Isi lubang: bagian yang tidak tersambung ke tepi gambar ikut menjadi badan.
fn isi_lubang(m: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut luar = vec![false; w * h];
    let mut tumpuk: Vec<usize> = Vec::new();
    for x in 0..w {
        tumpuk.push(x);
        tumpuk.push((h - 1) * w + x);
    }
    for y in 0..h {
        tumpuk.push(y * w);
        tumpuk.push(y * w + w - 1);
    }
    while let Some(p) = tumpuk.pop() {
        if luar[p] || m[p] != 0 {
            continue;
        }
        luar[p] = true;
        let (x, y) = (p % w, p / w);
        if x > 0 {
            tumpuk.push(p - 1);
        }
        if x + 1 < w {
            tumpuk.push(p + 1);
        }
        if y > 0 {
            tumpuk.push(p - w);
        }
        if y + 1 < h {
            tumpuk.push(p + w);
        }
    }
    luar.iter().map(|&l| if l { 0 } else { 1 }).collect()
}

fn luas_hull(m: &[u8], w: usize, h: usize) -> f64 {
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for y in 0..h {
        let r = &m[y * w..(y + 1) * w];
        if let (Some(a), Some(b)) = (r.iter().position(|&v| v != 0), r.iter().rposition(|&v| v != 0)) {
            pts.push((a as f64, y as f64));
            pts.push((b as f64 + 1.0, y as f64));
        }
    }
    pts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    if pts.len() < 3 {
        return 1.0;
    }
    let silang = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut hull: Vec<(f64, f64)> = Vec::new();
    for &p in pts.iter().chain(pts.iter().rev().skip(1)) {
        while hull.len() >= 2 && silang(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
            hull.pop();
        }
        hull.push(p);
    }
    let mut a = 0.0;
    for i in 0..hull.len() {
        let (p, q) = (hull[i], hull[(i + 1) % hull.len()]);
        a += p.0 * q.1 - q.0 * p.1;
    }
    (a / 2.0).abs().max(1.0)
}

fn siluet(rgb: &[u8], w: usize, h: usize) -> Option<Vec<u8>> {
    let g: Vec<Vec<f32>> = (0..3).map(|c| kabur(&rgb.iter().skip(c).step_by(3).map(|&v| v as f32).collect::<Vec<_>>(), w, h, 1.5)).collect();
    let mut latar = [0f32; 3];
    for c in 0..3 {
        let mut ring = Vec::new();
        for y in 0..h {
            for x in 0..w {
                if x < 6 || y < 6 || x + 6 >= w || y + 6 >= h {
                    ring.push(g[c][y * w + x]);
                }
            }
        }
        ring.sort_by(|a, b| a.partial_cmp(b).unwrap());
        latar[c] = ring[ring.len() / 2];
    }
    let beda: Vec<f32> = (0..w * h).map(|i| (0..3).map(|c| (g[c][i] - latar[c]).abs()).fold(0.0, f32::max)).collect();
    let mut hasil: Option<(Vec<u8>, f64)> = None;
    for (amb, kt) in [(34.0, 15usize), (22.0, 15), (14.0, 21), (9.0, 31), (6.0, 41)] {
        let m: Vec<u8> = beda.iter().map(|&v| (v > amb) as u8).collect();
        let m = saring(&saring(&m, w, h, 4, false), w, h, 4, true);
        let r = kt / 2;
        let m = saring(&saring(&m, w, h, r, true), w, h, r, false);
        let (lab, info) = komponen(&m, w, h);
        let mut kand: Vec<usize> = (0..info.len()).filter(|&i| info[i].0 as f64 > 0.06 * (w * h) as f64).collect();
        kand.sort_by_key(|&i| std::cmp::Reverse(info[i].0));
        let (cx, cy) = (w / 2, (0.55 * h as f64) as usize);
        let Some(&pilih) = kand.iter().find(|&&i| info[i].1 < cx && cx < info[i].3 && info[i].2 < cy && cy < info[i].4) else { continue };
        let mk: Vec<u8> = lab.iter().map(|&l| (l == pilih as u32 + 1) as u8).collect();
        let mk = isi_lubang(&mk, w, h);
        let n: usize = mk.iter().map(|&v| v as usize).sum();
        let frac = n as f64 / (w * h) as f64;
        let (_, x0, y0, x1, y1) = info[pilih];
        let sentuh = x0 <= 2 || y0 <= 2 || x1 + 3 >= w || y1 + 3 >= h;
        let solid = n as f64 / luas_hull(&mk, w, h);
        let nilai = solid - if sentuh { 0.3 } else { 0.0 } - if !(0.12 < frac && frac < 0.75) { 0.3 } else { 0.0 };
        if hasil.as_ref().map(|h| nilai > h.1).unwrap_or(true) {
            hasil = Some((mk, nilai));
        }
        if nilai >= 0.86 {
            break;
        }
    }
    hasil.map(|h| h.0)
}

struct Badan {
    l: usize,
    r: usize,
    atas: usize,
    bawah: usize,
    bw: usize,
    bh: usize,
}

fn ukur_badan(mk: &[u8], w: usize, h: usize) -> Option<Badan> {
    let baris: Vec<usize> = (0..h).filter(|&y| mk[y * w..(y + 1) * w].iter().any(|&v| v != 0)).collect();
    let (y0, y1) = (*baris.first()?, *baris.last()?);
    let tot = (y1 - y0) as f64;
    let (mut kiri, mut kanan) = (Vec::new(), Vec::new());
    for y in (y0 + (0.72 * tot) as usize)..(y0 + (0.90 * tot) as usize) {
        let r = &mk[y * w..(y + 1) * w];
        let n = r.iter().filter(|&&v| v != 0).count();
        if n > 30 {
            kiri.push(r.iter().position(|&v| v != 0)?);
            kanan.push(r.iter().rposition(|&v| v != 0)?);
        }
    }
    if kiri.len() < 10 {
        return None;
    }
    kiri.sort();
    kanan.sort();
    let (l, r) = (kiri[kiri.len() / 2], kanan[kanan.len() / 2]);
    let bw = r - l;
    let cx = (l + r) / 2;
    let pita = |lebar: f64| -> (usize, usize) { (cx.saturating_sub((lebar * bw as f64) as usize), (cx + (lebar * bw as f64) as usize).min(w)) };
    let (a, b) = pita(0.15);
    let yy: Vec<usize> = (0..h).filter(|&y| mk[y * w + a..y * w + b].iter().any(|&v| v != 0)).collect();
    let bawah = *yy.last()?;
    let (a2, b2) = pita(0.6);
    let atas = (0..h).find(|&y| mk[y * w + a2..y * w + b2].iter().filter(|&&v| v != 0).count() as f64 >= 0.3 * bw as f64).unwrap_or(*yy.first()?);
    if bawah < atas + 100 || bw < 80 {
        return None;
    }
    Some(Badan { l, r, atas, bawah, bw, bh: bawah - atas })
}

// ------------------------------------------------------------------ pencocokan templat (NCC)

struct Peta {
    w: usize,
    h: usize,
    g: Vec<f32>,
    s: Vec<f64>,
    s2: Vec<f64>,
}

/// Jumlah hasil kali, delapan sekaligus supaya prosesor bisa mengerjakannya paralel.
fn kali_jumlah(a: &[f32], b: &[f32]) -> f32 {
    let mut s = [0f32; 8];
    let (ca, cb) = (a.chunks_exact(8), b.chunks_exact(8));
    let sisa: f32 = ca.remainder().iter().zip(cb.remainder()).map(|(x, y)| x * y).sum();
    for (x, y) in ca.zip(cb) {
        let (x, y): (&[f32; 8], &[f32; 8]) = (x.try_into().unwrap(), y.try_into().unwrap());
        for i in 0..8 {
            s[i] += x[i] * y[i];
        }
    }
    s.iter().sum::<f32>() + sisa
}

impl Peta {
    fn baru(g: Vec<f32>, w: usize, h: usize) -> Peta {
        let mut s = vec![0f64; (w + 1) * (h + 1)];
        let mut s2 = vec![0f64; (w + 1) * (h + 1)];
        for y in 0..h {
            let (mut a, mut b) = (0f64, 0f64);
            for x in 0..w {
                let v = g[y * w + x] as f64;
                a += v;
                b += v * v;
                s[(y + 1) * (w + 1) + x + 1] = s[y * (w + 1) + x + 1] + a;
                s2[(y + 1) * (w + 1) + x + 1] = s2[y * (w + 1) + x + 1] + b;
            }
        }
        Peta { w, h, g, s, s2 }
    }
    fn jumlah(&self, t: &[f64], x: usize, y: usize, tw: usize, th: usize) -> f64 {
        let w1 = self.w + 1;
        t[(y + th) * w1 + x + tw] - t[y * w1 + x + tw] - t[(y + th) * w1 + x] + t[y * w1 + x]
    }
    /// skor NCC terbaik di jendela posisi kiri-atas [x0,x1]x[y0,y1]
    fn cari(&self, t: &[f32], tw: usize, th: usize, x0: usize, x1: usize, y0: usize, y1: usize) -> Option<(f64, usize, usize)> {
        if tw >= self.w || th >= self.h {
            return None;
        }
        let x1 = x1.min(self.w - tw);
        let y1 = y1.min(self.h - th);
        if x0 > x1 || y0 > y1 {
            return None;
        }
        let n = (tw * th) as f64;
        let mt = t.iter().map(|&v| v as f64).sum::<f64>() / n;
        let tz: Vec<f32> = t.iter().map(|&v| v - mt as f32).collect();
        let tn = tz.iter().map(|&v| (v as f64) * (v as f64)).sum::<f64>();
        if (tn / n).sqrt() < 3.0 {
            return None;
        }
        let nthr = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).clamp(1, 8);
        let ys: Vec<usize> = (y0..=y1).collect();
        let per = ys.len().div_ceil(nthr).max(1);
        let terbaik = std::thread::scope(|sc| {
            let tz = &tz;
            let hs: Vec<_> = ys
                .chunks(per)
                .map(|bag| {
                    sc.spawn(move || {
                        let mut b = (f64::MIN, 0usize, 0usize);
                        for &y in bag {
                            for x in x0..=x1 {
                                let mut num = 0f32;
                                for ty in 0..th {
                                    let ri = &self.g[(y + ty) * self.w + x..(y + ty) * self.w + x + tw];
                                    let rt = &tz[ty * tw..(ty + 1) * tw];
                                    num += kali_jumlah(ri, rt);
                                }
                                let si = self.jumlah(&self.s, x, y, tw, th);
                                let si2 = self.jumlah(&self.s2, x, y, tw, th);
                                let var = si2 - si * si / n;
                                // jendela rata (mis. latar putih): tidak bisa dinilai
                                let sk = if var / n < 1.0 { 0.0 } else { num as f64 / (var * tn).sqrt() };
                                if sk > b.0 {
                                    b = (sk, x, y);
                                }
                            }
                        }
                        b
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).fold((f64::MIN, 0, 0), |a, b| if b.0 > a.0 { b } else { a })
        });
        (terbaik.0 > f64::MIN).then_some(terbaik)
    }
}

#[derive(Clone, Copy, Debug)]
struct Calon {
    skor: f64,
    l: f64,
    cermin: bool,
    x: usize,
    y: usize,
    fx: f64,
}

/// Cocokkan mentahan (RGB, ukuran apa saja) ke foto mockup.
pub fn cocokkan(ment_rgb: &[u8], mw: usize, mh: usize, mockup: &Path) -> Result<Hasil> {
    let a = crate::layout::buka_gambar(mockup).with_context(|| format!("mockup tidak bisa dibuka: {}", mockup.display()))?;
    let a = a.into_rgb8();
    let k = SISI_MOCKUP as f64 / a.width().max(a.height()) as f64;
    let a = if k < 1.0 {
        let (w, h) = (((a.width() as f64 * k).round() as usize).max(1), ((a.height() as f64 * k).round() as usize).max(1));
        let kecil = crate::layout::perkecil_rgb(a.as_raw(), a.width() as usize, a.height() as usize, w, h);
        image::RgbImage::from_raw(w as u32, h as u32, kecil).context("mockup rusak")?
    } else {
        a
    };
    let (w, h) = (a.width() as usize, a.height() as usize);
    let mut hasil = Hasil::default();
    let Some(mk) = siluet(a.as_raw(), w, h) else {
        hasil.alasan = "siluet kemeja di mockup tidak ketemu".into();
        return Ok(hasil);
    };
    let Some(b) = ukur_badan(&mk, w, h) else {
        hasil.alasan = "badan kemeja di mockup tidak terukur".into();
        return Ok(hasil);
    };
    let gm = abu(a.as_raw());
    let (tx0, tx1) = (b.l + (0.07 * b.bw as f64) as usize, b.r - (0.07 * b.bw as f64) as usize);
    let (ty0, ty1) = (b.atas + (0.24 * b.bh as f64) as usize, b.bawah - (0.05 * b.bh as f64) as usize);
    let (tw0, th0) = (tx1 - tx0, ty1 - ty0);
    let mut tmpl = Vec::with_capacity(tw0 * th0);
    for y in ty0..ty1 {
        tmpl.extend_from_slice(&gm[y * w + tx0..y * w + tx1]);
    }
    // porsi piksel badan yang warnanya dekat warna tengah (1.0 = satu warna rata)
    let seragam = {
        let px: Vec<[u8; 3]> = (ty0..ty1).flat_map(|y| (tx0..tx1).map(move |x| (y, x))).map(|(y, x)| {
            let i = (y * w + x) * 3;
            [a.as_raw()[i], a.as_raw()[i + 1], a.as_raw()[i + 2]]
        }).collect();
        let med: Vec<u8> = (0..3).map(|c| {
            let mut v: Vec<u8> = px.iter().map(|p| p[c]).collect();
            v.sort_unstable();
            v[v.len() / 2]
        }).collect();
        px.iter().filter(|p| (0..3).all(|c| (p[c] as i32 - med[c] as i32).abs() < 30)).count() as f64 / px.len().max(1) as f64
    };
    let rata = tmpl.iter().sum::<f32>() / tmpl.len() as f32;
    let sd = (tmpl.iter().map(|v| (v - rata) * (v - rata)).sum::<f32>() / tmpl.len() as f32).sqrt();
    if sd < 8.0 {
        hasil.polos = true;
        hasil.alasan = "badan di mockup polos".into();
        return Ok(hasil);
    }

    // mentahan kecil: halus (320) dan kasar (160)
    let (mf, wf, hf) = kecil_rgb(ment_rgb, mw, mh, SISI_HALUS);
    let gf = abu(&mf);
    let (mc, wc, hc) = kecil_rgb(&mf, wf, hf, SISI_KASAR);
    let gc = abu(&mc);
    let peta = |g: &[f32], w: usize, h: usize, cer: bool| {
        let g = if cer { cermin_x(g, w, h) } else { g.to_vec() };
        Peta::baru(kabur(&g, w, h, 1.0), w, h)
    };
    let kasar = [peta(&gc, wc, hc, false), peta(&gc, wc, hc, true)];
    let t_kasar = kabur(&tmpl, tw0, th0, 3.0);
    let mut calon: Vec<Calon> = Vec::new();
    for i in 0..36 {
        let l = 0.9 * (2.8f64 / 0.9).powf(i as f64 / 35.0);
        let fx = wc as f64 / (b.bw as f64 * l);
        let (tw, th) = (((tw0 as f64 * fx).round() as usize).max(8), ((th0 as f64 * fx).round() as usize).max(8));
        if tw >= wc || th >= hc {
            continue;
        }
        let t = ubah_ukuran(&t_kasar, tw0, th0, tw, th);
        for (ci, p) in kasar.iter().enumerate() {
            if let Some((sk, x, y)) = p.cari(&t, tw, th, 0, wc, 0, hc) {
                calon.push(Calon { skor: sk, l, cermin: ci == 1, x, y, fx });
            }
        }
    }
    if calon.is_empty() {
        hasil.alasan = "tidak ada skala yang muat".into();
        return Ok(hasil);
    }
    calon.sort_by(|a, b| b.skor.total_cmp(&a.skor));
    let mut atas: Vec<Calon> = Vec::new();
    for c in &calon {
        if atas.iter().all(|e| !((c.l / e.l).ln().abs() < 0.06 && c.cermin == e.cermin)) {
            atas.push(*c);
        }
        if atas.len() >= 4 {
            break;
        }
    }

    // tahap halus di sekitar calon
    let halus = [peta(&gf, wf, hf, false), peta(&gf, wf, hf, true)];
    let t_halus = kabur(&tmpl, tw0, th0, 1.5);
    let k = wf as f64 / wc as f64;
    let mut hs: Vec<Calon> = Vec::new();
    for c in &atas {
        for j in 0..9 {
            let l = c.l * (0.93 + 0.14 * j as f64 / 8.0);
            let fx = wf as f64 / (b.bw as f64 * l);
            let (tw, th) = (((tw0 as f64 * fx).round() as usize).max(8), ((th0 as f64 * fx).round() as usize).max(8));
            if tw >= wf || th >= hf {
                continue;
            }
            let t = ubah_ukuran(&t_halus, tw0, th0, tw, th);
            // posisi tengah templat dari tahap kasar, dibawa ke skala halus
            let (pcx, pcy) = ((c.x as f64 + tw0 as f64 * c.fx / 2.0) * k, (c.y as f64 + th0 as f64 * c.fx / 2.0) * k);
            let r = 6.0 + 0.06 * tw as f64;
            let x0 = (pcx - tw as f64 / 2.0 - r).max(0.0) as usize;
            let y0 = (pcy - th as f64 / 2.0 - r).max(0.0) as usize;
            let (x1, y1) = ((pcx - tw as f64 / 2.0 + r).max(0.0) as usize, (pcy - th as f64 / 2.0 + r).max(0.0) as usize);
            if let Some((sk, x, y)) = halus[c.cermin as usize].cari(&t, tw, th, x0, x1, y0, y1) {
                hs.push(Calon { skor: sk, l, cermin: c.cermin, x, y, fx });
            }
        }
    }
    let Some(best) = hs.iter().copied().max_by(|a, b| a.skor.total_cmp(&b.skor)) else {
        hasil.alasan = "pencocokan halus gagal".into();
        return Ok(hasil);
    };
    let lain = hs.iter().filter(|c| (c.l / best.l).ln().abs() > 0.15).map(|c| c.skor).fold(0.0, f64::max);
    // skor cermin lawan pada skala yang sama persis
    let (tw, th) = (((tw0 as f64 * best.fx).round() as usize).max(8), ((th0 as f64 * best.fx).round() as usize).max(8));
    let t = ubah_ukuran(&t_halus, tw0, th0, tw, th);
    let lawan = halus[!best.cermin as usize].cari(&t, tw, th, 0, wf, 0, hf).map(|r| r.0).unwrap_or(0.0);

    let fx = best.fx;
    let (bw, bh) = (b.bw as f64, b.bh as f64);
    let kiri_badan = best.x as f64 - (tx0 - b.l) as f64 * fx;
    let atas_badan = best.y as f64 - (ty0 - b.atas) as f64 * fx;
    let pusat_badan_x = kiri_badan + bw * fx / 2.0;
    hasil.cermin = best.cermin;
    hasil.cermin_pasti = best.skor - lawan >= 0.04;
    hasil.lebar_kanvas = wf as f64 / (bw * fx);
    hasil.tinggi_kanvas = hf as f64 / (bh * fx);
    hasil.pusat_x = (wf as f64 / 2.0 - pusat_badan_x) / (bw * fx);
    hasil.pusat_y = (hf as f64 / 2.0 - atas_badan) / (bh * fx);
    hasil.skor = best.skor;
    hasil.skor_lain = lain;
    hasil.yakin = best.skor >= 0.45 && best.skor - lain >= 0.02;
    hasil.alasan = format!("skor {:.2} (skala lain {:.2}, cermin lawan {:.2})", best.skor, lain, lawan);
    if !hasil.yakin && seragam >= 0.85 {
        hasil.polos = true;
        hasil.alasan = format!("badan di mockup hampir satu warna ({:.0}% seragam), {}", seragam * 100.0, hasil.alasan);
    }
    Ok(hasil)
}

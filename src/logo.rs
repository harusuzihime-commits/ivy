//! Logo atau gambar kecil yang ditempel di panel pola. Tempatnya milik panel, jadi tidak ikut bergerak saat
//! motif digeser. Posisi disimpan sebagai bagian dari besar panel (ukuran lain ikut menyesuaikan),
//! lebarnya tetap dalam cm.

use crate::layout::{self, Affine, Tempel, Warna};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Logo {
    pub berkas: PathBuf,
    pub panel: String,
    /// titik tengah logo dari tengah panel tegak, sebagai bagian lebar / tinggi panel (+x kanan, +y bawah)
    pub x: f64,
    pub y: f64,
    /// lebar di kain (cm)
    pub lebar: f64,
    /// derajat, berlawanan jarum jam (sama dengan setelan putar panel)
    #[serde(default)]
    pub putar: f64,
}

struct Tingkat {
    w: usize,
    h: usize,
    warna: Vec<[u8; 4]>,
    alfa: Vec<u8>,
}

/// Gambar logo siap lukis: warna (RGBA layar / CMYK cetak) dan keburaman terpisah, plus versi kecilnya.
pub struct Gambar {
    tingkat: Vec<Tingkat>,
}

impl Gambar {
    /// `warna` = None untuk layar, profil CMYK untuk cetak.
    pub fn buka(p: &Path, warna: Option<&Warna>) -> Result<Gambar> {
        let img = layout::buka_gambar(p).with_context(|| format!("Gambar logo tidak bisa dibuka: {}", p.display()))?.into_rgba8();
        let (w, h) = (img.width() as usize, img.height() as usize);
        let px = img.into_raw();
        let alfa: Vec<u8> = px.chunks_exact(4).map(|p| p[3]).collect();
        let isi: Vec<[u8; 4]> = match warna {
            None => px.chunks_exact(4).map(|p| [p[0], p[1], p[2], 255]).collect(),
            Some(k) => {
                // JPG CMYK memakai tinta aslinya, sama seperti mentahan
                let c = match layout::baca_jpg_cmyk(p, w, h) {
                    Some(c) => c,
                    None => {
                        let rgb: Vec<u8> = px.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
                        k.rgb_ke_cmyk(&rgb, w, h)?
                    }
                };
                c.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect()
            }
        };
        Ok(Gambar::dari(w, h, isi, alfa))
    }

    fn dari(w: usize, h: usize, warna: Vec<[u8; 4]>, alfa: Vec<u8>) -> Gambar {
        let mut tingkat = vec![Tingkat { w, h, warna, alfa }];
        while let Some(t) = tingkat.last().filter(|t| t.w > 1 && t.h > 1 && t.w.max(t.h) > 32) {
            let k = t.setengah();
            tingkat.push(k);
        }
        Gambar { tingkat }
    }

    /// tinggi dibagi lebar
    pub fn aspek(&self) -> f64 {
        self.tingkat[0].h as f64 / self.tingkat[0].w.max(1) as f64
    }

    pub fn lebar_px(&self) -> usize {
        self.tingkat[0].w
    }
}

impl Tingkat {
    fn setengah(&self) -> Tingkat {
        let (w, h) = (self.w.div_ceil(2), self.h.div_ceil(2));
        let (mut warna, mut alfa) = (Vec::with_capacity(w * h), Vec::with_capacity(w * h));
        for y in 0..h {
            for x in 0..w {
                let (mut c, mut a) = ([0u32; 4], 0u32);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let i = (y * 2 + dy).min(self.h - 1) * self.w + (x * 2 + dx).min(self.w - 1);
                    let q = self.alfa[i] as u32;
                    a += q;
                    for k in 0..4 {
                        c[k] += self.warna[i][k] as u32 * q;
                    }
                }
                warna.push(if a == 0 { [0; 4] } else { c.map(|v| ((v + a / 2) / a) as u8) });
                alfa.push(((a + 2) / 4) as u8);
            }
        }
        Tingkat { w, h, warna, alfa }
    }

    /// Warna dan keburaman (0..1) di (u, v) 0..1; di luar gambar bening. Bobot warna mengikuti keburaman,
    /// jadi warna di balik bagian bening tidak merembes ke tepi logo.
    fn ambil(&self, u: f64, v: f64) -> ([f32; 4], f32) {
        let (fx, fy) = (u * self.w as f64 - 0.5, v * self.h as f64 - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = ((fx - x0) as f32, (fy - y0) as f32);
        let (mut c, mut a) = ([0f32; 4], 0f32);
        for (dx, dy, b) in [(0, 0, (1.0 - tx) * (1.0 - ty)), (1, 0, tx * (1.0 - ty)), (0, 1, (1.0 - tx) * ty), (1, 1, tx * ty)] {
            let (x, y) = (x0 as i64 + dx, y0 as i64 + dy);
            if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
                continue;
            }
            let i = y as usize * self.w + x as usize;
            let q = b * self.alfa[i] as f32 / 255.0;
            a += q;
            for k in 0..4 {
                c[k] += self.warna[i][k] as f32 * q;
            }
        }
        if a > 0.0 {
            c = c.map(|v| v / a);
        }
        (c, a)
    }
}

/// Peta kanvas -> logo (0..1). Logo tidak pernah terbalik walau potongan kainnya cermin.
pub fn peta(l: &Logo, t: &Tempel, aspek: f64) -> Affine {
    let (cx, cy) = (l.x * t.luas.0, l.y * t.luas.1);
    let (s, c) = (-l.putar).to_radians().sin_cos();
    let (w, h) = (l.lebar.max(0.01), (l.lebar * aspek).max(0.01));
    let g = Affine { a: c / w, b: s / w, c: 0.5 - (c * cx + s * cy) / w, d: -s / h, e: c / h, f: 0.5 - (-s * cx + c * cy) / h };
    let m = g.mul(&t.tegak);
    if m.a * m.e - m.b * m.d < 0.0 {
        Affine { a: -m.a, b: -m.b, c: 1.0 - m.c, ..m }
    } else {
        m
    }
}

/// Empat sudut logo di kanvas: kiri atas, kanan atas, kanan bawah, kiri bawah.
pub fn sudut(m: &Affine) -> [(f64, f64); 4] {
    let i = m.inv();
    [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(u, v)| i.apply(u, v))
}

/// Logo di satu panel, siap dilukis per baris.
pub struct Lukisan<'a> {
    m: Affine,
    t: &'a Tingkat,
    kotak: (f64, f64, f64, f64),
}

impl<'a> Lukisan<'a> {
    pub fn untuk(t: &Tempel, ppc: f64, logo: &'a [(Logo, Arc<Gambar>)]) -> Vec<Lukisan<'a>> {
        logo.iter()
            .filter(|(l, _)| l.panel == t.panel_logo)
            .map(|(l, g)| {
                let m = peta(l, t, g.aspek());
                let mut k = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
                for (x, y) in sudut(&m) {
                    k = (k.0.min(x - 1.0), k.1.min(y - 1.0), k.2.max(x + 1.0), k.3.max(y + 1.0));
                }
                // versi terkecil yang masih setajam kanvas
                let perlu = l.lebar * ppc;
                let t = g.tingkat.iter().rev().find(|t| t.w as f64 >= perlu).unwrap_or(&g.tingkat[0]);
                Lukisan { m, t, kotak: k }
            })
            .collect()
    }

    /// Tempel ke piksel [xa, xb) baris `yc` (4 kanal, tinta kanvas).
    pub fn baris(&self, row: &mut [u8], xa: usize, xb: usize, yc: f64) {
        if yc < self.kotak.1 || yc > self.kotak.3 {
            return;
        }
        let (a, b) = (xa.max(self.kotak.0.max(0.0) as usize), xb.min(self.kotak.2.max(0.0).ceil() as usize));
        for x in a..b {
            let (u, v) = self.m.apply(x as f64 + 0.5, yc);
            if !(-0.1..=1.1).contains(&u) || !(-0.1..=1.1).contains(&v) {
                continue;
            }
            let (w, al) = self.t.ambil(u, v);
            if al <= 0.002 {
                continue;
            }
            for (p, w) in row[x * 4..x * 4 + 4].iter_mut().zip(w) {
                *p = (*p as f32 * (1.0 - al) + w * al).round() as u8;
            }
        }
    }
}

/// Gambar logo untuk layar, dibuka di latar supaya halaman tidak tersendat.
#[derive(Default, Clone)]
pub struct Rak {
    isi: Arc<Mutex<HashMap<PathBuf, Option<Result<Arc<Gambar>, String>>>>>,
    selesai: Arc<AtomicU64>,
}

impl Rak {
    /// Bertambah tiap ada gambar yang selesai dibuka.
    pub fn nomor(&self) -> u64 {
        self.selesai.load(Ordering::SeqCst)
    }

    /// None = masih dibuka.
    pub fn ambil(&self, ctx: &eframe::egui::Context, p: &Path) -> Option<Result<Arc<Gambar>, String>> {
        let mut isi = self.isi.lock().unwrap();
        if let Some(g) = isi.get(p) {
            return g.clone();
        }
        isi.insert(p.to_path_buf(), None);
        let (rak, p, ctx) = (self.clone(), p.to_path_buf(), ctx.clone());
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| Gambar::buka(&p, None)).unwrap_or_else(|_| Err(anyhow::anyhow!("gambar rusak atau memori tidak cukup")));
            // layar cukup versi kecil
            let r = r.map(|mut g| {
                while g.tingkat.len() > 1 && g.tingkat[1].w.max(g.tingkat[1].h) >= 1200 {
                    g.tingkat.remove(0);
                }
                Arc::new(g)
            });
            rak.isi.lock().unwrap().insert(p, Some(r.map_err(|e| format!("{e:#}"))));
            rak.selesai.fetch_add(1, Ordering::SeqCst);
            ctx.request_repaint();
        });
        None
    }

    /// Yang sudah siap dilukis sekarang.
    pub fn siap(&self, ctx: &eframe::egui::Context, logo: &[Logo]) -> Vec<(Logo, Arc<Gambar>)> {
        logo.iter().filter_map(|l| Some((l.clone(), self.ambil(ctx, &l.berkas)?.ok()?))).collect()
    }
}

/// Logo untuk cetak. Satu saja tidak terbuka = ekspor berhenti, supaya tidak ada layout jadi tanpa logonya.
pub fn siap_cetak(logo: &[Logo], warna: &Warna) -> Result<Vec<(Logo, Arc<Gambar>)>> {
    let mut buka: HashMap<&Path, Arc<Gambar>> = HashMap::new();
    let mut hasil = Vec::new();
    for l in logo {
        let g = match buka.get(l.berkas.as_path()) {
            Some(g) => g.clone(),
            None => {
                let g = Arc::new(Gambar::buka(&l.berkas, Some(warna))?);
                buka.insert(&l.berkas, g.clone());
                g
            }
        };
        hasil.push((l.clone(), g));
    }
    Ok(hasil)
}

pub fn baca(p: &Path) -> Vec<Logo> {
    std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn simpan(p: &Path, logo: &[Logo]) {
    if logo.is_empty() {
        let _ = std::fs::remove_file(p);
    } else {
        let _ = std::fs::write(p, serde_json::to_string_pretty(logo).unwrap_or_default());
    }
}

#[cfg(test)]
mod rencana_logo {
    use super::*;

    #[test]
    fn tepi_logo_tidak_kena_warna_bening() {
        // kiri merah penuh, kanan bening yang di baliknya hijau
        let g = Gambar::dari(2, 1, vec![[255, 0, 0, 255], [0, 255, 0, 255]], vec![255, 0]);
        let (c, a) = g.tingkat[0].ambil(0.5, 0.5);
        assert!((a - 0.5).abs() < 0.01 && c[0] > 254.0 && c[1] < 1.0, "{c:?} {a}");
        assert_eq!(g.tingkat[0].ambil(1.6, 0.5).1, 0.0);
    }
}

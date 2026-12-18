//! Mesin mockup: ganti isi smart object PSD dengan motif, lalu gabungkan semua
//! layer (tekstur, bayangan, Levels) dengan rumus blend Photoshop.

use crate::psd::{Doc, Layer, Mask};
use anyhow::{Result, bail};
use std::collections::HashMap;
use std::path::Path;

type Px = [f32; 4];

struct Buf {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    d: Vec<Px>,
}

impl Buf {
    fn baru(x0: i32, y0: i32, w: i32, h: i32, isi: Px) -> Buf {
        Buf { x0, y0, w: w.max(0), h: h.max(0), d: vec![isi; (w.max(0) * h.max(0)) as usize] }
    }
}

enum Simpul {
    Layer(usize),
    Grup(usize, Vec<Simpul>),
}

/// Motif yang dipasang ke slot smart object.
pub struct Motif {
    pub rgb: Vec<u8>,
    pub w: usize,
    pub h: usize,
}

impl Motif {
    pub fn dari_file(p: &Path) -> Result<Motif> {
        let img = crate::layout::buka_gambar(p)?.to_rgb8();
        Ok(Motif { w: img.width() as usize, h: img.height() as usize, rgb: img.into_raw() })
    }
    fn kecilkan(&self, k: f64) -> Motif {
        let w = ((self.w as f64 * k).round() as u32).max(1);
        let h = ((self.h as f64 * k).round() as u32).max(1);
        let img = image::RgbImage::from_raw(self.w as u32, self.h as u32, self.rgb.clone()).unwrap();
        let r = image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle);
        Motif { w: w as usize, h: h as usize, rgb: r.into_raw() }
    }
    fn ambil(&self, x: f64, y: f64) -> [f32; 3] {
        // bilinear, tepi dijepit
        let x = (x - 0.5).clamp(0.0, (self.w - 1) as f64);
        let y = (y - 0.5).clamp(0.0, (self.h - 1) as f64);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(self.w - 1), (y0 + 1).min(self.h - 1));
        let (fx, fy) = ((x - x0 as f64) as f32, (y - y0 as f64) as f32);
        let p = |xx: usize, yy: usize, c: usize| self.rgb[(yy * self.w + xx) * 3 + c] as f32;
        let mut o = [0f32; 3];
        for (c, v) in o.iter_mut().enumerate() {
            let a = p(x0, y0, c) * (1.0 - fx) + p(x1, y0, c) * fx;
            let b = p(x0, y1, c) * (1.0 - fx) + p(x1, y1, c) * fx;
            *v = (a * (1.0 - fy) + b * fy) / 255.0;
        }
        o
    }
}

pub struct Hasil {
    pub w: u32,
    pub h: u32,
    pub rgb: Vec<u8>,
    pub peringatan: Vec<String>,
    pub slot: usize,
}

pub struct Mockup {
    doc: Doc,
    pohon: Vec<Simpul>,
    pub uid_motif: String,
    pub peringatan: Vec<String>,
}

impl Mockup {
    pub fn buka(jalur: &Path) -> Result<Mockup> {
        let doc = Doc::buka(jalur)?;
        // pohon grup (urutan file: bawah dulu; 3 = awal grup, 1/2 = kepala/penutup)
        let mut tumpuk: Vec<Vec<Simpul>> = vec![Vec::new()];
        for (i, ly) in doc.layers.iter().enumerate() {
            match ly.bagian {
                3 => tumpuk.push(Vec::new()),
                1 | 2 => {
                    let anak = tumpuk.pop().unwrap_or_default();
                    if tumpuk.is_empty() {
                        tumpuk.push(Vec::new());
                    }
                    tumpuk.last_mut().unwrap().push(Simpul::Grup(i, anak));
                }
                _ => tumpuk.last_mut().unwrap().push(Simpul::Layer(i)),
            }
        }
        while tumpuk.len() > 1 {
            let a = tumpuk.pop().unwrap();
            tumpuk.last_mut().unwrap().extend(a);
        }
        let pohon = tumpuk.pop().unwrap();
        // slot motif = smart object dengan isi yang paling banyak dipakai
        // seri -> pilih yang total luasnya terbesar (motif, bukan logo)
        let mut hitung: HashMap<String, (usize, f64)> = HashMap::new();
        for ly in doc.layers.iter().filter(|l| !l.sembunyi) {
            if let Some(s) = &ly.slot {
                let q = s.quad;
                let luas = 0.5 * ((q[0] * q[3] - q[2] * q[1]) + (q[2] * q[5] - q[4] * q[3]) + (q[4] * q[7] - q[6] * q[5]) + (q[6] * q[1] - q[0] * q[7])).abs();
                let e = hitung.entry(s.uid.clone()).or_default();
                e.0 += 1;
                e.1 += luas;
            }
        }
        let Some((uid_motif, _)) = hitung.into_iter().max_by(|a, b| a.1.0.cmp(&b.1.0).then(a.1.1.total_cmp(&b.1.1))) else {
            bail!("PSD ini tidak punya smart object untuk diganti motif");
        };
        let mut peringatan = Vec::new();
        for ly in doc.layers.iter().filter(|l| !l.sembunyi) {
            for k in &ly.tak_didukung {
                peringatan.push(format!("Layer \"{}\": penyesuaian {k} belum didukung, dilewati", ly.nama));
            }
            if ly.efek && ly.slot.as_ref().map(|s| s.uid != uid_motif).unwrap_or(true) && ly.kanal.iter().any(|k| k.len > 2) {
                // efek layer (bayangan dsb.) tidak digambar ulang; piksel layernya tetap dipakai
            }
            if let Some(s) = &ly.slot {
                if s.uid == uid_motif && s.warp {
                    peringatan.push(format!("Layer \"{}\": smart object memakai warp, hasil bisa sedikit beda", ly.nama));
                }
            }
            if !matches!(&ly.blend, b"norm" | b"mul " | b"scrn" | b"over" | b"hLit" | b"sLit" | b"dark" | b"lite" | b"lddg" | b"pass") {
                peringatan.push(format!("Layer \"{}\": mode blend {} dianggap Normal", ly.nama, String::from_utf8_lossy(&ly.blend)));
            }
        }
        Ok(Mockup { doc, pohon, uid_motif, peringatan })
    }

    pub fn ukuran(&self) -> (u32, u32) {
        (self.doc.w, self.doc.h)
    }

    pub fn jumlah_slot(&self) -> usize {
        self.doc.layers.iter().filter(|l| !l.sembunyi && l.slot.as_ref().is_some_and(|s| s.uid == self.uid_motif)).count()
    }

    pub fn render(&mut self, motif: Option<&Motif>) -> Result<Hasil> {
        let (w, h) = (self.doc.w as i32, self.doc.h as i32);
        let mut kanvas = Buf::baru(0, 0, w, h, [1.0, 1.0, 1.0, 1.0]);
        let pohon = std::mem::take(&mut self.pohon);
        let r = self.gambar(&pohon, &mut kanvas, motif);
        self.pohon = pohon;
        r?;
        let rgb = kanvas.d.iter().flat_map(|p| [0, 1, 2].map(|c| (p[c].clamp(0.0, 1.0) * 255.0 + 0.5) as u8)).collect();
        Ok(Hasil { w: self.doc.w, h: self.doc.h, rgb, peringatan: self.peringatan.clone(), slot: self.jumlah_slot() })
    }

    /// Selisih rata-rata (0..255) render tanpa ganti motif vs gabungan Photoshop.
    pub fn cek_mirip(&mut self) -> Result<Option<f32>> {
        let Some(ps) = self.doc.gabungan()? else { return Ok(None) };
        let h = self.render(None)?;
        let s: u64 = h.rgb.iter().zip(&ps).map(|(a, b)| (*a as i32 - *b as i32).unsigned_abs() as u64).sum();
        Ok(Some(s as f32 / ps.len() as f32))
    }

    fn gambar(&mut self, simpul: &[Simpul], dst: &mut Buf, motif: Option<&Motif>) -> Result<()> {
        let mut i = 0;
        while i < simpul.len() {
            let mut j = i + 1;
            let mut klip = Vec::new();
            while j < simpul.len() {
                match &simpul[j] {
                    Simpul::Layer(k) if self.doc.layers[*k].clip => {
                        klip.push(*k);
                        j += 1;
                    }
                    _ => break,
                }
            }
            match &simpul[i] {
                Simpul::Grup(g, anak) => {
                    let ly = self.doc.layers[*g].clone();
                    if !ly.sembunyi {
                        let op = ly.opasitas as f32 / 255.0;
                        let mk = self.mask(&ly)?;
                        if &ly.blend == b"pass" {
                            if op >= 1.0 && mk.is_none() {
                                self.gambar(anak, dst, motif)?;
                            } else {
                                let mut tmp = Buf { x0: dst.x0, y0: dst.y0, w: dst.w, h: dst.h, d: dst.d.clone() };
                                self.gambar(anak, &mut tmp, motif)?;
                                for (n, (a, b)) in dst.d.iter_mut().zip(&tmp.d).enumerate() {
                                    let (x, y) = (n as i32 % dst.w, n as i32 / dst.w);
                                    let f = op * mk.as_ref().map(|m| nilai_mask(m, x, y)).unwrap_or(1.0);
                                    for c in 0..4 {
                                        a[c] += (b[c] - a[c]) * f;
                                    }
                                }
                            }
                        } else {
                            let mut g = Buf::baru(0, 0, dst.w, dst.h, [0.0; 4]);
                            self.gambar(anak, &mut g, motif)?;
                            if let Some(m) = &mk {
                                terapkan_mask(&mut g, m);
                            }
                            komposit(dst, &g, &ly.blend, op);
                        }
                    }
                }
                Simpul::Layer(k) => {
                    let ly = self.doc.layers[*k].clone();
                    if !ly.sembunyi {
                        if ly.levels.is_some() || ly.terang_kontras.is_some() {
                            let mk = self.mask(&ly)?;
                            let op = ly.opasitas as f32 / 255.0;
                            atur_layer(dst, &ly, op, mk.as_ref());
                        } else if let Some(mut src) = self.sumber(*k, motif)? {
                            for &c in &klip {
                                let cl = self.doc.layers[c].clone();
                                if cl.sembunyi {
                                    continue;
                                }
                                let op = cl.opasitas as f32 / 255.0;
                                if cl.levels.is_some() || cl.terang_kontras.is_some() {
                                    let mk = self.mask(&cl)?;
                                    atur_layer(&mut src, &cl, op, mk.as_ref());
                                } else if let Some(cs) = self.sumber(c, None)? {
                                    let alfa: Vec<f32> = src.d.iter().map(|p| p[3]).collect();
                                    src.d.iter_mut().for_each(|p| p[3] = 1.0);
                                    komposit(&mut src, &cs, &cl.blend, op * cl.isi as f32 / 255.0);
                                    src.d.iter_mut().zip(alfa).for_each(|(p, a)| p[3] = a);
                                }
                            }
                            if let Some(bs) = &ly.bayangan {
                                let sudut = bs.sudut.unwrap_or(self.doc.sudut_global);
                                let sh = buat_bayangan(&src, bs, sudut, (self.doc.w as i32, self.doc.h as i32));
                                komposit(dst, &sh, &bs.blend, bs.opasitas * ly.opasitas as f32 / 255.0);
                            }
                            let op = ly.opasitas as f32 / 255.0 * ly.isi as f32 / 255.0;
                            komposit(dst, &src, &ly.blend, op);
                        }
                    }
                }
            }
            i = j;
        }
        Ok(())
    }

    fn mask(&self, ly: &Layer) -> Result<Option<(Mask, Vec<u8>)>> {
        let Some(m) = &ly.mask else { return Ok(None) };
        if m.mati {
            return Ok(None);
        }
        let Some(k) = ly.kanal.iter().find(|k| k.id == -2) else {
            return Ok(Some((m.clone(), Vec::new())));
        };
        let d = self.doc.kanal(k, m.kotak.w(), m.kotak.h())?.unwrap_or_default();
        Ok(Some((m.clone(), d)))
    }

    /// Piksel layer (RGBA, sudah dikali mask) dalam kotaknya sendiri.
    fn sumber(&self, idx: usize, motif: Option<&Motif>) -> Result<Option<Buf>> {
        let ly = self.doc.layers[idx].clone();
        let ganti = motif.is_some() && ly.slot.as_ref().is_some_and(|s| s.uid == self.uid_motif);
        let (cw, ch) = (self.doc.w as i32, self.doc.h as i32);
        let mk = self.mask(&ly)?;
        // daerah kerja
        let (mut x0, mut y0, mut x1, mut y1) = if ganti {
            let q = ly.slot.as_ref().unwrap().quad;
            let xs = [q[0], q[2], q[4], q[6]];
            let ys = [q[1], q[3], q[5], q[7]];
            (
                xs.iter().cloned().fold(f64::MAX, f64::min).floor() as i32,
                ys.iter().cloned().fold(f64::MAX, f64::min).floor() as i32,
                xs.iter().cloned().fold(f64::MIN, f64::max).ceil() as i32,
                ys.iter().cloned().fold(f64::MIN, f64::max).ceil() as i32,
            )
        } else if ly.warna.is_some() {
            (0, 0, cw, ch)
        } else {
            (ly.kotak.left, ly.kotak.top, ly.kotak.right, ly.kotak.bottom)
        };
        if let Some((m, _)) = &mk {
            if m.bawaan == 0 {
                x0 = x0.max(m.kotak.left);
                y0 = y0.max(m.kotak.top);
                x1 = x1.min(m.kotak.right);
                y1 = y1.min(m.kotak.bottom);
            }
        }
        x0 = x0.max(0);
        y0 = y0.max(0);
        x1 = x1.min(cw);
        y1 = y1.min(ch);
        if x1 <= x0 || y1 <= y0 {
            return Ok(None);
        }
        let mut b = Buf::baru(x0, y0, x1 - x0, y1 - y0, [0.0; 4]);
        if ganti {
            let s = ly.slot.as_ref().unwrap();
            isi_slot(&mut b, motif.unwrap(), s.quad, s.ukuran);
        } else if let Some(c) = ly.warna {
            b.d.iter_mut().for_each(|p| *p = [c[0], c[1], c[2], 1.0]);
        } else {
            let (lw, lh) = (ly.kotak.w(), ly.kotak.h());
            let mut ch_: [Option<Vec<u8>>; 4] = [None, None, None, None];
            for k in &ly.kanal {
                let slot = match k.id {
                    0 => 0,
                    1 => 1,
                    2 => 2,
                    -1 => 3,
                    _ => continue,
                };
                ch_[slot] = self.doc.kanal(k, lw, lh)?;
            }
            if ch_[0].is_none() {
                    return Ok(None);
            }
            for y in y0..y1 {
                for x in x0..x1 {
                    let si = ((y - ly.kotak.top) * lw + (x - ly.kotak.left)) as usize;
                    let p = &mut b.d[((y - y0) * b.w + (x - x0)) as usize];
                    for c in 0..3 {
                        p[c] = ch_[c].as_ref().map(|v| v.get(si).copied().unwrap_or(0) as f32 / 255.0).unwrap_or(0.0);
                    }
                    p[3] = ch_[3].as_ref().map(|v| v.get(si).copied().unwrap_or(0) as f32 / 255.0).unwrap_or(1.0);
                }
            }
        }
        if let Some(m) = &mk {
            terapkan_mask(&mut b, m);
        }
        Ok(Some(b))
    }
}

fn nilai_mask(m: &(Mask, Vec<u8>), x: i32, y: i32) -> f32 {
    let (mk, d) = m;
    let k = &mk.kotak;
    if d.is_empty() || x < k.left || x >= k.right || y < k.top || y >= k.bottom {
        return mk.bawaan as f32 / 255.0;
    }
    d.get(((y - k.top) * k.w() + (x - k.left)) as usize).copied().unwrap_or(mk.bawaan) as f32 / 255.0
}

fn terapkan_mask(b: &mut Buf, m: &(Mask, Vec<u8>)) {
    for y in 0..b.h {
        for x in 0..b.w {
            b.d[(y * b.w + x) as usize][3] *= nilai_mask(m, b.x0 + x, b.y0 + y);
        }
    }
}

fn blend(mode: &[u8; 4], b: f32, s: f32) -> f32 {
    match mode {
        b"mul " => b * s,
        b"scrn" => 1.0 - (1.0 - b) * (1.0 - s),
        b"over" => {
            if b <= 0.5 { 2.0 * b * s } else { 1.0 - 2.0 * (1.0 - b) * (1.0 - s) }
        }
        b"hLit" => {
            if s <= 0.5 { 2.0 * b * s } else { 1.0 - 2.0 * (1.0 - b) * (1.0 - s) }
        }
        b"sLit" => {
            if s <= 0.5 {
                b - (1.0 - 2.0 * s) * b * (1.0 - b)
            } else {
                let d = if b <= 0.25 { ((16.0 * b - 12.0) * b + 4.0) * b } else { b.sqrt() };
                b + (2.0 * s - 1.0) * (d - b)
            }
        }
        b"dark" => b.min(s),
        b"lite" => b.max(s),
        b"lddg" => (b + s).min(1.0),
        _ => s,
    }
}

/// Tempel src ke dst (alpha lurus, rumus W3C) di daerah src.
fn komposit(dst: &mut Buf, src: &Buf, mode: &[u8; 4], op: f32) {
    let x0 = src.x0.max(dst.x0);
    let y0 = src.y0.max(dst.y0);
    let x1 = (src.x0 + src.w).min(dst.x0 + dst.w);
    let y1 = (src.y0 + src.h).min(dst.y0 + dst.h);
    for y in y0..y1 {
        for x in x0..x1 {
            let s = src.d[((y - src.y0) * src.w + (x - src.x0)) as usize];
            let as_ = s[3] * op;
            if as_ <= 0.0 {
                continue;
            }
            let b = &mut dst.d[((y - dst.y0) * dst.w + (x - dst.x0)) as usize];
            let ab = b[3];
            let ao = as_ + ab * (1.0 - as_);
            for c in 0..3 {
                let cs = (1.0 - ab) * s[c] + ab * blend(mode, b[c], s[c]);
                b[c] = (as_ * cs + ab * (1.0 - as_) * b[c]) / ao.max(1e-6);
            }
            b[3] = ao;
        }
    }
}

fn levels_satu(x: f32, r: &[u16; 5]) -> f32 {
    let [lo, hi, olo, ohi, g] = *r;
    if (lo, hi, olo, ohi, g) == (0, 255, 0, 255, 100) {
        return x;
    }
    let mut v = ((x * 255.0 - lo as f32) / (hi as f32 - lo as f32).max(1.0)).clamp(0.0, 1.0);
    v = v.powf(100.0 / g.max(1) as f32);
    (olo as f32 + v * (ohi as f32 - olo as f32)) / 255.0
}

/// Adjustment layer (Levels / Brightness-Contrast) diterapkan ke b.
fn atur_layer(b: &mut Buf, ly: &Layer, op: f32, mk: Option<&(Mask, Vec<u8>)>) {
    let mut tabel = [[0f32; 256]; 3];
    if let Some(lv) = &ly.levels {
        for c in 0..3 {
            for i in 0..256 {
                tabel[c][i] = levels_satu(levels_satu(i as f32 / 255.0, &lv[0]), &lv[c + 1]);
            }
        }
    } else if let Some((tr, kn, lama)) = ly.terang_kontras {
        for i in 0..256 {
            let mut v = i as f32 / 255.0;
            if lama {
                v += tr / 255.0;
                let f = if kn >= 0.0 { 100.0 / (100.0 - kn.min(99.0)) } else { (100.0 + kn) / 100.0 };
                v = (v - 0.5) * f + 0.5;
            } else {
                // kurva modern: ujung hitam & putih tetap
                v = v.powf(2f32.powf(-tr / 150.0));
                let f = 1.0 + kn / 100.0;
                v = (v - 0.5) * f + 0.5;
            }
            let v = v.clamp(0.0, 1.0);
            for t in tabel.iter_mut() {
                t[i] = v;
            }
        }
    } else {
        return;
    }
    sesuaikan(b, &tabel, op, mk);
}

fn sesuaikan(b: &mut Buf, tabel: &[[f32; 256]; 3], op: f32, mk: Option<&(Mask, Vec<u8>)>) {
    for y in 0..b.h {
        for x in 0..b.w {
            let f = op * mk.map(|m| nilai_mask(m, b.x0 + x, b.y0 + y)).unwrap_or(1.0);
            if f <= 0.0 {
                continue;
            }
            let p = &mut b.d[(y * b.w + x) as usize];
            for c in 0..3 {
                let t = p[c].clamp(0.0, 1.0) * 255.0;
                let i0 = t.floor() as usize;
                let i1 = (i0 + 1).min(255);
                let fr = t - i0 as f32;
                let v = tabel[c][i0] * (1.0 - fr) + tabel[c][i1] * fr;
                p[c] += (v - p[c]) * f;
            }
        }
    }
}

/// Drop Shadow Photoshop: alpha layer digeser menjauhi cahaya, diperlebar (spread), lalu diburamkan (size).
fn buat_bayangan(src: &Buf, bs: &crate::psd::Bayangan, sudut: f64, kanvas: (i32, i32)) -> Buf {
    let r = bs.ukuran.max(0.0);
    let pad = r.ceil() as i32 + 2;
    let a = sudut.to_radians();
    let (dx, dy) = ((-a.cos() * bs.jarak).round() as i32, (a.sin() * bs.jarak).round() as i32);
    let (x0, y0) = ((src.x0 + dx - pad).max(0), (src.y0 + dy - pad).max(0));
    let (x1, y1) = ((src.x0 + dx + src.w + pad).min(kanvas.0), (src.y0 + dy + src.h + pad).min(kanvas.1));
    let mut b = Buf::baru(x0, y0, (x1 - x0).max(0), (y1 - y0).max(0), [bs.warna[0], bs.warna[1], bs.warna[2], 0.0]);
    if b.w == 0 || b.h == 0 {
        return b;
    }
    let (w, h) = (b.w as usize, b.h as usize);
    let mut al = vec![0f32; w * h];
    for y in 0..src.h {
        for x in 0..src.w {
            let (tx, ty) = (src.x0 + x + dx - x0, src.y0 + y + dy - y0);
            if tx >= 0 && ty >= 0 && (tx as usize) < w && (ty as usize) < h {
                al[ty as usize * w + tx as usize] = src.d[(y * src.w + x) as usize][3];
            }
        }
    }
    // size dibagi: bagian spread (diperlebar) dan sisanya blur
    let sebar = (bs.sebar / 100.0).clamp(0.0, 1.0);
    let rb = r * (1.0 - sebar);
    let rs = (r * sebar).round() as i32;
    if rs > 0 {
        al = lebarkan(&al, w, h, rs);
    }
    // blur ~gaussian: 3x box blur
    let kotak = ((rb / 3.0).round() as i32).max(0);
    if kotak > 0 {
        for _ in 0..3 {
            al = blur_kotak(&al, w, h, kotak);
        }
    }
    for (p, a) in b.d.iter_mut().zip(al) {
        p[3] = a;
    }
    b
}

fn blur_kotak(a: &[f32], w: usize, h: usize, r: i32) -> Vec<f32> {
    let mut t = vec![0f32; w * h];
    let n = (2 * r + 1) as f32;
    for y in 0..h {
        let row = &a[y * w..(y + 1) * w];
        let mut s = 0f32;
        for i in -r..=r {
            s += row[i.clamp(0, w as i32 - 1) as usize];
        }
        for x in 0..w {
            t[y * w + x] = s / n;
            let keluar = (x as i32 - r).clamp(0, w as i32 - 1) as usize;
            let masuk = (x as i32 + r + 1).clamp(0, w as i32 - 1) as usize;
            s += row[masuk] - row[keluar];
        }
    }
    let mut o = vec![0f32; w * h];
    for x in 0..w {
        let mut s = 0f32;
        for i in -r..=r {
            s += t[i.clamp(0, h as i32 - 1) as usize * w + x];
        }
        for y in 0..h {
            o[y * w + x] = s / n;
            let keluar = (y as i32 - r).clamp(0, h as i32 - 1) as usize;
            let masuk = (y as i32 + r + 1).clamp(0, h as i32 - 1) as usize;
            s += t[masuk * w + x] - t[keluar * w + x];
        }
    }
    o
}

/// perlebar alpha (maksimum di jendela kotak) untuk Spread
fn lebarkan(a: &[f32], w: usize, h: usize, r: i32) -> Vec<f32> {
    let mut t = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut m = 0f32;
            for i in (x as i32 - r).max(0)..=(x as i32 + r).min(w as i32 - 1) {
                m = m.max(a[y * w + i as usize]);
            }
            t[y * w + x] = m;
        }
    }
    let mut o = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut m = 0f32;
            for j in (y as i32 - r).max(0)..=(y as i32 + r).min(h as i32 - 1) {
                m = m.max(t[j as usize * w + x]);
            }
            o[y * w + x] = m;
        }
    }
    o
}

/// Homografi 3x3 yang memetakan 4 titik `dari` ke `ke`.
fn homografi(dari: &[(f64, f64); 4], ke: &[(f64, f64); 4]) -> [f64; 9] {
    let mut a = [[0f64; 9]; 8];
    for i in 0..4 {
        let ((x, y), (u, v)) = (dari[i], ke[i]);
        a[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        a[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }
    // eliminasi Gauss dengan pivot
    for c in 0..8 {
        let p = (c..8).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs())).unwrap();
        a.swap(c, p);
        let d = a[c][c];
        if d.abs() < 1e-12 {
            continue;
        }
        for k in c..9 {
            a[c][k] /= d;
        }
        for r in 0..8 {
            if r != c {
                let f = a[r][c];
                for k in c..9 {
                    a[r][k] -= f * a[c][k];
                }
            }
        }
    }
    let mut h = [0f64; 9];
    for i in 0..8 {
        h[i] = a[i][8];
    }
    h[8] = 1.0;
    h
}

/// Isi daerah slot: motif dipasang "cover" ke kanvas smart object, lalu ke quad.
fn isi_slot(b: &mut Buf, motif: &Motif, quad: [f64; 8], ukuran: (f64, f64)) {
    let (sw, sh) = ukuran;
    let (mw, mh) = (motif.w as f64, motif.h as f64);
    let skala = (sw / mw).max(sh / mh);
    let (crop_w, crop_h) = (sw / skala, sh / skala);
    let (cx, cy) = ((mw - crop_w) / 2.0, (mh - crop_h) / 2.0);
    let q = [(quad[0], quad[1]), (quad[2], quad[3]), (quad[4], quad[5]), (quad[6], quad[7])];
    // perkecil dulu kalau slot jauh lebih kecil dari motif (hindari bergerigi)
    let panjang = |a: (f64, f64), b: (f64, f64)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    let k = (panjang(q[0], q[1]).max(panjang(q[3], q[2])) / crop_w).max(panjang(q[0], q[3]).max(panjang(q[1], q[2])) / crop_h);
    let kecil;
    let (m, f) = if k < 0.66 {
        kecil = motif.kecilkan(k);
        (&kecil, kecil.w as f64 / mw)
    } else {
        (motif, 1.0)
    };
    let ke = [
        (cx * f, cy * f),
        ((cx + crop_w) * f, cy * f),
        ((cx + crop_w) * f, (cy + crop_h) * f),
        (cx * f, (cy + crop_h) * f),
    ];
    let h = homografi(&q, &ke);
    for y in 0..b.h {
        for x in 0..b.w {
            let (px, py) = ((b.x0 + x) as f64 + 0.5, (b.y0 + y) as f64 + 0.5);
            let w = h[6] * px + h[7] * py + h[8];
            let u = (h[0] * px + h[1] * py + h[2]) / w;
            let v = (h[3] * px + h[4] * py + h[5]) / w;
            // di luar quad = transparan (dengan sedikit toleransi tepi)
            let (u0, v0, u1, v1) = (ke[0].0, ke[0].1, ke[2].0, ke[2].1);
            if u < u0 - 0.5 || u > u1 + 0.5 || v < v0 - 0.5 || v > v1 + 0.5 {
                continue;
            }
            let c = m.ambil(u, v);
            b.d[(y * b.w + x) as usize] = [c[0], c[1], c[2], 1.0];
        }
    }
}

/// Buat satu mockup dan simpan JPG.
pub fn buat(psd: &Path, motif: &Motif, keluar: &Path) -> Result<Hasil> {
    let mut m = Mockup::buka(psd)?;
    let h = m.render(Some(motif))?;
    simpan_jpg(&h, keluar)?;
    Ok(h)
}

pub fn simpan_jpg(h: &Hasil, keluar: &Path) -> Result<()> {
    if let Some(p) = keluar.parent() {
        std::fs::create_dir_all(p)?;
    }
    let f = std::io::BufWriter::new(std::fs::File::create(keluar)?);
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(f, 92);
    enc.encode(&h.rgb, h.w, h.h, image::ExtendedColorType::Rgb8)?;
    Ok(())
}

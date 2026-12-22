//! Mesin mockup: ganti isi smart object PSD dengan motif, lalu gabungkan semua
//! layer (tekstur, bayangan, Levels) dengan rumus blend Photoshop.

use crate::psd::{Doc, Layer, Mask};
use anyhow::{Result, bail};
use std::collections::HashMap;
use std::path::Path;

type Px = [f32; 4];

struct Jejak(usize, String, std::time::Instant);
impl Drop for Jejak {
    fn drop(&mut self) {
        let d = self.2.elapsed().as_secs_f32();
        if d > 0.05 && std::env::var("IVY_PROFIL").is_ok() {
            eprintln!("  layer {} {:?} {:.2} dtk", self.0, self.1, d);
        }
    }
}

#[derive(Clone)]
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

const MAKS_MOTIF: u32 = 3000;

/// Motif yang dipasang ke slot smart object.
pub struct Motif {
    pub rgb: Vec<u8>,
    pub w: usize,
    pub h: usize,
}

impl Motif {
    pub fn dari_file(p: &Path) -> Result<Motif> {
        let img = crate::layout::buka_gambar(p)?;
        // mockup paling besar beberapa ribu px: motif raksasa diperkecil sekali di awal supaya cepat
        let img = if img.width().max(img.height()) > MAKS_MOTIF { img.resize(MAKS_MOTIF, MAKS_MOTIF, image::imageops::FilterType::Triangle) } else { img };
        let img = img.to_rgb8();
        Ok(Motif { w: img.width() as usize, h: img.height() as usize, rgb: img.into_raw() })
    }

    /// Motif dari piksel RGB (mis. mentahan yang sudah terbuka), diperkecil bila terlalu besar.
    pub fn dari_rgb(rgb: &[u8], w: usize, h: usize) -> Motif {
        let m = Motif { rgb: rgb.to_vec(), w, h };
        let k = MAKS_MOTIF as f64 / w.max(h) as f64;
        if k < 1.0 { m.kecilkan(k) } else { m }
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

/// Posisi motif di dalam smart object: geser (pecahan lebar/tinggi slot) dan skala (1 = pas menutup).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Penempatan {
    pub dx: f64,
    pub dy: f64,
    pub skala: f64,
}

impl Default for Penempatan {
    fn default() -> Self {
        Penempatan { dx: 0.0, dy: 0.0, skala: 1.0 }
    }
}

/// isi tiap smart object: uid -> (motif, penempatan)
pub type Isi<'a> = HashMap<String, (&'a Motif, Penempatan)>;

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
    /// geser tambahan per layer smart object (bagian: badan, lengan, kerah…)
    pub geser_layer: HashMap<usize, Penempatan>,
    /// warna polos per layer smart object (bagian diblok satu warna, motif tidak dipakai)
    pub warna_layer: HashMap<usize, [u8; 3]>,
    /// piksel layer biasa (bukan motif) & mask yang sudah dibaca, supaya render ulang cepat
    simpan_sumber: std::cell::RefCell<HashMap<usize, Option<Buf>>>,
    simpan_mask: std::cell::RefCell<HashMap<usize, Option<(Mask, Vec<u8>)>>>,
    simpan_kecil: SimpanKecil,
    /// koreksi latar dari gambar jadi Photoshop, dihitung sekali per susunan slot
    latar: Option<(Vec<String>, Option<Latar>)>,
    /// smart object latar/background (bukan tempat motif)
    uid_latar: std::collections::HashSet<String>,
}

/// Selisih gambar jadi Photoshop dengan render Ivy (motif asli) di luar area motif, per kanal RGB.
/// Ditambahkan ke hasil supaya background, bayangan lantai, properti dsb. sama persis dengan Photoshop
/// walaupun PSD memakai layer yang belum didukung (gradasi, pattern, ...).
struct Latar {
    selisih: Vec<i16>,
}

/// Smart object yang menutupi seluruh kanvas tanpa mask/klip = foto latar, bukan tempat motif.
fn cari_uid_latar(doc: &Doc) -> std::collections::HashSet<String> {
    let luas_kanvas = doc.w as f64 * doc.h as f64;
    let mut induk: Vec<bool> = Vec::new();
    let mut latar = std::collections::HashSet::new();
    let mut lain: HashMap<String, f64> = HashMap::new();
    for ly in doc.layers.iter().rev() {
        match ly.bagian {
            1 | 2 => {
                induk.push(ly.mask.as_ref().is_some_and(|m| !m.mati) || ly.clip);
                continue;
            }
            3 => {
                induk.pop();
                continue;
            }
            _ => {}
        }
        let (false, Some(s)) = (ly.sembunyi, &ly.slot) else { continue };
        let xs = [s.quad[0], s.quad[2], s.quad[4], s.quad[6]];
        let ys = [s.quad[1], s.quad[3], s.quad[5], s.quad[7]];
        let rentang = |v: &[f64; 4], maks: f64| (v.iter().cloned().fold(f64::MIN, f64::max).min(maks) - v.iter().cloned().fold(f64::MAX, f64::min).max(0.0)).max(0.0);
        let luas = rentang(&xs, doc.w as f64) * rentang(&ys, doc.h as f64) / luas_kanvas;
        let bebas = !ly.clip && !ly.mask.as_ref().is_some_and(|m| !m.mati) && !induk.iter().any(|x| *x);
        if luas > 0.95 && bebas && &ly.blend == b"norm" {
            latar.insert(s.uid.clone());
        } else {
            let e = lain.entry(s.uid.clone()).or_default();
            *e = e.max(luas);
        }
    }
    latar.retain(|u| !lain.contains_key(u));
    // hanya kalau ada smart object lain yang cukup besar untuk jadi tempat motif
    if lain.values().any(|l| *l > 0.1) { latar } else { Default::default() }
}

/// Satu bagian baju di mockup (gabungan layer smart object yang areanya sama), dikenali dari bentuk & letaknya.
#[derive(Clone, Debug)]
pub struct Bagian {
    pub nama: String,
    pub layer: Vec<usize>,
    /// 0 = motif depan, 1 = motif belakang
    pub motif: usize,
    /// kotak area terlihat (px PSD)
    pub kotak: [f64; 4],
    /// lebar & tinggi kanvas smart object di halaman (px PSD), untuk mengubah geseran layar jadi pecahan
    pub ukuran_slot: (f64, f64),
    peta: Vec<bool>,
    pw: usize,
    ph: usize,
    langkah: f64,
    pub luas: f64,
}

impl Bagian {
    pub fn kena(&self, x: f64, y: f64) -> bool {
        let (i, j) = ((x / self.langkah) as i64, (y / self.langkah) as i64);
        i >= 0 && j >= 0 && (i as usize) < self.pw && (j as usize) < self.ph && self.peta[j as usize * self.pw + i as usize]
    }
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
        let uid_latar = cari_uid_latar(&doc);
        let mut hitung: HashMap<String, (usize, f64)> = HashMap::new();
        for ly in doc.layers.iter().filter(|l| !l.sembunyi) {
            if let Some(s) = ly.slot.as_ref().filter(|s| !uid_latar.contains(&s.uid)) {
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
        Ok(Mockup { doc, pohon, uid_motif, peringatan, geser_layer: HashMap::new(), warna_layer: HashMap::new(), simpan_sumber: Default::default(), simpan_mask: Default::default(), simpan_kecil: Default::default(), latar: None, uid_latar })
    }

    /// Layer smart object yang bisa diganti motif: (indeks layer, nama, kotak x0 y0 x1 y1).
    pub fn daftar_bagian(&self) -> Vec<(usize, String, [f64; 4])> {
        self.doc
            .layers
            .iter()
            .enumerate()
            .filter(|(_, l)| !l.sembunyi)
            .filter_map(|(i, l)| {
                let q = l.slot.as_ref()?.quad;
                let xs = [q[0], q[2], q[4], q[6]];
                let ys = [q[1], q[3], q[5], q[7]];
                let k = [
                    xs.iter().cloned().fold(f64::MAX, f64::min),
                    ys.iter().cloned().fold(f64::MAX, f64::min),
                    xs.iter().cloned().fold(f64::MIN, f64::max),
                    ys.iter().cloned().fold(f64::MIN, f64::max),
                ];
                Some((i, l.nama.clone(), k))
            })
            .collect()
    }

    /// Bagian-bagian baju untuk satu sisi, dikenali dari bentuk area terlihat (mask x quad), bukan nama layer.
    pub fn bagian(&self, sisi: Sisi) -> Result<Vec<Bagian>> {
        let (cw, ch) = (self.doc.w as f64, self.doc.h as f64);
        let langkah = (cw.max(ch) / 256.0).max(1.0);
        let (pw, ph) = ((cw / langkah).ceil() as usize, (ch / langkah).ceil() as usize);
        // uid -> motif
        let gab = if sisi == Sisi::Gabungan { self.slot_gabungan() } else { None };
        let motif_uid = |uid: &str| -> Option<usize> {
            match (&gab, sisi) {
                (Some((ki, ka, _)), _) => {
                    if uid == ki {
                        Some(0)
                    } else if uid == ka {
                        Some(1)
                    } else {
                        None
                    }
                }
                (None, Sisi::Belakang) => (uid == self.uid_motif).then_some(1),
                _ => (uid == self.uid_motif).then_some(0),
            }
        };
        struct Calon {
            layer: Vec<usize>,
            motif: usize,
            peta: Vec<bool>,
            luas: usize,
            ukuran_slot: (f64, f64),
        }
        let mut calon: Vec<Calon> = Vec::new();
        for (i, ly) in self.doc.layers.iter().enumerate() {
            if ly.sembunyi {
                continue;
            }
            let Some(s) = &ly.slot else { continue };
            let Some(motif) = motif_uid(&s.uid) else { continue };
            let q = s.quad;
            let mk = self.mask(ly)?;
            let di_quad = |x: f64, y: f64| {
                let mut tanda = 0i32;
                for k in 0..4 {
                    let (ax, ay, bx, by) = (q[2 * k], q[2 * k + 1], q[(2 * k + 2) % 8], q[(2 * k + 3) % 8]);
                    let c = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
                    tanda += if c >= 0.0 { 1 } else { -1 };
                }
                tanda.abs() == 4
            };
            let mut peta = vec![false; pw * ph];
            let mut luas = 0;
            for j in 0..ph {
                for ii in 0..pw {
                    let (x, y) = ((ii as f64 + 0.5) * langkah, (j as f64 + 0.5) * langkah);
                    let m = mk.as_ref().map(|m| nilai_mask(m, x as i32, y as i32)).unwrap_or(1.0);
                    if m >= 0.5 && di_quad(x, y) {
                        peta[j * pw + ii] = true;
                        luas += 1;
                    }
                }
            }
            if luas < 20 {
                continue;
            }
            let ukuran_slot = (
                ((q[2] - q[0]).hypot(q[3] - q[1])).max(1.0),
                ((q[6] - q[0]).hypot(q[7] - q[1])).max(1.0),
            );
            // layer dengan area hampir sama = satu bagian
            let sama = calon.iter_mut().find(|c| {
                c.motif == motif && {
                    let (mut a, mut b) = (0usize, 0usize);
                    for (u, v) in c.peta.iter().zip(&peta) {
                        a += (*u && *v) as usize;
                        b += (*u || *v) as usize;
                    }
                    a as f64 / b.max(1) as f64 > 0.6
                }
            });
            match sama {
                Some(c) => {
                    c.layer.push(i);
                    for (u, v) in c.peta.iter_mut().zip(&peta) {
                        *u |= *v;
                    }
                }
                None => calon.push(Calon { layer: vec![i], motif, peta, luas, ukuran_slot }),
            }
        }
        let kotak_peta = |p: &[bool]| {
            let mut k = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
            for (n, v) in p.iter().enumerate() {
                if *v {
                    let (x, y) = ((n % pw) as f64 * langkah, (n / pw) as f64 * langkah);
                    k = [k[0].min(x), k[1].min(y), k[2].max(x + langkah), k[3].max(y + langkah)];
                }
            }
            k
        };
        let mut hasil: Vec<Bagian> = calon
            .into_iter()
            .map(|c| Bagian {
                nama: String::new(),
                kotak: kotak_peta(&c.peta),
                layer: c.layer,
                motif: c.motif,
                ukuran_slot: c.ukuran_slot,
                luas: c.luas as f64,
                peta: c.peta,
                pw,
                ph,
                langkah,
            })
            .collect();
        // beri nama dari ukuran & letak (bukan nama layer), per motif, lalu satukan yang namanya sama
        let mut akhir_list: Vec<Bagian> = Vec::new();
        for mi in 0..2 {
            let idx: Vec<usize> = (0..hasil.len()).filter(|&i| hasil[i].motif == mi).collect();
            if idx.is_empty() {
                continue;
            }
            let belakang = mi == 1;
            let akhiran = match (sisi, mi) {
                (Sisi::Gabungan, 0) => " (depan)",
                (Sisi::Gabungan, _) => " (belakang)",
                _ => "",
            };
            // kotak seluruh baju
            let mut u = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
            for &i in &idx {
                let k = hasil[i].kotak;
                u = [u[0].min(k[0]), u[1].min(k[1]), u[2].max(k[2]), u[3].max(k[3])];
            }
            let (uw, uh, ucx) = (u[2] - u[0], u[3] - u[1], (u[0] + u[2]) / 2.0);
            let terbesar = idx.iter().cloned().max_by(|&a, &b| hasil[a].luas.total_cmp(&hasil[b].luas)).unwrap();
            let kt = hasil[terbesar].kotak;
            // layer dasar yang menutupi seluruh baju (ada potongan lain yang cukup besar di dalamnya)
            let dasar = (kt[2] - kt[0]) >= 0.9 * uw
                && (kt[3] - kt[1]) >= 0.9 * uh
                && idx.iter().any(|&i| i != terbesar && hasil[i].luas > 0.2 * hasil[terbesar].luas);
            let acuan_luas = if dasar {
                idx.iter().filter(|&&i| i != terbesar).map(|&i| hasil[i].luas).fold(0.0, f64::max)
            } else {
                hasil[terbesar].luas
            };
            let mut nama_dari: Vec<(usize, String)> = Vec::new();
            let mut lain = 0;
            for &i in &idx {
                let k = hasil[i].kotak;
                let (cx, cy, w, h) = ((k[0] + k[2]) / 2.0, (k[1] + k[3]) / 2.0, k[2] - k[0], k[3] - k[1]);
                let kiri_gambar = cx < ucx;
                let n = if dasar && i == terbesar {
                    "Seluruh baju".to_string()
                } else if hasil[i].luas >= 0.35 * acuan_luas && (cx - ucx).abs() < 0.3 * uw {
                    if belakang {
                        "Badan".into()
                    } else if (cx - ucx).abs() < 0.08 * uw && w > 0.6 * uw {
                        "Badan depan".into()
                    } else if kiri_gambar {
                        // di mockup depan, sisi kiri gambar = sisi kanan pemakai
                        "Depan kanan".into()
                    } else {
                        "Depan kiri".into()
                    }
                } else if (cx - ucx).abs() > 0.3 * uw {
                    if kiri_gambar != belakang { "Lengan kanan".into() } else { "Lengan kiri".into() }
                } else if cy < u[1] + 0.35 * uh {
                    "Kerah".into()
                } else if cy > u[1] + 0.85 * uh && h < 0.1 * uh {
                    "Kelim bawah".into()
                } else {
                    lain += 1;
                    format!("Bagian {lain}")
                };
                nama_dari.push((i, format!("{n}{akhiran}")));
            }
            // satukan bagian bernama sama
            for (i, n) in nama_dari {
                let b = &hasil[i];
                match akhir_list.iter_mut().find(|x| x.nama == n) {
                    Some(x) => {
                        x.layer.extend(&b.layer);
                        for (p, q) in x.peta.iter_mut().zip(&b.peta) {
                            *p |= *q;
                        }
                        x.kotak = [x.kotak[0].min(b.kotak[0]), x.kotak[1].min(b.kotak[1]), x.kotak[2].max(b.kotak[2]), x.kotak[3].max(b.kotak[3])];
                        x.luas += b.luas;
                        if b.ukuran_slot.0 * b.ukuran_slot.1 > x.ukuran_slot.0 * x.ukuran_slot.1 {
                            x.ukuran_slot = b.ukuran_slot;
                        }
                    }
                    None => {
                        let mut b = b.clone();
                        b.nama = n;
                        akhir_list.push(b);
                    }
                }
            }
        }
        let mut hasil = akhir_list;
        // bagian kecil dulu supaya klik di kerah tidak tertangkap badan
        hasil.sort_by(|a, b| a.motif.cmp(&b.motif).then(b.luas.total_cmp(&a.luas)));
        Ok(hasil)
    }

    /// gabungan bawaan Photoshop (RGB), kalau ada
    pub fn gabungan_ps(&self) -> Result<Option<Vec<u8>>> {
        self.doc.gabungan()
    }

    pub fn ukuran(&self) -> (u32, u32) {
        (self.doc.w, self.doc.h)
    }

    pub fn jumlah_slot(&self) -> usize {
        self.doc.layers.iter().filter(|l| !l.sembunyi && l.slot.as_ref().is_some_and(|s| s.uid == self.uid_motif)).count()
    }

    pub fn render(&mut self, motif: Option<&Motif>) -> Result<Hasil> {
        match motif {
            Some(m) => {
                let mut isi = Isi::new();
                isi.insert(self.uid_motif.clone(), (m, Penempatan::default()));
                self.render_isi(Some(&isi))
            }
            None => self.render_isi(None),
        }
    }

    /// Dua smart object terbesar yang berbeda, kiri & kanan (PSD depan+belakang dalam satu gambar),
    /// plus garis potong x di antaranya.
    pub fn slot_gabungan(&self) -> Option<(String, String, u32)> {
        let mut luas: HashMap<String, (f64, f64, f64, f64)> = HashMap::new(); // uid -> (luas, minx, maxx, jumlah cx)
        for ly in self.doc.layers.iter().filter(|l| !l.sembunyi) {
            if let Some(s) = ly.slot.as_ref().filter(|s| !self.uid_latar.contains(&s.uid)) {
                let q = s.quad;
                let a = 0.5 * ((q[0] * q[3] - q[2] * q[1]) + (q[2] * q[5] - q[4] * q[3]) + (q[4] * q[7] - q[6] * q[5]) + (q[6] * q[1] - q[0] * q[7])).abs();
                let xs = [q[0], q[2], q[4], q[6]];
                let e = luas.entry(s.uid.clone()).or_insert((0.0, f64::MAX, f64::MIN, 0.0));
                e.0 += a;
                e.1 = e.1.min(xs.iter().cloned().fold(f64::MAX, f64::min));
                e.2 = e.2.max(xs.iter().cloned().fold(f64::MIN, f64::max));
            }
        }
        let mut v: Vec<(String, (f64, f64, f64, f64))> = luas.into_iter().collect();
        v.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
        if v.len() < 2 || v[1].1.0 < 0.2 * v[0].1.0 {
            return None;
        }
        let (a, b) = (&v[0], &v[1]);
        let (kiri, kanan) = if (a.1.1 + a.1.2) <= (b.1.1 + b.1.2) { (a, b) } else { (b, a) };
        let potong = ((kiri.1.2 + kanan.1.1) / 2.0).clamp(1.0, self.doc.w as f64 - 1.0) as u32;
        Some((kiri.0.clone(), kanan.0.clone(), potong))
    }

    pub fn render_isi(&mut self, isi: Option<&Isi>) -> Result<Hasil> {
        let mut rgb = self.render_mentah(isi)?;
        if let Some(isi) = isi {
            let mut kunci: Vec<String> = isi.keys().cloned().collect();
            kunci.sort();
            if self.latar.as_ref().is_none_or(|(k, _)| *k != kunci) {
                let l = self.hitung_latar(isi)?;
                self.latar = Some((kunci, l));
            }
            if let Some((_, Some(l))) = &self.latar {
                for (a, d) in rgb.iter_mut().zip(&l.selisih) {
                    *a = (*a as i16 + d).clamp(0, 255) as u8;
                }
            }
        }
        Ok(Hasil { w: self.doc.w, h: self.doc.h, rgb, peringatan: self.peringatan.clone(), slot: self.jumlah_slot() })
    }

    fn render_mentah(&mut self, isi: Option<&Isi>) -> Result<Vec<u8>> {
        let (w, h) = (self.doc.w as i32, self.doc.h as i32);
        let mut kanvas = Buf::baru(0, 0, w, h, [1.0, 1.0, 1.0, 1.0]);
        let pohon = std::mem::take(&mut self.pohon);
        let r = self.gambar(&pohon, &mut kanvas, isi);
        self.pohon = pohon;
        r?;
        Ok(kanvas.d.iter().flat_map(|p| [0, 1, 2].map(|c| (p[c].clamp(0.0, 1.0) * 255.0 + 0.5) as u8)).collect())
    }

    /// Cari area yang tidak kena motif (render dengan motif putih vs hitam = sama), lalu hitung koreksinya
    /// terhadap gambar jadi yang disimpan Photoshop. None = PSD disimpan tanpa gambar jadi.
    fn hitung_latar(&mut self, isi: &Isi) -> Result<Option<Latar>> {
        let Ok(Some(ps)) = self.doc.gabungan() else { return Ok(None) };
        // tanpa "Maximize Compatibility" gambar jadinya kosong satu warna
        if ps.chunks_exact(3).all(|p| p == &ps[..3]) {
            return Ok(None);
        }
        let lama = self.render_mentah(None)?;
        let slot: Vec<usize> = (0..self.doc.layers.len()).filter(|&i| self.doc.layers[i].slot.as_ref().is_some_and(|s| isi.contains_key(&s.uid))).collect();
        let simpan_warna = std::mem::take(&mut self.warna_layer);
        let mut uji = |c: u8| {
            self.warna_layer = slot.iter().map(|&i| (i, [c; 3])).collect();
            self.render_mentah(Some(isi))
        };
        let (putih, hitam) = (uji(255), uji(0));
        self.warna_layer = simpan_warna;
        let (putih, hitam) = (putih?, hitam?);
        let (w, h) = (self.doc.w as usize, self.doc.h as usize);
        let bebas: Vec<bool> = putih.chunks_exact(3).zip(hitam.chunks_exact(3)).map(|(a, b)| (0..3).all(|c| a[c].abs_diff(b[c]) <= 2)).collect();
        // tepi motif (2 px) ikut dikoreksi: di sana latar masih tembus sebagian
        const R: usize = 2;
        let mut selisih = vec![0i16; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let kena = bebas[i]
                    || (y.saturating_sub(R)..(y + R + 1).min(h)).any(|yy| bebas[yy * w + x.saturating_sub(R)..yy * w + (x + R + 1).min(w)].iter().any(|b| *b));
                if kena {
                    for c in 0..3 {
                        selisih[i * 3 + c] = ps[i * 3 + c] as i16 - lama[i * 3 + c] as i16;
                    }
                }
            }
        }
        Ok(Some(Latar { selisih }))
    }

    /// Selisih rata-rata (0..255) render tanpa ganti motif vs gabungan Photoshop.
    pub fn cek_mirip(&mut self) -> Result<Option<f32>> {
        let Some(ps) = self.doc.gabungan()? else { return Ok(None) };
        let h = self.render(None)?;
        let s: u64 = h.rgb.iter().zip(&ps).map(|(a, b)| (*a as i32 - *b as i32).unsigned_abs() as u64).sum();
        Ok(Some(s as f32 / ps.len() as f32))
    }

    fn gambar(&mut self, simpul: &[Simpul], dst: &mut Buf, motif: Option<&Isi>) -> Result<()> {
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
                    let t0 = std::time::Instant::now();
                    let _jejak = Jejak(*k, ly.nama.clone(), t0);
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
        // kunci: letak data mask di file PSD (unik per layer)
        let Some(kunci) = ly.kanal.iter().find(|k| k.id == -2).map(|k| k.pos as usize) else {
            return self.mask_baru(ly);
        };
        if let Some(v) = self.simpan_mask.borrow().get(&kunci) {
            return Ok(v.clone());
        }
        let v = self.mask_baru(ly)?;
        self.simpan_mask.borrow_mut().insert(kunci, v.clone());
        Ok(v)
    }

    fn mask_baru(&self, ly: &Layer) -> Result<Option<(Mask, Vec<u8>)>> {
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
    fn sumber(&self, idx: usize, isi: Option<&Isi>) -> Result<Option<Buf>> {
        let ly = &self.doc.layers[idx];
        let ganti = isi.and_then(|m| ly.slot.as_ref().and_then(|s| m.get(&s.uid))).is_some();
        if ganti {
            return self.sumber_baru(idx, isi);
        }
        if let Some(v) = self.simpan_sumber.borrow().get(&idx) {
            return Ok(v.clone());
        }
        let v = self.sumber_baru(idx, isi)?;
        self.simpan_sumber.borrow_mut().insert(idx, v.clone());
        Ok(v)
    }

    fn sumber_baru(&self, idx: usize, isi: Option<&Isi>) -> Result<Option<Buf>> {
        let ly = self.doc.layers[idx].clone();
        let pasang = isi.and_then(|m| ly.slot.as_ref().and_then(|s| m.get(&s.uid))).copied();
        let ganti = pasang.is_some();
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
            let (mt, mut pn) = pasang.unwrap();
            if let Some(g) = self.geser_layer.get(&idx) {
                pn = Penempatan { dx: pn.dx + g.dx, dy: pn.dy + g.dy, skala: pn.skala * g.skala };
            }
            match self.warna_layer.get(&idx) {
                Some(w) => {
                    let polos = Motif { w: 1, h: 1, rgb: w.to_vec() };
                    isi_slot(&mut b, &polos, s.quad, s.ukuran, Penempatan::default(), mk.as_ref(), None);
                }
                None => isi_slot(&mut b, mt, s.quad, s.ukuran, pn, mk.as_ref(), Some(&self.simpan_kecil)),
            }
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
type SimpanKecil = std::sync::Mutex<HashMap<(usize, usize, usize, u32), std::sync::Arc<Motif>>>;

fn isi_slot(b: &mut Buf, motif: &Motif, quad: [f64; 8], ukuran: (f64, f64), pn: Penempatan, mk: Option<&(Mask, Vec<u8>)>, simpan: Option<&SimpanKecil>) {
    let (sw, sh) = ukuran;
    let (mw, mh) = (motif.w as f64, motif.h as f64);
    let skala = (sw / mw).max(sh / mh) * pn.skala.clamp(0.1, 10.0);
    let (crop_w, crop_h) = (sw / skala, sh / skala);
    // geser motif ke kanan/bawah = jendela potong bergeser ke kiri/atas
    let (cx, cy) = ((mw - crop_w) / 2.0 - pn.dx * crop_w, (mh - crop_h) / 2.0 - pn.dy * crop_h);
    let q = [(quad[0], quad[1]), (quad[2], quad[3]), (quad[4], quad[5]), (quad[6], quad[7])];
    // perkecil dulu kalau slot jauh lebih kecil dari motif (hindari bergerigi); hasilnya disimpan
    let panjang = |a: (f64, f64), b: (f64, f64)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    let k = (panjang(q[0], q[1]).max(panjang(q[3], q[2])) / crop_w).max(panjang(q[0], q[3]).max(panjang(q[1], q[2])) / crop_h);
    let kecil: std::sync::Arc<Motif>;
    let (m, f): (&Motif, f64) = if k < 0.66 {
        // dibulatkan supaya geser/skala kecil tetap memakai hasil yang sama
        let kb = ((k * 20.0).ceil() / 20.0).clamp(0.05, 0.66);
        let kunci = (motif as *const Motif as usize, motif.w, motif.h, (kb * 100.0) as u32);
        let ada = simpan.and_then(|s| s.lock().unwrap().get(&kunci).cloned());
        kecil = match ada {
            Some(a) => a,
            None => {
                let a = std::sync::Arc::new(motif.kecilkan(kb));
                if let Some(s) = simpan {
                    let mut g = s.lock().unwrap();
                    if g.len() > 24 {
                        g.clear();
                    }
                    g.insert(kunci, a.clone());
                }
                a
            }
        };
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
    let (bw, x0, y0) = (b.w, b.x0, b.y0);
    let (u0, v0, u1, v1) = (ke[0].0, ke[0].1, ke[2].0, ke[2].1);
    // di luar motif: dicerminkan supaya tidak ada tepi kosong
    let cermin = |t: f64, n: f64| {
        let r = t.rem_euclid(2.0 * n);
        if r > n { 2.0 * n - r } else { r }
    };
    let baris = |y: i32, out: &mut [Px]| {
        for x in 0..bw {
            // piksel yang tertutup mask tidak perlu diisi
            if let Some(mm) = mk {
                if nilai_mask(mm, x0 + x, y0 + y) <= 0.0 {
                    continue;
                }
            }
            let (px, py) = ((x0 + x) as f64 + 0.5, (y0 + y) as f64 + 0.5);
            let w = h[6] * px + h[7] * py + h[8];
            let u = (h[0] * px + h[1] * py + h[2]) / w;
            let v = (h[3] * px + h[4] * py + h[5]) / w;
            // di luar quad = transparan (dengan sedikit toleransi tepi)
            if u < u0 - 0.5 || u > u1 + 0.5 || v < v0 - 0.5 || v > v1 + 0.5 {
                continue;
            }
            let c = m.ambil(cermin(u, m.w as f64), cermin(v, m.h as f64));
            out[x as usize] = [c[0], c[1], c[2], 1.0];
        }
    };
    // dibagi ke beberapa thread (maks 4 supaya PC tidak berat)
    let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 4);
    let per = ((b.h as usize + n - 1) / n).max(1) * bw as usize;
    std::thread::scope(|sc| {
        for (i, potong) in b.d.chunks_mut(per.max(1)).enumerate() {
            let baris = &baris;
            sc.spawn(move || {
                for (r, out) in potong.chunks_mut(bw as usize).enumerate() {
                    let y = (i * per / bw as usize + r) as i32;
                    baris(y, out);
                }
            });
        }
    });
}

/// Peran PSD mockup toko.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sisi {
    Depan,
    Belakang,
    /// depan & belakang berdampingan dalam satu PSD
    Gabungan,
}

impl Sisi {
    pub fn nama(&self) -> &'static str {
        match self {
            Sisi::Depan => "depan",
            Sisi::Belakang => "belakang",
            Sisi::Gabungan => "gabungan",
        }
    }
}

/// Render satu PSD: motif depan / belakang (belakang kosong = pakai depan) dengan penempatan masing-masing.
/// Untuk PSD gabungan juga mengembalikan garis potong x antara bagian depan dan belakang.
pub fn render_sisi(m: &mut Mockup, sisi: Sisi, depan: &Motif, belakang: Option<&Motif>, pn: [Penempatan; 2]) -> Result<(Hasil, Option<u32>)> {
    let bel = belakang.unwrap_or(depan);
    let mut isi = Isi::new();
    let mut potong = None;
    match sisi {
        Sisi::Depan => {
            isi.insert(m.uid_motif.clone(), (depan, pn[0]));
        }
        Sisi::Belakang => {
            isi.insert(m.uid_motif.clone(), (bel, pn[1]));
        }
        Sisi::Gabungan => match m.slot_gabungan() {
            Some((ki, ka, x)) => {
                isi.insert(ki, (depan, pn[0]));
                isi.insert(ka, (bel, pn[1]));
                potong = Some(x);
            }
            None => {
                isi.insert(m.uid_motif.clone(), (depan, pn[0]));
            }
        },
    }
    Ok((m.render_isi(Some(&isi))?, potong))
}

/// Kotak (x0, y0, x1, y1, px PSD) slot motif per sisi: (0 = motif depan, 1 = motif belakang).
pub fn kotak_slot(m: &Mockup, sisi: Sisi) -> Vec<(usize, [f64; 4])> {
    let kotak = |uid: &str| -> Option<[f64; 4]> {
        let mut k = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        let mut ada = false;
        for ly in m.doc.layers.iter().filter(|l| !l.sembunyi) {
            if let Some(s) = ly.slot.as_ref().filter(|s| s.uid == uid) {
                let q = s.quad;
                for i in 0..4 {
                    k = [k[0].min(q[2 * i]), k[1].min(q[2 * i + 1]), k[2].max(q[2 * i]), k[3].max(q[2 * i + 1])];
                }
                ada = true;
            }
        }
        ada.then_some(k)
    };
    match sisi {
        Sisi::Depan => kotak(&m.uid_motif).map(|k| vec![(0, k)]).unwrap_or_default(),
        Sisi::Belakang => kotak(&m.uid_motif).map(|k| vec![(1, k)]).unwrap_or_default(),
        Sisi::Gabungan => match m.slot_gabungan() {
            Some((ki, ka, _)) => [(0, kotak(&ki)), (1, kotak(&ka))].into_iter().filter_map(|(i, k)| k.map(|k| (i, k))).collect(),
            None => kotak(&m.uid_motif).map(|k| vec![(0, k)]).unwrap_or_default(),
        },
    }
}

fn potong_hasil(h: &Hasil, x0: u32, x1: u32) -> Hasil {
    let w = x1 - x0;
    let mut rgb = Vec::with_capacity((w * h.h * 3) as usize);
    for y in 0..h.h {
        let a = ((y * h.w + x0) * 3) as usize;
        rgb.extend_from_slice(&h.rgb[a..a + (w * 3) as usize]);
    }
    Hasil { w, h: h.h, rgb, peringatan: Vec::new(), slot: h.slot }
}

/// Simpan hasil satu sisi ke <folder>/<nama>_mockup_<sisi>.jpg; PSD gabungan juga dipotong jadi depan & belakang.
pub fn simpan_sisi(h: &Hasil, potong: Option<u32>, folder: &Path, nama: &str, sisi: Sisi) -> Result<Vec<std::path::PathBuf>> {
    let mut keluar = Vec::new();
    let p = folder.join(format!("{nama}_mockup_{}.jpg", sisi.nama()));
    simpan_jpg(h, &p)?;
    keluar.push(p);
    if let Some(x) = potong {
        for (akhiran, a, b) in [("depan", 0, x), ("belakang", x, h.w)] {
            let p = folder.join(format!("{nama}_mockup_gabungan_{akhiran}.jpg"));
            simpan_jpg(&potong_hasil(h, a, b), &p)?;
            keluar.push(p);
        }
    }
    Ok(keluar)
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

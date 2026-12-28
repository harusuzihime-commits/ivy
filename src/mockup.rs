//! Mesin mockup: ganti isi smart object PSD dengan motif, lalu gabungkan semua
//! layer (tekstur, bayangan, Levels) dengan rumus blend Photoshop.

use crate::psd::{Doc, Layer, Mask};
use anyhow::{Result, bail};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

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

/// Sumber piksel layer: f32 (motif) atau 8-bit (layer biasa di simpanan, hemat RAM 4x).
trait Asal: Sync {
    fn kotak(&self) -> (i32, i32, i32, i32);
    fn px(&self, i: usize) -> Px;
}
impl Asal for Buf {
    fn kotak(&self) -> (i32, i32, i32, i32) {
        (self.x0, self.y0, self.w, self.h)
    }
    #[inline(always)]
    fn px(&self, i: usize) -> Px {
        self.d[i]
    }
}

struct Buf8 {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    d: Vec<[u8; 4]>,
}
impl Asal for Buf8 {
    fn kotak(&self) -> (i32, i32, i32, i32) {
        (self.x0, self.y0, self.w, self.h)
    }
    #[inline(always)]
    fn px(&self, i: usize) -> Px {
        self.d[i].map(|v| v as f32 * (1.0 / 255.0))
    }
}
impl Buf8 {
    fn ke_buf(&self) -> Buf {
        let mut b = Buf::baru(self.x0, self.y0, self.w, self.h, [0.0; 4]);
        per_baris(&mut b.d, self.w as usize, |y, r| {
            for (x, p) in r.iter_mut().enumerate() {
                *p = self.px(y * self.w as usize + x);
            }
        });
        b
    }
    /// Dari Buf, dipotong ke daerah yang benar-benar terlihat supaya penggabungan tidak menyapu area kosong.
    fn dari(b: &Buf) -> Buf8 {
        let w = b.w as usize;
        let ada = |p: &Px| p[3] > 0.0;
        let baris: Vec<usize> = (0..b.h as usize).filter(|y| b.d[y * w..(y + 1) * w].iter().any(ada)).collect();
        let (Some(&ya), Some(&yb)) = (baris.first(), baris.last()) else { return Buf8 { x0: b.x0, y0: b.y0, w: 0, h: 0, d: vec![] } };
        let (mut xa, mut xb) = (w, 0);
        for y in ya..=yb {
            let r = &b.d[y * w..(y + 1) * w];
            if let Some(i) = r.iter().position(ada) {
                xa = xa.min(i);
                xb = xb.max(r.iter().rposition(ada).unwrap() + 1);
            }
        }
        let mut d = Vec::with_capacity((xb - xa) * (yb - ya + 1));
        for y in ya..=yb {
            d.extend(b.d[y * w + xa..y * w + xb].iter().map(|p| p.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)));
        }
        Buf8 { x0: b.x0 + xa as i32, y0: b.y0 + ya as i32, w: (xb - xa) as i32, h: (yb - ya + 1) as i32, d }
    }
}

enum Sumber {
    Tetap(Arc<Buf8>),
    Motif(Buf),
}

/// Kerjakan tiap baris di beberapa thread; gambar kecil langsung saja.
fn per_baris<T: Send>(d: &mut [T], w: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    if w == 0 || d.is_empty() {
        return;
    }
    let h = d.len() / w;
    let n = if d.len() < 40_000 { 1 } else { std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 8) };
    if n == 1 {
        d.chunks_mut(w).enumerate().for_each(|(y, r)| f(y, r));
        return;
    }
    let per = h.div_ceil(n);
    std::thread::scope(|sc| {
        for (i, b) in d.chunks_mut(per * w).enumerate() {
            let f = &f;
            sc.spawn(move || b.chunks_mut(w).enumerate().for_each(|(y, r)| f(i * per + y, r)));
        }
    });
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
        let img = img.into_rgb8();
        let m = Motif { w: img.width() as usize, h: img.height() as usize, rgb: img.into_raw() };
        let k = MAKS_MOTIF as f64 / m.w.max(m.h) as f64;
        Ok(if k < 1.0 { m.kecilkan(k) } else { m })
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
        Motif { w: w as usize, h: h as usize, rgb: crate::layout::perkecil_rgb(&self.rgb, self.w, self.h, w as usize, h as usize) }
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
    /// motif dicermin di tempatnya: kiri-kanan / atas-bawah
    #[serde(default)]
    pub balik_h: bool,
    #[serde(default)]
    pub balik_v: bool,
}

impl Default for Penempatan {
    fn default() -> Self {
        Penempatan { dx: 0.0, dy: 0.0, skala: 1.0, balik_h: false, balik_v: false }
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
    simpan_sumber: std::cell::RefCell<HashMap<usize, Option<Arc<Buf8>>>>,
    simpan_bayangan: std::cell::RefCell<HashMap<(usize, usize), Arc<Buf8>>>,
    simpan_mask: std::cell::RefCell<HashMap<u64, Option<Arc<(Mask, Vec<u8>)>>>>,
    simpan_kecil: SimpanKecil,
    /// koreksi latar dari gambar jadi Photoshop, dihitung sekali per susunan slot
    latar: Option<(Vec<String>, Option<Latar>)>,
    /// smart object latar/background (bukan tempat motif)
    uid_latar: std::collections::HashSet<String>,
    /// layer yang disembunyikan Ivy (di PSD-nya tampil)
    disembunyikan: Vec<usize>,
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
                induk.push(ly.mask.as_ref().is_some_and(|m| !m.mati) || ly.vektor.is_some() || ly.clip);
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
        let bebas = !ly.clip && ly.vektor.is_none() && !ly.mask.as_ref().is_some_and(|m| !m.mati) && !induk.iter().any(|x| *x);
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
        Mockup::dari_doc(Doc::buka(jalur)?)
    }

    /// Untuk pratinjau: seluruh hitungan dikerjakan pada gambar yang sudah diperkecil (PC lambat pun lancar).
    pub fn buka_kecil(jalur: &Path, maks: u32) -> Result<Mockup> {
        Mockup::dari_doc(Doc::buka_kecil(jalur, maks)?)
    }

    fn dari_doc(doc: Doc) -> Result<Mockup> {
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
            // layer yang pikselnya disimpan Photoshop (mis. gradasi) tetap tampil dari pikselnya
            if !ly.kanal.iter().any(|k| k.len > 2) {
                for k in &ly.tak_didukung {
                    peringatan.push(format!("Layer \"{}\": penyesuaian {k} belum didukung, dilewati", ly.nama));
                }
            }
            for k in &ly.efek_lain {
                peringatan.push(format!("Layer \"{}\": efek {k} belum didukung, dilewati", ly.nama));
            }
            if let Some(s) = &ly.slot {
                if s.uid == uid_motif && s.warp {
                    peringatan.push(format!("Layer \"{}\": smart object memakai warp, hasil bisa sedikit beda", ly.nama));
                }
            }
            if &ly.blend == b"diss" {
                peringatan.push(format!("Layer \"{}\": mode blend {} dianggap Normal", ly.nama, String::from_utf8_lossy(&ly.blend)));
            }
        }
        Ok(Mockup { doc, pohon, uid_motif, peringatan, geser_layer: HashMap::new(), warna_layer: HashMap::new(), simpan_sumber: Default::default(), simpan_bayangan: Default::default(), simpan_mask: Default::default(), simpan_kecil: Default::default(), latar: None, uid_latar, disembunyikan: Vec::new() })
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
    /// Tentukan sendiri layer smart object tempat motif (tanpa ini Ivy menebak yang paling banyak dipakai).
    pub fn pilih_motif(&mut self, nama: &str) -> bool {
        let cocok = |l: &&crate::psd::Layer| l.nama == nama && l.slot.is_some();
        let Some(uid) = self.doc.layers.iter().filter(|l| !l.sembunyi).find(cocok).or_else(|| self.doc.layers.iter().find(cocok)).and_then(|l| l.slot.as_ref()).map(|s| s.uid.clone()) else { return false };
        self.uid_latar.remove(&uid);
        self.uid_motif = uid;
        self.latar = None;
        true
    }

    /// Sembunyikan layer `nama` yang satu grup dengan layer `dekat`. false = tidak ketemu.
    pub fn sembunyikan(&mut self, nama: &str, dekat: &str) -> bool {
        fn cari(simpul: &[Simpul], doc: &Doc, nama: &str, dekat: &str) -> Option<usize> {
            let no = |s: &Simpul| match s {
                Simpul::Layer(i) | Simpul::Grup(i, _) => *i,
            };
            if simpul.iter().any(|s| doc.layers[no(s)].nama == dekat) {
                if let Some(i) = simpul.iter().rev().map(no).find(|&i| doc.layers[i].nama == nama) {
                    return Some(i);
                }
            }
            simpul.iter().rev().find_map(|s| match s {
                Simpul::Grup(_, anak) => cari(anak, doc, nama, dekat),
                _ => None,
            })
        }
        let Some(i) = cari(&self.pohon, &self.doc, nama, dekat) else { return false };
        if !self.doc.layers[i].sembunyi {
            self.doc.layers[i].sembunyi = true;
            self.disembunyikan.push(i);
            self.latar = None;
        }
        true
    }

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
        let mut rgb = vec![0u8; kanvas.d.len() * 3];
        per_baris(&mut rgb, w as usize * 3, |y, r| {
            for (o, p) in r.chunks_exact_mut(3).zip(&kanvas.d[y * w as usize..]) {
                for c in 0..3 {
                    o[c] = (p[c].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                }
            }
        });
        Ok(rgb)
    }

    /// Cari area yang tidak kena motif (render dengan motif putih vs hitam = sama), lalu hitung koreksinya
    /// terhadap gambar jadi yang disimpan Photoshop. None = PSD disimpan tanpa gambar jadi.
    fn hitung_latar(&mut self, isi: &Isi) -> Result<Option<Latar>> {
        let Ok(Some(ps)) = self.doc.gabungan() else { return Ok(None) };
        // tanpa "Maximize Compatibility" gambar jadinya kosong satu warna
        if ps.chunks_exact(3).all(|p| p == &ps[..3]) {
            return Ok(None);
        }
        // gambar jadi Photoshop disimpan dengan layer aslinya, jadi pembandingnya juga memakai layer asli
        let buka = |m: &mut Mockup, v: bool| m.disembunyikan.clone().into_iter().for_each(|i| m.doc.layers[i].sembunyi = v);
        buka(self, false);
        let lama = self.render_mentah(None);
        buka(self, true);
        let lama = lama?;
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
        let r = if self.doc.bagi > 1 { 1 } else { 2usize };
        let mut datar = vec![false; w * h];
        per_baris(&mut datar, w, |y, o| {
            let b = &bebas[y * w..(y + 1) * w];
            for (x, v) in o.iter_mut().enumerate() {
                *v = b[x.saturating_sub(r)..(x + r + 1).min(w)].iter().any(|b| *b);
            }
        });
        let mut selisih = vec![0i16; w * h * 3];
        per_baris(&mut selisih, w * 3, |y, o| {
            for x in 0..w {
                if (y.saturating_sub(r)..(y + r + 1).min(h)).any(|yy| datar[yy * w + x]) {
                    let i = (y * w + x) * 3;
                    for c in 0..3 {
                        o[x * 3 + c] = ps[i + c] as i16 - lama[i + c] as i16;
                    }
                }
            }
        });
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
                                let w = dst.w as usize;
                                per_baris(&mut dst.d, w, |y, r| {
                                    for (x, (a, b)) in r.iter_mut().zip(&tmp.d[y * w..]).enumerate() {
                                        let f = op * mk.as_ref().map(|m| nilai_mask(m, x as i32, y as i32)).unwrap_or(1.0);
                                        for c in 0..4 {
                                            a[c] += (b[c] - a[c]) * f;
                                        }
                                    }
                                });
                            }
                        } else {
                            let mut g = Buf::baru(0, 0, dst.w, dst.h, [0.0; 4]);
                            self.gambar(anak, &mut g, motif)?;
                            if let Some(m) = &mk {
                                terapkan_mask(&mut g, m);
                            }
                            komposit(dst, &g, &ly.blend, op, 1.0);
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
                            atur_layer(dst, &ly, op, mk.as_deref());
                        } else if let Some(sumber) = self.sumber(*k, motif)? {
                            // layer polos tanpa anak klip dan tanpa bayangan langsung ditempel dari simpanan
                            let (op, isi) = (ly.opasitas as f32 / 255.0, ly.isi as f32 / 255.0);
                            let tetap = match &sumber {
                                Sumber::Tetap(b) => Some(b.clone()),
                                Sumber::Motif(_) => None,
                            };
                            if klip.is_empty() {
                                if let Some(t) = &tetap {
                                    for n in 0..ly.bayangan.len() {
                                        let b = &ly.bayangan[n];
                                        let ada = self.simpan_bayangan.borrow().get(&(*k, n)).cloned();
                                        let sh = ada.unwrap_or_else(|| {
                                            let sh = Arc::new(Buf8::dari(&self.bayangan(&t.ke_buf(), b)));
                                            self.simpan_bayangan.borrow_mut().insert((*k, n), sh.clone());
                                            sh
                                        });
                                        komposit(dst, &*sh, &b.blend, b.opasitas * op, 1.0);
                                    }
                                    komposit(dst, &**t, &ly.blend, op, isi);
                                    i = j;
                                    continue;
                                }
                            }
                            let mut src = match sumber {
                                Sumber::Tetap(b) => b.ke_buf(),
                                Sumber::Motif(b) => b,
                            };
                            for &c in &klip {
                                let cl = self.doc.layers[c].clone();
                                if cl.sembunyi {
                                    continue;
                                }
                                let op = cl.opasitas as f32 / 255.0;
                                if cl.levels.is_some() || cl.terang_kontras.is_some() {
                                    let mk = self.mask(&cl)?;
                                    atur_layer(&mut src, &cl, op, mk.as_deref());
                                } else if let Some(cs) = self.sumber(c, None)? {
                                    let alfa: Vec<f32> = src.d.iter().map(|p| p[3]).collect();
                                    src.d.iter_mut().for_each(|p| p[3] = 1.0);
                                    match &cs {
                                        Sumber::Tetap(b) => komposit(&mut src, &**b, &cl.blend, op, cl.isi as f32 / 255.0),
                                        Sumber::Motif(b) => komposit(&mut src, b, &cl.blend, op, cl.isi as f32 / 255.0),
                                    }
                                    src.d.iter_mut().zip(alfa).for_each(|(p, a)| p[3] = a);
                                }
                            }
                            for b in &ly.bayangan {
                                let sh = self.bayangan(&src, b);
                                komposit(dst, &sh, &b.blend, b.opasitas * op, 1.0);
                            }
                            komposit(dst, &src, &ly.blend, op, isi);
                        }
                    }
                }
            }
            i = j;
        }
        Ok(())
    }

    /// Bayangan satu layer; di balik layernya sendiri tidak tampak (Layer Knocks Out Drop Shadow).
    fn bayangan(&self, src: &Buf, bs: &crate::psd::Bayangan) -> Buf {
        let sudut = bs.sudut.unwrap_or(self.doc.sudut_global);
        let mut sh = buat_bayangan(src, bs, sudut, (self.doc.w as i32, self.doc.h as i32));
        if bs.tutup {
            let (x0, y0, w) = (sh.x0, sh.y0, sh.w as usize);
            per_baris(&mut sh.d, w, |y, r| {
                let sy = y0 + y as i32 - src.y0;
                if sy < 0 || sy >= src.h {
                    return;
                }
                for (x, p) in r.iter_mut().enumerate() {
                    let sx = x0 + x as i32 - src.x0;
                    if sx >= 0 && sx < src.w {
                        p[3] *= 1.0 - src.d[(sy * src.w + sx) as usize][3];
                    }
                }
            });
        }
        sh
    }

    /// Mask layer: mask piksel digabung mask vektor (bentuk).
    fn mask(&self, ly: &Layer) -> Result<Option<Arc<(Mask, Vec<u8>)>>> {
        if ly.mask.as_ref().is_none_or(|m| m.mati) && ly.vektor.is_none() {
            return Ok(None);
        }
        // kunci: letak data kanal pertama di file PSD (unik per layer)
        let Some(kunci) = ly.kanal.first().map(|k| k.pos) else {
            return self.mask_baru(ly);
        };
        if let Some(v) = self.simpan_mask.borrow().get(&kunci) {
            return Ok(v.clone());
        }
        let v = self.mask_baru(ly)?;
        self.simpan_mask.borrow_mut().insert(kunci, v.clone());
        Ok(v)
    }

    fn mask_baru(&self, ly: &Layer) -> Result<Option<Arc<(Mask, Vec<u8>)>>> {
        let piksel = match &ly.mask {
            Some(m) if !m.mati => Some(match ly.kanal.iter().find(|k| k.id == -2) {
                Some(k) => (m.clone(), self.doc.kanal_skala(k, &m.asli, m.bawaan)?.unwrap_or_default()),
                None => (m.clone(), Vec::new()),
            }),
            _ => None,
        };
        let Some(mut v) = ly.vektor.as_ref().and_then(|v| self.raster_vektor(v)) else { return Ok(piksel.map(Arc::new)) };
        if let Some(p) = &piksel {
            let (k, w) = (v.0.kotak.clone(), v.0.kotak.w() as usize);
            per_baris(&mut v.1, w, |y, r| {
                for (x, a) in r.iter_mut().enumerate() {
                    *a = (*a as f32 * nilai_mask(p, k.left + x as i32, k.top + y as i32) + 0.5) as u8;
                }
            });
        }
        Ok(Some(Arc::new(v)))
    }

    /// Gambar mask vektor seukuran kanvas, dipotong ke daerah yang terisi.
    fn raster_vektor(&self, v: &crate::psd::Vektor) -> Option<(Mask, Vec<u8>)> {
        use resvg::tiny_skia::{FillRule, Mask as Topeng, PathBuilder, Transform};
        let (w, h) = (self.doc.w, self.doc.h);
        let (sx, sy) = (self.doc.asli.0 as f64 / self.doc.bagi as f64, self.doc.asli.1 as f64 / self.doc.bagi as f64);
        let mut m: Option<Vec<u8>> = v.awal_penuh.then(|| vec![255; (w * h) as usize]);
        let mut i = 0;
        while i < v.jalur.len() {
            let cara = v.jalur[i].0;
            let mut pb = PathBuilder::new();
            // jalur bertanda -1 = lanjutan bentuk yang sama
            loop {
                let t = &v.jalur[i].1;
                let p = |q: [f64; 2]| ((q[0] * sx) as f32, (q[1] * sy) as f32);
                if t.len() > 1 {
                    let (x, y) = p(t[0][1]);
                    pb.move_to(x, y);
                    for n in 0..t.len() {
                        let (a, b) = (&t[n], &t[(n + 1) % t.len()]);
                        let (c1, c2, z) = (p(a[2]), p(b[0]), p(b[1]));
                        pb.cubic_to(c1.0, c1.1, c2.0, c2.1, z.0, z.1);
                    }
                    pb.close();
                }
                i += 1;
                if i >= v.jalur.len() || v.jalur[i].0 != -1 {
                    break;
                }
            }
            let mut t = Topeng::new(w, h)?;
            if let Some(j) = pb.finish() {
                t.fill_path(&j, FillRule::EvenOdd, true, Transform::identity());
            }
            let b = t.data();
            match &mut m {
                None if cara == 2 => m = Some(b.iter().map(|b| 255 - b).collect()),
                None => m = Some(b.to_vec()),
                Some(a) => a.iter_mut().zip(b).for_each(|(a, b)| {
                    *a = match cara {
                        0 => a.abs_diff(*b),
                        2 => (*a).min(255 - b),
                        3 => (*a).min(*b),
                        _ => (*a).max(*b),
                    }
                }),
            }
        }
        let mut m = m?;
        if v.balik {
            m.iter_mut().for_each(|a| *a = 255 - *a);
        }
        let w = w as usize;
        let (mut k, mut ada) = ([w, h as usize, 0, 0], false);
        for (y, r) in m.chunks(w).enumerate() {
            if let Some(a) = r.iter().position(|v| *v > 0) {
                let b = r.iter().rposition(|v| *v > 0).unwrap() + 1;
                k = [k[0].min(a), k[1].min(y), k[2].max(b), y + 1];
                ada = true;
            }
        }
        if !ada {
            k = [0, 0, 1, 1];
        }
        let d: Vec<u8> = (k[1]..k[3]).flat_map(|y| m[y * w + k[0]..y * w + k[2]].iter().copied()).collect();
        let kotak = crate::psd::Kotak { left: k[0] as i32, top: k[1] as i32, right: k[2] as i32, bottom: k[3] as i32 };
        Some((Mask { asli: kotak.clone(), kotak, bawaan: 0, mati: false }, d))
    }

    /// Piksel layer (RGBA, sudah dikali mask) dalam kotaknya sendiri.
    fn sumber(&self, idx: usize, isi: Option<&Isi>) -> Result<Option<Sumber>> {
        let ly = &self.doc.layers[idx];
        if isi.and_then(|m| ly.slot.as_ref().and_then(|s| m.get(&s.uid))).is_some() {
            return Ok(self.sumber_baru(idx, isi)?.map(Sumber::Motif));
        }
        if let Some(v) = self.simpan_sumber.borrow().get(&idx) {
            return Ok(v.clone().map(Sumber::Tetap));
        }
        let v = self.sumber_baru(idx, isi)?.map(|b| Arc::new(Buf8::dari(&b)));
        self.simpan_sumber.borrow_mut().insert(idx, v.clone());
        Ok(v.map(Sumber::Tetap))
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
        if let Some((m, _)) = mk.as_deref() {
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
                pn = Penempatan { dx: pn.dx + g.dx, dy: pn.dy + g.dy, skala: pn.skala * g.skala, balik_h: pn.balik_h ^ g.balik_h, balik_v: pn.balik_v ^ g.balik_v };
            }
            match self.warna_layer.get(&idx) {
                Some(w) => {
                    let polos = Motif { w: 1, h: 1, rgb: w.to_vec() };
                    isi_slot(&mut b, &polos, s.quad, s.ukuran, Penempatan::default(), mk.as_deref(), None);
                }
                None => isi_slot(&mut b, mt, s.quad, s.ukuran, pn, mk.as_deref(), Some(&self.simpan_kecil)),
            }
        } else if let Some(c) = ly.warna {
            b.d.iter_mut().for_each(|p| *p = [c[0], c[1], c[2], 1.0]);
        } else {
            let lw = ly.kotak.w();
            let ch_ = self.doc.piksel(&ly)?;
            if ch_[0].is_none() {
                return Ok(None);
            }
            let bw = b.w as usize;
            per_baris(&mut b.d, bw, |y, r| {
                let o = ((y0 + y as i32 - ly.kotak.top) * lw + x0 - ly.kotak.left) as usize;
                for (x, p) in r.iter_mut().enumerate() {
                    for c in 0..3 {
                        p[c] = ch_[c].as_ref().map_or(0.0, |v| v.get(o + x).copied().unwrap_or(0) as f32 / 255.0);
                    }
                    p[3] = ch_[3].as_ref().map_or(1.0, |v| v.get(o + x).copied().unwrap_or(0) as f32 / 255.0);
                }
            });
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
    let (x0, y0, w) = (b.x0, b.y0, b.w as usize);
    per_baris(&mut b.d, w, |y, r| {
        for (x, p) in r.iter_mut().enumerate() {
            p[3] *= nilai_mask(m, x0 + x as i32, y0 + y as i32);
        }
    });
}

#[inline(always)]
fn blend(mode: &[u8; 4], b: f32, s: f32) -> f32 {
    let bakar = |b: f32, s: f32| if b >= 1.0 { 1.0 } else if s <= 0.0 { 0.0 } else { 1.0 - ((1.0 - b) / s).min(1.0) };
    let terangi = |b: f32, s: f32| if b <= 0.0 { 0.0 } else if s >= 1.0 { 1.0 } else { (b / (1.0 - s)).min(1.0) };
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
        b"lbrn" => (b + s - 1.0).max(0.0),
        b"idiv" => bakar(b, s),
        b"div " => terangi(b, s),
        b"vLit" => {
            if s <= 0.5 { bakar(b, 2.0 * s) } else { terangi(b, 2.0 * s - 1.0) }
        }
        b"lLit" => (b + 2.0 * s - 1.0).clamp(0.0, 1.0),
        b"pLit" => {
            if s <= 0.5 { b.min(2.0 * s) } else { b.max(2.0 * s - 1.0) }
        }
        b"hMix" => (b + s >= 1.0) as u8 as f32,
        b"diff" => (b - s).abs(),
        b"smud" => b + s - 2.0 * b * s,
        b"fsub" => (b - s).max(0.0),
        b"fdiv" => {
            if s <= 0.0 { (b > 0.0) as u8 as f32 } else { (b / s).min(1.0) }
        }
        _ => s,
    }
}

fn terang(c: [f32; 3]) -> f32 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}
fn atur_terang(c: [f32; 3], l: f32) -> [f32; 3] {
    let d = l - terang(c);
    let c = c.map(|v| v + d);
    let (n, x) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
    c.map(|v| {
        let v = if n < 0.0 { l + (v - l) * l / (l - n) } else { v };
        if x > 1.0 { l + (v - l) * (1.0 - l) / (x - l) } else { v }
    })
}
fn jenuh(c: [f32; 3]) -> f32 {
    c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])
}
fn atur_jenuh(c: [f32; 3], s: f32) -> [f32; 3] {
    let (n, j) = (c[0].min(c[1]).min(c[2]), jenuh(c));
    if j <= 0.0 { [0.0; 3] } else { c.map(|v| (v - n) / j * s) }
}

/// Mode yang melihat ketiga warna sekaligus (Lighter/Darker Color, Hue, Saturation, Color, Luminosity).
fn blend_tiga(mode: &[u8; 4], b: [f32; 3], s: [f32; 3]) -> Option<[f32; 3]> {
    Some(match mode {
        b"dkCl" => if terang(s) < terang(b) { s } else { b },
        b"lgCl" => if terang(s) > terang(b) { s } else { b },
        b"hue " => atur_terang(atur_jenuh(s, jenuh(b)), terang(b)),
        b"sat " => atur_terang(atur_jenuh(b, jenuh(s)), terang(b)),
        b"colr" => atur_terang(s, terang(b)),
        b"lum " => atur_terang(b, terang(s)),
        _ => return None,
    })
}

/// Tempel src ke dst (alpha lurus, rumus W3C) di daerah src. `isi` = Fill: pada delapan mode khusus Photoshop,
/// Fill memudarkan warnanya ke warna netral, bukan opasitasnya.
fn komposit<S: Asal>(dst: &mut Buf, src: &S, mode: &[u8; 4], op: f32, isi: f32) {
    let netral = match mode {
        b"idiv" | b"lbrn" => Some(1.0),
        b"div " | b"lddg" | b"diff" => Some(0.0),
        b"vLit" | b"lLit" | b"hMix" => Some(0.5),
        _ => None,
    }
    .filter(|_| isi < 1.0);
    let op = if netral.is_some() { op } else { op * isi };
    if op <= 0.0 {
        return;
    }
    let tiga = matches!(mode, b"dkCl" | b"lgCl" | b"hue " | b"sat " | b"colr" | b"lum ");
    let (sx, sy, sw, sh) = src.kotak();
    let x0 = sx.max(dst.x0);
    let y0 = sy.max(dst.y0);
    let x1 = (sx + sw).min(dst.x0 + dst.w);
    let y1 = (sy + sh).min(dst.y0 + dst.h);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (dw, dx, dy) = (dst.w as usize, dst.x0, dst.y0);
    let potong = &mut dst.d[(y0 - dy) as usize * dw..(y1 - dy) as usize * dw];
    per_baris(potong, dw, |r, baris| {
        let y = y0 + r as i32;
        let o = ((y - sy) * sw + (x0 - sx)) as usize;
        for (n, b) in baris[(x0 - dx) as usize..(x1 - dx) as usize].iter_mut().enumerate() {
            let mut s = src.px(o + n);
            let as_ = s[3] * op;
            if as_ <= 0.0 {
                continue;
            }
            if let Some(t) = netral {
                (0..3).for_each(|c| s[c] = t + (s[c] - t) * isi);
            }
            let ab = b[3];
            let ao = as_ + ab * (1.0 - as_);
            let t3 = if tiga { blend_tiga(mode, [b[0], b[1], b[2]], [s[0], s[1], s[2]]) } else { None };
            for c in 0..3 {
                let m = t3.map_or_else(|| blend(mode, b[c], s[c]), |t| t[c]);
                let cs = (1.0 - ab) * s[c] + ab * m;
                b[c] = (as_ * cs + ab * (1.0 - as_) * b[c]) / ao.max(1e-6);
            }
            b[3] = ao;
        }
    });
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
    let (x0, y0, w) = (b.x0, b.y0, b.w as usize);
    per_baris(&mut b.d, w, |y, r| {
        for (x, p) in r.iter_mut().enumerate() {
            let f = op * mk.map(|m| nilai_mask(m, x0 + x as i32, y0 + y as i32)).unwrap_or(1.0);
            if f <= 0.0 {
                continue;
            }
            for c in 0..3 {
                let t = p[c].clamp(0.0, 1.0) * 255.0;
                let i0 = t.floor() as usize;
                let i1 = (i0 + 1).min(255);
                let fr = t - i0 as f32;
                let v = tabel[c][i0] * (1.0 - fr) + tabel[c][i1] * fr;
                p[c] += (v - p[c]) * f;
            }
        }
    });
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

/// Olah tiap baris lalu putar (baris jadi kolom), supaya sapuan tegak secepat sapuan mendatar.
fn baris_putar(a: &[f32], w: usize, h: usize, f: impl Fn(&[f32], &mut [f32]) + Sync) -> Vec<f32> {
    let mut t = vec![0f32; w * h];
    per_baris(&mut t, w, |y, o| f(&a[y * w..(y + 1) * w], o));
    let mut o = vec![0f32; w * h];
    per_baris(&mut o, h, |x, r| {
        for (y, v) in r.iter_mut().enumerate() {
            *v = t[y * w + x];
        }
    });
    o
}

fn blur_kotak(a: &[f32], w: usize, h: usize, r: i32) -> Vec<f32> {
    let sapu = |i: &[f32], o: &mut [f32]| {
        let m = i.len() as i32 - 1;
        let di = |x: i32| i[x.clamp(0, m) as usize];
        let mut s: f32 = (-r..=r).map(di).sum();
        let n = 1.0 / (2 * r + 1) as f32;
        for (x, v) in o.iter_mut().enumerate() {
            *v = (s * n).max(0.0);
            s += di(x as i32 + r + 1) - di(x as i32 - r);
        }
    };
    let t = baris_putar(a, w, h, sapu);
    baris_putar(&t, h, w, sapu)
}

/// perlebar alpha (maksimum di jendela kotak) untuk Spread
fn lebarkan(a: &[f32], w: usize, h: usize, r: i32) -> Vec<f32> {
    let r = r as usize;
    let sapu = |i: &[f32], o: &mut [f32]| {
        // maksimum jendela lewat antrian menurun: tetap cepat walau jendelanya lebar
        let mut q = std::collections::VecDeque::new();
        let n = i.len();
        for x in 0..n + r {
            if x < n {
                while q.back().is_some_and(|&b: &usize| i[b] <= i[x]) {
                    q.pop_back();
                }
                q.push_back(x);
            }
            if x >= r {
                let t = x - r;
                while q.front().is_some_and(|&b| b + r < t) {
                    q.pop_front();
                }
                o[t] = q.front().map_or(0.0, |&b| i[b]);
            }
        }
    };
    let t = baris_putar(a, w, h, sapu);
    baris_putar(&t, h, w, sapu)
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
    // (dicermin: arah jendelanya terbalik, supaya geser kanan tetap ke kanan di layar)
    let (ah, av) = (if pn.balik_h { -1.0 } else { 1.0 }, if pn.balik_v { -1.0 } else { 1.0 });
    let (cx, cy) = ((mw - crop_w) / 2.0 - ah * pn.dx * crop_w, (mh - crop_h) / 2.0 - av * pn.dy * crop_h);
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
    let (u0, v0, u1, v1) = (cx * f, cy * f, (cx + crop_w) * f, (cy + crop_h) * f);
    let (ki, ka) = if pn.balik_h { (u1, u0) } else { (u0, u1) };
    let (at, ba) = if pn.balik_v { (v1, v0) } else { (v0, v1) };
    let ke = [(ki, at), (ka, at), (ka, ba), (ki, ba)];
    let h = homografi(&q, &ke);
    let (bw, x0, y0) = (b.w, b.x0, b.y0);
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
    per_baris(&mut b.d, bw as usize, |y, out| baris(y as i32, out));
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

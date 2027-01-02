//! Mesin layout pola TANPA CorelDRAW.
//!
//! Port dari `D:\APLIKASI\COREL AUTOMATION\layout_engine.py`:
//!   skala uniform box -> per pola: rotasi/mirror/geser -> potong sesuai bentuk pola
//!   -> geser panel depan -> kotak label -> garis potong K100 -> teks <kode> -> JPG CMYK.
//!
//! Tambahan Ivy: setelan per panel dari layar (geser, putar, skala, cermin), dan render
//! per potongan baris (strip) supaya lembar 300 DPI tidak perlu ditaruh utuh di RAM.

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// ============================================================== pola (cache JSON)

#[derive(Debug, Clone, Copy)]
pub enum Seg {
    L([f64; 2], [f64; 2]),
    C([f64; 2], [f64; 2], [f64; 2], [f64; 2]),
}

#[derive(Debug, Clone, Default)]
pub struct Shape {
    pub name: String,
    pub typ: i64,
    pub cx: f64,
    pub cy: f64,
    pub w: f64,
    pub h: f64,
    pub rotation: f64,
    pub fill_type: i64,
    pub outline_type: i64,
    pub outline_w: f64,
    pub segs: Vec<Seg>,
    pub children: Vec<Shape>,
    pub text: String,
    pub font: String,
    pub font_size_pt: f64,
    pub bold: bool,
    pub alignment: i64,
}

fn pt(v: &Value) -> Option<[f64; 2]> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])
}

impl Shape {
    fn from_json(v: &Value) -> Shape {
        let f = |k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
        let i = |k: &str| v.get(k).and_then(|x| x.as_i64()).unwrap_or(0);
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let mut segs = Vec::new();
        if let Some(arr) = v.get("segs").and_then(|x| x.as_array()) {
            for sg in arr {
                let Some(a) = sg.as_array() else { continue };
                match a.first().and_then(|x| x.as_str()) {
                    Some("l") => {
                        if let (Some(p0), Some(p1)) = (a.get(1).and_then(pt), a.get(2).and_then(pt)) {
                            segs.push(Seg::L(p0, p1));
                        }
                    }
                    Some("c") => {
                        let p: Vec<[f64; 2]> = a[1..].iter().filter_map(pt).collect();
                        if p.len() == 4 {
                            segs.push(Seg::C(p[0], p[1], p[2], p[3]));
                        }
                    }
                    _ => {}
                }
            }
        }
        Shape {
            name: s("name"),
            typ: i("type"),
            cx: f("cx"),
            cy: f("cy"),
            w: f("w"),
            h: f("h"),
            rotation: f("rotation"),
            fill_type: i("fill_type"),
            outline_type: i("outline_type"),
            outline_w: f("outline_w"),
            segs,
            children: v
                .get("children")
                .and_then(|x| x.as_array())
                .map(|a| a.iter().map(Shape::from_json).collect())
                .unwrap_or_default(),
            text: s("text"),
            font: s("font"),
            font_size_pt: f("font_size_pt"),
            bold: v.get("bold").and_then(|x| x.as_bool()).unwrap_or(false),
            alignment: v.get("alignment").and_then(|x| x.as_i64()).unwrap_or(1),
        }
    }

    fn leaves<'a>(&'a self, out: &mut Vec<&'a Shape>) {
        if self.children.is_empty() {
            out.push(self);
        } else {
            for c in &self.children {
                c.leaves(out);
            }
        }
    }
}

pub struct Pola {
    pub shapes: Vec<Shape>,
}

impl Pola {
    pub fn baca(jalur: &Path) -> Result<Pola> {
        let teks = std::fs::read_to_string(jalur).with_context(|| format!("Pola tidak ada: {}", jalur.display()))?;
        let v: Value = serde_json::from_str(&teks)?;
        let shapes = v
            .get("shapes")
            .and_then(|x| x.as_array())
            .ok_or_else(|| anyhow!("File pola tidak berisi shapes"))?
            .iter()
            .map(Shape::from_json)
            .collect();
        Ok(Pola { shapes })
    }
}

pub fn clean(name: &str) -> String {
    let mut c: String = name.chars().filter(|c| *c != ' ' && *c != '_').collect::<String>().to_lowercase();
    if !c.starts_with('<') {
        c.insert(0, '<');
    }
    if !c.ends_with('>') {
        c.push('>');
    }
    c
}

/// Satu wadah PowerClip: satu kurva, atau grup berisi beberapa kurva.
#[derive(Clone)]
struct Container<'a> {
    leaves: Vec<&'a Shape>,
    cx: f64,
    cy: f64,
}

fn bbox(leaves: &[&Shape]) -> (f64, f64, f64, f64) {
    let x0 = leaves.iter().map(|l| l.cx - l.w / 2.0).fold(f64::MAX, f64::min);
    let x1 = leaves.iter().map(|l| l.cx + l.w / 2.0).fold(f64::MIN, f64::max);
    let y0 = leaves.iter().map(|l| l.cy - l.h / 2.0).fold(f64::MAX, f64::min);
    let y1 = leaves.iter().map(|l| l.cy + l.h / 2.0).fold(f64::MIN, f64::max);
    (x0, y0, x1, y1)
}

impl<'a> Container<'a> {
    fn new(leaves: Vec<&'a Shape>) -> Self {
        let (x0, y0, x1, y1) = bbox(&leaves);
        Container { leaves, cx: (x0 + x1) / 2.0, cy: (y0 + y1) / 2.0 }
    }
}

fn find_containers<'a>(shapes: &'a [Shape], name: &str) -> Vec<Container<'a>> {
    let target = clean(name);
    let mut found = Vec::new();
    fn walk<'a>(lst: &'a [Shape], target: &str, found: &mut Vec<Container<'a>>) {
        for s in lst {
            if s.typ != 6 && !s.name.is_empty() && clean(&s.name) == target {
                let mut lv = Vec::new();
                s.leaves(&mut lv);
                lv.retain(|l| !l.segs.is_empty());
                if !lv.is_empty() {
                    found.push(Container::new(lv));
                }
            } else if !s.children.is_empty() {
                walk(&s.children, target, found);
            }
        }
    }
    walk(shapes, &target, &mut found);
    found
}

fn flatten(segs: &[Seg], steps: usize) -> Vec<Vec<[f64; 2]>> {
    let mut subs = Vec::new();
    let mut cur: Vec<[f64; 2]> = Vec::new();
    for s in segs {
        let p0 = match s {
            Seg::L(a, _) | Seg::C(a, _, _, _) => *a,
        };
        if let Some(last) = cur.last() {
            if (last[0] - p0[0]).abs() > 1e-4 || (last[1] - p0[1]).abs() > 1e-4 {
                subs.push(std::mem::take(&mut cur));
                cur.push(p0);
            }
        } else {
            cur.push(p0);
        }
        match s {
            Seg::L(_, b) => cur.push(*b),
            Seg::C(a, b, c, d) => {
                for k in 1..=steps {
                    let t = k as f64 / steps as f64;
                    let m = 1.0 - t;
                    cur.push([
                        m * m * m * a[0] + 3.0 * m * m * t * b[0] + 3.0 * m * t * t * c[0] + t * t * t * d[0],
                        m * m * m * a[1] + 3.0 * m * m * t * b[1] + 3.0 * m * t * t * c[1] + t * t * t * d[1],
                    ]);
                }
            }
        }
    }
    if !cur.is_empty() {
        subs.push(cur);
    }
    subs
}

// ============================================================== config

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PieceCfg {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<f64>,
    #[serde(default)]
    pub shift_x: f64,
    #[serde(default)]
    pub shift_y: f64,
    #[serde(default)]
    pub mirror_horizontal: bool,
    #[serde(default)]
    pub mirror_vertical: bool,
    #[serde(default)]
    pub is_front_group: bool,
}

#[derive(Debug, Clone)]
pub struct SizeCfg {
    pub pieces: Vec<(String, PieceCfg)>,
    pub rotation_default: f64,
    pub uniform_w: f64,
    pub uniform_h: f64,
    pub shift_front_cm: f64,
    pub shift_front_target: String,
}

fn merge(base: &mut serde_json::Map<String, Value>, over: &serde_json::Map<String, Value>) {
    for (k, v) in over {
        base.insert(k.clone(), v.clone());
    }
}

/// Sama dengan penggabungan size_profiles di CorelAutomator.
pub fn resolve_size_config(config: &Value, size: &str) -> SizeCfg {
    let size = size.to_uppercase();
    let profiles = config.get("size_profiles").and_then(|x| x.as_object());
    let mut keys = vec![size.clone()];
    if size == "XXL" {
        keys.push("2XL".into());
    } else if size == "2XL" {
        keys.push("XXL".into());
    }
    let empty = serde_json::Map::new();
    let sc = keys
        .iter()
        .find_map(|k| profiles.and_then(|p| p.get(k)).and_then(|x| x.as_object()))
        .unwrap_or(&empty);
    let mut pieces: Vec<(String, serde_json::Map<String, Value>)> = config
        .get("pieces")
        .and_then(|x| x.as_object())
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_object().cloned().unwrap_or_default())).collect())
        .unwrap_or_default();
    if let Some(sp) = sc.get("pieces").and_then(|x| x.as_object()) {
        for (name, val) in sp {
            let val = val.as_object().cloned().unwrap_or_default();
            if let Some(p) = pieces.iter_mut().find(|p| &p.0 == name) {
                merge(&mut p.1, &val);
            } else {
                pieces.push((name.clone(), val));
            }
        }
    }
    let num = |k: &str, d: f64| {
        sc.get(k).and_then(|x| x.as_f64()).or_else(|| config.get(k).and_then(|x| x.as_f64())).unwrap_or(d)
    };
    let txt = |k: &str, d: &str| {
        sc.get(k)
            .and_then(|x| x.as_str())
            .or_else(|| config.get(k).and_then(|x| x.as_str()))
            .unwrap_or(d)
            .to_string()
    };
    SizeCfg {
        pieces: pieces
            .into_iter()
            .map(|(k, v)| (k, serde_json::from_value(Value::Object(v)).unwrap_or_default()))
            .collect(),
        rotation_default: num("rotation_default", 0.0),
        uniform_w: num("uniform_width_cm", 60.0),
        uniform_h: num("uniform_height_cm", 100.0),
        shift_front_cm: num("shift_front_cm", 6.0),
        shift_front_target: txt("shift_front_target", "KANAN"),
    }
}

/// Setelan tambahan per panel dari layar Ivy (di luar config).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Atur {
    /// geser di bidang halaman (cm), +x kanan, +y atas
    pub dx: f64,
    pub dy: f64,
    /// tambahan putaran (derajat)
    pub putar: f64,
    /// pengali skala gambar di panel ini
    pub skala: f64,
    pub balik_h: bool,
    pub balik_v: bool,
    /// panel polos: diisi warna latar mentahan, tanpa motif (mis. belakang polos di mockup)
    #[serde(default)]
    pub polos: bool,
    /// warna isi panel polos (RGB); kosong = warna latar mentahan
    #[serde(default)]
    pub warna: Option<[u8; 3]>,
    /// gambar sumber panel ini: 0 = mentahan utama, 1 = mentahan 2 (mis. belakang beda)
    #[serde(default)]
    pub sumber: u8,
}

impl Default for Atur {
    fn default() -> Self {
        Atur { dx: 0.0, dy: 0.0, putar: 0.0, skala: 1.0, balik_h: false, balik_v: false, polos: false, warna: None, sumber: 0 }
    }
}

pub type AturPanel = BTreeMap<String, Atur>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum IsiTepi {
    /// bagian panel di luar gambar dibiarkan putih
    Kosong,
    /// gambar diulang bercermin kanan-kiri-atas-bawah: sambungan menyatu (seamless)
    #[default]
    Cermin,
    /// gambar diulang (tile) biasa
    Ulang,
}

// ============================================================== warna

pub struct Warna {
    tr: std::sync::Arc<moxcms::Transform8BitExecutor>,
    pub icc: Vec<u8>,
}

impl Warna {
    pub fn baru(icc_cmyk: &Path) -> Result<Warna> {
        let icc = std::fs::read(icc_cmyk).with_context(|| format!("Profil warna tidak ada: {}", icc_cmyk.display()))?;
        let dst = moxcms::ColorProfile::new_from_slice(&icc).map_err(|e| anyhow!("Profil ICC rusak: {e:?}"))?;
        let src = moxcms::ColorProfile::new_srgb();
        let opt = moxcms::TransformOptions {
            rendering_intent: moxcms::RenderingIntent::RelativeColorimetric,
            ..Default::default()
        };
        let tr = src
            .create_transform_8bit(moxcms::Layout::Rgb, &dst, moxcms::Layout::Rgba, opt)
            .map_err(|e| anyhow!("Transform warna gagal: {e:?}"))?;
        Ok(Warna { tr, icc })
    }

    /// RGB (3 kanal) -> CMYK (4 kanal), per baris supaya hemat memori.
    pub fn rgb_ke_cmyk(&self, rgb: &[u8], w: usize, h: usize) -> Result<Vec<u8>> {
        let mut out = vec![0u8; w * h * 4];
        if w == 0 || h == 0 {
            return Ok(out);
        }
        // dibagi per blok baris ke beberapa thread; hasil per piksel tidak berubah
        let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).clamp(1, 8);
        let per = h.div_ceil(n);
        std::thread::scope(|sc| {
            let kerja: Vec<_> = out
                .chunks_mut(per * w * 4)
                .zip(rgb.chunks(per * w * 3))
                .map(|(o, r)| {
                    sc.spawn(move || {
                        for (o, r) in o.chunks_mut(256 * w * 4).zip(r.chunks(256 * w * 3)) {
                            self.tr.transform(r, o).map_err(|e| anyhow!("Konversi CMYK gagal: {e:?}"))?;
                        }
                        anyhow::Ok(())
                    })
                })
                .collect();
            kerja.into_iter().try_for_each(|k| k.join().map_err(|_| anyhow!("Konversi CMYK berhenti"))?)
        })?;
        Ok(out)
    }
}

// ============================================================== susunan (geometri siap render)

#[derive(Clone, Copy, Debug)]
pub struct Affine {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

impl Affine {
    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        (self.a * x + self.b * y + self.c, self.d * x + self.e * y + self.f)
    }
    pub fn mul(&self, o: &Affine) -> Affine {
        Affine {
            a: self.a * o.a + self.b * o.d,
            b: self.a * o.b + self.b * o.e,
            c: self.a * o.c + self.b * o.f + self.c,
            d: self.d * o.a + self.e * o.d,
            e: self.d * o.b + self.e * o.e,
            f: self.d * o.c + self.e * o.f + self.f,
        }
    }
    pub fn inv(&self) -> Affine {
        let det = self.a * self.e - self.b * self.d;
        let (a, b, d, e) = (self.e / det, -self.b / det, -self.d / det, self.a / det);
        Affine { a, b, c: -(a * self.c + b * self.f), d, e, f: -(d * self.c + e * self.f) }
    }
}

/// Satu panel siap ditempel: poligon (px kanvas), invers peta kanvas->sumber.
pub struct Tempel {
    pub nama: String,
    pub poly: Vec<Vec<(f64, f64)>>,
    pub inv: Affine,
    pub y0: i64,
    pub y1: i64,
    /// pusat panel (px kanvas) untuk pegangan geser di layar
    pub pusat: (f64, f64),
    /// putaran panel ini terhadap ukuran acuan (derajat, berlawanan jarum jam)
    pub putar_acuan: f64,
    /// matriks seni -> halaman [a b; c d] (cermin & putar), untuk pencocokan mockup
    pub mm: [f64; 4],
    /// lebar & tinggi kotak daun di halaman (cm)
    pub ukuran: (f64, f64),
    pub polos: bool,
    /// 0 = mentahan utama, 1 = mentahan 2
    pub sumber: u8,
    /// warna isi panel polos (RGB pilihan) dan versi tinta siap lukis (RGBA layar / CMYK cetak)
    pub warna: Option<[u8; 3]>,
    pub isi: Option<[u8; 4]>,
    /// tampilan editorial: matriks linear kanvas asli -> tampilan [a b; c d] (identitas kalau tidak ditata ulang)
    pub tampil: [f64; 4],
    /// bagian linear peta kanvas -> sumber TANPA cermin pilihan user: dipakai tampilan editorial
    /// untuk menegakkan potongan, jadi cermin hanya membalik gambar di dalam panel, bukan polanya.
    pub arah: [f64; 4],
    /// kanvas (px) -> panel tegak (cm dari tengah panel, +y bawah); dasar tempat logo
    pub tegak: Affine,
    /// lebar & tinggi panel saat tegak (cm)
    pub luas: (f64, f64),
    /// nama panel pemilik logonya: di ekspor ikut nama potongan yang tampil di layar
    pub panel_logo: String,
}

/// Ratakan gambar terhadap panelnya, seperti Align di Corel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rata {
    Kiri,
    TengahDatar,
    Kanan,
    Atas,
    TengahTegak,
    Bawah,
}

impl Tempel {
    /// Geseran di layar (px kanvas) -> tambahan dx, dy setelan panel ini (cm, arah ukuran acuan).
    pub fn ke_setelan(&self, lx: f64, ly: f64, ppc: f64) -> (f64, f64) {
        // layar editorial ditegakkan: kembalikan ke arah kanvas asli (q^T)
        let q = self.tampil;
        let (lx, ly) = (q[0] * lx + q[2] * ly, q[1] * lx + q[3] * ly);
        let (gx, gy) = (lx / ppc, -ly / ppc);
        let (s, c) = self.putar_acuan.to_radians().sin_cos();
        (c * gx + s * gy, -s * gx + c * gy)
    }
}

impl Susunan {
    /// Tambahan dx, dy supaya tepi atau tengah gambar tepat di tepi atau tengah panel, menurut yang terlihat di layar.
    /// `bareng` = panel lain yang motifnya menyambung (depan kanan & kiri): keduanya dihitung sebagai satu bidang.
    pub fn ratakan(&self, panel: &str, bareng: Option<&str>, r: Rata) -> Option<(f64, f64)> {
        let t0 = self.tempel.iter().find(|t| t.nama == panel)?;
        let ke_layar = t0.inv.inv();
        let kotak = |titik: &mut dyn Iterator<Item = (f64, f64)>| titik.fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |k, p| (k.0.min(p.0), k.1.min(p.1), k.2.max(p.0), k.3.max(p.1)));
        // potongan lain dibawa ke layar panel yang dipegang lewat gambarnya, jadi letaknya di kain tidak berpengaruh
        let p = kotak(&mut self.tempel.iter().filter(|t| t.nama == panel || bareng == Some(t.nama.as_str())).flat_map(|t| {
            t.poly.iter().flatten().map(move |p| {
                let (u, v) = t.inv.apply(p.0, p.1);
                ke_layar.apply(u, v)
            })
        }));
        let (w, h) = (self.src_w as f64, self.src_h as f64);
        let g = kotak(&mut [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)].into_iter().map(|(u, v)| ke_layar.apply(u, v)));
        let (lx, ly) = match r {
            Rata::Kiri => (p.0 - g.0, 0.0),
            Rata::TengahDatar => ((p.0 + p.2 - g.0 - g.2) / 2.0, 0.0),
            Rata::Kanan => (p.2 - g.2, 0.0),
            Rata::Atas => (0.0, p.1 - g.1),
            Rata::TengahTegak => (0.0, (p.1 + p.3 - g.1 - g.3) / 2.0),
            Rata::Bawah => (0.0, p.3 - g.3),
        };
        Some(t0.ke_setelan(lx, ly, self.ppc))
    }
}

/// Rotasi yang menegakkan potongan, dari peta linear kanvas -> sumber.
fn penegak(arah: &[f64; 4]) -> [f64; 4] {
    let [a, b, d, e] = *arah;
    let th = d.atan2(a);
    if a * e - b * d >= 0.0 {
        [th.cos(), -th.sin(), th.sin(), th.cos()]
    } else {
        let ph = th - std::f64::consts::PI;
        [ph.cos(), ph.sin(), -ph.sin(), ph.cos()]
    }
}

struct Garis {
    pts: Vec<(f64, f64)>,
    tutup: bool,
    hw: f64,
}

struct TeksKode {
    x0: i64,
    y0: i64,
    w: usize,
    h: usize,
    alpha: Vec<u8>,
}

pub struct Susunan {
    pub cw: usize,
    pub ch: usize,
    pub ppc: f64,
    pub tempel: Vec<Tempel>,
    label: Vec<(i64, i64, i64, i64)>,
    garis: Vec<Garis>,
    teks: Vec<TeksKode>,
    pub src_w: usize,
    pub src_h: usize,
    pub catatan: Vec<String>,
    /// ukuran gambar mentahan di kain pada skala 1 (cm)
    pub seni: (f64, f64),
    /// cm halaman kiri & atas (untuk konversi layar <-> cm)
    pub left: f64,
    pub top: f64,
}

pub struct Masukan<'a> {
    pub pola: &'a Pola,
    pub cfg: &'a SizeCfg,
    pub atur: &'a AturPanel,
    pub src_w: usize,
    pub src_h: usize,
    pub dpi: f64,
    pub kode: &'a str,
    /// Pola ukuran acuan (biasanya L). Kalau ada, arah tiap panel dicocokkan ke acuan,
    /// jadi setelan yang dibuat di ukuran acuan ikut benar di ukuran lain walau panelnya diputar.
    pub acuan: Option<&'a Pola>,
}

/// Nama panel yang bisa diatur untuk pola + config ini.
pub fn daftar_panel(pola: &Pola, cfg: &SizeCfg) -> Vec<String> {
    let mut v = Vec::new();
    let keys: Vec<&String> = cfg.pieces.iter().map(|p| &p.0).collect();
    for (name, _) in &cfg.pieces {
        if name == "<KERAH>" && keys.iter().any(|k| *k == "<KERAH_1>" || *k == "<KERAH_2>") {
            continue;
        }
        let ada = !ambil_panel(&pola.shapes, name).is_empty();
        if ada {
            v.push(name.clone());
        }
    }
    v
}

/// Cari panel bernama `name` di pola, termasuk nama gabungan:
/// <DEPAN> = <DEPAN_KANAN> + <DEPAN_KIRI>, <KERAH_1>/<KERAH_2> = <KERAH> ke-1/ke-2.
fn ambil_panel<'a>(shapes: &'a [Shape], name: &str) -> Vec<Container<'a>> {
    if name == "<KERAH_1>" || name == "<KERAH_2>" {
        let c = find_containers(shapes, name);
        if !c.is_empty() {
            return c;
        }
        let idx = if name == "<KERAH_1>" { 0 } else { 1 };
        return find_containers(shapes, "<KERAH>").into_iter().nth(idx).into_iter().collect();
    }
    if name == "<DEPAN>" {
        let c = find_containers(shapes, "<DEPAN>");
        if !c.is_empty() {
            return c;
        }
        let dk = find_containers(shapes, "<DEPAN_KANAN>");
        let dki = find_containers(shapes, "<DEPAN_KIRI>");
        if let (Some(a), Some(b)) = (dk.first(), dki.first()) {
            let mut l = a.leaves.clone();
            l.extend(b.leaves.iter().copied());
            return vec![Container::new(l)];
        }
        return Vec::new();
    }
    find_containers(shapes, name)
}

/// Daun penentu arah sebuah panel: bagian "kanan" kalau ada, selain itu yang terbesar.
fn daun_kunci<'a>(c: &Container<'a>) -> &'a Shape {
    c.leaves
        .iter()
        .find(|l| clean(&l.name).contains("kanan"))
        .or_else(|| c.leaves.iter().max_by(|a, b| (a.w * a.h).total_cmp(&(b.w * b.h))))
        .copied()
        .expect("panel tanpa daun")
}

/// Semua potong sebuah grup panel sebagai satu bentuk (untuk mencocokkan arah grup).
fn bentuk_gabung(c: &Container) -> Shape {
    let (x0, y0, x1, y1) = bbox(&c.leaves);
    let mut s = daun_kunci(c).clone();
    s.segs = c.leaves.iter().flat_map(|l| l.segs.iter().cloned()).collect();
    s.cx = (x0 + x1) / 2.0;
    s.cy = (y0 + y1) / 2.0;
    s.w = x1 - x0;
    s.h = y1 - y0;
    s
}

fn titik_di_dalam(poly: &[Vec<[f64; 2]>], x: f64, y: f64) -> bool {
    let mut dalam = false;
    for sub in poly {
        let n = sub.len();
        for i in 0..n {
            let (a, b) = (sub[i], sub[(i + 1) % n]);
            if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
                dalam = !dalam;
            }
        }
    }
    dalam
}

/// Topeng bentuk panel di kisi N x N (koordinat dinormalkan), setelah diputar k x 90° dan/atau dicermin.
fn topeng(s: &Shape, k: i32, cermin: bool) -> Vec<bool> {
    const N: usize = 40;
    let poly = flatten(&s.segs, 6);
    let r = (s.w.max(s.h) / 2.0).max(1e-6);
    let mut out = Vec::with_capacity(N * N);
    for j in 0..N {
        for i in 0..N {
            let u = -1.05 + 2.1 * (i as f64 + 0.5) / N as f64;
            let v = -1.05 + 2.1 * (j as f64 + 0.5) / N as f64;
            // titik di bingkai yang sudah diputar -> bingkai asli (putar balik)
            let (mut x, y) = match k.rem_euclid(4) {
                0 => (u, v),
                1 => (v, -u),
                2 => (-u, -v),
                _ => (-v, u),
            };
            if cermin {
                x = -x;
            }
            out.push(titik_di_dalam(&poly, s.cx + x * r, s.cy + y * r));
        }
    }
    out
}

/// Pecah bentuk ber-subjalur menjadi bentuk-bentuk tunggal.
fn pecah_subjalur(s: &Shape) -> Vec<Shape> {
    let mut grup: Vec<Vec<Seg>> = Vec::new();
    let mut akhir: Option<[f64; 2]> = None;
    for g in &s.segs {
        let (a, b) = match g {
            Seg::L(a, b) => (*a, *b),
            Seg::C(a, _, _, b) => (*a, *b),
        };
        let lanjut = akhir.map(|e| (e[0] - a[0]).abs() < 1e-3 && (e[1] - a[1]).abs() < 1e-3).unwrap_or(false);
        if !lanjut {
            grup.push(Vec::new());
        }
        grup.last_mut().unwrap().push(g.clone());
        akhir = Some(b);
    }
    grup.into_iter()
        .filter_map(|segs| {
            let pts: Vec<[f64; 2]> = flatten(&segs, 6).into_iter().flatten().collect();
            if pts.len() < 3 {
                return None;
            }
            let x0 = pts.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
            let x1 = pts.iter().map(|p| p[0]).fold(f64::MIN, f64::max);
            let y0 = pts.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
            let y1 = pts.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
            Some(Shape { segs, cx: (x0 + x1) / 2.0, cy: (y0 + y1) / 2.0, w: x1 - x0, h: y1 - y0, ..s.clone() })
        })
        .collect()
}

/// Potongan `ini` dicocokkan ke salah satu subjalur bentuk acuan.
/// Hasil: (putaran relatif, geser pusat gambar dari pusat potongan) supaya bagian gambarnya sama dengan di acuan.
fn cocok_potongan(ini: &Shape, acuan: &[&Shape], pusat_acuan: (f64, f64)) -> Option<(f64, (f64, f64))> {
    // calon: tiap daun kelompok acuan, atau subjalur kalau acuan hanya satu bentuk
    let subs: Vec<Shape> = if acuan.len() >= 2 { acuan.iter().map(|s| (*s).clone()).collect() } else { acuan.first().map(|s| pecah_subjalur(s)).unwrap_or_default() };
    if subs.len() < 2 {
        return None;
    }
    let t = topeng(ini, 0, false);
    let mut terbaik: Option<(f64, usize, i32)> = None;
    for (i, sb) in subs.iter().enumerate() {
        for k in 0..4 {
            let r = topeng(sb, k, false);
            let (mut irisan, mut gabung) = (0usize, 0usize);
            for (a, b) in t.iter().zip(&r) {
                irisan += (*a && *b) as usize;
                gabung += (*a || *b) as usize;
            }
            let skor = irisan as f64 / gabung.max(1) as f64;
            if terbaik.map(|b| skor > b.0).unwrap_or(true) {
                terbaik = Some((skor, i, k));
            }
        }
    }
    let (_, i, k) = terbaik?;
    if std::env::var("IVY_DEBUG").is_ok() {
        for (j, sb) in subs.iter().enumerate() {
            let sk: Vec<String> = (0..4)
                .map(|kk| {
                    let r = topeng(sb, kk, false);
                    let (mut a, mut b) = (0usize, 0usize);
                    for (x, y) in t.iter().zip(&r) {
                        a += (*x && *y) as usize;
                        b += (*x || *y) as usize;
                    }
                    format!("{:.3}", a as f64 / b.max(1) as f64)
                })
                .collect();
            eprintln!("cocok_potongan ini ({:.0},{:.0}) sub{j} skor {:?} -> pilih sub{i} k{k}", ini.cx, ini.cy, sk);
        }
    }
    let sb = &subs[i];
    // pusat gambar di acuan relatif ke pusat subjalur, diskalakan ke ukuran potongan ini
    let f = ini.w.max(ini.h) / sb.w.max(sb.h).max(1e-6);
    let (ox, oy) = ((pusat_acuan.0 - sb.cx) * f, (pusat_acuan.1 - sb.cy) * f);
    let rel = k as f64 * 90.0;
    let (c, s) = (rel.to_radians().cos(), rel.to_radians().sin());
    Some((rel, (c * ox - s * oy, s * ox + c * oy)))
}

/// Titik berat bentuk relatif ke pusat kotaknya, dinormalkan ke setengah sisi terpanjang.
fn titik_berat(s: &Shape) -> (f64, f64) {
    let (mut luas, mut mx, mut my) = (0.0, 0.0, 0.0);
    for sub in pecah_subjalur(s) {
        let pts: Vec<[f64; 2]> = flatten(&sub.segs, 6).into_iter().flatten().collect();
        let (mut a, mut x, mut y) = (0.0, 0.0, 0.0);
        for i in 0..pts.len() {
            let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
            let (px, py, qx, qy) = (p[0] - s.cx, p[1] - s.cy, q[0] - s.cx, q[1] - s.cy);
            let c = px * qy - qx * py;
            a += c / 2.0;
            x += (px + qx) * c / 6.0;
            y += (py + qy) * c / 6.0;
        }
        let t = if a < 0.0 { -1.0 } else { 1.0 };
        luas += a * t;
        mx += x * t;
        my += y * t;
    }
    let r = (s.w.max(s.h) / 2.0).max(1e-6) * luas.max(1e-9);
    (mx / r, my / r)
}

/// Berapa derajat (kelipatan 90, berlawanan jarum jam) panel `ini` diputar dibanding panel `acuan`.
fn putaran_relatif(ini: &Shape, acuan: &Shape) -> f64 {
    if std::ptr::eq(ini, acuan) {
        return 0.0;
    }
    let t = topeng(ini, 0, false);
    let mut terbaik = (f64::MIN, 0);
    let mut per_arah = [f64::MIN; 4];
    for cermin in [false, true] {
        for k in 0..4 {
            let r = topeng(acuan, k, cermin);
            let (mut irisan, mut gabung) = (0usize, 0usize);
            for (a, b) in t.iter().zip(&r) {
                irisan += (*a && *b) as usize;
                gabung += (*a || *b) as usize;
            }
            // utamakan cocok tanpa cermin bila sama baiknya
            let skor = irisan as f64 / gabung.max(1) as f64 - if cermin { 0.02 } else { 0.0 };
            per_arah[k as usize] = per_arah[k as usize].max(skor);
            if skor > terbaik.0 {
                terbaik = (skor, k);
            }
        }
    }
    // potongan panjang tipis (mis. plaket): lekuk ujungnya lebih kecil dari satu kotak kisi, jadi arah
    // sebaliknya sama kuat. Ditentukan dari titik beratnya; bentuk yang benar-benar simetris dibiarkan.
    let lawan = (terbaik.1 + 2) % 4;
    if terbaik.0 - per_arah[lawan as usize] < 0.03 {
        let (a, b) = (titik_berat(ini), titik_berat(acuan));
        let (c, s) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][terbaik.1 as usize];
        let searah = a.0 * (c * b.0 - s * b.1) + a.1 * (s * b.0 + c * b.1);
        if searah < -1e-6 {
            return lawan as f64 * 90.0;
        }
    }
    terbaik.1 as f64 * 90.0
}

/// Tulis atur_bawaan.json untuk set baru: arah motif tiap panel disalin dari set contoh yang sudah benar
/// (mis. KEMEJA LEBAR REVISI), lalu ditambah putaran potongan baru terhadap potongan contoh (dicocokkan dari bentuknya).
pub fn buat_arah_bawaan(data: &Path, set: &str, set_contoh: &str) -> Result<Vec<String>> {
    let fc = data.join("pola").join(set_contoh);
    let fb = data.join("pola").join(set);
    let contoh = Pola::baca(&fc.join(format!("{}.json", ukuran_acuan(&fc).context("set contoh kosong")?)))?;
    let baru = Pola::baca(&fb.join(format!("{}.json", ukuran_acuan(&fb).context("set baru kosong")?)))?;
    let v: Value = serde_json::from_str(&std::fs::read_to_string(fc.join("atur_bawaan.json"))?)?;
    let semua = v.get("*").and_then(|x| x.as_object()).context("atur_bawaan contoh tanpa \"*\"")?;
    let mut keluar = serde_json::Map::new();
    let mut log = Vec::new();
    for (nama, at) in semua {
        let a = ambil_panel(&baru.shapes, nama);
        let c = ambil_panel(&contoh.shapes, nama);
        let mut at = at.clone();
        if let (Some(a), Some(c)) = (a.first(), c.first()) {
            let rel = putaran_relatif(daun_kunci(a), daun_kunci(c));
            let putar = at.get("putar").and_then(|x| x.as_f64()).unwrap_or(0.0);
            let p = (putar + rel).rem_euclid(360.0);
            at["putar"] = serde_json::json!(p);
            log.push(format!("{nama}: putar {putar} + {rel} = {p}"));
        } else {
            log.push(format!("{nama}: tidak ada di salah satu set, disalin apa adanya"));
        }
        keluar.insert(nama.clone(), at);
    }
    let mut akar = serde_json::Map::new();
    akar.insert("*".into(), Value::Object(keluar));
    std::fs::write(fb.join("atur_bawaan.json"), serde_json::to_string(&Value::Object(akar))?)?;
    Ok(log)
}

/// Config otomatis untuk set pola yang tidak punya config sendiri: semua panel bernama, tanpa putaran bawaan.
pub fn config_otomatis(pola: &Pola, dasar: &Value) -> SizeCfg {
    let mut cfg = resolve_size_config(&serde_json::json!({}), "");
    for k in ["uniform_width_cm", "uniform_height_cm", "shift_front_cm"] {
        if let Some(v) = dasar.get(k).and_then(|x| x.as_f64()) {
            match k {
                "uniform_width_cm" => cfg.uniform_w = v,
                "uniform_height_cm" => cfg.uniform_h = v,
                _ => cfg.shift_front_cm = v,
            }
        }
    }
    let mut nama: Vec<String> = Vec::new();
    fn kumpul(lst: &[Shape], nama: &mut Vec<String>) {
        for s in lst {
            let n = s.name.trim();
            if s.typ != 6 && n.starts_with('<') && n.ends_with('>') && !clean(n).contains("kode") {
                if !nama.iter().any(|x| clean(x) == clean(n)) {
                    nama.push(n.to_uppercase());
                }
            } else {
                kumpul(&s.children, nama);
            }
        }
    }
    kumpul(&pola.shapes, &mut nama);
    // dua potong kerah diatur sendiri-sendiri (kanan & kiri)
    if let Some(i) = nama.iter().position(|n| n == "<KERAH>") {
        if find_containers(&pola.shapes, "<KERAH>").len() >= 2 {
            nama.splice(i..=i, ["<KERAH_1>".to_string(), "<KERAH_2>".to_string()]);
        }
    }
    // depan kanan & kiri diatur terpisah: di pola hemat letaknya berjauhan
    let mut pieces = Vec::new();
    let urut = ["<BELAKANG>", "<DEPAN_KANAN>", "<DEPAN_KIRI>", "<LENGAN_KANAN>", "<LENGAN_KIRI>", "<PELAPIS>", "<KERAH>", "<KERAH_1>", "<KERAH_2>"];
    nama.sort_by_key(|n| urut.iter().position(|u| clean(u) == clean(n)).unwrap_or(99));
    for n in nama {
        let pc = PieceCfg::default();
        pieces.push((n, pc));
    }
    cfg.pieces = pieces;
    cfg
}

/// Config untuk satu set + ukuran, dan ukuran acuan bila set ini memakai mode otomatis.
/// - set punya `config.json` sendiri di foldernya -> pakai itu (atau mode otomatis bila berisi "otomatis": true);
/// - set milik toko -> pakai config toko;
/// - set lain -> mode otomatis: arah panel dicocokkan ke ukuran acuan (L).
pub fn siapkan_set(data: &Path, set: &str, set_toko: &str, config_toko: &Value, pola: &Pola, size: &str) -> Result<(SizeCfg, Option<(String, String)>)> {
    let folder = data.join("pola").join(set);
    let sendiri = folder.join("config.json");
    if sendiri.exists() {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&sendiri)?)?;
        // {"otomatis": true} = arah panel dicocokkan ke ukuran acuan, angka lain dari config ini/toko
        if v.get("otomatis").and_then(|x| x.as_bool()).unwrap_or(false) {
            let mut dasar = config_toko.clone();
            if let (Some(d), Some(o)) = (dasar.as_object_mut(), v.as_object()) {
                for (k, x) in o {
                    d.insert(k.clone(), x.clone());
                }
            }
            return Ok((config_otomatis(pola, &dasar), acuan_set(data, set)));
        }
        return Ok((resolve_size_config(&v, size), None));
    }
    if set == set_toko {
        return Ok((resolve_size_config(config_toko, size), None));
    }
    Ok((config_otomatis(pola, config_toko), acuan_set(data, set)))
}

/// Susunan pola tampilan (set tanpa HEMAT) di ukuran yang sama: persis yang dilihat user di layar.
#[allow(clippy::too_many_arguments)]
pub fn susun_tampilan(data: &Path, set: &str, set_toko: &str, config_toko: &Value, size: &str, atur: &AturPanel, src_w: usize, src_h: usize, dpi: f64, kode: &str) -> Option<Susunan> {
    let t = set_tampilan(data, set)?;
    let jalur = jalur_pola(data, &t, size);
    if !jalur.exists() {
        return None;
    }
    let pola = Pola::baca(&jalur).ok()?;
    let (cfg, acuan) = siapkan_set(data, &t, set_toko, config_toko, &pola, size).ok()?;
    let acuan = match acuan {
        Some((s, u)) => Some(Pola::baca(&jalur_pola(data, &s, &u)).ok()?),
        None => None,
    };
    susun(&Masukan { pola: &pola, cfg: &cfg, atur, src_w, src_h, dpi, kode, acuan: acuan.as_ref() }).ok()
}

fn di_dalam_tp(poly: &[Vec<(f64, f64)>], x: f64, y: f64) -> bool {
    let mut dalam = false;
    for sub in poly {
        let n = sub.len();
        let mut j = n.wrapping_sub(1);
        for i in 0..n {
            let (a, b) = (sub[i], sub[j]);
            if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
                dalam = !dalam;
            }
            j = i;
        }
    }
    dalam
}

fn kotak_tp(poly: &[Vec<(f64, f64)>]) -> (f64, f64, f64, f64) {
    let mut k = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for p in poly.iter().flatten() {
        k = (k.0.min(p.0), k.1.min(p.1), k.2.max(p.0), k.3.max(p.1));
    }
    k
}

/// Ekspor = tampilan: isi gambar tiap potongan ekspor disalin dari potongan yang sama di susunan tampilan
/// (dicocokkan lewat nama + bentuk, 4 putaran x cermin). Semua yang diatur user di layar ikut persis.
pub fn ikut_tampilan(sus: &mut Susunan, tampil: &Susunan) {
    const N: usize = 96;
    let mut dipakai = vec![false; tampil.tempel.len()];
    let mut gagal = Vec::new();
    for e in sus.tempel.iter_mut() {
        let ke = kotak_tp(&e.poly);
        let (we, he) = (ke.2 - ke.0, ke.3 - ke.1);
        let ce = ((ke.0 + ke.2) / 2.0, (ke.1 + ke.3) / 2.0);
        // titik sampel di kotak potongan ekspor (sedikit lebih lebar)
        let mut sampel = Vec::with_capacity(N * N);
        for j in 0..N {
            for i in 0..N {
                let x = ke.0 - 0.03 * we + 1.06 * we * (i as f64 + 0.5) / N as f64;
                let y = ke.1 - 0.03 * he + 1.06 * he * (j as f64 + 0.5) / N as f64;
                sampel.push((x, y, di_dalam_tp(&e.poly, x, y)));
            }
        }
        let mut terbaik: Option<(f64, usize, [f64; 4], (f64, f64))> = None;
        let mut jejak: Vec<(f64, usize, usize, bool)> = Vec::new();
        for (ci, c) in tampil.tempel.iter().enumerate() {
            let sama_nama = c.nama == e.nama || (c.nama.starts_with("<KERAH") && e.nama.starts_with("<KERAH"));
            if !sama_nama {
                continue;
            }
            let kc = kotak_tp(&c.poly);
            let cc = ((kc.0 + kc.2) / 2.0, (kc.1 + kc.3) / 2.0);
            let (wc, hc) = (kc.2 - kc.0, kc.3 - kc.1);
            for k in 0..4 {
                for cermin in [false, true] {
                    // R: tampilan -> ekspor; Rt: ekspor -> tampilan
                    let (cs, sn) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][k];
                    let fx = if cermin { -1.0 } else { 1.0 };
                    let r = [cs * fx, -sn, sn * fx, cs];
                    // ukuran setelah diputar harus mirip
                    let (wr, hr) = if k % 2 == 0 { (wc, hc) } else { (hc, wc) };
                    if (wr - we).abs() > 0.04 * we.max(1.0) + 2.0 || (hr - he).abs() > 0.04 * he.max(1.0) + 2.0 {
                        continue;
                    }
                    let (mut irisan, mut gabung) = (0usize, 0usize);
                    for &(x, y, a) in &sampel {
                        let (dx, dy) = (x - ce.0, y - ce.1);
                        let (px, py) = (r[0] * dx + r[2] * dy + cc.0, r[1] * dx + r[3] * dy + cc.1);
                        let b = di_dalam_tp(&c.poly, px, py);
                        irisan += (a && b) as usize;
                        gabung += (a || b) as usize;
                    }
                    let mut skor = irisan as f64 / gabung.max(1) as f64;
                    if cermin {
                        skor -= 0.01;
                    }
                    if dipakai[ci] {
                        skor -= 0.005;
                    }
                    jejak.push((skor, ci, k, cermin));
                    if terbaik.map(|t| skor > t.0).unwrap_or(true) {
                        terbaik = Some((skor, ci, r, cc));
                    }
                }
            }
        }
        if cfg!(debug_assertions) && std::env::var("IVY_DEBUG_IKUT").is_ok() {
            jejak.sort_by(|a, b| b.0.total_cmp(&a.0));
            let t: Vec<String> = jejak.iter().take(4).map(|j| format!("{:.3}#{}r{}{}", j.0, j.1, j.2 * 90, if j.3 { "C" } else { "" })).collect();
            println!("  {} {:.1}x{:.1} | {}", e.nama, we / sus.ppc, he / sus.ppc, t.join(" "));
        }
        match terbaik {
            Some((skor, ci, r, cc)) if skor > 0.85 => {
                dipakai[ci] = true;
                let c = &tampil.tempel[ci];
                // titik ekspor q -> tampilan p = Rt (q - ce) + cc -> gambar c.inv(p)
                let rt = [r[0], r[2], r[1], r[3]];
                let l = [c.inv.a, c.inv.b, c.inv.d, c.inv.e];
                let m = [l[0] * rt[0] + l[1] * rt[2], l[0] * rt[1] + l[1] * rt[3], l[2] * rt[0] + l[3] * rt[2], l[2] * rt[1] + l[3] * rt[3]];
                let o = (cc.0 - (rt[0] * ce.0 + rt[1] * ce.1), cc.1 - (rt[2] * ce.0 + rt[3] * ce.1));
                e.inv = Affine { a: m[0], b: m[1], c: l[0] * o.0 + l[1] * o.1 + c.inv.c, d: m[2], e: m[3], f: l[2] * o.0 + l[3] * o.1 + c.inv.f };
                // logo menempati titik yang sama di potongannya
                e.tegak = c.tegak.mul(&Affine { a: rt[0], b: rt[1], c: o.0, d: rt[2], e: rt[3], f: o.1 });
                e.luas = c.luas;
                e.panel_logo = c.panel_logo.clone();
                e.polos = c.polos;
                e.sumber = c.sumber;
                e.warna = c.warna;
                e.isi = c.isi;
            }
            _ => gagal.push(e.nama.clone()),
        }
    }
    if !gagal.is_empty() {
        sus.catatan.push(format!("Tidak cocok dengan tampilan (pakai arah otomatis): {}", gagal.join(", ")));
    }
}

/// Tes: beda isi tiap potongan `s` dengan potongan yang sama di ukuran acuan `a`.
/// Hasil: (nama, beda arah/skala 0..2, geser pusat gambar dalam cm).
#[cfg(debug_assertions)]
pub fn beda_dengan_acuan(s: &Susunan, a: &Susunan) -> Vec<(String, f64, f64)> {
    const N: usize = 48;
    let topeng = |t: &Tempel, k: usize| -> Vec<bool> {
        let b = kotak_tp(&t.poly);
        let (cx, cy) = ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0);
        let (c, d) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][k];
        // kotak dinormalkan supaya ukuran beda tetap bisa dibandingkan; k = potongan diputar dulu
        let (w, h) = if k % 2 == 0 { (b.2 - b.0, b.3 - b.1) } else { (b.3 - b.1, b.2 - b.0) };
        (0..N * N)
            .map(|i| {
                let (x, y) = (((i % N) as f64 + 0.5) / N as f64 - 0.5, ((i / N) as f64 + 0.5) / N as f64 - 0.5);
                let (x, y) = (x * w, y * h);
                di_dalam_tp(&t.poly, cx + c * x + d * y, cy - d * x + c * y)
            })
            .collect()
    };
    let mut out = Vec::new();
    let mut ke: BTreeMap<String, usize> = BTreeMap::new();
    for e in &s.tempel {
        let n = ke.entry(e.nama.clone()).or_default();
        let calon: Vec<&Tempel> = a.tempel.iter().filter(|t| t.nama == e.nama).collect();
        *n += 1;
        let me = topeng(e, 0);
        let mut hasil: Vec<(f64, f64, f64)> = Vec::new();
        for c in &calon {
            for k in 0..4 {
                let mc = topeng(c, k);
                let (mut i, mut g) = (0, 0);
                for (x, y) in me.iter().zip(&mc) {
                    i += (*x && *y) as usize;
                    g += (*x || *y) as usize;
                }
                let (co, d) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][k];
                // isi di titik tengah + v pada e = isi di titik tengah + R v pada c
                let (l, m) = (&c.inv, &e.inv);
                let h = [l.a * co - l.b * d, l.a * d + l.b * co, l.d * co - l.e * d, l.d * d + l.e * co];
                let norma = (l.a.powi(2) + l.d.powi(2)).sqrt();
                let lin = [(m.a, h[0]), (m.b, h[1]), (m.d, h[2]), (m.e, h[3])].iter().map(|(x, y)| ((x - y) / norma).abs()).fold(0.0, f64::max);
                let pus = |t: &Tempel| {
                    let b = kotak_tp(&t.poly);
                    t.inv.apply((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
                };
                let (p, q) = (pus(e), pus(c));
                let geser = ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt() / norma / s.ppc;
                hasil.push((i as f64 / g.max(1) as f64, lin, geser));
            }
        }
        let maks = hasil.iter().map(|h| h.0).fold(0.0, f64::max);
        // bentuk simetris punya beberapa arah sah: ambil yang paling cocok isinya
        if let Some(h) = hasil.iter().filter(|h| h.0 > maks - 0.015).min_by(|x, y| (x.1 * 100.0 + x.2).total_cmp(&(y.1 * 100.0 + y.2))) {
            out.push((e.nama.clone(), h.1, h.2));
        }
    }
    out
}

/// Set "X HEMAT" ditampilkan & diatur memakai set "X" (lebih mudah dibaca); ekspornya tetap HEMAT.
pub fn set_tampilan(data: &Path, set: &str) -> Option<String> {
    let t = set.strip_suffix(" HEMAT")?;
    data.join("pola").join(t).join("L.json").exists().then(|| t.to_string())
}

/// Acuan arah panel: (set, ukuran). Set HEMAT memakai set tampilannya, jadi hasilnya sama dengan pratinjau.
fn acuan_set(data: &Path, set: &str) -> Option<(String, String)> {
    let s = set_tampilan(data, set).unwrap_or_else(|| set.to_string());
    ukuran_acuan(&data.join("pola").join(&s)).map(|u| (s, u))
}

/// Ukuran acuan sebuah set pola: L kalau ada, selain itu ukuran pertama.
/// ACUAN.json = lembar L sebelum polanya diganti. Hanya patokan arah, tidak pernah dicetak: susunan lembar
/// baru boleh diputar, tetapi setelan desain yang sudah tersimpan tetap dibaca di arah lembar lama.
pub fn ukuran_acuan(folder_pola: &Path) -> Option<String> {
    if folder_pola.join("ACUAN.json").exists() {
        return Some("ACUAN".into());
    }
    let u = ukuran_tersedia(folder_pola);
    if u.iter().any(|x| x == "L") { Some("L".into()) } else { u.first().cloned() }
}

pub fn susun(m: &Masukan) -> Result<Susunan> {
    let shapes = &m.pola.shapes;
    let sc = m.cfg;
    let (w, h) = (m.src_w as f64, m.src_h as f64);
    let scale = (sc.uniform_w / w).max(sc.uniform_h / h);
    let (art_w, art_h) = (w * scale, h * scale);
    let mut catatan = vec![format!(
        "Gambar {}x{} px -> {:.1} x {:.1} cm (~{:.0} DPI efektif)",
        m.src_w,
        m.src_h,
        art_w,
        art_h,
        w / art_w * 2.54
    )];

    let keys: Vec<String> = sc.pieces.iter().map(|p| p.0.clone()).collect();
    let belakang = find_containers(shapes, "<BELAKANG>").into_iter().next();
    // (leaf, nama panel, matriks seni 2x2 [a b; c d], pusat, skala tambahan)
    struct Job<'a> {
        leaf: &'a Shape,
        nama: String,
        m: [f64; 4],
        /// m tanpa cermin dari setelan user
        m0: [f64; 4],
        /// m0 dengan putaran user dibulatkan ke 90 derajat: miring sedikit pada motif tidak memiringkan logo
        ml: [f64; 4],
        center: [f64; 2],
        k: f64,
        rel: f64,
        polos: bool,
        warna: Option<[u8; 3]>,
        sumber: u8,
    }
    let mut jobs: Vec<Job> = Vec::new();
    let mut moves: Vec<(*const Shape, f64, f64)> = Vec::new();

    for (name, pc) in &sc.pieces {
        if name == "<KERAH>" && keys.iter().any(|k| k == "<KERAH_1>" || k == "<KERAH_2>") {
            continue;
        }
        let conts = ambil_panel(shapes, name);
        let acuan_conts = m.acuan.map(|p| ambil_panel(&p.shapes, name)).unwrap_or_default();
        if conts.is_empty() {
            if name != "<BELAKANG_ATAS>" {
                catatan.push(format!("Peringatan: pola {name} tidak ditemukan."));
            }
            continue;
        }
        // kerah yang dipisah memakai setelan lama <KERAH> selama belum diatur sendiri
        let at = m
            .atur
            .get(name)
            .or_else(|| if name.starts_with("<KERAH_") { m.atur.get("<KERAH>") } else { None })
            .copied()
            .unwrap_or_default();
        let (lsx, lsy) = (pc.shift_x, pc.shift_y);
        for cont in &conts {
            // putaran panel ini terhadap panel yang sama di ukuran acuan
            // acuan menyimpan beberapa potong sebagai satu bentuk (mis. pelapis kanan+kiri di REVISI),
            // di sini terpisah: cocokkan ke potongan yang sesuai supaya arah & bagian gambarnya sama.
            let pecahan = if conts.len() >= 2 && acuan_conts.len() == 1 {
                cocok_potongan(daun_kunci(cont), &acuan_conts[0].leaves, (acuan_conts[0].cx, acuan_conts[0].cy))
            } else {
                None
            };
            let rel = match pecahan {
                Some((r, _)) => r,
                None => acuan_conts
                    .first()
                    .map(|r| {
                        let lama = putaran_relatif(daun_kunci(cont), daun_kunci(r));
                        // panel berupa grup beberapa potong (mis. pelapis kanan+kiri): satu potong saja bisa
                        // simetris sehingga arahnya ganda; cocokkan bentuk gabungan grupnya.
                        let baru = if cont.leaves.len() >= 2 && cont.leaves.len() == r.leaves.len() {
                            putaran_relatif(&bentuk_gabung(cont), &bentuk_gabung(r))
                        } else {
                            lama
                        };
                        if std::env::var("IVY_DEBUG_REL").is_ok() && baru != lama {
                            eprintln!("REL {name}: satu potong {lama} -> grup {baru}");
                        }
                        baru
                    })
                    .unwrap_or(0.0),
            };
            let angle = pc.rotation.unwrap_or(sc.rotation_default) + at.putar + rel;
            let rad = angle.to_radians();
            let (cs, sn) = (rad.cos(), rad.sin());
            let (rc, rs) = (rel.to_radians().cos(), rel.to_radians().sin());
            // setelan user (putar lalu cermin) berlaku di arah ukuran acuan, baru setelah itu ikut putaran
            // panel di kain. Kalau cermin dihitung paling akhir, kanan-kiri jadi atas-bawah di panel yang diputar 90.
            let (ca, sa) = ((angle - rel).to_radians().cos(), (angle - rel).to_radians().sin());
            let putar_kain = |f: [f64; 4]| [rc * f[0] - rs * f[2], rc * f[1] - rs * f[3], rs * f[0] + rc * f[2], rs * f[1] + rc * f[3]];
            let fh = if pc.mirror_horizontal ^ at.balik_h { -1.0 } else { 1.0 };
            let fv = if pc.mirror_vertical ^ at.balik_v { -1.0 } else { 1.0 };
            // M = R(kain) @ F @ R(user)
            let ma = [fh * ca, -fh * sa, fv * sa, fv * ca];
            let mm = putar_kain(ma);
            let (gh, gv) = (if pc.mirror_horizontal { -1.0 } else { 1.0 }, if pc.mirror_vertical { -1.0 } else { 1.0 });
            let m0 = putar_kain([gh * ca, -gh * sa, gv * sa, gv * ca]);
            let ml = {
                let (sl, cl) = (pc.rotation.unwrap_or(sc.rotation_default) + (at.putar / 90.0).round() * 90.0).to_radians().sin_cos();
                putar_kain([gh * cl, -gh * sl, gv * sl, gv * cl])
            };
            let yoke = name == "<BELAKANG_ATAS>" && belakang.is_some();
            let mut align = [cont.cx, if yoke { belakang.as_ref().unwrap().cy } else { cont.cy }];
            if let Some((_, (ox, oy))) = pecahan {
                align = [cont.cx + ox, cont.cy + oy];
            }
            let shift = if name == "<BELAKANG_ATAS>" { [lsx, lsy] } else { [cs * lsx - sn * lsy, sn * lsx + cs * lsy] };
            let mut center = align;
            if yoke && angle != 0.0 {
                let (ax, ay) = (align[0] - cont.cx, align[1] - cont.cy);
                center = [cont.cx + cs * ax - sn * ay, cont.cy + sn * ax + cs * ay];
            }
            if shift[0] != 0.0 || shift[1] != 0.0 {
                center = [align[0] + shift[0], align[1] + shift[1]];
            }
            // badan depan dua potong terpisah: gambar bersambung di garis tengah depan.
            // KANAN (kiri di mockup) memuat bagian kiri gambar, KIRI bagian kanan; lebihan kancing = setengah shift_front_cm.
            let pisah = keys.iter().any(|k| k == "<DEPAN_KANAN>") && keys.iter().any(|k| k == "<DEPAN_KIRI>");
            if pisah && (name == "<DEPAN_KANAN>" || name == "<DEPAN_KIRI>") {
                let l = daun_kunci(cont);
                // lebar & tinggi seperti di ukuran acuan, supaya pilihannya sama walau panel diputar di kain
                let (lw, lh) = if rs.abs() > 0.5 { (l.h, l.w) } else { (l.w, l.h) };
                let lebar = if ma[0].abs() > 0.5 { lw } else { lh };
                let tanda = if name == "<DEPAN_KANAN>" { -1.0 } else { 1.0 };
                let px = tanda * (lebar / 2.0 - sc.shift_front_cm / 2.0);
                center[0] += mm[0] * px;
                center[1] += mm[2] * px;
            }
            // geseran dari layar ada di arah ukuran acuan: putar ikut panelnya
            center[0] += rc * at.dx - rs * at.dy;
            center[1] += rs * at.dx + rc * at.dy;
            for leaf in &cont.leaves {
                jobs.push(Job { leaf, nama: name.clone(), m: mm, m0, ml, center, k: at.skala.max(0.05), rel, polos: at.polos, warna: at.warna, sumber: at.sumber });
            }
            if pc.is_front_group {
                let kan = cont.leaves.iter().find(|l| clean(&l.name) == "<depankanan>");
                let kir = cont.leaves.iter().find(|l| clean(&l.name) == "<depankiri>");
                if let (Some(kan), Some(kir)) = (kan, kir) {
                    let tgt = sc.shift_front_target.to_uppercase();
                    let (mv, lain) = if tgt.contains("KIRI") {
                        (*kir, *kan)
                    } else if tgt.contains("KANAN") {
                        (*kan, *kir)
                    } else if kan.cy > kir.cy {
                        (*kir, *kan)
                    } else {
                        (*kan, *kir)
                    };
                    // arah menjauhi panel satunya, di sumbu yang dominan (aman untuk pola diputar 90°)
                    let (dx, dy) = (mv.cx - lain.cx, mv.cy - lain.cy);
                    let s = sc.shift_front_cm;
                    let geser = if dx.abs() >= dy.abs() {
                        (if dx >= 0.0 { s } else { -s }, 0.0)
                    } else {
                        (0.0, if dy >= 0.0 { s } else { -s })
                    };
                    moves.push((mv as *const Shape, geser.0, geser.1));
                }
            }
        }
    }
    let moved = |leaf: &Shape| -> (f64, f64) {
        moves.iter().find(|(p, _, _)| std::ptr::eq(*p, leaf)).map(|(_, x, y)| (*x, *y)).unwrap_or((0.0, 0.0))
    };

    // objek statis: kotak label putih, bingkai, teks <kode>
    let (mut labels, mut frames, mut texts) = (Vec::new(), Vec::new(), Vec::new());
    for s in shapes {
        if s.typ == 6 && clean(if s.name.is_empty() { &s.text } else { &s.name }).contains("kode") {
            texts.push(s);
        } else if s.name.trim().starts_with('<') {
            // panel berbentuk kotak (kerah koko 50 x 12) bukan kotak label: jangan ditimpa putih
        } else if s.typ == 1 && s.fill_type == 1 && !s.segs.is_empty() {
            labels.push(s);
        } else if s.typ == 1 && !s.segs.is_empty() && s.outline_type != 0 && s.name.is_empty() {
            frames.push(s);
        }
    }
    // kotak kode (teks + kotak putih + bingkai) dipindah ke tengah potongan <PELAPIS> terdekat
    let mut geser_statis: Vec<(*const Shape, f64, f64)> = Vec::new();
    let pelapis: Vec<(f64, f64, f64, f64)> = jobs
        .iter()
        .filter(|j| j.nama == "<PELAPIS>")
        .map(|j| {
            let (dx, dy) = moved(j.leaf);
            let l = j.leaf;
            let poly = flatten(&l.segs, 24);
            // di pertengahan panjang, cari ruas terpanjang yang masih di dalam kain, ambil tengahnya
            let mendatar = l.w >= l.h;
            let (pendek, n) = (if mendatar { l.h } else { l.w }, 240);
            let (mut terbaik, mut awal, mut hasil) = (0usize, None::<usize>, 0.0f64);
            for i in 0..=n {
                let t = -pendek / 2.0 + pendek * i as f64 / n as f64;
                let (x, y) = if mendatar { (l.cx, l.cy + t) } else { (l.cx + t, l.cy) };
                let dalam = i < n && titik_di_dalam(&poly, x, y);
                match (dalam, awal) {
                    (true, None) => awal = Some(i),
                    (false, Some(a)) => {
                        if i - a > terbaik {
                            terbaik = i - a;
                            hasil = -pendek / 2.0 + pendek * ((a + i - 1) as f64 / 2.0) / n as f64;
                        }
                        awal = None;
                    }
                    _ => {}
                }
            }
            let (x, y) = if mendatar { (l.cx, l.cy + hasil) } else { (l.cx + hasil, l.cy) };
            (x + dx, y + dy, l.w, l.h)
        })
        .collect();
    let mut terpakai: Vec<usize> = Vec::new();
    // kotak kode dipaskan ke panjang tulisannya: (benda, bentuk baru)
    let mut pas: Vec<(*const Shape, Shape)> = Vec::new();
    for t in &texts {
        // kotak putih/bingkai yang memuat teks ini ikut pindah
        let ikut: Vec<&Shape> = labels
            .iter()
            .chain(frames.iter())
            .filter(|b| (t.cx - b.cx).abs() <= b.w / 2.0 + 0.2 && (t.cy - b.cy).abs() <= b.h / 2.0 + 0.2 && b.w * b.h < 200.0)
            .copied()
            .collect();
        let (gx, gy) = ikut.iter().find(|b| b.fill_type == 1).map(|b| (b.cx, b.cy)).unwrap_or((t.cx, t.cy));
        let jarak = |p: &(f64, f64, f64, f64)| {
            let ex = ((gx - p.0).abs() - p.2 / 2.0).max(0.0);
            let ey = ((gy - p.1).abs() - p.3 / 2.0).max(0.0);
            ex * ex + ey * ey
        };
        let pilih = (0..pelapis.len()).filter(|i| !terpakai.contains(i)).min_by(|&a, &b| jarak(&pelapis[a]).total_cmp(&jarak(&pelapis[b])));
        let pilih = pilih.filter(|&i| jarak(&pelapis[i]) <= 25.0);
        let putih = ikut.iter().find(|b| b.fill_type == 1).copied();
        // tulisan diukur di 50 px/cm supaya ukuran kotak sama di semua DPI
        if let (Some(k), Some(tk)) = (putih, render_kode(t, m.kode, 50.0, &|x, y, dx, dy| ((x + dx) * 50.0, -(y + dy) * 50.0))) {
            let berdiri = k.h > k.w;
            // sisa 0,3 cm di tiap ujung tulisan
            let mut panjang = if berdiri { tk.h } else { tk.w } as f64 / 50.0 + 0.6;
            let mut c = (k.cx, k.cy);
            if let Some(i) = pilih {
                panjang = panjang.min(if berdiri { pelapis[i].3 } else { pelapis[i].2 });
            } else {
                // tanpa pelapis: tulisan tetap di tempatnya, asal kotaknya tidak keluar dari kotak asli
                let sisa = ((if berdiri { k.h } else { k.w } - panjang) / 2.0).max(0.0);
                if berdiri {
                    c.1 = (-(tk.y0 as f64 + tk.h as f64 / 2.0) / 50.0).clamp(k.cy - sisa, k.cy + sisa);
                } else {
                    c.0 = ((tk.x0 as f64 + tk.w as f64 / 2.0) / 50.0).clamp(k.cx - sisa, k.cx + sisa);
                }
            }
            for b in &ikut {
                pas.push((*b as *const Shape, kotak_panjang(b, c, panjang + if berdiri { b.h - k.h } else { b.w - k.w }, berdiri)));
            }
            let mut tengah = (*t).clone();
            (tengah.cx, tengah.cy, tengah.alignment) = (c.0, c.1, 3);
            pas.push((*t as *const Shape, tengah));
        }
        let Some(i) = pilih else { continue };
        terpakai.push(i);
        let (ox, oy) = (pelapis[i].0 - gx, pelapis[i].1 - gy);
        geser_statis.push((*t as *const Shape, ox, oy));
        for b in ikut {
            geser_statis.push((b as *const Shape, ox, oy));
        }
    }
    let off = |s: &Shape| -> (f64, f64) {
        geser_statis.iter().find(|(p, _, _)| std::ptr::eq(*p, s)).map(|(_, x, y)| (*x, *y)).unwrap_or((0.0, 0.0))
    };

    // benda statis akhir: (bentuk yang sudah dipaskan, geser)
    let akhir = |v: &[&Shape]| -> Vec<(Shape, (f64, f64))> {
        v.iter().map(|s| (pas.iter().find(|(p, _)| std::ptr::eq(*p, *s)).map(|(_, b)| b.clone()).unwrap_or_else(|| (*s).clone()), off(s))).collect()
    };
    let (labels, frames, texts) = (akhir(&labels), akhir(&frames), akhir(&texts));

    // kanvas = kotak pembatas semua pola (+ tebal garis)
    let hw_of = |s: &Shape| if s.outline_type != 0 { s.outline_w / 2.0 } else { 0.0 };
    let mut ext: Vec<(f64, f64, f64, f64)> = Vec::new();
    for j in &jobs {
        let (dx, dy) = moved(j.leaf);
        let hw = hw_of(j.leaf);
        let l = j.leaf;
        ext.push((l.cx - l.w / 2.0 + dx - hw, l.cy - l.h / 2.0 + dy - hw, l.cx + l.w / 2.0 + dx + hw, l.cy + l.h / 2.0 + dy + hw));
    }
    for (s, (ox, oy)) in labels.iter().chain(frames.iter()) {
        let hw = hw_of(s);
        ext.push((s.cx - s.w / 2.0 - hw + ox, s.cy - s.h / 2.0 - hw + oy, s.cx + s.w / 2.0 + hw + ox, s.cy + s.h / 2.0 + hw + oy));
    }
    if ext.is_empty() {
        bail!("Tidak ada pola yang cocok dengan config. Cek nama pola di template.");
    }
    let left = ext.iter().map(|e| e.0).fold(f64::MAX, f64::min);
    let bottom = ext.iter().map(|e| e.1).fold(f64::MAX, f64::min);
    let right = ext.iter().map(|e| e.2).fold(f64::MIN, f64::max);
    let top = ext.iter().map(|e| e.3).fold(f64::MIN, f64::max);
    let ppc = m.dpi / 2.54;
    let cw = ((right - left) * ppc).ceil() as usize;
    let ch = ((top - bottom) * ppc).ceil() as usize;
    catatan.push(format!("Kanvas {:.1} x {:.1} cm = {cw} x {ch} px @ {} DPI", right - left, top - bottom, m.dpi));
    let to_px = |x: f64, y: f64, dx: f64, dy: f64| ((x + dx - left) * ppc, (top - y - dy) * ppc);

    // peta sumber -> kanvas: P2D · L2P · S2L   (koordinat kontinu, pusat piksel di i+0.5)
    let p2d = Affine { a: ppc, b: 0.0, c: -left * ppc, d: 0.0, e: -ppc, f: top * ppc };
    let mut tempel = Vec::new();
    for j in &jobs {
        let (dx, dy) = moved(j.leaf);
        let (aw, ah) = (art_w * j.k, art_h * j.k);
        let s2l = Affine { a: aw / w, b: 0.0, c: -aw / 2.0, d: 0.0, e: -ah / h, f: ah / 2.0 };
        let l2p = Affine { a: j.m[0], b: j.m[1], c: j.center[0] + dx, d: j.m[2], e: j.m[3], f: j.center[1] + dy };
        let fwd = p2d.mul(&l2p).mul(&s2l);
        let arah_dari = |m: &[f64; 4]| {
            let l0 = Affine { a: m[0], b: m[1], c: l2p.c, d: m[2], e: m[3], f: l2p.f };
            let i0 = p2d.mul(&l0).mul(&s2l).inv();
            [i0.a, i0.b, i0.d, i0.e]
        };
        let arah = arah_dari(&j.m0);
        let poly: Vec<Vec<(f64, f64)>> = flatten(&j.leaf.segs, 24)
            .into_iter()
            .map(|sub| sub.iter().map(|p| to_px(p[0], p[1], dx, dy)).collect())
            .collect();
        let ys = poly.iter().flatten().map(|p| p.1);
        let y0 = ys.clone().fold(f64::MAX, f64::min).floor() as i64 - 1;
        let y1 = ys.fold(f64::MIN, f64::max).ceil() as i64 + 1;
        let pc = to_px(j.leaf.cx, j.leaf.cy, dx, dy);
        let (tegak, luas) = {
            let q = penegak(&arah_dari(&j.ml)).map(|v| v / ppc);
            let l = Affine { a: q[0], b: q[1], c: 0.0, d: q[2], e: q[3], f: 0.0 };
            let mut k = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
            for p in poly.iter().flatten() {
                let (x, y) = l.apply(p.0, p.1);
                k = (k.0.min(x), k.1.min(y), k.2.max(x), k.3.max(y));
            }
            (Affine { c: -(k.0 + k.2) / 2.0, f: -(k.1 + k.3) / 2.0, ..l }, (k.2 - k.0, k.3 - k.1))
        };
        // peringatan celah putih: sudut pola yang jatuh di luar gambar
        if m.atur.get(&j.nama).is_none() {
            let inv = fwd.inv();
            let luar = poly.iter().flatten().any(|p| {
                let (u, v) = inv.apply(p.0, p.1);
                u < -1.0 || v < -1.0 || u > w + 1.0 || v > h + 1.0
            });
            if luar && !catatan.iter().any(|c| c.contains(&j.nama)) {
                catatan.push(format!("Celah: gambar tidak menutup penuh {}.", j.nama));
            }
        }
        tempel.push(Tempel {
            nama: j.nama.clone(),
            poly,
            inv: fwd.inv(),
            y0,
            y1,
            pusat: pc,
            putar_acuan: j.rel,
            mm: j.m,
            ukuran: (j.leaf.w, j.leaf.h),
            polos: j.polos,
            sumber: j.sumber,
            warna: j.warna,
            isi: j.warna.map(|w| [w[0], w[1], w[2], 255]),
            tampil: [1.0, 0.0, 0.0, 1.0],
            arah,
            tegak,
            luas,
            panel_logo: j.nama.clone(),
        });
    }

    let mut label = Vec::new();
    for (s, (ox, oy)) in &labels {
        let (ox, oy) = (*ox, *oy);
        let (xa, ya) = to_px(s.cx - s.w / 2.0, s.cy + s.h / 2.0, ox, oy);
        let (xb, yb) = to_px(s.cx + s.w / 2.0, s.cy - s.h / 2.0, ox, oy);
        label.push((xa.round() as i64, ya.round() as i64, xb.round() as i64, yb.round() as i64));
    }

    let mut garis = Vec::new();
    let mut tambah_garis = |s: &Shape, dx: f64, dy: f64| {
        if s.outline_type == 0 || s.outline_w <= 0.0 {
            return;
        }
        for sub in flatten(&s.segs, 48) {
            let pts: Vec<(f64, f64)> = sub.iter().map(|p| to_px(p[0], p[1], dx, dy)).collect();
            let tutup = pts.len() > 2 && {
                let (a, b) = (pts[0], pts[pts.len() - 1]);
                (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
            };
            garis.push(Garis { pts, tutup, hw: s.outline_w * ppc / 2.0 });
        }
    };
    for j in &jobs {
        let (dx, dy) = moved(j.leaf);
        tambah_garis(j.leaf, dx, dy);
    }
    for (s, (ox, oy)) in labels.iter().chain(frames.iter()) {
        tambah_garis(s, *ox, *oy);
    }

    let mut teks = Vec::new();
    for (t, (ox, oy)) in &texts {
        let tp = |x: f64, y: f64, dx: f64, dy: f64| to_px(x, y, dx + ox, dy + oy);
        if let Some(tk) = render_kode(t, m.kode, ppc, &tp) {
            teks.push(tk);
        }
    }

    // tulisan KANAN / KIRI di ujung bawah lengan (sisi lurus terpanjang = kelim lengan)
    for t in &tempel {
        let tulisan = match t.nama.as_str() {
            "<LENGAN_KANAN>" => "KANAN",
            "<LENGAN_KIRI>" => "KIRI",
            _ => continue,
        };
        let Some(sub) = t.poly.iter().max_by_key(|p| p.len()) else { continue };
        let n = sub.len();
        if n < 3 {
            continue;
        }
        let (mut ia, mut panjang) = (0, 0.0);
        for k in 0..n {
            let (a, b) = (sub[k], sub[(k + 1) % n]);
            let l = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
            if l > panjang {
                panjang = l;
                ia = k;
            }
        }
        let (a, b) = (sub[ia], sub[(ia + 1) % n]);
        let (mx, my) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let (cxp, cyp) = (sub.iter().map(|p| p.0).sum::<f64>() / n as f64, sub.iter().map(|p| p.1).sum::<f64>() / n as f64);
        // normal ke dalam potongan
        let (ex, ey) = ((b.0 - a.0) / panjang, (b.1 - a.1) / panjang);
        let (mut nx, mut ny) = (-ey, ex);
        if nx * (cxp - mx) + ny * (cyp - my) < 0.0 {
            nx = -nx;
            ny = -ny;
        }
        let jarak = 0.9 * ppc;
        let (px, py) = (mx + nx * jarak, my + ny * jarak);
        // sudut tulisan mengikuti tepi, tidak terbalik
        let mut sudut = -(ey.atan2(ex)).to_degrees();
        if sudut <= -90.0 {
            sudut += 180.0;
        } else if sudut > 90.0 {
            sudut -= 180.0;
        }
        let bentuk = Shape {
            typ: 6,
            cx: px,
            cy: py,
            rotation: sudut.rem_euclid(360.0),
            text: tulisan.into(),
            font: "Arial".into(),
            bold: true,
            font_size_pt: 16.0,
            alignment: 3,
            ..Default::default()
        };
        let langsung = |x: f64, y: f64, _: f64, _: f64| (x, y);
        if let Some(tk) = render_kode(&bentuk, tulisan, ppc, &langsung) {
            // kotak putih berbingkai di belakang tulisan
            let pad = (0.15 * ppc).round() as i64;
            let (xa, ya) = (tk.x0 - pad, tk.y0 - pad);
            let (xb, yb) = (tk.x0 + tk.w as i64 + pad, tk.y0 + tk.h as i64 + pad);
            label.push((xa, ya, xb, yb));
            let (fa, fb, fc, fd) = (xa as f64, ya as f64, xb as f64, yb as f64);
            garis.push(Garis { pts: vec![(fa, fb), (fc, fb), (fc, fd), (fa, fd)], tutup: true, hw: (0.02 * ppc).max(0.6) });
            teks.push(tk);
        }
    }

    Ok(Susunan {
        cw,
        ch,
        ppc,
        tempel,
        label,
        garis,
        teks,
        src_w: m.src_w,
        src_h: m.src_h,
        catatan,
        seni: (art_w, art_h),
        left,
        top,
    })
}

/// Kotak yang sama dengan panjang baru (sisi panjang `berdiri` atau mendatar), berpusat di `c`.
fn kotak_panjang(b: &Shape, c: (f64, f64), panjang: f64, berdiri: bool) -> Shape {
    let mut s = b.clone();
    (s.cx, s.cy) = c;
    if berdiri { s.h = panjang } else { s.w = panjang }
    let (x0, x1, y0, y1) = (c.0 - s.w / 2.0, c.0 + s.w / 2.0, c.1 - s.h / 2.0, c.1 + s.h / 2.0);
    let t = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    s.segs = (0..4).map(|i| Seg::L(t[i], t[(i + 1) % 4])).collect();
    s
}

fn render_kode(t: &Shape, text: &str, ppc: f64, to_px: &dyn Fn(f64, f64, f64, f64) -> (f64, f64)) -> Option<TeksKode> {
    use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
    let size_px = ((if t.font_size_pt > 0.0 { t.font_size_pt } else { 28.0 }) / 72.0 * 2.54 * ppc).round().max(4.0);
    let fonts = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()) + r"\Fonts\";
    let file = match t.font.to_lowercase().as_str() {
        "arial black" => "ariblk.ttf",
        "arial" if !t.bold => "arial.ttf",
        _ => "arialbd.ttf",
    };
    let data = std::fs::read(fonts.clone() + file).or_else(|_| std::fs::read(fonts + "arial.ttf")).ok()?;
    let font = FontVec::try_from_vec(data).ok()?;
    let sf = font.as_scaled(PxScale::from(size_px as f32));
    // tata huruf mendatar
    let mut x = 0.0f32;
    let mut glyphs = Vec::new();
    let mut prev = None;
    for c in text.chars() {
        let id = sf.glyph_id(c);
        if let Some(p) = prev {
            x += sf.kern(p, id);
        }
        glyphs.push(id.with_scale_and_position(sf.scale(), ab_glyph::point(x, sf.ascent())));
        x += sf.h_advance(id);
        prev = Some(id);
    }
    let gw = x.ceil() as usize + 4;
    let gh = (sf.ascent() - sf.descent()).ceil() as usize + 4;
    let mut flat = vec![0f32; gw * gh];
    for g in glyphs {
        if let Some(o) = font.outline_glyph(g) {
            let b = o.px_bounds();
            o.draw(|px, py, cov| {
                let xx = b.min.x as i64 + px as i64 + 2;
                let yy = b.min.y as i64 + py as i64 + 2;
                if xx >= 0 && yy >= 0 && (xx as usize) < gw && (yy as usize) < gh {
                    let i = yy as usize * gw + xx as usize;
                    flat[i] = (flat[i] + cov).min(1.0);
                }
            });
        }
    }
    // putar (berlawanan jarum jam, seperti Corel) dengan sampling terbalik
    let rot = t.rotation.rem_euclid(360.0);
    let rad = rot.to_radians();
    let (cs, sn) = (rad.cos(), rad.sin());
    let (fw, fh) = (gw as f64, gh as f64);
    let corners = [(-fw / 2.0, -fh / 2.0), (fw / 2.0, -fh / 2.0), (fw / 2.0, fh / 2.0), (-fw / 2.0, fh / 2.0)];
    // di koordinat layar (y ke bawah) putar CCW visual: x' = x cos + y sin, y' = -x sin + y cos
    let rc: Vec<(f64, f64)> = corners.iter().map(|(x, y)| (x * cs + y * sn, -x * sn + y * cs)).collect();
    let minx = rc.iter().map(|p| p.0).fold(f64::MAX, f64::min);
    let maxx = rc.iter().map(|p| p.0).fold(f64::MIN, f64::max);
    let miny = rc.iter().map(|p| p.1).fold(f64::MAX, f64::min);
    let maxy = rc.iter().map(|p| p.1).fold(f64::MIN, f64::max);
    let (rw, rh) = ((maxx - minx).ceil() as usize + 1, (maxy - miny).ceil() as usize + 1);
    let mut alpha = vec![0u8; rw * rh];
    let (mut bx0, mut by0, mut bx1, mut by1) = (rw, rh, 0usize, 0usize);
    for yy in 0..rh {
        for xx in 0..rw {
            let (px, py) = (xx as f64 + minx + 0.5, yy as f64 + miny + 0.5);
            // invers putaran
            let (sx, sy) = (px * cs - py * sn + fw / 2.0, px * sn + py * cs + fh / 2.0);
            let (ix, iy) = (sx.floor() as i64, sy.floor() as i64);
            if ix >= 0 && iy >= 0 && (ix as usize) < gw && (iy as usize) < gh {
                let v = flat[iy as usize * gw + ix as usize];
                if v > 0.0 {
                    alpha[yy * rw + xx] = (v * 255.0).round() as u8;
                    bx0 = bx0.min(xx);
                    by0 = by0.min(yy);
                    bx1 = bx1.max(xx + 1);
                    by1 = by1.max(yy + 1);
                }
            }
        }
    }
    if bx1 <= bx0 || by1 <= by0 {
        return None;
    }
    let (nw, nh) = (bx1 - bx0, by1 - by0);
    let mut crop = vec![0u8; nw * nh];
    for yy in 0..nh {
        crop[yy * nw..(yy + 1) * nw].copy_from_slice(&alpha[(yy + by0) * rw + bx0..(yy + by0) * rw + bx1]);
    }
    let c = to_px(t.cx, t.cy, 0.0, 0.0);
    let (half_w, half_h) = (t.w / 2.0 * ppc, t.h / 2.0 * ppc);
    let (nwf, nhf) = (nw as f64, nh as f64);
    let (mut x0, mut y0) = (c.0 - nwf / 2.0, c.1 - nhf / 2.0);
    if t.alignment != 3 {
        let kanan = t.alignment == 2;
        if (45.0..135.0).contains(&rot) {
            y0 = if kanan { c.1 - half_h } else { c.1 + half_h - nhf };
        } else if (225.0..315.0).contains(&rot) {
            y0 = if kanan { c.1 + half_h - nhf } else { c.1 - half_h };
        } else if (135.0..225.0).contains(&rot) {
            x0 = if kanan { c.0 - half_w } else { c.0 + half_w - nwf };
        } else {
            x0 = if kanan { c.0 + half_w - nwf } else { c.0 - half_w };
        }
    }
    Some(TeksKode { x0: x0.round() as i64, y0: y0.round() as i64, w: nw, h: nh, alpha: crop })
}

// ============================================================== render per strip

/// Gambar sumber, 4 kanal per piksel (CMYK untuk cetak, RGBA untuk pratinjau).
pub struct Sumber {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
    /// warna latar (warna terbanyak), dihitung sekali saat pertama dipakai panel polos
    pub latar: std::sync::OnceLock<[u8; 4]>,
    /// tinta apa adanya dari mentahan CMYK (bukan hasil konversi dari RGB)
    pub asli: bool,
}

impl Sumber {
    pub fn baru(w: usize, h: usize, px: Vec<u8>) -> Sumber {
        Sumber { w, h, px, latar: std::sync::OnceLock::new(), asli: false }
    }

    /// Warna latar mentahan = warna yang paling banyak dipakai (dikelompokkan kasar), bukan piksel pojok:
    /// pojok bisa saja kena garis motif.
    pub fn warna_latar(&self) -> [u8; 4] {
        *self.latar.get_or_init(|| {
            let langkah = (self.w * self.h / 200_000).max(1);
            warna_terbanyak(self.px.chunks_exact(4).step_by(langkah)).unwrap_or([0; 4])
        })
    }
}

/// Warna yang paling sering muncul (dikelompokkan kasar per 32 tingkat, lalu dirata-rata).
fn warna_terbanyak<'a>(px: impl Iterator<Item = &'a [u8]>) -> Option<[u8; 4]> {
    let mut kotak: std::collections::HashMap<[u8; 4], ([u64; 4], u64)> = std::collections::HashMap::new();
    for p in px {
        let e = kotak.entry([p[0] / 32, p[1] / 32, p[2] / 32, p[3] / 32]).or_default();
        for k in 0..4 {
            e.0[k] += p[k] as u64;
        }
        e.1 += 1;
    }
    // jumlah sama: kuncinya yang menentukan, supaya jawabannya selalu sama
    let (_, (jum, c)) = kotak.into_iter().max_by_key(|(k, v)| (v.1, *k))?;
    Some(std::array::from_fn(|k| (jum[k] / c) as u8))
}

#[derive(Clone, Copy)]
pub struct Tinta {
    pub kertas: [u8; 4],
    pub garis: [u8; 4],
    pub teks: [u8; 4],
}

pub const TINTA_CMYK: Tinta = Tinta { kertas: [0, 0, 0, 0], garis: [0, 0, 0, 255], teks: [255, 255, 255, 255] };
pub const TINTA_RGB: Tinta = Tinta { kertas: [255, 255, 255, 255], garis: [0, 0, 0, 255], teks: [0, 0, 0, 255] };

fn cerminkan(i: i64, n: i64) -> i64 {
    if n == 1 {
        return 0;
    }
    let p = 2 * (n - 1);
    let m = i.rem_euclid(p);
    if m < n { m } else { p - m }
}

#[inline]
fn cubic_w(t: f64) -> [f64; 4] {
    // Catmull-Rom (a = -0.5)
    let t2 = t * t;
    let t3 = t2 * t;
    [
        -0.5 * t3 + t2 - 0.5 * t,
        1.5 * t3 - 2.5 * t2 + 1.0,
        -1.5 * t3 + 2.0 * t2 + 0.5 * t,
        0.5 * t3 - 0.5 * t2,
    ]
}

fn sample(src: &Sumber, u: f64, v: f64, tepi: IsiTepi, kertas: [u8; 4], kubik: bool) -> [u8; 4] {
    let (w, h) = (src.w as i64, src.h as i64);
    let x = u - 0.5;
    let y = v - 0.5;
    if tepi == IsiTepi::Kosong && (x < -0.5 || y < -0.5 || x > w as f64 - 0.5 || y > h as f64 - 0.5) {
        return kertas;
    }
    let fetch = |ix: i64, iy: i64| -> &[u8] {
        let (ix, iy) = if tepi == IsiTepi::Ulang { (ix.rem_euclid(w), iy.rem_euclid(h)) } else { (cerminkan(ix, w), cerminkan(iy, h)) };
        let o = (iy as usize * src.w + ix as usize) * 4;
        &src.px[o..o + 4]
    };
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (ix, iy) = (x0 as i64, y0 as i64);
    // pratinjau, di dalam gambar: jalur singkat tanpa hitung cermin/ulang
    if !kubik && ix >= 0 && iy >= 0 && ix + 1 < w && iy + 1 < h {
        let o = (iy as usize * src.w + ix as usize) * 4;
        let (a, b) = (&src.px[o..o + 8], &src.px[o + src.w * 4..o + src.w * 4 + 8]);
        let (fx, fy) = ((fx * 256.0) as u32, (fy * 256.0) as u32);
        let mut p = [0u8; 4];
        for c in 0..4 {
            let atas = a[c] as u32 * (256 - fx) + a[c + 4] as u32 * fx;
            let bawah = b[c] as u32 * (256 - fx) + b[c + 4] as u32 * fx;
            p[c] = ((atas * (256 - fy) + bawah * fy + 32768) >> 16) as u8;
        }
        return p;
    }
    let mut acc = [0f64; 4];
    if kubik {
        let wx = cubic_w(fx);
        let wy = cubic_w(fy);
        for (j, wyj) in wy.iter().enumerate() {
            for (i, wxi) in wx.iter().enumerate() {
                let p = fetch(ix - 1 + i as i64, iy - 1 + j as i64);
                let k = wxi * wyj;
                for c in 0..4 {
                    acc[c] += p[c] as f64 * k;
                }
            }
        }
    } else {
        let ws = [((1.0 - fx) * (1.0 - fy), 0, 0), (fx * (1.0 - fy), 1, 0), ((1.0 - fx) * fy, 0, 1), (fx * fy, 1, 1)];
        for (k, dx, dy) in ws {
            let p = fetch(ix + dx, iy + dy);
            for c in 0..4 {
                acc[c] += p[c] as f64 * k;
            }
        }
    }
    [
        acc[0].round().clamp(0.0, 255.0) as u8,
        acc[1].round().clamp(0.0, 255.0) as u8,
        acc[2].round().clamp(0.0, 255.0) as u8,
        acc[3].round().clamp(0.0, 255.0) as u8,
    ]
}

/// Rentang x (piksel) yang terisi poligon pada baris y (aturan genap-ganjil).
fn spans(poly: &[Vec<(f64, f64)>], yc: f64, xs: &mut Vec<f64>) {
    xs.clear();
    for sub in poly {
        let n = sub.len();
        if n < 2 {
            continue;
        }
        for i in 0..n {
            let (a, b) = (sub[i], sub[(i + 1) % n]);
            if (a.1 <= yc && b.1 > yc) || (b.1 <= yc && a.1 > yc) {
                xs.push(a.0 + (yc - a.1) / (b.1 - a.1) * (b.0 - a.0));
            }
        }
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
}

pub struct Pelukis<'a> {
    pub sus: &'a Susunan,
    pub src: &'a Sumber,
    /// mentahan 2 (panel dengan sumber = 1); koordinat diskalakan dari ukuran mentahan utama
    pub src2: Option<&'a Sumber>,
    pub tinta: Tinta,
    pub tepi: IsiTepi,
    pub kubik: bool,
    /// logo yang ditempel di atas motif, warnanya sudah sama dengan `tinta`
    pub logo: &'a [(crate::logo::Logo, std::sync::Arc<crate::logo::Gambar>)],
}

impl Pelukis<'_> {
    /// Lukis baris [y0, y1) ke `buf` (lebar cw, 4 kanal).
    pub fn lukis(&self, y0: usize, y1: usize, buf: &mut [u8]) {
        let s = self.sus;
        let cw = s.cw;
        for px in buf.chunks_exact_mut(4) {
            px.copy_from_slice(&self.tinta.kertas);
        }
        // 1) gambar per panel (dibagi ke beberapa thread per baris)
        let n_thr = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).clamp(1, 8);
        let rows = y1 - y0;
        let logo: Vec<_> = s.tempel.iter().map(|t| crate::logo::Lukisan::untuk(t, s.ppc, self.logo)).collect();
        let logo = &logo;
        let per = rows.div_ceil(n_thr).max(1);
        std::thread::scope(|sc| {
            for (ti, chunk) in buf.chunks_mut(per * cw * 4).enumerate() {
                let ry0 = y0 + ti * per;
                sc.spawn(move || {
                    let mut xs = Vec::new();
                    let nrow = chunk.len() / (cw * 4);
                    for r in 0..nrow {
                        let y = ry0 + r;
                        let yc = y as f64 + 0.5;
                        let row = &mut chunk[r * cw * 4..(r + 1) * cw * 4];
                        for (t, logo) in s.tempel.iter().zip(logo) {
                            if (y as i64) < t.y0 || (y as i64) > t.y1 {
                                continue;
                            }
                            spans(&t.poly, yc, &mut xs);
                            for pair in xs.chunks_exact(2) {
                                let xa = (pair[0] - 0.5).ceil().max(0.0) as usize;
                                let xb = ((pair[1] - 0.5).ceil().max(0.0) as usize).min(cw);
                                let (sr, kx, ky) = match (t.sumber, self.src2) {
                                    (1, Some(s2)) => (s2, s2.w as f64 / self.src.w.max(1) as f64, s2.h as f64 / self.src.h.max(1) as f64),
                                    _ => (self.src, 1.0, 1.0),
                                };
                                if t.polos {
                                    // warna pilihan, atau warna latar mentahan (warna terbanyak)
                                    let p = t.isi.unwrap_or_else(|| sr.warna_latar());
                                    for x in xa..xb {
                                        row[x * 4..x * 4 + 4].copy_from_slice(&p);
                                    }
                                } else {
                                    for x in xa..xb {
                                        let (u, v) = t.inv.apply(x as f64 + 0.5, yc);
                                        let p = sample(sr, u * kx, v * ky, self.tepi, self.tinta.kertas, self.kubik);
                                        row[x * 4..x * 4 + 4].copy_from_slice(&p);
                                    }
                                }
                                for l in logo {
                                    l.baris(row, xa, xb, yc);
                                }
                            }
                        }
                    }
                });
            }
        });
        // 2) kotak label putih
        for &(xa, ya, xb, yb) in &s.label {
            let (ya, yb) = (ya.max(y0 as i64), yb.min(y1 as i64));
            let (xa, xb) = (xa.max(0) as usize, (xb.max(0) as usize).min(cw));
            for y in ya..yb {
                let o = (y as usize - y0) * cw * 4;
                for x in xa..xb {
                    buf[o + x * 4..o + x * 4 + 4].copy_from_slice(&self.tinta.kertas);
                }
            }
        }
        // 3) garis potong (anti-alias, jarak ke segmen)
        let mut ink = vec![0f32; rows * cw];
        for g in &s.garis {
            let n = g.pts.len();
            let segs = if g.tutup { n } else { n.saturating_sub(1) };
            let r = g.hw + 1.0;
            for i in 0..segs {
                let (a, b) = (g.pts[i], g.pts[(i + 1) % n]);
                let sy0 = (a.1.min(b.1) - r).floor().max(y0 as f64) as i64;
                let sy1 = (a.1.max(b.1) + r).ceil().min(y1 as f64) as i64;
                if sy1 <= sy0 {
                    continue;
                }
                let sx0 = (a.0.min(b.0) - r).floor().max(0.0) as i64;
                let sx1 = (a.0.max(b.0) + r).ceil().min(cw as f64) as i64;
                let (vx, vy) = (b.0 - a.0, b.1 - a.1);
                let ll = vx * vx + vy * vy;
                for y in sy0..sy1 {
                    let py = y as f64 + 0.5;
                    for x in sx0..sx1 {
                        let px = x as f64 + 0.5;
                        let t = if ll > 0.0 { (((px - a.0) * vx + (py - a.1) * vy) / ll).clamp(0.0, 1.0) } else { 0.0 };
                        let (qx, qy) = (a.0 + t * vx - px, a.1 + t * vy - py);
                        let d = (qx * qx + qy * qy).sqrt();
                        let cov = (g.hw + 0.5 - d).clamp(0.0, 1.0) as f32;
                        if cov > 0.0 {
                            let i = (y as usize - y0) * cw + x as usize;
                            if cov > ink[i] {
                                ink[i] = cov;
                            }
                        }
                    }
                }
            }
        }
        let gc = self.tinta.garis;
        for (i, &a) in ink.iter().enumerate() {
            if a > 0.0 {
                let p = &mut buf[i * 4..i * 4 + 4];
                for c in 0..4 {
                    p[c] = (p[c] as f32 * (1.0 - a) + gc[c] as f32 * a).round() as u8;
                }
            }
        }
        // 4) teks <kode>
        let tc = self.tinta.teks;
        for t in &s.teks {
            for ty in 0..t.h {
                let y = t.y0 + ty as i64;
                if y < y0 as i64 || y >= y1 as i64 {
                    continue;
                }
                for tx in 0..t.w {
                    let x = t.x0 + tx as i64;
                    if x < 0 || x >= cw as i64 {
                        continue;
                    }
                    let a = t.alpha[ty * t.w + tx] as f32 / 255.0;
                    if a > 0.0 {
                        let o = ((y as usize - y0) * cw + x as usize) * 4;
                        for c in 0..4 {
                            buf[o + c] = (buf[o + c] as f32 * (1.0 - a) + tc[c] as f32 * a).round() as u8;
                        }
                    }
                }
            }
        }
    }
}

// ============================================================== simpan JPG CMYK (streaming)

struct StripCmyk<'a> {
    p: &'a Pelukis<'a>,
    /// strip berikutnya sudah dilukis thread lain selagi strip ini ditulis
    datang: std::sync::mpsc::Receiver<(usize, usize, Vec<u8>)>,
    kembali: std::sync::mpsc::Sender<Vec<u8>>,
    cache: RefCell<(usize, usize, Vec<u8>)>,
    progres: &'a dyn Fn(f32),
}

impl jpeg_encoder::ImageBuffer for StripCmyk<'_> {
    fn get_jpeg_color_type(&self) -> jpeg_encoder::JpegColorType {
        jpeg_encoder::JpegColorType::Cmyk
    }
    fn width(&self) -> u16 {
        self.p.sus.cw as u16
    }
    fn height(&self) -> u16 {
        self.p.sus.ch as u16
    }
    fn fill_buffers(&self, y: u16, buffers: &mut [Vec<u8>; 4]) {
        let y = y as usize;
        let cw = self.p.sus.cw;
        let mut c = self.cache.borrow_mut();
        if y < c.0 || y >= c.1 {
            let baru = self.datang.recv().expect("pelukis berhenti");
            assert_eq!(baru.0, y, "urutan strip salah");
            let lama = std::mem::replace(&mut *c, baru);
            let _ = self.kembali.send(lama.2);
            (self.progres)(c.1 as f32 / self.p.sus.ch as f32);
        }
        let o = (y - c.0) * cw * 4;
        let baris = &c.2[o..o + cw * 4];
        for (k, b) in buffers.iter_mut().enumerate() {
            b.extend(baris.chunks_exact(4).map(|px| 255 - px[k]));
        }
    }
}

pub fn simpan_jpg_cmyk(p: &Pelukis, dpi: u16, icc: &[u8], out: &Path, progres: &dyn Fn(f32)) -> Result<()> {
    if p.sus.cw > 65535 || p.sus.ch > 65535 {
        bail!("Kanvas terlalu besar untuk JPG ({} x {} px).", p.sus.cw, p.sus.ch);
    }
    if let Some(d) = out.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = out.with_extension("jpg.tmp");
    {
        let f = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        let mut enc = jpeg_encoder::Encoder::new(f, 100);
        enc.set_density(jpeg_encoder::PixelDensity::dpi(dpi));
        enc.set_sampling_factor(jpeg_encoder::SamplingFactor::F_1_1);
        enc.add_icc_profile(icc).map_err(|e| anyhow!("ICC: {e}"))?;
        std::thread::scope(|sc| {
            // paling banyak 2 strip menunggu, jadi memori tetap kecil
            let (kirim, datang) = std::sync::mpsc::sync_channel(2);
            let (kembali, bekas) = std::sync::mpsc::channel::<Vec<u8>>();
            sc.spawn(move || {
                for y0 in (0..p.sus.ch).step_by(256) {
                    let y1 = (y0 + 256).min(p.sus.ch);
                    let mut buf = bekas.try_recv().unwrap_or_default();
                    buf.resize((y1 - y0) * p.sus.cw * 4, 0);
                    p.lukis(y0, y1, &mut buf);
                    if kirim.send((y0, y1, buf)).is_err() {
                        return;
                    }
                }
            });
            let img = StripCmyk { p, datang, kembali, cache: RefCell::new((0, 0, Vec::new())), progres };
            enc.encode_image(img).map_err(|e| anyhow!("Gagal menulis JPG: {e}"))
        })?;
    }
    std::fs::rename(&tmp, out)?;
    Ok(())
}

/// Render utuh (untuk pratinjau resolusi rendah). Hasil RGBA.
pub fn render_utuh(p: &Pelukis) -> Vec<u8> {
    let mut buf = vec![0u8; p.sus.cw * p.sus.ch * 4];
    p.lukis(0, p.sus.ch, &mut buf);
    buf
}

// ============================================================== muat gambar

pub struct Mentahan {
    pub nama: String,
    /// file asli; dipakai lagi saat ekspor supaya mentahan CMYK tidak dikonversi bolak-balik
    pub jalur: std::path::PathBuf,
    pub rgb: Vec<u8>,
    /// ukuran asli gambar
    pub w: usize,
    pub h: usize,
    /// ukuran `rgb`; lebih kecil dari w x h setelah `ringkas`
    pub rw: usize,
    pub rh: usize,
    /// warna latar, satu jawaban untuk layar dan cetak
    latar: std::sync::OnceLock<[u8; 3]>,
}

/// Sisi terpanjang gambar yang disimpan untuk layar, dan gambar kecil tempat warna latar dihitung.
pub const SISI_LAYAR: usize = 3200;
const SISI_LATAR: usize = 1400;

/// Baca JPG CMYK sebagai tinta (0 = kosong, 255 = penuh). None kalau bukan JPG CMYK.
pub fn baca_jpg_cmyk(jalur: &Path, w: usize, h: usize) -> Option<Vec<u8>> {
    use zune_core::colorspace::ColorSpace;
    let data = std::fs::read(jalur).ok()?;
    if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return None;
    }
    let opsi = zune_core::options::DecoderOptions::default()
        .set_max_width(1 << 20)
        .set_max_height(1 << 20)
        .jpeg_set_out_colorspace(ColorSpace::CMYK);
    let mut d = zune_jpeg::JpegDecoder::new_with_options(zune_core::bytestream::ZCursor::new(&data[..]), opsi);
    d.decode_headers().ok()?;
    if !matches!(d.input_colorspace(), Some(ColorSpace::CMYK) | Some(ColorSpace::YCCK)) {
        return None;
    }
    let mut px = d.decode().ok()?;
    if px.len() != w * h * 4 {
        return None;
    }
    // JPG CMYK dari Photoshop/Corel (penanda Adobe) menyimpan nilai terbalik
    if std::env::var("IVY_CMYK_BALIK").map(|v| v == "1").unwrap_or(true) {
        for v in px.iter_mut() {
            *v = 255 - *v;
        }
    }
    Some(px)
}

/// Buka gambar tanpa batas ukuran bawaan (mentahan cetak bisa puluhan ribu piksel / di atas 50 MB).
pub fn buka_gambar(p: &Path) -> Result<image::DynamicImage> {
    let mut r = image::ImageReader::open(p)?.with_guessed_format()?;
    r.no_limits();
    Ok(r.decode()?)
}

/// Perkecil RGB dengan rata-rata luas, dibagi ke beberapa thread (mentahan ratusan megapiksel pun sebentar).
pub fn perkecil_rgb(px: &[u8], w: usize, h: usize, dw: usize, dh: usize) -> Vec<u8> {
    // bobot 0..=256 untuk piksel sumber di tepi tiap kotak
    let rentang = |i: usize, n: usize, dn: usize| {
        let (a, b) = (i as f64 * n as f64 / dn as f64, (i + 1) as f64 * n as f64 / dn as f64);
        let (ia, ib) = ((a as usize).min(n - 1), (b.ceil() as usize).clamp(1, n));
        let bobot = move |k: usize| (((b.min((k + 1) as f64) - a.max(k as f64)) * 256.0).round() as u64).max(1);
        (ia, ib.max(ia + 1), bobot(ia), bobot(ib.max(ia + 1) - 1))
    };
    let xs: Vec<_> = (0..dw).map(|x| rentang(x, w, dw)).collect();
    let mut out = vec![0u8; dw * dh * 3];
    let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).clamp(1, 8);
    let per = dh.div_ceil(n).max(1);
    std::thread::scope(|sc| {
        for (ti, bagian) in out.chunks_mut(per * dw * 3).enumerate() {
            let xs = &xs;
            sc.spawn(move || {
                let mut acc = vec![[0u64; 3]; dw];
                for (r, baris) in bagian.chunks_mut(dw * 3).enumerate() {
                    let (ya, yb, ba, bb) = rentang(ti * per + r, h, dh);
                    acc.fill([0; 3]);
                    let mut jum_y = 0;
                    for y in ya..yb {
                        let wy = if y == ya { ba } else if y + 1 == yb { bb } else { 256 };
                        jum_y += wy;
                        let s = &px[y * w * 3..(y + 1) * w * 3];
                        for (a, &(xa, xb, wa, wb)) in acc.iter_mut().zip(xs) {
                            let mut t = [0u32; 3];
                            for p in s[xa * 3..xb * 3].chunks_exact(3) {
                                t[0] += p[0] as u32;
                                t[1] += p[1] as u32;
                                t[2] += p[2] as u32;
                            }
                            for c in 0..3 {
                                // tepi kotak hanya dihitung sebagian
                                let mut v = t[c] as u64 * 256 - s[xa * 3 + c] as u64 * 256u64.saturating_sub(wa);
                                if xb > xa + 1 {
                                    v -= s[(xb - 1) * 3 + c] as u64 * 256u64.saturating_sub(wb);
                                }
                                a[c] += v * wy;
                            }
                        }
                    }
                    for (o, (a, &(xa, xb, wa, wb))) in baris.chunks_exact_mut(3).zip(acc.iter().zip(xs)) {
                        let jum_x = if xb > xa + 1 { wa.min(256) + wb.min(256) + (xb - xa - 2) as u64 * 256 } else { wa.min(256) };
                        let bagi = jum_x * jum_y;
                        for c in 0..3 {
                            o[c] = ((a[c] + bagi / 2) / bagi).min(255) as u8;
                        }
                    }
                }
            });
        }
    });
    out
}

pub fn muat_mentahan(jalur: &Path) -> Result<Mentahan> {
    let img = buka_gambar(jalur).with_context(|| format!("Gambar tidak bisa dibuka: {}", jalur.display()))?;
    let rgb = img.into_rgb8();
    let (w, h) = (rgb.width() as usize, rgb.height() as usize);
    Ok(Mentahan {
        rw: w,
        rh: h,
        nama: jalur.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
        jalur: jalur.to_path_buf(),
        rgb: rgb.into_raw(),
        w,
        h,
        latar: Default::default(),
    })
}

impl Mentahan {
    /// Warna latar mentahan (untuk panel polos "Latar"). Selalu dihitung dari gambar kecil yang sama. Kalau layar
    /// dan ekspor menghitung sendiri-sendiri, motif yang hitam-putihnya hampir seimbang bisa hitam di layar
    /// tetapi putih di cetakan.
    pub fn latar(&self) -> [u8; 3] {
        *self.latar.get_or_init(|| {
            let kecil = |rgb: &[u8], w: usize, h: usize, maks: usize| {
                let (dw, dh) = ukuran_maks(w, h, maks);
                ((dw, dh) != (w, h)).then(|| (perkecil_rgb(rgb, w, h, dw, dh), dw, dh))
            };
            let satu = kecil(&self.rgb, self.rw, self.rh, SISI_LAYAR);
            let (rgb, w, h) = satu.as_ref().map_or((&self.rgb[..], self.rw, self.rh), |s| (&s.0[..], s.1, s.2));
            let dua = kecil(rgb, w, h, SISI_LATAR);
            let (rgb, w, h) = dua.as_ref().map_or((rgb, w, h), |s| (&s.0[..], s.1, s.2));
            let langkah = (w * h / 200_000).max(1);
            let px: Vec<[u8; 4]> = rgb.chunks_exact(3).step_by(langkah).map(|p| [p[0], p[1], p[2], 255]).collect();
            let c = warna_terbanyak(px.iter().map(|p| &p[..])).unwrap_or([255; 4]);
            [c[0], c[1], c[2]]
        })
    }

    /// Tinta asli mentahan CMYK di tempat-tempat yang warnanya = warna latar.
    fn tinta_latar(&self, cmyk: &[u8]) -> Option<[u8; 4]> {
        let l = self.latar().map(|v| v / 32);
        let langkah = (self.w * self.h / 400_000).max(1);
        let sama = self.rgb.chunks_exact(3).zip(cmyk.chunks_exact(4)).step_by(langkah).filter(|(r, _)| [r[0] / 32, r[1] / 32, r[2] / 32] == l);
        warna_terbanyak(sama.map(|(_, c)| c))
    }

    /// Tinta asli mentahan CMYK di tempat yang warna layarnya = `w` (warna pilihan panel polos).
    /// None kalau warna itu tidak ada di gambar.
    fn tinta_dekat(&self, w: [u8; 3], cmyk: &[u8]) -> Option<[u8; 4]> {
        let langkah = (self.w * self.h / 400_000).max(1);
        let mut kena: std::collections::HashMap<[u8; 4], u32> = Default::default();
        self.rgb
            .chunks_exact(3)
            .zip(cmyk.chunks_exact(4))
            .step_by(langkah)
            .filter(|(r, _)| (0..3).all(|k| r[k].abs_diff(w[k]) <= 8))
            .for_each(|(_, c)| *kena.entry([c[0], c[1], c[2], c[3]]).or_default() += 1);
        // segelintir piksel = tepi halus, bukan warna motif
        if kena.values().sum::<u32>() < 40 {
            return None;
        }
        kena.into_iter().max_by_key(|(c, n)| (*n, *c)).map(|v| v.0)
    }

    pub fn sumber_rgba(&self, maks: usize) -> Sumber {
        // perkecil dulu untuk pratinjau supaya cepat
        let f = (maks as f64 / self.rw.max(self.rh) as f64).min(1.0);
        let (w, h) = (((self.rw as f64) * f).round().max(1.0) as usize, ((self.rh as f64) * f).round().max(1.0) as usize);
        let kecil;
        let rgb = if f < 1.0 {
            kecil = perkecil_rgb(&self.rgb, self.rw, self.rh, w, h);
            &kecil
        } else {
            &self.rgb
        };
        let mut px = Vec::with_capacity(w * h * 4);
        for p in rgb.chunks_exact(3) {
            px.extend_from_slice(&[p[0], p[1], p[2], 255]);
        }
        let l = self.latar();
        Sumber { latar: [l[0], l[1], l[2], 255].into(), ..Sumber::baru(w, h, px) }
    }

    /// Untuk layar: simpan versi kecilnya saja. Mentahan 300 megapiksel jadi puluhan MB, bukan hampir 1 GB.
    /// Ekspor selalu membaca lagi file aslinya.
    pub fn ringkas(&mut self, maks: usize) {
        let (w, h) = ukuran_maks(self.rw, self.rh, maks);
        if (w, h) != (self.rw, self.rh) {
            self.rgb = perkecil_rgb(&self.rgb, self.rw, self.rh, w, h);
            (self.rw, self.rh) = (w, h);
        }
    }

    pub fn sumber_cmyk(&self, warna: &Warna) -> Result<Sumber> {
        anyhow::ensure!(self.rw == self.w && self.rh == self.h, "mentahan ringkas tidak boleh dipakai untuk cetak");
        // mentahan JPG CMYK: pakai nilai tinta aslinya apa adanya, tidak diubah sama sekali
        if let Some(px) = baca_jpg_cmyk(&self.jalur, self.w, self.h) {
            let l = match self.tinta_latar(&px) {
                Some(c) => c,
                None => tinta_satu(warna, self.latar())?,
            };
            return Ok(Sumber { latar: l.into(), asli: true, ..Sumber::baru(self.w, self.h, px) });
        }
        // mentahan RGB: konversi biasa lewat profil warna, tanpa aturan khusus
        let px = warna.rgb_ke_cmyk(&self.rgb, self.w, self.h)?;
        Ok(Sumber { latar: tinta_satu(warna, self.latar())?.into(), ..Sumber::baru(self.w, self.h, px) })
    }
}

/// Ukuran setelah sisi terpanjang dibatasi `maks` (tidak pernah memperbesar).
fn ukuran_maks(w: usize, h: usize, maks: usize) -> (usize, usize) {
    let f = maks as f64 / w.max(h).max(1) as f64;
    if f >= 1.0 {
        return (w, h);
    }
    (((w as f64 * f).round() as usize).max(1), ((h as f64 * f).round() as usize).max(1))
}

fn tinta_satu(warna: &Warna, rgb: [u8; 3]) -> Result<[u8; 4]> {
    let c = warna.rgb_ke_cmyk(&rgb, 1, 1)?;
    Ok([c[0], c[1], c[2], c[3]])
}

/// Ukuran yang tersedia di satu set pola, urut S..4XL.
pub fn ukuran_tersedia(folder_pola: &Path) -> Vec<String> {
    const URUT: [&str; 9] = ["XS", "S", "M", "L", "XL", "2XL", "3XL", "4XL", "5XL"];
    let mut v: Vec<String> = std::fs::read_dir(folder_pola)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let p = e.path();
            let n = p.file_stem()?.to_string_lossy().to_uppercase();
            // hanya file ukuran (S, M, 2XL, ...), bukan config.json / atur_bawaan.json
            let ukuran = n.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches('X');
            if p.extension()?.to_str()? == "json" && matches!(ukuran, "S" | "M" | "L") { Some(n) } else { None }
        })
        .collect();
    v.sort_by_key(|s| URUT.iter().position(|u| u == s).unwrap_or(99));
    v
}

pub fn jalur_pola(data: &Path, set: &str, size: &str) -> PathBuf {
    data.join("pola").join(set).join(format!("{size}.json"))
}

// ------------------------------------------------------------------ tampilan editorial (layar saja)

const BADAN_URUT: [&str; 5] = ["<DEPAN_KANAN>", "<DEPAN>", "<DEPAN_KIRI>", "<BELAKANG>", "<BELAKANG_ATAS>"];

/// Susunan khusus layar: semua panel ditegakkan (motif lurus), badan depan kanan, depan kiri dan
/// belakang dijajarkan rapat dengan kelim sejajar, panel lain ditata di sebelahnya.
/// Hasil ekspor tidak memakai ini.
pub fn tata_editorial(s: &Susunan) -> Susunan {
    let gap = 1.5 * s.ppc;
    // 1) linear tegak per panel (dari peta kanvas -> sumber)
    struct Bag {
        i: usize,
        q: [f64; 4],
        bb: (f64, f64, f64, f64),
    }
    let terap = |q: &[f64; 4], p: (f64, f64)| (q[0] * p.0 + q[1] * p.1, q[2] * p.0 + q[3] * p.1);
    let mut bag: Vec<Bag> = s
        .tempel
        .iter()
        .enumerate()
        .map(|(i, t)| {
            // q = rotasi yang membuat peta kanvas->sumber jadi skala lurus (cermin kiri-kanan dibiarkan)
            let q = penegak(&t.arah);
            let mut bb = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
            for p in t.poly.iter().flatten() {
                let (x, y) = terap(&q, *p);
                bb = (bb.0.min(x), bb.1.min(y), bb.2.max(x), bb.3.max(y));
            }
            Bag { i, q, bb }
        })
        .collect();
    // 2) posisi. Baris atas: depan kanan + depan kiri menyatu (motif bersambung) lalu belakang,
    //    kelim sejajar. Di bawahnya: panel lain berbaris rak.
    let mut geser = vec![(0.0f64, 0.0f64); bag.len()];
    let nama = |k: usize| s.tempel[bag[k].i].nama.as_str();
    let cari = |n: &str| (0..bag.len()).find(|&k| nama(k) == n);
    // peta tampilan -> sumber setelah ditegakkan & digeser g: inv(qT(p - g)) = M p + (t - M g)
    let peta = |k: usize| {
        let t = &s.tempel[bag[k].i].inv;
        let q = bag[k].q;
        // M = L q^T
        let m = [t.a * q[0] + t.b * q[1], t.a * q[2] + t.b * q[3], t.d * q[0] + t.e * q[1], t.d * q[2] + t.e * q[3]];
        (m, (t.c, t.f))
    };
    let mut badan: Vec<usize> = Vec::new();
    let mut x = gap;
    let mut kelompok_depan: Vec<usize> = Vec::new();
    let kanan = cari("<DEPAN_KANAN>");
    let kiri = cari("<DEPAN_KIRI>");
    let satu = cari("<DEPAN>");
    match (kanan, kiri) {
        (Some(a), Some(b)) => {
            // depan kanan diletakkan dulu; depan kiri ditaruh supaya motifnya menyambung persis
            geser[a] = (x - bag[a].bb.0, 0.0);
            let ((ma, ta), (mb, tb)) = (peta(a), peta(b));
            let norma = ma.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            let sama = ma.iter().zip(mb.iter()).all(|(u, v)| (u - v).abs() <= 1e-3 * norma);
            let det = ma[0] * ma[3] - ma[1] * ma[2];
            if sama && det.abs() > 1e-12 {
                // ga = gb dengan M gb = M ga + tb - ta
                let (ga, dt) = (geser[a], (tb.0 - ta.0, tb.1 - ta.1));
                let (mga0, mga1) = (ma[0] * ga.0 + ma[1] * ga.1, ma[2] * ga.0 + ma[3] * ga.1);
                let (r0, r1) = (mga0 + dt.0, mga1 + dt.1);
                geser[b] = ((ma[3] * r0 - ma[1] * r1) / det, (-ma[2] * r0 + ma[0] * r1) / det);
            } else {
                geser[b] = (x + (bag[a].bb.2 - bag[a].bb.0) - bag[b].bb.0, bag[a].bb.3 - bag[b].bb.3);
            }
            kelompok_depan = vec![a, b];
        }
        _ => {
            for k in [satu, kanan, kiri].into_iter().flatten() {
                geser[k] = (x - bag[k].bb.0, 0.0);
                x += bag[k].bb.2 - bag[k].bb.0;
                kelompok_depan.push(k);
            }
        }
    }
    let bb_kel = |ks: &[usize], geser: &[(f64, f64)]| {
        let mut r = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for &k in ks {
            let (b, g) = (bag[k].bb, geser[k]);
            r = (r.0.min(b.0 + g.0), r.1.min(b.1 + g.1), r.2.max(b.2 + g.0), r.3.max(b.3 + g.1));
        }
        r
    };
    badan.extend(kelompok_depan.iter().copied());
    let mut kelim = 0.0;
    if !kelompok_depan.is_empty() {
        let r = bb_kel(&kelompok_depan, &geser);
        x = r.2 + gap;
        kelim = r.3;
    }
    if let Some(k) = cari("<BELAKANG>") {
        let b = bag[k].bb;
        if badan.is_empty() {
            kelim = b.3 - b.1;
        }
        geser[k] = (x - b.0, kelim - b.3);
        badan.push(k);
        if let Some(y) = cari("<BELAKANG_ATAS>") {
            let by = bag[y].bb;
            let cx = (b.0 + b.2) / 2.0 + geser[k].0;
            geser[y] = (cx - (by.0 + by.2) / 2.0, b.1 + geser[k].1 - gap - by.3);
            badan.push(y);
        }
    }
    // angkat baris atas ke y = gap
    let mut bawah_atas = gap;
    let mut lebar_atas = 0.0f64;
    if !badan.is_empty() {
        let r = bb_kel(&badan, &geser);
        for &k in &badan {
            geser[k].0 += gap - r.0;
            geser[k].1 += gap - r.1;
        }
        bawah_atas = gap + (r.3 - r.1) + gap * 2.0;
        lebar_atas = r.2 - r.0;
    }
    // panel lain di bawahnya, selebar baris atas: tiap panel ditaruh di celah paling atas yang muat,
    // jadi lengan dan kerah mengisi ruang di samping pelapis dan pratinjaunya tidak jadi kecil memanjang
    let mut lain: Vec<usize> = (0..bag.len()).filter(|k| !badan.contains(k)).collect();
    lain.sort_by(|a, b| (bag[*b].bb.3 - bag[*b].bb.1).total_cmp(&(bag[*a].bb.3 - bag[*a].bb.1)));
    let batas = lebar_atas.max(lain.iter().map(|&k| bag[k].bb.2 - bag[k].bb.0).fold(0.0, f64::max));
    let mut terisi: Vec<(f64, f64, f64)> = Vec::new(); // kiri, kanan, bawah
    for &k in &lain {
        let bb = bag[k].bb;
        let (w, h) = (bb.2 - bb.0, bb.3 - bb.1);
        let atas = |x: f64| terisi.iter().filter(|t| t.0 < x + w + gap && x < t.1 + gap).map(|t| t.2 + gap).fold(bawah_atas, f64::max);
        let (x, y) = std::iter::once(gap)
            .chain(terisi.iter().map(|t| t.1 + gap))
            .filter(|x| *x <= gap || x + w <= gap + batas + 1.0)
            .map(|x| (x, atas(x)))
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0)))
            .unwrap_or((gap, bawah_atas));
        geser[k] = (x - bb.0, y - bb.1);
        terisi.push((x, x + w, y + h));
    }
    // 3) bangun susunan baru
    let mut tempel = Vec::new();
    let mut garis = Vec::new();
    let (mut cw, mut ch) = (0.0f64, 0.0f64);
    for (k, b) in bag.iter_mut().enumerate() {
        let t = &s.tempel[b.i];
        let (gx, gy) = geser[k];
        let q = b.q;
        let ke = |p: (f64, f64)| {
            let (x, y) = terap(&q, p);
            (x + gx, y + gy)
        };
        let poly: Vec<Vec<(f64, f64)>> = t.poly.iter().map(|sub| sub.iter().map(|p| ke(*p)).collect()).collect();
        // invers baru = inv lama o T^-1, T(p) = q p + g, T^-1(p) = q^T (p - g)
        let qi = Affine { a: q[0], b: q[2], c: -(q[0] * gx + q[2] * gy), d: q[1], e: q[3], f: -(q[1] * gx + q[3] * gy) };
        let inv = t.inv.mul(&qi);
        let ys = poly.iter().flatten().map(|p| p.1);
        let y0 = ys.clone().fold(f64::MAX, f64::min).floor() as i64 - 1;
        let y1 = ys.fold(f64::MIN, f64::max).ceil() as i64 + 1;
        for p in poly.iter().flatten() {
            cw = cw.max(p.0);
            ch = ch.max(p.1);
        }
        // garis potong milik panel ini ikut dipindah
        let (x0, ya, x1, yb) = {
            let mut r = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
            for p in t.poly.iter().flatten() {
                r = (r.0.min(p.0), r.1.min(p.1), r.2.max(p.0), r.3.max(p.1));
            }
            r
        };
        let tol = s.ppc * 0.5;
        for g in &s.garis {
            let n = g.pts.len().max(1) as f64;
            let (mx, my) = g.pts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0 / n, a.1 + p.1 / n));
            let semua_dalam = g.pts.iter().all(|p| p.0 >= x0 - tol && p.0 <= x1 + tol && p.1 >= ya - tol && p.1 <= yb + tol);
            if semua_dalam && mx >= x0 && mx <= x1 && my >= ya && my <= yb {
                garis.push(Garis { pts: g.pts.iter().map(|p| ke(*p)).collect(), tutup: g.tutup, hw: g.hw });
            }
        }
        tempel.push(Tempel {
            nama: t.nama.clone(),
            poly,
            inv,
            y0,
            y1,
            pusat: ke(t.pusat),
            putar_acuan: t.putar_acuan,
            mm: t.mm,
            ukuran: t.ukuran,
            polos: t.polos,
            sumber: t.sumber,
            warna: t.warna,
            isi: t.isi,
            tampil: q,
            // arah setelah ditata = arah lama o q^T
            arah: [
                t.arah[0] * q[0] + t.arah[1] * q[1],
                t.arah[0] * q[2] + t.arah[1] * q[3],
                t.arah[2] * q[0] + t.arah[3] * q[1],
                t.arah[2] * q[2] + t.arah[3] * q[3],
            ],
            tegak: t.tegak.mul(&qi),
            luas: t.luas,
            panel_logo: t.panel_logo.clone(),
        });
    }
    Susunan {
        cw: (cw + gap).ceil().max(1.0) as usize,
        ch: (ch + gap).ceil().max(1.0) as usize,
        ppc: s.ppc,
        tempel,
        label: Vec::new(),
        garis,
        teks: Vec::new(),
        src_w: s.src_w,
        src_h: s.src_h,
        catatan: s.catatan.clone(),
        seni: s.seni,
        left: s.left,
        top: s.top,
    }
}

/// Ekspor cetak: warna panel polos pilihan jadi tinta. Mentahan CMYK: tinta yang sama persis dengan motifnya,
/// supaya hitam motif dan hitam panel polos tidak beda. Selain itu lewat profil yang sama dengan gambar.
/// `gambar`: mentahan utama lalu mentahan 2.
pub fn warna_ke_cmyk(sus: &mut Susunan, warna: &Warna, gambar: &[(&Mentahan, &Sumber)]) {
    for t in &mut sus.tempel {
        if let Some(w) = t.warna {
            let asal = gambar.get(t.sumber as usize).or(gambar.first()).filter(|(_, s)| s.asli);
            if let Some(c) = asal.and_then(|(m, s)| m.tinta_dekat(w, &s.px)).or_else(|| tinta_satu(warna, w).ok()) {
                t.isi = Some(c);
            }
        }
    }
}

#[cfg(test)]
mod uji_rata {
    use super::*;

    /// Di semua set pola: sesudah diratakan, diratakan lagi tidak menggeser apa-apa (tepinya sudah tepat).
    #[test]
    fn rencana_rata_tepat() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let cfg = serde_json::json!({});
        let (mut n, mut beda_ukuran) = (0, 0f64);
        let sus = |set: &str, size: &str, atur: &AturPanel, cetak: bool| {
            let pola = Pola::baca(&jalur_pola(&data, set, size)).ok()?;
            let (cfg, acuan) = siapkan_set(&data, set, set, &cfg, &pola, size).ok()?;
            let acuan = acuan.and_then(|(s, u)| Pola::baca(&jalur_pola(&data, &s, &u)).ok());
            let s = susun(&Masukan { pola: &pola, cfg: &cfg, atur, src_w: 900, src_h: 1100, dpi: 20.0, kode: "uji", acuan: acuan.as_ref() }).ok()?;
            Some(if cetak { s } else { tata_editorial(&s) })
        };
        for set in ["KOKO PENDEK", "KEMEJA SLIM FIT PENDEK", "KEMEJA LEBAR REVISI", "SLIM FIT PANJANG"] {
            for cetak in [false, true] {
                let mut atur = AturPanel::new();
                let Some(s) = sus(set, "L", &atur, cetak) else { println!("{set}: tidak ada L"); continue };
                let nama: std::collections::BTreeSet<String> = s.tempel.iter().map(|t| t.nama.clone()).collect();
                for (i, p) in nama.iter().enumerate() {
                    atur.insert(p.clone(), Atur { dx: 1.5, dy: -2.0, putar: [0.0, 90.0, 12.0][i % 3], skala: 1.1, balik_h: i % 2 == 1, ..Default::default() });
                }
                for p in &nama {
                    for (r, tegak) in [(Rata::Kiri, Rata::Atas), (Rata::TengahDatar, Rata::TengahTegak), (Rata::Kanan, Rata::Bawah)] {
                        let mut a = atur.clone();
                        for r in [r, tegak] {
                            let (x, y) = sus(set, "L", &a, cetak).unwrap().ratakan(p, None, r).unwrap();
                            let v = a.get_mut(p).unwrap();
                            v.dx += x;
                            v.dy += y;
                        }
                        let s = sus(set, "L", &a, cetak).unwrap();
                        for r in [r, tegak] {
                            let (x, y) = s.ratakan(p, None, r).unwrap();
                            assert!(x.hypot(y) < 0.02, "{set} {p} {r:?} cetak={cetak}: sisa {x:.3} {y:.3} cm");
                            n += 1;
                            if let Some(s) = (!cetak).then(|| sus(set, "XL", &a, false)).flatten() {
                                if let Some((x, y)) = s.ratakan(p, None, r) {
                                    if x.hypot(y) > 0.5 { println!("beda XL: {set} {p} {r:?} {:.2} cm", x.hypot(y)); }
                                    beda_ukuran = beda_ukuran.max(x.hypot(y));
                                }
                            }
                        }
                    }
                }
            }
        }
        // setelan untuk --uji-ekspor: belakang rata kiri atas
        if let Ok(f) = std::env::var("IVY_TULIS_RATA") {
            let mut a = AturPanel::from([("<BELAKANG>".to_string(), Atur::default())]);
            for r in [Rata::Kiri, Rata::Atas] {
                let (x, y) = sus("KOKO PENDEK", "L", &a, false).unwrap().ratakan("<BELAKANG>", None, r).unwrap();
                let v = a.get_mut("<BELAKANG>").unwrap();
                v.dx += x;
                v.dy += y;
            }
            std::fs::write(f, serde_json::json!({ "*": a }).to_string()).unwrap();
        }
        println!("rata: {n} pemeriksaan, beda terbesar di XL {beda_ukuran:.2} cm");
        assert!(n > 100);
    }
}

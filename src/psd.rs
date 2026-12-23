//! Pembaca PSD/PSB secukupnya untuk mockup: struktur layer, mask, smart object,
//! fill warna dan Levels. Piksel layer dibaca belakangan (seek), jadi file 300 MB
//! tidak dimuat utuh ke RAM.

use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Kotak {
    pub top: i32,
    pub left: i32,
    pub bottom: i32,
    pub right: i32,
}

impl Kotak {
    pub fn w(&self) -> i32 {
        self.right - self.left
    }
    pub fn h(&self) -> i32 {
        self.bottom - self.top
    }
}

#[derive(Debug, Clone)]
pub struct Mask {
    pub kotak: Kotak,
    pub bawaan: u8,
    pub mati: bool,
    /// kotak asli di file (sebelum pratinjau diperkecil)
    pub asli: Kotak,
}

/// Mask vektor (bentuk/shape): tiap jalur = titik (kendali masuk, titik, kendali keluar) dalam pecahan kanvas.
#[derive(Debug, Clone, Default)]
pub struct Vektor {
    /// (cara gabung: 0 xor, 1 tambah, 2 kurangi, 3 iris, -1 lanjutan jalur sebelumnya; titik; tertutup)
    pub jalur: Vec<(i16, Vec<[[f64; 2]; 3]>)>,
    pub balik: bool,
    pub awal_penuh: bool,
}

#[derive(Debug, Clone)]
pub struct Slot {
    pub uid: String,
    /// sudut isi smart object di kanvas: kiri-atas, kanan-atas, kanan-bawah, kiri-bawah
    pub quad: [f64; 8],
    /// ukuran kanvas isi smart object
    pub ukuran: (f64, f64),
    pub warp: bool,
}

#[derive(Debug, Clone)]
pub struct Kanal {
    pub id: i16,
    pub pos: u64,
    pub len: u64,
}

#[derive(Debug, Clone)]
pub struct Layer {
    pub nama: String,
    pub kotak: Kotak,
    /// kotak asli di file (sebelum pratinjau diperkecil)
    pub asli: Kotak,
    pub vektor: Option<Vektor>,
    pub kanal: Vec<Kanal>,
    pub blend: [u8; 4],
    pub opasitas: u8,
    pub isi: u8,
    pub clip: bool,
    pub sembunyi: bool,
    pub mask: Option<Mask>,
    /// 0 biasa, 1/2 kepala grup (penutup dalam urutan file), 3 pembatas (awal grup)
    pub bagian: u32,
    pub warna: Option<[f32; 3]>,
    pub levels: Option<[[u16; 5]; 4]>,
    pub slot: Option<Slot>,
    /// adjustment / fitur yang belum didukung (nama kunci)
    pub tak_didukung: Vec<String>,
    pub efek: bool,
    /// efek aktif yang belum digambar Ivy (nama)
    pub efek_lain: Vec<String>,
    /// efek Drop Shadow (fx)
    pub bayangan: Vec<Bayangan>,
    /// adjustment Brightness/Contrast: (terang, kontras, legacy)
    pub terang_kontras: Option<(f32, f32, bool)>,
}

#[derive(Debug, Clone)]
pub struct Bayangan {
    pub warna: [f32; 3],
    pub opasitas: f32,
    pub blend: [u8; 4],
    /// sudut cahaya (derajat); None = pakai sudut global dokumen
    pub sudut: Option<f64>,
    pub jarak: f64,
    pub sebar: f64,
    pub ukuran: f64,
    /// "Layer Knocks Out Drop Shadow": bayangan tidak tampak di balik layernya walau layernya tembus
    pub tutup: bool,
}

/// kode enum mode blend di descriptor -> kunci blend 4 huruf
fn blend_dari_enum(s: &str) -> [u8; 4] {
    match s {
        "Mltp" => *b"mul ",
        "Scrn" => *b"scrn",
        "Ovrl" => *b"over",
        "Drkn" => *b"dark",
        "Lghn" => *b"lite",
        "HrdL" => *b"hLit",
        "SftL" => *b"sLit",
        "linearDodge" => *b"lddg",
        "linearBurn" => *b"lbrn",
        "CBrn" => *b"idiv",
        "CDdg" => *b"div ",
        "darkerColor" => *b"dkCl",
        "lighterColor" => *b"lgCl",
        "vividLight" => *b"vLit",
        "linearLight" => *b"lLit",
        "pinLight" => *b"pLit",
        "hardMix" => *b"hMix",
        "Dfrn" => *b"diff",
        "Xclu" => *b"smud",
        "H   " => *b"hue ",
        "Strt" => *b"sat ",
        "Clr " => *b"colr",
        "Lmns" => *b"lum ",
        _ => *b"norm",
    }
}

/// Efek layer: bayangan yang aktif + nama efek aktif yang belum digambar Ivy.
fn baca_efek(isi: &[u8]) -> (Vec<Bayangan>, Vec<String>) {
    let mut q = R::new(isi);
    if q.u32().is_err() || q.u32().is_err() {
        return Default::default();
    }
    let Ok(d) = descriptor(&mut q) else { return Default::default() };
    // mata "Effects" dimatikan: semua efek mati walaupun setelannya masih ada
    if matches!(d.get("masterFXSwitch"), Some(Nilai::Bool(false))) {
        return Default::default();
    }
    let nyala = |v: &Nilai| matches!(v.get("enab"), Some(Nilai::Bool(true)));
    let lain = [
        ("IrSh", "Inner Shadow"), ("OrGl", "Outer Glow"), ("IrGl", "Inner Glow"), ("ebbl", "Bevel & Emboss"), ("ChFX", "Satin"),
        ("SoFi", "Color Overlay"), ("GrFl", "Gradient Overlay"), ("patternFill", "Pattern Overlay"), ("FrFX", "Stroke"),
    ];
    let lain = lain.iter().filter(|(k, _)| d.get(k).is_some_and(nyala)).map(|(_, n)| n.to_string()).collect();
    let bayangan = match (d.get("DrSh"), d.get("dropShadowMulti")) {
        (_, Some(Nilai::Daftar(v))) if v.iter().any(nyala) => v.iter().filter(|v| nyala(v)).map(satu_bayangan).collect(),
        (Some(v), _) if !matches!(v.get("enab"), Some(Nilai::Bool(false))) => vec![satu_bayangan(v)],
        _ => vec![],
    };
    (bayangan, lain)
}

fn satu_bayangan(ds: &Nilai) -> Bayangan {
    let a = |k: &str, b: f64| ds.get(k).and_then(|v| v.angka()).unwrap_or(b);
    let warna = ds
        .get("Clr ")
        .map(|c| {
            let g = |k: &str| c.get(k).and_then(|v| v.angka()).unwrap_or(0.0) as f32 / 255.0;
            [g("Rd  "), g("Grn "), g("Bl  ")]
        })
        .unwrap_or([0.0; 3]);
    let blend = match ds.get("Md  ") {
        Some(Nilai::Teks(t)) => blend_dari_enum(t),
        _ => *b"mul ",
    };
    let global = !matches!(ds.get("uglg"), Some(Nilai::Bool(false)));
    Bayangan {
        warna,
        opasitas: (a("Opct", 75.0) / 100.0) as f32,
        blend,
        sudut: if global { None } else { Some(a("lagl", 120.0)) },
        jarak: a("Dstn", 5.0),
        sebar: a("Ckmt", 0.0),
        ukuran: a("blur", 5.0),
        tutup: !matches!(ds.get("layerConceals"), Some(Nilai::Bool(false))),
    }
}

/// Isi blok vmsk/vsms: catatan jalur 26 byte.
fn baca_vektor(isi: &[u8]) -> Option<Vektor> {
    let mut q = R::new(isi);
    q.u32().ok()?;
    let fl = q.u32().ok()?;
    if fl & 4 != 0 {
        return None; // mask vektor dimatikan
    }
    let mut v = Vektor { balik: fl & 1 != 0, ..Default::default() };
    while let Ok(c) = q.raw(26) {
        let jenis = u16::from_be_bytes([c[0], c[1]]);
        match jenis {
            0 | 3 => v.jalur.push((i16::from_be_bytes([c[4], c[5]]), Vec::new())),
            1 | 2 | 4 | 5 => {
                let n = |i: usize| i32::from_be_bytes([c[i], c[i + 1], c[i + 2], c[i + 3]]) as f64 / 16_777_216.0;
                if let Some((_, t)) = v.jalur.last_mut() {
                    t.push([[n(6), n(2)], [n(14), n(10)], [n(22), n(18)]]);
                }
            }
            8 => v.awal_penuh = c[3] != 0 || c[2] != 0,
            _ => {}
        }
    }
    (!v.jalur.is_empty() || v.awal_penuh).then_some(v)
}

pub struct Doc {
    pub jalur: PathBuf,
    pub w: u32,
    pub h: u32,
    pub psb: bool,
    pub layers: Vec<Layer>,
    pub gabungan_pos: u64,
    pub kanal: u16,
    /// pratinjau: semua ukuran sudah dibagi angka ini (1 = ukuran asli)
    pub bagi: i32,
    /// ukuran asli di file
    pub asli: (u32, u32),
    /// sudut cahaya global (resource 1037), untuk Drop Shadow "Use Global Light"
    pub sudut_global: f64,
}

struct R<'a> {
    b: &'a [u8],
    o: usize,
}

impl<'a> R<'a> {
    fn new(b: &'a [u8]) -> Self {
        R { b, o: 0 }
    }
    fn raw(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.o + n > self.b.len() {
            bail!("data PSD terpotong");
        }
        let s = &self.b[self.o..self.o + n];
        self.o += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.raw(1)?[0])
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.raw(2)?.try_into()?))
    }
    fn i16(&mut self) -> Result<i16> {
        Ok(i16::from_be_bytes(self.raw(2)?.try_into()?))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.raw(4)?.try_into()?))
    }
    fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_be_bytes(self.raw(4)?.try_into()?))
    }
    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_be_bytes(self.raw(8)?.try_into()?))
    }
    fn f64(&mut self) -> Result<f64> {
        Ok(f64::from_be_bytes(self.raw(8)?.try_into()?))
    }
}

// ------------------------------------------------------------------ descriptor

#[derive(Debug, Clone)]
pub enum Nilai {
    Obj(HashMap<String, Nilai>),
    Daftar(Vec<Nilai>),
    Angka(f64),
    Teks(String),
    Bool(bool),
    Lain,
}

impl Nilai {
    pub fn get(&self, k: &str) -> Option<&Nilai> {
        match self {
            Nilai::Obj(m) => m.get(k),
            _ => None,
        }
    }
    pub fn angka(&self) -> Option<f64> {
        match self {
            Nilai::Angka(v) => Some(*v),
            _ => None,
        }
    }
}

fn desc_id(r: &mut R) -> Result<String> {
    let n = r.u32()? as usize;
    let n = if n == 0 { 4 } else { n };
    Ok(String::from_utf8_lossy(r.raw(n)?).into_owned())
}

fn desc_nilai(r: &mut R, t: &[u8]) -> Result<Nilai> {
    Ok(match t {
        b"Objc" | b"GlbO" => descriptor(r)?,
        b"VlLs" => {
            let n = r.u32()?;
            let mut v = Vec::new();
            for _ in 0..n {
                let t = r.raw(4)?;
                v.push(desc_nilai(r, t)?);
            }
            Nilai::Daftar(v)
        }
        b"doub" => Nilai::Angka(r.f64()?),
        b"UntF" => {
            r.raw(4)?;
            Nilai::Angka(r.f64()?)
        }
        b"UnFl" => {
            r.raw(4)?;
            let n = r.u32()?;
            let mut v = Vec::new();
            for _ in 0..n {
                v.push(Nilai::Angka(r.f64()?));
            }
            Nilai::Daftar(v)
        }
        b"TEXT" => {
            let n = r.u32()? as usize;
            let s = r.raw(2 * n)?;
            let u: Vec<u16> = s.chunks(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
            Nilai::Teks(String::from_utf16_lossy(&u).trim_end_matches('\0').to_string())
        }
        b"enum" => {
            desc_id(r)?;
            Nilai::Teks(desc_id(r)?)
        }
        b"long" => Nilai::Angka(r.i32()? as f64),
        b"comp" => Nilai::Angka(r.u64()? as i64 as f64),
        b"bool" => Nilai::Bool(r.u8()? != 0),
        b"type" | b"GlbC" => {
            let n = r.u32()? as usize;
            r.raw(2 * n)?;
            desc_id(r)?;
            Nilai::Lain
        }
        b"tdta" => {
            let n = r.u32()? as usize;
            r.raw(n)?;
            Nilai::Lain
        }
        b"alis" => {
            let n = r.u32()? as usize;
            r.raw(n)?;
            Nilai::Lain
        }
        b"obj " => {
            // reference: jarang di bagian yang kita baca
            let n = r.u32()?;
            for _ in 0..n {
                let t = r.raw(4)?;
                match t {
                    b"prop" => {
                        let n = r.u32()? as usize;
                        r.raw(2 * n)?;
                        desc_id(r)?;
                        desc_id(r)?;
                    }
                    b"Clss" => {
                        let n = r.u32()? as usize;
                        r.raw(2 * n)?;
                        desc_id(r)?;
                    }
                    b"Enmr" => {
                        let n = r.u32()? as usize;
                        r.raw(2 * n)?;
                        desc_id(r)?;
                        desc_id(r)?;
                        desc_id(r)?;
                    }
                    b"rele" => {
                        let n = r.u32()? as usize;
                        r.raw(2 * n)?;
                        desc_id(r)?;
                        r.u32()?;
                    }
                    b"Idnt" | b"indx" => {
                        r.u32()?;
                    }
                    b"name" => {
                        let n = r.u32()? as usize;
                        r.raw(2 * n)?;
                        desc_id(r)?;
                        let n = r.u32()? as usize;
                        r.raw(2 * n)?;
                    }
                    _ => bail!("referensi descriptor tidak dikenal"),
                }
            }
            Nilai::Lain
        }
        _ => bail!("tipe descriptor {}", String::from_utf8_lossy(t)),
    })
}

fn descriptor(r: &mut R) -> Result<Nilai> {
    let n = r.u32()? as usize;
    r.raw(2 * n)?;
    desc_id(r)?;
    let mut m = HashMap::new();
    let k = r.u32()?;
    for _ in 0..k {
        let kunci = desc_id(r)?;
        let t = r.raw(4)?;
        let v = desc_nilai(r, t)?;
        m.insert(kunci, v);
    }
    Ok(Nilai::Obj(m))
}

// ------------------------------------------------------------------ baca

fn sudut_global(b: &[u8]) -> Option<f64> {
    let mut o = 0usize;
    while o + 12 <= b.len() {
        if &b[o..o + 4] != b"8BIM" {
            return None;
        }
        let id = u16::from_be_bytes([b[o + 4], b[o + 5]]);
        let nl = b[o + 6] as usize;
        let mut p = o + 7 + nl;
        if (1 + nl) % 2 == 1 {
            p += 1;
        }
        let sz = u32::from_be_bytes(b.get(p..p + 4)?.try_into().ok()?) as usize;
        let d = p + 4;
        if id == 1037 && sz >= 4 {
            return Some(i32::from_be_bytes(b.get(d..d + 4)?.try_into().ok()?) as f64);
        }
        o = d + sz + (sz % 2);
    }
    None
}

const PANJANG8: [&[u8; 4]; 13] = [
    b"LMsk", b"Lr16", b"Lr32", b"Layr", b"Mt16", b"Mt32", b"Mtrn", b"Alph", b"FMsk", b"lnk2", b"FEid", b"FXid", b"PxSD",
];

/// kunci adjustment yang belum dihitung ulang oleh Ivy
const ADJ_LAIN: [&str; 16] = [
    "hue2", "hue ", "curv", "blnc", "vibA", "phfl", "mixr", "selc", "post", "thrs", "grdm", "nvrt", "expA",
    "blwh", "GdFl", "PtFl",
];

impl Doc {
    pub fn buka(jalur: &Path) -> Result<Doc> {
        let mut f = BufReader::with_capacity(1 << 20, File::open(jalur).with_context(|| format!("Tidak bisa membuka {}", jalur.display()))?);
        let mut kepala = [0u8; 26];
        f.read_exact(&mut kepala)?;
        if &kepala[0..4] != b"8BPS" {
            bail!("Bukan file Photoshop (PSD/PSB)");
        }
        let ver = u16::from_be_bytes([kepala[4], kepala[5]]);
        let psb = ver == 2;
        let kanal = u16::from_be_bytes([kepala[12], kepala[13]]);
        let h = u32::from_be_bytes(kepala[14..18].try_into()?);
        let w = u32::from_be_bytes(kepala[18..22].try_into()?);
        let depth = u16::from_be_bytes([kepala[22], kepala[23]]);
        let mode = u16::from_be_bytes([kepala[24], kepala[25]]);
        if depth != 8 {
            bail!("PSD {depth}-bit belum didukung (pakai 8-bit)");
        }
        if mode != 3 {
            bail!("PSD harus mode RGB");
        }
        let baca_u32 = |f: &mut BufReader<File>| -> Result<u32> {
            let mut b = [0u8; 4];
            f.read_exact(&mut b)?;
            Ok(u32::from_be_bytes(b))
        };
        let baca_u64 = |f: &mut BufReader<File>| -> Result<u64> {
            let mut b = [0u8; 8];
            f.read_exact(&mut b)?;
            Ok(u64::from_be_bytes(b))
        };
        let n = baca_u32(&mut f)?;
        f.seek_relative(n as i64)?;
        // image resources: ambil sudut cahaya global (id 1037)
        let n = baca_u32(&mut f)?;
        let mut sumber = vec![0u8; n as usize];
        f.read_exact(&mut sumber)?;
        let sudut_global = sudut_global(&sumber).unwrap_or(120.0);
        let lm_len = if psb { baca_u64(&mut f)? } else { baca_u32(&mut f)? as u64 };
        let lm_mulai = f.stream_position()?;
        let li_len = if psb { baca_u64(&mut f)? } else { baca_u32(&mut f)? as u64 };
        let li_mulai = f.stream_position()?;
        let mut layers = Vec::new();
        if li_len > 0 {
            // bagian catatan layer kecil; baca sampai awal data kanal
            let mut b2 = [0u8; 2];
            f.read_exact(&mut b2)?;
            let cnt = i16::from_be_bytes(b2).unsigned_abs() as usize;
            // baca catatan secara bertahap: ukuran tak diketahui, jadi baca blok besar
            let mut buf = Vec::new();
            let batas = li_len.min(64 << 20) as usize;
            (&mut f).take(batas as u64).read_to_end(&mut buf)?;
            let mut r = R::new(&buf);
            for _ in 0..cnt {
                layers.push(baca_catatan(&mut r, psb)?);
            }
            let mut pos = li_mulai + 2 + r.o as u64;
            for ly in layers.iter_mut() {
                for k in ly.kanal.iter_mut() {
                    k.pos = pos;
                    pos += k.len;
                }
            }
        }
        let gabungan_pos = lm_mulai + lm_len;
        Ok(Doc { jalur: jalur.to_path_buf(), w, h, psb, layers, gabungan_pos, kanal, bagi: 1, asli: (w, h), sudut_global })
    }

    /// Buka untuk pratinjau: sisi terpanjang paling besar `maks`. Letak layer, mask, dan slot ikut dibagi rata,
    /// jadi pemakai Doc ini tidak perlu tahu bahwa gambarnya diperkecil.
    pub fn buka_kecil(jalur: &Path, maks: u32) -> Result<Doc> {
        let mut d = Doc::buka(jalur)?;
        let n = d.w.max(d.h).div_ceil(maks.max(200)) as i32;
        if n <= 1 {
            return Ok(d);
        }
        let k = |q: &Kotak| Kotak {
            top: q.top.div_euclid(n),
            left: q.left.div_euclid(n),
            bottom: -(-q.bottom).div_euclid(n),
            right: -(-q.right).div_euclid(n),
        };
        d.bagi = n;
        d.w = d.w.div_ceil(n as u32);
        d.h = d.h.div_ceil(n as u32);
        let f = n as f64;
        for ly in &mut d.layers {
            ly.kotak = k(&ly.asli);
            if let Some(m) = &mut ly.mask {
                m.kotak = k(&m.asli);
            }
            if let Some(s) = &mut ly.slot {
                s.quad.iter_mut().for_each(|v| *v /= f);
            }
            for b in &mut ly.bayangan {
                b.jarak /= f;
                b.ukuran /= f;
            }
        }
        Ok(d)
    }

    /// Kanal mask/alfa pada skala dokumen ini; di luar kotak aslinya bernilai `luar`.
    pub fn kanal_skala(&self, k: &Kanal, asli: &Kotak, luar: u8) -> Result<Option<Vec<u8>>> {
        let Some(v) = self.kanal(k, asli.w(), asli.h())? else { return Ok(None) };
        Ok(Some(if self.bagi == 1 { v } else { perkecil(&v, asli, self.bagi, Some(luar), None) }))
    }

    /// Piksel layer (R, G, B, alfa) pada skala dokumen ini. Kanal dibaca bersamaan.
    pub fn piksel(&self, ly: &Layer) -> Result<[Option<Vec<u8>>; 4]> {
        let cari = |id: i16| ly.kanal.iter().find(|k| k.id == id);
        let baca = |id: i16| cari(id).map_or(Ok(None), |k| self.kanal(k, ly.asli.w(), ly.asli.h()));
        let [r, g, b, a] = std::thread::scope(|s| [0, 1, 2, -1].map(|id| s.spawn(move || baca(id))).map(|t| t.join().unwrap()));
        let v = [r?, g?, b?, a?];
        if self.bagi == 1 {
            return Ok(v);
        }
        let alfa = v[3].as_deref();
        let n = self.bagi;
        Ok(std::thread::scope(|s| {
            [0usize, 1, 2, 3].map(|i| {
                let c = v[i].as_deref();
                s.spawn(move || c.map(|c| if i == 3 { perkecil(c, &ly.asli, n, Some(0), None) } else { perkecil(c, &ly.asli, n, None, alfa) }))
            })
            .map(|t| t.join().unwrap())
        }))
    }

    /// Baca satu kanal layer (u8, w*h). None jika kosong.
    pub fn kanal(&self, k: &Kanal, w: i32, h: i32) -> Result<Option<Vec<u8>>> {
        if w <= 0 || h <= 0 || k.len <= 2 {
            return Ok(None);
        }
        let (w, h) = (w as usize, h as usize);
        let mut f = File::open(&self.jalur)?;
        f.seek(SeekFrom::Start(k.pos))?;
        let mut data = vec![0u8; k.len as usize];
        f.read_exact(&mut data)?;
        let comp = u16::from_be_bytes([data[0], data[1]]);
        let isi = &data[2..];
        match comp {
            0 => Ok(Some(isi[..(w * h).min(isi.len())].to_vec())),
            1 => Ok(Some(rle(isi, w, h, self.psb)?)),
            _ => bail!("Kanal terkompresi ZIP belum didukung (simpan ulang PSD tanpa kompresi ZIP)"),
        }
    }

    /// Gambar gabungan buatan Photoshop pada skala dokumen ini.
    pub fn gabungan(&self) -> Result<Option<Vec<u8>>> {
        let Some(rgb) = self.gabungan_asli()? else { return Ok(None) };
        if self.bagi == 1 {
            return Ok(Some(rgb));
        }
        let (w, h, n) = (self.asli.0 as usize, self.asli.1 as usize, self.bagi as usize);
        let mut out = Vec::with_capacity((self.w * self.h * 3) as usize);
        for y in (0..h).step_by(n) {
            for x in (0..w).step_by(n) {
                let (mut j, mut c) = ([0u32; 3], 0);
                for yy in y..(y + n).min(h) {
                    for p in rgb[(yy * w + x) * 3..(yy * w + (x + n).min(w)) * 3].chunks_exact(3) {
                        (0..3).for_each(|i| j[i] += p[i] as u32);
                        c += 1;
                    }
                }
                out.extend(j.map(|v| (v / c) as u8));
            }
        }
        Ok(Some(out))
    }

    fn gabungan_asli(&self) -> Result<Option<Vec<u8>>> {
        let (w, h) = (self.asli.0 as usize, self.asli.1 as usize);
        let mut f = BufReader::new(File::open(&self.jalur)?);
        f.seek(SeekFrom::Start(self.gabungan_pos))?;
        let mut b2 = [0u8; 2];
        f.read_exact(&mut b2)?;
        let comp = u16::from_be_bytes(b2);
        let ch = self.kanal as usize;
        let mut rgb = vec![0u8; w * h * 3];
        match comp {
            0 => {
                for c in 0..3 {
                    let mut p = vec![0u8; w * h];
                    f.read_exact(&mut p)?;
                    for i in 0..w * h {
                        rgb[i * 3 + c] = p[i];
                    }
                }
            }
            1 => {
                let lebar = if self.psb { 4 } else { 2 };
                let mut cnt = vec![0u8; h * ch * lebar];
                f.read_exact(&mut cnt)?;
                let jumlah: Vec<usize> = cnt
                    .chunks(lebar)
                    .map(|c| if lebar == 4 { u32::from_be_bytes(c.try_into().unwrap()) as usize } else { u16::from_be_bytes([c[0], c[1]]) as usize })
                    .collect();
                for c in 0..3 {
                    for y in 0..h {
                        let mut d = vec![0u8; jumlah[c * h + y]];
                        f.read_exact(&mut d)?;
                        let baris = unpack(&d, w);
                        for x in 0..w {
                            rgb[(y * w + x) * 3 + c] = baris[x];
                        }
                    }
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(rgb))
    }
}

/// Rata-rata kotak n x n yang sejajar kanvas. `luar` = nilai di luar kotak asli (None = tidak dihitung);
/// `bobot` = alfa, supaya warna piksel transparan tidak ikut mengotori tepi.
fn perkecil(v: &[u8], asli: &Kotak, n: i32, luar: Option<u8>, bobot: Option<&[u8]>) -> Vec<u8> {
    let (aw, x0, y0) = (asli.w(), asli.left.div_euclid(n), asli.top.div_euclid(n));
    let (x1, y1) = (-(-asli.right).div_euclid(n), -(-asli.bottom).div_euclid(n));
    let mut out = Vec::with_capacity(((x1 - x0) * (y1 - y0)).max(0) as usize);
    for y in y0..y1 {
        let (ya, yb) = ((y * n).max(asli.top), ((y + 1) * n).min(asli.bottom));
        for x in x0..x1 {
            let (xa, xb) = ((x * n).max(asli.left), ((x + 1) * n).min(asli.right));
            let (mut j, mut b, mut c, mut polos) = (0u32, 0u32, 0u32, 0u32);
            for yy in ya..yb {
                let o = ((yy - asli.top) * aw) as usize;
                let (a, z) = (o + (xa - asli.left) as usize, o + (xb - asli.left) as usize);
                for i in a..z {
                    let q = v.get(i).copied().unwrap_or(0) as u32;
                    c += 1;
                    polos += q;
                    if let Some(w) = bobot {
                        let w = w.get(i).copied().unwrap_or(0) as u32;
                        j += q * w;
                        b += w;
                    }
                }
            }
            out.push(match luar {
                Some(l) => ((polos + l as u32 * ((n * n) as u32 - c)) / (n * n) as u32) as u8,
                None if b > 0 => (j / b) as u8,
                None => (polos / c.max(1)) as u8,
            });
        }
    }
    out
}

fn unpack(d: &[u8], n: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n);
    let mut i = 0;
    while i < d.len() && out.len() < n {
        let c = d[i];
        i += 1;
        if c < 128 {
            let m = c as usize + 1;
            let e = (i + m).min(d.len());
            out.extend_from_slice(&d[i..e]);
            i += m;
        } else if c > 128 {
            if i < d.len() {
                out.extend(std::iter::repeat_n(d[i], 257 - c as usize));
            }
            i += 1;
        }
    }
    out.resize(n, 0);
    out
}

fn rle(d: &[u8], w: usize, h: usize, psb: bool) -> Result<Vec<u8>> {
    let lebar = if psb { 4 } else { 2 };
    if d.len() < h * lebar {
        bail!("kanal RLE terpotong");
    }
    let mut o = h * lebar;
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        let c = &d[y * lebar..y * lebar + lebar];
        let n = if psb { u32::from_be_bytes(c.try_into()?) as usize } else { u16::from_be_bytes([c[0], c[1]]) as usize };
        let e = (o + n).min(d.len());
        out.extend(unpack(&d[o..e], w));
        o += n;
    }
    Ok(out)
}

fn baca_catatan(r: &mut R, psb: bool) -> Result<Layer> {
    let kotak = Kotak { top: r.i32()?, left: r.i32()?, bottom: r.i32()?, right: r.i32()? };
    let nk = r.u16()?;
    let mut kanal = Vec::new();
    for _ in 0..nk {
        let id = r.i16()?;
        let len = if psb { r.u64()? } else { r.u32()? as u64 };
        kanal.push(Kanal { id, pos: 0, len });
    }
    r.raw(4)?;
    let blend: [u8; 4] = r.raw(4)?.try_into()?;
    let opasitas = r.u8()?;
    let clip = r.u8()? != 0;
    let flags = r.u8()?;
    r.u8()?;
    let extra = r.u32()? as usize;
    let akhir = r.o + extra;
    let mn = r.u32()? as usize;
    let ms = r.o;
    let mut mask = None;
    if mn >= 20 {
        let k = Kotak { top: r.i32()?, left: r.i32()?, bottom: r.i32()?, right: r.i32()? };
        let bawaan = r.u8()?;
        let fl = r.u8()?;
        mask = Some(Mask { asli: k.clone(), kotak: k, bawaan, mati: fl & 2 != 0 });
    }
    r.o = ms + mn;
    let n = r.u32()? as usize;
    r.raw(n)?;
    let nl = r.u8()? as usize;
    let mut nama = String::from_utf8_lossy(r.raw(nl)?).into_owned();
    let pad = (1 + nl) % 4;
    if pad != 0 {
        r.raw(4 - pad)?;
    }
    let mut ly = Layer {
        nama: String::new(),
        asli: kotak.clone(),
        kotak,
        vektor: None,
        kanal,
        blend,
        opasitas,
        isi: 255,
        clip,
        sembunyi: flags & 2 != 0,
        mask,
        bagian: 0,
        warna: None,
        levels: None,
        slot: None,
        tak_didukung: Vec::new(),
        efek: false,
        efek_lain: Vec::new(),
        bayangan: Vec::new(),
        terang_kontras: None,
    };
    while r.o + 12 <= akhir {
        r.raw(4)?;
        let k: [u8; 4] = r.raw(4)?.try_into()?;
        let ln = if psb && PANJANG8.contains(&&k) { r.u64()? as usize } else { r.u32()? as usize };
        let s = r.o;
        let isi = &r.b[s..(s + ln).min(r.b.len())];
        let kunci = String::from_utf8_lossy(&k).into_owned();
        match &k {
            b"luni" => {
                let mut q = R::new(isi);
                let m = q.u32()? as usize;
                let u: Vec<u16> = q.raw(2 * m)?.chunks(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
                nama = String::from_utf16_lossy(&u).trim_end_matches('\0').to_string();
            }
            b"lsct" | b"lsdk" => {
                let mut q = R::new(isi);
                ly.bagian = q.u32()?;
                if ln >= 12 && &isi[4..8] == b"8BIM" {
                    ly.blend = isi[8..12].try_into()?;
                }
            }
            b"iOpa" => ly.isi = isi[0],
            b"SoCo" => {
                let mut q = R::new(&isi[4..]);
                if let Ok(d) = descriptor(&mut q) {
                    if let Some(c) = d.get("Clr ") {
                        let g = |k: &str| c.get(k).and_then(|v| v.angka()).unwrap_or(0.0) as f32 / 255.0;
                        ly.warna = Some([g("Rd  "), g("Grn "), g("Bl  ")]);
                    }
                }
            }
            b"levl" => {
                let mut q = R::new(isi);
                q.u16()?;
                let mut lv = [[0u16; 5]; 4];
                for rec in lv.iter_mut() {
                    for v in rec.iter_mut() {
                        *v = q.u16()?;
                    }
                }
                ly.levels = Some(lv);
            }
            b"SoLd" => {
                let mut q = R::new(isi);
                q.raw(4)?;
                q.u32()?;
                q.u32()?;
                if let Ok(d) = descriptor(&mut q) {
                    let uid = match d.get("Idnt") {
                        Some(Nilai::Teks(s)) => s.clone(),
                        _ => String::new(),
                    };
                    let ambil = |k: &str| -> Option<[f64; 8]> {
                        if let Some(Nilai::Daftar(v)) = d.get(k) {
                            let a: Vec<f64> = v.iter().filter_map(|x| x.angka()).collect();
                            if a.len() == 8 {
                                return Some(a.try_into().unwrap());
                            }
                        }
                        None
                    };
                    let quad = ambil("nonAffineTransform").or_else(|| ambil("Trnf"));
                    let ukuran = d.get("Sz  ").map(|s| {
                        (s.get("Wdth").and_then(|v| v.angka()).unwrap_or(0.0), s.get("Hght").and_then(|v| v.angka()).unwrap_or(0.0))
                    });
                    let warp = match d.get("warp").and_then(|w| w.get("warpStyle")) {
                        Some(Nilai::Teks(s)) => s != "warpNone",
                        _ => false,
                    };
                    if let (Some(quad), Some(ukuran)) = (quad, ukuran) {
                        ly.slot = Some(Slot { uid, quad, ukuran, warp });
                    }
                }
            }
            b"lfx2" => {
                ly.efek = true;
                let (b, lain) = baca_efek(isi);
                ly.bayangan = b;
                ly.efek_lain = lain;
            }
            b"vmsk" | b"vsms" => ly.vektor = baca_vektor(isi),
            b"lrFX" => ly.efek = true,
            b"CgEd" => {
                let mut q = R::new(isi);
                if q.u32().is_ok() {
                    if let Ok(d) = descriptor(&mut q) {
                        let b = d.get("Brgh").and_then(|v| v.angka()).unwrap_or(0.0) as f32;
                        let c = d.get("Cntr").and_then(|v| v.angka()).unwrap_or(0.0) as f32;
                        let lama = matches!(d.get("useLegacy"), Some(Nilai::Bool(true)));
                        ly.terang_kontras = Some((b, c, lama));
                    }
                }
            }
            b"brit" => {
                if ly.terang_kontras.is_none() && isi.len() >= 4 {
                    let b = i16::from_be_bytes([isi[0], isi[1]]) as f32;
                    let c = i16::from_be_bytes([isi[2], isi[3]]) as f32;
                    ly.terang_kontras = Some((b, c, true));
                }
            }
            _ => {
                if ADJ_LAIN.contains(&kunci.as_str()) {
                    ly.tak_didukung.push(kunci);
                }
            }
        }
        r.o = s + ln;
    }
    r.o = akhir;
    ly.nama = nama;
    Ok(ly)
}

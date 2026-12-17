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
}

pub struct Doc {
    pub jalur: PathBuf,
    pub w: u32,
    pub h: u32,
    pub psb: bool,
    pub layers: Vec<Layer>,
    pub gabungan_pos: u64,
    pub kanal: u16,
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

const PANJANG8: [&[u8; 4]; 13] = [
    b"LMsk", b"Lr16", b"Lr32", b"Layr", b"Mt16", b"Mt32", b"Mtrn", b"Alph", b"FMsk", b"lnk2", b"FEid", b"FXid", b"PxSD",
];

/// kunci adjustment yang belum dihitung ulang oleh Ivy
const ADJ_LAIN: [&str; 18] = [
    "brit", "CgEd", "hue2", "hue ", "curv", "blnc", "vibA", "phfl", "mixr", "selc", "post", "thrs", "grdm", "nvrt", "expA",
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
        let n = baca_u32(&mut f)?;
        f.seek_relative(n as i64)?;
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
        Ok(Doc { jalur: jalur.to_path_buf(), w, h, psb, layers, gabungan_pos, kanal })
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

    /// Gambar gabungan buatan Photoshop (untuk pembanding kualitas).
    pub fn gabungan(&self) -> Result<Option<Vec<u8>>> {
        let (w, h) = (self.w as usize, self.h as usize);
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
        mask = Some(Mask { kotak: k, bawaan, mati: fl & 2 != 0 });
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
        kotak,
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
            b"lfx2" | b"lrFX" => ly.efek = true,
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

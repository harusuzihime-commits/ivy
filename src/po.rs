//! Ganti PO / tidak PO untuk file mass update Shopee dan TikTok Shop.
//!
//! Port dari `D:\AUTO PO GAK PO\ganti_po.py` (mode massal) dan
//! `D:\file pindahan\FIREBASE\PROGRAM PRE ORDER\preorder_engine.py` (mode pintar).
//!
//! File Shopee tidak bisa dibuka pustaka Excel biasa, jadi XML di dalam xlsx diubah
//! langsung, dan hanya sel kolom pre-order di baris produk yang disentuh. Bagian lain
//! zip disalin mentah (byte-identik), lalu hasilnya dibuka ulang dan diperiksa.

use anyhow::{Result, anyhow, bail};
use fancy_regex::Regex;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const TEKS: &str = "xl/sharedStrings.xml";

static RE_BARIS: LazyLock<Regex> =
    LazyLock::new(|| fancy_regex::RegexBuilder::new(r"(?s)<row\b([^>]*)(?<!/)>(.*?)</row>").backtrack_limit(usize::MAX / 2).build().unwrap());
static RE_SEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<c\b([^>]*?)(?:/>|>(.*?)</c>)").unwrap());
static RE_SI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<si\s*/>|<si>(.*?)</si>").unwrap());
static RE_T: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<t\b[^>]*>(.*?)</t>").unwrap());
static RE_V: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<v>(.*?)</v>").unwrap());
static RE_RENTANG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+)\s*-\s*(\d+)$").unwrap());
static RE_DV: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<dataValidation\b[^>]*>.*?</dataValidation>").unwrap());
static RE_HASIL_LAMA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)_(PO\d+|NONPO|PINTAR)(_\d+)?\.xlsx$").unwrap());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Shopee,
    TikTok,
}

impl Platform {
    pub fn nama(self) -> &'static str {
        match self {
            Platform::Shopee => "Shopee",
            Platform::TikTok => "TikTok",
        }
    }
}

// ---------------------------------------------------------------- util XML

pub fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i..];
        if let Some(j) = after.find(';') {
            let ent = &after[1..j];
            let rep = match ent {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                    u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32)
                }
                _ if ent.starts_with('#') => ent[1..].parse::<u32>().ok().and_then(char::from_u32),
                _ => None,
            };
            if let Some(c) = rep {
                out.push(c);
                rest = &after[j + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &after[1..];
    }
    out.push_str(rest);
    out
}

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Nilai atribut `nama="..."` (tidak cocok dengan `x:nama` atau `abcnama`).
fn atribut<'a>(attrs: &'a str, nama: &str) -> Option<&'a str> {
    let pola = format!("{nama}=\"");
    let mut start = 0;
    while let Some(i) = attrs[start..].find(&pola) {
        let pos = start + i;
        let ok = pos == 0 || {
            let c = attrs[..pos].chars().last().unwrap();
            !(c.is_alphanumeric() || c == '_' || c == ':')
        };
        if ok {
            let v0 = pos + pola.len();
            let v1 = attrs[v0..].find('"')? + v0;
            return Some(&attrs[v0..v1]);
        }
        start = pos + pola.len();
    }
    None
}

fn hapus_atribut_t(attrs: &str) -> String {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\s+t="[^"]*""#).unwrap());
    RE.replace_all(attrs, "").trim_end().to_string()
}

fn pecah_ref(r: &str) -> Option<(String, u32)> {
    let huruf: String = r.chars().take_while(|c| c.is_ascii_uppercase()).collect();
    let angka = &r[huruf.len()..];
    if huruf.is_empty() || angka.is_empty() || !angka.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((huruf, angka.parse().ok()?))
}

fn no_kolom(h: &str) -> u32 {
    h.bytes().fold(0, |n, b| n * 26 + (b - b'A' + 1) as u32)
}

fn baca_teks_bersama(xml: &str) -> Vec<String> {
    RE_SI
        .captures_iter(xml)
        .filter_map(|c| c.ok())
        .map(|c| {
            let isi = c.get(1).map(|m| m.as_str()).unwrap_or("");
            let gab: String = RE_T
                .captures_iter(isi)
                .filter_map(|t| t.ok())
                .map(|t| t.get(1).map(|m| m.as_str()).unwrap_or("").to_string())
                .collect();
            unescape(&gab)
        })
        .collect()
}

fn nilai_sel(attrs: &str, isi: Option<&str>, teks: &[String]) -> String {
    let Some(isi) = isi else { return String::new() };
    let v = RE_V.captures(isi).ok().flatten().and_then(|c| c.get(1).map(|m| m.as_str().to_string()));
    if atribut(attrs, "t") == Some("s") {
        return v.and_then(|i| i.trim().parse::<usize>().ok()).and_then(|i| teks.get(i).cloned()).unwrap_or_default();
    }
    if let Some(v) = v {
        return unescape(&v);
    }
    let gab: String = RE_T
        .captures_iter(isi)
        .filter_map(|t| t.ok())
        .map(|t| t.get(1).map(|m| m.as_str()).unwrap_or("").to_string())
        .collect();
    unescape(&gab)
}

fn baca_lembar(xml: &str, teks: &[String]) -> HashMap<String, String> {
    let mut hasil = HashMap::new();
    for b in RE_BARIS.captures_iter(xml).filter_map(|c| c.ok()) {
        let isi_baris = b.get(2).map(|m| m.as_str()).unwrap_or("");
        for s in RE_SEL.captures_iter(isi_baris).filter_map(|c| c.ok()) {
            let attrs = s.get(1).map(|m| m.as_str()).unwrap_or("");
            if let Some(r) = atribut(attrs, "r") {
                hasil.insert(r.to_string(), nilai_sel(attrs, s.get(2).map(|m| m.as_str()), teks));
            }
        }
    }
    hasil
}

fn baca_entri(z: &mut zip::ZipArchive<Cursor<&[u8]>>, nama: &str) -> Option<Vec<u8>> {
    let mut f = z.by_name(nama).ok()?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn daftar_nama(z: &zip::ZipArchive<Cursor<&[u8]>>) -> Vec<String> {
    z.file_names().filter_map(|n| n.ok()).map(|n| n.to_string()).collect()
}

fn lembar_pertama(z: &mut zip::ZipArchive<Cursor<&[u8]>>) -> String {
    let coba = |z: &mut zip::ZipArchive<Cursor<&[u8]>>| -> Option<String> {
        let wb = String::from_utf8(baca_entri(z, "xl/workbook.xml")?).ok()?;
        let i = wb.find("<sheet ")?;
        let tag = &wb[i..i + wb[i..].find('>')?];
        let rid = atribut(tag, "r:id")?.to_string();
        let rels = String::from_utf8(baca_entri(z, "xl/_rels/workbook.xml.rels")?).ok()?;
        let mut pos = 0;
        while let Some(k) = rels[pos..].find("<Relationship") {
            let a = pos + k;
            let e = a + rels[a..].find('>')?;
            let tag = &rels[a..e];
            if atribut(tag, "Id") == Some(rid.as_str()) {
                let target = atribut(tag, "Target")?;
                let jalur = if let Some(t) = target.strip_prefix('/') { t.to_string() } else { format!("xl/{target}") };
                if daftar_nama(z).contains(&jalur) {
                    return Some(jalur);
                }
            }
            pos = e;
        }
        None
    };
    coba(z).unwrap_or_else(|| "xl/worksheets/sheet1.xml".into())
}

// ---------------------------------------------------------------- Buku

/// Satu file Excel Shopee/TikTok yang sudah dibaca.
pub struct Buku {
    pub data: Vec<u8>,
    pub lembar: String,
    xml_lembar: String,
    xml_teks: Option<String>,
    teks: Vec<String>,
    pub sel: HashMap<String, String>,
    pub platform: Platform,
    kol: HashMap<&'static str, String>,
    pub baris_data: Vec<u32>,
    rentang_tiktok: (u32, u32),
}

#[derive(Debug, Clone, Default)]
pub struct Ringkasan {
    pub platform: String,
    pub merek: String,
    pub produk: usize,
    pub variasi: usize,
    pub po: BTreeMap<u32, usize>,
    pub nonpo: usize,
}

impl Ringkasan {
    pub fn status(&self) -> String {
        if self.po.is_empty() {
            "Tidak PO".into()
        } else if self.nonpo == 0 && self.po.len() == 1 {
            format!("PO {} hari", self.po.keys().next().unwrap())
        } else {
            let po: usize = self.po.values().sum();
            format!("Campuran ({po} PO, {} non-PO)", self.nonpo)
        }
    }
}

impl Buku {
    pub fn baca(data: Vec<u8>) -> Result<Buku> {
        let (lembar, xml_lembar, xml_teks) = {
            let mut z = zip::ZipArchive::new(Cursor::new(data.as_slice()))
                .map_err(|_| anyhow!("Bukan file Excel yang bisa dibaca."))?;
            let lembar = lembar_pertama(&mut z);
            let xml_lembar = baca_entri(&mut z, &lembar)
                .ok_or_else(|| anyhow!("Bukan file mass update Shopee atau TikTok."))?;
            let xml_teks = baca_entri(&mut z, TEKS);
            (
                lembar,
                String::from_utf8(xml_lembar)?,
                xml_teks.map(String::from_utf8).transpose()?,
            )
        };
        let teks = xml_teks.as_deref().map(baca_teks_bersama).unwrap_or_default();
        let sel = baca_lembar(&xml_lembar, &teks);
        let mut kepala: HashMap<String, String> = HashMap::new();
        for (r, v) in &sel {
            if let Some((k, 1)) = pecah_ref(r) {
                if !v.trim().is_empty() {
                    kepala.insert(v.trim().to_string(), k);
                }
            }
        }
        let shopee: [(&'static str, &str); 7] = [
            ("id", "et_title_product_id"),
            ("produk", "et_title_product_name"),
            ("target", "et_title_product_dts"),
            ("nonpo", "et_title_non_pre_order_dts"),
            ("rentang", "et_title_pre_order_dts_range"),
            ("sku", "et_title_parent_sku"),
            ("variasi", "et_title_variation_id"),
        ];
        let tiktok: [(&'static str, &str); 4] =
            [("id", "product_id"), ("produk", "product_name"), ("target", "pre_order_time"), ("variasi", "sku_id")];
        let (platform, peta): (Platform, Vec<(&'static str, &str)>) =
            if kepala.contains_key("et_title_product_dts") && kepala.contains_key("et_title_product_id") {
                (Platform::Shopee, shopee.to_vec())
            } else if kepala.contains_key("pre_order_time") && kepala.contains_key("product_id") {
                (Platform::TikTok, tiktok.to_vec())
            } else {
                bail!("Bukan file mass update Shopee atau TikTok.");
            };
        if platform == Platform::Shopee && xml_teks.is_none() {
            bail!("File Shopee ini tidak lengkap.");
        }
        let mut kol = HashMap::new();
        for (k, v) in peta {
            if let Some(c) = kepala.get(v) {
                kol.insert(k, c.clone());
            } else if matches!(k, "nonpo" | "rentang") {
                bail!("Kolom {v} tidak ada di file ini.");
            }
        }
        let id = kol["id"].clone();
        let mut baris_data: Vec<u32> = sel
            .iter()
            .filter_map(|(r, v)| {
                let (k, no) = pecah_ref(r)?;
                (k == id && no > 1 && !v.trim().is_empty() && v.trim().chars().all(|c| c.is_ascii_digit()))
                    .then_some(no)
            })
            .collect();
        baris_data.sort();
        if baris_data.is_empty() {
            bail!("Tidak ada baris produk di file ini.");
        }
        let mut buku = Buku {
            data,
            lembar,
            xml_lembar,
            xml_teks,
            teks,
            sel,
            platform,
            kol,
            baris_data,
            rentang_tiktok: (3, 15),
        };
        if platform == Platform::TikTok {
            buku.rentang_tiktok = buku.cari_rentang_tiktok();
        }
        Ok(buku)
    }

    pub fn isi(&self, kunci: &str, no: u32) -> String {
        self.kol
            .get(kunci)
            .and_then(|k| self.sel.get(&format!("{k}{no}")))
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    }

    fn cari_rentang_tiktok(&self) -> (u32, u32) {
        let kol = &self.kol["target"];
        let re1 = Regex::new(r"<formula1>(\d+)</formula1>").unwrap();
        let re2 = Regex::new(r"<formula2>(\d+)</formula2>").unwrap();
        let sq = Regex::new(&format!(r#"sqref="{kol}\d"#)).unwrap();
        for dv in RE_DV.find_iter(&self.xml_lembar).filter_map(|m| m.ok()) {
            let dv = dv.as_str();
            if sq.is_match(dv).unwrap_or(false) {
                let a = re1.captures(dv).ok().flatten().and_then(|c| g(&c, 1).parse().ok());
                let b = re2.captures(dv).ok().flatten().and_then(|c| g(&c, 1).parse().ok());
                if let (Some(a), Some(b)) = (a, b) {
                    return (a, b);
                }
            }
        }
        (3, 15)
    }

    /// Batas PO yang dibolehkan baris ini (untuk ditampilkan).
    pub fn batas_po(&self) -> (u32, u32) {
        if self.platform == Platform::TikTok {
            return self.rentang_tiktok;
        }
        let no = self.baris_data[0];
        let r = self.isi("rentang", no);
        RE_RENTANG
            .captures(r.as_str())
            .ok()
            .flatten()
            .and_then(|c| Some((g(&c, 1).parse().ok()?, g(&c, 2).parse().ok()?)))
            .unwrap_or((3, 30))
    }

    /// Teks yang harus ada di kolom pre-order baris `no`. hari = 0 berarti tidak PO.
    pub fn target(&self, no: u32, hari: u32) -> Result<String> {
        if self.platform == Platform::TikTok {
            if hari == 0 {
                return Ok(String::new());
            }
            let (lo, hi) = self.rentang_tiktok;
            if !(lo..=hi).contains(&hari) {
                bail!("PO {hari} hari di luar batas TikTok ({lo} - {hi} hari).");
            }
            return Ok(hari.to_string());
        }
        if hari == 0 {
            let v = self.isi("nonpo", no);
            if v.is_empty() || !v.chars().all(|c| c.is_ascii_digit()) {
                bail!("Baris {no}: nilai Non Pre-Order tidak terbaca ({v:?}).");
            }
            return Ok(v);
        }
        let r = self.isi("rentang", no);
        let c = RE_RENTANG
            .captures(r.as_str())
            .ok()
            .flatten()
            .ok_or_else(|| anyhow!("Baris {no}: rentang Pre-order tidak terbaca ({r:?})."))?;
        let (lo, hi): (u32, u32) = (g(&c, 1).parse()?, g(&c, 2).parse()?);
        if !(lo..=hi).contains(&hari) {
            bail!("PO {hari} hari di luar batas Shopee ({r} hari).");
        }
        Ok(hari.to_string())
    }

    pub fn ringkas(&self) -> Ringkasan {
        let mut produk = HashSet::new();
        let mut kata: HashMap<String, usize> = HashMap::new();
        let mut r = Ringkasan { platform: self.platform.nama().into(), ..Default::default() };
        for &no in &self.baris_data {
            produk.insert(self.isi("id", no));
            if let Some(w) = self.isi("produk", no).split_whitespace().next() {
                *kata.entry(w.to_string()).or_default() += 1;
            }
            let dts = self.isi("target", no);
            match dts.parse::<u32>() {
                Ok(d) if d >= 3 => *r.po.entry(d).or_default() += 1,
                _ => r.nonpo += 1,
            }
        }
        let merek = kata
            .into_iter()
            .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
            .map(|(w, _)| w.chars().filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect::<String>())
            .unwrap_or_default();
        r.merek = if merek.is_empty() { "TANPA-NAMA".into() } else { merek };
        r.produk = produk.len();
        r.variasi = self.baris_data.len();
        r
    }
}

// ---------------------------------------------------------------- mengubah

fn indeks_teks(xml_teks: &mut String, teks: &mut Vec<String>, nilai: &str) -> Result<usize> {
    if let Some(i) = teks.iter().position(|t| t == nilai) {
        return Ok(i);
    }
    let akhir = xml_teks.rfind("</sst>").ok_or_else(|| anyhow!("sharedStrings rusak"))?;
    xml_teks.replace_range(akhir..akhir, &format!("<si><t>{}</t></si>", escape(nilai)));
    let a = xml_teks.find("<sst").ok_or_else(|| anyhow!("sharedStrings rusak"))?;
    let e = a + xml_teks[a..].find('>').unwrap() + 1;
    let re = Regex::new(r#"\b(count|uniqueCount)="(\d+)""#).unwrap();
    let kepala = re
        .replace_all(&xml_teks[..e], |c: &fancy_regex::Captures<'_, str>| {
            format!("{}=\"{}\"", g(c, 1), g(c, 2).parse::<u64>().unwrap_or(0) + 1)
        })
        .to_string();
    xml_teks.replace_range(..e, &kepala);
    teks.push(nilai.to_string());
    Ok(teks.len() - 1)
}

/// `hari_of(no)` = hari PO untuk baris `no` (0 = tidak PO).
fn ubah(buku: &Buku, hari_of: &dyn Fn(u32) -> u32) -> Result<(String, Option<String>, usize)> {
    let mut teks = buku.teks.clone();
    let mut xml_teks = buku.xml_teks.clone();
    let kol = buku.kol["target"].clone();
    let data: HashSet<u32> = buku.baris_data.iter().copied().collect();
    let mut berubah = 0;
    let mut out = String::with_capacity(buku.xml_lembar.len() + 4096);
    let mut last = 0;
    for b in RE_BARIS.captures_iter(&buku.xml_lembar) {
        let b = b?;
        let m = b.get(0).unwrap();
        let attrs_b = b.get(1).map(|x| x.as_str()).unwrap_or("");
        let Some(no) = atribut(attrs_b, "r").and_then(|n| n.parse::<u32>().ok()) else { continue };
        if !data.contains(&no) {
            continue;
        }
        let target = buku.target(no, hari_of(no))?;
        let isi = b.get(2).map(|x| x.as_str()).unwrap_or("");
        let mut lama: Option<(usize, usize, String, Option<String>)> = None;
        let mut sisip: Option<usize> = None;
        for s in RE_SEL.captures_iter(isi) {
            let s = s?;
            let a = s.get(1).map(|x| x.as_str()).unwrap_or("");
            let Some((k, _)) = atribut(a, "r").and_then(pecah_ref) else { continue };
            let whole = s.get(0).unwrap();
            if k == kol {
                lama = Some((whole.start(), whole.end(), a.to_string(), s.get(2).map(|x| x.as_str().to_string())));
            } else if sisip.is_none() && no_kolom(&k) > no_kolom(&kol) {
                sisip = Some(whole.start());
            }
        }
        let attrs = if let Some((_, _, a, isi_sel)) = &lama {
            let sekarang = nilai_sel(a, isi_sel.as_deref(), &buku.teks).trim().to_string();
            let cocok_jenis = buku.platform != Platform::Shopee || atribut(a, "t") == Some("s");
            if sekarang == target && cocok_jenis {
                continue;
            }
            hapus_atribut_t(a)
        } else {
            if target.is_empty() {
                continue;
            }
            format!(" r=\"{kol}{no}\"")
        };
        let baru = if buku.platform == Platform::Shopee {
            let xt = xml_teks.as_mut().ok_or_else(|| anyhow!("sharedStrings tidak ada"))?;
            let idx = indeks_teks(xt, &mut teks, &target)?;
            format!("<c{attrs} t=\"s\"><v>{idx}</v></c>")
        } else if target.is_empty() {
            format!("<c{attrs}></c>")
        } else {
            format!("<c{attrs}><v>{target}</v></c>")
        };
        let isi_baru = match (&lama, sisip) {
            (Some((s0, s1, _, _)), _) => format!("{}{}{}", &isi[..*s0], baru, &isi[*s1..]),
            (None, Some(p)) => format!("{}{}{}", &isi[..p], baru, &isi[p..]),
            (None, None) => format!("{isi}{baru}"),
        };
        out.push_str(&buku.xml_lembar[last..m.start()]);
        out.push_str(&format!("<row{attrs_b}>{isi_baru}</row>"));
        last = m.end();
        berubah += 1;
    }
    out.push_str(&buku.xml_lembar[last..]);
    Ok((out, xml_teks, berubah))
}

fn tulis_zip(asal: &[u8], ganti: &HashMap<String, String>) -> Result<Vec<u8>> {
    let mut z = zip::ZipArchive::new(Cursor::new(asal))?;
    let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..z.len() {
        let nama = z.by_index_raw(i)?.name()?.to_string();
        if let Some(baru) = ganti.get(&nama) {
            let f = z.by_index(i)?;
            let mut opt = zip::write::SimpleFileOptions::default().compression_method(f.compression());
            if let Some(t) = f.last_modified() {
                opt = opt.last_modified_time(t);
            }
            drop(f);
            w.start_file(nama, opt)?;
            w.write_all(baru.as_bytes())?;
        } else {
            w.raw_copy_file(z.by_index_raw(i)?)?;
        }
    }
    Ok(w.finish()?.into_inner())
}

/// Buka ulang hasil dan pastikan hanya kolom pre-order di baris produk yang berubah.
fn periksa(buku: &Buku, hasil_data: &[u8], hari_of: &dyn Fn(u32) -> u32) -> Result<()> {
    let hasil = Buku::baca(hasil_data.to_vec())?;
    let mut za = zip::ZipArchive::new(Cursor::new(buku.data.as_slice()))?;
    let mut zh = zip::ZipArchive::new(Cursor::new(hasil_data))?;
    let na = daftar_nama(&za);
    if na != daftar_nama(&zh) {
        bail!("Pemeriksaan gagal: daftar isi file berubah.");
    }
    for n in &na {
        let boleh = n == &buku.lembar || (n == TEKS && buku.platform == Platform::Shopee);
        if !boleh && baca_entri(&mut za, n) != baca_entri(&mut zh, n) {
            bail!("Pemeriksaan gagal: bagian {n} ikut berubah.");
        }
    }
    if hasil.baris_data != buku.baris_data {
        bail!("Pemeriksaan gagal: jumlah baris produk berubah.");
    }
    let data: HashSet<u32> = buku.baris_data.iter().copied().collect();
    let kol = &buku.kol["target"];
    let semua: HashSet<&String> = buku.sel.keys().chain(hasil.sel.keys()).collect();
    for r in semua {
        let Some((k, no)) = pecah_ref(r) else { continue };
        let a = buku.sel.get(r).cloned().unwrap_or_default();
        let h = hasil.sel.get(r).cloned().unwrap_or_default();
        if &k == kol && data.contains(&no) {
            let harap = buku.target(no, hari_of(no))?;
            if h.trim() != harap {
                bail!("Pemeriksaan gagal: {r} berisi {h:?}, seharusnya {harap:?}.");
            }
        } else if a != h {
            bail!("Pemeriksaan gagal: sel {r} ikut berubah.");
        }
    }
    Ok(())
}

/// Bytes file hasil untuk satu buku, sudah diperiksa ulang.
pub fn proses_buku(buku: &Buku, hari_of: &dyn Fn(u32) -> u32) -> Result<(Vec<u8>, usize)> {
    let (lembar, teks, berubah) = ubah(buku, hari_of)?;
    let mut ganti = HashMap::new();
    ganti.insert(buku.lembar.clone(), lembar);
    if let (Some(t), Some(asli)) = (teks, &buku.xml_teks) {
        if &t != asli {
            ganti.insert(TEKS.to_string(), t);
        }
    }
    let data = tulis_zip(&buku.data, &ganti)?;
    periksa(buku, &data, hari_of)?;
    Ok((data, berubah))
}

// ---------------------------------------------------------------- banyak file

pub struct Butir {
    pub label: String,
    pub jalur: PathBuf,
    pub buku: Option<Buku>,
    pub info: Option<Ringkasan>,
    pub galat: Option<String>,
}

impl Butir {
    fn baru(label: String, jalur: PathBuf, data: Vec<u8>) -> Butir {
        match Buku::baca(data) {
            Ok(b) => {
                let info = b.ringkas();
                Butir { label, jalur, buku: Some(b), info: Some(info), galat: None }
            }
            Err(e) => Butir { label, jalur, buku: None, info: None, galat: Some(e.to_string()) },
        }
    }
}

pub fn muat(jalur: &[PathBuf]) -> Vec<Butir> {
    let mut butir = Vec::new();
    for j in jalur {
        let nama = j.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let hasil: Result<()> = (|| {
            if nama.to_lowercase().ends_with(".zip") {
                let data = std::fs::read(j)?;
                let mut z = zip::ZipArchive::new(Cursor::new(data.as_slice()))?;
                let mut dalam: Vec<String> = daftar_nama(&z)
                    .into_iter()
                    .filter(|n| {
                        let base = n.rsplit('/').next().unwrap_or(n);
                        n.to_lowercase().ends_with(".xlsx") && !base.starts_with("~$") && !base.starts_with("._")
                    })
                    .collect();
                if dalam.is_empty() {
                    bail!("Tidak ada file Excel di dalam zip ini.");
                }
                dalam.sort();
                for n in dalam {
                    let isi = baca_entri(&mut z, &n).unwrap_or_default();
                    let base = n.rsplit('/').next().unwrap_or(&n).to_string();
                    butir.push(Butir::baru(format!("{nama} > {base}"), j.clone(), isi));
                }
            } else {
                butir.push(Butir::baru(nama.clone(), j.clone(), std::fs::read(j)?));
            }
            Ok(())
        })();
        if let Err(e) = hasil {
            butir.push(Butir {
                label: nama,
                jalur: j.clone(),
                buku: None,
                info: None,
                galat: Some(format!("File tidak bisa dibuka ({e}).")),
            });
        }
    }
    butir
}

pub fn cari_file(folder: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            let n = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            (n.ends_with(".xlsx") || n.ends_with(".zip"))
                && !n.starts_with("~$")
                && !RE_HASIL_LAMA.is_match(&n).unwrap_or(false)
        })
        .collect();
    v.sort();
    v
}

pub fn tanda(hari: u32) -> String {
    if hari == 0 { "NONPO".into() } else { format!("PO{hari}") }
}

pub fn simpan(folder_hasil: &Path, dasar: &str, terpakai: &mut HashMap<String, usize>, data: &[u8]) -> Result<String> {
    let n = terpakai.entry(dasar.to_lowercase()).or_default();
    *n += 1;
    let nama = if *n == 1 { format!("{dasar}.xlsx") } else { format!("{dasar}_{n}.xlsx") };
    std::fs::create_dir_all(folder_hasil)?;
    let jalur = folder_hasil.join(&nama);
    let tmp = folder_hasil.join(format!("{nama}.tmp"));
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, &jalur).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            anyhow!("File hasil sedang terbuka di Excel. Tutup dulu, lalu coba lagi.")
        } else {
            anyhow!(e)
        }
    })?;
    Ok(nama)
}

pub struct Laporan {
    pub label: String,
    pub hasil: Option<String>,
    pub pesan: String,
}

/// Mode massal: semua baris jadi PO `hari` (0 = tidak PO).
pub fn proses_massal(butir: &[Butir], hari: u32, folder_hasil: &Path) -> Vec<Laporan> {
    let mut lap = Vec::new();
    let mut terpakai = HashMap::new();
    for b in butir {
        let (Some(buku), Some(info)) = (&b.buku, &b.info) else {
            lap.push(Laporan { label: b.label.clone(), hasil: None, pesan: b.galat.clone().unwrap_or_default() });
            continue;
        };
        let r = proses_buku(buku, &|_| hari).and_then(|(data, _)| {
            simpan(folder_hasil, &format!("{}_{}_{}", info.merek, info.platform, tanda(hari)), &mut terpakai, &data)
        });
        let status = if hari == 0 { "TIDAK PO".into() } else { format!("PO {hari} hari") };
        lap.push(match r {
            Ok(n) => Laporan {
                label: b.label.clone(),
                hasil: Some(n),
                pesan: format!("{} variasi sekarang {status}", info.variasi),
            },
            Err(e) => Laporan { label: b.label.clone(), hasil: None, pesan: e.to_string() },
        });
    }
    lap
}

pub fn baca_pilihan(teks: &str) -> Result<u32> {
    let t = teks.trim();
    let hari: u32 = t.parse().map_err(|_| anyhow!("Ketik angka saja: 0 untuk tidak PO, atau jumlah hari PO."))?;
    if hari == 1 || hari == 2 {
        bail!("PO minimal 3 hari. Pilih 0 kalau maksudnya tidak PO.");
    }
    Ok(hari)
}

// ---------------------------------------------------------------- mode pintar (ranking penjualan)

#[derive(Debug, Clone)]
pub struct Setelan {
    pub target_pct: f64,
    pub w_qty: f64,
    pub w_vis: f64,
    pub w_ctr: f64,
    pub hari_po: u32,
}

impl Default for Setelan {
    fn default() -> Self {
        Setelan { target_pct: 50.0, w_qty: 60.0, w_vis: 25.0, w_ctr: 15.0, hari_po: 3 }
    }
}

#[derive(Debug, Clone)]
pub struct Peringkat {
    pub butir: usize,
    pub baris: u32,
    pub nama: String,
    pub variasi: String,
    pub qty: f64,
    pub visitors: f64,
    pub ctr: f64,
    pub skor: f64,
    pub po: bool,
}

fn angka(v: &calamine::Data) -> f64 {
    use calamine::Data;
    match v {
        Data::Float(f) => *f,
        Data::Int(i) => *i as f64,
        Data::String(s) => {
            let s = s.replace('.', "").replace(',', ".").replace('%', "");
            s.trim().parse().unwrap_or(0.0)
        }
        _ => 0.0,
    }
}

fn teks_data(v: &calamine::Data) -> String {
    use calamine::Data;
    match v {
        Data::Float(f) if f.fract() == 0.0 => format!("{}", *f as i64),
        Data::Empty => String::new(),
        other => other.to_string().trim().to_string(),
    }
}

struct Trafik {
    visitors: f64,
    ctr: f64,
}

/// Baca laporan performa Shopee (parentskudetail...xlsx).
fn baca_penjualan(jalur: &Path) -> Result<(HashMap<String, Trafik>, HashMap<String, f64>)> {
    use calamine::Reader;
    let mut wb = calamine::open_workbook_auto(jalur)?;
    let nama = wb
        .sheet_names()
        .iter()
        .find(|n| n.as_str() == "Produk dengan Performa Terbaik")
        .cloned()
        .or_else(|| wb.sheet_names().first().cloned())
        .ok_or_else(|| anyhow!("Laporan penjualan kosong."))?;
    let range = wb.worksheet_range(&nama)?;
    let mut col = HashMap::from([
        ("pid", 0usize),
        ("vid", 3),
        ("sku_var", 6),
        ("ctr", 12),
        ("qty_created", 17),
        ("qty_ready", 18),
        ("visitors", 27),
    ]);
    if let Some(head) = range.rows().next() {
        for (i, h) in head.iter().enumerate() {
            match teks_data(h).as_str() {
                "Kode Produk" => {
                    col.insert("pid", i);
                }
                "Persentase Klik" => {
                    col.insert("ctr", i);
                }
                "Produk (Pesanan Siap Dikirim)" => {
                    col.insert("qty_ready", i);
                }
                "Produk (Pesanan Dibuat)" => {
                    col.insert("qty_created", i);
                }
                "Pengunjung Produk (Kunjungan)" => {
                    col.insert("visitors", i);
                }
                _ => {}
            }
        }
    }
    let get = |row: &[calamine::Data], k: &str| row.get(col[k]).cloned().unwrap_or(calamine::Data::Empty);
    let mut induk = HashMap::new();
    let mut var = HashMap::new();
    for row in range.rows().skip(1) {
        let pid = teks_data(&get(row, "pid"));
        if pid.is_empty() {
            continue;
        }
        let vid = teks_data(&get(row, "vid"));
        if vid.is_empty() || vid == "-" || vid == "0" {
            induk.insert(
                pid,
                Trafik { visitors: angka(&get(row, "visitors")), ctr: angka(&get(row, "ctr")) / 100.0 },
            );
        } else {
            let ready = angka(&get(row, "qty_ready"));
            let qty = if ready > 0.0 { ready } else { angka(&get(row, "qty_created")) };
            let sku = teks_data(&get(row, "sku_var"));
            var.insert(vid, qty);
            if !sku.is_empty() && sku != "-" {
                var.insert(sku, qty);
            }
        }
    }
    Ok((induk, var))
}

fn pct_rank(v: &[f64]) -> Vec<f64> {
    let n = v.len() as f64;
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v.iter().map(|x| (s.partition_point(|y| y < x) as f64 + 1.0) / n).collect()
}

/// Mode pintar: variasi dirangking dari terjual, pengunjung dan CTR. Persentase teratas
/// jadi PO `hari_po`, sisanya tidak PO. Hanya untuk file Shopee.
pub fn rangking(butir: &[Butir], penjualan: &Path, s: &Setelan) -> Result<Vec<Peringkat>> {
    let (induk, var) = baca_penjualan(penjualan)?;
    let mut items = Vec::new();
    for (bi, b) in butir.iter().enumerate() {
        let Some(buku) = &b.buku else { continue };
        if buku.platform != Platform::Shopee {
            continue;
        }
        for &no in &buku.baris_data {
            let pid = buku.isi("id", no);
            let vid = buku.isi("variasi", no);
            let t = induk.get(&pid);
            items.push(Peringkat {
                butir: bi,
                baris: no,
                nama: buku.isi("produk", no),
                variasi: vid.clone(),
                qty: var.get(&vid).copied().unwrap_or(0.0),
                visitors: t.map(|t| t.visitors).unwrap_or(0.0),
                ctr: t.map(|t| t.ctr).unwrap_or(0.0),
                skor: 0.0,
                po: false,
            });
        }
    }
    if items.is_empty() {
        bail!("Tidak ada variasi Shopee di file yang dimuat.");
    }
    let tot = s.w_qty + s.w_vis + s.w_ctr;
    let (wq, wv, wc) = if tot <= 0.0 { (0.6, 0.25, 0.15) } else { (s.w_qty / tot, s.w_vis / tot, s.w_ctr / tot) };
    let rq = pct_rank(&items.iter().map(|i| i.qty).collect::<Vec<_>>());
    let rv = pct_rank(&items.iter().map(|i| i.visitors).collect::<Vec<_>>());
    let rc = pct_rank(&items.iter().map(|i| i.ctr).collect::<Vec<_>>());
    for (i, it) in items.iter_mut().enumerate() {
        it.skor = wq * rq[i] + wv * rv[i] + wc * rc[i];
    }
    items.sort_by(|a, b| {
        b.skor
            .partial_cmp(&a.skor)
            .unwrap()
            .then(b.qty.partial_cmp(&a.qty).unwrap())
            .then(b.visitors.partial_cmp(&a.visitors).unwrap())
            .then(b.ctr.partial_cmp(&a.ctr).unwrap())
    });
    let n = items.len();
    let target = ((n as f64 * s.target_pct / 100.0).round() as usize).clamp(1, n);
    for it in items.iter_mut().take(target) {
        it.po = true;
    }
    Ok(items)
}

pub fn proses_pintar(butir: &[Butir], hasil: &[Peringkat], hari_po: u32, folder_hasil: &Path) -> Vec<Laporan> {
    let mut lap = Vec::new();
    let mut terpakai = HashMap::new();
    for (bi, b) in butir.iter().enumerate() {
        let (Some(buku), Some(info)) = (&b.buku, &b.info) else { continue };
        if buku.platform != Platform::Shopee {
            continue;
        }
        let peta: HashMap<u32, bool> = hasil.iter().filter(|h| h.butir == bi).map(|h| (h.baris, h.po)).collect();
        let jumlah_po = peta.values().filter(|p| **p).count();
        let r = proses_buku(buku, &|no| if peta.get(&no).copied().unwrap_or(false) { hari_po } else { 0 })
            .and_then(|(data, _)| {
                simpan(folder_hasil, &format!("{}_{}_PINTAR", info.merek, info.platform), &mut terpakai, &data)
            });
        lap.push(match r {
            Ok(n) => Laporan {
                label: b.label.clone(),
                hasil: Some(n),
                pesan: format!("{jumlah_po} variasi PO {hari_po} hari, {} tidak PO", peta.len() - jumlah_po),
            },
            Err(e) => Laporan { label: b.label.clone(), hasil: None, pesan: e.to_string() },
        });
    }
    lap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atribut_tidak_salah_tangkap() {
        assert_eq!(atribut(r#" r="I7" s="3" t="s""#, "t"), Some("s"));
        assert_eq!(atribut(r#" x:t="a" t="b""#, "t"), Some("b"));
        assert_eq!(atribut(r#" r="I7""#, "t"), None);
    }

    #[test]
    fn ref_dan_kolom() {
        assert_eq!(pecah_ref("AB12"), Some(("AB".into(), 12)));
        assert_eq!(no_kolom("I"), 9);
        assert_eq!(no_kolom("AA"), 27);
    }
}

fn g<'a>(c: &'a fancy_regex::Captures<'_, str>, i: usize) -> &'a str {
    c.get(i).map(|m| m.as_str()).unwrap_or("")
}

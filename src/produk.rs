//! Mesin produk: satu motif jadi satu paket foto toko (5 mockup berlogo, foto statis, panduan ukuran), lalu
//! Excel Mass Upload Shopee. Tidak membuka Photoshop dan tidak mengirim apa pun ke internet.
//!
//! Folder toko memakai susunan yang sama dengan studio produk: toko.json, deskripsi.txt, size chart,
//! verified.xlsx, brand.png, logo.jpg, foto statis.

use crate::mockup::{Mockup, Motif};
use anyhow::{Context, Result, anyhow, bail, ensure};
use fancy_regex::Regex;
use image::imageops::{FilterType, crop_imm, overlay, resize};
use image::{Rgb, RgbImage};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const UKURAN: [&str; 6] = ["S", "M", "L", "XL", "XXL", "XXXL"];
/// sisi foto yang diunggah
const SISI_FOTO: u32 = 1280;
/// PSD dihitung sebesar ini lalu dikecilkan: tajam, tetapi memori tetap kecil
const SISI_HITUNG: u32 = 2600;
const MAKS_FOTO: u64 = 2 * 1024 * 1024;
const MAKS_GALERI: usize = 9;
const LEMBAR: &str = "xl/worksheets/sheet2.xml";

/// Layer yang disembunyikan: `layer` yang satu grup dengan `dekat`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Sembunyi {
    pub layer: String,
    pub dekat: String,
}

/// Potongan brand.png yang ditempel: `asal` dalam piksel brand.png, `tujuan` pecahan sisi foto (0..1).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Tempel {
    pub asal: [u32; 4],
    pub tujuan: [f64; 4],
    /// area yang diputihkan dulu (menutup logo bawaan template)
    #[serde(default)]
    pub putih: Option<[f64; 4]>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Tampak {
    pub nama: String,
    pub psd: String,
    #[serde(default)]
    pub sembunyi: Vec<Sembunyi>,
    #[serde(default)]
    pub merek: Vec<Tempel>,
}

fn tampak_bawaan() -> Vec<Tampak> {
    let k = |a: [f64; 4], per: f64| a.map(|v| v / per);
    let logo = || Tempel { asal: [13, 19, 237, 184], tujuan: k([5.0, 4.0, 102.0, 76.0], 500.0), putih: Some(k([0.0, 0.0, 186.0, 39.0], 500.0)) };
    let label = |tujuan| Tempel { asal: [479, 100, 527, 115], tujuan, putih: None };
    let t = |nama: &str, psd: &str, merek| Tampak { nama: nama.into(), psd: psd.into(), sembunyi: vec![], merek };
    let mut v = vec![
        t("depan", "mockup depan.psd", vec![logo(), label(k([225.0, 66.0, 264.0, 79.0], 500.0))]),
        t("belakang", "mockup belakang.psd", vec![logo()]),
        t("detail-1", "detail lc 3.psb", vec![]),
        t("detail-2", "detail 6.psb", vec![label(k([872.0, 283.0, 974.0, 323.0], 1830.0))]),
        t("detail-3", "detail lc 11 lowres.psb", vec![]),
    ];
    // kain polos yang menutupi motif di panel kanan
    v[2].sembunyi.push(Sembunyi { layer: "Rectangle 1".into(), dekat: "Rectangle 1 copy".into() });
    v
}

fn maks_judul() -> usize {
    80
}

/// Isi toko.json. Kolom yang tidak dipakai mesin (chrome, video, ...) dibiarkan.
#[derive(Debug, Clone, Deserialize)]
pub struct TokoProduk {
    pub nama_toko: String,
    pub prefix: String,
    /// kata pertama judul kalau beda dari awalan SKU (LC -> LOOKCOOL, XLP -> EXELPE)
    #[serde(default)]
    pub awal_judul: String,
    #[serde(default)]
    pub folder_mockup: String,
    pub harga: BTreeMap<String, u64>,
    #[serde(default)]
    pub galeri_logo: bool,
    pub size_chart: String,
    #[serde(default)]
    pub foto_statis: Vec<String>,
    #[serde(default = "maks_judul")]
    pub maks_judul: usize,
    #[serde(default = "tampak_bawaan")]
    pub tampak: Vec<Tampak>,
    #[serde(skip)]
    pub folder: PathBuf,
}

fn baca_teks(p: &Path) -> Result<String> {
    let t = std::fs::read_to_string(p).with_context(|| format!("Tidak bisa membaca {}", p.display()))?;
    Ok(t.trim_start_matches('\u{feff}').trim().replace("\r\n", "\n"))
}

impl TokoProduk {
    pub fn baca(folder: &Path) -> Result<TokoProduk> {
        let mut t: TokoProduk = serde_json::from_str(&baca_teks(&folder.join("toko.json"))?).context("Isi toko.json salah")?;
        t.folder = folder.to_path_buf();
        Ok(t)
    }

    /// Toko dengan salinan template sendiri sudah punya logo & label di PSD-nya; yang lain ditempeli brand.png.
    fn pakai_brand(&self) -> bool {
        self.folder_mockup.is_empty()
    }

    fn merek_judul(&self) -> &str {
        if self.awal_judul.is_empty() { &self.prefix } else { &self.awal_judul }
    }

    pub fn folder_psd(&self, induk: &Path) -> PathBuf {
        induk.join(if self.pakai_brand() { "Varian mockup" } else { &self.folder_mockup })
    }

    /// Foto sesudah mockup: (akhiran nama, file). Panduan ukuran selalu terakhir.
    fn foto_tetap(&self) -> Vec<(String, PathBuf)> {
        let mut v = Vec::new();
        if self.galeri_logo {
            v.push(("logo".into(), self.folder.join("logo.jpg")));
        }
        v.extend(self.foto_statis.iter().enumerate().map(|(i, f)| (format!("statis-{}", i + 1), self.folder.join(f))));
        v.push(("size-chart".into(), self.folder.join(&self.size_chart)));
        v
    }

    pub fn jumlah_foto(&self) -> usize {
        self.tampak.len() + self.foto_tetap().len()
    }

    /// Semua yang kurang, sekaligus, supaya tidak ketahuan satu-satu di tengah jalan.
    pub fn masalah(&self, induk: Option<&Path>) -> Vec<String> {
        let mut m = Vec::new();
        let mut perlu = |ada: bool, pesan: String| if !ada { m.push(pesan) };
        perlu(cocok(r"^[A-Z][A-Z0-9]{0,7}$", &self.prefix), format!("Prefix \"{}\" harus huruf besar/angka, 1-8 karakter", self.prefix));
        for u in UKURAN {
            perlu(self.harga.get(u).is_some_and(|h| *h > 0), format!("Harga ukuran {u} belum ada"));
        }
        for (n, p) in self.foto_tetap() {
            perlu(p.is_file(), format!("Foto {n} tidak ada: {}", p.display()));
        }
        perlu(self.jumlah_foto() <= MAKS_GALERI, format!("Galeri {} foto, maksimal {MAKS_GALERI}", self.jumlah_foto()));
        if self.pakai_brand() && self.tampak.iter().any(|t| !t.merek.is_empty()) {
            let p = self.folder.join("brand.png");
            perlu(p.is_file(), format!("Logo toko tidak ada: {}", p.display()));
        }
        if let Some(i) = induk {
            for t in &self.tampak {
                let p = self.folder_psd(i).join(&t.psd);
                perlu(p.is_file(), format!("Template mockup tidak ada: {}", p.display()));
            }
        }
        m
    }
}

fn cocok(pola: &str, teks: &str) -> bool {
    Regex::new(pola).unwrap().is_match(teks).unwrap_or(false)
}

fn cek_sku(t: &TokoProduk, sku: &str) -> Result<()> {
    ensure!(cocok(r"^[A-Z0-9][A-Z0-9_-]{0,39}$", sku), "SKU \"{sku}\" hanya boleh huruf besar, angka, - dan _");
    // merek tidak boleh tertukar antar toko
    ensure!(sku.starts_with(&format!("{}-", t.prefix)), "SKU {sku} bukan milik toko {} (awalannya harus {}-)", t.nama_toko, t.prefix);
    Ok(())
}

// ============================================================== foto

fn kotak_px(k: [f64; 4], w: u32, h: u32) -> [i64; 4] {
    // tujuan memakai lebar sebagai satuan untuk dua sumbu (template persegi)
    let _ = h;
    k.map(|v| (v * w as f64).round() as i64)
}

fn tempel_merek(im: &mut RgbImage, brand: &RgbImage, daftar: &[Tempel]) -> Result<()> {
    let (w, h) = im.dimensions();
    for t in daftar {
        let [ax, ay, ar, ab] = t.asal;
        ensure!(ar <= brand.width() && ab <= brand.height() && ax < ar && ay < ab, "brand.png terlalu kecil ({}x{})", brand.width(), brand.height());
        if let Some(p) = t.putih {
            let [x, y, r, b] = kotak_px(p, w, h);
            for yy in y.max(0)..b.min(h as i64) {
                for xx in x.max(0)..r.min(w as i64) {
                    im.put_pixel(xx as u32, yy as u32, Rgb([255; 3]));
                }
            }
        }
        let [x, y, r, b] = kotak_px(t.tujuan, w, h);
        let p = crop_imm(brand, ax, ay, ar - ax, ab - ay).to_image();
        overlay(im, &resize(&p, (r - x).max(1) as u32, (b - y).max(1) as u32, FilterType::Lanczos3), x, y);
    }
    Ok(())
}

fn jpg(im: &RgbImage, mutu: u8) -> Result<Vec<u8>> {
    let mut v = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut v, mutu).encode(im, im.width(), im.height(), image::ExtendedColorType::Rgb8)?;
    Ok(v)
}

/// JPG di bawah batas 2 MB Shopee; mutu diturunkan hanya kalau perlu.
fn simpan_foto(im: &RgbImage, p: &Path) -> Result<()> {
    for mutu in [91, 85, 78, 70] {
        let v = jpg(im, mutu)?;
        if v.len() as u64 <= MAKS_FOTO {
            return Ok(std::fs::write(p, v)?);
        }
    }
    bail!("Foto {} tetap di atas 2 MB", p.display())
}

/// JPG RGB biasa? (CMYK punya 4 komponen dan ditolak / salah warna di marketplace)
fn jpg_rgb(d: &[u8]) -> bool {
    let mut i = 2;
    if d.len() < 4 || d[..2] != [0xFF, 0xD8] {
        return false;
    }
    while i + 9 < d.len() {
        if d[i] != 0xFF {
            return false;
        }
        if matches!(d[i + 1], 0xC0..=0xC3) {
            return d[i + 9] == 3;
        }
        i += 2 + u16::from_be_bytes([d[i + 2], d[i + 3]]) as usize;
    }
    false
}

fn salin_foto(asal: &Path, tujuan: &Path) -> Result<()> {
    let d = std::fs::read(asal)?;
    if d.len() as u64 <= MAKS_FOTO && jpg_rgb(&d) {
        return Ok(std::fs::write(tujuan, d)?);
    }
    let im = crate::layout::buka_gambar(asal)?.into_rgba8();
    // transparan jadi putih
    let mut rgb = RgbImage::from_fn(im.width(), im.height(), |x, y| {
        let p = im.get_pixel(x, y).0;
        let a = p[3] as u32;
        Rgb([0, 1, 2].map(|c| ((p[c] as u32 * a + 255 * (255 - a)) / 255) as u8))
    });
    let maks = rgb.width().max(rgb.height());
    if maks > 2000 {
        let f = |v: u32| (v as u64 * 2000 / maks as u64).max(1) as u32;
        rgb = resize(&rgb, f(rgb.width()), f(rgb.height()), FilterType::Lanczos3);
    }
    simpan_foto(&rgb, tujuan)
}

pub fn render_tampak(t: &TokoProduk, tp: &Tampak, psd: &Path, motif: &Motif, brand: Option<&RgbImage>) -> Result<(RgbImage, Vec<String>)> {
    let mut m = Mockup::buka_kecil(psd, SISI_HITUNG)?;
    for s in &tp.sembunyi {
        ensure!(m.sembunyikan(&s.layer, &s.dekat), "Layer \"{}\" di dekat \"{}\" tidak ada di {}", s.layer, s.dekat, tp.psd);
    }
    let h = m.render(Some(motif))?;
    let mut im = RgbImage::from_raw(h.w, h.h, h.rgb).ok_or_else(|| anyhow!("Ukuran hasil mockup salah"))?;
    if let (true, Some(b)) = (t.pakai_brand(), brand) {
        tempel_merek(&mut im, b, &tp.merek)?;
    }
    let maks = im.width().max(im.height());
    if maks > SISI_FOTO {
        let f = |v: u32| ((v as f64 * SISI_FOTO as f64 / maks as f64).round() as u32).max(1);
        im = resize(&im, f(im.width()), f(im.height()), FilterType::Lanczos3);
    }
    Ok((im, h.peringatan))
}

#[derive(Debug, Serialize)]
pub struct PaketFoto {
    pub folder: PathBuf,
    /// nama file, urut galeri
    pub foto: Vec<String>,
    pub peringatan: Vec<String>,
}

/// Satu motif -> <hasil>/<SKU>/Mentahan + Siap Upload. Folder baru muncul hanya kalau semuanya berhasil.
pub fn buat_foto(t: &TokoProduk, induk_mockup: &Path, motif: &Path, sku: &str, hasil: &Path, log: &dyn Fn(String)) -> Result<PaketFoto> {
    cek_sku(t, sku)?;
    let masalah = t.masalah(Some(induk_mockup));
    ensure!(masalah.is_empty(), "{}", masalah.join("; "));
    let tujuan = hasil.join(sku);
    ensure!(!tujuan.exists(), "Folder {} sudah ada. SKU tidak dipakai ulang.", tujuan.display());
    let sementara = hasil.join(format!(".{sku}.{}", std::process::id()));
    let r = (|| -> Result<PaketFoto> {
        let (mentah, siap) = (sementara.join("Mentahan"), sementara.join("Siap Upload"));
        std::fs::create_dir_all(&mentah)?;
        std::fs::create_dir_all(&siap)?;
        std::fs::copy(motif, mentah.join(motif.file_name().context("Nama file motif kosong")?))?;
        // salinan RGB bernama SKU, dipakai tahap lain di studio produk
        std::fs::write(mentah.join(format!("{sku}.jpg")), jpg(&crate::layout::buka_gambar(motif)?.into_rgb8(), 98)?)?;
        let isi = Motif::dari_file(motif)?;
        let brand = if t.pakai_brand() && t.folder.join("brand.png").is_file() { Some(crate::layout::buka_gambar(&t.folder.join("brand.png"))?.into_rgb8()) } else { None };
        let (mut foto, mut peringatan) = (Vec::new(), Vec::new());
        for tp in &t.tampak {
            let nama = format!("{sku}-{:02}-{}.jpg", foto.len() + 1, tp.nama);
            log(format!("Mockup {}/{} {}", foto.len() + 1, t.tampak.len(), tp.nama));
            let (im, p) = render_tampak(t, tp, &t.folder_psd(induk_mockup).join(&tp.psd), &isi, brand.as_ref()).with_context(|| format!("Mockup {} gagal", tp.nama))?;
            simpan_foto(&im, &siap.join(&nama))?;
            peringatan.extend(p.into_iter().map(|s| format!("{}: {s}", tp.nama)));
            foto.push(nama);
        }
        for (akhiran, asal) in t.foto_tetap() {
            let nama = format!("{sku}-{:02}-{akhiran}.jpg", foto.len() + 1);
            salin_foto(&asal, &siap.join(&nama)).with_context(|| format!("Foto {akhiran}"))?;
            foto.push(nama);
        }
        std::fs::rename(&sementara, &tujuan)?;
        Ok(PaketFoto { folder: tujuan.clone(), foto, peringatan })
    })();
    if r.is_err() {
        let _ = std::fs::remove_dir_all(&sementara);
    }
    r
}

/// Pengganti langsung render-mockup.ps1 studio produk: satu JPG seukuran kanvas, tanpa brand.png.
pub fn render_polos(motif: &Path, keluar: &Path, psd: &Path, layer: &str) -> Result<Value> {
    let mut m = Mockup::buka(psd)?;
    ensure!(m.pilih_motif(layer), "Smart object \"{layer}\" tidak ada di {}", psd.display());
    // aturan mockup.jsx: kain polos segrup dengan layer motif disembunyikan
    for tp in tampak_bawaan().iter().filter(|t| psd.file_name().is_some_and(|n| n.eq_ignore_ascii_case(&t.psd))) {
        for s in &tp.sembunyi {
            ensure!(m.sembunyikan(&s.layer, &s.dekat), "Layer \"{}\" tidak ada di {}", s.layer, tp.psd);
        }
    }
    let h = m.render(Some(&Motif::dari_file(motif)?))?;
    let sementara = keluar.with_extension("jpg.tmp");
    crate::mockup::simpan_jpg(&h, &sementara)?;
    std::fs::rename(&sementara, keluar)?;
    Ok(json!({"file": keluar, "lebar": h.w, "tinggi": h.h, "peringatan": h.peringatan}))
}

// ============================================================== judul & Excel

/// Judul otomatis: "<PREFIX> Kemeja <motif> Lengan Pendek ..." selama masih muat.
pub fn judul(t: &TokoProduk, motif: &str) -> Result<String> {
    let motif = motif.split_whitespace().collect::<Vec<_>>().join(" ");
    ensure!(!motif.is_empty(), "Nama motif kosong");
    let mut j = format!("{} Kemeja {motif} Lengan Pendek", t.merek_judul());
    ensure!(j.chars().count() <= t.maks_judul, "Nama motif terlalu panjang (judul maksimal {} karakter)", t.maks_judul);
    for k in ["Kerah Klasik", "Kemeja Kasual", "Unisex", "Ukuran S hingga XXXL", "Bermotif Print"] {
        if !j.to_lowercase().contains(&k.to_lowercase()) && j.chars().count() + 1 + k.chars().count() <= t.maks_judul {
            j = format!("{j} {k}");
        }
    }
    Ok(j)
}

/// Satu produk untuk Excel. `url` urut galeri: sampul dulu, panduan ukuran terakhir.
#[derive(Debug, Clone, Deserialize)]
pub struct Barang {
    pub sku: String,
    pub judul: String,
    pub url: Vec<String>,
}

fn cek_barang(t: &TokoProduk, b: &Barang) -> Result<()> {
    cek_sku(t, &b.sku)?;
    let n = b.judul.chars().count();
    ensure!(b.judul.starts_with(&format!("{} ", t.merek_judul())), "{}: judul harus diawali \"{} \"", b.sku, t.merek_judul());
    ensure!(n <= t.maks_judul, "{}: judul {n} karakter, maksimal {}", b.sku, t.maks_judul);
    ensure!(b.url.len() == t.jumlah_foto(), "{}: ada {} link foto, seharusnya {}", b.sku, b.url.len(), t.jumlah_foto());
    ensure!(b.url.iter().all(|u| u.starts_with("https://") && !u.contains(char::is_whitespace)), "{}: link foto harus https", b.sku);
    ensure!(b.url.iter().collect::<HashSet<_>>().len() == b.url.len(), "{}: ada link foto yang kembar", b.sku);
    Ok(())
}

fn nomor(kolom: &str) -> u32 {
    kolom.bytes().fold(0, |n, b| n * 26 + (b - b'A' + 1) as u32)
}

/// Satu sel apa adanya: kolom -> (atribut tanpa r & t, atribut t, isi dalam)
#[derive(Clone)]
struct Sel {
    kolom: String,
    gaya: String,
    jenis: String,
    isi: String,
}

fn baca_baris(xml: &str, no: u32) -> Result<(String, Vec<Sel>)> {
    let re = Regex::new(&format!(r#"(?s)<row\b([^>]*\br="{no}"[^>]*)>(.*?)</row>"#))?;
    let c = re.captures(xml)?.ok_or_else(|| anyhow!("Baris {no} tidak ada di template Excel"))?;
    let (atr, isi) = (c[1].to_string(), c[2].to_string());
    let sel = Regex::new(r#"(?s)<c\b([^>]*?)(?:/>|>(.*?)</c>)"#)?;
    let mut v = Vec::new();
    for s in sel.captures_iter(isi.as_str()) {
        let s = s?;
        let a = s[1].to_string();
        let ambil = |n: &str| -> Result<String> { Ok(Regex::new(&format!(r#"(?<![\w:]){n}="([^"]*)""#))?.captures(a.as_str())?.map(|c| c[1].to_string()).unwrap_or_default()) };
        v.push(Sel { kolom: ambil("r")?.trim_end_matches(|c: char| c.is_ascii_digit()).to_string(), gaya: ambil("s")?, jenis: ambil("t")?, isi: s.get(2).map(|m| m.as_str().to_string()).unwrap_or_default() });
    }
    Ok((atr, v))
}

fn tulis_sel(s: &Sel, no: u32) -> String {
    let gaya = if s.gaya.is_empty() { String::new() } else { format!(" s=\"{}\"", s.gaya) };
    let jenis = if s.jenis.is_empty() { String::new() } else { format!(" t=\"{}\"", s.jenis) };
    format!("<c r=\"{}{no}\"{gaya}{jenis}>{}</c>", s.kolom, s.isi)
}

fn aman(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn teks_sel(s: &Sel, bersama: &[String]) -> String {
    let v = Regex::new(r"(?s)<(?:v|t)\b[^>]*>(.*?)</(?:v|t)>").unwrap().captures(s.isi.as_str()).ok().flatten().map(|c| c[1].to_string()).unwrap_or_default();
    if s.jenis == "s" { v.parse::<usize>().ok().and_then(|i| bersama.get(i).cloned()).unwrap_or_default() } else { v }
}

/// Excel Mass Upload dari verified.xlsx toko: hanya sel katalog yang diganti, struktur lain tetap sama persis.
pub fn buat_excel(t: &TokoProduk, barang: &[Barang], keluar: &Path) -> Result<()> {
    ensure!(!barang.is_empty(), "Belum ada produk");
    let masalah = t.masalah(None);
    ensure!(masalah.is_empty(), "{}", masalah.join("; "));
    for b in barang {
        cek_barang(t, b)?;
    }
    for (apa, n) in [("SKU", barang.iter().map(|b| &b.sku).collect::<HashSet<_>>().len()), ("judul", barang.iter().map(|b| &b.judul).collect::<HashSet<_>>().len())] {
        ensure!(n == barang.len(), "Ada {apa} yang kembar");
    }
    let deskripsi = baca_teks(&t.folder.join("deskripsi.txt"))?;
    ensure!(deskripsi.chars().count() >= 20, "deskripsi.txt terlalu pendek (minimal 20 karakter)");

    let asal = std::fs::read(t.folder.join("verified.xlsx")).context("verified.xlsx toko tidak bisa dibaca")?;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&asal[..])).context("verified.xlsx rusak")?;
    let mut entri = |n: &str| -> Result<String> {
        let mut s = String::new();
        z.by_name(n)?.read_to_string(&mut s)?;
        Ok(s)
    };
    let xml = entri(LEMBAR)?;
    let bersama: Vec<String> = match entri("xl/sharedStrings.xml") {
        Ok(s) => {
            let (si, tx) = (Regex::new(r"(?s)<si>(.*?)</si>")?, Regex::new(r"(?s)<t\b[^>]*>(.*?)</t>")?);
            si.captures_iter(s.as_str()).flatten().map(|c| tx.captures_iter(&c[1]).flatten().map(|c| c[1].to_string()).collect()).collect()
        }
        Err(_) => vec![],
    };
    // kolom dicari dari kode Shopee di baris 1, jadi tetap benar walau urutan kolom tokonya beda
    let kepala: HashMap<String, String> = baca_baris(&xml, 1)?.1.iter().map(|s| (teks_sel(s, &bersama).split('|').next().unwrap_or("").to_string(), s.kolom.clone())).collect();
    let kolom = |k: &str| kepala.get(k).cloned().ok_or_else(|| anyhow!("Kolom {k} tidak ada di verified.xlsx. Unduh template baru dari Seller Centre toko ini."));
    let pola: Vec<(String, Vec<Sel>)> = (7..13).map(|n| baca_baris(&xml, n)).collect::<Result<_>>()?;
    let k_ukuran = kolom("et_title_option_for_variation_2")?;
    for ((_, b), u) in pola.iter().zip(UKURAN) {
        let ada = b.iter().find(|s| s.kolom == k_ukuran).map(|s| teks_sel(s, &bersama)).unwrap_or_default();
        ensure!(ada == u, "verified.xlsx: baris ukuran {u} berisi \"{ada}\"");
    }
    let k_panduan = kolom("ps_new_size_chart")?;
    let pakai_template_ukuran = pola[0].1.iter().any(|s| s.kolom == k_panduan && !teks_sel(s, &bersama).is_empty());

    let mut baris = String::new();
    let mut no = 7u32;
    for b in barang {
        let (panduan, galeri) = (b.url.last().unwrap(), &b.url[..]);
        for ((atr, sel), u) in pola.iter().zip(UKURAN) {
            let mut isi: Vec<(String, String, bool)> = vec![
                (kolom("ps_product_name")?, b.judul.clone(), false),
                (kolom("ps_product_description")?, deskripsi.clone(), false),
                (kolom("ps_sku_parent_short")?, b.sku.clone(), false),
                (kolom("et_title_variation_integration_no")?, b.sku.clone(), false),
                (kolom("ps_sku_short")?, format!("{}-{u}", b.sku), false),
                (kolom("ps_price")?, t.harga[u].to_string(), true),
                (kolom("et_title_image_per_variation")?, galeri[0].clone(), false),
                (kolom("ps_item_cover_image")?, galeri[0].clone(), false),
                // foto dan ID template panduan ukuran tidak boleh dikirim bersamaan
                (kolom("et_title_size_chart")?, if pakai_template_ukuran { String::new() } else { panduan.clone() }, false),
            ];
            for i in 1..=8 {
                isi.push((kolom(&format!("ps_item_image_{i}"))?, galeri.get(i).cloned().unwrap_or_default(), false));
            }
            let mut sel = sel.clone();
            for (k, v, angka) in isi {
                let gaya = sel.iter().find(|s| s.kolom == k).map(|s| s.gaya.clone()).unwrap_or_default();
                sel.retain(|s| s.kolom != k);
                if !v.is_empty() {
                    sel.push(Sel { kolom: k, gaya, jenis: if angka { "n" } else { "str" }.into(), isi: format!("<v>{}</v>", aman(&v)) });
                }
            }
            sel.sort_by_key(|s| nomor(&s.kolom));
            let atr = Regex::new(r#"(?<![\w:])r="\d+""#)?.replace(atr, format!("r=\"{no}\"").as_str()).to_string();
            baris += &format!("<row{atr}>{}</row>", sel.iter().map(|s| tulis_sel(s, no)).collect::<String>());
            no += 1;
        }
    }
    let awal = Regex::new(r#"<row\b[^>]*\br="7""#)?.find(&xml)?.ok_or_else(|| anyhow!("Baris 7 tidak ada"))?.start();
    let akhir = xml[awal..].find("</sheetData>").ok_or_else(|| anyhow!("Lembar Template rusak"))? + awal;
    let baru = format!("{}{baris}{}", &xml[..awal], &xml[akhir..]);
    let baru = Regex::new(r#"(<dimension ref="A1:[A-Z]+)\d+"#)?.replace(&baru, format!("${{1}}{}", no - 1).as_str()).to_string();

    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&asal[..]))?;
    for i in 0..z.len() {
        if z.by_index_raw(i)?.name()? == LEMBAR {
            w.start_file(LEMBAR, zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated))?;
            w.write_all(baru.as_bytes())?;
        } else {
            w.raw_copy_file(z.by_index_raw(i)?)?;
        }
    }
    let data = w.finish()?.into_inner();
    if let Some(p) = keluar.parent() {
        std::fs::create_dir_all(p)?;
    }
    let sementara = keluar.with_extension("xlsx.tmp");
    std::fs::write(&sementara, data)?;
    std::fs::rename(&sementara, keluar)?;
    Ok(())
}

// ============================================================== perintah (dipanggil studio produk)

/// Hasilnya satu baris JSON di keluaran: {"ok":true,...} atau {"ok":false,"galat":"..."}.
///   ivy --produk-cek   <folder toko> <folder mockup>
///   ivy --produk-foto  <folder toko> <folder mockup> <motif> <SKU> <folder hasil>
///   ivy --produk-excel <folder toko> <daftar.json> <keluar.xlsx>     daftar: [{"sku","judul","url":[..]}]
///   ivy --produk-render <motif> <keluar.jpg> <template.psd> <layer smart object>
///   ivy --produk-judul <folder toko> <nama motif>
pub fn perintah(a: &[String]) -> bool {
    let p = |i: usize| -> Result<PathBuf> { a.get(i).map(PathBuf::from).ok_or_else(|| anyhow!("Perintah kurang lengkap")) };
    let r = (|| -> Result<Value> {
        if a[0] == "--produk-render" {
            return render_polos(&p(1)?, &p(2)?, &p(3)?, &p(4)?.to_string_lossy());
        }
        let t = TokoProduk::baca(&p(1)?)?;
        Ok(match a[0].as_str() {
            "--produk-cek" => {
                let m = t.masalah(Some(&p(2)?));
                ensure!(m.is_empty(), "{}", m.join("; "));
                json!({"toko": t.nama_toko, "foto": t.jumlah_foto()})
            }
            "--produk-foto" => serde_json::to_value(buat_foto(&t, &p(2)?, &p(3)?, &p(4)?.to_string_lossy(), &p(5)?, &|s| eprintln!("{s}"))?)?,
            "--produk-excel" => {
                let b: Vec<Barang> = serde_json::from_str(&baca_teks(&p(2)?)?).context("Daftar produk salah")?;
                buat_excel(&t, &b, &p(3)?)?;
                json!({"file": p(3)?, "produk": b.len()})
            }
            "--produk-judul" => json!({"judul": judul(&t, &p(2)?.to_string_lossy())?}),
            x => bail!("Perintah tidak dikenal: {x}"),
        })
    })();
    let (ok, isi) = match r {
        Ok(mut v) => {
            v["ok"] = json!(true);
            (true, v)
        }
        Err(e) => (false, json!({"ok": false, "galat": format!("{e:#}")})),
    };
    let _ = writeln!(std::io::stdout(), "{isi}");
    ok
}

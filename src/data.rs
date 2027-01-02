//! Data lokal Ivy: folder data, profil toko, setelan per orang.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Folder `data`: di samping ivy.exe kalau ada, kalau tidak cari ke atas (mode pengembangan),
/// terakhir pakai folder proyek.
pub fn folder_data() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        let mut d = exe.parent().map(Path::to_path_buf);
        while let Some(dir) = d {
            let c = dir.join("data");
            if c.join("pola").is_dir() || crate::ivypet::mode() && c.join("pet").is_dir() {
                return c;
            }
            d = dir.parent().map(Path::to_path_buf);
        }
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data");
    if dev.is_dir() {
        return dev;
    }
    std::env::current_dir().unwrap_or_default().join("data")
}

/// Profil satu toko: pola, setelan layout dan gaya mockup bisa berbeda per toko.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Toko {
    pub nama: String,
    /// nama folder di data/pola
    pub set_pola: String,
    /// file config layout di folder data (format config.json CorelAutomator)
    pub config: String,
    /// ukuran yang diproses (kosong = semua yang ada di set pola)
    #[serde(default)]
    pub ukuran: Vec<String>,
    /// tempat hasil layout
    #[serde(default)]
    pub folder_hasil: String,
    /// isi tepi panel saat gambar tidak menutup: "cermin" atau "kosong"
    #[serde(default = "cermin")]
    pub isi_tepi: String,
    /// contoh mockup depan & belakang toko ini (untuk pencocokan mockup, tahap berikutnya)
    #[serde(default)]
    pub mockup_depan: String,
    #[serde(default)]
    pub mockup_belakang: String,
    /// PSD yang depan & belakangnya berdampingan dalam satu gambar
    #[serde(default)]
    pub mockup_gabungan: String,
    #[serde(default)]
    pub catatan: String,
}

fn cermin() -> String {
    "cermin".into()
}

/// Set pola bawaan untuk gambar mentahan: kemeja lebar mode hemat.
pub const SET_BAWAAN: &str = "KEMEJA LEBAR REVISI HEMAT";

impl Toko {
    pub fn bawaan() -> Toko {
        Toko {
            nama: "Umum".into(),
            set_pola: SET_BAWAAN.into(),
            config: "layout_config.json".into(),
            ukuran: vec![],
            folder_hasil: String::new(),
            isi_tepi: cermin(),
            mockup_depan: String::new(),
            mockup_belakang: String::new(),
            mockup_gabungan: String::new(),
            catatan: String::new(),
        }
    }

    pub fn folder_hasil(&self, data: &Path) -> PathBuf {
        if self.folder_hasil.trim().is_empty() {
            // terpasang di AppData: hasil ke Dokumen\Ivy supaya mudah dicari
            if data.to_string_lossy().contains("AppData") {
                if let Ok(u) = std::env::var("USERPROFILE") {
                    return PathBuf::from(u).join("Documents").join("Ivy").join(&self.nama);
                }
            }
            data.parent().unwrap_or(data).join("hasil").join(&self.nama)
        } else {
            PathBuf::from(&self.folder_hasil)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setelan {
    pub toko: Vec<Toko>,
    #[serde(default)]
    pub toko_aktif: usize,
    /// nama pemakai di PC ini (pemetaan per orang)
    #[serde(default)]
    pub pemakai: String,
    #[serde(default)]
    pub folder_po_terakhir: String,
    /// versi Ivy terakhir yang dibuka di PC ini (untuk kartu "apa yang baru")
    #[serde(default)]
    pub versi_terakhir: String,
    /// izin kirim catatan error otomatis (None = belum ditanya)
    #[serde(default)]
    pub kirim_otomatis: Option<bool>,
    #[serde(default)]
    pub tampilan: Tampilan,
    #[serde(default)]
    pub pet: Pet,
}

/// Kucing 3D di desktop: bawaannya mati.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Pet {
    pub aktif: bool,
    /// id kucing yang keluar (lihat pet::JENIS)
    pub hewan: Vec<String>,
    /// 0 kecil, 1 sedang, 2 besar
    pub ukuran: usize,
    /// muncul besar saat layar didiamkan: 0 mati, 1 semenit, 2 tiga menit, 3 lima menit
    pub sapa: usize,
    /// nama pemberian sendiri: id kucing -> nama (Ivy tidak bisa diganti)
    pub nama: std::collections::BTreeMap<String, String>,
    /// suara buatan sendiri (bentuk lama yang tidak dikenal diabaikan, jangan sampai setelan lain ikut hilang)
    #[serde(deserialize_with = "crate::suara::longgar")]
    pub suara: crate::suara::Setelan,
}
impl Pet {
    pub fn nama<'a>(&'a self, id: &str, bawaan: &'a str) -> &'a str {
        self.nama.get(id).map(|n| n.trim()).filter(|n| !n.is_empty() && id != "ivy").unwrap_or(bawaan)
    }
}

impl Default for Pet {
    fn default() -> Self {
        Pet { aktif: false, hewan: vec!["ivy".into()], ukuran: 1, sapa: 1, nama: Default::default(), suara: Default::default() }
    }
}

/// Rupa Ivy di PC ini.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Tampilan {
    pub tema: String,
    pub tanpa_animasi: bool,
    /// 0 kecil, 1 normal, 2 besar
    pub ukuran: usize,
    /// gambar latar pilihan pemakai, hanya dipakai tema Anime (kosong = latar bawaan)
    pub latar_gambar: String,
    pub latar_redup: f32,
    pub latar_buram: f32,
    pub kursor: Kursor,
}

/// Kursor hidup: bawaannya mati, jadi mouse tetap seperti biasa.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Kursor {
    pub kucing: bool,
    /// id hewan (lihat kucing_gambar::KARAKTER)
    pub hewan: String,
    /// 0 kecil, 1 sedang, 2 besar
    pub ukuran: usize,
    /// 0 panah Windows, 1 laser, 2 titik hitam
    pub penunjuk: usize,
    pub efek: bool,
}

impl Default for Kursor {
    fn default() -> Self {
        Kursor { kucing: false, hewan: "abu".into(), ukuran: 1, penunjuk: 0, efek: false }
    }
}

impl Default for Tampilan {
    fn default() -> Self {
        Tampilan { tema: "neo".into(), tanpa_animasi: false, ukuran: 1, latar_gambar: String::new(), latar_redup: 0.2, latar_buram: 0.0, kursor: Kursor::default() }
    }
}

impl Default for Setelan {
    fn default() -> Self {
        Setelan { toko: vec![Toko::bawaan()], toko_aktif: 0, pemakai: String::new(), folder_po_terakhir: String::new(), versi_terakhir: String::new(), kirim_otomatis: None, tampilan: Tampilan::default(), pet: Pet::default() }
    }
}

impl Setelan {
    pub fn muat(data: &Path) -> Setelan {
        std::fs::read_to_string(data.join("setelan.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Setelan>(&t).ok())
            .filter(|s| !s.toko.is_empty())
            .unwrap_or_default()
    }

    pub fn simpan(&self, data: &Path) -> Result<()> {
        std::fs::create_dir_all(data)?;
        std::fs::write(data.join("setelan.json"), serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn toko(&self) -> &Toko {
        &self.toko[self.toko_aktif.min(self.toko.len() - 1)]
    }
}

/// Set pola lama yang sudah dihapus: tetap disembunyikan walau foldernya masih tertinggal di komputer
/// yang memasang versi lama (installer tidak menghapus folder).
const SET_DIHAPUS: [&str; 7] = ["KEMEJA LEBAR PENDEK", "KEMEJA LEBAR LEKUK PENDEK", "TEMPLATES LOOKCOOL", "TEMPLATES EXELPE", "POLA 120 LOOKCOOL", "POLA 120 TANPA KERAH", "DEFAULT"];

pub fn set_pola_tersedia(data: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(data.join("pola"))
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| !SET_DIHAPUS.contains(&n.to_uppercase().as_str()))
        .collect();
    v.sort();
    v
}

/// Ciri sebuah set pola dibaca dari namanya, untuk menu tap di Layout Pola.
/// "KEMEJA LEBAR ANAK PENDEK HEMAT" -> model "KEMEJA LEBAR", anak, pendek, hemat.
/// "REVISI" bukan model sendiri: KEMEJA LEBAR REVISI = Kemeja Lebar dewasa.
#[derive(Clone, Debug, PartialEq)]
pub struct CiriSet {
    pub nama: String,
    pub model: String,
    pub anak: bool,
    pub panjang: bool,
    pub hemat: bool,
}

pub fn ciri_set(nama: &str) -> CiriSet {
    let up = nama.to_uppercase().replace('_', " ");
    let kata: Vec<&str> = up.split_whitespace().collect();
    let ada = |k: &str| kata.iter().any(|w| *w == k);
    let model: Vec<&str> = kata.iter().copied().filter(|w| !matches!(*w, "ANAK" | "DEWASA" | "PENDEK" | "PANJANG" | "HEMAT" | "REVISI")).collect();
    CiriSet {
        nama: nama.to_string(),
        model: if model.is_empty() { up.clone() } else { model.join(" ") },
        anak: ada("ANAK"),
        panjang: ada("PANJANG"),
        hemat: ada("HEMAT"),
    }
}

pub fn config_tersedia(data: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(data)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".json") && n != "setelan.json")
        .collect();
    v.sort();
    v
}

/// Buka folder tempat file ini berada, dengan filenya sudah tersorot.
pub fn tunjukkan_file(p: &Path) {
    use std::os::windows::process::CommandExt;
    if !p.exists() {
        return buka_folder(p.parent().unwrap_or(p));
    }
    let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", p.display().to_string().replace('/', "\\"))).spawn();
}

/// Buka file dengan program bawaannya di komputer ini.
pub fn buka_file(p: &Path) {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(h: isize, aksi: *const u16, file: *const u16, arg: *const u16, dir: *const u16, tampil: i32) -> isize;
    }
    let w = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (aksi, file) = (w("open"), w(&p.display().to_string().replace('/', "\\")));
    // tanpa program bawaan (mis. SVG di PC baru): tampilkan saja filenya di folder
    if unsafe { ShellExecuteW(0, aksi.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), 1) } <= 32 && p.is_file() {
        tunjukkan_file(p);
    }
}

pub fn buka_folder(p: &Path) {
    let _ = std::fs::create_dir_all(p);
    buka_file(p);
}

/// Catatan nama folder yang diganti pemakai (gambar -> folder); disimpan di folder hasil tokonya.
const NAMA_FOLDER: &str = "_nama_folder.json";

fn baca_nama_folder(hasil: &Path) -> std::collections::BTreeMap<String, String> {
    std::fs::read_to_string(hasil.join(NAMA_FOLDER)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Nama folder yang sah di Windows; kosong = tidak ada yang bisa dipakai.
pub fn rapikan_nama_folder(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_control() && !"<>:\"/\\|?*".contains(*c)).take(100).collect();
    let s = s.trim().trim_end_matches(['.', ' ']).to_string();
    let dasar = s.split('.').next().unwrap_or("").trim().to_uppercase();
    let khusus = ["CON", "PRN", "AUX", "NUL"].contains(&dasar.as_str())
        || (dasar.len() == 4 && (dasar.starts_with("COM") || dasar.starts_with("LPT")) && dasar.ends_with(|c: char| c.is_ascii_digit()));
    if khusus { format!("{s}_") } else { s }
}

/// Folder hasil satu gambar: nama yang diberi pemakai, bawaannya nama gambarnya.
pub fn folder_gambar(hasil: &Path, nama: &str) -> PathBuf {
    let ganti = baca_nama_folder(hasil).get(nama).map(|n| rapikan_nama_folder(n)).filter(|n| !n.is_empty());
    hasil.join(ganti.as_deref().unwrap_or(nama))
}

/// Ingat nama folder gambar ini; kosong atau sama dengan nama gambarnya = kembali ke bawaan.
pub fn atur_nama_folder(hasil: &Path, nama: &str, folder: &str) -> std::io::Result<()> {
    let folder = rapikan_nama_folder(folder);
    let mut peta = baca_nama_folder(hasil);
    let lama = peta.clone();
    if folder.is_empty() || folder == nama {
        peta.remove(nama);
    } else {
        peta.insert(nama.to_string(), folder);
    }
    if peta == lama {
        return Ok(());
    }
    std::fs::create_dir_all(hasil)?;
    std::fs::write(hasil.join(NAMA_FOLDER), serde_json::to_string_pretty(&peta).unwrap_or_default())
}

#[cfg(test)]
mod rencana_folder {
    use super::*;

    #[test]
    fn rencana_nama_folder() {
        for (a, b) in [("  Batik: Mega/Mendung?  ", "Batik MegaMendung"), ("..", ""), ("a...", "a"), ("nul", "nul_"), ("COM1.x", "COM1.x_"), ("KOMODO", "KOMODO"), ("..\\luar", "..luar")] {
            assert_eq!(rapikan_nama_folder(a), b);
        }
        let h = std::env::temp_dir().join(format!("ivy-uji-folder-{}", std::process::id()));
        assert_eq!(folder_gambar(&h, "XLP1"), h.join("XLP1"));
        atur_nama_folder(&h, "XLP1", "Batik Januari").unwrap();
        assert_eq!(folder_gambar(&h, "XLP1"), h.join("Batik Januari"));
        assert_eq!(folder_gambar(&h, "XLP2"), h.join("XLP2"));
        atur_nama_folder(&h, "XLP1", "").unwrap();
        assert_eq!(folder_gambar(&h, "XLP1"), h.join("XLP1"));
        std::fs::remove_dir_all(&h).unwrap();
    }
}

//! Antrian job: tiap job = satu mentahan (+ mockup depan/belakang sebagai acuan, kalau ada).
//! Masukan boleh folder job, folder berisi banyak folder job, atau gambar mentahan langsung.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Menunggu,
    Jalan,
    Selesai,
    Gagal(String),
}

#[derive(Clone, Debug)]
pub struct Job {
    pub id: u64,
    /// kode produk = nama file mentahan
    pub kode: String,
    pub mentahan: PathBuf,
    pub depan: Option<PathBuf>,
    pub belakang: Option<PathBuf>,
    pub status: Status,
    pub progres: f32,
    /// waktu (detik, jam egui) saat masuk antrian: untuk animasi kartu
    pub muncul: f64,
    pub langkah: String,
}

#[derive(Default)]
pub struct Antrian {
    pub jobs: Vec<Job>,
    pub jalan: bool,
    pub log: Vec<String>,
    id_berikut: u64,
}

const GAMBAR: [&str; 7] = ["jpg", "jpeg", "png", "webp", "tif", "tiff", "bmp"];

fn gambar(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).map(|e| GAMBAR.contains(&e.to_lowercase().as_str())).unwrap_or(false)
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().trim().to_string()).unwrap_or_default()
}

fn kata(s: &str) -> Vec<String> {
    s.to_uppercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

#[derive(PartialEq)]
enum Jenis {
    Depan,
    Belakang,
    Detail,
    Lain,
}

/// 0 = mockup depan, 1 = mockup belakang, None = bukan mockup (mentahan / detail).
pub fn jenis_mockup(p: &Path) -> Option<usize> {
    match jenis(p) {
        Jenis::Depan => Some(0),
        Jenis::Belakang => Some(1),
        _ => None,
    }
}

fn jenis(p: &Path) -> Jenis {
    let k = kata(&stem(p));
    if k.first().map(|w| w.starts_with("DETAIL")).unwrap_or(false) {
        return Jenis::Detail;
    }
    if k.iter().any(|w| w == "DEPAN" || w == "DPAN" || w == "FD") {
        Jenis::Depan
    } else if k.iter().any(|w| w == "BELAKANG" || w == "FB") {
        Jenis::Belakang
    } else {
        Jenis::Lain
    }
}

/// Job dari satu folder. Folder berisi DEPAN/BELAKANG = satu job; kalau tidak, tiap gambar satu job.
fn dari_folder(dir: &Path, keluar: &mut Vec<(String, PathBuf, Option<PathBuf>, Option<PathBuf>)>, dalam: usize) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut file: Vec<PathBuf> = Vec::new();
    let mut sub: Vec<PathBuf> = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            sub.push(p);
        } else if gambar(&p) {
            file.push(p);
        }
    }
    file.sort();
    sub.sort();
    let depan = file.iter().find(|p| jenis(p) == Jenis::Depan).cloned();
    let belakang = file.iter().find(|p| jenis(p) == Jenis::Belakang).cloned();
    let lain: Vec<&PathBuf> = file.iter().filter(|p| jenis(p) == Jenis::Lain).collect();
    if depan.is_some() || belakang.is_some() {
        let nama_folder = stem(dir).to_uppercase();
        // mentahan = nama file sama dengan folder; kalau tidak ada, file terbesar
        let m = lain.iter().find(|p| stem(p).to_uppercase() == nama_folder).copied().or_else(|| {
            lain.iter().max_by_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)).copied()
        });
        if let Some(m) = m {
            keluar.push((stem(m), m.clone(), depan, belakang));
        }
    } else {
        for m in lain {
            keluar.push((stem(m), m.clone(), None, None));
        }
    }
    if dalam < 2 {
        for s in sub {
            dari_folder(&s, keluar, dalam + 1);
        }
    }
}

impl Antrian {
    /// Tambah folder/gambar ke antrian. Kembalikan jumlah job baru.
    pub fn tambah(&mut self, jalur: &[PathBuf], waktu: f64) -> usize {
        let mut calon = Vec::new();
        for p in jalur {
            if p.is_dir() {
                dari_folder(p, &mut calon, 0);
            } else if gambar(p) && jenis(p) == Jenis::Lain {
                calon.push((stem(p), p.clone(), None, None));
            } else if gambar(p) {
                // mockup DEPAN/BELAKANG dijatuhkan sendiri: pasangkan ke job yang kodenya ada di nama file
                let s = stem(p).to_uppercase();
                if let Some(j) = self.jobs.iter_mut().rev().find(|j| s.contains(&j.kode.to_uppercase())) {
                    match jenis(p) {
                        Jenis::Depan => j.depan = Some(p.clone()),
                        Jenis::Belakang => j.belakang = Some(p.clone()),
                        _ => {}
                    }
                }
            }
        }
        let mut n = 0;
        for (i, (kode, m, d, b)) in calon.into_iter().enumerate() {
            if self.jobs.iter().any(|j| j.mentahan == m && j.status != Status::Selesai) {
                continue;
            }
            self.id_berikut += 1;
            self.jobs.push(Job {
                id: self.id_berikut,
                kode,
                mentahan: m,
                depan: d,
                belakang: b,
                status: Status::Menunggu,
                progres: 0.0,
                // kartu muncul bergantian
                muncul: waktu + i.min(12) as f64 * 0.06,
                langkah: String::new(),
            });
            n += 1;
        }
        n
    }

    pub fn hitung(&self) -> (usize, usize) {
        let selesai = self.jobs.iter().filter(|j| matches!(j.status, Status::Selesai | Status::Gagal(_))).count();
        (selesai, self.jobs.len())
    }
}

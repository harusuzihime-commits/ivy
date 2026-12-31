//! Update otomatis dari rilis GitHub: cek versi terbaru, unduh Ivy-Setup.exe, pasang diam-diam.
//! Memakai curl.exe bawaan Windows 10/11 supaya Ivy tidak perlu pustaka TLS sendiri.

use anyhow::{Context, Result, bail};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const REPO: &str = "harusuzihime-commits/ivy";
pub const VERSI: &str = env!("CARGO_PKG_VERSION");
/// Nama pemasangnya di rilis GitHub; Ivy Pet punya sendiri.
fn nama_aset() -> &'static str {
    if crate::ivypet::mode() { "Ivy-Pet-Setup.exe" } else { "Ivy-Setup.exe" }
}

#[derive(Clone, Debug)]
pub struct Rilis {
    pub versi: String,
    pub url: String,
    pub catatan: String,
}

#[derive(Clone, Debug, Default)]
pub enum Status {
    #[default]
    Belum,
    Mengecek,
    Terbaru,
    Ada(Rilis),
    /// Byte yang sudah turun dan ukuran seluruhnya (0 = belum diketahui).
    Mengunduh { versi: String, turun: u64, total: u64 },
    /// Unduhan selesai, installer sedang dijalankan.
    Memasang { versi: String },
    /// Pengecekan gagal: belum tentu versi ini yang terbaru.
    Gagal(String),
    GagalUnduh(Rilis, String),
}

pub type Bersama = Arc<Mutex<Status>>;

/// Kapan pengecekan terakhir selesai.
static DICEK: Mutex<Option<Instant>> = Mutex::new(None);

pub fn umur_cek() -> Option<Duration> {
    DICEK.lock().unwrap().map(|t| t.elapsed())
}

/// Versi yang dibandingkan. Versi tes bisa berpura-pura lebih lama lewat IVY_VERSI_UJI.
fn versi_ini() -> String {
    match std::env::var("IVY_VERSI_UJI") {
        Ok(v) if cfg!(debug_assertions) => v,
        _ => VERSI.to_string(),
    }
}

fn diam(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

fn angka(v: &str) -> Vec<u64> {
    v.trim_start_matches(['v', 'V']).split(['.', '-']).map(|x| x.parse().unwrap_or(0)).collect()
}

/// true kalau `baru` lebih tinggi dari `lama` (1.2.10 > 1.2.9).
pub fn lebih_baru(baru: &str, lama: &str) -> bool {
    angka(baru) > angka(lama)
}

/// Jawaban API rilis terakhir. Jatahnya 60 kali per jam per alamat internet (dipakai bersama satu kantor),
/// dan kalau habis GitHub tetap menjawab JSON tanpa `tag_name`: itu galat, bukan "sudah terbaru".
fn dari_api() -> Result<serde_json::Value> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let out = diam(Command::new("curl.exe").args(["-sL", "--max-time", "20", "-H", "Accept: application/vnd.github+json", "-H", "User-Agent: Ivy", &url]))
        .output()
        .context("curl.exe tidak bisa dijalankan")?;
    if !out.status.success() {
        bail!("tidak bisa menghubungi GitHub, cek internet");
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).context("jawaban GitHub tidak terbaca")?;
    if v.get("tag_name").and_then(|t| t.as_str()).is_none() {
        bail!("GitHub sedang menolak pengecekan, coba lagi nanti");
    }
    Ok(v)
}

/// Tag rilis terakhir dari alamat pengalihan github.com/.../releases/latest (tidak kena jatah API).
fn tag_dari_web() -> Option<String> {
    let url = format!("https://github.com/{REPO}/releases/latest");
    let out = diam(Command::new("curl.exe").args(["-s", "--max-time", "20", "-o", "NUL", "-w", "%{redirect_url}", &url])).output().ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let tag = s.split_once("/releases/tag/")?.1.to_string();
    (angka(&tag).iter().sum::<u64>() > 0).then_some(tag)
}

/// Catatan rilis ditulis dengan tanda Markdown; Ivy menampilkannya sebagai tulisan biasa.
fn polos(teks: &str) -> String {
    let baris: Vec<String> = teks.replace("**", "").replace('`', "").lines().map(|b| b.trim_start_matches('#').trim().to_string()).collect();
    // petunjuk pasang manual tidak perlu di dalam Ivy
    baris.iter().filter(|b| !b.starts_with("Cara pasang")).cloned().collect::<Vec<_>>().join("\n").trim().to_string()
}

/// Catatan semua rilis yang lebih baru dari `versi`, terbaru di atas.
fn catatan_sejak(versi: &str) -> Option<String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases?per_page=30");
    let out = diam(Command::new("curl.exe").args(["-sL", "--fail", "--max-time", "20", "-H", "Accept: application/vnd.github+json", "-H", "User-Agent: Ivy", &url])).output().ok()?;
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let mut isi: Vec<(Vec<u64>, String)> = v
        .as_array()?
        .iter()
        .filter_map(|r| {
            let t = r["tag_name"].as_str()?;
            let badan = polos(r["body"].as_str().unwrap_or(""));
            (lebih_baru(t, versi) && r["draft"] != true && r["prerelease"] != true && !badan.is_empty())
                .then(|| (angka(t), format!("VERSI {}\n{badan}", t.trim_start_matches(['v', 'V']))))
        })
        .collect();
    isi.sort_by(|a, b| b.0.cmp(&a.0));
    (!isi.is_empty()).then(|| isi.into_iter().map(|x| x.1).collect::<Vec<_>>().join("\n\n"))
}

pub fn cek() -> Result<Option<Rilis>> {
    let (tag, api) = match tag_dari_web() {
        Some(t) => (t, None),
        None => {
            let v = dari_api()?;
            (v["tag_name"].as_str().unwrap_or("").to_string(), Some(v))
        }
    };
    if !lebih_baru(&tag, &versi_ini()) {
        return Ok(None);
    }
    // catatan rilis hanya pelengkap: gagal mengambilnya tidak menghalangi update
    let catatan = catatan_sejak(&versi_ini()).or_else(|| api.and_then(|v| v["body"].as_str().map(polos)));
    Ok(Some(Rilis {
        versi: tag.trim_start_matches(['v', 'V']).to_string(),
        url: format!("https://github.com/{REPO}/releases/download/{tag}/{}", nama_aset()),
        catatan: catatan.unwrap_or_default(),
    }))
}

/// Ivy yang dibiarkan terbuka berhari-hari tetap tahu ada versi baru: cek ulang tiap 2 jam (10 menit setelah gagal).
pub fn cek_berkala(st: &Bersama, ctx: &eframe::egui::Context) {
    let batas = match &*st.lock().unwrap() {
        Status::Terbaru => 2 * 3600,
        Status::Gagal(_) => 600,
        _ => return,
    };
    if umur_cek().is_some_and(|u| u.as_secs() >= batas) {
        cek_latar(st, ctx);
    }
}

/// Cek di latar belakang, hasil ditaruh di `st`.
pub fn cek_latar(st: &Bersama, ctx: &eframe::egui::Context) {
    *st.lock().unwrap() = Status::Mengecek;
    let (st, ctx) = (st.clone(), ctx.clone());
    std::thread::spawn(move || {
        let s = match cek() {
            Ok(Some(r)) => Status::Ada(r),
            Ok(None) => Status::Terbaru,
            Err(e) => Status::Gagal(e.to_string()),
        };
        *DICEK.lock().unwrap() = Some(Instant::now());
        *st.lock().unwrap() = s;
        ctx.request_repaint();
    });
}

/// Ukuran file dari catatan header curl: jawaban terakhir (setelah semua pengalihan) yang berhasil.
fn ukuran_dari_header(teks: &str) -> Option<u64> {
    let akhir = &teks[teks.rfind("HTTP/")?..];
    if akhir.split_whitespace().nth(1) != Some("200") {
        return None;
    }
    akhir.lines().find_map(|b| {
        let (k, v) = b.split_once(':')?;
        k.trim().eq_ignore_ascii_case("content-length").then(|| v.trim().parse().ok())?
    })
}

/// Unduh installer lalu jalankan /diam. `kabar(turun, total)` dipanggil selama mengunduh.
/// Kalau berhasil, Ivy harus segera menutup diri.
pub fn unduh_dan_pasang(r: &Rilis, kabar: impl Fn(u64, u64), memasang: impl Fn()) -> Result<()> {
    let tujuan = std::env::temp_dir().join(format!("{}-{}.exe", nama_aset().trim_end_matches(".exe"), r.versi));
    let header = tujuan.with_extension("txt");
    let _ = std::fs::remove_file(&tujuan);
    let _ = std::fs::remove_file(&header);
    // tanpa batas waktu total supaya internet pelan tetap selesai; berhenti kalau macet 60 detik
    let mut anak = diam(
        Command::new("curl.exe")
            .args(["-sL", "--fail", "--connect-timeout", "20", "--speed-limit", "500", "--speed-time", "60", "--retry", "2", "-D"])
            .arg(&header)
            .arg("-o")
            .arg(&tujuan)
            .arg(match std::env::var("IVY_URL_UJI") {
                Ok(u) if cfg!(debug_assertions) => u,
                _ => r.url.clone(),
            }),
    )
    .spawn()
    .context("curl.exe tidak bisa dijalankan")?;
    let mut total = 0;
    let hasil = loop {
        if let Some(h) = anak.try_wait()? {
            break h;
        }
        if total == 0 {
            total = std::fs::read(&header).ok().and_then(|b| ukuran_dari_header(&String::from_utf8_lossy(&b))).unwrap_or(0);
        }
        kabar(std::fs::metadata(&tujuan).map_or(0, |m| m.len()), total);
        std::thread::sleep(Duration::from_millis(150));
    };
    let _ = std::fs::remove_file(&header);
    let turun = std::fs::metadata(&tujuan).map_or(0, |m| m.len());
    if !hasil.success() || turun == 0 || (total > 0 && turun != total) {
        let _ = std::fs::remove_file(&tujuan);
        bail!("unduhan terputus, cek internet lalu coba lagi");
    }
    memasang();
    if cfg!(debug_assertions) {
        std::thread::sleep(Duration::from_secs(4));
        bail!("versi tes: installer tidak dijalankan ({turun} byte)");
    }
    jalankan(&tujuan)
}

/// Halaman rilis, untuk mengunduh pemasang sendiri lewat browser.
pub fn halaman_rilis() -> String {
    format!("https://github.com/{REPO}/releases/latest")
}

/// Jalankan pemasang yang baru diunduh. Antivirus sering menahan file baru beberapa detik, jadi dicoba ulang;
/// kalau Windows memang memblokirnya, alasannya disampaikan apa adanya (tidak diakali).
pub fn jalankan(file: &std::path::Path) -> Result<()> {
    let mut kepala = [0u8; 2];
    let baca = std::fs::File::open(file).and_then(|mut f| std::io::Read::read_exact(&mut f, &mut kepala));
    if baca.is_ok() && &kepala != b"MZ" {
        let _ = std::fs::remove_file(file);
        bail!("file unduhan rusak, coba lagi");
    }
    let mulai = Instant::now();
    let mut anak = loop {
        match Command::new(file).arg("/diam").spawn() {
            Ok(a) => break a,
            // 5 = ditolak, 32/33 = sedang dipakai program lain (biasanya sedang dipindai)
            Err(e) if matches!(e.raw_os_error(), Some(5 | 32 | 33)) && mulai.elapsed() < Duration::from_secs(20) => std::thread::sleep(Duration::from_millis(500)),
            Err(e) if e.raw_os_error() == Some(740) => {
                // Windows minta izin admin: "start" memunculkan jendela izinnya
                let s = diam(Command::new("cmd").args(["/C", "start", ""]).arg(file).arg("/diam")).status()?;
                if s.success() {
                    return Ok(());
                }
                bail!("izin untuk menjalankan pemasang tidak diberikan");
            }
            Err(e) => bail!("{}", alasan(&e)),
        }
    };
    // pemasang yang sehat menunggu Ivy tertutup; kalau langsung berhenti berarti dihentikan atau rusak
    std::thread::sleep(Duration::from_millis(1500));
    if let Some(s) = anak.try_wait()? {
        if !s.success() {
            bail!("pemasang langsung berhenti (kode {}), mungkin dihentikan antivirus", s.code().unwrap_or(-1));
        }
    }
    Ok(())
}

fn alasan(e: &std::io::Error) -> String {
    let kode = e.raw_os_error().unwrap_or(0);
    let t = match kode {
        2 | 3 => "file pemasang hilang setelah diunduh, kemungkinan dikarantina antivirus",
        5 | 32 | 33 => "Windows atau antivirus menahan file pemasang",
        193 | 216 => "file unduhan rusak, coba lagi",
        225 | 226 => "antivirus menganggap pemasang berbahaya dan memblokirnya",
        577 | 1260 | 4551 => "pengaturan keamanan Windows di PC ini memblokir pemasang",
        _ => return format!("pemasang tidak bisa dijalankan: {e}"),
    };
    format!("{t} (kode {kode})")
}

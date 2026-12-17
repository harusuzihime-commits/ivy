//! Update otomatis dari rilis GitHub: cek versi terbaru, unduh Ivy-Setup.exe, pasang diam-diam.
//! Memakai curl.exe bawaan Windows 10/11 supaya Ivy tidak perlu pustaka TLS sendiri.

use anyhow::{Context, Result, bail};
use std::process::Command;
use std::sync::{Arc, Mutex};

pub const REPO: &str = "harusuzihime-commits/ivy";
pub const VERSI: &str = env!("CARGO_PKG_VERSION");
const NAMA_ASET: &str = "Ivy-Setup.exe";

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
    Mengunduh,
    Gagal(String),
}

pub type Bersama = Arc<Mutex<Status>>;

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

pub fn cek() -> Result<Option<Rilis>> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let out = diam(Command::new("curl.exe").args(["-sL", "--max-time", "20", "-H", "Accept: application/vnd.github+json", "-H", "User-Agent: Ivy", &url]))
        .output()
        .context("curl.exe tidak bisa dijalankan")?;
    if !out.status.success() {
        bail!("tidak bisa menghubungi GitHub");
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).context("jawaban GitHub tidak terbaca")?;
    let Some(tag) = v.get("tag_name").and_then(|t| t.as_str()) else {
        return Ok(None); // belum ada rilis
    };
    if !lebih_baru(tag, VERSI) {
        return Ok(None);
    }
    let aset = v.get("assets").and_then(|a| a.as_array()).and_then(|a| {
        a.iter().find(|x| x.get("name").and_then(|n| n.as_str()) == Some(NAMA_ASET))
    });
    let Some(url) = aset.and_then(|a| a.get("browser_download_url")).and_then(|u| u.as_str()) else {
        return Ok(None);
    };
    Ok(Some(Rilis {
        versi: tag.trim_start_matches(['v', 'V']).to_string(),
        url: url.to_string(),
        catatan: v.get("body").and_then(|b| b.as_str()).unwrap_or("").to_string(),
    }))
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
        *st.lock().unwrap() = s;
        ctx.request_repaint();
    });
}

/// Unduh installer lalu jalankan /diam. Kalau berhasil, Ivy harus segera menutup diri.
pub fn unduh_dan_pasang(r: &Rilis) -> Result<()> {
    let tujuan = std::env::temp_dir().join(format!("Ivy-Setup-{}.exe", r.versi));
    let ok = diam(Command::new("curl.exe").args(["-sL", "--fail", "--max-time", "900", "-o"]).arg(&tujuan).arg(&r.url))
        .status()
        .context("curl.exe tidak bisa dijalankan")?;
    if !ok.success() || !tujuan.exists() {
        bail!("unduhan gagal");
    }
    Command::new(&tujuan).arg("/diam").spawn().context("installer tidak bisa dijalankan")?;
    Ok(())
}

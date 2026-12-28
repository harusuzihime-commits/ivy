//! Ivy-Setup.exe
//!   (tanpa argumen)  pasang Ivy ke %LOCALAPPDATA%\Programs\Ivy, buat shortcut, daftar di "Apps & features"
//!   /diam            update diam-diam (dipanggil Ivy): tunggu Ivy tertutup, timpa file, buka lagi Ivy
//!   /hapus           hapus Ivy (dipanggil dari "Apps & features")
#![windows_subsystem = "windows"]

mod jendela;

use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const PAYLOAD: &[u8] = include_bytes!(env!("IVY_PAYLOAD_PATH"));
const VERSI: &str = env!("IVY_VERSI");
const KUNCI_UNINSTALL: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Ivy";
/// File milik pengguna yang tidak boleh ditimpa saat update.
const JANGAN_TIMPA: &[&str] = &["data/setelan.json", "data/rencana.json"];

/// Versi tes memasang ke folder lain, tanpa mendaftar ke Windows dan tanpa membuka Ivy.
fn uji() -> Option<PathBuf> {
    if cfg!(debug_assertions) { Some(std::env::var("IVY_UJI_FOLDER").map_or_else(|_| std::env::temp_dir().join("ivy-uji-pasang"), PathBuf::from)) } else { None }
}

fn folder_pasang() -> PathBuf {
    if let Some(f) = uji() {
        return f;
    }
    let lokal = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    Path::new(&lokal).join("Programs").join("Ivy")
}

fn pesan(judul: &str, isi: &str, level: MessageLevel) {
    MessageDialog::new().set_title(judul).set_description(isi).set_level(level).set_buttons(MessageButtons::Ok).show();
}

fn tanya(judul: &str, isi: &str) -> bool {
    matches!(
        MessageDialog::new().set_title(judul).set_description(isi).set_buttons(MessageButtons::OkCancel).show(),
        MessageDialogResult::Ok
    )
}

fn diam(cmd: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000)
}

/// Bongkar payload ke folder tujuan. File dicoba ulang sampai 60 dtk (Ivy lama mungkin belum tertutup).
fn bongkar(tujuan: &Path) -> Result<usize, String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(PAYLOAD)).map_err(|e| e.to_string())?;
    let mut n = 0;
    // bilah dihitung dari byte: separuh saat membongkar, separuh saat menulis
    let total: u64 = (0..zip.len()).filter_map(|i| zip.by_index_raw(i).ok().map(|f| f.size())).sum::<u64>().max(1) * 2;
    let mut selesai = 0u64;
    let kabar = |s: u64| jendela::maju(s as f32 / total as f32 * 0.96);
    const POTONG: usize = 512 * 1024;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = f.enclosed_name() else { continue };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        let p = tujuan.join(&rel);
        if f.is_dir() {
            std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
            continue;
        }
        if JANGAN_TIMPA.contains(&rel_str.as_str()) && p.exists() {
            selesai += f.size() * 2;
            continue;
        }
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        let mut isi = Vec::with_capacity(f.size() as usize);
        while f.by_ref().take(POTONG as u64).read_to_end(&mut isi).map_err(|e| e.to_string())? > 0 {
            kabar(selesai + isi.len() as u64);
        }
        selesai += isi.len() as u64;
        let mut coba = 0;
        loop {
            let hasil = std::fs::File::create(&p).and_then(|mut k| {
                jendela::ket("Menyalin file Ivy...");
                let mut s = selesai;
                for x in isi.chunks(POTONG) {
                    k.write_all(x)?;
                    s += x.len() as u64;
                    kabar(s);
                }
                Ok(())
            });
            match hasil {
                Ok(_) => break,
                Err(e) if coba < 120 => {
                    let _ = e;
                    coba += 1;
                    jendela::ket("Menunggu Ivy tertutup...");
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
                Err(e) => return Err(format!("{}: {e}", p.display())),
            }
        }
        selesai += isi.len() as u64;
        n += 1;
    }
    Ok(n)
}

fn shortcut(lnk: &Path, target: &Path, dir: &Path) {
    let ps = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.IconLocation='{},0';$s.Description='Ivy - asisten tim marketing';$s.Save()",
        lnk.display(),
        target.display(),
        dir.display(),
        target.display()
    );
    let _ = diam(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &ps])).status();
}

fn folder_khusus(nama: &str) -> Option<PathBuf> {
    // Desktop & Start Menu milik pengguna (bisa dipindah ke OneDrive, jadi tanya Windows)
    let out = diam(Command::new("powershell").args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        &format!("[Environment]::GetFolderPath('{nama}')"),
    ]))
    .output()
    .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!s.is_empty()).then(|| PathBuf::from(s))
}

fn reg(nama: &str, tipe: &str, nilai: &str) {
    let _ = diam(Command::new("reg").args(["add", KUNCI_UNINSTALL, "/v", nama, "/t", tipe, "/d", nilai, "/f"])).status();
}

fn daftar(dir: &Path) {
    let exe = dir.join("ivy.exe");
    let setup = dir.join("Ivy-Setup.exe");
    reg("DisplayName", "REG_SZ", "Ivy");
    reg("DisplayVersion", "REG_SZ", VERSI);
    reg("Publisher", "REG_SZ", "Tim Marketing");
    reg("DisplayIcon", "REG_SZ", &exe.display().to_string());
    reg("InstallLocation", "REG_SZ", &dir.display().to_string());
    reg("UninstallString", "REG_SZ", &format!("\"{}\" /hapus", setup.display()));
    reg("NoModify", "REG_DWORD", "1");
    reg("NoRepair", "REG_DWORD", "1");
    let ukuran_kb = (PAYLOAD.len() as u64 * 2 / 1024).to_string();
    reg("EstimatedSize", "REG_DWORD", &ukuran_kb);
}

fn pasang(diam_diam: bool) -> Result<(), String> {
    let dir = folder_pasang();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    bongkar(&dir)?;
    jendela::ket("Merapikan...");
    // salin installer ini ke folder pasang (dipakai untuk hapus)
    if let Ok(saya) = std::env::current_exe() {
        let tujuan = dir.join("Ivy-Setup.exe");
        if saya != tujuan {
            let _ = std::fs::copy(&saya, &tujuan);
        }
    }
    jendela::maju(0.98);
    if uji().is_some() {
        jendela::maju(1.0);
        jendela::ket("Selesai (versi tes).");
        std::thread::sleep(std::time::Duration::from_millis(1500));
        return Ok(());
    }
    let exe = dir.join("ivy.exe");
    if !diam_diam {
        if let Some(start) = folder_khusus("Programs") {
            shortcut(&start.join("Ivy.lnk"), &exe, &dir);
        }
        if let Some(desk) = folder_khusus("Desktop") {
            shortcut(&desk.join("Ivy.lnk"), &exe, &dir);
        }
    }
    daftar(&dir);
    jendela::maju(1.0);
    jendela::ket("Selesai, membuka Ivy...");
    let _ = Command::new(&exe).current_dir(&dir).spawn();
    // jendela Ivy butuh sebentar untuk muncul; jangan tinggalkan layar kosong
    std::thread::sleep(std::time::Duration::from_millis(1200));
    Ok(())
}

/// Pasang sambil menampilkan bilah progres.
fn pasang_tampak(diam_diam: bool) -> Result<(), String> {
    let judul = if diam_diam { format!("Memperbarui Ivy ke {VERSI}") } else { format!("Memasang Ivy {VERSI}") };
    jendela::ket("Menyiapkan...");
    jendela::sambil(&judul, move || pasang(diam_diam)).unwrap_or_else(|_| Err("pemasang berhenti tiba-tiba, coba lagi".into()))
}

fn hapus() {
    if !tanya("Hapus Ivy", "Hapus Ivy dari komputer ini?\n\nHasil layout di folder Dokumen\\Ivy tidak ikut dihapus.") {
        return;
    }
    let _ = diam(Command::new("taskkill").args(["/IM", "ivy.exe", "/F"])).status();
    std::thread::sleep(std::time::Duration::from_millis(800));
    for (k, n) in [("Programs", "Ivy.lnk"), ("Desktop", "Ivy.lnk")] {
        if let Some(d) = folder_khusus(k) {
            let _ = std::fs::remove_file(d.join(n));
        }
    }
    let _ = diam(Command::new("reg").args(["delete", KUNCI_UNINSTALL, "/f"])).status();
    let dir = folder_pasang();
    // installer ini sedang jalan dari folder itu: hapus lewat cmd setelah kita keluar
    let perintah = format!("ping 127.0.0.1 -n 3 >nul & rmdir /s /q \"{}\"", dir.display());
    let _ = diam(Command::new("cmd").args(["/C", &perintah])).spawn();
    pesan("Ivy", "Ivy sudah dihapus.", MessageLevel::Info);
}

fn main() {
    let arg: Vec<String> = std::env::args().skip(1).map(|a| a.to_lowercase()).collect();
    if arg.iter().any(|a| a == "/hapus") {
        hapus();
        return;
    }
    if arg.iter().any(|a| a == "/diam") {
        if let Err(e) = pasang_tampak(true) {
            pesan("Update Ivy gagal", &e, MessageLevel::Error);
        }
        return;
    }
    let sudah = folder_pasang().join("ivy.exe").exists();
    let teks = if sudah {
        format!("Perbarui Ivy ke versi {VERSI}?\n\nSetelan toko kamu tetap aman.")
    } else {
        format!("Pasang Ivy {VERSI} ke komputer ini?\n\nLokasi: {}\nTidak perlu admin. Shortcut dibuat di Desktop dan Start Menu.", folder_pasang().display())
    };
    if !tanya("Pasang Ivy", &teks) {
        return;
    }
    let _ = diam(Command::new("taskkill").args(["/IM", "ivy.exe"])).status();
    match pasang_tampak(false) {
        Ok(_) => {}
        Err(e) => pesan("Pemasangan gagal", &e, MessageLevel::Error),
    }
}

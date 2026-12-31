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
/// Pemasang yang sama dipakai dua aplikasi: Ivy, dan Ivy Pet (hanya pet dan kursor).
const PET: bool = cfg!(pet);
const NAMA: &str = if PET { "Ivy Pet" } else { "Ivy" };
const EXE: &str = if PET { "IvyPet.exe" } else { "ivy.exe" };
const SETUP: &str = if PET { "Ivy-Pet-Setup.exe" } else { "Ivy-Setup.exe" };
const LNK: &str = if PET { "Ivy Pet.lnk" } else { "Ivy.lnk" };
const KUNCI_UNINSTALL: &str = if PET { r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\IvyPet" } else { r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Ivy" };
const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
/// File milik pengguna yang tidak boleh ditimpa saat update.
const JANGAN_TIMPA: &[&str] = &["data/setelan.json", "data/rencana.json"];

/// Versi tes memasang ke folder lain, tanpa mendaftar ke Windows dan tanpa membuka Ivy.
fn uji() -> Option<PathBuf> {
    if cfg!(debug_assertions) { Some(std::env::var("IVY_UJI_FOLDER").map_or_else(|_| std::env::temp_dir().join(if PET { "ivypet-uji-pasang" } else { "ivy-uji-pasang" }), PathBuf::from)) } else { None }
}

fn folder_pasang() -> PathBuf {
    if let Some(f) = uji() {
        return f;
    }
    let lokal = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    Path::new(&lokal).join("Programs").join(NAMA)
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
                jendela::ket("Menyalin file...");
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
                    jendela::ket(&format!("Menunggu {NAMA} tertutup..."));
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

/// Ikon Ivy Pet ada di berkasnya sendiri; ikon Ivy sudah menempel di programnya.
fn ikon(dir: &Path) -> PathBuf {
    if PET { dir.join("data").join("ivypet.ico") } else { dir.join(EXE) }
}

fn shortcut(lnk: &Path, target: &Path, dir: &Path) {
    let ps = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.IconLocation='{},0';$s.Description='{}';$s.Save()",
        lnk.display(),
        target.display(),
        dir.display(),
        ikon(dir).display(),
        if PET { "Ivy Pet - kucing di layar" } else { "Ivy - asisten tim marketing" }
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
    let setup = dir.join(SETUP);
    reg("DisplayName", "REG_SZ", NAMA);
    reg("DisplayVersion", "REG_SZ", VERSI);
    reg("Publisher", "REG_SZ", "Tim Marketing");
    reg("DisplayIcon", "REG_SZ", &ikon(dir).display().to_string());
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
        let tujuan = dir.join(SETUP);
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
    let exe = dir.join(EXE);
    if !diam_diam {
        if let Some(start) = folder_khusus("Programs") {
            shortcut(&start.join(LNK), &exe, &dir);
        }
        if let Some(desk) = folder_khusus("Desktop") {
            shortcut(&desk.join(LNK), &exe, &dir);
        }
    }
    daftar(&dir);
    jendela::maju(1.0);
    jendela::ket(&format!("Selesai, membuka {NAMA}..."));
    // sesudah update diam-diam Ivy Pet kembali ke dekat jam tanpa membuka jendelanya
    let _ = Command::new(&exe).args((PET && diam_diam).then_some("/latar")).current_dir(&dir).spawn();
    // jendela Ivy butuh sebentar untuk muncul; jangan tinggalkan layar kosong
    std::thread::sleep(std::time::Duration::from_millis(1200));
    Ok(())
}

/// Pasang sambil menampilkan bilah progres.
fn pasang_tampak(diam_diam: bool) -> Result<(), String> {
    let judul = if diam_diam { format!("Memperbarui {NAMA} ke {VERSI}") } else { format!("Memasang {NAMA} {VERSI}") };
    jendela::ket("Menyiapkan...");
    jendela::sambil(&judul, move || pasang(diam_diam)).unwrap_or_else(|_| Err("pemasang berhenti tiba-tiba, coba lagi".into()))
}

fn hapus() {
    if !tanya(&format!("Hapus {NAMA}"), if PET { "Hapus Ivy Pet dari komputer ini?\n\nNama kucing dan suara buatan sendiri ikut terhapus." } else { "Hapus Ivy dari komputer ini?\n\nHasil layout di folder Dokumen\\Ivy tidak ikut dihapus." }) {
        return;
    }
    let _ = diam(Command::new("taskkill").args(["/IM", EXE, "/F"])).status();
    std::thread::sleep(std::time::Duration::from_millis(800));
    for (k, n) in [("Programs", LNK), ("Desktop", LNK)] {
        if let Some(d) = folder_khusus(k) {
            let _ = std::fs::remove_file(d.join(n));
        }
    }
    let _ = diam(Command::new("reg").args(["delete", KUNCI_UNINSTALL, "/f"])).status();
    if PET { let _ = diam(Command::new("reg").args(["delete", RUN, "/v", "IvyPet", "/f"])).status(); }
    let dir = folder_pasang();
    // installer ini sedang jalan dari folder itu: hapus lewat cmd setelah kita keluar
    let perintah = format!("ping 127.0.0.1 -n 3 >nul & rmdir /s /q \"{}\"", dir.display());
    let _ = diam(Command::new("cmd").args(["/C", &perintah])).spawn();
    pesan(NAMA, &format!("{NAMA} sudah dihapus."), MessageLevel::Info);
}

fn main() {
    let arg: Vec<String> = std::env::args().skip(1).map(|a| a.to_lowercase()).collect();
    if arg.iter().any(|a| a == "/hapus") {
        hapus();
        return;
    }
    if arg.iter().any(|a| a == "/diam") {
        if let Err(e) = pasang_tampak(true) {
            pesan(&format!("Update {NAMA} gagal"), &e, MessageLevel::Error);
        }
        return;
    }
    let sudah = folder_pasang().join(EXE).exists();
    let teks = if sudah {
        format!("Perbarui {NAMA} ke versi {VERSI}?\n\nSetelan kamu tetap aman.")
    } else {
        format!("Pasang {NAMA} {VERSI} ke komputer ini?\n\nLokasi: {}\nTidak perlu admin. Shortcut dibuat di Desktop dan Start Menu.", folder_pasang().display())
    };
    if !tanya(&format!("Pasang {NAMA}"), &teks) {
        return;
    }
    // Ivy Pet hidup di dekat jam tanpa jendela, dan setelannya selalu sudah tersimpan
    let _ = diam(Command::new("taskkill").args(["/IM", EXE]).args(PET.then_some("/F"))).status();
    match pasang_tampak(false) {
        Ok(_) => {}
        Err(e) => pesan("Pemasangan gagal", &e, MessageLevel::Error),
    }
}

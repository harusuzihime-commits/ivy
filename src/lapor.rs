//! Catatan error, tanda crash, laporan ke GitHub Issues, dan catatan "apa yang baru".
//!
//! Token laporan (fine-grained, hanya Issues: tulis di repo ivy) dibaca saat build dari
//! variabel lingkungan IVY_TOKEN_LAPOR dan disamarkan oleh build.rs; tidak pernah ada di kode sumber.

use anyhow::{Context, Result, bail};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

use crate::update;

/// Catatan perubahan per versi, ditampilkan sekali setelah update.
pub const APA_BARU: &[(&str, &[&str])] = &[
    (
        "1.3.0",
        &[
            "Tampilan Ivy bisa diganti: 10 tema baru, dari Geng Kucing sampai Stasiun Alien. Buka menu Tampilan atau tombol Ganti tampilan di Beranda.",
            "Bisa pakai wallpaper sendiri, diredupkan atau diburamkan. Ukuran tampilan bisa kecil, normal atau besar.",
            "PC terasa berat? Matikan Hiasan bergerak di menu Tampilan. Punya ide tema? Tekan Request tema.",
        ],
    ),
    (
        "1.2.9",
        &[
            "Mockup: background, bayangan, dan hiasan di luar baju sekarang mengikuti gambar Photoshop-nya, jadi tidak lagi hilang atau putih. Simpan PSD dengan pilihan Maximize Compatibility menyala.",
            "Layout Pola: kotak kode menyesuaikan panjang kodenya, tidak lagi kepanjangan.",
        ],
    ),
    (
        "1.2.8",
        &[
            "Layout Pola: pelapis Kemeja Lebar Revisi ukuran 3XL dan 4XL, serta plaket Koko Anak 3XL, tidak lagi terbalik. Motifnya sekarang tegak sama seperti ukuran lain.",
        ],
    ),
    (
        "1.2.7",
        &[
            "Popup Apa yang baru sekarang bisa di-scroll, jadi tombol Mantap selalu kelihatan walau update dari versi lama sekali. Bisa juga ditutup dengan Esc.",
        ],
    ),
    (
        "1.2.6",
        &[
            "Vector dan Upscale ditata ulang: setelan di kiri, pratinjau besar di kanan, tidak lagi terpotong di pinggir jendela.",
            "Vector: jumlah warna bisa dipilih 4, 6, 8, 12, 16 atau Bebas (bawaan 8), jadi hasilnya lebih bersih untuk Corel dan sablon.",
            "Pratinjau bisa di-zoom dengan roda mouse atau tombol + dan -. Sisi vector tetap tajam saat di-zoom, plus info jumlah warna, bentuk dan ukuran file.",
            "Banyak file sekaligus: daftar file dengan status masing-masing, klik untuk melihat pratinjaunya.",
            "Upscale lebih cepat: pratinjau hanya memproses potongan tengah, dan banyak file diproses AI dalam sekali jalan.",
        ],
    ),
    (
        "1.2.5",
        &[
            "Layout Pola: Cermin kiri-kanan dan atas-bawah sekarang hanya membalik motif di dalam panel. Bentuk polanya tetap tegak di layar.",
        ],
    ),
    (
        "1.2.4",
        &[
            "Layout Pola: depan kanan dan depan kiri sekarang bisa beda, misalnya satu bermotif dan satu polos. Geser, putar dan skala keduanya tetap menyambung.",
            "Warna Latar untuk panel polos sekarang memakai warna yang paling banyak di mentahan, bukan warna pojok gambar.",
        ],
    ),
    (
        "1.2.3",
        &[
            "Layout Pola: 14 pola baru, yaitu Kemeja Lebar, Kemeja Lebar Lekuk, Kemeja Slim Fit, Slim Fit dan Koko, untuk dewasa dan anak, lengan pendek dan panjang, plus versi hemat.",
            "Pilih pola cukup dengan ketuk: Model, Usia, Lengan, Versi. Pilihan yang tidak tersedia tampil pudar.",
            "Pola lama Templates Lookcool, Templates Exelpe, Pola 120 dan Default dihapus.",
        ],
    ),
    (
        "1.2.2",
        &[
            "Layout Pola: tombol Ekspor sekarang memasukkan layout ke antrian dan langsung bisa dipakai lagi, jadi bisa lanjut ke motif berikutnya tanpa menunggu.",
            "Antrian dikerjakan satu per satu di latar; progresnya tampil di bawah tombol Ekspor dan di halaman Antrian.",
        ],
    ),
    (
        "1.2.1",
        &[
            "Mockup: lengan, kerah atau bagian lain bisa diblok satu warna polos (misalnya lengan hitam), lipatan kain tetap ada.",
            "Pratinjau mockup jauh lebih cepat saat menggeser motif, sekitar 1 detik.",
        ],
    ),
    (
        "1.2.0",
        &[
            "Halaman Mockup baru: gambar di kiri, pratinjau langsung di tengah, pengaturan dan simpan di kanan.",
            "Badan, lengan, kerah dan kelim dikenali otomatis dan bisa digeser atau diperbesar sendiri-sendiri.",
            "Pratinjau bisa ganti depan atau belakang. Kalau motif belakang kosong, belakang memakai motif depan.",
            "PSD mockup depan+belakang dalam 1 file didukung, hasilnya 3 gambar.",
            "Mentahan 2 untuk bagian belakang di Layout Pola, terpasang otomatis kalau ada file \"<nama> 2\" atau \"<nama> bel\".",
            "Drop shadow dan Brightness/Contrast di PSD mockup ikut tampil.",
            "Mockup dengan motif besar jauh lebih cepat.",
        ],
    ),
    (
        "1.1.0",
        &[
            "Hasil ekspor sekarang sama persis dengan yang kamu atur di layar, semua ukuran.",
            "Warna mentahan CMYK dipakai apa adanya, termasuk hitamnya, tidak diubah lagi.",
            "Ukuran 4XL diperbaiki.",
        ],
    ),
    (
        "0.1.9",
        &[
            "Pelapis di hasil ekspor sekarang sama dengan yang tampil di layar.",
            "Kerah kanan dan kiri bisa diatur terpisah.",
            "Panel polos bisa diberi warna: ambil dari gambar, roda warna, atau kode hex.",
            "Tulisan KANAN / KIRI di ujung bawah lengan.",
            "Lapor & saran sudah bisa terkirim; catatan error bisa dikirim otomatis (dengan izinmu).",
        ],
    ),
    (
        "0.1.8",
        &[
            "Editorial: depan kanan dan kiri tidak tertukar lagi setelah skala diubah.",
            "Ubah skala, putar, cermin atau geser salah satu depan, pasangannya ikut berubah.",
        ],
    ),
    (
        "0.1.7",
        &[
            "Ukuran 4XL untuk Kemeja Lebar Revisi & Hemat.",
            "Editorial: depan kanan dan kiri menyatu jadi satu badan depan dan digeser bersama; panel lain disusun di bawah.",
            "Peringatan gambar kecil sekarang dihitung dari ukuran mentahan asli.",
        ],
    ),
    (
        "0.1.6",
        &[
            "Layout pola tampil editorial: panel ditegakkan, depan dan belakang berjajar rapat dengan kelim sejajar. Hasil ekspor tetap susunan cetak.",
            "Pilihan Tampilan Editorial / Susunan cetak di panel kanan Layout.",
            "Gambar mentahan besar (di atas 50 MB) sekarang bisa dibuka.",
        ],
    ),
    (
        "0.1.5",
        &[
            "Lapor & saran: kirim keluhan atau ide langsung dari Ivy, catatan error ikut terlampir.",
            "Ivy mencatat error dan crash sendiri, jadi masalah bisa dilacak.",
            "Kartu \"Apa yang baru\" seperti ini muncul sekali setiap habis update.",
        ],
    ),
    (
        "0.1.4",
        &[
            "Antrian job: seret banyak folder / gambar sekaligus, layout semua ukuran + mockup jadi otomatis.",
            "Mockup depan/belakang jadi acuan: skala, posisi dan cermin dipetakan otomatis.",
            "Tampilan baru: cover, sidebar ciut, animasi halus, Layout tiga kolom dengan zoom.",
        ],
    ),
];

const TOKEN_SAMAR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/token_lapor.bin"));
const KUNCI: &[u8] = b"ivy-lapor-samar";

fn token() -> Option<String> {
    if TOKEN_SAMAR.is_empty() {
        return None;
    }
    let t: Vec<u8> = TOKEN_SAMAR.iter().enumerate().map(|(i, b)| b ^ KUNCI[i % KUNCI.len()]).collect();
    String::from_utf8(t).ok().filter(|s| !s.trim().is_empty())
}

pub fn bisa_kirim_langsung() -> bool {
    token().is_some()
}

pub fn folder_log() -> PathBuf {
    crate::data::folder_data().join("log")
}

fn file_log() -> PathBuf {
    folder_log().join("ivy.log")
}

fn tanda_crash() -> PathBuf {
    folder_log().join("crash.txt")
}

/// Sembunyikan nama pengguna Windows di jalur file sebelum dicatat / dikirim.
fn samarkan(s: &str) -> String {
    let mut s = s.to_string();
    if let Ok(u) = std::env::var("USERPROFILE") {
        if !u.is_empty() {
            s = s.replace(&u, "%USERPROFILE%");
            s = s.replace(&u.replace('\\', "/"), "%USERPROFILE%");
        }
    }
    s
}

/// Tulis satu baris ke log (dipotong kalau sudah lebih dari 1 MB).
pub fn catat(teks: impl AsRef<str>) {
    let dir = folder_log();
    let _ = std::fs::create_dir_all(&dir);
    let f = file_log();
    if std::fs::metadata(&f).map(|m| m.len() > 1_000_000).unwrap_or(false) {
        let _ = std::fs::rename(&f, dir.join("ivy.lama.log"));
    }
    if let Ok(mut h) = std::fs::OpenOptions::new().create(true).append(true).open(&f) {
        let waktu = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(h, "[{waktu}] v{} {}", update::VERSI, samarkan(teks.as_ref()));
    }
}

/// Pasang penangkap crash: dicatat ke log dan ditandai supaya saat dibuka lagi Ivy menawarkan laporan.
pub fn pasang_penangkap() {
    let lama = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let tempat = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let pesan = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "tanpa pesan".into());
        let thread = std::thread::current().name().unwrap_or("?").to_string();
        let teks = format!("CRASH di {tempat} (thread {thread}): {pesan}");
        catat(&teks);
        let _ = std::fs::write(tanda_crash(), samarkan(&teks));
        lama(info);
    }));
    catat(format!("Ivy dibuka ({} {})", std::env::consts::OS, std::env::consts::ARCH));
}

/// Kalau sesi sebelumnya crash: kembalikan keterangannya (sekali saja).
pub fn ambil_crash() -> Option<String> {
    let f = tanda_crash();
    let t = std::fs::read_to_string(&f).ok()?;
    let _ = std::fs::remove_file(&f);
    Some(t)
}

/// Baris-baris terakhir log.
pub fn ekor_log(n: usize) -> String {
    let t = std::fs::read_to_string(file_log()).unwrap_or_default();
    let baris: Vec<&str> = t.lines().collect();
    baris[baris.len().saturating_sub(n)..].join("\n")
}

fn diam(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

/// Susun isi laporan (markdown).
pub fn susun(jenis: &str, isi: &str, pemakai: &str, toko: &str, log: Option<&str>) -> String {
    let mut s = format!("{}\n\n---\n- Jenis: {jenis}\n- Versi Ivy: {}\n- Windows: {}\n", isi.trim(), update::VERSI, std::env::consts::ARCH);
    if !pemakai.trim().is_empty() {
        s += &format!("- Dari: {}\n", pemakai.trim());
    }
    if !toko.trim().is_empty() {
        s += &format!("- Toko: {}\n", toko.trim());
    }
    if let Some(l) = log.filter(|l| !l.trim().is_empty()) {
        s += &format!("\n<details><summary>Catatan error terakhir</summary>\n\n```\n{}\n```\n</details>\n", samarkan(l));
    }
    s
}

/// Kirim laporan sebagai issue. Kembali: alamat issue.
pub fn kirim(judul: &str, isi: &str) -> Result<String> {
    let Some(tok) = token() else { bail!("Ivy versi ini belum punya kunci laporan") };
    let badan = serde_json::json!({ "title": judul, "body": isi });
    let tmp = std::env::temp_dir().join(format!("ivy-lapor-{}.json", std::process::id()));
    std::fs::write(&tmp, badan.to_string())?;
    let url = format!("https://api.github.com/repos/{}/issues", update::REPO);
    let out = diam(Command::new("curl.exe").args([
        "-sS",
        "--max-time",
        "30",
        "-X",
        "POST",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: Ivy",
        "-H",
        &format!("Authorization: Bearer {tok}"),
        "--data-binary",
    ]))
    .arg(format!("@{}", tmp.display()))
    .arg(&url)
    .output()
    .context("curl.exe tidak bisa dijalankan");
    let _ = std::fs::remove_file(&tmp);
    let out = out?;
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).context("jawaban GitHub tidak terbaca (cek internet)")?;
    match v.get("html_url").and_then(|u| u.as_str()) {
        Some(u) => Ok(u.to_string()),
        None => bail!("GitHub menolak: {}", v.get("message").and_then(|m| m.as_str()).unwrap_or("tanpa keterangan")),
    }
}

fn kode_url(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            _ => o += &format!("%{b:02X}"),
        }
    }
    o
}

/// Cadangan tanpa kunci: buka halaman issue baru di browser (perlu masuk GitHub).
pub fn alamat_manual(judul: &str, isi: &str) -> String {
    let isi: String = isi.chars().take(5000).collect();
    format!("https://github.com/{}/issues/new?title={}&body={}", update::REPO, kode_url(judul), kode_url(&isi))
}

/// Buka alamat web di browser bawaan.
pub fn buka_url(url: &str) {
    let _ = diam(&mut Command::new("rundll32")).args(["url.dll,FileProtocolHandler", url]).spawn();
}

// ------------------------------------------------------------------ kirim otomatis (dengan izin)

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static IZIN: AtomicBool = AtomicBool::new(false);
static PENGIRIM: Mutex<(String, String)> = Mutex::new((String::new(), String::new()));
static HITUNG: Mutex<Option<HashMap<String, u32>>> = Mutex::new(None);

/// Dipanggil aplikasi saat dibuka / setelan berubah.
pub fn atur_kirim_otomatis(izin: bool, pemakai: &str, toko: &str) {
    IZIN.store(izin && bisa_kirim_langsung(), Ordering::Relaxed);
    *PENGIRIM.lock().unwrap() = (pemakai.to_string(), toko.to_string());
}

fn file_terkirim() -> PathBuf {
    folder_log().join("terkirim.txt")
}

/// Kunci pengelompokan: pesan tanpa angka & jalur file, supaya error yang sama dikirim sekali.
fn kunci(teks: &str) -> String {
    let t: String = teks.chars().filter(|c| !c.is_ascii_digit()).collect();
    let t = t.split([':', '\\', '/']).next().unwrap_or(&t).trim().to_string();
    let k: String = format!("v{} {}", update::VERSI, t).chars().take(120).collect();
    k
}

fn sudah_terkirim(k: &str) -> bool {
    std::fs::read_to_string(file_terkirim()).map(|t| t.lines().any(|l| l == k)).unwrap_or(false)
}

fn tandai_terkirim(k: &str) {
    let _ = std::fs::create_dir_all(folder_log());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file_terkirim()) {
        let _ = writeln!(f, "{k}");
    }
}

/// Kirim di latar (sekali per jenis masalah per versi), hanya kalau pemakai mengizinkan.
pub fn kirim_otomatis(jenis: &str, ringkas: &str) {
    if !IZIN.load(Ordering::Relaxed) {
        return;
    }
    let k = kunci(ringkas);
    if sudah_terkirim(&k) {
        return;
    }
    tandai_terkirim(&k);
    let (pemakai, toko) = PENGIRIM.lock().unwrap().clone();
    let judul: String = format!("[Otomatis] {jenis}: {}", samarkan(ringkas)).chars().take(110).collect();
    let isi = susun(&format!("Otomatis ({jenis})"), "Dikirim otomatis oleh Ivy.", &pemakai, &toko, Some(&ekor_log(30)));
    std::thread::spawn(move || {
        if let Err(e) = kirim(&judul, &isi) {
            catat(format!("Kirim otomatis gagal: {e:#}"));
            simpan_antre(&judul, &isi);
        }
    });
}

/// Catat error; kalau error yang sama muncul 3 kali di sesi ini, kirim otomatis.
pub fn error(teks: impl AsRef<str>) {
    let t = teks.as_ref();
    catat(t);
    let k = kunci(t);
    let n = {
        let mut g = HITUNG.lock().unwrap();
        let m = g.get_or_insert_with(HashMap::new);
        let n = m.entry(k).or_insert(0);
        *n += 1;
        *n
    };
    if n == 3 {
        kirim_otomatis("Error berulang", t);
    }
}

// ------------------------------------------------------------------ antrean laporan yang gagal terkirim

fn file_antre() -> PathBuf {
    folder_log().join("antre_laporan.json")
}

fn baca_antre() -> Vec<(String, String)> {
    std::fs::read_to_string(file_antre()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Simpan laporan yang gagal dikirim, dicoba lagi saat Ivy dibuka berikutnya.
pub fn simpan_antre(judul: &str, isi: &str) {
    let mut v = baca_antre();
    v.push((judul.to_string(), isi.to_string()));
    let _ = std::fs::create_dir_all(folder_log());
    let _ = std::fs::write(file_antre(), serde_json::to_string(&v).unwrap_or_default());
}

pub fn jumlah_antre() -> usize {
    baca_antre().len()
}

/// Coba kirim ulang semua laporan yang tertunda (di latar).
pub fn kirim_antre() {
    if !bisa_kirim_langsung() {
        return;
    }
    std::thread::spawn(|| {
        let v = baca_antre();
        if v.is_empty() {
            return;
        }
        let mut sisa = Vec::new();
        for (j, i) in v {
            match kirim(&j, &i) {
                Ok(u) => catat(format!("Laporan tertunda terkirim: {u}")),
                Err(e) => {
                    catat(format!("Laporan tertunda belum terkirim: {e:#}"));
                    sisa.push((j, i));
                }
            }
        }
        let _ = std::fs::write(file_antre(), serde_json::to_string(&sisa).unwrap_or_default());
    });
}

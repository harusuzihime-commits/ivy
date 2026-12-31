//! Pet: kucing 3D yang hidup di desktop, di atas taskbar dan di atas jendela lain.
//! Tiap kucing = satu jendela kecil transparan milik Windows, jadi tetap ada saat Ivy diminimalkan dan
//! klik di luar badannya jatuh ke aplikasi di bawahnya. Gambarnya sudah jadi (dirender sekali), di sini hanya diputar.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub struct Jenis {
    pub id: &'static str,
    pub nama: &'static str,
    pub sifat: &'static str,
}
pub const JENIS: [Jenis; 8] = [
    Jenis { id: "ivy", nama: "Ivy", sifat: "Perak, mata beda warna" },
    Jenis { id: "oren", nama: "Oyen", sifat: "Oren bar-bar, suka lari" },
    Jenis { id: "arang", nama: "Boba", sifat: "Hitam, sinis tapi kagetan" },
    Jenis { id: "abu", nama: "Bimbim", sifat: "Abu-abu tukang tidur" },
    Jenis { id: "belacan", nama: "Momo", sifat: "Belang tiga, tukang iseng" },
    Jenis { id: "sakura", nama: "Cimoy", sifat: "Pink centil, suka joget" },
    Jenis { id: "keju", nama: "Keju", sifat: "Emas, doyan makan" },
    Jenis { id: "moka", nama: "Moka", sifat: "Cokelat, rebahan terus" },
];

/// Sisi gambar asli dan letak lantai di dalamnya (bagian dari atas).
const ASLI: f32 = 300.0;
const LANTAI: f32 = 1.0 - 0.25 / 3.4;
/// Sisi jendela pet (titik) untuk kecil, sedang, besar.
const UKURAN: [f32; 3] = [140.0, 190.0, 250.0];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Aksi { Diam, Lihat, Jalan, Lari, Tidur, Angkat, Jatuh, Mendarat, Kaget, Senang, Elus, Pingsan, Dorong, Duduk, Sapa, Ketuk, Putar, Pantul, Pesawat, Melet, Cair, Bingung, Malas, Nguap, Regang, Jilat, Joget, Bersin, Intai, Makan, Gelinding, Garuk }
use Aksi::*;
impl Aksi {
    /// nama berkas, jumlah gambar, gambar per detik, berulang
    fn data(self) -> (&'static str, usize, f64, bool) {
        match self {
            Diam => ("diam", 16, 7.0, true),
            Lihat => ("lihat", 9, 1.0, false),
            Jalan => ("jalan", 10, 13.0, true),
            Lari => ("lari", 8, 18.0, true),
            Tidur => ("tidur", 10, 4.0, true),
            Angkat => ("angkat", 10, 12.0, true),
            Jatuh => ("jatuh", 6, 14.0, true),
            Mendarat => ("mendarat", 9, 18.0, false),
            Kaget => ("kaget", 9, 14.0, false),
            Senang => ("senang", 10, 14.0, true),
            Elus => ("elus", 10, 8.0, true),
            Pingsan => ("pingsan", 10, 11.0, false),
            Dorong => ("dorong", 8, 12.0, true),
            Duduk => ("duduk", 12, 6.0, true),
            Sapa => ("sapa", 12, 11.0, true),
            Ketuk => ("ketuk", 8, 11.0, true),
            Putar => ("putar", 24, 32.0, true),
            Pantul => ("pantul", 8, 16.0, true),
            Pesawat => ("pesawat", 8, 6.0, true),
            Melet => ("melet", 8, 7.0, true),
            Cair => ("cair", 10, 8.0, false),
            Bingung => ("bingung", 10, 7.0, true),
            Malas => ("malas", 8, 4.0, true),
            Nguap => ("nguap", 10, 8.0, false),
            Regang => ("regang", 10, 8.0, false),
            Jilat => ("jilat", 10, 10.0, true),
            Joget => ("joget", 12, 14.0, true),
            Bersin => ("bersin", 10, 13.0, false),
            Intai => ("intai", 8, 14.0, true),
            Makan => ("makan", 10, 10.0, true),
            Gelinding => ("gelinding", 12, 13.0, true),
            Garuk => ("garuk", 6, 15.0, true),
        }
    }
    /// Sisi gambar aslinya. Dua gerakan ini dipakai saat kucingnya muncul besar.
    fn asli(self) -> f32 {
        if matches!(self, Sapa | Ketuk) { ASLI * 2.0 } else { ASLI }
    }
    /// Berapa gambar perantara yang diracik di antara dua gambar asli, supaya geraknya mulus (28 per detik untuk gerakan pelan, 36-60 untuk yang cepat).
    fn racik(self) -> usize {
        match self { Lihat => 8, _ => { let f = self.data().2; ((if f <= 8.0 { 28.0 } else { 36.0 } / f).ceil() as usize).clamp(2, 6) } }
    }
    /// Berapa milidetik lagi gambar berikutnya tampil.
    fn sisa(self, lama: f64) -> u32 {
        let laju = self.data().2 * self.racik() as f64;
        ((1.0 - (lama * laju).fract()) / laju * 1000.0).ceil() as u32
    }
}
/// Pilihan "Ajak main" di klik kanan.
const TRIK: [(&str, Aksi, f64); 17] = [
    ("Joget", Joget, 5.0), ("Muter", Putar, 2.3), ("Gelinding", Gelinding, 2.8), ("Loncat-loncat", Pantul, 3.0), ("Lompat senang", Senang, 3.0), ("Duduk", Duduk, 14.0),
    ("Makan", Makan, 7.0), ("Jilat tangan", Jilat, 5.0), ("Garuk-garuk", Garuk, 3.0), ("Ngulet", Regang, 0.0), ("Nguap", Nguap, 0.0), ("Melet", Melet, 4.0),
    ("Kuping pesawat", Pesawat, 5.0), ("Mencair", Cair, 5.0), ("Rebahan malas", Malas, 15.0), ("Miring bingung", Bingung, 4.0), ("Bersin", Bersin, 0.0),
];
/// Lama layar didiamkan sebelum kucingnya muncul besar (detik), urut sesuai pilihan di menu Pet.
const DIAM: [f64; 4] = [f64::INFINITY, 60.0, 180.0, 300.0];

pub fn berkas(data: &Path, id: &str) -> PathBuf {
    data.join("pet").join(format!("{id}.pet"))
}

/// Gambar diam satu kucing, untuk kartu pilihan.
pub fn contoh(data: &Path, id: &str) -> Option<image::RgbaImage> {
    let mut a = Arsip::buka(&berkas(data, id)).ok()?;
    let (img, x, y) = a.gambar(Diam, 0).ok()?;
    let mut penuh = image::RgbaImage::new(ASLI as u32, ASLI as u32);
    image::imageops::overlay(&mut penuh, &img, x as i64, y as i64);
    Some(penuh)
}

/// Berkas .pet: kumpulan webp yang dipotong pas, namanya memuat letaknya (jalan_03_40_22.webp).
struct Arsip {
    zip: zip::ZipArchive<std::io::Cursor<Vec<u8>>>,
    isi: HashMap<(String, usize), (usize, i32, i32)>,
    /// arah gerak ke gambar berikutnya (jalan_03.arah)
    arah: HashMap<(String, usize), usize>,
}
impl Arsip {
    fn buka(f: &Path) -> anyhow::Result<Arsip> {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(std::fs::read(f)?))?;
        let (mut isi, mut arah) = (HashMap::new(), HashMap::new());
        for i in 0..zip.len() {
            let nama = zip.by_index(i)?.name()?.trim_end_matches(".webp").to_string();
            if let Some((n, k)) = nama.strip_suffix(".arah").and_then(|n| n.split_once('_')) {
                arah.insert((n.to_string(), k.parse()?), i);
                continue;
            }
            let b: Vec<&str> = nama.split('_').collect();
            if let [n, k, x, y] = b[..] {
                isi.insert((n.to_string(), k.parse()?), (i, x.parse()?, y.parse()?));
            }
        }
        Ok(Arsip { zip, isi, arah })
    }
    fn gambar(&mut self, a: Aksi, i: usize) -> anyhow::Result<(image::RgbaImage, i32, i32)> {
        let &(n, x, y) = self.isi.get(&(a.data().0.to_string(), i)).ok_or_else(|| anyhow::anyhow!("gambar pet tidak ada"))?;
        let mut b = Vec::new();
        self.zip.by_index(n)?.read_to_end(&mut b)?;
        Ok((image::load_from_memory_with_format(&b, image::ImageFormat::WebP)?.to_rgba8(), x, y))
    }
    /// Kisi KISI x KISI arah gerak (titik pada gambar 300) dari gambar i ke berikutnya. Kosong = tidak diracik.
    fn arah(&mut self, a: Aksi, i: usize) -> Vec<[f32; 2]> {
        let Some(&n) = self.arah.get(&(a.data().0.to_string(), i)) else { return Vec::new() };
        let mut b = Vec::new();
        if !self.zip.by_index(n).is_ok_and(|mut f| f.read_to_end(&mut b).is_ok()) || b.len() != KISI * KISI * 2 { return Vec::new() }
        let f = if a == Gelinding { 1.0 / 0.9 } else { 0.5 };
        b.chunks_exact(2).map(|c| [c[0] as i8 as f32 * f, c[1] as i8 as f32 * f]).collect()
    }
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Kabar { #[default] Tidak, Beres, Masalah }

#[derive(Default)]
struct Pesan {
    hewan: Vec<String>,
    ukuran: usize,
    sapa: usize,
    nama: Vec<(String, String)>,
    /// ditambah setiap kali dipanggil
    panggil: u32,
    /// kucing yang disembunyikan lewat klik kanan (kosong = semua)
    pulang: Vec<String>,
    jalan: bool,
}

/// Penghubung dari jendela Ivy ke kucing-kucing di desktop.
#[derive(Default)]
pub struct Kandang {
    pesan: Arc<Mutex<Pesan>>,
}
impl Kandang {
    /// Samakan dengan setelan. `kabar` dibaca dari utas pet, jadi tetap jalan saat Ivy diminimalkan.
    pub fn atur(&self, data: &Path, s: &mut crate::data::Pet, kabar: impl Fn() -> Kabar + Send + 'static, ctx: &eframe::egui::Context) -> bool {
        let mut p = self.pesan.lock().unwrap();
        let mut ubah = false;
        for id in std::mem::take(&mut p.pulang) {
            if id.is_empty() { s.aktif = false } else { s.hewan.retain(|h| *h != id) }
            ubah = true;
        }
        if s.hewan.is_empty() { s.aktif = false }
        p.hewan = if s.aktif { s.hewan.iter().filter(|h| JENIS.iter().any(|j| j.id == **h)).cloned().collect() } else { Vec::new() };
        p.ukuran = s.ukuran;
        p.sapa = s.sapa;
        p.nama = JENIS.iter().map(|j| (j.id.to_string(), s.nama(j.id, j.nama).to_string())).collect();
        if !p.jalan && !p.hewan.is_empty() {
            p.jalan = true;
            let (pesan, data, ctx) = (self.pesan.clone(), data.to_path_buf(), ctx.clone());
            std::thread::spawn(move || {
                let hasil = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| utas(&pesan, &data, &kabar, &ctx)));
                let mut p = match pesan.lock() { Ok(p) => p, Err(e) => e.into_inner() };
                p.jalan = false;
                if hasil.is_err() { p.pulang.push(String::new()) } // jangan dicoba terus-menerus
            });
        }
        ubah
    }
    pub fn panggil(&self) {
        self.pesan.lock().unwrap().panggil += 1;
    }
}

// ---------------------------------------------------------------- Windows

type H = isize;
#[repr(C)] #[derive(Clone, Copy, Default, PartialEq, Debug)] struct Titik { x: i32, y: i32 }
#[repr(C)] #[derive(Clone, Copy, Default, PartialEq, Debug)] struct Kotak { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)] struct Msg { h: H, m: u32, w: usize, l: isize, t: u32, p: Titik, x: u32 }
#[repr(C)] struct Kelas { style: u32, proc: unsafe extern "system" fn(H, u32, usize, isize) -> isize, ce: i32, we: i32, inst: H, ikon: H, kursor: H, latar: H, menu: *const u16, nama: *const u16 }
#[repr(C)] struct InfoLayar { besar: u32, layar: Kotak, kerja: Kotak, tanda: u32 }
#[repr(C)] struct Campur { op: u8, tanda: u8, alfa: u8, format: u8 }
#[repr(C)] struct KepalaBmp { besar: u32, w: i32, h: i32, lapis: u16, bit: u16, padat: u32, isi: u32, xp: i32, yp: i32, pakai: u32, penting: u32, warna: u32 }

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(k: *const Kelas) -> u16;
    fn CreateWindowExW(ex: u32, kelas: *const u16, nama: *const u16, gaya: u32, x: i32, y: i32, w: i32, h: i32, induk: H, menu: H, inst: H, p: isize) -> H;
    fn DestroyWindow(h: H) -> i32;
    fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    fn PeekMessageW(m: *mut Msg, h: H, a: u32, b: u32, hapus: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn MsgWaitForMultipleObjects(n: u32, h: *const H, semua: i32, ms: u32, jenis: u32) -> u32;
    fn UpdateLayeredWindow(h: H, layar: H, pos: *const Titik, besar: *const Titik, sumber: H, asal: *const Titik, kunci: u32, campur: *const Campur, tanda: u32) -> i32;
    fn SetWindowPos(h: H, setelah: H, x: i32, y: i32, w: i32, t: i32, tanda: u32) -> i32;
    fn ShowWindow(h: H, c: i32) -> i32;
    fn GetCursorPos(p: *mut Titik) -> i32;
    fn GetLastInputInfo(p: *mut [u32; 2]) -> i32;
    fn GetAsyncKeyState(k: i32) -> i16;
    fn SetCapture(h: H) -> H;
    fn ReleaseCapture() -> i32;
    fn MonitorFromPoint(p: Titik, t: u32) -> H;
    fn GetMonitorInfoW(m: H, i: *mut InfoLayar) -> i32;
    fn GetDpiForSystem() -> u32;
    fn EnumWindows(f: unsafe extern "system" fn(H, isize) -> i32, l: isize) -> i32;
    fn IsWindowVisible(h: H) -> i32;
    fn IsIconic(h: H) -> i32;
    fn IsZoomed(h: H) -> i32;
    fn GetWindowRect(h: H, r: *mut Kotak) -> i32;
    fn GetWindowLongW(h: H, i: i32) -> i32;
    fn GetClassNameW(h: H, b: *mut u16, n: i32) -> i32;
    fn GetForegroundWindow() -> H;
    fn SetForegroundWindow(h: H) -> i32;
    fn LoadCursorW(i: H, n: usize) -> H;
    fn CreatePopupMenu() -> H;
    fn AppendMenuW(m: H, t: u32, id: usize, s: *const u16) -> i32;
    fn TrackPopupMenu(m: H, t: u32, x: i32, y: i32, r: i32, h: H, k: *const Kotak) -> i32;
    fn DestroyMenu(m: H) -> i32;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(h: H) -> H;
    fn DeleteDC(h: H) -> i32;
    fn CreateDIBSection(h: H, k: *const KepalaBmp, u: u32, isi: *mut *mut u8, s: H, o: u32) -> H;
    fn SelectObject(h: H, o: H) -> H;
    fn DeleteObject(o: H) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetTickCount() -> u32;
    fn GetModuleHandleW(n: *const u16) -> H;
}
#[link(name = "dwmapi", kind = "raw-dylib")]
unsafe extern "system" {
    fn DwmGetWindowAttribute(h: H, a: u32, p: *mut core::ffi::c_void, n: u32) -> i32;
}

fn lebar(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
const KELAS: &str = "IvyPet";

thread_local! { static KLIK: std::cell::RefCell<Vec<(H, u32)>> = const { std::cell::RefCell::new(Vec::new()) }; }
unsafe extern "system" fn terima(h: H, m: u32, w: usize, l: isize) -> isize {
    match m {
        0x0201 | 0x0205 => { KLIK.with(|k| k.borrow_mut().push((h, m))); 0 } // tekan kiri, lepas kanan
        0x0021 => 3, // klik tidak merebut fokus dari aplikasi yang sedang dipakai
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}

fn kelas_jendela(h: H) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, b.as_mut_ptr(), 64) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}
fn kotak_jendela(h: H) -> Option<Kotak> {
    let mut r = Kotak::default();
    unsafe {
        if IsWindowVisible(h) == 0 || IsIconic(h) != 0 { return None }
        if DwmGetWindowAttribute(h, 9, &mut r as *mut _ as _, 16) != 0 && GetWindowRect(h, &mut r) == 0 { return None }
    }
    (r.r - r.l > 40 && r.b - r.t > 40).then_some(r)
}
/// Jendela yang terlihat dari yang paling depan: (jendela, kotak, boleh dipijak).
fn semua_jendela() -> Vec<(H, Kotak, bool)> {
    unsafe extern "system" fn f(h: H, l: isize) -> i32 {
        let v = unsafe { &mut *(l as *mut Vec<(H, Kotak, bool)>) };
        if let Some(r) = kotak_jendela(h) {
            let (mut tutup, ex) = (0u32, unsafe { GetWindowLongW(h, -20) } as u32);
            unsafe { DwmGetWindowAttribute(h, 14, &mut tutup as *mut _ as _, 4) };
            let kelas = kelas_jendela(h);
            // jendela tembus klik (0x20) tidak menutupi apa pun
            if tutup == 0 && ex & 0x20 == 0 && kelas != KELAS && kelas != "Progman" && kelas != "WorkerW" {
                v.push((h, r, unsafe { IsZoomed(h) } == 0 && r.r - r.l > 180 && r.b - r.t > 60 && ex & 0x80 == 0));
            }
        }
        1
    }
    let mut v: Vec<(H, Kotak, bool)> = Vec::new();
    unsafe { EnumWindows(f, &mut v as *mut _ as isize) };
    v
}
/// Tepi atas `h` benar-benar terlihat di titik x (tidak tertutup jendela lain).
fn terlihat(v: &[(H, Kotak, bool)], h: H, x: i32, y: i32) -> bool {
    v.iter().find(|(_, r, _)| x >= r.l && x < r.r && y + 6 >= r.t && y + 6 < r.b).is_some_and(|j| j.0 == h)
}
fn layar(x: f32, y: f32) -> (Kotak, Kotak) {
    let mut i = InfoLayar { besar: 40, layar: Kotak::default(), kerja: Kotak::default(), tanda: 0 };
    unsafe { GetMonitorInfoW(MonitorFromPoint(Titik { x: x as i32, y: y as i32 }, 2), &mut i) };
    (i.layar, i.kerja)
}
/// Detik sejak mouse atau keyboard terakhir disentuh.
fn lama_diam() -> f64 {
    let mut p = [8u32, 0];
    unsafe { if GetLastInputInfo(&mut p) == 0 { 0.0 } else { GetTickCount().wrapping_sub(p[1]) as f64 / 1000.0 } }
}
/// Ada aplikasi layar penuh (game, video, presentasi) di depan.
fn layar_penuh() -> bool {
    let h = unsafe { GetForegroundWindow() };
    let Some(r) = kotak_jendela(h) else { return false };
    let l = layar((r.l + r.r) as f32 / 2.0, (r.t + r.b) as f32 / 2.0).0;
    r.l <= l.l && r.t <= l.t && r.r >= l.r && r.b >= l.b && !matches!(kelas_jendela(h).as_str(), "Progman" | "WorkerW" | "XamlExplorerHostIslandWindow")
}

/// Satu gambar siap tempel: BGRA dengan alfa sudah dikalikan.
/// px: BGRA premultiplied, diberi bingkai tembus satu titik di sekelilingnya (x, y, w sudah termasuk bingkai).
struct Potong { x: i32, y: i32, w: usize, px: Vec<u32>, arah: Vec<[f32; 2]> }
/// Sisi kisi arah gerak di berkas .pet.
const KISI: usize = 75;
impl Potong {
    fn h(&self) -> i32 { (self.px.len() / self.w.max(1)) as i32 }
    /// Warna di titik pecahan (satuan 1/256 titik, dihitung dari pojok potongan); dua warna sekaligus dalam satu angka.
    #[inline(always)]
    fn di(&self, x: i32, y: i32, h: i32) -> (u32, u32) {
        let (ix, iy) = (x >> 8, y >> 8);
        if ix < 0 || iy < 0 || ix + 1 >= self.w as i32 || iy + 1 >= h { return (0, 0) }
        let i = iy as usize * self.w + ix as usize;
        let (a, b) = (&self.px[i..i + 2], &self.px[i + self.w..i + self.w + 2]);
        if a[0] | a[1] | b[0] | b[1] == 0 { return (0, 0) }
        let (tx, ty) = ((x & 255) as u32, (y & 255) as u32);
        let d = (tx * ty) >> 8;
        let (n, o, c) = (256 + d - tx - ty, tx - d, ty - d);
        const M: u32 = 0x00FF_00FF;
        (
            (((a[0] & M) * n + (a[1] & M) * o + (b[0] & M) * c + (b[1] & M) * d) >> 8) & M,
            ((((a[0] >> 8) & M) * n + ((a[1] >> 8) & M) * o + ((b[0] >> 8) & M) * c + ((b[1] >> 8) & M) * d) >> 8) & M,
        )
    }
}
/// Gambar perantara: a digeser maju, b digeser mundur sepanjang arah geraknya, lalu dicampur.
fn racik(a: &Potong, b: &Potong, t: f32, s: usize, isi: &mut [u32]) {
    let (ha, hb) = (a.h(), b.h());
    let (x0, y0) = (a.x.min(b.x).max(0) as usize, a.y.min(b.y).max(0) as usize);
    let (x1, y1) = (((a.x + a.w as i32).max(b.x + b.w as i32).max(0) as usize).min(s), ((a.y + ha).max(b.y + hb).max(0) as usize).min(s));
    let (kisi, titik, ujung) = (KISI as f32 / s as f32, s as f32 / ASLI * 256.0, KISI as f32 - 1.001);
    let (fa, fb, ta, tb) = (-t * titik, (1.0 - t) * titik, 256 - (t * 256.0) as u32, (t * 256.0) as u32);
    const M: u32 = 0x00FF_00FF;
    let mut baris = [[0.0f32; 2]; KISI + 1];
    for y in y0..y1 {
        let gy = ((y as f32 + 0.5) * kisi - 0.5).clamp(0.0, ujung);
        let (jy, ty) = (gy as usize, gy.fract());
        let (m, n) = (&a.arah[jy * KISI..][..KISI], &a.arah[(jy + 1) * KISI..][..KISI]);
        for j in 0..KISI { baris[j] = [m[j][0] + (n[j][0] - m[j][0]) * ty, m[j][1] + (n[j][1] - m[j][1]) * ty] }
        for x in x0..x1 {
            let gx = ((x as f32 + 0.5) * kisi - 0.5).max(0.0).min(ujung);
            let jx = gx as usize;
            let tx = gx - jx as f32;
            let (m, n) = (baris[jx], baris[jx + 1]);
            let (fx, fy) = (m[0] + (n[0] - m[0]) * tx, m[1] + (n[1] - m[1]) * tx);
            let p = a.di(((x as i32 - a.x) << 8) + (fx * fa) as i32, ((y as i32 - a.y) << 8) + (fy * fa) as i32, ha);
            let q = b.di(((x as i32 - b.x) << 8) + (fx * fb) as i32, ((y as i32 - b.y) << 8) + (fy * fb) as i32, hb);
            if p.1 | q.1 | p.0 | q.0 == 0 { continue }
            isi[y * s + x] = (((p.0 * ta + q.0 * tb) >> 8) & M) | ((p.1 * ta + q.1 * tb) & !M);
        }
    }
}

#[link(name = "winmm")]
unsafe extern "system" {
    fn timeBeginPeriod(ms: u32) -> u32;
    fn timeEndPeriod(ms: u32) -> u32;
}
/// Jam Windows dibuat lebih rapat hanya selagi ada yang bergerak cepat.
#[derive(Default)]
struct Rapat(bool);
impl Rapat {
    fn atur(&mut self, mau: bool) {
        if mau != self.0 {
            self.0 = mau;
            unsafe { if mau { timeBeginPeriod(1) } else { timeEndPeriod(1) } };
        }
    }
}
impl Drop for Rapat {
    fn drop(&mut self) { self.atur(false) }
}

struct Kucing {
    id: String,
    arsip: Arsip,
    simpan: HashMap<(Aksi, usize), Potong>,
    h: H,
    dc: H,
    bmp: H,
    lama: H,
    isi: *mut u8,
    sisi: usize,
    // letak telapak kaki di layar
    x: f32, y: f32, vx: f32, vy: f32,
    kiri: bool,
    aksi: Aksi,
    mulai: f64,
    sampai: f64,
    tujuan: f32,
    pijak: Option<(H, Kotak)>,
    jatuh_dari: f32,
    pegang: Option<(f32, f32, bool, f64)>,
    elus: f32,
    lihat: f32,
    jeda_teman: f64,
    terpasang: Option<(Aksi, usize, usize, bool, bool)>,
    /// gambar terakhir dari gerakan sebelumnya, dileburkan sebentar supaya pergantiannya tidak melompat
    pudar: Option<(Vec<u32>, f64)>,
    letak: (i32, i32),
    /// batas bawah yang boleh digambar (kucing besar muncul dari balik taskbar)
    tepi: Option<i32>,
    /// baru dilepas dari tangan: tepi jendela yang sedikit di atas kakinya masih boleh dipijak
    longgar: f32,
}

impl Drop for Kucing {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.lama);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
            DestroyWindow(self.h);
        }
    }
}

impl Kucing {
    fn baru(data: &Path, id: &str, sisi: usize, x: f32, y: f32) -> anyhow::Result<Kucing> {
        let arsip = Arsip::buka(&berkas(data, id))?;
        let (kelas, nama) = (lebar(KELAS), lebar("Ivy Pet"));
        unsafe {
            // berlapis, jendela alat (tidak muncul di taskbar/Alt+Tab), paling atas, tidak merebut fokus
            let h = CreateWindowExW(0x0008_0000 | 0x80 | 0x8 | 0x0800_0000, kelas.as_ptr(), nama.as_ptr(), 0x8000_0000, 0, 0, sisi as i32, sisi as i32, 0, 0, GetModuleHandleW(std::ptr::null()), 0);
            anyhow::ensure!(h != 0, "jendela pet gagal dibuat");
            let k = KepalaBmp { besar: 40, w: sisi as i32, h: -(sisi as i32), lapis: 1, bit: 32, padat: 0, isi: 0, xp: 0, yp: 0, pakai: 0, penting: 0, warna: 0 };
            let (dc, mut isi) = (CreateCompatibleDC(0), std::ptr::null_mut());
            let bmp = CreateDIBSection(dc, &k, 0, &mut isi, 0, 0);
            if bmp == 0 || isi.is_null() {
                DeleteDC(dc);
                DestroyWindow(h);
                anyhow::bail!("memori gambar pet gagal dibuat");
            }
            let lama = SelectObject(dc, bmp);
            Ok(Kucing {
                id: id.into(), arsip, simpan: HashMap::new(), h, dc, bmp, lama, isi, sisi, x, y, vx: 0.0, vy: 0.0, kiri: false, aksi: Jatuh, mulai: 0.0, sampai: 0.0, tujuan: x,
                pijak: None, jatuh_dari: y, pegang: None, elus: 0.0, lihat: 0.0, jeda_teman: 0.0, terpasang: None, pudar: None, letak: (i32::MIN, 0), tepi: None, longgar: 3.0,
            })
        }
    }
    fn ganti(&mut self, a: Aksi, now: f64, lama: f64) {
        if self.aksi != a { self.mulai = now }
        self.aksi = a;
        let (_, n, fps, ulang) = a.data();
        self.sampai = now + if ulang || lama > 0.0 { lama } else { n as f64 / fps };
    }
    fn lepas(&mut self, now: f64) {
        self.pijak = None;
        self.jatuh_dari = self.y;
        self.ganti(Jatuh, now, 99.0);
    }
    fn di_tanah(&self) -> bool {
        !matches!(self.aksi, Angkat | Jatuh | Sapa | Ketuk)
    }
    fn gambar(&mut self, a: Aksi, i: usize) -> Option<&Potong> {
        if self.simpan.len() > 34 { self.simpan.retain(|k, _| k.0 == a) } // cukup gerakan yang sedang dipakai
        if !self.simpan.contains_key(&(a, i)) {
            let (mut img, x, y) = self.arsip.gambar(a, i).ok()?;
            for p in img.pixels_mut() {
                let v = p.0[3] as u32;
                *p = image::Rgba([(p.0[2] as u32 * v / 255) as u8, (p.0[1] as u32 * v / 255) as u8, (p.0[0] as u32 * v / 255) as u8, v as u8]);
            }
            let f = self.sisi as f32 / a.asli();
            let (w, h) = (((img.width() as f32 * f).round() as u32).max(1), ((img.height() as f32 * f).round() as u32).max(1));
            let img = image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle);
            let arah = self.arsip.arah(a, i);
            let (w, h) = (w as usize, h as usize);
            let mut px = vec![0u32; (w + 2) * (h + 2)];
            for (y, b) in img.as_raw().chunks_exact(w * 4).enumerate() {
                for (o, p) in px[(y + 1) * (w + 2) + 1..].iter_mut().zip(b.chunks_exact(4)) { *o = u32::from_le_bytes([p[0], p[1], p[2], p[3]]) }
            }
            self.simpan.insert((a, i), Potong { x: (x as f32 * f).round() as i32 - 1, y: (y as f32 * f).round() as i32 - 1, w: w + 2, px, arah });
        }
        self.simpan.get(&(a, i))
    }
    /// Gambar ke layar hanya kalau gambar atau letaknya berubah.
    fn pasang(&mut self, now: f64) {
        let (mut a, (_, n, fps, ulang)) = (self.aksi, self.aksi.data());
        let mut ke = (now - self.mulai).max(0.0) * fps;
        if !ulang { ke = ke.min((n - 1) as f64) }
        if a == Diam && self.lihat.abs() > 0.12 {
            a = Lihat;
            ke = (4.0 + self.lihat as f64 * 4.0).clamp(0.0, 8.0);
            if self.kiri { ke = 8.0 - ke }
        }
        // gambar jalan dan dorong urutannya mundur: kaki yang terangkat harus mengayun ke depan
        if matches!(a, Jalan | Dorong) { ke = n as f64 - ke % n as f64 }
        let (n, langkah) = (a.data().1, a.racik());
        let k = (ke * langkah as f64 + 1e-6) as usize;
        let (i, sela) = ((k / langkah) % n, k % langkah);
        let (kiri, bayang) = (self.kiri, self.di_tanah());
        let pos = ((self.x - self.sisi as f32 / 2.0).round() as i32, (self.y - self.sisi as f32 * LANTAI).round() as i32);
        let s = self.sisi;
        if matches!(a, Angkat | Jatuh | Mendarat) {
            self.pudar = None; // gerakan mendadak: langsung ganti
        } else if self.terpasang.is_some_and(|t| t.0 != a || t.3 != kiri) {
            self.pudar = Some((unsafe { std::slice::from_raw_parts(self.isi as *const u32, s * s) }.to_vec(), now));
        }
        let baru = self.pudar.is_some() || self.terpasang != Some((a, i, sela, kiri, bayang));
        if !baru && pos == self.letak { return }
        if baru {
            let isi = unsafe { std::slice::from_raw_parts_mut(self.isi as *mut u32, s * s) };
            let j = (i + 1) % n;
            if self.gambar(a, i).is_none() || (sela > 0 && self.gambar(a, j).is_none()) { return }
            let g = &self.simpan[&(a, i)];
            isi.fill(0);
            if sela > 0 && !g.arah.is_empty() {
                racik(g, &self.simpan[&(a, j)], sela as f32 / langkah as f32, s, isi);
            } else {
                for (b, baris) in g.px.chunks_exact(g.w).enumerate() {
                    let y = g.y + b as i32;
                    if y < 0 || y >= s as i32 { continue }
                    let (dari, sampai) = ((-g.x).max(0) as usize, g.w.min((s as i32 - g.x).max(0) as usize));
                    if dari < sampai { isi[(y as usize * s) + (g.x + dari as i32) as usize..][..sampai - dari].copy_from_slice(&baris[dari..sampai]) }
                }
            }
            if kiri { for b in isi.chunks_exact_mut(s) { b.reverse() } }
            if bayang {
                let (cx, cy, rx, ry) = (s as f32 * 0.5, s as f32 * (LANTAI + 0.012), s as f32 * 0.31, s as f32 * 0.035);
                for y in (cy - ry) as usize..((cy + ry) as usize + 1).min(s) {
                    for x in (cx - rx) as usize..((cx + rx) as usize + 1).min(s) {
                        let d = ((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2);
                        let o = y * s + x;
                        // di belakang kucingnya: hanya mengisi yang masih tembus
                        if d < 1.0 { isi[o] += ((85.0 * (1.0 - d)) as u32 * (255 - (isi[o] >> 24)) / 255) << 24 }
                    }
                }
            }
            if let Some((lama, sejak)) = &self.pudar {
                let t = (((now - sejak) / 0.14) as f32).clamp(0.0, 1.0);
                let b = (t * t * (3.0 - 2.0 * t) * 256.0) as u32;
                for (p, q) in isi.iter_mut().zip(lama) { 
                    if *p | *q == 0 { continue }
                    const M: u32 = 0x00FF_00FF;
                    *p = ((((*p & M) * b + (*q & M) * (256 - b)) >> 8) & M) | ((((*p >> 8) & M) * b + ((*q >> 8) & M) * (256 - b)) & !M);
                }
                if t >= 1.0 { self.pudar = None }
            }
        }
        let (di, besar, nol) = (Titik { x: pos.0, y: pos.1 }, Titik { x: s as i32, y: self.tepi.map_or(s as i32, |t| (t - pos.1).clamp(1, s as i32)) }, Titik::default());
        let c = Campur { op: 0, tanda: 0, alfa: 255, format: 1 };
        unsafe { UpdateLayeredWindow(self.h, 0, &di, &besar, self.dc, &nol, 0, &c, 2) };
        self.terpasang = Some((a, i, sela, kiri, bayang));
        self.letak = pos;
    }
}

struct Acak(u64);
impl Acak {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn antara(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}

/// Kegiatan berikutnya, sesuai sifat kucingnya.
fn pilih(k: &mut Kucing, r: &mut Acak, now: f64, batas: (f32, f32)) {
    // peluang tidur, lari, dan bertingkah; sisanya jalan-jalan
    let (tidur, lari, tingkah) = match k.id.as_str() {
        "abu" => (0.22, 0.02, 0.3),
        "oren" => (0.05, 0.16, 0.4),
        "sakura" => (0.05, 0.08, 0.48),
        _ => (0.08, 0.06, 0.4),
    };
    // sehabis bergerak selalu berhenti dulu, supaya tidak pecicilan
    if k.aksi != Diam || r.f() < 0.22 {
        return k.ganti(Diam, now, r.antara(2.5, 7.0) as f64);
    }
    let u = r.f();
    if u < tidur {
        k.ganti(Tidur, now, r.antara(20.0, 70.0) as f64)
    } else if u < tidur + tingkah {
        let pilihan: &[(Aksi, f32, f32)] = match k.id.as_str() {
            "abu" => &[(Malas, 10.0, 25.0), (Cair, 6.0, 12.0), (Nguap, 0.0, 0.0), (Regang, 0.0, 0.0), (Duduk, 8.0, 20.0), (Jilat, 4.0, 7.0), (Pesawat, 4.0, 7.0), (Makan, 6.0, 10.0)],
            "oren" => &[(Intai, 1.6, 2.6), (Putar, 1.5, 2.3), (Joget, 3.0, 5.0), (Makan, 6.0, 10.0), (Garuk, 2.0, 3.5), (Gelinding, 1.9, 2.8), (Pesawat, 3.0, 6.0), (Bersin, 0.0, 0.0), (Duduk, 6.0, 14.0)],
            "sakura" => &[(Senang, 1.4, 2.4), (Joget, 3.0, 6.0), (Pantul, 1.5, 3.0), (Gelinding, 1.9, 2.8), (Melet, 3.0, 5.0), (Putar, 1.5, 2.3), (Bingung, 3.0, 5.0), (Jilat, 4.0, 7.0)],
            "belacan" => &[(Intai, 1.6, 2.6), (Melet, 3.0, 5.0), (Pesawat, 4.0, 7.0), (Jilat, 4.0, 7.0), (Duduk, 6.0, 14.0), (Garuk, 2.0, 3.5), (Joget, 3.0, 5.0), (Makan, 6.0, 10.0)],
            "keju" => &[(Makan, 7.0, 12.0), (Makan, 7.0, 12.0), (Melet, 3.0, 5.0), (Jilat, 4.0, 7.0), (Duduk, 8.0, 18.0), (Gelinding, 1.9, 2.8), (Pantul, 1.5, 3.0), (Nguap, 0.0, 0.0)],
            "moka" => &[(Malas, 10.0, 22.0), (Cair, 5.0, 10.0), (Nguap, 0.0, 0.0), (Regang, 0.0, 0.0), (Garuk, 2.0, 3.5), (Pesawat, 4.0, 7.0), (Joget, 3.0, 5.0), (Duduk, 8.0, 18.0)],
            "arang" => &[(Intai, 1.6, 2.6), (Bingung, 3.0, 5.0), (Duduk, 8.0, 18.0), (Bersin, 0.0, 0.0), (Jilat, 4.0, 7.0), (Garuk, 2.0, 3.5), (Regang, 0.0, 0.0), (Pesawat, 3.0, 6.0)],
            _ => &[(Duduk, 8.0, 18.0), (Malas, 8.0, 18.0), (Jilat, 4.0, 7.0), (Nguap, 0.0, 0.0), (Regang, 0.0, 0.0), (Bingung, 3.0, 5.0), (Cair, 5.0, 9.0), (Melet, 3.0, 5.0), (Makan, 6.0, 10.0)],
        };
        let &(a, x, y) = &pilihan[(r.f() * pilihan.len() as f32) as usize % pilihan.len()];
        k.ganti(a, now, r.antara(x, y) as f64);
        if a == Gelinding { k.kiri = k.x > (batas.0 + batas.1) / 2.0 }
    } else {
        let jauh = r.antara(0.6, 3.2) * k.sisi as f32 * if r.f() < 0.5 { -1.0 } else { 1.0 };
        jalan_ke(k, now, (k.x + jauh).clamp(batas.0, batas.1), u < tidur + tingkah + lari);
    }
}
fn jalan_ke(k: &mut Kucing, now: f64, ke: f32, lari: bool) {
    if (ke - k.x).abs() < k.sisi as f32 * 0.2 { return k.ganti(Diam, now, 3.0) }
    k.tujuan = ke;
    k.kiri = ke < k.x;
    k.ganti(if lari { Lari } else { Jalan }, now, 30.0);
}
/// Ruang gerak di pijakannya sekarang.
fn batas(k: &Kucing) -> (f32, f32) {
    let s = k.sisi as f32;
    let (_, kerja) = layar(k.x, k.y - s * 0.3);
    let (mut a, mut b) = (kerja.l as f32 + s * 0.34, kerja.r as f32 - s * 0.34);
    if let Some((_, r)) = &k.pijak {
        a = a.max(r.l as f32 + s * 0.2);
        b = b.min(r.r as f32 - s * 0.2);
    }
    if a > b { (k.x, k.x) } else { (a, b) }
}

fn menu(k: &Kucing, nama: &str, p: Titik) -> usize {
    unsafe {
        let (m, main) = (CreatePopupMenu(), CreatePopupMenu());
        for (i, (t, ..)) in TRIK.iter().enumerate() {
            AppendMenuW(main, 0, 100 + i, lebar(t).as_ptr());
        }
        AppendMenuW(m, 0x2, 99, lebar(nama).as_ptr());
        AppendMenuW(m, 0x800, 0, std::ptr::null());
        AppendMenuW(m, 0x10, main as usize, lebar("Ajak main").as_ptr());
        let sembunyi = format!("Sembunyikan {nama}");
        for (i, t) in ["Coba sapaan besar", "Suruh tidur", "Panggil semua ke sini", "", sembunyi.as_str(), "Sembunyikan semua"].iter().enumerate() {
            let w = lebar(t);
            AppendMenuW(m, if t.is_empty() { 0x800 } else { 0 }, i + 1, w.as_ptr());
        }
        SetForegroundWindow(k.h);
        let r = TrackPopupMenu(m, 0x100 | 0x2, p.x, p.y, 0, k.h, std::ptr::null());
        DestroyMenu(m);
        r.max(0) as usize
    }
}

/// Kucing besar yang muncul dari balik taskbar saat layar didiamkan.
struct Sapaan { k: Kucing, dasar: f32, naik: f32, sampai: f64, pergi: bool, tampil: bool }

fn utas(pesan: &Mutex<Pesan>, data: &Path, kabar: &dyn Fn() -> Kabar, ctx: &eframe::egui::Context) {
    let nama = lebar(KELAS);
    unsafe {
        let k = Kelas { style: 0, proc: terima, ce: 0, we: 0, inst: GetModuleHandleW(std::ptr::null()), ikon: 0, kursor: LoadCursorW(0, 32649), latar: 0, menu: std::ptr::null(), nama: nama.as_ptr() };
        RegisterClassW(&k); // sudah terdaftar dari sebelumnya = tidak apa-apa
    }
    let awal = Instant::now();
    let mut r = Acak(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64) | 1);
    let mut semua: Vec<Kucing> = Vec::new();
    let mut gagal: Vec<String> = Vec::new();
    let (mut lalu, mut kursor_lalu, mut kursor_gerak) = (0.0f64, Titik::default(), 0.0f64);
    let (mut cek, mut sembunyi, mut kabar_lalu, mut panggil_lalu, mut jeda) = (0.0f64, false, kabar(), pesan.lock().unwrap().panggil, 0u32);
    let mut besar: Option<Sapaan> = None;
    let (uji, mut uji_ke) = (std::env::var("IVY_PET_UJI").ok().and_then(|d| d.parse::<f64>().ok()), 0usize);
    let (mut giliran, mut sapa_lagi, mut paksa) = (0usize, 0.0f64, false);
    let mut rapat = Rapat::default();
    loop {
        unsafe {
            MsgWaitForMultipleObjects(0, std::ptr::null(), 0, jeda, 0x04FF);
            let mut m: Msg = std::mem::zeroed();
            while PeekMessageW(&mut m, 0, 0, 0, 1) != 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        let now = awal.elapsed().as_secs_f64();
        let dt = (now - lalu).min(0.05) as f32;
        lalu = now;
        let mut kursor = Titik::default();
        unsafe { GetCursorPos(&mut kursor) };
        let geser_kursor = ((kursor.x - kursor_lalu.x) as f32).hypot((kursor.y - kursor_lalu.y) as f32);
        if geser_kursor > 2.0 { kursor_gerak = now }
        let v_kursor = ((kursor.x - kursor_lalu.x) as f32 / dt.max(0.004), (kursor.y - kursor_lalu.y) as f32 / dt.max(0.004));
        kursor_lalu = kursor;

        // ---- setelan dari Ivy
        let skala = unsafe { GetDpiForSystem() }.max(96) as f32 / 96.0;
        let (mau, sisi, panggil, sapa) = {
            let p = pesan.lock().unwrap();
            (p.hewan.clone(), (UKURAN[p.ukuran.min(2)] * skala).round() as usize, p.panggil, DIAM[p.sapa.min(3)])
        };
        if mau.is_empty() { return }
        gagal.retain(|g| mau.contains(g));
        semua.retain(|k| k.sisi == sisi && mau.contains(&k.id));
        for id in &mau {
            if !semua.iter().any(|k| k.id == *id) && !gagal.contains(id) {
                let (_, kerja) = layar(0.0, 0.0);
                let x = r.antara(kerja.l as f32 + (kerja.r - kerja.l) as f32 * 0.45, kerja.r as f32 - sisi as f32);
                match Kucing::baru(data, id, sisi, x, kerja.b as f32 - sisi as f32 * 1.6) {
                    Ok(mut k) => {
                        k.ganti(Jatuh, now, 99.0);
                        k.jeda_teman = now + 5.0;
                        k.pasang(now);
                        unsafe { ShowWindow(k.h, 4) };
                        semua.push(k);
                    }
                    Err(e) => {
                        crate::lapor::catat(format!("Pet {id}: {e:#}"));
                        gagal.push(id.clone());
                    }
                }
            }
        }

        // ---- sekali per setengah detik: jendela yang menutupi, layar penuh, kabar antrian
        let berkala = now > cek;
        if berkala {
            cek = now + 0.5;
            let penuh = layar_penuh();
            if penuh != sembunyi {
                sembunyi = penuh;
                for k in &semua { unsafe { ShowWindow(k.h, if penuh { 0 } else { 4 }) }; }
            }
            let k = kabar();
            if k != kabar_lalu {
                kabar_lalu = k;
                for p in semua.iter_mut().filter(|p| p.di_tanah()) {
                    match k {
                        Kabar::Beres => p.ganti(if r.f() < 0.5 { Senang } else { Joget }, now, 4.0),
                        Kabar::Masalah => p.ganti(Kaget, now, 0.0),
                        Kabar::Tidak => {}
                    }
                }
            }
        }
        if sembunyi {
            besar = None;
            rapat.atur(false);
            KLIK.with(|k| k.borrow_mut().clear());
            jeda = 500;
            continue;
        }
        let jendela = if berkala || semua.iter().any(|k| k.aksi == Jatuh) { semua_jendela() } else { Vec::new() };
        let mut panggil_semua = panggil != panggil_lalu;
        panggil_lalu = panggil;

        let mut coba_sapa = false;
        // IVY_PET_UJI=detik: peragakan semua tingkah bergantian, sapaan besar di akhir (untuk pengecekan)
        if let Some(d) = uji {
            let ke = (now / d) as usize;
            if ke != uji_ke {
                uji_ke = ke;
                match TRIK.get(ke.wrapping_sub(1)) {
                    Some(&(_, a, _)) => for k in semua.iter_mut().filter(|k| k.di_tanah()) { k.ganti(a, now, d) },
                    None => coba_sapa = ke == TRIK.len() + 1,
                }
            }
        }
        // ---- klik
        for (h, m) in KLIK.with(|k| std::mem::take(&mut *k.borrow_mut())) {
            let Some(k) = semua.iter_mut().find(|k| k.h == h) else { continue };
            if m == 0x0201 {
                unsafe { SetCapture(h) };
                k.pegang = Some((kursor.x as f32, kursor.y as f32, false, now));
            } else {
                let nama = pesan.lock().unwrap().nama.iter().find(|n| n.0 == k.id).map_or(String::new(), |n| n.1.replace('&', "&&"));
                match menu(k, &nama, kursor) {
                    1 => coba_sapa = true,
                    n if n >= 100 && k.di_tanah() => {
                        let (_, a, lama) = TRIK[(n - 100).min(TRIK.len() - 1)];
                        k.ganti(a, now, lama);
                    }
                    2 if k.di_tanah() => k.ganti(Tidur, now, 120.0),
                    3 => panggil_semua = true,
                    n @ (5 | 6) => {
                        pesan.lock().unwrap().pulang.push(if n == 5 { k.id.clone() } else { String::new() });
                        ctx.request_repaint();
                        unsafe { ShowWindow(k.h, 0) };
                    }
                    _ => {}
                }
                lalu = awal.elapsed().as_secs_f64();
            }
        }
        if panggil_semua {
            for (i, k) in semua.iter_mut().enumerate().filter(|(_, k)| k.di_tanah()) {
                let (a, b) = batas(k);
                jalan_ke(k, now, (kursor.x as f32 + (i as f32 - 1.0) * k.sisi as f32 * 0.6).clamp(a, b), true);
            }
        }

        // ---- tiap kucing
        let mut cepat = 130u32;
        for k in semua.iter_mut() {
            let s = k.sisi as f32;
            let kecepatan = s * match k.aksi { Lari => 1.25, Dorong => 0.3, Gelinding => 0.85, _ => 0.36 }
                // berangkat dan berhenti pelan-pelan, tidak mendadak
                * if matches!(k.aksi, Jalan | Lari) { (((now - k.mulai) / 0.35) as f32).min((k.tujuan - k.x).abs() / (s * 0.12)).clamp(0.25, 1.0) } else { 1.0 };
            // dipegang
            if let Some((px, py, angkat, sejak)) = k.pegang {
                let turun = unsafe { GetAsyncKeyState(1) } as u16 & 0x8000 != 0;
                if !turun {
                    unsafe { ReleaseCapture() };
                    k.pegang = None;
                    if angkat {
                        (k.vx, k.vy) = (k.vx.clamp(-1400.0 * skala, 1400.0 * skala), 0.0);
                        k.lepas(now);
                        k.longgar = s * 0.42;
                    } else if now - sejak < 0.6 {
                        let u = r.f();
                        if k.aksi == Tidur || (k.id == "arang" && u < 0.6) || u < 0.15 { k.ganti(Kaget, now, 0.0) }
                        else if u < 0.4 { k.ganti(Senang, now, 1.5) }
                        else if u < 0.6 { k.ganti(Pantul, now, 1.5) }
                        else if u < 0.75 { k.ganti(Pesawat, now, 3.0) }
                        else if u < 0.9 { k.ganti(Melet, now, 3.0) }
                        else { k.ganti(Putar, now, 1.5) }
                    }
                } else if angkat || (kursor.x as f32 - px).hypot(kursor.y as f32 - py) > 6.0 * skala {
                    if !angkat { k.ganti(Angkat, now, 999.0) }
                    k.pegang = Some((px, py, true, sejak));
                    k.pijak = None;
                    let f = 1.0 - (-dt * 22.0).exp();
                    k.x += (kursor.x as f32 - k.x) * f;
                    k.y += (kursor.y as f32 + s * 0.6 - k.y) * f;
                    k.vx += (v_kursor.0 * 0.6 - k.vx) * (1.0 - (-dt * 10.0).exp());
                }
                cepat = cepat.min(10);
                k.pasang(now);
                continue;
            }
            if k.aksi == Jatuh {
                let y0 = k.y;
                k.vy = (k.vy + 3000.0 * skala * dt).min(2600.0 * skala);
                k.x += k.vx * dt;
                k.vx *= (-dt * 1.2).exp();
                k.y += k.vy * dt;
                let (monitor, kerja) = layar(k.x, y0 - s * 0.3);
                let (a, b) = (monitor.l as f32 + s * 0.34, monitor.r as f32 - s * 0.34);
                if k.x < a || k.x > b { k.x = k.x.clamp(a, b); k.vx *= -0.4 }
                let (x, mut lantai, mut alas) = (k.x as i32, kerja.b as f32, None);
                for (h, q, boleh) in &jendela {
                    let t = q.t as f32;
                    if *boleh && x > q.l + 10 && x < q.r - 10 && t >= y0 - k.longgar && t < lantai && t > kerja.t as f32 + s * 0.4 && terlihat(&jendela, *h, x, q.t) {
                        lantai = t;
                        alas = Some((*h, *q));
                    }
                }
                k.longgar = 3.0;
                if k.y >= lantai {
                    k.y = lantai;
                    k.pijak = alas;
                    let tinggi = lantai - k.jatuh_dari;
                    (k.vx, k.vy) = (0.0, 0.0);
                    if tinggi > 620.0 * skala && r.f() < 0.6 { k.ganti(Pingsan, now, 3.2) } else { k.ganti(Mendarat, now, 0.0) }
                }
                cepat = cepat.min(10);
                k.pasang(now);
                continue;
            }
            // pijakan: ikut jendelanya, atau jatuh kalau jendelanya hilang
            match k.pijak {
                Some((h, q)) => match kotak_jendela(h) {
                    Some(b) if unsafe { IsZoomed(h) } == 0 && !(berkala && !terlihat(&jendela, h, k.x as i32, b.t)) => {
                        if b != q {
                            k.x += (b.l - q.l) as f32;
                            k.tujuan += (b.l - q.l) as f32;
                            k.y = b.t as f32;
                            k.pijak = Some((h, b));
                            k.jeda_teman = k.jeda_teman.max(now + 0.5);
                            cepat = cepat.min(10);
                            if k.x > b.r as f32 || k.x < b.l as f32 { k.lepas(now) }
                        } else if unsafe { GetAsyncKeyState(1) } as u16 & 0x8000 != 0 {
                            cepat = cepat.min(16); // mungkin jendelanya mulai digeser
                        }
                    }
                    _ => k.lepas(now),
                },
                None => {
                    let lantai = layar(k.x, k.y - s * 0.3).1.b as f32;
                    if k.y < lantai - 3.0 { k.lepas(now) } else { k.y = lantai }
                }
            }
            if k.aksi == Jatuh { continue }
            // dielus: mouse digosok di badannya tanpa klik
            let (dx, dy) = ((kursor.x as f32 - k.x) / s, (kursor.y as f32 - (k.y - s * 0.3)) / s);
            let kena = (dx / 0.3).powi(2) + (dy / 0.33).powi(2) < 1.0;
            k.elus = (k.elus - dt * s * 0.5 + if kena { geser_kursor } else { 0.0 }).clamp(0.0, s * 2.2);
            if k.elus > s * 1.1 && !matches!(k.aksi, Elus | Pingsan | Mendarat | Kaget) { k.ganti(Elus, now, 99.0) }
            if k.aksi == Elus && k.elus < s * 0.2 { k.ganti(Diam, now, 4.0) }
            // melirik mouse yang bergerak di dekatnya
            let dekat = dx.hypot(dy) < 2.6;
            let mau = if k.aksi == Diam && dekat && now - kursor_gerak < 2.0 { (dx / 1.2).clamp(-1.0, 1.0) } else { 0.0 };
            k.lihat += (mau - k.lihat) * (1.0 - (-dt * 9.0).exp());
            if k.pudar.is_some() || (k.aksi == Diam && (k.lihat - mau).abs() > 0.02) { cepat = cepat.min(16) }
            match k.aksi {
                Gelinding => {
                    let (a, b) = batas(k);
                    k.x = (k.x + if k.kiri { -kecepatan } else { kecepatan } * dt).clamp(a, b.max(a));
                    cepat = cepat.min(16);
                }
                Jalan | Lari | Dorong => {
                    let arah = if k.kiri { -1.0 } else { 1.0 };
                    let (a, b) = batas(k);
                    k.x += arah * kecepatan * dt;
                    if (k.tujuan - k.x) * arah <= 0.0 || k.x < a - 1.0 || k.x > b + 1.0 {
                        k.x = k.x.clamp(a, b.max(a));
                        k.ganti(Diam, now, r.antara(2.0, 7.0) as f64);
                    }
                    cepat = cepat.min(16);
                }
                a => cepat = cepat.min(a.sisa(now - k.mulai).max(8)),
            }
            if now > k.sampai {
                match k.aksi {
                    Pingsan => k.ganti(Kaget, now, 0.0),
                    Intai => {
                        // selesai mengincar: menyergap
                        let ((a, b), jauh) = (batas(k), s * r.antara(1.2, 2.4));
                        let ke = (k.x + if k.kiri { -jauh } else { jauh }).clamp(a, b);
                        jalan_ke(k, now, ke, true);
                    }
                    Tidur if r.f() < 0.7 => k.ganti(if r.f() < 0.5 { Regang } else { Nguap }, now, 0.0),
                    _ => { let b = batas(k); pilih(k, &mut r, now, b) }
                }
            }
            k.pasang(now);
        }
        // ---- layar didiamkan: satu kucing muncul besar dan melambai, hilang begitu mouse atau keyboard disentuh
        if berkala || besar.is_some() || coba_sapa {
            let diam = lama_diam();
            if besar.is_none() && !semua.is_empty() && (coba_sapa || (diam > sapa && now > sapa_lagi)) {
                giliran += 1;
                let id = semua[giliran % semua.len()].id.clone();
                let l = layar(kursor.x as f32, kursor.y as f32).1;
                let s = ((l.b - l.t) as f32 * 0.62).min(760.0 * skala) as usize;
                if let Ok(mut k) = Kucing::baru(data, &id, s, l.l as f32 + (l.r - l.l) as f32 * r.antara(0.3, 0.72), 0.0) {
                    k.ganti(Sapa, now, 5.0);
                    k.tepi = Some(l.b);
                    for k in semua.iter().filter(|k| k.id == id) { unsafe { ShowWindow(k.h, 0) }; }
                    besar = Some(Sapaan { k, dasar: l.b as f32, naik: 0.0, sampai: now + 40.0, pergi: false, tampil: false });
                    paksa = coba_sapa;
                }
            }
            if let Some(b) = &mut besar {
                // dicoba dari menu: tampil sebentar walau mouse masih bergerak
                if now > b.sampai || (!paksa && (diam < 0.6 || now - kursor_gerak < 0.3)) || (paksa && now > b.sampai - 31.0) { b.pergi = true }
                b.naik = (b.naik + dt * if b.pergi { -4.5 } else { 1.5 }).clamp(0.0, 1.0);
                let t = 1.0 - (1.0 - b.naik).powi(3);
                if now > b.k.sampai { let a = if b.k.aksi == Sapa { Ketuk } else { Sapa }; b.k.ganti(a, now, if a == Sapa { 5.2 } else { 2.9 }) }
                // telapak kakinya tepat di tepi atas taskbar saat sudah naik penuh
                let s = b.k.sisi as f32;
                b.k.y = b.dasar + s * LANTAI - s * 0.97 * t;
                b.k.pasang(now);
                if !b.tampil { b.tampil = true; unsafe { ShowWindow(b.k.h, 4) }; }
                cepat = cepat.min(if b.naik < 1.0 { 16 } else { 30 });
                if b.pergi && b.naik <= 0.0 {
                    for k in semua.iter().filter(|k| k.id == b.k.id) { unsafe { ShowWindow(k.h, 4) }; }
                    besar = None;
                    sapa_lagi = now + 75.0;
                }
            }
        }

        // ---- ketemu teman
        for i in 0..semua.len() {
            for j in 0..semua.len() {
                if i == j { continue }
                let (a, b) = (&semua[i], &semua[j]);
                let s = a.sisi as f32;
                let d = b.x - a.x;
                if !a.di_tanah() || !b.di_tanah() || (a.y - b.y).abs() > 4.0 || d.abs() > s * 0.66 || now < a.jeda_teman || now < b.jeda_teman { continue }
                let menuju = matches!(a.aksi, Jalan | Lari) && a.kiri == (d < 0.0);
                if !menuju && (d.abs() > s * 0.42 || a.aksi != Diam) { continue }
                let iseng = a.id == "belacan" || a.id == "oren";
                let (kiri, u) = (d < 0.0, r.f());
                let lari = a.aksi == Lari;
                let bt = batas(&semua[j]);
                let ba = batas(&semua[i]);
                let arah = if kiri { -1.0f32 } else { 1.0 };
                for t in [i, j] { semua[t].jeda_teman = now + r.antara(7.0, 16.0) as f64 }
                if !menuju {
                    // terlalu berhimpit: satu menyingkir
                    let ke = (semua[i].x - arah * s * 0.9).clamp(ba.0, ba.1);
                    jalan_ke(&mut semua[i], now, ke, false);
                } else if semua[j].aksi == Tidur && !iseng {
                    semua[i].ganti(Tidur, now, 45.0); // ikut tidur di sebelahnya
                } else if lari {
                    semua[j].ganti(Kaget, now, 0.0);
                    semua[i].ganti(Kaget, now, 0.0);
                } else if u < if iseng { 0.75 } else { 0.35 } {
                    let jauh = s * r.antara(0.5, 1.0);
                    let ke = (semua[j].x + arah * jauh).clamp(bt.0, bt.1);
                    semua[i].kiri = kiri;
                    semua[i].tujuan = ke - arah * s * 0.6;
                    semua[i].ganti(Dorong, now, 5.0);
                    semua[j].kiri = kiri;
                    semua[j].tujuan = ke;
                    semua[j].ganti(Dorong, now, 5.0);
                } else {
                    semua[i].kiri = kiri;
                    for t in [i, j] { semua[t].ganti(Senang, now, 2.2) }
                }
            }
        }
        if berkala && (now * 2.0) as u64 % 4 == 0 {
            for k in &semua { unsafe { SetWindowPos(k.h, -1, 0, 0, 0, 0, 0x1 | 0x2 | 0x10) }; }
        }
        rapat.atur(cepat <= 20);
        jeda = cepat.max(8);
    }
}

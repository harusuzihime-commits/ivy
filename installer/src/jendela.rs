//! Jendela kecil berisi bilah progres selama Ivy dipasang. Win32 langsung, tanpa pustaka tambahan.
//! Pekerjaan jalan di utas lain; kalau jendela gagal dibuat, pemasangan tetap berjalan seperti biasa.
#![allow(non_snake_case)]

use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

type H = *mut c_void;

#[repr(C)]
struct Wndclass {
    style: u32,
    wndproc: unsafe extern "system" fn(H, u32, usize, isize) -> isize,
    ekstra: [i32; 2],
    instance: H,
    icon: H,
    cursor: H,
    latar: H,
    menu: *const u16,
    nama: *const u16,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    l: i32,
    t: i32,
    r: i32,
    b: i32,
}
#[repr(C)]
struct Paint {
    hdc: H,
    hapus: i32,
    rc: Rect,
    a: i32,
    b: i32,
    c: [u8; 32],
}
#[repr(C)]
struct Msg {
    hwnd: H,
    pesan: u32,
    w: usize,
    l: isize,
    waktu: u32,
    x: i32,
    y: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(c: *const Wndclass) -> u16;
    fn CreateWindowExW(ex: u32, kelas: *const u16, judul: *const u16, gaya: u32, x: i32, y: i32, w: i32, h: i32, induk: H, menu: H, inst: H, p: *const c_void) -> H;
    fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    fn DestroyWindow(h: H) -> i32;
    fn PostQuitMessage(kode: i32);
    fn GetMessageW(m: *mut Msg, h: H, a: u32, b: u32) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn SetTimer(h: H, id: usize, ms: u32, f: *const c_void) -> usize;
    fn InvalidateRect(h: H, r: *const Rect, hapus: i32) -> i32;
    fn BeginPaint(h: H, p: *mut Paint) -> H;
    fn EndPaint(h: H, p: *const Paint) -> i32;
    fn GetClientRect(h: H, r: *mut Rect) -> i32;
    fn FillRect(dc: H, r: *const Rect, kuas: H) -> i32;
    fn DrawTextW(dc: H, t: *const u16, n: i32, r: *mut Rect, f: u32) -> i32;
    fn GetSystemMetrics(i: i32) -> i32;
    fn LoadCursorW(inst: H, nama: *const u16) -> H;
    fn SetProcessDPIAware() -> i32;
    fn GetDC(h: H) -> H;
    fn ReleaseDC(h: H, dc: H) -> i32;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateSolidBrush(w: u32) -> H;
    fn CreateFontW(h: i32, w: i32, e: i32, o: i32, tebal: i32, i: u32, u: u32, s: u32, cs: u32, op: u32, cp: u32, q: u32, pf: u32, nama: *const u16) -> H;
    fn SelectObject(dc: H, o: H) -> H;
    fn DeleteObject(o: H) -> i32;
    fn SetTextColor(dc: H, w: u32) -> u32;
    fn SetBkMode(dc: H, m: i32) -> i32;
    fn CreateCompatibleDC(dc: H) -> H;
    fn CreateCompatibleBitmap(dc: H, w: i32, h: i32) -> H;
    fn BitBlt(ke: H, x: i32, y: i32, w: i32, h: i32, dari: H, a: i32, b: i32, op: u32) -> i32;
    fn DeleteDC(dc: H) -> i32;
    fn GetDeviceCaps(dc: H, i: i32) -> i32;
}

/// Kemajuan dalam per seribu.
static MAJU: AtomicU32 = AtomicU32::new(0);
static USAI: AtomicBool = AtomicBool::new(false);
static JUDUL: Mutex<String> = Mutex::new(String::new());
static KET: Mutex<String> = Mutex::new(String::new());
static DPI: AtomicU32 = AtomicU32::new(96);

pub fn maju(f: f32) {
    MAJU.store((f.clamp(0.0, 1.0) * 1000.0) as u32, Relaxed);
}

pub fn ket(t: &str) {
    let mut k = KET.lock().unwrap_or_else(|e| e.into_inner());
    if *k != t {
        *k = t.to_string();
    }
}

fn lebar(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}

/// Ukuran mengikuti skala layar.
fn px(v: i32) -> i32 {
    v * DPI.load(Relaxed) as i32 / 96
}

const TINTA: u32 = 0x0A0A0A; // urutan BGR
const KERTAS: u32 = 0xFFFFFF;
const STABILO: u32 = 0x1EFFD4;
const REDUP: u32 = 0x555555;

unsafe fn kotak(dc: H, r: Rect, w: u32) {
    unsafe {
        let k = CreateSolidBrush(w);
        FillRect(dc, &r, k);
        DeleteObject(k);
    }
}

unsafe fn tulis(dc: H, t: &str, mut r: Rect, ukuran: i32, tebal: i32, w: u32, gaya: u32) {
    unsafe {
        let f = CreateFontW(-px(ukuran), 0, 0, 0, tebal, 0, 0, 0, 1, 0, 0, 5, 0, lebar("Segoe UI").as_ptr());
        let lama = SelectObject(dc, f);
        SetBkMode(dc, 1);
        SetTextColor(dc, w);
        // satu baris, tengah tegak, dipotong "..." kalau kepanjangan
        DrawTextW(dc, lebar(t).as_ptr(), -1, &mut r, 0x20 | 0x4 | 0x8000 | 0x800 | gaya);
        SelectObject(dc, lama);
        DeleteObject(f);
    }
}

unsafe fn lukis(dc: H, l: i32, t: i32) {
    unsafe {
        let f = MAJU.load(Relaxed) as i32;
        kotak(dc, Rect { l: 0, t: 0, r: l, b: t }, TINTA);
        let b = px(3);
        kotak(dc, Rect { l: b, t: b, r: l - b, b: t - b }, KERTAS);
        let (kiri, kanan) = (px(24), l - px(24));
        let judul = JUDUL.lock().unwrap_or_else(|e| e.into_inner()).clone();
        tulis(dc, &judul, Rect { l: kiri, t: px(18), r: kanan - px(60), b: px(46) }, 19, 800, TINTA, 0);
        tulis(dc, &format!("{}%", f / 10), Rect { l: kanan - px(60), t: px(18), r: kanan, b: px(46) }, 19, 800, TINTA, 0x2);
        let r = Rect { l: kiri, t: px(58), r: kanan, b: px(82) };
        kotak(dc, r, TINTA);
        let d = Rect { l: r.l + px(2), t: r.t + px(2), r: r.r - px(2), b: r.b - px(2) };
        kotak(dc, d, 0xE6E9E9);
        kotak(dc, Rect { r: d.l + (d.r - d.l) * f / 1000, ..d }, STABILO);
        let k = KET.lock().unwrap_or_else(|e| e.into_inner()).clone();
        tulis(dc, &k, Rect { l: kiri, t: px(92), r: kanan, b: px(114) }, 13, 400, REDUP, 0);
    }
}

unsafe extern "system" fn proses(h: H, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        match m {
            // jam: gambar ulang, dan tutup kalau pekerjaan selesai
            0x113 => {
                if USAI.load(Relaxed) {
                    DestroyWindow(h);
                } else {
                    InvalidateRect(h, null(), 0);
                }
                0
            }
            0xF => {
                let mut p: Paint = std::mem::zeroed();
                let dc = BeginPaint(h, &mut p);
                let mut r = Rect::default();
                GetClientRect(h, &mut r);
                let m = CreateCompatibleDC(dc);
                let g = CreateCompatibleBitmap(dc, r.r, r.b);
                let lama = SelectObject(m, g);
                lukis(m, r.r, r.b);
                BitBlt(dc, 0, 0, r.r, r.b, m, 0, 0, 0x00CC_0020);
                SelectObject(m, lama);
                DeleteObject(g);
                DeleteDC(m);
                EndPaint(h, &p);
                0
            }
            0x14 => 1,
            // Alt+F4 tidak boleh memutus pemasangan di tengah jalan
            0x10 => 0,
            // bisa digeser dari mana saja
            0x84 => 2,
            2 => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}

/// Jalankan `kerja` sambil menampilkan bilah progres; kembali setelah `kerja` selesai.
pub fn sambil<T: Send + 'static>(judul: &str, kerja: impl FnOnce() -> T + Send + 'static) -> std::thread::Result<T> {
    *JUDUL.lock().unwrap_or_else(|e| e.into_inner()) = judul.to_string();
    let utas = std::thread::spawn(move || {
        let h = kerja();
        USAI.store(true, Relaxed);
        h
    });
    unsafe {
        SetProcessDPIAware();
        let layar = GetDC(null_mut());
        DPI.store(GetDeviceCaps(layar, 88).clamp(96, 384) as u32, Relaxed);
        ReleaseDC(null_mut(), layar);
        let nama = lebar("IvyPasang");
        let c = Wndclass { style: 0, wndproc: proses, ekstra: [0; 2], instance: null_mut(), icon: null_mut(), cursor: LoadCursorW(null_mut(), 32512 as *const u16), latar: null_mut(), menu: null(), nama: nama.as_ptr() };
        RegisterClassW(&c);
        let (l, t) = (px(440), px(130));
        let (x, y) = ((GetSystemMetrics(0) - l) / 2, (GetSystemMetrics(1) - t) / 2);
        // selalu di atas, tetap punya tombol di taskbar, langsung tampil
        let h = CreateWindowExW(0x8 | 0x40000, nama.as_ptr(), lebar(judul).as_ptr(), 0x8000_0000 | 0x1000_0000, x, y, l, t, null_mut(), null_mut(), null_mut(), null());
        if !h.is_null() {
            SetTimer(h, 1, 40, null());
            let mut m: Msg = std::mem::zeroed();
            while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                DispatchMessageW(&m);
            }
        }
    }
    utas.join()
}

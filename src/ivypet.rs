//! Ivy Pet: aplikasi kecil berisi pet dan kursor kucing saja, untuk yang tidak memakai alat editor Ivy.
//! Programnya sama dengan ivy.exe; nama berkasnya (IvyPet.exe) yang menentukan mode ini.
//! Hidupnya di ikon dekat jam. Jendela pengaturan hanya dibuat saat dibuka, jadi sehari-hari ringan.

use crate::{data, kucing, lapor, pet, pet_ui, suara, tema, update};
use eframe::egui::{self, RichText};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, mpsc};
use std::time::Duration;

const JUDUL: &str = "Ivy Pet";
/// Update otomatis dipasang setelah PC didiamkan selama ini (detik).
const SEPI: f64 = 180.0;
static TERBUKA: AtomicBool = AtomicBool::new(false);

pub fn mode() -> bool {
    static M: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::current_exe().ok().and_then(|e| e.file_stem().map(|n| n.to_string_lossy().to_lowercase())).is_some_and(|n| n.starts_with("ivypet")))
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Setelan { pet: data::Pet, kursor: data::Kursor }
impl Default for Setelan {
    fn default() -> Self {
        Setelan { pet: data::Pet { aktif: true, ..Default::default() }, kursor: data::Kursor { kucing: true, ..Default::default() } }
    }
}

struct Inti { data: PathBuf, s: Setelan, hal: pet_ui::HalPet, ekor: pet::kursor::Ekor, update: update::Bersama }
type Bersama = Arc<Mutex<Inti>>;
fn kunci(b: &Bersama) -> MutexGuard<'_, Inti> { b.lock().unwrap_or_else(|e| e.into_inner()) }

impl Inti {
    fn simpan(&self) {
        // ditulis ke berkas sementara dulu: listrik mati di tengah jalan tidak merusak setelan
        let (f, t) = (self.data.join("ivypet.json"), self.data.join("ivypet.json.baru"));
        let r = serde_json::to_string_pretty(&self.s).map_err(anyhow::Error::from).and_then(|j| Ok(std::fs::write(&t, j).and_then(|_| std::fs::rename(&t, &f))?));
        if let Err(e) = r { lapor::catat(format!("Setelan Ivy Pet gagal disimpan: {e:#}")) }
    }
    fn detak(&mut self, ctx: &egui::Context) {
        suara::atur(&self.data, &self.s.pet.suara);
        let mut ubah = suara::ambil_hasil(&mut self.s.pet.suara);
        ubah |= self.hal.kandang.atur(&self.data, &mut self.s.pet, || pet::Kabar::Tidak, ctx);
        self.ekor.atur(&self.s.kursor);
        if ubah { self.simpan() }
    }
}

pub fn jalan(args: &[String]) -> eframe::Result {
    if !baki::sendirian() { return Ok(()) } // sudah jalan: jendelanya yang dibuka
    let data = data::folder_data();
    let s = std::fs::read_to_string(data.join("ivypet.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    lapor::catat("Ivy Pet dibuka");
    let inti: Bersama = Arc::new(Mutex::new(Inti { data, s, hal: pet_ui::HalPet::saja(Default::default()), ekor: Default::default(), update: Default::default() }));
    let (kirim, terima) = mpsc::channel();
    baki::mulai(inti.clone(), kirim);
    {
        let inti = inti.clone();
        std::thread::spawn(move || penjaga(&inti));
    }
    let mut buka = !args.iter().any(|a| a == "/latar");
    loop {
        if buka {
            TERBUKA.store(true, Relaxed);
            let r = jendela(inti.clone());
            TERBUKA.store(false, Relaxed);
            {
                // gambar kartu ikut dibuang bersama jendelanya; kucingnya tetap jalan
                let mut i = kunci(&inti);
                i.hal.kandang.alas(&[], 1.0);
                let kandang = std::mem::take(&mut i.hal.kandang);
                i.hal = pet_ui::HalPet::saja(kandang);
            }
            if let Err(e) = r { lapor::catat(format!("Jendela Ivy Pet: {e}")) }
            while terima.try_recv().is_ok() {}
        }
        match terima.recv() { Ok(()) => buka = true, Err(_) => return Ok(()) }
    }
}

/// Menyamakan pet dengan setelan dan mengurus update, terlepas dari jendela pengaturan.
fn penjaga(inti: &Bersama) {
    let ctx = egui::Context::default();
    let st = kunci(inti).update.clone();
    let cek = !cfg!(debug_assertions) || std::env::var_os("IVY_VERSI_UJI").is_some();
    if cek { update::cek_latar(&st, &ctx) }
    loop {
        kunci(inti).detak(&ctx);
        if cek {
            update::cek_berkala(&st, &ctx);
            let ada = match &*st.lock().unwrap() { update::Status::Ada(r) => Some(r.clone()), _ => None };
            if let Some(r) = ada.filter(|_| !TERBUKA.load(Relaxed) && pet::lama_diam() > SEPI) { perbarui(&st, r, &ctx) }
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

fn perbarui(st: &update::Bersama, r: update::Rilis, ctx: &egui::Context) {
    *st.lock().unwrap() = update::Status::Mengunduh { versi: r.versi.clone(), turun: 0, total: 0 };
    let (st, ctx) = (st.clone(), ctx.clone());
    std::thread::spawn(move || {
        let tulis = |s| { *st.lock().unwrap() = s; ctx.request_repaint() };
        let h = update::unduh_dan_pasang(&r, |turun, total| tulis(update::Status::Mengunduh { versi: r.versi.clone(), turun, total }), || tulis(update::Status::Memasang { versi: r.versi.clone() }));
        match h {
            Ok(()) => baki::keluar(),
            Err(e) => {
                lapor::catat(format!("Update Ivy Pet gagal: {e:#}"));
                tulis(update::Status::Gagal(e.to_string())); // dicoba lagi nanti oleh cek_berkala
            }
        }
    });
}

// ---------------------------------------------------------------- jendela pengaturan

fn jendela(inti: Bersama) -> eframe::Result {
    let ikon = image::load_from_memory(include_bytes!("../assets/ivypet.png")).map(|i| i.to_rgba8()).unwrap_or_default();
    let opsi = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title(JUDUL).with_inner_size([960.0, 680.0]).with_min_inner_size([720.0, 480.0]).with_icon(egui::IconData { width: ikon.width(), height: ikon.height(), rgba: ikon.into_raw() }),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(JUDUL, opsi, Box::new(move |cc| {
        tema::pasang(&cc.egui_ctx);
        tema::pakai(&cc.egui_ctx, "neo", true);
        Ok(Box::new(Jendela { tab: std::env::var("IVY_PET_TAB").ok().and_then(|t| t.parse().ok()).unwrap_or(0), inti, kucing: kucing::Kucing::desktop(), otomatis: otomatis() }))
    }))
}

struct Jendela { tab: usize, inti: Bersama, kucing: kucing::Kucing, otomatis: bool }

impl eframe::App for Jendela {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut i = kunci(&self.inti);
        let i = &mut *i;
        egui::CentralPanel::default_margins().frame(egui::Frame::new().fill(tema::latar()).inner_margin(egui::Margin { left: 24, right: 12, top: 20, bottom: 0 })).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::new().inner_margin(egui::Margin { right: 14, bottom: 20, ..Default::default() }).show(ui, |ui| {
                    tema::kepala(ui, JUDUL, "Kucing yang hidup di layar komputermu. Jendela ini boleh ditutup, kucingnya tetap ada. Buka lagi atau keluar lewat ikon kucing di dekat jam.");
                    tema::pilihan(ui, &mut self.tab, &[(0, "Pet"), (1, "Kursor"), (2, "Aplikasi")]);
                    ui.add_space(12.0);
                    let mut ubah = self.tab == 0 && i.hal.isi(ui, &i.data, &mut i.s.pet);
                    if self.tab == 1 { tema::kotak(ui, |ui| {
                        tema::sub(ui, "Kursor hewan");
                        ui.label(RichText::new("Hewan kecil yang mengikuti mouse di semua aplikasi. Panah mouse tetap seperti biasa dan kliknya tidak terhalang.").color(tema::redup()));
                        ui.add_space(6.0);
                        ubah |= self.kucing.kartu(ui, &mut i.s.kursor);
                        ui.label(RichText::new("Dia ikut mengetik kalau kamu mengetik. Yang diketik tidak dibaca dan tidak disimpan.").color(tema::redup()));
                    }) }
                    if self.tab == 2 { tema::kotak(ui, |ui| {
                        tema::sub(ui, "Aplikasi");
                        if tema::centang(ui, &mut self.otomatis, "Nyala sendiri waktu komputer dihidupkan").changed() { atur_otomatis(self.otomatis) }
                        ui.add_space(6.0);
                        let st = i.update.lock().unwrap().clone();
                        ui.horizontal(|ui| {
                            use update::Status::*;
                            ui.label(RichText::new(format!("Versi {}.", update::VERSI)).font(tema::f_tebal(13.5)));
                            ui.label(RichText::new(match &st {
                                Belum | Mengecek => "Mengecek versi baru...".into(),
                                Terbaru => "Sudah yang terbaru. Versi baru dipasang sendiri saat komputer didiamkan.".into(),
                                Ada(r) => format!("Ada versi {}. Dipasang sendiri saat komputer didiamkan.", r.versi),
                                Mengunduh { versi, turun, total } => format!("Mengunduh {versi}: {:.0} dari {:.0} MB", *turun as f32 / 1e6, *total as f32 / 1e6),
                                Memasang { versi } => format!("Memasang {versi}..."),
                                Gagal(e) | GagalUnduh(_, e) => format!("Belum bisa mengecek: {e}. Nanti dicoba lagi."),
                            }).color(tema::redup()));
                        });
                        if let update::Status::Ada(r) = st {
                            ui.add_space(4.0);
                            if tema::tombol(ui, "Pasang sekarang") { perbarui(&i.update, r, &ctx) }
                        }
                    }) }
                    if ubah { i.simpan() }
                });
            });
        });
        i.detak(&ctx);
        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

// ---------------------------------------------------------------- nyala otomatis

const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
fn reg(arg: &[&str]) -> bool {
    use std::os::windows::process::CommandExt;
    Command::new("reg").args(arg).creation_flags(0x0800_0000).output().is_ok_and(|o| o.status.success())
}
fn otomatis() -> bool { reg(&["query", RUN, "/v", "IvyPet"]) }
fn atur_otomatis(nyala: bool) {
    let exe = std::env::current_exe().unwrap_or_default();
    let ok = if nyala { reg(&["add", RUN, "/v", "IvyPet", "/t", "REG_SZ", "/d", &format!("\"{}\" /latar", exe.display()), "/f"]) } else { reg(&["delete", RUN, "/v", "IvyPet", "/f"]) };
    if !ok { lapor::catat("Nyala otomatis gagal diatur") }
}

// ---------------------------------------------------------------- ikon dekat jam

mod baki {
    use super::*;
    use std::sync::OnceLock;
    use std::sync::atomic::AtomicIsize;

    type H = isize;
    #[repr(C)] #[derive(Default)] struct Titik { x: i32, y: i32 }
    #[repr(C)] struct Msg { h: H, m: u32, w: usize, l: isize, t: u32, p: Titik, x: u32 }
    #[repr(C)] struct Kelas { style: u32, proc: unsafe extern "system" fn(H, u32, usize, isize) -> isize, ce: i32, we: i32, inst: H, ikon: H, kursor: H, latar: H, menu: *const u16, nama: *const u16 }
    #[repr(C)] struct Baki { besar: u32, h: H, id: u32, tanda: u32, pesan: u32, ikon: H, tip: [u16; 128], keadaan: u32, topeng: u32, info: [u16; 256], versi: u32, judul: [u16; 64], tanda_info: u32, guid: [u32; 4], balon: H }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClassW(k: *const Kelas) -> u16;
        fn RegisterWindowMessageW(n: *const u16) -> u32;
        fn CreateWindowExW(ex: u32, kelas: *const u16, nama: *const u16, gaya: u32, x: i32, y: i32, w: i32, h: i32, induk: H, menu: H, inst: H, p: isize) -> H;
        fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
        fn GetMessageW(m: *mut Msg, h: H, a: u32, b: u32) -> i32;
        fn DispatchMessageW(m: *const Msg) -> isize;
        fn FindWindowW(k: *const u16, n: *const u16) -> H;
        fn PostMessageW(h: H, m: u32, w: usize, l: isize) -> i32;
        fn AllowSetForegroundWindow(p: u32) -> i32;
        fn SetForegroundWindow(h: H) -> i32;
        fn ShowWindow(h: H, c: i32) -> i32;
        fn GetCursorPos(p: *mut Titik) -> i32;
        fn CreatePopupMenu() -> H;
        fn AppendMenuW(m: H, t: u32, id: usize, s: *const u16) -> i32;
        fn TrackPopupMenu(m: H, t: u32, x: i32, y: i32, r: i32, h: H, k: isize) -> i32;
        fn DestroyMenu(m: H) -> i32;
        fn CreateIconFromResourceEx(b: *const u8, n: u32, ikon: i32, versi: u32, w: i32, h: i32, t: u32) -> H;
        fn GetSystemMetrics(i: i32) -> i32;
    }
    #[link(name = "shell32")]
    unsafe extern "system" { fn Shell_NotifyIconW(m: u32, b: *const Baki) -> i32; }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(n: *const u16) -> H;
        fn CreateMutexW(a: isize, milik: i32, n: *const u16) -> H;
        fn GetLastError() -> u32;
    }
    fn lebar(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
    const KELAS: &str = "IvyPetBaki";
    const BUKA: u32 = 0x8001;
    const IKON: u32 = 0x8002;
    static UTAMA: AtomicIsize = AtomicIsize::new(0);
    static ISI: OnceLock<(Bersama, Mutex<mpsc::Sender<()>>)> = OnceLock::new();
    static BANGUN: OnceLock<u32> = OnceLock::new();

    /// false kalau Ivy Pet lain sudah jalan (jendelanya diminta terbuka).
    pub fn sendirian() -> bool {
        unsafe {
            // pegangannya sengaja tidak ditutup: berlaku selama program hidup
            CreateMutexW(0, 0, lebar("IvyPetSatu").as_ptr());
            if GetLastError() != 183 { return true }
            AllowSetForegroundWindow(u32::MAX);
            let h = FindWindowW(lebar(KELAS).as_ptr(), std::ptr::null());
            if h != 0 { PostMessageW(h, BUKA, 0, 0); }
        }
        false
    }

    fn data_ikon(h: H) -> Baki {
        let mut b: Baki = unsafe { std::mem::zeroed() };
        (b.besar, b.h, b.id) = (size_of::<Baki>() as u32, h, 1);
        b
    }
    fn pasang(h: H) {
        let mut b = data_ikon(h);
        (b.tanda, b.pesan) = (1 | 2 | 4, IKON);
        for (t, c) in b.tip.iter_mut().zip(JUDUL.encode_utf16()) { *t = c }
        let png = include_bytes!("../assets/ivypet.png");
        b.ikon = unsafe { let n = GetSystemMetrics(49).max(16); CreateIconFromResourceEx(png.as_ptr(), png.len() as u32, 1, 0x0003_0000, n, n, 0) };
        // saat Windows baru menyala bilah tugas bisa belum siap
        for _ in 0..20 {
            if unsafe { Shell_NotifyIconW(0, &b) } != 0 { return }
            std::thread::sleep(Duration::from_millis(500));
        }
        lapor::catat("Ikon Ivy Pet dekat jam gagal dipasang");
    }

    fn buka() {
        let Some((_, kirim)) = ISI.get() else { return };
        if TERBUKA.load(Relaxed) {
            unsafe {
                let h = pet::jendela_berjudul(JUDUL);
                if h != 0 { ShowWindow(h, 9); SetForegroundWindow(h); }
            }
        } else {
            let _ = kirim.lock().unwrap().send(());
        }
    }

    fn menu(h: H) {
        let Some((inti, _)) = ISI.get() else { return };
        let (p, k) = match inti.try_lock() { Ok(i) => (i.s.pet.aktif, i.s.kursor.kucing), Err(_) => (true, true) };
        let pilih = unsafe {
            let m = CreatePopupMenu();
            for (id, t) in [(1, "Buka Ivy Pet"), (0, ""), (2, if p { "Sembunyikan pet" } else { "Keluarkan pet" }), (3, if k { "Matikan kursor hewan" } else { "Nyalakan kursor hewan" }), (0, ""), (4, "Keluar")] {
                AppendMenuW(m, if id == 0 { 0x800 } else { 0 }, id, lebar(t).as_ptr());
            }
            let mut c = Titik::default();
            GetCursorPos(&mut c);
            SetForegroundWindow(h);
            let n = TrackPopupMenu(m, 0x100 | 0x80 | 0x20, c.x, c.y, 0, h, 0);
            DestroyMenu(m);
            n
        };
        match pilih {
            1 => buka(),
            2 | 3 => {
                let mut i = kunci(inti);
                if pilih == 2 {
                    i.s.pet.aktif = !p;
                    if i.s.pet.aktif && i.s.pet.hewan.is_empty() { i.s.pet.hewan.push("ivy".into()) }
                } else { i.s.kursor.kucing = !k }
                i.simpan();
            }
            4 => keluar(),
            _ => {}
        }
    }

    pub fn keluar() -> ! {
        unsafe { Shell_NotifyIconW(2, &data_ikon(UTAMA.load(Relaxed))) };
        std::process::exit(0)
    }

    unsafe extern "system" fn terima(h: H, m: u32, w: usize, l: isize) -> isize {
        match m {
            BUKA => buka(),
            IKON if matches!(l as u32 & 0xFFFF, 0x0202) => buka(),
            IKON if matches!(l as u32 & 0xFFFF, 0x0205) => menu(h),
            // Explorer dijalankan ulang: ikonnya dipasang lagi
            _ if BANGUN.get() == Some(&m) => pasang(h),
            _ => return unsafe { DefWindowProcW(h, m, w, l) },
        }
        0
    }

    pub fn mulai(inti: Bersama, kirim: mpsc::Sender<()>) {
        let _ = ISI.set((inti, Mutex::new(kirim)));
        std::thread::spawn(|| unsafe {
            let nama = lebar(KELAS);
            let _ = BANGUN.set(RegisterWindowMessageW(lebar("TaskbarCreated").as_ptr()));
            let k = Kelas { style: 0, proc: terima, ce: 0, we: 0, inst: GetModuleHandleW(std::ptr::null()), ikon: 0, kursor: 0, latar: 0, menu: std::ptr::null(), nama: nama.as_ptr() };
            RegisterClassW(&k);
            let h = CreateWindowExW(0x80, nama.as_ptr(), nama.as_ptr(), 0x8000_0000, 0, 0, 0, 0, 0, 0, k.inst, 0);
            UTAMA.store(h, Relaxed);
            pasang(h);
            let mut m: Msg = std::mem::zeroed();
            while GetMessageW(&mut m, 0, 0, 0) > 0 { DispatchMessageW(&m); }
        });
    }
}

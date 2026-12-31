//! Tampilan Ivy: mesin tema (bawaan neo-brutalism; tema lain di PALET + tema_hidup.rs).
//! Garis hitam tebal, bayangan keras tanpa blur, sudut hampir siku, sidebar hitam,
//! aksen ungu + hijau stabilo, judul kapital tebal yang rapat (Impact).

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, RichText, Sense, Shadow,
    Stroke, TextStyle, Vec2,
};
use crate::kulit::ada;
use crate::tema_kulit;
use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

/// Semua warna & ukuran satu tema. Susunan halaman selalu sama; yang berubah hanya ini + hiasan di tema_hidup.rs.
pub struct Palet {
    pub jenis: Tema,
    pub id: &'static str,
    pub nama: &'static str,
    pub ket: &'static str,
    /// teriakan saat antrian selesai
    pub sorak: &'static str,
    pub tinta: Color32,
    pub panel: Color32,
    pub latar: Color32,
    pub judul: Color32,
    pub redup: Color32,
    pub redup_latar: Color32,
    pub merah: Color32,
    pub jingga: Color32,
    pub aksen: Color32,
    pub kuat: Color32,
    pub muda: Color32,
    pub hijau: Color32,
    pub pink: Color32,
    pub bayang: Color32,
    pub lunak: Color32,
    pub side: Color32,
    pub side_teks: Color32,
    pub side_redup: Color32,
    pub side_lunak: Color32,
    pub side_aktif: Color32,
    pub side_aktif_teks: Color32,
    pub side_aksen: Color32,
    pub tombol: Color32,
    pub tombol_teks: Color32,
    pub r: u8,
    pub rk: u8,
    pub tebal: f32,
    /// penyama ukuran huruf judul terhadap Impact
    pub skala: f32,
    /// jarak dari atas gambar maskot ke tepi panel yang didudukinya
    pub alas_maskot: f32,
    pub pemandangan: Option<&'static Pemandangan>,
    pub maskot: Option<&'static Pemandangan>,
    pub ikon: Option<&'static str>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tema {
    Neo,
    Kucing,
    Saku,
    Beruang,
    Gelap,
    Laut,
    Penjahit,
    Alien,
}

#[derive(Clone, Copy)]
pub enum Jenis {
    Goyang,
    Ayun,
    Ngapung,
    Lewat,
}

/// Potongan gambar yang bergerak sendiri.
pub struct Gerak {
    pub jenis: Jenis,
    pub tunda: f32,
    pub lama: f32,
    pub poros: (f32, f32),
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub svg: &'static str,
}

/// Mata yang berkedip dan mengikuti kursor (warna RGBA).
pub struct Mata {
    pub x: f32,
    pub y: f32,
    pub rx: f32,
    pub ry: f32,
    pub warna: u32,
    pub bx: f32,
    pub by: f32,
    pub biji: u32,
    pub gerak: f32,
}

pub struct Pemandangan {
    pub svg: &'static str,
    pub mata: &'static [Mata],
    pub gerak: &'static [Gerak],
}

const fn hx(h: u32) -> Color32 {
    Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}

#[rustfmt::skip]
pub static PALET: [Palet; 12] = [
    Palet { jenis: Tema::Neo, id: "neo", nama: "Neo Brutalism", ket: "Garis tebal, gaya asli Ivy", sorak: "SELESAI!", tinta: hx(0x0A0A0A), panel: hx(0xFFFFFF), latar: hx(0xE9E9E6), judul: hx(0x0A0A0A), redup: hx(0x555555), redup_latar: hx(0x555555), merah: hx(0xE03A2F), jingga: hx(0xB85C00), aksen: hx(0xD4FF1E), kuat: hx(0x9B5CFF), muda: hx(0xE6D9FF), hijau: hx(0x7DF09B), pink: hx(0xFFA6CF), bayang: hx(0x0A0A0A), lunak: hx(0xF4F4F1), side: hx(0x0A0A0A), side_teks: hx(0xFFFFFF), side_redup: hx(0x8A8A8A), side_lunak: hx(0x1C1C1C), side_aktif: hx(0x9B5CFF), side_aktif_teks: hx(0xFFFFFF), side_aksen: hx(0xD4FF1E), tombol: hx(0xD4FF1E), tombol_teks: hx(0x0A0A0A), r: 2, rk: 2, tebal: 2.0, skala: 1.0, alas_maskot: 0.0, pemandangan: None, maskot: None, ikon: None },
    Palet { jenis: Tema::Neo, id: "balok", nama: "Neo V.2", ket: "Balok tebal di papan pasak", sorak: "SELESAI!", tinta: hx(0x111014), panel: hx(0xFFFDF5), latar: hx(0xEFE6D2), judul: hx(0x111014), redup: hx(0x55505C), redup_latar: hx(0x55505C), merah: hx(0xB3261E), jingga: hx(0xB85C00), aksen: hx(0xD4FF1E), kuat: hx(0x9B5CFF), muda: hx(0xE6D9FF), hijau: hx(0x7DF09B), pink: hx(0xFFA6CF), bayang: hx(0x111014), lunak: hx(0xF2EDE0), side: hx(0x221C2E), side_teks: hx(0xFFFDF5), side_redup: hx(0xBDB4CC), side_lunak: hx(0x3A3150), side_aktif: hx(0xD4FF1E), side_aktif_teks: hx(0x111014), side_aksen: hx(0xD4FF1E), tombol: hx(0xD4FF1E), tombol_teks: hx(0x111014), r: 2, rk: 2, tebal: 2.0, skala: 1.0, alas_maskot: 0.0, pemandangan: None, maskot: None, ikon: None },
    Palet { jenis: Tema::Kucing, id: "kucing", nama: "Geng Kucing", ket: "Tombol bertelinga, kucing melirik", sorak: "MEONG!", tinta: hx(0x2B2233), panel: hx(0xFFFDFA), latar: hx(0x1F5A57), judul: hx(0xFFF6E6), redup: hx(0x6A5F72), redup_latar: hx(0xD5EDE4), merah: hx(0xC4283A), jingga: hx(0xA34A00), aksen: hx(0xFFB36F), kuat: hx(0xB8325F), muda: hx(0xFFD9E4), hijau: hx(0xB9ECC8), pink: hx(0xFFB3C9), bayang: hx(0x2B2233), lunak: hx(0xF3EBE6), side: hx(0x1C5552), side_teks: hx(0xFFF3EA), side_redup: hx(0xBFE0D6), side_lunak: hx(0x2E6F6A), side_aktif: hx(0xFF9A4D), side_aktif_teks: hx(0x2B2233), side_aksen: hx(0xFF9A4D), tombol: hx(0xFF9A4D), tombol_teks: hx(0x2B2233), r: 14, rk: 8, tebal: 2.5, skala: 0.74, alas_maskot: 74.0, pemandangan: Some(&crate::tema_aset::KUCING_LATAR), maskot: Some(&crate::tema_aset::KUCING_HIAS), ikon: Some(crate::tema_aset::KUCING_IKON) },
    Palet { jenis: Tema::Saku, id: "saku", nama: "Saku", ket: "Mesin saku berlayar titik yang hidup", sorak: "TUNTAS!", tinta: hx(0x242328), panel: hx(0xEBE8DF), latar: hx(0x19191A), judul: hx(0xEBE8DF), redup: hx(0x5E5B62), redup_latar: hx(0xB9B5BF), merah: hx(0xB3261E), jingga: hx(0x9A4300), aksen: hx(0xFF9E70), kuat: hx(0x6B45B8), muda: hx(0xDCCDF7), hijau: hx(0xBFE3C0), pink: hx(0xF6C1CF), bayang: hx(0x0B0B0C), lunak: hx(0xDDD9CE), side: hx(0x29282E), side_teks: hx(0xEBE8DF), side_redup: hx(0xB3AFBA), side_lunak: hx(0x3A3941), side_aktif: hx(0xEBE8DF), side_aktif_teks: hx(0x242328), side_aksen: hx(0xFF6A2B), tombol: hx(0xFF6A2B), tombol_teks: hx(0x242328), r: 12, rk: 8, tebal: 1.5, skala: 0.86, alas_maskot: 0.0, pemandangan: None, maskot: None, ikon: None },
    Palet { jenis: Tema::Beruang, id: "beruang", nama: "Beruang Hutan", ket: "Danau berkabut dan beruang tidur", sorak: "MADU PENUH!", tinta: hx(0x22302A), panel: hx(0xF7F4EA), latar: hx(0xE4EBE2), judul: hx(0x22302A), redup: hx(0x55655B), redup_latar: hx(0x3F4F46), merah: hx(0x9E3B25), jingga: hx(0x8A5A12), aksen: hx(0xE5A93B), kuat: hx(0x2F4A3C), muda: hx(0xE3E9D6), hijau: hx(0xA9CF8F), pink: hx(0xEDB9A0), bayang: hx(0x4C5B52), lunak: hx(0xECEBDD), side: hx(0xD9DDD2), side_teks: hx(0x22302A), side_redup: hx(0x4C5B52), side_lunak: hx(0xC6CDBE), side_aktif: hx(0x2F4A3C), side_aktif_teks: hx(0xF7F4EA), side_aksen: hx(0x2F4A3C), tombol: hx(0xE5A93B), tombol_teks: hx(0x22302A), r: 7, rk: 5, tebal: 2.0, skala: 0.74, alas_maskot: 62.0, pemandangan: Some(&crate::tema_aset::BERUANG_LATAR), maskot: Some(&crate::tema_aset::BERUANG_HIAS), ikon: Some(crate::tema_aset::BERUANG_IKON) },
    Palet { jenis: Tema::Gelap, id: "gelap", nama: "Gelap Gulita", ket: "Rumah tua dan satu lilin", sorak: "SELAMAT...", tinta: hx(0xE3D5BC), panel: hx(0x2C201D), latar: hx(0x140E0D), judul: hx(0xE3D5BC), redup: hx(0xB5A591), redup_latar: hx(0xB5A591), merah: hx(0xE2968A), jingga: hx(0xE0A857), aksen: hx(0x8A5F2A), kuat: hx(0xE0A857), muda: hx(0x4A362F), hijau: hx(0x5C6B42), pink: hx(0x6E3036), bayang: hx(0x0A0706), lunak: hx(0x3D2D28), side: hx(0x1F1412), side_teks: hx(0xE3D5BC), side_redup: hx(0xB5A591), side_lunak: hx(0x3D2D28), side_aktif: hx(0xE0A857), side_aktif_teks: hx(0x1E1411), side_aksen: hx(0xE0A857), tombol: hx(0xE0A857), tombol_teks: hx(0x1E1411), r: 2, rk: 2, tebal: 1.0, skala: 0.8, alas_maskot: 30.0, pemandangan: Some(&crate::tema_aset::GELAP_LATAR), maskot: Some(&crate::tema_aset::GELAP_HIAS), ikon: Some(crate::tema_aset::GELAP_IKON) },
    Palet { jenis: Tema::Laut, id: "laut", nama: "Dasar Laut", ket: "Jendela besar ke laut dalam", sorak: "HARTA KARUN!", tinta: hx(0x07304E), panel: hx(0xE6F4F1), latar: hx(0x071A2E), judul: hx(0xE6F4F1), redup: hx(0x466071), redup_latar: hx(0xB4D3DC), merah: hx(0xC4283A), jingga: hx(0xA34A00), aksen: hx(0xFF9F8A), kuat: hx(0x0B5D86), muda: hx(0xBFEADF), hijau: hx(0x9FE0B0), pink: hx(0xFFC0D2), bayang: hx(0x05203F), lunak: hx(0xDFF1EE), side: hx(0x0A1F33), side_teks: hx(0xE6F4F1), side_redup: hx(0x9FC3CF), side_lunak: hx(0x12395A), side_aktif: hx(0xFF8A73), side_aktif_teks: hx(0x3A0D12), side_aksen: hx(0xFF8A73), tombol: hx(0xFF9F8A), tombol_teks: hx(0x3A0D12), r: 18, rk: 9, tebal: 2.0, skala: 0.74, alas_maskot: 58.0, pemandangan: Some(&crate::tema_aset::LAUT_LATAR), maskot: Some(&crate::tema_aset::LAUT_HIAS), ikon: Some(crate::tema_aset::LAUT_IKON) },
    Palet { jenis: Tema::Penjahit, id: "penjahit", nama: "Meja Penjahit", ket: "Meja potong pagi dan Si Jarum", sorak: "RAPI!", tinta: hx(0x2A2723), panel: hx(0xFBF6EA), latar: hx(0xE6DCC8), judul: hx(0x2A2723), redup: hx(0x6B6052), redup_latar: hx(0x5A5044), merah: hx(0xB81F35), jingga: hx(0xA34A00), aksen: hx(0xF7C64A), kuat: hx(0x9E3626), muda: hx(0xF0DCC6), hijau: hx(0xB5E0BD), pink: hx(0xF9B8C2), bayang: hx(0x4A3624), lunak: hx(0xF0E7D4), side: hx(0x4F3524), side_teks: hx(0xFBF6EA), side_redup: hx(0xDCC7AE), side_lunak: hx(0x6B4A32), side_aktif: hx(0xB5432F), side_aktif_teks: hx(0xFFFFFF), side_aksen: hx(0xE9A08F), tombol: hx(0xB5432F), tombol_teks: hx(0xFFFFFF), r: 7, rk: 6, tebal: 2.0, skala: 0.74, alas_maskot: 46.0, pemandangan: Some(&crate::tema_aset::PENJAHIT_LATAR), maskot: Some(&crate::tema_aset::PENJAHIT_HIAS), ikon: Some(crate::tema_aset::PENJAHIT_IKON) },
    Palet { jenis: Tema::Alien, id: "alien", nama: "Stasiun Alien", ket: "Halte fajar dan piring terbang", sorak: "TERKIRIM!", tinta: hx(0x2B2147), panel: hx(0xFFF8EC), latar: hx(0xCDBDF2), judul: hx(0x2B2147), redup: hx(0x5D5478), redup_latar: hx(0x2B2147), merah: hx(0xA32C2C), jingga: hx(0x8F4A12), aksen: hx(0xFFE57A), kuat: hx(0x14706A), muda: hx(0xDDEFE6), hijau: hx(0x8FE3B0), pink: hx(0xFFC2A8), bayang: hx(0x3D2F66), lunak: hx(0xF3EADD), side: hx(0x3D2F66), side_teks: hx(0xFFF8EC), side_redup: hx(0xC9BFE6), side_lunak: hx(0x55447F), side_aktif: hx(0xFFE57A), side_aktif_teks: hx(0x2B2147), side_aksen: hx(0xFFE57A), tombol: hx(0xB8432F), tombol_teks: hx(0xFFF8EC), r: 4, rk: 6, tebal: 1.5, skala: 0.74, alas_maskot: 58.0, pemandangan: Some(&crate::tema_aset::ALIEN_LATAR), maskot: Some(&crate::tema_aset::ALIEN_HIAS), ikon: Some(crate::tema_aset::ALIEN_IKON) },
    Palet { jenis: Tema::Saku, id: "stiker", nama: "Lembar Stiker", ket: "Stiker imut di panel warna permen", sorak: "HORE!", tinta: hx(0x1E1B33), panel: hx(0xFCFCFE), latar: hx(0xE6E6EC), judul: hx(0x1E1B33), redup: hx(0x3F3B57), redup_latar: hx(0x55526B), merah: hx(0x8E0F2C), jingga: hx(0x7A3200), aksen: hx(0xF8D44C), kuat: hx(0xD12A7A), muda: hx(0xF6D3E6), hijau: hx(0x93EBB0), pink: hx(0xF68DC2), bayang: hx(0x9D9BB0), lunak: hx(0xF1F1F6), side: hx(0xFCFCFE), side_teks: hx(0x1E1B33), side_redup: hx(0x55526B), side_lunak: hx(0xF1F1F6), side_aktif: hx(0x1E1B33), side_aktif_teks: hx(0xFFFFFF), side_aksen: hx(0x1E1B33), tombol: hx(0xD12A7A), tombol_teks: hx(0xFFFFFF), r: 14, rk: 9, tebal: 2.0, skala: 0.74, alas_maskot: 0.0, pemandangan: None, maskot: None, ikon: None },
    Palet { jenis: Tema::Saku, id: "liburan", nama: "Pinguin Liburan", ket: "Papan bandara dan pinguin selancar", sorak: "MENDARAT!", tinta: hx(0x15161C), panel: hx(0xF0F1F6), latar: hx(0xFFFFFF), judul: hx(0x15161C), redup: hx(0x595C6B), redup_latar: hx(0x595C6B), merah: hx(0xB3261E), jingga: hx(0xA34A00), aksen: hx(0xFBCB3C), kuat: hx(0x1C66B4), muda: hx(0xD3E9FA), hijau: hx(0xA9E3B5), pink: hx(0xFBC0DB), bayang: hx(0x9A9DAD), lunak: hx(0xE4E5EC), side: hx(0x15161C), side_teks: hx(0xFFFFFF), side_redup: hx(0xB4B7C6), side_lunak: hx(0x2A2C37), side_aktif: hx(0xFBCB3C), side_aktif_teks: hx(0x15161C), side_aksen: hx(0xFBCB3C), tombol: hx(0xF2602C), tombol_teks: hx(0x15161C), r: 12, rk: 8, tebal: 2.0, skala: 0.74, alas_maskot: 0.0, pemandangan: None, maskot: None, ikon: None },
    Palet { jenis: Tema::Saku, id: "anime", nama: "Anime", ket: "Jaket kulit, bola voli, latar pilihanmu", sorak: "SMASH!", tinta: hx(0x1D1B29), panel: hx(0xFFFCFA), latar: hx(0x2A62B2), judul: hx(0xFFFFFF), redup: hx(0x565468), redup_latar: hx(0xE6EEFA), merah: hx(0xB3132F), jingga: hx(0x9A4300), aksen: hx(0xEDB74A), kuat: hx(0xB51F45), muda: hx(0xFFDCE6), hijau: hx(0xA9E0DC), pink: hx(0xF792AE), bayang: hx(0x1D1B29), lunak: hx(0xF4EFF2), side: hx(0x2B2C3A), side_teks: hx(0xFFFCFA), side_redup: hx(0xC3C1D2), side_lunak: hx(0x3D4054), side_aktif: hx(0xF792AE), side_aktif_teks: hx(0x1D1B29), side_aksen: hx(0xF792AE), tombol: hx(0x2B2C3A), tombol_teks: hx(0xFFFFFF), r: 9, rk: 7, tebal: 2.0, skala: 0.74, alas_maskot: 0.0, pemandangan: None, maskot: None, ikon: None },
];

const FONT_TEMA: [(&str, &[u8]); 9] = [
    ("kucing", include_bytes!("../assets/tema/IvyKucing.ttf")),
    ("beruang", include_bytes!("../assets/tema/IvyBeruang.ttf")),
    ("gelap", include_bytes!("../assets/tema/IvyGelap.ttf")),
    ("laut", include_bytes!("../assets/tema/IvyLaut.ttf")),
    ("penjahit", include_bytes!("../assets/tema/IvyPenjahit.ttf")),
    ("alien", include_bytes!("../assets/tema/IvyAlien.ttf")),
    ("stiker", include_bytes!("../assets/tema/IvyStiker.ttf")),
    ("liburan", include_bytes!("../assets/tema/IvyLiburan.ttf")),
    ("anime", include_bytes!("../assets/tema/IvyAnime.ttf")),
];

static AKTIF: AtomicUsize = AtomicUsize::new(0);
static ANIMASI: AtomicBool = AtomicBool::new(true);
thread_local! {
    /// sedang menulis langsung di atas latar (bukan di dalam panel)
    static DI_LATAR: Cell<bool> = const { Cell::new(false) };
}

pub fn pal() -> &'static Palet {
    &PALET[AKTIF.load(Relaxed)]
}

pub fn animasi() -> bool {
    ANIMASI.load(Relaxed)
}

/// Detik berjalan untuk hiasan; diam kalau animasi dimatikan.
pub fn waktu(ctx: &egui::Context) -> f32 {
    if animasi() { (ctx.input(|i| i.time) % 36_000.0) as f32 } else { 0.0 }
}

/// Gambar ulang berkala untuk hiasan, hanya saat jendela Ivy sedang dipakai (hemat CPU).
pub fn minta_gerak(ctx: &egui::Context) {
    if animasi() && (pal().jenis != Tema::Neo || ada("panel").is_some()) && ctx.input(|i| i.focused) {
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
}

/// Pilih tema (id tidak dikenal = Neo).
pub fn pakai(ctx: &egui::Context, id: &str, gerak: bool) {
    let lama = pal().id;
    AKTIF.store(PALET.iter().position(|p| p.id == id).unwrap_or(0), Relaxed);
    if lama != pal().id || crate::kulit::kini().is_none() {
        crate::kulit::pakai(ctx, pal().id);
        pasang_font(ctx);
    }
    ANIMASI.store(gerak, Relaxed);
    gaya(ctx);
}

macro_rules! warna {
    ($($fungsi:ident = $isi:ident;)*) => { $(pub fn $fungsi() -> Color32 { pal().$isi })* };
}
warna! {
    hitam = tinta; putih = panel; stabilo = aksen; ungu = kuat; ungu_muda = muda; hijau = hijau; pink = pink;
    merah_panel = merah; jingga = jingga; bayang = bayang; lunak = lunak; latar = latar; redup_panel = redup;
    side = side; side_teks = side_teks; side_redup = side_redup; side_lunak = side_lunak; side_aksen = side_aksen;
}

/// Teks sekunder; di atas latar memakai warna yang terbaca di sana.
pub fn redup() -> Color32 {
    if DI_LATAR.get() { pal().redup_latar } else { pal().redup }
}
pub fn warna_teks() -> Color32 {
    if DI_LATAR.get() { pal().judul } else { pal().tinta }
}
pub fn merah() -> Color32 {
    if DI_LATAR.get() && !matches!(pal().jenis, Tema::Neo | Tema::Penjahit | Tema::Beruang | Tema::Alien) && !matches!(pal().id, "stiker" | "liburan") { hx(0xFFB3A8) } else { pal().merah }
}
pub fn magenta_garis() -> Color32 {
    hx(0xFF3D9A)
}
pub fn tebal() -> f32 {
    pal().tebal
}

/// Penanda "sekarang di dalam panel / di atas latar"; kembali seperti semula saat dibuang.
pub struct Alas(bool);
impl Alas {
    pub fn panel(ui: &mut egui::Ui) -> Alas {
        ui.visuals_mut().override_text_color = Some(hitam());
        Alas(DI_LATAR.replace(false))
    }
    pub fn latar(ui: &mut egui::Ui) -> Alas {
        ui.visuals_mut().override_text_color = Some(pal().judul);
        Alas(DI_LATAR.replace(true))
    }
}
impl Drop for Alas {
    fn drop(&mut self) {
        DI_LATAR.set(self.0);
    }
}

pub const GESER: i8 = 4; // jarak bayangan keras

pub fn f_judul(size: f32) -> FontId {
    // huruf hias hanya untuk judul besar; judul kecil tetap huruf yang jelas
    if size < 26.0 && ada("panel").is_some() {
        return f_tebal(size * 0.88);
    }
    FontId::new(size * pal().skala, FontFamily::Name(pal().id.into()))
}
/// Kode produk dan nama file: selalu huruf yang mudah dibaca, bukan huruf hias.
pub fn f_kode(size: f32) -> FontId {
    if pal().jenis == Tema::Neo && ada("panel").is_none() { f_judul(size) } else { f_tebal(size * 0.78) }
}
pub fn f_tebal(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("tebal".into()))
}

fn muat_font(fonts: &mut FontDefinitions, nama: &str, file: &str) -> bool {
    match std::fs::read(std::path::Path::new("C:/Windows/Fonts").join(file)) {
        Ok(b) => {
            fonts.font_data.insert(nama.into(), Arc::new(FontData::from_owned(b)));
            true
        }
        Err(_) => false,
    }
}

pub fn pasang(ctx: &egui::Context) {
    pasang_font(ctx);
    gaya(ctx);
}

const NUNITO: &[u8] = include_bytes!("../desain-tema/font/nunito/Nunito[wght].ttf");

/// Huruf isi: Nunito untuk tema berkulit, Segoe UI untuk yang lain.
fn pasang_font(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let dasar: Vec<String> = fonts.families[&FontFamily::Proportional].clone();
    let mut keluarga = |nama: &str, file: &[(&str, &str)]| -> Vec<String> {
        let mut v: Vec<String> = file.iter().filter(|(n, f)| muat_font(&mut fonts, n, f)).map(|(n, _)| n.to_string()).collect();
        let _ = nama;
        v.extend(dasar.iter().cloned());
        v
    };
    let isi = keluarga("isi", &[("segoe", "segoeui.ttf"), ("simbol", "seguisym.ttf")]);
    let tebal = keluarga("tebal", &[("segoe-b", "segoeuib.ttf"), ("simbol", "seguisym.ttf")]);
    let judul = keluarga("judul", &[("impact", "impact.ttf"), ("segoe-b", "segoeuib.ttf")]);
    let (mut isi, mut tebal) = (isi, tebal);
    if crate::kulit::kini().is_some() {
        for (nama, berat, v) in [("nunito", 560.0, &mut isi), ("nunito-b", 800.0, &mut tebal)] {
            let mut d = FontData::from_static(NUNITO);
            d.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", berat)]);
            fonts.font_data.insert(nama.into(), Arc::new(d));
            v.insert(0, nama.to_string());
        }
    }
    let tebal_v = tebal.clone();
    fonts.families.insert(FontFamily::Proportional, isi);
    fonts.families.insert(FontFamily::Name("tebal".into()), tebal);
    fonts.families.insert(FontFamily::Name("balok".into()), judul.clone());
    fonts.families.insert(FontFamily::Name("neo".into()), judul);
    fonts.families.insert(FontFamily::Name("saku".into()), tebal_v.clone());
    for (id, isi) in FONT_TEMA {
        fonts.font_data.insert(id.into(), Arc::new(FontData::from_static(isi)));
        let mut v = vec![id.to_string()];
        v.extend(tebal_v.iter().cloned());
        fonts.families.insert(FontFamily::Name(id.into()), v);
    }
    ctx.set_fonts(fonts);
}

fn gaya(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, f_judul(30.0)),
            (TextStyle::Body, FontId::proportional(14.5)),
            (TextStyle::Button, f_tebal(13.5)),
            (TextStyle::Small, FontId::proportional(12.0)),
            (TextStyle::Monospace, FontId::monospace(12.5)),
        ]
        .into();
        s.spacing.item_spacing = Vec2::new(10.0, 8.0);
        s.spacing.button_padding = Vec2::new(14.0, 7.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.window_margin = Margin::same(16);
        // bayangan gulir berwarna latar terlihat belang di atas panel bertema
        s.spacing.scroll.fade.strength = if pal().jenis == Tema::Neo { 0.5 } else { 0.0 };

        let v = &mut s.visuals;
        *v = egui::Visuals::light();
        if ada("panel").is_some() {
            v.clip_rect_margin = 9.0; // bayangan dan hiasan tepi panel tidak terpotong
        }
        v.text_options.color_transfer_function = egui::epaint::FontColorTransferFunction::Off;
        v.panel_fill = latar();
        v.window_fill = putih();
        v.extreme_bg_color = if pal().jenis == Tema::Neo { putih() } else { lunak() };
        v.faint_bg_color = lunak();
        v.override_text_color = Some(hitam());
        v.hyperlink_color = ungu();
        v.warn_fg_color = jingga();
        v.error_fg_color = merah_panel();
        v.selection.bg_fill = ungu_muda();
        v.selection.stroke = Stroke::new(tebal(), hitam());
        v.window_corner_radius = CornerRadius::same(pal().rk);
        v.menu_corner_radius = CornerRadius::same(pal().rk);
        v.window_stroke = Stroke::new(tebal(), hitam());
        v.window_shadow = bayangan(GESER);
        v.popup_shadow = bayangan(GESER);
        let r = CornerRadius::same(pal().rk);
        let garis = Stroke::new(tebal(), hitam());
        let rel = if pal().jenis == Tema::Neo { hx(0xD9D9D3) } else { putih().lerp_to_gamma(hitam(), 0.2) };
        let w = &mut v.widgets;
        for (wv, isi, lemah) in [
            (&mut w.noninteractive, putih(), putih()),
            (&mut w.inactive, putih(), putih()),
            (&mut w.hovered, stabilo(), stabilo()),
            (&mut w.active, ungu(), ungu()),
            (&mut w.open, putih(), putih()),
        ] {
            wv.bg_fill = isi;
            wv.weak_bg_fill = lemah;
            wv.bg_stroke = garis;
            wv.fg_stroke = Stroke::new(1.5, hitam());
            wv.corner_radius = r;
            wv.expansion = 0.0;
        }
        w.noninteractive.bg_stroke = Stroke::new(1.0, if pal().jenis == Tema::Neo { hx(0xBBBBB5) } else { redup_panel().gamma_multiply(0.6) });
        // rel slider & latar kontrol: abu supaya terlihat di atas kotak putih
        w.inactive.bg_fill = rel;
        w.noninteractive.bg_fill = rel;
        v.slider_trailing_fill = true;
        s.spacing.slider_rail_height = 10.0;
        s.spacing.slider_width = 260.0;
    });
}

/// Kotak putih bergaris tebal dengan bayangan keras.
pub fn kotak<R>(ui: &mut egui::Ui, isi: impl FnOnce(&mut egui::Ui) -> R) -> R {
    kotak_warna(ui, putih(), isi)
}

pub fn kotak_warna<R>(ui: &mut egui::Ui, warna: Color32, isi: impl FnOnce(&mut egui::Ui) -> R) -> R {
    // bentuk panel digambar belakangan (ukurannya baru diketahui setelah isinya), tapi di bawah isinya
    let alas = ui.painter().add(egui::Shape::Noop);
    let r = egui::Frame::new()
        .inner_margin(Margin::same(18))
        .outer_margin(Margin { left: 0, top: 0, right: GESER, bottom: GESER })
        .show(ui, |ui| {
            let _a = Alas::panel(ui);
            ui.set_width(ui.available_width());
            let r = isi(ui);
            (r, ui.min_rect().expand(18.0))
        })
        .inner;
    let khusus = (warna != pal().panel).then_some(warna);
    ui.painter().set(alas, egui::Shape::Vec(crate::tema_hidup::bentuk_panel_di(ui.ctx(), r.1, khusus, false)));
    r.0
}

/// Judul halaman besar, kapital, dengan ubin ikon di kiri.
pub fn kepala(ui: &mut egui::Ui, judul: &str, penjelas: &str) {
    kepala_ikon(ui, None, judul, penjelas)
}

pub fn kepala_ikon(ui: &mut egui::Ui, ik: Option<(Ikon, Color32)>, judul: &str, penjelas: &str) {
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        if let Some((ik, warna)) = ik {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
            let r = egui::Rect::from_min_size(r.min, Vec2::splat(48.0));
            if ada("panel").is_none() {
                ui.painter().rect_filled(r.translate(Vec2::splat(4.0)), 1.0, bayang());
            }
            ubin_ikon(ui.painter(), r, ik, warna);
            ui.add_space(6.0);
        }
        ui.label(RichText::new(kap(judul)).font(f_judul(40.0)).color(pal().judul));
        if !penjelas.is_empty() {
            info(ui, penjelas);
        }
    });
    ui.add_space(14.0);
    // halaman sempit: maskot duduk di ujung kotaknya, bukan di ujung jendela
    let maks = if matches!(ik, Some((Ikon::Pesan | Ikon::Info, _))) { 520.0 } else { f32::INFINITY };
    crate::tema_hidup::hias_kepala(ui, ui.cursor().min.y, maks);
}

/// Tombol "i" kecil: arahkan kursor untuk membaca penjelasan.
pub fn info(ui: &mut egui::Ui, teks: &str) {
    if let Some(k) = ada("info") {
        return tema_kulit::info(ui, &k, teks);
    }
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.16);
    let k = egui::Rect::from_center_size(r.center() - Vec2::splat(1.5 * h), Vec2::splat(22.0 + 2.0 * h));
    let p = ui.painter();
    p.rect_filled(egui::Rect::from_center_size(r.center() + Vec2::splat(2.0), Vec2::splat(22.0)), 11.0, hitam());
    p.rect(k, 12.0, putih().lerp_to_gamma(stabilo(), h), Stroke::new(tebal(), hitam()), egui::StrokeKind::Inside);
    p.text(k.center(), egui::Align2::CENTER_CENTER, "i", if pal().jenis == Tema::Neo { f_judul(15.0) } else { f_tebal(14.0) }, hitam());
    resp.on_hover_ui(|ui| {
        ui.set_max_width(340.0);
        ui.label(RichText::new(teks).color(hitam()));
    });
}

/// Alas gelap untuk teks yang berdiri di atas gambar latar pilihan pemakai (tema Anime).
pub fn alas_gelap() -> Option<Color32> {
    (pal().id == "anime").then(|| Color32::from_rgba_unmultiplied(18, 17, 28, 178))
}

/// Label yang tetap terbaca di atas gambar latar. Di dalam panel atau di tema lain: label biasa.
pub fn label_latar(ui: &mut egui::Ui, teks: RichText) {
    match alas_gelap().filter(|_| DI_LATAR.get()) {
        Some(w) => {
            egui::Frame::new().fill(w).corner_radius(7).inner_margin(egui::Margin::symmetric(11, 6)).show(ui, |ui| ui.label(teks));
        }
        None => {
            ui.label(teks);
        }
    }
}

/// Judul kapital, kecuali tema berkulit yang hurufnya sudah berwatak sendiri.
pub fn kap(t: &str) -> String {
    if ada("panel").is_some() { t.to_string() } else { t.to_uppercase() }
}

/// Bayangan jendela dan kartu: keras untuk Neo, lembut untuk tema yang berbahan.
pub fn bayangan(geser: i8) -> egui::Shadow {
    if pal().jenis == Tema::Neo || ada("panel").is_none() {
        egui::Shadow { offset: [geser, geser], blur: 0, spread: 0, color: bayang() }
    } else {
        egui::Shadow { offset: [0, geser / 2 + 2], blur: 10 + geser as u8 * 2, spread: 0, color: bayang().gamma_multiply(0.45) }
    }
}
pub fn sudut() -> u8 {
    if pal().jenis == Tema::Neo { 2 } else if ada("panel").is_some() { 10 } else { pal().r.min(8) }
}
pub fn tepi() -> Stroke {
    if pal().jenis == Tema::Neo || ada("panel").is_none() { Stroke::new(tebal(), hitam()) } else { Stroke::new(1.0, hitam().gamma_multiply(0.35)) }
}

/// Judul kecil di dalam kotak.
pub fn sub(ui: &mut egui::Ui, teks: &str) {
    ui.label(RichText::new(kap(teks)).font(f_judul(19.0)).color(warna_teks()));
}

/// Tombol besar bergaris tebal dengan bayangan keras. Tekan = bayangan hilang.
pub fn tombol_warna(ui: &mut egui::Ui, aktif: bool, teks: &str, warna: Color32) -> bool {
    if let Some(k) = ada("utama") {
        return tema_kulit::tombol(ui, &k, "utama", aktif, teks);
    }
    if pal().jenis != Tema::Neo {
        return crate::tema_hidup::tombol_tema(ui, aktif, teks, warna, true);
    }
    let galley = ui.painter().layout_no_wrap(teks.to_uppercase(), f_tebal(14.0), hitam());
    let ukuran = Vec2::new(galley.size().x + 36.0, 40.0);
    let g = GESER as f32;
    let (rect, resp) = ui.allocate_exact_size(ukuran + Vec2::splat(g), if aktif { Sense::click() } else { Sense::hover() });
    let badan = egui::Rect::from_min_size(rect.min, ukuran);
    let ditekan = resp.is_pointer_button_down_on();
    let h = ui.ctx().animate_bool_with_time(resp.id, aktif && resp.hovered(), 0.14);
    let t = ui.ctx().animate_bool_with_time(resp.id.with("t"), ditekan, 0.06);
    // hover: badan naik sedikit, bayangan memanjang; tekan: badan turun menutup bayangan
    let angkat = 2.0 * h * (1.0 - t);
    let badan = badan.translate(Vec2::splat(g * t - angkat));
    let p = ui.painter();
    p.rect_filled(egui::Rect::from_min_size(rect.min + Vec2::splat(g), ukuran), 2.0, hitam());
    let isi = if !aktif { Color32::from_rgb(0xD0, 0xD0, 0xCB) } else { warna.lerp_to_gamma(Color32::WHITE, 0.25 * h) };
    p.rect(badan, 2.0, isi, Stroke::new(tebal(), hitam()), egui::StrokeKind::Inside);
    let warna_teks = if aktif { hitam() } else { redup() };
    p.galley_with_override_text_color(badan.center() - galley.size() / 2.0, galley, warna_teks);
    if aktif && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    aktif && resp.clicked()
}

pub fn tombol_utama(ui: &mut egui::Ui, aktif: bool, teks: &str) -> bool {
    tombol_warna(ui, aktif, teks, stabilo())
}

/// Label kecil berlatar warna (seperti "PAID" / "NEW" di referensi).
pub fn lencana(ui: &mut egui::Ui, teks: &str, warna: Color32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(teks.to_uppercase(), f_tebal(11.0), hitam());
    let (rect, resp) = ui.allocate_exact_size(galley.size() + Vec2::new(14.0, 6.0), Sense::hover());
    ui.painter().rect(rect, pal().rk, warna, Stroke::new(1.5, hitam()), egui::StrokeKind::Inside);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, hitam());
    resp
}

/// Item menu di sidebar hitam.
pub fn item_nav(ui: &mut egui::Ui, teks: &str, ik: Ikon, aktif: bool, ciut: f32) -> bool {
    if let Some(k) = ada("butir") {
        return tema_kulit::item_nav(ui, &k, teks, ik, aktif, ciut);
    }
    let lebar = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(lebar, 34.0), Sense::click());
    let ctx = ui.ctx().clone();
    let h = ctx.animate_bool_with_time(resp.id, resp.hovered(), 0.16);
    let a = ctx.animate_bool_with_time(resp.id.with("aktif"), aktif, 0.22);
    let p = ui.painter();
    // latar hover meluncur dari kiri
    if h > 0.0 && a < 1.0 {
        let mut r = rect;
        r.set_width(rect.width() * h);
        p.rect_filled(r, pal().r.min(12), side_lunak().gamma_multiply(1.0 - a));
    }
    if a > 0.0 {
        let r = rect.shrink2(Vec2::new(rect.width() * (1.0 - a) * 0.5, 0.0));
        if pal().jenis == Tema::Neo {
            p.rect_filled(r.translate(Vec2::splat(3.0 * a)), 2.0, side_aksen().gamma_multiply(a));
        }
        p.rect(r, pal().r.min(12), pal().side_aktif.gamma_multiply(a), Stroke::new(tebal(), side().gamma_multiply(a)), egui::StrokeKind::Inside);
    }
    // penanda stabilo di kiri saat hover
    if h > 0.0 && !aktif {
        p.rect_filled(egui::Rect::from_min_size(rect.min, Vec2::new(4.0 * h, rect.height())), 0.0, side_aksen());
    }
    let redup = side_teks().gamma_multiply(if pal().jenis == Tema::Neo { 0.69 } else { 0.85 });
    let warna = redup.lerp_to_gamma(side_teks(), h).lerp_to_gamma(pal().side_aktif_teks, a);
    let geser = 5.0 * h * (1.0 - a);
    let x_ikon = if ciut > 0.5 { rect.center().x } else { rect.min.x + 20.0 + geser };
    let kotak = egui::Rect::from_center_size(egui::pos2(x_ikon, rect.center().y), Vec2::splat(18.0));
    if aktif && pal().ikon.is_some() {
        crate::tema_hidup::ikon_tema(p, egui::Rect::from_center_size(kotak.center(), Vec2::splat(18.0 + 8.0 * a)));
    } else {
        ikon(p, kotak, ik, if !aktif { warna.lerp_to_gamma(side_aksen(), h) } else { pal().side_aktif_teks }, 1.8);
    }
    let alfa = (1.0 - ciut * 2.0).clamp(0.0, 1.0);
    if alfa > 0.0 {
        p.with_clip_rect(rect).text(egui::pos2(rect.min.x + 40.0 + geser, rect.center().y), egui::Align2::LEFT_CENTER, teks.to_uppercase(), f_tebal(12.5), warna.gamma_multiply(alfa));
    }
    if h > 0.0 {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let resp = if ciut > 0.5 { resp.on_hover_text(teks) } else { resp };
    resp.clicked()
}

/// Titik status + teks.
pub fn status(ui: &mut egui::Ui, siap: bool, teks: &str) {
    ui.horizontal(|ui| {
        lencana(ui, if siap { "siap" } else { "belum" }, if siap { hijau() } else { pink() });
        ui.label(teks);
    });
}

// ------------------------------------------------------------------ ikon
// Satu set ikon gambar sendiri: garis tebal, ujung siku, cocok dengan gaya brutal.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ikon {
    Beranda,
    Kaos,
    Kalender,
    Pena,
    Perbesar,
    Tukar,
    Toko,
    Gir,
    Info,
    Folder,
    Gambar,
    Pesan,
    Kuas,
    Agenda,
    Titik,
    Tapak,
}

pub fn ikon(p: &egui::Painter, r: egui::Rect, ik: Ikon, warna: Color32, tebal: f32) {
    use egui::pos2;
    let s = r.width().min(r.height()) / 24.0; // desain di kisi 24x24
    let o = r.center() - Vec2::splat(12.0 * s);
    let t = |x: f32, y: f32| pos2(o.x + x * s, o.y + y * s);
    let st = Stroke::new(tebal, warna);
    let garis = |pts: Vec<egui::Pos2>| p.add(egui::Shape::line(pts, st));
    let tutup = |pts: Vec<egui::Pos2>| p.add(egui::Shape::closed_line(pts, st));
    let kotak = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_stroke(egui::Rect::from_min_max(t(x0, y0), t(x1, y1)), 0.0, st, egui::StrokeKind::Middle)
    };
    match ik {
        Ikon::Pesan => {
            tutup(vec![t(3.0, 4.0), t(21.0, 4.0), t(21.0, 16.0), t(11.0, 16.0), t(6.0, 20.5), t(6.0, 16.0), t(3.0, 16.0)]);
            garis(vec![t(7.0, 8.5), t(17.0, 8.5)]);
            garis(vec![t(7.0, 12.0), t(14.0, 12.0)]);
        }
        Ikon::Kuas => {
            garis(vec![t(21.0, 3.0), t(11.0, 13.0)]);
            tutup(vec![t(11.0, 12.0), t(13.0, 14.5), t(10.0, 19.5), t(3.0, 21.0), t(5.0, 14.5)]);
        }
        Ikon::Beranda => {
            tutup(vec![t(3.0, 11.0), t(12.0, 3.5), t(21.0, 11.0), t(21.0, 21.0), t(3.0, 21.0)]);
            kotak(9.5, 14.0, 14.5, 21.0);
        }
        Ikon::Kaos => {
            tutup(vec![
                t(8.0, 3.0), t(12.0, 6.0), t(16.0, 3.0), t(22.0, 7.0), t(20.0, 12.5),
                t(17.5, 11.5), t(17.5, 21.5), t(6.5, 21.5), t(6.5, 11.5), t(4.0, 12.5), t(2.0, 7.0),
            ]);
            garis(vec![t(8.0, 3.0), t(9.0, 9.0), t(12.0, 6.0), t(15.0, 9.0), t(16.0, 3.0)]);
            garis(vec![t(12.0, 6.5), t(12.0, 21.0)]);
        }
        Ikon::Kalender => {
            kotak(3.0, 5.0, 21.0, 21.0);
            garis(vec![t(3.0, 10.0), t(21.0, 10.0)]);
            garis(vec![t(8.0, 2.5), t(8.0, 7.0)]);
            garis(vec![t(16.0, 2.5), t(16.0, 7.0)]);
            garis(vec![t(8.0, 15.5), t(11.0, 18.0), t(16.0, 13.0)]);
        }
        Ikon::Pena => {
            let kurva = egui::epaint::CubicBezierShape::from_points_stroke(
                [t(4.0, 19.0), t(8.0, 4.0), t(16.0, 20.0), t(20.0, 5.0)],
                false,
                Color32::TRANSPARENT,
                st,
            );
            p.add(kurva);
            for (x, y) in [(4.0, 19.0), (20.0, 5.0)] {
                p.rect_filled(egui::Rect::from_center_size(t(x, y), Vec2::splat(5.0 * s)), 0.0, warna);
            }
        }
        Ikon::Perbesar => {
            kotak(3.0, 13.0, 11.0, 21.0);
            garis(vec![t(3.0, 9.0), t(3.0, 3.0), t(21.0, 3.0), t(21.0, 21.0), t(15.0, 21.0)]);
            garis(vec![t(10.0, 14.0), t(17.0, 7.0)]);
            garis(vec![t(12.0, 7.0), t(17.0, 7.0), t(17.0, 12.0)]);
        }
        Ikon::Tukar => {
            garis(vec![t(3.0, 8.0), t(20.0, 8.0)]);
            garis(vec![t(15.5, 3.5), t(20.0, 8.0), t(15.5, 12.5)]);
            garis(vec![t(21.0, 16.0), t(4.0, 16.0)]);
            garis(vec![t(8.5, 11.5), t(4.0, 16.0), t(8.5, 20.5)]);
        }
        Ikon::Toko => {
            tutup(vec![t(2.5, 9.0), t(4.5, 3.5), t(19.5, 3.5), t(21.5, 9.0)]);
            garis(vec![t(4.0, 9.0), t(4.0, 21.0), t(20.0, 21.0), t(20.0, 9.0)]);
            kotak(9.5, 14.0, 14.5, 21.0);
        }
        Ikon::Gir => {
            p.circle_stroke(t(12.0, 12.0), 3.5 * s, st);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let (sn, cs) = a.sin_cos();
                garis(vec![t(12.0 + cs * 6.5, 12.0 + sn * 6.5), t(12.0 + cs * 9.5, 12.0 + sn * 9.5)]);
            }
            p.circle_stroke(t(12.0, 12.0), 6.5 * s, st);
        }
        Ikon::Info => {
            kotak(3.0, 3.0, 21.0, 21.0);
            p.rect_filled(egui::Rect::from_center_size(t(12.0, 7.5), Vec2::splat(3.0 * s)), 0.0, warna);
            garis(vec![t(12.0, 11.0), t(12.0, 17.5)]);
        }
        // titik yang mengecil ke kanan
        Ikon::Titik => {
            for (i, r) in [3.4f32, 2.6, 1.7, 0.9].into_iter().enumerate() {
                for j in 0..4 {
                    let geser = if j % 2 == 0 { 0.0 } else { -0.35 };
                    p.circle_filled(t(4.6 + i as f32 * 5.1, 4.4 + j as f32 * 5.1), (r + geser) * 0.72 * s, warna);
                }
            }
        }
        // tapak kaki kucing
        Ikon::Tapak => {
            for (x, y, r) in [(5.0, 11.0, 2.3f32), (9.3, 5.6, 2.6), (14.7, 5.6, 2.6), (19.0, 11.0, 2.3)] {
                p.circle_filled(t(x, y), r * s, warna);
            }
            for (x, y, r) in [(12.0, 15.0, 4.2f32), (9.2, 17.6, 3.2), (14.8, 17.6, 3.2)] {
                p.circle_filled(t(x, y), r * s, warna);
            }
        }
        // buku agenda: pembatas, tanda centang dan baris
        Ikon::Agenda => {
            kotak(4.0, 3.0, 20.0, 21.0);
            garis(vec![t(8.0, 3.0), t(8.0, 21.0)]);
            garis(vec![t(11.0, 9.5), t(12.8, 11.3), t(16.5, 7.0)]);
            garis(vec![t(11.0, 16.0), t(17.0, 16.0)]);
        }
        Ikon::Folder => {
            tutup(vec![t(2.5, 5.0), t(9.0, 5.0), t(11.0, 7.5), t(21.5, 7.5), t(21.5, 20.0), t(2.5, 20.0)]);
        }
        Ikon::Gambar => {
            kotak(3.0, 4.0, 21.0, 20.0);
            garis(vec![t(3.0, 17.0), t(9.0, 11.0), t(13.0, 15.0), t(16.0, 12.0), t(21.0, 17.0)]);
            p.circle_filled(t(16.0, 8.5), 1.8 * s, warna);
        }
    }
}

/// Ikon di kotak berwarna bergaris hitam (untuk kartu & kepala halaman).
pub fn ubin_ikon(p: &egui::Painter, r: egui::Rect, ik: Ikon, isi: Color32) {
    if ada("panel").is_some() && ik == Ikon::Kaos {
        return crate::tema_hidup::baju(p, r);
    }
    p.rect(r, pal().rk, isi, Stroke::new(tebal(), hitam()), egui::StrokeKind::Inside);
    if ik == Ikon::Kaos {
        crate::tema_hidup::baju(p, r.shrink(r.width() * 0.1));
        return;
    }
    ikon(p, r.shrink(r.width() * 0.2), ik, hitam(), 2.0);
}

/// Ikon aplikasi (RGBA): kotak stabilo bergaris hitam, huruf "I" hitam dengan bayangan ungu.
pub fn ikon_app(n: u32) -> Vec<u8> {
    let mut v = vec![0u8; (n * n * 4) as usize];
    let f = n as f32 / 32.0;
    let di = |x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32| x >= x0 * f && x < x1 * f && y >= y0 * f && y < y1 * f;
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let huruf = |dx: f32| {
                di(fx, fy, 10.0 + dx, 7.0 + dx, 22.0 + dx, 11.0 + dx)
                    || di(fx, fy, 14.0 + dx, 7.0 + dx, 18.0 + dx, 25.0 + dx)
                    || di(fx, fy, 10.0 + dx, 21.0 + dx, 22.0 + dx, 25.0 + dx)
            };
            let c: [u8; 4] = if !di(fx, fy, 1.0, 1.0, 31.0, 31.0) {
                [0, 0, 0, 0]
            } else if !di(fx, fy, 3.0, 3.0, 29.0, 29.0) {
                [10, 10, 10, 255]
            } else if huruf(0.0) {
                [10, 10, 10, 255]
            } else if huruf(2.0) {
                [0x9B, 0x5C, 0xFF, 255]
            } else {
                [0xD4, 0xFF, 0x1E, 255]
            };
            let i = ((y * n + x) * 4) as usize;
            v[i..i + 4].copy_from_slice(&c);
        }
    }
    v
}

// ------------------------------------------------------------------ kontrol kecil
// Pembungkus kontrol egui: tema berkulit memakai gambarnya, Neo tetap rupa egui biasa.

pub fn centang(ui: &mut egui::Ui, nilai: &mut bool, teks: &str) -> egui::Response {
    match ada("centang") {
        Some(k) => tema_kulit::centang(ui, &k, nilai, teks),
        None => ui.checkbox(nilai, teks),
    }
}

/// Kotak angka yang digeser atau diketik.
pub fn angka<N: egui::emath::Numeric>(ui: &mut egui::Ui, nilai: &mut N, laju: f64, batas: Option<std::ops::RangeInclusive<N>>, desimal: Option<usize>, akhiran: &str) -> egui::Response {
    if let Some(k) = ada("angka") {
        return tema_kulit::angka(ui, &k, nilai, laju, batas, desimal, akhiran);
    }
    let mut d = egui::DragValue::new(nilai).speed(laju).suffix(akhiran);
    if let Some(b) = batas {
        d = d.range(b);
    }
    if let Some(n) = desimal {
        d = d.fixed_decimals(n);
    }
    ui.add(d)
}

pub fn geser<N: egui::emath::Numeric>(ui: &mut egui::Ui, nilai: &mut N, batas: std::ops::RangeInclusive<N>, desimal: usize, akhiran: &str) -> egui::Response {
    match ada("slider") {
        Some(k) => tema_kulit::geser(ui, &k, nilai, batas, desimal, akhiran),
        None => ui.add(egui::Slider::new(nilai, batas).fixed_decimals(desimal).suffix(akhiran)),
    }
}

pub fn isian(ui: &mut egui::Ui, t: egui::TextEdit<'_>) -> egui::Response {
    match ada("isian") {
        Some(k) => tema_kulit::isian(ui, &k, t),
        None => ui.add(t),
    }
}

pub fn turun(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, lebar: f32, teks: &str, isi: impl FnOnce(&mut egui::Ui)) {
    match ada("turun") {
        Some(k) => tema_kulit::turun(ui, &k, id, lebar, teks, isi),
        None => {
            egui::ComboBox::from_id_salt(id).width(lebar).selected_text(RichText::new(teks).font(if lebar == 320.0 { FontId::proportional(14.5) } else { f_tebal(if lebar == 240.0 { 13.0 } else { 14.0 }) })).show_ui(ui, isi);
        }
    }
}

pub fn sedang_kerja() -> bool {
    crate::tema_hidup::suasana() == "kerja"
}

/// Deretan tab bergaris (seperti ALL / WOMEN / MEN di referensi). Yang terpilih hitam penuh.
pub fn pilihan<T: PartialEq + Clone>(ui: &mut egui::Ui, nilai: &mut T, opsi: &[(T, &str)]) -> bool {
    if let Some(k) = ada("opsi") {
        return tema_kulit::pilihan(ui, &k, nilai, opsi);
    }
    let mut berubah = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (v, teks) in opsi {
            let aktif = *nilai == *v;
            let galley = ui.painter().layout_no_wrap(teks.to_uppercase(), f_tebal(12.5), hitam());
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(galley.size().x + 28.0, 34.0), Sense::click());
            let isi = if aktif { hitam() } else if resp.hovered() { stabilo() } else { putih() };
            ui.painter().rect(rect, 0.0, isi, Stroke::new(tebal(), hitam()), egui::StrokeKind::Inside);
            ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, if aktif { putih() } else { hitam() });
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() && !aktif {
                *nilai = v.clone();
                berubah = true;
            }
            // garis tumpuk: geser 2px supaya garis antar tab tidak dobel
            ui.add_space(-tebal());
        }
    });
    berubah
}

/// Tombol sekunder: putih, garis tebal, bayangan kecil.
pub fn tombol(ui: &mut egui::Ui, teks: &str) -> bool {
    if let Some(k) = ada("kecil") {
        return tema_kulit::tombol(ui, &k, "kecil", true, teks);
    }
    if pal().jenis != Tema::Neo {
        return crate::tema_hidup::tombol_tema(ui, true, teks, putih(), false);
    }
    let galley = ui.painter().layout_no_wrap(teks.to_string(), f_tebal(13.0), hitam());
    let ukuran = Vec2::new(galley.size().x + 24.0, 32.0);
    let (rect, resp) = ui.allocate_exact_size(ukuran + Vec2::splat(3.0), Sense::click());
    let badan = egui::Rect::from_min_size(rect.min, ukuran);
    let ditekan = resp.is_pointer_button_down_on();
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.14);
    let t = ui.ctx().animate_bool_with_time(resp.id.with("t"), ditekan, 0.06);
    let angkat = 1.5 * h * (1.0 - t);
    let badan = badan.translate(Vec2::splat(3.0 * t - angkat));
    let p = ui.painter();
    p.rect_filled(egui::Rect::from_min_size(rect.min + Vec2::splat(3.0), ukuran), 1.0, hitam());
    p.rect(badan, 1.0, putih().lerp_to_gamma(stabilo(), h), Stroke::new(tebal(), hitam()), egui::StrokeKind::Inside);
    p.galley(badan.center() - galley.size() / 2.0, galley, hitam());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Label kolom kecil tebal.
pub fn label(ui: &mut egui::Ui, teks: &str) {
    ui.label(RichText::new(teks).font(f_tebal(13.0)).color(warna_teks()));
}

/// Judul langkah bernomor di dalam kotak (untuk alur berurutan).
pub fn langkah(ui: &mut egui::Ui, no: u32, teks: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
        ui.painter().rect_filled(r, pal().rk, hitam());
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, no.to_string(), f_judul(16.0), if pal().jenis == Tema::Neo { stabilo() } else { putih() });
        ui.label(RichText::new(kap(teks)).font(f_judul(19.0)).color(warna_teks()));
    });
    ui.add_space(6.0);
}

/// Baris kepala tabel: latar hitam, teks putih.
pub fn kepala_tabel(ui: &mut egui::Ui, kolom: &[&str]) {
    for k in kolom {
        ui.label(RichText::new(k.to_uppercase()).font(f_tebal(11.5)).color(redup()));
    }
    ui.end_row();
}

/// Jalur file/folder dalam kotak abu bergaris.
pub fn jalur(ui: &mut egui::Ui, teks: &str) {
    if let Some(k) = ada("jalur") {
        return tema_kulit::jalur(ui, &k, teks);
    }
    egui::Frame::new()
        .fill(lunak())
        .stroke(Stroke::new(1.0, hitam()))
        .inner_margin(Margin::symmetric(8, 4))
        .show(ui, |ui| {
            // jalur panjang dipotong di depan, lengkapnya saat kursor di atasnya
            let maks = ((ui.available_width() - 20.0) / 7.5).max(12.0) as usize;
            let n = teks.chars().count();
            let tampil = if n > maks { format!("…{}", teks.chars().skip(n - maks + 1).collect::<String>()) } else { teks.to_string() };
            ui.add(egui::Label::new(RichText::new(tampil).monospace().color(hitam())).truncate()).on_hover_text(teks);
        });
}

/// Chip kecil yang bisa dipilih (ukuran, nama panel). Terpilih = ungu.
pub fn chip(ui: &mut egui::Ui, teks: &str, aktif: bool) -> bool {
    if let Some(k) = ada("chip") {
        return tema_kulit::chip(ui, &k, teks, aktif, false);
    }
    let galley = ui.painter().layout_no_wrap(teks.to_uppercase(), f_tebal(12.0), hitam());
    let (rect, resp) = ui.allocate_exact_size(Vec2::new((galley.size().x + 18.0).max(34.0), 28.0), Sense::click());
    let isi = if aktif { ungu() } else if resp.hovered() { stabilo() } else { putih() };
    ui.painter().rect(rect, pal().rk, isi, Stroke::new(tebal(), hitam()), egui::StrokeKind::Inside);
    ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, if aktif { putih() } else { hitam() });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Chip pilihan yang belum ada pasangannya: pudar, tetap bisa diketuk.
pub fn chip_pudar(ui: &mut egui::Ui, teks: &str) -> bool {
    if let Some(k) = ada("chip") {
        return tema_kulit::chip(ui, &k, teks, false, true);
    }
    let redup = redup_panel().gamma_multiply(0.7);
    let galley = ui.painter().layout_no_wrap(teks.to_uppercase(), f_tebal(12.0), redup);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new((galley.size().x + 18.0).max(34.0), 28.0), Sense::click());
    let isi = if resp.hovered() { stabilo() } else { putih() };
    ui.painter().rect(rect, pal().rk, isi, Stroke::new(tebal(), redup), egui::StrokeKind::Inside);
    ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, if resp.hovered() { hitam() } else { redup });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Garis pemisah hitam tipis.
pub fn pemisah(ui: &mut egui::Ui) {
    if let Some(k) = ada("pemisah") {
        return tema_kulit::pemisah(ui, &k);
    }
    ui.add_space(10.0);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tebal()), Sense::hover());
    ui.painter().rect_filled(r, 0.0, hitam());
    ui.add_space(10.0);
}

/// Bilah progres tegas: kotak hitam, isi stabilo, persen + keterangan di tengah.
pub fn progres(ui: &mut egui::Ui, f: f32, teks: &str) {
    if let Some(k) = ada("progres") {
        return tema_kulit::progres(ui, &k, f, teks);
    }
    if pal().jenis != Tema::Neo {
        return crate::tema_hidup::progres_tema(ui, f, teks);
    }
    let lebar = ui.available_width().min(560.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(lebar, 30.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect.translate(Vec2::splat(3.0)), 0.0, hitam());
    p.rect_filled(rect, 0.0, putih());
    let f = f.clamp(0.0, 1.0);
    let isi = egui::Rect::from_min_size(rect.min, Vec2::new(rect.width() * f, rect.height()));
    p.rect_filled(isi, 0.0, stabilo());
    // garis miring bergerak supaya terlihat hidup walau persen belum berubah
    let t = ui.input(|i| i.time) as f32;
    let jarak = 14.0;
    let geser = (t * 30.0) % jarak;
    let mut x = isi.min.x - jarak + geser;
    while x < isi.max.x {
        let a = egui::pos2(x.max(isi.min.x), isi.max.y);
        let b = egui::pos2((x + 10.0).min(isi.max.x), isi.min.y);
        if b.x > a.x {
            p.line_segment([a, b], Stroke::new(2.0, Color32::from_rgba_unmultiplied(0, 0, 0, 28)));
        }
        x += jarak;
    }
    p.rect_stroke(rect, 0.0, Stroke::new(tebal(), hitam()), egui::StrokeKind::Inside);
    let tulisan = format!("{:.0}%   {}", f * 100.0, teks);
    p.text(rect.center(), egui::Align2::CENTER_CENTER, tulisan.to_uppercase(), f_tebal(12.5), hitam());
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
}

/// Roda warna: sudut = warna, jarak dari tengah = kepekatan; bilah di bawah = terang-gelap; kode hex.
pub fn roda_warna(ui: &mut egui::Ui, rgb: &mut [u8; 3]) -> bool {
    use egui::ecolor::Hsva;
    let mut ubah = false;
    let mut hsv = Hsva::from_srgb(*rgb);
    let d = 168.0;
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(d), Sense::click_and_drag());
    let c = r.center();
    let rad = d / 2.0 - 4.0;
    let p = ui.painter();
    // cakram: kipas segitiga, tengah putih -> tepi warna penuh (pada terang saat ini)
    let n = 96;
    let mut mesh = egui::Mesh::default();
    let tengah: Color32 = Hsva::new(0.0, 0.0, hsv.v, 1.0).into();
    mesh.colored_vertex(c, tengah);
    for i in 0..=n {
        let h = i as f32 / n as f32;
        let a = h * std::f32::consts::TAU;
        let col: Color32 = Hsva::new(h, 1.0, hsv.v, 1.0).into();
        mesh.colored_vertex(c + Vec2::new(a.cos(), -a.sin()) * rad, col);
    }
    for i in 0..n as u32 {
        mesh.add_triangle(0, 1 + i, 2 + i);
    }
    p.add(egui::Shape::mesh(mesh));
    p.circle_stroke(c, rad, Stroke::new(tebal(), hitam()));
    if let Some(pos) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.clicked() {
            let v = pos - c;
            let mut h = (-v.y).atan2(v.x) / std::f32::consts::TAU;
            if h < 0.0 {
                h += 1.0;
            }
            hsv.h = h;
            hsv.s = (v.length() / rad).clamp(0.0, 1.0);
            if hsv.v < 0.05 {
                hsv.v = 1.0;
            }
            ubah = true;
        }
    }
    // penanda posisi
    let a = hsv.h * std::f32::consts::TAU;
    let titik = c + Vec2::new(a.cos(), -a.sin()) * rad * hsv.s;
    p.circle(titik, 7.0, Color32::from(hsv), Stroke::new(2.5, hitam()));
    p.circle_stroke(titik, 9.0, Stroke::new(1.5, putih()));
    ui.horizontal(|ui| {
        ui.label("Terang");
        let r = if ada("slider").is_some() { geser(ui, &mut hsv.v, 0.0..=1.0, 2, "") } else { ui.add(egui::Slider::new(&mut hsv.v, 0.0..=1.0).show_value(false)) };
        if r.changed() {
            ubah = true;
        }
    });
    if ubah {
        let s = hsv.to_srgb();
        *rgb = [s[0], s[1], s[2]];
    }
    ui.horizontal(|ui| {
        let (sw, _) = ui.allocate_exact_size(Vec2::new(34.0, 22.0), Sense::hover());
        ui.painter().rect(sw, 0.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]), Stroke::new(1.5, hitam()), egui::StrokeKind::Inside);
        let mut hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
        let lama = hex.clone();
        isian(ui, egui::TextEdit::singleline(&mut hex).desired_width(86.0).font(egui::TextStyle::Monospace));
        if hex != lama {
            let t = hex.trim().trim_start_matches('#');
            if t.len() == 6 {
                if let Ok(v) = u32::from_str_radix(t, 16) {
                    *rgb = [(v >> 16) as u8, (v >> 8) as u8, v as u8];
                    ubah = true;
                }
            }
        }
    });
    ubah
}

/// Panel gambar sendiri (kolom kiri/kanan halaman).
pub fn panel(p: &egui::Painter, r: egui::Rect) {
    crate::tema_hidup::panel(p, r);
}

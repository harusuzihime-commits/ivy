//! Kucing kecil yang mengikuti mouse di seluruh desktop (dipakai Ivy Pet).
//! Jendelanya tembus klik dan panah Windows tetap tampil. Keyboard tidak pernah dibaca: yang dilihat hanya
//! "ada masukan yang bukan dari mouse", lewat jam masukan terakhir milik Windows.

use super::*;
use crate::kucing_gambar::{self as gambar, Aksi as A, Keadaan, Pose};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const UKURAN: [f32; 3] = [100.0, 132.0, 172.0];

#[derive(Default)]
struct Mau { aktif: bool, hewan: String, ukuran: usize, jalan: bool }
#[derive(Default)]
pub struct Ekor { mau: Arc<Mutex<Mau>> }
impl Ekor {
    pub fn atur(&self, s: &crate::data::Kursor) {
        let mut m = self.mau.lock().unwrap_or_else(|e| e.into_inner());
        (m.aktif, m.ukuran) = (s.kucing, s.ukuran);
        if m.hewan != s.hewan { m.hewan.clone_from(&s.hewan) }
        if m.aktif && !m.jalan {
            m.jalan = true;
            let mau = self.mau.clone();
            std::thread::spawn(move || {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| utas(&mau)));
                let mut m = mau.lock().unwrap_or_else(|e| e.into_inner());
                // gagal: biarkan `jalan` supaya tidak dicoba terus-menerus
                match r { Ok(Ok(())) => m.jalan = false, Ok(Err(e)) => crate::lapor::catat(format!("Kursor: {e:#}")), Err(_) => {} }
            });
        }
    }
}

fn utas(mau: &Mutex<Mau>) -> anyhow::Result<()> {
    use A::*;
    daftar_kelas();
    let awal = Instant::now();
    let mut lapis: Option<Lapis> = None;
    let (mut a, mut mulai) = (Senang, 0.0f64);
    let (mut dari, mut kini) = (Pose::default(), Pose::default());
    let (mut pos, mut laju, mut hadap, mut fase) = ((0.0f32, 0.0f32), 0.0f32, 1.0f32, 0.0f32);
    let (mut lalu, mut m_lalu, mut masuk_lalu) = (0.0f64, Titik::default(), 0u32);
    let (mut sibuk, mut mouse_akhir, mut ketik_akhir) = (0.0f64, 0.0f64, -9.0f64);
    let (mut mengejar, mut tekan_lalu, mut kiri, mut ulah) = (false, false, false, 0usize);
    let mut klik: Vec<f64> = Vec::new();
    let (mut lukis_lagi, mut cek, mut sembunyi) = (0.0f64, 0.0f64, false);
    let mut letak = (i32::MIN, 0);
    let mut jeda = 16u32;
    let mut rapat = Rapat::default();
    loop {
        unsafe {
            MsgWaitForMultipleObjects(0, std::ptr::null(), 0, jeda, 0x04FF);
            let mut m: Msg = std::mem::zeroed();
            while PeekMessageW(&mut m, 0, 0, 0, 1) != 0 { TranslateMessage(&m); DispatchMessageW(&m); }
        }
        let (kar, ukuran) = {
            let mut m = mau.lock().unwrap_or_else(|e| e.into_inner());
            if !m.aktif { m.jalan = false; return Ok(()) }
            (gambar::karakter(&m.hewan), m.ukuran.min(2))
        };
        let now = awal.elapsed().as_secs_f64();
        let dt = (now - lalu).min(0.05) as f32;
        lalu = now;
        let dpi = unsafe { GetDpiForSystem() }.max(96) as f32 / 96.0;
        let sisi = (UKURAN[ukuran] * dpi).round() as usize;
        let skala = sisi as f32 / 120.0;
        let mut m = Titik::default();
        unsafe { GetCursorPos(&mut m) };
        let baru_muncul = lapis.as_ref().is_none_or(|l| l.sisi != sisi);
        if baru_muncul {
            lapis = Some(Lapis::tembus(sisi)?);
            pos = (m.x as f32 + 60.0 * skala, m.y as f32 + 60.0 * skala);
            (a, mulai, m_lalu, sibuk, lukis_lagi) = (Senang, now, m, now, 0.0);
        }
        let l = lapis.as_mut().unwrap();
        if now > cek || baru_muncul {
            cek = now + 0.5;
            let penuh = layar_penuh();
            if penuh != sembunyi || baru_muncul {
                sembunyi = penuh;
                unsafe { ShowWindow(l.h, if penuh { 0 } else { 4 }) };
            }
        }
        if sembunyi { rapat.atur(false); jeda = 500; continue }

        // ---- masukan
        let gerak = m != m_lalu;
        m_lalu = m;
        let turun = [1, 2].iter().any(|&t| unsafe { GetAsyncKeyState(t) } as u16 & 0x8000 != 0);
        let tekan = turun && !tekan_lalu;
        if gerak || turun || tekan_lalu { mouse_akhir = now }
        tekan_lalu = turun;
        let mut p = [8u32, 0];
        unsafe { GetLastInputInfo(&mut p) };
        if p[1] != masuk_lalu {
            // ada masukan, dan mouse sedang tidak bergerak atau ditekan: orangnya mengetik
            if masuk_lalu != 0 && now - mouse_akhir > 0.12 { ketik_akhir = now }
            masuk_lalu = p[1];
        }
        if gerak || turun || now - ketik_akhir < 0.1 { sibuk = now }
        let ganda = tekan && klik.last().is_some_and(|k| now - k < 0.35);
        if tekan { klik.push(now) }
        klik.retain(|k| now - k < 1.4);

        // ---- berdiri di samping penunjuk, tidak pernah tepat di bawahnya
        let (mx, my) = (m.x as f32, m.y as f32);
        let kerja = layar(mx, my).0;
        let (kl, kt, kr, kb) = (kerja.l as f32, kerja.t as f32, kerja.r as f32, kerja.b as f32);
        let (jarak, pinggir) = (58.0 * skala, 34.0 * skala);
        let mut arah = if pos.0 < mx { -1.0 } else { 1.0 };
        if mx + arah * jarak < kl + pinggir { arah = 1.0 } else if mx + arah * jarak > kr - pinggir { arah = -1.0 }
        let tuju = (mx + arah * jarak, (my + 34.0 * skala).clamp(kt + 62.0 * skala, kb - 12.0 * skala));
        let sela = (tuju.0 - pos.0, tuju.1 - pos.1);
        let jauh = sela.0.hypot(sela.1);
        let di_badan = (mx - pos.0).abs() < 27.0 * skala && (my - pos.1 + 34.0 * skala).abs() < 38.0 * skala;
        let umur = (now - mulai) as f32;
        let selesai = a.lama().is_some_and(|l| umur >= l);
        let diam = (now - sibuk) as f32;
        if jauh > 52.0 * skala && !di_badan { mengejar = true }
        if jauh < 4.0 || di_badan || a == Pusing && !selesai { mengejar = false }
        let tertahan = match a { Pusing | Senang => !selesai, Regang => umur < 0.7, _ => false };
        let mut baru = a;
        if klik.len() >= 6 && a != Pusing {
            klik.clear();
            baru = Pusing;
        } else if tekan && !mengejar && !tertahan {
            kiri = !kiri;
            baru = if di_badan { Dengkur } else if ganda { TepukDua } else if kiri { TepukKiri } else { TepukKanan };
        } else if mengejar && !tertahan {
            baru = if a == Tidur && umur > 4.0 { Regang } else if turun { Seret } else if laju > 230.0 * skala { Lari } else { Jalan };
        } else if now - ketik_akhir < 0.9 && !tertahan {
            baru = Ketik;
        } else if selesai || matches!(a, Ketik | Jalan | Lari | Seret) {
            baru = if a == Intai { Terkam } else { Diam };
        } else if a.lama().is_none() {
            baru = if diam > 32.0 { Tidur } else if diam > 24.0 { Rebah } else if a == Duduk && umur > 5.0 && diam > 5.0 {
                ulah += 1;
                [Regang, Makan, Dengkur, Intai, Meong][ulah % 5]
            } else if diam > 1.6 { Duduk } else if matches!(a, Tidur | Rebah) { Diam } else { a };
        }
        if baru != a {
            dari = kini;
            for v in [&mut dari.putar, &mut dari.guling] { *v = (*v + PI).rem_euclid(TAU) - PI }
            (a, mulai, lukis_lagi) = (baru, now, 0.0);
        }

        // ---- gerak
        let ingin = if mengejar && matches!(a, Jalan | Lari | Seret) { (jauh * 5.5).clamp(70.0 * skala, 1500.0 * dpi) } else { 0.0 };
        laju += (ingin - laju) * (1.0 - (-dt * 12.0).exp());
        if ingin > 0.0 {
            let langkah = (laju * dt).min(jauh);
            pos = (pos.0 + sela.0 / jauh.max(0.01) * langkah, pos.1 + sela.1 / jauh.max(0.01) * langkah);
            let panjang = if a == Lari { 95.0 } else { 34.0 } * skala;
            fase = (fase + (langkah / panjang).min(dt * 3.4)).fract();
        }
        let ingin_hadap = if ingin > 0.0 { (sela.1 * 2.0).atan2(sela.0) } else if matches!(a, Pusing | Senang) { FRAC_PI_2 } else if mx > pos.0 { 0.95 } else { PI - 0.95 };
        let putar = (ingin_hadap - hadap + PI).rem_euclid(TAU) - PI;
        hadap += putar * (1.0 - (-dt * 11.0).exp());

        // ---- gambar: penuh saat bergerak, jarang saat tenang
        let umur = (now - mulai) as f32;
        let cepat = ingin > 0.0 || laju > 5.0 || putar.abs() > 0.02 || umur < 0.3 || matches!(a, TepukKiri | TepukKanan | TepukDua | Terkam);
        if now >= lukis_lagi {
            lukis_lagi = now + if cepat { 0.038 } else if a.lama().is_some() || a == Ketik { 0.045 } else if a == Tidur { 0.16 } else { 0.1 };
            let f = (umur / 0.2).clamp(0.0, 1.0);
            kini = dari.campur(gambar::pose(a, umur, fase, 0.0), f * f * (3.0 - 2.0 * f));
            // sedang mengetik: melihat ke keyboard
            let v = if a == Ketik { (0.0, 1.0) } else { ((mx - pos.0) / (90.0 * skala), (my - pos.1 + 34.0 * skala) / (90.0 * skala)) };
            let isi = gambar::lukis(&Keadaan { kar, aksi: a, t: umur, hadap, lirik: [-v.0.clamp(-1.0, 1.0), -v.1.clamp(-1.0, 1.0)], fase }, &kini, sisi);
            for (t, c) in l.titik().iter_mut().zip(isi.chunks_exact(4)) { *t = u32::from_le_bytes([c[2], c[1], c[0], c[3]]) }
            letak = (i32::MIN, 0);
        }
        // letaknya digeser lebih sering daripada gambarnya: mulus tapi hemat
        let ke = ((pos.0 - gambar::SETENGAH * skala).round() as i32, (pos.1 - gambar::PIJAK * skala).round() as i32);
        if ke != letak {
            letak = ke;
            l.tempel(ke.0, ke.1, sisi as i32);
        }
        rapat.atur(cepat);
        jeda = if cepat { 14 } else if a == Tidur { 60 } else { 30 };
    }
}

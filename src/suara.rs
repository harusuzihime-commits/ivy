//! Suara pet buatan sendiri: tiap kejadian bisa diisi rekaman atau berkas audio. Bawaannya hening, Ivy tidak membawa suara apa pun.
//! Diputar dan direkam lewat MCI milik Windows di satu utas khusus (alat MCI hanya bisa dipakai dari utas yang membukanya).

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::{Duration, Instant};

pub struct Slot { pub id: &'static str, pub judul: &'static str, pub kapan: &'static str, jeda: f32 }
pub const SLOT: [Slot; 17] = [
    Slot { id: "klik", judul: "Diklik", kapan: "Kucingnya diklik", jeda: 0.25 },
    Slot { id: "angkat", judul: "Diangkat", kapan: "Mulai ditarik dengan mouse", jeda: 0.6 },
    Slot { id: "lempar", judul: "Dilempar", kapan: "Dilepas sambil diayun", jeda: 0.4 },
    Slot { id: "nempel", judul: "Nempel di tembok", kapan: "Dilempar kencang ke samping layar", jeda: 0.8 },
    Slot { id: "jatuh", judul: "Mendarat", kapan: "Sampai di lantai atau di atas jendela", jeda: 0.6 },
    Slot { id: "elus", judul: "Dielus", kapan: "Mouse digosok di badannya", jeda: 3.0 },
    Slot { id: "kaget", judul: "Kaget", kapan: "Dibangunkan atau ditabrak teman", jeda: 1.0 },
    Slot { id: "pukul", judul: "Memukul mainan", kapan: "Berhasil mengejar mainannya", jeda: 0.4 },
    Slot { id: "penyet", judul: "Mainan penyet", kapan: "Mainan dipencet atau terbentur keras", jeda: 0.2 },
    Slot { id: "tarung", judul: "Tarung", kapan: "Kucing saling pukul", jeda: 0.3 },
    Slot { id: "mesra", judul: "Romantis", kapan: "Dua kucing tempel pipi", jeda: 3.0 },
    Slot { id: "makan", judul: "Makan", kapan: "Mulai makan", jeda: 4.0 },
    Slot { id: "tidur", judul: "Tidur", kapan: "Mulai tidur", jeda: 10.0 },
    Slot { id: "iseng", judul: "Bunyi sendiri", kapan: "Sesekali, paling sering semenit sekali", jeda: 60.0 },
    Slot { id: "sapa", judul: "Sapaan besar", kapan: "Muncul besar saat komputer didiamkan", jeda: 5.0 },
    Slot { id: "beres", judul: "Antrian selesai", kapan: "Semua pekerjaan berhasil", jeda: 2.0 },
    Slot { id: "gagal", judul: "Antrian gagal", kapan: "Ada pekerjaan yang gagal", jeda: 2.0 },
];
/// Berkas yang diterima. m4a dan aac (rekaman HP) diubah dulu ke wav karena MCI tidak bisa memutarnya.
pub const EKSTENSI: [&str; 5] = ["wav", "mp3", "m4a", "aac", "wma"];
/// Rekaman berhenti sendiri, dan berkas panjang hanya diputar awalnya (detik).
pub const TERLAMA: f32 = 10.0;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Setelan {
    pub aktif: bool,
    pub volume: f64,
    /// kejadian -> (nama berkas di data/suara, nama yang ditampilkan)
    pub berkas: BTreeMap<String, (String, String)>,
}
impl Default for Setelan {
    fn default() -> Self { Setelan { aktif: true, volume: 80.0, berkas: BTreeMap::new() } }
}

pub fn longgar<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Setelan, D::Error> {
    Ok(serde_json::from_value(serde_json::Value::deserialize(d)?).unwrap_or_default())
}

enum Perintah { Putar(String, PathBuf, f64), Lepas(String, mpsc::Sender<()>), Rekam(String, PathBuf), Selesai }
#[derive(Default)]
struct Keadaan {
    dir: PathBuf,
    s: Setelan,
    akhir: HashMap<String, Instant>,
    /// sedang merekam: kejadian, mulainya, dan keras suaranya (0-1)
    rekam: Option<(String, Instant, f32)>,
    hasil: Vec<(String, String)>,
    galat: Option<String>,
}
fn keadaan() -> std::sync::MutexGuard<'static, Keadaan> {
    static K: OnceLock<Mutex<Keadaan>> = OnceLock::new();
    K.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}
fn kirim(p: Perintah) {
    static T: OnceLock<Mutex<mpsc::Sender<Perintah>>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let (t, r) = mpsc::channel();
        std::thread::spawn(move || utas(r));
        Mutex::new(t)
    });
    let _ = t.lock().unwrap_or_else(|e| e.into_inner()).send(p);
}

/// Samakan dengan setelan.
pub fn atur(data: &Path, s: &Setelan) {
    let mut k = keadaan();
    if k.dir.as_os_str().is_empty() { k.dir = data.join("suara") }
    if k.s != *s { k.s = s.clone() }
}
/// Bunyikan kalau kejadian ini sudah diisi. Aman dipanggil dari utas mana pun.
pub fn bunyi(id: &str) {
    let (f, v) = {
        let mut k = keadaan();
        if !k.s.aktif || k.rekam.is_some() { return }
        let Some(f) = k.s.berkas.get(id).map(|b| k.dir.join(&b.0)) else { return };
        let jeda = SLOT.iter().find(|s| s.id == id).map_or(0.5, |s| s.jeda);
        if k.akhir.get(id).is_some_and(|t| t.elapsed().as_secs_f32() < jeda) { return }
        k.akhir.insert(id.into(), Instant::now());
        (f, k.s.volume)
    };
    kirim(Perintah::Putar(id.into(), f, v));
}
/// Tombol Putar: tetap berbunyi walau suaranya sedang dimatikan.
pub fn coba(id: &str) {
    let Some((f, v)) = ({ let k = keadaan(); k.s.berkas.get(id).map(|b| (k.dir.join(&b.0), k.s.volume)) }) else { return };
    kirim(Perintah::Putar(id.into(), f, v));
}
fn lepas(id: &str) {
    let (t, r) = mpsc::channel();
    kirim(Perintah::Lepas(id.into(), t));
    let _ = r.recv_timeout(Duration::from_secs(2));
}
fn buang(id: &str, kecuali: &str) {
    let dir = keadaan().dir.clone();
    for e in EKSTENSI {
        let n = format!("{id}.{e}");
        if n != kecuali { let _ = std::fs::remove_file(dir.join(n)); }
    }
}
/// Salin berkas pilihan pemakai ke data/suara.
pub fn unggah(s: &mut Setelan, id: &str, f: &Path) -> anyhow::Result<()> {
    let e = f.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    anyhow::ensure!(EKSTENSI.contains(&e.as_str()), "Berkas .{e} belum bisa diputar. Pakai mp3, wav, m4a, atau wma.");
    lepas(id);
    let dir = keadaan().dir.clone();
    std::fs::create_dir_all(&dir)?;
    let ubah = matches!(e.as_str(), "m4a" | "aac");
    let n = format!("{id}.{}", if ubah { "wav" } else { &e });
    if ubah {
        let g = f.to_path_buf();
        let b = std::thread::spawn(move || ke_wav(&g)).join().map_err(|_| anyhow::anyhow!("Berkas ini tidak bisa dibaca."))??;
        std::fs::write(dir.join(&n), rapikan(&b)?)?;
    } else if f != dir.join(&n) {
        std::fs::copy(f, dir.join(&n))?;
    }
    buang(id, &n);
    s.berkas.insert(id.into(), (n, f.file_name().map_or(String::new(), |n| n.to_string_lossy().into())));
    keadaan().s = s.clone();
    Ok(())
}
pub fn hapus(s: &mut Setelan, id: &str) {
    lepas(id);
    buang(id, "");
    s.berkas.remove(id);
}
pub fn rekam(id: &str) {
    let f = { let mut k = keadaan(); k.galat = None; k.dir.join(format!("{id}.wav")) };
    kirim(Perintah::Rekam(id.into(), f));
}
pub fn selesai() { kirim(Perintah::Selesai) }
/// (kejadian, detik, keras suara) selama merekam.
pub fn merekam() -> Option<(String, f32, f32)> {
    keadaan().rekam.as_ref().map(|r| (r.0.clone(), r.1.elapsed().as_secs_f32(), r.2))
}
pub fn galat() -> Option<String> { keadaan().galat.clone() }
/// Rekaman yang baru jadi, untuk dimasukkan ke setelan.
pub fn ambil_hasil(s: &mut Setelan) -> bool {
    let h = std::mem::take(&mut keadaan().hasil);
    for (id, n) in &h {
        buang(id, n);
        s.berkas.insert(id.clone(), (n.clone(), "Rekaman sendiri".into()));
    }
    if !h.is_empty() { keadaan().s = s.clone() }
    !h.is_empty()
}

#[link(name = "winmm")]
unsafe extern "system" {
    fn mciSendStringW(p: *const u16, b: *mut u16, n: u32, h: isize) -> u32;
    fn mciGetErrorStringW(e: u32, b: *mut u16, n: u32) -> i32;
}
fn mci(p: &str) -> Result<String, String> {
    let w: Vec<u16> = p.encode_utf16().chain([0]).collect();
    let mut b = [0u16; 256];
    let teks = |b: &[u16]| String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]);
    match unsafe { mciSendStringW(w.as_ptr(), b.as_mut_ptr(), 256, 0) } {
        0 => Ok(teks(&b)),
        e => { unsafe { mciGetErrorStringW(e, b.as_mut_ptr(), 256) }; Err(teks(&b)) }
    }
}

fn utas(r: mpsc::Receiver<Perintah>) {
    let mut buka: HashSet<String> = HashSet::new();
    let mut tujuan: Option<(String, PathBuf)> = None;
    loop {
        // selama merekam: perbarui keras suaranya, dan berhenti sendiri kalau sudah terlalu lama
        let p = if tujuan.is_some() { r.recv_timeout(Duration::from_millis(50)) } else { r.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected) };
        match p {
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let keras = mci("status rekam level").ok().and_then(|l| l.trim().parse::<f32>().ok()).unwrap_or(0.0);
                let lewat = { let mut k = keadaan(); k.rekam.as_mut().is_none_or(|m| { m.2 = (keras / 100.0).clamp(0.0, 1.0); m.1.elapsed().as_secs_f32() >= TERLAMA }) };
                if lewat { tutup_rekam(&mut tujuan) }
            }
            Ok(Perintah::Putar(id, f, v)) => {
                if !buka.contains(&id) {
                    match mci(&format!("open \"{}\" type mpegvideo alias s_{id}", f.display())) {
                        Ok(_) => { buka.insert(id.clone()); let _ = mci(&format!("set s_{id} time format milliseconds")); }
                        Err(e) => { keadaan().galat = Some(format!("Suara tidak bisa diputar: {e}")); crate::lapor::catat(format!("Suara {id}: {e}")); continue }
                    }
                }
                let _ = mci(&format!("setaudio s_{id} volume to {}", (v * 10.0) as u32));
                let panjang = mci(&format!("status s_{id} length")).ok().and_then(|p| p.trim().parse::<u32>().ok()).unwrap_or(0);
                let batas = (TERLAMA * 1000.0) as u32;
                let sampai = if panjang > batas { format!(" to {batas}") } else { String::new() };
                if let Err(e) = mci(&format!("play s_{id} from 0{sampai}")) {
                    crate::lapor::catat(format!("Suara {id}: {e}"));
                    let _ = mci(&format!("close s_{id}"));
                    buka.remove(&id);
                }
            }
            Ok(Perintah::Lepas(id, t)) => {
                if buka.remove(&id) { let _ = mci(&format!("close s_{id}")); }
                let _ = t.send(());
            }
            Ok(Perintah::Rekam(id, f)) => {
                tutup_rekam(&mut tujuan);
                if buka.remove(&id) { let _ = mci(&format!("close s_{id}")); }
                let hasil = mci("open new type waveaudio alias rekam").and_then(|_| {
                    let _ = mci("set rekam bitspersample 16 channels 1 samplespersec 44100 bytespersec 88200 alignment 2");
                    mci("record rekam")
                });
                match hasil {
                    Ok(_) => { keadaan().rekam = Some((id.clone(), Instant::now(), 0.0)); tujuan = Some((id, f)) }
                    Err(e) => { let _ = mci("close rekam"); keadaan().galat = Some(format!("Tidak bisa merekam: {e} Cek mikrofonnya sudah tercolok dan diizinkan di Setelan Windows.")) }
                }
            }
            Ok(Perintah::Selesai) => tutup_rekam(&mut tujuan),
        }
    }
}
fn tutup_rekam(tujuan: &mut Option<(String, PathBuf)>) {
    let Some((id, f)) = tujuan.take() else { return };
    let _ = mci("stop rekam");
    let mentah = f.with_file_name("rekam.tmp.wav");
    let hasil = std::fs::create_dir_all(f.parent().unwrap_or(Path::new("."))).map_err(|e| e.to_string())
        .and_then(|_| mci(&format!("save rekam \"{}\"", mentah.display())));
    let _ = mci("close rekam");
    let hasil = hasil.map_err(anyhow::Error::msg).and_then(|_| rapikan(&std::fs::read(&mentah)?)).and_then(|b| Ok(std::fs::write(&f, b)?));
    let _ = std::fs::remove_file(&mentah);
    let mut k = keadaan();
    k.rekam = None;
    match hasil {
        Ok(_) => k.hasil.push((id.clone(), format!("{id}.wav"))),
        Err(e) => k.galat = Some(e.to_string()),
    }
}

/// Baca berkas audio apa pun yang dikenal Windows jadi WAV 16 bit, paling lama `TERLAMA` detik. Panggil dari utas sendiri.
/// Media Foundation dimuat saat dipakai saja: Windows edisi N tidak punya, dan Ivy harus tetap bisa dibuka di sana.
fn ke_wav(f: &Path) -> anyhow::Result<Vec<u8>> {
    use windows::core::{s, w, HRESULT, HSTRING, PCWSTR};
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    type Mulai = unsafe extern "system" fn(u32, u32) -> HRESULT;
    type Jenis = unsafe extern "system" fn(*mut Option<IMFMediaType>) -> HRESULT;
    type Pembaca = unsafe extern "system" fn(PCWSTR, *mut core::ffi::c_void, *mut Option<IMFSourceReader>) -> HRESULT;
    let kosong = || anyhow::anyhow!("Berkas ini tidak bisa dibaca. Coba ubah ke mp3 dulu.");
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let (plat, baca) = (LoadLibraryW(w!("mfplat.dll")), LoadLibraryW(w!("mfreadwrite.dll")));
        let (Ok(plat), Ok(baca)) = (plat, baca) else { anyhow::bail!("Windows ini tidak punya pembaca m4a. Ubah ke mp3 dulu.") };
        let (Some(a), Some(b), Some(c)) = (GetProcAddress(plat, s!("MFStartup")), GetProcAddress(plat, s!("MFCreateMediaType")), GetProcAddress(baca, s!("MFCreateSourceReaderFromURL"))) else { return Err(kosong()) };
        let (mulai, jenis, pembaca): (Mulai, Jenis, Pembaca) = (std::mem::transmute(a), std::mem::transmute(b), std::mem::transmute(c));
        mulai(MF_VERSION, MFSTARTUP_LITE).ok()?;
        let mut r = None;
        pembaca(PCWSTR(HSTRING::from(f.as_os_str()).as_ptr()), std::ptr::null_mut(), &mut r).ok().map_err(|_| kosong())?;
        let mut t = None;
        jenis(&mut t).ok()?;
        let (r, t) = (r.ok_or_else(kosong)?, t.ok_or_else(kosong)?);
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
        t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
        let jalur = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
        r.SetCurrentMediaType(jalur, None, &t).map_err(|_| kosong())?;
        let k = r.GetCurrentMediaType(jalur)?;
        let (sal, laju) = (k.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)?, k.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?);
        let paling = (TERLAMA * laju as f32) as usize * sal as usize * 2;
        let mut isi: Vec<u8> = Vec::new();
        while isi.len() < paling {
            let (mut tanda, mut s) = (0u32, None);
            r.ReadSample(jalur, 0, None, Some(&mut tanda), None, Some(&mut s))?;
            if let Some(s) = s {
                let b = s.ConvertToContiguousBuffer()?;
                let (mut p, mut n) = (std::ptr::null_mut(), 0u32);
                b.Lock(&mut p, None, Some(&mut n))?;
                isi.extend_from_slice(std::slice::from_raw_parts(p, n as usize));
                b.Unlock()?;
            }
            if tanda & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 { break }
        }
        isi.truncate(paling);
        Ok(bungkus(&isi, sal as u16, laju))
    }
}
/// Kepala WAV 16 bit + isinya.
fn bungkus(isi: &[u8], saluran: u16, laju: u32) -> Vec<u8> {
    let mut o = Vec::with_capacity(44 + isi.len());
    for x in [&b"RIFF"[..], &(36 + isi.len() as u32).to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes(), &1u16.to_le_bytes(), &saluran.to_le_bytes(), &laju.to_le_bytes(), &(laju * 2 * saluran as u32).to_le_bytes(), &(2 * saluran).to_le_bytes(), &16u16.to_le_bytes(), b"data", &(isi.len() as u32).to_le_bytes(), isi] { o.extend_from_slice(x) }
    o
}

/// Buang bagian hening di awal dan akhir, lalu keraskan sampai pas. WAV 16 bit.
fn rapikan(b: &[u8]) -> anyhow::Result<Vec<u8>> {
    let u32le = |i: usize| b.get(i..i + 4).map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
    let (mut i, mut laju, mut saluran, mut bit, mut isi) = (12, 44100usize, 1usize, 16usize, &b[0..0]);
    while i + 8 <= b.len() {
        let n = u32le(i + 4);
        match &b[i..i + 4] {
            b"fmt " => { saluran = b[i + 10] as usize; laju = u32le(i + 12); bit = b[i + 22] as usize }
            b"data" => { isi = &b[i + 8..(i + 8 + n).min(b.len())]; break }
            _ => {}
        }
        i += 8 + n + (n & 1);
    }
    anyhow::ensure!(bit == 16 && saluran > 0, "Rekaman mikrofon ini belum didukung ({bit} bit).");
    let s: Vec<f32> = isi.chunks_exact(2 * saluran).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect();
    let puncak = s.iter().fold(0.0f32, |a, x| a.max(x.abs()));
    anyhow::ensure!(puncak > 0.01, "Tidak ada suara yang terekam. Cek mikrofonnya, lalu coba lagi.");
    let ambang = puncak * 0.08;
    let sela = laju / 25;
    let a = s.iter().position(|x| x.abs() > ambang).unwrap_or(0).saturating_sub(sela);
    let z = (s.iter().rposition(|x| x.abs() > ambang).unwrap_or(s.len() - 1) + sela * 3).min(s.len());
    let (s, keras, tepi) = (&s[a..z], (0.9 / puncak).min(14.0), (laju / 100).max(1));
    let n = s.len();
    let mut o = Vec::with_capacity(44 + n * 2);
    for x in [&b"RIFF"[..], &((36 + n * 2) as u32).to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes(), &1u16.to_le_bytes(), &1u16.to_le_bytes(), &(laju as u32).to_le_bytes(), &(laju as u32 * 2).to_le_bytes(), &2u16.to_le_bytes(), &16u16.to_le_bytes(), b"data", &((n * 2) as u32).to_le_bytes()] { o.extend_from_slice(x) }
    for (i, x) in s.iter().enumerate() {
        let f = (i.min(n - 1 - i) as f32 / tepi as f32).min(1.0);
        o.extend_from_slice(&(((x * keras * f).clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    Ok(o)
}

#[cfg(test)]
mod uji {
    use super::*;
    fn wav(s: &[i16]) -> Vec<u8> {
        let mut o = Vec::new();
        for x in [&b"RIFF"[..], &0u32.to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes(), &1u16.to_le_bytes(), &1u16.to_le_bytes(), &8000u32.to_le_bytes(), &16000u32.to_le_bytes(), &2u16.to_le_bytes(), &16u16.to_le_bytes(), b"data", &((s.len() * 2) as u32).to_le_bytes()] { o.extend_from_slice(x) }
        for x in s { o.extend_from_slice(&x.to_le_bytes()) }
        o
    }
    /// Butuh berkas contoh: IVY_UJI_AUDIO=<berkas m4a>
    #[test]
    fn m4a_jadi_wav() {
        let Ok(f) = std::env::var("IVY_UJI_AUDIO") else { return };
        let b = std::thread::spawn(move || ke_wav(Path::new(&f))).join().unwrap().unwrap();
        let o = rapikan(&b).unwrap();
        println!("m4a: {} saluran, {} Hz, {} byte -> {} byte", b[22], u32::from_le_bytes(b[24..28].try_into().unwrap()), b.len(), o.len());
        std::fs::write(std::env::temp_dir().join("uji suara/hasil.wav"), o).unwrap();
        assert!(b.len() > 100_000);
    }
    #[test]
    fn bentuk_lama_diabaikan() {
        let p: crate::data::Pet = serde_json::from_str(r#"{"aktif":true,"hewan":["oren"],"suara":1}"#).unwrap();
        assert!(p.aktif && p.hewan == ["oren"] && p.suara == Setelan::default());
    }
    #[test]
    fn hening_dibuang_dan_dikeraskan() {
        let mut s = vec![0i16; 8000];
        s.extend((0..4000).map(|i| ((i as f32 * 0.3).sin() * 6000.0) as i16));
        s.extend(vec![0i16; 8000]);
        let o = rapikan(&wav(&s)).unwrap();
        let n = (o.len() - 44) / 2;
        assert!((4000..5500).contains(&n), "{n}");
        let p = o[44..].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs()).max().unwrap();
        assert!(p > 28000, "{p}");
        assert!(rapikan(&wav(&vec![0i16; 4000])).is_err());
    }
}

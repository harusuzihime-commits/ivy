//! Kucing Ivy: rangka 3D sederhana, pose tiap gerakan, dan pelukisnya (tanpa egui, tanpa berkas gambar).
//! Sumbu badan: maju, kanan, atas. Semua ukuran memakai satuan kucing; tingginya sekitar 50 satuan.

type V2 = [f32; 2];
type V3 = [f32; 3];
type Warna = [f32; 3];

const BULU: Warna = [0.60, 0.64, 0.74];
const BULU_TUA: Warna = [0.38, 0.42, 0.53];
const PUTIH: Warna = [1.0, 0.99, 0.97];
const PINK: Warna = [0.97, 0.63, 0.68];
const GELAP: Warna = [0.13, 0.13, 0.18];
const PITA: Warna = [0.80, 0.98, 0.14];
const BENANG: Warna = [0.58, 0.36, 0.98];
const TUTS_ALAS: Warna = [0.30, 0.27, 0.42];
const IKAN: Warna = [0.99, 0.62, 0.32];

#[derive(Clone, Copy, PartialEq)]
enum Telinga { Kucing, Tebal, Panjang, Bulat }
#[derive(Clone, Copy, PartialEq)]
enum Ekor { Panjang, Keriting, Pom, Kecil }
#[derive(Clone, Copy, PartialEq)]
enum Corak { Belang, Polos, Tiga, Topeng, Jas, Shiba, Hamster }
#[derive(Clone, Copy, PartialEq)]
enum Makanan { Ikan, Wortel, Kue }

/// Satu hewan: warna dan bentuk bagian-bagiannya. Rangka dan geraknya sama untuk semua.
pub struct Karakter {
    pub id: &'static str,
    pub nama: &'static str,
    bulu: Warna,
    tua: Warna,
    perut: Warna,
    muka: Warna,
    /// kaki bagian atas dan ujungnya
    kaki: [Warna; 2],
    ekor_w: [Warna; 6],
    /// warna telinga: pangkal, ujung, bagian dalam
    telinga_w: [Warna; 3],
    /// None = mata hitam bulat
    iris: Option<[Warna; 2]>,
    hidung: Warna,
    /// garis mata terpejam dan mulut
    garis: Warna,
    kalung: Warna,
    pipi: f32,
    gemuk: f32,
    telinga: Telinga,
    ekor: Ekor,
    corak: Corak,
    makanan: Makanan,
}

const HITAM: Warna = [0.17, 0.17, 0.21];
const ORANYE: Warna = [0.96, 0.60, 0.26];
const ORANYE_TUA: Warna = [0.80, 0.40, 0.13];
const KREM: Warna = [0.97, 0.90, 0.80];
const KOPI: Warna = [0.36, 0.26, 0.23];
const SHIBA: Warna = [0.86, 0.56, 0.31];
const MADU: Warna = [0.96, 0.76, 0.49];
const KELINCI: Warna = [0.74, 0.70, 0.70];
const HIJAU: [Warna; 2] = [[0.45, 0.78, 0.32], [0.72, 0.93, 0.38]];
const KUNING: [Warna; 2] = [[0.94, 0.66, 0.14], [1.0, 0.86, 0.36]];
const BIRU: [Warna; 2] = [[0.26, 0.60, 0.92], [0.60, 0.86, 1.0]];

const ABU: Karakter = Karakter {
    id: "abu", nama: "Abu belang", bulu: BULU, tua: BULU_TUA, perut: PUTIH, muka: PUTIH, kaki: [BULU, PUTIH],
    ekor_w: [BULU, BULU_TUA, BULU, BULU_TUA, BULU, PUTIH], telinga_w: [BULU, BULU, PINK], iris: Some(HIJAU), hidung: PINK, garis: GELAP, kalung: PITA,
    pipi: 1.0, gemuk: 1.0, telinga: Telinga::Kucing, ekor: Ekor::Panjang, corak: Corak::Belang, makanan: Makanan::Ikan,
};

/// Semua pilihan hewan; yang pertama bawaannya.
pub const KARAKTER: [Karakter; 9] = [
    ABU,
    Karakter {
        id: "hitam", nama: "Kucing hitam", bulu: HITAM, tua: [0.10, 0.10, 0.13], perut: [0.22, 0.22, 0.27], muka: [0.25, 0.25, 0.30], kaki: [HITAM, HITAM],
        ekor_w: [HITAM; 6], telinga_w: [HITAM, HITAM, [0.62, 0.36, 0.44]], iris: Some(KUNING), garis: [0.78, 0.78, 0.86], pipi: 0.35, corak: Corak::Polos, ..ABU
    },
    Karakter {
        id: "oranye", nama: "Oren", bulu: ORANYE, tua: ORANYE_TUA, perut: [1.0, 0.93, 0.82], muka: [1.0, 0.93, 0.82], kaki: [ORANYE, [1.0, 0.93, 0.82]],
        ekor_w: [ORANYE, ORANYE_TUA, ORANYE, ORANYE_TUA, ORANYE, ORANYE_TUA], telinga_w: [ORANYE, ORANYE, [1.0, 0.76, 0.66]], kalung: [0.27, 0.74, 0.86], ..ABU
    },
    Karakter {
        id: "belang3", nama: "Belang tiga", bulu: [0.99, 0.96, 0.91], tua: HITAM, perut: PUTIH, muka: PUTIH, kaki: [[0.99, 0.96, 0.91], PUTIH],
        ekor_w: [[0.99, 0.96, 0.91], ORANYE, ORANYE, [0.99, 0.96, 0.91], HITAM, HITAM], telinga_w: [HITAM, HITAM, PINK], iris: Some(KUNING), kalung: [0.95, 0.36, 0.45], corak: Corak::Tiga, ..ABU
    },
    Karakter {
        id: "siam", nama: "Siam", bulu: KREM, tua: KOPI, perut: [1.0, 0.96, 0.90], muka: [0.47, 0.35, 0.31], kaki: [KREM, KOPI],
        ekor_w: [[0.78, 0.67, 0.58], [0.58, 0.46, 0.40], KOPI, KOPI, KOPI, KOPI], telinga_w: [[0.55, 0.43, 0.38], KOPI, [0.80, 0.56, 0.54]], iris: Some(BIRU), hidung: [0.25, 0.17, 0.16], garis: [0.16, 0.11, 0.11], kalung: [0.36, 0.55, 0.98], pipi: 0.0, corak: Corak::Topeng, ..ABU
    },
    Karakter {
        id: "jas", nama: "Hitam putih", bulu: HITAM, tua: [0.10, 0.10, 0.13], kaki: [HITAM, PUTIH],
        ekor_w: [HITAM, HITAM, HITAM, HITAM, HITAM, PUTIH], telinga_w: [HITAM, HITAM, PINK], garis: [0.62, 0.62, 0.72], kalung: [0.95, 0.27, 0.33], pipi: 0.5, corak: Corak::Jas, ..ABU
    },
    Karakter {
        id: "shiba", nama: "Shiba", bulu: SHIBA, tua: [0.70, 0.42, 0.20], perut: [1.0, 0.95, 0.87], muka: [1.0, 0.95, 0.87], kaki: [SHIBA, [1.0, 0.95, 0.87]],
        ekor_w: [SHIBA, SHIBA, SHIBA, [0.93, 0.76, 0.58], [1.0, 0.95, 0.87], [1.0, 0.95, 0.87]], telinga_w: [SHIBA, SHIBA, [1.0, 0.86, 0.76]], iris: None, hidung: GELAP, kalung: [0.93, 0.25, 0.30], pipi: 0.6,
        gemuk: 1.05, telinga: Telinga::Tebal, ekor: Ekor::Keriting, corak: Corak::Shiba, makanan: Makanan::Kue, ..ABU
    },
    Karakter {
        id: "kelinci", nama: "Kelinci", bulu: KELINCI, tua: [0.58, 0.54, 0.55], kaki: [KELINCI, [0.95, 0.92, 0.91]],
        ekor_w: [PUTIH; 6], telinga_w: [KELINCI, KELINCI, PINK], iris: None, kalung: [0.98, 0.76, 0.24], gemuk: 1.06, telinga: Telinga::Panjang, ekor: Ekor::Pom, corak: Corak::Polos, makanan: Makanan::Wortel, ..ABU
    },
    Karakter {
        id: "hamster", nama: "Hamster", bulu: MADU, tua: [0.80, 0.58, 0.32], perut: [1.0, 0.97, 0.91], muka: [1.0, 0.97, 0.91], kaki: [MADU, [0.98, 0.72, 0.72]],
        ekor_w: [[1.0, 0.80, 0.72]; 6], telinga_w: [[0.90, 0.67, 0.39], [0.84, 0.60, 0.34], [0.98, 0.72, 0.72]], iris: None, kalung: [0.56, 0.44, 0.96], gemuk: 1.32, telinga: Telinga::Bulat, ekor: Ekor::Kecil, corak: Corak::Hamster, makanan: Makanan::Kue, ..ABU
    },
];

pub fn karakter(id: &str) -> &'static Karakter {
    static SEMUA: [Karakter; 9] = KARAKTER;
    SEMUA.iter().find(|k| k.id == id).unwrap_or(&SEMUA[0])
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Aksi { Diam, Jalan, Lari, Duduk, Rebah, Tidur, Regang, TepukKiri, TepukKanan, TepukDua, Guling, Seret, Pusing, Dengkur, Meong, Sibuk, Senang, Intai, Terkam, Makan, Ketik, Angkat, Mendarat }

pub const SEMUA: [Aksi; 23] = {
    use Aksi::*;
    [Diam, Jalan, Lari, Duduk, Rebah, Tidur, Regang, TepukKiri, TepukKanan, TepukDua, Guling, Seret, Pusing, Dengkur, Meong, Sibuk, Senang, Intai, Terkam, Makan, Ketik, Angkat, Mendarat]
};

impl Aksi {
    /// Lama gerakan yang berakhir sendiri (detik); None = terus sampai diganti.
    pub fn lama(self) -> Option<f32> {
        use Aksi::*;
        Some(match self {
            Regang => 1.7,
            TepukKiri | TepukKanan => 0.42,
            TepukDua => 0.5,
            Pusing => 3.0,
            Dengkur => 2.4,
            Meong => 1.1,
            Senang => 2.2,
            Intai => 1.5,
            Terkam => 0.6,
            Makan => 3.2,
            Mendarat => 0.55,
            _ => return None,
        })
    }
}

trait Campur: Copy { fn campur(self, b: Self, t: f32) -> Self; }
impl Campur for f32 { fn campur(self, b: f32, t: f32) -> f32 { self + (b - self) * t } }
impl<T: Campur, const N: usize> Campur for [T; N] { fn campur(self, b: [T; N], t: f32) -> [T; N] { std::array::from_fn(|i| self[i].campur(b[i], t)) } }

macro_rules! pose {
    ($($n:ident: $t:ty = $v:expr,)*) => {
        /// Satu sikap badan. Semua angkanya bisa dicampur, jadi perpindahan antar gerakan selalu halus.
        #[derive(Clone, Copy, Debug)]
        pub struct Pose { $(pub $n: $t,)* }
        impl Default for Pose { fn default() -> Pose { Pose { $($n: $v,)* } } }
        impl Pose { pub fn campur(self, b: Pose, t: f32) -> Pose { Pose { $($n: self.$n.campur(b.$n, t),)* } } }
    };
}
pose! {
    pinggul: V3 = [-11.0, 0.0, 16.5],
    dada: V3 = [8.0, 0.0, 17.5],
    kepala: V3 = [15.0, 0.0, 31.0],
    // toleh, tunduk (+ mendongak), miring
    leher: V3 = [0.0, 0.05, 0.0],
    // depan kiri, depan kanan, belakang kiri, belakang kanan
    kaki: [V3; 4] = [[9.0, -5.5, 3.0], [9.0, 5.5, 3.0], [-13.0, -6.0, 3.0], [-13.0, 6.0, 3.0]],
    // sudut naik pangkal, lengkung naik per ruas, sudut samping pangkal, lengkung samping per ruas
    ekor: [f32; 4] = [0.95, 0.16, 0.0, 0.0],
    lompat: f32 = 0.0,
    guling: f32 = 0.0,
    putar: f32 = 0.0,
    mata: f32 = 1.0,
    mulut: f32 = 0.0,
    telinga: f32 = 0.0,
}

fn halus(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// Naik lalu turun antara a..b.
fn bukit(t: f32, a: f32, b: f32) -> f32 { if t <= a || t >= b { 0.0 } else { ((t - a) / (b - a) * std::f32::consts::PI).sin() } }

/// Sikap untuk sebuah gerakan. `t` detik sejak gerakan mulai, `fase` putaran langkah, `gulir` sudut berguling (saat diangkat: ayunan -1..1).
pub fn pose(a: Aksi, t: f32, fase: f32, gulir: f32) -> Pose {
    use std::f32::consts::{PI, TAU};
    use Aksi::*;
    let mut p = Pose::default();
    let napas = (t * 2.2).sin();
    let duduk = |p: &mut Pose| {
        p.pinggul = [-6.0, 0.0, 9.5];
        p.dada = [2.5, 0.0, 18.5 + napas * 0.25];
        p.kepala = [6.0, 0.0, 33.0 + napas * 0.35];
        p.kaki = [[8.0, -4.2, 3.0], [8.0, 4.2, 3.0], [3.0, -9.0, 3.0], [3.0, 9.0, 3.0]];
        p.ekor = [-0.28, 0.06, 1.0, 0.38 + (t * 1.7).sin() * 0.07];
    };
    match a {
        Diam => {
            p.dada[2] += napas * 0.3;
            p.kepala[2] += napas * 0.5;
            p.ekor[2] = (t * 1.6).sin() * 0.28;
            p.ekor[3] = (t * 1.6 - 0.9).sin() * 0.16;
        }
        Jalan | Seret => {
            for (i, geser) in [0.0, 0.5, 0.75, 0.25].iter().enumerate() {
                let s = (fase + geser) * TAU;
                p.kaki[i][0] += 6.5 * s.cos();
                p.kaki[i][2] += 5.0 * s.sin().max(0.0);
            }
            let s = fase * TAU * 2.0;
            p.lompat = 0.7 + 0.7 * s.sin();
            p.kepala[2] += 0.7 * (s + 0.8).sin();
            p.pinggul[1] = 0.8 * (fase * TAU).sin();
            p.ekor[2] = 0.25 * (fase * TAU).sin();
            if a == Seret {
                p.kepala = [15.0, 0.0, 24.0];
                p.kaki[0] = [17.0, -4.0, 9.0 + 3.5 * (fase * TAU).sin()];
                p.kaki[1] = [17.0, 4.0, 9.0 - 3.5 * (fase * TAU).sin()];
            }
        }
        Lari => {
            let s = fase * TAU;
            // depan berdua, belakang berdua, badan memanjang lalu mengumpul
            for (i, geser) in [0.0, 0.09, 0.5, 0.59].iter().enumerate() {
                let q = s + geser * TAU;
                p.kaki[i][0] += 13.0 * q.cos();
                p.kaki[i][2] += 7.5 * q.sin().max(0.0) + 1.0;
            }
            let ulur = s.cos();
            p.dada = [9.0 + 2.5 * ulur, 0.0, 17.5 + 1.8 * s.sin()];
            p.pinggul = [-11.0 - 2.5 * ulur, 0.0, 17.5 - 1.8 * s.sin()];
            p.kepala = [19.0 + 1.5 * ulur, 0.0, 29.0 + 1.5 * (s - 0.5).sin()];
            p.lompat = 3.0 + 3.0 * (s * 2.0).sin().max(-0.6);
            p.ekor = [0.35 + 0.18 * (s - 1.0).sin(), 0.05 + 0.08 * (s - 1.8).sin(), 0.0, 0.0];
            p.telinga = 0.55;
        }
        Duduk => duduk(&mut p),
        Rebah | Tidur => {
            p.pinggul = [-10.0, 0.0, 8.6];
            p.dada = [7.0, 0.0, 9.0 + napas * 0.25];
            p.kepala = [14.0, 0.0, 20.0 + napas * 0.3];
            p.kaki = [[17.0, -5.0, 3.0], [17.0, 5.0, 3.0], [-5.0, -9.5, 3.0], [-5.0, 9.5, 3.0]];
            p.ekor = [-0.18, 0.02, 0.9, 0.42 + (t * 1.1).sin() * 0.06];
            if a == Tidur {
                let n = (t * 1.5).sin();
                p.pinggul = [-8.0, 2.0, 8.8 + 0.35 * n];
                p.dada = [5.0, 0.0, 8.8 + 0.5 * n];
                p.kepala = [12.0, 3.5, 12.6 + 0.3 * n];
                p.leher = [0.55, -0.22, 0.32];
                p.kaki = [[11.0, -4.0, 2.8], [10.0, 6.0, 2.8], [-1.0, 8.5, 3.0], [-4.0, 9.0, 3.0]];
                p.ekor = [-0.2, 0.03, 1.2, 0.5];
                p.mata = 0.0;
                p.telinga = 0.25;
            }
        }
        Regang => {
            let u = halus(t / 0.45) * halus((1.7 - t) / 0.4);
            let ulur = Pose { pinggul: [-9.0, 0.0, 18.0], dada: [8.0, 0.0, 8.5], kepala: [17.0, 0.0, 17.0], leher: [0.0, 0.42, 0.0], kaki: [[23.0, -6.0, 2.8], [23.0, 6.0, 2.8], [-12.0, -6.0, 3.0], [-12.0, 6.0, 3.0]], ekor: [1.35, 0.12, 0.0, (t * 9.0).sin() * 0.05], mata: 0.0, mulut: 1.0, telinga: 0.7, ..p };
            p = p.campur(ulur, u);
        }
        TepukKiri | TepukKanan | TepukDua => {
            duduk(&mut p);
            let l = a.lama().unwrap();
            let q = t / l;
            // angkat, hantam, tarik
            let (naik, hantam) = (halus(q / 0.3) * (1.0 - halus((q - 0.3) / 0.2)), halus((q - 0.3) / 0.2) * (1.0 - halus((q - 0.7) / 0.3)));
            for i in 0..2 {
                if a == TepukDua || (i == 0) == (a == TepukKiri) {
                    let s = if i == 0 { -1.0 } else { 1.0 };
                    let k = &mut p.kaki[i];
                    *k = k.campur([23.0, 8.5 * s, 34.0], naik).campur([27.0, 4.0 * s, 6.0], hantam);
                }
            }
            p.dada[0] += 3.0 * hantam;
            p.kepala[0] += 4.0 * hantam;
            p.kepala[2] -= 4.0 * hantam;
            p.leher[1] = -0.15 * hantam;
        }
        Guling => {
            p.pinggul = [-7.0, 0.0, 12.0];
            p.dada = [6.0, 0.0, 12.0];
            p.kepala = [14.0, 0.0, 16.0];
            p.kaki = [[12.0, -4.0, 4.0], [12.0, 4.0, 4.0], [-6.0, -5.0, 3.0], [-6.0, 5.0, 3.0]];
            p.ekor = [0.1, 0.25, 0.3, 0.2];
            p.guling = gulir;
            p.mata = 0.0;
        }
        Pusing => {
            let u = halus((t - 0.9) / 0.25) * halus((3.0 - t) / 0.3);
            p.putar = TAU * 3.0 * halus(t / 1.0);
            p.telinga = 0.8;
            p.kepala[1] = (t * 14.0).sin() * 1.5 * (1.0 - u);
            let jatuh = Pose { pinggul: [-9.0, 0.0, 12.0], dada: [7.0, 0.0, 12.0], kepala: [16.0, 0.0, 14.0], leher: [0.0, 0.0, (t * 5.0).sin() * 0.12], kaki: [[13.0, -4.0, 1.0], [11.0, 4.0, 0.0], [-12.0, -4.0, 0.0], [-10.0, 4.0, 1.0]], guling: 1.15, lompat: -3.0, ekor: [0.0, 0.0, 0.2, 0.15], ..p };
            p = p.campur(jatuh, u);
        }
        Dengkur => {
            duduk(&mut p);
            p.leher = [0.0, 0.16, (t * 5.2).sin() * 0.22];
            p.kepala[1] = (t * 5.2).sin() * 1.6;
            p.dada[1] = (t * 5.2 - 0.5).sin() * 0.8;
            p.mata = 0.0;
        }
        Meong => {
            duduk(&mut p);
            let u = bukit(t, 0.08, 1.05).powf(0.5);
            p.leher[1] = 0.05 + 0.3 * u;
            p.kepala[2] += 1.5 * u;
            p.mulut = u;
            p.mata = 1.0 - u;
        }
        Sibuk => {
            duduk(&mut p);
            // memijat bola benang bergantian
            let s = t * 7.5;
            p.kaki[0] = [16.0, -4.5, 13.0 + 3.0 * s.sin()];
            p.kaki[1] = [16.0, 4.5, 13.0 - 3.0 * s.sin()];
            p.dada[0] += 2.0;
            p.kepala = [8.5, 0.6 * s.sin(), 32.0 + 0.5 * (s * 2.0).sin()];
            p.leher[1] = -0.2;
        }
        Senang => {
            let q = (t / 0.55).fract();
            let naik = if t < 2.2 { (q * PI).sin() } else { 0.0 };
            p.lompat = 15.0 * naik;
            p.pinggul[2] -= 3.0 * (1.0 - naik);
            p.dada[2] += 2.0 * naik;
            p.kepala[2] += 2.0 * naik - 2.0 * (1.0 - naik);
            for (i, k) in p.kaki.iter_mut().enumerate() {
                k[0] += if i < 2 { 5.0 } else { -4.0 } * naik;
                k[2] += if i < 2 { 5.0 } else { -1.0 } * naik;
            }
            p.mata = 0.0;
            p.mulut = 0.6;
            p.ekor[2] = (t * 9.0).sin() * 0.3;
        }
        Intai => {
            let g = (t * 17.0).sin() * halus((t - 0.5) / 0.3);
            p.pinggul = [-10.0, 1.8 * g, 12.5];
            p.dada = [8.0, 0.0, 8.5];
            p.kepala = [17.0, 0.0, 16.0];
            p.kaki = [[15.0, -6.0, 3.0], [15.0, 6.0, 3.0], [-9.0, -7.0, 3.0], [-9.0, 7.0, 3.0]];
            p.ekor = [0.35, 0.1, 0.45 * (t * 6.0).sin(), 0.12 * (t * 6.0 - 1.0).sin()];
            p.telinga = 0.3;
        }
        Terkam => {
            let q = t / 0.6;
            let u = bukit(q, 0.0, 0.85);
            p.lompat = 17.0 * u;
            p.dada = [11.0, 0.0, 15.0 + 3.0 * u];
            p.kepala = [20.0, 0.0, 26.0];
            p.kaki = [[17.0 + 6.0 * u, -5.0, 3.0 + 8.0 * u], [17.0 + 6.0 * u, 5.0, 3.0 + 8.0 * u], [-13.0 - 9.0 * u, -5.0, 3.0], [-13.0 - 9.0 * u, 5.0, 3.0]];
            p.ekor = [0.5, 0.0, 0.0, 0.0];
        }
        Ketik => {
            duduk(&mut p);
            let s = t * 13.0;
            p.kaki[0] = [17.0, -5.5 + 2.0 * (t * 3.1).sin(), 9.0 + 3.4 * s.sin()];
            p.kaki[1] = [17.0, 5.5 + 2.0 * (t * 2.3).sin(), 9.0 - 3.4 * s.sin()];
            p.dada[0] += 2.0;
            p.kepala = [7.5, 0.8 * (t * 2.7).sin(), 33.0 + 0.5 * (s * 2.0).sin()];
            p.leher[1] = -0.16;
        }
        Angkat => {
            // digantung di tengkuk: badan dan kaki tertinggal mengikuti ayunan
            let g = gulir + 0.06 * (t * 2.6).sin();
            let d = (t * 6.0).sin() * 0.8;
            p.pinggul = [1.0, 9.0 * g, 6.0];
            p.dada = [1.0, 3.5 * g, 21.0];
            p.kepala = [3.5, 0.0, 37.0];
            p.leher = [0.0, 0.0, -0.12 * g];
            p.kaki = [[8.0, -7.0 + 6.0 * g, 13.0 + d], [8.0, 7.0 + 6.0 * g, 13.0 - d], [6.0, -6.0 + 15.0 * g, -5.0 - d], [6.0, 6.0 + 15.0 * g, -5.0 + d]];
            p.ekor = [-1.0, 0.16, -0.5 * g, -0.12 * g + 0.05 * (t * 3.0).sin()];
            p.lompat = 20.0 * halus(t / 0.2);
            p.telinga = 0.35;
        }
        Mendarat => {
            let q = t / 0.55;
            let gepeng = bukit(q, 0.12, 0.75);
            p.lompat = 20.0 * (1.0 - (q / 0.25).min(1.0).powi(2));
            p.pinggul[2] -= 5.0 * gepeng;
            p.dada[2] -= 6.5 * gepeng;
            p.kepala[2] -= 9.0 * gepeng;
            for (i, k) in p.kaki.iter_mut().enumerate() {
                k[1] *= 1.0 + 0.35 * gepeng;
                k[0] += if i < 2 { 3.0 } else { -2.0 } * gepeng;
            }
            p.telinga = 0.6 * gepeng;
            p.mata = 1.0 - gepeng;
        }
        Makan => {
            p.pinggul = [-9.0, 0.0, 9.5];
            p.dada = [6.0, 0.0, 11.0];
            p.kepala = [15.0, 0.0, 17.5 + 1.6 * (t * 11.0).sin()];
            p.leher[1] = -0.42 + 0.1 * (t * 11.0).sin();
            p.kaki = [[11.0, -7.5, 3.0], [11.0, 7.5, 3.0], [-3.0, -9.0, 3.0], [-3.0, 9.0, 3.0]];
            p.ekor = [-0.1, 0.08, 0.5, 0.25 + 0.1 * (t * 4.0).sin()];
            p.mata = 0.0;
        }
    }
    p
}

fn plus(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn kali(a: V3, k: f32) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }
fn silang(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn satuan(a: V3) -> V3 { kali(a, 1.0 / (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-5)) }

/// Kamera melihat dari depan atas: 30 derajat.
const SK: f32 = 0.5;
const CK: f32 = 0.866;
fn layar(w: V3) -> V2 { [w[0], w[1] * SK - w[2] * CK] }
/// Makin besar makin dekat ke penonton.
fn dekat(w: V3) -> f32 { w[1] * CK + w[2] * SK }

struct Badan { s: f32, c: f32, sg: f32, cg: f32, lompat: f32 }
impl Badan {
    fn arah(&self, v: V3) -> V3 {
        let (f, r, z) = (v[0], v[1] * self.cg - v[2] * self.sg, v[1] * self.sg + v[2] * self.cg);
        [f * self.c - r * self.s, f * self.s + r * self.c, z]
    }
    fn titik(&self, v: V3) -> V3 {
        let w = self.arah([v[0], v[1], v[2] - 12.0]);
        [w[0], w[1], w[2] + 12.0 + self.lompat]
    }
}

/// Batang berujung bulat yang tebalnya berubah.
struct Batang { a: V2, b: V2, ra: f32, rb: f32, ca: Warna, cb: Warna }
impl Batang {
    fn jarak(&self, p: V2) -> (f32, f32) {
        let (d, q) = ([self.b[0] - self.a[0], self.b[1] - self.a[1]], [p[0] - self.a[0], p[1] - self.a[1]]);
        let h = ((q[0] * d[0] + q[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-6)).clamp(0.0, 1.0);
        let (x, y) = (q[0] - d[0] * h, q[1] - d[1] * h);
        ((x * x + y * y).sqrt() - (self.ra + (self.rb - self.ra) * h), h)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum GayaMata { Biasa, Senyum, Tidur, Pusing }

enum Rupa { Elips(Warna), Mata { buka: f32, gaya: GayaMata, lirik: V2, iris: Option<[Warna; 2]>, garis: Warna }, Mulut(f32, Warna), Busur(Warna, f32) }

/// Hiasan yang menempel di permukaan: ikut memipih saat menyamping.
struct Tempel { c: V2, m: [f32; 4], skala: f32, jauh: f32, alfa: f32, lembut: f32, rupa: Rupa }

#[derive(Clone, Copy, PartialEq)]
enum Jenis { Lain, Badan, Kepala }
struct Lapis { jenis: Jenis, batang: Vec<Batang>, k: f32, d: f32, tempel: Vec<Tempel> }
impl Lapis {
    fn jarak(&self, p: V2) -> (f32, Warna) {
        let (mut d, mut w) = (1e6f32, BULU);
        for b in &self.batang {
            let (e, h) = b.jarak(p);
            let c = b.ca.campur(b.cb, halus((h - 0.35) / 0.3));
            let t = (0.5 + 0.5 * (d - e) / self.k).clamp(0.0, 1.0);
            w = w.campur(c, t);
            d = d.min(1e5).campur(e, t) - self.k * t * (1.0 - t);
        }
        (d, w)
    }
}

/// Tempelan di titik `c` (dunia) dengan sumbu datar `a`, sumbu tegak `b`, dan arah hadap `n`.
fn tempel(c: V3, a: V3, b: V3, n: V3, rupa: Rupa) -> Option<Tempel> {
    let hadap = n[1] * CK + n[2] * SK;
    if hadap <= 0.04 { return None; }
    let (a, b, c) = (layar(a), layar(b), layar(c));
    let det = a[0] * b[1] - a[1] * b[0];
    if det.abs() < 1e-3 { return None; }
    let (la, lb) = ((a[0] * a[0] + a[1] * a[1]).sqrt(), (b[0] * b[0] + b[1] * b[1]).sqrt());
    Some(Tempel { c, m: [b[1] / det, -b[0] / det, -a[1] / det, a[0] / det], skala: la.min(lb), jauh: la.max(lb) * 1.6 + 1.0, alfa: halus((hadap - 0.04) / 0.2), lembut: 0.24, rupa })
}

#[derive(Clone, Copy)]
enum Hias { Hati, Bintang, Zzz, Tetes, Garis }
struct Terbang { c: V2, r: f32, putar: f32, alfa: f32, h: Hias, w: Warna }
fn ruas(p: V2, a: V2, b: V2) -> f32 { Batang { a, b, ra: 0.0, rb: 0.0, ca: BULU, cb: BULU }.jarak(p).0 }
impl Terbang {
    fn jarak(&self, p: V2) -> f32 {
        let (s, c) = self.putar.sin_cos();
        let q = [(p[0] - self.c[0]) / self.r, (p[1] - self.c[1]) / self.r];
        let q = [q[0] * c + q[1] * s, q[1] * c - q[0] * s];
        self.r * match self.h {
            Hias::Hati => {
                let (x, y) = (q[0].abs(), 0.55 - q[1]);
                if x + y > 1.0 { ((x - 0.25).powi(2) + (y - 0.75).powi(2)).sqrt() - 0.3535 } else { let m = 0.5 * (x + y).max(0.0); (x * x + (y - 1.0).powi(2)).min((x - m).powi(2) + (y - m).powi(2)).sqrt() * (x - y).signum() }
            }
            Hias::Bintang => { let a = q[1].atan2(q[0]); let r = (q[0] * q[0] + q[1] * q[1]).sqrt(); (r - (0.68 + 0.3 * (a * 5.0 + 1.57).cos())) * 0.6 }
            Hias::Zzz => ruas(q, [-0.6, -0.7], [0.6, -0.7]).min(ruas(q, [0.6, -0.7], [-0.6, 0.7])).min(ruas(q, [-0.6, 0.7], [0.6, 0.7])) - 0.2,
            Hias::Tetes => Batang { a: [0.0, 0.3], b: [0.0, -0.9], ra: 0.55, rb: 0.05, ca: BULU, cb: BULU }.jarak(q).0,
            Hias::Garis => ruas(q, [0.0, -0.7], [0.0, 0.7]) - 0.2,
        }
    }
}

pub struct Keadaan {
    pub kar: &'static Karakter,
    pub aksi: Aksi,
    pub t: f32,
    /// arah hadap: 0 = ke kanan layar, PI/2 = ke penonton
    pub hadap: f32,
    pub lirik: V2,
    pub fase: f32,
}

/// Setengah sisi kanvas dalam satuan kucing, dan letak titik pijak dari atas kanvas.
pub const SETENGAH: f32 = 60.0;
pub const PIJAK: f32 = 86.0;

/// Gambar kucing ke kanvas persegi `n` piksel (RGBA, alfa sudah dikalikan).
pub fn lukis(k: &Keadaan, p: &Pose, n: usize) -> Vec<u8> {
    let kr = k.kar;
    let hamster = kr.corak == Corak::Hamster;
    let mut p = *p;
    if hamster {
        // badan pendek bulat, kepala besar menempel, kaki mungil
        p.pinggul[0] = p.pinggul[0] * 0.55 + 1.0;
        p.dada[0] = p.dada[0] * 0.6;
        p.dada[2] -= 1.0;
        p.kepala[0] = p.kepala[0] * 0.72;
        let tegak = halus((p.dada[2] - p.pinggul[2] - 3.0) / 5.0);
        p.pinggul[2] = p.pinggul[2].max(12.0);
        p.kepala[2] = p.kepala[2] * 0.88 + 1.6;
        for (i, k) in p.kaki.iter_mut().enumerate() {
            k[0] = k[0] * 0.66 + if i < 2 { 1.5 } else { 2.0 };
            k[1] *= if i < 2 { 0.9 } else { 1.15 };
            // duduk tegak: tangan mungilnya diangkat ke dada
            if i < 2 {
                let diam = tegak * (1.0 - halus((k[2] - 3.0) / 4.0));
                *k = k.campur([14.5, if i == 0 { -3.6 } else { 3.6 }, 13.0], diam);
            } else {
                k[0] += 7.0 * tegak;
                k[2] += 2.2 * tegak;
            }
        }
    }
    let p = &p;
    // besar kepala
    let bk = if hamster { 1.10 } else { 1.0 };
    let (s, c) = (k.hadap + p.putar).sin_cos();
    let (sg, cg) = p.guling.sin_cos();
    let bd = Badan { s, c, sg, cg, lompat: p.lompat };
    // bayangan: tiap bagian badan dijatuhkan ke lantai, cahaya dari kiri atas
    let jatuhan = std::cell::RefCell::new(Vec::<Batang>::with_capacity(32));
    let bt = |a: V3, b: V3, ra: f32, rb: f32, ca: Warna, cb: Warna| {
        let l = |w: V3| [w[0] + 0.50 * w[2].clamp(0.0, 42.0), w[1] + 0.10 * w[2].clamp(0.0, 42.0)];
        jatuhan.borrow_mut().push(Batang { a: l(a), b: l(b), ra, rb, ca, cb });
        Batang { a: layar(a), b: layar(b), ra, rb, ca, cb }
    };
    let mut lapis: Vec<Lapis> = Vec::with_capacity(12);

    // ekor
    let (mut naik, mut samping) = (p.ekor[0], p.ekor[2]);
    let mut dari = plus(p.pinggul, [-7.5, 0.0, 2.5]);
    let mut ekor = Lapis { jenis: Jenis::Lain, batang: vec![], k: 1.5, d: 0.0, tempel: vec![] };
    match kr.ekor {
        Ekor::Panjang | Ekor::Keriting => {
            let gulung = kr.ekor == Ekor::Keriting;
            if gulung {
                dari = plus(p.pinggul, [-7.0, 0.0, 6.0]);
                naik = 1.75;
                samping *= 0.5;
            }
            for i in 0..6 {
                let l = if gulung { 4.6 } else { 5.6 };
                let mut ke = plus(dari, [-naik.cos() * samping.cos() * l, naik.cos().abs() * samping.sin() * l, naik.sin() * l]);
                if p.guling.abs() < 0.3 { ke[2] = ke[2].max(3.2); }
                let (a, b) = (bd.titik(dari), bd.titik(ke));
                let tebal = |i: usize| if gulung { 4.6 - 0.12 * i as f32 } else { 3.9 - 0.22 * i as f32 };
                ekor.batang.push(bt(a, b, tebal(i), tebal(i + 1), kr.ekor_w[i], kr.ekor_w[i]));
                ekor.d += dekat(b) / 6.0;
                dari = ke;
                naik += if gulung { 0.72 } else { p.ekor[1] };
                samping += p.ekor[3] * if gulung { 0.3 } else { 1.0 };
            }
        }
        Ekor::Pom | Ekor::Kecil => {
            let (jarak, r) = if kr.ekor == Ekor::Pom { (11.5, 5.4) } else { (14.2, 2.6) };
            let b = bd.titik(plus(p.pinggul, [-jarak, 0.6 * samping.sin(), 2.0]));
            ekor.batang.push(bt(b, b, r, r, kr.ekor_w[0], kr.ekor_w[0]));
            ekor.d = dekat(b);
        }
    }
    lapis.push(ekor);

    // badan
    let (hp, dd) = (bd.titik(p.pinggul), bd.titik(p.dada));
    let (maju, kanan, atas) = (bd.arah([1.0, 0.0, 0.0]), bd.arah([0.0, 1.0, 0.0]), bd.arah([0.0, 0.0, 1.0]));
    let mut badan = Lapis { jenis: Jenis::Badan, batang: vec![bt(hp, dd, 10.2 * kr.gemuk * if hamster { 1.2 } else { 1.0 }, 9.8 * kr.gemuk, kr.bulu, kr.bulu)], k: 3.0, d: (dekat(hp) + dekat(dd)) / 2.0, tempel: vec![] };
    let poros = satuan([p.dada[0] - p.pinggul[0], p.dada[1] - p.pinggul[1], p.dada[2] - p.pinggul[2]]);
    let punggung = satuan([-poros[2], 0.0, poros[0]]);
    let (ap, ag) = (bd.arah(poros), bd.arah(punggung));
    for i in 0..if kr.corak == Corak::Belang { 4 } else { 0 } {
        let q = p.pinggul.campur(p.dada, i as f32 * 0.3 - 0.08);
        let c = bd.titik(plus(q, kali(punggung, 9.6)));
        badan.tempel.extend(tempel(c, kali(kanan, 6.4 - 0.5 * i as f32), kali(ap, 1.25), ag, Rupa::Elips(kr.tua)));
        for sisi in [-1.0f32, 1.0] {
            let n = satuan(plus(kali(ag, 0.25), kali(kanan, sisi)));
            let c = plus(bd.titik(q), kali(n, 9.6));
            badan.tempel.extend(tempel(c, kali(ap, 1.15), kali(ag, 4.6), n, Rupa::Elips(kr.tua)));
        }
    }
    if kr.corak == Corak::Tiga {
        for (t, sisi, naik, lebar, w) in [(0.1f32, 0.75f32, 0.65f32, 6.5f32, HITAM), (0.75, -0.7, 0.7, 6.0, ORANYE), (0.25, -0.9, 0.1, 4.8, HITAM), (0.95, 0.95, 0.2, 5.0, ORANYE)] {
            let n = satuan(plus(kali(ag, naik), kali(kanan, sisi)));
            let c = plus(bd.titik(p.pinggul.campur(p.dada, t)), kali(n, 9.5));
            badan.tempel.extend(tempel(c, kali(ap, lebar), kali(silang(n, ap), lebar * 0.85), n, Rupa::Elips(w)));
        }
    }
    let perut = satuan(plus(kali(ap, 0.75), kali(ag, -0.65)));
    badan.tempel.extend(tempel(plus(dd, kali(perut, 9.4 * kr.gemuk)), kali(kanan, if hamster { 11.0 } else { 6.6 * kr.gemuk }), kali(silang(perut, kanan), if hamster { 13.0 } else { 8.5 * kr.gemuk }), perut, Rupa::Elips(kr.perut)));
    if hamster {
        // perut putih gembul
        let c = plus(hp.campur(dd, 0.35), kali(maju, 14.2));
        badan.tempel.extend(tempel(c, kali(kanan, 10.0), kali(atas, 12.5), maju, Rupa::Elips(kr.perut)));
    }
    let db = badan.d;
    lapis.push(badan);

    // kaki: dua ruas dengan lutut
    let kecil_kaki = if hamster { 0.74 } else { 1.0 };
    for i in 0..4 {
        let depan = i < 2;
        let sisi = if i % 2 == 0 { -1.0 } else { 1.0 };
        let pangkal = if depan { plus(p.dada, [0.5, 5.2 * sisi, -3.0]) } else { plus(p.pinggul, [-0.5, 5.6 * sisi, -1.5]) };
        let ujung = p.kaki[i];
        let mut lutut = pangkal.campur(ujung, 0.52);
        let jauh = ((pangkal[0] - ujung[0]).powi(2) + (pangkal[2] - ujung[2]).powi(2)).sqrt();
        lutut[0] += if depan { -1.0 } else { 2.4 } * (1.0 - jauh / 22.0).clamp(0.0, 1.0) * 2.0;
        let (a, b, u) = (bd.titik(pangkal), bd.titik(lutut), bd.titik(ujung));
        let angkat = if depan { halus((ujung[2] - 12.0) / 10.0) * 40.0 } else { 0.0 };
        let (r0, r1) = if depan { (4.9 * kecil_kaki, 4.2 * kecil_kaki) } else { (6.6 * kecil_kaki, 4.5 * kecil_kaki) };
        let rj = 3.75 * kecil_kaki;
        let jari = bd.titik(plus(ujung, [2.2, 0.0, -0.2]));
        let l = Lapis {
            jenis: Jenis::Lain,
            batang: vec![bt(a, b, r0, r1, kr.kaki[0], kr.kaki[0]), bt(b, u, r1, rj, kr.kaki[0], kr.kaki[1]), bt(u, jari, rj, rj, kr.kaki[1], kr.kaki[1])],
            k: 1.5,
            d: dekat(a) * 0.35 + dekat(u) * 0.65 + if depan { 2.0 } else { 1.0 } + angkat,
            tempel: vec![],
        };
        lapis.push(l);
    }

    // kepala
    let kp = bd.titik(p.kepala);
    let (st, ct) = p.leher[0].sin_cos();
    let (sd, cd) = p.leher[1].sin_cos();
    let (sm, cm) = p.leher[2].sin_cos();
    // sumbu kepala di ruang badan: miring -> tunduk -> toleh
    let bas = |f: f32, r: f32, u: f32| -> V3 {
        let (r, u) = (r * cm - u * sm, r * sm + u * cm);
        let (f, u) = (f * cd - u * sd, f * sd + u * cd);
        bd.arah([f * ct - r * st, f * st + r * ct, u])
    };
    let (hf, hr, hu) = (bas(1.0, 0.0, 0.0), bas(0.0, 1.0, 0.0), bas(0.0, 0.0, 1.0));
    let lk = if hamster { 1.8 } else { 2.8 };
    let (rf, rr, ru) = (14.2 * bk, 14.2 * bk + lk, 14.2 * bk);
    let mut kepala = Lapis { jenis: Jenis::Kepala, batang: vec![bt(plus(kp, kali(hr, -lk)), plus(kp, kali(hr, lk)), 14.2 * bk, 14.2 * bk, kr.bulu, kr.bulu)], k: 2.2, d: dekat(kp) + 5.0, tempel: vec![] };
    // moncong sedikit menonjol supaya terlihat dari samping
    let (mj, mr) = if kr.corak == Corak::Shiba { (10.8, 6.0) } else { (8.6, 6.4) };
    let moncong = plus(kp, bas(mj, 0.0, -4.6));
    kepala.batang.push(bt(moncong, moncong, mr, mr, kr.muka, kr.muka));
    if matches!(kr.corak, Corak::Hamster | Corak::Shiba) {
        let (f, sm, r) = if kr.corak == Corak::Hamster { (6.6, 8.4, 8.8) } else { (6.0, 7.4, 6.6) };
        for sisi in [-1.0f32, 1.0] {
            let c = plus(kp, bas(f, sm * sisi, if hamster { -6.6 } else { -5.6 }));
            kepala.batang.push(bt(c, c, r, r, kr.muka, kr.muka));
        }
    }
    let hadap_telinga = hf[1] * CK + hf[2] * SK;
    for sisi in [-1.0f32, 1.0] {
        let t = p.telinga;
        // pangkal, ujung, jari-jari keduanya; lalu bagian dalam dan lebarnya
        let (a, b, ra, rb, da, db, dl) = match kr.telinga {
            Telinga::Kucing => ([-1.0, 8.6, 9.0], [-2.0 - 5.0 * t, 13.2 + 3.5 * t, 22.0 - 5.5 * t], 6.0, 1.5, [1.0, 9.2, 11.0], [-1.0 - 5.0 * t, 12.3 + 3.3 * t, 18.8 - 5.0 * t], 2.7),
            Telinga::Tebal => ([-1.0, 8.6, 8.5], [-1.5 - 5.0 * t, 11.8 + 4.0 * t, 18.5 - 5.0 * t], 6.4, 2.8, [1.4, 9.0, 10.5], [0.4 - 5.0 * t, 11.2 + 3.8 * t, 17.0 - 4.6 * t], 3.0),
            Telinga::Panjang => ([-1.0, 5.6, 10.0], [-4.0 - 17.0 * t, 8.5 + 5.0 * t, 34.0 - 13.0 * t], 4.4, 3.7, [2.2, 5.9, 14.0], [-0.6 - 16.0 * t, 8.3 + 4.8 * t, 32.0 - 12.0 * t], 2.4),
            Telinga::Bulat => ([-2.0, 9.2, 13.0], [-2.5 - 2.0 * t, 10.2 + t, 15.2 - 2.0 * t], 4.8, 4.8, [1.8, 9.6, 12.0], [1.2 - 2.0 * t, 10.8 + t, 18.2 - 2.0 * t], 3.0),
        };
        let tt = |v: V3| plus(kp, bas(v[0], v[1] * sisi, v[2]));
        let wt = if kr.corak == Corak::Tiga && sisi > 0.0 { [ORANYE, ORANYE] } else { [kr.telinga_w[0], kr.telinga_w[1]] };
        kepala.batang.push(bt(tt(a), tt(b), ra, rb, wt[0], wt[1]));
        if hadap_telinga > -0.25 {
            let (a, b) = (layar(tt(da)), layar(tt(db)));
            let v = [b[0] - a[0], b[1] - a[1]];
            let l = (v[0] * v[0] + v[1] * v[1]).sqrt().max(0.1);
            let lebar = dl * hadap_telinga.abs().max(0.35);
            let (v, w) = ([v[0] * 0.62, v[1] * 0.62], [-v[1] / l * lebar, v[0] / l * lebar]);
            let det = w[0] * v[1] - w[1] * v[0];
            kepala.tempel.push(Tempel { c: [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], m: [v[1] / det, -v[0] / det, -w[1] / det, w[0] / det], skala: lebar, jauh: 14.0, alfa: halus((hadap_telinga + 0.25) / 0.35), lembut: 0.4, rupa: Rupa::Elips(kr.telinga_w[2]) });
        }
    }
    let muka = |f: f32, r: f32, u: f32, sx: f32, sy: f32, rupa: Rupa| {
        let (sx, sy) = (sx * bk, sy * bk);
        let l = (f * f + r * r + u * u).sqrt();
        let (f, r, u) = (f / l, r / l, u / l);
        let n = satuan(plus(plus(kali(hf, f / rf), kali(hr, r / rr)), kali(hu, u / ru)));
        let a = satuan(silang(n, hu));
        let a = if a[0] * hr[0] + a[1] * hr[1] + a[2] * hr[2] < 0.0 { kali(a, -1.0) } else { a };
        let b = silang(a, n);
        let b = if b[0] * hu[0] + b[1] * hu[1] + b[2] * hu[2] < 0.0 { kali(b, -1.0) } else { b };
        tempel(plus(kp, plus(plus(kali(hf, f * rf), kali(hr, r * rr)), kali(hu, u * ru))), kali(a, sx), kali(b, sy), n, rupa)
    };
    let gaya = match k.aksi {
        Aksi::Tidur | Aksi::Regang => GayaMata::Tidur,
        Aksi::Pusing => GayaMata::Pusing,
        _ => GayaMata::Senyum,
    };
    let kedip = { let q = (k.t + 1.1) % 3.7; if q < 0.16 { (q / 0.08 - 1.0).abs() } else { 1.0 } };
    let gaya = if k.aksi == Aksi::Pusing { gaya } else if p.mata > 0.5 { GayaMata::Biasa } else { gaya };
    // corak muka digambar sebelum mata
    match kr.corak {
        Corak::Tiga => {
            kepala.tempel.extend(muka(0.45, -0.62, 0.62, 8.0, 8.5, Rupa::Elips(HITAM)));
            kepala.tempel.extend(muka(0.42, 0.66, 0.60, 8.5, 9.0, Rupa::Elips(ORANYE)));
        }
        Corak::Topeng => {
            for (l, w) in [(12.5f32, 0.30f32), (11.2, 0.45), (9.8, 0.65), (8.2, 1.0)] {
                kepala.tempel.extend(muka(0.95, 0.0, -0.16, l, l * 0.92, Rupa::Elips(kr.bulu.campur([0.47, 0.35, 0.31], w))));
            }
        }
        Corak::Jas => kepala.tempel.extend(muka(0.90, 0.0, 0.10, 2.6, 9.0, Rupa::Elips(PUTIH))),
        Corak::Shiba => for sisi in [-1.0f32, 1.0] { kepala.tempel.extend(muka(0.78, 0.36 * sisi, 0.50, 2.3, 1.5, Rupa::Elips(kr.muka))); },
        Corak::Hamster => {
            for sisi in [-1.0f32, 1.0] { kepala.tempel.extend(muka(0.84, 0.42 * sisi, -0.14, 7.6, 8.8, Rupa::Elips(kr.muka))); }
        }
        _ => {}
    }
    for sisi in [-1.0f32, 1.0] {
        if kr.pipi > 0.0 {
            let mut e = muka(0.62, 0.66 * sisi, if hamster { -0.42 } else { -0.30 }, if hamster { 3.9 } else { 3.4 }, if hamster { 3.1 } else { 2.3 }, Rupa::Elips(PINK));
            if let Some(e) = &mut e { e.alfa *= kr.pipi; e.lembut = 0.55; }
            kepala.tempel.extend(e);
        }
        kepala.tempel.extend(muka(0.80, 0.43 * sisi, if hamster { -0.02 } else { 0.04 }, if hamster { 3.7 } else { 3.7 }, if hamster { 4.5 } else { 4.7 }, Rupa::Mata { buka: p.mata * kedip, gaya, lirik: k.lirik, iris: kr.iris, garis: kr.garis }));
        if kr.corak == Corak::Belang {
            kepala.tempel.extend(muka(0.10, 0.95 * sisi, -0.10, 1.0, 3.4, Rupa::Elips(kr.tua)));
        }
    }
    for (r, l) in [(0.0f32, 4.0), (-0.2, 3.0), (0.2, 3.0)] {
        if kr.corak != Corak::Belang { break; }
        kepala.tempel.extend(muka(0.56, r, 0.76, 1.05, l, Rupa::Elips(kr.tua)));
    }
    // hidung dan mulut di ujung moncong
    for (u, sx, sy, rupa) in [(-3.4, 3.4, 3.2, Rupa::Mulut(p.mulut, kr.garis)), (-1.3, if kr.corak == Corak::Shiba { 2.5 } else { 1.75 }, if kr.corak == Corak::Shiba { 1.7 } else { 1.15 }, Rupa::Elips(kr.hidung))] {
        kepala.tempel.extend(tempel(plus(kp, bas(mj + 6.2 + if hamster { 0.6 } else { 0.0 }, 0.0, u)), kali(hr, sx), kali(hu, sy), hf, rupa));
    }
    // kalung meteran jahit
    let lh = bd.titik(p.dada.campur(p.kepala, 0.42));
    let depan = plus(lh, kali(satuan(plus(maju, kali(hf, 0.5))), 6.5));
    let mut kalung = Lapis { jenis: Jenis::Lain, batang: vec![bt(plus(lh, kali(kanan, -7.0)), depan, 3.0, 3.0, kr.kalung, kr.kalung), bt(depan, plus(lh, kali(kanan, 7.0)), 3.0, 3.0, kr.kalung, kr.kalung)], k: 1.0, d: dekat(kp).max(db) + if dekat(kp) > db { 4.0 } else { -20.0 }, tempel: vec![] };
    let juntai = plus(depan, kali(atas, -9.0));
    kalung.batang.push(bt(plus(depan, kali(kanan, 1.5)), plus(juntai, kali(kanan, 2.5)), 2.3, 2.3, kr.kalung, kr.kalung));
    for i in 0..4 {
        let c = plus(depan.campur(juntai, 0.25 + i as f32 * 0.24), kali(kanan, 1.5 + 0.3 * i as f32));
        kalung.tempel.extend(tempel(plus(c, kali(maju, 1.5)), kali(kanan, if i % 2 == 0 { 1.5 } else { 0.9 }), kali(atas, 0.42), maju, Rupa::Elips(GELAP)));
    }
    if !hamster {
        lapis.push(kalung);
    }
    lapis.push(kepala);

    // mainan
    let mut bola = |c: V3, r: f32, sudut: f32| {
        let w = bd.titik(c);
        let mut l = Lapis { jenis: Jenis::Lain, batang: vec![bt(w, w, r, r, BENANG, BENANG)], k: 1.0, d: dekat(w) + 6.0, tempel: vec![] };
        let p = layar(w);
        for i in 0..5 {
            let (s, c) = (sudut + i as f32 * 1.25).sin_cos();
            let g = r * (0.15 + 0.13 * i as f32);
            l.tempel.push(Tempel { c: [p[0] - s * g, p[1] + c * g], m: [c / (r * 0.85), s / (r * 0.85), -s / (r * 0.85), c / (r * 0.85)], skala: r * 0.85, jauh: r * 2.0, alfa: 0.8, lembut: 0.0, rupa: Rupa::Busur([0.40, 0.20, 0.80], 0.07) });
        }
        lapis.push(l);
    };
    match k.aksi {
        Aksi::Sibuk => bola([18.0, 0.0, 8.0], 8.5, k.t * 3.5),
        Aksi::Ketik => {
            let u = 1.0 - halus(k.t / 0.18);
            let t = |f: f32, r: f32, z: f32| bd.titik([f + 14.0 * u, r, z]);
            let mut l = Lapis { jenis: Jenis::Lain, batang: vec![], k: 1.0, d: dekat(t(18.0, 0.0, 3.0)) + 1.0, tempel: vec![] };
            for f in [15.5, 19.5, 23.0] {
                l.batang.push(bt(t(f, -13.0, 2.4), t(f, 13.0, 2.4), 2.7, 2.7, TUTS_ALAS, TUTS_ALAS));
            }
            for (b, f) in [15.0f32, 18.6, 22.2].iter().enumerate() {
                for i in 0..7 {
                    let r = (i as f32 - 3.0) * 4.0;
                    // tuts menyala bergantian mengikuti ketikan
                    let nyala = ((k.t * 9.0) as usize * 5 + 3) % 21 == b * 7 + i;
                    l.tempel.extend(tempel(t(*f, r, 5.1), kali(kanan, 1.55), kali(maju, 1.35), [0.0, 0.0, 1.0], Rupa::Elips(if nyala { PITA } else { PUTIH })));
                }
            }
            lapis.push(l);
        }
        Aksi::Seret => bola([22.0, 0.0, 8.0], 8.0, k.fase * 6.28),
        Aksi::Makan => {
            let habis = halus((k.t - 0.4) / 2.6);
            if kr.makanan == Makanan::Kue {
                let c = bd.titik([25.0, 0.0, 2.5]);
                let r = 6.5 - 3.5 * habis;
                let mut l = Lapis { jenis: Jenis::Lain, batang: vec![bt(plus(c, [-r * 0.5, 0.0, 0.0]), plus(c, [r * 0.5, 0.0, 0.0]), r * 0.75, r * 0.75, [0.86, 0.62, 0.36], [0.86, 0.62, 0.36])], k: 1.0, d: dekat(c) - 6.0, tempel: vec![] };
                for (x, y) in [(-0.6f32, -0.2f32), (0.1, 0.35), (0.65, -0.25)] {
                    l.tempel.extend(tempel(plus(c, [x * r, y * r, 1.0]), [1.1, 0.0, 0.0], [0.0, 1.1, 0.0], [0.0, 0.0, 1.0], Rupa::Elips([0.42, 0.25, 0.14])));
                }
                lapis.push(l);
            } else {
                let ikan = kr.makanan == Makanan::Ikan;
                let ekor = if ikan { IKAN } else { [0.36, 0.72, 0.32] };
                let (a, b) = (bd.titik([25.0, -6.0 + 9.0 * habis, 2.5]), bd.titik([25.0, 5.0, 2.5]));
                let (e1, e2) = (bd.titik([22.0, 11.5, 2.5]), bd.titik([28.0, 11.5, 2.5]));
                let (ra, rb) = if ikan { (4.4 - 1.5 * habis, 2.6) } else { (1.8, 3.8) };
                let mata = if ikan { tempel(plus(a, [0.0, 1.0, 2.0]), [0.9, 0.0, 0.0], [0.0, 0.0, 0.9], [0.0, 1.0, 0.0], Rupa::Elips(GELAP)) } else { None };
                lapis.push(Lapis { jenis: Jenis::Lain, batang: vec![bt(a, b, ra, rb, IKAN, IKAN), bt(b, e1, 2.0, 1.8, ekor, ekor), bt(b, e2, 2.0, 1.8, ekor, ekor)], k: 1.5, d: dekat(a) - 6.0, tempel: mata.into_iter().collect() });
            }
        }
        _ => {}
    }
    lapis.sort_by(|a, b| a.d.total_cmp(&b.d));

    // hiasan yang melayang
    let mut terbang: Vec<Terbang> = Vec::new();
    let kl = layar(kp);
    match k.aksi {
        Aksi::Tidur => for i in 0..3 {
            let q = (k.t * 0.32 + i as f32 / 3.0).fract();
            terbang.push(Terbang { c: [kl[0] + 12.0 + 13.0 * q + (q * 9.0).sin() * 1.5, kl[1] - 13.0 - 22.0 * q], r: 1.9 + 2.4 * q, putar: 0.12, alfa: bukit(q, 0.0, 1.0).min(0.7) / 0.7, h: Hias::Zzz, w: [0.45, 0.42, 0.75] });
        },
        Aksi::Dengkur => for i in 0..3 {
            let q = (k.t * 0.75 + i as f32 / 3.0).fract();
            terbang.push(Terbang { c: [kl[0] + [-17.0, 16.0, 4.0][i] + (q * 7.0).sin() * 2.0, kl[1] - 12.0 - 20.0 * q], r: 5.5, putar: 0.0, alfa: bukit(q, 0.0, 1.0).min(0.6) / 0.6, h: Hias::Hati, w: [0.98, 0.36, 0.48] });
        },
        Aksi::Pusing => for i in 0..4 {
            let q = k.t * 4.0 + i as f32 * 1.571;
            terbang.push(Terbang { c: [kl[0] + q.cos() * 16.0, kl[1] - 17.0 + q.sin() * 5.0], r: 4.0, putar: q, alfa: halus((k.t - 0.8) / 0.3) * halus((2.9 - k.t) / 0.3), h: Hias::Bintang, w: [1.0, 0.80, 0.20] });
        },
        Aksi::Senang => for i in 0..5 {
            let q = (k.t * 1.1 + i as f32 * 0.2).fract();
            let a = i as f32 * 1.257 - 1.57;
            terbang.push(Terbang { c: [a.cos() * (20.0 + 18.0 * q), -26.0 + a.sin() * (16.0 + 14.0 * q)], r: 4.2, putar: q * 3.0, alfa: bukit(q, 0.0, 1.0), h: Hias::Bintang, w: if i % 2 == 0 { [1.0, 0.80, 0.20] } else { PITA } });
        },
        Aksi::Meong => for i in 0..3 {
            let a = (i as f32 - 1.0) * 0.5;
            let j = 23.0 + 4.0 * bukit(k.t, 0.1, 1.0);
            terbang.push(Terbang { c: [kl[0] + a.sin() * j, kl[1] - 4.0 - a.cos() * j], r: 3.6, putar: a, alfa: bukit(k.t, 0.1, 1.0), h: Hias::Garis, w: GELAP });
        },
        Aksi::Sibuk => {
            let q = (k.t * 0.6).fract();
            terbang.push(Terbang { c: [kl[0] + 17.0 + 4.0 * q, kl[1] - 10.0 + 9.0 * q * q], r: 4.0, putar: 0.0, alfa: bukit(q, 0.0, 1.0), h: Hias::Tetes, w: [0.35, 0.68, 0.98] });
        }
        _ => {}
    }

    // pelukisan: petak yang jauh dari badan dilewati
    let kecil = SETENGAH * 2.0 / n as f32;
    const TEPI: f32 = 2.7;
    // seberapa jauh kepala dan badan melebur
    let satu = if hamster { 10.0 } else { 6.5 };
    let jatuhan = jatuhan.into_inner();
    // makin tinggi dari lantai, bayangannya makin lembut dan tipis
    let tinggi = p.lompat.max(0.0);
    let (lembut, pekat) = (4.5 + tinggi * 0.22, 0.40 / (1.0 + tinggi * 0.022));
    let mut bayang: Vec<&Batang> = Vec::with_capacity(32);
    let mut hasil = vec![0u8; n * n * 4];
    const PETAK: usize = 8;
    let mut dekatnya: Vec<&Lapis> = Vec::with_capacity(12);
    for ty in (0..n).step_by(PETAK) {
        for tx in (0..n).step_by(PETAK) {
            let t = [(tx as f32 + 4.0) * kecil - SETENGAH, (ty as f32 + 4.0) * kecil - PIJAK];
            let jangkau = 5.7 * kecil + 3.4;
            dekatnya.clear();
            dekatnya.extend(lapis.iter().filter(|l| l.jarak(t).0 < jangkau + l.k + TEPI + if l.jenis == Jenis::Lain { 0.0 } else { satu }));
            bayang.clear();
            bayang.extend(jatuhan.iter().filter(|b| b.jarak([t[0], t[1] / SK]).0 < jangkau * 2.0 + lembut));
            let ada_bayang = !bayang.is_empty();
            let ada_hias = terbang.iter().any(|h| h.alfa > 0.0 && (h.c[0] - t[0]).hypot(h.c[1] - t[1]) < h.r * 1.4 + jangkau);
            if dekatnya.is_empty() && !ada_bayang && !ada_hias { continue; }
            for y in ty..(ty + PETAK).min(n) {
                for x in tx..(tx + PETAK).min(n) {
                    let q = [(x as f32 + 0.5) * kecil - SETENGAH, (y as f32 + 0.5) * kecil - PIJAK];
                    let tutup = |d: f32| (0.5 - d / kecil).clamp(0.0, 1.0);
                    let mut w: Warna = [0.0; 3];
                    let mut alfa = 0.0f32;
                    let timpa = |w: &mut Warna, alfa: &mut f32, c: Warna, a: f32| {
                        for i in 0..3 { w[i] = c[i] * a + w[i] * (1.0 - a); }
                        *alfa = a + *alfa * (1.0 - a);
                    };
                    let mut jarak = [(1e6f32, BULU); 16];
                    let mut luar = 1e6f32;
                    let (mut jb, mut jk) = (1e6f32, 1e6f32);
                    for (i, l) in dekatnya.iter().enumerate().take(16) {
                        jarak[i] = l.jarak(q);
                        luar = luar.min(jarak[i].0);
                        match l.jenis { Jenis::Badan => jb = jarak[i].0, Jenis::Kepala => jk = jarak[i].0, Jenis::Lain => {} }
                    }
                    let mut menyatu = 1e6f32;
                    if jb < 1e5 && jk < 1e5 {
                        let t = (0.5 + 0.5 * (jb - jk) / satu).clamp(0.0, 1.0);
                        menyatu = jb.campur(jk, t) - satu * t * (1.0 - t);
                        luar = luar.min(menyatu);
                    }
                    if ada_bayang && luar > TEPI - 1.0 {
                        let d = bayang.iter().fold(1e6f32, |d, b| d.min(b.jarak([q[0], q[1] / SK]).0));
                        timpa(&mut w, &mut alfa, [0.05, 0.04, 0.14], pekat * halus(0.5 - d / (lembut * 2.0)));
                    }
                    if !dekatnya.is_empty() {
                        // garis tipis gelap di luar stiker supaya tetap terlihat di latar putih
                        timpa(&mut w, &mut alfa, [0.1, 0.1, 0.18], 0.22 * tutup(luar - TEPI - 0.55));
                        timpa(&mut w, &mut alfa, [1.0; 3], tutup(luar - TEPI));
                        for (i, l) in dekatnya.iter().enumerate().take(16) {
                            let (d, c) = jarak[i];
                            // kepala memudar ke badan, jadi tidak ada garis sambungan di leher
                            let (d, a) = match l.jenis {
                                Jenis::Badan if menyatu < 1e5 => (menyatu, tutup(menyatu)),
                                Jenis::Kepala if menyatu < 1e5 => (menyatu, tutup(menyatu) * halus(0.75 - d / 5.0)),
                                _ => (d, tutup(d)),
                            };
                            // bagian di belakang sedikit gelap di dekat bagian yang menimpanya
                            if l.jenis == Jenis::Lain && d > 0.0 && d < 5.0 && luar < 0.0 { timpa(&mut w, &mut alfa, [0.30, 0.20, 0.25], 0.13 * (1.0 - d / 5.0).powi(2) * tutup(luar)); }
                            if a <= 0.0 { continue; }
                            let terang = 1.02 + 0.05 * halus(-d / 11.0) - if l.jenis == Jenis::Lain { 0.09 } else { 0.13 } * halus(1.0 + d / 4.5);
                            let mut c = c.map(|v| (v * terang).min(1.0));
                            for e in &l.tempel {
                                let v = [q[0] - e.c[0], q[1] - e.c[1]];
                                if v[0].abs() > e.jauh || v[1].abs() > e.jauh { continue; }
                                let (u, v) = (e.m[0] * v[0] + e.m[1] * v[1], e.m[2] * v[0] + e.m[3] * v[1]);
                                isi(&mut c, e, u, v, k.t, kecil);
                            }
                            timpa(&mut w, &mut alfa, c, a);
                        }
                    }
                    if ada_hias {
                        for h in &terbang {
                            let d = h.jarak(q);
                            timpa(&mut w, &mut alfa, [1.0; 3], tutup(d - 1.5) * h.alfa);
                            timpa(&mut w, &mut alfa, h.w, tutup(d) * h.alfa);
                        }
                    }
                    let o = (y * n + x) * 4;
                    for i in 0..3 { hasil[o + i] = (w[i] * 255.0 + 0.5) as u8; }
                    hasil[o + 3] = (alfa * 255.0 + 0.5) as u8;
                }
            }
        }
    }
    hasil
}

/// Warnai satu tempelan di titik setempat (u kanan, v atas; 1 = tepi).
fn isi(c: &mut Warna, e: &Tempel, u: f32, v: f32, t: f32, kecil: f32) {
    let r = (u * u + v * v).sqrt();
    let tutup = |d: f32| (0.5 - d * e.skala / kecil).clamp(0.0, 1.0) * e.alfa;
    let mut beri = |w: Warna, a: f32| *c = c.campur(w, a);
    match &e.rupa {
        Rupa::Elips(w) => beri(*w, halus(0.5 - (r - 1.0) / (2.0 * e.lembut + kecil / e.skala)) * e.alfa),
        Rupa::Busur(w, tebal) => if u.abs() < 1.0 { beri(*w, tutup((v - 0.35 * u * u).abs() - tebal)) },
        Rupa::Mulut(buka, garis) => {
            if *buka > 0.08 {
                let q = (u / 0.72).hypot((v + 0.25 + 0.6 * buka) / (0.25 + 0.75 * buka));
                beri([0.55, 0.16, 0.24], tutup((q - 1.0) * 0.7));
                beri(PINK, tutup(((u / 0.5).hypot((v + 0.75 + 0.8 * buka) / 0.45) - 1.0) * 0.5) * (tutup((q - 1.0) * 0.7)));
            }
            // senyum kucing: dua lengkung
            let x = u.abs() - 0.42;
            beri(*garis, tutup(((x.hypot(v + 0.05) - 0.42).abs() - 0.10).max(v + 0.05)));
        }
        Rupa::Mata { buka, gaya, lirik, iris, garis } => match gaya {
            GayaMata::Pusing if t > 0.8 => {
                let q = (u.abs() - v.abs()).abs() * 0.7 - 0.17;
                beri(*garis, tutup(q.max(r - 0.95)));
            }
            _ if *buka > 0.22 => {
                let w = v / buka.min(1.0);
                let luar = (u * u + w * w).sqrt() - 1.0;
                let a = tutup(luar * buka.min(1.0));
                beri(GELAP, a);
                let (x, y) = (u - lirik[0] * 0.2, v - lirik[1] * 0.2);
                if let Some([gelap, terang]) = iris {
                    beri(*gelap, tutup(x.hypot(y) - 0.80) * a);
                    beri(*terang, tutup((x / 0.62).hypot((y + 0.38) / 0.36) - 1.0) * a * 0.8);
                }
                let (x, y) = (u - lirik[0] * 0.3, v - lirik[1] * 0.26);
                beri(GELAP, tutup((x / 0.52).hypot(y / 0.62) - 1.0) * a);
                beri([1.0; 3], tutup((u + 0.30).hypot(v - 0.38) - 0.27) * a);
                beri([1.0; 3], tutup((u - 0.30).hypot(v + 0.34) - 0.13) * a);
            }
            _ => {
                // terpejam: senyum melengkung ke atas, tidur melengkung ke bawah
                let s = if *gaya == GayaMata::Senyum { -1.0 } else { 1.0 };
                let y = v + s * 0.12 - s * 0.42 * (u * u - 0.35);
                beri(*garis, tutup((y.abs() * 0.85 - 0.14).max(u.abs() - 0.92)));
            }
        },
    }
}

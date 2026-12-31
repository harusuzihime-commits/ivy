//! Adegan berdua: bertarung (pasang kuda-kuda, saling pukul, bergumul di awan debu, yang kalah terpental)
//! dan romantis (mendekat, tempel pipi, menjilati temannya, lalu tidur berdampingan atau joget).

use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Jenis { Tarung, Mesra }

const HATI: usize = 0;
const BINTANG: usize = 1;
const DEBU: usize = 2;
const GAMBAR: [&[u8]; 3] = [include_bytes!("../mainan/hati.png"), include_bytes!("../mainan/bintang.png"), include_bytes!("../mainan/debu.png")];
const JARAK: f32 = 0.6;

/// Satu hati, bintang, atau kepul debu. Letaknya di layar.
struct Butir { g: usize, x: f32, y: f32, vx: f32, vy: f32, berat: f32, besar: f32, sudut: f32, putar: f32, lahir: f64, umur: f32,
    /// hanya untuk satu gambar ini (bintang pusing)
    sekejap: bool }

/// Jendela tembus klik di atas kedua kucing, tempat butir-butirnya digambar.
struct Efek { l: Lapis, g: Vec<Potong>, butir: Vec<Butir>, x: f32, y: f32, kosong: bool }
impl Efek {
    fn baru(s: f32) -> anyhow::Result<Efek> {
        let n = (s * 0.6) as u32;
        let g = GAMBAR.iter().map(|b| {
            let mut img = image::load_from_memory(b)?.to_rgba8();
            for p in img.pixels_mut() {
                let v = p.0[3] as u32;
                *p = image::Rgba([(p.0[2] as u32 * v / 255) as u8, (p.0[1] as u32 * v / 255) as u8, (p.0[0] as u32 * v / 255) as u8, v as u8]);
            }
            let img = image::imageops::resize(&img, n, n, image::imageops::FilterType::Triangle);
            Ok(Potong { x: 0, y: 0, w: n as usize, px: img.as_raw().chunks_exact(4).map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]])).collect(), arah: Vec::new() })
        }).collect::<anyhow::Result<Vec<_>>>()?;
        let l = Lapis::tembus((s * 2.8) as usize)?;
        Ok(Efek { l, g, butir: Vec::new(), x: 0.0, y: 0.0, kosong: false })
    }
    fn maju(&mut self, dt: f32, now: f64) {
        self.butir.retain(|b| !b.sekejap && ((now - b.lahir) as f32) < b.umur);
        for b in self.butir.iter_mut() {
            b.vy += b.berat * dt;
            b.vx *= (-dt * 1.6).exp();
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.sudut += b.putar * dt;
        }
    }
    fn pasang(&mut self, now: f64) {
        let s = self.l.sisi as i32;
        let (ax, ay) = ((self.x - s as f32 / 2.0).round(), (self.y - s as f32 / 2.0).round());
        if self.butir.is_empty() && self.kosong { return }
        let isi = self.l.titik();
        isi.fill(0);
        for b in &self.butir {
            let (t, g) = ((now - b.lahir) as f32 / b.umur, &self.g[b.g]);
            // muncul membal, hilangnya memudar
            let u = if b.sekejap { 1.0 } else { ((now - b.lahir) as f32 / 0.16).min(1.0) };
            let d = b.besar * (u * (1.0 + 0.55 * (1.0 - u) * u * 4.0)).max(0.05) * if b.g == DEBU { 0.75 + 0.5 * t } else { 1.0 };
            let alfa = (((1.0 - t) / 0.4).min(1.0) * if b.g == DEBU { 235.0 } else { 256.0 }) as u32;
            let (cx, cy, j) = (b.x - ax, b.y - ay, d * 0.72);
            let ((sn, cs), m, k) = (b.sudut.sin_cos(), g.w as f32 / 2.0, g.w as f32 / d);
            for y in ((cy - j) as i32).max(0)..((cy + j) as i32 + 1).min(s) {
                for x in ((cx - j) as i32).max(0)..((cx + j) as i32 + 1).min(s) {
                    let (u, v) = ((x as f32 - cx) * k, (y as f32 - cy) * k);
                    let w = g.di(((u * cs + v * sn + m) * 256.0) as i32, ((v * cs - u * sn + m) * 256.0) as i32, g.w as i32);
                    if w.1 == 0 { continue }
                    let (rb, ag) = ((w.0 * alfa >> 8) & 0xFF00FF, (w.1 * alfa >> 8) & 0xFF00FF);
                    let sisa = 256 - (ag >> 16);
                    let o = &mut isi[(y * s + x) as usize];
                    *o = (rb + (((*o & 0xFF00FF) * sisa >> 8) & 0xFF00FF)) | (ag + ((((*o >> 8) & 0xFF00FF) * sisa >> 8) & 0xFF00FF)) << 8;
                }
            }
        }
        self.kosong = self.butir.is_empty();
        self.l.tempel(ax as i32, ay as i32, s);
    }
}

pub(super) struct Adegan {
    jenis: Jenis,
    /// kedua pemainnya; yang pertama berdiri di kiri
    pub id: [String; 2],
    tahap: u8,
    mulai: f64,
    /// titik tengahnya, dihitung dari tepi kiri pijakan (jendelanya bisa digeser)
    tengah: f32,
    menang: usize,
    pukulan: u32,
    kena: bool,
    butir_lagi: f64,
    /// adegan selesai, tinggal menunggu butirnya hilang
    bubar: bool,
    efek: Efek,
}

fn alas(k: &Kucing) -> f32 { k.pijak.map_or(0.0, |p| p.k.l as f32) }
fn pakai(k: &mut Kucing, a: Aksi, now: f64) {
    if k.aksi != a { k.ganti(a, now, 90.0) }
    k.sampai = now + 90.0;
}

/// Dua kucing ini bisa main berdua sekarang?
pub(super) fn cocok(a: &Kucing, b: &Kucing) -> bool {
    let luang = |k: &Kucing| k.pegang.is_none() && !k.adegan && k.di_tanah() && !matches!(k.aksi, Pingsan | Mendarat | Elus | Nempel);
    a.id != b.id && luang(a) && luang(b) && (a.y - b.y).abs() < 4.0 && a.pijak.map(|p| p.h) == b.pijak.map(|p| p.h) && layar(a.x, a.y - 9.0).0.l == layar(b.x, b.y - 9.0).0.l
}

impl Adegan {
    pub fn baru(jenis: Jenis, a: &Kucing, b: &Kucing, r: &mut Acak, now: f64) -> anyhow::Result<Adegan> {
        let (a, b) = if a.x <= b.x { (a, b) } else { (b, a) };
        let s = a.sisi as f32;
        let (l, k) = batas(a);
        let ruang = s * if jenis == Jenis::Tarung { 0.75 } else { 0.4 };
        let tengah = if k - l < ruang * 2.0 { (l + k) / 2.0 } else { ((a.x + b.x) / 2.0).clamp(l + ruang, k - ruang) };
        let kuat = |k: &Kucing| match k.id.as_str() { "oren" | "belacan" => 1.5, "abu" | "moka" => 0.8, _ => 1.0 };
        let menang = (r.f() * (kuat(a) + kuat(b)) > kuat(a)) as usize;
        Ok(Adegan { jenis, id: [a.id.clone(), b.id.clone()], tahap: 0, mulai: now, tengah: tengah - alas(a), menang, pukulan: 0, kena: false, butir_lagi: 0.0, bubar: false, efek: Efek::baru(s)? })
    }
    pub fn jendela(&self) -> H { self.efek.l.h }
    pub fn main(&self, id: &str) -> bool { !self.bubar && self.id.iter().any(|i| i == id) }
    fn lanjut(&mut self, now: f64) {
        self.tahap += 1;
        self.mulai = now;
        self.kena = false;
        self.butir_lagi = now;
    }
    fn tebar(&mut self, g: usize, n: usize, x: f32, y: f32, s: f32, r: &mut Acak, now: f64) {
        for _ in 0..n {
            let b = match g {
                HATI => Butir { g, x: x + r.antara(-0.2, 0.2) * s, y, vx: r.antara(-0.22, 0.22) * s, vy: r.antara(-0.62, -0.38) * s, berat: 0.0, besar: s * r.antara(0.1, 0.19), sudut: r.antara(-0.3, 0.3), putar: r.antara(-0.4, 0.4), lahir: now, umur: r.antara(1.2, 1.9), sekejap: false },
                BINTANG => Butir { g, x, y, vx: r.antara(-2.0, 2.0) * s, vy: r.antara(-2.4, -0.7) * s, berat: 4.6 * s, besar: s * r.antara(0.1, 0.17), sudut: r.antara(0.0, 6.0), putar: r.antara(-9.0, 9.0), lahir: now, umur: r.antara(0.5, 0.85), sekejap: false },
                _ => Butir { g, x: x + r.antara(-0.1, 0.1) * s, y, vx: r.antara(-0.9, 0.9) * s, vy: r.antara(-0.7, 0.05) * s, berat: 0.0, besar: s * r.antara(0.2, 0.34), sudut: r.antara(0.0, 6.0), putar: r.antara(-2.0, 2.0), lahir: now, umur: r.antara(0.4, 0.7), sekejap: false },
            };
            self.efek.butir.push(b);
        }
    }

    /// Satu langkah. false = sudah selesai dan boleh dibuang.
    pub fn maju(&mut self, semua: &mut [Kucing], r: &mut Acak, now: f64, dt: f32, skala: f32) -> bool {
        self.efek.maju(dt, now);
        if !self.bubar {
            let [i, j] = [0, 1].map(|n| semua.iter().position(|k| k.id == self.id[n]).unwrap_or(usize::MAX));
            let terpental = self.jenis == Jenis::Tarung && self.tahap >= 4;
            let batal = i == usize::MAX || j == usize::MAX || [i, j].iter().any(|&n| {
                let k = &semua[n];
                k.pegang.is_some() || (!terpental && (!k.di_tanah() || matches!(k.aksi, Pingsan | Mendarat)))
            }) || (!terpental && (semua[i].y - semua[j].y).abs() > 6.0);
            if batal {
                if std::env::var_os("IVY_ADEGAN").is_some() && i < 9 && j < 9 { crate::lapor::catat(format!("adegan batal tahap {} {:?} {:?} y {} {}", self.tahap, semua[i].aksi, semua[j].aksi, semua[i].y, semua[j].y)) }
                self.akhiri(semua, now, r);
            } else {
                let (kecil, besar) = (i.min(j), i.max(j));
                let (x, y) = semua.split_at_mut(besar);
                let (x, y) = (&mut x[kecil], &mut y[0]);
                let (a, b) = if i < j { (x, y) } else { (y, x) };
                for k in [&mut *a, &mut *b] {
                    k.jeda_teman = now + 9.0;
                    k.jeda_main = now + 1.5;
                    k.main = false;
                    if k.aksi == Elus { k.elus = k.elus.max(k.sisi as f32 * 0.5) }
                }
                let selesai = match self.jenis { Jenis::Tarung => self.tarung(a, b, r, now, skala), Jenis::Mesra => self.mesra(a, b, r, now) };
                if selesai && std::env::var_os("IVY_ADEGAN").is_some() { crate::lapor::catat(format!("adegan selesai tahap {} lama {:.1}", self.tahap, now - self.mulai)) }
                if selesai { self.akhiri(semua, now, r) }
            }
        }
        self.efek.pasang(now);
        !self.bubar || !self.efek.butir.is_empty()
    }
    fn akhiri(&mut self, semua: &mut [Kucing], now: f64, r: &mut Acak) {
        self.bubar = true;
        for k in semua.iter_mut().filter(|k| self.id.contains(&k.id)) {
            k.adegan = false;
            k.jeda_teman = now + r.antara(12.0, 25.0) as f64;
            if k.pegang.is_some() || !k.di_tanah() { continue }
            match k.aksi {
                Tidur => k.sampai = now + r.antara(18.0, 40.0) as f64,
                Pingsan | Mendarat | Joget => {}
                _ => k.ganti(Diam, now, r.antara(2.0, 5.0) as f64),
            }
        }
    }
    /// Datang ke tempatnya masing-masing, lalu berhadapan. true = sudah siap.
    fn datang(&mut self, a: &mut Kucing, b: &mut Kucing, now: f64, jarak: f32, lari: bool) -> bool {
        let (s, t) = (a.sisi as f32, self.tengah + alas(a));
        let mut siap = true;
        for (k, ke) in [(&mut *a, t - s * jarak / 2.0), (&mut *b, t + s * jarak / 2.0)] {
            let sisa = ke - k.x;
            if sisa.abs() < s * 0.03 {
                k.x = ke;
                if matches!(k.aksi, Jalan | Lari) { k.ganti(Diam, now, 90.0) }
            } else {
                siap = false;
                let gerak = if lari { Lari } else { Jalan };
                if k.aksi != gerak || k.kiri != (sisa < 0.0) { k.ganti(gerak, now, 90.0) }
                (k.tujuan, k.kiri) = (ke, sisa < 0.0);
            }
        }
        if siap { (a.kiri, b.kiri) = (false, true) }
        siap
    }

    fn tarung(&mut self, a: &mut Kucing, b: &mut Kucing, r: &mut Acak, now: f64, skala: f32) -> bool {
        let (s, lama) = (a.sisi as f32, (now - self.mulai) as f32);
        let t = self.tengah + alas(a);
        let y = a.y - s * 0.3;
        (self.efek.x, self.efek.y) = (t, a.y - s * 0.75);
        let (kiri, kanan) = (t - s * JARAK / 2.0, t + s * JARAK / 2.0);
        match self.tahap {
            0 => {
                if self.datang(a, b, now, JARAK, true) { self.lanjut(now) }
                return lama > 12.0;
            }
            // pasang kuda-kuda, saling menggertak
            1 => {
                pakai(a, if lama < 0.8 { Intai } else { Marah }, now);
                pakai(b, Marah, now);
                if lama > 2.2 { self.lanjut(now) }
            }
            // saling pukul bergantian
            2 => {
                let giliran = (self.pukulan as usize + self.menang) % 2;
                let (p, q, arah, xp, xq) = if giliran == 0 { (a, b, 1.0, kiri, kanan) } else { (b, a, -1.0, kanan, kiri) };
                pakai(p, Pukul, now);
                pakai(q, Marah, now);
                // maju menyambar, lalu mundur lagi
                let maju = (lama / 0.16).min(1.0) * (1.0 - ((lama - 0.2) / 0.3).clamp(0.0, 1.0));
                let mundur = ((lama - 0.14) / 0.1).clamp(0.0, 1.0) * (1.0 - ((lama - 0.26) / 0.3).clamp(0.0, 1.0));
                p.x = xp + arah * s * 0.2 * maju;
                q.x = xq + arah * s * 0.14 * mundur;
                if lama > 0.14 && !self.kena {
                    self.kena = true;
                    q.pegas.tabrak(1500.0, (arah, 0.0));
                    bunyi("tarung");
                    self.tebar(BINTANG, 3, xq - arah * s * 0.12, y, s, r, now);
                    self.tebar(DEBU, 2, xq - arah * s * 0.05, y + s * 0.15, s, r, now);
                }
                if lama > 0.6 {
                    self.pukulan += 1;
                    (self.mulai, self.kena) = (now, false);
                    if self.pukulan >= 4 { self.lanjut(now) }
                }
            }
            // bergumul di dalam awan debu
            3 => {
                let m = (lama / 0.18).min(1.0);
                let g = |f: f32, n: f32| ((lama * f + n).sin() + (lama * f * 1.7 + n * 2.0).sin()) * 0.08 * s;
                a.x = kiri + (t - s * 0.16 - kiri) * m + g(21.0, 0.0) * m;
                b.x = kanan + (t + s * 0.16 - kanan) * m + g(18.0, 2.0) * m;
                pakai(a, Putar, now);
                pakai(b, Gelinding, now);
                b.kiri = true;
                if now >= self.butir_lagi {
                    self.butir_lagi = now + 0.035;
                    let (u, j) = (r.antara(0.0, 6.28), r.antara(0.1, 0.42) * s);
                    let (vx, vy) = (u.cos() * s * 0.5, u.sin() * s * 0.3 - s * 0.1);
                    self.efek.butir.push(Butir { g: DEBU, x: t + u.cos() * j * 1.25, y: y - s * 0.02 + u.sin() * j * 0.75, vx, vy, berat: 0.0, besar: s * r.antara(0.34, 0.52), sudut: u, putar: r.antara(-3.0, 3.0), lahir: now, umur: r.antara(0.34, 0.55), sekejap: false });
                    if r.f() < 0.22 { self.tebar(BINTANG, 1, t, y - s * 0.1, s, r, now) }
                    bunyi("tarung");
                }
                if lama > 2.3 {
                    let (k, arah) = if self.menang == 0 { (&mut *b, 1.0) } else { (&mut *a, -1.0) };
                    // yang kalah terpental
                    (k.vx, k.vy, k.lompat) = (arah * r.antara(520.0, 820.0) * skala, -r.antara(950.0, 1250.0) * skala, false);
                    k.kiri = arah > 0.0;
                    k.lepas(now);
                    let m = if self.menang == 0 { a } else { b };
                    m.kiri = arah < 0.0;
                    m.ganti(Senang, now, 90.0);
                    self.tebar(BINTANG, 6, t, y, s, r, now);
                    self.tebar(DEBU, 5, t, y + s * 0.1, s, r, now);
                    self.lanjut(now);
                }
            }
            // yang menang berjoget, yang kalah pusing dikelilingi bintang
            4 => {
                let (m, k) = if self.menang == 0 { (a, b) } else { (b, a) };
                if k.aksi == Jatuh { return lama > 6.0 }
                (self.efek.x, self.efek.y) = (k.x, k.y - s * 0.75);
                k.ganti(Pingsan, now, 90.0);
                k.sampai = now + 90.0;
                if !matches!(m.aksi, Jatuh | Angkat) { m.ganti(Joget, now, 5.5) }
                self.tebar(DEBU, 5, k.x, k.y - s * 0.06, s, r, now);
                self.lanjut(now);
            }
            _ => {
                let k = if self.menang == 0 { b } else { a };
                if matches!(k.aksi, Jatuh | Angkat) { return true }
                pakai(k, Pingsan, now);
                (self.efek.x, self.efek.y) = (k.x, k.y - s * 0.75);
                // tiga bintang berputar di atas kepalanya: satu butir singkat per gambar
                for n in 0..3 {
                    let u = lama * 4.2 + n as f32 * 2.094;
                    self.efek.butir.push(Butir { g: BINTANG, x: k.x + u.cos() * s * 0.24, y: k.y - s * 0.6 + u.sin() * s * 0.06, vx: 0.0, vy: 0.0, berat: 0.0, besar: s * (0.13 + 0.03 * u.sin()), sudut: u, putar: 0.0, lahir: now, umur: 1.0, sekejap: true });
                }
                if lama > 3.6 {
                    k.ganti(Kaget, now, 0.0);
                    self.bubar_sopan(k, now);
                    return true;
                }
            }
        }
        false
    }
    fn bubar_sopan(&mut self, k: &mut Kucing, now: f64) {
        self.efek.butir.clear();
        k.jeda_teman = now + 10.0;
    }

    fn mesra(&mut self, a: &mut Kucing, b: &mut Kucing, r: &mut Acak, now: f64) -> bool {
        let (s, lama) = (a.sisi as f32, (now - self.mulai) as f32);
        let t = self.tengah + alas(a);
        (self.efek.x, self.efek.y) = (t, a.y - s * 0.75);
        let atas = a.y - s * 0.5;
        let mut hati = |e: &mut Self, jeda: f32, x: f32, r: &mut Acak| {
            if now >= e.butir_lagi {
                e.butir_lagi = now + (jeda * r.antara(0.7, 1.3)) as f64;
                e.tebar(HATI, 1, x, atas, s, r, now);
            }
        };
        match self.tahap {
            0 => {
                if self.datang(a, b, now, JARAK, false) { self.lanjut(now) }
                return lama > 25.0;
            }
            // malu-malu
            1 => {
                pakai(a, Senang, now);
                pakai(b, if lama < 0.7 { Bingung } else { Senang }, now);
                hati(self, 0.6, t, r);
                if lama > 1.9 { self.lanjut(now) }
            }
            // tempel pipi
            2 => {
                let m = (lama / 0.6).min(1.0);
                let m = m * m * (3.0 - 2.0 * m);
                let goyang = (lama * 3.4).sin() * 0.012 * s * m;
                let j = s * (JARAK - 0.14 * m) / 2.0;
                (a.x, b.x) = (t - j + goyang, t + j + goyang);
                pakai(a, Mesra, now);
                pakai(b, Mesra, now);
                if lama > 0.6 && !self.kena {
                    self.kena = true;
                    bunyi("mesra");
                    self.efek.butir.push(Butir { g: HATI, x: t, y: atas - s * 0.05, vx: 0.0, vy: -s * 0.2, berat: 0.0, besar: s * 0.42, sudut: 0.0, putar: 0.0, lahir: now, umur: 2.0, sekejap: false });
                }
                if lama > 0.6 { hati(self, 0.3, t, r) }
                if lama > 3.6 { self.lanjut(now) }
            }
            // yang satu menjilati temannya
            3 => {
                let (p, q) = if self.menang == 0 { (&mut *a, &mut *b) } else { (&mut *b, &mut *a) };
                pakai(p, Jilat, now);
                pakai(q, Mesra, now);
                let x = q.x;
                hati(self, 0.7, x, r);
                if lama > 4.0 {
                    self.pukulan = (r.f() < 0.35) as u32;
                    self.lanjut(now);
                }
            }
            // tidur berdampingan, atau joget bareng
            _ => {
                let gaya = if self.pukulan == 1 { Joget } else { Tidur };
                pakai(a, gaya, now);
                pakai(b, gaya, now);
                hati(self, if gaya == Joget { 0.45 } else { 1.8 }, t, r);
                if lama > if gaya == Joget { 5.0 } else { 12.0 } {
                    for k in [a, b] { k.sampai = now + 0.5 }
                    return true;
                }
            }
        }
        false
    }
}

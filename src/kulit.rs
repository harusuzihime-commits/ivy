//! Kulit tema: menggambar komponen dari data (assets/kulit/<id>.zip, dibuat alat/kulit.py dari halaman contoh).
//! Satu komponen = tumpukan lapisan SVG dengan pose per keadaan; Rust hanya mencampur pose dan menempel tekstur.

use crate::tema;
use eframe::egui::{self, Color32, Mesh, Painter, Pos2, Rect, Shape, TextureHandle, TextureOptions, Vec2, pos2, vec2};
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Read;
use std::sync::{Arc, Condvar, Mutex};

#[derive(Deserialize, Clone)]
pub struct Pose {
    /// x, y, lebar, tinggi; masing-masing = tetap + a * lebar komponen + b * tinggi komponen
    k: [[f32; 3]; 4],
    /// matriks 2x2 (a b c d) + geseran titik tengah
    m: [f32; 6],
    o: f32,
    a: Option<String>,
    w: Option<String>,
    g: Option<HashMap<String, String>>,
}

#[derive(Deserialize)]
pub struct Lapis {
    a: String,
    s: Option<[f32; 4]>,
    t: Option<[f32; 4]>,
    #[serde(default)]
    isi: bool,
    u: Option<String>,
    us: Option<[String; 2]>,
    up: Option<Vec<String>>,
    p: HashMap<String, Pose>,
    /// batas potong (induk ber-overflow hidden), bentuknya sama dengan k
    c: Option<[[f32; 3]; 4]>,
    /// atribut data-* : paralaks, lirik, kedip, gerak, tari
    #[serde(default)]
    g: HashMap<String, String>,
}

#[derive(Deserialize)]
pub struct Teks {
    pub f: f32,
    w: String,
    p: HashMap<String, Pose>,
}

#[derive(Deserialize)]
pub struct Komponen {
    pub ukuran: [f32; 2],
    /// penanda menu: x dari tepi menu, y dari tengah butir aktif
    #[serde(default)]
    pub letak: [f32; 2],
    lapis: Vec<Lapis>,
    #[serde(default)]
    pub teks: Vec<Teks>,
}

impl Komponen {
    /// Ruang kosong tetap di kanan lapisan pertama.
    pub fn sisa_kanan(&self) -> f32 {
        self.lapis.first().and_then(|l| l.p.get("diam")).map_or(0.0, |p| -(p.k[0][0] + p.k[2][0])).clamp(0.0, 120.0)
    }

    /// Lebarnya tetap, tidak ikut melar: penghuni, bukan kenop.
    pub fn makhluk(&self) -> bool {
        self.lapis.iter().all(|l| l.p.get("diam").is_some_and(|p| p.k[2][1] == 0.0))
    }
}

#[derive(Deserialize)]
struct Rupa {
    komponen: HashMap<String, Komponen>,
    /// gambar panel yang punya beberapa warna: nama bawaan -> warna lainnya
    #[serde(default)]
    varian: HashMap<String, Vec<String>>,
}

pub struct Kulit {
    komponen: HashMap<String, Komponen>,
    varian: Option<(String, Vec<String>)>,
    /// (putaran gambar, panel berwarna ke berapa) supaya panel bersebelahan beda warna dan tetap tiap putaran
    urut: std::cell::Cell<(u64, usize)>,
    svg: HashMap<String, (String, Vec2)>,
    tex: RefCell<HashMap<String, (f32, TextureHandle)>>,
    minta: RefCell<HashMap<String, f32>>,
    kerja: Arc<Kerja>,
}

/// Antrian merender SVG di belakang layar; UI tidak pernah menunggu.
#[derive(Default)]
struct Kerja {
    antri: Mutex<(VecDeque<(String, String, f32)>, bool)>,
    ada: Condvar,
    jadi: Mutex<Vec<(String, f32, egui::ColorImage)>>,
}

impl Drop for Kulit {
    fn drop(&mut self) {
        self.kerja.antri.lock().unwrap().1 = true;
        self.kerja.ada.notify_all();
    }
}

thread_local! {
    static PUTIH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static KULIT: RefCell<Option<Arc<Kulit>>> = const { RefCell::new(None) };
}

/// Panel berikutnya memakai warna bawaan: tempat motif dilihat harus netral.
pub fn panel_putih() {
    PUTIH.set(true);
}

fn berkas(id: &str) -> Option<&'static [u8]> {
    Some(match id {
        "kucing" => include_bytes!("../assets/kulit/kucing.zip"),
        "saku" => include_bytes!("../assets/kulit/saku.zip"),
        "laut" => include_bytes!("../assets/kulit/laut.zip"),
        "penjahit" => include_bytes!("../assets/kulit/penjahit.zip"),
        "beruang" => include_bytes!("../assets/kulit/beruang.zip"),
        "alien" => include_bytes!("../assets/kulit/alien.zip"),
        "gelap" => include_bytes!("../assets/kulit/gelap.zip"),
        "balok" => include_bytes!("../assets/kulit/balok.zip"),
        "stiker" => include_bytes!("../assets/kulit/stiker.zip"),
        "liburan" => include_bytes!("../assets/kulit/liburan.zip"),
        "anime" => include_bytes!("../assets/kulit/anime.zip"),
        _ => return None,
    })
}

/// Ganti kulit mengikuti tema aktif; tekstur tema lama ikut dibuang.
pub fn pakai(ctx: &egui::Context, id: &str) {
    let baru = berkas(id).and_then(|b| match muat(ctx, b) {
        Ok(k) => Some(Arc::new(k)),
        Err(e) => {
            eprintln!("kulit {id}: {e}");
            None
        }
    });
    KULIT.set(baru);
}

pub fn kini() -> Option<Arc<Kulit>> {
    KULIT.with_borrow(|k| k.clone())
}

pub fn ada(nama: &str) -> Option<Arc<Kulit>> {
    kini().filter(|k| k.komponen.contains_key(nama))
}

fn muat(ctx: &egui::Context, zip: &[u8]) -> anyhow::Result<Kulit> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(zip))?;
    let mut rupa = None;
    let mut svg = HashMap::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i)?;
        let nama = f.name()?.into_owned();
        let mut s = String::new();
        f.read_to_string(&mut s)?;
        if let Some(n) = nama.strip_suffix(".svg") {
            let u = ukuran_svg(&s);
            svg.insert(n.to_string(), (s, u));
        } else if nama == "rupa.json" {
            rupa = Some(serde_json::from_str::<Rupa>(&s)?);
        }
    }
    let rupa = rupa.ok_or_else(|| anyhow::anyhow!("rupa.json tidak ada"))?;
    let kerja = Arc::new(Kerja::default());
    for _ in 0..3 {
        let (k, ctx) = (kerja.clone(), ctx.clone());
        std::thread::spawn(move || pekerja(&k, &ctx));
    }
    let k = Kulit { komponen: rupa.komponen, varian: rupa.varian.into_iter().next(), urut: Default::default(), svg, tex: Default::default(), minta: Default::default(), kerja };
    // kontrol lebih dulu supaya halaman langsung bisa dipakai
    let skala = ctx.pixels_per_point().max(1.0);
    for (n, c) in &k.komponen {
        if n != "latar" {
            for l in &c.lapis {
                k.pesan(&l.a, skala);
            }
        }
    }
    Ok(k)
}

fn ukuran_svg(s: &str) -> Vec2 {
    let ambil = |kunci: &str| {
        let i = s.find(kunci)? + kunci.len();
        s[i..].split('"').next()?.trim_end_matches("px").parse::<f32>().ok()
    };
    vec2(ambil(" width=\"").unwrap_or(100.0), ambil(" height=\"").unwrap_or(100.0))
}

fn pekerja(k: &Kerja, ctx: &egui::Context) {
    loop {
        let (nama, svg, skala) = {
            let mut g = k.antri.lock().unwrap();
            loop {
                if g.1 {
                    return;
                }
                if let Some(x) = g.0.pop_front() {
                    break x;
                }
                g = k.ada.wait(g).unwrap();
            }
        };
        if let Some(img) = raster(&svg, skala) {
            k.jadi.lock().unwrap().push((nama, skala, img));
            ctx.request_repaint();
        }
    }
}

fn raster(svg: &str, k: f32) -> Option<egui::ColorImage> {
    use resvg::{tiny_skia, usvg};
    let pohon = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default()).ok()?;
    let s = pohon.size();
    let (w, h) = ((s.width() * k).ceil().clamp(1.0, 4096.0), (s.height() * k).ceil().clamp(1.0, 4096.0));
    let mut pm = tiny_skia::Pixmap::new(w as u32, h as u32)?;
    resvg::render(&pohon, tiny_skia::Transform::from_scale(w / s.width(), h / s.height()), &mut pm.as_mut());
    Some(egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], pm.data()))
}

/// Seberapa kuat tiap keadaan, 0..1.
#[derive(Clone, Copy, Default)]
pub struct Bobot {
    pub sentuh: f32,
    pub tekan: f32,
    pub aktif: f32,
    pub fokus: f32,
    pub mati: f32,
}

impl Bobot {
    pub fn dari(ctx: &egui::Context, resp: &egui::Response, hidup: bool, aktif: bool) -> Bobot {
        let a = |n: &str, v: bool, t: f32| ctx.animate_bool_with_time(resp.id.with(("kulit", n)), v, t);
        Bobot {
            sentuh: a("s", hidup && resp.hovered(), 0.15),
            tekan: a("t", hidup && resp.is_pointer_button_down_on(), 0.07),
            aktif: a("a", aktif, 0.18),
            fokus: a("f", hidup && resp.has_focus(), 0.08),
            mati: a("m", !hidup, 0.12),
        }
    }

    fn daftar(&self) -> [(&'static str, f32); 5] {
        let h = 1.0 - self.mati;
        [
            ("sentuh", self.sentuh * (1.0 - self.tekan) * (1.0 - self.aktif) * h),
            ("aktif", self.aktif * h),
            ("tekan", self.tekan * (1.0 - self.aktif) * h),
            ("fokus", self.fokus * h),
            ("mati", self.mati),
        ]
    }
}

/// Pose diam = nilai 0, jadi hanya dua keadaan terdekat yang berbobot.
fn bobot_nilai(f: f32) -> [(&'static str, f32); 4] {
    let x = f.clamp(0.0, 1.0) * 4.0;
    let b = |i: f32| (1.0 - (x - i).abs()).max(0.0);
    [("n25", b(1.0)), ("n50", b(2.0)), ("n75", b(3.0)), ("n100", b(4.0))]
}

struct Jadi {
    potong: Option<Rect>,
    r: Rect,
    m: [f32; 6],
    o: f32,
}

/// Campur pose diam dengan keadaan lain (selisihnya dijumlah menurut bobot).
fn campur(p: &HashMap<String, Pose>, bobot: &[(&str, f32)], w: f32, h: f32) -> Option<Jadi> {
    let d = p.get("diam").or_else(|| p.values().next())?;
    let nilai = |p: &Pose, i: usize| p.k[i][0] + p.k[i][1] * w + p.k[i][2] * h;
    let mut k: [f32; 4] = std::array::from_fn(|i| nilai(d, i));
    let (mut m, mut o) = (d.m, d.o);
    for (n, b) in bobot {
        if *b <= 0.001 {
            continue;
        }
        if let Some(t) = p.get(*n) {
            for i in 0..4 {
                k[i] += (nilai(t, i) - nilai(d, i)) * b;
            }
            for i in 0..6 {
                m[i] += (t.m[i] - d.m[i]) * b;
            }
            o += (t.o - d.o) * b;
        }
    }
    Some(Jadi { potong: None, r: Rect::from_min_size(pos2(k[0], k[1]), vec2(k[2].max(0.0), k[3].max(0.0))), m, o: o.clamp(0.0, 1.0) })
}

fn warna_css(s: &str) -> Color32 {
    let v: Vec<f32> = s.trim_start_matches("rgba").trim_start_matches("rgb").trim_matches(['(', ')']).split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if v.len() < 3 {
        return tema::hitam();
    }
    Color32::from_rgba_unmultiplied(v[0] as u8, v[1] as u8, v[2] as u8, (v.get(3).unwrap_or(&1.0) * 255.0) as u8)
}

fn panjang(s: &str, asli: f32, wadah: f32) -> Option<f32> {
    if s == "auto" {
        None
    } else if let Some(p) = s.strip_suffix('%') {
        p.parse::<f32>().ok().map(|p| p / 100.0 * wadah)
    } else {
        Some(s.trim_end_matches("px").parse::<f32>().unwrap_or(asli))
    }
}

impl Kulit {
    pub fn komponen(&self, nama: &str) -> Option<&Komponen> {
        self.komponen.get(nama)
    }

    fn pesan(&self, a: &str, skala: f32) {
        let mut m = self.minta.borrow_mut();
        if m.get(a).is_some_and(|s| *s >= skala * 0.99) {
            return;
        }
        let Some((svg, _)) = self.svg.get(a) else { return };
        m.insert(a.to_string(), skala);
        self.kerja.antri.lock().unwrap().0.push_back((a.to_string(), svg.clone(), skala));
        self.kerja.ada.notify_one();
    }

    /// Terima tekstur yang selesai dirender. Dipanggil sekali per bingkai.
    pub fn terima(&self, ctx: &egui::Context) {
        let jadi: Vec<_> = {
            let mut j = self.kerja.jadi.lock().unwrap();
            let n = j.len().min(24);
            j.drain(..n).collect()
        };
        if jadi.is_empty() {
            return;
        }
        for (n, s, img) in jadi {
            let t = ctx.load_texture(format!("kulit-{n}"), img, TextureOptions::LINEAR);
            self.tex.borrow_mut().insert(n, (s, t));
        }
        ctx.request_repaint();
    }

    fn tekstur(&self, a: &str, skala: f32) -> Option<(egui::TextureId, Vec2)> {
        // naik per seperempat supaya mengubah ukuran jendela tidak merender ulang terus
        self.pesan(a, (skala * 4.0).ceil() / 4.0);
        let u = self.svg.get(a)?.1;
        self.tex.borrow().get(a).map(|(_, t)| (t.id(), u))
    }

    /// Semua tekstur keadaan diam sudah siap?
    pub fn siap(&self, nama: &str) -> bool {
        let t = self.tex.borrow();
        self.komponen.get(nama).is_some_and(|k| k.lapis.iter().all(|l| t.contains_key(&l.a)))
    }

    fn mesh(&self, ctx: &egui::Context, l: &Lapis, a: &str, j: &Jadi, asal: Pos2, alfa: f32) -> Option<Shape> {
        let ppp = ctx.pixels_per_point().max(1.0);
        let asli = self.svg.get(a)?.1;
        let utuh = l.s.is_none() && l.u.is_none();
        let skala = if utuh { (j.r.width() / asli.x).max(j.r.height() / asli.y).clamp(0.25, 3.0) * ppp } else { ppp };
        let (id, u) = self.tekstur(a, skala)?;
        let w = Color32::WHITE.gamma_multiply(alfa);
        let mut m = Mesh::with_texture(id);
        let r = j.r;
        if let (Some(s), Some(t)) = (l.s, l.t) {
            // 9 irisan; tepi dikecilkan kalau komponennya lebih kecil dari jumlah tepinya
            let f = (r.width() / (t[1] + t[3]).max(0.01)).min(r.height() / (t[0] + t[2]).max(0.01)).min(1.0);
            let xs = [r.left(), r.left() + t[3] * f, r.right() - t[1] * f, r.right()];
            let ys = [r.top(), r.top() + t[0] * f, r.bottom() - t[2] * f, r.bottom()];
            let us = [0.0, s[3] / u.x, 1.0 - s[1] / u.x, 1.0];
            let vs = [0.0, s[0] / u.y, 1.0 - s[2] / u.y, 1.0];
            for y in 0..3 {
                for x in 0..3 {
                    if (x == 1 && y == 1 && !l.isi) || xs[x + 1] - xs[x] <= 0.0 || ys[y + 1] - ys[y] <= 0.0 {
                        continue;
                    }
                    m.add_rect_with_uv(Rect::from_min_max(pos2(xs[x], ys[y]), pos2(xs[x + 1], ys[y + 1])), Rect::from_min_max(pos2(us[x], vs[y]), pos2(us[x + 1], vs[y + 1])), w);
                }
            }
        } else if let Some(cara) = &l.u {
            let us = l.us.clone().unwrap_or(["auto".into(), "auto".into()]);
            let (a, b) = (panjang(&us[0], u.x, r.width()), panjang(&us[1], u.y, r.height()));
            let ub = match (a, b) {
                (Some(a), Some(b)) => vec2(a, b),
                (Some(a), None) => vec2(a, a * u.y / u.x),
                (None, Some(b)) => vec2(b * u.x / u.y, b),
                _ => u,
            };
            if ub.x < 1.0 || ub.y < 1.0 {
                return None;
            }
            let titik = |i: usize, sisa: f32| l.up.as_ref().and_then(|p| p.get(i)).and_then(|s| panjang(s, 0.0, sisa)).unwrap_or(0.0);
            let o = r.min + vec2(titik(0, r.width() - ub.x), titik(1, r.height() - ub.y));
            let (rx, ry) = (cara != "no-repeat" && cara != "repeat-y", cara != "no-repeat" && cara != "repeat-x");
            let mulai = |ulang: bool, o: f32, u: f32, tepi: f32| if ulang { o - ((o - tepi) / u).ceil() * u } else { o };
            let mut y = mulai(ry, o.y, ub.y, r.top());
            let mut n = 0;
            while y < r.bottom() && n < 4000 {
                let mut x = mulai(rx, o.x, ub.x, r.left());
                while x < r.right() && n < 4000 {
                    let q = Rect::from_min_size(pos2(x, y), ub);
                    let c = q.intersect(r);
                    if c.is_positive() {
                        let uv = |p: Pos2| pos2((p.x - q.left()) / ub.x, (p.y - q.top()) / ub.y);
                        m.add_rect_with_uv(c, Rect::from_min_max(uv(c.min), uv(c.max)), w);
                    }
                    n += 1;
                    x += ub.x;
                    if !rx {
                        break;
                    }
                }
                y += ub.y;
                if !ry {
                    break;
                }
            }
        } else {
            m.add_rect_with_uv(r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), w);
        }
        let c = r.center();
        for v in &mut m.vertices {
            let d = v.pos - c;
            v.pos = asal + vec2(c.x + j.m[0] * d.x + j.m[2] * d.y + j.m[4], c.y + j.m[1] * d.x + j.m[3] * d.y + j.m[5]);
        }
        if let Some(q) = j.potong.map(|q| q.translate(asal.to_vec2())) {
            if utuh && j.m[1].abs() < 0.001 && j.m[2].abs() < 0.001 {
                let (a, z) = (m.vertices[0], m.vertices[3]);
                let v = Rect::from_two_pos(a.pos, z.pos);
                let c = v.intersect(q);
                if !c.is_positive() {
                    return None;
                }
                let u = |p: Pos2| pos2(egui::remap(p.x, a.pos.x..=z.pos.x, a.uv.x..=z.uv.x), egui::remap(p.y, a.pos.y..=z.pos.y, a.uv.y..=z.uv.y));
                m.clear();
                m.texture_id = id;
                m.add_rect_with_uv(c, Rect::from_min_max(u(c.min), u(c.max)), w);
            } else if !q.intersects(m.calc_bounds()) {
                return None;
            }
        }
        Some(Shape::mesh(m))
    }

    pub fn bentuk(&self, ctx: &egui::Context, nama: &str, r: Rect, bobot: Bobot) -> Vec<Shape> {
        self.bentuk_dengan(ctx, nama, r, &bobot.daftar(), |_, _| true)
    }

    fn bentuk_dengan(&self, ctx: &egui::Context, nama: &str, r: Rect, bobot: &[(&str, f32)], ubah: impl FnMut(&mut Rect, &str) -> bool) -> Vec<Shape> {
        self.bentuk_ganti(ctx, nama, r, bobot, None, ubah)
    }

    /// `ganti`: potongan nama aset yang ditukar, mis. ("ikon-beranda", "ikon-toko").
    fn bentuk_ganti(&self, ctx: &egui::Context, nama: &str, r: Rect, bobot: &[(&str, f32)], ganti: Option<(&str, &str)>, mut ubah: impl FnMut(&mut Rect, &str) -> bool) -> Vec<Shape> {
        let tukar = |a: &String| ganti.map_or_else(|| a.clone(), |(x, y)| a.replace(x, y));
        let Some(k) = self.komponen.get(nama) else { return vec![] };
        let mut v = Vec::with_capacity(k.lapis.len());
        for l in &k.lapis {
            let Some(mut j) = campur(&l.p, bobot, r.width(), r.height()) else { continue };
            j.potong = l.c.map(|c| {
                let q: [f32; 4] = std::array::from_fn(|i| c[i][0] + c[i][1] * r.width() + c[i][2] * r.height());
                Rect::from_min_size(pos2(q[0], q[1]), vec2(q[2].max(0.0), q[3].max(0.0)))
            });
            if !ubah(&mut j.r, &l.a) || !j.r.is_positive() {
                continue;
            }
            // gerak mengikuti keadaan yang paling kuat
            let g = bobot.iter().filter(|b| b.1 > 0.5).filter_map(|b| l.p.get(b.0)?.g.as_ref()).last().unwrap_or(&l.g);
            hidup(ctx, g, &mut j, r.min);
            // keadaan yang memakai gambar lain: silang pudar dengan gambar diamnya
            let mut sisa = 1.0;
            for (n, b) in bobot {
                if let Some(a) = l.p.get(*n).and_then(|p| p.a.as_ref()).filter(|_| *b > 0.001) {
                    v.extend(self.mesh(ctx, l, &tukar(a), &j, r.min, j.o * b));
                    sisa *= 1.0 - b;
                }
            }
            if sisa * j.o > 0.003 {
                v.extend(self.mesh(ctx, l, &tukar(&l.a), &j, r.min, j.o * sisa));
            }
        }
        v
    }

    /// Panel: `kepala` = baris judul dipakai. Tanpa judul, bidang isinya naik menutupi daerah kepala.
    pub fn bentuk_panel(&self, ctx: &egui::Context, r: Rect, kepala: bool, lega: bool) -> Vec<Shape> {
        // bidangnya sedikit lebih besar dari kotak isi supaya teks tidak menempel di tepi
        let r = if lega { r.expand2(vec2(6.0, 5.0)) } else { r };
        // panel lebar (pratinjau, daftar panjang) tetap putih supaya warna motif tidak salah dinilai
        let putih = PUTIH.replace(false);
        let ganti = self.varian.as_ref().filter(|v| !putih && !v.1.is_empty() && r.width() < 450.0).map(|(dari, ke)| {
            let kini = ctx.cumulative_pass_nr();
            let (lama, n) = self.urut.get();
            let n = if lama == kini { n } else { 0 };
            self.urut.set((kini, n + 1));
            (dari.as_str(), ke[n % ke.len()].as_str())
        });
        self.bentuk_ganti(ctx, "panel", r, &[], ganti, |q, _| {
            // panel pendek (kartu, satu baris isi): tanpa hiasan kaki, bidang bacanya turun sampai dekat tepi
            if !lega && r.height() < 190.0 && q.height() > 0.0 {
                if q.top() > r.height() - 20.0 && q.height() < 18.0 {
                    return false;
                }
                let sisa = r.height() - q.bottom();
                if (12.0..30.0).contains(&sisa) && q.top() > 20.0 {
                    if q.height() < 30.0 && q.width() < 40.0 {
                        *q = q.translate(vec2(0.0, 9.0));
                    } else if q.width() > r.width() * 0.5 {
                        q.max.y += 9.0;
                    }
                }
            }
            if !kepala && q.top() < 60.0 {
                if q.height() > 20.0 && (30.0..60.0).contains(&q.top()) && q.bottom() > r.height() - 30.0 && q.width() > r.width() * 0.5 {
                    q.min.y -= NAIK;
                } else if q.top() > 2.0 && q.bottom() < 60.0 {
                    return false;
                }
            }
            true
        })
    }

    pub fn lukis_menu(&self, p: &Painter, nama: &str, r: Rect, bobot: Bobot, id: &str) {
        p.extend(self.bentuk_ganti(p.ctx(), nama, r, &bobot.daftar(), Some(("ikon-beranda", &format!("ikon-{id}"))), |_, _| true));
    }

    pub fn lukis(&self, p: &Painter, nama: &str, r: Rect, bobot: Bobot) {
        p.extend(self.bentuk(p.ctx(), nama, r, bobot));
    }

    /// Seperti `lukis`, tapi letak tiap lapisan boleh disesuaikan dulu.
    pub fn lukis_ubah(&self, p: &Painter, nama: &str, r: Rect, ubah: impl Fn(&mut Rect)) {
        p.extend(self.bentuk_dengan(p.ctx(), nama, r, &Bobot::default().daftar(), |q, _| {
            ubah(q);
            true
        }));
    }

    /// Komponen bernilai (slider, progres): pose n0, n25, n50, n75, n100 dicampur menurut `f` 0..1.
    pub fn lukis_nilai(&self, p: &Painter, nama: &str, r: Rect, f: f32, bobot: Bobot) {
        p.extend(self.bentuk_dengan(p.ctx(), nama, r, &[&bobot.daftar()[..], &bobot_nilai(f)].concat(), |_, _| true));
    }

    pub fn teks_nilai(&self, nama: &str, i: usize, r: Rect, f: f32) -> Option<(Rect, f32, Color32)> {
        let t = self.komponen.get(nama)?.teks.get(i)?;
        let j = campur(&t.p, &bobot_nilai(f), r.width(), r.height())?;
        Some((j.r.translate(r.min.to_vec2() + vec2(j.m[4], j.m[5])), t.f, warna_css(&t.w)))
    }

    /// Latar halaman; suasana berganti dengan silang pudar.
    pub fn latar(&self, p: &Painter, r: Rect, suasana: &str) {
        let ctx = p.ctx();
        let b: Vec<(&str, f32)> = ["kerja", "selesai", "masalah", "sepi"].iter().map(|n| (*n, ctx.animate_bool_with_time(egui::Id::new(("suasana", *n)), *n == suasana, 0.6))).collect();
        p.extend(self.bentuk_dengan(ctx, "latar", r, &b, |_, _| true));
    }

    /// Letak dan warna teks ke-`i`: (kotak teks contoh, ukuran huruf, warna).
    pub fn teks(&self, nama: &str, i: usize, r: Rect, bobot: Bobot) -> Option<(Rect, f32, Color32)> {
        let t = self.komponen.get(nama)?.teks.get(i)?;
        let b = bobot.daftar();
        let j = campur(&t.p, &b, r.width(), r.height())?;
        let mut w = warna_css(&t.w);
        for (n, x) in &b {
            if let Some(q) = t.p.get(*n).and_then(|p| p.w.as_ref()) {
                w = w.lerp_to_gamma(warna_css(q), *x);
            }
        }
        Some((j.r.translate(r.min.to_vec2() + vec2(j.m[4], j.m[5])), t.f, w))
    }

    pub fn nama_aset(&self) -> HashSet<&str> {
        self.svg.keys().map(|s| s.as_str()).collect()
    }
}

/// Bidang isi panel tanpa judul naik sebanyak ini.
pub const NAIK: f32 = 34.0;

/// Gerak dari atribut data-* halaman contoh. Diam kalau "Hiasan bergerak" dimatikan.
fn hidup(ctx: &egui::Context, g: &HashMap<String, String>, j: &mut Jadi, asal: Pos2) {
    if g.is_empty() || !tema::animasi() {
        if g.get("kedip").is_some_and(|k| !k.starts_with('-')) {
            j.o = 0.0;
        }
        return;
    }
    let t = tema::waktu(ctx);
    let angka = |k: &str| g.get(k).and_then(|s| s.parse::<f32>().ok());
    let layar = ctx.content_rect();
    // kursor dihaluskan supaya lirikan dan paralaks tidak meloncat
    let kur = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(layar.center());
    let id = egui::Id::new("kulit-kursor");
    let kur = pos2(ctx.animate_value_with_time(id.with("x"), kur.x, 0.25), ctx.animate_value_with_time(id.with("y"), kur.y, 0.25));
    if let Some(p) = angka("para") {
        let d = (kur - layar.center()) / layar.size().max(vec2(1.0, 1.0)) * 2.0;
        j.m[4] -= d.x.clamp(-1.0, 1.0) * p;
        j.m[5] -= d.y.clamp(-1.0, 1.0) * p * 0.5;
    }
    if let Some(p) = angka("lirik") {
        let d = kur - (asal + j.r.center().to_vec2());
        let n = d.normalized() * (d.length() / 70.0).min(1.0) * p;
        j.m[4] += n.x;
        j.m[5] += n.y;
    }
    if let Some(p) = angka("kedip") {
        let tutup = (t + asal.x * 0.013).rem_euclid(p.abs().max(0.5)) < 0.16;
        if tutup == (p < 0.0) {
            j.o = 0.0;
        }
    }
    let poros = g.get("poros").and_then(|s| s.split_once(' ')).map_or(Vec2::ZERO, |(x, y)| vec2(x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0)));
    for kunci in ["gerak", "tari"] {
        let Some(s) = g.get(kunci) else { continue };
        if kunci == "tari" && !tema::sedang_kerja() {
            continue;
        }
        for satu in s.split(';') {
            let mut b = satu.split_whitespace();
            let (Some(jenis), besar) = (b.next(), b.next().and_then(|x| x.parse::<f32>().ok()).unwrap_or(1.0)) else { continue };
            let lama = b.next().and_then(|x| x.parse::<f32>().ok()).unwrap_or(4.0).max(0.1);
            let fase = b.next().and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
            let n = (t / lama + fase).rem_euclid(1.0);
            let s = (n * std::f32::consts::TAU).sin();
            match jenis {
                "ngapung" => j.m[5] += s * besar,
                "geser" => j.m[4] += s * besar,
                "lewat" => j.m[4] += n * besar,
                "pudar" => j.o *= 1.0 - besar * (0.5 + 0.5 * s),
                "denyut" => {
                    for i in 0..4 {
                        j.m[i] *= 1.0 + s * besar;
                    }
                    j.m[4] -= poros.x * s * besar;
                    j.m[5] -= poros.y * s * besar;
                }
                "ayun" => {
                    let (si, co) = (s * besar).to_radians().sin_cos();
                    let m = j.m;
                    (j.m[0], j.m[1], j.m[2], j.m[3]) = (co * m[0] - si * m[1], si * m[0] + co * m[1], co * m[2] - si * m[3], si * m[2] + co * m[3]);
                    j.m[4] += poros.x - (co * poros.x - si * poros.y);
                    j.m[5] += poros.y - (si * poros.x + co * poros.y);
                }
                _ => {}
            }
        }
    }
}

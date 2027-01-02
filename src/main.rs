#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod alat;
mod bersih;
mod antrian;
mod app;
mod cocok;
mod data;
mod halftone;
mod logo;
mod lapor;
mod kulit;
mod kucing;
mod kucing_gambar;
mod layout;
mod mockup;
mod pet;
mod pet_ui;
mod ivypet;
mod psd;
mod rencana;
mod po;
mod produk;
mod tema;
mod tema_aset;
mod tema_hidup;
mod tema_kulit;
mod tur;
mod update;
mod suara;

use std::path::PathBuf;

fn main() -> eframe::Result {
    if std::env::var("IVY_DEBUG").is_ok() { eprintln!("ivy: mulai"); }
    let args: Vec<String> = std::env::args().collect();
    // mode perintah (untuk uji cepat tanpa jendela)
    match args.get(1).map(|s| s.as_str()) {
        Some(p) if p.starts_with("--produk-") => {
            // dipakai studio produk; tetap ada di versi rilis
            std::process::exit(if produk::perintah(&args[1..]) { 0 } else { 1 });
        }
        Some("--po") => {
            let hari = po::baca_pilihan(&args[2]).expect("hari");
            let files: Vec<PathBuf> = args[3..].iter().map(Into::into).collect();
            let butir = po::muat(&files);
            let out = PathBuf::from(&args[3]).parent().unwrap().join("HASIL_IVY");
            for l in po::proses_massal(&butir, hari, &out) {
                println!("{} -> {:?}: {}", l.label, l.hasil, l.pesan);
            }
            return Ok(());
        }
        Some("--ikon") => {
            // ivy --ikon <folder>  -> ivy.ico, ivy.png, ivy.res
            let dir = PathBuf::from(args.get(2).map(|s| s.as_str()).unwrap_or("assets"));
            if let Err(e) = buat_ikon(&dir) {
                eprintln!("GAGAL: {e:#}");
            }
            return Ok(());
        }
        Some("--cocok") => {
            // ivy --cocok <mentahan> <mockup>   -> hasil pencocokan
            let t = std::time::Instant::now();
            let m = layout::muat_mentahan(std::path::Path::new(&args[2])).expect("mentahan");
            match cocok::cocokkan(&m.rgb, m.rw, m.rh, std::path::Path::new(&args[3])) {
                Ok(h) => println!("{h:?}\n{:.1} dtk", t.elapsed().as_secs_f32()),
                Err(e) => eprintln!("GAGAL: {e:#}"),
            }
            return Ok(());
        }
        Some("--antrian") => {
            // ivy --antrian <folder/gambar> [set] [ukuran,..]   -> kerjakan seperti halaman Antrian
            let data = data::folder_data();
            let st = data::Setelan::muat(&data);
            let toko = st.toko().clone();
            let set = args.get(3).cloned().unwrap_or_else(|| toko.set_pola.clone());
            let sizes: Vec<String> = args.get(4).map(|s| s.split(',').map(String::from).collect()).unwrap_or_else(|| vec!["L".into()]);
            let mut a = antrian::Antrian::default();
            a.tambah(&[PathBuf::from(&args[2])], 0.0);
            for j in &a.jobs {
                println!("JOB {} | mentahan {} | depan {:?} | belakang {:?}", j.kode, j.mentahan.display(), j.depan, j.belakang);
                let t = std::time::Instant::now();
                let log = |s: String| println!("  {s}");
                match app::kerjakan_job(&data, &toko, &set, &sizes, j, &log, &|_| {}) {
                    Ok(_) => println!("  OK {:.1} dtk", t.elapsed().as_secs_f32()),
                    Err(e) => println!("  GAGAL: {e:#}"),
                }
            }
            return Ok(());
        }
        Some("--arah-bawaan") => {
            // ivy --arah-bawaan <set baru> [set contoh] : tulis atur_bawaan.json dari arah panel set contoh
            let data = data::folder_data();
            let contoh = args.get(3).map(|s| s.as_str()).unwrap_or("KEMEJA LEBAR REVISI");
            match layout::buat_arah_bawaan(&data, &args[2], contoh) {
                Ok(l) => l.iter().for_each(|x| println!("  {x}")),
                Err(e) => eprintln!("GAGAL: {e:#}"),
            }
            return Ok(());
        }
        Some("--mockup") => {
            // ivy --mockup <psd> <motif|-> [out.jpg]   (motif "-" = cek kemiripan dengan Photoshop)
            let psd = PathBuf::from(&args[2]);
            let t = std::time::Instant::now();
            let jalan = || -> anyhow::Result<()> {
                let mut m = match std::env::var("IVY_MAKS").ok().and_then(|v| v.parse().ok()) { Some(k) => mockup::Mockup::buka_kecil(&psd, k)?, None => mockup::Mockup::buka(&psd)? };
                println!("buka {:.1} dtk, {}x{}, slot motif {} x{}", t.elapsed().as_secs_f32(), m.ukuran().0, m.ukuran().1, &m.uid_motif[..8.min(m.uid_motif.len())], m.jumlah_slot());
                for p in &m.peringatan { println!("  ! {p}"); }
                if std::env::var("IVY_DEBUG").is_ok() {
                    let sisi = if psd.to_string_lossy().to_lowercase().contains("belakang") { mockup::Sisi::Belakang } else { mockup::Sisi::Depan };
                    for b in m.bagian(sisi)? {
                        println!("  {} layer {:?} x {:.0}-{:.0} y {:.0}-{:.0} luas {:.0}", b.nama, b.layer, b.kotak[0], b.kotak[2], b.kotak[1], b.kotak[3], b.luas);
                        let (cx, cy) = ((b.kotak[0] + b.kotak[2]) / 2.0, (b.kotak[1] + b.kotak[3]) / 2.0);
                        println!("    kena tengah {}", b.kena(cx, cy));
                    }
                }
                if args[3] == "--tanpa" {
                    // render tanpa ganti motif + gabungan Photoshop, untuk dibandingkan
                    let h = m.render(None)?;
                    mockup::simpan_jpg(&h, &PathBuf::from(&args[4]))?;
                    if let Some(ps) = m.gabungan_ps()? {
                        let (w, hh) = m.ukuran();
                        mockup::simpan_jpg(&mockup::Hasil { w, h: hh, rgb: ps, peringatan: vec![], slot: 0 }, &PathBuf::from(format!("{}_ps.jpg", &args[4])))?;
                    }
                    println!("OK {:.1} dtk", t.elapsed().as_secs_f32());
                } else if args[3] == "-" {
                    println!("selisih vs Photoshop: {:?} ({:.1} dtk)", m.cek_mirip()?, t.elapsed().as_secs_f32());
                } else {
                    let motif = mockup::Motif::dari_file(&PathBuf::from(&args[3]))?;
                    // IVY_PN="dx,dy,skala[,cermin h,cermin v]" (1 = ya) untuk uji penempatan motif
                    let pn = std::env::var("IVY_PN").ok().and_then(|v| {
                        let a: Vec<f64> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                        (a.len() >= 3).then(|| mockup::Penempatan { dx: a[0], dy: a[1], skala: a[2], balik_h: a.get(3) == Some(&1.0), balik_v: a.get(4) == Some(&1.0) })
                    });
                    // IVY_WARNA="26,27=000000" untuk uji blok warna polos per layer
                    if let Ok(v) = std::env::var("IVY_WARNA") {
                        if let Some((ls, hx)) = v.split_once('=') {
                            let c = u32::from_str_radix(hx.trim(), 16).unwrap_or(0);
                            for l in ls.split(',').filter_map(|x| x.trim().parse::<usize>().ok()) {
                                m.warna_layer.insert(l, [(c >> 16) as u8, (c >> 8) as u8, c as u8]);
                            }
                        }
                    }
                    let h = match pn {
                        Some(pn) => mockup::render_sisi(&mut m, mockup::Sisi::Depan, &motif, None, [pn, pn])?.0,
                        None => m.render(Some(&motif))?,
                    };
                    mockup::simpan_jpg(&h, &PathBuf::from(&args[4]))?;
                    println!("OK {:.1} dtk", t.elapsed().as_secs_f32());
                    // IVY_ULANG=n: ukur render ulang (seperti saat menggeser di pratinjau)
                    let ulang: usize = std::env::var("IVY_ULANG").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
                    for i in 0..ulang {
                        let t2 = std::time::Instant::now();
                        let mut p2 = pn.unwrap_or_default();
                        p2.dx += 0.01 * (i + 1) as f64;
                        mockup::render_sisi(&mut m, mockup::Sisi::Depan, &motif, None, [p2, p2])?;
                        println!("render ulang {:.2} dtk", t2.elapsed().as_secs_f32());
                    }
                }
                Ok(())
            };
            if let Err(e) = jalan() { eprintln!("GAGAL: {e:#}"); }
            return Ok(());
        }
        Some("--alat") => {
            // ivy --alat <vector|upscale|konversi> <gambar> <folder keluar>  (uji cepat, setelan bawaan)
            let (jenis, masuk, keluar) = (args.get(2).cloned().unwrap_or_default(), PathBuf::from(args.get(3).cloned().unwrap_or_default()), PathBuf::from(args.get(4).cloned().unwrap_or_default()));
            let t = std::time::Instant::now();
            let _ = std::fs::create_dir_all(&keluar);
            let r = match jenis.as_str() {
                "halftone" | "dtf" => {
                    // ivy --alat <halftone|dtf> <gambar> <folder> [bentuk 0-8] [lebar cm] [jarak mm / lpi]
                    let a = |i: usize| args.get(i).and_then(|t| t.parse::<f32>().ok());
                    let mut s = halftone::Setelan::default();
                    s.bentuk = { use halftone::Bentuk::*; [Titik, Garis, Lingkaran, Acak, Kotak, Wajik, Gelombang, Silang, Butir][a(5).unwrap_or(0.0) as usize % 9] };
                    s.raster = s.bentuk;
                    if let Some(l) = a(6) { (s.lebar_seni, s.lebar_dtf) = (l, l); }
                    if let Some(j) = a(7) { (s.jarak, s.lpi) = (j, j as u32); }
                    if jenis == "dtf" { s.mode = halftone::Mode::Dtf; }
                    halftone::buat(&masuk, &keluar, &s, &|_| {})
                }
                "vector" => alat::vectorkan(&masuk, &keluar, &alat::SetelanVector::default()),
                "upscale" | "upscale-detail" | "upscale-biasa" => {
                    let d = data::folder_data();
                    let mesin = match jenis.as_str() { "upscale-detail" => "ai-detail", "upscale-biasa" => "biasa", _ => "ai" };
                    let s = alat::SetelanUpscale { kali: 4, mesin: mesin.into(), folder_ai: d.parent().unwrap_or(&d).join("ai"), ..Default::default() };
                    alat::upscale(&masuk, &keluar, &s, &|_| {})
                }
                _ => {
                    let s = alat::SetelanKonversi { pola_nama: "PRODUK_{no}".into(), sisi_maks: 600, ..Default::default() };
                    alat::konversi(&masuk, &keluar, &s, 1, 2)
                }
            };
            match r {
                Ok(p) => println!("OK {} ({:.1} dtk)", p.display(), t.elapsed().as_secs_f32()),
                Err(e) => eprintln!("GAGAL: {e:#}"),
            }
            return Ok(());
        }
        #[cfg(debug_assertions)]
        Some("--cek-layar") => {
            // ivy --cek-layar <gambar> <folder hasil> : gambar tiap lembar menurut layar (RGB) dan menurut ekspor (CMYK)
            println!("{:?}", cek_layar(&PathBuf::from(&args[2]), &PathBuf::from(&args[3])));
            return Ok(());
        }
        #[cfg(debug_assertions)]
        Some("--svg") => {
            // ivy --svg <berkas svg> <png> <lebar>
            let t = std::fs::read_to_string(&args[2]).expect("svg");
            let (w, img) = (args[4].parse::<u32>().unwrap(), alat::raster_svg(&t, 64, 64));
            println!("{:?}", img.and_then(|_| alat::raster_svg(&t, w, w)).map(|i| i.save(&args[3])));
            return Ok(());
        }
        #[cfg(debug_assertions)]
        Some("--uji-ekspor") => {
            // ivy --uji-ekspor <gambar> <set> <folder hasil> <ukuran>...
            let mut toko = data::Toko::bawaan();
            toko.folder_hasil = args[4].clone();
            let m = layout::muat_mentahan(std::path::Path::new(&args[2])).expect("gambar");
            let t = std::time::Instant::now();
            // IVY_ATUR: file setelan panel; kosong = tanpa setelan
            let atur = std::env::var("IVY_ATUR").ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            let r = app::ekspor_satu(&data::folder_data(), &toko, &data::folder_gambar(std::path::Path::new(&args[4]), &m.nama), &args[3], &args[5..], &m, None, &atur, &std::env::var("IVY_LOGO").map(|p| logo::baca(std::path::Path::new(&p))).unwrap_or_default(), &|s| println!("{s}"), &|_| {});
            println!("{r:?} {:.1} dtk", t.elapsed().as_secs_f32());
            return Ok(());
        }
        #[cfg(debug_assertions)]
        Some("--uji-jalankan") => {
            let t = std::time::Instant::now();
            println!("{:?} {:.1} dtk", update::jalankan(std::path::Path::new(&args[2])), t.elapsed().as_secs_f32());
            return Ok(());
        }
        #[cfg(debug_assertions)]
        Some("--cek-psd") => {
            for p in &args[2..] {
                let p = PathBuf::from(p);
                let s = mockup::Mockup::buka_kecil(&p, 1000).and_then(|mut m| m.cek_mirip());
                println!("{} | {s:?} | {:?}", p.display(), app::periksa_psd(&p));
            }
            return Ok(());
        }
        #[cfg(debug_assertions)]
        Some("--uji-svg") => {
            // ivy --uji-svg <folder svg> <folder png>: cek aset tema di resvg, 2x, beserta lama render
            use resvg::{tiny_skia, usvg};
            let _ = std::fs::create_dir_all(&args[3]);
            for f in std::fs::read_dir(&args[2]).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "svg")) {
                let nama = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                let t = std::time::Instant::now();
                let teks = std::fs::read_to_string(&f).unwrap_or_default();
                match usvg::Tree::from_str(&teks, &usvg::Options::default(), &usvg::Resolvers::default()) {
                    Ok(pohon) => {
                        let s = pohon.size();
                        let k = (2.0f32).min(1600.0 / s.width());
                        let Some(mut pm) = tiny_skia::Pixmap::new((s.width() * k).ceil() as u32, (s.height() * k).ceil() as u32) else { continue };
                        resvg::render(&pohon, tiny_skia::Transform::from_scale(k, k), &mut pm.as_mut());
                        let _ = pm.save_png(PathBuf::from(&args[3]).join(format!("{nama}.png")));
                        println!("{:>6} ms  {}x{}  {nama}", t.elapsed().as_millis(), pm.width(), pm.height());
                    }
                    Err(e) => println!("GAGAL {nama}: {e}"),
                }
            }
            return Ok(());
        }
        #[cfg(debug_assertions)]
        Some("--uji-foto") => {
            match lapor::uji_foto(&args[2]) {
                Ok(u) => println!("OK {u}"),
                Err(e) => println!("GAGAL: {e:#}"),
            }
            return Ok(());
        }
        #[cfg(debug_assertions)]
        Some("--cek-brutal") => {
            if let Err(e) = cek_brutal() {
                eprintln!("GAGAL: {e:#}");
            }
            return Ok(());
        }
        #[cfg(debug_assertions)]
        Some("--cek-hemat") => {
            if let Err(e) = cek_hemat() {
                eprintln!("GAGAL: {e:#}");
            }
            return Ok(());
        }
        #[cfg(debug_assertions)]
        Some("--ukur") => {
            // ivy --ukur <mentahan> <set_pola> <mockup acuan>: lama tiap tahap halaman Layout
            let ukur = || -> anyhow::Result<()> {
                let data = data::folder_data();
                let t = std::time::Instant::now();
                let m = layout::muat_mentahan(&PathBuf::from(&args[2]))?;
                println!("buka {}x{} {:.2}", m.w, m.h, t.elapsed().as_secs_f32());
                let config: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(data.join("layout_config.json"))?)?;
                for (maks, dpi) in [(1400, 18.0), (3200, 48.0), (3200, 72.0)] {
                    let t = std::time::Instant::now();
                    let src = m.sumber_rgba(maks);
                    let a = t.elapsed().as_secs_f32();
                    let t = std::time::Instant::now();
                    let pola = layout::Pola::baca(&layout::jalur_pola(&data, &args[3], "L"))?;
                    let b = t.elapsed().as_secs_f32();
                    let t = std::time::Instant::now();
                    let (cfg, _) = layout::siapkan_set(&data, &args[3], "default", &config, &pola, "L")?;
                    let sus = layout::susun(&layout::Masukan { pola: &pola, cfg: &cfg, atur: &Default::default(), src_w: src.w, src_h: src.h, dpi, kode: "X", acuan: None })?;
                    let c = t.elapsed().as_secs_f32();
                    let t = std::time::Instant::now();
                    let sus = layout::tata_editorial(&sus);
                    let d = t.elapsed().as_secs_f32();
                    let t = std::time::Instant::now();
                    let buf = layout::render_utuh(&layout::Pelukis { sus: &sus, src: &src, src2: None, tinta: layout::TINTA_RGB, tepi: layout::IsiTepi::Cermin, kubik: false, logo: &[] });
                    println!("dpi {dpi}: kecilkan {a:.2} pola {b:.3} susun {c:.3} editorial {d:.3} lukis {}x{} {:.3}", sus.cw, sus.ch, t.elapsed().as_secs_f32());
                    if let Some(o) = args.get(5) { image::save_buffer(format!("{o}_{dpi}.png"), &buf, sus.cw as u32, sus.ch as u32, image::ExtendedColorType::Rgba8)?; }
                }
                let (t, mut m) = (std::time::Instant::now(), m);
                m.ringkas(3200);
                println!("ringkas {:.2}", t.elapsed().as_secs_f32());
                let t = std::time::Instant::now();
                let h = cocok::cocokkan(&m.rgb, m.rw, m.rh, &PathBuf::from(&args[4]))?;
                println!("cocokkan {:.2} yakin {} skor {:.3}", t.elapsed().as_secs_f32(), h.yakin, h.skor);
                Ok(())
            };
            if let Err(e) = ukur() { eprintln!("GAGAL: {e:#}"); }
            return Ok(());
        }
        Some("--layout") => {
            // ivy --layout <gambar> <SIZE> <set_pola> <out.jpg> [dpi]
            if let Err(e) = uji_layout(&args[2..]) {
                eprintln!("GAGAL: {e:#}");
            }
            return Ok(());
        }
        _ => {}
    }
    lapor::pasang_penangkap();
    if ivypet::mode() { return ivypet::jalan(&args) }
    let kecil = cfg!(debug_assertions) && std::env::var("IVY_KECIL").is_ok();
    let opsi = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Ivy")
            .with_inner_size(if kecil { [960.0, 600.0] } else { [1140.0, 640.0] })
            .with_maximized(!kecil)
            .with_min_inner_size([960.0, 600.0])
            .with_icon(eframe::egui::IconData { rgba: tema::ikon_app(64), width: 64, height: 64 }),
        ..Default::default()
    };
    eframe::run_native("Ivy", opsi, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}

/// Tes: skor pencocokan potongan HEMAT ke potongan tampilan, semua set & ukuran.
#[cfg(debug_assertions)]
fn cek_hemat() -> anyhow::Result<()> {
    let data = data::folder_data();
    let config: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(data.join("layout_config.json"))?)?;
    for set in data::set_pola_tersedia(&data).iter().filter(|s| s.ends_with(" HEMAT")) {
        for size in layout::ukuran_tersedia(&data.join("pola").join(set)) {
            println!("== {set} {size}");
            let pola = layout::Pola::baca(&layout::jalur_pola(&data, set, &size))?;
            let (cfg, acuan) = layout::siapkan_set(&data, set, "default", &config, &pola, &size)?;
            let acuan = match acuan { Some((s, u)) => Some(layout::Pola::baca(&layout::jalur_pola(&data, &s, &u))?), None => None };
            let atur = Default::default();
            let mut sus = layout::susun(&layout::Masukan { pola: &pola, cfg: &cfg, atur: &atur, src_w: 3000, src_h: 4000, dpi: 40.0, kode: "", acuan: acuan.as_ref() })?;
            match layout::susun_tampilan(&data, set, "default", &config, &size, &atur, 3000, 4000, 40.0, "") {
                Some(t) => {
                    println!("  tampilan: {}", t.tempel.iter().enumerate().map(|(i, t)| format!("#{i}{}", t.nama)).collect::<Vec<_>>().join(" "));
                    layout::ikut_tampilan(&mut sus, &t)
                }
                None => println!("  TANPA TAMPILAN"),
            }
            for c in sus.catatan.iter().filter(|c| c.starts_with("Tidak")) {
                println!("  !! {c}");
            }
        }
    }
    Ok(())
}

/// Tes: yang tampil di layar harus sama dengan yang diekspor. Hasilnya dibandingkan oleh skrip di luar.
/// layar-<n>-<set>-<ukuran>.png memakai set tampilan; cetak-<n>-... memakai set ekspornya (juga HEMAT).
#[cfg(debug_assertions)]
fn cek_layar(gambar: &std::path::Path, keluar: &std::path::Path) -> anyhow::Result<()> {
    use layout::AturPanel;
    std::fs::create_dir_all(keluar)?;
    let data = data::folder_data();
    let config: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(data.join("layout_config.json"))?)?;
    let warna = layout::Warna::baru(&data.join("profiles").join("JapanColor2001Coated.icc"))?;
    let mentahan = layout::muat_mentahan(gambar)?;
    let cetak = mentahan.sumber_cmyk(&warna)?;
    let mut m = layout::muat_mentahan(gambar)?;
    m.ringkas(layout::SISI_LAYAR);
    let layar = m.sumber_rgba(1400);
    const DPI: f64 = 16.0;
    let kerja = |set: &str| -> anyhow::Result<()> {
        let tampil = layout::set_tampilan(&data, set).unwrap_or_else(|| set.to_string());
        let dasar: std::collections::HashMap<String, AturPanel> = serde_json::from_str(&std::fs::read_to_string(data.join("pola").join(&tampil).join("atur_bawaan.json"))?)?;
        for size in layout::ukuran_tersedia(&data.join("pola").join(set)) {
            for kasus in 0..3 {
                let mut atur = dasar["*"].clone();
                let mut nama: Vec<String> = atur.keys().cloned().collect();
                nama.sort();
                for (i, n) in nama.iter().enumerate() {
                    let a = atur.get_mut(n).unwrap();
                    let badan = n.contains("DEPAN") || n.contains("BELAKANG");
                    match kasus {
                        0 => a.polos = !badan,
                        1 => {
                            a.polos = true;
                            a.warna = Some([[200, 30, 40], [30, 60, 190], [30, 150, 70], [230, 190, 40], [130, 40, 150], [20, 20, 20], [240, 130, 160], [120, 90, 60]][i % 8]);
                        }
                        _ => {
                            a.putar += [0.0, 25.0, -40.0, 90.0][i % 4];
                            a.skala = [1.0, 1.4, 0.8, 1.7][i % 4];
                            a.dx = [3.0, -4.0, 5.0, 0.0][i % 4];
                            a.dy = [-5.0, 2.0, 0.0, 4.0][i % 4];
                            a.balik_h = i % 3 == 1;
                            a.balik_v = i % 5 == 2;
                        }
                    }
                }
                let buat = |s: &str, w: usize, h: usize| -> anyhow::Result<layout::Susunan> {
                    let pola = layout::Pola::baca(&layout::jalur_pola(&data, s, &size))?;
                    let (cfg, acuan) = layout::siapkan_set(&data, s, "default", &config, &pola, &size)?;
                    let acuan = match acuan { Some((s, u)) => Some(layout::Pola::baca(&layout::jalur_pola(&data, &s, &u))?), None => None };
                    layout::susun(&layout::Masukan { pola: &pola, cfg: &cfg, atur: &atur, src_w: w, src_h: h, dpi: DPI, kode: "", acuan: acuan.as_ref() })
                };
                let nf = format!("{kasus}-{}-{size}", set.replace(' ', "_"));
                let a = buat(&tampil, layar.w, layar.h)?;
                let px = layout::render_utuh(&layout::Pelukis { sus: &a, src: &layar, src2: None, tinta: layout::TINTA_RGB, tepi: layout::IsiTepi::Cermin, kubik: false, logo: &[] });
                image::save_buffer(keluar.join(format!("layar-{nf}.png")), &px, a.cw as u32, a.ch as u32, image::ColorType::Rgba8)?;
                let mut e = buat(set, cetak.w, cetak.h)?;
                if let Some(t) = layout::susun_tampilan(&data, set, "default", &config, &size, &atur, cetak.w, cetak.h, DPI, "") {
                    layout::ikut_tampilan(&mut e, &t);
                }
                layout::warna_ke_cmyk(&mut e, &warna, &[(&mentahan, &cetak)]);
                let p = layout::Pelukis { sus: &e, src: &cetak, src2: None, tinta: layout::TINTA_CMYK, tepi: layout::IsiTepi::Cermin, kubik: true, logo: &[] };
                layout::simpan_jpg_cmyk(&p, DPI as u32 as _, &warna.icc, &keluar.join(format!("cetak-{nf}.jpg")), &|_| {})?;
                for c in e.catatan.iter().filter(|c| c.starts_with("Tidak")) {
                    println!("{nf}: {c}");
                }
            }
        }
        Ok(())
    };
    let semua = data::set_pola_tersedia(&data);
    let urut = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| {
                while let Some(set) = semua.get(urut.fetch_add(1, std::sync::atomic::Ordering::SeqCst)) {
                    if let Err(e) = kerja(set) {
                        println!("GAGAL {set}: {e:#}");
                    }
                }
            });
        }
    });
    Ok(())
}

/// Tes: setelan "brutal" yang dibuat di ukuran acuan harus menghasilkan isi yang sama di semua ukuran & HEMAT.
#[cfg(debug_assertions)]
fn cek_brutal() -> anyhow::Result<()> {
    use layout::{Atur, AturPanel};
    let data = data::folder_data();
    let config: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(data.join("layout_config.json"))?)?;
    let kasus: [(&str, Atur); 7] = [
        ("bawaan", Atur::default()),
        ("geser", Atur { dx: 12.0, dy: -7.0, ..Default::default() }),
        ("putar45", Atur { putar: 45.0, ..Default::default() }),
        ("putar20zoom", Atur { putar: 20.0, skala: 2.3, dx: 5.0, dy: 9.0, ..Default::default() }),
        ("cerminH", Atur { balik_h: true, ..Default::default() }),
        ("cerminV", Atur { balik_v: true, ..Default::default() }),
        ("brutal", Atur { putar: 37.0, skala: 0.6, dx: -14.0, dy: 11.0, balik_h: true, ..Default::default() }),
    ];
    let buat = |set: &str, size: &str, atur: &AturPanel| -> anyhow::Result<layout::Susunan> {
        let pola = layout::Pola::baca(&layout::jalur_pola(&data, set, size))?;
        let (cfg, acuan) = layout::siapkan_set(&data, set, "default", &config, &pola, size)?;
        let acuan = match acuan { Some((s, u)) => Some(layout::Pola::baca(&layout::jalur_pola(&data, &s, &u))?), None => None };
        let mut sus = layout::susun(&layout::Masukan { pola: &pola, cfg: &cfg, atur, src_w: 3000, src_h: 4000, dpi: 20.0, kode: "", acuan: acuan.as_ref() })?;
        if let Some(t) = layout::susun_tampilan(&data, set, "default", &config, size, atur, 3000, 4000, 20.0, "") {
            layout::ikut_tampilan(&mut sus, &t);
        }
        Ok(sus)
    };
    std::thread::scope(|sc| {
        for set in data::set_pola_tersedia(&data) {
            let (data, buat, kasus) = (&data, &buat, &kasus);
            sc.spawn(move || {
                let kerja = || -> anyhow::Result<()> {
                    let tampil = layout::set_tampilan(data, &set).unwrap_or_else(|| set.clone());
                    let dasar: std::collections::HashMap<String, AturPanel> = serde_json::from_str(&std::fs::read_to_string(data.join("pola").join(&tampil).join("atur_bawaan.json"))?)?;
                    let folder = data.join("pola").join(&set);
                    let u = layout::ukuran_acuan(&folder).unwrap_or_default();
                    for (nk, k) in kasus {
                        let mut atur = dasar["*"].clone();
                        for a in atur.values_mut() {
                            let p = a.putar;
                            *a = *k;
                            a.putar += p;
                        }
                        let acu = buat(&tampil, &u, &atur)?;
                        for size in layout::ukuran_tersedia(&folder) {
                            for (n, l, g) in layout::beda_dengan_acuan(&buat(&set, &size, &atur)?, &acu) {
                                println!("{set}|{size}|{nk}|{n}|{l:.3}|{g:.2}");
                            }
                        }
                    }
                    Ok(())
                };
                if let Err(e) = kerja() {
                    println!("GAGAL {set}: {e:#}");
                }
            });
        }
    });
    Ok(())
}

fn uji_layout(a: &[String]) -> anyhow::Result<()> {
    let data = data::folder_data();
    let m = layout::muat_mentahan(std::path::Path::new(&a[0]))?;
    let size = a[1].to_uppercase();
    let set = &a[2];
    let out = PathBuf::from(&a[3]);
    let dpi: f64 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(300.0);
    let config: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(data.join("layout_config.json"))?)?;
    let pola = layout::Pola::baca(&layout::jalur_pola(&data, set, &size))?;
    let (cfg, acuan) = layout::siapkan_set(&data, set, "default", &config, &pola, &size)?;
    let acuan = match acuan { Some((s, u)) => Some(layout::Pola::baca(&layout::jalur_pola(&data, &s, &u))?), None => None };
    // setelan panel: file argumen ke-6, kalau tidak ada pakai atur_bawaan.json set pola.
    // Format sama dengan simpanan Ivy: {"*": {...}, "<SIZE>": {...}}
    let jalur_atur = a.get(5).map(PathBuf::from).unwrap_or_else(|| data.join("pola").join(layout::set_tampilan(&data, set).unwrap_or_else(|| set.to_string())).join("atur_bawaan.json"));
    let atur_file: Option<layout::AturPanel> = std::fs::read_to_string(&jalur_atur)
        .ok()
        .and_then(|t| serde_json::from_str::<std::collections::HashMap<String, layout::AturPanel>>(&t).ok())
        .map(|m| {
            let mut h = m.get("*").cloned().unwrap_or_default();
            if let Some(k) = m.get(&size) {
                h.extend(k.iter().map(|(n, x)| (n.clone(), *x)));
            }
            h
        });
    let warna = layout::Warna::baru(&data.join("profiles").join("JapanColor2001Coated.icc"))?;
    let t = std::time::Instant::now();
    let src = m.sumber_cmyk(&warna)?;
    // mentahan 2: argumen lewat env IVY_MENTAHAN2 (panel <BELAKANG> memakainya kalau atur belum menentukan)
    let src2 = match std::env::var("IVY_MENTAHAN2") {
        Ok(p) => Some(layout::muat_mentahan(std::path::Path::new(&p))?.sumber_cmyk(&warna)?),
        Err(_) => None,
    };
    let kode = format!("{} - {size}", m.nama);
    let mut atur = atur_file.unwrap_or_default();
    if src2.is_some() && !atur.values().any(|a| a.sumber == 1) {
        atur.entry("<BELAKANG>".into()).or_default().sumber = 1;
    }
    let sus = layout::susun(&layout::Masukan { pola: &pola, cfg: &cfg, atur: &atur, src_w: src.w, src_h: src.h, dpi, kode: &kode, acuan: acuan.as_ref() })?;
    let mut sus = sus;
    if std::env::var("IVY_TANPA_IKUT").is_err() {
        if let Some(t) = layout::susun_tampilan(&data, set, "default", &config, &size, &atur, src.w, src.h, dpi, &kode) {
            layout::ikut_tampilan(&mut sus, &t);
        }
    }
    let sus = if std::env::var("IVY_EDITORIAL").is_ok() { layout::tata_editorial(&sus) } else { sus };
    for c in &sus.catatan {
        println!("{c}");
    }
    if std::env::var("IVY_DEBUG").is_ok() {
        for t in &sus.tempel {
            let xs = t.poly.iter().flatten().map(|p| p.0);
            let ys = t.poly.iter().flatten().map(|p| p.1);
            let (x0, x1) = (xs.clone().fold(f64::MAX, f64::min), xs.fold(f64::MIN, f64::max));
            let (y0, y1) = (ys.clone().fold(f64::MAX, f64::min), ys.fold(f64::MIN, f64::max));
            println!("{} x {:.0}-{:.0} y {:.0}-{:.0} (dari {}x{})", t.nama, x0, x1, y0, y1, sus.cw, sus.ch);
        }
    }
    let mut sus = sus;
    layout::warna_ke_cmyk(&mut sus, &warna, &[(&m, &src)]);
    let p = layout::Pelukis { sus: &sus, src: &src, src2: src2.as_ref(), tinta: layout::TINTA_CMYK, tepi: layout::IsiTepi::Cermin, kubik: true, logo: &[] };
    layout::simpan_jpg_cmyk(&p, dpi as u16, &warna.icc, &out, &|_| {})?;
    println!("OK {} dalam {:.1} dtk", out.display(), t.elapsed().as_secs_f32());
    Ok(())
}

/// Tulis ikon aplikasi: .ico (banyak ukuran, isi PNG), .png 256 px, dan .res untuk ditempel ke exe.
fn buat_ikon(dir: &std::path::Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(dir)?;
    let ukuran = [16u32, 24, 32, 48, 64, 128, 256];
    let mut png: Vec<Vec<u8>> = Vec::new();
    for &n in &ukuran {
        let mut b = Vec::new();
        image::RgbaImage::from_raw(n, n, tema::ikon_app(n))
            .ok_or_else(|| anyhow::anyhow!("ikon {n}"))?
            .write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png)?;
        if n == 256 {
            std::fs::write(dir.join("ivy.png"), &b)?;
        }
        png.push(b);
    }
    let le16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    // .ico
    let mut ico = Vec::new();
    le16(&mut ico, 0);
    le16(&mut ico, 1);
    le16(&mut ico, ukuran.len() as u16);
    let mut off = 6 + 16 * ukuran.len() as u32;
    for (i, &n) in ukuran.iter().enumerate() {
        ico.push((n % 256) as u8);
        ico.push((n % 256) as u8);
        ico.extend_from_slice(&[0, 0]);
        le16(&mut ico, 1);
        le16(&mut ico, 32);
        le32(&mut ico, png[i].len() as u32);
        le32(&mut ico, off);
        off += png[i].len() as u32;
    }
    for b in &png {
        ico.extend_from_slice(b);
    }
    std::fs::write(dir.join("ivy.ico"), &ico)?;
    // .res (format resource Win32): satu entri kosong, RT_ICON per ukuran, lalu RT_GROUP_ICON
    let mut res = Vec::new();
    let mut entri = |res: &mut Vec<u8>, tipe: u16, nama: u16, flags: u16, data: &[u8]| {
        le32(res, data.len() as u32);
        le32(res, 32);
        le16(res, 0xFFFF);
        le16(res, tipe);
        le16(res, 0xFFFF);
        le16(res, nama);
        le32(res, 0);
        le16(res, flags);
        le16(res, if tipe == 0 { 0 } else { 0x0409 });
        le32(res, 0);
        le32(res, 0);
        res.extend_from_slice(data);
        while res.len() % 4 != 0 {
            res.push(0);
        }
    };
    entri(&mut res, 0, 0, 0, &[]);
    for (i, b) in png.iter().enumerate() {
        entri(&mut res, 3, i as u16 + 1, 0x1010, b);
    }
    let mut grp = Vec::new();
    le16(&mut grp, 0);
    le16(&mut grp, 1);
    le16(&mut grp, ukuran.len() as u16);
    for (i, &n) in ukuran.iter().enumerate() {
        grp.push((n % 256) as u8);
        grp.push((n % 256) as u8);
        grp.extend_from_slice(&[0, 0]);
        le16(&mut grp, 1);
        le16(&mut grp, 32);
        le32(&mut grp, png[i].len() as u32);
        le16(&mut grp, i as u16 + 1);
    }
    entri(&mut res, 14, 1, 0x1030, &grp);
    std::fs::write(dir.join("ivy.res"), &res)?;
    println!("OK {}", dir.display());
    Ok(())
}

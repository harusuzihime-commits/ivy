/* Latar "Rumah Kucing": ruangan sore hari berlapis, dihuni geng kucing.
   Semua rupa berupa <img> aset/latar-*.svg (dibuat alat/kucing/gen_latar.py), anak langsung .k-latar, ditempatkan
   dengan CSS yang linear terhadap lebar/tinggi wadah. Gerak hidup ditulis sebagai atribut data-para, data-lirik,
   data-kedip, data-gerak, data-tari (format: PANDUAN-TEMA.md) dan skrip ini membaca atribut yang sama.
   Pose suasana: translate/rotate + visibility. Paralaks dan lirikan: transform.

   Kucing.latar(wadah, opsi) -> { el, suasana(nama, titik), info(), henti() }
     opsi.tempat   daftar {x, y, siapa, menghadap}; (x, y) = titik tengah alas dalam px wadah,
                   nilai negatif dihitung dari kanan/bawah. siapa: mochi | belang | kecil | oyen
     opsi.rak      gambar rak pita atas (bawaan: true bila tempat tidak diberikan)
     opsi.sasaran  {kerja:{x,y}, masalah:{x,y}} titik bilah progres dan pesan error
     opsi.sepiSetelah  detik diam sebelum geng tertidur (bawaan 60)
     opsi.suasana  suasana awal, langsung berpose tanpa transisi
     opsi.beku     {x, y, suasana}: keadaan dibekukan untuk potret
     tempat juga menerima skala (piksel per satuan kotak kucing, bawaan 0.8)
   Latar ber-z-index -1: wadah harus body, atau elemen yang membentuk konteks tumpuk
   (mis. position:relative; isolation:isolate) supaya latar tidak jatuh di belakang warna wadah.
   suasana: santai | kerja | selesai | masalah | sepi                                                   */
window.Kucing = window.Kucing || {};
(() => {
  const SUASANA = ['santai', 'kerja', 'selesai', 'masalah', 'sepi'];
  // ruangan 1600x1000. Lapisan "penuh" melar mengikuti wadah (lebihan 25,6 px kiri-kanan dan 16 px atas-bawah);
  // benda tepi berukuran tetap (skala K) dan menempel pada sisinya. Pada 1280x800 sama persis dengan skala 0,832.
  const K = .832, MX = 25.6, MY = 16;
  const px = v => `${+v.toFixed(2)}px`;
  const lebar = f => `calc((100% + ${2 * MX}px) * ${f})`, tinggi = f => `calc((100% + ${2 * MY}px) * ${f})`;
  const penuh = (x, y, w, h) => ({ left: `calc((100% + ${2 * MX}px) * ${x / 1600} - ${MX}px)`, top: `calc((100% + ${2 * MY}px) * ${y / 1000} - ${MY}px)`,
    width: lebar(w / 1600), height: tinggi(h / 1000) });
  // rangka kucing: pusat kepala di kotak 120x130; mata = laju lirikan; tengok = laju kepala; minat = seberapa sering melihat kursor
  const RANGKA = {
    mochi: { pusat: [46, 68], sx: 1.1, mata: 6, tengok: 2.5, minat: .5, lapis: ['alas', 'badan', 'ekor'], kedip: 5.6 },
    belang: { pusat: [60, 51], sx: 1, mata: 9, tengok: 4, minat: .45, lapis: ['ekor', 'badan'], depan: ['depan', 'halaman'], kedip: 4.3 },
    kecil: { pusat: [60, 60], sx: .95, mata: 13, tengok: 5, minat: .75, lapis: ['alas'], depan: ['depan', 'cakar'], kedip: 3.6 },
    oyen: { pusat: [60, 50], sx: 1, mata: 13, tengok: 8, minat: .9, lapis: ['ekor', 'badan'], depan: ['cakar'], kedip: 4.9 },
  };
  const DEBU = [[470, 250], [520, 330], [585, 262], [610, 405], [668, 350], [700, 452], [742, 520], [690, 560], [780, 470], [815, 600],
    [870, 560], [905, 650], [842, 690], [955, 610], [968, 712], [560, 440]];
  const jepit = (v, a, b) => Math.max(a, Math.min(b, v));
  const n2 = v => v.toFixed(2);

  /* penggerak data-gerak / data-tari / data-kedip.  gerak = "jenis besar periode fase", boleh dua dipisah ";" */
  function animasi(n, hidup, bekerja, t) {
    const kedip = parseFloat(n.dataset.kedip);
    // kelopak (kedip positif): opasitas dasarnya 1 (itu yang dibaca Ivy); kalau diam, disembunyikan
    if (kedip > 0) n.style.opacity = hidup ? 1 : 0;
    const tampak = n.style.visibility !== 'hidden';                  // lapisan tersembunyi tidak dianimasikan
    const tanda = hidup && tampak ? [n.dataset.gerak, bekerja ? n.dataset.tari : '', n.dataset.kedip].join('|') : '';
    if (n._tanda === tanda) return;
    n._tanda = tanda;
    (n._anim || []).forEach(a => a.cancel());
    n._anim = [];
    if (!hidup || !tampak || !n.animate) return;
    if (kedip) {
      const p = Math.abs(kedip), t = 1 - .13 / p, dasar = kedip > 0 ? 0 : 1;
      n._anim.push(n.animate([{ opacity: dasar, offset: 0 }, { opacity: dasar, offset: t }, { opacity: 1 - dasar, offset: t }, { opacity: 1 - dasar, offset: 1 }],
        { duration: p * 1000, iterations: Infinity }));
    }
    const daftar = [n.dataset.gerak, bekerja && n.dataset.tari].filter(Boolean).join(';');   // tari menambah gerak
    for (const bagian of daftar.split(';')) {
      const [jenis, b, p, f] = bagian.trim().split(/\s+/);
      if (!jenis) continue;
      const besar = +b, periode = +p || 4, fase = +f || 0;
      const kunci = Array.from({ length: 13 }, (_, i) => {
        const s = Math.sin(i / 12 * 2 * Math.PI), c = (1 - Math.cos(i / 12 * 2 * Math.PI)) / 2;
        if (jenis === 'ngapung') return { translate: `0px ${n2(besar * s)}px` };
        if (jenis === 'geser') return { translate: `${n2(besar * s)}px 0px` };
        if (jenis === 'ayun') return { rotate: `${n2(besar * s)}deg` };
        if (jenis === 'denyut') return { scale: (1 + besar * s).toFixed(4) };
        if (jenis === 'pudar') return { opacity: (1 - besar * c) * (+n.dataset.alfa || 1) };
        return { translate: `${n2(besar * i / 12)}px 0px` };   // lewat
      });
      n._anim.push(n.animate(kunci, { duration: periode * 1000, iterations: Infinity, delay: -((fase % 1 + 1) % 1) * periode * 1000,
        composite: jenis === 'pudar' ? 'replace' : 'add' }));
    }
    for (const a of n._anim) { a.pause(); a.currentTime = t * 1000; }   // dimajukan oleh putaran gambar
  }

  // pose diam satu kucing untuk satu suasana. pandang = arah mata (-1..1) bila tidak melihat kursor
  function pose(siapa, mode) {
    const p = { mata: 'buka', pandang: [0, 0], turun: 0, miring: 0, telinga: 0, naik: 1, sorak: false, zzz: false, ekor: 4 };
    if (mode === 'santai') {
      if (siapa === 'mochi') { p.mata = 'tutup'; p.zzz = true; p.ekor = 8; }
      if (siapa === 'belang') p.pandang = [0, .4];
    } else if (mode === 'kerja') { p.pandang = [.45, .85]; p.ekor = 1.5; if (siapa === 'mochi') p.mata = 'kantuk'; }
    else if (mode === 'selesai') { p.mata = 'senang'; p.sorak = true; p.ekor = .9; }
    else if (mode === 'masalah') {
      p.pandang = [-.7, .7]; p.telinga = 1; p.turun = 3.5; p.ekor = 0;
      if (siapa === 'mochi' || siapa === 'oyen') p.mata = 'kantuk';
      if (siapa === 'kecil') p.naik = 0;
    } else {                                                                  // sepi
      p.pandang = [0, .5]; p.mata = 'tutup'; p.turun = 5; p.miring = 7; p.telinga = .35; p.zzz = true; p.ekor = 0;
      if (siapa === 'kecil') p.naik = 0;
    }
    return p;
  }

  window.Kucing.latar = (wadah, opsi = {}) => {
    const beku = opsi.beku || null;
    const diam = matchMedia('(prefers-reduced-motion: reduce)');
    const hidup = () => !beku && !diam.matches;
    const el = document.createElement('div');
    el.className = 'k-latar'; el.setAttribute('aria-hidden', 'true');
    const semua = [];
    const gbr = (aset, gaya, data) => {
      const i = new Image(); i.alt = ''; i.draggable = false; i.src = `aset/latar-${aset}.svg`;
      Object.assign(i.style, gaya);
      for (const k in data) i.dataset[k] = data[k];
      el.append(i); semua.push(i); return i;
    };

    // ---------- ruangan, dari belakang ke depan ----------
    gbr('dinding', penuh(0, 0, 1600, 1000));
    gbr('cahaya', penuh(0, 0, 1600, 1000), { para: 1.5 });
    gbr('daun', { ...penuh(455, 200, 320, 300), transformOrigin: '0 0' }, { para: 1.5, gerak: 'ayun 1.6 9 0' });
    DEBU.forEach(([x, y], k) => {
      const d = 7 + (k * 5) % 11, r = penuh(x, y, 0, 0);
      gbr('debu', { left: r.left, top: r.top, width: px(d), height: px(d), opacity: .85 },
        { para: 1.5, alfa: .85, gerak: `ngapung ${9 + k % 5} ${7 + k % 4 * 1.5} ${n2(k * .37 % 1)}; pudar .85 ${n2(2.4 + k % 3 * .9)} ${n2(k * .23 % 1)}` });
    });
    gbr('lantai', penuh(0, 0, 1600, 1000), { para: 3 });
    gbr('permadani', penuh(0, 0, 1600, 1000), { para: 4.5 });
    gbr('rak-bawah', { right: px((1600 - 1180 - 400) * K - 16), top: px(300 * K - MY), width: px(400 * K), height: px(260 * K) }, { para: 6 });
    const ayun = [['tanaman', 540, -10, 54, 76, 9, 1.4, .8, 'ayun 1.2 7.8 0', 9], ['mainan', 300, -4, 34, 69, 16, 1.1, 2.2, 'ayun 1.6 4.8 .3', 9]]
      .map(([aset, kanan, y, w, h, k, r, d, gerak, para]) => ({ a: 0, v: 0, k, r, d, kanan, y, h,
        el: gbr(aset, { right: px(kanan - w / 2), top: px(y), width: px(w), height: px(h), transformOrigin: '50% 0' }, { para, gerak }) }));
    gbr('tirai-kiri', { left: px(-16), top: px(-MY), width: px(230 * K), height: tinggi(1) }, { para: 14 });
    gbr('tirai-kanan', { right: px((1600 - 1440 - 230) * K - 16), top: px(-MY), width: px(230 * K), height: tinggi(1) }, { para: 14 });
    gbr('daun-depan', { right: px((1600 - 1320 - 340) * K - 16), bottom: px((1000 - 760 - 300) * K - MY), width: px(340 * K), height: px(300 * K) }, { para: 14 });

    // ---------- geng ----------
    const tempat = opsi.tempat || [
      { siapa: 'kecil', x: -470, y: 88 }, { siapa: 'oyen', x: -362, y: 88 },
      { siapa: 'belang', x: -232, y: 88 }, { siapa: 'mochi', x: -112, y: 88 },
    ];
    if (opsi.rak ?? !opsi.tempat) gbr('rak-atas', { right: px(-16), top: px(88 - 8 * .91), width: px(546), height: px(56 * .91) }, { para: 4 });

    const geng = tempat.filter(t => RANGKA[t.siapa]).map((t, urut) => {
      const r = RANGKA[t.siapa], u = t.skala || .8, fase = n2(urut * .27);
      const c = { ...t, r, u, urut, img: {}, kepala: [], gx: 0, gy: 0, hx: 0, hy: 0, lihat: false, ganti: 1.5 + urut * 1.3,
        tepuk: -9, jeda: 0, balik: 3 + urut * 1.7, p: null };
      const L = -60 * u, T = -122 * u;
      const gaya = { width: px(120 * u), height: px(130 * u),
        ...(t.x < 0 ? { right: px(-t.x - 60 * u) } : { left: px(t.x + L) }), ...(t.y < 0 ? { bottom: px(-t.y - 8 * u) } : { top: px(t.y + T) }) };
      const [pxk, py] = r.pusat, k = .66, pos = (x, y) => `${n2(x / 1.2)}% ${n2(y / 1.3)}%`;
      const fx = x => pxk + (x - 50) * k * r.sx, fy = y => py + (y - 51) * k;
      const lapis = (nama, origin, data) => (c.img[nama] = gbr(`${t.siapa}-${nama}`, { ...gaya, transformOrigin: origin || '50% 50%' }, { para: 4, ...data }));
      for (const l of r.lapis) {
        const i = lapis(l, l === 'badan' ? '50% 93%' : l === 'ekor' ? (t.siapa === 'mochi' ? '82% 72%' : '69% 89%') : '',
          l === 'badan' ? { gerak: `denyut ${t.siapa === 'mochi' ? .022 : .01} 3.4 ${fase}` } : {});
        if (t.menghadap === 'kiri') { i.style.transformOrigin = `${n2(pxk / 1.2)}% 93%`; i.style.scale = '-1 1'; }
      }
      // lapisan kepala: porosnya (bagi telinga: pangkal telinga) dan jarak ke leher, untuk memiringkan seluruh kepala bersama
      const leher = [pxk, py + 22];
      const bagianKepala = (nama, lirik, poros = leher) => {
        const i = lapis(nama, pos(...poros), { lirik });
        i._leher = [(leher[0] - poros[0]) * u, (leher[1] - poros[1]) * u];
        i._lirik = lirik; c.kepala.push(i); return i;
      };
      bagianKepala('telinga-ki', 3, [fx(28), fy(32)]); bagianKepala('telinga-ka', 3, [fx(72), fy(32)]);
      bagianKepala('kepala', 3);
      bagianKepala('mata', 5); bagianKepala('pupil', 7);
      if (t.siapa === 'mochi') { bagianKepala('mata-ka', 5); bagianKepala('pupil-ka', 7); bagianKepala('tutup-ki', 5); }
      for (const l of ['kelopak', 'tutup', 'senang', 'muka']) bagianKepala(l, 5);
      for (const l of r.depan || []) lapis(l, l === 'halaman' ? '50% 80%' : l === 'cakar' && t.siapa === 'oyen' ? pos(46, 98) : '');
      const tanda = (aset, x, y, w) => gbr(aset, { width: px(w * u), height: px(w * u),
        ...(t.x < 0 ? { right: px(-t.x - 60 * u + (120 - x - w) * u) } : { left: px(t.x + L + x * u) }),
        ...(t.y < 0 ? { bottom: px(-t.y - 8 * u + (130 - y - w) * u) } : { top: px(t.y + T + y * u) }) }, { para: 4 });
      c.zzz = tanda('zzz', 84, 22, 26); c.riang = tanda(urut % 2 ? 'bintang' : 'hati', 86, 24, 18);
      c.zzz.dataset.gerak = `ngapung 5 3.2 ${fase}; pudar .8 3.2 ${fase}`;
      c.riang.dataset.gerak = `ngapung 7 1.1 ${fase}; pudar .7 1.1 ${fase}`;
      return c;
    });

    // ---------- keadaan ----------
    let kx = null, ky = null, dorong = 0, laju = 0, t = 0, gerakAkhir = -99, W = 0, H = 0;
    let mode = 'santai', sejak = 0, sasar = null, otomatis = false, sebelum = 'santai', usai = 0, bangun = -9;
    const par = { x: 0, y: 0, vx: 0, vy: 0 };
    let jeda = [];

    // pasang pose diam satu kucing (tukar gambar lewat visibility; kedip hanya saat mata terbuka)
    function pasang(c, nama) {
      const p = c.p = pose(c.siapa, nama), i = c.img, u = c.u, per = c.r.kedip;
      const tampil = (n, ya) => { if (n) n.style.visibility = ya ? 'visible' : 'hidden'; };
      const buka = p.mata === 'buka' || p.mata === 'kantuk';
      tampil(i.mata, buka); tampil(i.pupil, buka); tampil(i.kelopak, p.mata === 'kantuk');
      tampil(i.tutup, buka || p.mata === 'tutup'); tampil(i.senang, p.mata === 'senang');
      for (const l of ['mata-ka', 'pupil-ka', 'tutup-ki']) tampil(i[l], false);
      for (const n of [i.mata, i.pupil, i.kelopak]) if (buka) n.dataset.kedip = -per; else delete n.dataset.kedip;
      if (buka) i.tutup.dataset.kedip = per; else { delete i.tutup.dataset.kedip; i.tutup.style.opacity = 1; }
      const sembunyi = (1 - p.naik) * 19 * u;
      const hop = p.sorak ? `ngapung ${n2(3 * u)} .75 ${n2(c.urut * .2)}` : '';
      for (const n of c.kepala) {
        n.style.translate = `0px ${px(p.turun * u + sembunyi)}`;
        // Belang membaca: mata menyusuri baris (atribut, supaya Ivy ikut)
        const baca = c.siapa === 'belang' && nama === 'santai' && (n === i.pupil ? 2.2 : n === i.mata ? .8 : 0);
        n.dataset.gerak = [`ngapung ${n2(.5 * u)} 3.4 ${n2(c.urut * .27)}`, hop || (baca ? `geser ${baca} 4.4 0` : '')].filter(Boolean).join('; ');
        // melirik kursor hanya saat pandangannya bebas; di suasana lain pandangan pose sudah tetap
        if (nama === 'santai' || nama === 'selesai') n.dataset.lirik = n._lirik; else delete n.dataset.lirik;
      }
      for (const [l, a] of [['telinga-ki', -1], ['telinga-ka', 1]]) {
        i[l].style.translate = `${px(a * p.telinga * 2 * u)} ${px((p.turun + p.telinga * 4.6) * u + sembunyi)}`;
        i[l].style.rotate = `${a * p.telinga * 36}deg`;
      }
      i.pupil.style.scale = nama === 'masalah' ? '1.14' : '1';
      if (i.ekor) {
        const goyang = c.siapa === 'mochi' ? 3 : 5;
        if (p.ekor) i.ekor.dataset.gerak = `ayun ${goyang} ${p.ekor} ${n2(c.urut * .3)}`; else delete i.ekor.dataset.gerak;
        i.ekor.dataset.tari = `ayun ${goyang + 2} 1.4 ${n2(c.urut * .3)}`;
      }
      if (c.siapa === 'kecil') tampil(i.cakar, p.naik === 1);
      if (c.siapa === 'oyen') tampil(i.cakar, false);
      tampil(i.halaman, false);
      tampil(c.zzz, p.zzz); tampil(c.riang, p.sorak);
    }
    const segarkan = () => semua.forEach(n => animasi(n, hidup(), mode === 'kerja', t));
    function terapkan(nama, serentak) {
      mode = nama; sejak = t; el.dataset.suasana = nama;
      jeda.forEach(clearTimeout); jeda = [];
      for (const c of geng) {
        const tunda = serentak || !hidup() ? 0 : c.urut * (nama === 'sepi' ? 3500 : 280);   // bergiliran
        if (tunda) jeda.push(setTimeout(() => { pasang(c, nama); segarkan(); }, tunda)); else pasang(c, nama);
      }
      segarkan(); gambar(0, !hidup());
    }
    const atur = (nama, titik) => {
      if (!SUASANA.includes(nama)) return mode;
      if (nama === 'selesai' && mode !== 'selesai') sebelum = mode === 'masalah' ? 'masalah' : 'santai';
      sasar = titik || null; otomatis = false; gerakAkhir = t;
      clearTimeout(usai);                               // jam dinding: tetap usai walau diam atau tersembunyi
      if (nama === 'selesai' && !beku) usai = setTimeout(() => { if (mode === 'selesai') terapkan(sebelum); }, 2800);
      terapkan(nama);
      return mode;
    };

    // ---------- yang hanya hidup karena kursor ----------
    function hidupkan(c, dt, serentak) {
      const p = c.p, r = c.r, u = c.u, i = c.img, gerak = !diam.matches;
      const halus = l => serentak ? 1 : 1 - Math.exp(-l * dt);
      const X = c.x < 0 ? W + c.x : c.x, Y = c.y < 0 ? H + c.y : c.y;
      const cx = X + (r.pusat[0] - 60) * u, cy = Y - (122 - r.pusat[1]) * u;
      const jarak = kx === null || !gerak ? 1e9 : Math.hypot(kx - cx, ky - cy);
      const tidur = p.mata === 'tutup' && mode === 'sepi';
      const sibukKursor = !serentak && t - gerakAkhir < 1.5;
      if (!serentak && t > c.ganti) { c.lihat = Math.random() < r.minat; c.ganti = t + 2 + Math.random() * 4; }
      const titik = sasar || (opsi.sasaran || {})[mode];
      let [tx, ty] = p.pandang;
      const tugas = (mode === 'kerja' || mode === 'masalah') && titik;
      if (tugas || (!tidur && kx !== null && gerak && mode !== 'kerja' && mode !== 'masalah' && (serentak || c.lihat || jarak < 180 || (r.minat > .7 && sibukKursor)))) {
        const dx = (tugas ? titik.x : kx) - cx, dy = (tugas ? titik.y : ky) - cy, d = Math.hypot(dx, dy) || 1, kuat = Math.min(1, d / 160);
        tx = dx / d * kuat; ty = dy / d * kuat;
      }
      const lm = serentak ? 1 : halus(r.mata), lt = serentak ? 1 : halus(r.tengok);
      c.gx += (tx - c.gx) * lm; c.gy += (ty - c.gy) * lm;                   // mata dulu,
      c.hx += (c.gx - c.hx) * lt; c.hy += (c.gy - c.hy) * lt;               // kepala menyusul

      // Mochi: satu mata membuka saat didekati
      if (c.siapa === 'mochi' && mode === 'santai') {
        const ya = jarak < 150;
        for (const l of ['mata-ka', 'pupil-ka', 'tutup-ki']) i[l].style.visibility = ya ? 'visible' : 'hidden';
        i.tutup.style.visibility = ya ? 'hidden' : 'visible'; c.zzz.style.visibility = ya ? 'hidden' : 'visible';
      }
      // Kecil: bersembunyi selagi kursor sibuk, muncul lagi setelah diam
      let sembunyi = 0;
      if (c.siapa === 'kecil' && p.naik === 1 && mode === 'santai' && !serentak) {
        c.ciut = (c.ciut || 0) + ((t - gerakAkhir > 5 ? 0 : 1) - (c.ciut || 0)) * halus(t - gerakAkhir > 5 ? 2.2 : 11);
        sembunyi = c.ciut * 19 * u;
        i.cakar.style.opacity = n2(jepit(1 - c.ciut * 2, 0, 1));
      } else if (c.siapa === 'kecil') { c.ciut = 0; i.cakar.style.opacity = 1; }
      c.sembunyi = sembunyi;
      if (i.pupil && mode !== 'masalah') i.pupil.style.scale = jarak < 90 && !tidur ? '1.08' : '1';

      // Belang membalik halaman
      if (i.halaman && !serentak && mode === 'santai' && t > c.balik) {
        c.balik = t + 5 + Math.random() * 5;
        i.halaman.style.visibility = 'visible';
        i.halaman.animate([{ scale: '1 1' }, { scale: '0 1.12' }, { scale: '-1 1' }], { duration: 600 }).onfinish = () => i.halaman.style.visibility = 'hidden';
      }
      // Oyen menepuk kursor yang lewat dekat
      if (c.siapa === 'oyen' && gerak && !tidur && jarak < 110 && (beku || (laju > 60 && t > c.jeda))) {
        c.jeda = t + 2; const cermin = kx > cx ? '-1 1' : '1 1';
        i.cakar.style.scale = cermin; i.cakar.style.visibility = 'visible';
        if (beku) i.cakar.style.rotate = '-14deg';
        else i.cakar.animate([{ rotate: '-34deg' }, { rotate: '6deg' }, { rotate: '-34deg' }], { duration: 550 }).onfinish = () => i.cakar.style.visibility = 'hidden';
      }
    }

    function gambar(dt, serentak) {
      W = el.clientWidth; H = el.clientHeight;
      if (!W || !H) return;
      const gerak = !diam.matches;
      const tx = kx === null || !gerak ? 0 : jepit(kx / W * 2 - 1, -1, 1), ty = ky === null || !gerak ? 0 : jepit(ky / H * 2 - 1, -1, 1);
      if (serentak) { par.x = tx; par.y = ty; }
      else {
        par.vx += ((tx - par.x) * 38 - par.vx * 11) * dt; par.x += par.vx * dt;
        par.vy += ((ty - par.y) * 38 - par.vy * 11) * dt; par.y += par.vy * dt;
      }
      for (const c of geng) if (c.p) hidupkan(c, dt, serentak);
      if (!serentak) for (const c of geng) if (c.siapa === 'mochi') { animasi(c.zzz, hidup(), false, t); for (const l of ['mata-ka', 'pupil-ka', 'tutup-ki', 'tutup']) animasi(c.img[l], hidup(), mode === 'kerja', t); }
      laju = dt ? Math.abs(dorong) / dt : 0;
      for (const o of ayun) {
        const cx = W - o.kanan, cy = o.y + o.h * .65;
        if (gerak && kx !== null && Math.hypot(kx - cx, ky - cy) < o.h * .65) o.v += jepit(dorong, -60, 60) * o.d;
        o.v += (-o.a * o.k - o.v * o.r) * dt;
        o.a = jepit(o.a + o.v * dt, -22, 22);
      }
      dorong = 0;
      // satu transform per gambar: paralaks (data-para) + lirikan (data-lirik) + miring kepala
      const gx = jepit(par.x, -1, 1), gy = jepit(par.y, -1, 1);
      const pakai = (i, lx, ly, ekstra = '') => {
        const para = +i.dataset.para || 0, li = i._lirik || 0;
        const x = -gx * para + lx * li, y = -gy * para * (para === 4 ? .25 : .4) + ly * li * .7;
        const v = x || y || ekstra ? `translate(${n2(x)}px,${n2(y)}px)${ekstra}` : 'none';
        if (i._t !== v) i.style.transform = i._t = v;
      };
      for (const i of semua) if (!i._kucing) pakai(i, 0, 0);
      for (const c of geng) {
        const u = c.u, miring = (c.p ? c.p.miring : 0) + c.hx * 6 - c.hx * c.hy * 3;
        const kejut = gerak && t < bangun + .7 ? Math.sin((t - bangun) * 26) * 8 : 0;
        for (const i of c.kepala) {
          const pupil = i === c.img.pupil || i === c.img['pupil-ka'];
          const [dx, dy] = i._leher;
          const putar = Math.abs(miring) > .05 ? ` translate(${n2(dx)}px,${n2(dy)}px) rotate(${n2(miring)}deg) translate(${n2(-dx)}px,${n2(-dy)}px)` : '';
          const sisi = i === c.img['telinga-ki'] ? -1 : i === c.img['telinga-ka'] ? 1 : 0;
          const ly = pupil ? c.gy : c.hy;
          pakai(i, pupil ? c.gx : c.hx, ly, (c.sembunyi ? ` translate(0px,${n2(c.sembunyi)}px)` : '') + putar + (sisi && kejut ? ` rotate(${n2(sisi * kejut)}deg)` : ''));
        }
      }
      for (const o of ayun) if (Math.abs(o.a) > .05) o.el.style.transform += ` rotate(${n2(o.a)}deg)`, o.el._t = null;
    }
    for (const c of geng) for (const i of c.kepala) i._kucing = true;

    // ---------- putaran dan peristiwa ----------
    let raf = 0, lalu = 0, jumlah = 0;
    const jalan = now => {
      raf = requestAnimationFrame(jalan);
      if (lalu && now - lalu < 1000 / 30 - 1) return;                 // maks 30 gambar per detik
      const dt = lalu ? Math.min((now - lalu) / 1000, .1) : 1 / 30;
      lalu = now; t += dt; jumlah++;
      if (mode === 'santai' && t - Math.max(gerakAkhir, 0) > (opsi.sepiSetelah ?? 60)) { terapkan('sepi'); otomatis = true; }
      for (const n of semua) for (const a of n._anim || []) a.currentTime = t * 1000;   // gerak atribut ikut 30 fps, bukan 60
      gambar(dt, false);
    };
    const henti = () => { cancelAnimationFrame(raf); raf = 0; lalu = 0; };
    const mulai = () => { if (!raf && hidup() && !document.hidden) raf = requestAnimationFrame(jalan); };
    const sibuk = () => {                                 // gerak, ketik, klik, gulir: pemakai tidak diam
      if (!hidup()) return;
      gerakAkhir = t;
      if (mode === 'sepi' && (otomatis || t - sejak > 1)) { otomatis = false; bangun = t; terapkan('santai', true); }   // terbangun kaget
    };
    const kursor = e => {
      if (!hidup()) return;
      const r = el.getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top;
      if (kx !== null) dorong += x - kx;
      kx = x; ky = y;
      sibuk();
    };
    const keluar = e => { if (!e.relatedTarget && !beku) kx = ky = null; };
    const tampak = () => { if (document.hidden) henti(); else mulai(); };
    const ubahGerak = () => { henti(); if (diam.matches) kx = ky = null; segarkan(); gambar(0, true); mulai(); };
    addEventListener('pointermove', kursor, { passive: true });
    addEventListener('pointerout', keluar);
    for (const e of ['keydown', 'pointerdown', 'wheel']) addEventListener(e, sibuk, { passive: true });
    document.addEventListener('visibilitychange', tampak);
    diam.addEventListener('change', ubahGerak);
    if (beku) { kx = beku.x ?? null; ky = beku.y ?? null; }
    wadah.prepend(el);
    const awal = (beku && beku.suasana) || opsi.suasana || 'santai';
    W = el.clientWidth; H = el.clientHeight;
    mode = awal; el.dataset.suasana = awal;
    geng.forEach(c => pasang(c, awal)); segarkan(); gambar(0, true);
    const ukur = new ResizeObserver(() => gambar(0, !raf)); ukur.observe(el);
    mulai();

    return {
      el,
      suasana: atur,
      info: () => ({ jumlah, jalan: !!raf, suasana: mode, kucing: geng.map(c => ({ siapa: c.siapa,
        mata: c.siapa === 'mochi' && c.img['mata-ka'].style.visibility === 'visible' ? 'sebelah' : c.p.mata,
        gx: +n2(c.gx), gy: +n2(c.gy), naik: +n2(c.p.naik * (1 - (c.ciut || 0))) })) }),
      henti() {
        henti(); clearTimeout(usai); jeda.forEach(clearTimeout); ukur.disconnect();
        for (const e of ['keydown', 'pointerdown', 'wheel']) removeEventListener(e, sibuk);
        removeEventListener('pointermove', kursor); removeEventListener('pointerout', keluar);
        document.removeEventListener('visibilitychange', tampak); diam.removeEventListener('change', ubahGerak);
        el.remove();
      },
    };
  };
})();

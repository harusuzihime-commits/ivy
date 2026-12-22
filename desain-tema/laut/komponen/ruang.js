// Grup B tema "Dasar Laut": menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.
// Skrip biasa (dibuka lewat file://). Rupa dari aset/b-*.svg (alat/laut/gen_b.py); JS hanya menata dan menggerakkan.
window.Laut = window.Laut || {};
(function () {
  'use strict';
  const L = window.Laut;
  const A = 'aset/b-';
  const beku = () => /[?&]beku\b/.test(location.search);
  const diam = () => beku() || matchMedia('(prefers-reduced-motion: reduce)').matches;
  const jepit = (v, a, b) => Math.max(a, Math.min(b, v));

  function el(tag, kelas, induk, attr) {
    const n = document.createElement(tag);
    if (kelas) n.className = kelas;
    for (const k in attr || {}) n.setAttribute(k, attr[k]);
    if (induk) induk.appendChild(n);
    return n;
  }
  const gbr = (nama, kelas, induk) =>
    el('img', kelas, induk, { src: A + nama + '.svg', alt: '', draggable: 'false', 'aria-hidden': 'true' });
  const lapis = (kelas, induk) => el('span', kelas, induk, { 'aria-hidden': 'true' });
  const muat = daftar => daftar.forEach(n => { new Image().src = A + n + '.svg'; });
  const gerak = (n, kunci, opsi) => (diam() || !n.animate) ? null : n.animate(kunci, opsi);

  // satu gelembung dari kejadian (klik, selesai): naik sambil goyang lalu hilang
  function gelembung(induk, x, y, ukuran = 10, tunda = 0) {
    if (diam() || !induk.isConnected) return;
    const g = gbr('l-gelembung', 'l-gelembung', induk);
    g.style.cssText = `left:${x - ukuran / 2}px;top:${y - ukuran / 2}px;width:${ukuran}px;height:${ukuran}px;opacity:0`;
    const a = g.animate([
      { opacity: 0, translate: '0px 0px', scale: '.5' }, { opacity: 1, translate: '3px -10px', scale: '1', offset: .2 },
      { opacity: .8, translate: '-3px -26px', offset: .65 }, { opacity: 0, translate: '2px -42px' }],
    { duration: 900, delay: tunda, easing: 'ease-out', fill: 'backwards' });
    a.onfinish = () => g.remove();
  }

  /* ================= penggerak data-gerak / para / lirik / kedip =================
     data-gerak="jenis besar periode fase" (fase = bagian dari periode, 0..1); boleh dua dipisah ";". */
  function animasi(n) {
    (n._anim || []).forEach(a => a.cancel());
    n._anim = [];
    if (diam() || !n.animate) return;
    const kedip = parseFloat(n.dataset.kedip);
    if (kedip) {
      const p = Math.abs(kedip), t = 1 - .14 / p, dasar = kedip > 0 ? 0 : 1;
      n._anim.push(n.animate([{ opacity: dasar, offset: 0 }, { opacity: dasar, offset: t }, { opacity: 1 - dasar, offset: t }, { opacity: 1 - dasar, offset: 1 }],
        { duration: p * 1000, iterations: Infinity }));
    }
    for (const bagian of (n.dataset.gerak || '').split(';')) {
      const [jenis, b, p, f] = bagian.trim().split(/\s+/);
      if (!jenis) continue;
      const besar = +b, periode = +p || 4, fase = +f || 0, N = 12;
      const kunci = Array.from({ length: N + 1 }, (_, i) => {
        const s = Math.sin(i / N * 2 * Math.PI), c = (1 - Math.cos(i / N * 2 * Math.PI)) / 2;
        if (jenis === 'ngapung') return { translate: `0px ${(besar * s).toFixed(2)}px` };
        if (jenis === 'geser') return { translate: `${(besar * s).toFixed(2)}px 0px` };
        if (jenis === 'ayun') return { rotate: `${(besar * s).toFixed(2)}deg` };
        if (jenis === 'denyut') return { scale: (1 + besar * s).toFixed(4) };
        if (jenis === 'pudar') return { opacity: (1 - besar * c) * (+n.dataset.alfa || 1) };
        return { translate: `${(besar * i / N).toFixed(2)}px 0px` }; // lewat
      });
      n._anim.push(n.animate(kunci, {
        duration: periode * 1000, iterations: Infinity, delay: -((fase % 1 + 1) % 1) * periode * 1000,
        composite: jenis === 'pudar' ? 'replace' : 'add',
      }));
    }
  }

  const bekukan = (n, nama, o) => {
    const k = o.mati ? 'mati' : o.kondisi;
    if (k) n.classList.add('l-' + nama + '--' + k, 'is-' + k);
  };
  const kondisiMati = o => !!(o.mati || o.kondisi === 'mati');

  /* ================= panel ================= */
  L.panel = (wadah, o = {}) => {
    const akar = el('section', 'l-panel l-panel--' + (o.rupa === 'layar' ? 'layar' : 'biasa'), wadah);
    lapis('l-panel__badan', akar);
    const judul = el('h2', 'l-panel__judul', el('header', 'l-panel__kepala', akar));
    judul.textContent = o.judul || '';
    const isi = el('div', 'l-panel__isi', akar);
    bekukan(akar, 'panel', o);
    // muncul: naik 6 px seperti mengapung, lalu diam total
    if (!o.kondisi) gerak(akar, [{ translate: '0 6px', opacity: .4 }, { translate: '0 -1px', opacity: 1, offset: .75 }, { translate: '0 0', opacity: 1 }], { duration: 420, easing: 'ease-out' });
    return { el: akar, isi, nilai: () => judul.textContent, atur: v => { judul.textContent = v ?? ''; } };
  };

  /* ================= menu kiri ================= */
  const IKON = ['beranda', 'antrian', 'pola', 'mockup', 'po', 'vector', 'upscale', 'konversi', 'toko', 'tampilan', 'lapor', 'tentang'];
  L.menuKiri = (wadah, o = {}) => {
    muat(['menu-sentuh', 'menu-tekan', 'menu-ciut-sentuh', 'menu-ciut-tekan', 'menu-ciut-penanda', 'menu-ciutbtn-sentuh', 'menu-ciutbtn-tekan']);
    const daftar = o.daftar || [];
    let aktif = o.aktif || (daftar[0] && daftar[0].id);
    let ciut = false;
    const akar = el('nav', 'l-menuKiri', wadah, { 'aria-label': 'Menu utama' });
    lapis('l-menuKiri__alas', akar);

    const atas = el('header', 'l-menuKiri__atas', akar);
    const logo = el('div', 'l-menuKiri__logo', atas);
    el('span', '', logo).textContent = 'IVY';
    gbr('menu-titik', 'l-menuKiri__titik', logo);
    const tombolCiut = el('button', 'l-menuKiri__ciut', atas, { type: 'button' });
    lapis('l-menuKiri__muka', tombolCiut);
    lapis('l-menuKiri__fokus', tombolCiut);
    el('div', 'l-menuKiri__sub', atas).textContent = 'Asisten tim marketing';
    el('div', 'l-menuKiri__labeltoko', atas).textContent = 'TOKO AKTIF';
    const tempatToko = el('div', 'l-menuKiri__toko', atas);
    const toko = o.toko || ['LOOKCOOL'];
    const tokoAktif = typeof o.tokoAktif === 'number' ? toko[o.tokoAktif] : (o.tokoAktif || toko[0]);
    const gantiToko = v => { if (o.ubahToko) o.ubahToko(v); };
    let pilihToko;
    if (L.pilihanTurun) {
      pilihToko = L.pilihanTurun(tempatToko, { daftar: toko, aktif: typeof o.tokoAktif === 'number' ? o.tokoAktif : toko.indexOf(tokoAktif), label: 'Toko aktif', ubah: gantiToko });
    } else {
      const s = el('select', 'l-menuKiri__pilih', tempatToko, { 'aria-label': 'Toko aktif' });
      toko.forEach(t => { el('option', '', s).textContent = t; });
      s.value = tokoAktif;
      s.addEventListener('change', () => gantiToko(s.value));
      pilihToko = { el: s, nilai: () => s.value, atur: v => { s.value = v; } };
    }

    const gulung = el('div', 'l-menuKiri__gulung', akar);
    const pohon = el('div', 'l-menuKiri__pohon', gulung);
    const penanda = el('div', 'l-menuKiri__penanda', pohon, { 'aria-hidden': 'true' });
    lapis('l-menuKiri__kapsul', penanda);
    // titik lentera ikut di dalam penanda, berdenyut pelan
    const lentera = gbr('menu-lentera', 'l-menuKiri__lentera', penanda);
    lentera.dataset.gerak = 'denyut .1 2.6 0';
    animasi(lentera);
    const butir = [];
    let grup = null;
    daftar.forEach((d, i) => {
      if (d.grup !== grup) {
        grup = d.grup;
        const p = el('div', 'l-menuKiri__papan', pohon);
        el('span', 'l-menuKiri__grup', p).textContent = grup;
        lapis('l-menuKiri__alur', p);
      }
      const b = el('button', 'l-menuKiri__butir', pohon, { type: 'button', 'data-id': d.id, 'aria-label': d.teks });
      lapis('l-menuKiri__muka', b);
      const ikon = IKON.includes(d.ikon) ? d.ikon : IKON.includes(d.id) ? d.id : 'beranda';
      const ik = lapis('l-menuKiri__ikon', b);
      gbr('ikon-' + ikon + '-terang', 'l-terang', ik);
      gbr('ikon-' + ikon + '-gelap', 'l-gelap', ik);
      el('span', 'l-menuKiri__teks', b).textContent = d.teks;
      lapis('l-menuKiri__fokus', b);
      b.addEventListener('click', () => pilih(d.id, true));
      b.addEventListener('keydown', e => {
        const n = daftar.length;
        const ke = { ArrowDown: (i + 1) % n, ArrowUp: (i - 1 + n) % n, Home: 0, End: n - 1 }[e.key];
        if (ke === undefined) return;
        e.preventDefault();
        butir.forEach((x, j) => { x.tabIndex = j === ke ? 0 : -1; });
        butir[ke].focus();
      });
      butir.push(b);
    });
    const bawah = el('footer', 'l-menuKiri__bawah', akar);
    lapis('l-menuKiri__garis', bawah);
    el('span', 'l-menuKiri__versi', bawah).textContent = 'Versi ' + (o.versi || '1.3.2');

    function pindah(meluncur) {
      const b = butir[daftar.findIndex(d => d.id === aktif)];
      if (!b || !b.offsetParent) return;
      const lama = penanda._y, y = b.offsetTop;
      penanda._y = y;
      akar.classList.toggle('is-seketika', !meluncur);
      penanda.style.transform = `translateY(${y}px)`;
      if (meluncur && lama !== undefined && lama !== y) {
        // 2-3 gelembung kecil di jalur lentera
        [.25, .55, .8].forEach((t, i) => gelembung(pohon, (ciut ? 8 : 17) + i % 2 * 5, lama + (y - lama) * t + 18, 9 - i, 60 + i * 70));
      }
    }
    function pilih(id, dariPengguna) {
      if (!daftar.some(d => d.id === id)) return;
      const beda = id !== aktif;
      aktif = id;
      butir.forEach(b => {
        const ya = b.dataset.id === id;
        b.classList.toggle('is-aktif', ya);
        b.tabIndex = ya ? 0 : -1;
        if (ya) b.setAttribute('aria-current', 'page'); else b.removeAttribute('aria-current');
      });
      pindah(beda);
      if (beda && dariPengguna && o.ubah) o.ubah(id);
    }
    function aturCiut(v, dariPengguna) {
      ciut = !!v;
      akar.classList.toggle('is-ciut', ciut);
      const nama = ciut ? 'Lebarkan menu' : 'Ciutkan menu';
      tombolCiut.setAttribute('aria-label', nama);
      tombolCiut.title = nama;
      tombolCiut.setAttribute('aria-expanded', String(!ciut));
      butir.forEach((b, i) => { if (ciut) b.title = daftar[i].teks; else b.removeAttribute('title'); });
      pindah(false);
      if (dariPengguna && o.ubahCiut) o.ubahCiut(ciut);
    }
    tombolCiut.addEventListener('click', () => aturCiut(!ciut, true));
    pilih(aktif);
    aturCiut(o.ciut);
    // kondisi beku: menu `o.sasaranKondisi` (bawaan: menu pertama yang tidak aktif) dan tombol ciut
    bekukan(akar, 'menuKiri', o);
    if (['sentuh', 'tekan', 'fokus'].includes(o.kondisi)) {
      const sasaran = o.sasaranKondisi || (daftar.find(d => d.id !== aktif) || {}).id;
      const b = butir.find((x, i) => daftar[i].id === sasaran);
      if (b) b.classList.add('is-' + o.kondisi);
      tombolCiut.classList.add('is-' + o.kondisi);
    }
    if (kondisiMati(o)) [tombolCiut, ...butir].forEach(x => { x.disabled = true; });
    if (window.ResizeObserver) new ResizeObserver(() => pindah(false)).observe(pohon);
    return { el: akar, nilai: () => aktif, atur: id => pilih(id), ciut: () => ciut, aturCiut: v => aturCiut(v), toko: pilihToko };
  };

  /* ================= kotakGambar: jendela kaca ================= */
  L.kotakGambar = (wadah, o = {}) => {
    const mati = kondisiMati(o), besar = !!o.besar;
    const akar = el('button', 'l-kotakGambar' + (besar ? ' l-kotakGambar--besar' : ''), wadah, { type: 'button' });
    akar.style.height = (o.tinggi || (besar ? 172 : 108)) + 'px';
    akar.disabled = mati;
    bekukan(akar, 'kotakGambar', o);
    muat(['kotak-sentuh', 'kotak-tekan']);
    lapis('l-kotakGambar__bingkai', akar);
    gbr('kotak-riak', 'l-kotakGambar__riak', akar);
    gbr('kotak-ikon', 'l-kotakGambar__ikon', akar);
    const foto = lapis('l-kotakGambar__foto', akar);
    const gambar = el('img', '', foto, { alt: '', draggable: 'false' });
    gbr('kotak-karang', 'l-kotakGambar__karang', akar);
    gbr('kotak-lengan', 'l-kotakGambar__lengan', akar);
    const label = el('span', 'l-kotakGambar__label', akar);
    el('span', 'l-kotakGambar__teks', label).textContent = o.teks || '';
    if (o.ket) el('span', 'l-kotakGambar__ket', label).textContent = o.ket;
    lapis('l-kotakGambar__fokus', akar);

    let sumber = null;
    function atur(v) {
      sumber = (v && v.gambar) || null;
      if (sumber) gambar.src = sumber; else gambar.removeAttribute('src');
      akar.classList.toggle('is-isi', !!sumber);
      if (sumber) gerak(foto, [{ opacity: 0, scale: '.9' }, { opacity: 1, scale: '1.03', offset: .7 }, { opacity: 1, scale: '1' }], { duration: 360 });
      if (o.ubah) o.ubah(sumber);
    }
    akar.addEventListener('click', () => {
      gelembung(akar, akar.clientWidth * .72, akar.clientHeight * .5, 11);
      if (o.klik) o.klik();
    });
    let dalam = 0;
    const adaBerkas = e => !mati && e.dataTransfer && Array.from(e.dataTransfer.types).includes('Files');
    const usai = () => { dalam = 0; akar.classList.remove('is-seret'); };
    akar.addEventListener('dragenter', e => { if (!adaBerkas(e)) return; e.preventDefault(); dalam++; akar.classList.add('is-seret'); });
    akar.addEventListener('dragover', e => { if (adaBerkas(e)) e.preventDefault(); });
    akar.addEventListener('dragleave', e => { if (adaBerkas(e) && --dalam <= 0) usai(); });
    akar.addEventListener('drop', e => {
      if (!adaBerkas(e)) return;
      e.preventDefault(); usai();
      gerak(akar, [{ scale: '1' }, { scale: '1.02 .97', offset: .3 }, { scale: '.995 1.01', offset: .65 }, { scale: '1' }], { duration: 320 });
      [.3, .5, .7].forEach((t, i) => gelembung(akar, akar.clientWidth * t, akar.clientHeight * .6, 8 + i * 2, i * 80));
      if (o.seret) o.seret(e.dataTransfer.files);
    });
    return { el: akar, nilai: () => sumber, atur };
  };

  /* ================= jalur, pemisah, lencana ================= */
  L.jalur = (wadah, o = {}) => {
    const akar = el('div', 'l-jalur', wadah);
    bekukan(akar, 'jalur', o);
    lapis('l-jalur__pelat', akar);
    const teksEl = el('span', 'l-jalur__teks', akar);
    let penuh = o.teks || '';
    function potong() {
      if (!akar.isConnected || !teksEl.clientWidth) return;
      const muatkah = () => teksEl.scrollWidth <= teksEl.clientWidth;
      teksEl.textContent = penuh;
      if (muatkah()) return;
      let a = 1, b = penuh.length;
      while (a < b) {
        const t = (a + b) >> 1;
        teksEl.textContent = '…' + penuh.slice(t);
        if (muatkah()) b = t; else a = t + 1;
      }
      teksEl.textContent = '…' + penuh.slice(a);
    }
    function atur(v) { penuh = String(v ?? ''); akar.title = penuh; teksEl.textContent = penuh; potong(); }
    atur(penuh);
    new ResizeObserver(potong).observe(akar);
    if (document.fonts) document.fonts.ready.then(potong);
    return { el: akar, nilai: () => penuh, atur };
  };
  L.pemisah = (wadah, o = {}) => {
    const akar = el('div', 'l-pemisah', wadah, { role: 'separator' });
    bekukan(akar, 'pemisah', o);
    return { el: akar, nilai: () => 0, atur: () => {} };
  };
  L.lencana = (wadah, o = {}) => {
    const akar = el('span', 'l-lencana', wadah);
    bekukan(akar, 'lencana', o);
    lapis('l-lencana__badan', akar);
    const t = el('span', 'l-lencana__teks', akar);
    t.textContent = o.teks || '';
    return { el: akar, nilai: () => t.textContent, atur: v => { t.textContent = v; } };
  };

  /* ================= pesan: kartu + botol / panji ================= */
  L.pesan = (wadah, o = {}) => {
    const akar = el('div', 'l-pesan', wadah);
    bekukan(akar, 'pesan', o);
    lapis('l-pesan__kartu', akar);
    const botol = gbr('pesan-botol', 'l-pesan__botol', akar);
    const t = el('p', 'l-pesan__teks', akar);
    let masalah = false;
    function atur(v) {
      if (typeof v === 'string') v = { teks: v };
      v = v || {};
      if (v.masalah !== undefined) masalah = !!v.masalah;
      if (v.jenis) masalah = v.jenis === 'masalah';
      if (v.teks != null) t.textContent = v.teks;
      botol.src = A + (masalah ? 'pesan-panji' : 'pesan-botol') + '.svg';
      akar.classList.toggle('l-pesan--masalah', masalah);
      akar.setAttribute('role', masalah ? 'alert' : 'status');
      if (!o.kondisi) gerak(akar, [{ translate: '0 10px', opacity: 0 }, { translate: '0 -2px', opacity: 1, offset: .7 }, { translate: '0 0', opacity: 1 }], { duration: 460, easing: 'ease-out' });
    }
    atur({ teks: o.teks || '', masalah: !!o.masalah, jenis: o.jenis });
    return { el: akar, nilai: () => ({ teks: t.textContent, masalah }), atur };
  };

  /* ================= progres: tabung air + titik pendar ================= */
  const TITIK = 8;
  L.progres = (wadah, o = {}) => {
    const akar = el('div', 'l-progres', wadah, { role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-label': o.teks || 'Kemajuan' });
    const tabung = el('div', 'l-progres__tabung', akar, { 'aria-hidden': 'true' });
    lapis('l-progres__kaca', tabung);
    const air = lapis('l-progres__air', tabung);
    const muka = gbr('progres-muka', 'l-progres__muka', tabung);
    muka.dataset.tari = 'geser 1.5 1.4 0';
    const titik = Array.from({ length: TITIK }, (_, i) => {
      const n = gbr('progres-titik-mati', 'l-progres__titik', tabung);
      n.dataset.tari = `pudar .35 2.4 ${(i / TITIK).toFixed(2)}`;
      n.style.left = `calc(${((i + .5) / TITIK * 100).toFixed(2)}% - ${(7 + (i + .5) / TITIK * 20 - 10).toFixed(2)}px)`;
      return n;
    });
    const sisir = gbr('progres-sisir', 'l-progres__sisir', tabung);
    const baris = el('div', 'l-progres__baris', akar);
    const teks = el('span', 'l-progres__teks', baris);
    const angka = el('b', 'l-progres__angka', baris);
    bekukan(akar, 'progres', o);
    const mati = kondisiMati(o);
    let v = null;
    function atur(baru) {
      if (baru && typeof baru === 'object') { if (baru.teks != null) teks.textContent = baru.teks; baru = baru.nilai; }
      if (baru === undefined || baru === null) return;
      const lalu = v;
      v = jepit(+baru || 0, 0, 1);
      const p = Math.round(v * 100);
      // lebar air linear terhadap nilai: 18 px (bulatan) + v * sisa ruang dalam
      air.style.width = `calc((100% - 26px) * ${v} + 18px)`;
      air.style.opacity = v > 0 ? 1 : 0;
      muka.style.left = `calc((100% - 26px) * ${v} + 12px)`;
      muka.style.opacity = v > 0 && v < 1 ? 1 : 0;
      titik.forEach((n, i) => { n.src = A + ((i + .5) / TITIK <= v && !mati ? 'progres-titik' : 'progres-titik-mati') + '.svg'; });
      akar.classList.toggle('is-jalan', v > 0 && v < 1 && !mati);
      akar.classList.toggle('is-penuh', v >= 1);
      angka.textContent = p + '%';
      akar.setAttribute('aria-valuenow', p);
      // selesai: ubur-ubur sisir menyala terang sekali
      if (v >= 1 && lalu !== null && lalu < 1) {
        gerak(sisir, [{ scale: '.4', opacity: 0 }, { scale: '1.35', opacity: 1, offset: .35 }, { scale: '.95', opacity: 1, offset: .65 }, { scale: '1', opacity: 1 }], { duration: 900 });
      }
    }
    teks.textContent = o.teks || '';
    atur(o.nilai || 0);
    return { el: akar, nilai: () => v, atur };
  };

  /* ================= latar ================= */
  const SUASANA = ['santai', 'kerja', 'selesai', 'masalah', 'sepi'];
  // [aset, lebar, tinggi, {jangkar}, {atribut}, kelas]
  function susunanLatar() {
    const D = [];
    const t = (aset, w, h, pos, data, kelas) => D.push({ aset, w, h, pos, data: data || {}, kelas: kelas || '' });
    t('l-air', null, null, { left: 0, top: 0 }, {}, 'penuh');
    t('l-sinar', 640, 560, { right: 0, top: 0 }, { para: 2, gerak: 'geser 9 13 0; pudar .35 9 0' });
    t('l-jauh', 640, 112, { right: 0, top: 0 }, { para: 2 });
    t('l-tebing-jauh', null, 240, { left: -12, bottom: -2 }, { para: 2 }, 'lebar');
    t('l-tebing-dekat', null, 240, { left: -12, bottom: -8 }, { para: 5 }, 'lebar');
    // kelp: tepi kiri, dua celah antar panel, tepi kanan
    for (const [a, h, pos, fase] of [['l-kelp-1', 330, { left: 216 }, 0], ['l-kelp-3', 190, { left: 238 }, .35], ['l-kelp-2', 250, { left: 492 }, .6],
      ['l-kelp-3', 190, { right: 343 }, .15], ['l-kelp-2', 250, { right: 14 }, .5], ['l-kelp-1', 330, { right: -17 }, .8]]) {
      t(a, 54, h, { ...pos, bottom: -6 }, { para: 7, gerak: `ayun 2.6 7.5 ${fase}` }, 'kelp');
    }
    t('l-dasar', null, 70, { left: -12, bottom: -4 }, { para: 5 }, 'lebar');
    t('l-karang-ki', 170, 130, { left: 206, bottom: -20 }, { para: 10 });
    t('l-karang-ka', 170, 130, { right: -26, bottom: -20 }, { para: 10 });
    t('l-plankton-a', 300, 200, { right: 0, top: 0 }, { para: 10, gerak: 'ngapung 7 11 0; pudar .5 5 0' }, 'plankton');
    t('l-plankton-b', 300, 200, { right: 290, top: 210 }, { para: 7, gerak: 'ngapung 9 14 .3; pudar .5 7 .4' }, 'plankton');
    t('l-plankton-b', 300, 200, { left: 230, bottom: -10 }, { para: 7, gerak: 'ngapung 6 12 .7; pudar .5 6 .1' }, 'plankton');

    // kawanan ikan: [right, top, lebar, jauh]
    [[466, 40, 34, 0], [498, 24, 28, 0], [502, 56, 30, 0], [532, 39, 24, 0], [435, 24, 22, 1], [448, 62, 24, 0], [535, 66, 18, 1], [409, 43, 19, 1], [470, 10, 17, 1]]
      .forEach(([r, y, w, jauh], i) => t(jauh ? 'l-ikan-jauh' : 'l-ikan', w, Math.round(w * 18 / 34), { right: r, top: y }, { lirik: 14, para: 5 }, `ikan ikan${i}`));

    // tonjolan batu + gurita
    t('l-batu', 260, 66, { right: 0, top: 46 }, { para: 4 });
    const G = { right: 70, top: 9 };
    t('l-gurita-belakang', 120, 84, G, { para: 4, gerak: 'ngapung .8 5 0' }, 'gurita');
    t('l-gurita-lengan-ki', 120, 84, G, { para: 4, gerak: 'ayun 5 6.5 0; ngapung .8 5 0' }, 'gurita lki');
    t('l-gurita-lengan-ka', 120, 84, G, { para: 4, gerak: 'ayun 4 5.5 .4; ngapung .8 5 0' }, 'gurita lka');
    t('l-gurita-badan', 120, 84, G, { para: 4, lirik: 2, gerak: 'ngapung 1.4 5 0' }, 'gurita');
    t('l-gurita-mata', 120, 84, G, { para: 4, lirik: 3, gerak: 'ngapung 1.4 5 0' }, 'gurita mata-biasa');
    t('l-gurita-cemas', 120, 84, G, { para: 4, lirik: 3, gerak: 'ngapung 1.4 5 0' }, 'gurita mata-cemas');
    t('l-gurita-senang', 120, 84, G, { para: 4, lirik: 2, gerak: 'ngapung 1.4 5 0' }, 'gurita mata-senang');
    t('l-gurita-tidur', 120, 84, G, { para: 4, lirik: 2, gerak: 'ngapung 1.4 5 0' }, 'gurita mata-tidur');
    t('l-gurita-kedip', 120, 84, G, { para: 4, lirik: 2, kedip: 5.3 }, 'gurita kelopak');

    // ubur-ubur lentera
    const U = { right: 262, top: 2 }, u = (g, lain) => ({ para: 7, gerak: g, ...lain });
    t('l-ubur-halo', 130, 130, { right: 237, top: -33 }, u('ngapung 5 6 0; pudar .3 3 0'), 'ubur halo');
    t('l-ubur-tentakel-b', 80, 108, U, u('ngapung 5 6 .93; ayun 4 4.5 .2'), 'ubur ekor');
    t('l-ubur-lengan', 80, 108, U, u('ngapung 5 6 .96; ayun 3 5 .5'), 'ubur ekor');
    t('l-ubur-tentakel-a', 80, 108, U, u('ngapung 5 6 .94; ayun 3.5 5.5 .7'), 'ubur ekor');
    t('l-ubur-lentera', 80, 108, U, u('ngapung 5 6 0; pudar .2 3 0'), 'ubur lentera');
    t('l-ubur-lonceng', 80, 108, U, u('ngapung 5 6 0; denyut .035 3 0'), 'ubur lonceng');

    t('l-zzz', 14, 14, { right: 74, top: 16 }, { gerak: 'ngapung 3 3 0; pudar .8 3 0' }, 'zzz z1');
    t('l-zzz', 10, 10, { right: 64, top: 5 }, { gerak: 'ngapung 3 3 .3; pudar .8 3 .3' }, 'zzz z2');
    t('l-redup', null, null, { left: 0, top: 0 }, {}, 'penuh redup');
    return D;
  }

  L.latar = (wadah, o = {}) => {
    const akar = el('div', 'l-latar', wadah, { 'aria-hidden': 'true' });
    const semua = susunanLatar().map(d => {
      const n = gbr(d.aset, d.kelas.split(' ').filter(Boolean).map(k => 'l-latar__' + k).join(' '), akar);
      for (const k in d.pos) n.style[k] = d.pos[k] + 'px';
      if (d.w) n.style.width = d.w + 'px';
      if (d.h) n.style.height = d.h + 'px';
      for (const k in d.data) n.dataset[k] = d.data[k];
      n._kelas = d.kelas; n._gerak = d.data.gerak;
      return n;
    });
    const lama = o.sepiSetelah ?? 60;
    let mode = '', sebelum = 'santai', otomatis = false, usai = 0, terakhir = performance.now();

    function terapkan(nama) {
      mode = nama;
      akar.dataset.suasana = nama;
      semua.forEach(n => {
        const k = n._kelas;
        let g = n._gerak;
        if (/\bikan\b/.test(k)) {
          const i = +k.match(/ikan(\d)/)[1];
          if (nama === 'selesai') g = `geser 4 2.6 ${(i / 9).toFixed(2)}; ngapung 4 2.6 ${(i / 9 + .25).toFixed(2)}`;
          else {
            const p = nama === 'kerja' ? 3.4 : nama === 'sepi' ? 11 : 6.5;
            g = `ngapung ${2 + i % 3} ${(p * .7 + i % 4 * .2).toFixed(1)} ${(i * .17 % 1).toFixed(2)}; geser ${nama === 'sepi' ? 3 : 9} ${p} ${(i * .05).toFixed(2)}`;
          }
        } else if (/\bubur\b/.test(k) && g && (nama === 'kerja' || nama === 'sepi')) {
          const f = nama === 'kerja' ? .5 : 1.8;                 // periode dipercepat atau dilambatkan
          g = g.replace(/(\S+) (\S+) (\S+) (\S+)/g, (_, j, b, p, fs) => `${j} ${b} ${+(p * f).toFixed(2)} ${fs}`);
        } else if (nama === 'sepi' && /\bgurita\b/.test(k) && /ayun/.test(g || '')) g = 'ngapung .8 5 0';
        // opasitas dasar per suasana (dipakai juga oleh `pudar`)
        const alfa = /\bhalo\b/.test(k) ? (nama === 'masalah' ? .2 : nama === 'sepi' ? .55 : 1)
          : /\blentera\b/.test(k) ? (nama === 'masalah' ? .45 : 1)
            : /\bplankton\b/.test(k) ? (nama === 'sepi' ? 1 : .7) : null;
        const gantiAlfa = alfa !== null && n.dataset.alfa !== String(alfa);
        if (gantiAlfa) { n.dataset.alfa = alfa; n.style.opacity = alfa; }
        if (g !== undefined && g !== n.dataset.gerak) n.dataset.gerak = g;
        const tanda = (n.dataset.gerak || '') + '|' + (n.dataset.alfa || '') + '|' + (n.dataset.kedip || '');
        if (tanda !== n._tanda) { n._tanda = tanda; animasi(n); }
      });
    }
    function atur(nama) {
      if (!SUASANA.includes(nama)) return mode;
      if (nama === 'selesai' && mode !== 'selesai') {
        sebelum = mode === 'masalah' ? 'masalah' : 'santai';
        const W = akar.clientWidth;
        for (let i = 0; i < 9; i++) gelembung(akar, W - 330 + Math.random() * 90, 60 + Math.random() * 30, 6 + Math.random() * 9, i * 90);
      }
      clearTimeout(usai);
      otomatis = false; terakhir = performance.now();
      terapkan(nama);
      if (nama === 'selesai' && !(o.beku || beku())) usai = setTimeout(() => { if (mode === 'selesai') terapkan(sebelum); }, 2800);
      return mode;
    }

    // paralaks dan lirikan: `transform`, terpisah dari translate/rotate/scale milik data-gerak.
    // para: ikut posisi kursor di jendela. lirik: ke arah kursor dilihat dari pusat elemen, penuh pada jarak 160 px.
    const peka = semua.filter(n => n.dataset.para || n.dataset.lirik);
    peka.forEach(n => { n._s = [0, 0]; });
    let px = -1, py = 0, raf = 0;
    const geser = () => {
      const R = akar.getBoundingClientRect();
      const nx = jepit(px / innerWidth * 2 - 1, -1, 1), ny = jepit(py / innerHeight * 2 - 1, -1, 1);
      let sisa = 0;
      for (const n of peka) {
        const p = +n.dataset.para || 0, li = +n.dataset.lirik || 0;
        let tx = -nx * p, ty = -ny * p * .5;
        if (li) {
          const dx = px - (R.left + n.offsetLeft + n.offsetWidth / 2), dy = py - (R.top + n.offsetTop + n.offsetHeight / 2);
          const j = Math.hypot(dx, dy) || 1, k = li * Math.min(1, j / 160) / j;
          tx += dx * k; ty += dy * k * .6;
        }
        const s = n._s;
        s[0] += (tx - s[0]) * .09; s[1] += (ty - s[1]) * .09;
        sisa = Math.max(sisa, Math.abs(tx - s[0]), Math.abs(ty - s[1]));
        n.style.transform = `translate(${s[0].toFixed(2)}px,${s[1].toFixed(2)}px)`;
      }
      raf = sisa > .05 ? requestAnimationFrame(geser) : 0;
    };
    const sibuk = () => { terakhir = performance.now(); if (mode === 'sepi' && otomatis) { otomatis = false; terapkan('santai'); } };
    const kursor = e => {
      if (diam()) return;
      sibuk();
      px = e.clientX; py = e.clientY;
      if (!raf) raf = requestAnimationFrame(geser);
    };
    addEventListener('pointermove', kursor, { passive: true });
    addEventListener('pointerdown', sibuk, { passive: true });
    addEventListener('keydown', sibuk, true);
    const jam = setInterval(() => {
      if (mode === 'santai' && !diam() && performance.now() - terakhir > lama * 1000) { otomatis = true; terapkan('sepi'); }
    }, 1000);

    terapkan((o.beku && o.beku.suasana) || o.suasana || 'santai');
    return {
      el: akar,
      suasana: atur,
      info: () => ({ suasana: mode }),
      henti() {
        clearTimeout(usai); clearInterval(jam); cancelAnimationFrame(raf);
        removeEventListener('pointermove', kursor); removeEventListener('pointerdown', sibuk); removeEventListener('keydown', sibuk, true);
        akar.remove();
      },
    };
  };
})();

// Grup B tema "Gelap Gulita" (jaga malam di rumah tua): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.
// Skrip biasa (dibuka lewat file://). Rupa dari aset/b-*.svg (alat/gelap/gen_b.py); JS hanya menata dan menggerakkan.
window.Gelap = window.Gelap || {};
(function () {
  'use strict';
  const P = window.Gelap;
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
  const gbr = (nama, kelas, induk, attr) =>
    el('img', kelas, induk, { src: A + nama + '.svg', alt: '', draggable: 'false', 'aria-hidden': 'true', ...attr });
  const lapis = (kelas, induk, attr) => el('span', kelas, induk, { 'aria-hidden': 'true', ...attr });
  const muat = daftar => daftar.forEach(n => { new Image().src = A + n + '.svg'; });
  const gerak = (n, kunci, opsi) => (diam() || !n.animate) ? null : n.animate(kunci, opsi);
  const bekukan = (n, nama, o) => {
    if (o.kondisi) n.classList.add('g-' + nama + '--' + o.kondisi);
    if (o.mati) n.classList.add('g-' + nama + '--mati');
  };

  // satu pendengar kursor untuk semua
  const ikutKursor = new Set();
  const kursor = { x: 0, y: 0 };
  let rafKursor = 0;
  addEventListener('pointermove', e => {
    kursor.x = e.clientX; kursor.y = e.clientY;
    if (rafKursor || !ikutKursor.size) return;
    rafKursor = requestAnimationFrame(() => { rafKursor = 0; ikutKursor.forEach(f => f()); });
  }, { passive: true });

  /* ================= gerak hidup lewat atribut (dibaca juga oleh Ivy) ================= */
  // data-gerak="jenis besar periode fase"; data-kedip="4.3" (tampak sekejap) / "-4.3" (hilang sekejap)
  function hidupkan(n, sibukKerja) {
    n.getAnimations().forEach(a => { if (a.id === 'hidup') a.cancel(); });
    if (diam() || !n.animate) return;
    const jalan = (k, o) => { n.animate(k, o).id = 'hidup'; };
    // lapisan yang disembunyikan suasana tidak boleh dimunculkan lagi oleh animasi opasitas
    const tampak = getComputedStyle(n).opacity !== '0';
    const kedip = +n.dataset.kedip;
    if (kedip && tampak) {
      const t = Math.abs(kedip) * 1000, q = 1 - 140 / t, a = kedip > 0 ? 0 : 1;
      jalan([{ opacity: a, offset: 0 }, { opacity: a, offset: q }, { opacity: 1 - a, offset: q }, { opacity: 1 - a, offset: 1 }], { duration: t, iterations: Infinity });
    }
    // rumus sama dengan Ivy (src/kulit.rs): sinus di sekitar posisi diam, fase dalam pecahan periode
    for (const bagian of [n.dataset.gerak, sibukKerja ? n.dataset.tari : ''].filter(Boolean).join(';').split(';')) {
      const [jenis, besar, periode, fase] = bagian.trim().split(/\s+/);
      if (!jenis || (jenis === 'pudar' && !tampak)) continue;
      const b = +besar;
      const kunci = Array.from({ length: 13 }, (_, i) => {
        const s = Math.sin(i / 12 * 2 * Math.PI);
        if (jenis === 'ngapung') return { translate: `0px ${(b * s).toFixed(2)}px` };
        if (jenis === 'geser') return { translate: `${(b * s).toFixed(2)}px 0px` };
        if (jenis === 'ayun') return { rotate: `${(b * s).toFixed(2)}deg` };
        if (jenis === 'denyut') return { scale: (1 + b * s).toFixed(4) };
        if (jenis === 'pudar') return { opacity: 1 - b * (.5 + .5 * s) };
        return { translate: `${(b * i / 12).toFixed(2)}px 0px` }; // lewat
      });
      jalan(kunci, { duration: +periode * 1000, iterations: Infinity, delay: -(+fase || 0) * periode * 1000 });
    }
  }

  /* ================= latar: lorong rumah tua ================= */
  const SUASANA = ['santai', 'kerja', 'selesai', 'masalah', 'sepi'];
  P.latar = (wadah, o = {}) => {
    const akar = el('div', 'g-latar', wadah, { 'aria-hidden': 'true' });
    if (diam()) akar.classList.add('g-latar--diam');
    el('div', 'g-latar__dinding', akar);
    el('div', 'g-latar__rel', akar);
    el('div', 'g-latar__lambri', akar);
    el('div', 'g-latar__lantai', akar);
    gbr('latar-bekas', 'g-latar__bekas', akar);
    gbr('latar-kursi', 'g-latar__kursi', akar);

    const kotak = (kelas, attr) => el('div', 'g-latar__' + kelas, akar, attr);
    const gantungan = kotak('gantungan', { 'data-para': '2' });
    gbr('latar-pigura', 'g-latar__pigura', gantungan);

    const cahaya1 = gbr('latar-cahaya', 'g-latar__cahaya g-latar__cahaya--a', akar, { 'data-gerak': 'denyut 0.015 3.1 0' });
    const cahaya2 = gbr('latar-cahaya', 'g-latar__cahaya g-latar__cahaya--b', akar, { 'data-gerak': 'denyut 0.015 2.7 0.4' });

    const potret = kotak('potret', { 'data-para': '2' });
    gbr('latar-potret', 'g-latar__bingkai', potret);
    gbr('latar-badan', 'g-latar__samping', potret);
    gbr('latar-kepala', 'g-latar__samping g-latar__kepala', potret, { 'data-lirik': '1.2' });
    gbr('latar-depan', 'g-latar__depan', potret);
    gbr('latar-kaca', 'g-latar__kaca', potret);

    const pintu = kotak('pintu', { 'data-para': '2' });
    gbr('latar-pintu-rapat', 'g-latar__daun g-latar__daun--rapat', pintu);
    gbr('latar-pintu-terang', 'g-latar__daun g-latar__daun--terang', pintu);
    gbr('latar-pintu-lebar', 'g-latar__daun g-latar__daun--lebar', pintu);
    const mantel = gbr('latar-mantel', 'g-latar__mantel', pintu);
    gbr('latar-kusen', 'g-latar__kusen', pintu);

    const jam = kotak('jam', { 'data-para': '2' });
    gbr('latar-jam', 'g-latar__jambadan', jam);
    gbr('latar-bandul', 'g-latar__bandul', jam, { 'data-gerak': 'ayun 9 2.4 0' });

    el('div', 'g-latar__redup', akar);
    el('div', 'g-latar__hangat', akar);

    const jendela = kotak('jendela', { 'data-para': '2' });
    gbr('latar-jendela', 'g-latar__jendelabadan', jendela);

    const lilin = (kelas, fase) => {
      const n = kotak('lilin g-latar__lilin--' + kelas, { 'data-para': '3' });
      gbr('latar-lilin', 'g-latar__batang', n);
      const nyala = lapis('g-latar__nyala', n);
      const api = lapis('g-latar__api', nyala, { 'data-gerak': `denyut 0.06 1.9 ${fase};ayun 2.5 3.7 ${fase}` });
      gbr('latar-halo', 'g-latar__halo', api);
      gbr('latar-api', 'g-latar__lidah', api);
      gbr('latar-asap', 'g-latar__asap', n, { 'data-gerak': 'ngapung 3 6 0;pudar 0.45 6 0.25' });
      return n;
    };
    lilin('a', 0); lilin('b', .37);
    const ngengat = kotak('ngengat', { 'data-tari': 'geser 6 5 0;ngapung 4 5 1' });
    gbr('latar-ngengat', 'g-latar__sayap', ngengat);

    const lama = o.sepiSetelah ?? 60;
    let mode = o.suasana || (o.beku && o.beku.suasana) || 'santai', sebelum = 'santai', otomatis = false;
    let gerakAkhir = performance.now(), usai = 0;
    const paralaks = [...akar.querySelectorAll('[data-para]')];
    const lirik = [...akar.querySelectorAll('[data-lirik]')];
    const bergerak = [...akar.querySelectorAll('[data-gerak],[data-tari]')];

    function pasang() {
      akar.dataset.suasana = mode;
      bergerak.forEach(n => hidupkan(n, mode === 'kerja'));
    }
    function atur(nama) {
      if (!SUASANA.includes(nama)) return mode;
      if (nama === 'selesai' && mode !== 'selesai') sebelum = mode === 'masalah' ? 'masalah' : 'santai';
      const beda = nama !== mode;
      mode = nama; otomatis = false; gerakAkhir = performance.now();
      clearTimeout(usai);
      if (nama === 'selesai' && !beku()) usai = setTimeout(() => { if (mode === 'selesai') { mode = sebelum; pasang(); } }, 2800);
      if (beda) {
        pasang();
        // mantel bergoyang sekali, lalu diam
        if (nama === 'masalah') gerak(mantel, [{ rotate: '0deg' }, { rotate: '3deg', offset: .25 }, { rotate: '-2deg', offset: .55 }, { rotate: '1deg', offset: .8 }, { rotate: '0deg' }], { duration: 2600, easing: 'ease-in-out' });
      }
      return mode;
    }
    const detak = setInterval(() => {
      if (!document.hidden && !diam() && mode === 'santai' && performance.now() - gerakAkhir > lama * 1000) { mode = 'sepi'; otomatis = true; pasang(); }
    }, 1000);
    const sibuk = () => {
      gerakAkhir = performance.now();
      if (mode === 'sepi' && otomatis) { mode = 'santai'; otomatis = false; pasang(); }
    };
    const gerakKursor = () => {
      if (diam()) return;
      sibuk();
      const dx = jepit(kursor.x / innerWidth * 2 - 1, -1, 1), dy = jepit(kursor.y / innerHeight * 2 - 1, -1, 1);
      paralaks.forEach(n => { const p = +n.dataset.para; n.style.transform = `translate(${(-dx * p).toFixed(1)}px,${(-dy * p * .5).toFixed(1)}px)`; });
      lirik.forEach(n => {
        const r = n.getBoundingClientRect(), b = +n.dataset.lirik;
        const x = jepit((kursor.x - r.left - r.width / 2) / 160, -1, 1) * b, y = jepit((kursor.y - r.top - r.height / 2) / 160, -1, 1) * b * .6;
        n.style.transform = `translate(${x.toFixed(1)}px,${y.toFixed(1)}px)`;
      });
    };
    ikutKursor.add(gerakKursor);
    addEventListener('keydown', sibuk, true);
    addEventListener('pointerdown', sibuk, { passive: true });
    pasang();

    return {
      el: akar,
      suasana: atur,
      info: () => ({ suasana: mode }),
      henti() {
        clearInterval(detak); clearTimeout(usai);
        ikutKursor.delete(gerakKursor);
        removeEventListener('keydown', sibuk, true); removeEventListener('pointerdown', sibuk);
        akar.remove();
      },
    };
  };

  /* ================= panel: kayu anggur berlis kuningan ================= */
  P.panel = (wadah, o = {}) => {
    const rupa = o.rupa === 'layar' ? 'layar' : 'biasa';
    const akar = el('section', 'g-panel g-panel--' + rupa, wadah);
    const badan = lapis('g-panel__badan', akar);
    lapis('g-panel__takik g-panel__takik--kiri', akar);
    lapis('g-panel__takik g-panel__takik--kanan', akar);
    const kepala = el('header', 'g-panel__kepala', akar);
    const judul = el('h2', 'g-panel__judul', kepala);
    judul.textContent = o.judul || '';
    lapis('g-panel__rader', kepala);
    const isi = el('div', 'g-panel__isi', akar);
    bekukan(akar, 'panel', o);
    if (!o.kondisi) gerak(badan, [{ scale: '1 .94', opacity: .4 }, { scale: '1 1', opacity: 1 }], { duration: 280, easing: 'cubic-bezier(.3,1.3,.5,1)' });
    return { el: akar, isi, nilai: () => judul.textContent, atur: v => { judul.textContent = v ?? ''; } };
  };

  /* ================= menu kiri: lemari kayu gelap ================= */
  const IKON = ['beranda', 'antrian', 'pola', 'mockup', 'po', 'vector', 'upscale', 'konversi', 'toko', 'tampilan', 'lapor', 'tentang'];

  P.menuKiri = (wadah, o = {}) => {
    muat(['menu-tombol-aktif', 'menu-tombol-sentuh', 'menu-tombol-tekan', 'menu-ciut-sentuh', 'menu-ciut-tekan']);
    const daftar = o.daftar || [];
    let aktif = o.aktif || (daftar[0] && daftar[0].id);
    let ciut = false;
    const akar = el('nav', 'g-menuKiri', wadah, { 'aria-label': 'Menu utama' });
    const alas = lapis('g-menuKiri__alas', akar);
    lapis('g-menuKiri__kayu', alas);
    lapis('g-menuKiri__tepi', alas);
    lapis('g-menuKiri__garis g-menuKiri__garis--bawah', alas);

    const atas = el('header', 'g-menuKiri__atas', akar);
    const logo = el('div', 'g-menuKiri__logo', atas);
    el('span', '', logo).textContent = 'IVY';
    lapis('g-menuKiri__titik', logo);
    const tombolCiut = el('button', 'g-menuKiri__ciut', atas, { type: 'button' });
    lapis('g-menuKiri__tutupciut', tombolCiut);
    lapis('g-menuKiri__fokus', tombolCiut);
    el('div', 'g-menuKiri__sub', atas).textContent = 'Asisten tim marketing';
    el('div', 'g-menuKiri__labeltoko', atas).textContent = 'TOKO AKTIF';
    const tempatToko = el('div', 'g-menuKiri__toko', atas);
    const toko = o.toko || ['LOOKCOOL'];
    const tokoAktif = typeof o.tokoAktif === 'number' ? toko[o.tokoAktif] : (o.tokoAktif || toko[0]);
    const gantiToko = v => { if (o.ubahToko) o.ubahToko(v); };
    let pilihToko;
    if (P.pilihanTurun) {
      pilihToko = P.pilihanTurun(tempatToko, { daftar: toko, aktif: tokoAktif, label: 'Toko aktif', ubah: gantiToko });
    } else {
      const s = el('select', 'g-menuKiri__pilih', tempatToko, { 'aria-label': 'Toko aktif' });
      toko.forEach(t => { el('option', '', s).textContent = t; });
      s.value = tokoAktif;
      s.addEventListener('change', () => gantiToko(s.value));
      pilihToko = { el: s, nilai: () => s.value, atur: v => { s.value = v; } };
    }

    const gulung = el('div', 'g-menuKiri__gulung', akar);
    const pohon = el('div', 'g-menuKiri__pohon', gulung);
    const butir = [];
    let grup = null;
    daftar.forEach((d, i) => {
      if (d.grup !== grup) {
        grup = d.grup;
        const p = el('div', 'g-menuKiri__papan', pohon);
        el('span', '', p).textContent = grup;
        lapis('g-menuKiri__alur', p);
      }
      const b = el('button', 'g-menuKiri__butir', pohon, { type: 'button', 'data-id': d.id, 'aria-label': d.teks });
      lapis('g-menuKiri__tombol', b);
      const ikon = IKON.includes(d.ikon) ? d.ikon : IKON.includes(d.id) ? d.id : 'beranda';
      const ik = lapis('g-menuKiri__ikon', b);
      gbr('ikon-' + ikon + '-terang', 'g-terang', ik);
      gbr('ikon-' + ikon + '-gelap', 'g-gelap', ik);
      el('span', 'g-menuKiri__teks', b).textContent = d.teks;
      lapis('g-menuKiri__fokus', b);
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

    // penanda = lilin kecil yang pindah ke menu aktif
    const penanda = lapis('g-menuKiri__penanda', pohon);
    gbr('menu-tatakan', 'g-menuKiri__tatakan', penanda);
    const apiPenanda = lapis('g-menuKiri__api', penanda, { 'data-gerak': 'denyut 0.04 3 0' });
    gbr('menu-api', '', apiPenanda);
    hidupkan(apiPenanda);
    let y = null;
    function pindah(cabut) {
      const b = butir[daftar.findIndex(d => d.id === aktif)];
      if (!b || !b.offsetParent) return;
      const baru = b.offsetTop + b.offsetHeight / 2 - 18;
      if (baru === y) return;
      const lama = y;
      y = baru;
      penanda.style.transform = `translateY(${y}px)`;
      // lilin diangkat sedikit lalu diletakkan di butir baru
      if (cabut && lama !== null) gerak(penanda, [
        { transform: `translateY(${lama}px)`, translate: '0 0' },
        { transform: `translateY(${lama}px)`, translate: '0 -7px', offset: .2 },
        { transform: `translateY(${y}px)`, translate: '0 -7px', offset: .8 },
        { transform: `translateY(${y}px)`, translate: '0 0' }], { duration: 460, easing: 'ease-in-out' });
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
      y = null; pindah(false);
      if (dariPengguna && o.ubahCiut) o.ubahCiut(ciut);
    }
    tombolCiut.addEventListener('click', () => aturCiut(!ciut, true));
    const bawah = el('footer', 'g-menuKiri__bawah', akar);
    el('span', '', bawah).textContent = 'Versi ' + (o.versi || '1.3.2');

    pilih(aktif);
    aturCiut(o.ciut);
    // kondisi beku: menu `o.sasaranKondisi` (bawaan: menu pertama yang tidak aktif) dan tombol ciut
    bekukan(akar, 'menuKiri', o);
    if (['sentuh', 'tekan', 'fokus'].includes(o.kondisi)) {
      const b = butir.find((x, i) => daftar[i].id === (o.sasaranKondisi || (daftar.find(d => d.id !== aktif) || {}).id));
      if (b) b.classList.add('is-' + o.kondisi);
      tombolCiut.classList.add('is-' + o.kondisi);
    }
    if (o.mati) akar.classList.add('g-menuKiri--mati');
    if (o.mati || o.kondisi === 'mati') [tombolCiut, ...butir].forEach(x => { x.disabled = true; });
    if (window.ResizeObserver) new ResizeObserver(() => pindah(false)).observe(pohon);
    return { el: akar, nilai: () => aktif, atur: id => pilih(id), ciut: () => ciut, aturCiut: v => aturCiut(v), toko: pilihToko };
  };

  /* ================= kotakGambar: wadah potret beludru ================= */
  P.kotakGambar = (wadah, o = {}) => {
    const mati = !!(o.mati || o.kondisi === 'mati');
    const besar = !!o.besar;
    const akar = el('button', 'g-kotakGambar' + (besar ? ' g-kotakGambar--besar' : ''), wadah, { type: 'button' });
    akar.style.height = (o.tinggi || (besar ? 172 : 108)) + 'px';
    akar.disabled = mati;
    bekukan(akar, 'kotakGambar', o);
    muat(['simpai-sentuh', 'simpai-tekan']);
    const simpai = lapis('g-kotakGambar__simpai', akar);
    lapis('g-kotakGambar__anyam', simpai);
    lapis('g-kotakGambar__bingkai', akar);
    gbr('simpai-sekrup', 'g-kotakGambar__sekrup', akar);
    const badan = el('span', 'g-kotakGambar__badan', akar);
    gbr('kotak-ikon', 'g-kotakGambar__ikon', badan);
    el('span', 'g-kotakGambar__teks', badan).textContent = o.teks || '';
    if (o.ket) el('span', 'g-kotakGambar__ket', badan).textContent = o.ket;
    const gambar = el('img', 'g-kotakGambar__foto', akar, { alt: '', draggable: 'false' });
    const jarum = gbr('kotak-jarum', 'g-kotakGambar__jarum', akar);
    lapis('g-kotakGambar__fokus', akar);

    let sumber = null;
    function atur(v) {
      sumber = (v && v.gambar) || null;
      if (sumber) gambar.src = sumber; else gambar.removeAttribute('src');
      akar.classList.toggle('is-isi', !!sumber);
      if (sumber) gerak(gambar, [{ scale: '.86', opacity: 0 }, { scale: '1.03', opacity: 1, offset: .7 }, { scale: '1' }], { duration: 300 });
      if (o.ubah) o.ubah(sumber);
    }
    akar.addEventListener('click', () => { if (o.klik) o.klik(); });

    let dalam = 0;
    const adaBerkas = e => !mati && e.dataTransfer && Array.from(e.dataTransfer.types).includes('Files');
    const usai = () => { dalam = 0; akar.classList.remove('is-seret'); };
    akar.addEventListener('dragenter', e => { if (!adaBerkas(e)) return; e.preventDefault(); dalam++; akar.classList.add('is-seret'); });
    akar.addEventListener('dragover', e => { if (adaBerkas(e)) e.preventDefault(); });
    akar.addEventListener('dragleave', e => { if (adaBerkas(e) && --dalam <= 0) usai(); });
    akar.addEventListener('drop', e => {
      if (!adaBerkas(e)) return;
      e.preventDefault(); usai();
      gerak(jarum, [{ opacity: 0, scale: '.6' }, { opacity: 1, scale: '1', offset: .3 }, { opacity: 1, offset: .7 }, { opacity: 0 }], { duration: 900 });
      if (o.seret) o.seret(e.dataTransfer.files);
    });
    return { el: akar, nilai: () => sumber, atur };
  };

  /* ================= jalur: label arsip ================= */
  P.jalur = (wadah, o = {}) => {
    const akar = el('div', 'g-jalur', wadah);
    bekukan(akar, 'jalur', o);
    lapis('g-jalur__kain', akar);
    lapis('g-jalur__cetak', akar);
    const teksEl = el('span', 'g-jalur__teks', akar);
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

  /* ================= pemisah, lencana ================= */
  P.pemisah = (wadah, o = {}) => {
    const akar = el('div', 'g-pemisah', wadah, { role: 'separator' });
    bekukan(akar, 'pemisah', o);
    const titik = lapis('g-pemisah__titik', akar);
    gbr('pemisah-paku', 'g-pemisah__paku', akar);
    if (!o.kondisi) gerak(titik, [{ scale: '0 1' }, { scale: '1 1' }], { duration: 420, easing: 'ease-out' });
    return { el: akar, nilai: () => 0, atur: () => {} };
  };
  P.lencana = (wadah, o = {}) => {
    const akar = el('span', 'g-lencana', wadah);
    bekukan(akar, 'lencana', o);
    lapis('g-lencana__badan', akar);
    const t = el('span', 'g-lencana__teks', akar);
    t.textContent = o.teks || '';
    return { el: akar, nilai: () => t.textContent, atur: v => { t.textContent = v; } };
  };

  /* ================= pesan: amplop bersegel lilin ================= */
  P.pesan = (wadah, o = {}) => {
    const akar = el('div', 'g-pesan', wadah);
    bekukan(akar, 'pesan', o);
    lapis('g-pesan__kain', akar);
    lapis('g-pesan__gerigi', akar);
    gbr('pesan-kusut', 'g-pesan__kusut', akar);
    gbr('pesan-remah', 'g-pesan__pendedel', akar);
    const t = el('p', 'g-pesan__teks', akar);
    const pentul = gbr('pesan-segel', 'g-pesan__pentul', akar);
    let jenis = o.jenis === 'masalah' || o.masalah ? 'masalah' : 'biasa';
    function atur(v) {
      if (typeof v === 'string') v = { teks: v };
      v = v || {};
      if (v.jenis) jenis = v.jenis === 'masalah' ? 'masalah' : 'biasa';
      if (v.teks != null) t.textContent = v.teks;
      const m = jenis === 'masalah';
      akar.classList.toggle('g-pesan--masalah', m);
      akar.setAttribute('role', m ? 'alert' : 'status');
      gerak(akar, [{ translate: '0 -8px', opacity: 0 }, { translate: '0 0', opacity: 1 }], { duration: 260, easing: 'ease-in' });
      gerak(pentul, [{ translate: '10px -14px', opacity: 0, offset: 0 }, { translate: '10px -14px', opacity: 0, offset: .5 }, { translate: '0 0', opacity: 1 }], { duration: 480 });
    }
    atur({ teks: o.teks || '', jenis });
    return { el: akar, nilai: () => ({ teks: t.textContent, jenis }), atur };
  };

  /* ================= progres: deret lilin ================= */
  const LILIN = 4;
  P.progres = (wadah, o = {}) => {
    const akar = el('div', 'g-progres', wadah, { role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-label': o.teks || 'Kemajuan' });
    const panggung = el('div', 'g-progres__panggung', akar);
    gbr('progres-papan', 'g-progres__papan', panggung);
    const lilin = Array.from({ length: LILIN }, (_, i) => {
      const n = el('div', 'g-progres__lilin g-progres__lilin--' + (i + 1), panggung);
      const halo = gbr('progres-halo', 'g-progres__halo', n);
      gbr('progres-batang-' + (i + 1), 'g-progres__batang', n);
      const nyala = lapis('g-progres__nyala', n);
      const api = lapis('g-progres__api', nyala, { 'data-gerak': `denyut 0.05 2.3 ${(i * .27).toFixed(2)}` });
      gbr('latar-api', '', api);
      hidupkan(api);
      return { halo, nyala };
    });
    const persen = el('b', 'g-progres__angka', panggung);
    bekukan(akar, 'progres', o);
    const teks = el('div', 'g-progres__teks', akar);

    let v = null;
    function atur(baru) {
      baru = jepit(+baru || 0, 0, 1);
      const lama = v, p = Math.round(baru * 100);
      v = baru;
      const penuh = v >= 1;
      akar.setAttribute('aria-valuenow', p);
      akar.classList.toggle('is-penuh', penuh);
      persen.textContent = p + '%';
      lilin.forEach((l, i) => {
        const k = jepit(v * LILIN - i, 0, 1);
        l.nyala.style.opacity = k;
        l.nyala.style.scale = (.4 + .6 * k).toFixed(3);
        l.halo.style.opacity = k;
      });
      teks.textContent = o.teks || (penuh ? 'Selesai' : v <= 0 ? 'Menunggu antrian' : 'Sedang dikerjakan');
      if (lama !== null && lama !== v) {
        dispatchEvent(new CustomEvent('gelap-persen', { detail: v }));
        if (o.ubah) o.ubah(v);
      }
    }
    atur(o.nilai || 0);
    return { el: akar, nilai: () => v, atur };
  };
})();

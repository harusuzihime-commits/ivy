// Grup B tema "Meja Penjahit": menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.
// Skrip biasa (dibuka lewat file://). Rupa dari aset/b-*.svg (alat/penjahit/gen_b.py); JS hanya menata dan menggerakkan.
window.Penjahit = window.Penjahit || {};
(function () {
  'use strict';
  const P = window.Penjahit;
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
    if (o.kondisi) n.classList.add('p-' + nama + '--' + o.kondisi);
    if (o.mati) n.classList.add('p-' + nama + '--mati');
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
  function hidupkan(n) {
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
    for (const bagian of (n.dataset.gerak || '').split(';')) {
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

  /* ================= latar: meja potong dan Si Jarum ================= */
  // gerak Si Jarum per suasana
  const GERAK_JARUM = {
    santai: 'ngapung 3 2.6 0;ayun 2 5.2 0', kerja: 'ngapung 5 0.56 0;ayun 5 1.12 0', selesai: 'ngapung 4 0.9 0',
    masalah: 'ayun 3 0.5 0', sepi: '',
  };
  P.latar = (wadah, o = {}) => {
    const akar = el('div', 'p-latar', wadah, { 'aria-hidden': 'true' });
    if (diam()) akar.classList.add('p-latar--diam');
    el('div', 'p-latar__linen', akar);
    const meja = el('div', 'p-latar__meja', akar, { 'data-para': '3' });
    const alas = el('div', 'p-latar__alas', meja);
    el('div', 'p-latar__alasbadan', alas);
    el('div', 'p-latar__kisi', alas);
    el('div', 'p-latar__ukur', alas);
    gbr('latar-pola', 'p-latar__pola', meja);
    gbr('latar-cahaya', 'p-latar__cahaya', akar, { 'data-gerak': 'geser 14 23 0' });
    el('div', 'p-latar__penggaris', akar);
    gbr('latar-jejak', 'p-latar__jejak', akar);
    gbr('latar-kapurgaris', 'p-latar__kapurgaris', akar);
    gbr('latar-kancing', 'p-latar__kancing', akar);

    const alat = el('div', 'p-latar__alat', akar, { 'data-para': '4' });
    gbr('latar-gunting', 'p-latar__gunting', alat);
    gbr('latar-benang', 'p-latar__benang', alat);
    gbr('latar-gulungan', 'p-latar__gulungan', alat);
    gbr('latar-kapur', 'p-latar__kapur', alat);
    gbr('latar-perca', 'p-latar__perca', alat);
    gbr('latar-jelujur-a', 'p-latar__jelujur', alat);
    ['b1', 'b2', 'b3'].forEach(k => gbr('latar-jelujur-' + k, 'p-latar__jelujur p-latar__jelujur--' + k, alat));
    gbr('latar-simpul', 'p-latar__jelujur p-latar__simpul', alat);
    gbr('latar-kusut', 'p-latar__kusut', alat);
    gbr('latar-pendedel', 'p-latar__pendedel', alat);
    gbr('latar-bantalan', 'p-latar__bantalan', alat);

    const wajah = (induk) => {
      gbr('jarum-mata', 'p-jarum__mata', induk, { 'data-kedip': '-4.3' });
      gbr('jarum-pupil', 'p-jarum__pupil', induk, { 'data-lirik': '1.6', 'data-kedip': '-4.3' });
      gbr('jarum-kelopak', 'p-jarum__kelopak', induk, { 'data-kedip': '4.3' });
      ['mata-senang', 'mata-tidur', 'pipi', 'mulut', 'mulut-kerja', 'mulut-senang', 'mulut-kusut', 'mulut-tidur']
        .forEach(k => gbr('jarum-' + k, 'p-jarum__' + k, induk));
    };
    const jarum = el('div', 'p-latar__jarum p-jarum', alat);
    gbr('jarum-badan', 'p-jarum__badan', jarum);
    gbr('jarum-benang', 'p-jarum__ekor', jarum);
    wajah(jarum);
    const tidur = el('div', 'p-latar__tidur p-jarum', alat, { 'data-gerak': 'denyut 0.025 3.6 0' });
    gbr('jarum-tancap', 'p-jarum__badan', tidur);
    gbr('jarum-benang-tidur', 'p-jarum__ekor', tidur);
    ['mata-tidur', 'pipi', 'mulut-tidur'].forEach(k => gbr('jarum-' + k, 'p-jarum__' + k, tidur));
    gbr('latar-kilau', 'p-latar__kilau', alat, { 'data-gerak': 'denyut 0.12 1.1 0;pudar 0.5 1.1 0' });
    gbr('latar-z', 'p-latar__z', alat, { 'data-gerak': 'ngapung 4 2.8 0' });
    gbr('latar-kabur', 'p-latar__kabur', akar, { 'data-para': '10' });

    const lama = o.sepiSetelah ?? 60;
    let mode = o.suasana || (o.beku && o.beku.suasana) || 'santai', sebelum = 'santai', otomatis = false;
    let gerakAkhir = performance.now(), usai = 0;
    const paralaks = [...akar.querySelectorAll('[data-para]')];
    const pupil = [...akar.querySelectorAll('[data-lirik]')];

    function pasang() {
      akar.dataset.suasana = mode;
      jarum.dataset.gerak = GERAK_JARUM[mode];
      jarum.style.marginRight = '';
      ['b2', 'b3'].forEach((k, i) => {
        const n = akar.querySelector('.p-latar__jelujur--' + k);
        n.dataset.gerak = mode === 'kerja' ? `pudar 1 1.68 ${i ? .2 : .55}` : '';
        hidupkan(n);
      });
      [jarum, tidur, ...akar.querySelectorAll('[data-kedip],.p-latar__kilau,.p-latar__z')].forEach(hidupkan);
    }
    function atur(nama) {
      if (!(nama in GERAK_JARUM)) return mode;
      if (nama === 'selesai' && mode !== 'selesai') sebelum = mode === 'masalah' ? 'masalah' : 'santai';
      const beda = nama !== mode;
      mode = nama; otomatis = false; gerakAkhir = performance.now();
      clearTimeout(usai);
      if (nama === 'selesai') usai = setTimeout(() => { if (mode === 'selesai') { mode = sebelum; pasang(); } }, 2800);
      if (beda) pasang();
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
      paralaks.forEach(n => { const p = +n.dataset.para; n.style.transform = `translate(${(dx * p).toFixed(1)}px,${(dy * p).toFixed(1)}px)`; });
      pupil.forEach(n => {
        const r = n.getBoundingClientRect(), b = +n.dataset.lirik;
        const x = jepit((kursor.x - r.left - r.width / 2) / 200, -1, 1) * b, y = jepit((kursor.y - r.top - 30) / 200, -1, 1) * b;
        n.style.transform = `translate(${x.toFixed(1)}px,${y.toFixed(1)}px)`;
      });
    };
    // saat antrian berjalan Si Jarum maju mengikuti persen (hanya di halaman contoh)
    const persen = e => { if (mode === 'kerja') jarum.style.marginRight = (30 - e.detail * 60).toFixed(0) + 'px'; };
    addEventListener('penjahit-persen', persen);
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
        removeEventListener('penjahit-persen', persen);
        removeEventListener('keydown', sibuk, true); removeEventListener('pointerdown', sibuk);
        akar.remove();
      },
    };
  };

  /* ================= panel: kertas pola ================= */
  P.panel = (wadah, o = {}) => {
    const rupa = o.rupa === 'layar' ? 'layar' : 'biasa';
    const akar = el('section', 'p-panel p-panel--' + rupa, wadah);
    const badan = lapis('p-panel__badan', akar);
    lapis('p-panel__takik p-panel__takik--kiri', akar);
    lapis('p-panel__takik p-panel__takik--kanan', akar);
    const kepala = el('header', 'p-panel__kepala', akar);
    const judul = el('h2', 'p-panel__judul', kepala);
    judul.textContent = o.judul || '';
    lapis('p-panel__rader', kepala);
    const isi = el('div', 'p-panel__isi', akar);
    bekukan(akar, 'panel', o);
    if (!o.kondisi) gerak(badan, [{ scale: '1 .94', opacity: .4 }, { scale: '1 1', opacity: 1 }], { duration: 280, easing: 'cubic-bezier(.3,1.3,.5,1)' });
    return { el: akar, isi, nilai: () => judul.textContent, atur: v => { judul.textContent = v ?? ''; } };
  };

  /* ================= menu kiri: papan walnut berlaci ================= */
  const IKON = ['beranda', 'antrian', 'pola', 'mockup', 'po', 'vector', 'upscale', 'konversi', 'toko', 'tampilan', 'lapor', 'tentang'];

  P.menuKiri = (wadah, o = {}) => {
    muat(['menu-tombol-aktif', 'menu-tombol-sentuh', 'menu-tombol-tekan', 'menu-ciut-sentuh', 'menu-ciut-tekan']);
    const daftar = o.daftar || [];
    let aktif = o.aktif || (daftar[0] && daftar[0].id);
    let ciut = false;
    const akar = el('nav', 'p-menuKiri', wadah, { 'aria-label': 'Menu utama' });
    const alas = lapis('p-menuKiri__alas', akar);
    lapis('p-menuKiri__kayu', alas);
    lapis('p-menuKiri__tepi', alas);
    lapis('p-menuKiri__garis p-menuKiri__garis--bawah', alas);

    const atas = el('header', 'p-menuKiri__atas', akar);
    const logo = el('div', 'p-menuKiri__logo', atas);
    el('span', '', logo).textContent = 'IVY';
    lapis('p-menuKiri__titik', logo);
    const tombolCiut = el('button', 'p-menuKiri__ciut', atas, { type: 'button' });
    lapis('p-menuKiri__tutupciut', tombolCiut);
    lapis('p-menuKiri__fokus', tombolCiut);
    el('div', 'p-menuKiri__sub', atas).textContent = 'Asisten tim marketing';
    el('div', 'p-menuKiri__labeltoko', atas).textContent = 'TOKO AKTIF';
    const tempatToko = el('div', 'p-menuKiri__toko', atas);
    const toko = o.toko || ['LOOKCOOL'];
    const tokoAktif = typeof o.tokoAktif === 'number' ? toko[o.tokoAktif] : (o.tokoAktif || toko[0]);
    const gantiToko = v => { if (o.ubahToko) o.ubahToko(v); };
    let pilihToko;
    if (P.pilihanTurun) {
      pilihToko = P.pilihanTurun(tempatToko, { daftar: toko, aktif: tokoAktif, label: 'Toko aktif', ubah: gantiToko });
    } else {
      const s = el('select', 'p-menuKiri__pilih', tempatToko, { 'aria-label': 'Toko aktif' });
      toko.forEach(t => { el('option', '', s).textContent = t; });
      s.value = tokoAktif;
      s.addEventListener('change', () => gantiToko(s.value));
      pilihToko = { el: s, nilai: () => s.value, atur: v => { s.value = v; } };
    }

    const gulung = el('div', 'p-menuKiri__gulung', akar);
    const pohon = el('div', 'p-menuKiri__pohon', gulung);
    const butir = [];
    let grup = null;
    daftar.forEach((d, i) => {
      if (d.grup !== grup) {
        grup = d.grup;
        const p = el('div', 'p-menuKiri__papan', pohon);
        el('span', '', p).textContent = grup;
        lapis('p-menuKiri__alur', p);
      }
      const b = el('button', 'p-menuKiri__butir', pohon, { type: 'button', 'data-id': d.id, 'aria-label': d.teks });
      lapis('p-menuKiri__tombol', b);
      const ikon = IKON.includes(d.ikon) ? d.ikon : IKON.includes(d.id) ? d.id : 'beranda';
      const ik = lapis('p-menuKiri__ikon', b);
      gbr('ikon-' + ikon + '-terang', 'p-terang', ik);
      gbr('ikon-' + ikon + '-gelap', 'p-gelap', ik);
      el('span', 'p-menuKiri__teks', b).textContent = d.teks;
      lapis('p-menuKiri__fokus', b);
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

    // penanda = jarum pentul yang menyemat label menu aktif
    const penanda = gbr('menu-pentul', 'p-menuKiri__penanda', pohon);
    let y = null;
    function pindah(cabut) {
      const b = butir[daftar.findIndex(d => d.id === aktif)];
      if (!b || !b.offsetParent) return;
      const baru = b.offsetTop + b.offsetHeight / 2 - 17;
      if (baru === y) return;
      const lama = y;
      y = baru;
      penanda.style.transform = `translateY(${y}px)`;
      if (cabut && lama !== null) gerak(penanda, [
        { transform: `translateY(${lama}px)`, translate: '0 0', scale: '1' },
        { transform: `translateY(${lama}px)`, translate: '12px -10px', scale: '1.2', offset: .24 },
        { transform: `translateY(${y}px)`, translate: '12px -10px', scale: '1.2', offset: .72 },
        { transform: `translateY(${y}px)`, translate: '-3px 2px', scale: '.96', offset: .88 },
        { transform: `translateY(${y}px)`, translate: '0 0', scale: '1' }], { duration: 440, easing: 'ease-in-out' });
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
    const bawah = el('footer', 'p-menuKiri__bawah', akar);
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
    if (o.mati) akar.classList.add('p-menuKiri--mati');
    if (o.mati || o.kondisi === 'mati') [tombolCiut, ...butir].forEach(x => { x.disabled = true; });
    if (window.ResizeObserver) new ResizeObserver(() => pindah(false)).observe(pohon);
    return { el: akar, nilai: () => aktif, atur: id => pilih(id), ciut: () => ciut, aturCiut: v => aturCiut(v), toko: pilihToko };
  };

  /* ================= kotakGambar: simpai bordir persegi ================= */
  P.kotakGambar = (wadah, o = {}) => {
    const mati = !!(o.mati || o.kondisi === 'mati');
    const besar = !!o.besar;
    const akar = el('button', 'p-kotakGambar' + (besar ? ' p-kotakGambar--besar' : ''), wadah, { type: 'button' });
    akar.style.height = (o.tinggi || (besar ? 172 : 108)) + 'px';
    akar.disabled = mati;
    bekukan(akar, 'kotakGambar', o);
    muat(['simpai-sentuh', 'simpai-tekan']);
    const simpai = lapis('p-kotakGambar__simpai', akar);
    lapis('p-kotakGambar__anyam', simpai);
    lapis('p-kotakGambar__bingkai', akar);
    gbr('simpai-sekrup', 'p-kotakGambar__sekrup', akar);
    const badan = el('span', 'p-kotakGambar__badan', akar);
    gbr('kotak-ikon', 'p-kotakGambar__ikon', badan);
    el('span', 'p-kotakGambar__teks', badan).textContent = o.teks || '';
    if (o.ket) el('span', 'p-kotakGambar__ket', badan).textContent = o.ket;
    const gambar = el('img', 'p-kotakGambar__foto', akar, { alt: '', draggable: 'false' });
    const jarum = gbr('kotak-jarum', 'p-kotakGambar__jarum', akar);
    lapis('p-kotakGambar__fokus', akar);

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
      gerak(jarum, [{ opacity: 1, translate: '-18px 12px' }, { opacity: 1, translate: '0 0', offset: .3 }, { opacity: 1, offset: .8 }, { opacity: 0 }], { duration: 900 });
      if (o.seret) o.seret(e.dataTransfer.files);
    });
    return { el: akar, nilai: () => sumber, atur };
  };

  /* ================= jalur: tepi selvage ================= */
  P.jalur = (wadah, o = {}) => {
    const akar = el('div', 'p-jalur', wadah);
    bekukan(akar, 'jalur', o);
    lapis('p-jalur__kain', akar);
    lapis('p-jalur__cetak', akar);
    const teksEl = el('span', 'p-jalur__teks', akar);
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
    const akar = el('div', 'p-pemisah', wadah, { role: 'separator' });
    bekukan(akar, 'pemisah', o);
    const titik = lapis('p-pemisah__titik', akar);
    if (!o.kondisi) gerak(titik, [{ scale: '0 1' }, { scale: '1 1' }], { duration: 420, easing: 'ease-out' });
    return { el: akar, nilai: () => 0, atur: () => {} };
  };
  P.lencana = (wadah, o = {}) => {
    const akar = el('span', 'p-lencana', wadah);
    bekukan(akar, 'lencana', o);
    lapis('p-lencana__badan', akar);
    const t = el('span', 'p-lencana__teks', akar);
    t.textContent = o.teks || '';
    return { el: akar, nilai: () => t.textContent, atur: v => { t.textContent = v; } };
  };

  /* ================= pesan: contoh kain disemat jarum ================= */
  P.pesan = (wadah, o = {}) => {
    const akar = el('div', 'p-pesan', wadah);
    bekukan(akar, 'pesan', o);
    lapis('p-pesan__kain', akar);
    lapis('p-pesan__gerigi', akar);
    gbr('pesan-kusut', 'p-pesan__kusut', akar);
    gbr('latar-pendedel', 'p-pesan__pendedel', akar);
    const t = el('p', 'p-pesan__teks', akar);
    const pentul = gbr('menu-pentul', 'p-pesan__pentul', akar);
    let jenis = o.jenis === 'masalah' || o.masalah ? 'masalah' : 'biasa';
    function atur(v) {
      if (typeof v === 'string') v = { teks: v };
      v = v || {};
      if (v.jenis) jenis = v.jenis === 'masalah' ? 'masalah' : 'biasa';
      if (v.teks != null) t.textContent = v.teks;
      const m = jenis === 'masalah';
      akar.classList.toggle('p-pesan--masalah', m);
      akar.setAttribute('role', m ? 'alert' : 'status');
      gerak(akar, [{ translate: '0 -14px', opacity: 0 }, { translate: '0 0', opacity: 1 }], { duration: 260, easing: 'ease-in' });
      gerak(pentul, [{ translate: '10px -14px', opacity: 0, offset: 0 }, { translate: '10px -14px', opacity: 0, offset: .5 }, { translate: '0 0', opacity: 1 }], { duration: 480 });
    }
    atur({ teks: o.teks || '', jenis });
    return { el: akar, nilai: () => ({ teks: t.textContent, jenis }), atur };
  };

  /* ================= progres: ritsleting ================= */
  const AWAL = 22, PANJANG = 226;
  P.progres = (wadah, o = {}) => {
    const akar = el('div', 'p-progres', wadah, { role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-label': o.teks || 'Kemajuan' });
    const panggung = el('div', 'p-progres__panggung', akar);
    gbr('progres-kain', 'p-progres__kain', panggung);
    lapis('p-progres__buka', panggung);
    const tutup = lapis('p-progres__tutup', panggung);
    const mulut = gbr('progres-mulut', 'p-progres__mulut', panggung);
    gbr('progres-ujung', 'p-progres__ujung p-progres__ujung--kiri', panggung);
    gbr('progres-ujung', 'p-progres__ujung p-progres__ujung--kanan', panggung);
    const kepala = gbr('progres-kepala', 'p-progres__kepala', panggung);
    gbr('progres-tali', 'p-progres__tali', panggung);
    gbr('progres-label', 'p-progres__label', panggung);
    const persen = el('b', 'p-progres__angka', panggung);
    const simpul = gbr('progres-simpul', 'p-progres__simpul', panggung);
    bekukan(akar, 'progres', o);
    const mati = !!(o.mati || o.kondisi === 'mati');
    const teks = el('div', 'p-progres__teks', akar);

    let v = null;
    function atur(baru) {
      baru = jepit(+baru || 0, 0, 1);
      const lama = v, p = Math.round(baru * 100);
      v = baru;
      const x = AWAL + v * PANJANG, penuh = v >= 1;
      akar.setAttribute('aria-valuenow', p);
      akar.classList.toggle('is-jalan', !mati && v > 0 && !penuh);
      akar.classList.toggle('is-penuh', penuh);
      persen.textContent = p + '%';
      // lebar tidak pernah nol, supaya tiap nilai punya lapisan yang sama
      tutup.style.width = Math.max(1, v * PANJANG).toFixed(2) + 'px';
      tutup.style.opacity = v > 0 ? 1 : 0;
      kepala.style.left = (x - 15).toFixed(2) + 'px';
      mulut.style.left = (x + 4).toFixed(2) + 'px';
      mulut.style.opacity = v > .9 ? 0 : 1;
      simpul.style.opacity = penuh ? 1 : 0;
      teks.textContent = o.teks || (penuh ? 'Selesai' : v <= 0 ? 'Menunggu antrian' : 'Sedang dikerjakan');
      if (lama !== null && lama !== v) {
        if (penuh) {
          gerak(kepala, [{ translate: '0 0' }, { translate: '5px 0', offset: .3 }, { translate: '-3px 0', offset: .65 }, { translate: '0 0' }], { duration: 320 });
          gerak(simpul, [{ scale: '0' }, { scale: '1.25', offset: .7 }, { scale: '1' }], { duration: 360 });
        }
        dispatchEvent(new CustomEvent('penjahit-persen', { detail: v }));
        if (o.ubah) o.ubah(v);
      }
    }
    atur(o.nilai || 0);
    return { el: akar, nilai: () => v, atur };
  };
})();

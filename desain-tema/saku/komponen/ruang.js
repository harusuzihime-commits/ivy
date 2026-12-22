// Grup B tema "Saku": menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.
// Skrip biasa (dibuka lewat file://). Rupa dari aset/b-*.svg (alat/saku/gen_b.py); JS hanya menata dan menggerakkan.
window.Saku = window.Saku || {};
(function () {
  'use strict';
  const S = window.Saku;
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
  const bekukan = (n, nama, o) => {
    if (o.kondisi) n.classList.add('s-' + nama + '--' + o.kondisi);
    if (o.mati) n.classList.add('s-' + nama + '--mati');
  };
  const PEGAS = 'cubic-bezier(.3,1.6,.45,1)';

  // satu pendengar kursor untuk semua
  const ikutKursor = new Set();
  const kursor = { x: -1e4, y: -1e4, ada: false };
  let rafKursor = 0;
  addEventListener('pointermove', e => {
    kursor.x = e.clientX; kursor.y = e.clientY; kursor.ada = true;
    if (rafKursor || !ikutKursor.size) return;
    rafKursor = requestAnimationFrame(() => { rafKursor = 0; ikutKursor.forEach(f => f()); });
  }, { passive: true });

  /* ================= gerak hidup lewat atribut (dibaca juga oleh Ivy) ================= */
  // data-gerak="jenis besar periode fase"; data-kedip="4.3" (tampak sekejap) / "-4.3" (hilang sekejap)
  function hidupkan(n) {
    if (diam() || !n.animate) return;
    const kedip = +n.dataset.kedip;
    if (kedip) {
      const t = Math.abs(kedip) * 1000, q = 1 - 140 / t, a = kedip > 0 ? 0 : 1;
      n.animate([{ opacity: a, offset: 0 }, { opacity: a, offset: q }, { opacity: 1 - a, offset: q }, { opacity: 1 - a, offset: 1 }], { duration: t, iterations: Infinity });
    }
    for (const bagian of (n.dataset.gerak || '').split(';')) {
      const [jenis, besar, periode, fase] = bagian.trim().split(/\s+/);
      if (!jenis) continue;
      const b = +besar, o = { duration: +periode * 1000, iterations: Infinity, delay: -(+fase || 0) * periode * 1000, easing: 'ease-in-out' };
      if (jenis === 'ngapung') n.animate([{ translate: '0 0' }, { translate: `0 ${-b}px` }, { translate: '0 0' }], o);
      else if (jenis === 'pudar') n.animate([{ opacity: 1 }, { opacity: 1 - b }, { opacity: 1 }], o);
      else if (jenis === 'lewat') n.animate([{ translate: '0 0' }, { translate: `${b}px 0` }], { ...o, easing: 'linear' });
    }
  }

  /* ================= latar ================= */
  // lapisan wajah per suasana: [nama aset, atribut gerak]
  const LIRIK = { 'data-lirik': '8', 'data-kedip': '-4.3' };
  const WAJAH = {
    santai: [['mata', { 'data-kedip': '-4.3' }], ['pupil', LIRIK], ['kedip', { 'data-kedip': '4.3' }], ['mulut']],
    kerja: [['mata'], ['pupil', { 'data-lirik': '8' }], ['mulut'], ['tanda1', { 'data-gerak': 'pudar 1 1.2 0' }],
      ['tanda2', { 'data-gerak': 'pudar 1 1.2 0.66' }], ['tanda3', { 'data-gerak': 'pudar 1 1.2 0.33' }]],
    selesai: [['mata'], ['mulut'], ['pipi'], ['tanda', { 'data-gerak': 'ngapung 4 0.8 0' }]],
    masalah: [['mata'], ['pupil', { 'data-lirik': '8' }], ['mulut'], ['tanda', { 'data-gerak': 'ngapung 4 1 0' }]],
    sepi: [['mata'], ['mulut'], ['tanda', { 'data-gerak': 'ngapung 4 2.6 0' }]],
  };
  S.latar = (wadah, o = {}) => {
    const akar = el('div', 's-latar', wadah, { 'aria-hidden': 'true' });
    el('div', 's-latar__alas', akar);
    el('div', 's-latar__butir', akar);
    const lampu = gbr('latar-lampu', 's-latar__lampu', akar);
    lampu.dataset.para = '60';
    const rumah = el('div', 's-latar__layar', akar);
    gbr('latar-layar', 's-latar__bingkai', rumah);
    const muka = el('div', 's-latar__wajah', rumah);
    const lama = o.sepiSetelah ?? 60;
    let mode = o.suasana || (o.beku && o.beku.suasana) || 'santai', sebelum = 'santai', otomatis = false;
    let gerakAkhir = performance.now(), usai = 0, usaiKetik = 0, gx = 0, gy = 0;
    muat(Object.entries(WAJAH).flatMap(([m, d]) => d.map(([n]) => 'wajah-' + m + '-' + n)).concat('wajah-ketik-mulut'));

    function lirik() {
      if (diam() || !kursor.ada) return;
      const r = muka.getBoundingClientRect();
      if (!r.width) return;
      // kelipatan 4 px supaya titik pupil tetap di kisi
      gx = jepit(Math.round((kursor.x - r.left - r.width / 2) / 130), -2, 2);
      gy = jepit(Math.round((kursor.y - r.top - r.height / 2) / 120), -2, 2);
      muka.querySelectorAll('[data-lirik]').forEach(n => {
        const b = +n.dataset.lirik / 2;
        n.style.transform = `translate(${gx * b}px,${gy * b}px)`;
      });
    }
    function pasang() {
      akar.dataset.suasana = mode;
      muka.replaceChildren();
      for (const [nama, attr] of WAJAH[mode]) {
        const n = gbr('wajah-' + mode + '-' + nama, 's-latar__titik', muka);
        n.dataset.bagian = nama;
        for (const k in attr || {}) n.setAttribute(k, attr[k]);
        hidupkan(n);
      }
      lirik();
    }
    function atur(nama) {
      if (!WAJAH[nama]) return mode;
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

    // lampu meja mengikuti kursor, halus, berhenti sendiri bila sudah sampai
    let lx = 0, ly = 0, raf = 0;
    const geser = () => {
      const p = +lampu.dataset.para;
      const tx = jepit(kursor.x / innerWidth * 2 - 1, -1, 1) * p, ty = jepit(kursor.y / innerHeight * 2 - 1, -1, 1) * p;
      lx += (tx - lx) * .08; ly += (ty - ly) * .08;
      lampu.style.transform = `translate3d(${lx.toFixed(1)}px,${ly.toFixed(1)}px,0)`;
      raf = Math.abs(tx - lx) + Math.abs(ty - ly) > .6 ? requestAnimationFrame(geser) : 0;
    };
    const sibuk = () => {
      gerakAkhir = performance.now();
      if (mode === 'sepi' && otomatis) { mode = 'santai'; otomatis = false; pasang(); }
    };
    const gerakKursor = () => { if (diam()) return; sibuk(); if (!raf) raf = requestAnimationFrame(geser); lirik(); };
    const ketik = e => {
      sibuk();
      const mulut = mode === 'santai' && muka.querySelector('[data-bagian=mulut]');
      if (!mulut || diam() || !(e.target && e.target.matches && e.target.matches('input,textarea,[contenteditable]'))) return;
      mulut.src = A + 'wajah-ketik-mulut.svg';
      clearTimeout(usaiKetik);
      usaiKetik = setTimeout(() => { if (mode === 'santai') mulut.src = A + 'wajah-santai-mulut.svg'; }, 900);
    };
    ikutKursor.add(gerakKursor);
    addEventListener('keydown', ketik, true);
    addEventListener('pointerdown', sibuk, { passive: true });
    pasang();

    return {
      el: akar,
      suasana: atur,
      info: () => ({ suasana: mode }),
      henti() {
        clearInterval(detak); clearTimeout(usai); clearTimeout(usaiKetik); cancelAnimationFrame(raf);
        ikutKursor.delete(gerakKursor);
        removeEventListener('keydown', ketik, true); removeEventListener('pointerdown', sibuk);
        akar.remove();
      },
    };
  };

  /* ================= panel ================= */
  S.panel = (wadah, o = {}) => {
    const rupa = o.rupa === 'layar' ? 'layar' : 'gading';
    const akar = el('section', 's-panel s-panel--' + rupa, wadah);
    lapis('s-panel__badan', akar);
    lapis('s-panel__butir', akar);
    const klip = lapis('s-panel__klip', akar);
    const kilau = gbr('panel-kilau', 's-panel__kilau', klip);
    const kepala = el('header', 's-panel__kepala', akar);
    const judul = el('h2', 's-panel__judul', kepala);
    judul.textContent = o.judul || '';
    lapis('s-panel__alur', kepala);
    gbr('sekrup', 's-panel__sekrup', akar);
    const isi = el('div', 's-panel__isi', akar);

    let dalam = false;
    const ikut = () => {
      if (!dalam || diam()) return;
      const r = akar.getBoundingClientRect();
      kilau.style.transform = `translate(${(kursor.x - r.left - 130).toFixed(0)}px,${(kursor.y - r.top - 130).toFixed(0)}px)`;
    };
    bekukan(akar, 'panel', o);
    if (['sentuh', 'tekan', 'aktif', 'fokus'].includes(o.kondisi)) { // kilau beku
      if (rupa === 'gading') { akar.classList.add('is-sentuh'); kilau.style.transform = 'translate(12px,6px)'; }
    } else ikutKursor.add(ikut);
    akar.addEventListener('pointerenter', () => { if (diam()) return; dalam = true; akar.classList.add('is-sentuh'); ikut(); });
    akar.addEventListener('pointerleave', () => { dalam = false; akar.classList.remove('is-sentuh'); });
    return { el: akar, isi, nilai: () => judul.textContent, atur: v => { judul.textContent = v ?? ''; } };
  };

  /* ================= menu kiri ================= */
  const IKON = ['beranda', 'antrian', 'pola', 'mockup', 'po', 'vector', 'upscale', 'konversi', 'toko', 'tampilan', 'lapor', 'tentang'];

  S.menuKiri = (wadah, o = {}) => {
    muat(['menu-tombol-aktif', 'menu-tombol-sentuh', 'menu-tombol-tekan', 'menu-ciutombol-aktif', 'menu-ciutombol-sentuh',
      'menu-ciutombol-tekan', 'led-nyala', 'menu-ciut-sentuh', 'menu-ciut-tekan']);
    const daftar = o.daftar || [];
    let aktif = o.aktif || (daftar[0] && daftar[0].id);
    let ciut = false;
    const akar = el('nav', 's-menuKiri', wadah, { 'aria-label': 'Menu utama' });
    const alas = lapis('s-menuKiri__alas', akar);
    lapis('s-menuKiri__badan', alas);
    lapis('s-menuKiri__butiran', alas);
    lapis('s-menuKiri__garisbawah', alas);
    lapis('s-menuKiri__kabel', alas);
    gbr('steker-pangkal', 's-menuKiri__pangkal', alas);

    const atas = el('header', 's-menuKiri__atas', akar);
    const logo = el('div', 's-menuKiri__logo', atas);
    el('span', '', logo).textContent = 'IVY';
    lapis('s-menuKiri__tutupkecil', logo);
    const tombolCiut = el('button', 's-menuKiri__ciut', atas, { type: 'button' });
    lapis('s-menuKiri__tutupciut', tombolCiut);
    lapis('s-menuKiri__fokus', tombolCiut);
    el('div', 's-menuKiri__sub', atas).textContent = 'Asisten tim marketing';
    el('div', 's-menuKiri__labeltoko', atas).textContent = 'TOKO AKTIF';
    const tempatToko = el('div', 's-menuKiri__toko', atas);
    const toko = o.toko || ['LOOKCOOL'];
    const tokoAktif = typeof o.tokoAktif === 'number' ? toko[o.tokoAktif] : (o.tokoAktif || toko[0]);
    const gantiToko = v => { if (o.ubahToko) o.ubahToko(v); };
    let pilihToko;
    if (S.pilihanTurun) {
      pilihToko = S.pilihanTurun(tempatToko, { daftar: toko, aktif: tokoAktif, label: 'Toko aktif', ubah: gantiToko });
    } else {
      const s = el('select', 's-menuKiri__pilih', tempatToko, { 'aria-label': 'Toko aktif' });
      toko.forEach(t => { el('option', '', s).textContent = t; });
      s.value = tokoAktif;
      s.addEventListener('change', () => gantiToko(s.value));
      pilihToko = { el: s, nilai: () => s.value, atur: v => { s.value = v; } };
    }

    const gulung = el('div', 's-menuKiri__gulung', akar);
    const pohon = el('div', 's-menuKiri__pohon', gulung);
    const butir = [];
    let grup = null;
    daftar.forEach((d, i) => {
      if (d.grup !== grup) {
        grup = d.grup;
        const p = el('div', 's-menuKiri__papan', pohon);
        el('span', '', p).textContent = grup;
        lapis('s-menuKiri__alur', p);
      }
      const b = el('button', 's-menuKiri__butir', pohon, { type: 'button', 'data-id': d.id, 'aria-label': d.teks });
      lapis('s-menuKiri__soket', b);
      lapis('s-menuKiri__tombol', b);
      const ikon = IKON.includes(d.ikon) ? d.ikon : IKON.includes(d.id) ? d.id : 'beranda';
      const ik = lapis('s-menuKiri__ikon', b);
      gbr('ikon-' + ikon + '-terang', 's-terang', ik);
      gbr('ikon-' + ikon + '-gelap', 's-gelap', ik);
      el('span', 's-menuKiri__teks', b).textContent = d.teks;
      lapis('s-menuKiri__led', b);
      lapis('s-menuKiri__fokus', b);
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

    // kabel tegak ada di alas; steker = penanda yang bercabang darinya ke soket menu aktif
    const penanda = gbr('steker', 's-menuKiri__penanda', pohon);

    // pegas teredam untuk steker
    let y = null, vy = 0, tujuan = 0, goyang = 0, vg = 0, raf = 0, lalu = 0;
    const tempat = () => {
      const b = butir[daftar.findIndex(d => d.id === aktif)];
      return b && b.offsetParent ? b.offsetTop + b.offsetHeight / 2 : null;
    };
    function lukisKabel() {
      if (y === null) return;
      const atasSteker = y - (ciut ? 6 : 10);
      penanda.style.transform = `translateY(${atasSteker.toFixed(1)}px)`;
      penanda.style.rotate = jepit(vy * .015 + goyang * 1.6, -24, 24).toFixed(1) + 'deg';
    }
    function ayun(now) {
      const dt = lalu ? Math.min((now - lalu) / 1000, .034) : 1 / 60;
      lalu = now;
      vy += ((tujuan - y) * 190 - vy * 15) * dt; y += vy * dt;
      vg += (-goyang * 260 - vg * 6) * dt; goyang += vg * dt;
      const tenangnya = Math.abs(tujuan - y) < .15 && Math.abs(vy) < 2 && Math.abs(goyang) < .15 && Math.abs(vg) < 2;
      if (tenangnya) { y = tujuan; vy = goyang = vg = 0; raf = 0; lalu = 0; akar.classList.remove('is-ayun'); }
      else raf = requestAnimationFrame(ayun);
      lukisKabel();
    }
    const hidup = () => { if (!raf) { lalu = 0; raf = requestAnimationFrame(ayun); } };
    function pindah(berayun) {
      const t = tempat();
      if (t === null) return;
      tujuan = t;
      if (!berayun || y === null || diam()) {
        cancelAnimationFrame(raf); raf = 0; y = t; vy = goyang = vg = 0; akar.classList.remove('is-ayun'); lukisKabel();
      } else { akar.classList.add('is-ayun'); hidup(); }
    }
    // steker bergoyang kalau kabel disenggol
    let kyLalu = null, kxLalu = null;
    pohon.addEventListener('pointermove', e => {
      const r = pohon.getBoundingClientRect(), x = e.clientX - r.left, yy = e.clientY - r.top;
      if (!diam() && y !== null && kxLalu !== null && x < 19 && kxLalu >= 4 && yy < y + 30) {
        vg += jepit((yy - kyLalu) * 9 + (x - kxLalu) * 9, -90, 90); hidup();
      }
      kxLalu = x; kyLalu = yy;
    });
    pohon.addEventListener('pointerleave', () => { kxLalu = null; });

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
    const bawah = el('footer', 's-menuKiri__bawah', akar);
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
    if (o.mati) akar.classList.add('s-menuKiri--mati');
    if (o.mati || o.kondisi === 'mati') [tombolCiut, ...butir].forEach(x => { x.disabled = true; });
    if (window.ResizeObserver) new ResizeObserver(() => { if (!raf) pindah(false); }).observe(pohon);
    return { el: akar, nilai: () => aktif, atur: id => pilih(id), ciut: () => ciut, aturCiut: v => aturCiut(v), toko: pilihToko };
  };

  /* ================= kotakGambar: slot kartrid ================= */
  S.kotakGambar = (wadah, o = {}) => {
    const mati = !!(o.mati || o.kondisi === 'mati');
    const besar = !!o.besar;
    const akar = el('button', 's-kotakGambar' + (besar ? ' s-kotakGambar--besar' : ''), wadah, { type: 'button' });
    akar.style.height = (o.tinggi || (besar ? 172 : 108)) + 'px';
    akar.disabled = mati;
    bekukan(akar, 'kotakGambar', o);
    muat(['kotak-sentuh', 'kotak-tekan', 'kotak-mulut-nyala']);
    lapis('s-kotakGambar__ceruk', akar);
    const rongga = lapis('s-kotakGambar__rongga', akar);
    gbr('kotak-ikon', 's-kotakGambar__ikon', rongga);
    const kartrid = lapis('s-kotakGambar__kartrid', rongga);
    const gambar = el('img', '', el('span', 's-kotakGambar__foto', kartrid), { alt: '', draggable: 'false' });
    lapis('s-kotakGambar__mulut', akar);
    const label = el('span', 's-kotakGambar__label', akar);
    el('span', 's-kotakGambar__teks', label).textContent = o.teks || '';
    if (o.ket) el('span', 's-kotakGambar__ket', label).textContent = o.ket;
    lapis('s-kotakGambar__fokus', akar);

    let sumber = null;
    function atur(v) {
      sumber = (v && v.gambar) || null;
      if (sumber) gambar.src = sumber; else gambar.removeAttribute('src');
      akar.classList.toggle('is-isi', !!sumber);
      if (sumber) gerak(kartrid, [{ translate: '0 -105%' }, { translate: '0 3px', offset: .72 }, { translate: '0 -2px', offset: .86 }, { translate: '0 0' }],
        { duration: 340, easing: 'ease-in' });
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
      gerak(akar, [{ scale: '1' }, { scale: '1.02 .96', offset: .3 }, { scale: '.995 1.01', offset: .65 }, { scale: '1' }], { duration: 300 });
      if (o.seret) o.seret(e.dataTransfer.files);
    });
    return { el: akar, nilai: () => sumber, atur };
  };

  /* ================= jalur: pita label cetak ================= */
  S.jalur = (wadah, o = {}) => {
    const akar = el('div', 's-jalur', wadah);
    bekukan(akar, 'jalur', o);
    lapis('s-jalur__pita', akar);
    const teksEl = el('span', 's-jalur__teks', akar);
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
  S.pemisah = (wadah, o = {}) => {
    const akar = el('div', 's-pemisah', wadah, { role: 'separator' });
    bekukan(akar, 'pemisah', o);
    return { el: akar, nilai: () => 0, atur: () => {} };
  };
  S.lencana = (wadah, o = {}) => {
    const akar = el('span', 's-lencana', wadah);
    bekukan(akar, 'lencana', o);
    lapis('s-lencana__badan', akar);
    const t = el('span', 's-lencana__teks', akar);
    t.textContent = o.teks || '';
    return { el: akar, nilai: () => t.textContent, atur: v => { t.textContent = v; } };
  };

  /* ================= pesan: struk dari slot ================= */
  S.pesan = (wadah, o = {}) => {
    const akar = el('div', 's-pesan', wadah);
    bekukan(akar, 'pesan', o);
    lapis('s-pesan__slot', akar);
    const klip = el('div', 's-pesan__klip', akar);
    const struk = el('div', 's-pesan__struk', klip);
    lapis('s-pesan__kertas', struk);
    lapis('s-pesan__gerigi', struk);
    lapis('s-pesan__tanda', struk);
    const t = el('p', 's-pesan__teks', struk);
    let jenis = o.jenis === 'masalah' || o.masalah ? 'masalah' : 'biasa';
    function atur(v) {
      if (typeof v === 'string') v = { teks: v };
      v = v || {};
      if (v.jenis) jenis = v.jenis === 'masalah' ? 'masalah' : 'biasa';
      if (v.teks != null) t.textContent = v.teks;
      const m = jenis === 'masalah';
      akar.classList.toggle('s-pesan--masalah', m);
      akar.setAttribute('role', m ? 'alert' : 'status');
      gerak(struk, [{ translate: '0 -100%' }, { translate: '0 -62%', offset: .25 }, { translate: '0 -60%', offset: .38 },
        { translate: '0 -28%', offset: .6 }, { translate: '0 -26%', offset: .72 }, { translate: '0 0' }], { duration: 560, easing: 'linear' });
    }
    atur({ teks: o.teks || '', jenis });
    return { el: akar, nilai: () => ({ teks: t.textContent, jenis }), atur };
  };

  /* ================= progres: layar titik + angka balik + kabel, semuanya lapisan gambar ================= */
  S.progres = (wadah, o = {}) => {
    const akar = el('div', 's-progres', wadah, { role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-label': o.teks || 'Kemajuan' });
    const panggung = el('div', 's-progres__panggung', akar, { 'aria-hidden': 'true' });
    gbr('progres-badan', 's-progres__badan', panggung);
    const rel = gbr('progres-rel', 's-progres__layar', panggung);
    const isi = lapis('s-progres__isi', panggung);
    const ujung = gbr('progres-kepala', 's-progres__ujung', panggung);
    ujung.dataset.gerak = 'pudar 0.8 0.6 0';
    const senyum = gbr('progres-senyum', 's-progres__layar', panggung);
    const angka = el('div', 's-progres__angka', panggung);
    const persen = el('b', '', angka);
    gbr('progres-kabel', 's-progres__kabel', panggung);
    const denyut = gbr('progres-denyut', 's-progres__denyut', panggung);
    denyut.dataset.gerak = 'lewat 96 1.1 0';
    gbr('progres-colok', 's-progres__colok s-progres__colok--pangkal', panggung);
    gbr('progres-colok', 's-progres__colok', panggung);
    const lampu = lapis('s-progres__lampu', panggung);
    bekukan(akar, 'progres', o);
    const mati = !!(o.mati || o.kondisi === 'mati');
    const teks = el('div', 's-progres__teks', akar);
    hidupkan(ujung); hidupkan(denyut);

    let v = null;
    function angkaBalik(p) {
      const baru = p + '%';
      if (persen.textContent === baru) return;
      persen.textContent = baru;
      if (v !== null && !o.kondisi) gerak(persen, [{ scale: '1 .55' }, { scale: '1 1' }], { duration: 70, easing: 'ease-out' });
    }
    function atur(baru) {
      baru = jepit(+baru || 0, 0, 1);
      const lama = v, p = Math.round(baru * 100);
      angkaBalik(p);
      v = baru;
      const jalan = !mati && v > 0 && v < 1, penuh = v >= 1, kolom = Math.round(v * 30);
      akar.setAttribute('aria-valuenow', p);
      akar.classList.toggle('is-jalan', jalan);
      akar.classList.toggle('is-penuh', penuh);
      akar.classList.toggle('is-kosong', v <= 0);
      lampu.classList.toggle('is-nyala', !mati && v > 0);
      // sembunyi lewat opasitas dan lebar tidak pernah nol, supaya tiap nilai punya lapisan yang sama
      rel.style.opacity = penuh ? 0 : 1; senyum.style.opacity = penuh ? 1 : 0;
      isi.style.opacity = penuh || !kolom ? 0 : 1; isi.style.width = Math.max(1, kolom * 4) + 'px';
      ujung.style.visibility = jalan ? '' : 'hidden'; ujung.style.left = 28 + Math.min(29, kolom) * 4 + 'px';
      denyut.style.visibility = jalan ? '' : 'hidden';
      teks.textContent = o.teks || (penuh ? 'Selesai' : v <= 0 ? 'Menunggu antrian' : 'Sedang dikerjakan');
      if (lama !== null && lama !== v && o.ubah) o.ubah(v);
    }
    atur(o.nilai || 0);
    return { el: akar, nilai: () => v, atur };
  };
})();

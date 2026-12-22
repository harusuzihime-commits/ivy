// Grup B tema "Beruang Hutan" (Pos Jaga Tepi Danau): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.
// Skrip biasa (dibuka lewat file://). Rupa dari aset/b-*.svg (alat/beruang/gen_b.py); JS hanya menata dan menggerakkan.
window.Beruang = window.Beruang || {};
(function () {
  'use strict';
  const B = window.Beruang;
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
    if (o.kondisi) n.classList.add('b-' + nama + '--' + o.kondisi);
    if (o.mati) n.classList.add('b-' + nama + '--mati');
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
  function hidupkan(n, kerja) {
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
    const daftarGerak = [n.dataset.gerak, kerja ? n.dataset.tari : ''].filter(Boolean).join(';');
    for (const bagian of daftarGerak.split(';')) {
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

  /* ================= latar: tepi danau berkabut dan si beruang =================
     Semua lapisan selalu ada (kulit.py mengenali lapisan dari jalur DOM); suasana hanya mengubah opasitas dan geseran. */
  const SUASANA = ['santai', 'kerja', 'selesai', 'masalah', 'sepi'];
  B.latar = (wadah, o = {}) => {
    const akar = el('div', 'b-latar', wadah, { 'aria-hidden': 'true' });
    if (diam()) akar.classList.add('b-latar--diam');
    const L = (nama, induk = akar, attr, kelas) => gbr('latar-' + nama, 'b-latar__' + (kelas || nama), induk, attr);
    const grup = (kelas, induk = akar, attr) => el('div', 'b-latar__' + kelas, induk, attr);

    L('langit');
    ['kerja', 'selesai', 'masalah', 'sepi'].forEach(k => L('langit-' + k, akar, {}, 'langit b-latar__langit--' + k));
    L('matahari');
    const jauh = grup('jauh', akar, { 'data-para': '3' });
    L('gunung-jauh', jauh);
    L('gunung-tengah', jauh);
    const hutan = grup('seberang', akar, { 'data-para': '5' });
    L('hutan-jauh', hutan);
    L('air');
    L('cermin');
    L('pantai');
    L('pulau');
    L('kano');
    L('pantul');
    L('madu');
    L('kabut-a');
    L('kabut-b');
    L('senja');
    L('pos');
    L('lampu');

    const tanjung = grup('tanjung', akar, { 'data-para': '4' });
    L('tepi', tanjung);
    const beruang = grup('beruang', tanjung);
    const br = (induk, nama, attr, kelas) => gbr('beruang-' + nama, 'b-beruang__' + (kelas || nama), induk, attr);
    // santai: meringkuk, hanya bernapas (kepala dan telinga ikut naik turun seirama)
    const tidur = el('div', 'b-beruang__pose b-beruang__tidur', beruang);
    const ikutNapas = { 'data-gerak': 'ngapung .9 6 .5' };
    br(tidur, 'tidur-badan', { 'data-gerak': 'denyut 0.02 6 0' });
    br(tidur, 'tidur-telinga-jauh', ikutNapas);
    br(tidur, 'tidur-kepala', ikutNapas);
    br(tidur, 'tidur-telinga', ikutNapas);
    // duduk: badan yang sama untuk memancing, mengangkat ikan, dan menggaruk kepala
    const duduk = el('div', 'b-beruang__pose b-beruang__duduk', beruang);
    br(duduk, 'duduk-badan', { 'data-gerak': 'denyut 0.012 5 0' });
    const kepala = el('div', 'b-beruang__kepala', duduk);
    br(kepala, 'duduk-telinga-jauh');
    br(kepala, 'duduk-kepala');
    br(kepala, 'duduk-telinga', { 'data-kedip': '-6.1' });
    br(kepala, 'duduk-telinga-kedut', { 'data-kedip': '6.1' });
    br(kepala, 'mata', { 'data-kedip': '-4.3' });
    br(kepala, 'pupil', { 'data-lirik': '1.6', 'data-kedip': '-4.3' });
    br(kepala, 'kelopak', { 'data-kedip': '4.3' });
    br(kepala, 'mata-senang');
    br(kepala, 'mulut');
    br(kepala, 'mulut-senang');
    br(kepala, 'cemas');
    br(duduk, 'lengan-pancing');
    br(duduk, 'lengan-ikan');
    br(duduk, 'lengan-garuk');
    br(duduk, 'pelampung', { 'data-tari': 'ngapung 2 2 0' });
    // sepi: hanya punggung
    const punggung = el('div', 'b-beruang__pose b-beruang__punggung', beruang);
    br(punggung, 'sepi', { 'data-gerak': 'denyut 0.015 8 0' });

    [['1', '.0'], ['2', '.33'], ['3', '.66']].forEach(([k, f]) =>
      L('kunang', tanjung, { 'data-gerak': `pudar .6 2.2 ${f};ngapung 3 3.8 ${f}` }, 'kunang b-latar__kunang--' + k));
    L('pinus-kiri', akar, { 'data-para': '8' });
    L('pinus-kanan', akar, { 'data-para': '8' });
    L('batu-kiri');
    L('batu-kanan');
    el('div', 'b-latar__rumput', akar);

    const lama = o.sepiSetelah ?? 60;
    let mode = o.suasana || (o.beku && o.beku.suasana) || 'santai', sebelum = 'santai', otomatis = false;
    let gerakAkhir = performance.now(), usai = 0;
    const paralaks = [...akar.querySelectorAll('[data-para]')];
    const pupil = [...akar.querySelectorAll('[data-lirik]')];

    function pasang() {
      akar.dataset.suasana = mode;
      akar.querySelectorAll('[data-gerak],[data-kedip],[data-tari]').forEach(n => hidupkan(n, mode === 'kerja'));
    }
    function atur(nama) {
      if (!SUASANA.includes(nama)) return mode;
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
        const x = jepit((kursor.x - r.left - r.width / 2) / 200, -1, 1) * b, y = jepit((kursor.y - r.top - r.height / 2) / 200, -1, 1) * b;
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

  /* ================= panel: kertas peta ================= */
  B.panel = (wadah, o = {}) => {
    const rupa = o.rupa === 'layar' ? 'layar' : 'biasa';
    const akar = el('section', 'b-panel b-panel--' + rupa, wadah);
    const badan = lapis('b-panel__badan', akar);
    const kepala = el('header', 'b-panel__kepala', akar);
    const judul = el('h2', 'b-panel__judul', kepala);
    judul.textContent = o.judul || '';
    lapis('b-panel__rader', kepala);
    const isi = el('div', 'b-panel__isi', akar);
    bekukan(akar, 'panel', o);
    if (!o.kondisi) gerak(badan, [{ scale: '1 .94', opacity: .4 }, { scale: '1 1', opacity: 1 }], { duration: 280, easing: 'cubic-bezier(.3,1.3,.5,1)' });
    return { el: akar, isi, nilai: () => judul.textContent, atur: v => { judul.textContent = v ?? ''; } };
  };

  /* ================= menu kiri: tiang penunjuk jalur ================= */
  const IKON = ['beranda', 'antrian', 'pola', 'mockup', 'po', 'vector', 'upscale', 'konversi', 'toko', 'tampilan', 'lapor', 'tentang'];

  B.menuKiri = (wadah, o = {}) => {
    muat(['menu-penanda', 'menu-tombol-sentuh', 'menu-tombol-tekan', 'menu-ciut-sentuh', 'menu-ciut-tekan']);
    const daftar = o.daftar || [];
    let aktif = o.aktif || (daftar[0] && daftar[0].id);
    let ciut = false;
    const akar = el('nav', 'b-menuKiri', wadah, { 'aria-label': 'Menu utama' });
    const alas = lapis('b-menuKiri__alas', akar);
    lapis('b-menuKiri__birch', alas);
    lapis('b-menuKiri__kaki', alas);
    lapis('b-menuKiri__tepi', alas);
    lapis('b-menuKiri__garis', alas);

    const atas = el('header', 'b-menuKiri__atas', akar);
    const logo = el('div', 'b-menuKiri__logo', atas);
    el('span', '', logo).textContent = 'IVY';
    lapis('b-menuKiri__titik', logo);
    const tombolCiut = el('button', 'b-menuKiri__ciut', atas, { type: 'button' });
    lapis('b-menuKiri__tutupciut', tombolCiut);
    lapis('b-menuKiri__fokus', tombolCiut);
    el('div', 'b-menuKiri__sub', atas).textContent = 'Asisten tim marketing';
    el('div', 'b-menuKiri__labeltoko', atas).textContent = 'TOKO AKTIF';
    const tempatToko = el('div', 'b-menuKiri__toko', atas);
    const toko = o.toko || ['Umum'];
    const tokoAktif = typeof o.tokoAktif === 'number' ? toko[o.tokoAktif] : (o.tokoAktif || toko[0]);
    const gantiToko = v => { if (o.ubahToko) o.ubahToko(v); };
    let pilihToko;
    if (B.pilihanTurun) {
      pilihToko = B.pilihanTurun(tempatToko, { daftar: toko, aktif: tokoAktif, label: 'Toko aktif', ubah: gantiToko });
    } else {
      const s = el('select', 'b-menuKiri__pilih', tempatToko, { 'aria-label': 'Toko aktif' });
      toko.forEach(t => { el('option', '', s).textContent = t; });
      s.value = tokoAktif;
      s.addEventListener('change', () => gantiToko(s.value));
      pilihToko = { el: s, nilai: () => s.value, atur: v => { s.value = v; } };
    }

    const gulung = el('div', 'b-menuKiri__gulung', akar);
    const pohon = el('div', 'b-menuKiri__pohon', gulung);
    const butir = [];
    let grup = null;
    daftar.forEach((d, i) => {
      if (d.grup !== grup) {
        grup = d.grup;
        const p = el('div', 'b-menuKiri__papan', pohon);
        el('span', 'b-menuKiri__grup', p).textContent = grup;
        lapis('b-menuKiri__alur', p);
      }
      const b = el('button', 'b-menuKiri__butir', pohon, { type: 'button', 'data-id': d.id, 'aria-label': d.teks });
      lapis('b-menuKiri__tombol', b);
      const ikon = IKON.includes(d.ikon) ? d.ikon : IKON.includes(d.id) ? d.id : 'beranda';
      const ik = lapis('b-menuKiri__ikon', b);
      gbr('ikon-' + ikon + '-diam', 'b-terang', ik);
      gbr('ikon-' + ikon + '-aktif', 'b-gelap', ik);
      el('span', 'b-menuKiri__teks', b).textContent = d.teks;
      lapis('b-menuKiri__fokus', b);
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

    // penanda = batu sungai pipih, di bawah tulisan menu aktif; meluncur lalu memipih sekali saat tiba
    const penanda = gbr('menu-penanda', 'b-menuKiri__penanda', pohon);
    pohon.prepend(penanda);
    let y = null;
    function pindah(geser) {
      const b = butir[daftar.findIndex(d => d.id === aktif)];
      if (!b || !b.offsetParent) return;
      const baru = b.offsetTop + b.offsetHeight / 2 - 23;
      if (baru === y) return;
      const lama = y;
      y = baru;
      penanda.style.transform = `translateY(${y}px)`;
      if (geser && lama !== null) {
        gerak(penanda, [{ transform: `translateY(${lama}px)` }, { transform: `translateY(${y}px)` }], { duration: 320, easing: 'cubic-bezier(.4,0,.2,1)' });
        gerak(penanda, [{ scale: '1 1' }, { scale: '1 1', offset: .6 }, { scale: '1.02 .96', offset: .8 }, { scale: '1 1' }], { duration: 480 });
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
      y = null; pindah(false);
      if (dariPengguna && o.ubahCiut) o.ubahCiut(ciut);
    }
    tombolCiut.addEventListener('click', () => aturCiut(!ciut, true));
    const bawah = el('footer', 'b-menuKiri__bawah', akar);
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
    if (o.mati) akar.classList.add('b-menuKiri--mati');
    if (o.mati || o.kondisi === 'mati') [tombolCiut, ...butir].forEach(x => { x.disabled = true; });
    if (window.ResizeObserver) new ResizeObserver(() => pindah(false)).observe(pohon);
    return { el: akar, nilai: () => aktif, atur: id => pilih(id), ciut: () => ciut, aturCiut: v => aturCiut(v), toko: pilihToko };
  };

  /* ================= kotakGambar: kain tenda pada dua tiang ================= */
  B.kotakGambar = (wadah, o = {}) => {
    const mati = !!(o.mati || o.kondisi === 'mati');
    const besar = !!o.besar;
    const akar = el('button', 'b-kotakGambar' + (besar ? ' b-kotakGambar--besar' : ''), wadah, { type: 'button' });
    akar.style.height = (o.tinggi || (besar ? 172 : 108)) + 'px';
    akar.disabled = mati;
    bekukan(akar, 'kotakGambar', o);
    muat(['tenda-sentuh', 'tenda-tekan']);
    lapis('b-kotakGambar__tenda', akar);
    lapis('b-kotakGambar__bingkai', akar);
    gbr('tenda-puncak', 'b-kotakGambar__puncak', akar);
    const badan = el('span', 'b-kotakGambar__badan', akar);
    gbr('ikon-baju', 'b-kotakGambar__ikon', badan);
    el('span', 'b-kotakGambar__teks', badan).textContent = o.teks || '';
    if (o.ket) el('span', 'b-kotakGambar__ket', badan).textContent = o.ket;
    const gambar = el('img', 'b-kotakGambar__foto', akar, { alt: '', draggable: 'false' });
    const daun = gbr('kotak-daun', 'b-kotakGambar__daun', akar);
    lapis('b-kotakGambar__fokus', akar);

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
      gerak(daun, [{ opacity: 1, translate: '-14px -12px', rotate: '-40deg' }, { opacity: 1, translate: '0 0', rotate: '0deg', offset: .4 }, { opacity: 1, offset: .8 }, { opacity: 0 }], { duration: 900 });
      if (o.seret) o.seret(e.dataTransfer.files);
    });
    return { el: akar, nilai: () => sumber, atur };
  };

  /* ================= jalur: label kertas bertali ================= */
  B.jalur = (wadah, o = {}) => {
    const akar = el('div', 'b-jalur', wadah);
    bekukan(akar, 'jalur', o);
    lapis('b-jalur__label', akar);
    lapis('b-jalur__tali', akar);
    const teksEl = el('span', 'b-jalur__teks', akar);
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
  B.pemisah = (wadah, o = {}) => {
    const akar = el('div', 'b-pemisah', wadah, { role: 'separator' });
    bekukan(akar, 'pemisah', o);
    const titik = lapis('b-pemisah__titik', akar);
    if (!o.kondisi) gerak(titik, [{ scale: '0 1' }, { scale: '1 1' }], { duration: 420, easing: 'ease-out' });
    return { el: akar, nilai: () => 0, atur: () => {} };
  };
  B.lencana = (wadah, o = {}) => {
    const akar = el('span', 'b-lencana', wadah);
    bekukan(akar, 'lencana', o);
    lapis('b-lencana__badan', akar);
    const t = el('span', 'b-lencana__teks', akar);
    t.textContent = o.teks || '';
    return { el: akar, nilai: () => t.textContent, atur: v => { t.textContent = v; } };
  };

  /* ================= pesan: kertas tertancap ranting ================= */
  B.pesan = (wadah, o = {}) => {
    const akar = el('div', 'b-pesan', wadah);
    bekukan(akar, 'pesan', o);
    lapis('b-pesan__kertas', akar);
    gbr('pesan-daun', 'b-pesan__daun', akar);
    const t = el('p', 'b-pesan__teks', akar);
    const ranting = gbr('pesan-ranting', 'b-pesan__ranting', akar);
    let jenis = o.jenis === 'masalah' || o.masalah ? 'masalah' : 'biasa';
    function atur(v) {
      if (typeof v === 'string') v = { teks: v };
      v = v || {};
      if (v.jenis) jenis = v.jenis === 'masalah' ? 'masalah' : 'biasa';
      if (v.teks != null) t.textContent = v.teks;
      const m = jenis === 'masalah';
      akar.classList.toggle('b-pesan--masalah', m);
      akar.setAttribute('role', m ? 'alert' : 'status');
      if (!o.kondisi) gerak(akar, [{ translate: '0 -8px', opacity: 0 }, { translate: '0 0', opacity: 1 }], { duration: 240, easing: 'ease-out' });
    }
    atur({ teks: o.teks || '', jenis });
    return { el: akar, nilai: () => ({ teks: t.textContent, jenis }), atur };
  };

  /* ================= progres: jalan batu pijakan menuju pos jaga =================
     Delapan batu (ambang di kelipatan 1/8, jatuh tepat di kuartil); nyala = opasitas lapisan yang selalu ada. */
  const BATU = [[6, 70], [29, 65], [52, 70], [75, 62], [98, 66], [121, 58], [144, 62], [167, 55]];
  B.progres = (wadah, o = {}) => {
    const akar = el('div', 'b-progres', wadah, { role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-label': o.teks || 'Kemajuan' });
    const panggung = el('div', 'b-progres__panggung', akar);
    gbr('progres-jalan', 'b-progres__jalan', panggung);
    gbr('progres-pos', 'b-progres__sarang', panggung);
    const hangat = gbr('progres-lampu', 'b-progres__hangat', panggung);
    const nyala = BATU.map(([x, y]) => {
      const letak = { style: `left:${x}px;top:${y}px` };
      gbr('progres-batu', 'b-progres__batu', panggung, letak);
      return gbr('progres-batu-nyala', 'b-progres__batu b-progres__nyala', panggung, letak);
    });
    const persen = el('b', 'b-progres__angka', panggung);
    bekukan(akar, 'progres', o);
    const mati = !!(o.mati || o.kondisi === 'mati');
    const teks = el('div', 'b-progres__teks', akar);

    let v = null;
    function atur(baru) {
      baru = jepit(+baru || 0, 0, 1);
      const lama = v, p = Math.round(baru * 100);
      v = baru;
      const penuh = v >= 1;
      akar.setAttribute('aria-valuenow', p);
      akar.classList.toggle('is-jalan', !mati && v > 0 && !penuh);
      akar.classList.toggle('is-penuh', penuh);
      persen.textContent = p + '%';
      nyala.forEach((n, i) => { n.style.opacity = v >= (i + 1) / BATU.length - 1e-6 ? 1 : 0; });
      hangat.style.opacity = penuh ? 1 : 0;
      teks.textContent = o.teks || (penuh ? 'Selesai' : v <= 0 ? 'Menunggu antrian' : 'Sedang dikerjakan');
      if (lama !== null && lama !== v) {
        nyala.forEach((n, i) => {
          if (lama < (i + 1) / BATU.length - 1e-6 && v >= (i + 1) / BATU.length - 1e-6)
            gerak(n, [{ scale: '.6' }, { scale: '1.2', offset: .6 }, { scale: '1' }], { duration: 280 });
        });
        if (penuh) gerak(hangat, [{ scale: '.6', opacity: 0 }, { scale: '1.12', opacity: 1, offset: .65 }, { scale: '1' }], { duration: 480 });
        dispatchEvent(new CustomEvent('beruang-persen', { detail: v }));
        if (o.ubah) o.ubah(v);
      }
    }
    atur(o.nilai || 0);
    return { el: akar, nilai: () => v, atur };
  };
})();

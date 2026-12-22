// Grup B tema "Neo Brutalism" (Dinding Pasak): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.
// Skrip biasa (dibuka lewat file://). Rupa dari aset/b-*.svg (alat/neo/gen_b.py); JS hanya menata dan menggerakkan.
window.Neo = window.Neo || {};
(function () {
  'use strict';
  const N = window.Neo;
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
    if (o.kondisi) n.classList.add('n-' + nama + '--' + o.kondisi);
    if (o.mati) n.classList.add('n-' + nama + '--mati');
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
  // data-gerak="jenis besar periode fase" (data-tari: sama, hanya saat bekerja); data-kedip="4.3" / "-4.3"
  function hidupkan(n, bekerja) {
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
    const semua = [n.dataset.gerak, bekerja ? n.dataset.tari : ''].filter(Boolean).join(';');
    for (const bagian of semua.split(';')) {
      const [jenis, besar, periode, fase] = bagian.trim().split(/\s+/);
      if (!jenis) continue;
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

  /* ================= latar: dinding pasak, tiga balok gantung, Si Stabi ================= */
  const SUASANA = ['santai', 'kerja', 'selesai', 'masalah', 'sepi'];
  // gerak per suasana: [bola ungu, kubah stabilo]
  const AYUN = {
    santai: ['ayun 4 8 0', ''], kerja: ['ayun 2 3 0', ''], selesai: ['', ''], masalah: ['', 'ayun 1.5 4 0'], sepi: ['', ''],
  };
  N.latar = (wadah, o = {}) => {
    const akar = el('div', 'n-latar', wadah, { 'aria-hidden': 'true' });
    if (diam()) akar.classList.add('n-latar--diam');
    el('div', 'n-latar__papan', akar);
    el('div', 'n-latar__lantai', akar);
    gbr('latar-sapuan', 'n-latar__sapuan', akar);

    const pojok = el('div', 'n-latar__pojok', akar, { 'data-para': '6' });
    const gantung = el('div', 'n-latar__gantung', pojok);
    // tali bola ikut berayun bersama bolanya
    const bola = el('div', 'n-latar__bola', gantung);
    gbr('latar-tali-pendek', 'n-latar__tali n-latar__tali--bola', bola);
    gbr('latar-bulan', 'n-latar__bulan', bola);
    gbr('latar-tali-pendek', 'n-latar__tali n-latar__tali--kiri', gantung);
    gbr('latar-tali-pendek', 'n-latar__tali n-latar__tali--kanan', gantung);
    gbr('latar-tali-putus', 'n-latar__putus', gantung);
    const kubah = gbr('latar-kubah', 'n-latar__kubah', gantung);
    gbr('latar-tali-pendek', 'n-latar__tali n-latar__tali--batang', gantung);
    gbr('latar-batang', 'n-latar__batang', gantung);

    // jungkat-jungkit (sepi)
    gbr('latar-tumpu', 'n-latar__tumpu', pojok);
    gbr('latar-papanjungkit', 'n-latar__papanjungkit', pojok, { 'data-gerak': '' });

    gbr('latar-rak', 'n-latar__rak', pojok);
    gbr('latar-duduk', 'n-latar__duduk', pojok);
    const ban = el('div', 'n-latar__ban', pojok);
    gbr('latar-ban', 'n-latar__sabuk', ban);
    const garisBan = el('div', 'n-latar__garisban', ban);
    el('div', '', garisBan, { 'data-tari': 'geser 7 1.2 0' });
    const jalur = el('div', 'n-latar__jalurbalok', pojok);
    [0, 1, 2].forEach(i => gbr('latar-kotak', 'n-latar__kotak n-latar__kotak--' + i, jalur, { 'data-tari': 'lewat 76 1.9 0' }));
    gbr('latar-jatuh', 'n-latar__jatuh', pojok);
    gbr('latar-menara', 'n-latar__menara', pojok);
    gbr('latar-bendera', 'n-latar__bendera', pojok, { 'data-gerak': '' });
    const kilau = gbr('latar-kilau', 'n-latar__kilau', pojok, { 'data-gerak': '' });

    const stabi = el('div', 'n-latar__stabi n-stabi', pojok);
    const tubuh = el('div', 'n-stabi__tubuh', stabi, { 'data-tari': 'ngapung 3 1.1 0' });
    const bagian = (k, attr) => gbr('stabi-' + k, 'n-stabi__' + k, tubuh, attr);
    ['kaki-berdiri', 'kaki-silang', 'kaki-duduk', 'badan', 'ujung', 'tutup', 'topi'].forEach(k => bagian(k));
    bagian('mata', { 'data-kedip': '-4.3' });
    bagian('pupil', { 'data-lirik': '2', 'data-kedip': '-4.3' });
    bagian('kelopak', { 'data-kedip': '4.3' });
    ['mata-senang', 'mata-tidur', 'alis-kerja', 'alis-cemas', 'pipi', 'mulut', 'mulut-kerja', 'mulut-senang', 'mulut-cemas', 'mulut-tidur',
      'lengan-santai', 'lengan-kerja', 'lengan-selesai', 'lengan-masalah', 'lengan-sepi'].forEach(k => bagian(k));
    gbr('latar-z', 'n-latar__z', pojok, { 'data-gerak': '' });

    const lama = o.sepiSetelah ?? 60;
    let mode = o.suasana || (o.beku && o.beku.suasana) || 'santai', sebelum = 'santai', otomatis = false;
    let gerakAkhir = performance.now(), usai = 0;
    const paralaks = [...akar.querySelectorAll('[data-para]')];
    const pupil = [...akar.querySelectorAll('[data-lirik]')];
    const q = s => akar.querySelector('.n-latar__' + s);

    function pasang() {
      akar.dataset.suasana = mode;
      bola.dataset.gerak = AYUN[mode][0];
      kubah.dataset.gerak = AYUN[mode][1];
      q('papanjungkit').dataset.gerak = mode === 'sepi' ? 'ayun 4 12 0' : '';
      q('bendera').dataset.gerak = mode === 'selesai' ? 'ayun 4 1.6 0' : '';
      kilau.dataset.gerak = mode === 'selesai' ? 'denyut 0.14 1.2 0' : '';
      q('z').dataset.gerak = mode === 'sepi' ? 'ngapung 3 3 0' : '';
      akar.querySelectorAll('[data-gerak],[data-tari],[data-kedip]').forEach(n => hidupkan(n, mode === 'kerja'));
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

  /* ================= panel: kertas tergantung di dua pasak ================= */
  N.panel = (wadah, o = {}) => {
    const rupa = o.rupa === 'layar' ? 'layar' : 'biasa';
    const akar = el('section', 'n-panel n-panel--' + rupa, wadah);
    const badan = lapis('n-panel__badan', akar);
    gbr('panel-pasak', 'n-panel__pasak n-panel__pasak--kiri', akar);
    gbr('panel-pasak', 'n-panel__pasak n-panel__pasak--kanan', akar);
    const kepala = el('header', 'n-panel__kepala', akar);
    const judul = el('h2', 'n-panel__judul', kepala);
    judul.textContent = o.judul || '';
    const isi = el('div', 'n-panel__isi', akar);
    bekukan(akar, 'panel', o);
    // turun 6 px lalu duduk di pasaknya, sekali
    if (!o.kondisi) gerak(badan, [{ translate: '0 -6px', opacity: .4 }, { translate: '0 2px', opacity: 1, offset: .7 }, { translate: '0 0' }], { duration: 300, easing: 'ease-out' });
    return { el: akar, isi, nilai: () => judul.textContent, atur: v => { judul.textContent = v ?? ''; } };
  };

  /* ================= menu kiri: bilah papan gelap ================= */
  const IKON = ['beranda', 'antrian', 'pola', 'mockup', 'po', 'vector', 'upscale', 'konversi', 'toko', 'tampilan', 'lapor', 'tentang'];

  N.menuKiri = (wadah, o = {}) => {
    muat(['menu-sentuh', 'menu-tekan', 'menu-ciutsentuh', 'menu-ciuttekan', 'menu-ciutbtn-sentuh', 'menu-ciutbtn-tekan', 'menu-penanda-ciut']);
    const daftar = o.daftar || [];
    let aktif = o.aktif || (daftar[0] && daftar[0].id);
    let ciut = false;
    const akar = el('nav', 'n-menuKiri', wadah, { 'aria-label': 'Menu utama' });
    const alas = lapis('n-menuKiri__alas', akar);
    lapis('n-menuKiri__dasar', alas);
    lapis('n-menuKiri__tepi', alas);
    lapis('n-menuKiri__garis', alas);

    const atas = el('header', 'n-menuKiri__atas', akar);
    const logo = el('div', 'n-menuKiri__logo', atas);
    el('span', '', logo).textContent = 'IVY';
    lapis('n-menuKiri__titik', logo);
    const tombolCiut = el('button', 'n-menuKiri__ciut', atas, { type: 'button' });
    lapis('n-menuKiri__mukaciut', tombolCiut);
    lapis('n-menuKiri__fokus', tombolCiut);
    el('div', 'n-menuKiri__sub', atas).textContent = 'Asisten tim marketing';
    el('div', 'n-menuKiri__labeltoko', atas).textContent = 'TOKO AKTIF';
    const tempatToko = el('div', 'n-menuKiri__toko', atas);
    const toko = o.toko || ['LOOKCOOL'];
    const tokoAktif = typeof o.tokoAktif === 'number' ? toko[o.tokoAktif] : (o.tokoAktif || toko[0]);
    const gantiToko = v => { if (o.ubahToko) o.ubahToko(v); };
    let pilihToko;
    if (N.pilihanTurun) {
      pilihToko = N.pilihanTurun(tempatToko, { daftar: toko, aktif: typeof o.tokoAktif === 'number' ? o.tokoAktif : toko.indexOf(tokoAktif), label: 'Toko aktif', ubah: gantiToko });
    } else {
      const s = el('select', 'n-menuKiri__pilih', tempatToko, { 'aria-label': 'Toko aktif' });
      toko.forEach(t => { el('option', '', s).textContent = t; });
      s.value = tokoAktif;
      s.addEventListener('change', () => gantiToko(s.value));
      pilihToko = { el: s, nilai: () => s.value, atur: v => { s.value = v; } };
    }

    const gulung = el('div', 'n-menuKiri__gulung', akar);
    const pohon = el('div', 'n-menuKiri__pohon', gulung);
    // penanda dibuat sebelum butir supaya tergambar di bawah tulisannya
    const penanda = lapis('n-menuKiri__penanda', pohon);
    const butir = [];
    let grup = null;
    daftar.forEach((d, i) => {
      if (d.grup !== grup) {
        grup = d.grup;
        const p = el('div', 'n-menuKiri__papan', pohon);
        lapis('n-menuKiri__pelat', p);
        el('span', 'n-menuKiri__grup', p).textContent = grup;
      }
      const b = el('button', 'n-menuKiri__butir', pohon, { type: 'button', 'data-id': d.id, 'aria-label': d.teks });
      lapis('n-menuKiri__muka', b);
      const ikon = IKON.includes(d.ikon) ? d.ikon : IKON.includes(d.id) ? d.id : 'beranda';
      const ik = lapis('n-menuKiri__ikon', b);
      gbr('ikon-' + ikon + '-terang', 'n-terang', ik);
      gbr('ikon-' + ikon + '-gelap', 'n-gelap', ik);
      el('span', 'n-menuKiri__teks', b).textContent = d.teks;
      lapis('n-menuKiri__fokus', b);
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

    let y = null;
    function pindah(meluncur) {
      const b = butir[daftar.findIndex(d => d.id === aktif)];
      if (!b || !b.offsetParent) return;
      const baru = b.offsetTop - 3;
      if (baru === y) return;
      const lama = y;
      y = baru;
      penanda.style.transform = `translateY(${y}px)`;
      // balok meluncur, mendarat memipih, lalu pulih
      if (meluncur && lama !== null) gerak(penanda, [
        { transform: `translateY(${lama}px)`, scale: '1 1' },
        { transform: `translateY(${y}px)`, scale: '.97 1.1', offset: .6 },
        { transform: `translateY(${y + 2}px)`, scale: '1.04 .86', offset: .76 },
        { transform: `translateY(${y}px)`, scale: '1 1' }], { duration: 360, easing: 'ease-in-out' });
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
    const bawah = el('footer', 'n-menuKiri__bawah', akar);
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
    if (o.mati || o.kondisi === 'mati') [tombolCiut, ...butir].forEach(x => { x.disabled = true; });
    if (window.ResizeObserver) new ResizeObserver(() => pindah(false)).observe(pohon);
    return { el: akar, nilai: () => aktif, atur: id => pilih(id), ciut: () => ciut, aturCiut: v => aturCiut(v), toko: pilihToko };
  };

  /* ================= kotakGambar: cetakan baju berpasak ================= */
  N.kotakGambar = (wadah, o = {}) => {
    const mati = !!(o.mati || o.kondisi === 'mati');
    const besar = !!o.besar;
    const akar = el('button', 'n-kotakGambar' + (besar ? ' n-kotakGambar--besar' : ''), wadah, { type: 'button' });
    akar.style.height = (o.tinggi || (besar ? 172 : 108)) + 'px';
    akar.disabled = mati;
    bekukan(akar, 'kotakGambar', o);
    muat(['kotak-sentuh', 'kotak-tekan']);
    lapis('n-kotakGambar__papan', akar);
    lapis('n-kotakGambar__bingkai', akar);
    const badan = el('span', 'n-kotakGambar__badan', akar);
    const cetak = el('span', 'n-kotakGambar__cetak', badan);
    gbr('kotak-cetak', 'n-kotakGambar__lubang', cetak);
    const balokIkon = gbr('kotak-balok', 'n-kotakGambar__balok', cetak);
    el('span', 'n-kotakGambar__teks', badan).textContent = o.teks || '';
    if (o.ket) el('span', 'n-kotakGambar__ket', badan).textContent = o.ket;
    const gambar = el('img', 'n-kotakGambar__foto', akar, { alt: '', draggable: 'false' });
    ['ka', 'kn', 'ba', 'bn'].forEach(k => gbr('kotak-pasak', 'n-kotakGambar__pasak n-kotakGambar__pasak--' + k, akar));
    lapis('n-kotakGambar__fokus', akar);

    let sumber = null;
    function atur(v) {
      sumber = (v && v.gambar) || null;
      if (sumber) gambar.src = sumber; else gambar.removeAttribute('src');
      akar.classList.toggle('is-isi', !!sumber);
      if (sumber) gerak(gambar, [{ translate: '0 -18px', opacity: 0 }, { translate: '0 0', opacity: 1, offset: .55 }, { scale: '1.06 .92', offset: .72 }, { scale: '1 1' }], { duration: 380, easing: 'ease-in' });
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
      gerak(balokIkon, [{ translate: '0 -22px' }, { translate: '0 2px', scale: '1.15 .8', offset: .65 }, { translate: '0 0', scale: '1' }], { duration: 340, easing: 'ease-in' });
      if (o.seret) o.seret(e.dataTransfer.files);
    });
    return { el: akar, nilai: () => sumber, atur };
  };

  /* ================= jalur: pita label timbul ================= */
  N.jalur = (wadah, o = {}) => {
    const akar = el('div', 'n-jalur', wadah);
    bekukan(akar, 'jalur', o);
    lapis('n-jalur__pita', akar);
    const teksEl = el('span', 'n-jalur__teks', akar);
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
  N.pemisah = (wadah, o = {}) => {
    const akar = el('div', 'n-pemisah', wadah, { role: 'separator' });
    bekukan(akar, 'pemisah', o);
    lapis('n-pemisah__lubang', akar);
    return { el: akar, nilai: () => 0, atur: () => {} };
  };
  N.lencana = (wadah, o = {}) => {
    const akar = el('span', 'n-lencana', wadah);
    bekukan(akar, 'lencana', o);
    lapis('n-lencana__badan', akar);
    const t = el('span', 'n-lencana__teks', akar);
    t.textContent = o.teks || '';
    return { el: akar, nilai: () => t.textContent, atur: v => { t.textContent = v; } };
  };

  /* ================= pesan: kartu berpenjepit, stempel selesai ================= */
  N.pesan = (wadah, o = {}) => {
    const akar = el('div', 'n-pesan', wadah);
    bekukan(akar, 'pesan', o);
    lapis('n-pesan__kartu', akar);
    const t = el('p', 'n-pesan__teks', akar);
    gbr('pesan-penjepit', 'n-pesan__penjepit', akar);
    const cap = gbr('pesan-cap', 'n-pesan__cap', akar);
    gbr('pesan-lepas', 'n-pesan__lepas', akar);
    let jenis = o.jenis === 'masalah' || o.masalah ? 'masalah' : 'biasa';
    function atur(v) {
      if (typeof v === 'string') v = { teks: v };
      v = v || {};
      if (v.jenis) jenis = v.jenis === 'masalah' ? 'masalah' : 'biasa';
      if (v.teks != null) t.textContent = v.teks;
      const m = jenis === 'masalah';
      akar.classList.toggle('n-pesan--masalah', m);
      akar.setAttribute('role', m ? 'alert' : 'status');
      gerak(akar, [{ translate: '0 -14px', opacity: 0 }, { translate: '0 0', opacity: 1, offset: .6 }, { scale: '1.02 .93', offset: .78 }, { scale: '1 1' }], { duration: 340, easing: 'ease-in' });
      gerak(cap, [{ scale: '1.6', opacity: 0 }, { scale: '1.6', opacity: 0, offset: .5 }, { scale: '1', opacity: 1 }], { duration: 440, easing: 'ease-in' });
    }
    atur({ teks: o.teks || '', jenis });
    return { el: akar, nilai: () => ({ teks: t.textContent, jenis }), atur };
  };

  /* ================= progres: balok jatuh mengisi rak ================= */
  const WARNA_BALOK = ['stabilo', 'ungu', 'pink', 'biru', 'stabilo', 'ungu', 'pink', 'biru', 'stabilo', 'ungu'];
  N.progres = (wadah, o = {}) => {
    const akar = el('div', 'n-progres', wadah, { role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-label': o.teks || 'Kemajuan' });
    const panggung = el('div', 'n-progres__panggung', akar);
    lapis('n-progres__rak', panggung);
    lapis('n-progres__sekat', panggung);
    gbr('progres-pasak', 'n-progres__pasak n-progres__pasak--kiri', panggung);
    gbr('progres-pasak', 'n-progres__pasak n-progres__pasak--kanan', panggung);
    gbr('progres-label', 'n-progres__label', panggung);
    const persen = el('b', 'n-progres__angka', panggung);
    const mati = !!(o.mati || o.kondisi === 'mati');
    const balok = WARNA_BALOK.map((w, i) => {
      const b = lapis('n-progres__balok', panggung);
      b.style.borderImageSource = `url("aset/b-progres-balok-${mati ? 'mati' : w}.svg")`;
      b.style.left = `calc(10px + (100% - 24px) * ${(i % 5) / 5} + 2px)`;
      b.style.top = (i < 5 ? 118 : 72) + 'px';
      return b;
    });
    const cap = gbr('pesan-cap', 'n-progres__cap', panggung);
    bekukan(akar, 'progres', o);
    const teks = el('div', 'n-progres__teks', akar);

    let v = null;
    function atur(baru) {
      baru = jepit(+baru || 0, 0, 1);
      const lama = v, p = Math.round(baru * 100);
      v = baru;
      const penuh = v >= 1;
      akar.setAttribute('aria-valuenow', p);
      akar.classList.toggle('is-penuh', penuh);
      persen.textContent = p + '%';
      balok.forEach((b, i) => {
        const f = jepit(v * 10 - i, 0, 1); // 0 = belum ada, 1 = sudah duduk di rak
        b.style.translate = `0px ${(-(1 - f) * (i < 5 ? 62 : 26)).toFixed(1)}px`;
        b.style.opacity = f > 0 ? 1 : 0;
      });
      cap.style.opacity = penuh ? 1 : 0;
      teks.textContent = o.teks || (penuh ? 'Selesai' : v <= 0 ? 'Menunggu antrian' : 'Sedang dikerjakan');
      if (lama !== null && lama !== v) {
        if (penuh) {
          balok.forEach((b, i) => gerak(b, [{ scale: '1' }, { scale: '.94 1.14', offset: .4 }, { scale: '1.06 .9', offset: .7 }, { scale: '1' }], { duration: 360, delay: i * 45 }));
          gerak(cap, [{ scale: '1.8', opacity: 0 }, { scale: '1', opacity: 1 }], { duration: 300, easing: 'ease-in' });
        }
        if (o.ubah) o.ubah(v);
      }
    }
    atur(o.nilai || 0);
    return { el: akar, nilai: () => v, atur };
  };
})();

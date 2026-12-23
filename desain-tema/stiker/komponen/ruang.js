// Grup B tema "Lembar Stiker": menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.
// Skrip biasa (dibuka lewat file://). Rupa dari aset/b-*.svg (alat/stiker/gen_b.py); JS hanya menata dan menggerakkan.
window.Stiker = window.Stiker || {};
(function () {
  'use strict';
  const N = window.Stiker;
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
    if (o.kondisi) n.classList.add('s-' + nama + '--' + o.kondisi);
    if (o.mati) n.classList.add('s-' + nama + '--mati');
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

  /* ================= latar: pita atas kanan berisi stiker toko baju ================= */
  const SUASANA = ['santai', 'kerja', 'selesai', 'masalah', 'sepi'];
  N.latar = (wadah, o = {}) => {
    const akar = el('div', 's-latar', wadah, { 'aria-hidden': 'true' });
    if (diam()) akar.classList.add('s-latar--diam');
    el('div', 's-latar__papan', akar);
    el('div', 's-latar__lantai', akar);

    const pojok = el('div', 's-latar__pojok', akar, { 'data-para': '6' });
    const grup = k => el('div', 's-latar__grup s-latar__grup--' + k, pojok);
    const g = (induk, nama, kelas, attr) => gbr('latar-' + nama, 's-latar__' + (kelas || nama), induk, attr);
    // awan bermuka: badan + mata terbuka + mata tertutup (kedip)
    const awan = (induk, nama, muka, kedip) => {
      const a = el('div', 's-latar__awan', induk, { 'data-gerak': 'ngapung 2.5 5 0' });
      g(a, nama, 'badanawan');
      g(a, muka, 'muka', kedip ? { 'data-kedip': '-4.3' } : {});
      if (kedip) g(a, 'muka-kedip', 'muka s-latar__kedip', { 'data-kedip': '4.3' });
      return a;
    };

    const meja = el('div', 's-latar__grup s-latar__grup--meja', pojok);
    g(meja, 'gulungan', 'gulungan', { 'data-tari': 'ayun 7 1.2 0' });
    g(meja, 'gunting', 'gunting');

    const santai = grup('santai');
    g(santai, 'matahari', 'matahari', { 'data-gerak': 'ayun 8 6 0' });
    awan(santai, 'awan', 'muka', true);

    const kerja = grup('kerja');
    g(kerja, 'kain', 'kain', { 'data-tari': 'geser 6 1.1 0' });
    g(kerja, 'mesin', 'mesin', { 'data-tari': 'ngapung 1 0.5 0' });
    g(kerja, 'jarum', 'jarum', { 'data-tari': 'ngapung 3 0.4 0' });
    g(kerja, 'roda', 'roda', { 'data-tari': 'ayun 60 1.2 0' });

    const selesai = grup('selesai');
    ['a', 'b', 'c', 'd', 'a', 'b', 'c'].forEach((k, i) =>
      g(selesai, 'konfeti-' + k, 'konfeti s-latar__konfeti--' + i, { 'data-gerak': `ngapung 3 ${2 + i % 3 * .4} ${(i / 7).toFixed(2)}` }));
    g(selesai, 'bintang', 'bintang', { 'data-gerak': 'denyut 0.05 1.6 0' });

    const masalah = grup('masalah');
    [0, 1, 2].forEach(i => g(masalah, 'tetes', 'tetes s-latar__tetes--' + i, { 'data-gerak': `ngapung 4 1.4 ${(i * .33).toFixed(2)}` }));
    awan(masalah, 'awan-gelap', 'muka-cemas');

    const sepi = grup('sepi');
    g(sepi, 'bulan', 'bulan', { 'data-gerak': 'ayun 5 7 0' });
    awan(sepi, 'awan-tidur', 'muka-tidur');
    g(sepi, 'z', 'z', { 'data-gerak': 'ngapung 3 3 0' });

    const lama = o.sepiSetelah ?? 60;
    let mode = o.suasana || (o.beku && o.beku.suasana) || 'santai', sebelum = 'santai', otomatis = false;
    let gerakAkhir = performance.now(), usai = 0;
    const paralaks = [...akar.querySelectorAll('[data-para]')];

    function pasang() {
      akar.dataset.suasana = mode;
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

  /* ================= panel: kartu permen + satu stiker kancing ================= */
  N.panel = (wadah, o = {}) => {
    const rupa = o.rupa === 'layar' ? 'layar' : 'biasa';
    const akar = el('section', 's-panel s-panel--' + rupa, wadah);
    const badan = lapis('s-panel__badan', akar);
    gbr('panel-stiker', 's-panel__stiker', akar);
    const kepala = el('header', 's-panel__kepala', akar);
    const judul = el('h2', 's-panel__judul', kepala);
    judul.textContent = o.judul || '';
    const isi = el('div', 's-panel__isi', akar);
    bekukan(akar, 'panel', o);
    // menempel sekali: sedikit besar lalu rata
    if (!o.kondisi) gerak(badan, [{ scale: '1.02', opacity: .4 }, { scale: '.995', opacity: 1, offset: .7 }, { scale: '1' }], { duration: 300, easing: 'ease-out' });
    return { el: akar, isi, nilai: () => judul.textContent, atur: v => { judul.textContent = v ?? ''; } };
  };

  /* ================= menu kiri: lembar putih berisi stiker ================= */
  const IKON = ['beranda', 'antrian', 'pola', 'mockup', 'po', 'vector', 'upscale', 'konversi', 'toko', 'tampilan', 'lapor', 'tentang'];

  N.menuKiri = (wadah, o = {}) => {
    muat(['menu-sentuh', 'menu-tekan', 'menu-ciutsentuh', 'menu-ciuttekan', 'menu-ciutbtn-sentuh', 'menu-ciutbtn-tekan', 'menu-penanda-ciut']);
    const daftar = o.daftar || [];
    let aktif = o.aktif || (daftar[0] && daftar[0].id);
    let ciut = false;
    const akar = el('nav', 's-menuKiri', wadah, { 'aria-label': 'Menu utama' });
    const alas = lapis('s-menuKiri__alas', akar);
    lapis('s-menuKiri__dasar', alas);
    lapis('s-menuKiri__titik', alas);
    lapis('s-menuKiri__tepi', alas);
    lapis('s-menuKiri__garis', alas);

    const atas = el('header', 's-menuKiri__atas', akar);
    const logo = el('div', 's-menuKiri__logo', atas);
    el('span', '', logo).textContent = 'IVY';
    const tombolCiut = el('button', 's-menuKiri__ciut', atas, { type: 'button' });
    lapis('s-menuKiri__mukaciut', tombolCiut);
    lapis('s-menuKiri__fokus', tombolCiut);
    el('div', 's-menuKiri__sub', atas).textContent = 'Asisten tim marketing';
    el('div', 's-menuKiri__labeltoko', atas).textContent = 'TOKO AKTIF';
    const tempatToko = el('div', 's-menuKiri__toko', atas);
    const toko = o.toko || ['LOOKCOOL'];
    const tokoAktif = typeof o.tokoAktif === 'number' ? toko[o.tokoAktif] : (o.tokoAktif || toko[0]);
    const gantiToko = v => { if (o.ubahToko) o.ubahToko(v); };
    let pilihToko;
    if (N.pilihanTurun) {
      pilihToko = N.pilihanTurun(tempatToko, { daftar: toko, aktif: typeof o.tokoAktif === 'number' ? o.tokoAktif : toko.indexOf(tokoAktif), label: 'Toko aktif', ubah: gantiToko });
    } else {
      const s = el('select', 's-menuKiri__pilih', tempatToko, { 'aria-label': 'Toko aktif' });
      toko.forEach(t => { el('option', '', s).textContent = t; });
      s.value = tokoAktif;
      s.addEventListener('change', () => gantiToko(s.value));
      pilihToko = { el: s, nilai: () => s.value, atur: v => { s.value = v; } };
    }

    const gulung = el('div', 's-menuKiri__gulung', akar);
    const pohon = el('div', 's-menuKiri__pohon', gulung);
    // penanda dibuat sebelum butir supaya tergambar di bawah tulisannya
    const penanda = lapis('s-menuKiri__penanda', pohon);
    const butir = [];
    let grup = null;
    daftar.forEach((d, i) => {
      if (d.grup !== grup) {
        grup = d.grup;
        const p = el('div', 's-menuKiri__papan', pohon);
        lapis('s-menuKiri__pelat', p);
        el('span', 's-menuKiri__grup', p).textContent = grup;
      }
      const b = el('button', 's-menuKiri__butir', pohon, { type: 'button', 'data-id': d.id, 'aria-label': d.teks });
      lapis('s-menuKiri__muka', b);
      const ikon = IKON.includes(d.ikon) ? d.ikon : IKON.includes(d.id) ? d.id : 'beranda';
      const ik = lapis('s-menuKiri__ikon', b);
      gbr('ikon-' + ikon, '', ik);
      el('span', 's-menuKiri__teks', b).textContent = d.teks;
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

    let y = null;
    function pindah(meluncur) {
      const b = butir[daftar.findIndex(d => d.id === aktif)];
      if (!b || !b.offsetParent) return;
      const baru = b.offsetTop - 3;
      if (baru === y) return;
      const lama = y;
      y = baru;
      penanda.style.transform = `translateY(${y}px)`;
      // pil meluncur, mendarat memipih, lalu pulih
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
    if (o.mati || o.kondisi === 'mati') [tombolCiut, ...butir].forEach(x => { x.disabled = true; });
    if (window.ResizeObserver) new ResizeObserver(() => pindah(false)).observe(pohon);
    return { el: akar, nilai: () => aktif, atur: id => pilih(id), ciut: () => ciut, aturCiut: v => aturCiut(v), toko: pilihToko };
  };

  /* ================= kotakGambar: tempat menempel stiker ================= */
  N.kotakGambar = (wadah, o = {}) => {
    const mati = !!(o.mati || o.kondisi === 'mati');
    const besar = !!o.besar;
    const akar = el('button', 's-kotakGambar' + (besar ? ' s-kotakGambar--besar' : ''), wadah, { type: 'button' });
    akar.style.height = (o.tinggi || (besar ? 172 : 108)) + 'px';
    akar.disabled = mati;
    bekukan(akar, 'kotakGambar', o);
    muat(['kotak-sentuh', 'kotak-tekan']);
    lapis('s-kotakGambar__papan', akar);
    ['a', 'b', 'l', 'r'].forEach(k => lapis('s-kotakGambar__tepi s-kotakGambar__tepi--' + k, akar));
    lapis('s-kotakGambar__bingkai', akar);
    const badan = el('span', 's-kotakGambar__badan', akar);
    const cetak = el('span', 's-kotakGambar__cetak', badan);
    const kaos = gbr(mati ? 'kotak-kaos-mati' : 'kotak-kaos', 's-kotakGambar__kaos', cetak);
    el('span', 's-kotakGambar__teks', badan).textContent = o.teks || '';
    if (o.ket) el('span', 's-kotakGambar__ket', badan).textContent = o.ket;
    const gambar = el('img', 's-kotakGambar__foto', akar, { alt: '', draggable: 'false' });
    lapis('s-kotakGambar__fokus', akar);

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
      gerak(kaos, [{ translate: '0 -22px' }, { translate: '0 2px', scale: '1.15 .8', offset: .65 }, { translate: '0 0', scale: '1' }], { duration: 340, easing: 'ease-in' });
      if (o.seret) o.seret(e.dataTransfer.files);
    });
    return { el: akar, nilai: () => sumber, atur };
  };

  /* ================= jalur: label tinta ================= */
  N.jalur = (wadah, o = {}) => {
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
  N.pemisah = (wadah, o = {}) => {
    const akar = el('div', 's-pemisah', wadah, { role: 'separator' });
    bekukan(akar, 'pemisah', o);
    lapis('s-pemisah__lubang', akar);
    return { el: akar, nilai: () => 0, atur: () => {} };
  };
  N.lencana = (wadah, o = {}) => {
    const akar = el('span', 's-lencana', wadah);
    bekukan(akar, 'lencana', o);
    lapis('s-lencana__badan', akar);
    const t = el('span', 's-lencana__teks', akar);
    t.textContent = o.teks || '';
    return { el: akar, nilai: () => t.textContent, atur: v => { t.textContent = v; } };
  };

  /* ================= pesan: kartu hijau bintang / koral awan menangis ================= */
  N.pesan = (wadah, o = {}) => {
    const akar = el('div', 's-pesan', wadah);
    bekukan(akar, 'pesan', o);
    lapis('s-pesan__kartu', akar);
    const t = el('p', 's-pesan__teks', akar);
    const cap = gbr('pesan-bintang', 's-pesan__cap', akar);
    gbr('pesan-awan', 's-pesan__lepas', akar);
    let jenis = o.jenis === 'masalah' || o.masalah ? 'masalah' : 'biasa';
    function atur(v) {
      if (typeof v === 'string') v = { teks: v };
      v = v || {};
      if (v.jenis) jenis = v.jenis === 'masalah' ? 'masalah' : 'biasa';
      if (v.teks != null) t.textContent = v.teks;
      const m = jenis === 'masalah';
      akar.classList.toggle('s-pesan--masalah', m);
      akar.setAttribute('role', m ? 'alert' : 'status');
      gerak(akar, [{ translate: '0 -14px', opacity: 0 }, { translate: '0 0', opacity: 1, offset: .6 }, { scale: '1.02 .93', offset: .78 }, { scale: '1 1' }], { duration: 340, easing: 'ease-in' });
      gerak(cap, [{ scale: '1.6', opacity: 0 }, { scale: '1.6', opacity: 0, offset: .5 }, { scale: '1', opacity: 1 }], { duration: 440, easing: 'ease-in' });
    }
    atur({ teks: o.teks || '', jenis });
    return { el: akar, nilai: () => ({ teks: t.textContent, jenis }), atur };
  };

  /* ================= progres: dachshund bersweater memanjang di atas pita ukur ================= */
  // Semua letak dihitung CSS dari --v (0..1) sehingga benar di lebar berapa pun.
  N.progres = (wadah, o = {}) => {
    const akar = el('div', 's-progres', wadah, { role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-label': o.teks || 'Kemajuan' });
    const panggung = el('div', 's-progres__panggung', akar);
    lapis('s-progres__pita', panggung);
    lapis('s-progres__garis', panggung);
    // semua tepi putih di bawah semua isi, supaya tidak memotong garis bagian lain
    gbr('anjing-ekor-alas', 's-progres__ekor', panggung);
    const kepalaAlas = gbr('anjing-kepala-alas', 's-progres__kepala', panggung);
    lapis('s-progres__badanalas', panggung);
    gbr('anjing-ekor', 's-progres__ekor', panggung);
    lapis('s-progres__badan', panggung);
    gbr('anjing-manset', 's-progres__manset', panggung);
    const kepala = gbr('anjing-kepala', 's-progres__kepala s-progres__kepala--biasa', panggung);
    const senang = gbr('anjing-kepala-senang', 's-progres__kepala s-progres__kepala--senang', panggung);
    gbr('progres-tulang', 's-progres__label', panggung);
    const persen = el('b', 's-progres__angka', panggung);
    const cap = gbr('progres-bintang', 's-progres__cap', panggung);
    bekukan(akar, 'progres', o);
    const teks = el('div', 's-progres__teks', akar);

    let v = null;
    function atur(baru) {
      baru = jepit(+baru || 0, 0, 1);
      const lama = v, p = Math.round(baru * 100);
      v = baru;
      const penuh = v >= 1;
      akar.setAttribute('aria-valuenow', p);
      akar.classList.toggle('is-penuh', penuh);
      persen.textContent = p + '%';
      akar.style.setProperty('--v', v);
      teks.textContent = o.teks || (penuh ? 'Selesai' : v <= 0 ? 'Menunggu antrian' : 'Sedang dikerjakan');
      if (lama !== null && lama !== v) {
        if (penuh) {
          [kepalaAlas, kepala, senang].forEach(n => gerak(n, [{ translate: '0 0' }, { translate: '0 -6px', offset: .4 }, { translate: '0 0' }], { duration: 340 }));
          gerak(cap, [{ scale: '1.6', opacity: 0 }, { scale: '1', opacity: 1 }], { duration: 300, easing: 'ease-in' });
        }
        if (o.ubah) o.ubah(v);
      }
    }
    atur(o.nilai || 0);
    return { el: akar, nilai: () => v, atur };
  };
})();

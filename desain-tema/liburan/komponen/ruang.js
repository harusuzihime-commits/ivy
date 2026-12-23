// Grup B tema "Pinguin Liburan": menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.
// Skrip biasa (dibuka lewat file://). Rupa dari aset/b-*.svg (alat/liburan/gen_b.py); JS hanya menata dan menggerakkan.
window.Liburan = window.Liburan || {};
(function () {
  'use strict';
  const N = window.Liburan;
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
    if (o.kondisi) n.classList.add('l-' + nama + '--' + o.kondisi);
    if (o.mati) n.classList.add('l-' + nama + '--mati');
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
    // lapisan yang disembunyikan suasana tidak dianimasikan (hemat, dan opasitasnya tetap 0)
    if (getComputedStyle(n).opacity === '0') return;
    const kedip = +n.dataset.kedip;
    if (kedip) {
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

  /* ================= latar: putih bersih, jendela langit di pita kanan atas ================= */
  const SUASANA = ['santai', 'kerja', 'selesai', 'masalah', 'sepi'];
  // gerak tiap lapisan per suasana (format data-gerak); lapisan yang tidak disebut diam
  const GERAK = {
    santai: { 'blk-santai': 'geser 7 6 0', 'dpn-santai': 'geser 9 4.4 .5', surf: 'ngapung 2 2.8 0;ayun 2 4 0', pesawat: 'ngapung 2 4 0' },
    kerja: { 'blk-kerja': 'geser 14 2.6 0', 'dpn-kerja': 'geser 16 1.8 .5', gesit: 'ngapung 4 1.3 0;ayun 4 1.3 .25', pesawat: 'geser 16 2.6 0;ngapung 3 1.3 0' },
    selesai: { 'blk-santai': 'geser 7 6 0', 'dpn-santai': 'geser 9 4.4 .5', hore: 'ngapung 3 1.1 0', besar: 'ayun 9 3 0', pesawat: 'ayun 6 2.4 0' },
    masalah: { 'blk-masalah': 'geser 10 3 0', 'dpn-masalah': 'geser 12 2.4 .5', payung: 'ayun 3 3 0', hujan: 'ngapung 3 0.7 0' },
    sepi: { 'blk-sepi': 'geser 3 9 0', 'dpn-sepi': 'geser 4 7 .5', tidur: 'ngapung 1.5 4.5 0;ayun 2 6 0', z: 'ngapung 3 3 0' },
  };
  N.latar = (wadah, o = {}) => {
    const akar = el('div', 'l-latar', wadah, { 'aria-hidden': 'true' });
    if (diam()) akar.classList.add('l-latar--diam');
    el('div', 'l-latar__putih', akar);
    const pojok = el('div', 'l-latar__pojok', akar, { 'data-para': '5' });
    const benda = {};
    const b = (kunci, aset, kelas, induk = pojok) => (benda[kunci] = gbr(aset, 'l-latar__' + kelas, induk, { 'data-gerak': '' }));
    b('bayang', 'latar-bayang', 'bayang');
    SUASANA.forEach(s => b('langit-' + s, 'latar-langit-' + s, 'langit l-latar__langit--' + s));
    b('kecil', 'latar-matahari-kecil', 'kecil');
    b('besar', 'latar-matahari-besar', 'besar');
    const laut = el('div', 'l-latar__laut', pojok);
    ['santai', 'kerja', 'masalah', 'sepi'].forEach(s => {
      b('blk-' + s, 'latar-ombak-' + s + '-blk', 'ombak l-latar__ombak--' + s, laut);
      b('dpn-' + s, 'latar-ombak-' + s + '-dpn', 'ombak l-latar__ombak--' + s, laut);
    });
    b('hujan', 'latar-hujan', 'hujan', laut);
    b('bingkai', 'latar-bingkai', 'bingkai');
    ['surf', 'gesit', 'hore', 'payung', 'tidur'].forEach(k => b(k, 'latar-' + k, 'pinguin l-latar__' + k));
    b('jejak', 'latar-jejak', 'jejak');
    b('pesawat', 'latar-pesawat', 'pesawat');
    b('z', 'latar-z', 'z');

    const lama = o.sepiSetelah ?? 60;
    let mode = o.suasana || (o.beku && o.beku.suasana) || 'santai', sebelum = 'santai', otomatis = false;
    let gerakAkhir = performance.now(), usai = 0;

    function pasang() {
      akar.dataset.suasana = mode;
      for (const k in benda) benda[k].dataset.gerak = GERAK[mode][k] || '';
      for (const k in benda) hidupkan(benda[k], mode === 'kerja');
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
      const dx = jepit(kursor.x / innerWidth * 2 - 1, -1, 1), dy = jepit(kursor.y / innerHeight * 2 - 1, -1, 1), p = +pojok.dataset.para;
      pojok.style.transform = `translate(${(dx * p).toFixed(1)}px,${(dy * p).toFixed(1)}px)`;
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

  /* ================= panel: kartu abu-putih rata, satu stempel paspor pudar ================= */
  N.panel = (wadah, o = {}) => {
    const rupa = o.rupa === 'layar' ? 'layar' : 'biasa';
    const akar = el('section', 'l-panel l-panel--' + rupa, wadah);
    const badan = lapis('l-panel__badan', akar);
    gbr('panel-cap', 'l-panel__cap', akar);
    const kepala = el('header', 'l-panel__kepala', akar);
    const judul = el('h2', 'l-panel__judul', kepala);
    judul.textContent = o.judul || '';
    const isi = el('div', 'l-panel__isi', akar);
    bekukan(akar, 'panel', o);
    if (!o.kondisi) gerak(badan, [{ translate: '0 6px', opacity: .4 }, { translate: '0 0', opacity: 1 }], { duration: 260, easing: 'ease-out' });
    return { el: akar, isi, nilai: () => judul.textContent, atur: v => { judul.textContent = v ?? ''; } };
  };

  /* ================= menu kiri: papan jadwal hitam ================= */
  const IKON = ['beranda', 'antrian', 'pola', 'mockup', 'po', 'vector', 'upscale', 'konversi', 'toko', 'tampilan', 'lapor', 'tentang'];

  N.menuKiri = (wadah, o = {}) => {
    muat(['menu-sentuh', 'menu-tekan', 'menu-ciutsentuh', 'menu-ciuttekan', 'menu-ciutbtn-sentuh', 'menu-ciutbtn-tekan', 'menu-penanda-ciut']);
    const daftar = o.daftar || [];
    let aktif = o.aktif || (daftar[0] && daftar[0].id);
    let ciut = false;
    const akar = el('nav', 'l-menuKiri', wadah, { 'aria-label': 'Menu utama' });
    const alas = lapis('l-menuKiri__alas', akar);
    lapis('l-menuKiri__dasar', alas);
    lapis('l-menuKiri__garis', alas);
    lapis('l-menuKiri__takik l-menuKiri__takik--kiri', alas);
    lapis('l-menuKiri__takik l-menuKiri__takik--kanan', alas);

    const atas = el('header', 'l-menuKiri__atas', akar);
    const logo = el('div', 'l-menuKiri__logo', atas);
    el('span', '', logo).textContent = 'IVY';
    lapis('l-menuKiri__titik', logo);
    const tombolCiut = el('button', 'l-menuKiri__ciut', atas, { type: 'button' });
    lapis('l-menuKiri__mukaciut', tombolCiut);
    lapis('l-menuKiri__fokus', tombolCiut);
    el('div', 'l-menuKiri__sub', atas).textContent = 'Asisten tim marketing';
    el('div', 'l-menuKiri__labeltoko', atas).textContent = 'TOKO AKTIF';
    const tempatToko = el('div', 'l-menuKiri__toko', atas);
    const toko = o.toko || ['LOOKCOOL'];
    const tokoAktif = typeof o.tokoAktif === 'number' ? toko[o.tokoAktif] : (o.tokoAktif || toko[0]);
    const gantiToko = v => { if (o.ubahToko) o.ubahToko(v); };
    let pilihToko;
    if (N.pilihanTurun) {
      pilihToko = N.pilihanTurun(tempatToko, { daftar: toko, aktif: typeof o.tokoAktif === 'number' ? o.tokoAktif : toko.indexOf(tokoAktif), label: 'Toko aktif', ubah: gantiToko });
    } else {
      const s = el('select', 'l-menuKiri__pilih', tempatToko, { 'aria-label': 'Toko aktif' });
      toko.forEach(t => { el('option', '', s).textContent = t; });
      s.value = tokoAktif;
      s.addEventListener('change', () => gantiToko(s.value));
      pilihToko = { el: s, nilai: () => s.value, atur: v => { s.value = v; } };
    }

    const gulung = el('div', 'l-menuKiri__gulung', akar);
    const pohon = el('div', 'l-menuKiri__pohon', gulung);
    // penanda dibuat sebelum butir supaya tergambar di bawah tulisannya
    const penanda = lapis('l-menuKiri__penanda', pohon);
    const butir = [];
    let grup = null;
    daftar.forEach((d, i) => {
      if (d.grup !== grup) {
        grup = d.grup;
        const p = el('div', 'l-menuKiri__papan', pohon);
        lapis('l-menuKiri__pelat', p);
        el('span', 'l-menuKiri__grup', p).textContent = grup;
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

    let y = null;
    function pindah(meluncur) {
      const b = butir[daftar.findIndex(d => d.id === aktif)];
      if (!b || !b.offsetParent) return;
      const baru = b.offsetTop - 3;
      if (baru === y) return;
      const lama = y;
      y = baru;
      penanda.style.transform = `translateY(${y}px)`;
      // pil kuning meluncur, sedikit melar di tengah jalan
      if (meluncur && lama !== null) gerak(penanda, [
        { transform: `translateY(${lama}px)`, scale: '1 1' },
        { transform: `translateY(${(lama + y) / 2}px)`, scale: '.96 1.12', offset: .5 },
        { transform: `translateY(${y}px)`, scale: '1 1' }], { duration: 300, easing: 'ease-in-out' });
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
    const bawah = el('footer', 'l-menuKiri__bawah', akar);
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

  /* ================= kotakGambar: kamera polaroid pink (besar), bingkai foto (kecil) ================= */
  N.kotakGambar = (wadah, o = {}) => {
    const mati = !!(o.mati || o.kondisi === 'mati');
    const besar = !!o.besar;
    const akar = el('button', 'l-kotakGambar' + (besar ? ' l-kotakGambar--besar' : ''), wadah, { type: 'button' });
    akar.style.height = (o.tinggi || (besar ? 172 : 108)) + 'px';
    akar.disabled = mati;
    bekukan(akar, 'kotakGambar', o);
    muat(['kotak-sentuh', 'kotak-tekan']);
    lapis('l-kotakGambar__papan', akar);
    lapis('l-kotakGambar__bingkai', akar);
    const badan = el('span', 'l-kotakGambar__badan', akar);
    const cetak = el('span', 'l-kotakGambar__cetak', badan);
    const akhiran = mati ? '-mati' : '';
    // foto di belakang kamera: saat disentuh keluar lebih panjang
    const lembar = gbr((besar ? 'kotak-foto' : 'kotak-kecil') + akhiran, 'l-kotakGambar__lubang', cetak);
    if (besar) gbr('kotak-kamera' + akhiran, 'l-kotakGambar__balok', cetak);
    el('span', 'l-kotakGambar__teks', badan).textContent = o.teks || '';
    if (o.ket) el('span', 'l-kotakGambar__ket', badan).textContent = o.ket;
    const gambar = el('img', 'l-kotakGambar__foto', akar, { alt: '', draggable: 'false' });
    lapis('l-kotakGambar__fokus', akar);

    let sumber = null;
    function atur(v) {
      sumber = (v && v.gambar) || null;
      if (sumber) gambar.src = sumber; else gambar.removeAttribute('src');
      akar.classList.toggle('is-isi', !!sumber);
      if (sumber) gerak(gambar, [{ translate: '0 16px', opacity: 0 }, { translate: '0 0', opacity: 1 }], { duration: 320, easing: 'ease-out' });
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
      gerak(lembar, [{ translate: '0 20px' }, { translate: '0 0' }], { duration: 300, easing: 'ease-in' });
      if (o.seret) o.seret(e.dataTransfer.files);
    });
    return { el: akar, nilai: () => sumber, atur };
  };

  /* ================= jalur: label koper ================= */
  N.jalur = (wadah, o = {}) => {
    const akar = el('div', 'l-jalur', wadah);
    bekukan(akar, 'jalur', o);
    lapis('l-jalur__pita', akar);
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

  /* ================= pemisah, lencana ================= */
  N.pemisah = (wadah, o = {}) => {
    const akar = el('div', 'l-pemisah', wadah, { role: 'separator' });
    bekukan(akar, 'pemisah', o);
    lapis('l-pemisah__lubang', akar);
    return { el: akar, nilai: () => 0, atur: () => {} };
  };
  N.lencana = (wadah, o = {}) => {
    const akar = el('span', 'l-lencana', wadah);
    bekukan(akar, 'lencana', o);
    lapis('l-lencana__badan', akar);
    const t = el('span', 'l-lencana__teks', akar);
    t.textContent = o.teks || '';
    return { el: akar, nilai: () => t.textContent, atur: v => { t.textContent = v; } };
  };

  /* ================= pesan: halaman paspor berstempel ================= */
  N.pesan = (wadah, o = {}) => {
    const akar = el('div', 'l-pesan', wadah);
    bekukan(akar, 'pesan', o);
    lapis('l-pesan__kartu', akar);
    const t = el('p', 'l-pesan__teks', akar);
    gbr('pesan-pita', 'l-pesan__penjepit', akar);
    const cap = gbr('pesan-cap', 'l-pesan__cap', akar);
    gbr('pesan-lepas', 'l-pesan__lepas', akar);
    let jenis = o.jenis === 'masalah' || o.masalah ? 'masalah' : 'biasa';
    function atur(v) {
      if (typeof v === 'string') v = { teks: v };
      v = v || {};
      if (v.jenis) jenis = v.jenis === 'masalah' ? 'masalah' : 'biasa';
      if (v.teks != null) t.textContent = v.teks;
      const m = jenis === 'masalah';
      akar.classList.toggle('l-pesan--masalah', m);
      akar.setAttribute('role', m ? 'alert' : 'status');
      gerak(akar, [{ translate: '0 -14px', opacity: 0 }, { translate: '0 0', opacity: 1, offset: .6 }, { scale: '1.02 .93', offset: .78 }, { scale: '1 1' }], { duration: 340, easing: 'ease-in' });
      gerak(cap, [{ scale: '1.6', opacity: 0 }, { scale: '1.6', opacity: 0, offset: .5 }, { scale: '1', opacity: 1 }], { duration: 440, easing: 'ease-in' });
    }
    atur({ teks: o.teks || '', jenis });
    return { el: akar, nilai: () => ({ teks: t.textContent, jenis }), atur };
  };

  /* ================= progres: pinguin berselancar, laut terisi dari kiri ================= */
  N.progres = (wadah, o = {}) => {
    const akar = el('div', 'l-progres', wadah, { role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-label': o.teks || 'Kemajuan' });
    const panggung = el('div', 'l-progres__panggung', akar);
    const mati = !!(o.mati || o.kondisi === 'mati');
    const x = mati ? '-mati' : '';
    lapis('l-progres__langit', panggung);
    gbr('progres-awan', 'l-progres__awan', panggung);
    gbr('progres-matahari', 'l-progres__matahari', panggung);
    const air = lapis('l-progres__air', panggung);
    const puncak = lapis('l-progres__puncak', panggung);
    const arus = lapis('l-progres__arus', panggung);
    lapis('l-progres__bingkai', panggung);
    gbr('progres-bendera', 'l-progres__bendera', panggung);
    const buih = gbr('progres-buih', 'l-progres__buih', panggung);
    const surf = gbr(mati ? 'progres-diam' : 'progres-surf', 'l-progres__surf', panggung);
    const hore = gbr('progres-hore', 'l-progres__surf l-progres__hore', panggung);
    lapis('l-progres__label', panggung);
    const persen = el('b', 'l-progres__angka', panggung);
    const cap = gbr('progres-cap', 'l-progres__cap', panggung);
    bekukan(akar, 'progres', o);
    const teks = el('div', 'l-progres__teks', akar);
    muat(['progres-hore']);

    let v = null;
    function atur(baru) {
      baru = jepit(+baru || 0, 0, 1);
      const lama = v, p = Math.round(baru * 100);
      v = baru;
      const penuh = v >= 1;
      akar.setAttribute('aria-valuenow', p);
      akar.classList.toggle('is-penuh', penuh);
      akar.classList.toggle('is-nol', v <= 0);
      persen.textContent = p + '%';
      // semua posisi linear terhadap lebar (dibaca kulit.py): pusat peselancar = 46 + (lebar - 124) * v
      const ikut = a => `calc(${a}px + (100% - 124px) * ${v.toFixed(4)})`;
      const lebar = penuh ? 'calc(100% - 2px)' : ikut(60);
      air.style.width = puncak.style.width = lebar;
      arus.style.width = penuh ? 'calc(100% - 24px)' : ikut(40);
      surf.style.left = hore.style.left = ikut(4);
      buih.style.left = ikut(-6);
      teks.textContent = o.teks || (penuh ? 'Selesai' : v <= 0 ? 'Menunggu antrian' : 'Sedang dikerjakan');
      if (lama !== null && lama !== v) {
        if (penuh) {
          gerak(hore, [{ translate: '0 0' }, { translate: '0 -16px', offset: .4 }, { translate: '0 2px', offset: .75 }, { translate: '0 0' }], { duration: 480, delay: 260 });
          gerak(cap, [{ scale: '1.8', opacity: 0 }, { scale: '1', opacity: 1 }], { duration: 300, easing: 'ease-in' });
        }
        if (o.ubah) o.ubah(v);
      }
    }
    atur(o.nilai || 0);
    return { el: akar, nilai: () => v, atur };
  };
})();

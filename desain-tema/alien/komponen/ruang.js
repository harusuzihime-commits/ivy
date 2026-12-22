// Grup B tema "Stasiun Alien": menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.
// Skrip biasa (dibuka lewat file://). Rupa dari aset/b-*.svg (alat/alien/gen_b.py); JS hanya menata dan menggerakkan.
window.Alien = window.Alien || {};
(function () {
  'use strict';
  const K = window.Alien;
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
    if (o.kondisi) n.classList.add('a-' + nama + '--' + o.kondisi);
    if (o.mati) n.classList.add('a-' + nama + '--mati');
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
    // yang disembunyikan suasana selalu lewat induknya, jadi animasi opasitas di daun aman
    const kedip = +n.dataset.kedip;
    if (kedip) {
      const t = Math.abs(kedip) * 1000, q = 1 - 140 / t, a = kedip > 0 ? 0 : 1;
      jalan([{ opacity: a, offset: 0 }, { opacity: a, offset: q }, { opacity: 1 - a, offset: q }, { opacity: 1 - a, offset: 1 }], { duration: t, iterations: Infinity });
    }
    // rumus sama dengan Ivy (src/kulit.rs): sinus di sekitar posisi diam, fase dalam pecahan periode
    for (const bagian of [n.dataset.gerak, kerja && n.dataset.tari].filter(Boolean).join(';').split(';')) {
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

  /* ================= latar: Halte Jemput Fajar ================= */
  // gerak piring per suasana
  const GERAK_PIRING = { santai: 'ngapung 3 6 0', kerja: 'ngapung 2 1.8 0', selesai: 'ngapung 2 3.2 0', masalah: '', sepi: '' };
  K.latar = (wadah, o = {}) => {
    const akar = el('div', 'a-latar', wadah, { 'aria-hidden': 'true' });
    if (diam()) akar.classList.add('a-latar--diam');
    const g = (kelas, induk, attr) => el('div', kelas, induk, attr);
    const img = (nama, kelas, induk, attr) => gbr('latar-' + nama, kelas, induk, attr);
    ['fajar', 'selesai', 'masalah', 'sepi'].forEach(k => g('a-latar__langit a-latar__langit--' + k, akar));

    // jauh: planet, bulan, bintang jatuh, matahari, bukit meja
    const jauh = g('a-latar__lapis', akar, { 'data-para': '4' });
    img('planet', 'a-latar__planet', jauh);
    const bulan = g('a-latar__lapis a-latar__bulan', jauh);
    img('bulan', 'a-latar__bulan1', bulan);
    img('bulan-kecil', 'a-latar__bulan2', bulan);
    img('bintang', 'a-latar__bintang', bulan, { 'data-kedip': '20' });
    img('matahari', 'a-latar__matahari', akar);
    g('a-latar__bukit', akar, { 'data-para': '7' });
    g('a-latar__bukit a-latar__bukit--dekat', akar, { 'data-para': '9' });

    // tanah
    const tanah = g('a-latar__lapis', akar, { 'data-para': '12' });
    g('a-latar__pasir', tanah);
    img('tanaman-kecil', 'a-latar__tanaman3', tanah);
    img('lingkaran', 'a-latar__ladang', tanah);
    img('tanaman', 'a-latar__tanaman1', tanah);
    img('tanaman', 'a-latar__tanaman2', tanah);

    // halte Googie
    g('a-latar__tiang', akar);
    img('halte-kaki', 'a-latar__kakitiang', akar);
    img('halte-papan', 'a-latar__papan', akar);
    img('halte-atap', 'a-latar__atap', akar);

    // spora melayang
    img('spora', 'a-latar__spora1', akar, { 'data-gerak': 'ngapung 5 5.4 0' });
    img('spora', 'a-latar__spora2', akar, { 'data-gerak': 'ngapung 4 4.2 0.4' });

    // titik muat
    img('peron', 'a-latar__peron', akar);
    img('lingkaran', 'a-latar__tanda', akar);
    const muatan = g('a-latar__lapis a-latar__muatan', akar);
    img('sinar', 'a-latar__sinar', muatan, { 'data-tari': 'pudar 0.25 1.2 0' });
    [['1', .0], ['2', .34], ['3', .67]].forEach(([k, f]) =>
      img('peti', 'a-latar__peti a-latar__peti' + k, muatan, { 'data-tari': `ngapung 8 1.8 ${f};pudar 1 1.8 ${(f + .25).toFixed(2)}` }));
    img('peti', 'a-latar__jatuh', akar);

    // piring terbang: satu, berpindah per suasana
    const piring = g('a-latar__piring', akar);
    const apung = g('a-latar__apung', piring);
    img('piring', 'a-latar__badan', apung);
    img('piring-mati', 'a-latar__badanmati', apung);
    const lampuKerja = g('a-latar__lampu a-latar__lampu--kerja', apung);
    img('piring-lampu', '', lampuKerja, { 'data-tari': 'pudar 0.8 0.7 0' });
    const lampuMasalah = g('a-latar__lampu a-latar__lampu--masalah', apung);
    img('piring-lampu', '', lampuMasalah, { 'data-gerak': 'pudar 0.6 2 0' });
    const lampuSelesai = g('a-latar__lampu a-latar__lampu--selesai', apung);
    img('piring-lampu', '', lampuSelesai);

    const kembang = g('a-latar__lapis a-latar__pesta', akar);
    img('kembang', 'a-latar__kembang', kembang, { 'data-gerak': 'pudar 0.8 3.2 0' });

    // Pip, kurir bulat persik-mint
    const pip = g('a-latar__pip', akar);
    const bagian = (nama, kelas, induk, attr) => gbr('pip-' + nama, kelas, induk, attr);
    gbr('pip-bayang', 'a-pip__bayang', pip);
    bagian('kaki', 'a-pip__kaki', pip);
    const tubuh = g('a-pip__tubuh', pip, { 'data-gerak': 'ngapung 1.2 3.4 0' });
    const tegak = g('a-pip__antena a-pip__antena--tegak', tubuh);
    bagian('antena', 'a-pip__tangkai', tegak, { 'data-gerak': 'ayun 7 2.8 0' });
    const tekuk = g('a-pip__antena a-pip__antena--tekuk', tubuh);
    bagian('antena-tekuk', 'a-pip__tangkai', tekuk, { 'data-gerak': 'ayun 4 1.1 0' });
    bagian('badan', 'a-pip__badan', tubuh);
    bagian('pipi', 'a-pip__pipi', tubuh);
    const mata = g('a-pip__mata', tubuh);
    bagian('mata', '', mata, { 'data-kedip': '-4.3' });
    bagian('pupil', 'a-pip__pupil', mata, { 'data-lirik': '2', 'data-kedip': '-4.3' });
    bagian('kelopak', '', mata, { 'data-kedip': '4.3' });
    ['mata-senang', 'mata-intip', 'alis', 'mulut', 'mulut-o', 'mulut-senang', 'mulut-cemas', 'keringat'].forEach(k => bagian(k, 'a-pip__' + k, tubuh));
    bagian('kaki-duduk', 'a-pip__duduk', pip);
    const lengan = g('a-pip__lengan', pip);
    const lenganNapas = g('a-pip__tubuh', lengan, { 'data-gerak': 'ngapung 1.2 3.4 0' });
    ['santai', 'kerja', 'selesai', 'masalah'].forEach(k => bagian('tangan-' + k, 'a-pip__tangan a-pip__tangan--' + k, lenganNapas));
    const intip = g('a-pip__intip', lenganNapas);
    bagian('teropong', 'a-pip__teropong', intip, { 'data-gerak': 'ayun 3 9 0' });
    bagian('tangan-sepi', 'a-pip__tangan', intip);

    const lama = o.sepiSetelah ?? 60;
    let mode = o.suasana || (o.beku && o.beku.suasana) || 'santai', sebelum = 'santai', otomatis = false;
    let gerakAkhir = performance.now(), usai = 0;
    const paralaks = [...akar.querySelectorAll('[data-para]')];
    const pupil = [...akar.querySelectorAll('[data-lirik]')];
    const hidup = [...akar.querySelectorAll('[data-gerak],[data-tari],[data-kedip]')];

    function pasang() {
      akar.dataset.suasana = mode;
      apung.dataset.gerak = GERAK_PIRING[mode];
      [apung, ...hidup].forEach(n => hidupkan(n, mode === 'kerja'));
    }
    function atur(nama) {
      if (!(nama in GERAK_PIRING)) return mode;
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
      paralaks.forEach(n => { const p = +n.dataset.para; n.style.transform = `translate(${(dx * p).toFixed(1)}px,${(dy * p * .5).toFixed(1)}px)`; });
      pupil.forEach(n => {
        const r = n.getBoundingClientRect(), b = +n.dataset.lirik;
        const x = jepit((kursor.x - r.left - r.width / 2) / 160, -1, 1) * b, y = jepit((kursor.y - r.top - 45) / 160, -1, 1) * b;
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

  /* ================= panel: papan enamel beratap tipis ================= */
  K.panel = (wadah, o = {}) => {
    const rupa = o.rupa === 'layar' ? 'layar' : 'biasa';
    const akar = el('section', 'a-panel a-panel--' + rupa, wadah);
    const badan = lapis('a-panel__badan', akar);
    const kepala = el('header', 'a-panel__kepala', akar);
    const judul = el('h2', 'a-panel__judul', kepala);
    judul.textContent = o.judul || '';
    const isi = el('div', 'a-panel__isi', akar);
    bekukan(akar, 'panel', o);
    if (!o.kondisi) gerak(badan, [{ scale: '1 .95', opacity: .4 }, { scale: '1 1', opacity: 1 }], { duration: 260, easing: 'cubic-bezier(.3,1.3,.5,1)' });
    return { el: akar, isi, nilai: () => judul.textContent, atur: v => { judul.textContent = v ?? ''; } };
  };

  /* ================= menu kiri: tiang halte ================= */
  const IKON = ['beranda', 'antrian', 'pola', 'mockup', 'po', 'vector', 'upscale', 'konversi', 'toko', 'tampilan', 'lapor', 'tentang'];

  K.menuKiri = (wadah, o = {}) => {
    muat(['menu-tombol-aktif', 'menu-tombol-sentuh', 'menu-tombol-tekan', 'menu-ciut-sentuh', 'menu-ciut-tekan']);
    const daftar = o.daftar || [];
    let aktif = o.aktif || (daftar[0] && daftar[0].id);
    let ciut = false;
    const akar = el('nav', 'a-menuKiri', wadah, { 'aria-label': 'Menu utama' });
    const alas = lapis('a-menuKiri__alas', akar);
    lapis('a-menuKiri__enamel', alas);
    lapis('a-menuKiri__tiang', alas);

    const atas = el('header', 'a-menuKiri__atas', akar);
    const logo = el('div', 'a-menuKiri__logo', atas);
    el('span', '', logo).textContent = 'IVY';
    lapis('a-menuKiri__titik', logo);
    const tombolCiut = el('button', 'a-menuKiri__ciut', atas, { type: 'button' });
    lapis('a-menuKiri__tutupciut', tombolCiut);
    lapis('a-menuKiri__fokus', tombolCiut);
    el('div', 'a-menuKiri__sub', atas).textContent = 'Asisten tim marketing';
    el('div', 'a-menuKiri__labeltoko', atas).textContent = 'TOKO AKTIF';
    const tempatToko = el('div', 'a-menuKiri__toko', atas);
    const toko = o.toko || ['LOOKCOOL'];
    const tokoAktif = typeof o.tokoAktif === 'number' ? toko[o.tokoAktif] : (o.tokoAktif || toko[0]);
    const gantiToko = v => { if (o.ubahToko) o.ubahToko(v); };
    let pilihToko;
    if (K.pilihanTurun) {
      pilihToko = K.pilihanTurun(tempatToko, { daftar: toko, aktif: tokoAktif, label: 'Toko aktif', ubah: gantiToko });
    } else {
      const s = el('select', 'a-menuKiri__pilih', tempatToko, { 'aria-label': 'Toko aktif' });
      toko.forEach(t => { el('option', '', s).textContent = t; });
      s.value = tokoAktif;
      s.addEventListener('change', () => gantiToko(s.value));
      pilihToko = { el: s, nilai: () => s.value, atur: v => { s.value = v; } };
    }

    const gulung = el('div', 'a-menuKiri__gulung', akar);
    const pohon = el('div', 'a-menuKiri__pohon', gulung);
    const butir = [];
    let grup = null;
    daftar.forEach((d, i) => {
      if (d.grup !== grup) {
        grup = d.grup;
        const p = el('div', 'a-menuKiri__papan', pohon);
        lapis('a-menuKiri__alur', p);
        el('span', 'a-menuKiri__grup', p).textContent = grup;
      }
      const b = el('button', 'a-menuKiri__butir', pohon, { type: 'button', 'data-id': d.id, 'aria-label': d.teks });
      lapis('a-menuKiri__tombol', b);
      const ikon = IKON.includes(d.ikon) ? d.ikon : IKON.includes(d.id) ? d.id : 'beranda';
      const ik = lapis('a-menuKiri__ikon', b);
      gbr('ikon-' + ikon + '-terang', 'a-terang', ik);
      gbr('ikon-' + ikon + '-gelap', 'a-gelap', ik);
      el('span', 'a-menuKiri__teks', b).textContent = d.teks;
      lapis('a-menuKiri__fokus', b);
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

    // penanda = piring mini dengan kerucut sinar pendek di atas pil kuning
    const penanda = el('span', 'a-menuKiri__penanda', pohon, { 'aria-hidden': 'true' });
    const sinar = gbr('menu-penanda-sinar', 'a-menuKiri__sinar', penanda, { 'data-gerak': 'denyut 0.03 2.4 0' });
    gbr('menu-penanda', 'a-menuKiri__piring', penanda);
    hidupkan(sinar);
    let y = null;
    function pindah(terbang) {
      const b = butir[daftar.findIndex(d => d.id === aktif)];
      if (!b || !b.offsetParent) return;
      const baru = b.offsetTop + b.offsetHeight / 2 - 19;
      if (baru === y) return;
      const lama = y;
      y = baru;
      penanda.style.transform = `translateY(${y}px)`;
      if (terbang && lama !== null) gerak(penanda, [
        { transform: `translateY(${lama}px)`, translate: '0 0' },
        { transform: `translateY(${lama + (y - lama) * .2}px)`, translate: '7px -5px', offset: .25 },
        { transform: `translateY(${lama + (y - lama) * .86}px)`, translate: '7px -5px', offset: .7 },
        { transform: `translateY(${y}px)`, translate: '0 0' }], { duration: 420, easing: 'ease-in-out' });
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
    const bawah = el('footer', 'a-menuKiri__bawah', akar);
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
    if (o.mati) akar.classList.add('a-menuKiri--mati');
    if (o.mati || o.kondisi === 'mati') [tombolCiut, ...butir].forEach(x => { x.disabled = true; });
    if (window.ResizeObserver) new ResizeObserver(() => pindah(false)).observe(pohon);
    return { el: akar, nilai: () => aktif, atur: id => pilih(id), ciut: () => ciut, aturCiut: v => aturCiut(v), toko: pilihToko };
  };

  /* ================= kotakGambar: titik jemput ================= */
  K.kotakGambar = (wadah, o = {}) => {
    const mati = !!(o.mati || o.kondisi === 'mati');
    const besar = !!o.besar;
    const akar = el('button', 'a-kotakGambar' + (besar ? ' a-kotakGambar--besar' : ''), wadah, { type: 'button' });
    akar.style.height = (o.tinggi || (besar ? 172 : 108)) + 'px';
    akar.disabled = mati;
    bekukan(akar, 'kotakGambar', o);
    muat(['kotak-sentuh', 'kotak-tekan']);
    lapis('a-kotakGambar__simpai', akar);
    const badan = el('span', 'a-kotakGambar__badan', akar);
    const titik = lapis('a-kotakGambar__titik', badan);
    gbr('kotak-pasir', 'a-kotakGambar__pasir', titik);
    gbr('kotak-sinar', 'a-kotakGambar__sinar', titik);
    gbr('kotak-ikon', 'a-kotakGambar__ikon', titik);
    gbr('kotak-piring', 'a-kotakGambar__piring', titik);
    el('span', 'a-kotakGambar__teks', badan).textContent = o.teks || '';
    if (o.ket) el('span', 'a-kotakGambar__ket', badan).textContent = o.ket;
    lapis('a-kotakGambar__bingkai', akar);
    const gambar = el('img', 'a-kotakGambar__foto', akar, { alt: '', draggable: 'false' });
    lapis('a-kotakGambar__fokus', akar);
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
      if (o.seret) o.seret(e.dataTransfer.files);
    });
    return { el: akar, nilai: () => sumber, atur };
  };

  /* ================= jalur: tabung pos ================= */
  K.jalur = (wadah, o = {}) => {
    const akar = el('div', 'a-jalur', wadah);
    bekukan(akar, 'jalur', o);
    lapis('a-jalur__tabung', akar);
    const teksEl = el('span', 'a-jalur__teks', akar);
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
  K.pemisah = (wadah, o = {}) => {
    const akar = el('div', 'a-pemisah', wadah, { role: 'separator' });
    bekukan(akar, 'pemisah', o);
    const titik = lapis('a-pemisah__titik', akar);
    if (!o.kondisi) gerak(titik, [{ scale: '0 1' }, { scale: '1 1' }], { duration: 420, easing: 'ease-out' });
    return { el: akar, nilai: () => 0, atur: () => {} };
  };
  K.lencana = (wadah, o = {}) => {
    const akar = el('span', 'a-lencana', wadah);
    bekukan(akar, 'lencana', o);
    lapis('a-lencana__badan', akar);
    const t = el('span', 'a-lencana__teks', akar);
    t.textContent = o.teks || '';
    return { el: akar, nilai: () => t.textContent, atur: v => { t.textContent = v; } };
  };

  /* ================= pesan: kartu kiriman berkapsul parasut ================= */
  K.pesan = (wadah, o = {}) => {
    const akar = el('div', 'a-pesan', wadah);
    bekukan(akar, 'pesan', o);
    lapis('a-pesan__badan', akar);
    const kirim = lapis('a-pesan__kiriman', akar);
    const parasut = gbr('pesan-parasut', 'a-pesan__parasut', kirim, { 'data-gerak': 'ayun 3 2.6 0' });
    gbr('pesan-kapsul', 'a-pesan__kapsul', kirim);
    gbr('pesan-segitiga', 'a-pesan__segitiga', akar);
    hidupkan(parasut);
    const t = el('p', 'a-pesan__teks', akar);
    let jenis = o.jenis === 'masalah' || o.masalah ? 'masalah' : 'biasa';
    function atur(v) {
      if (typeof v === 'string') v = { teks: v };
      v = v || {};
      if (v.jenis) jenis = v.jenis === 'masalah' ? 'masalah' : 'biasa';
      else if (v.masalah !== undefined) jenis = v.masalah ? 'masalah' : 'biasa';
      if (v.teks != null) t.textContent = v.teks;
      const m = jenis === 'masalah';
      akar.classList.toggle('a-pesan--masalah', m);
      akar.setAttribute('role', m ? 'alert' : 'status');
      if (!o.kondisi) gerak(akar, [{ translate: '0 -14px', opacity: 0 }, { translate: '0 0', opacity: 1 }], { duration: 380, easing: 'ease-out' });
    }
    atur({ teks: o.teks || '', jenis });
    return { el: akar, nilai: () => ({ teks: t.textContent, jenis }), atur };
  };

  /* ================= progres: rute halte ke planet, piring = posisi ================= */
  const AWAL = 46, PANJANG = 156;
  K.progres = (wadah, o = {}) => {
    const akar = el('div', 'a-progres', wadah, { role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-label': o.teks || 'Kemajuan' });
    const panggung = el('div', 'a-progres__panggung', akar);
    gbr('progres-kartu', 'a-progres__kartu', panggung);
    const isiRute = lapis('a-progres__isi', panggung);
    lapis('a-progres__rute', panggung);
    gbr('progres-halte', 'a-progres__halte', panggung);
    gbr('progres-planet', 'a-progres__planet', panggung);
    const simpul = gbr('progres-selesai', 'a-progres__selesai', panggung);
    const kepala = el('span', 'a-progres__piring', panggung, { 'aria-hidden': 'true' });
    const apung = el('span', 'a-progres__apung', kepala, { 'data-gerak': 'ngapung 2 2.6 0' });
    gbr('progres-peti', 'a-progres__peti', apung);
    gbr('progres-piring', 'a-progres__badan', apung);
    hidupkan(apung);
    const persen = el('b', 'a-progres__angka', panggung);
    bekukan(akar, 'progres', o);
    const mati = !!(o.mati || o.kondisi === 'mati');
    const teks = el('div', 'a-progres__teks', akar);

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
      isiRute.style.width = Math.max(1, v * PANJANG).toFixed(2) + 'px';
      isiRute.style.opacity = v > 0 ? 1 : 0;
      kepala.style.left = (x - 24).toFixed(2) + 'px';
      simpul.style.opacity = penuh ? 1 : 0;
      teks.textContent = o.teks || (penuh ? 'Selesai' : v <= 0 ? 'Menunggu antrian' : 'Sedang dikerjakan');
      if (lama !== null && lama !== v) {
        if (penuh) gerak(simpul, [{ scale: '.4', rotate: '-30deg' }, { scale: '1.15', offset: .7 }, { scale: '1', rotate: '0deg' }], { duration: 420 });
        dispatchEvent(new CustomEvent('alien-persen', { detail: v }));
        if (o.ubah) o.ubah(v);
      }
    }
    atur(o.nilai || 0);
    return { el: akar, nilai: () => v, atur };
  };
})();

// Grup "ruang": panel, menuKiri, progres. Skrip biasa (dibuka lewat file://).
window.Kucing = window.Kucing || {};
(function () {
  'use strict';
  const A = 'aset/';
  const beku = () => /[?&]beku\b/.test(location.search);
  const tenang = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
  const diam = () => beku() || tenang();
  const acak = (a, b) => a + Math.random() * (b - a);

  function el(tag, kelas, induk, attr) {
    const n = document.createElement(tag);
    if (kelas) n.className = kelas;
    for (const k in attr || {}) n.setAttribute(k, attr[k]);
    if (induk) induk.appendChild(n);
    return n;
  }
  const gbr = (nama, kelas, induk) =>
    el('img', kelas, induk, { src: A + nama + '.svg', alt: '', draggable: 'false', 'aria-hidden': 'true' });
  const muat = daftar => daftar.forEach(n => { new Image().src = A + n + '.svg'; });
  const gerak = (n, kunci, opsi) => (diam() || !n.animate) ? null : n.animate(kunci, opsi);

  // hiasan diam: sekali tiap 8-15 detik, berhenti sendiri bila elemen sudah dilepas
  function sesekali(akar, fn) {
    if (diam()) return;
    let pernahPasang = false;
    (function jadwal() {
      setTimeout(() => {
        if (akar.isConnected) { pernahPasang = true; if (!document.hidden) fn(); }
        else if (pernahPasang) return;
        jadwal();
      }, acak(8000, 15000));
    })();
  }

  /* ---------------- panel ---------------- */
  const semuaMata = new Set();
  let kursor = null, rafMata = 0;
  addEventListener('pointermove', e => {
    kursor = [e.clientX, e.clientY];
    if (rafMata || !semuaMata.size) return;
    rafMata = requestAnimationFrame(() => { rafMata = 0; semuaMata.forEach(f => f()); });
  }, { passive: true });

  Kucing.panel = (wadah, opsi = {}) => {
    const akar = el('section', 'k-panel', wadah);
    const telinga = opsi.intip === false ? null : gbr('panel-intip-telinga', 'k-panel__telinga', akar);
    ['badan', 'serat', 'gelbawah', 'gelkanan', 'lipatan'].forEach(k =>
      el('div', 'k-panel__' + k, akar, { 'aria-hidden': 'true' }));
    const kepala = el('header', 'k-panel__kepala', akar);
    const judul = el('h2', 'k-panel__judul', kepala);
    judul.textContent = opsi.judul || '';
    judul.hidden = !opsi.judul;
    gbr('panel-cap', 'k-panel__cap', kepala);
    let lubang = null, pupil = null;
    if (opsi.intip !== false) {
      lubang = el('span', 'k-panel__lubang', kepala, { 'aria-hidden': 'true' });
      gbr('panel-lubang', '', lubang);
      const m = el('span', 'k-panel__mata', lubang);
      gbr('panel-intip-mata', 'k-panel__buka', m);
      pupil = gbr('panel-intip-pupil', 'k-panel__pupil', m);
      gbr('panel-intip-tutup', 'k-panel__tutup', m);
    }
    const kertas = el('div', 'k-panel__kertas', akar);
    const isi = el('div', 'k-panel__isi', kertas);
    gbr('panel-sudut', 'k-panel__sudut', kertas);
    if (opsi.selotip !== false) {
      gbr('panel-selotip-kiri', 'k-panel__selotip k-panel__selotip--kiri', akar);
      gbr('panel-selotip-kanan', 'k-panel__selotip k-panel__selotip--kanan', akar);
    }

    let terlihat = '', waktu = 0, kedipan = 0;
    function intip(apa) { // 'mata' | 'telinga' | ''
      terlihat = apa;
      akar.classList.toggle('is-mata', apa === 'mata');
      akar.classList.toggle('is-telinga', apa === 'telinga');
      if (apa === 'mata') ikut();
      if (opsi.ubah) opsi.ubah(apa);
    }
    function ikut() {
      if (!pupil || !kursor || terlihat !== 'mata') return;
      const r = lubang.getBoundingClientRect();
      const dx = kursor[0] - (r.left + r.width / 2), dy = kursor[1] - (r.top + r.height / 2);
      const j = Math.hypot(dx, dy) || 1, k = Math.min(1, j / 90);
      pupil.style.transform = `translate(${(dx / j * 3.2 * k).toFixed(2)}px,${(dy / j * 2 * k).toFixed(2)}px)`;
    }
    function kedip() {
      akar.classList.add('is-kedip');
      clearTimeout(kedipan);
      kedipan = setTimeout(() => akar.classList.remove('is-kedip'), 140);
    }
    if (lubang) {
      semuaMata.add(ikut);
      akar.addEventListener('pointerenter', () => { clearTimeout(waktu); intip('mata'); });
      akar.addEventListener('pointerleave', () => { waktu = setTimeout(() => intip(''), 900); });
      sesekali(akar, () => {
        if (terlihat) { if (terlihat === 'mata') kedip(); return; }
        const apa = Math.random() < .55 ? 'mata' : 'telinga';
        intip(apa);
        if (apa === 'mata') setTimeout(kedip, 1100);
        else setTimeout(() => gerak(telinga, [{ rotate: '0deg' }, { rotate: '-7deg' }, { rotate: '5deg' }, { rotate: '0deg' }], { duration: 420 }), 800);
        waktu = setTimeout(() => intip(''), 2600);
      });
    }
    return { el: akar, isi, nilai: () => terlihat, atur: v => { clearTimeout(waktu); intip(v || ''); }, kedip };
  };

  /* ---------------- menu kiri: tiang panjat ----------------
     Susunan TERKUNCI mengikuti Ivy: logo + ciutkan, keterangan, TOKO AKTIF, grup menu, versi. */
  const IKON = ['beranda', 'antrian', 'pola', 'mockup', 'po', 'vector', 'upscale', 'konversi', 'toko', 'tampilan', 'lapor', 'tentang'];
  Kucing.menuKiri = (wadah, opsi = {}) => {
    const kondisi = ['sentuh', 'tekan', 'aktif', 'fokus'];
    muat([...kondisi.map(k => 'menu-rak-' + k), ...['diam', ...kondisi].map(k => 'menu-rakciut-' + k),
      'menu-ciut-sentuh', 'menu-ciut-tekan', 'menu-ciut-fokus', 'menu-kucing-lompat', 'menu-kucing-kedip']);
    const daftar = opsi.daftar || [];
    let aktif = opsi.aktif || (daftar[0] && daftar[0].id);
    let ciut = false;
    const akar = el('nav', 'k-menuKiri', wadah, { 'aria-label': 'Menu utama' });
    // badan menu yang diam dikumpulkan di satu alas
    const alas = el('div', 'k-menuKiri__alas', akar, { 'aria-hidden': 'true' });
    gbr('menu-cahaya', 'k-menuKiri__cahaya', alas);
    el('div', 'k-menuKiri__tiang', alas);
    gbr('menu-kepala', 'k-menuKiri__papankepala', alas);
    gbr('menu-bawah', 'k-menuKiri__alasbawah', alas);

    const atas = el('header', 'k-menuKiri__atas', akar);
    const logo = el('div', 'k-menuKiri__logo', atas);
    el('span', '', logo).textContent = 'IVY';
    gbr('menu-titik', '', logo);
    const tombolCiut = el('button', 'k-menuKiri__ciut', atas, { type: 'button' });
    el('span', '', tombolCiut, { 'aria-hidden': 'true' });
    el('div', 'k-menuKiri__sub', atas).textContent = 'Asisten tim marketing';
    el('div', 'k-menuKiri__labeltoko', atas).textContent = 'TOKO AKTIF';
    const tempatToko = el('div', 'k-menuKiri__toko', atas);
    const toko = opsi.toko || ['LOOKCOOL'];
    const tokoAktif = typeof opsi.tokoAktif === 'number' ? toko[opsi.tokoAktif] : (opsi.tokoAktif || toko[0]);
    const gantiToko = v => { if (opsi.ubahToko) opsi.ubahToko(v); };
    let pilihToko;
    if (Kucing.pilihanTurun) {
      pilihToko = Kucing.pilihanTurun(tempatToko, { daftar: toko, aktif: tokoAktif, label: 'Toko aktif', ubah: gantiToko });
    } else {
      const s = el('select', 'k-menuKiri__pilih', tempatToko, { 'aria-label': 'Toko aktif' });
      toko.forEach(t => el('option', '', s).textContent = t);
      s.value = tokoAktif;
      s.addEventListener('change', () => gantiToko(s.value));
      pilihToko = { el: s, nilai: () => s.value, atur: v => { s.value = v; } };
    }

    const gulung = el('div', 'k-menuKiri__gulung', akar);
    const pohon = el('div', 'k-menuKiri__pohon', gulung);
    const butir = [];
    let grup = null;
    daftar.forEach((d, i) => {
      if (d.grup !== grup) {
        grup = d.grup;
        const p = el('div', 'k-menuKiri__papan', pohon);
        el('span', '', p).textContent = grup;
      }
      const b = el('button', 'k-menuKiri__butir', pohon, { type: 'button', 'data-id': d.id, 'aria-label': d.teks });
      el('span', 'k-menuKiri__rak', b, { 'aria-hidden': 'true' });
      const ikon = d.ikon || (IKON.includes(d.id) ? d.id : 'beranda');
      gbr('menu-ikon-' + ikon, 'k-menuKiri__ikon', b);
      el('span', 'k-menuKiri__teks', b).textContent = d.teks;
      b.addEventListener('click', () => pilih(d.id, true));
      b.addEventListener('keydown', e => {
        const n = daftar.length;
        const ke = { ArrowDown: (i + 1) % n, ArrowUp: (i - 1 + n) % n, Home: 0, End: n - 1 }[e.key];
        if (ke === undefined) return;
        e.preventDefault();
        butir.forEach((x, j) => x.tabIndex = j === ke ? 0 : -1);
        butir[ke].focus();
      });
      butir.push(b);
    });

    const kucing = el('div', 'k-menuKiri__kucing k-menuKiri__penanda', pohon, { 'aria-hidden': 'true' });
    const badan = el('div', 'k-menuKiri__badan', kucing);
    const ekor = gbr('menu-kucing-ekor', 'k-menuKiri__ekor', badan);
    const duduk = gbr('menu-kucing-duduk', 'k-menuKiri__duduk', badan);
    gbr('menu-kucing-lompat', 'k-menuKiri__lompat', badan);

    // hiasan: hanya mengisi sisa ruang di bawah menu terakhir, tidak menerima klik
    const kaki = el('div', 'k-menuKiri__kaki', gulung, { 'aria-hidden': 'true' });
    gbr('menu-hiasan', 'k-menuKiri__hiasan', kaki);
    gbr('menu-mainan', 'k-menuKiri__mainan', kaki);
    gbr('menu-rumah', 'k-menuKiri__rumah', kaki);

    const bawah = el('footer', 'k-menuKiri__bawah', akar);
    el('span', '', bawah).textContent = 'Versi ' + (opsi.versi || '1.3.2');

    let posisi = null, lompatan = null;
    const tempat = () => {
      const b = butir[daftar.findIndex(d => d.id === aktif)];
      return b && b.offsetParent ? b.offsetTop - (ciut ? 24 : 40) : null;
    };
    const taruh = y => { kucing.style.transform = `translateY(${y}px)`; posisi = y; };
    function pindah(lompat) {
      const y = tempat();
      if (y === null) return;
      const dari = posisi;
      if (lompatan) lompatan.cancel();
      taruh(y);
      if (!lompat || dari === null || dari === y || diam()) { akar.classList.remove('is-lompat'); return; }
      const naik = y < dari, tengah = (dari + y) / 2 - 26, samping = ciut ? -6 : -20;
      const lama = Math.min(560, 360 + Math.abs(y - dari) * .5);
      akar.classList.add('is-lompat');
      const a = lompatan = kucing.animate([
        { transform: `translate(0px,${dari}px) rotate(0deg)`, offset: 0, easing: 'cubic-bezier(.3,.6,.6,1)' },
        { transform: `translate(${samping}px,${tengah}px) rotate(${naik ? -14 : 14}deg)`, offset: .5, easing: 'cubic-bezier(.4,0,.8,.5)' },
        { transform: `translate(0px,${y}px) rotate(0deg)`, offset: 1 }], { duration: lama });
      a.onfinish = () => {
        akar.classList.remove('is-lompat');
        gerak(badan, [{ scale: '1 1' }, { scale: '1.14 .8', offset: .25 }, { scale: '.95 1.07', offset: .65 }, { scale: '1 1' }], { duration: 300 });
      };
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
      if (beda && dariPengguna && opsi.ubah) opsi.ubah(id);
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
      if (dariPengguna && opsi.ubahCiut) opsi.ubahCiut(ciut);
    }
    tombolCiut.addEventListener('click', () => aturCiut(!ciut, true));
    pilih(aktif);
    aturCiut(opsi.ciut);
    if (window.ResizeObserver) new ResizeObserver(() => { if (!lompatan || lompatan.playState !== 'running') pindah(false); }).observe(pohon);

    let giliran = 0;
    sesekali(akar, () => {
      if (giliran++ % 2) {
        duduk.src = A + 'menu-kucing-kedip.svg';
        setTimeout(() => duduk.src = A + 'menu-kucing-duduk.svg', 160);
      } else {
        gerak(ekor, [{ rotate: '0deg' }, { rotate: '16deg' }, { rotate: '-7deg' }, { rotate: '5deg' }, { rotate: '0deg' }], { duration: 1100, easing: 'ease-in-out' });
      }
    });
    return { el: akar, nilai: () => aktif, atur: id => pilih(id), ciut: () => ciut, aturCiut: v => aturCiut(v), toko: pilihToko };
  };

  /* ---------------- progres: mangkuk + kucing makan ---------------- */
  Kucing.progres = (wadah, opsi = {}) => {
    muat(['progres-kucing-kepala-makan', 'progres-kucing-kepala-kenyang', 'progres-kucing-kepala-kedip',
      'progres-kibble-1', 'progres-kibble-2', 'progres-kibble-3']);
    const akar = el('div', 'k-progres', wadah, {
      role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-label': opsi.teks || 'Kemajuan' });
    const panggung = el('div', 'k-progres__panggung', akar, { 'aria-hidden': 'true' });
    gbr('progres-tikar', 'k-progres__tikar', panggung);
    const ekor = gbr('progres-kucing-ekor', 'k-progres__ekor', panggung);
    gbr('progres-kucing-badan', 'k-progres__badan', panggung);
    gbr('progres-mangkuk-belakang', 'k-progres__mangkuk', panggung);
    const lubang = el('div', 'k-progres__lubang', panggung);
    const tumpukan = gbr('progres-kibble-tumpukan', 'k-progres__tumpukan', lubang);
    gbr('progres-mangkuk-depan', 'k-progres__mangkuk', panggung);
    gbr('progres-kibble-sisa', 'k-progres__sisa', panggung);
    const hujan = el('div', 'k-progres__hujan', panggung);
    const kepalaBox = el('div', 'k-progres__kepala', panggung);
    const kepala = gbr('progres-kucing-kepala', '', kepalaBox);
    const label = el('div', 'k-progres__label', panggung);
    gbr('progres-label', '', label);
    const angka = el('span', '', label);
    const teks = el('div', 'k-progres__teks', akar);

    let v = null, makan = [];
    const rupa = n => { kepala.src = A + 'progres-kucing-' + n + '.svg'; };
    const istirahat = () => rupa(v >= 1 ? 'kepala-kenyang' : 'kepala');
    function santap() {
      makan.forEach(clearTimeout); makan = [];
      akar.classList.remove('is-makan');
      istirahat();
      if (diam() || v >= 1 || v <= 0) return;
      for (let i = 0; i < 4; i++) {
        makan.push(setTimeout(() => { akar.classList.add('is-makan'); rupa('kepala-makan'); }, 520 + i * 420));
        makan.push(setTimeout(() => { akar.classList.remove('is-makan'); rupa('kepala-kedip'); }, 520 + i * 420 + 230));
      }
      makan.push(setTimeout(istirahat, 520 + 4 * 420));
    }
    // kibble jatuh: gambar tetap ber-data-tari, hanya ada selagi mangkuk sedang diisi (0 < nilai < 1)
    const jatuh = [[52, 56, 0], [70, 48, .5], [88, 60, .25], [104, 52, .75]].map(([x, y, fase], i) => {
      const k = gbr('progres-kibble-' + (1 + i % 3), 'k-progres__butir', hujan);
      k.style.left = x + 'px'; k.style.top = y + 'px';
      k.dataset.tari = `ngapung 16 1.1 ${fase}; pudar .7 1.1 ${fase}`;
      return k;
    });
    let tari = [];
    function hujani() {
      const kerja = v > 0 && v < 1;
      jatuh.forEach(k => k.style.visibility = kerja ? 'visible' : 'hidden');
      if (!kerja || diam()) { tari.forEach(a => a.cancel()); tari = []; return; }
      if (tari.length) return;
      tari = jatuh.flatMap(k => k.dataset.tari.split(';').map(bagian => {      // baca data-tari yang sama dengan Ivy
        const [jenis, besar, periode, fase] = bagian.trim().split(/\s+/);
        const kunci = Array.from({ length: 13 }, (_, i) => {
          const s = Math.sin(i / 12 * 2 * Math.PI);
          return jenis === 'pudar' ? { opacity: 1 - besar * (.5 + .5 * s) } : { translate: `0px ${(besar * s).toFixed(2)}px` };
        });
        return k.animate(kunci, { duration: periode * 1000, iterations: Infinity, delay: -fase * periode * 1000 });
      }));
    }
    function atur(baru) {
      baru = Math.max(0, Math.min(1, +baru || 0));
      const lama = v; v = baru;
      const p = Math.round(v * 100);
      akar.setAttribute('aria-valuenow', p);
      akar.classList.toggle('is-penuh', v >= 1);
      akar.classList.toggle('is-kosong', v <= 0);
      angka.textContent = p + '%';
      teks.textContent = opsi.teks || (v >= 1 ? 'Selesai, kenyang' : v <= 0 ? 'Mangkuk masih kosong' : 'Sedang diisi');
      tumpukan.style.transform = `scale(1,${(1 - (1 - v) * 27 / 70).toFixed(3)})`;   // alas tetap, permukaan naik
      tumpukan.style.opacity = v <= 0 ? '0' : '1';
      hujani();
      if (lama !== null && v !== lama) {
        santap();
        if (v >= 1) gerak(kepalaBox, [{ scale: '1' }, { scale: '1.08 .92' }, { scale: '.97 1.04' }, { scale: '1' }], { duration: 420, delay: 420 });
        if (opsi.ubah) opsi.ubah(v);
      } else istirahat();
    }
    atur(opsi.nilai || 0);
    sesekali(akar, () => {
      if (akar.classList.contains('is-makan')) return;
      if (Math.random() < .5 && v < 1) {
        rupa('kepala-kedip'); setTimeout(istirahat, 180);
      } else gerak(ekor, [{ rotate: '0deg' }, { rotate: '14deg' }, { rotate: '-8deg' }, { rotate: '0deg' }], { duration: 900, easing: 'ease-in-out' });
    });
    return { el: akar, nilai: () => v, atur };
  };
})();

/* Tema Stasiun Alien (Halte Jemput Fajar), grup A: tombolUtama, tombolKecil, ukuran, pilihan, centang, slider,
   isian, pilihanTurun, angka, info. Rupa dari aset/a-*.svg; gerak = translate/scale/rotate/opacity.
   Posisi yang mengikuti lebar ditulis sebagai left/width calc() supaya terbaca alat/kulit.py.
   opsi.kondisi = 'sentuh' | 'tekan' | 'aktif' | 'fokus' | 'mati' membekukan rupa untuk halaman uji. */
window.Alien = window.Alien || {};
(function (S) {
  'use strict';
  var A = 'aset/';
  var TAHAN_MIN = 62, LEPAS = 280;
  var tenang = window.matchMedia('(prefers-reduced-motion: reduce)');
  var diam = function () { return tenang.matches || /[?&]beku\b/.test(location.search); };
  var nomor = 0;

  function el(tag, kelas, induk, attr) {
    var e = document.createElement(tag);
    if (kelas) e.className = kelas;
    for (var k in attr || {}) e.setAttribute(k, attr[k]);
    if (induk) induk.appendChild(e);
    return e;
  }
  /* lapisan hiasan: <i class="..."> */
  function lapis(induk, kelas) { return el('i', kelas, induk, { 'aria-hidden': 'true' }); }
  function tombol(kelas, induk, attr) { var b = el('button', kelas, induk, attr); b.type = 'button'; return b; }
  function muat(daftar) { daftar.split(' ').forEach(function (n) { new Image().src = A + n + '.svg'; }); }
  function bekukan(e, o) { if (o.kondisi) e.classList.add('is-' + o.kondisi); if (o.mati || o.kondisi === 'mati') e.classList.add('is-mati'); }

  /* rasa tekan: tahan selama pointer/Spasi/Enter ditekan, lalu lepas dengan pantulan */
  function rasa(e, sesudah) {
    var mulai = 0, tunda = 0, usai = 0, ditahan = false;
    function tekan() {
      if (e.disabled) return;
      clearTimeout(tunda); clearTimeout(usai);
      e.classList.remove('is-lepas'); e.classList.add('is-tekan');
      mulai = performance.now(); ditahan = true;
    }
    function lepas() {
      if (!ditahan) return;
      ditahan = false;
      tunda = setTimeout(function () {
        e.classList.remove('is-tekan'); e.classList.add('is-lepas');
        if (sesudah) sesudah();
        usai = setTimeout(function () { e.classList.remove('is-lepas'); }, LEPAS);
      }, Math.max(0, TAHAN_MIN - (performance.now() - mulai)));
    }
    e.addEventListener('pointerdown', function (ev) { if (ev.button === 0) tekan(); });
    e.addEventListener('pointerup', lepas);
    e.addEventListener('pointercancel', lepas);
    e.addEventListener('pointerenter', function (ev) { if (ev.pointerType !== 'touch' && !e.disabled) e.classList.add('is-sentuh'); });
    e.addEventListener('pointerleave', function () { e.classList.remove('is-sentuh'); lepas(); });
    e.addEventListener('keydown', function (ev) {
      if (ev.key !== ' ' && ev.key !== 'Enter') return;
      if (ev.repeat) { ev.preventDefault(); return; }
      tekan();
    });
    e.addEventListener('keyup', function (ev) { if (ev.key === ' ' || ev.key === 'Enter') lepas(); });
    e.addEventListener('focus', function () { if (e.matches(':focus-visible')) e.classList.add('is-fokus'); });
    e.addEventListener('blur', function () { e.classList.remove('is-fokus'); lepas(); });
  }

  function aturTombol(e, label, v) {
    if (v && typeof v === 'object') {
      if (v.teks != null) label.textContent = v.teks;
      if (v.mati != null) { e.disabled = !!v.mati; e.classList.toggle('is-mati', !!v.mati); if (v.mati) e.classList.remove('is-tekan', 'is-sentuh', 'is-lepas'); }
    } else if (v != null) label.textContent = v;
  }
  function geser(ev, i, n) {
    var k = ev.key;
    if (k === 'ArrowRight' || k === 'ArrowDown') return (i + 1) % n;
    if (k === 'ArrowLeft' || k === 'ArrowUp') return (i - 1 + n) % n;
    if (k === 'Home') return 0;
    if (k === 'End') return n - 1;
    return -1;
  }

  /* cincin teal berhalo saat fokus keyboard */
  function fokus(induk) { lapis(induk, 'a-fokus'); }
  function muka(induk, daftar) { daftar.split(' ').forEach(function (s) { lapis(induk, 'muka ' + s); }); }

  /* ---------------- tombol utama: pelat pendaratan di dudukan perak ---------------- */
  S.tombolUtama = function (wadah, o) {
    o = o || {};
    var e = tombol('a-tombolUtama', wadah);
    lapis(e, 'bayang');
    lapis(e, 'dudukan diam'); lapis(e, 'dudukan mati');
    var cap = el('span', 'cap', e);
    muka(cap, 'diam sentuh tekan mati');
    var label = el('span', 'lbl', cap);
    label.textContent = o.teks || '';
    ['diam', 'nyala', 'mati'].forEach(function (s) { lapis(e, 'lampu ' + s); });
    lapis(e, 'cincin');
    fokus(e);
    rasa(e);
    e.addEventListener('click', function () { if (o.klik) o.klik(); });
    muat('a-utama-muka-sentuh a-utama-muka-tekan a-utama-lampu-nyala a-utama-cincin');
    var api = { el: e, nilai: function () { return label.textContent; }, atur: function (v) { aturTombol(e, label, v); } };
    api.atur({ mati: !!(o.mati || o.kondisi === 'mati') });
    bekukan(e, o);
    return api;
  };

  /* ---------------- tombol kecil: pil enamel berbibir perak ---------------- */
  S.tombolKecil = function (wadah, o) {
    o = o || {};
    var e = tombol('a-tombolKecil', wadah);
    lapis(e, 'bayang');
    lapis(e, 'bibir diam'); lapis(e, 'bibir mati');
    var cap = el('span', 'cap', e);
    muka(cap, 'diam sentuh tekan mati');
    var label = el('span', 'lbl', cap);
    label.textContent = o.teks || '';
    fokus(e);
    rasa(e);
    e.addEventListener('click', function () { if (o.klik) o.klik(); });
    muat('a-kecil-muka-sentuh a-kecil-muka-tekan');
    var api = { el: e, nilai: function () { return label.textContent; }, atur: function (v) { aturTombol(e, label, v); } };
    api.atur({ mati: !!(o.mati || o.kondisi === 'mati') });
    bekukan(e, o);
    return api;
  };

  /* ---------------- ukuran: batu bulan pada garis orbit ---------------- */
  S.ukuran = function (wadah, o) {
    o = o || {};
    var daftar = o.daftar || ['S', 'M', 'L', 'XL', '2XL', '3XL', '4XL'], banyak = !!o.banyak;
    var mati = !!(o.mati || o.kondisi === 'mati');
    var e = el('div', 'a-ukuran' + (banyak ? ' a-banyak' : ''), wadah, { role: banyak ? 'group' : 'radiogroup', 'aria-label': 'Ukuran' });
    var pilih = {}, chips = [], fokusKe = 0;
    lapis(e, 'orbit');
    muat('a-chip-muka-aktif a-chip-muka-sentuh a-chip-muka-tekan a-chip-cincin a-chip-satelit');

    function segar(berurutan) {
      var urut = 0;
      chips.forEach(function (c, i) {
        var on = !!pilih[daftar[i]];
        c.style.setProperty('--jeda', (berurutan && c.classList.contains('is-aktif') !== on ? urut++ * 32 : 0) + 'ms');
        c.classList.toggle('is-aktif', on);
        c.setAttribute(banyak ? 'aria-pressed' : 'aria-checked', on);
        if (!banyak) c.tabIndex = i === fokusKe ? 0 : -1;
      });
    }
    function set(v) {
      pilih = {};
      [].concat(v == null ? [] : v).forEach(function (x) { if (daftar.indexOf(x) >= 0) pilih[x] = true; });
      if (!banyak) fokusKe = Math.max(0, daftar.indexOf([].concat(v)[0]));
      segar(true);
    }
    function nilai() {
      var s = daftar.filter(function (d) { return pilih[d]; });
      return banyak ? s : (s[0] == null ? null : s[0]);
    }
    function klik(i) {
      var d = daftar[i];
      if (banyak) pilih[d] = !pilih[d];
      else { if (pilih[d]) return; pilih = {}; pilih[d] = true; fokusKe = i; }
      segar(false);
      if (o.ubah) o.ubah(nilai());
    }
    daftar.forEach(function (d, i) {
      var c = tombol('chip', e);
      if (!banyak) c.setAttribute('role', 'radio');
      c.disabled = mati;
      lapis(c, 'bayang diam'); lapis(c, 'bayang rapat');
      var cap = el('span', 'cap', c);
      muka(cap, 'diam sentuh tekan aktif mati');
      el('span', 'lbl', cap).textContent = d;
      lapis(cap, banyak ? 'satelit' : 'planet');
      lapis(c, 'cincin-fokus');
      chips.push(c);
      rasa(c);
      c.addEventListener('click', function () { klik(i); });
      c.addEventListener('keydown', function (ev) {
        var j = geser(ev, i, daftar.length);
        if (j < 0) return;
        ev.preventDefault();
        chips[j].focus();
        chips[j].classList.add('is-fokus');
        if (!banyak) klik(j);
      });
    });
    set(o.aktif);
    if (mati) { e.classList.add('is-mati'); chips.forEach(function (c) { c.classList.add('is-mati'); }); }
    else if (o.kondisi) {
      var k = chips[o.ke != null ? o.ke : 0];
      if (o.kondisi !== 'aktif') k.classList.add('is-' + o.kondisi);
    }
    return { el: e, nilai: nilai, atur: set };
  };

  /* ---------------- pilihan: dua peron, piring terbang di atas yang terpilih ---------------- */
  S.pilihan = function (wadah, o) {
    o = o || {};
    var daftar = o.daftar || [], mati = !!(o.mati || o.kondisi === 'mati');
    var e = el('div', 'a-pilihan' + (daftar.length > 2 ? ' a-tiga' : ''), wadah, { role: 'radiogroup' });
    lapis(e, 'dasar');
    var opsi = [];
    var aktif = typeof o.aktif === 'number' ? o.aktif : daftar.indexOf(o.aktif);
    aktif = Math.max(0, Math.min(daftar.length - 1, aktif));
    e.style.setProperty('--n', daftar.length);
    muat('a-peron-sentuh a-peron-aktif a-piring');

    function tandai() {
      e.style.setProperty('--i', aktif);
      opsi.forEach(function (b, i) {
        b.classList.toggle('is-aktif', i === aktif);
        b.setAttribute('aria-checked', i === aktif);
        b.tabIndex = i === aktif ? 0 : -1;
      });
    }
    function pindah(i, beritahu) {
      if (i === aktif || i < 0 || i >= daftar.length) return;
      aktif = i; tandai();
      if (beritahu && o.ubah) o.ubah(daftar[aktif]);
    }
    daftar.forEach(function (d, i) {
      var b = tombol('opsi', e, { role: 'radio' });
      b.disabled = mati;
      var peron = el('span', 'peron', b);
      muka(peron, 'diam sentuh aktif mati');
      el('span', 'lbl', peron).textContent = d;
      fokus(b);
      opsi.push(b);
      rasa(b);
      b.addEventListener('click', function () { pindah(i, true); });
      b.addEventListener('keydown', function (ev) {
        var j = geser(ev, i, daftar.length);
        if (j < 0) return;
        ev.preventDefault();
        opsi[j].focus();
        opsi[j].classList.add('is-fokus');
        pindah(j, true);
      });
    });
    var terbang = el('span', 'terbang', e, { 'aria-hidden': 'true' });
    lapis(terbang, 'piring diam'); lapis(terbang, 'piring mati');
    tandai();
    if (mati) { e.classList.add('is-mati'); opsi.forEach(function (b) { b.classList.add('is-mati'); }); }
    else if (o.kondisi === 'sentuh' || o.kondisi === 'tekan') opsi[(aktif + 1) % opsi.length].classList.add('is-' + o.kondisi);
    else if (o.kondisi === 'fokus') opsi[aktif].classList.add('is-fokus');
    return { el: e, nilai: function () { return daftar[aktif]; }, atur: function (v) { pindah(typeof v === 'number' ? v : daftar.indexOf(v), false); } };
  };

  /* ---------------- centang: petak pasir + lingkaran tanaman ---------------- */
  S.centang = function (wadah, o) {
    o = o || {};
    var mati = !!(o.mati || o.kondisi === 'mati');
    var e = el('label', 'a-centang', wadah);
    var input = el('input', 'masuk', e, { type: 'checkbox' });
    var kotak = el('span', 'petak', e, { 'aria-hidden': 'true' });
    muka(kotak, 'diam sentuh mati');
    lapis(kotak, 'tanaman');
    fokus(kotak);
    el('span', 'teks', e).textContent = o.teks == null ? '' : o.teks;
    input.checked = o.kondisi === 'aktif' || !!o.aktif;
    input.disabled = mati;
    bekukan(e, o);
    muat('a-petak-sentuh a-tanaman');
    var tekan = function (v) { if (!input.disabled) e.classList.toggle('is-tekan', v); };
    e.addEventListener('pointerenter', function () { if (!input.disabled) e.classList.add('is-sentuh'); });
    e.addEventListener('pointerleave', function () { e.classList.remove('is-sentuh'); tekan(false); });
    e.addEventListener('pointerdown', function (ev) { if (ev.button === 0) tekan(true); });
    e.addEventListener('pointerup', function () { setTimeout(function () { tekan(false); }, 60); });
    input.addEventListener('keydown', function (ev) {
      if (ev.key === 'Enter') { ev.preventDefault(); input.click(); }
      if (ev.key === ' ') tekan(true);
    });
    input.addEventListener('keyup', function (ev) { if (ev.key === ' ') tekan(false); });
    input.addEventListener('blur', function () { tekan(false); });
    input.addEventListener('change', function () { e.classList.remove('is-aktif'); if (o.ubah) o.ubah(input.checked); });
    return { el: e, nilai: function () { return input.checked; }, atur: function (v) { input.checked = !!v; e.classList.remove('is-aktif'); } };
  };

  /* ---------------- slider: orbit putus-putus + planet bercincin ---------------- */
  S.slider = function (wadah, o) {
    o = o || {};
    var min = o.min == null ? 0 : o.min, maks = o.maks == null ? 100 : o.maks, satuan = o.satuan || '';
    var mati = !!(o.mati || o.kondisi === 'mati');
    var TEPI = 16;
    var e = el('div', 'a-slider', wadah);
    var badan = el('div', 'badan', e);
    lapis(badan, 'lintasan');
    var isi = lapis(badan, 'terisi');
    lapis(badan, 'putus');
    var bobin = el('span', 'bobin', badan, { 'aria-hidden': 'true' });
    var cap = el('span', 'cap', bobin);
    lapis(cap, 'bayang');
    var belakang = el('span', 'cincin belakang', cap);
    muka(belakang, 'diam sentuh mati');
    muka(cap, 'diam sentuh mati');
    var putar = el('span', 'putar', cap);
    lapis(putar, 'corak');
    lapis(cap, 'kilap');
    var depan = el('span', 'cincin depan', cap);
    muka(depan, 'diam sentuh mati');
    lapis(bobin, 'cincin-fokus');
    var input = el('input', 'masuk', badan, { type: 'range', min: min, max: maks, step: o.langkah == null ? 1 : o.langkah, 'aria-label': o.label || 'Penggeser' });
    input.value = o.nilai == null ? min : o.nilai;
    input.disabled = mati;
    var teks = el('span', 'angkanya', e);
    bekukan(e, o);
    muat('a-planet-sentuh a-cincin-depan-sentuh a-cincin-belakang-sentuh');

    function tempatkan() {
      var lebar = badan.clientWidth;
      var f = maks > min ? (input.value - min) / (maks - min) : 0;
      var x = TEPI + f * (lebar - 2 * TEPI);
      bobin.style.transform = 'translateX(' + (x - 18) + 'px)';
      /* permukaan planet berputar sejauh jalurnya, cincinnya ikut miring */
      putar.style.rotate = (f * 240) + 'deg';
      belakang.style.rotate = depan.style.rotate = (f * 40 - 30) + 'deg';
      isi.style.width = Math.max(8, x - 2) + 'px';
      teks.textContent = input.value + satuan;
      input.setAttribute('aria-valuetext', input.value + satuan);
    }
    new ResizeObserver(tempatkan).observe(badan);
    tempatkan();
    input.addEventListener('input', function () { tempatkan(); if (o.ubah) o.ubah(+input.value); });
    input.addEventListener('pointerdown', function () { e.classList.add('is-tekan'); });
    function lepas() { e.classList.remove('is-tekan'); }
    input.addEventListener('pointerup', lepas);
    input.addEventListener('pointercancel', lepas);
    input.addEventListener('blur', lepas);
    return { el: e, nilai: function () { return +input.value; }, atur: function (v) { input.value = v; tempatkan(); } };
  };

  /* ---------------- isian: bidang krem bergaris perak, dua lampu saat fokus ---------------- */
  S.isian = function (wadah, o) {
    o = o || {};
    var mati = !!(o.mati || o.kondisi === 'mati');
    var e = el('div', 'a-isian', wadah);
    if (o.lebar) e.style.width = typeof o.lebar === 'number' ? o.lebar + 'px' : o.lebar;
    muka(e, 'diam sentuh mati');
    lapis(e, 'garis diam'); lapis(e, 'garis teal'); lapis(e, 'ujung kiri'); lapis(e, 'ujung kanan');
    var input = el('input', 'masuk', e, { type: 'text', placeholder: o.contoh || '', 'aria-label': o.label || o.contoh || 'Isian', spellcheck: 'false' });
    input.value = o.nilai == null ? '' : o.nilai;
    input.disabled = mati;
    bekukan(e, o);
    muat('a-isian-sentuh a-garis-teal a-ujung-lampu');
    input.addEventListener('input', function () { if (o.ubah) o.ubah(input.value); });
    return { el: e, nilai: function () { return input.value; }, atur: function (v) { input.value = v; } };
  };

  /* ---------------- pilihanTurun: pintu palka berkenop bundar ---------------- */
  S.pilihanTurun = function (wadah, o) {
    o = o || {};
    var daftar = o.daftar || [];
    var mati = !!(o.mati || o.kondisi === 'mati');
    var id = 'a-pt' + (++nomor);
    var e = el('div', 'a-pilihanTurun', wadah);
    var t = tombol('pemicu', e, { role: 'combobox', 'aria-haspopup': 'listbox', 'aria-expanded': 'false', 'aria-controls': id, 'aria-label': o.label || 'Pilihan' });
    var muka_ = el('span', 'depan', t);
    muka(muka_, 'diam sentuh aktif mati');
    var teks = el('span', 'teks', muka_);
    lapis(muka_, 'kenop');
    fokus(t);
    var laci = el('div', 'laci', e);
    var cetak = el('div', 'cetak', laci);
    var ul = el('ul', 'struk', cetak, { id: id, role: 'listbox' });
    t.disabled = mati;
    muat('a-daftar a-palka-aktif a-palka-sentuh a-daftar-sorot');

    var pilih = typeof o.aktif === 'number' ? o.aktif : Math.max(0, daftar.indexOf(o.aktif)), sorot = pilih, buka = false;
    var butir = daftar.map(function (d, i) {
      var li = el('li', 'butir', ul, { id: id + '-' + i, role: 'option' });
      el('span', 'isinya', li).textContent = d;
      lapis(li, 'tanda');
      li.addEventListener('pointermove', function () { tunjuk(i); });
      li.addEventListener('pointerdown', function (ev) { ev.preventDefault(); });
      li.addEventListener('click', function () { ambil(i); });
      return li;
    });
    function tampil() {
      teks.textContent = daftar[pilih] == null ? '' : daftar[pilih];
      butir.forEach(function (li, i) { li.setAttribute('aria-selected', i === pilih); });
    }
    function tunjuk(i) {
      sorot = (i + daftar.length) % daftar.length;
      butir.forEach(function (li, j) { li.classList.toggle('is-sorot', j === sorot); });
      if (buka) {
        t.setAttribute('aria-activedescendant', id + '-' + sorot);
        var li = butir[sorot];
        if (li.offsetTop < ul.scrollTop) ul.scrollTop = li.offsetTop;
        else if (li.offsetTop + li.offsetHeight > ul.scrollTop + ul.clientHeight) ul.scrollTop = li.offsetTop + li.offsetHeight - ul.clientHeight;
      }
    }
    function luar(ev) { if (!e.contains(ev.target)) atel(false); }
    function atel(v) {
      if (mati || v === buka) return;
      buka = v;
      e.classList.toggle('is-buka', v);
      t.setAttribute('aria-expanded', v);
      if (v) { document.addEventListener('pointerdown', luar, true); tunjuk(pilih); }
      else { document.removeEventListener('pointerdown', luar, true); t.removeAttribute('aria-activedescendant'); }
    }
    function ambil(i) {
      var beda = i !== pilih;
      pilih = i; tampil(); atel(false); t.focus();
      if (beda && o.ubah) o.ubah(daftar[i]);
    }
    t.addEventListener('click', function () { atel(!buka); });
    t.addEventListener('blur', function () { atel(false); });
    t.addEventListener('keydown', function (ev) {
      var k = ev.key;
      if (!buka) {
        if (['ArrowDown', 'ArrowUp', 'Enter', ' '].indexOf(k) >= 0) { ev.preventDefault(); atel(true); }
        return;
      }
      if (k === 'Tab') return atel(false);
      if (['ArrowDown', 'ArrowUp', 'Home', 'End', 'Enter', ' ', 'Escape'].indexOf(k) < 0) return;
      ev.preventDefault();
      if (k === 'ArrowDown') tunjuk(sorot + 1);
      else if (k === 'ArrowUp') tunjuk(sorot - 1);
      else if (k === 'Home') tunjuk(0);
      else if (k === 'End') tunjuk(daftar.length - 1);
      else if (k === 'Escape') { ev.stopPropagation(); atel(false); }
      else ambil(sorot);
    });
    t.addEventListener('keyup', function (ev) { if (ev.key === ' ') ev.preventDefault(); });
    tampil();
    bekukan(e, o);
    if (o.kondisi === 'aktif') { e.classList.add('is-buka'); buka = true; tunjuk((pilih + 1) % daftar.length); }
    return {
      el: e, nilai: function () { return daftar[pilih]; },
      atur: function (v) { var i = typeof v === 'number' ? v : daftar.indexOf(v); if (i >= 0 && i < daftar.length) { pilih = i; tampil(); tunjuk(i); } }
    };
  };

  /* ---------------- angka: lensa kubah di atas cincin perak ---------------- */
  S.angka = function (wadah, o) {
    o = o || {};
    var des = o.desimal || 0;
    var langkah = o.langkah == null ? 1 : o.langkah;
    var min = o.min == null ? -Infinity : o.min, maks = o.maks == null ? Infinity : o.maks;
    var mati = !!(o.mati || o.kondisi === 'mati');
    function rapi(v) {
      var x = Math.min(maks, Math.max(min, v));
      x = Number(x.toFixed(des));
      return x === 0 ? 0 : x; /* buang -0 */
    }
    var nilai = rapi(Number(o.nilai) || 0);

    var akar = el('span', 'a-angka', wadah, { role: 'spinbutton', tabindex: mati ? '-1' : '0', 'aria-label': o.label || 'Angka' });
    if (mati) akar.setAttribute('aria-disabled', 'true');
    if (isFinite(min)) akar.setAttribute('aria-valuemin', min);
    if (isFinite(maks)) akar.setAttribute('aria-valuemax', maks);
    bekukan(akar, o);
    muat('a-lensa-sentuh a-lensa-nyala');
    muka(akar, 'diam sentuh mati');
    lapis(akar, 'panah kiri'); lapis(akar, 'panah kanan');
    lapis(akar, 'nyala');
    var deret = el('span', 'deret', akar, { 'aria-hidden': 'true' });
    var ketik = el('input', 'ketik', akar, { type: 'text', inputmode: 'decimal', 'aria-label': o.label || 'Ketik angka', tabindex: '-1' });
    lapis(akar, 'cincin-fokus');

    var sel = []; /* sel digit, urut dari KANAN */
    function tampil(arah) {
      var teks = nilai.toFixed(des);
      akar.setAttribute('aria-valuenow', nilai);
      akar.setAttribute('aria-valuetext', teks);
      var huruf = teks.split('').reverse();
      while (sel.length > huruf.length) sel.pop().el.remove();
      huruf.forEach(function (h, i) {
        var s = sel[i];
        if (!s) {
          s = sel[i] = { el: el('span', 'sel'), huruf: null };
          el('b', '', s.el);
          deret.prepend(s.el);
        }
        s.el.classList.toggle('titik', h === '.');
        if (s.huruf === h) return;
        var lama = s.huruf;
        s.huruf = h;
        s.el.firstChild.textContent = h;
        /* hanya digit yang berubah: yang lama naik sambil pudar, yang baru masuk dari bawah */
        if (!arah || lama == null || diam() || !s.el.firstChild.animate) return;
        var waktu = { duration: 180, easing: 'cubic-bezier(.2,.9,.3,1)' };
        s.el.firstChild.animate([{ transform: 'translateY(' + (arah * 80) + '%)', opacity: 0 }, { transform: 'none', opacity: 1 }], waktu);
        var bekas = s.el.querySelector('u');
        if (bekas) bekas.remove();
        bekas = el('u', '', s.el);
        bekas.textContent = lama;
        bekas.animate([{ transform: 'none', opacity: .8 }, { transform: 'translateY(' + (-arah * 80) + '%)', opacity: 0 }], waktu).onfinish = function () { this.effect.target.remove(); };
      });
    }
    function atur(v, dariPemakai) {
      var x = rapi(Number(v));
      if (!isFinite(x) || x === nilai) return;
      var arah = x > nilai ? 1 : -1;
      nilai = x;
      tampil(arah);
      if (dariPemakai && o.ubah) o.ubah(nilai);
    }
    tampil(0);

    var mengetik = false;
    function mulaiKetik(awal) {
      if (mati) return;
      mengetik = true;
      akar.classList.add('is-ketik');
      ketik.value = awal == null ? nilai.toFixed(des) : awal;
      ketik.focus();
      if (awal == null) ketik.select();
    }
    function selesaiKetik(simpan, fokusBalik) {
      if (!mengetik) return;
      mengetik = false;
      akar.classList.remove('is-ketik');
      if (simpan) {
        var t = ketik.value.trim().replace(',', '.');
        if (t !== '' && isFinite(Number(t))) atur(Number(t), true);
      }
      if (fokusBalik) akar.focus();
    }
    ketik.addEventListener('keydown', function (ev) {
      ev.stopPropagation();
      if (ev.key === 'Enter') { ev.preventDefault(); selesaiKetik(true, true); }
      else if (ev.key === 'Escape') { ev.preventDefault(); selesaiKetik(false, true); }
      else if (ev.key === 'ArrowUp' || ev.key === 'ArrowDown') {
        ev.preventDefault();
        var t = Number(ketik.value.trim().replace(',', '.'));
        atur((isFinite(t) ? t : nilai) + (ev.key === 'ArrowUp' ? langkah : -langkah), true);
        ketik.value = nilai.toFixed(des);
      }
    });
    ketik.addEventListener('blur', function () { selesaiKetik(true, false); });

    akar.addEventListener('keydown', function (ev) {
      if (mati || mengetik || ev.ctrlKey || ev.metaKey || ev.altKey) return;
      var naik = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1, PageUp: 10, PageDown: -10 }[ev.key];
      if (naik) { ev.preventDefault(); atur(nilai + naik * langkah, true); }
      else if (ev.key === 'Home' && isFinite(min)) { ev.preventDefault(); atur(min, true); }
      else if (ev.key === 'End' && isFinite(maks)) { ev.preventDefault(); atur(maks, true); }
      else if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); mulaiKetik(); }
      else if (/^[0-9.,-]$/.test(ev.key)) { ev.preventDefault(); mulaiKetik(ev.key); }
    });

    /* seret kiri-kanan (6 px per langkah); tanpa gerak = klik untuk mengetik */
    var tahan = null;
    akar.addEventListener('pointerdown', function (ev) {
      if (mati || mengetik || ev.button !== 0) return;
      ev.preventDefault();
      akar.focus({ preventScroll: true });
      akar.setPointerCapture(ev.pointerId);
      tahan = { x: ev.clientX, dasar: nilai, seret: false };
      akar.classList.add('is-tekan');
    });
    akar.addEventListener('pointermove', function (ev) {
      if (!tahan) return;
      var dx = ev.clientX - tahan.x;
      if (!tahan.seret && Math.abs(dx) < 3) return;
      tahan.seret = true;
      atur(tahan.dasar + Math.trunc(dx / 6) * langkah, true);
    });
    function lepas(ev) {
      if (!tahan) return;
      var klik = !tahan.seret && ev.type === 'pointerup';
      tahan = null;
      akar.classList.remove('is-tekan');
      if (klik) mulaiKetik();
    }
    akar.addEventListener('pointerup', lepas);
    akar.addEventListener('pointercancel', lepas);
    akar.addEventListener('lostpointercapture', lepas);

    return { el: akar, nilai: function () { return nilai; }, atur: function (v) { atur(v, false); } };
  };

  /* ---------------- info: antena parabola + balon sinyal ---------------- */
  var terbuka = null;
  addEventListener('keydown', function (ev) { if (ev.key === 'Escape' && terbuka) terbuka(); });
  addEventListener('scroll', function () { if (terbuka) terbuka(); }, true);
  addEventListener('resize', function () { if (terbuka) terbuka(); });

  S.info = function (wadah, o) {
    o = o || {};
    var mati = !!(o.mati || o.kondisi === 'mati');
    var id = 'a-info-' + (++nomor);
    var akar = tombol('a-info', wadah, { 'aria-label': 'Keterangan', 'aria-describedby': id });
    akar.disabled = mati;
    bekukan(akar, o);
    muat('a-antena-sentuh a-antena-tekan a-antena-aktif a-balon a-balon-sinyal');
    muka(akar, 'diam sentuh tekan aktif mati');
    lapis(akar, 'cincin-fokus');
    var teks = o.teks || '';
    /* teks untuk pembaca layar; balon yang terlihat ada di body supaya tidak terpotong panel */
    var sr = el('span', 'sr', akar, { id: id });
    sr.textContent = teks;
    var balon = null;

    function tutup() {
      if (!balon) return;
      balon.remove(); balon = null;
      akar.classList.remove('is-buka');
      if (terbuka === tutup) terbuka = null;
    }
    function buka() {
      if (mati || balon || !akar.isConnected) return;
      if (terbuka) terbuka();
      terbuka = tutup;
      balon = el('div', 'a-tag', document.body, { role: 'tooltip', 'aria-hidden': 'true' });
      el('span', '', balon).textContent = teks;
      var ekor = lapis(balon, 'sinyal');
      var r = akar.getBoundingClientRect(), lb = balon.offsetWidth, tb = balon.offsetHeight;
      var x = Math.max(4, Math.min(innerWidth - lb - 4, r.left + r.width / 2 - lb / 2));
      var atas = r.bottom + tb + 8 > innerHeight;
      balon.style.left = x + 'px';
      balon.style.top = (atas ? r.top - tb - 10 : r.bottom + 14) + 'px';
      balon.classList.toggle('di-atas', atas);
      /* anak absolute diukur dari dalam border, jadi tebal border dikurangi */
      ekor.style.left = (Math.max(12, Math.min(lb - 30, r.left + r.width / 2 - x - 9)) - balon.clientLeft) + 'px';
      akar.classList.add('is-buka');
      if (!diam() && balon.animate) balon.animate([{ opacity: 0, transform: 'translateY(' + (atas ? 6 : -6) + 'px) scale(.92)' }, { opacity: 1, transform: 'none' }], { duration: 220, easing: 'cubic-bezier(.2,1.65,.4,1)' });
    }
    akar.addEventListener('pointerenter', function () { if (!mati) buka(); });
    akar.addEventListener('pointerleave', function () { if (document.activeElement !== akar) tutup(); });
    akar.addEventListener('focus', buka);
    akar.addEventListener('blur', tutup);
    akar.addEventListener('click', buka);
    if (o.tampilkan) requestAnimationFrame(buka);

    return { el: akar, nilai: function () { return teks; }, atur: function (v) { teks = String(v); sr.textContent = teks; if (balon) { tutup(); buka(); } } };
  };
})(window.Alien);

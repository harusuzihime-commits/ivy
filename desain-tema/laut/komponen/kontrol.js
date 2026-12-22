/* Tema Dasar Laut, grup A: tombolUtama, tombolKecil, ukuran, pilihan, centang, slider, isian, pilihanTurun, angka, info.
   API sama dengan versi kucing (Kucing.x -> Laut.x). Rupa dari aset/a-*.svg; gerak = translate/scale/rotate/opacity.
   opsi.kondisi = 'sentuh' | 'tekan' | 'aktif' | 'fokus' | 'mati' membekukan rupa untuk halaman uji.
   Posisi yang mengikuti lebar ditulis sebagai left/width calc(%) supaya terbaca alat/kulit.py. */
window.Laut = window.Laut || {};
(function (S) {
  'use strict';
  var A = 'aset/';
  var TAHAN_MIN = 75, LEPAS = 260;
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
      if (v.mati != null) { e.disabled = !!v.mati; e.classList.toggle('is-mati', !!v.mati); if (v.mati) e.classList.remove('is-tekan', 'is-sentuh', 'is-lepas', 'is-nyala'); }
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

  /* ---------------- tombol utama: kerang mutiara ---------------- */
  S.tombolUtama = function (wadah, o) {
    o = o || {};
    var e = tombol('l-tombolUtama', wadah);
    lapis(e, 'dasar diam'); lapis(e, 'dasar mati');
    var cap = el('span', 'tutup', e);
    ['diam', 'sentuh', 'tekan', 'mati'].forEach(function (s) { lapis(cap, 'muka ' + s); });
    var label = el('span', 'lbl', cap);
    label.textContent = o.teks || '';
    lapis(e, 'mutiara diam'); lapis(e, 'mutiara mati'); lapis(e, 'kilat'); lapis(e, 'gelembung'); lapis(e, 'fokus');
    rasa(e);
    e.addEventListener('click', function () { if (o.klik) o.klik(); });
    muat('a-utama-tutup-sentuh a-utama-tutup-tekan a-utama-kilat a-gelembung');
    var api = { el: e, nilai: function () { return label.textContent; }, atur: function (v) { aturTombol(e, label, v); } };
    api.atur({ mati: !!(o.mati || o.kondisi === 'mati') });
    bekukan(e, o);
    return api;
  };

  /* ---------------- tombol kecil: kerikil kaca laut hijau / karang ---------------- */
  S.tombolKecil = function (wadah, o) {
    o = o || {};
    var e = tombol('l-tombolKecil' + (o.karang || o.rupa === 'karang' ? ' l-karang' : ''), wadah);
    lapis(e, 'dasar');
    var cap = el('span', 'cap', e);
    ['diam', 'sentuh', 'mati'].forEach(function (s) { lapis(cap, 'muka ' + s); });
    lapis(cap, 'kilap');
    var label = el('span', 'lbl', cap);
    label.textContent = o.teks || '';
    lapis(e, 'riak'); lapis(e, 'fokus');
    rasa(e);
    e.addEventListener('click', function () { if (o.klik) o.klik(); });
    var api = { el: e, nilai: function () { return label.textContent; }, atur: function (v) { aturTombol(e, label, v); } };
    api.atur({ mati: !!(o.mati || o.kondisi === 'mati') });
    bekukan(e, o);
    return api;
  };

  /* ---------------- ukuran: tujuh tutup kecil di satu ceruk ---------------- */
  S.ukuran = function (wadah, o) {
    o = o || {};
    var daftar = o.daftar || ['S', 'M', 'L', 'XL', 'XXL', '3XL', '4XL'], banyak = !!o.banyak;
    var mati = !!(o.mati || o.kondisi === 'mati');
    var e = el('div', 'l-ukuran' + (banyak ? ' l-banyak' : ''), wadah, { role: banyak ? 'group' : 'radiogroup', 'aria-label': 'Ukuran' });
    lapis(e, 'tali');
    var pilih = {}, chips = [], fokusKe = 0;
    muat('a-chip-aktif a-chip-banyak a-chip-sentuh a-chip-tekan');

    function segar(berurutan) {
      var urut = 0;
      chips.forEach(function (c, i) {
        var on = !!pilih[daftar[i]];
        /* "turun berurutan rapi": jeda 28 ms per tutup yang berubah */
        c.style.setProperty('--jeda', (berurutan && c.classList.contains('is-aktif') !== on ? urut++ * 28 : 0) + 'ms');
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
      var apung = el('span', 'apung', c);
      ['diam', 'sentuh', 'tekan', 'aktif', 'mati'].forEach(function (s) { lapis(apung, 'bola ' + s); });
      el('span', 'lbl', apung).textContent = d;
      lapis(c, 'fokus');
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
    if (mati) e.classList.add('is-mati');
    else if (o.kondisi) {
      var k = chips[o.ke != null ? o.ke : 0];
      if (o.kondisi !== 'aktif') k.classList.add('is-' + o.kondisi);
    }
    return { el: e, nilai: nilai, atur: set };
  };

  /* ---------------- pilihan: sakelar geser ---------------- */
  S.pilihan = function (wadah, o) {
    o = o || {};
    var daftar = o.daftar || [], mati = !!(o.mati || o.kondisi === 'mati');
    var e = el('div', 'l-pilihan' + (daftar.length > 2 ? ' l-tiga' : ''), wadah, { role: 'radiogroup' });
    lapis(e, 'tabung diam'); lapis(e, 'tabung mati');
    var kenop = el('span', 'kenop', e, { 'aria-hidden': 'true' });
    lapis(kenop, 'dalam');
    var usai = 0;
    var baris = el('div', 'deret', e), opsi = [];
    var aktif = typeof o.aktif === 'number' ? o.aktif : daftar.indexOf(o.aktif);
    aktif = Math.max(0, Math.min(daftar.length - 1, aktif));
    muat('a-pilihan-gelembung a-pilihan-gelembung-sentuh a-pilihan-riak');

    /* lebar kolom sama: posisi ditulis sebagai calc(%) sehingga ikut lebar tanpa diukur ulang */
    function taruh() {
      var n = daftar.length, k = '((100% - ' + (24 + 5 * (n - 1)) + 'px) / ' + n + ')';
      kenop.style.width = 'calc(' + k + ')';
      kenop.style.left = 'calc(12px + (' + k + ' + 5px) * ' + aktif + ')';
    }
    function tandai() {
      opsi.forEach(function (b, i) {
        b.classList.toggle('is-aktif', i === aktif);
        b.setAttribute('aria-checked', i === aktif);
        b.tabIndex = i === aktif ? 0 : -1;
      });
    }
    function pindah(i, beritahu) {
      if (i === aktif || i < 0 || i >= daftar.length) return;
      if (!diam() && !mati) {
        e.classList.remove('l-geser'); void e.offsetWidth; e.classList.add('l-geser');
        clearTimeout(usai); usai = setTimeout(function () { e.classList.remove('l-geser'); }, 300);
      }
      aktif = i; tandai(); taruh();
      if (beritahu && o.ubah) o.ubah(daftar[aktif]);
    }
    daftar.forEach(function (d, i) {
      var b = tombol('opsi', baris, { role: 'radio' });
      b.disabled = mati;
      if (mati) b.classList.add('is-mati');
      lapis(b, 'riak');
      lapis(b, 'gel diam'); lapis(b, 'gel sentuh'); lapis(b, 'gel mati');
      el('span', 'lbl', b).textContent = d;
      lapis(b, 'fokus');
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
    tandai(); taruh();
    if (mati) e.classList.add('is-mati');
    else if (o.kondisi === 'sentuh' || o.kondisi === 'tekan' || o.kondisi === 'fokus') opsi[aktif].classList.add('is-' + o.kondisi);
    return { el: e, nilai: function () { return daftar[aktif]; }, atur: function (v) { pindah(typeof v === 'number' ? v : daftar.indexOf(v), false); } };
  };

  /* ---------------- centang: tiram persegi, tercentang = mutiara ---------------- */
  S.centang = function (wadah, o) {
    o = o || {};
    var mati = !!(o.mati || o.kondisi === 'mati');
    var e = el('label', 'l-centang', wadah);
    var input = el('input', 'masuk', e, { type: 'checkbox' });
    var kotak = el('span', 'kunci', e, { 'aria-hidden': 'true' });
    var tiram = el('span', 'tiram', kotak);
    ['diam', 'sentuh', 'aktif', 'mati'].forEach(function (s) { lapis(tiram, 'muka ' + s); });
    lapis(tiram, 'mutiara diam'); lapis(tiram, 'mutiara mati'); lapis(tiram, 'kilat');
    lapis(kotak, 'fokus');
    el('span', 'teks', e).textContent = o.teks == null ? '' : o.teks;
    input.checked = o.kondisi === 'aktif' || !!o.aktif;
    input.disabled = mati;
    bekukan(e, o);
    muat('a-centang-sentuh a-centang-aktif a-centang-mutiara a-centang-kilat');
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
    input.addEventListener('change', function () {
      e.classList.toggle('l-jatuh', input.checked);
      if (o.ubah) o.ubah(input.checked);
    });
    return { el: e, nilai: function () { return input.checked; }, atur: function (v) { input.checked = !!v; e.classList.remove('l-jatuh'); } };
  };

  /* ---------------- slider: fader bergaris ukur ---------------- */
  S.slider = function (wadah, o) {
    o = o || {};
    var min = o.min == null ? 0 : o.min, maks = o.maks == null ? 100 : o.maks, satuan = o.satuan || '';
    var mati = !!(o.mati || o.kondisi === 'mati');
    var e = el('div', 'l-slider', wadah);
    var badan = el('div', 'badan', e);
    lapis(badan, 'ukur');
    var sisa = lapis(badan, 'tali sisa'), isi = lapis(badan, 'tali terisi');
    var lkiri = lapis(badan, 'lengkung kiri'), lkanan = lapis(badan, 'lengkung kanan');
    lapis(badan, 'simpul awal'); lapis(badan, 'simpul akhir');
    var fader = el('span', 'fader', badan, { 'aria-hidden': 'true' });
    var cap = el('span', 'cap', fader);
    lapis(cap, 'muka diam'); lapis(cap, 'muka sentuh'); lapis(cap, 'muka mati');
    lapis(fader, 'fokus');
    var input = el('input', 'masuk', badan, { type: 'range', min: min, max: maks, step: o.langkah == null ? 1 : o.langkah, 'aria-label': o.label || 'Penggeser' });
    input.value = o.nilai == null ? min : o.nilai;
    input.disabled = mati;
    var teks = el('span', 'angkanya', e);
    bekukan(e, o);
    muat('a-slider-pemberat-sentuh a-slider-lengkung-kiri a-slider-lengkung-kanan');

    function tempatkan() {
      var f = maks > min ? (input.value - min) / (maks - min) : 0;
      var x = 'calc(2px + (100% - 28px) * ' + f + ')';  /* tepi kiri pemberat; tengahnya 14 px + f*(w-28), sama dengan Ivy */
      var p = 'calc(8px + (100% - 28px) * ' + f + ')';  /* panjang tali terisi (sampai tengah pemberat) */
      fader.style.left = x;
      isi.style.width = lkiri.style.width = p;
      sisa.style.left = lkanan.style.left = 'calc(14px + (100% - 28px) * ' + f + ')';
      teks.textContent = input.value + satuan;
      input.setAttribute('aria-valuetext', input.value + satuan);
    }
    tempatkan();
    input.addEventListener('input', function () { tempatkan(); if (o.ubah) o.ubah(+input.value); });
    input.addEventListener('pointerdown', function () { e.classList.add('is-tekan'); });
    function lepas() { e.classList.remove('is-tekan'); }
    input.addEventListener('pointerup', lepas);
    input.addEventListener('pointercancel', lepas);
    input.addEventListener('blur', lepas);
    return { el: e, nilai: function () { return +input.value; }, atur: function (v) { input.value = v; tempatkan(); } };
  };

  /* ---------------- isian: slot kertas label ---------------- */
  S.isian = function (wadah, o) {
    o = o || {};
    var mati = !!(o.mati || o.kondisi === 'mati');
    var e = el('div', 'l-isian', wadah);
    if (o.lebar) e.style.width = typeof o.lebar === 'number' ? o.lebar + 'px' : o.lebar;
    lapis(e, 'bingkai'); lapis(e, 'nyala'); lapis(e, 'susur');
    var input = el('input', 'masuk', e, { type: 'text', placeholder: o.contoh || '', 'aria-label': o.label || o.contoh || 'Isian', spellcheck: 'false' });
    input.value = o.nilai == null ? '' : o.nilai;
    input.disabled = mati;
    bekukan(e, o);
    muat('a-isian-sentuh a-isian-nyala a-isian-susur');
    input.addEventListener('input', function () { if (o.ubah) o.ubah(input.value); });
    return { el: e, nilai: function () { return input.value; }, atur: function (v) { input.value = v; } };
  };

  /* ---------------- pilihanTurun: slot + struk tercetak ---------------- */
  S.pilihanTurun = function (wadah, o) {
    o = o || {};
    var daftar = o.daftar || [];
    var mati = !!(o.mati || o.kondisi === 'mati');
    var id = 'l-pt' + (++nomor);
    var e = el('div', 'l-pilihanTurun', wadah);
    var t = tombol('pemicu', e, { role: 'combobox', 'aria-haspopup': 'listbox', 'aria-expanded': 'false', 'aria-controls': id, 'aria-label': o.label || 'Pilihan' });
    lapis(t, 'bingkai');
    var teks = el('span', 'teks', t);
    var kunci = el('span', 'kunci', t, { 'aria-hidden': 'true' });
    lapis(kunci, 'muka diam'); lapis(kunci, 'muka sentuh'); lapis(kunci, 'muka aktif'); lapis(kunci, 'muka mati');
    lapis(kunci, 'panah diam'); lapis(kunci, 'panah aktif'); lapis(kunci, 'panah mati');
    lapis(t, 'fokus');
    var laci = el('div', 'laci', e);
    var cetak = el('div', 'cetak', laci);
    var ul = el('ul', 'daftar', cetak, { id: id, role: 'listbox' });
    lapis(laci, 'sisik');
    t.disabled = mati;
    muat('a-turun-laci a-turun-kunci-aktif a-turun-kunci-sentuh a-turun-sorot a-turun-sisik');

    var pilih = typeof o.aktif === 'number' ? o.aktif : Math.max(0, daftar.indexOf(o.aktif)), sorot = pilih, buka = false;
    var butir = daftar.map(function (d, i) {
      var li = el('li', 'butir', ul, { id: id + '-' + i, role: 'option' });
      li.style.setProperty('--urut', i);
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

  /* ---------------- angka: jendela balik + roda gerigi ---------------- */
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

    var akar = el('span', 'l-angka', wadah, { role: 'spinbutton', tabindex: mati ? '-1' : '0', 'aria-label': o.label || 'Angka' });
    if (mati) akar.setAttribute('aria-disabled', 'true');
    if (isFinite(min)) akar.setAttribute('aria-valuemin', min);
    if (isFinite(maks)) akar.setAttribute('aria-valuemax', maks);
    bekukan(akar, o);
    muat('a-angka-cakram-sentuh a-angka-nyala');
    lapis(akar, 'cakram diam'); lapis(akar, 'cakram sentuh'); lapis(akar, 'cakram mati'); lapis(akar, 'nyala');
    var deret = el('span', 'deret', akar, { 'aria-hidden': 'true' });
    var ketik = el('input', 'ketik', akar, { type: 'text', inputmode: 'decimal', 'aria-label': o.label || 'Ketik angka', tabindex: '-1' });
    lapis(akar, 'fokus');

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
          deret.prepend(s.el);
        }
        s.el.classList.toggle('titik', h === '.' || h === '-');
        if (s.huruf === h) return;
        var lama = s.huruf;
        s.huruf = h;
        s.el.textContent = h;
        /* digit bergulung: yang baru datang dari bawah saat naik, dari atas saat turun */
        if (arah && lama != null && !diam() && s.el.animate)
          s.el.animate([{ transform: 'translateY(' + (arah * 9) + 'px)', opacity: 0 }, { transform: 'none', opacity: 1 }], { duration: 170, easing: 'cubic-bezier(.2,1.4,.4,1)' });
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

  /* ---------------- info: tombol bulat + balon layar kecil ---------------- */
  var terbuka = null;
  addEventListener('keydown', function (ev) { if (ev.key === 'Escape' && terbuka) terbuka(); });
  addEventListener('scroll', function () { if (terbuka) terbuka(); }, true);
  addEventListener('resize', function () { if (terbuka) terbuka(); });

  S.info = function (wadah, o) {
    o = o || {};
    var mati = !!(o.mati || o.kondisi === 'mati');
    var id = 'l-info-' + (++nomor);
    var akar = tombol('l-info', wadah, { 'aria-label': 'Keterangan' });
    akar.disabled = mati;
    bekukan(akar, o);
    muat('a-info-sentuh a-info-tekan a-info-aktif a-info-balon a-info-ekor');
    var koin = el('span', 'koin', akar, { 'aria-hidden': 'true' });
    ['diam', 'sentuh', 'tekan', 'aktif', 'mati'].forEach(function (s) { lapis(koin, 'rupa ' + s); });
    var teks = o.teks || '';
    /* keterangan untuk pembaca layar; balon yang terlihat ada di body supaya tidak terpotong panel */
    akar.setAttribute('aria-description', teks);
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
      balon = el('div', 'l-balon', document.body, { role: 'tooltip', 'aria-hidden': 'true' });
      el('span', '', balon).textContent = teks;
      var ekor = lapis(balon, 'ekor');
      var r = akar.getBoundingClientRect(), lb = balon.offsetWidth, tb = balon.offsetHeight;
      var x = Math.max(4, Math.min(innerWidth - lb - 4, r.left + r.width / 2 - lb / 2));
      var atas = r.bottom + tb + 8 > innerHeight;
      balon.style.left = x + 'px';
      balon.style.top = (atas ? r.top - tb - 3 : r.bottom + 4) + 'px';
      balon.classList.toggle('di-atas', atas);
      /* anak absolute diukur dari dalam border, jadi tebal border dikurangi */
      ekor.style.left = (Math.max(14, Math.min(lb - 28, r.left + r.width / 2 - x - 7)) - balon.clientLeft) + 'px';
      akar.classList.add('is-buka');
      if (!diam() && balon.animate) balon.animate([{ opacity: 0, transform: 'translateY(' + (atas ? 6 : -6) + 'px) scale(.92)' }, { opacity: 1, transform: 'none' }], { duration: 240, easing: 'cubic-bezier(.2,1.5,.4,1)' });
    }
    akar.addEventListener('pointerenter', function () { if (!mati) buka(); });
    akar.addEventListener('pointerleave', function () { if (document.activeElement !== akar) tutup(); });
    akar.addEventListener('focus', buka);
    akar.addEventListener('blur', tutup);
    akar.addEventListener('click', buka);
    if (o.tampilkan) requestAnimationFrame(buka);

    return { el: akar, nilai: function () { return teks; }, atur: function (v) { teks = String(v); akar.setAttribute('aria-description', teks); if (balon) { tutup(); buka(); } } };
  };
})(window.Laut);

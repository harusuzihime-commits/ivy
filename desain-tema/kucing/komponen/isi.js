// Grup "isi": kotakGambar, angka, info, jalur, pemisah, lencana, pesan. Skrip biasa (dibuka lewat file://).
window.Kucing = window.Kucing || {};
(function () {
  'use strict';
  const A = 'aset/';
  const beku = () => /[?&]beku\b/.test(location.search);
  const diam = () => beku() || matchMedia('(prefers-reduced-motion: reduce)').matches;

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
    if (o.kondisi) n.classList.add('k-' + nama + '--' + o.kondisi);
    if (o.mati) n.classList.add('k-' + nama + '--mati');
  };
  const PEGAS = 'cubic-bezier(.3,1.7,.45,1)';

  /* ---------------- kotakGambar: kardus kecil terbuka ---------------- */
  Kucing.kotakGambar = (wadah, o = {}) => {
    const mati = !!(o.mati || o.kondisi === 'mati');
    const besar = !!o.besar;
    const akar = el('button', 'k-kotakGambar' + (besar ? ' k-kotakGambar--besar' : ''), wadah, { type: 'button' });
    akar.style.height = (o.tinggi || (besar ? 172 : 108)) + 'px';
    akar.disabled = mati;
    bekukan(akar, 'kotakGambar', o);
    muat(['isi-kotak-muka-sentuh']);

    lapis('k-kotakGambar__dalam', akar);
    const rongga = lapis('k-kotakGambar__rongga', akar);
    lapis('k-kotakGambar__lipat', rongga);
    gbr('isi-kotak-cap', 'k-kotakGambar__cap', rongga);
    gbr('isi-kotak-tisu', 'k-kotakGambar__tisu', rongga);
    gbr('isi-kotak-kucing', 'k-kotakGambar__kucing', rongga);
    const isi = lapis('k-kotakGambar__isi', rongga);
    gbr('isi-kotak-baju', 'k-kotakGambar__baju', isi);
    if (!besar) gbr('isi-kotak-tambah', 'k-kotakGambar__tambah', isi);
    lapis('k-kotakGambar__bayang', rongga);
    const foto = lapis('k-kotakGambar__foto', rongga);
    const gambar = el('img', '', foto, { alt: '', draggable: 'false' });
    lapis('k-kotakGambar__muka', akar);
    lapis('k-kotakGambar__serat', akar);
    lapis('k-kotakGambar__bibir', akar);
    lapis('k-kotakGambar__tutup k-kotakGambar__tutup--kiri', akar);
    lapis('k-kotakGambar__tutup k-kotakGambar__tutup--kanan', akar);
    lapis('k-kotakGambar__rapat', akar);
    const label = el('span', 'k-kotakGambar__label', akar);
    el('span', 'k-kotakGambar__teks', label).textContent = o.teks || '';
    if (o.ket) el('span', 'k-kotakGambar__ket', label).textContent = o.ket;
    gbr('isi-kotak-selotip', 'k-kotakGambar__selotip', label);
    lapis('k-kotakGambar__fokus', akar);

    let sumber = null;
    function atur(v) {
      sumber = (v && v.gambar) || null;
      if (sumber) gambar.src = sumber; else gambar.removeAttribute('src');
      akar.classList.toggle('is-isi', !!sumber);
      if (sumber) gerak(foto, [{ translate: '0 22px', opacity: 0 }, { translate: '0 0', opacity: 1 }], { duration: 320, easing: PEGAS });
      if (o.ubah) o.ubah(sumber);
    }

    akar.addEventListener('click', () => { if (o.klik) o.klik(); });

    // seret file: penghitung masuk/keluar supaya tidak berkedip di atas anak elemen
    let dalam = 0;
    const adaBerkas = e => !mati && e.dataTransfer && Array.from(e.dataTransfer.types).includes('Files');
    const usai = () => { dalam = 0; akar.classList.remove('is-seret'); };
    akar.addEventListener('dragenter', e => {
      if (!adaBerkas(e)) return;
      e.preventDefault(); dalam++; akar.classList.add('is-seret');
    });
    akar.addEventListener('dragover', e => { if (adaBerkas(e)) e.preventDefault(); });
    akar.addEventListener('dragleave', e => { if (adaBerkas(e) && --dalam <= 0) usai(); });
    akar.addEventListener('drop', e => {
      if (!adaBerkas(e)) return;
      e.preventDefault(); usai();
      // hap: tutup menutup sebentar lalu terbuka lagi
      akar.classList.add('is-hap');
      setTimeout(() => akar.classList.remove('is-hap'), diam() ? 0 : 380);
      gerak(akar, [{ scale: '1 1' }, { scale: '1.03 .95', offset: .3 }, { scale: '.99 1.015', offset: .65 }, { scale: '1 1' }], { duration: 340 });
      if (o.seret) o.seret(e.dataTransfer.files);
    });
    return { el: akar, nilai: () => sumber, atur };
  };

  /* ---------------- angka: label kaleng dengan roda angka ---------------- */
  Kucing.angka = (wadah, o = {}) => {
    const des = o.desimal ?? 0;
    const langkah = o.langkah ?? 1;
    const min = o.min ?? -Infinity, maks = o.maks ?? Infinity;
    const mati = !!(o.mati || o.kondisi === 'mati');
    const rapi = v => {
      let x = Math.min(maks, Math.max(min, v));
      x = Number(x.toFixed(des));
      return x === 0 ? 0 : x; // buang -0
    };
    let nilai = rapi(Number(o.nilai) || 0);

    const akar = el('span', 'k-angka', wadah, { role: 'spinbutton', tabindex: mati ? '-1' : '0', 'aria-label': o.label || 'Angka' });
    if (mati) akar.setAttribute('aria-disabled', 'true');
    if (isFinite(min)) akar.setAttribute('aria-valuemin', min);
    if (isFinite(maks)) akar.setAttribute('aria-valuemax', maks);
    bekukan(akar, 'angka', o);
    muat(['isi-angka-sentuh', 'isi-angka-tekan', 'isi-angka-aktif']);
    lapis('k-angka__kaleng', akar);
    const roda = lapis('k-angka__roda', akar);
    const jendela = lapis('k-angka__jendela', akar);
    const ketik = el('input', 'k-angka__ketik', akar, { type: 'text', inputmode: 'decimal', 'aria-label': o.label || 'Ketik angka', tabindex: '-1' });

    let sel = []; // sel digit, urut dari KANAN
    function tampil(arah) {
      const teks = nilai.toFixed(des);
      akar.setAttribute('aria-valuenow', nilai);
      akar.setAttribute('aria-valuetext', teks);
      const huruf = teks.split('').reverse();
      while (sel.length > huruf.length) sel.pop().remove();
      huruf.forEach((h, i) => {
        let s = sel[i];
        if (!s) {
          s = sel[i] = el('span', 'k-angka__sel');
          jendela.prepend(s);
        }
        const lama = s.lastElementChild;
        if (lama && lama.textContent === h) return;
        s.replaceChildren();
        const baru = el('span', '', s);
        baru.textContent = h;
        if (arah && lama && !diam()) {
          s.appendChild(lama); s.appendChild(baru);
          lama.className = 'k-angka__keluar';
          const a = gerak(lama, [{ translate: '0 0', opacity: 1 }, { translate: `0 ${-arah * 100}%`, opacity: 0 }], { duration: 160, easing: 'ease-out', fill: 'forwards' });
          if (a) a.onfinish = () => lama.remove(); else lama.remove();
          gerak(baru, [{ translate: `0 ${arah * 100}%` }, { translate: '0 0' }], { duration: 230, easing: PEGAS });
        }
      });
    }
    function atur(v, dariPemakai) {
      const x = rapi(Number(v));
      if (!isFinite(x) || x === nilai) return;
      const arah = x > nilai ? 1 : -1;
      nilai = x;
      tampil(arah);
      if (dariPemakai && o.ubah) o.ubah(nilai);
    }
    tampil(0);

    let mengetik = false;
    function mulaiKetik(awal) {
      if (mati) return;
      mengetik = true;
      akar.classList.add('is-ketik');
      ketik.value = awal ?? nilai.toFixed(des);
      ketik.focus();
      if (awal == null) ketik.select();
    }
    function selesaiKetik(simpan, fokusBalik) {
      if (!mengetik) return;
      mengetik = false;
      akar.classList.remove('is-ketik');
      if (simpan) {
        const t = ketik.value.trim().replace(',', '.');
        if (t !== '' && isFinite(Number(t))) atur(Number(t), true);
      }
      if (fokusBalik) akar.focus();
    }
    ketik.addEventListener('keydown', e => {
      e.stopPropagation();
      if (e.key === 'Enter') { e.preventDefault(); selesaiKetik(true, true); }
      else if (e.key === 'Escape') { e.preventDefault(); selesaiKetik(false, true); }
      else if (e.key === 'ArrowUp' || e.key === 'ArrowDown') {
        e.preventDefault();
        const t = Number(ketik.value.trim().replace(',', '.'));
        atur((isFinite(t) ? t : nilai) + (e.key === 'ArrowUp' ? langkah : -langkah), true);
        ketik.value = nilai.toFixed(des);
      }
    });
    ketik.addEventListener('blur', () => selesaiKetik(true, false));

    akar.addEventListener('keydown', e => {
      if (mati || mengetik || e.ctrlKey || e.metaKey || e.altKey) return;
      const naik = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1, PageUp: 10, PageDown: -10 }[e.key];
      if (naik) { e.preventDefault(); atur(nilai + naik * langkah, true); }
      else if (e.key === 'Home' && isFinite(min)) { e.preventDefault(); atur(min, true); }
      else if (e.key === 'End' && isFinite(maks)) { e.preventDefault(); atur(maks, true); }
      else if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); mulaiKetik(); }
      else if (/^[0-9.,-]$/.test(e.key)) { e.preventDefault(); mulaiKetik(e.key); }
    });

    // seret kiri-kanan (6 px per langkah); tanpa gerak = klik untuk mengetik
    let tahan = null;
    akar.addEventListener('pointerdown', e => {
      if (mati || mengetik || e.button !== 0) return;
      e.preventDefault();
      akar.focus({ preventScroll: true });
      akar.setPointerCapture(e.pointerId);
      tahan = { x: e.clientX, dasar: nilai, seret: false };
      akar.classList.add('is-tekan');
    });
    akar.addEventListener('pointermove', e => {
      if (!tahan) return;
      const dx = e.clientX - tahan.x;
      if (!tahan.seret && Math.abs(dx) < 3) return;
      tahan.seret = true;
      if (!diam()) roda.style.backgroundPositionX = dx + 'px';
      atur(tahan.dasar + Math.trunc(dx / 6) * langkah, true);
    });
    const lepas = e => {
      if (!tahan) return;
      const klik = !tahan.seret && e.type === 'pointerup';
      tahan = null;
      akar.classList.remove('is-tekan');
      if (klik) mulaiKetik();
    };
    akar.addEventListener('pointerup', lepas);
    akar.addEventListener('pointercancel', lepas);
    akar.addEventListener('lostpointercapture', lepas);

    return { el: akar, nilai: () => nilai, atur: v => atur(v, false) };
  };

  /* ---------------- info: koin lonceng + balon kertas ---------------- */
  let nomor = 0, terbuka = null;
  addEventListener('keydown', e => { if (e.key === 'Escape' && terbuka) terbuka(); });
  addEventListener('scroll', () => { if (terbuka) terbuka(); }, true);
  addEventListener('resize', () => { if (terbuka) terbuka(); });

  Kucing.info = (wadah, o = {}) => {
    const mati = !!(o.mati || o.kondisi === 'mati');
    const id = 'k-info-' + (++nomor);
    const akar = el('button', 'k-info', wadah, { type: 'button', 'aria-label': 'Keterangan', 'aria-describedby': id });
    akar.disabled = mati;
    bekukan(akar, 'info', o);
    muat(['isi-info-sentuh', 'isi-info-tekan', 'isi-info-aktif', 'isi-info-balon', 'isi-info-ekor']);
    const koin = lapis('k-info__koin', akar);
    let teks = o.teks || '';
    // teks untuk pembaca layar; balon yang terlihat ada di body supaya tidak terpotong panel
    const sr = el('span', 'k-info__sr', akar, { id });
    sr.textContent = teks;
    let balon = null;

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
      balon = el('div', 'k-info__balon', document.body, { role: 'tooltip', 'aria-hidden': 'true' });
      el('span', '', balon).textContent = teks;
      const ekor = gbr('isi-info-ekor', 'k-info__ekor', balon);
      const r = akar.getBoundingClientRect(), lb = balon.offsetWidth, tb = balon.offsetHeight;
      const x = Math.max(6, Math.min(innerWidth - lb - 6, r.left + r.width / 2 - lb / 2));
      const atas = r.bottom + tb + 8 > innerHeight;
      balon.style.left = x + 'px';
      balon.style.top = (atas ? r.top - tb - 4 : r.bottom + 4) + 'px';
      balon.classList.toggle('k-info__balon--atas', atas);
      // anak absolute diukur dari dalam border, jadi tebal border dikurangi
      ekor.style.left = (Math.max(8, Math.min(lb - 26, r.left + r.width / 2 - x - 9)) - balon.clientLeft) + 'px';
      akar.classList.add('is-buka');
      gerak(balon, [{ opacity: 0, scale: '.85', translate: `0 ${atas ? 6 : -6}px` }, { opacity: 1, scale: '1', translate: '0 0' }], { duration: 240, easing: PEGAS });
    }
    function goyang() {
      gerak(koin, [0, 18, -13, 8, -4, 0].map(d => ({ rotate: d + 'deg' })), { duration: 620, easing: 'ease-in-out' });
    }
    akar.addEventListener('pointerenter', () => { if (!mati) { goyang(); buka(); } });
    akar.addEventListener('pointerleave', () => { if (document.activeElement !== akar) tutup(); });
    akar.addEventListener('focus', buka);
    akar.addEventListener('blur', tutup);
    akar.addEventListener('click', () => { goyang(); buka(); });
    if (o.kondisi === 'aktif') requestAnimationFrame(() => { if (o.tampilkan) buka(); });

    return { el: akar, nilai: () => teks, atur: v => { teks = String(v); sr.textContent = teks; if (balon) { tutup(); buka(); } } };
  };

  /* ---------------- jalur: label kiriman, dipotong di depan ---------------- */
  Kucing.jalur = (wadah, o = {}) => {
    const akar = el('div', 'k-jalur', wadah);
    bekukan(akar, 'jalur', o);
    lapis('k-jalur__label', akar);
    const teksEl = el('span', 'k-jalur__teks', akar);
    let penuh = o.teks || '';
    function potong() {
      if (!akar.isConnected || !teksEl.clientWidth) return;
      const muatkah = () => teksEl.scrollWidth <= teksEl.clientWidth;
      teksEl.textContent = penuh;
      if (muatkah()) return;
      let a = 1, b = penuh.length; // jumlah huruf depan yang dibuang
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

  /* ---------------- pemisah: benang wol bersimpul ---------------- */
  let urutan = 0;
  Kucing.pemisah = (wadah, o = {}) => {
    const akar = el('div', 'k-pemisah', wadah, { role: 'separator' });
    bekukan(akar, 'pemisah', o);
    lapis('k-pemisah__benang', akar);
    const simpul = gbr('isi-pemisah-simpul', 'k-pemisah__simpul', akar);
    let posisi = [22, 74, 46, 63][urutan++ % 4];
    const atur = v => { if (v != null) posisi = Number(v); simpul.style.left = posisi + '%'; };
    atur();
    return { el: akar, nilai: () => posisi, atur };
  };

  /* ---------------- lencana: washi tape ---------------- */
  Kucing.lencana = (wadah, o = {}) => {
    const akar = el('span', 'k-lencana', wadah);
    bekukan(akar, 'lencana', o);
    lapis('k-lencana__tape', akar);
    lapis('k-lencana__motif', akar);
    const t = el('span', 'k-lencana__teks', akar);
    t.textContent = o.teks || '';
    return { el: akar, nilai: () => t.textContent, atur: v => { t.textContent = v; } };
  };

  /* ---------------- pesan: kertas tempel ---------------- */
  Kucing.pesan = (wadah, o = {}) => {
    const akar = el('div', 'k-pesan', wadah);
    bekukan(akar, 'pesan', o);
    lapis('k-pesan__kertas', akar);
    lapis('k-pesan__serat', akar);
    const t = el('p', 'k-pesan__teks', akar);
    const selotip = gbr('isi-pesan-selotip', 'k-pesan__selotip', akar);
    gbr('isi-pesan-cakar', 'k-pesan__cakar', akar);
    muat(['isi-pesan-masalah', 'isi-pesan-selotip-masalah']);
    let jenis = o.jenis === 'masalah' ? 'masalah' : 'biasa';
    function atur(v) {
      if (typeof v === 'string') v = { teks: v };
      v = v || {};
      if (v.jenis) jenis = v.jenis === 'masalah' ? 'masalah' : 'biasa';
      if (v.teks != null) t.textContent = v.teks;
      const m = jenis === 'masalah';
      akar.classList.toggle('k-pesan--masalah', m);
      akar.setAttribute('role', m ? 'alert' : 'status');
      selotip.src = A + 'isi-pesan-selotip' + (m ? '-masalah' : '') + '.svg';
      // jatuh lalu menempel
      gerak(akar, [
        { translate: '0 -16px', rotate: '-4deg', scale: '1.05', opacity: 0 },
        { translate: '0 2px', rotate: '1.2deg', scale: '.99 .97', opacity: 1, offset: .55 },
        { translate: '0 -1px', rotate: '-.4deg', scale: '1', offset: .8 },
        { translate: '0 0', rotate: '0deg', scale: '1', opacity: 1 }], { duration: 420, easing: 'ease-out' });
    }
    atur({ teks: o.teks || '', jenis });
    return { el: akar, nilai: () => ({ teks: t.textContent, jenis }), atur };
  };
})();

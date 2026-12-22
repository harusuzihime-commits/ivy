window.Kucing = window.Kucing || {};
(() => {
const kurangi = matchMedia('(prefers-reduced-motion: reduce)');
const buat = (tag, kelas, induk, attr) => {
  const e = document.createElement(tag);
  if (kelas) e.className = kelas;
  for (const k in attr || {}) e.setAttribute(k, attr[k]);
  if (induk) induk.appendChild(e);
  return e;
};
const gambar = (nama, kelas, induk) => buat('img', kelas, induk, { src: 'aset/' + nama + '.svg', alt: '', draggable: 'false' });
const bekukan = (el, nama, o) => { if (o.kondisi) el.classList.add('k-' + nama + '--' + o.kondisi); if (o.mati || o.kondisi === 'mati') el.classList.add('k-' + nama + '--mati'); };

/* ---------- slider: bola wol ---------- */
Kucing.slider = (wadah, o = {}) => {
  const min = o.min ?? 0, maks = o.maks ?? 100, satuan = o.satuan ?? '';
  const mati = !!(o.mati || o.kondisi === 'mati');
  const el = buat('div', 'k-slider', wadah);
  const badan = buat('div', 'k-slider-badan', el);
  buat('div', 'k-slider-alur', badan);
  const benang = buat('div', 'k-slider-benang', badan, { 'aria-hidden': 'true' });
  const ekor = gambar('slider-benang-ekor' + (mati ? '-mati' : ''), 'k-slider-ekor', badan);
  gambar('slider-pasak' + (mati ? '-mati' : ''), 'k-slider-pasak', badan);
  const bola = buat('div', 'k-slider-bola', badan);
  gambar('slider-bola-bayang', 'k-slider-lapis', bola);
  const badanBola = buat('div', 'k-slider-badanbola', bola);
  const helai = gambar('slider-bola-helai' + (mati ? '-mati' : ''), 'k-slider-lapis', badanBola);
  gambar('slider-bola-cahaya', 'k-slider-lapis', badanBola);
  gambar('slider-fokus', 'k-slider-fokus', bola);
  const input = buat('input', 'k-slider-input', badan, { type: 'range', min, max: maks, step: o.langkah ?? 1, 'aria-label': o.label || 'Penggeser' });
  input.value = o.nilai ?? min;
  input.disabled = mati;
  const teks = buat('span', 'k-slider-nilai', el);
  bekukan(el, 'slider', o);

  const R = 13.5, TEPI = 15;
  // letak ditulis sebagai calc() atas lebar badan, jadi ikut melar tanpa dihitung ulang
  const bagian = () => maks > min ? (input.value - min) / (maks - min) : 0;
  function goyang(kuat) {
    if (kurangi.matches) return;
    ekor.animate([{ rotate: '0deg' }, { rotate: 14 * kuat + 'deg' }, { rotate: -9 * kuat + 'deg' }, { rotate: 4 * kuat + 'deg' }, { rotate: '0deg' }], { duration: 640, easing: 'ease-out' });
    benang.animate([{ translate: '0 0' }, { translate: `0 ${1.8 * kuat}px` }, { translate: `0 ${-1.1 * kuat}px` }, { translate: '0 0' }], { duration: 420, easing: 'ease-out' });
  }
  function tempatkan() {
    const f = +bagian().toFixed(4);
    bola.style.left = `calc((100% - ${2 * TEPI}px) * ${f} - 1px)`;
    benang.style.width = `calc((100% - ${2 * TEPI}px) * ${f} + 1px)`;
    ekor.style.left = `calc((100% - ${2 * TEPI}px) * ${f} + 14px)`;
    helai.style.transform = 'rotate(' + f * Math.max(0, badan.clientWidth - 2 * TEPI) / R + 'rad)';
    teks.textContent = input.value + satuan;
    input.setAttribute('aria-valuetext', input.value + satuan);
  }
  new ResizeObserver(tempatkan).observe(badan);
  tempatkan();

  input.addEventListener('input', () => { tempatkan(); o.ubah?.(+input.value); });
  input.addEventListener('pointerdown', () => el.classList.add('k-slider--seret'));
  const lepas = () => {
    if (!el.classList.contains('k-slider--seret')) return;
    el.classList.remove('k-slider--seret'); goyang(1.4);
  };
  input.addEventListener('keyup', e => { if (/^(Arrow|Page|Home|End)/.test(e.key)) goyang(.8); });
  input.addEventListener('pointerup', lepas);
  input.addEventListener('pointercancel', lepas);
  input.addEventListener('blur', lepas);
  return { el, nilai: () => +input.value, atur: x => { input.value = x; tempatkan(); } };
};

/* ---------- centang: cap kaki tinta ---------- */
Kucing.centang = (wadah, o = {}) => {
  const mati = !!(o.mati || o.kondisi === 'mati');
  const el = buat('label', 'k-centang', wadah);
  const input = buat('input', 'k-centang-input', el, { type: 'checkbox' });
  const kotak = buat('span', 'k-centang-kotak', el);
  const alas = gambar('centang-kotak-diam', 'k-centang-alas', kotak);
  const tinta = gambar('centang-cap-tinta' + (mati ? '-mati' : ''), 'k-centang-tinta', kotak);
  gambar('centang-fokus', 'k-centang-fokus', kotak);
  const kaki = gambar('centang-kaki', 'k-centang-kaki', kotak);
  buat('span', 'k-centang-teks', el).textContent = o.teks ?? '';
  input.checked = o.kondisi === 'aktif' || (!o.kondisi && !!o.aktif) || (mati && !!o.aktif);
  input.disabled = mati;
  bekukan(el, 'centang', o);

  let tekan = false, sentuh = false, gerak = [];
  const rupa = () => {
    const k = mati ? 'mati' : tekan || o.kondisi === 'tekan' ? 'tekan' : sentuh || o.kondisi === 'sentuh' ? 'sentuh' : 'diam';
    alas.src = 'aset/centang-kotak-' + k + '.svg';
  };
  const set = (nama, v) => { if (nama === 't') tekan = v; else sentuh = v; if (!mati) { rupa(); el.classList.toggle('k-centang--ditekan', tekan); } };
  el.addEventListener('pointerenter', () => set('s', true));
  el.addEventListener('pointerleave', () => { set('s', false); set('t', false); });
  el.addEventListener('pointerdown', () => set('t', true));
  el.addEventListener('pointerup', () => set('t', false));
  input.addEventListener('keydown', e => {
    if (e.key === 'Enter') { e.preventDefault(); input.click(); }
    if (e.key === ' ') set('t', true);
  });
  input.addEventListener('keyup', e => { if (e.key === ' ') set('t', false); });

  const henti = () => { gerak.forEach(a => a.cancel()); gerak = []; };
  // cap turun (65 ms), menekan, terangkat (300 ms); tinta muncul saat menempel
  function cap() {
    const atas = 'translate(13px,-17px) scale(1.18) rotate(8deg)';
    gerak.push(kaki.animate([
      { transform: atas, opacity: 0 },
      { transform: 'translate(0,0) scale(1.06,.93)', opacity: 1, offset: .14, easing: 'ease-out' },
      { transform: 'translate(0,1px) scale(1.09,.9)', opacity: 1, offset: .38, easing: 'cubic-bezier(.3,0,.4,1)' },
      { transform: 'translate(5px,-9px) scale(.98,1.05) rotate(3deg)', opacity: 1, offset: .7 },
      { transform: atas, opacity: 0 }
    ], { duration: 470 }));
    gerak.push(tinta.animate([
      { opacity: 0, transform: 'scale(.8)' }, { opacity: 0, transform: 'scale(.8)', offset: .2 },
      { opacity: 1, transform: 'scale(1.16)', offset: .24 }, { opacity: 1, transform: 'scale(.94)', offset: .72 }, { opacity: 1, transform: 'scale(1)' }
    ], { duration: 440 }));
  }
  input.addEventListener('change', () => {
    henti();
    if (!kurangi.matches) {
      if (input.checked) cap();
      else gerak.push(tinta.animate([{ opacity: 1, transform: 'scale(1)' }, { opacity: 0, transform: 'scale(.6) rotate(-20deg)' }], { duration: 220, easing: 'ease-in' }));
    }
    o.ubah?.(input.checked);
  });
  rupa();
  return { el, nilai: () => input.checked, atur: v => { henti(); input.checked = !!v; } };
};

/* ---------- isian: papan garukan sisal ---------- */
Kucing.isian = (wadah, o = {}) => {
  const mati = !!(o.mati || o.kondisi === 'mati');
  const el = buat('div', 'k-isian', wadah);
  if (o.lebar) el.style.width = typeof o.lebar === 'number' ? o.lebar + 'px' : o.lebar;
  gambar('isian-kertas' + (mati ? '-mati' : ''), 'k-isian-kertas', el);
  buat('div', 'k-isian-bingkai', el);
  const input = buat('input', 'k-isian-input', el, { type: 'text', placeholder: o.contoh ?? '', 'aria-label': o.label || o.contoh || 'Isian', spellcheck: 'false' });
  input.value = o.nilai ?? '';
  input.disabled = mati;
  [0, 1, 2].forEach(i => gambar('isian-cakar', 'k-isian-cakar k-isian-cakar' + i, el));
  bekukan(el, 'isian', o);
  input.addEventListener('input', () => o.ubah?.(input.value));
  return { el, nilai: () => input.value, atur: v => { input.value = v; } };
};

/* ---------- pilihanTurun: kotak kardus bertutup ---------- */
let nomor = 0;
Kucing.pilihanTurun = (wadah, o = {}) => {
  const daftar = o.daftar || [];
  const mati = !!(o.mati || o.kondisi === 'mati');
  const akhiran = mati ? '-mati' : '';
  const id = 'k-pt' + (++nomor);
  const el = buat('div', 'k-pilihanTurun', wadah);
  const laci = buat('div', 'k-pilihanTurun-laci', el);
  const ul = buat('ul', 'k-pilihanTurun-daftar', laci, { id, role: 'listbox' });
  const tombol = buat('button', 'k-pilihanTurun-tombol', el, { type: 'button', role: 'combobox', 'aria-haspopup': 'listbox', 'aria-expanded': 'false', 'aria-controls': id, 'aria-label': o.label || 'Pilihan' });
  buat('span', 'k-pilihanTurun-fokus', tombol);
  buat('span', 'k-pilihanTurun-lubang', tombol);
  buat('span', 'k-pilihanTurun-kotak', tombol);
  const label = buat('span', 'k-pilihanTurun-label', tombol);
  const teks = buat('span', 'k-pilihanTurun-teks', label);
  gambar('pilihan-turun-panah' + akhiran, 'k-pilihanTurun-panah', tombol);
  buat('span', 'k-pilihanTurun-tutup k-pilihanTurun-tutup--kiri', tombol);
  buat('span', 'k-pilihanTurun-tutup k-pilihanTurun-tutup--kanan', tombol);
  gambar('pilihan-turun-selotip' + akhiran, 'k-pilihanTurun-selotip', tombol);
  tombol.disabled = mati;

  let pilih = typeof o.aktif === 'number' ? o.aktif : Math.max(0, daftar.indexOf(o.aktif)), sorot = pilih, buka = false;
  const butir = daftar.map((d, i) => {
    const li = buat('li', 'k-pilihanTurun-butir', ul, { id: id + '-' + i, role: 'option' });
    buat('span', 'k-pilihanTurun-sorot', li);
    buat('span', 'k-pilihanTurun-isi', li).textContent = d;
    gambar('pilihan-turun-tanda', 'k-pilihanTurun-tanda', li);
    li.addEventListener('pointermove', () => tunjuk(i));
    li.addEventListener('pointerdown', e => e.preventDefault());
    li.addEventListener('click', () => ambil(i));
    return li;
  });
  function tampil() {
    teks.textContent = daftar[pilih] ?? '';
    butir.forEach((li, i) => li.setAttribute('aria-selected', i === pilih));
  }
  function tunjuk(i) {
    sorot = (i + daftar.length) % daftar.length;
    butir.forEach((li, j) => li.classList.toggle('k-pilihanTurun-butir--sorot', j === sorot));
    if (buka) {
      tombol.setAttribute('aria-activedescendant', id + '-' + sorot);
      const li = butir[sorot];
      if (li.offsetTop < ul.scrollTop) ul.scrollTop = li.offsetTop;
      else if (li.offsetTop + li.offsetHeight > ul.scrollTop + ul.clientHeight) ul.scrollTop = li.offsetTop + li.offsetHeight - ul.clientHeight;
    }
  }
  const luar = e => { if (!el.contains(e.target)) atel(false); };
  function atel(v) {
    if (mati || v === buka) return;
    buka = v;
    el.classList.toggle('k-pilihanTurun--buka', v);
    tombol.setAttribute('aria-expanded', v);
    if (v) { document.addEventListener('pointerdown', luar, true); tunjuk(pilih); }
    else { document.removeEventListener('pointerdown', luar, true); tombol.removeAttribute('aria-activedescendant'); }
  }
  function ambil(i) {
    const beda = i !== pilih;
    pilih = i; tampil(); atel(false); tombol.focus();
    if (beda) o.ubah?.(daftar[i]);
  }
  tombol.addEventListener('click', () => atel(!buka));
  tombol.addEventListener('blur', () => atel(false));
  tombol.addEventListener('keydown', e => {
    const k = e.key;
    if (!buka) {
      if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(k)) { e.preventDefault(); atel(true); }
      return;
    }
    if (k === 'Tab') return atel(false);
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End', 'Enter', ' ', 'Escape'].includes(k)) return;
    e.preventDefault();
    if (k === 'ArrowDown') tunjuk(sorot + 1);
    else if (k === 'ArrowUp') tunjuk(sorot - 1);
    else if (k === 'Home') tunjuk(0);
    else if (k === 'End') tunjuk(daftar.length - 1);
    else if (k === 'Escape') { e.stopPropagation(); atel(false); }
    else ambil(sorot);
  });
  tombol.addEventListener('keyup', e => { if (e.key === ' ') e.preventDefault(); });
  tampil();
  if (mati) el.classList.add('k-pilihanTurun--mati');
  if (o.kondisi) {
    el.classList.add('k-pilihanTurun--' + o.kondisi);
    if (o.kondisi === 'aktif') { el.classList.add('k-pilihanTurun--buka'); tunjuk((pilih + 1) % daftar.length); }
  }
  return { el, nilai: () => daftar[pilih], atur: v => { const i = typeof v === 'number' ? v : daftar.indexOf(v); if (i >= 0 && i < daftar.length) { pilih = i; tampil(); tunjuk(i); } } };
};
})();

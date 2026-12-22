"""Ambil rupa tiap komponen dari halaman contoh (desain-tema/<id>/index.html) menjadi data untuk src/kulit.rs.

py -3.12 alat/kulit.py kucing        -> assets/kulit/kucing.zip (rupa.json + SVG yang dipakai)

Tiap lapisan: aset, cara gambar (9 irisan / ubin / utuh), dan per keadaan: kotak [x,y,w,h] sebagai fungsi linear
lebar & tinggi komponen, matriks 2x2 + geseran titik tengah, dan alfa. Tidak ada rupa yang ditulis tangan di Rust.
"""
import json, os, re, sys, zipfile
from pathlib import Path
from playwright.sync_api import sync_playwright

A = Path(__file__).resolve().parent.parent
KEADAAN = ['diam', 'sentuh', 'tekan', 'aktif', 'fokus', 'mati']
JS = r'''
(() => {
const aset = s => { const m = /aset\/([\w-]+)\.svg/.exec(s || ''); return m && m[1] };
const px = (v, n) => String(v).endsWith('%') ? parseFloat(v) / 100 * n : parseFloat(v) || 0;
function gerak(cs, w, h) {               // translate * rotate * scale * transform di titik poros
  const [ox, oy] = cs.transformOrigin.split(' ').map(parseFloat); let m = new DOMMatrix().translate(ox, oy);
  if (cs.translate !== 'none') { const t = cs.translate.split(' '); m = m.translate(px(t[0], w), px(t[1] || 0, h)) }
  if (cs.rotate !== 'none') m = m.rotate(parseFloat(cs.rotate));
  if (cs.scale !== 'none') { const s = cs.scale.split(' ').map(parseFloat); m = m.scale(s[0], s[1] ?? s[0]) }
  if (cs.transform !== 'none') m = m.multiply(new DOMMatrix(cs.transform));
  return m.translate(-ox, -oy);
}
window.ambil = (akar, buang) => {
  document.getAnimations().forEach(a => { try { a.finish() } catch { a.cancel() } });
  const semua = [akar, ...akar.querySelectorAll('*')].filter(e => !(buang && e !== akar && e.closest(buang) && akar.contains(e.closest(buang))));
  const catat = new Map(); let nomor = 0, hidup = {}, potong = null;
  const iris = (a, b) => { const x = Math.max(a[0], b[0]), y = Math.max(a[1], b[1]); return [x, y, Math.min(a[0] + a[2], b[0] + b[2]) - x, Math.min(a[1] + a[3], b[1] + b[3]) - y] };
  for (const e of semua) catat.set(e, { cs: { ...ringkas(getComputedStyle(e)) } });
  const st = document.createElement('style');
  st.textContent = '*,*::before,*::after{transform:none!important;translate:none!important;rotate:none!important;scale:none!important;animation:none!important;transition:none!important}';
  document.head.append(st);
  const R = akar.getBoundingClientRect(), hasil = [], teks = [];
  const M = new Map(), al = new Map(), H = new Map(), P = new Map();
  for (const e of semua) {
    const c = catat.get(e).cs, r = e.getBoundingClientRect(), x = r.x - R.x, y = r.y - R.y;
    const induk = e === akar ? null : e.parentElement;
    let m = (e !== akar && M.get(induk)) || new DOMMatrix(), o = e === akar ? 1 : (al.get(induk) ?? 1);
    if (e !== akar) m = m.multiply(new DOMMatrix().translate(x, y).multiply(gerak(c, r.width, r.height)).translate(-x, -y));
    o *= c.display === 'none' ? 0 : parseFloat(c.opacity); M.set(e, m); al.set(e, o);
    potong = e === akar ? null : P.get(induk) || null; P.set(e, e !== akar && c.overflowX !== 'visible' ? (potong ? iris(potong, [x, y, r.width, r.height]) : [x, y, r.width, r.height]) : potong);
    const lihat = c.visibility === 'hidden' || c.display === 'none' ? 0 : o;
    const kunci = jalan(e, akar), hd = { ...(e !== akar && H.get(induk) || {}) }, ds = e.dataset;
    for (const q of ['para', 'lirik', 'kedip']) if (ds[q]) hd[q] = ds[q];
    for (const q of ['gerak', 'tari']) if (ds[q]) { hd[q] = [hd[q], ds[q]].filter(Boolean).join(';'); const [ox, oy] = c.transformOrigin.split(' ').map(parseFloat); hd.poros = (x + ox).toFixed(1) + ' ' + (y + oy).toFixed(1) }
    H.set(e, hd);
    hidup = { ...hd }; if (hd.poros) { const q = hd.poros.split(' ').map(Number); hidup.poros = (q[0] - x - r.width / 2).toFixed(1) + ' ' + (q[1] - y - r.height / 2).toFixed(1) }
    lukis(c, x, y, r.width, r.height, m, lihat, kunci, e.tagName === 'IMG' ? e : null);
    for (const ps of ['::before', '::after']) {
      const p = catat.get(e).cs[ps]; if (!p) continue;
      const q = getComputedStyle(e, ps), bl = parseFloat(c.borderLeftWidth) || 0, bt = parseFloat(c.borderTopWidth) || 0;
      lukis(p, x + bl + (parseFloat(q.left) || 0), y + bt + (parseFloat(q.top) || 0), parseFloat(q.width) || 0, parseFloat(q.height) || 0, m, p.visibility === 'hidden' ? 0 : o * parseFloat(p.opacity), kunci + ps, null);
    }
    for (const n of e.childNodes) if (n.nodeType === 3 && n.textContent.trim()) {
      const g = document.createRange(); g.selectNodeContents(n); const t = g.getBoundingClientRect(); if (!t.width) continue;
      const tx = t.x - R.x, ty = t.y - R.y, cx = tx + t.width / 2, cy = ty + t.height / 2, k = m.transformPoint(new DOMPoint(cx, cy));
      teks.push({ n: kunci, i: n.textContent.trim(), k: [tx + k.x - cx, ty + k.y - cy, t.width, t.height], m: [m.a, m.b, m.c, m.d, 0, 0], o: lihat, f: parseFloat(c.fontSize), b: +c.fontWeight, w: c.color, j: /IvyK|Ivy[A-Z]/.test(c.fontFamily) ? 'judul' : /mono|Consolas/i.test(c.fontFamily) ? 'kode' : 'isi' });
    }
  }
  function lukis(c, x, y, w, h, m, o, n, img) {
    if (w <= 0 || h <= 0) return;
    const cx = x + w / 2, cy = y + h / 2, k = m.transformPoint(new DOMPoint(cx, cy)), dasar = { n, g: hidup, c: potong, z: nomor++, k: [x + k.x - cx, y + k.y - cy, w, h], m: [m.a, m.b, m.c, m.d, 0, 0].map(v => +v.toFixed(4)), o: +o.toFixed(3) };
    const bi = aset(c.borderImageSource), bg = aset(c.backgroundImage);
    if (img) { const a = aset(img.getAttribute('src')); if (a) hasil.push({ ...dasar, a }) }
    if (bg) { const s = c.backgroundSize.split(' '), pos = c.backgroundPosition.split(' '); hasil.push({ ...dasar, a: bg, u: c.backgroundRepeat, us: [s[0], s[1] || 'auto'], up: pos }) }
    if (bi) { const sl = c.borderImageSlice.replace('fill', '').trim().split(/\s+/).map(parseFloat), l = [c.borderTopWidth, c.borderRightWidth, c.borderBottomWidth, c.borderLeftWidth].map(parseFloat);
      const bw = c.borderImageWidth.split(/\s+/); const p4 = a => [a[0], a[1] ?? a[0], a[2] ?? a[0], a[3] ?? a[1] ?? a[0]];
      hasil.push({ ...dasar, a: bi, s: p4(sl), t: p4(bw).map((v, i) => String(v).endsWith('px') ? parseFloat(v) : parseFloat(v) * l[i]), isi: /fill/.test(c.borderImageSlice) }) }
  }
  st.remove(); return { w: R.width, h: R.height, lapis: hasil, teks };
};
function ringkas(c) {
  const d = {}; for (const k of ['transformOrigin', 'translate', 'rotate', 'scale', 'transform', 'opacity', 'visibility', 'display', 'overflowX', 'borderImageSource', 'borderImageSlice', 'borderImageWidth', 'borderTopWidth', 'borderRightWidth', 'borderBottomWidth', 'borderLeftWidth', 'backgroundImage', 'backgroundRepeat', 'backgroundSize', 'backgroundPosition', 'fontSize', 'fontWeight', 'fontFamily', 'color', 'content']) d[k] = c[k]; return d }
const asli = ringkas; ringkas = c => asli(c);
const jalan = (e, akar) => { let s = ''; for (; e && e !== akar; e = e.parentElement) s = '/' + [...e.parentElement.children].indexOf(e) + s; return s || '.' };
window.palsu = e => ['::before', '::after'].reduce((d, p) => { const c = getComputedStyle(e, p); if (c.content !== 'none' && c.content !== 'normal') d[p] = asli(c); return d }, {});
})();
'''
# pseudo-elemen ikut dicatat bersama elemen induknya
JS = JS.replace("catat.set(e, { cs: { ...ringkas(getComputedStyle(e)) } })", "catat.set(e, { cs: { ...ringkas(getComputedStyle(e)), ...palsu(e) } })")

# nama -> (fungsi, opsi, pemilih elemen | None = akar, lebar-lebar, tinggi-tinggi | None, pemilih yang dibuang | None)
def daftar(p):
    o = {'daftar': ['S', 'M', 'L'], 'aktif': 'S'}
    M_ = {'aktif': 'layout', 'versi': '1', 'toko': ['A'], 'tokoAktif': 0, 'daftar': [
        {'id': i, 'teks': t, 'grup': 'KERJA', 'ikon': k} for i, t, k in (('beranda', 'Beranda', 'beranda'), ('antrian', 'Antrian', 'antrian'), ('layout', 'Layout', 'pola'))]}
    N_ = {'pose': [(k, None) for k in KEADAAN[1:]] + [(f'n{n}', {'nilai': n}) for n in (25, 50, 75, 100)]}
    return {
        'utama': ('tombolUtama', {'teks': 'Ekspor'}, None, (140, 260), None, None),
        'kecil': ('tombolKecil', {'teks': 'Ekspor'}, None, (110, 230), None, None),
        'chip': ('ukuran', o, f'.{p}-ukuran .chip:nth-of-type(2)', (36,), None, None),
        'chip_rak': ('ukuran', o, None, (3, 7), None, '.chip'),
        'opsi': ('pilihan', {'daftar': ['Editorial', 'Cetak', 'Lain'], 'aktif': 0}, f'.{p}-pilihan .opsi:nth-of-type(2)', (110, 180), None, None),
        'opsi_rak': ('pilihan', {'daftar': ['Editorial', 'Cetak'], 'aktif': 0}, None, (280, 420), None, '.opsi'),
        'centang': ('centang', {'teks': 'Cermin'}, None, None, None, None),
        'isian': ('isian', {'nilai': ''}, None, (180, 420), None, None),
        'turun': ('pilihanTurun', {'daftar': ['Umum', 'LOOKCOOL'], 'aktif': 0}, None, (180, 320), None, None),
        'angka': ('angka', {'nilai': 0, 'desimal': 1, 'langkah': .1}, None, None, None, None),
        'slider': ('slider', {'nilai': 0, 'min': 0, 'maks': 100}, None, (200, 320), None, None, N_),
        'info': ('info', {'teks': 'x'}, None, None, None, None),
        'jalur': ('jalur', {'teks': 'D:\\hasil'}, None, (200, 320), None, None),
        'pemisah': ('pemisah', {}, None, (200, 320), None, None),
        'lencana': ('lencana', {'teks': 'BARU'}, None, None, None, None),
        'pesan': ('pesan', {'teks': 'Selesai', 'masalah': False}, None, (240, 420), None, None),
        'masalah': ('pesan', {'teks': 'Selesai', 'masalah': True}, None, (240, 420), None, None),
        'panel': ('panel', {'judul': ''}, None, (300, 520), (300, 620), None),
        'foto': ('kotakGambar', {'teks': 'Pilih gambar', 'ket': 'klik', 'besar': True, 'tinggi': 172}, None, (200, 320), (172, 240), None),
        'butir': ('menuKiri', M_, f'.{p}-menuKiri__butir', None, None, None, {'wadah': (230, 657)}),
        'butir_ciut': ('menuKiri', {**M_, 'ciut': True}, f'.{p}-menuKiri__butir', None, None, None, {'wadah': (64, 657)}),
        'papan': ('menuKiri', M_, f'.{p}-menuKiri__papan', None, None, None, {'wadah': (230, 657), 'pose': []}),
        'penanda': ('menuKiri', M_, f'.{p}-menuKiri__penanda', None, None, None, {'wadah': (230, 657), 'pose': []}),
        'alas': ('menuKiri', M_, f'.{p}-menuKiri__alas', None, (657, 900), None, {'wadah': (230, 657), 'pose': []}),
        'alas_ciut': ('menuKiri', {**M_, 'ciut': True}, f'.{p}-menuKiri__alas', None, (657, 900), None, {'wadah': (64, 657), 'pose': []}),
        'ciut': ('menuKiri', M_, f'.{p}-menuKiri__ciut', None, None, None, {'wadah': (230, 657)}),
        'progres': ('progres', {'teks': 'x', 'nilai': 0}, None, (262, 420), None, None, {'pose': [(f'n{n}', {'nilai': n / 100}) for n in (25, 50, 75, 100)]}),
        'latar': ('latar', {'suasana': 'santai'}, None, (1280, 1600), (657, 900), None, {'wadah': (1280, 657), 'pose': [(x, {'suasana': x}) for x in ('kerja', 'selesai', 'masalah', 'sepi')]}),
        'foto_kecil': ('kotakGambar', {'teks': 'Depan', 'tinggi': 108}, None, (100, 180), (108, 160), None),
    }

def main(id_):
    D = A / 'desain-tema' / id_; s = (D / 'index.html').read_text('utf-8')
    awalan = {'kucing': 'k'}.get(id_, id_[0]); K = id_.capitalize()
    s = s[:s.rindex('<script>')] + '</body></html>'
    s = re.sub(r'<div class="jendela">.*?</div>\s*</main>\s*</div>', '', s, flags=re.S) if False else s
    s = s.replace('</style>', '.jendela{display:none!important}#coba{position:absolute;left:60px;top:80px}</style>', 1).replace('<body>', '<body><div id="coba"></div>', 1)
    f = D / f'_kulit{os.getpid()}.html'; f.write_text(s, 'utf-8'); rupa = {}; gagal = []
    with sync_playwright() as p:
        b = p.chromium.launch(channel='chrome'); g = b.new_page(viewport={'width': 1280, 'height': 900})
        g.goto(f.as_uri()); g.wait_for_timeout(600); g.evaluate(JS)
        def ukur(nama, fn, o, pilih, w, h, buang, k, wadah):
            if nama == 'chip_rak': o = {**o, 'daftar': ['S'] * w}; w = None
            if 'tinggi' in o and h: o = {**o, 'tinggi': h}; h = None
            return g.evaluate('''async ([K,fn,o,pilih,w,h,buang,k,wadah])=>{
              const c=document.getElementById('coba'); c.replaceChildren(); c.style.cssText=''; if(wadah){ const ww=w||wadah[0], hh=h||wadah[1]; c.style.cssText=`left:0;top:0;width:${ww}px;height:${hh}px`; w=h=null } else c.style.width=w&&!pilih?w+'px':''; const t=window[K][fn](c,{...o,...(k!=='diam'&&!pilih?{kondisi:k}:{}),...(k==='mati'&&!pilih?{mati:true}:{}),...(k==='aktif'&&fn==='centang'?{aktif:true}:{})});
              const akar=(wadah&&!pilih)?c:(t&&t.el||c.firstElementChild), e=pilih?c.querySelector(pilih):akar; if(!e) return null;
              if(k!=='diam'){ e.classList.add('is-'+k); if(k==='mati')e.disabled=true }
              if(w) e.style.width=w+'px'; if(h) e.style.height=h+'px';
              await new Promise(r=>setTimeout(r,wadah?160:fn==='pilihan'&&!pilih?650:40)); return ambil(e,buang) }''', [K, fn, o, pilih, w, h, buang, k, wadah])
        for nama, isi in daftar(awalan).items():
            fn, o, pilih, W, H, buang = isi[:6]; lebih = isi[6] if len(isi) > 6 else {}; wadah = lebih.get('wadah')
            pose = [('diam', None)] + lebih.get('pose', [(k, None) for k in KEADAAN[1:]]); nama_pose = [q[0] for q in pose]
            if not g.evaluate('([K,f])=>!!window[K][f]', [K, fn]): gagal.append(nama); continue
            hasil = {}
            for k, tambah_o in pose:
                O = {**o, **(tambah_o or {})}; kk = k if tambah_o is None else 'diam'
                w0 = W[0] if W else None; h0 = H[0] if H else None
                try:
                    a = ukur(nama, fn, O, pilih, w0, h0, buang, kk, wadah)
                    if not a: gagal.append(f'{nama}:{k}'); continue
                    bw = ukur(nama, fn, O, pilih, W[1], h0, buang, kk, wadah) if W and len(W) > 1 else a
                    bh = ukur(nama, fn, O, pilih, w0, H[1], buang, kk, wadah) if H else a
                except Exception as e: gagal.append(f'{nama}:{k} {str(e)[:90]}'); continue
                def gabung(x, y, z):
                    kw = lambda i: (y['k'][i] - x['k'][i]) / (bw['w'] - a['w']) if bw['w'] != a['w'] else 0
                    kh = lambda i: (z['k'][i] - x['k'][i]) / (bh['h'] - a['h']) if bh['h'] != a['h'] else 0
                    return [[round(x['k'][i] - kw(i) * a['w'] - kh(i) * a['h'], 3), round(kw(i), 4), round(kh(i), 4)] for i in range(4)]
                def gabung_c(x, y, z):
                    if not (x.get('c') and y.get('c') and z.get('c')): return None
                    return gabung({'k': x['c']}, {'k': y['c']}, {'k': z['c']})
                hasil[k] = {}
                for jenis in ('lapis', 'teks'):
                    cari = lambda r: {(l['n'], l.get('a') if jenis == 'lapis' and 's' not in l and False else j2): l for j2, l in ((sum(1 for q in r[jenis][:i] if q['n'] == l['n']), l) for i, l in enumerate(r[jenis]))}
                    x, y, z = cari(a), cari(bw), cari(bh)
                    hasil[k][jenis] = {f'{q[0]}#{q[1]}': {**l, 'k': gabung(l, y.get(q, l), z.get(q, l)), 'c': gabung_c(l, y.get(q, l), z.get(q, l))} for q, l in x.items()}
                hasil[k]['ukuran'] = [a['w'], a['h']]
            if 'diam' not in hasil: continue
            if nama == 'penanda':  # letaknya terhadap butir menu yang aktif
                letak = g.evaluate('''p=>{const c=document.getElementById('coba'),a=c.querySelector(`.${p}-menuKiri__penanda`).getBoundingClientRect(),b=c.querySelector(`.${p}-menuKiri__butir.is-aktif`).getBoundingClientRect();return [a.x-c.getBoundingClientRect().x,a.y-b.y-b.height/2]}''', awalan)
            # satukan: satu lapisan = satu jalan DOM; keadaan yang sama persis dengan diam tidak ditulis
            komp = {'ukuran': hasil['diam']['ukuran'], 'lapis': [], 'teks': []}
            for jenis in ('lapis', 'teks'):
                urut = []
                for k in nama_pose:
                    for q in hasil.get(k, {}).get(jenis, {}):
                        if q not in urut: urut.append(q)
                for q in urut:
                    per = {k: hasil[k][jenis][q] for k in nama_pose if q in hasil.get(k, {}).get(jenis, {})}
                    if all(v['o'] == 0 for v in per.values()): continue
                    if jenis == 'teks' and per.get('diam', {'o': 0})['o'] == 0: continue
                    dsr = per.get('diam') or next(iter(per.values())); L = {x: dsr[x] for x in ('n', 'a', 's', 't', 'isi', 'u', 'us', 'up', 'i', 'f', 'b', 'w', 'j') if x in dsr}; L['z'] = dsr.get('z', 0); L['p'] = {}
                    if jenis == 'lapis' and dsr.get('c'): L['c'] = dsr['c']
                    if dsr.get('g'): L['g'] = dsr['g']
                    if 'diam' not in per: L['p']['diam'] = {'k': dsr['k'], 'm': dsr['m'], 'o': 0}
                    for k in nama_pose:
                        if k not in hasil: continue
                        v = per.get(k)
                        if not v: v = {**dsr, 'o': 0}
                        r = {'k': v['k'], 'm': v['m'], 'o': v['o']}
                        if jenis == 'lapis' and v.get('g', {}) != L.get('g', {}): r['g'] = v.get('g', {})
                        if jenis == 'lapis' and v.get('a') != L['a']: r['a'] = v['a']
                        if jenis == 'teks' and v.get('w') != L['w']: r['w'] = v['w']
                        if k == 'diam' or r != L['p'].get('diam'): L['p'].setdefault(k, r)
                    komp[jenis].append(L)
            if nama == 'isian':  # kotak cerita (banyak baris) memakai bingkai yang sama, ditarik ke bawah
                for l in komp['lapis']:
                    for v in l['p'].values():
                        t = v['k'][3][0]
                        if t >= 20 and 'cakar' not in l['a']: v['k'][3] = [round(t - 34, 3), 0, 1]
                        elif v['k'][1][0] > 20: v['k'][1] = [round(v['k'][1][0] - 34, 3), 0, 1]
            if nama == 'penanda': komp['letak'] = letak
            if nama == 'opsi_rak':  # lapisan yang ikut pindah saat pilihan berganti = penanda yang meluncur
                pil = o['daftar'] if id_ == 'kucing' else (0, 1)  # kucing memakai nama, tema lain memakai nomor
                def dua(w):
                    a = ukur(nama, fn, {**o, 'aktif': pil[0]}, None, w, None, buang, 'diam', None)
                    q = g.evaluate('''()=>{const c=document.getElementById('coba').firstElementChild,r=c.getBoundingClientRect();return [...c.querySelectorAll('.opsi')].map(e=>{const b=e.getBoundingClientRect();return [b.x-r.x,b.y-r.y,b.width,b.height]})}''')
                    return a, ukur(nama, fn, {**o, 'aktif': pil[1]}, None, w, None, buang, 'diam', None), q
                a0, a1, qa = dua(W[0]); b0, _, qb = dua(W[1])
                posisi = lambda l: (l['k'][0] + l['m'][4], l['k'][1] + l['m'][5], l['k'][2])
                pindah = [i for i, (x, y) in enumerate(zip(a0['lapis'], a1['lapis'])) if any(abs(p - q) > 3 for p, q in zip(posisi(x), posisi(y))) and x['o'] > 0]
                komp['letak'] = [qa[0][0], qa[1][0] - qa[0][0] - qa[0][2]]; pl = []
                for i in pindah:
                    x, y = a0['lapis'][i], b0['lapis'][i]; dw = qb[0][2] - qa[0][2]; k4 = []
                    for n, geser in enumerate((qa[0][0], qa[0][1], 0, 0)):
                        m = (y['k'][n] - x['k'][n]) / dw; k4.append([round(x['k'][n] - geser - m * qa[0][2], 3), round(m, 4), 0])
                    d = {q: x[q] for q in ('a', 's', 't', 'isi', 'u', 'us', 'up', 'g') if q in x and x[q]}; pl.append({**d, 'p': {'diam': {'k': k4, 'm': x['m'], 'o': x['o']}}})
                if pl: rupa['opsi_penanda'] = {'ukuran': [qa[0][2], qa[0][3]], 'lapis': pl, 'teks': []}
                buangan = {(a0['lapis'][i]['n'], a0['lapis'][i]['a']) for i in pindah}; komp['lapis'] = [l for l in komp['lapis'] if (l['n'], l['a']) not in buangan]
            komp['lapis'].sort(key=lambda l: l['z'])
            for l in komp['lapis'] + komp['teks']: del l['z'], l['n']
            rupa[nama] = komp
        b.close()
    f.unlink(missing_ok=True)
    pakai = set(re.findall(r'"a": "([\w-]+)"', json.dumps(rupa)))
    T = A / 'assets/kulit'; T.mkdir(exist_ok=True)
    tambah = D / 'ivy.json'   # daftar tambahan yang ditulis tangan: adegan latar, menu, progres
    ekstra = json.loads(tambah.read_text('utf-8')) if tambah.exists() else {}
    pakai |= {a for a in re.findall(r'"([\w-]+)"', json.dumps(ekstra)) if (D / 'aset' / f'{a}.svg').exists()}
    for a in [a for a in pakai if 'ikon-beranda' in a]:  # ikon menu lain mengikuti pola nama yang sama
        kiri, kanan = a.split('beranda'); pakai |= {q.stem for q in (D / 'aset').glob(f'{kiri}*{kanan}.svg')}
    with zipfile.ZipFile(T / f'{id_}.{os.getpid()}.tmp', 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        z.writestr('rupa.json', json.dumps({'komponen': rupa, **ekstra}, separators=(',', ':')))
        for a in sorted(pakai): z.write(D / 'aset' / f'{a}.svg', a + '.svg')
    os.replace(T / f'{id_}.{os.getpid()}.tmp', T / f'{id_}.zip')
    print(id_, len(rupa), 'komponen,', len(pakai), 'aset,', (T / f'{id_}.zip').stat().st_size // 1024, 'KB'); print('gagal:', gagal)
    for n, k in rupa.items(): print(f"  {n:11} {k['ukuran'][0]:.0f}x{k['ukuran'][1]:.0f}  lapis {len(k['lapis'])}  teks {[t['i'][:14] for t in k['teks']]}")
    return rupa

if __name__ == '__main__':
    for i in sys.argv[1:]: main(i)

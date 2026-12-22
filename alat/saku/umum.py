"""Resep bahan bersama tema "Saku" (mesin meja kerja). Cahaya dari KIRI ATAS.

Dipakai gen_a.py (awalan a-) dan gen_b.py (awalan b-).
Semua resep mengembalikan pasangan (defs, isi) berupa teks SVG. `p` = awalan id, harus unik dalam satu berkas.
Gabungkan dengan susun(), tulis dengan simpan():

    d, i = susun(pelat(p='a', x=0, y=0, w=80, h=40), sekrup(p='s', cx=10, cy=10))
    simpan('b-panel', 80, 40, i, d, slice_='14 14 14 14')

Hanya gradient, clipPath, dan bentuk vektor. Resep TIDAK memakai filter blur: di Chrome SVG ber-blur digambar ulang
tiap frame saat kontrol bergerak (9 fps); bayangan lembut dibuat dari lapisan tipis bertumpuk. Hindari blur() di berkas
yang dipakai benda bergerak.
Semua path memakai M/L/C/Z absolut dengan koma.
"""
import random
import re
from pathlib import Path

ASET = Path(__file__).resolve().parents[2] / 'desain-tema' / 'saku' / 'aset'

# ---------- palet ----------
DASAR = '#151517'
MEJA = '#19191A'
GADING = '#EBE8DF'
ORANYE = '#FF6825'
UNGU = '#C7A9F9'
GELAP = '#2B2A2F'
TINTA = '#242328'
LED = '#FFE98A'
KERTAS = '#FAF7EE'
REDUP = '#5E5B62'
HITAM = '#0C0B0E'

# nama bahan -> (muka terang, muka dasar, muka gelap, sisi/tebal)
BAHAN = {
    'gading': ('#F8F6F0', GADING, '#DCD8CD', '#8B867E'),
    'oranye': ('#FF8A4E', ORANYE, '#EE5A18', '#A93B10'),
    'ungu': ('#DCC7FF', UNGU, '#B794F0', '#74548F'),
    'gelap': ('#45444B', GELAP, '#222126', '#121115'),
    'mati': ('#D6D3CB', '#C9C6BE', '#BDBAB2', '#8E8B86'),
}


# ---------- dasar ----------
def n(v):
    """angka ringkas untuk atribut SVG"""
    s = f'{v:.2f}'.rstrip('0').rstrip('.')
    return '0' if s in ('', '-0') else s


def simpan(nama, w, h, isi, defs='', slice_=None):
    """Tulis desain-tema/saku/aset/<nama>.svg. slice_ = 'atas kanan bawah kiri' untuk 9-slice."""
    s = f' data-slice="{slice_}"' if slice_ else ''
    out = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{n(w)}" height="{n(h)}" viewBox="0 0 {n(w)} {n(h)}"{s}>'
           + (f'<defs>{defs}</defs>' if defs else '') + isi + '</svg>\n')
    for terlarang in ('feTurbulence', '<text', '<style', '<image', 'foreignObject'):
        assert terlarang not in out, f'{nama}: {terlarang} dilarang di tema Saku'
    for d in re.findall(r'\sd="([^"]*)"', out):
        assert re.fullmatch(r'[MLCZ0-9 ,.\-]*', d), f'{nama}: path harus M/L/C/Z absolut: {d[:60]}'
    ASET.mkdir(parents=True, exist_ok=True)
    (ASET / f'{nama}.svg').write_text(out, encoding='utf-8', newline='\n')


def susun(*bagian):
    """gabungkan beberapa (defs, isi) menjadi satu; urutan isi = urutan gambar"""
    return ''.join(b[0] for b in bagian), ''.join(b[1] for b in bagian)


def stp(stops):
    """stops: [(offset, warna[, opasitas]), ...]"""
    return ''.join(f'<stop offset="{s[0]}" stop-color="{s[1]}"'
                   + (f' stop-opacity="{s[2]}"' if len(s) > 2 else '') + '/>' for s in stops)


def lg(i, stops, x1=0, y1=0, x2=0, y2=1, user=False):
    u = ' gradientUnits="userSpaceOnUse"' if user else ''
    return f'<linearGradient id="{i}" x1="{n(x1)}" y1="{n(y1)}" x2="{n(x2)}" y2="{n(y2)}"{u}>{stp(stops)}</linearGradient>'


def rg(i, stops, cx=.35, cy=.3, r=.75, user=False):
    u = ' gradientUnits="userSpaceOnUse"' if user else ''
    return f'<radialGradient id="{i}" cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}"{u}>{stp(stops)}</radialGradient>'


def blur(i, sd):
    return (f'<filter id="{i}" x="-60%" y="-80%" width="220%" height="260%" color-interpolation-filters="sRGB">'
            f'<feGaussianBlur stdDeviation="{n(sd)}"/></filter>')


def kotak(x, y, w, h, r=0):
    """path persegi sudut bulat (kurva eksplisit)"""
    r = max(0, min(r, w / 2, h / 2))
    k = r * .4477
    a, b, c, d = n(x), n(y), n(x + w), n(y + h)
    if r == 0:
        return f'M{a},{b} L{c},{b} L{c},{d} L{a},{d} Z'
    return (f'M{n(x + r)},{b} L{n(x + w - r)},{b} C{n(x + w - k)},{b} {c},{n(y + k)} {c},{n(y + r)} '
            f'L{c},{n(y + h - r)} C{c},{n(y + h - k)} {n(x + w - k)},{d} {n(x + w - r)},{d} '
            f'L{n(x + r)},{d} C{n(x + k)},{d} {a},{n(y + h - k)} {a},{n(y + h - r)} '
            f'L{a},{n(y + r)} C{a},{n(y + k)} {n(x + k)},{b} {n(x + r)},{b} Z')


def butiran(p='g', x=0, y=0, w=10, h=10, r=0, kerapatan=.09, seed=7, terang=.34, gelap=.11, tebal=.7):
    """butiran plastik doff: titik vektor terang + gelap, dipotong sesuai bentuk. kerapatan = titik per px2 per warna"""
    a = random.Random(seed)
    jml = int(w * h * kerapatan)
    lapis = []
    for warna, op in (('#FFFFFF', terang), ('#17101C', gelap)):
        d = ' '.join(f'M{n(px)},{n(py)} L{n(px + .12)},{n(py)}'
                     for px, py in ((x + a.uniform(0, w), y + a.uniform(0, h)) for _ in range(jml)))
        if d and op:
            lapis.append(f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" stroke-linecap="round" opacity="{n(op)}"/>')
    defs = f'<clipPath id="{p}c"><path d="{kotak(x, y, w, h, r)}"/></clipPath>'
    return defs, f'<g clip-path="url(#{p}c)">{"".join(lapis)}</g>'


def bayangan(p='b', x=0, y=0, w=10, h=10, r=6, opasitas=.45, kabur=2.2, dx=1, dy=2.5):
    """bayangan jatuh lembut ke kanan-bawah (sisakan ruang kosong di kanvas)"""
    lapis = ''.join(f'<path d="{kotak(x + dx - e, y + dy - e, w + 2 * e, h + 2 * e, r + e)}" fill="#08060A" opacity="{n(opasitas / 3.4)}"/>'
                    for e in (kabur * .9, kabur * .45, 0, -kabur * .45))
    return '', lapis


# ---------- bahan ----------
def pelat(p='p', x=0, y=0, w=80, h=40, r=10, bahan='gading', butir=.09, seed=11, tepi=1.0):
    """pelat/muka plastik doff: gradasi kiri atas, tepi atas terang, tepi bawah gelap, butiran"""
    terang, dasar, teduh, _ = BAHAN[bahan]
    bentuk = kotak(x, y, w, h, r)
    defs = (lg(f'{p}m', [(0, terang), (.45, dasar), (1, teduh)], 0, 0, .35, 1)
            + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>'
            + lg(f'{p}t', [(0, '#FFFFFF', .95), (.3, '#FFFFFF', .45), (.65, '#FFFFFF', 0)], 0, 0, .5, 1)
            + lg(f'{p}g', [(.45, '#1A0F14', 0), (1, '#1A0F14', .34)], 0, 0, .3, 1))
    isi = f'<path d="{bentuk}" fill="url(#{p}m)"/>'
    if butir:
        d2, i2 = butiran(f'{p}n', x, y, w, h, r, butir, seed)
        defs += d2
        isi += i2
    isi += (f'<g clip-path="url(#{p}k)" fill="none" opacity="{n(tepi)}">'
            f'<path d="{kotak(x + .9, y + 1, w - 1.4, h - 1.2, r - .8)}" stroke="url(#{p}t)" stroke-width="1.5"/>'
            f'<path d="{kotak(x + 1.4, y + 1.6, w - 2.4, h - 2.2, r - 1.3)}" stroke="url(#{p}t)" stroke-width="1.6" opacity=".35"/>'
            f'<path d="{kotak(x - .3, y - .9, w - .1, h + .2, r)}" stroke="url(#{p}g)" stroke-width="2.2"/>'
            f'<path d="{kotak(x - .3, y - 1.7, w - .1, h + .2, r)}" stroke="url(#{p}g)" stroke-width="1.6" opacity=".45"/>'
            f'</g>')
    return defs, isi


def sisi(p='s', x=0, y=0, w=80, h=30, r=8, bahan='gading', garis=.5):
    """badan samping tutup tombol (bagian yang terlihat di bawah muka): bentuk sama dengan muka, digeser turun"""
    _, _, _, warna = BAHAN[bahan]
    bentuk = kotak(x, y, w, h, r)
    defs = (lg(f'{p}s', [(0, '#000000', .14), (.16, '#FFFFFF', .3), (.5, '#000000', 0), (1, '#000000', .18)], 0, 0, 1, 0)
            + lg(f'{p}v', [(.6, '#000000', 0), (1, '#000000', .22)], 0, 0, 0, 1))
    isi = (f'<path d="{bentuk}" fill="{warna}"/><path d="{bentuk}" fill="url(#{p}s)"/>'
           f'<path d="{bentuk}" fill="url(#{p}v)"/>'
           f'<path d="{kotak(x + .4, y + .4, w - .8, h - .8, r - .4)}" fill="none" stroke="#0A070C" stroke-width=".8" opacity="{n(garis)}"/>')
    return defs, isi


def tutup(p='t', x=0, y=0, w=80, h=30, tebal=6, r=8, bahan='gading', butir=.09, seed=11):
    """tutup tombol utuh (sisi + muka) untuk benda diam. Untuk tombol yang bergerak, simpan sisi() dan pelat() terpisah:
    sisi di y+tebal, muka di y; saat ditekan muka turun tebal-1 px."""
    return susun(sisi(f'{p}s', x, y + tebal, w, h, r, bahan),
                 pelat(f'{p}m', x, y, w, h, r, bahan, butir, seed))


def ceruk(p='c', x=0, y=0, w=80, h=40, r=10, bibir=True):
    """lubang/ceruk hitam tempat tutup duduk: bayangan dalam di atas, bibir terang di bawah"""
    bentuk = kotak(x, y, w, h - (1.2 if bibir else 0), r)
    defs = (lg(f'{p}d', [(0, '#050406'), (.35, '#100F13'), (1, '#1C1B20')], 0, 0, .15, 1)
            + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>')
    isi = ''
    if bibir:
        isi += f'<path d="{kotak(x, y + 1.2, w, h - 1.2, r)}" fill="#FFFFFF" opacity=".75"/>'
    isi += (f'<path d="{bentuk}" fill="url(#{p}d)"/>'
            f'<g clip-path="url(#{p}k)" fill="none">'
            f'<path d="{kotak(x - 1, y + 1.4, w + 2, h + 4, r + 1)}" stroke="#000000" stroke-width="2.4" opacity=".7"/>'
            f'<path d="{kotak(x - 1, y + 2.6, w + 2, h + 4, r + 1)}" stroke="#000000" stroke-width="2.4" opacity=".35"/></g>'
            f'<path d="{kotak(x + .4, y + .4, w - .8, h - (1.2 if bibir else 0) - .8, r - .4)}" fill="none" stroke="#000000" stroke-width=".8" opacity=".7"/>')
    return defs, isi


def led(p='l', cx=10, cy=5, w=12, h=4.5, nyala=False, warna=LED):
    """LED kapsul di lubang kecil. Saat nyala, halo digambar 3 px di sekeliling (sisakan ruang)."""
    x, y = cx - w / 2, cy - h / 2
    lubang = f'<path d="{kotak(x - .9, y - .9, w + 1.8, h + 1.8, h / 2 + .9)}" fill="#1A171D"/>'
    bawah = f'<path d="{kotak(x - .9, y - .2, w + 1.8, h + 1.8, h / 2 + .9)}" fill="#FFFFFF" opacity=".55"/>'
    badan = kotak(x, y, w, h, h / 2)
    if not nyala:
        defs = lg(f'{p}m', [(0, '#1C1920'), (1, '#4A454F')])
        return defs, (bawah + lubang + f'<path d="{badan}" fill="url(#{p}m)"/>'
                      f'<path d="{kotak(x + w * .18, y + h * .2, w * .3, h * .22, h * .11)}" fill="#FFFFFF" opacity=".3"/>')
    defs = (rg(f'{p}n', [(0, '#FFFFF4'), (.55, warna), (1, '#F5C94E')], .42, .4, .7)
            + rg(f'{p}o', [(.35, warna, .85), (.65, warna, .4), (1, warna, 0)], .5, .5, .5))
    return defs, (f'<ellipse cx="{n(cx)}" cy="{n(cy)}" rx="{n(w / 2 + 4)}" ry="{n(h / 2 + 4)}" fill="url(#{p}o)"/>'
                  + f'<path d="{kotak(x - .7, y - .7, w + 1.4, h + 1.4, h / 2 + .7)}" fill="#7A5A10" opacity=".55"/>'
                  + f'<path d="{badan}" fill="url(#{p}n)"/>')


def sekrup(p='k', cx=8, cy=8, r=4.5, sudut=-35):
    """sekrup kepala alur (maksimal dua per panel)"""
    defs = (lg(f'{p}l', [(0, '#3E3C42'), (1, '#E9E6E0')], 0, 0, .7, 1)
            + lg(f'{p}k', [(0, '#D9D6D0'), (.45, '#8D8A90'), (1, '#4C4A52')], 0, 0, .8, 1))
    a = r * .72
    isi = (f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r + 1.1)}" fill="url(#{p}l)"/>'
           f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="url(#{p}k)"/>'
           f'<g transform="rotate({n(sudut)} {n(cx)} {n(cy)})">'
           f'<path d="{kotak(cx - a, cy - r * .16 + .6, 2 * a, r * .32, r * .16)}" fill="#FFFFFF" opacity=".6"/>'
           f'<path d="{kotak(cx - a, cy - r * .18, 2 * a, r * .32, r * .16)}" fill="#1D1B21"/></g>')
    return defs, isi


def cincin_fokus(p='f', x=3, y=3, w=40, h=30, r=10):
    """cincin fokus keyboard: kuning LED berpinggir gelap (terbaca di gading maupun gelap). Sisakan 3 px di luar x,y,w,h."""
    d = kotak(x, y, w, h, r)
    return '', (f'<path d="{d}" fill="none" stroke="{DASAR}" stroke-width="5"/>'
                f'<path d="{d}" fill="none" stroke="{LED}" stroke-width="2.2"/>')


def kertas(p='q', x=0, y=0, w=64, h=40, r=1.5, gigi_atas=False, gigi_bawah=True, lebar_gigi=8, dalam=3.5, seed=5):
    """kertas struk bergerigi. w sebaiknya kelipatan lebar_gigi (untuk border-image round)."""
    jml = max(1, round(w / lebar_gigi))
    s = w / jml
    d = f'M{n(x)},{n(y + (dalam if gigi_atas else 0))} '
    if gigi_atas:
        d += ' '.join(f'L{n(x + i * s + s / 2)},{n(y)} L{n(x + (i + 1) * s)},{n(y + dalam)}' for i in range(jml))
    else:
        d += f'L{n(x + w)},{n(y)}'
    if gigi_bawah:
        d += f' L{n(x + w)},{n(y + h - dalam)} '
        d += ' '.join(f'L{n(x + w - i * s - s / 2)},{n(y + h)} L{n(x + w - (i + 1) * s)},{n(y + h - dalam)}' for i in range(jml))
    else:
        d += f' L{n(x + w)},{n(y + h)} L{n(x)},{n(y + h)}'
    d += ' Z'
    a = random.Random(seed)
    titik = ' '.join(f'M{n(px)},{n(py)} L{n(px + .12)},{n(py)}'
                     for px, py in ((x + a.uniform(1, w - 1), y + a.uniform(dalam, h - dalam)) for _ in range(int(w * h * .025))))
    defs = lg(f'{p}m', [(0, '#FFFDF7'), (1, KERTAS)], 0, 0, .2, 1)
    isi = f'<path d="{d}" fill="url(#{p}m)"/>'
    if titik:
        isi += f'<path d="{titik}" fill="none" stroke="#7A6E58" stroke-width=".6" stroke-linecap="round" opacity=".22"/>'
    return defs, isi


def layar(p='y', x=0, y=0, w=80, h=50, r=10, bingkai=4, kilap=True):
    """layar kecil gelap berbingkai plastik (balon info, jendela angka, layar progres)"""
    dx, dy, dw, dh = x + bingkai, y + bingkai, w - 2 * bingkai, h - 2 * bingkai
    ri = max(2, r - bingkai * .7)
    d1, i1 = pelat(f'{p}b', x, y, w, h, r, 'gelap', .06, 23, .75)
    d2 = (lg(f'{p}d', [(0, '#0B0A0E'), (.6, '#17161C'), (1, '#222027')], 0, 0, .25, 1)
          + f'<clipPath id="{p}k"><path d="{kotak(dx, dy, dw, dh, ri)}"/></clipPath>')
    i2 = (f'<path d="{kotak(dx - .6, dy, dw + 1.2, dh + 1.2, ri + .6)}" fill="#FFFFFF" opacity=".2"/>'
          f'<path d="{kotak(dx, dy, dw, dh, ri)}" fill="url(#{p}d)"/>'
          f'<g clip-path="url(#{p}k)" fill="none"><path d="{kotak(dx - 1, dy + 1.2, dw + 2, dh + 3, ri + 1)}" stroke="#000000" stroke-width="2.2" opacity=".8"/>'
          f'<path d="{kotak(dx - 1, dy + 2.4, dw + 2, dh + 3, ri + 1)}" stroke="#000000" stroke-width="2" opacity=".35"/>')
    if kilap:
        i2 += (f'<path d="M{n(dx)},{n(dy)} L{n(dx + dw * .62)},{n(dy)} L{n(dx)},{n(dy + min(dh * .6, 16))} Z" '
               f'stroke="none" fill="#FFFFFF" opacity=".055"/>')
    i2 += '</g>'
    return d1 + d2, i1 + i2

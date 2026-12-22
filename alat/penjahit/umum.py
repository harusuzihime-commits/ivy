"""Resep bahan bersama tema "Meja Penjahit". Cahaya dari KIRI ATAS (jendela pagi).

Dipakai gen_a.py (awalan a-) dan gen_b.py (awalan b-).
Semua resep mengembalikan pasangan (defs, isi) berupa teks SVG. `p` = awalan id, harus unik dalam satu berkas.
Gabungkan dengan susun(), tulis dengan simpan():

    d, i = susun(bayangan('b', 2, 2, 80, 30, 6), label_woven('l', 2, 2, 80, 30))
    simpan('b-contoh', 86, 36, i, d, slice_='10 14 10 14')

Hanya gradient, clipPath, dan bentuk vektor. TANPA filter/blur/pattern/teks: bayangan lembut = lapisan tipis bertumpuk.
Semua path memakai M/L/C/Z absolut dengan koma.

Tentang 9-slice: bagian tengah DIMELARKAN. Tekstur yang boleh melar hanya garis searah (serat mendatar);
tekstur dua arah (twill, anyam, titik) pakai ubin_* lalu pasang sebagai background-repeat di dalam bentuk.
"""
import math
import random
import re
from pathlib import Path

ASET = Path(__file__).resolve().parents[2] / 'desain-tema' / 'penjahit' / 'aset'

# ---------- palet ----------
LINEN = '#E6DCC8'
KERTAS = '#FBF6EA'
TINTA = '#2A2723'
WALNUT = '#6B4A32'
SAGE = '#5E7A68'
BATA = '#B5432F'
REDUP = '#6B6052'
KREM = '#F7EFDC'
KAPUR = '#8FA4B5'          # kapur jahit biru pudar
KUNING = '#C9A25A'         # kuningan

# nama warna kain -> (terang, dasar, teduh, bayang/lipatan)
KAIN = {
    'bata': ('#C25039', '#AC3D2A', '#9C3524', '#6F2417'),
    'sage': ('#5A7764', '#4C6856', '#425B4B', '#2D4034'),
    'linen': ('#F7F0DF', '#EDE3CC', '#E0D4BA', '#B7A687'),
    'pucat': ('#FCF8EC', '#F5EEDC', '#EADFC6', '#C0AF8E'),
    'walnut': ('#80593C', WALNUT, '#5A3D29', '#3A2618'),
    'mati': ('#DCD5C6', '#D2CAB9', '#C7BEAB', '#A79E8C'),
}


# ---------- dasar ----------
def n(v):
    """angka ringkas untuk atribut SVG"""
    s = f'{v:.2f}'.rstrip('0').rstrip('.')
    return '0' if s in ('', '-0') else s


def simpan(nama, w, h, isi, defs='', slice_=None):
    """Tulis desain-tema/penjahit/aset/<nama>.svg. slice_ = 'atas kanan bawah kiri' untuk 9-slice."""
    s = f' data-slice="{slice_}"' if slice_ else ''
    out = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{n(w)}" height="{n(h)}" viewBox="0 0 {n(w)} {n(h)}"{s}>'
           + (f'<defs>{defs}</defs>' if defs else '') + isi + '</svg>\n')
    for terlarang in ('feTurbulence', '<filter', '<pattern', '<mask', '<text', '<style', '<image', 'foreignObject'):
        assert terlarang not in out, f'{nama}: {terlarang} dilarang'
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


def lingkar(cx, cy, r):
    """path lingkaran"""
    return kotak(cx - r, cy - r, 2 * r, 2 * r, r)


def garis(d, warna, tebal, op=1.0, putus=None):
    """garis berujung bulat; putus = 'panjang sela' untuk putus-putus"""
    p = f' stroke-dasharray="{putus}"' if putus else ''
    return '', (f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" opacity="{n(op)}" '
                f'stroke-linecap="round" stroke-linejoin="round"{p}/>')


def isi_(d, warna, op=1.0):
    return '', f'<path d="{d}" fill="{warna}" opacity="{n(op)}"/>'


def jepit(p, d, *bagian):
    """potong isi beberapa resep di dalam path d"""
    defs, isi = susun(*bagian)
    return defs + f'<clipPath id="{p}"><path d="{d}"/></clipPath>', f'<g clip-path="url(#{p})">{isi}</g>'


# ---------- cahaya dan bayangan ----------
def bayangan(p='b', x=0, y=0, w=10, h=10, r=6, opasitas=.3, kabur=2.4, dx=1.2, dy=2):
    """bayangan jatuh lembut ke kanan-bawah (sisakan ruang kabur+dx/dy di kanvas)"""
    lapis = ''.join(f'<path d="{kotak(x + dx - e, y + dy - e, w + 2 * e, h + 2 * e, max(0, r + e))}" fill="#3A2614" opacity="{n(opasitas / 5.2)}"/>'
                    for e in (kabur, kabur * .66, kabur * .33, 0, -kabur * .28, -kabur * .55))
    return '', lapis


def bayangan_bulat(cx, cy, r, opasitas=.32, kabur=2.0, dx=1.2, dy=2):
    lapis = ''.join(f'<circle cx="{n(cx + dx)}" cy="{n(cy + dy)}" r="{n(r + e)}" fill="#3A2614" opacity="{n(opasitas / 5.2)}"/>'
                    for e in (kabur, kabur * .66, kabur * .33, 0, -kabur * .28, -kabur * .55))
    return '', lapis


def bintik(p='n', x=0, y=0, w=10, h=10, kerapatan=.05, seed=7, terang=.4, gelap=.1, tebal=.8):
    """bintik bahan (serat kertas/kayu); untuk bagian yang tidak dimelarkan"""
    a = random.Random(seed)
    jml = int(w * h * kerapatan)
    lapis = ''
    for warna, op in (('#FFFFFF', terang), ('#4A3418', gelap)):
        d = ' '.join(f'M{n(px)},{n(py)} L{n(px + .2)},{n(py)}'
                     for px, py in ((x + a.uniform(0, w), y + a.uniform(0, h)) for _ in range(jml)))
        if d and op:
            lapis += f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" stroke-linecap="round" opacity="{n(op)}"/>'
    return '', lapis


def serat(x, y, w, h, jarak=2.4, terang=.13, gelap=.1, tebal=.7, seed=3):
    """serat mendatar searah: aman dimelarkan ke samping (9-slice)"""
    a = random.Random(seed)
    lapis, yy, i = '', y + jarak / 2, 0
    while yy < y + h:
        warna, op = ('#FFFFFF', terang) if i % 2 == 0 else ('#2A1608', gelap)
        lapis += (f'<path d="M{n(x)},{n(yy)} L{n(x + w)},{n(yy)}" fill="none" stroke="{warna}" '
                  f'stroke-width="{n(tebal)}" opacity="{n(op * a.uniform(.55, 1))}"/>')
        yy += jarak / 2
        i += 1
    return '', lapis


# ---------- ubin tekstur (untuk background-repeat) ----------
def ubin_twill(s=8, terang=.3, gelap=.11):
    """ubin serong twill s x s yang menyambung sempurna"""
    isi = ''
    for k in (-s, -s / 2, 0, s / 2, s):
        isi += (f'<path d="M{n(k - 2)},{n(s + 2)} L{n(k + s + 2)},-2" fill="none" stroke="#FFFFFF" stroke-width="1.1" opacity="{n(terang)}"/>'
                f'<path d="M{n(k - .4)},{n(s + 2)} L{n(k + s + 3.6)},-2" fill="none" stroke="#5A4222" stroke-width=".9" opacity="{n(gelap)}"/>')
    return '', isi


def ubin_anyam(s=6, terang=.16, gelap=.1):
    """ubin anyaman polos (linen / label woven) s x s"""
    h = s / 2
    isi = ''
    for x, y, datar in ((0, 0, True), (h, 0, False), (0, h, False), (h, h, True)):
        if datar:
            isi += (f'<path d="{kotak(x + .2, y + .5, h - .4, h * .36, .4)}" fill="#FFFFFF" opacity="{n(terang)}"/>'
                    f'<path d="{kotak(x + .2, y + h - .9, h - .4, .7, .3)}" fill="#2A1608" opacity="{n(gelap)}"/>')
        else:
            isi += (f'<path d="{kotak(x + .5, y + .2, h * .36, h - .4, .4)}" fill="#FFFFFF" opacity="{n(terang)}"/>'
                    f'<path d="{kotak(x + h - .9, y + .2, .7, h - .4, .3)}" fill="#2A1608" opacity="{n(gelap)}"/>')
    return '', isi


# ---------- bahan ----------
def label_woven(p='l', x=0, y=0, w=80, h=34, r=5, warna='bata', lipat=9):
    """label woven tebal: serat mendatar, tepi membulat tebal, ujung kiri-kanan terlipat ke belakang.
    lipat = lebar lipatan ujung (0 = tanpa)."""
    terang, dasar, teduh, tua = KAIN[warna]
    bentuk = kotak(x, y, w, h, r)
    defs = (lg(f'{p}m', [(0, terang), (.45, dasar), (1, teduh)], 0, 0, 0, 1)
            + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>')
    isi = f'<path d="{bentuk}" fill="url(#{p}m)"/>'
    isi += f'<g clip-path="url(#{p}k)">' + serat(x, y, w, h, 3, .14, .14, .9)[1]
    if lipat:
        defs += (lg(f'{p}ki', [(0, tua), (.75, teduh), (1, dasar)], 0, 0, 1, 0)
                 + lg(f'{p}ka', [(0, teduh), (.3, tua), (1, tua)], 0, 0, 1, 0))
        isi += (f'<path d="{kotak(x, y, lipat, h)}" fill="url(#{p}ki)"/>'
                f'<path d="M{n(x + lipat)},{n(y)} L{n(x + lipat)},{n(y + h)}" stroke="#FFFFFF" stroke-width="1" opacity=".3"/>'
                f'<path d="M{n(x + lipat - 1)},{n(y)} L{n(x + lipat - 1)},{n(y + h)}" stroke="#1E0A04" stroke-width="1" opacity=".22"/>'
                f'<path d="{kotak(x + w - lipat, y, lipat, h)}" fill="url(#{p}ka)"/>'
                f'<path d="M{n(x + w - lipat)},{n(y)} L{n(x + w - lipat)},{n(y + h)}" stroke="#1E0A04" stroke-width="1" opacity=".3"/>'
                f'<path d="M{n(x + w - lipat + 1)},{n(y)} L{n(x + w - lipat + 1)},{n(y + h)}" stroke="#FFFFFF" stroke-width="1" opacity=".16"/>')
    isi += (f'<path d="{kotak(x + .8, y + .9, w - 1.2, h - .6, r - .6)}" fill="none" stroke="#FFFFFF" stroke-width="1.4" opacity=".3"/>'
            f'<path d="{kotak(x - .6, y - 1.6, w, h + .4, r)}" fill="none" stroke="#1E0A04" stroke-width="2.4" opacity=".24"/></g>')
    return defs, isi


def zigzag(x, y, w, h, gigi=4, dalam=2.6, sisi='kk'):
    """path bidang bertepi gunting zigzag. sisi: 'kk' = kiri dan kanan, 'b' = bawah, 'semua'."""
    def deret(x1, y1, x2, y2, nx, ny):
        jarak = math.hypot(x2 - x1, y2 - y1)
        jml = max(1, round(jarak / gigi))
        out = []
        for i in range(jml):
            a, b = (i + .5) / jml, (i + 1) / jml
            out.append(f'L{n(x1 + (x2 - x1) * a + nx * dalam)},{n(y1 + (y2 - y1) * a + ny * dalam)}')
            out.append(f'L{n(x1 + (x2 - x1) * b)},{n(y1 + (y2 - y1) * b)}')
        return ' '.join(out)
    d = f'M{n(x)},{n(y)} '
    d += deret(x, y, x + w, y, 0, 1) if sisi == 'semua' else f'L{n(x + w)},{n(y)}'
    d += ' ' + (deret(x + w, y, x + w, y + h, -1, 0) if sisi in ('kk', 'semua') else f'L{n(x + w)},{n(y + h)}')
    d += ' ' + (deret(x + w, y + h, x, y + h, 0, -1) if sisi in ('b', 'semua') else f'L{n(x)},{n(y + h)}')
    d += ' ' + (deret(x, y + h, x, y, 1, 0) if sisi in ('kk', 'semua') else f'L{n(x)},{n(y)}')
    return d + ' Z'


def pita_twill(p='t', x=0, y=0, w=80, h=24, warna='linen', gigi=4, dalam=2.6):
    """pita twill pendek berujung gunting zigzag, dengan dua jalur tenun di tepi panjang.
    Serong twill dipasang terpisah (ubin_twill)."""
    terang, dasar, teduh, tua = KAIN[warna]
    bentuk = zigzag(x, y, w, h, gigi, dalam)
    defs = lg(f'{p}m', [(0, terang), (.5, dasar), (1, teduh)], 0, 0, 0, 1) + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>'
    isi = f'<path d="{bentuk}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)" fill="none">'
    for yy, c, op in ((y + .7, '#FFFFFF', .8), (y + 3.2, tua, .42), (y + h - 3.4, tua, .42), (y + h - 2.4, '#FFFFFF', .45), (y + h - .5, tua, .7)):
        isi += f'<path d="M{n(x)},{n(yy)} L{n(x + w)},{n(yy)}" stroke="{c}" stroke-width="1" opacity="{n(op)}"/>'
    isi += '</g>'
    return defs, isi


def kancing(p='c', cx=20, cy=20, r=16, warna='linen', lubang=((-5, 0), (5, 0)), r_lubang=1.8):
    """kancing pipih dari atas: bibir timbul, cekungan tengah, lubang di posisi relatif `lubang`."""
    terang, dasar, teduh, tua = KAIN[warna]
    defs = (lg(f'{p}m', [(0, terang), (.55, dasar), (1, teduh)], .1, 0, .8, 1)
            + lg(f'{p}c', [(0, teduh), (.55, dasar), (1, terang)], .1, 0, .8, 1))
    isi = (f'<circle cx="{n(cx)}" cy="{n(cy + 1.3)}" r="{n(r)}" fill="{tua}"/>'
           f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="url(#{p}m)"/>'
           f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r - 2.6)}" fill="url(#{p}c)"/>'
           f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r - .5)}" fill="none" stroke="{tua}" stroke-width="1" opacity=".55"/>'
           f'<path d="M{n(cx - r + 1.4)},{n(cy)} C{n(cx - r + 1.4)},{n(cy - (r - 1.4) * .56)} {n(cx - (r - 1.4) * .56)},{n(cy - r + 1.4)} {n(cx)},{n(cy - r + 1.4)}" '
           f'fill="none" stroke="#FFFFFF" stroke-width="1.3" stroke-linecap="round" opacity=".75"/>')
    for dx, dy in lubang:
        isi += (f'<circle cx="{n(cx + dx)}" cy="{n(cy + dy + .7)}" r="{n(r_lubang)}" fill="#FFFFFF" opacity=".65"/>'
                f'<circle cx="{n(cx + dx)}" cy="{n(cy + dy)}" r="{n(r_lubang)}" fill="#3B2A1A"/>')
    return defs, isi


def kayu(p='w', x=0, y=0, w=80, h=30, r=5, seed=4, terang='#8A6244', dasar=WALNUT, gelap='#4C3322'):
    """kayu walnut dengan serat mendatar (aman dimelarkan ke samping)"""
    bentuk = kotak(x, y, w, h, r)
    defs = lg(f'{p}m', [(0, terang), (.4, dasar), (1, gelap)], 0, 0, 0, 1) + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>'
    a = random.Random(seed)
    isi = f'<path d="{bentuk}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)" fill="none">'
    yy = y + 2
    while yy < y + h - 1:
        g = a.uniform(-1.2, 1.2)
        isi += (f'<path d="M{n(x)},{n(yy)} C{n(x + w * .3)},{n(yy + g)} {n(x + w * .7)},{n(yy - g)} {n(x + w)},{n(yy)}" '
                f'stroke="{a.choice(("#2E1B0E", "#2E1B0E", "#C99B72"))}" stroke-width="{n(a.uniform(.5, 1.1))}" opacity="{n(a.uniform(.18, .34))}"/>')
        yy += a.uniform(2, 4)
    isi += (f'<path d="{kotak(x + .8, y + .9, w - 1.2, h - .4, r - .6)}" stroke="#F3D3AE" stroke-width="1.3" opacity=".45"/>'
            f'<path d="{kotak(x - .6, y - 1.6, w, h + .4, r)}" stroke="#1E0E04" stroke-width="2.4" opacity=".4"/></g>')
    return defs, isi


def kuningan(p='u', x=0, y=0, w=20, h=10, r=3):
    """pelat/klip kuningan sikat"""
    bentuk = kotak(x, y, w, h, r)
    defs = lg(f'{p}m', [(0, '#FBEBB6'), (.3, '#DDBB6E'), (.55, '#B68C42'), (.75, '#D8B466'), (1, '#8A6626')], 0, 0, .35, 1)
    isi = (f'<path d="{bentuk}" fill="url(#{p}m)"/>'
           f'<path d="{kotak(x + .5, y + .5, w - 1, h - 1, r - .5)}" fill="none" stroke="#5E4314" stroke-width=".9" opacity=".75"/>'
           f'<path d="M{n(x + r)},{n(y + 1.4)} L{n(x + w - r)},{n(y + 1.4)}" stroke="#FFF9E0" stroke-width=".9" opacity=".85" stroke-linecap="round"/>')
    return defs, isi


def kuningan_bulat(p='u', cx=10, cy=10, r=6):
    """kenop / paku kuningan bundar"""
    defs = rg(f'{p}m', [(0, '#FFF6CF'), (.45, '#D9B667'), (.85, '#A87F36'), (1, '#80601F')], .34, .3, .78)
    isi = (f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="url(#{p}m)"/>'
           f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r - .45)}" fill="none" stroke="#5E4314" stroke-width=".8" opacity=".7"/>'
           f'<circle cx="{n(cx - r * .34)}" cy="{n(cy - r * .38)}" r="{n(r * .2)}" fill="#FFFFFF" opacity=".75"/>')
    return defs, isi


def kertas(p='q', x=0, y=0, w=64, h=40, r=3, terang='#FFFCF4', dasar=KERTAS, teduh='#F4ECDA', tepi=.28):
    """kertas rata: nyaris tanpa tekstur supaya teks bersih"""
    bentuk = kotak(x, y, w, h, r)
    defs = lg(f'{p}m', [(0, terang), (.5, dasar), (1, teduh)], 0, 0, .15, 1)
    isi = (f'<path d="{bentuk}" fill="url(#{p}m)"/>'
           f'<path d="{kotak(x + .4, y + .4, w - .8, h - .8, r - .4)}" fill="none" stroke="#8A7452" stroke-width=".8" opacity="{n(tepi)}"/>')
    return defs, isi


def jahitan(d, warna=KREM, tebal=1.4, panjang=4.2, sela=3.4, bayang=.35):
    """jelujur di sepanjang path d: bayangan cekung + benang + kilap"""
    putus = f'{n(panjang)} {n(sela)}'
    lapis = ''
    if bayang:
        lapis += garis(d, '#22100A', tebal + .5, bayang, putus)[1].replace('<path ', '<path transform="translate(.5 .9)" ')
    lapis += garis(d, warna, tebal, 1, putus)[1]
    return '', lapis


def benang(d, warna=BATA, tebal=1.8, bayang=.3, kilap=.45):
    """seutas benang bervolume di sepanjang path d"""
    lapis = ''
    if bayang:
        lapis += garis(d, '#3A2010', tebal, bayang)[1].replace('<path ', '<path transform="translate(.8 1.2)" ')
    lapis += garis(d, warna, tebal)[1]
    if kilap:
        lapis += garis(d, '#FFFFFF', tebal * .3, kilap)[1].replace('<path ', f'<path transform="translate({n(-tebal * .18)} {n(-tebal * .18)})" ')
    return '', lapis

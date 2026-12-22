"""Resep bahan bersama tema "Beruang Hutan" (Pos Jaga Tepi Danau). Cahaya dari KANAN ATAS (matahari rendah di balik kabut).

Dipakai gen_a.py (awalan a-) dan gen_b.py (awalan b-).
Semua resep mengembalikan pasangan (defs, isi) berupa teks SVG. `p` = awalan id, harus unik dalam satu berkas.
Gabungkan dengan susun(), tulis dengan simpan():

    d, i = susun(bayangan('b', 4, 2, 80, 30, 6), kulit_birch('k', 4, 2, 80, 30, 6))
    simpan('b-contoh', 88, 36, i, d, slice_='10 16 10 16')

DASAR : n, simpan, susun, stp, lg, rg, kotak, lingkar, garis, isi_, jepit, kerikil, elips, poli
CAHAYA: bayangan, bayangan_bulat, bayangan_bentuk (jatuh ke KIRI bawah), bintik, serat, ubin_bintik, ubin_lentisel
BAHAN : kertas_peta, kulit_birch, irisan_kayu, batu (sungai: madu/abu/...), papan (pinus/kayu pucat), dahan,
        daun, lentisel (deret garis pendek), lumut

Hanya gradient, clipPath, dan bentuk vektor. TANPA filter/blur/pattern/teks: bayangan lembut = lapisan tipis bertumpuk.
Semua path memakai M/L/C/Z absolut dengan koma.

Tentang 9-slice: bagian tengah DIMELARKAN. Tekstur yang boleh melar hanya garis searah (serat mendatar);
lentisel, bintik, cincin kayu letakkan di irisan sudut, atau pakai ubin_* sebagai background-repeat.
Resep bahan punya parameter untuk itu (ujung=...; ujung=0 = polos).
"""
import math
import random
import re
from pathlib import Path

ASET = Path(__file__).resolve().parents[2] / 'desain-tema' / 'beruang' / 'aset'

# ---------- palet (REFERENSI.md bagian 6) ----------
TINTA = '#22302A'          # teks isi
REDUP = '#55655B'          # teks redup
KERTAS = '#F7F4EA'
KABUT = '#E4EBE2'
PINUS = '#2F4A3C'
TEKS_MENU = '#EEF2E8'
MENU_REDUP = '#B9CBBE'
MADU = '#E5A93B'           # jangan jadi warna teks di atas kertas
KULIT = '#6E4A30'
TEKS_PLAKAT = '#FBF3E0'
MASALAH = '#9E3B25'
SUKSES = '#2F6B45'
AKSEN = '#8A5A12'          # garis fokus
GUNUNG_JAUH = '#C3D3CB'
GUNUNG = '#9DB6AC'
PINUS_JAUH = '#5F8071'
AIR = '#B7D0D0'
BULU = '#7A5236'
BAYANG = '#14261F'         # warna bayangan (dingin)

# nama bahan -> (terang, dasar, teduh, tua)
WARNA = {
    'madu': ('#F8CD72', '#E9AF43', '#DA9C2E', '#8F5B14'),
    'madu_terang': ('#FFDA88', '#F3BC52', '#E5A93B', '#9A6418'),
    'batu': ('#DFE5DE', '#C6CFC6', '#AFBAB1', '#6F7C73'),
    'kayu': ('#EFD9B0', '#DFC08C', '#CDA970', '#8A6438'),
    'kayu_pucat': ('#F6E9CC', '#EBD8B1', '#DBC393', '#9A7A4C'),
    'kulit': ('#86603F', KULIT, '#593A25', '#352215'),
    'pinus': ('#426453', PINUS, '#263D31', '#14231C'),
    'birch': ('#FDFBF3', '#F3F0E3', '#E3DECC', '#A39B85'),
    'kertas': ('#FCFBF4', KERTAS, '#EDEADB', '#A8A68F'),
    'daun': ('#8DB565', '#5F8E4C', '#3F6E40', '#24432B'),
    'daun_muda': ('#BCD98A', '#98C06A', '#74A152', '#46702F'),
    'bata': ('#C76A4A', MASALAH, '#86301D', '#571C0E'),
    'mati': ('#E0E3DD', '#D1D5CE', '#C0C6BE', '#8E968D'),
}


# ---------- dasar ----------
def n(v):
    """angka ringkas untuk atribut SVG"""
    s = f'{v:.2f}'.rstrip('0').rstrip('.')
    return '0' if s in ('', '-0') else s


def simpan(nama, w, h, isi, defs='', slice_=None):
    """Tulis desain-tema/beruang/aset/<nama>.svg. slice_ = 'atas kanan bawah kiri' untuk 9-slice."""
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


def rg(i, stops, cx=.65, cy=.3, r=.75, user=False):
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


def elips(cx, cy, rx, ry):
    """path elips"""
    k, l = rx * .5523, ry * .5523
    return (f'M{n(cx)},{n(cy - ry)} C{n(cx + k)},{n(cy - ry)} {n(cx + rx)},{n(cy - l)} {n(cx + rx)},{n(cy)} '
            f'C{n(cx + rx)},{n(cy + l)} {n(cx + k)},{n(cy + ry)} {n(cx)},{n(cy + ry)} '
            f'C{n(cx - k)},{n(cy + ry)} {n(cx - rx)},{n(cy + l)} {n(cx - rx)},{n(cy)} '
            f'C{n(cx - rx)},{n(cy - l)} {n(cx - k)},{n(cy - ry)} {n(cx)},{n(cy - ry)} Z')


def poli(titik, tutup=True):
    """path garis lurus dari [(x, y), ...]"""
    d = 'M' + ' L'.join(f'{n(x)},{n(y)}' for x, y in titik)
    return d + (' Z' if tutup else '')


def kerikil(x, y, w, h, sudut=(14, 17, 13, 16), gembung=0.0):
    """path bentuk batu: tiap sudut beradius lain (kiri-atas, kanan-atas, kanan-bawah, kiri-bawah),
    sisi tengah lurus sehingga aman dimelarkan. gembung = tonjolan sisi (untuk bentuk yang tidak dimelarkan)."""
    s = min(1, w / max(1e-6, sudut[0] + sudut[1]), w / max(1e-6, sudut[3] + sudut[2]))
    t = min(1, h / max(1e-6, sudut[0] + sudut[3]), h / max(1e-6, sudut[1] + sudut[2]))
    a, b, c, d = [r * min(s, t) for r in sudut]
    k = .5
    g = gembung
    mx, my = x + w / 2, y + h / 2
    return (f'M{n(x + a)},{n(y)} C{n(mx - w * .12)},{n(y - g)} {n(mx + w * .12)},{n(y - g)} {n(x + w - b)},{n(y)} '
            f'C{n(x + w - b * k)},{n(y)} {n(x + w)},{n(y + b * k)} {n(x + w)},{n(y + b)} '
            f'C{n(x + w + g)},{n(my - h * .1)} {n(x + w + g)},{n(my + h * .1)} {n(x + w)},{n(y + h - c)} '
            f'C{n(x + w)},{n(y + h - c * k)} {n(x + w - c * k)},{n(y + h)} {n(x + w - c)},{n(y + h)} '
            f'C{n(mx + w * .12)},{n(y + h + g)} {n(mx - w * .12)},{n(y + h + g)} {n(x + d)},{n(y + h)} '
            f'C{n(x + d * k)},{n(y + h)} {n(x)},{n(y + h - d * k)} {n(x)},{n(y + h - d)} '
            f'C{n(x - g)},{n(my + h * .1)} {n(x - g)},{n(my - h * .1)} {n(x)},{n(y + a)} '
            f'C{n(x)},{n(y + a * k)} {n(x + a * k)},{n(y)} {n(x + a)},{n(y)} Z')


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


# ---------- cahaya dan bayangan (cahaya kanan atas: bayangan ke kiri bawah) ----------
_KABUR = (1, .66, .33, 0, -.28, -.55)


def bayangan(p='b', x=0, y=0, w=10, h=10, r=6, opasitas=.28, kabur=2.4, dx=-1.2, dy=2):
    """bayangan jatuh lembut ke kiri-bawah (sisakan ruang kabur+|dx|/dy di kanvas)"""
    lapis = ''.join(f'<path d="{kotak(x + dx - e * kabur, y + dy - e * kabur, w + 2 * e * kabur, h + 2 * e * kabur, max(0, r + e * kabur))}" '
                    f'fill="{BAYANG}" opacity="{n(opasitas / 5.2)}"/>' for e in _KABUR)
    return '', lapis


def bayangan_bulat(cx, cy, r, opasitas=.3, kabur=2.0, dx=-1.2, dy=2):
    lapis = ''.join(f'<circle cx="{n(cx + dx)}" cy="{n(cy + dy)}" r="{n(r + e * kabur)}" fill="{BAYANG}" opacity="{n(opasitas / 5.2)}"/>'
                    for e in _KABUR)
    return '', lapis


def bayangan_bentuk(d, opasitas=.28, kabur=1.4, dx=-1.2, dy=2):
    """bayangan untuk path sembarang: beberapa salinan bergeser"""
    lapis = ''.join(f'<path d="{d}" transform="translate({n(dx + gx * kabur)} {n(dy + gy * kabur)})" fill="{BAYANG}" opacity="{n(opasitas / 4)}"/>'
                    for gx, gy in ((0, 0), (-.7, .5), (.6, .4), (-.1, -.6)))
    return '', lapis


def bintik(p='n', x=0, y=0, w=10, h=10, kerapatan=.05, seed=7, terang=.45, gelap=.14, tebal=.8):
    """bintik bahan (batu/kertas); untuk bagian yang tidak dimelarkan"""
    a = random.Random(seed)
    jml = int(w * h * kerapatan)
    lapis = ''
    for warna, op in (('#FFFFFF', terang), ('#3A3320', gelap)):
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
        warna, op = ('#FFFFFF', terang) if i % 2 == 0 else ('#2A1C08', gelap)
        lapis += (f'<path d="M{n(x)},{n(yy)} L{n(x + w)},{n(yy)}" fill="none" stroke="{warna}" '
                  f'stroke-width="{n(tebal)}" opacity="{n(op * a.uniform(.55, 1))}"/>')
        yy += jarak / 2
        i += 1
    return '', lapis


def lentisel(x, y, w, h, jml=8, seed=5, panjang=(2.5, 7), warna='#4A4232', op=.75, tebal=1.1):
    """garis pendek mendatar khas kulit birch, tersebar acak di bidang x,y,w,h (bentuk kumparan)"""
    a = random.Random(seed)
    lapis = ''
    for i in range(jml):
        L = min(w, a.uniform(*panjang))
        px = x + a.uniform(0, max(0, w - L))
        py = y + (i + a.uniform(.15, .85)) * h / jml
        t = tebal * a.uniform(.6, 1.15)
        lapis += (f'<path d="M{n(px)},{n(py)} C{n(px + L * .3)},{n(py - t * .7)} {n(px + L * .7)},{n(py - t * .7)} {n(px + L)},{n(py)} '
                  f'C{n(px + L * .7)},{n(py + t * .7)} {n(px + L * .3)},{n(py + t * .7)} {n(px)},{n(py)} Z" '
                  f'fill="{warna}" opacity="{n(op * a.uniform(.6, 1))}"/>')
    return '', lapis


# ---------- ubin tekstur (untuk background-repeat) ----------
def ubin_bintik(s=24, seed=11, terang=.6, gelap=.1):
    """ubin serat kertas peta s x s"""
    a = random.Random(seed)
    lapis = ''
    for i in range(int(s * s / 30)):
        x, y = a.uniform(1, s - 2.5), a.uniform(1, s - 1)
        warna, op = ('#FFFFFF', terang) if i % 2 else ('#4A5340', gelap)
        lapis += (f'<path d="M{n(x)},{n(y)} L{n(x + a.uniform(.3, 1.6))},{n(y + a.uniform(-.3, .3))}" fill="none" '
                  f'stroke="{warna}" stroke-width=".7" stroke-linecap="round" opacity="{n(op)}"/>')
    return '', lapis


def ubin_lentisel(w=48, h=6, seed=9, warna='#4A4232', op=.7):
    """ubin deret lentisel birch yang menyambung ke samping (tiap garis utuh di dalam ubin)"""
    a = random.Random(seed)
    lapis, x = '', 2.0
    while x < w - 4:
        L = min(a.uniform(2.5, 7), w - 2 - x)
        lapis += lentisel(x, a.uniform(0, h * .5), L, h * .5, 1, a.randrange(999), (L, L), warna, op, 1.1)[1]
        x += L + a.uniform(3, 8)
    return '', lapis


# ---------- bahan ----------
def kertas_peta(p='q', x=0, y=0, w=80, h=40, r=4, warna='kertas', tepi=.55, kontur=False, seed=2):
    """kertas peta: polos dan terang di tengah, tepi garis lumut tipis. kontur=True menambah garis kontur
    halus di sudut kiri-bawah (hanya bila irisan sudutnya cukup besar)."""
    terang, dasar, teduh, tua = WARNA[warna]
    bentuk = kotak(x, y, w, h, r)
    defs = lg(f'{p}m', [(0, terang), (.55, dasar), (1, teduh)], .8, 0, .2, 1) + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>'
    isi = f'<path d="{bentuk}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)" fill="none">'
    if kontur:
        for i, rr in enumerate((6, 10, 14)):
            isi += (f'<path d="M{n(x)},{n(y + h - rr)} C{n(x + rr * .7)},{n(y + h - rr - 1.5 + i)} {n(x + rr + 1.5)},{n(y + h - rr * .5)} '
                    f'{n(x + rr * 1.1)},{n(y + h)}" stroke="#7E9484" stroke-width=".8" opacity=".35"/>')
    isi += (f'<path d="{kotak(x - .8, y + 1, w, h, r)}" stroke="#FFFFFF" stroke-width="1.6" opacity=".9"/></g>'
            f'<path d="{kotak(x + .5, y + .5, w - 1, h - 1, r - .5)}" fill="none" stroke="{tua}" stroke-width="1" opacity="{n(tepi)}"/>')
    return defs, isi


def kulit_birch(p='k', x=0, y=0, w=80, h=28, r=6, warna='birch', ujung=14, seed=5, tebal=2.0):
    """lembar kulit birch: krem terang, lapisan dalam jingga pudar tampak di sisi bawah (tebal),
    lentisel hanya di kedua ujung selebar `ujung` (tengah bersih untuk tulisan)."""
    terang, dasar, teduh, tua = WARNA[warna]
    bentuk = kerikil(x, y, w, h - tebal, (r, r * .7, r, r * .8))
    badan = kerikil(x, y + tebal, w, h - tebal, (r, r * .7, r, r * .8))
    mati = warna == 'mati'
    kambium = '#A9ADA4' if mati else '#C08A58'
    defs = lg(f'{p}m', [(0, terang), (.55, dasar), (1, teduh)], .75, 0, .25, 1) + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>'
    isi = (f'<path d="{badan}" fill="{kambium}"/><path d="{bentuk}" fill="url(#{p}m)"/>'
           f'<g clip-path="url(#{p}k)">')
    if ujung:
        noda = '#6E7268' if mati else '#4B4130'
        isi += lentisel(x + 1, y + 2, ujung - 1, h - tebal - 4, max(3, int(h / 6)), seed, (3, ujung * .8), noda, .8)[1]
        isi += lentisel(x + w - ujung, y + 2, ujung - 1, h - tebal - 4, max(3, int(h / 6)), seed + 1, (3, ujung * .8), noda, .8)[1]
        for cx, cy in ((x + 1, y + h * .62), (x + w - 2, y + h * .22)):
            isi += f'<path d="{elips(cx, cy, 3.2, 1.7)}" fill="{noda}" opacity=".65"/>'
    isi += (f'<path d="{kerikil(x - 1.2, y + 1.1, w, h - tebal, (r, r * .7, r, r * .8))}" fill="none" stroke="#FFFFFF" stroke-width="1.7" opacity=".85"/></g>'
            f'<path d="{bentuk}" fill="none" stroke="{tua}" stroke-width=".9" opacity=".75"/>')
    return defs, isi


def irisan_kayu(p='i', x=0, y=0, w=34, h=34, r=12, warna='kayu_pucat', kulit='kulit', tepi=3.0, cincin=True, seed=6, tebal=2.6):
    """irisan batang dilihat dari depan: tebal samping + kulit kayu di tepi, muka gubal polos,
    lingkar tahun hanya dekat tepi (tengah bersih). Bulat bila w == h == 2r."""
    terang, dasar, teduh, tua = WARNA[warna]
    kt, kd, ke, ku = WARNA[kulit]
    a = random.Random(seed)
    luar = kotak(x, y, w, h - tebal, r)
    bawah = kotak(x, y + tebal, w, h - tebal, r)
    muka = kotak(x + tepi, y + tepi * .85, w - 2 * tepi, h - tebal - tepi * 1.75, max(1, r - tepi))
    defs = (lg(f'{p}s', [(0, ke), (1, ku)], .8, 0, .2, 1)
            + lg(f'{p}r', [(0, kt), (.6, kd), (1, ke)], .85, 0, .15, 1)
            + rg(f'{p}m', [(0, terang), (.62, dasar), (1, teduh)], .62, .34, .8)
            + f'<clipPath id="{p}k"><path d="{muka}"/></clipPath>')
    isi = (f'<path d="{bawah}" fill="url(#{p}s)"/><path d="{luar}" fill="url(#{p}r)"/>')
    for i in range(10):
        sd = 2 * math.pi * (i + a.uniform(.1, .9)) / 10
        cx, cy = x + w / 2, y + (h - tebal) / 2
        px, py = cx + math.cos(sd) * (w / 2 - 1.5), cy + math.sin(sd) * ((h - tebal) / 2 - 1.5)
        isi += garis(poli([(px, py), (px + a.uniform(-1, 1), py + a.uniform(1, 2.6))], False), ku, .8, .7)[1]
    isi += f'<path d="{muka}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)" fill="none">'
    if cincin:
        for i, d in enumerate((1.6, 3.9)):
            isi += (f'<path d="{kotak(x + tepi + d + .5 * i, y + tepi + d * .9, w - 2 * tepi - 2 * d - .5 * i, h - tebal - 2 * tepi - 2 * d + .4, max(1, r - tepi - d))}" '
                    f'stroke="{tua}" stroke-width=".75" opacity="{n(.38 - .12 * i)}"/>')
    isi += f'</g><path d="{muka}" fill="none" stroke="{tua}" stroke-width=".9" opacity=".8"/>'
    isi += garis(f'M{n(x + w * .42)},{n(y + .9)} C{n(x + w * .62)},{n(y + .5)} {n(x + w - r * .5)},{n(y + 1)} {n(x + w - 1.4)},{n(y + r * .8)}',
                 '#FFE9C4', 1, .55)[1]
    return defs, isi


def batu(p='s', x=0, y=0, w=80, h=34, warna='madu', sudut=None, tebal=3.0, ujung=16, urat=True, seed=8):
    """batu sungai pipih: sisi tebal gelap di bawah, muka cembung, kilau lembab di kanan atas,
    bintik dan urat kuarsa hanya di ujung selebar `ujung` (0 = polos)."""
    terang, dasar, teduh, tua = WARNA[warna]
    if sudut is None:
        r = min(w, h) / 2
        sudut = (r * .86, r, r * .8, r * .95)
    muka = kerikil(x, y, w, h - tebal, sudut)
    badan = kerikil(x, y + tebal * .5, w, h - tebal * .5, sudut)
    defs = (lg(f'{p}s', [(0, teduh), (.5, tua), (1, tua)], .9, 0, .1, 1)
            + lg(f'{p}m', [(0, terang), (.48, dasar), (1, teduh)], .62, 0, .38, 1)
            + f'<clipPath id="{p}k"><path d="{muka}"/></clipPath>')
    isi = f'<path d="{badan}" fill="url(#{p}s)"/><path d="{muka}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)">'
    if ujung:
        isi += bintik(p, x, y, ujung, h - tebal, .09, seed, .5, .28, 1)[1]
        isi += bintik(p, x + w - ujung, y, ujung, h - tebal, .09, seed + 1, .55, .26, 1)[1]
        if urat:
            u = x + ujung * .42
            isi += garis(f'M{n(u + 5)},{n(y - 1)} C{n(u + 1)},{n(y + h * .28)} {n(u + 4)},{n(y + h * .46)} {n(u - 2)},{n(y + h)}', '#FFF6D8', 1.5, .75)[1]
            isi += garis(f'M{n(u + 2.6)},{n(y + h * .36)} C{n(u - 1)},{n(y + h * .44)} {n(u - 3)},{n(y + h * .5)} {n(u - 8)},{n(y + h * .52)}', '#FFF6D8', .8, .65)[1]
    # pantulan dingin di sisi kiri-bawah dan bibir terang di kanan atas
    isi += (f'<path d="{kerikil(x + 1.6, y - 1.8, w, h - tebal, sudut)}" fill="none" stroke="{tua}" stroke-width="2.2" opacity=".22"/>'
            f'<path d="{kerikil(x - 1.5, y + 1.4, w, h - tebal, sudut)}" fill="none" stroke="#FFFFFF" stroke-width="1.6" opacity=".6"/></g>')
    b = sudut[1]
    isi += garis(f'M{n(x + w - b * 1.35)},{n(y + 3.4)} C{n(x + w - b * .7)},{n(y + 3.2)} {n(x + w - 4.6)},{n(y + b * .38)} {n(x + w - 3.8)},{n(y + b * .62)}',
                 '#FFFFFF', 2.2, .85)[1]
    isi += f'<circle cx="{n(x + w - b * 1.62)}" cy="{n(y + 3.6)}" r="1" fill="#FFFFFF" opacity=".8"/>'
    isi += f'<path d="{muka}" fill="none" stroke="{tua}" stroke-width=".8" opacity=".65"/>'
    return defs, isi


def papan(p='w', x=0, y=0, w=80, h=30, r=4, warna='kayu', seed=4, tebal=2.4):
    """papan pinus gergajian: serat mendatar bergelombang (aman dimelarkan ke samping)"""
    terang, dasar, teduh, tua = WARNA[warna]
    bentuk = kotak(x, y, w, h - tebal, r)
    badan = kotak(x, y + tebal, w, h - tebal, r)
    defs = lg(f'{p}m', [(0, terang), (.45, dasar), (1, teduh)], 0, 0, 0, 1) + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>'
    a = random.Random(seed)
    isi = f'<path d="{badan}" fill="{tua}"/><path d="{bentuk}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)" fill="none">'
    yy = y + 2.5
    while yy < y + h - tebal - 1.5:
        g = a.uniform(-.7, .7)
        isi += (f'<path d="M{n(x)},{n(yy)} C{n(x + w * .3)},{n(yy + g)} {n(x + w * .7)},{n(yy - g)} {n(x + w)},{n(yy)}" '
                f'stroke="{a.choice((tua, tua, "#FFF3D8"))}" stroke-width="{n(a.uniform(.5, 1))}" opacity="{n(a.uniform(.16, .34))}"/>')
        yy += a.uniform(2.6, 4.6)
    isi += (f'<path d="{kotak(x - 1, y + 1, w, h - tebal, r)}" stroke="#FFF6E0" stroke-width="1.5" opacity=".7"/></g>'
            f'<path d="{bentuk}" fill="none" stroke="{tua}" stroke-width=".9" opacity=".8"/>')
    return defs, isi


def dahan(p='d', x=0, y=0, w=80, h=10, warna='kulit', seed=12, ujung=True):
    """dahan mendatar berbentuk silinder: punggung terang, alur kulit searah, potongan bercincin di kedua ujung"""
    terang, dasar, teduh, tua = WARNA[warna]
    bentuk = kotak(x, y, w, h, h * .42)
    a = random.Random(seed)
    defs = lg(f'{p}m', [(0, terang), (.35, dasar), (1, tua)]) + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>'
    isi = f'<path d="{bentuk}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)" fill="none">'
    yy = y + 2.2
    while yy < y + h - 1:
        isi += (f'<path d="M{n(x)},{n(yy)} L{n(x + w)},{n(yy)}" stroke="{a.choice((tua, "#C8A57C"))}" '
                f'stroke-width="{n(a.uniform(.5, .9))}" opacity="{n(a.uniform(.35, .65))}"/>')
        yy += a.uniform(1.6, 2.6)
    isi += f'<path d="M{n(x)},{n(y + 1.1)} L{n(x + w)},{n(y + 1.1)}" stroke="#FFE3B8" stroke-width="1" opacity=".6"/></g>'
    if ujung:
        k = WARNA['kayu_pucat' if warna != 'mati' else 'mati']
        for cx in (x + h * .3, x + w - h * .3):
            isi += (f'<path d="{elips(cx, y + h / 2, h * .34, h / 2 - .3)}" fill="{k[1]}" stroke="{tua}" stroke-width=".9"/>'
                    f'<path d="{elips(cx, y + h / 2, h * .17, h * .25)}" fill="none" stroke="{k[3]}" stroke-width=".7"/>'
                    f'<circle cx="{n(cx)}" cy="{n(y + h / 2)}" r=".7" fill="{k[3]}"/>')
    return defs, isi


def daun(p='f', x=0, y=0, panjang=16, sudut=-35, warna='daun', lebar=.56, tulang='#F1F6D8'):
    """daun runcing: pangkal tangkai di (x, y), ujung sejauh `panjang` ke arah `sudut` derajat (0 = kanan, -90 = atas)"""
    terang, dasar, teduh, tua = WARNA[warna]
    s = math.radians(sudut)
    ux, uy = math.cos(s), math.sin(s)
    L, W = panjang, panjang * lebar

    def t(u, v):
        return f'{n(x + ux * u - uy * v)},{n(y + uy * u + ux * v)}'
    a = f'M{t(L * .14, 0)} C{t(L * .2, -W * .72)} {t(L * .66, -W * .68)} {t(L, 0)} Z'
    b = f'M{t(L * .14, 0)} C{t(L * .2, W * .72)} {t(L * .66, W * .68)} {t(L, 0)} Z'
    utuh = (f'M{t(L * .14, 0)} C{t(L * .2, -W * .72)} {t(L * .66, -W * .68)} {t(L, 0)} '
            f'C{t(L * .66, W * .68)} {t(L * .2, W * .72)} {t(L * .14, 0)} Z')
    defs = lg(f'{p}m', [(0, terang), (1, dasar)], 1, 0, 0, 1)
    isi = (f'<path d="M{t(0, 0)} L{t(L * .2, 0)}" stroke="{tua}" stroke-width="1.3" stroke-linecap="round" fill="none"/>'
           f'<path d="{a}" fill="url(#{p}m)"/><path d="{b}" fill="{teduh}"/>'
           f'<path d="{utuh}" fill="none" stroke="{tua}" stroke-width=".8" stroke-linejoin="round"/>'
           f'<path d="M{t(L * .16, 0)} L{t(L * .86, 0)}" stroke="{tulang}" stroke-width=".8" stroke-linecap="round" fill="none" opacity=".8"/>')
    for u, v in ((.34, -1), (.52, -1), (.34, 1), (.52, 1)):
        isi += (f'<path d="M{t(L * u, 0)} L{t(L * (u + .15), v * W * .27)}" stroke="{tulang}" stroke-width=".6" '
                f'stroke-linecap="round" fill="none" opacity=".55"/>')
    return defs, isi


def lumut(cx, cy, rx=6, ry=3, seed=13):
    """gumpal lumut kecil (satu sudut saja per komponen)"""
    a = random.Random(seed)
    isi = ''
    for warna, turun, sk in (('#3F6E40', .7, 1), ('#6C9450', 0, .82), ('#A5C36C', -.9, .46)):
        for _ in range(7):
            x, y = cx + a.uniform(-rx, rx) * .8 + (-turun if turun < 0 else 0), cy + a.uniform(-ry, ry) * .5 + turun
            isi += f'<circle cx="{n(x)}" cy="{n(y)}" r="{n(a.uniform(.8, ry * .75) * sk)}" fill="{warna}"/>'
    return '', isi

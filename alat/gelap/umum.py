"""Resep bahan bersama tema "Gelap Gulita" (Jaga Malam di Rumah Tua). Cahaya LILIN dari KANAN ATAS.

Dipakai gen_a.py (awalan a-) dan gen_b.py (awalan b-).
Semua resep mengembalikan pasangan (defs, isi) berupa teks SVG. `p` = awalan id, harus unik dalam satu berkas.
Gabungkan dengan susun(), tulis dengan simpan():

    d, i = susun(bayangan('b', 4, 2, 80, 30, 6), kayu('k', 4, 2, 80, 30, 6))
    simpan('b-contoh', 88, 36, i, d, slice_='10 16 10 16')

DASAR : n, simpan, susun, stp, lg, rg, kotak, lingkar, elips, poli, kerikil, lengkung, garis, isi_, bulat,
        gradien, jepit, geser
CAHAYA: bayangan, bayangan_bulat, bayangan_bentuk (jatuh ke KIRI bawah), cahaya (kolam lilin elips bertumpuk),
        bintik, serat
BAHAN : kayu (papan tua), kuningan (pelat/bingkai), lis (garis lis kuningan kusam), paku, sekrup,
        lilin_batang, lelehan, api, segel (lilin anggur), enamel (nomor kamar), beludru, damask / ubin_damask,
        kertas (arsip tua), lubang_kunci

Hanya gradient, clipPath, dan bentuk vektor. TANPA filter/blur/pattern/teks.
Semua path memakai M/L/C/Z absolut dengan koma.

9-slice: bagian tengah DIMELARKAN. Tekstur yang boleh melar hanya garis searah (serat mendatar);
bintik, paku, simpul kayu letakkan di irisan sudut.

Gelap: panel dan isian hampir senilai dengan dasarnya, jadi setiap bentuk WAJIB berlis (LIS) atau berisi terang.
"""
import math
import random
import re
from pathlib import Path

ASET = Path(__file__).resolve().parents[2] / 'desain-tema' / 'gelap' / 'aset'

# ---------- palet (REFERENSI.md bagian 6) ----------
DINDING = '#140E0D'
DAMASK = '#1D1413'
MENU = '#1F1412'
PANEL = '#2C201D'
ISIAN = '#3D2D28'
COKELAT = '#4A362F'        # tombol kecil
LIS = '#8A6E5A'
TULANG = '#E3D5BC'         # teks isi
REDUP = '#B5A591'
MATI = '#A29383'
LILIN = '#E0A857'          # fokus / aksen / isi terpilih
TEKS_LILIN = '#1E1411'     # teks di atas kuning lilin
ANGGUR = '#5A2327'
MASALAH = '#E2968A'
SUKSES = '#AFC294'
KERTAS = '#CFBF9D'         # kertas arsip tua
TINTA = '#231A16'          # teks di atas kertas
BAYANG = '#070403'         # bayangan hangat (bukan hitam murni)

# nama bahan -> (terang, dasar, teduh, tua)
WARNA = {
    'kayu': ('#5A3E30', '#46302A', '#362420', '#1A0F0D'),
    'kayu_tua': ('#3E2A24', '#30201C', '#251815', '#120A09'),
    'kayu_sorot': ('#6E4D3B', '#584034', '#453029', '#1F120F'),
    'kuningan': ('#D9BC82', '#A8865A', '#80633F', '#3E2C18'),
    'kuningan_kusam': ('#B89B78', LIS, '#6A523F', '#2E2117'),
    'lilin': ('#F6CD84', '#E5AE5C', '#CF9444', '#7A4E1C'),
    'gading': ('#EFE2C4', '#DCCAA4', '#C2AC85', '#7D6848'),
    'anggur': ('#8A3A3E', '#6B292E', ANGGUR, '#2C0E11'),
    'enamel': ('#4C3833', '#3A2925', '#2F211E', '#150C0B'),
    'kertas': ('#DCCDAC', KERTAS, '#BBA984', '#6E5C40'),
    'mati': ('#4A3D38', '#40342F', '#382D29', '#1D1614'),
    'mati_lis': ('#8C796B', '#746256', '#5E4C41', '#1D1614'),
}


# ---------- dasar ----------
def n(v):
    """angka ringkas untuk atribut SVG"""
    s = f'{v:.2f}'.rstrip('0').rstrip('.')
    return '0' if s in ('', '-0') else s


def simpan(nama, w, h, isi, defs='', slice_=None):
    """Tulis desain-tema/gelap/aset/<nama>.svg. slice_ = 'atas kanan bawah kiri' untuk 9-slice."""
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
    """persegi dengan tiap sudut beradius lain (kiri-atas, kanan-atas, kanan-bawah, kiri-bawah)"""
    s = min(1, w / max(1e-6, sudut[0] + sudut[1]), w / max(1e-6, sudut[3] + sudut[2]))
    t = min(1, h / max(1e-6, sudut[0] + sudut[3]), h / max(1e-6, sudut[1] + sudut[2]))
    a, b, c, d = [r * min(s, t) for r in sudut]
    k = .45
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


def lengkung(x, y, w, h, naik=6, r=3):
    """persegi berpuncak lengkung (bentuk pintu / pelat nomor kamar): puncak naik setinggi `naik`"""
    return (f'M{n(x)},{n(y + naik)} C{n(x + w * .2)},{n(y - naik * .33)} {n(x + w * .8)},{n(y - naik * .33)} {n(x + w)},{n(y + naik)} '
            f'L{n(x + w)},{n(y + h - r)} C{n(x + w)},{n(y + h - r * .45)} {n(x + w - r * .45)},{n(y + h)} {n(x + w - r)},{n(y + h)} '
            f'L{n(x + r)},{n(y + h)} C{n(x + r * .45)},{n(y + h)} {n(x)},{n(y + h - r * .45)} {n(x)},{n(y + h - r)} Z')


def garis(d, warna, tebal, op=1.0, putus=None):
    """garis berujung bulat; putus = 'panjang sela' untuk putus-putus"""
    p = f' stroke-dasharray="{putus}"' if putus else ''
    return '', (f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" opacity="{n(op)}" '
                f'stroke-linecap="round" stroke-linejoin="round"{p}/>')


def isi_(d, warna, op=1.0):
    return '', f'<path d="{d}" fill="{warna}" opacity="{n(op)}"/>'


def bulat(cx, cy, r, warna, op=1.0):
    return '', f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="{warna}" opacity="{n(op)}"/>'


def gradien(i, d, stops, x1=0, y1=0, x2=0, y2=1):
    """path d diisi gradien linear"""
    return lg(i, stops, x1, y1, x2, y2), f'<path d="{d}" fill="url(#{i})"/>'


def jepit(p, d, *bagian):
    """potong isi beberapa resep di dalam path d"""
    defs, isi = susun(*bagian)
    return defs + f'<clipPath id="{p}"><path d="{d}"/></clipPath>', f'<g clip-path="url(#{p})">{isi}</g>'


def geser(bagian, dx=0, dy=0, putar=0, skala=1):
    """bungkus (defs, isi) dengan transform"""
    t = f'translate({n(dx)} {n(dy)})' + (f' rotate({n(putar)})' if putar else '') + (f' scale({n(skala)})' if skala != 1 else '')
    return bagian[0], f'<g transform="{t}">{bagian[1]}</g>'


# ---------- cahaya dan bayangan (lilin di kanan atas: bayangan ke kiri bawah) ----------
_KABUR = (1, .66, .33, 0, -.28, -.55)


def bayangan(p='b', x=0, y=0, w=10, h=10, r=6, opasitas=.5, kabur=2.4, dx=-1.2, dy=2):
    """bayangan jatuh lembut ke kiri-bawah (sisakan ruang kabur+|dx|/dy di kanvas)"""
    lapis = ''.join(f'<path d="{kotak(x + dx - e * kabur, y + dy - e * kabur, w + 2 * e * kabur, h + 2 * e * kabur, max(0, r + e * kabur))}" '
                    f'fill="{BAYANG}" opacity="{n(opasitas / 4.6)}"/>' for e in _KABUR)
    return '', lapis


def bayangan_bulat(cx, cy, r, opasitas=.5, kabur=2.0, dx=-1.2, dy=2):
    lapis = ''.join(f'<circle cx="{n(cx + dx)}" cy="{n(cy + dy)}" r="{n(r + e * kabur)}" fill="{BAYANG}" opacity="{n(opasitas / 4.6)}"/>'
                    for e in _KABUR)
    return '', lapis


def bayangan_bentuk(d, opasitas=.45, kabur=1.4, dx=-1.2, dy=2):
    """bayangan untuk path sembarang: beberapa salinan bergeser"""
    lapis = ''.join(f'<path d="{d}" transform="translate({n(dx + gx * kabur)} {n(dy + gy * kabur)})" fill="{BAYANG}" opacity="{n(opasitas / 3.2)}"/>'
                    for gx, gy in ((0, 0), (-.7, .5), (.6, .4), (-.1, -.6)))
    return '', lapis


def cahaya(cx, cy, rx, ry, kuat=.18, warna=LILIN, lapis=9):
    """kolam cahaya lilin: elips rata bertumpuk, tanpa gradasi dan blur. kuat = opasitas di pusat."""
    a = 1 - (1 - min(.95, kuat)) ** (1 / lapis)
    return '', ''.join(f'<path d="{elips(cx, cy, rx * (1 - .8 * i / lapis), ry * (1 - .8 * i / lapis))}" fill="{warna}" opacity="{n(a)}"/>'
                       for i in range(lapis))


def bintik(p='n', x=0, y=0, w=10, h=10, kerapatan=.05, seed=7, terang=.18, gelap=.35, tebal=.8):
    """bintik aus/patina; untuk bagian yang tidak dimelarkan"""
    a = random.Random(seed)
    jml = int(w * h * kerapatan)
    lapis = ''
    for warna, op in (('#F0DDB4', terang), (BAYANG, gelap)):
        d = ' '.join(f'M{n(px)},{n(py)} L{n(px + .2)},{n(py)}'
                     for px, py in ((x + a.uniform(0, w), y + a.uniform(0, h)) for _ in range(jml)))
        if d and op:
            lapis += f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" stroke-linecap="round" opacity="{n(op)}"/>'
    return '', lapis


def serat(x, y, w, h, jarak=2.8, terang=.1, gelap=.45, seed=3):
    """serat kayu mendatar sedikit bergelombang: aman dimelarkan ke samping"""
    a = random.Random(seed)
    lapis, yy = '', y + a.uniform(.8, jarak)
    while yy < y + h - .6:
        g = a.uniform(-.8, .8)
        warna, op = (BAYANG, gelap) if a.random() < .68 else ('#C99C74', terang)
        lapis += (f'<path d="M{n(x)},{n(yy)} C{n(x + w * .3)},{n(yy + g)} {n(x + w * .7)},{n(yy - g)} {n(x + w)},{n(yy + g * .2)}" '
                  f'fill="none" stroke="{warna}" stroke-width="{n(a.uniform(.5, 1.05))}" opacity="{n(op * a.uniform(.55, 1))}"/>')
        yy += a.uniform(jarak * .65, jarak * 1.35)
    return '', lapis


# ---------- bahan ----------
def kayu(p='k', x=0, y=0, w=80, h=30, r=4, warna='kayu', seed=4, tebal=2.4, tepi=None):
    """papan kayu tua dipelitur: sisi tebal di bawah, serat mendatar, bibir atas menangkap cahaya lilin.
    tepi = warna garis keliling (mis. LIS) bila papan duduk di bidang gelap."""
    terang, dasar, teduh, tua = WARNA[warna]
    bentuk = kotak(x, y, w, h - tebal, r)
    defs = lg(f'{p}m', [(0, terang), (.45, dasar), (1, teduh)], .7, 0, .3, 1) + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>'
    isi = (f'<path d="{kotak(x, y + tebal, w, h - tebal, r)}" fill="{tua}"/><path d="{bentuk}" fill="url(#{p}m)"/>'
           f'<g clip-path="url(#{p}k)">{serat(x, y, w, h - tebal, seed=seed)[1]}'
           f'<path d="{kotak(x - 1, y + 1.1, w, h - tebal, r)}" fill="none" stroke="#D9AE7E" stroke-width="1.2" opacity=".42"/></g>'
           f'<path d="{bentuk}" fill="none" stroke="{tepi or tua}" stroke-width="1" opacity="{n(1 if tepi else .9)}"/>')
    return defs, isi


def kuningan(p='g', d=None, warna='kuningan', garis_tepi=1.0, noda=()):
    """pelat/bentuk kuningan tua: kilap miring bergaris dua, tepi tua. noda = [(cx,cy,rx,ry)] bercak patina."""
    terang, dasar, teduh, tua = WARNA[warna]
    defs = lg(f'{p}m', [(0, teduh), (.3, dasar), (.55, terang), (.7, dasar), (1, teduh)], 0, .9, 1, .1) + f'<clipPath id="{p}k"><path d="{d}"/></clipPath>'
    isi = f'<path d="{d}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)">'
    for cx, cy, rx, ry in noda:
        isi += f'<path d="{elips(cx, cy, rx, ry)}" fill="{tua}" opacity=".3"/>'
    isi += f'</g><path d="{d}" fill="none" stroke="{tua}" stroke-width="{n(garis_tepi)}"/>'
    return defs, isi


def lis(d, tebal=1.2, warna=LIS, op=1.0):
    """lis kuningan kusam: garis bentuk + bayang tipis di bawahnya"""
    return '', (f'<path d="{d}" transform="translate(-.4 .9)" fill="none" stroke="{BAYANG}" stroke-width="{n(tebal)}" opacity=".6"/>'
                f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" opacity="{n(op)}" stroke-linejoin="round"/>')


def paku(cx, cy, r=2.4, warna='kuningan'):
    """paku payung kuningan berkepala cembung"""
    terang, dasar, teduh, tua = WARNA[warna]
    return '', (f'<circle cx="{n(cx - .5)}" cy="{n(cy + .9)}" r="{n(r)}" fill="{BAYANG}" opacity=".6"/>'
                f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="{dasar}" stroke="{tua}" stroke-width=".7"/>'
                f'<circle cx="{n(cx + r * .28)}" cy="{n(cy - r * .3)}" r="{n(r * .42)}" fill="{terang}"/>')


def sekrup(cx, cy, r=2.6, sudut=35, warna='kuningan'):
    """sekrup kepala belah"""
    s = math.radians(sudut)
    dx, dy = math.cos(s) * r * .72, math.sin(s) * r * .72
    d, i = paku(cx, cy, r, warna)
    return d, i + garis(poli([(cx - dx, cy - dy), (cx + dx, cy + dy)], False), WARNA[warna][3], max(.7, r * .32))[1]


def lilin_batang(p='w', x=0, y=0, w=8, h=16, warna='gading', sumbu=True):
    """batang lilin: silinder gading, bibir atas cekung berlelehan, sumbu. (x,y) = bibir kiri atas."""
    terang, dasar, teduh, tua = WARNA[warna]
    badan = (f'M{n(x)},{n(y + 1)} C{n(x + w * .2)},{n(y - .8)} {n(x + w * .8)},{n(y - .4)} {n(x + w)},{n(y + 1.4)} '
             f'L{n(x + w)},{n(y + h)} L{n(x)},{n(y + h)} Z')
    b = [gradien(f'{p}m', badan, [(0, tua), (.35, teduh), (.75, terang), (1, dasar)], 0, 0, 1, 0),
         isi_(elips(x + w / 2, y + 1.3, w * .36, 1.1), teduh),
         lelehan(f'{p}l', x + w * .08, y + 1.4, w * .5, min(h * .5, 7), warna, 5)]
    if sumbu:
        b.append(garis(f'M{n(x + w / 2)},{n(y + 1.4)} C{n(x + w / 2)},{n(y - .6)} {n(x + w / 2 + .6)},{n(y - 1.6)} {n(x + w / 2 + 1)},{n(y - 2.2)}', '#2A1A12', 1))
    return susun(*b)


def lelehan(p='l', x=0, y=0, w=10, h=8, warna='gading', seed=3):
    """lelehan lilin menggantung dari garis y: 2-3 tetes membulat"""
    terang, dasar, teduh, tua = WARNA[warna]
    a = random.Random(seed)
    jml = max(2, int(w / 4))
    lebar = w / jml
    d = f'M{n(x)},{n(y)} L{n(x + w)},{n(y)} '
    xx = x + w
    for i in range(jml):
        t = h * a.uniform(.35, 1)
        d += (f'C{n(xx - lebar * .15)},{n(y + .6)} {n(xx - lebar * .2)},{n(y + t)} {n(xx - lebar * .5)},{n(y + t)} '
              f'C{n(xx - lebar * .8)},{n(y + t)} {n(xx - lebar * .85)},{n(y + .6)} {n(xx - lebar)},{n(y + 1.2)} ')
        xx -= lebar
    return gradien(p, d + 'Z', [(0, terang), (1, dasar)])


def api(p='a', cx=0, cy=0, t=10):
    """nyala lilin dua lapis; (cx,cy) = pangkal api (ujung sumbu), t = tinggi"""
    def bentuk(k, naik=0):
        h, w = t * k, t * .36 * k
        y = cy - naik
        return (f'M{n(cx)},{n(y)} C{n(cx - w * 1.3)},{n(y - h * .02)} {n(cx - w * .9)},{n(y - h * .45)} {n(cx + w * .15)},{n(y - h)} '
                f'C{n(cx + w * .2)},{n(y - h * .62)} {n(cx + w * 1.25)},{n(y - h * .4)} {n(cx + w)},{n(y - h * .2)} '
                f'C{n(cx + w * .8)},{n(y - h * .03)} {n(cx + w * .3)},{n(y)} {n(cx)},{n(y)} Z')
    return susun(gradien(p, bentuk(1), [(0, '#C8702A'), (.55, '#F0AC4A'), (1, '#F7C770')]),
                 isi_(bentuk(.55, t * .06), '#FBE9BC'))


def segel(p='s', cx=15, cy=15, r=11, seed=4, warna='anggur', cincin=True):
    """segel lilin anggur: tepi meluber tak rata, cekungan cap di tengah, kilap kanan atas"""
    terang, dasar, teduh, tua = WARNA[warna]
    a = random.Random(seed)
    N = 11
    rad = [r * a.uniform(.9, 1.08) for _ in range(N)]
    titik = [(cx + math.cos(2 * math.pi * i / N) * rad[i], cy + math.sin(2 * math.pi * i / N) * rad[i]) for i in range(N)]
    d = f'M{n(titik[0][0])},{n(titik[0][1])} '
    for i in range(N):
        p0, p1, p2, p3 = titik[i - 1], titik[i], titik[(i + 1) % N], titik[(i + 2) % N]
        d += (f'C{n(p1[0] + (p2[0] - p0[0]) / 5)},{n(p1[1] + (p2[1] - p0[1]) / 5)} '
              f'{n(p2[0] - (p3[0] - p1[0]) / 5)},{n(p2[1] - (p3[1] - p1[1]) / 5)} {n(p2[0])},{n(p2[1])} ')
    d += 'Z'
    b = [bayangan_bentuk(d, .6, .9, -.8, 1.3),
         gradien(f'{p}m', d, [(0, terang), (.5, dasar), (1, teduh)], .85, 0, .15, 1),
         garis(d, tua, .8)]
    if cincin:
        b += [bulat(cx, cy, r * .66, teduh),
              garis(f'M{n(cx - r * .62)},{n(cy + r * .1)} C{n(cx - r * .6)},{n(cy - r * .9)} {n(cx + r * .5)},{n(cy - r * .9)} {n(cx + r * .62)},{n(cy - r * .1)}', tua, 1, .9),
              garis(f'M{n(cx - r * .55)},{n(cy + r * .34)} C{n(cx - r * .3)},{n(cy + r * .8)} {n(cx + r * .4)},{n(cy + r * .75)} {n(cx + r * .6)},{n(cy + r * .25)}', '#C9777A', .9, .7)]
    b.append(garis(f'M{n(cx + r * .28)},{n(cy - r * .8)} C{n(cx + r * .55)},{n(cy - r * .72)} {n(cx + r * .74)},{n(cy - r * .5)} {n(cx + r * .8)},{n(cy - r * .28)}',
                   '#E2A3A0', 1.2, .8))
    return susun(*b)


def enamel(p='e', d=None, warna='enamel', tepi='kuningan_kusam', tebal=1.6):
    """pelat enamel berbingkai kuningan (nomor kamar): kaca mengilap tipis di bahu kanan atas"""
    terang, dasar, teduh, tua = WARNA[warna]
    defs = lg(f'{p}m', [(0, terang), (.5, dasar), (1, teduh)], .7, 0, .3, 1)
    isi = (f'<path d="{d}" fill="url(#{p}m)" stroke="{tua}" stroke-width="{n(tebal + 1.4)}"/>'
           f'<path d="{d}" fill="url(#{p}m)" stroke="{WARNA[tepi][1]}" stroke-width="{n(tebal)}" stroke-linejoin="round"/>')
    return defs, isi


def beludru(p='v', d=None, warna='anggur'):
    """beludru anggur: gelap di tengah, cahaya serong lembut (bulu rebah), jahitan tidak disertakan"""
    terang, dasar, teduh, tua = WARNA[warna]
    return (lg(f'{p}m', [(0, tua), (.4, teduh), (.72, terang), (1, teduh)], 0, 1, 1, 0),
            f'<path d="{d}" fill="url(#{p}m)"/><path d="{d}" fill="none" stroke="{tua}" stroke-width="1"/>')


def damask(cx, cy, t=20, warna=DAMASK, op=1.0):
    """satu motif damask simetris setinggi t"""
    k = t / 20

    def q(x, y, s):
        return f'{n(cx + s * x * k)},{n(cy + y * k)}'
    b = [isi_(f'M{q(0, -10, 1)} C{q(2.4, -7, 1)} {q(2.4, -4, 1)} {q(0, -2, 1)} C{q(2.4, -4, -1)} {q(2.4, -7, -1)} {q(0, -10, -1)} Z', warna, op),
         isi_(f'M{q(0, -1, 1)} C{q(3, 2, 1)} {q(2, 6, 1)} {q(0, 10, 1)} C{q(2, 6, -1)} {q(3, 2, -1)} {q(0, -1, -1)} Z', warna, op)]
    for s in (1, -1):
        b.append(isi_(f'M{q(.8, -1.2, s)} C{q(4, -6, s)} {q(10, -5, s)} {q(8.6, -.6, s)} C{q(8, 2, s)} {q(5, 1.6, s)} {q(5.6, -.4, s)} '
                      f'C{q(7.4, -2.6, s)} {q(3.6, -3.6, s)} {q(2.2, .4, s)} Z', warna, op))
        b.append(isi_(f'M{q(1.6, 2.6, s)} C{q(5, 1.6, s)} {q(8, 4.6, s)} {q(6.4, 7, s)} C{q(5.6, 4.6, s)} {q(3.6, 4, s)} {q(2, 5, s)} Z', warna, op))
    return susun(*b)


def ubin_damask(w=48, h=64, warna=DAMASK, op=1.0):
    """ubin damask yang menyambung (background-repeat)"""
    t = min(w, h) * .52
    b = [damask(w / 2, h / 2, t, warna, op)]
    for x in (0, w):
        for y in (0, h):
            b.append(damask(x, y, t, warna, op))
    return susun(*b)


def kertas(p='q', x=0, y=0, w=80, h=40, r=2, warna='kertas', seed=2, noda=True):
    """kertas arsip tua: krem redup, tepi menguning; noda hanya di dekat sudut"""
    terang, dasar, teduh, tua = WARNA[warna]
    bentuk = kotak(x, y, w, h, r)
    defs = lg(f'{p}m', [(0, terang), (.5, dasar), (1, teduh)], .75, 0, .25, 1) + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>'
    isi = f'<path d="{bentuk}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)">'
    if noda:
        a = random.Random(seed)
        for cx, cy in ((x + 3, y + h - 3), (x + w - 2, y + 4)):
            isi += f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(a.uniform(3, 5))}" fill="{tua}" opacity=".14"/>'
            isi += bintik(p, cx - 5, cy - 5, 10, 10, .08, seed, 0, .3, .9)[1]
    isi += f'<path d="{bentuk}" fill="none" stroke="{tua}" stroke-width="2.4" opacity=".22"/></g>'
    isi += f'<path d="{bentuk}" fill="none" stroke="{tua}" stroke-width=".8" opacity=".85"/>'
    return defs, isi


def lubang_kunci(cx, cy, t=10, warna='#0D0807'):
    """bentuk lubang kunci (lingkaran + rok melebar); (cx,cy) = pusat lingkaran, t = tinggi total"""
    r = t * .27
    k = r * .5523
    d = (f'M{n(cx - r * .48)},{n(cy + r * .88)} C{n(cx - r * .8)},{n(cy + r * .7)} {n(cx - r)},{n(cy + k * .7)} {n(cx - r)},{n(cy)} '
         f'C{n(cx - r)},{n(cy - k)} {n(cx - k)},{n(cy - r)} {n(cx)},{n(cy - r)} C{n(cx + k)},{n(cy - r)} {n(cx + r)},{n(cy - k)} {n(cx + r)},{n(cy)} '
         f'C{n(cx + r)},{n(cy + k * .7)} {n(cx + r * .8)},{n(cy + r * .7)} {n(cx + r * .48)},{n(cy + r * .88)} '
         f'L{n(cx + r * .9)},{n(cy + t - r)} L{n(cx - r * .9)},{n(cy + t - r)} Z')
    return isi_(d, warna)

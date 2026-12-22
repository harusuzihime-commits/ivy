"""Resep bahan bersama tema "Dasar Laut" (Jendela Palung). Cahaya dari KANAN ATAS.

Dipakai gen_a.py (awalan a-) dan gen_b.py (awalan b-).
Semua resep mengembalikan pasangan (defs, isi) berupa teks SVG. `p` = awalan id, harus unik dalam satu berkas.
Gabungkan dengan susun(), tulis dengan simpan():

    bentuk = kotak(4, 4, 80, 40, 12)
    d, i = susun(bayangan('s', bentuk), kaca_laut('k', bentuk, (4, 4, 80, 40)))
    simpan('b-panel', 88, 50, i, d, slice_='18 18 20 18')

Bentuk bebas: resep bahan menerima path `d` + bbox (x, y, w, h). Path dibuat dengan kotak(), elips(), halus(), kerikil().
Hanya gradient, clipPath, dan bentuk vektor. TIDAK ADA filter/blur/mask/teks: bayangan dan pendar = lapisan bertumpuk
dan gradient radial. Semua path M/L/C/Z absolut dengan koma. Tanda tangan fungsi tidak akan diubah.

Aturan pendar: di atas alas pucat (kaca laut) pendar harus duduk di alas gelap (AIR atau TINTA), kalau tidak hilang.
"""
import math
import random
import re
from pathlib import Path

ASET = Path(__file__).resolve().parents[2] / 'desain-tema' / 'laut' / 'aset'

# ---------- palet ----------
PALUNG = '#071A2E'
AIR = '#0F4C6B'
KACA = '#E6F4F1'
TINTA = '#0B2233'
PENDAR = '#59E3D0'
KARANG = '#FF8A6B'
REDUP = '#466071'
KUNINGAN = '#B39256'
BAYANG = '#04172B'

# nada kaca -> (terang, dasar, teduh, cahaya kumpul di tepi kiri bawah, garis tepi)
NADA = {
    'pucat': ('#FFFFFF', '#E6F4F1', '#C4E0DD', '#F4FFFD', '#6F9AA4'),
    'hijau': ('#EFFFF9', '#BFEADC', '#8FD0C2', '#DCFFF2', '#3F8A86'),
    'karang': ('#FFE3D6', '#FFB29A', '#FF8A6B', '#FFD3C2', '#B4533F'),
    'air': ('#2C7C93', '#0F4C6B', '#0A3450', '#3FB7B4', '#072A40'),
    'pendar': ('#D9FFF8', '#7FEBDA', '#3CC3B6', '#C4FFF4', '#1C7E7B'),
    'basal': ('#2A4256', '#152B40', '#0B1C2E', '#2F5A6B', '#030C17'),
    'mati': ('#E3E9E9', '#CCD6D8', '#B3C0C4', '#DCE4E5', '#8A9AA1'),
}


# ---------- dasar ----------
def n(v):
    """angka ringkas untuk atribut SVG"""
    s = f'{v:.2f}'.rstrip('0').rstrip('.')
    return '0' if s in ('', '-0') else s


def simpan(nama, w, h, isi, defs='', slice_=None, regang=False):
    """Tulis desain-tema/laut/aset/<nama>.svg. slice_ = 'atas kanan bawah kiri' untuk 9-slice.
    regang=True: gambar ikut melar penuh (dipakai dengan background-size:100% 100%)."""
    s = f' data-slice="{slice_}"' if slice_ else ''
    if regang:
        s += ' preserveAspectRatio="none"'
    out = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{n(w)}" height="{n(h)}" viewBox="0 0 {n(w)} {n(h)}"{s}>'
           + (f'<defs>{defs}</defs>' if defs else '') + isi + '</svg>\n')
    for terlarang in ('feTurbulence', '<filter', 'feGaussianBlur', '<mask', '<text', '<style', '<image', 'foreignObject'):
        assert terlarang not in out, f'{nama}: {terlarang} dilarang di tema Laut'
    for d in re.findall(r'\sd="([^"]*)"', out):
        assert re.fullmatch(r'[MLCZ0-9 ,.\-]*', d), f'{nama}: path harus M/L/C/Z absolut: {d[:60]}'
    ids = re.findall(r'\sid="([^"]+)"', out)
    assert len(ids) == len(set(ids)), f'{nama}: id ganda {sorted(i for i in set(ids) if ids.count(i) > 1)}'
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


def isi_(d, warna, op=1.0):
    return '', f'<path d="{d}" fill="{warna}" opacity="{n(op)}"/>'


def garis(d, warna, tebal, op=1.0):
    return '', (f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" opacity="{n(op)}" '
                f'stroke-linecap="round" stroke-linejoin="round"/>')


# ---------- bentuk ----------
def kotak(x, y, w, h, r=0):
    """persegi sudut bulat; r angka atau (kiri-atas, kanan-atas, kanan-bawah, kiri-bawah)"""
    rr = [r] * 4 if isinstance(r, (int, float)) else list(r)
    a, b, c, d = (max(0, min(v, w / 2, h / 2)) for v in rr)
    k = .4477
    return (f'M{n(x + a)},{n(y)} L{n(x + w - b)},{n(y)} C{n(x + w - b * k)},{n(y)} {n(x + w)},{n(y + b * k)} {n(x + w)},{n(y + b)} '
            f'L{n(x + w)},{n(y + h - c)} C{n(x + w)},{n(y + h - c * k)} {n(x + w - c * k)},{n(y + h)} {n(x + w - c)},{n(y + h)} '
            f'L{n(x + d)},{n(y + h)} C{n(x + d * k)},{n(y + h)} {n(x)},{n(y + h - d * k)} {n(x)},{n(y + h - d)} '
            f'L{n(x)},{n(y + a)} C{n(x)},{n(y + a * k)} {n(x + a * k)},{n(y)} {n(x + a)},{n(y)} Z')


def elips(cx, cy, rx, ry=None):
    ry = rx if ry is None else ry
    a, b = rx * .5523, ry * .5523
    return (f'M{n(cx + rx)},{n(cy)} C{n(cx + rx)},{n(cy + b)} {n(cx + a)},{n(cy + ry)} {n(cx)},{n(cy + ry)} '
            f'C{n(cx - a)},{n(cy + ry)} {n(cx - rx)},{n(cy + b)} {n(cx - rx)},{n(cy)} '
            f'C{n(cx - rx)},{n(cy - b)} {n(cx - a)},{n(cy - ry)} {n(cx)},{n(cy - ry)} '
            f'C{n(cx + a)},{n(cy - ry)} {n(cx + rx)},{n(cy - b)} {n(cx + rx)},{n(cy)} Z')


def halus(titik, tutup=True, tegang=1.0):
    """kurva halus (Catmull-Rom) melewati daftar titik (x,y)"""
    m = len(titik)
    if tutup:
        ambil = lambda i: titik[i % m]
    else:
        ambil = lambda i: titik[max(0, min(m - 1, i))]
    d = f'M{n(titik[0][0])},{n(titik[0][1])}'
    for i in range(m if tutup else m - 1):
        p0, p1, p2, p3 = ambil(i - 1), ambil(i), ambil(i + 1), ambil(i + 2)
        c1 = (p1[0] + (p2[0] - p0[0]) * tegang / 6, p1[1] + (p2[1] - p0[1]) * tegang / 6)
        c2 = (p2[0] - (p3[0] - p1[0]) * tegang / 6, p2[1] - (p3[1] - p1[1]) * tegang / 6)
        d += f' C{n(c1[0])},{n(c1[1])} {n(c2[0])},{n(c2[1])} {n(p2[0])},{n(p2[1])}'
    return d + (' Z' if tutup else '')


def kerikil(x, y, w, h):
    """siluet kerikil kaca laut: empat sudut tidak sama (aman untuk 9-slice bila irisan >= h/2)"""
    return kotak(x, y, w, h, (h * .42, h * .5, h * .38, h * .48))


# ---------- bayangan dan cahaya ----------
def bayangan(p, d, dx=-1.2, dy=2.6, kabur=3.0, opasitas=.32, warna=BAYANG):
    """bayangan jatuh lembut ke kiri bawah (cahaya kanan atas) untuk bentuk apa pun; sisakan ruang di kanvas"""
    lapis = ''
    for e, o in ((kabur * 2, .14), (kabur * 1.3, .2), (kabur * .65, .28), (0, .46)):
        garis_luar = f' stroke="{warna}" stroke-width="{n(e)}" stroke-linejoin="round"' if e else ''
        lapis += f'<g opacity="{n(opasitas * o * 1.25)}"><path d="{d}" fill="{warna}"{garis_luar} transform="translate({n(dx)},{n(dy)})"/></g>'
    return '', lapis


def pendar(p, cx, cy, rx, ry=None, warna=PENDAR, kuat=.8):
    """halo pendar (gradient radial). Pakai hanya di atas alas gelap."""
    ry = rx if ry is None else ry
    return (rg(f'{p}o', [(0, warna, kuat), (.4, warna, kuat * .55), (.72, warna, kuat * .16), (1, warna, 0)], .5, .5, .5),
            f'<ellipse cx="{n(cx)}" cy="{n(cy)}" rx="{n(rx)}" ry="{n(ry)}" fill="url(#{p}o)"/>')


def butiran(p, d, bbox, kerapatan=.07, seed=7, terang=.5, gelap=.09, tebal=.8):
    """bintik buram kaca laut: titik vektor terang dan gelap, dipotong bentuk d"""
    x, y, w, h = bbox
    a = random.Random(seed)
    jml = int(w * h * kerapatan)
    lapis = ''
    for warna, op in (('#FFFFFF', terang), ('#16485C', gelap)):
        titik = ' '.join(f'M{n(px)},{n(py)} L{n(px + .12)},{n(py)}'
                         for px, py in ((x + a.uniform(0, w), y + a.uniform(0, h)) for _ in range(jml)))
        if titik and op:
            lapis += f'<path d="{titik}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" stroke-linecap="round" opacity="{n(op)}"/>'
    return f'<clipPath id="{p}c"><path d="{d}"/></clipPath>', f'<g clip-path="url(#{p}c)">{lapis}</g>'


# ---------- bahan ----------
def kaca_laut(p, d, bbox, nada='pucat', butir=.06, seed=11, tebal=1.0, kilap=1.0, tepi=.75):
    """kaca laut buram bervolume: gradasi dari kanan atas, cahaya berkumpul di tepi kiri bawah (tebal kaca),
    bibir berkilap di kanan atas, garis tepi halus. tebal = skala lebar bibir; kilap/tepi 0..1."""
    x, y, w, h = bbox
    terang, dasar, teduh, kumpul, pinggir = NADA[nada]
    t = min(w, h)
    defs = (lg(f'{p}m', [(0, terang), (.42, dasar), (1, teduh)], 1, 0, .55, 1)
            + f'<clipPath id="{p}k"><path d="{d}"/></clipPath>'
            + lg(f'{p}r', [(0, '#FFFFFF', 1), (.34, '#FFFFFF', .5), (.66, '#FFFFFF', 0)], x + w, y, x + w - t * 1.2, y + t * 1.2, True)
            + lg(f'{p}u', [(0, kumpul, .95), (.55, kumpul, .35), (1, kumpul, 0)], x, y + h, x + t * 1.3, y + h - t * 1.1, True)
            + lg(f'{p}v', [(.5, pinggir, 0), (1, pinggir, .42)], .6, 0, .4, 1))
    isi = f'<path d="{d}" fill="url(#{p}m)"/><path d="{d}" fill="url(#{p}v)"/>'
    if butir:
        d2, i2 = butiran(f'{p}n', d, bbox, butir, seed)
        defs += d2
        isi += i2
    lebar = max(2.4, min(6.5, t * .16)) * tebal
    isi += (f'<g clip-path="url(#{p}k)" fill="none" stroke-linejoin="round">'
            f'<path d="{d}" stroke="url(#{p}u)" stroke-width="{n(lebar * 1.7)}"/>'
            f'<path d="{d}" stroke="url(#{p}u)" stroke-width="{n(lebar * .8)}" opacity=".7"/>'
            f'<path d="{d}" stroke="url(#{p}r)" stroke-width="{n(lebar)}" opacity="{n(.55 * kilap)}"/>'
            f'<path d="{d}" stroke="url(#{p}r)" stroke-width="{n(lebar * .5)}" opacity="{n(kilap)}"/>'
            f'</g>')
    if tepi:
        isi += f'<path d="{d}" fill="none" stroke="{pinggir}" stroke-width=".8" opacity="{n(tepi)}"/>'
    return defs, isi


def kilau(p, cx, cy, rx, ry, sudut=-28, op=.95):
    """bintik pantulan cahaya (elips putih lembut bertepi pudar)"""
    return (rg(f'{p}h', [(0, '#FFFFFF', 1), (.55, '#FFFFFF', .85), (1, '#FFFFFF', 0)], .5, .5, .5),
            f'<ellipse cx="{n(cx)}" cy="{n(cy)}" rx="{n(rx)}" ry="{n(ry)}" fill="url(#{p}h)" opacity="{n(op)}" '
            f'transform="rotate({n(sudut)} {n(cx)} {n(cy)})"/>')


def kaca_tiup(p, d, bbox, warna=PENDAR, isi=.2, tepi=.9):
    """kaca tiup bening (penghuni, gelembung bebas): badan tembus, tepi menyala, sabit pantulan kanan atas"""
    x, y, w, h = bbox
    t = min(w, h)
    defs = (rg(f'{p}b', [(0, warna, isi * .2), (.6, warna, isi * .6), (.9, warna, isi * 1.8), (1, '#FFFFFF', isi * 2)], .5, .5, .55)
            + lg(f'{p}t', [(0, '#FFFFFF', 1), (.45, warna, .75), (.75, warna, .28), (1, warna, .7)], 1, 0, 0, 1)
            + f'<clipPath id="{p}k"><path d="{d}"/></clipPath>')
    badan = (f'<path d="{d}" fill="url(#{p}b)"/>'
             f'<g clip-path="url(#{p}k)" fill="none"><path d="{d}" stroke="url(#{p}t)" stroke-width="{n(max(1.6, t * .09))}" opacity="{n(tepi)}"/></g>')
    h1 = kilau(f'{p}a', x + w * .68, y + h * .24, w * .14, h * .085, 32, .95)
    h2 = kilau(f'{p}z', x + w * .3, y + h * .77, w * .07, h * .045, 32, .55)
    return defs + h1[0] + h2[0], badan + h1[1] + h2[1]


def gelembung(p, cx, cy, r, warna=PENDAR, isi=.2):
    """gelembung bulat kecil"""
    return kaca_tiup(p, elips(cx, cy, r), (cx - r, cy - r, 2 * r, 2 * r), warna, isi)


def mutiara(p, cx, cy, r, mati=False):
    """mutiara: bola krem berona merah muda dan pendar, sorot kanan atas, bayangan kecil"""
    if mati:
        stops = [(0, '#F4F6F6'), (.5, '#C9D2D5'), (1, '#8E9DA3')]
    else:
        stops = [(0, '#FFFFFF'), (.34, '#FBF1EA'), (.68, '#E7D3DC'), (1, '#9FA9C2')]
    defs = (rg(f'{p}m', stops, .62, .34, .72)
            + lg(f'{p}e', [(.55, PENDAR, 0), (1, PENDAR, 0 if mati else .85)], .8, .1, .2, 1))
    isi = (f'<ellipse cx="{n(cx - r * .18)}" cy="{n(cy + r * .34)}" rx="{n(r * 1.02)}" ry="{n(r * .86)}" fill="{BAYANG}" opacity=".26"/>'
           f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="url(#{p}m)"/>'
           f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r - r * .09)}" fill="none" stroke="url(#{p}e)" stroke-width="{n(r * .16)}"/>')
    h1 = kilau(f'{p}a', cx + r * .34, cy - r * .38, r * .34, r * .25, 35, 1)
    return defs + h1[0], isi + h1[1]


def kerang(p, cx, bawah, w, h, nada=('#FFFDF9', '#F6E8E4', '#D9C3D2'), rusuk=7, gerigi=True, garis_tepi='#8E7896'):
    """kerang kipas (scallop) menghadap depan: engsel di (cx, bawah), lebar w, tinggi h, bibir bergelombang di atas.
    Mengembalikan (defs, isi). Siluetnya saja: path_kerang()."""
    d = path_kerang(cx, bawah, w, h, rusuk if gerigi else 1)
    x, y = cx - w / 2, bawah - h
    terang, dasar, teduh = nada
    defs = (lg(f'{p}m', [(0, terang), (.45, dasar), (1, teduh)], 1, 0, .25, 1)
            + f'<clipPath id="{p}k"><path d="{d}"/></clipPath>'
            + lg(f'{p}r', [(0, '#FFFFFF', 1), (.55, '#FFFFFF', .35), (1, '#FFFFFF', 0)], x + w, y, x + w * .25, bawah, True)
            + rg(f'{p}i', [(0, PENDAR, .3), (1, PENDAR, 0)], .12, .62, .5)
            + rg(f'{p}j', [(0, KARANG, .28), (1, KARANG, 0)], .82, .7, .45))
    isi = f'<path d="{d}" fill="url(#{p}m)"/><path d="{d}" fill="url(#{p}i)"/><path d="{d}" fill="url(#{p}j)"/>'
    hx, hy = cx, bawah + h * .12
    alur = ''
    for k in range(1, rusuk):
        u = k / rusuk
        sudut = math.pi * (1 - u)
        ex, ey = cx + math.cos(sudut) * w * .5, bawah - h * .3 - math.sin(sudut) * h * .72
        tx, ty = hx + (ex - hx) * .5, hy + (ey - hy) * .68
        lengkung = f'M{n(hx)},{n(hy)} C{n(hx + (tx - hx) * .5)},{n(hy + (ty - hy) * .7)} {n(tx)},{n(ty)} {n(ex)},{n(ey)}'
        alur += (f'<path d="{lengkung}" stroke="{garis_tepi}" stroke-width="1.5" opacity=".2"/>'
                 f'<path d="{lengkung}" stroke="#FFFFFF" stroke-width="1.5" opacity=".8" transform="translate(1.5,0)"/>')
    isi += (f'<g clip-path="url(#{p}k)" fill="none" stroke-linecap="round">{alur}'
            f'<path d="{d}" stroke="url(#{p}r)" stroke-width="4"/>'
            f'<path d="{d}" stroke="{garis_tepi}" stroke-width="3.2" opacity=".22" transform="translate({n(1.4)},{n(-1.8)})"/></g>'
            f'<path d="{d}" fill="none" stroke="{garis_tepi}" stroke-width=".9" stroke-linejoin="round"/>')
    return defs, isi


def path_kerang(cx, bawah, w, h, rusuk=7):
    """siluet kerang kipas"""
    x0, x1 = cx - w / 2, cx + w / 2
    bahu = bawah - h * .34
    titik = []
    for k in range(rusuk + 1):
        sudut = math.pi * (1 - k / rusuk)
        titik.append((cx + math.cos(sudut) * w * .5, bahu - math.sin(sudut) * (h * .66 - 1.6)))
    d = (f'M{n(cx - w * .16)},{n(bawah)} C{n(cx - w * .3)},{n(bawah - h * .02)} {n(x0)},{n(bawah - h * .14)} {n(x0)},{n(bahu)}')
    for k in range(rusuk):
        (ax, ay), (bx, by) = titik[k], titik[k + 1]
        if rusuk > 1:
            mx, my = (ax + bx) / 2, (ay + by) / 2
            ux, uy = mx - cx, (my - bawah) * (w / h) * .55
            pj = math.hypot(ux, uy) or 1
            ox, oy = ux / pj * min(3.2, h * .09), uy / pj * min(3.2, h * .09)
            d += f' C{n(ax + ox)},{n(ay + oy)} {n(bx + ox)},{n(by + oy)} {n(bx)},{n(by)}'
        else:
            d += f' C{n(x0)},{n(bawah - h * 1.2)} {n(x1)},{n(bawah - h * 1.2)} {n(x1)},{n(bahu)}'
    d += (f' C{n(x1)},{n(bawah - h * .14)} {n(cx + w * .3)},{n(bawah - h * .02)} {n(cx + w * .16)},{n(bawah)} Z')
    return d


def kuningan(p, cx, cy, r, mati=False):
    """bola kuningan kusam berpatina"""
    stops = ([(0, '#D5DADA'), (.55, '#98A2A4'), (1, '#5C676B')] if mati else
             [(0, '#FFF0C9'), (.28, '#D9BC7E'), (.62, KUNINGAN), (1, '#5A4526')])
    defs = (rg(f'{p}m', stops, .66, .3, .78)
            + lg(f'{p}p', [(.55, PENDAR, 0), (1, PENDAR, 0 if mati else .55)], .8, .1, .2, 1))
    isi = (f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="url(#{p}m)"/>'
           f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r - .9)}" fill="none" stroke="url(#{p}p)" stroke-width="1.3"/>'
           f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="none" stroke="#3B2C17" stroke-width=".7" opacity=".7"/>')
    h1 = kilau(f'{p}a', cx + r * .36, cy - r * .4, r * .32, r * .22, 35, .9)
    return defs + h1[0], isi + h1[1]


def cincin_fokus(p, d):
    """cincin fokus keyboard untuk bentuk d: tinta di luar, pendar di dalamnya (terbaca di pucat maupun gelap).
    Sisakan 3 px di sekeliling d."""
    return '', (f'<path d="{d}" fill="none" stroke="{TINTA}" stroke-width="4.6" stroke-linejoin="round"/>'
                f'<path d="{d}" fill="none" stroke="{PENDAR}" stroke-width="2" stroke-linejoin="round"/>')

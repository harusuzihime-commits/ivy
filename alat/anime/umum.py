"""Resep bersama tema "Anime" (id anime), turunan resep tema stiker tanpa tepi putih. Dipakai gen_a.py (awalan a-) dan gen_b.py (awalan b-).

STIKER = bayangan lembut transparan -> tepi putih tebal -> garis tinta -> isi warna permen. Tanpa filter/gradasi.
Semua resep mengembalikan teks SVG (bukan pasangan); gabungkan dengan + (urutan = urutan gambar), lalu:

    isi = stiker(lingkar(20, 20, 12), KUNING, **KECIL) + kilau(16, 15, 3) + wajah(20, 21, 1)
    simpan('b-contoh', 40, 40, isi, slice_='10 16 10 16')

stiker(d, warna, putih=, garis=, turun=, bayang=True)
  d      : satu path, atau daftar path / (path, warna) -> digabung jadi SATU stiker (satu tepi putih, satu garis luar)
  ukuran : **KECIL (kontrol 16-44 px), **SEDANG (ikon 48-80 px), **BESAR (maskot: anjing, awan)
  Kanvas harus menyisakan pinggir >= pinggir(ukuran) di sekeliling path (bayangan turun ke bawah).
Lapisan terpisah bila perlu: bayang(d,...), tepi_putih(d,...), tinta_isi(d,warna,...).

DASAR : n, simpan, kotak, lingkar, elips, poli, bintang, garis, isi, jalur
BENDA : stiker, bayang, tepi_putih, tinta_isi, wajah, kilau, kontras
Semua path memakai M/L/C/Z absolut dengan koma.
"""
import math
import re
from pathlib import Path

ASET = Path(__file__).resolve().parents[2] / 'desain-tema' / 'anime' / 'aset'

# ---------- palet: jaket kulit hitam berlapis merah, gesper emas, rambut merah muda, bola voli ----------
TINTA = '#1D1B29'
REDUP = '#565468'
KULIT = '#2B2C3A'          # kulit hitam kebiruan
KULIT_T = '#474A5F'        # sisi terang kulit
KULIT_G = '#1A1A25'        # sisi gelap kulit
MERAH = '#B51F45'          # lapisan dalam jaket
MERAH_G = '#8A1433'
ROSA = '#F792AE'
ROSA_M = '#FFDCE6'
EMAS = '#EDB74A'
EMAS_G = '#B57C22'
BIRU = '#2C5FC4'
LANGIT = '#5AA5EE'
TOSKA = '#2BB5B8'
PASIR = '#F2E1C6'
PUTIH = '#FFFFFF'
KERTAS = '#FFFCFA'
SUSU = '#F4EFF2'
ABU = '#DAD8E0'
ABU_GARIS = '#9B99AA'
PIPI = ROSA

# ---------- ukuran stiker: tepi putih, garis tinta, turun bayangan ----------
KECIL = dict(putih=2.2, garis=1.5, turun=1.4)
SEDANG = dict(putih=3.5, garis=2.2, turun=2.2)
BESAR = dict(putih=5.0, garis=3.0, turun=3.2)


def pinggir(u):
    """ruang minimal di sekeliling path untuk ukuran u"""
    return u['putih'] + u['garis'] / 2 + u['turun'] + 1.5


# ---------- dasar ----------
def n(v):
    """angka ringkas untuk atribut SVG"""
    s = f'{v:.2f}'.rstrip('0').rstrip('.')
    return '0' if s in ('', '-0') else s


def simpan(nama, w, h, isi_, defs='', slice_=None, folder=None):
    """Tulis desain-tema/anime/aset/<nama>.svg. slice_ = 'atas kanan bawah kiri' untuk 9-slice."""
    s = f' data-slice="{slice_}"' if slice_ else ''
    out = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{n(w)}" height="{n(h)}" viewBox="0 0 {n(w)} {n(h)}"{s}>'
           + (f'<defs>{defs}</defs>' if defs else '') + isi_ + '</svg>\n')
    for terlarang in ('feTurbulence', '<filter', '<pattern', '<mask', '<text', '<style', '<image', 'foreignObject', 'Gradient', 'clipPath'):
        assert terlarang not in out, f'{nama}: {terlarang} dilarang'
    for d in re.findall(r'\sd="([^"]*)"', out):
        assert re.fullmatch(r'[MLCZ0-9 ,.\-]*', d), f'{nama}: path harus M/L/C/Z absolut: {d[:60]}'
    f = Path(folder) if folder else ASET
    f.mkdir(parents=True, exist_ok=True)
    (f / f'{nama}.svg').write_text(out, encoding='utf-8', newline='\n')


def kotak(x, y, w, h, r=0):
    """path persegi sudut bulat"""
    r = max(0, min(r, w / 2, h / 2))
    a, b, c, d = n(x), n(y), n(x + w), n(y + h)
    if r == 0:
        return f'M{a},{b} L{c},{b} L{c},{d} L{a},{d} Z'
    k = r * .4477
    return (f'M{n(x + r)},{b} L{n(x + w - r)},{b} C{n(x + w - k)},{b} {c},{n(y + k)} {c},{n(y + r)} '
            f'L{c},{n(y + h - r)} C{c},{n(y + h - k)} {n(x + w - k)},{d} {n(x + w - r)},{d} '
            f'L{n(x + r)},{d} C{n(x + k)},{d} {a},{n(y + h - k)} {a},{n(y + h - r)} '
            f'L{a},{n(y + r)} C{a},{n(y + k)} {n(x + k)},{b} {n(x + r)},{b} Z')


def elips(cx, cy, rx, ry):
    k, l = rx * .5523, ry * .5523
    return (f'M{n(cx)},{n(cy - ry)} C{n(cx + k)},{n(cy - ry)} {n(cx + rx)},{n(cy - l)} {n(cx + rx)},{n(cy)} '
            f'C{n(cx + rx)},{n(cy + l)} {n(cx + k)},{n(cy + ry)} {n(cx)},{n(cy + ry)} '
            f'C{n(cx - k)},{n(cy + ry)} {n(cx - rx)},{n(cy + l)} {n(cx - rx)},{n(cy)} '
            f'C{n(cx - rx)},{n(cy - l)} {n(cx - k)},{n(cy - ry)} {n(cx)},{n(cy - ry)} Z')


def lingkar(cx, cy, r):
    return elips(cx, cy, r, r)


def poli(titik, tutup=True):
    """path garis lurus dari [(x, y), ...]"""
    d = 'M' + ' L'.join(f'{n(x)},{n(y)}' for x, y in titik)
    return d + (' Z' if tutup else '')


def bintang(cx, cy, r, dalam=.52, lima=5, putar=0.0, lunak=.22):
    """bintang gembul bersudut tumpul (ujung dan lembah dibulatkan)"""
    p = []
    for i in range(lima * 2):
        a = math.radians(-90 + putar + i * 180 / lima)
        q = r if i % 2 == 0 else r * dalam
        p.append((cx + q * math.cos(a), cy + q * math.sin(a)))
    m = len(p)
    antar = lambda a, b, t: (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
    d = ''
    for i in range(m):
        s, t, u = p[i - 1], p[i], p[(i + 1) % m]
        a, b = antar(t, s, lunak), antar(t, u, lunak)
        c1, c2 = antar(a, t, .66), antar(b, t, .66)
        d += f'{"M" if i == 0 else " L"}{n(a[0])},{n(a[1])} C{n(c1[0])},{n(c1[1])} {n(c2[0])},{n(c2[1])} {n(b[0])},{n(b[1])}'
    return d + ' Z'


def garis(d, warna=TINTA, tebal=1.5, op=1.0, putus=None, ujung='round'):
    p = f' stroke-dasharray="{putus}"' if putus else ''
    o = f' opacity="{n(op)}"' if op != 1 else ''
    return (f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" '
            f'stroke-linecap="{ujung}" stroke-linejoin="round"{o}{p}/>')


def isi(d, warna, op=1.0):
    o = f' opacity="{n(op)}"' if op != 1 else ''
    return f'<path d="{d}" fill="{warna}"{o}/>'


def jalur(d, warna, tepi, tebal, op=1.0, dy=0.0):
    """path berisi warna + garis warna tepi (satu elemen)"""
    o = f' opacity="{n(op)}"' if op != 1 else ''
    t = f' transform="translate(0,{n(dy)})"' if dy else ''
    return f'<path d="{d}" fill="{warna}" stroke="{tepi}" stroke-width="{n(tebal)}" stroke-linejoin="round" stroke-linecap="round"{o}{t}/>'


# ---------- stiker ----------
def _daftar(d, warna):
    if isinstance(d, str):
        return [(d, warna)]
    return [(x, warna) if isinstance(x, str) else x for x in d]


def bayang(d, putih=2.2, garis=1.5, turun=1.4, pekat=1.0):
    """bayangan lembut: tiga lapis tinta sangat tipis, makin bawah makin lebar"""
    s = ''
    satu = ' '.join(p for p, _ in _daftar(d, None))     # satu elemen: tumpang tindih tidak menggelap
    for k, lebar, op in ((1.9, 2.6, .045), (1.35, 1.2, .065), (.75, 0, .09)):
        s += jalur(satu, TINTA, TINTA, putih * 2 + garis + lebar, op=op * pekat, dy=turun * k)
    return s


def tepi_putih(d, putih=2.2, garis=1.5, warna=PUTIH, **_):
    """tepi putih; garis abu sangat tipis di luarnya supaya terbaca di atas kertas putih"""
    a = ''.join(jalur(p, warna, '#C9C8D6', putih * 2 + garis + .9) for p, _w in _daftar(d, None))
    return a + ''.join(jalur(p, warna, warna, putih * 2 + garis) for p, _w in _daftar(d, None))


def tinta_isi(d, warna=PUTIH, garis=1.5, tinta=TINTA, **_):
    """garis luar tinta lalu isi; beberapa path menyatu (satu garis luar)"""
    ps = _daftar(d, warna)
    if len(ps) == 1:
        return jalur(ps[0][0], ps[0][1], tinta, garis)
    return ''.join(jalur(p, w, tinta, garis * 2) for p, w in ps) + ''.join(isi(p, w) for p, w in ps)


def stiker(d, warna=PUTIH, putih=2.2, garis=1.5, turun=1.4, bayang_=True, tinta=TINTA, warna_tepi=PUTIH, **kw):
    b = kw.get('bayang', bayang_)
    return ((bayang(d, putih, garis, turun) if b else '')
            + tepi_putih(d, putih, garis, warna_tepi)
            + tinta_isi(d, warna, garis, tinta))


# ---------- hiasan ----------
def wajah(cx, cy, s=1.0, mulut='senyum', mata='titik', pipi=True, warna=TINTA):
    """muka mungil. s=1 -> jarak mata 8 px. mulut: senyum|lebar|o|sedih|datar; mata: titik|tutup|senang"""
    out = ''
    if pipi:
        for t in (-1, 1):
            out += isi(elips(cx + t * 6.2 * s, cy + 2.2 * s, 2.1 * s, 1.45 * s), PIPI, .9)
    for t in (-1, 1):
        x = cx + t * 4 * s
        if mata == 'titik':
            out += isi(elips(x, cy, 1.25 * s, 1.5 * s), warna) + isi(lingkar(x - .35 * s, cy - .55 * s, .42 * s), PUTIH)
        else:
            a = 1.6 * s if mata == 'tutup' else -1.8 * s
            out += garis(f'M{n(x - 1.6 * s)},{n(cy)} C{n(x - .8 * s)},{n(cy + a)} {n(x + .8 * s)},{n(cy + a)} {n(x + 1.6 * s)},{n(cy)}', warna, 1.1 * s)
    y = cy + 2.3 * s
    if mulut == 'senyum':
        out += garis(f'M{n(cx - 1.9 * s)},{n(y)} C{n(cx - 1 * s)},{n(y + 2.1 * s)} {n(cx + 1 * s)},{n(y + 2.1 * s)} {n(cx + 1.9 * s)},{n(y)}', warna, 1.15 * s)
    elif mulut == 'lebar':
        out += jalur(f'M{n(cx - 2.4 * s)},{n(y - .2 * s)} L{n(cx + 2.4 * s)},{n(y - .2 * s)} C{n(cx + 2 * s)},{n(y + 3.8 * s)} {n(cx - 2 * s)},{n(y + 3.8 * s)} {n(cx - 2.4 * s)},{n(y - .2 * s)} Z', '#C6356F', warna, .9 * s)
    elif mulut == 'o':
        out += isi(elips(cx, y + 1.2 * s, 1.3 * s, 1.6 * s), warna)
    elif mulut == 'sedih':
        out += garis(f'M{n(cx - 1.9 * s)},{n(y + 1.8 * s)} C{n(cx - 1 * s)},{n(y - .2 * s)} {n(cx + 1 * s)},{n(y - .2 * s)} {n(cx + 1.9 * s)},{n(y + 1.8 * s)}', warna, 1.15 * s)
    else:
        out += garis(f'M{n(cx - 1.6 * s)},{n(y + .8 * s)} L{n(cx + 1.6 * s)},{n(y + .8 * s)}', warna, 1.15 * s)
    return out


def kilau(cx, cy, r, op=.95):
    """satu kilau putih kecil berbentuk busur pendek; (cx,cy) = titik tengah busurnya"""
    return garis(f'M{n(cx - r)},{n(cy + r * .75)} C{n(cx - r * .9)},{n(cy - r * .15)} {n(cx - r * .15)},{n(cy - r * .9)} {n(cx + r * .75)},{n(cy - r)}',
                 PUTIH, max(1.2, r * .55), op)


def kontras(a, b):
    def L(h):
        c = [int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]
        c = [v / 12.92 if v <= .03928 else ((v + .055) / 1.055) ** 2.4 for v in c]
        return .2126 * c[0] + .7152 * c[1] + .0722 * c[2]
    x, y = sorted((L(a), L(b)), reverse=True)
    return (x + .05) / (y + .05)


assert kontras(PUTIH, MERAH) >= 4.5 and kontras(PUTIH, KULIT_T) >= 4.5 and kontras(TINTA, ROSA) >= 4.5


# ---------- benda khas ----------
def percik(cx, cy, r, warna=PUTIH, tepi=None, tebal=1.2):
    """kilau berujung empat"""
    k = r * .16
    d = (f'M{n(cx)},{n(cy - r)} C{n(cx + k)},{n(cy - k)} {n(cx + k)},{n(cy - k)} {n(cx + r)},{n(cy)} C{n(cx + k)},{n(cy + k)} {n(cx + k)},{n(cy + k)} {n(cx)},{n(cy + r)} '
         f'C{n(cx - k)},{n(cy + k)} {n(cx - k)},{n(cy + k)} {n(cx - r)},{n(cy)} C{n(cx - k)},{n(cy - k)} {n(cx - k)},{n(cy - k)} {n(cx)},{n(cy - r)} Z')
    return jalur(d, warna, tepi, tebal) if tepi else isi(d, warna)


def paku(cx, cy, r=2.2, mati=False):
    a, b = (ABU, ABU_GARIS) if mati else (EMAS, EMAS_G)
    return jalur(lingkar(cx, cy, r), a, TINTA if not mati else ABU_GARIS, .9) + isi(elips(cx + r * .1, cy + r * .4, r * .6, r * .35), b, .8) + isi(lingkar(cx - r * .3, cy - r * .35, r * .3), PUTIH)


def gesper(cx, cy, w, h, mati=False):
    a, t = (ABU, ABU_GARIS) if mati else (EMAS, TINTA)
    d = kotak(cx - w / 2, cy - h / 2, w, h, 2.2)
    return garis(d, t, 4.4) + garis(d, a, 2.4) + garis(f'M{n(cx - w / 2)},{n(cy)} L{n(cx + w * .3)},{n(cy)}', t, 3.4) + garis(f'M{n(cx - w / 2)},{n(cy)} L{n(cx + w * .3)},{n(cy)}', a, 1.7)


def bola(cx, cy, r, tebal=1.5, putar=0, mati=False, garis_luar=True):
    """bola voli tiga warna; potongan panel dihitung (tanpa clip)"""
    import cv2
    import numpy as np
    K = 300
    yy, xx = np.mgrid[-330:331, -330:331] / K
    q = math.radians(-putar)
    X, Y = xx * math.cos(q) - yy * math.sin(q), xx * math.sin(q) + yy * math.cos(q)
    D = xx ** 2 + yy ** 2 <= 1
    j = lambda x, y: np.hypot(X - x, Y - y)
    def bentuk(m):
        for c in cv2.findContours((m & D).astype(np.uint8), cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_NONE)[0]:
            c = cv2.approxPolyDP(c, 3, True).reshape(-1, 2)
            if len(c) > 2:
                yield poli([(cx + (u - 330) / K * r, cy + (v - 330) / K * r) for u, v in c])
    w = [ABU_GARIS, '#B9B7C6', '#C9C7D3', '#EDECF1'] if mati else [BIRU, LANGIT, EMAS, PUTIH]
    t = ABU_GARIS if mati else TINTA
    kiri, atas, bawah = j(-1.75, -.25), j(1.15, -.8), j(.95, 1.25)
    bag = [((kiri > 1.0) & (kiri < 1.42), w[0]), ((kiri >= 1.42) & (kiri < 1.84), w[3]), ((atas < 1.0) & (kiri >= 1.84), w[2]),
           ((bawah < .95) & (kiri >= 1.84), w[1]), ((bawah >= .95) & (bawah < 1.32) & (kiri >= 1.84) & (atas >= 1.0), w[0])]
    s = isi(lingkar(cx, cy, r), w[3])
    for m, warna in bag:
        s += ''.join(jalur(d, warna, t, max(.6, tebal * .5)) for d in bentuk(m))
    s += ''.join(isi(d, TINTA, .2) for d in bentuk(np.hypot(xx + .25, yy + .3) > 1.05))
    if garis_luar:
        s += garis(lingkar(cx, cy, r), t, tebal)
    return s + isi(elips(cx - r * .42, cy - r * .52, r * .2, r * .13), PUTIH, .95)

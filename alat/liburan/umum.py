"""Resep bahan bersama tema "Pinguin Liburan" (id liburan). Dipakai gen_a.py (awalan a-) dan gen_b.py (awalan b-).

Gaya: gambar datar bergaris tinta #15161C 3 px, tepi putih potong (seperti stiker), bayangan jatuh LEMBUT
(tiruan dengan beberapa salinan transparan, tanpa filter). Semua path M/L/C/Z absolut dengan koma.

Semua resep mengembalikan pasangan (defs, isi). Gabungkan dengan susun(), tulis dengan simpan():

    d, i = susun(benda(kotak(6, 6, 60, 30, 8), JINGGA))
    simpan('b-contoh', 72, 44, i, d, slice_='14 14 14 14')

DASAR  : n, simpan, susun, tulis, kotak, lingkar, elips, poli, garis, isi_, bentuk, jepit, geser (transform)
BENDA  : bayang(d), tepi(d), benda(d, warna) = bayang + tepi putih + garis tinta + isi
TOKOH  : pinguin(x, y, skala, pose, mata)  pose: 'berdiri','angkat','selancar','payung','tidur'
LAIN   : pesawat(x, y, skala, sudut), papan_selancar(x, y, w), ombak(x, y, w, ...), muka_bulat, cincin_fokus
"""
import re
from pathlib import Path

ASET = Path(__file__).resolve().parents[2] / 'desain-tema' / 'liburan' / 'aset'

# ---------- palet (SPEC) ----------
LATAR = '#FFFFFF'
KARTU = '#F0F1F6'
HITAM = '#15161C'      # papan jadwal
TINTA = '#15161C'      # garis dan tulisan
REDUP = '#595C6B'
JINGGA = '#F2602C'
JINGGA_TUA = '#C9461A'
KUNING = '#FBCB3C'
LANGIT = '#BFE4FB'
LAUT = '#3D97E0'
LAUT_TUA = '#1C66B4'
PINK = '#F78FBF'
HIJAU = '#3FC97E'
MERAH = '#D93A2B'
PUTIH = '#FFFFFF'
ABU = '#C9CBD6'        # benda mati
ABU_MUDA = '#E4E5EC'
PASIR = '#FBE3A6'

GARIS = 3.0
TEPI = 3.0             # lebar tepi putih di luar garis tinta


# ---------- dasar ----------
def n(v):
    s = f'{v:.2f}'.rstrip('0').rstrip('.')
    return '0' if s in ('', '-0') else s


def simpan(nama, w, h, isi, defs='', slice_=None):
    """Tulis desain-tema/liburan/aset/<nama>.svg. slice_ = 'atas kanan bawah kiri' untuk 9-slice."""
    s = f' data-slice="{slice_}"' if slice_ else ''
    out = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{n(w)}" height="{n(h)}" viewBox="0 0 {n(w)} {n(h)}"{s}>'
           + (f'<defs>{defs}</defs>' if defs else '') + isi + '</svg>\n')
    for terlarang in ('feTurbulence', '<filter', '<pattern', '<mask', '<text', '<style', '<image', 'foreignObject', 'Gradient'):
        assert terlarang not in out, f'{nama}: {terlarang} dilarang'
    for d in re.findall(r'\sd="([^"]*)"', out):
        assert re.fullmatch(r'[MLCZ0-9 ,.\-]*', d), f'{nama}: path harus M/L/C/Z absolut: {d[:60]}'
    ASET.mkdir(parents=True, exist_ok=True)
    (ASET / f'{nama}.svg').write_text(out, encoding='utf-8', newline='\n')


def susun(*bagian):
    return ''.join(b[0] for b in bagian), ''.join(b[1] for b in bagian)


def tulis(nama, w, h, *bagian, sl=None):
    d, i = susun(*bagian)
    simpan(nama, w, h, i, d, sl)


def kotak(x, y, w, h, r=0):
    r = max(0, min(r, w / 2, h / 2))
    a, b, c, d = n(x), n(y), n(x + w), n(y + h)
    if r == 0:
        return f'M{a},{b} L{c},{b} L{c},{d} L{a},{d} Z'
    k = r * .4477
    return (f'M{n(x + r)},{b} L{n(x + w - r)},{b} C{n(x + w - k)},{b} {c},{n(y + k)} {c},{n(y + r)} '
            f'L{c},{n(y + h - r)} C{c},{n(y + h - k)} {n(x + w - k)},{d} {n(x + w - r)},{d} '
            f'L{n(x + r)},{d} C{n(x + k)},{d} {a},{n(y + h - k)} {a},{n(y + h - r)} '
            f'L{a},{n(y + r)} C{a},{n(y + k)} {n(x + k)},{b} {n(x + r)},{b} Z')


def lingkar(cx, cy, r):
    return elips(cx, cy, r, r)


def elips(cx, cy, rx, ry):
    k, l = rx * .5523, ry * .5523
    return (f'M{n(cx)},{n(cy - ry)} C{n(cx + k)},{n(cy - ry)} {n(cx + rx)},{n(cy - l)} {n(cx + rx)},{n(cy)} '
            f'C{n(cx + rx)},{n(cy + l)} {n(cx + k)},{n(cy + ry)} {n(cx)},{n(cy + ry)} '
            f'C{n(cx - k)},{n(cy + ry)} {n(cx - rx)},{n(cy + l)} {n(cx - rx)},{n(cy)} '
            f'C{n(cx - rx)},{n(cy - l)} {n(cx - k)},{n(cy - ry)} {n(cx)},{n(cy - ry)} Z')


def poli(titik, tutup=True):
    d = 'M' + ' L'.join(f'{n(x)},{n(y)}' for x, y in titik)
    return d + (' Z' if tutup else '')


def garis(d, warna=TINTA, tebal=GARIS, op=1.0, putus=None, ujung='round'):
    p = f' stroke-dasharray="{putus}"' if putus else ''
    o = f' opacity="{n(op)}"' if op != 1 else ''
    return '', (f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" '
                f'stroke-linecap="{ujung}" stroke-linejoin="round"{o}{p}/>')


def isi_(d, warna, op=1.0):
    o = f' opacity="{n(op)}"' if op != 1 else ''
    return '', f'<path d="{d}" fill="{warna}"{o}/>'


def bentuk(d, warna, tebal=GARIS, tepi_=TINTA):
    """isian datar + garis tinta (berpusat pada path)"""
    s = f' stroke="{tepi_}" stroke-width="{n(tebal)}" stroke-linejoin="round" stroke-linecap="round"' if tebal else ''
    return '', f'<path d="{d}" fill="{warna}"{s}/>'


def jepit(p, d, *bagian):
    """potong isi beberapa resep di dalam path d (p = id unik dalam berkas itu)"""
    defs, isi = susun(*bagian)
    return defs + f'<clipPath id="{p}"><path d="{d}"/></clipPath>', f'<g clip-path="url(#{p})">{isi}</g>'


def geser(bagian, x=0, y=0, skala=1, putar=0):
    """bungkus resep dalam <g transform>"""
    t = f'translate({n(x)},{n(y)})'
    if putar:
        t += f' rotate({n(putar)})'
    if skala != 1:
        t += f' scale({n(skala)})'
    return bagian[0], f'<g transform="{t}">{bagian[1]}</g>'


# ---------- benda ----------
def bayang(d, dy=3, lebar=GARIS + 2 * TEPI, kuat=1.0):
    """bayangan jatuh lembut: tiga salinan transparan, makin lebar makin pudar.
    Butuh ruang kosong kira-kira lebar/2 + 3 px di sekeliling dan dy tambahan di bawah."""
    out = ''
    for tambah, op in ((6, .035), (3.5, .05), (1, .08)):
        out += (f'<g transform="translate(0,{n(dy)})"><path d="{d}" fill="{TINTA}" stroke="{TINTA}" '
                f'stroke-width="{n(lebar + tambah - 3)}" stroke-linejoin="round" stroke-linecap="round" '
                f'opacity="{n(op * kuat)}"/></g>')
    return '', out


def tepi(d, tebal=GARIS + 2 * TEPI):
    """tepi putih potong (digambar di bawah garis tinta)"""
    return '', (f'<path d="{d}" fill="{PUTIH}" stroke="{PUTIH}" stroke-width="{n(tebal)}" '
                f'stroke-linejoin="round" stroke-linecap="round"/>')


def benda(d, warna, g=GARIS, t=TEPI, dy=3, kuat=1.0):
    """bayangan lembut + tepi putih + garis tinta + isi. Ruang kosong di sekeliling >= t + g/2 + 3."""
    b = []
    if dy is not None:
        b.append(bayang(d, dy, g + 2 * t, kuat))
    if t:
        b.append(tepi(d, g + 2 * t))
    b.append(bentuk(d, warna, g))
    return susun(*b)


def cincin_fokus(d):
    """garis fokus keyboard: biru laut tua bertepi putih"""
    return susun(garis(d, PUTIH, 5), garis(d, LAUT_TUA, 2.6))


# ---------- tokoh ----------
# Kotak lokal pinguin: lebar +-50, tinggi -112..0; (0,0) = telapak kaki tengah.
_BADAN = ('M0,-106 C24,-106 36,-88 36,-66 C36,-56 41,-46 41,-32 C41,-13 24,-6 0,-6 '
          'C-24,-6 -41,-13 -41,-32 C-41,-46 -36,-56 -36,-66 C-36,-88 -24,-106 0,-106 Z')
_JAMBUL = 'M-6,-104 C-6,-111 0,-115 6,-113 C3,-111 3,-108 6,-104 Z'
_WAJAH = ('M0,-84 C5,-94 24,-94 27,-78 C29,-68 24,-60 22,-54 C28,-46 30,-36 28,-28 C25,-15 14,-11 0,-11 '
          'C-14,-11 -25,-15 -28,-28 C-30,-36 -28,-46 -22,-54 C-24,-60 -29,-68 -27,-78 C-24,-94 -5,-94 0,-84 Z')
_SIRIP = {
    'turun': ('M-34,-58 C-47,-50 -53,-36 -50,-26 C-48,-20 -40,-24 -33,-36 Z',
              'M34,-58 C47,-50 53,-36 50,-26 C48,-20 40,-24 33,-36 Z'),
    'angkat': ('M-32,-54 C-48,-62 -58,-80 -54,-90 C-50,-97 -40,-82 -32,-70 Z',
               'M32,-54 C48,-62 58,-80 54,-90 C50,-97 40,-82 32,-70 Z'),
    'rentang': ('M-33,-58 C-46,-60 -60,-56 -63,-48 C-64,-42 -50,-42 -35,-43 Z',
                'M33,-58 C46,-66 60,-72 64,-66 C66,-60 52,-48 35,-43 Z'),
}
_SYAL = 'M-33,-57 C-20,-48 20,-48 33,-57 C37,-51 37,-47 34,-43 C18,-34 -18,-34 -34,-43 C-37,-47 -37,-51 -33,-57 Z'
_EKOR_SYAL = 'M14,-41 C20,-36 24,-28 25,-19 L13,-17 C11,-26 9,-33 6,-38 Z'
_KAKI = (elips(-15, -5, 13, 6), elips(15, -5, 13, 6))


def _motif(pid):
    """motif syal: ombak kuning dan titik di atas jingga (ciri Ivy)"""
    return susun(
        garis('M-36,-47 C-30,-51 -26,-41 -20,-45 C-14,-49 -10,-37 -4,-41 C2,-45 6,-37 12,-41 C18,-45 22,-43 26,-47 C30,-51 34,-49 37,-52',
              KUNING, 3.4),
        isi_(lingkar(-22, -38.5, 1.8), KUNING), isi_(lingkar(1, -47, 1.8), KUNING), isi_(lingkar(21, -37.5, 1.8), KUNING),
        garis('M10,-27 L25,-30', KUNING, 3.2), garis('M11,-21 L26,-23', KUNING, 2))


def _mata(jenis):
    b = []
    for s in (-1, 1):
        x = 12.5 * s
        if jenis == 'tutup':
            b.append(garis(f'M{n(x - 5)},-72 C{n(x - 3)},-68 {n(x + 3)},-68 {n(x + 5)},-72', TINTA, 2.6))
        elif jenis == 'senang':
            b.append(garis(f'M{n(x - 5)},-70 C{n(x - 3)},-76 {n(x + 3)},-76 {n(x + 5)},-70', TINTA, 2.8))
        else:
            b.append(isi_(elips(x, -72, 4.6, 5.6), TINTA))
            b.append(isi_(lingkar(x + 1.6, -74.2, 1.7), PUTIH))
    b.append(isi_(elips(-20, -63, 4.6, 3), PINK, .75))
    b.append(isi_(elips(20, -63, 4.6, 3), PINK, .75))
    return susun(*b)


def pinguin(x, y, skala=1.0, pose='berdiri', mata=None, pid='pg', tepi_=True, dy=3, putar=0):
    """pinguin gembul bersyal motif jingga-kuning; (x, y) = telapak kaki. Lebar +-70*skala, tinggi ~122*skala.
    pose: 'berdiri','angkat' (dua sirip naik),'selancar' (merentang),'payung','tidur' (mata tutup).
    mata: 'buka'|'tutup'|'senang'. pid harus unik bila dua pinguin dalam satu berkas."""
    if mata is None:
        mata = {'tidur': 'tutup', 'angkat': 'senang'}.get(pose, 'buka')
    nama = {'angkat': 'angkat', 'selancar': 'rentang'}.get(pose, 'turun')
    kiri, kanan = _SIRIP[nama]
    if pose == 'payung':
        kanan = _SIRIP['angkat'][1]
    luar = [_BADAN, kiri, kanan, _JAMBUL, _KAKI[0], _KAKI[1], _EKOR_SYAL]
    b = []
    if pose == 'payung':
        kubah = ('M-20,-128 C-14,-160 62,-168 76,-132 C68,-139 60,-138 54,-131 C47,-140 36,-140 30,-131 '
                 'C23,-141 11,-140 5,-130 C-2,-139 -12,-137 -20,-128 Z')
        tangkai = 'M46,-84 L30,-146'
        b.append(susun(garis(tangkai, PUTIH, 8), garis(tangkai, TINTA, 3.4), benda(kubah, JINGGA, dy=None),
                       isi_('M30,-156 C20,-150 13,-140 9,-134 C17,-140 25,-139 30,-132 C36,-139 45,-139 52,-133 C49,-143 41,-153 30,-156 Z', PUTIH),
                       garis(kubah, TINTA, GARIS), garis('M30,-156 L29,-162', TINTA, 3)))
    if tepi_:
        for d in luar:
            if dy is not None:
                b.append(bayang(d, dy, kuat=.55))
        for d in luar:
            b.append(tepi(d))
    jg = '#F88A2B'
    b += [bentuk(_KAKI[0], jg), bentuk(_KAKI[1], jg),
          bentuk(kiri, HITAM), bentuk(_JAMBUL, HITAM), bentuk(_BADAN, HITAM),
          isi_(_WAJAH, PUTIH), _mata(mata),
          bentuk('M-9,-64 C-5,-69 5,-69 9,-64 C6,-58 2,-55 0,-55 C-2,-55 -6,-58 -9,-64 Z', jg, 2.4),
          bentuk(kanan, HITAM),
          bentuk(_EKOR_SYAL, JINGGA, 2.6),
          bentuk(_SYAL, JINGGA, GARIS),
          jepit(f'{pid}s', _SYAL + ' ' + _EKOR_SYAL, _motif(pid)),
          garis(_SYAL, TINTA, GARIS), garis(_EKOR_SYAL, TINTA, 2.6)]
    return geser(susun(*b), x, y, skala, putar)


def papan_selancar(x, y, w, warna=JINGGA, putar=0, dy=3):
    """papan selancar mendatar berpusat di (x, y), panjang w"""
    a, t = w / 2, w * .1
    d = (f'M{n(-a)},0 C{n(-a * .6)},{n(-t)} {n(a * .5)},{n(-t)} {n(a)},{n(-t * .7)} '
         f'C{n(a * .7)},{n(t * .9)} {n(-a * .5)},{n(t * 1.2)} {n(-a)},0 Z')
    strip = f'M{n(-a * .72)},{n(t * .08)} C{n(-a * .3)},{n(t * .2)} {n(a * .3)},{n(t * .05)} {n(a * .74)},{n(-t * .35)}'
    return geser(susun(benda(d, warna, dy=dy), garis(strip, PUTIH, max(2, t * .3))), x, y, 1, putar)


def pesawat(x, y, skala=1.0, putar=0, warna=JINGGA, dy=3, tepi_=True):
    """pesawat dilihat dari atas, hidung ke KANAN, berpusat (x, y); ukuran dasar 56 x 52"""
    d = ('M28,0 C28,-5 20,-6 12,-6 L4,-6 L-6,-26 L-14,-26 L-9,-6 L-18,-6 L-23,-13 L-28,-13 L-26,0 '
         'L-28,13 L-23,13 L-18,6 L-9,6 L-14,26 L-6,26 L4,6 L12,6 C20,6 28,5 28,0 Z')
    b = [benda(d, warna, 2.6 / max(skala, .6), 2.6 / max(skala, .6) if tepi_ else 0, dy=dy),
         isi_(lingkar(18, 0, 2.4), PUTIH), isi_(lingkar(9, 0, 2.4), PUTIH), isi_(lingkar(0, 0, 2.4), PUTIH)]
    return geser(susun(*b), x, y, skala, putar)


def centang_garis(x, y, s=16, warna=TINTA, tebal=3):
    return garis(poli([(x + s * .16, y + s * .54), (x + s * .40, y + s * .77), (x + s * .85, y + s * .25)], False), warna, tebal)

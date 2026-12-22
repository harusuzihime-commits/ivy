"""Aset Grup B tema "Beruang Hutan" (awalan b-): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.

    py -3.12 alat/beruang/gen_b.py

Gaya poster cetak saring: warna rata, kedalaman dari nilai warna, cahaya dari KANAN ATAS.
Beruang = beberapa berkas berukuran sama (200x110, garis tanah y=100) yang ditumpuk oleh ruang.js.
"""
import math
import random
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import umum
from umum import kotak, lg, n, rg, simpan, susun

PINUS = '#2F4A3C'
TINTA = '#22302A'
KERTAS = '#F7F4EA'
MADU = '#E5A93B'
KAYU = '#6E4A30'


def tulis(nama, w, h, *bagian, slice_=None, lar=False):
    """lar=True: boleh dimelarkan tak seragam (Ivy selalu memelarkan lapisan utuh ke kotaknya)."""
    d, i = susun(*bagian)
    simpan('b-' + nama, w, h, i, d, slice_=slice_)
    if lar:
        f = umum.ASET / f'b-{nama}.svg'
        f.write_text(f.read_text('utf-8').replace('<svg ', '<svg preserveAspectRatio="none" ', 1), encoding='utf-8', newline='\n')


# ---------- resep kecil ----------
def isi_(d, warna, op=1.0):
    return '', f'<path d="{d}" fill="{warna}" opacity="{n(op)}"/>'


def garis(d, warna, tebal, op=1.0):
    return '', (f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" opacity="{n(op)}" '
                'stroke-linecap="round" stroke-linejoin="round"/>')


def bulat(cx, cy, r, warna, op=1.0):
    return '', f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="{warna}" opacity="{n(op)}"/>'


def elips(cx, cy, rx, ry, warna, op=1.0):
    return '', f'<ellipse cx="{n(cx)}" cy="{n(cy)}" rx="{n(rx)}" ry="{n(ry)}" fill="{warna}" opacity="{n(op)}"/>'


def putar(sudut, cx, cy, *bagian):
    d, i = susun(*bagian)
    return d, f'<g transform="rotate({n(sudut)} {n(cx)} {n(cy)})">{i}</g>'


def geser(dx, dy, *bagian):
    d, i = susun(*bagian)
    return d, f'<g transform="translate({n(dx)} {n(dy)})">{i}</g>'


def jepit(p, d, *bagian):
    """potong isi di dalam path d"""
    defs, isi = susun(*bagian)
    return defs + f'<clipPath id="{p}"><path d="{d}"/></clipPath>', f'<g clip-path="url(#{p})">{isi}</g>'


def grad(p, stops, x1=0, y1=0, x2=0, y2=1, d=None):
    return lg(p, stops, x1, y1, x2, y2), f'<path d="{d}" fill="url(#{p})"/>'


def kabut(p, cx, cy, rx, ry, warna, op):
    """gumpal lembut: gradasi radial ke tembus"""
    return (rg(p, [(0, warna, op), (.55, warna, round(op * .6, 3)), (1, warna, 0)], .5, .5, .5),
            f'<ellipse cx="{n(cx)}" cy="{n(cy)}" rx="{n(rx)}" ry="{n(ry)}" fill="url(#{p})"/>')


def halus(titik, tutup=True):
    """kurva halus (Catmull-Rom) lewat titik-titik"""
    m = len(titik)
    d = f'M{n(titik[0][0])},{n(titik[0][1])}'
    for i in range(m if tutup else m - 1):
        a, b, c, e = (titik[(i - 1) % m] if tutup or i else titik[0], titik[i % m], titik[(i + 1) % m],
                      titik[(i + 2) % m] if tutup or i + 2 < m else titik[-1])
        d += (f' C{n(b[0] + (c[0] - a[0]) / 6)},{n(b[1] + (c[1] - a[1]) / 6)}'
              f' {n(c[0] - (e[0] - b[0]) / 6)},{n(c[1] - (e[1] - b[1]) / 6)} {n(c[0])},{n(c[1])}')
    return d + (' Z' if tutup else '')


def pinus(x, y, t, l, warna, op=1.0):
    """pohon pinus: alas tengah (x,y), tinggi t, lebar l; dahan bertingkat melengkung"""
    tingkat = 5
    kiri, kanan = [], []
    for i in range(1, tingkat + 1):
        f = i / tingkat
        yy, w = y - t + t * .92 * f, l / 2 * (.22 + .78 * f)
        kanan.append((w, yy, w * .42))
        kiri.append((w, yy, w * .42))
    d = f'M{n(x)},{n(y - t)}'
    for w, yy, dalam in kanan:
        d += f' C{n(x + w * .35)},{n(yy - t * .09)} {n(x + w * .7)},{n(yy - t * .02)} {n(x + w)},{n(yy)}'
        d += f' C{n(x + w * .8)},{n(yy + 1)} {n(x + dalam * 1.4)},{n(yy - 1)} {n(x + dalam)},{n(yy - t * .035)}'
    d += f' L{n(x + 1.4)},{n(y - t * .08)} L{n(x + 1.4)},{n(y)} L{n(x - 1.4)},{n(y)} L{n(x - 1.4)},{n(y - t * .08)}'
    for i, (w, yy, dalam) in enumerate(reversed(kiri)):
        atas = kiri[tingkat - 2 - i] if i < tingkat - 1 else None
        d += f' L{n(x - dalam)},{n(yy - t * .035)}'
        d += f' C{n(x - dalam * 1.4)},{n(yy - 1)} {n(x - w * .8)},{n(yy + 1)} {n(x - w)},{n(yy)}'
        ty = atas[1] - t * .035 if atas else y - t
        tx = x - atas[2] if atas else x
        d += f' C{n(x - w * .7)},{n(yy - t * .02)} {n(x - w * .35)},{n(yy - t * .09)} {n(tx)},{n(ty)}'
    return isi_(d + ' Z', warna, op)


def deret(x0, x1, y, t0, t1, jarak, warna, seed, op=1.0):
    a, x, out = random.Random(seed), x0, []
    while x < x1:
        t = a.uniform(t0, t1)
        out.append(pinus(x, y + a.uniform(-1.5, 2), t, t * a.uniform(.46, .58), warna, op))
        x += a.uniform(jarak * .7, jarak * 1.3)
    return susun(*out)


# ================= latar =================
# langit: satu berkas per suasana, warna judul persis REFERENSI bagian 6; di bawah horizon sedikit lebih dingin
for nama, atas, bawah in (('', '#E4EBE2', '#D9E4DE'), ('-kerja', '#E9EDE0', '#DEE7DD'), ('-selesai', '#F6E7C4', '#E9E0C6'),
                          ('-masalah', '#CFD3D1', '#C4CAC9'), ('-sepi', '#C9CBD8', '#BABFD0')):
    tulis('latar-langit' + nama, 64, 400, grad('l', [(0, atas), (.3, atas), (1, bawah)], d='M0,0 L64,0 L64,400 L0,400 Z'), lar=True)
# matahari rendah di balik kabut (kanan atas)
tulis('latar-matahari', 200, 150,
      kabut('h', 100, 66, 100, 72, '#FDF6DA', 1),
      bulat(100, 62, 21, '#FBF1CC', .95), bulat(100, 62, 16, '#FCF6DF'))
# cahaya madu (selesai)
tulis('latar-madu', 400, 300,
      (rg('m', [(0, '#F4BC4C', .62), (.45, '#EDB65A', .3), (1, '#E5A93B', 0)], .74, .06, .9),
       '<path d="M0,0 L400,0 L400,300 L0,300 Z" fill="url(#m)"/>'), lar=True)

# punggung gunung pucat; kiri memudar habis supaya judul polos
_gj = ('M0,96 C60,92 110,82 160,66 C186,58 200,44 226,40 C248,36 258,52 282,54 C312,58 336,22 372,18 C398,16 414,40 438,46 '
       'C466,54 488,30 520,32 C548,34 566,58 596,58 C630,58 652,36 684,38 C714,40 734,52 760,50 L760,110 L0,110 Z')
tulis('latar-gunung-jauh', 760, 110,
      (lg('g', [(0, '#C3D3CB', 0), (.3, '#C3D3CB', .55), (.55, '#C3D3CB'), (1, '#BCCEC6')], 0, 0, 1, 0), f'<path d="{_gj}" fill="url(#g)"/>'),
      # sisi terang menghadap matahari
      isi_('M372,18 C398,16 414,40 438,46 C424,48 408,42 398,46 C392,36 384,26 372,18 Z', '#D6E2D9'),
      isi_('M520,32 C548,34 566,58 596,58 C578,62 560,54 548,56 C542,46 532,38 520,32 Z', '#D4E0D7'),
      isi_('M226,40 C248,36 258,52 282,54 C270,56 258,52 250,55 C244,48 236,42 226,40 Z', '#D0DDD5', .8))
_gt = ('M0,104 C50,100 92,90 130,76 C154,68 172,54 196,56 C220,58 236,76 262,74 C294,72 310,48 340,46 C368,46 386,70 414,72 '
       'C448,74 470,58 500,60 C524,62 544,68 560,68 L560,110 L0,110 Z')
tulis('latar-gunung-tengah', 560, 110,
      (lg('g', [(0, '#9DB6AC', 0), (.34, '#9DB6AC', .7), (.6, '#9DB6AC'), (1, '#97B1A7')], 0, 0, 1, 0), f'<path d="{_gt}" fill="url(#g)"/>'),
      isi_('M340,46 C368,46 386,70 414,72 C394,76 376,66 364,70 C360,60 352,52 340,46 Z', '#B2C7BD'),
      isi_('M196,56 C220,58 236,76 262,74 C246,80 232,72 220,74 C214,66 206,60 196,56 Z', '#AFC4BA', .85))

# hutan pinus jauh di seberang danau (pucat supaya beruang menonjol)
tulis('latar-hutan-jauh', 520, 96,
      deret(96, 210, 80, 13, 26, 11, '#A9C0B5', 3, .75),
      deret(204, 505, 80, 18, 36, 12, '#93AEA2', 4),
      deret(352, 520, 82, 24, 50, 19, '#7E9C8F', 9),
      isi_('M110,80 C190,75 300,78 380,76 C440,74 490,78 520,76 L520,86 C430,88 300,84 200,86 C160,86 130,84 110,80 Z', '#8AA699', .9))

# air danau: satu bidang, garis pantulan mendatar (aman dimelarkan)
def _riak(seed, jumlah, warna, op, tebal):
    a, out = random.Random(seed), []
    for _ in range(jumlah):
        y = 8 + 570 * a.random() ** 1.9
        x, w = a.uniform(0, 1200), a.uniform(24, 110)
        out.append(garis(f'M{n(x)},{n(y)} L{n(x + w)},{n(y)}', warna, tebal, op * a.uniform(.5, 1)))
    return susun(*out)


tulis('latar-air', 1280, 600,
      grad('a', [(0, '#C3D7D4'), (.05, '#B7D0D0'), (.3, '#C9DBD7'), (1, '#BDD2D0')], d='M0,3 C320,0 960,0 1280,3 L1280,600 L0,600 Z'),
      _riak(5, 46, '#F1F6F0', .7, 1.6), _riak(11, 24, '#8FB0B2', .45, 1.4), lar=True)
# pantulan matahari di air (kanan)
tulis('latar-pantul', 120, 70,
      *[garis(f'M{n(60 - w / 2)},{y} L{n(60 + w / 2)},{y}', '#FBF3D2', 2, o) for y, w, o in
        ((5, 58, .95), (11, 36, .8), (17, 72, .6), (25, 28, .65), (33, 46, .45), (43, 20, .4), (55, 34, .25))])
# kabut melayang di atas air
tulis('latar-kabut-a', 520, 44, kabut('k', 250, 22, 250, 17, '#EEF3EC', .95), kabut('j', 390, 27, 120, 14, '#F4F7F0', .8))
tulis('latar-kabut-b', 420, 36, kabut('k', 210, 18, 205, 13, '#F2F5EE', .9), kabut('j', 110, 22, 100, 11, '#EEF3EC', .75))

# tanjung tempat beruang: tanah gelap, rumput, batu sungai
_tj = 'M6,22 C34,16 60,8 100,9 C150,10 214,4 268,8 C300,10 330,6 360,8 L360,24 C310,28 270,26 220,27 C160,29 90,30 40,28 C22,27 10,25 6,22 Z'


def _rumput(x, y, t, warna, seed):
    a = random.Random(seed)
    return susun(*[garis(f'M{n(x + i * 2.2)},{n(y)} C{n(x + i * 2.4)},{n(y - t * .5)} {n(x + i * 3.4 - 2)},{n(y - t * .8)} '
                         f'{n(x + i * 4.6 - 5 + a.uniform(-2, 2))},{n(y - t * a.uniform(.7, 1.1))}', warna, 1.5) for i in range(4)])


tulis('latar-tepi', 360, 34,
      isi_('M24,27 C80,34 200,33 300,29 C330,28 350,27 360,27 L360,24 L24,24 Z', '#8CAAA7', .55),
      isi_(_tj, '#5E7563'),
      jepit('t', _tj, isi_('M6,19 C60,10 140,14 200,11 C260,8 320,12 360,9 L360,0 L0,0 Z', '#849A74'),
            isi_('M30,30 C100,21 220,22 360,19 L360,34 L30,34 Z', '#47594B')),
      *[susun(elips(x, y, rx, ry, '#7F8C86'), elips(x + rx * .22, y - ry * .32, rx * .6, ry * .5, '#B4C0B8'))
        for x, y, rx, ry in ((30, 24, 9, 5), (44, 26, 6, 3.5), (252, 24, 8, 4.5), (322, 23, 12, 6), (338, 25, 7, 4))],
      _rumput(52, 17, 11, '#3F5546', 1), _rumput(232, 13, 13, '#3F5546', 2), _rumput(300, 12, 10, '#566F52', 3), _rumput(14, 23, 9, '#566F52', 4))

# pos jaga di atas tiang, lampunya menyala saat sepi (lapisan terpisah)
tulis('latar-pos', 96, 112,
      garis('M30,62 L24,108 M66,62 L72,108 M30,70 L68,98 M66,70 L28,98', '#4C3726', 4),
      garis('M18,108 L14,62 M22,74 L30,74 M21,86 L28,86 M20,98 L26,98', '#4C3726', 2),
      isi_(kotak(16, 56, 66, 8, 1.5), '#5A3D29'),
      isi_(kotak(24, 30, 48, 28, 1), KAYU),
      garis('M24,37 L72,37 M24,44 L72,44 M24,51 L72,51', '#53371F', 1.2),
      isi_('M62,30 L72,30 L72,58 L62,58 Z', '#8A6141'),
      isi_(kotak(34, 36, 17, 15, 1), '#33473D'),
      garis('M42.5,36 L42.5,51 M34,43.5 L51,43.5', '#8A6141', 1.3),
      isi_(kotak(55, 37, 10, 21, 1), '#4C3726'),
      isi_('M12,33 L44,10 C47,8 51,8 54,10 L86,33 C87,36 84,37 80,36 L18,36 C13,37 11,35 12,33 Z', '#2F4A3C'),
      isi_('M54,10 L86,33 C87,36 84,37 80,36 L68,36 L47,9 C50,8 52,9 54,10 Z', '#416150'),
      garis('M48,9 L48,2', '#4C3726', 2), isi_('M49,2 L62,5 L49,9 Z', '#B5603A'),
      garis('M16,56 L16,48 L82,48 L82,56 M28,48 L28,56 M70,48 L70,56', '#5A3D29', 1.8))
tulis('latar-lampu', 96, 112,
      kabut('k', 42.5, 44, 40, 34, '#FFD98A', .85),
      isi_(kotak(34, 36, 17, 15, 1), '#FFD47A'),
      garis('M42.5,36 L42.5,51 M34,43.5 L51,43.5', '#8A6141', 1.3))

# pinus dekat di tepi kiri dan kanan layar
tulis('latar-pinus-kanan', 120, 320,
      pinus(78, 318, 250, 92, '#5F8071'), pinus(36, 320, 160, 68, '#739284'), pinus(104, 322, 190, 74, '#486657'))
tulis('latar-pinus-kiri', 90, 300,
      pinus(30, 298, 230, 80, '#6D8D7F'), pinus(64, 300, 140, 58, '#83A193'))
# rumput dasar layar (ubin mendatar)
_a = random.Random(21)
_bilah = []
for i in range(46):
    x, t = 4 + i * 4.2 + _a.uniform(-1.5, 1.5), _a.uniform(5, 15)
    x = min(x, 194)
    _bilah.append(isi_(f'M{n(x - 2.4)},26 C{n(x - 1)},{n(24 - t * .6)} {n(x)},{n(22 - t)} {n(x + _a.uniform(-3, 4))},{n(20 - t)} '
                       f'C{n(x + 1)},{n(23 - t * .6)} {n(x + 2)},{n(23 - t * .3)} {n(x + 2.6)},26 Z', _a.choice(('#4E6B52', '#5F7D5C', '#3F5A47'))))
tulis('latar-rumput', 200, 26, isi_('M0,19 C40,16 70,21 100,19 C140,17 170,21 200,19 L200,26 L0,26 Z', '#4E6B52'), *_bilah)

# senja tipis (sepi): hanya paruh kanan, supaya langit di belakang judul tetap warna aslinya
tulis('latar-senja', 400, 64,
      (lg('s', [(0, '#6A6D96', 0), (.5, '#6A6D96', 0), (.75, '#6A6D96', .2), (1, '#5C6288', .26)], 0, 0, 1, 0),
       '<path d="M0,0 L400,0 L400,64 L0,64 Z" fill="url(#s)"/>'), lar=True)

# pemandangan bawah (halaman pendek): pantulan gunung di air dan batu tepi
tulis('latar-cermin', 560, 120,
      (lg('c', [(0, '#769C95', .6), (1, '#8FB0AA', 0)], 0, 0, 0, 1),
       '<path d="M0,0 C50,4 92,14 130,28 C154,36 172,50 196,48 C220,46 236,28 262,30 C294,32 310,56 340,58 C368,58 386,34 414,32 '
       'C448,30 470,46 500,44 C524,42 544,36 560,36 L560,0 Z" fill="url(#c)"/>'),
      *[garis(f'M{x},{y} L{x + w},{y}', '#E8F0EC', 2, .8) for x, y, w in ((150, 12, 90), (300, 20, 130), (210, 34, 60), (420, 9, 80), (90, 6, 50), (360, 44, 54))])


# pantai seberang di paruh kiri: tipis, pucat, di bawah bidang judul
tulis('latar-pantai', 640, 30,
      (lg('g', [(0, '#A9C2B8'), (.6, '#A9C2B8', .8), (1, '#A9C2B8', 0)], 0, 0, 1, 0),
       '<path d="M0,6 C40,3 70,9 110,8 C160,7 190,2 240,5 C290,8 330,10 380,9 C460,7 540,12 640,13 L640,15 L0,15 Z" fill="url(#g)"/>'),
      *[garis(f'M{x},{y} L{x + w},{y}', '#9BB9B2', 2, .55) for x, y, w in ((20, 18, 110), (170, 20, 70), (290, 17, 120), (60, 24, 60), (210, 26, 40))])

# pulau kecil berpinus dengan bayangannya (mengisi halaman pendek)
_pulau = [pinus(78, 62, 46, 26, '#5F8071'), pinus(100, 64, 58, 32, '#486657'), pinus(124, 62, 38, 22, '#6D8D7F'), pinus(58, 64, 28, 17, '#739284'),
          isi_('M26,66 C46,54 70,60 92,56 C118,54 140,60 170,66 C140,70 60,70 26,66 Z', '#5E7563'),
          elips(46, 65, 13, 5, '#7F9488'), elips(49, 63, 7, 2.6, '#A9BAB0'), elips(146, 65, 10, 4, '#7F9488')]
tulis('latar-pulau', 196, 120,
      ('', '<g transform="translate(0 135) scale(1 -1)" opacity=".2">' + susun(*_pulau)[1] + '</g>'),
      *_pulau, *[garis(f'M{x},{y} L{x + w},{y}', '#F1F6F0', 1.6, .85) for x, y, w in ((8, 68, 44), (130, 69, 56), (60, 82, 40), (104, 96, 28))])

# perahu kano kosong tertambat
_lambung = 'M4,14 C16,18 32,20 60,20 C88,20 106,17 118,10 C112,26 94,32 62,32 C30,32 12,28 4,14 Z'
tulis('latar-kano', 124, 48,
      elips(62, 34, 54, 4, '#47635A', .22),
      isi_(_lambung, '#8A5436'), isi_('M4,14 C16,18 32,20 60,20 C88,20 106,17 118,10 C108,15 88,14 60,14 C34,14 16,13 4,14 Z', '#4C3322'),
      garis('M9,19 C28,25 90,26 113,16', '#C08F5E', 1.6, .9), garis('M40,15 L80,15', '#C9A06A', 3),
      garis('M70,15 L100,2', '#6E4A30', 2.4), isi_('M97,4 C100,0 106,-1 108,1 C107,4 103,6 99,6 Z', '#C9A06A'),
      *[garis(f'M{x},{y} L{x + w},{y}', '#F1F6F0', 1.6, .85) for x, y, w in ((2, 36, 36), (80, 37, 40), (40, 43, 34))])

def _batu(x, y, rx, ry):
    return susun(elips(x + 2, y + ry * .55, rx * 1.05, ry * .55, '#47635A', .25), elips(x, y, rx, ry, '#7F9488'),
                 elips(x + rx * .2, y - ry * .28, rx * .66, ry * .52, '#A9BAB0'))


tulis('latar-batu-kanan', 260, 64,
      _rumput(58, 58, 22, '#3F5A47', 11), _batu(110, 46, 34, 16), _batu(152, 52, 22, 11), _batu(204, 42, 44, 22), _batu(78, 56, 14, 7),
      _rumput(232, 56, 28, '#4E6B52', 12), _rumput(166, 62, 18, '#4E6B52', 13))
tulis('latar-batu-kiri', 200, 52,
      _rumput(130, 48, 22, '#3F5A47', 14), _batu(84, 36, 34, 15), _batu(44, 42, 24, 10), _batu(128, 44, 18, 8), _rumput(24, 48, 18, '#4E6B52', 15))

# kunang-kunang (selesai)
tulis('latar-kunang', 24, 24, kabut('k', 12, 12, 12, 12, '#FFD35A', 1), bulat(12, 12, 3, '#FFF3B8'), bulat(12, 12, 1.5, '#FFFFFF'))
# ---------- beruang ----------
BULU, BULU_T, BULU_G, BULU_R = '#7A5236', '#976A45', '#5A3A26', '#C08F5E'   # dasar, terang, gelap, tepi bercahaya
MONCONG, HIDUNG = '#B98F66', '#2A1B12'


def cukil(seed, x0, y0, x1, y1, jumlah, pusat, warna, panjang, tebal, op):
    """goresan cukil pendek yang mengikuti lengkung tubuh mengelilingi `pusat`"""
    a, out = random.Random(seed), []
    cx, cy = pusat
    for _ in range(jumlah):
        x, y = a.uniform(x0, x1), a.uniform(y0, y1)
        s = math.atan2(y - cy, x - cx) + math.pi / 2 + a.uniform(-.2, .2)
        p = panjang * a.uniform(.6, 1.3)
        dx, dy = math.cos(s) * p / 2, math.sin(s) * p / 2
        lx, ly = math.cos(s - math.pi / 2) * p * .2, math.sin(s - math.pi / 2) * p * .2
        # sabit runcing: dua lengkung yang bertemu di ujung
        out.append(f'M{n(x - dx)},{n(y - dy)} C{n(x - dx / 2 + lx)},{n(y - dy / 2 + ly)} {n(x + dx / 2 + lx)},{n(y + dy / 2 + ly)} {n(x + dx)},{n(y + dy)} '
                   f'C{n(x + dx / 2 + lx * 1.0 - math.cos(s - math.pi / 2) * tebal)},{n(y + dy / 2 + ly - math.sin(s - math.pi / 2) * tebal)} '
                   f'{n(x - dx / 2 + lx - math.cos(s - math.pi / 2) * tebal)},{n(y - dy / 2 + ly - math.sin(s - math.pi / 2) * tebal)} {n(x - dx)},{n(y - dy)} Z')
    return isi_(' '.join(out), warna, op)


def berbulu(p, d, kotak_, pusat, seed, dasar=BULU, rim=True, rapat=1.0):
    """bidang berbulu: warna dasar, teduh bawah-kiri, terang atas-kanan, goresan cukil, tepi bercahaya"""
    x0, y0, x1, y1 = kotak_
    w, h = x1 - x0, y1 - y0
    luas = w * h
    dalam = [isi_(d, dasar),
             kabut(p + 'g', x0 + w * .2, y1, w * .75, h * .7, BULU_G, .95),
             kabut(p + 't', x0 + w * .72, y0 + h * .08, w * .55, h * .6, BULU_T, .95),
             cukil(seed, x0, y0 + h * .3, x1, y1, int(luas / 120 * rapat), pusat, BULU_G, 8, 1.6, .85),
             cukil(seed + 1, x0 + w * .25, y0, x1, y0 + h * .65, int(luas / 190 * rapat), pusat, BULU_R, 7, 1.2, .7),
             cukil(seed + 2, x0, y0, x1, y1, int(luas / 320 * rapat), pusat, '#3E2718', 5, 1.1, .6)]
    if rim:   # salinan garis luar digeser ke kiri-bawah: menyisakan sabit cahaya di kanan atas
        dalam.append(('', f'<g transform="translate(-2.4 2.4)"><path d="{d}" fill="none" stroke="{BULU_R}" stroke-width="1.6" opacity=".75"/></g>'))
    return jepit(p, d, *dalam)


def jumbai(titik, warna=BULU, p=3.4):
    """ujung bulu yang mencuat di tepi siluet: daftar (x, y, sudut derajat)"""
    out = []
    for x, y, s in titik:
        r = math.radians(s)
        ux, uy, vx, vy = math.cos(r), math.sin(r), -math.sin(r), math.cos(r)
        out.append(f'M{n(x - vx * 2.6 - ux)},{n(y - vy * 2.6 - uy)} L{n(x + ux * p + vx * 1.2)},{n(y + uy * p + vy * 1.2)} L{n(x + vx * 2.6 - ux)},{n(y + vy * 2.6 - uy)} Z')
    return isi_(' '.join(out), warna)


def cakar(x, y, s=1.0, sudut=0):
    return putar(sudut, x, y, *[isi_(f'M{n(x + i * 4 * s)},{n(y - 1)} C{n(x + i * 4 * s - 3 * s)},{n(y)} {n(x + i * 4 * s - 4 * s)},{n(y + 1.6)} '
                                    f'{n(x + i * 4 * s - 4.4 * s)},{n(y + 3 * s)} C{n(x + i * 4 * s - 1.5 * s)},{n(y + 2.4 * s)} {n(x + i * 4 * s + s)},{n(y + 1)} {n(x + i * 4 * s + 1.4 * s)},{n(y)} Z',
                                    '#E6D5B4') for i in range(3)])


def telinga(x, y, r, sudut=0, p='e'):
    d = halus([(x - r, y + r * .7), (x - r * .9, y - r * .5), (x, y - r * 1.05), (x + r * .92, y - r * .55), (x + r, y + r * .7), (x, y + r)])
    return putar(sudut, x, y + r, isi_(d, BULU),
                 jepit(p, d, elips(x - r * .5, y + r * .6, r, r, BULU_G, .8), garis(halus([(x - r * .1, y - r * .95), (x + r * .8, y - r * .5), (x + r, y + r * .4)], False), BULU_R, 1.8, .8)),
                 elips(x - r * .08, y + r * .08, r * .5, r * .55, '#4A2E1E'), elips(x - r * .02, y + r * .22, r * .3, r * .32, '#A8765A', .85))


def bayang_tanah(cx, rx, p='z'):
    return kabut(p, cx, 100, rx, 7, '#22301F', .6)


def beruang(nama, *bagian):
    tulis('beruang-' + nama, 200, 110, *bagian)


# ---- pose santai: meringkuk di atas perut, dagu di kaki depan, kepala di kiri ----
_badan_t = halus([(62, 98), (58, 72), (72, 52), (96, 40), (122, 36), (148, 42), (169, 58), (178, 78), (176, 94), (164, 100), (130, 101), (96, 100)])
beruang('tidur-badan',
        bayang_tanah(112, 84),
        jumbai([(80, 47.5, -125), (92, 42, -112), (130, 36.5, -80), (141, 39, -66), (163, 52.5, -42), (175, 68, -15), (177.5, 83, 5)]),
        berbulu('b', _badan_t, (56, 34, 180, 102), (116, 96), 31),
        # paha belakang dan telapak
        garis('M118,97 C114,78 128,64 146,64 C162,66 172,78 170,92', BULU_G, 3, .85),
        garis('M121,93 C119,79 131,68 146,68', BULU_R, 1.4, .7),
        berbulu('f', halus([(104, 99), (108, 91), (122, 89), (142, 91), (152, 97), (142, 101), (116, 102)]), (104, 89, 152, 102), (130, 110), 41, BULU_T, False),
        elips(112, 97, 4.5, 3.2, '#4A2E1E'), cakar(105, 95, .8),
        # ekor kecil
        berbulu('k', halus([(171, 80), (180, 80), (184, 87), (178, 93), (170, 90)]), (170, 78, 185, 94), (170, 86), 51, BULU_G, False))

_kepala_t = halus([(34, 82), (38, 66), (50, 55), (68, 52), (85, 57), (95, 70), (94, 86), (84, 96), (64, 98), (46, 96), (36, 92)])
_lengan_t = halus([(26, 98), (32, 90), (48, 88), (70, 92), (82, 98), (70, 101), (40, 102)])
beruang('tidur-kepala',
        berbulu('h', _kepala_t, (32, 50, 97, 99), (66, 84), 61, rapat=.8),
        garis('M93,66 C99,76 98,88 89,96', BULU_G, 2.6, .7),
        berbulu('l', _lengan_t, (24, 87, 83, 102), (52, 112), 71, BULU_T, False),
        garis('M30,97 C36,91 54,89 70,93', BULU_R, 1.4, .8),
        cakar(30, 97, .85),
        # moncong menumpu di kaki
        isi_(halus([(19, 87), (24, 78), (38, 74), (52, 78), (55, 88), (46, 93), (28, 93)]), MONCONG),
        isi_(halus([(24, 88), (36, 91), (52, 87), (46, 93), (28, 93)]), '#9C7450'),
        isi_('M17,84 C17,79 22,77 27,78 C31,79 31,83 28,86 C26,88 24,89 22,88 C19,87 17,86 17,84 Z', HIDUNG),
        elips(24.5, 80.4, 2.6, 1.2, '#8A6A55', .9),
        garis('M23,88 C25,91 30,92 35,90', HIDUNG, 1.3, .8),
        # mata terpejam
        garis('M48,73 C51,77 56,77 59,73', HIDUNG, 2.2), garis('M47,68 C51,65 56,65 60,68', BULU_G, 2, .8),
        garis('M49,75.5 L47.6,77.6 M53.5,76.6 L53.3,79', HIDUNG, 1, .8))
beruang('tidur-telinga-jauh', telinga(56, 55, 8.5, -22, 'e'))
beruang('tidur-telinga', telinga(82, 57, 10, 12, 'e'))
beruang('tidur-telinga-kedut', telinga(82, 57, 10, 32, 'e'))

# ---- pose duduk (kerja, selesai, masalah): menghadap kiri, pantat berat di kanan ----
_duduk = halus([(84, 98), (78, 80), (84, 58), (96, 46), (114, 42), (134, 50), (148, 68), (154, 86), (148, 98), (128, 101), (104, 101)])
_paha = halus([(70, 97), (76, 86), (92, 82), (114, 84), (126, 92), (122, 100), (96, 102), (76, 101)])
beruang('duduk-badan',
        bayang_tanah(108, 62),
        # kaki jauh
        berbulu('j', halus([(56, 98), (62, 91), (76, 90), (88, 96), (80, 101), (62, 101)]), (56, 90, 88, 101), (72, 110), 81, BULU_G, False),
        cakar(60, 98, .75),
        jumbai([(133, 49.5, -52), (143, 60.5, -36), (151, 75, -18), (153.5, 89, 4), (86, 56, -150)]),
        berbulu('b', _duduk, (76, 40, 156, 102), (110, 96), 91),
        garis('M86,62 C82,74 84,86 90,94', '#A87A52', 6, .35),
        berbulu('p', _paha, (68, 80, 128, 103), (104, 112), 101, rim=False),
        garis('M76,87 C90,80 112,81 125,91', BULU_R, 1.8, .85),
        elips(75, 96, 6.5, 5, '#A98264'), elips(75, 96.5, 4, 3, '#4A2E1E'), cakar(70, 92, .7, 24))

_kepala_d = halus([(66, 40), (72, 24), (86, 17), (104, 18), (116, 27), (119, 42), (111, 55), (96, 59), (80, 56), (70, 50)])
beruang('duduk-kepala',
        kabut('b', 98, 56, 26, 9, BULU_G, .8),
        jumbai([(70, 45, 150), (73, 51, 135), (114, 52, 40), (117.5, 46, 15)]),
        berbulu('h', _kepala_d, (64, 14, 121, 60), (92, 44), 111, rapat=.8),
        # moncong
        isi_(halus([(47, 43), (54, 35), (68, 34), (80, 39), (82, 49), (72, 55), (56, 53), (48, 49)]), MONCONG),
        isi_(halus([(52, 49), (66, 51), (81, 47), (72, 55), (56, 53)]), '#9C7450'),
        isi_('M45,43 C45,37 50,35 55,36 C59,37 60,40 58,43 C56,46 53,47 50,46.5 C47,46 45,45 45,43 Z', HIDUNG),
        elips(52.5, 38.4, 2.8, 1.3, '#8A6A55', .9))
beruang('duduk-telinga-jauh', telinga(80, 19, 8.5, -20))
beruang('duduk-telinga', telinga(109, 20, 9.5, 18))
beruang('duduk-telinga-kedut', telinga(109, 20, 9.5, 38))

beruang('mata', elips(76, 34.5, 4.6, 4.3, '#FBF3E0'), elips(91.5, 34, 4, 3.8, '#FBF3E0', .0),
        garis('M70.5,30.5 C73,28 79,28 82,30.5', BULU_G, 2, .9))
beruang('pupil', bulat(75.4, 34.8, 2.9, HIDUNG), bulat(76.6, 33.6, 1, '#FFFFFF'))
beruang('kelopak', elips(76, 34.5, 5, 4.7, BULU), garis('M71.5,35 C74,37.5 78,37.5 80.5,35', HIDUNG, 2))
beruang('mata-senang', garis('M71,36 C73,31 79,31 81,36', HIDUNG, 2.6), garis('M70,29 C73,26 79,26 82,29', BULU_G, 1.8, .9),
        elips(83, 45, 4.5, 3, '#D9785A', .55))
beruang('mulut', garis('M55,50.5 C59,53 64,53 68,51', HIDUNG, 1.5, .85))
beruang('mulut-senang', isi_('M55,49.5 C60,52 67,52 71,49 C70,56 66,58.5 62,58 C58,57.5 56,54 55,49.5 Z', HIDUNG),
        isi_('M59,55.5 C62,53.5 66,53.5 68,55 C66,58 62,58.5 59,55.5 Z', '#D9785A'))
beruang('cemas', garis('M70,27.5 C74,28 79,26 82,22.5', HIDUNG, 2.4),
        garis('M55,53 C58,50 62,53.5 66,50.5', HIDUNG, 1.6),
        isi_('M125,22 C128,27 130,30 127,32 C124,33 122,30 123,27 Z', '#8FC1D0'))


def lengan(p, titik, lebar_kotak, pusat, seed, warna=BULU):
    d = halus(titik)
    return susun(garis(d, BULU_G, 2.6, .9), berbulu(p, d, lebar_kotak, pusat, seed, warna, False))


# kerja: dua tangan memegang joran, tali ke pelampung
beruang('lengan-pancing',
        garis('M90,76 C64,66 40,48 12,30', '#4C3726', 2.8), garis('M90,76 C64,66 40,48 12,30', '#C9A06A', 1, .9),
        garis('M12,30 C10,50 11,72 16,93', '#F4F6EE', .9, .95),
        bulat(77.5, 70.5, 4.6, '#4C3726'), bulat(77.5, 70.5, 1.8, '#C9A06A'),
        lengan('a', [(108, 60), (114, 72), (104, 82), (90, 84), (76, 80), (73, 72), (82, 70), (96, 68), (100, 60)], (72, 58, 115, 85), (100, 56), 121, BULU_T),
        garis('M80,83 C92,87 108,82 113,72', BULU_R, 1.4, .7),
        cakar(73, 75, .7, 18))
beruang('pelampung',
        garis('M5,97 C10,100 24,100 29,97', '#F1F6F0', 1.3), garis('M0,101 C10,105 24,105 34,101', '#F1F6F0', 1, .7),
        isi_('M11,93 C11,89 13.5,87 16,87 C18.5,87 21,89 21,93 Z', '#B5432F'),
        isi_('M11,93 L21,93 C21,96 18.5,98 16,98 C13.5,98 11,96 11,93 Z', '#F7F4EA'),
        garis('M16,87 L16,82', '#4C3726', 1.6))

# selesai: ikan diangkat tinggi dengan satu tangan, tangan lain ikut
_ikan = 'M24,30 C30,18 48,15 60,24 C64,21 70,17 74,18 C71,24 71,31 74,37 C68,37 64,34 60,31 C50,40 32,40 24,30 Z'
beruang('lengan-ikan',
        lengan('v', [(112, 68), (92, 70), (70, 66), (48, 56), (38, 48), (48, 44), (64, 54), (88, 58), (110, 58)], (36, 42, 114, 72), (80, 30), 131, BULU_G),
        putar(34, 26, 34, geser(-19, 7,
              isi_(_ikan, '#8FB4C2'), jepit('i', _ikan, isi_('M20,30 C34,36 52,34 62,28 L78,40 L20,44 Z', '#E8EEE8'),
                                            isi_('M22,24 C34,16 52,16 62,25 L62,19 L20,14 Z', '#5F8496'),
                                            garis('M42,22 C46,27 46,32 42,36 M50,22 C54,27 54,31 50,35', '#5F8496', 1.2, .8)),
              garis(_ikan, '#3E6070', 1.3, .9), bulat(31, 28, 2.4, '#FFFFFF'), bulat(31, 28, 1.3, TINTA),
              isi_('M42,18 C46,11 52,12 55,19 Z', '#5F8496'))),
        lengan('w', [(116, 80), (98, 82), (72, 74), (46, 60), (32, 54), (34, 44), (48, 46), (70, 58), (94, 62), (114, 64)], (30, 42, 118, 84), (76, 36), 141, BULU_T),
        garis('M50,60 C66,72 88,78 106,77', BULU_G, 1.6, .7),
        cakar(34, 47, .75, 30),
        garis('M10,15 L6,11 M22,10 L22,5 M34,13 L38,9', '#B9832E', 1.6, .9))

# masalah: satu tangan menggaruk puncak kepala, tangan lain di paha
beruang('lengan-garuk',
        lengan('r', [(100, 62), (104, 76), (92, 86), (76, 88), (70, 82), (78, 78), (90, 74), (90, 64)], (70, 60, 106, 89), (90, 56), 151, BULU_T),
        cakar(70, 84, .65, 10),
        # siku mencuat ke kanan, lengan bawah ramping naik ke puncak kepala
        lengan('s', [(118, 66), (132, 56), (137, 47), (130, 36), (117, 22), (106, 13), (97, 13), (95, 21), (103, 24), (112, 31), (121, 44), (112, 56)], (93, 11, 139, 68), (112, 46), 161, BULU_T),
        garis('M109,15 C120,24 132,36 136,46', BULU_R, 1.6, .9),
        garis('M121,44 C116,50 112,56 108,60', BULU_G, 2, .8),
        cakar(97, 18, .75, -20),
        garis('M90,11 L85,8 M96,7 L94,2 M104,6 L106,1', HIDUNG, 1.5, .7))

# ---- sepi: meringkuk membelakangi, hanya punggung, sebelah mata terpejam di balik bahu ----
_pung = halus([(52, 99), (54, 74), (68, 54), (92, 42), (118, 40), (144, 48), (163, 66), (170, 86), (164, 99), (130, 101), (90, 101)])
beruang('sepi',
        bayang_tanah(110, 76),
        telinga(63, 56, 9, -30), telinga(93, 45, 10, -6, 'f'),
        jumbai([(114, 40.5, -88), (130, 43, -72), (151, 53, -48), (165, 71, -20), (169.5, 88, 6)]),
        berbulu('b', _pung, (50, 38, 172, 102), (108, 100), 171),
        garis('M56,75 C68,60 90,60 100,72 C108,82 108,92 104,99', BULU_G, 3, .85),
        garis('M60,72 C72,62 88,63 97,73', BULU_R, 1.4, .6),
        garis('M112,46 C126,58 134,76 134,96', BULU_G, 2, .5),
        garis('M59,81 C62,85 68,85 71,81', HIDUNG, 2),
        isi_(halus([(46, 90), (52, 85), (62, 88), (64, 97), (54, 100), (46, 97)]), MONCONG),
        bulat(48.5, 90, 3, HIDUNG),
        berbulu('k', halus([(158, 82), (170, 82), (174, 90), (167, 96), (157, 92)]), (156, 80, 176, 97), (156, 89), 181, BULU_G, False))


# ================= menu kiri: kulit birch pucat =================
BIRCH, REDUP_MENU = '#D9DDD2', '#4C5B52'
tulis('menu-alas', 64, 400, isi_('M0,0 L64,0 L64,400 L0,400 Z', BIRCH), lar=True)
tulis('menu-tepi', 3, 24, isi_('M0,0 L3,0 L3,24 L0,24 Z', '#C5CCBF'), isi_('M2,0 L3,0 L3,24 L2,24 Z', '#7F9488'))
tulis('menu-kaki', 220, 70,
      geser(0, 0, deret(10, 70, 70, 22, 44, 13, PINUS, 33, .09), deret(72, 150, 72, 12, 24, 15, PINUS, 34, .08), deret(150, 215, 70, 26, 52, 15, PINUS, 35, .09)))
# garis lentisel di samping judul grup
tulis('menu-lentisel', 40, 6,
      *[isi_(f'M{x},3 C{x + w * .3},{3 - h} {x + w * .7},{3 - h} {x + w},3 C{x + w * .7},{3 + h} {x + w * .3},{3 + h} {x},3 Z', '#7F9488')
        for x, w, h in ((1, 13, 1.6), (18, 5, 1.2), (27, 9, 1.4))])
tulis('menu-garis', 14, 4, isi_(kotak(1, 1, 8, 2, 1), '#7F9488', .6))
tulis('menu-logo', 18, 22, pinus(9, 22, 21, 16, PINUS))


def _sungai(x0, y0, x1, y1):
    w, h = x1 - x0, y1 - y0
    return (f'M{n(x0 + 16)},{n(y0 + 1)} C{n(x0 + w * .3)},{n(y0 - 1)} {n(x0 + w * .7)},{n(y0 + 1.5)} {n(x1 - 20)},{n(y0)} '
            f'C{n(x1 - 7)},{n(y0 + 1)} {n(x1)},{n(y0 + h * .28)} {n(x1)},{n(y0 + h * .55)} C{n(x1 - 1)},{n(y0 + h * .86)} {n(x1 - 9)},{n(y1)} {n(x1 - 24)},{n(y1)} '
            f'C{n(x0 + w * .65)},{n(y1 + 1.5)} {n(x0 + w * .35)},{n(y1 - 1)} {n(x0 + 18)},{n(y1)} '
            f'C{n(x0 + 6)},{n(y1 - 1)} {n(x0)},{n(y0 + h * .76)} {n(x0)},{n(y0 + h * .48)} C{n(x0 + 1)},{n(y0 + h * .2)} {n(x0 + 6)},{n(y0 + 1)} {n(x0 + 16)},{n(y0 + 1)} Z')


def _batu_menu(x0, y0, x1, y1):
    d = _sungai(x0, y0, x1, y1)
    return susun(geser(0, 3, isi_(d, '#22302A', .2)), isi_(d, PINUS),
                 jepit('p', d, isi_(f'M{n(x0)},{n(y1 - 8)} C{n(x0 + (x1 - x0) * .4)},{n(y1 - 4)} {n(x0 + (x1 - x0) * .7)},{n(y1 - 9)} {n(x1)},{n(y1 - 14)} L{n(x1)},{n(y1 + 4)} L{n(x0)},{n(y1 + 4)} Z', '#263D31', .7)),
                 garis(f'M{n(x0 + 17)},{n(y0 + 3.4)} C{n(x0 + (x1 - x0) * .35)},{n(y0 + 2)} {n(x0 + (x1 - x0) * .7)},{n(y0 + 3.6)} {n(x1 - 20)},{n(y0 + 2.6)}', '#6F9180', 1.3, .8))


# penanda menu aktif (selebar menu, di bawah tulisan)
tulis('menu-penanda', 206, 46, _batu_menu(3, 4, 203, 40))
_tmb = kotak(5, 6, 196, 36, 14)
tulis('menu-tombol-sentuh', 206, 48, isi_(_tmb, '#22302A', .07))
tulis('menu-tombol-tekan', 206, 48, isi_(_tmb, '#22302A', .14))
tulis('menu-tombol-fokus', 206, 48, garis(kotak(4, 5, 198, 38, 15), '#8A5A12', 2))
_tc = kotak(8, 6, 40, 36, 14)
tulis('menu-ciutombol-sentuh', 56, 48, isi_(_tc, '#22302A', .07))
tulis('menu-ciutombol-tekan', 56, 48, isi_(_tc, '#22302A', .14))
tulis('menu-ciutombol-aktif', 56, 48, _batu_menu(8, 6, 48, 40))
tulis('menu-ciutombol-fokus', 56, 48, garis(kotak(7, 5, 42, 38, 15), '#8A5A12', 2))
for nama, latar in (('diam', '#EEF0E8'), ('sentuh', '#F7F4EA'), ('tekan', '#C9CFC2')):
    tulis('menu-ciut-' + nama, 34, 36,
          isi_(kotak(3, 6, 28, 28, 10), '#22302A', .2), isi_(kotak(3, 4, 28, 28, 10), latar), garis(kotak(3, 4, 28, 28, 10), '#7F9488', 1),
          garis('M20,12 L14,18 L20,24', '#22302A', 2.4))
tulis('menu-ciut-fokus', 34, 36, garis(kotak(1, 2, 32, 32, 11), '#8A5A12', 2))

# ikon menu 22x22, garis bulat; dua warna
IKON = {
    'beranda': ['M3,11 L11,4 L19,11', 'M5.5,10 L5.5,18.5 L16.5,18.5 L16.5,10', 'M9.5,18.5 L9.5,13.5 L12.5,13.5 L12.5,18.5'],
    'antrian': ['M4,5.5 L18,5.5', 'M4,11 L18,11', 'M4,16.5 L12,16.5', 'M15.5,14.5 L18.5,16.5 L15.5,18.5'],
    'pola': ['M8,3.5 L3,7 L5,11 L7,10 L7,18.5 L15,18.5 L15,10 L17,11 L19,7 L14,3.5 C13,6 9,6 8,3.5 Z'],
    'mockup': [kotak(3.5, 4.5, 15, 13, 2), 'M4.5,16 L9,11 L12,14 L14,12 L17.5,15.5', 'M14,8 L14.1,8'],
    'po': [kotak(3.5, 5, 15, 13.5, 2), 'M3.5,9.5 L18.5,9.5', 'M7.5,3 L7.5,6.5', 'M14.5,3 L14.5,6.5', 'M8,14 L10,16 L14,12.5'],
    'vector': ['M11,3 L16.5,11 L13.5,18.5 L8.5,18.5 L5.5,11 Z', 'M11,3 L11,10.5', 'M11,10.6 C9.4,10.6 9.4,13.4 11,13.4 C12.6,13.4 12.6,10.6 11,10.6 Z'],
    'upscale': ['M4,12 L4,18 L10,18', 'M12,4 L18,4 L18,10', 'M5,17 L17,5'],
    'konversi': ['M4,8 L17,8 L13.5,4.5', 'M18,14 L5,14 L8.5,17.5'],
    'toko': ['M3.5,9 L5,4 L17,4 L18.5,9 C18,12 14,12 13.5,9 C13,12 9,12 8.5,9 C8,12 4,12 3.5,9 Z', 'M5,11.5 L5,18.5 L17,18.5 L17,11.5'],
    'tampilan': ['M11,3.5 C6,3.5 3.5,7 3.5,11 C3.5,15.5 7,18.5 11,18.5 C13.5,18.5 13,16 12.5,15 C12,13.5 13,12.5 15,13 C17,13.5 18.5,12.5 18.5,10.5 C18.5,6.5 15.5,3.5 11,3.5 Z',
                 'M7.5,10 L7.6,10', 'M10,7 L10.1,7', 'M14,7.8 L14.1,7.8'],
    'lapor': ['M4,5 C4,4 5,4 6,4 L16,4 C17,4 18,4 18,5 L18,13 C18,14 17,14 16,14 L10,14 L6,18 L6,14 C5,14 4,14 4,13 Z', 'M11,7 L11,9.5', 'M11,11.6 L11,11.7'],
    'tentang': [kotak(3, 3, 16, 16, 8), 'M11,10 L11,15', 'M11,7 L11,7.1'],
}
for nama, ds in IKON.items():
    for akhiran, warna in (('diam', TINTA), ('aktif', KERTAS)):
        tulis(f'ikon-{nama}-{akhiran}', 22, 22, *[garis(d, warna, 1.8) for d in ds])

# ================= panel: kertas peta =================
# 9-slice 24 24 26 24; bidang melampaui kotak panel 6 px di tiap sisi
for nama, dasar in (('biasa', KERTAS), ('layar', '#F9F8F2')):
    kertas_ = kotak(6, 5, 84, 80, 7)
    tulis('panel-' + nama, 96, 96,
          isi_(kotak(6, 9, 84, 80, 7), '#2F4A3C', .2),
          isi_(kertas_, dasar),
          garis(kertas_, '#7F9488', 1), slice_='24 24 26 24')

# ================= kotak gambar: kain tenda pada dua tiang =================
for nama, kain, lipat, garis_kain in (('diam', '#EFEADA', '#E2DBC4', '#A79C7A'), ('sentuh', '#F7F1DC', '#EBE1C2', '#B9832E'), ('tekan', '#E6E0CB', '#D8D0B6', '#8A7F5E')):
    kn = 'M8,9 C24,12 56,12 72,9 C70,30 70,52 74,73 C52,70 28,70 6,73 C10,52 10,30 8,9 Z'
    tulis('tenda-' + nama, 80, 80,
          isi_('M9,12 C26,15 56,15 73,12 L76,76 C52,73 28,73 8,76 Z', '#2F4A3C', .13),
          isi_(kn, kain),
          jepit('k', kn, isi_('M0,0 L16,8 C15,30 15,54 17,80 L0,80 Z', lipat), isi_('M80,0 L64,8 C65,30 65,54 63,80 L80,80 Z', '#FBF8EC', .8)),
          garis(kn, garis_kain, 1.2, .9),
          *[susun(garis(f'M{x},6 L{x},76', '#4C3322', 5), garis(f'M{x + 1},7 L{x + 1},75', '#A9794E', 1.8), bulat(x, 5.5, 3, KAYU)) for x in (7, 73)],
          garis('M7,9 C28,13 52,13 73,9', '#6E4A30', 1.6), slice_='26 26 26 26')
tulis('tenda-puncak', 40, 18,
      garis('M10,16 L28,3 M30,16 L12,3', '#4C3322', 3.6), garis('M11,15 L27,3.6 M29,15.4 L13,3.6', '#A9794E', 1.2), bulat(20, 9.6, 3, MADU), bulat(21, 8.6, 1, '#FBE3A8'))
tulis('tenda-bingkai', 48, 48,
      isi_(kotak(2, 3, 44, 44, 7), '#2F4A3C', .15), isi_(kotak(1, 1, 44, 44, 7), '#FBFAF4'), garis(kotak(1, 1, 44, 44, 7), '#A89C7C', 1),
      garis(kotak(5, 5, 36, 36, 4), '#DCD5BE', 1), slice_='12 12 12 12')
tulis('tenda-fokus', 80, 80, garis(kotak(2, 2, 76, 76, 9), '#8A5A12', 2.2), slice_='26 26 26 26')
tulis('ikon-baju', 48, 48,
      isi_('M16,8 L6,14 L10,24 L15,22 L15,41 C21,43 29,43 35,41 L35,22 L40,24 L44,14 L34,8 C32,14 18,14 16,8 Z', '#8FAB9A'),
      isi_('M26,13 C30,12.6 33,11 34,8 L44,14 L40,24 L35,22 L35,41 C32,42 29,42.4 26,42.5 Z', '#A7C0B0'),
      garis('M16,8 L6,14 L10,24 L15,22 L15,41 C21,43 29,43 35,41 L35,22 L40,24 L44,14 L34,8 C32,14 18,14 16,8 Z', PINUS, 2),
      pinus(25, 33, 13, 11, PINUS))
tulis('kotak-daun', 30, 18, isi_('M2,10 C7,2 18,1 27,5 C23,13 12,17 2,10 Z', '#5F8A4E'), garis('M1,10 C10,10 18,8 25,6', '#2F4A3C', 1.2))

# ================= jalur: label kertas bertali =================
_lb = 'M14,3 L92,3 C95,3 97,5 97,8 L97,26 C97,28 95,30 92,30 L14,30 L4,19 C3,17 3,15 4,13 Z'
tulis('jalur', 100, 34,
      geser(0, 1.6, isi_(_lb, '#2F4A3C', .16)), isi_(_lb, '#FBF9F0'), garis(_lb, '#A89C7C', 1, .9), slice_='10 8 10 22')
tulis('jalur-tali', 22, 30,
      bulat(12, 16, 3.6, '#A89C7C'), bulat(12, 16, 2.1, '#E4EBE2'),
      garis('M12,16 C6,12 2,7 4,3 C6,0 10,3 8,8 C7,11 4,13 1,14', '#8F6A45', 1.5))

# ================= pemisah, lencana =================
tulis('pemisah', 48, 14,
      *[isi_(f'M{x},{y} C{x + w * .3},{y - h} {x + w * .7},{y - h} {x + w},{y} C{x + w * .7},{y + h} {x + w * .3},{y + h} {x},{y} Z', c)
        for x, y, w, h, c in ((2, 7, 13, 1.8, '#8F7A5C'), (19, 6, 5, 1.3, '#B4A283'), (28, 8, 10, 1.5, '#9C8868'), (41, 7, 4, 1.1, '#B4A283'))])
_ln = 'M3,4 C24,2 56,3 77,3 C79,8 78,11 80,14 C78,18 79,21 77,25 C54,26 26,25 3,25 C2,20 3,17 1,14 C3,11 2,8 3,4 Z'
tulis('lencana', 82, 30,
      geser(0, 1.6, isi_(_ln, '#2F4A3C', .25)), isi_(_ln, KAYU), garis('M6,4.6 C30,3.4 55,4.4 74,4.4', '#A77C52', 1.1), slice_='10 12 10 12')

# ================= pesan: kertas tertancap ranting =================
for nama, dasar, tepi, aksen in (('biasa', '#FBF9F0', '#A89C7C', '#5F8A4E'), ('masalah', '#FBEDE4', '#B4603F', '#B4532F')):
    kt = 'M4,5 C24,3 44,6 60,4 C62,18 61,36 62,52 C44,50 22,54 3,51 C4,36 2,20 4,5 Z'
    tulis('pesan-' + nama, 66, 58,
          geser(1, 2.4, isi_(kt, '#2F4A3C', .16)), isi_(kt, dasar), garis(kt, tepi, 1, .85),
          jepit('k', kt, isi_('M0,0 L8,0 L8,58 L0,58 Z', aksen)), slice_='14 14 14 14')
tulis('pesan-ranting', 40, 30,
      geser(1, 2, garis('M6,24 L32,6', '#1F3329', 4, .2)),
      garis('M6,24 C14,20 22,12 33,5', '#5A3D29', 3.6), garis('M18,16 C18,10 16,7 13,5', '#5A3D29', 2.2),
      garis('M9,22 C16,19 24,12 31,6', '#A9794E', 1.1),
      isi_('M13,5 C8,1 3,3 2,8 C7,10 11,9 13,5 Z', '#5F8A4E'), bulat(23, 13, 2.6, '#8F6A45'))
tulis('pesan-daun', 34, 34,
      isi_('M5,29 C3,17 10,6 29,4 C30,12 27,14 30,17 C26,27 16,32 5,29 Z', '#C0602F'),
      isi_('M5,29 C3,17 10,6 29,4 C22,14 14,22 5,29 Z', '#D98845'),
      garis('M2,32 C10,24 18,16 27,7 M13,21 L12,14 M18,16 L25,17', '#7A2F18', 1.4))

# ================= progres: jalan batu pijakan menuju sarang =================
tulis('progres-jalan', 262, 56,
      isi_('M4,40 C40,30 74,46 112,40 C150,32 180,42 212,32 C230,27 250,30 258,36 C244,48 216,46 190,50 C150,56 116,50 80,54 C50,56 14,52 4,40 Z', '#C3D3CB'),
      _rumput(8, 36, 9, '#6D8A66', 6), _rumput(88, 34, 8, '#6D8A66', 7), _rumput(160, 30, 9, '#6D8A66', 8))
tulis('progres-batu', 24, 18,
      elips(12, 11.5, 11, 6, '#4F6358', .35), elips(12, 9, 10.5, 6, '#8CA096'), elips(13, 7.6, 7.5, 3.6, '#A9BAB0'), elips(12, 9, 10.5, 6, '#FFFFFF', 0))
tulis('progres-batu-nyala', 24, 18,
      elips(12, 11.5, 11, 6, '#7A5212', .4), elips(12, 9, 10.5, 6, '#C98D24'), elips(12.6, 7.8, 9, 4.6, MADU), elips(15, 6.6, 4, 1.8, '#FBE3A8'))
_pos = [garis('M30,62 L24,108 M66,62 L72,108 M30,70 L68,98 M66,70 L28,98', '#4C3726', 5),
        isi_(kotak(16, 56, 66, 8, 1.5), '#5A3D29'), isi_(kotak(24, 30, 48, 28, 1), KAYU), garis('M24,39 L72,39 M24,49 L72,49', '#53371F', 1.4),
        isi_(kotak(33, 36, 19, 16, 1), '#33473D'), isi_(kotak(56, 37, 10, 21, 1), '#4C3726'),
        isi_('M12,33 L44,10 C47,8 51,8 54,10 L86,33 C87,36 84,37 80,36 L18,36 C13,37 11,35 12,33 Z', PINUS),
        isi_('M54,10 L86,33 C87,36 84,37 80,36 L68,36 L47,9 C50,8 52,9 54,10 Z', '#416150'),
        garis('M16,56 L16,48 L82,48 L82,56 M28,48 L28,56 M70,48 L70,56', '#5A3D29', 2)]
tulis('progres-pos', 58, 66, elips(29, 63, 27, 3.5, '#2F4A3C', .2), ('', '<g transform="scale(.58)">' + susun(*_pos)[1] + '</g>'))
tulis('progres-lampu', 58, 66,
      kabut('k', 25, 26, 24, 20, '#FFD98A', .9),
      ('', '<g transform="scale(.58)">' + susun(isi_(kotak(33, 36, 19, 16, 1), '#FFD47A'), garis('M42.5,36 L42.5,52 M33,44 L52,44', '#8A6141', 1.8))[1] + '</g>'))

print('b-*.svg:', len(list(umum.ASET.glob('b-*.svg'))))

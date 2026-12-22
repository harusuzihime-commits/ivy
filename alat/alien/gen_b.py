"""Aset Grup B tema "Stasiun Alien" (awalan b-): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.

    py -3.12 alat/alien/gen_b.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from umum import (BATA, FAJAR, HANGAT, KERTAS, KORAL, KUNING, LANGIT, MASALAH, MINT, NILA, PERAK, TEAL, TINTA,
                  batu_bulan, bayangan, bayangan_bulat, bintik, bulat, busur_d, elips, elips_d, enamel, garis, isi_,
                  jepit, kotak, kubah, lg, lingkar, lingkaran_tanaman, n, perak, perak_bulat, piring, planet, putar,
                  rg, simpan, sinar, susun)


def tulis(nama, w, h, *bagian, slice_=None):
    d, i = susun(*bagian)
    simpan('b-' + nama, w, h, i, d, slice_=slice_)


def kosong():
    return '', ''


def bentuk(d, warna, tepi=None, tebal=1.2, op=1.0):
    t = f' stroke="{tepi}" stroke-width="{n(tebal)}" stroke-linejoin="round" stroke-linecap="round"' if tepi else ''
    return '', f'<path d="{d}" fill="{warna}" opacity="{n(op)}"{t}/>'


def bidang(i, stops, d, x1=0, y1=0, x2=0, y2=1, tepi=None, tebal=1.2):
    """bentuk bergradasi"""
    t = f' stroke="{tepi}" stroke-width="{n(tebal)}" stroke-linejoin="round"' if tepi else ''
    return lg(i, stops, x1, y1, x2, y2), f'<path d="{d}" fill="url(#{i})"{t}/>'


def persegi(x, y, w, h, warna, op=1.0):
    return isi_(f'M{n(x)},{n(y)} L{n(x + w)},{n(y)} L{n(x + w)},{n(y + h)} L{n(x)},{n(y + h)} Z', warna, op)


# ================= latar: langit =================
# 9-irisan: 120 px atas rata (warna pita judul), tengah gradasi yang dimelarkan, bawah rata
for nama, atas, tengah, bawah in (('fajar', '#CDBDF2', '#EAC6DF', '#FFD9BC'), ('selesai', '#FFE9B0', '#FFDDB4', '#FFCBB0'),
                                  ('masalah', '#D9BCD0', '#D6B3C2', '#E2B9AE'), ('sepi', '#B9B4E4', '#C9B9E6', '#E7C6DA')):
    tulis('latar-langit-' + nama, 16, 400,
          persegi(0, 0, 16, 121, atas),
          (lg('g', [(0, atas), (.5, tengah), (1, bawah)], 0, 120, 0, 280, user=True), '<path d="M0,120 L16,120 L16,281 L0,281 Z" fill="url(#g)"/>'),
          persegi(0, 280, 16, 120, bawah), slice_='120 4 120 4')

tulis('latar-matahari', 180, 100,
      bulat(90, 100, 88, '#FFE9C4', .35), bulat(90, 100, 66, '#FFEFC9', .6),
      (lg('g', [(0, '#FFF9DE'), (1, '#FFDFA8')]), '<circle cx="90" cy="100" r="46" fill="url(#g)"/>'),
      persegi(30, 80, 120, 2.4, '#FFD9BC', .7), persegi(30, 89, 120, 3.6, '#FFD9BC', .8))

# bukit meja: ubin 640x150, tinggi di kedua tepi sama
_jauh = ('M0,112 C20,112 26,108 36,86 L48,66 C52,60 60,60 70,60 L118,60 C130,60 134,64 138,74 L152,100 C160,112 176,112 200,112 '
         'L250,108 C262,106 266,98 272,86 C278,74 284,72 294,72 L318,72 C330,72 334,78 340,92 C346,106 360,110 384,110 '
         'L420,106 C436,102 440,90 448,66 L458,40 C462,32 468,32 476,32 L494,32 C504,32 508,36 512,48 L528,92 C536,112 560,112 590,112 L640,112 L640,150 L0,150 Z')
_dekat = ('M0,130 C40,122 70,126 108,122 L140,104 C146,100 152,100 160,100 L204,100 C214,100 218,104 224,112 C238,130 280,128 330,132 '
          'C360,134 376,120 392,112 C398,108 404,108 412,108 L440,108 C452,108 456,114 464,122 C480,138 540,120 580,126 C606,130 622,132 640,130 L640,150 L0,150 Z')
tulis('latar-bukit', 640, 150,
      bidang('a', [(0, '#B7A0DA'), (1, '#D9AFCB')], _jauh),
      garis('M50,74 L134,74 M46,86 L142,86 M452,54 L515,54 M446,70 L520,70 M274,84 L338,84', '#F2D3E0', 2, .65))
tulis('latar-bukit-dekat', 930, 150,
      (lg('b', [(0, '#A87FC0'), (1, '#CD8FAE')]), f'<g transform="scale(1.453125,1)"><path d="{_dekat}" fill="url(#b)"/></g>'),
      garis('M200,112 L322,112 M567,118 L666,118', '#E6B7CC', 2, .7))

# tanah pasir koral: ubin 480x170 (ombak menyambung)
_a = random.Random(21)
_tanah = 'M0,26 C60,10 130,12 200,24 C270,36 330,30 380,18 C420,9 452,16 480,26 L480,170 L0,170 Z'
tulis('latar-pasir', 480, 170,
      bidang('a', [(0, '#F4B195'), (.3, '#E9997A'), (1, '#D9806C')], _tanah),
      garis('M0,26 C60,10 130,12 200,24 C270,36 330,30 380,18 C420,9 452,16 480,26', '#FFD9BC', 2.4, .9),
      isi_('M0,86 C80,66 150,70 230,88 C310,106 390,100 480,86 L480,170 L0,170 Z', '#DF8770', .55),
      isi_('M0,132 C90,118 190,124 260,136 C340,148 420,140 480,132 L480,170 L0,170 Z', '#D27464', .5),
      *[elips(_a.uniform(12, 468), _a.uniform(48, 164), _a.uniform(2, 5), _a.uniform(1, 2.2), '#B8606A', .28) for _ in range(30)],
      bintik('n', 2, 34, 476, 134, .004, 8, .7, .28, 1.6))


def tanaman(x, y, s, warna):
    """tanaman bohlam asing: batang lengkung, bohlam bundar"""
    out = []
    for dx, t, r, c in ((-12, 30, 7, warna[0]), (2, 46, 10, warna[1]), (15, 22, 6, warna[2])):
        cx, cy = x + dx * s, y - t * s
        out += [garis(f'M{n(x)},{n(y)} C{n(x)},{n(y - t * s * .5)} {n(cx)},{n(cy + t * s * .4)} {n(cx)},{n(cy)}', '#2E6F66', 2.6 * s),
                bulat(cx, cy, r * s, c), bulat(cx - r * s * .35, cy + r * s * .3, r * s * .25, '#FFFFFF', .8),
                garis(busur_d(cx, cy, r * s * .66, r * s * .66, 200, 320), '#FFFFFF', 1.2 * s, .55)]
    out += [isi_(f'M{n(x)},{n(y)} C{n(x - 8 * s)},{n(y - 10 * s)} {n(x - 20 * s)},{n(y - 8 * s)} {n(x - 24 * s)},{n(y - 1)} Z', '#3C8A7C'),
            isi_(f'M{n(x)},{n(y)} C{n(x + 8 * s)},{n(y - 12 * s)} {n(x + 18 * s)},{n(y - 10 * s)} {n(x + 23 * s)},{n(y - 1)} Z', '#2E6F66')]
    return susun(*out)


tulis('latar-tanaman', 70, 68, tanaman(36, 66, 1, ('#FF9C7A', '#E86F9A', '#8FE3B0')))
tulis('latar-tanaman-kecil', 40, 38, tanaman(21, 36, .55, ('#8FE3B0', '#FFE57A', '#E86F9A')))

# planet bercincin besar, lembut (jauh)
tulis('latar-planet', 136, 96,
      planet('p', 68, 48, 36, ('#FCE3E8', '#E9BEDD', '#B398D6'), True, -18, '#FFF3D0'))
tulis('latar-bulan', 34, 34,
      bulat(17, 17, 13, '#FFF6E6'), bulat(12, 13, 3, '#DCCBEA', .8), bulat(21, 21, 4.4, '#DCCBEA', .65), bulat(22, 10, 1.8, '#DCCBEA', .8),
      garis(busur_d(17, 17, 12.4, 12.4, -60, 60), '#B9A7DA', 1.2, .8))
tulis('latar-bulan-kecil', 18, 18, bulat(9, 9, 7, '#FFD9CC'), bulat(7, 7, 2, '#E7A9B4', .8), bulat(11, 12, 1.3, '#E7A9B4', .8))
tulis('latar-bintang', 60, 34,
      (lg('g', [(0, '#FFFFFF', 0), (1, '#FFFFFF', 1)], 4, 4, 48, 26, user=True), '<path d="M4,4 L49,24 L47,28 Z" fill="url(#g)"/>'),
      isi_('M49,20 L51,25 L56,26 L51,28 L49,33 L47,28 L42,26 L47,25 Z', '#FFFFFF'))
tulis('latar-spora', 22, 22,
      bulat(11, 11, 8, '#FFF8EC', .45), garis(lingkar(11, 11, 8), '#8570BC', 1, .55),
      garis(busur_d(11, 11, 5.4, 5.4, 110, 180), '#FFFFFF', 1.6, 1), bulat(13, 13, 1.8, '#8FE3B0', .9))

# ================= latar: halte Googie =================
# atap bumerang melayang; permukaan atas di y=12 (tempat Pip berdiri), ujung kiri terbang ke atas
_atap = ('M4,2 C22,10 40,12 70,12 L176,12 C184,12 188,15 188,19 C188,23 183,25 176,25 L84,26 C54,27 26,20 4,2 Z')
tulis('latar-halte-atap', 192, 52,
      # siku lengkung ke tiang tunggal di ujung kanan
      garis('M146,23 C160,28 172,36 178,48', '#6E668F', 5.4), garis('M146,23 C160,28 172,36 178,48', '#D6D0EC', 3),
      bidang('a', [(0, '#FFFDF6'), (.5, '#FFF3E2'), (1, '#F3D9CF')], _atap, tepi='#7A6AA8'),
      isi_('M20,12 C42,21 60,21 84,21 L184,20 C184,23 180,25 176,25 L84,26 C56,27 36,22 20,12 Z', '#14706A'),
      garis('M24,14.5 C44,22.5 62,23 86,23 L182,22.4', '#8FE3B0', 1.1, .9),
      garis('M74,14 L176,14', '#FFFFFF', 1.6, .95),
      bulat(104, 23.5, 1.7, '#FFE57A'), bulat(128, 23.3, 1.7, '#FFE57A'), bulat(152, 23.1, 1.7, '#FFE57A'))
tulis('latar-halte-tiang', 12, 40,
      persegi(2.5, 0, 7, 40, '#6E668F'),
      (lg('g', [(0, '#F0D8D4'), (.3, '#FFFFFF'), (.7, '#C3BEDB'), (1, '#A9A4C6')], 0, 0, 1, 0), '<path d="M3.4,0 L8.6,0 L8.6,40 L3.4,40 Z" fill="url(#g)"/>'))
# kaki tiang di tanah
tulis('latar-halte-kaki', 40, 26,
      elips(23, 22, 17, 3.6, TINTA, .18),
      bidang('a', [(0, '#E3DEF2'), (1, '#A59EC6')], 'M17,2 L23,2 C24,12 28,18 36,21 C32,25 8,25 4,21 C12,18 16,12 17,2 Z', tepi='#6E668F'),
      garis('M9,21 C16,23 24,23 31,21', '#14706A', 2.4))
tulis('latar-halte-papan', 30, 40,
      perak_bulat('a', 15, 20, 13.5), bulat(15, 20, 10.5, '#14706A'),
      planet('p', 15, 20, 5.2, cincin=True))

# titik muat (peron oval) dan peti kiriman
tulis('latar-peron', 92, 24,
      elips(48, 15, 42, 7, TINTA, .16),
      elips(46, 12, 42, 8.6, '#8C84AC'), elips(46, 10, 42, 8.4, '#E3DEF2'),
      elips(46, 10, 33, 6, '#F4B195'), garis(elips_d(46, 10, 24, 4.2), '#FFF8EC', 1.2, .9),
      bulat(12, 10.5, 1.8, '#FFE57A'), bulat(80, 10.5, 1.8, '#FFE57A'), bulat(46, 17, 1.8, '#FFE57A'))
tulis('latar-peti', 24, 22,
      bidang('a', [(0, '#FFE2B6'), (1, '#E9A06C')], kotak(2, 3, 20, 17, 4), tepi='#8A4B3A'),
      garis('M2.6,8 L21.4,8', '#8A4B3A', 1), persegi(9.4, 3.4, 5.2, 16.2, '#14706A'),
      bulat(12, 13.6, 2, '#FFF8EC'), garis('M4.6,17 L7,17', '#FFF8EC', 1.2, .9))

# tanda selesai di peron: lingkaran tanaman tipis (dipipihkan) mengelilingi peron
tulis('latar-lingkaran', 130, 40,
      garis(elips_d(65, 22, 56, 15), TEAL, 2.4, .9, '150 9 60 9'),
      garis(elips_d(65, 22, 47, 11.6), '#45A87C', 1.6, .9, '40 7'),
      elips(9, 22, 6, 2.6, TEAL), elips(121, 22, 6, 2.6, TEAL), elips(100, 34, 4, 1.8, TEAL), elips(30, 9.6, 4, 1.8, TEAL))


def kilat(x, y, r, warna):
    k = r * .28
    return isi_(f'M{n(x)},{n(y - r)} L{n(x + k)},{n(y - k)} L{n(x + r)},{n(y)} L{n(x + k)},{n(y + k)} L{n(x)},{n(y + r)} L{n(x - k)},{n(y + k)} L{n(x - r)},{n(y)} L{n(x - k)},{n(y - k)} Z', warna)


tulis('latar-kembang', 60, 60,
      *[garis(f'M{n(30 + 12 * c)},{n(30 + 12 * s)} L{n(30 + 22 * c)},{n(30 + 22 * s)}', w, 2.6, 1)
        for (c, s), w in zip(((1, 0), (.5, .87), (-.5, .87), (-1, 0), (-.5, -.87), (.5, -.87)), ('#B8432F', '#14706A') * 3)],
      *[bulat(30 + 17 * c, 30 + 17 * s, 2.2, '#FFF8EC') for c, s in ((.87, .5), (0, 1), (-.87, .5), (-.87, -.5), (0, -1), (.87, -.5))],
      kilat(30, 30, 8, '#FFFDF6'))

# ---------- piring terbang: badan, lampu menyala, sinar ----------
tulis('latar-piring', 92, 52, piring('f', 46, 3, 84))
tulis('latar-piring-mati', 92, 52, piring('f', 46, 3, 84, mati=True))
_u = 84 / 40
tulis('latar-piring-lampu', 92, 52,
      *[susun(bulat(46 + dx * _u, 3 + 13.5 * _u + dy * _u, 3.6 * _u, KUNING, .55),
              bulat(46 + dx * _u, 3 + 13.5 * _u + dy * _u, 1.7 * _u, '#FFF6BE'),
              bulat(46 + dx * _u - .8, 3 + 13.5 * _u + dy * _u + .8, .8 * _u, '#FFFFFF'))
        for dx, dy in ((-13.5, 4.6), (-5, 5.9), (5, 5.9), (13.5, 4.6))])
tulis('latar-sinar', 92, 68,
      sinar('z', 46, 0, 30, 84, 62, .9),
      garis('M31,1 L5,62 M61,1 L87,62', '#FFF6BE', 1.4, .9),
      elips(46, 62, 42, 5, '#FFF2B4', .75))


# ================= Pip: kurir bulat persik-mint =================
# semua bagian pada kanvas 80x84; pusat x=40, dasar kaki y=78
def pip(nama, *bagian):
    tulis('pip-' + nama, 80, 84, *bagian)


_GARIS = '#8A4152'
_badan = 'M40,22 C57,22 66,35 66,50 C66,65 56,73 40,73 C24,73 14,65 14,50 C14,35 23,22 40,22 Z'
pip('badan',
    (rg('a', [(0, '#FFE9D6'), (.5, '#FFC7A6'), (1, '#F29C8A')], .36, .62, .72), f'<path d="{_badan}" fill="url(#a)"/>'),
    jepit('k', _badan,
          # perut mint
          elips(40, 72, 19, 14, '#A8EBC6'), elips(40, 74.5, 15, 12, '#C4F2D8'),
          garis('M17,55 C24,68 33,72 42,72', HANGAT, 3, .8),
          garis('M48,25 C58,29 64,38 64.5,47', '#D9CCFF', 2.6, .9)),
    garis(_badan, _GARIS, 1.4, .9),
    garis(busur_d(40, 48, 22, 22, 205, 245), '#FFFFFF', 3, .85), bulat(31, 25.6, 1.3, '#FFFFFF', .85),
    # tali tas kurir + lencana planet kecil
    garis('M19,57 C28,66 46,68 61,60', '#14706A', 3.4),
    bulat(52, 65, 4.6, '#FFF8EC'), bulat(52, 65, 2.4, '#F08C6C'), garis(busur_d(52, 65, 4.2, 1.4, 0, 360, -20), '#14706A', 1))


def antena(tekuk=False):
    tangkai = 'M40,23 C40,16 37,12 45,12' if tekuk else 'M40,23 C40,17 37,14 40,8'
    cx, cy = (47, 13.5) if tekuk else (40, 7)
    return susun(garis(tangkai, _GARIS, 3.6), garis(tangkai, '#FFC7A6', 1.6),
                 (rg('m', [(0, '#E4FFF0'), (.55, '#8FE3B0'), (1, '#45A87C')], .36, .62, .75), f'<circle cx="{cx}" cy="{cy}" r="5.6" fill="url(#m)"/>'),
                 garis(lingkar(cx, cy, 5.6), '#2E7658', 1), bulat(cx - 1.8, cy + 1.6, 1.3, '#FFFFFF', .95))


pip('antena', antena())
pip('antena-tekuk', antena(True))
_kaki = lambda x, y: susun(elips(x, y, 8, 5, '#8FE3B0'), garis(elips_d(x, y, 8, 5), '#2E7658', 1.2), elips(x - 2, y + 1.4, 3, 1.4, '#D5FAE6'))
pip('kaki', _kaki(30, 74), _kaki(50, 74))
# duduk di bibir atap: kaki menjuntai di depan tepi
pip('kaki-duduk',
    garis('M31,68 C28,72 25,74 25,78 M49,68 C50,73 48,76 48,81', _GARIS, 6.4), garis('M31,68 C28,72 25,74 25,78 M49,68 C50,73 48,76 48,81', '#FFC7A6', 3.8),
    _kaki(24, 79), _kaki(48, 82))


def mata_putih(cx):
    return susun(elips(cx, 44, 8, 9, '#FFFFFF'), garis(elips_d(cx, 44, 8, 9), _GARIS, 1.2, .9))


def pupil(cx):
    return susun(elips(cx, 45, 5.2, 6.2, TINTA), bulat(cx - 1.6, 42.4, 2.2, '#FFFFFF'), bulat(cx + 2, 48, 1, '#FFFFFF'))


pip('mata', mata_putih(30), mata_putih(50))
pip('pupil', pupil(30.6), pupil(49.4))
# kelopak: tutup warna badan + garis lengkung
pip('kelopak', *[susun(elips(cx, 44, 8.7, 9.7, '#FFC4A4'), garis(f'M{cx - 6},45 C{cx - 3},49.5 {cx + 3},49.5 {cx + 6},45', TINTA, 2.2)) for cx in (30, 50)])
pip('mata-senang', *[garis(f'M{cx - 6.5},47 C{cx - 4},38.5 {cx + 4},38.5 {cx + 6.5},47', TINTA, 2.8) for cx in (30, 50)])
pip('alis', garis('M23,34 C27,34 30,32.5 33,30.5 M57,34 C53,34 50,32.5 47,30.5', _GARIS, 2))
pip('pipi', elips(21, 55, 5, 3.2, '#F2708A', .5), elips(59, 55, 5, 3.2, '#F2708A', .5))
pip('mulut', garis('M35,56 C37,60 43,60 45,56', TINTA, 2))
pip('mulut-o', elips(40, 58, 3.4, 4, TINTA), elips(40, 59.6, 2, 1.8, '#F2708A'))
pip('mulut-senang', isi_('M32,54 C35,56 45,56 48,54 C47,62 44,65 40,65 C36,65 33,62 32,54 Z', TINTA),
    isi_('M36,61 C38,59 42,59 44,61 C43,64 41.6,64.4 40,64.4 C38.4,64.4 37,64 36,61 Z', '#F2708A'))
pip('mulut-cemas', garis('M33,59.5 C35,56.5 37,56.5 39,58.5 C41,60.5 43,60.5 47,57', TINTA, 2))
_tetes = 'M70,34 C73,39 75,41.5 75,44 C75,47 73,48.5 70.5,48.5 C68,48.5 66,47 66,44 C66,41.5 68,39 70,34 Z'
pip('keringat', isi_(_tetes, '#BFEBF0'), garis(_tetes, '#3D7F9A', 1.1))


def lengan(x0, y0, x1, y1, bx, by, jari):
    """lengan gemuk dari bahu (x0,y0) ke tangan (x1,y1) lewat (bx,by); tiga jari ke arah `jari`"""
    d = f'M{x0},{y0} C{bx},{by} {bx},{by} {x1},{y1}'
    out = [garis(d, _GARIS, 8.4), garis(d, '#FFC7A6', 5.8)]
    for dx, dy in jari:
        out += [garis(f'M{x1},{y1} L{n(x1 + dx)},{n(y1 + dy)}', '#2E7658', 4.8), garis(f'M{x1},{y1} L{n(x1 + dx)},{n(y1 + dy)}', '#8FE3B0', 2.8)]
    out.append(bulat(x1, y1, 3.4, '#8FE3B0'))
    return susun(*out)


# santai: satu tangan turun, satu melambai
pip('tangan-santai', lengan(63, 52, 73, 39, 73, 50, ((-3.4, -3.6), (0, -5), (3.8, -3.2))),
    lengan(17, 53, 11, 65, 9, 57, ((-3, 3), (0, 4.4), (3, 3.4))))
# kerja: menunjuk ke piring (kiri atas), tangan lain semangat
pip('tangan-kerja', lengan(18, 50, 9, 36, 8, 48, ((-4.4, -1.6), (-3.4, -4.2), (-.4, -4.8))),
    lengan(63, 54, 72, 60, 72, 52, ((3.6, 1.4), (2.6, 4), (0, 4.6))))
pip('tangan-selesai', lengan(18, 46, 8, 25, 5, 38, ((-4, -3), (-.6, -5), (3, -4))),
    lengan(62, 46, 72, 25, 75, 38, ((-3, -4), (.6, -5), (4, -3))))
# masalah: kedua tangan memegang antena
pip('tangan-masalah', lengan(18, 46, 31, 21, 11, 29, ((3.4, -3), (4.6, -.4), (3.6, 2.6))),
    lengan(62, 46, 49, 21, 69, 29, ((-3.4, -3), (-4.6, -.4), (-3.6, 2.6))))
# sepi: memegang teropong kecil
pip('tangan-sepi', lengan(17, 56, 18, 49, 10, 55, ((-.6, -4), (3, -3), (4.2, -.4))),
    lengan(63, 56, 52, 62, 62, 66, ((-4, -1.4), (-3.6, 1.6), (-1.6, 3.6))))
pip('teropong',
    putar(-12, 30, 44,
          bidang('t', [(0, '#3FA59A'), (1, '#0F5C58')], kotak(5, 38.5, 22, 11, 4), tepi='#0A403E'),
          perak('s', 24, 39.5, 13, 9, 3), perak('u', 1, 36.5, 7, 15, 2.8),
          garis('M10,41.5 L22,41.5', '#BFF2E4', 1.6, .9), bulat(3.8, 40.5, 1.2, '#FFFFFF')))
# mata kanan terpejam saat mengintip
pip('mata-intip', elips(50, 44, 8.7, 9.7, '#FFC4A4'), garis('M44,44 C47,49 53,49 56,44', TINTA, 2.4))
tulis('pip-bayang', 80, 12, elips(42, 6, 24, 4, TINTA, .2))

# ================= menu kiri: tiang halte =================
tulis('menu-alas', 40, 400,
      (lg('g', [(0, '#48397A'), (.35, NILA), (1, '#372A5E')]), '<path d="M0,0 L40,0 L40,400 L0,400 Z" fill="url(#g)"/>'),
      (lg('h', [(0, '#8A4F7E', 0), (1, '#B4647A', .34)], 0, 260, 0, 400, user=True), '<path d="M0,260 L40,260 L40,400 L0,400 Z" fill="url(#h)"/>'),
      slice_='140 12 140 12')
tulis('menu-tiang', 10, 8,
      persegi(0, 0, 1.2, 8, '#1E1638', .7), persegi(1.2, 0, 2.2, 8, '#F0D8D4'), persegi(3.4, 0, 2.6, 8, '#FFFFFF'),
      persegi(6, 0, 2.6, 8, '#C3BEDB'), persegi(8.6, 0, 1.4, 8, '#8C84AC'))


def papan(nama, w):
    d = kotak(1, 1, w - 2, 20, 10)
    tulis(nama, w, 23,
          ('', f'<path d="{kotak(2, 3, w - 2, 20, 10)}" fill="#1E1638" opacity=".3"/>'),
          bentuk(d, '#4E3E7D'),
          garis(f'M11,2.2 L{w - 11},2.2', '#A493D6', 1.2, .7),
          bulat(w - 11, 11, 2.4, '#8FE3B0'), bulat(w - 19, 11, 1.4, '#FFE57A', .9))


papan('menu-papan', 194)
tulis('menu-papan-ciut', 36, 4, bentuk(kotak(0, 0, 36, 3, 1.5), '#8170B4'))


def pil_aktif(w):
    return susun(('', f'<path d="{kotak(5, 6, w - 2, 36, 18)}" fill="#1E1638" opacity=".35"/>'),
                 bidang('a', [(0, '#FFF2B4'), (.5, '#FFE57A'), (1, '#FFD465')], kotak(3, 3, w, 36, 18)),
                 garis(f'M20,5 L{w - 14},5', '#FFFFFF', 1.6, .9),
                 garis(busur_d(21, 21, 16, 16, 100, 175), '#FFFFFF', 1.8, .9),
                 garis(kotak(3.5, 3.5, w - 1, 35, 17.5), '#C0912F', 1, .8))


for awal, W, w in (('menu-tombol', 206, 194), ('menu-ciutombol', 56, 44)):
    tulis(awal + '-sentuh', W, 48,
          ('', f'<path d="{kotak(3, 3, w, 36, 18)}" fill="#FFF8EC" opacity=".12"/>'),
          garis(kotak(3.5, 3.5, w - 1, 35, 17.5), '#E6DCFB', 1, .45))
    tulis(awal + '-tekan', W, 48,
          ('', f'<path d="{kotak(3, 4, w, 35, 17.5)}" fill="#171030" opacity=".4"/>'),
          garis(f'M18,39.4 L{w - 12},39.4', '#E6DCFB', 1, .35))
    tulis(awal + '-aktif', W, 48, pil_aktif(w))
    tulis(awal + '-fokus', W, 48, garis(kotak(1.4, 1.4, w + 3.2, 39.2, 19.6), '#8FE3B0', 2))

tulis('menu-penanda-sinar', 38, 34,
      (lg('g', [(0, '#FFFDF0', .95), (1, '#FFFDF0', .15)]), '<path d="M14,12 L24,12 L33,31 L5,31 Z" fill="url(#g)"/>'))
tulis('menu-penanda', 38, 34,
      bulat(19, 9, 6, '#BFEBF0'), garis(busur_d(19, 10, 6, 7, 180, 360), '#2B2147', 1.3), bulat(16.8, 7.4, 1.3, '#FFFFFF'),
      elips(19, 14, 16, 5.6, '#D6D0EC'), elips(19, 15.6, 12, 3, '#A59EC6'), garis(elips_d(19, 14, 16, 5.6), '#2B2147', 1.3),
      bulat(9, 14.6, 1.6, '#B8432F'), bulat(19, 16.6, 1.6, '#14706A'), bulat(29, 14.6, 1.6, '#B8432F'))

for nama, dy, muka in (('diam', 0, '#FFF8EC'), ('sentuh', -1, '#FFE57A'), ('tekan', 1.6, '#E6DCFB')):
    tulis('menu-ciut-' + nama, 34, 36,
          bulat(17, 19.6, 14, '#1E1638', .55),
          perak_bulat('a', 17, 17 + dy, 14), bulat(17, 17 + dy, 10.6, muka),
          garis(f'M17,{n(12 + dy)} L12,{n(17 + dy)} L17,{n(22 + dy)} M23,{n(12 + dy)} L18,{n(17 + dy)} L23,{n(22 + dy)}', TINTA, 2.2))
tulis('menu-ciut-fokus', 34, 36, garis(lingkar(17, 17, 15.8), '#8FE3B0', 2))
tulis('menu-logo', 18, 16, planet('p', 9, 8, 4.8, cincin=True))


def ikon(nama, *ds, titik=()):
    for suf, warna in (('terang', '#FFF8EC'), ('gelap', TINTA)):
        tulis(f'ikon-{nama}-{suf}', 22, 22, *[garis(d, warna, 1.8) for d in ds], *[bulat(x, y, r, warna) for x, y, r in titik])


ikon('beranda', 'M3,10.5 L11,3.5 L19,10.5', 'M5.5,9 L5.5,18.5 L16.5,18.5 L16.5,9', 'M9.5,18 L9.5,13 L12.5,13 L12.5,18')
ikon('antrian', kotak(3.5, 4, 15, 4.4, 2.2), kotak(3.5, 12.6, 15, 4.4, 2.2), 'M6,19.8 L16,19.8')
ikon('pola', 'M7,3.5 L3,7 L5.5,10 L6.5,9.2 L6.5,18.5 L15.5,18.5 L15.5,9.2 L16.5,10 L19,7 L15,3.5 C13.5,6.5 8.5,6.5 7,3.5 Z', 'M11,9 L11,15')
ikon('mockup', kotak(3, 4, 16, 14, 4), 'M4,16 L9,10.5 L12.5,14 L14.5,12 L18.5,16', titik=((14.5, 8, 1.6),))
ikon('po', 'M5,9 C7,3.5 15,3.5 17.5,8', 'M17.8,3.8 L17.6,8.4 L13,8', 'M17,13 C15,18.5 7,18.5 4.5,14', 'M4.2,18.2 L4.4,13.6 L9,14')
ikon('vector', 'M5,16 C5,9 10,6 16,6', kotak(3, 15, 4, 4, .8), kotak(15, 4, 4, 4, .8), 'M16,11 L19,14 L13,19 L12,16 Z')
ikon('upscale', 'M12,3.5 L18.5,3.5 L18.5,10', 'M18,4 L11.5,10.5', kotak(3.5, 11.5, 7, 7, 2), 'M3.5,8 L3.5,3.5 L8,3.5', 'M18.5,14 L18.5,18.5 L14,18.5')
ikon('konversi', 'M4,8 L17,8 L13.5,4.5', 'M18,14 L5,14 L8.5,17.5')
ikon('toko', 'M4,9 L4,18.5 L18,18.5 L18,9', 'M3,8.5 L5,3.5 L17,3.5 L19,8.5 C17,11 15,11 13.6,8.8 C12,11 10,11 8.4,8.8 C7,11 5,11 3,8.5 Z', 'M9,18 L9,13.5 L13,13.5 L13,18')
ikon('tampilan', lingkar(11, 11, 8), titik=((8.4, 8.4, 1.5), (13.6, 8.4, 1.5), (8.4, 13.6, 1.5), (13.6, 13.6, 1.5)))
ikon('lapor', 'M4,4.5 L18,4.5 C19,4.5 19.5,5 19.5,6 L19.5,14 C19.5,15 19,15.5 18,15.5 L10,15.5 L5.5,19 L6,15.5 L4,15.5 C3,15.5 2.5,15 2.5,14 L2.5,6 C2.5,5 3,4.5 4,4.5 Z', 'M7,8.5 L15,8.5 M7,11.8 L12,11.8')
ikon('tentang', lingkar(11, 11, 8), 'M11,10 L11,15', titik=((11, 6.8, 1.3),))


# ================= panel: papan enamel beratap tipis, dua kaki pendek =================
# kanvas 128x120; muka di x 10..118, y 9..104; kaki sampai y 116. irisan 30 42 30 42.
def panel(nama, muka, teduh, atap, atap_tepi):
    d = kotak(10, 9, 108, 96, 18)
    # atap: pita tipis mengikuti tepi atas, ujungnya terbang ke atas (Googie)
    a = ('M5,4 C10,8 16,8.6 26,8.6 L102,8.6 C112,8.6 118,8 123,4 C122,11 117,14 108,13.4 L20,13.4 C11,14 6,11 5,4 Z')
    kaki = []
    for x0, x1 in ((28, 24), (100, 104)):
        kaki += [garis(f'M{x0},100 L{x1},115', '#6E668F', 7), garis(f'M{x0},100 L{x1},115', '#D6D0EC', 4.4),
                 elips(x1, 116, 6, 2.4, '#6E668F')]
    tulis(nama, 128, 120,
          bayangan('b', 10, 9, 108, 96, 18, .2, 4, 2.5, 3),
          *kaki,
          (lg('m', [(0, muka), (.85, muka), (1, teduh)]), f'<path d="{d}" fill="url(#m)"/>'),
          garis(kotak(10.5, 9.5, 107, 95, 17.5), '#B4A6CC', 1, .9),
          garis('M30,103.4 L98,103.4', HANGAT, 1.8, .7),
          bentuk(a, atap, atap_tepi, 1),
          garis('M22,10.2 L106,10.2', '#FFFFFF', 1.2, .55),
          slice_='30 42 30 42')


panel('panel-kertas', KERTAS, '#FBEDE0', '#F08C6C', '#B8432F')
panel('panel-layar', '#FCFBF9', '#F6F4F2', '#8FE3B0', '#3F9470')

# ================= kotakGambar: titik jemput =================
for nama, muka, tepi, garis_ in (('diam', '#FFF4E4', '#D9957C', '#C2705A'), ('sentuh', '#FFF9DA', '#C0912F', '#14706A'), ('tekan', '#FBE6D4', '#B3654F', '#8A4B3A')):
    tulis('kotak-' + nama, 64, 64,
          ('', f'<path d="{kotak(3, 4, 60, 59, 16)}" fill="{TINTA}" opacity=".12"/>'),
          bentuk(kotak(2, 2, 60, 60, 16), muka, tepi, 1.4),
          garis('M7,18 C7,11 11,7 18,7 M46,7 C53,7 57,11 57,18 M57,46 C57,53 53,57 46,57 M18,57 C11,57 7,53 7,46', garis_, 2),
          slice_='22 22 22 22')
tulis('kotak-bingkai', 40, 40, bentuk(kotak(3, 3, 34, 34, 9), '#FBFAF7', '#A9A4B4', 1.2), slice_='12 12 12 12')
tulis('kotak-fokus', 64, 64, garis(kotak(1.5, 1.5, 61, 61, 17), TEAL, 2.4), slice_='22 22 22 22')
tulis('kotak-pasir', 88, 26,
      elips(44, 13, 41, 10.5, '#E9997A'), elips(44, 11.4, 41, 10, '#F4B195'), elips(44, 11.6, 27, 6, '#E9997A'),
      garis(elips_d(44, 11.6, 34, 8), '#FFF8EC', 1.2, .85),
      *[bulat(x, y, .9, '#B3654F', .7) for x, y in ((14, 12), (22, 17), (66, 16), (74, 10), (58, 7))])
_baju = 'M19,6 L5,14 L10,25 L14,23 L14,42 C20,45 28,45 34,42 L34,23 L38,25 L43,14 L29,6 C27,12 21,12 19,6 Z'
tulis('kotak-ikon', 48, 48,
      isi_(_baju, '#8FE3B0'), jepit('k', _baju, isi_('M0,0 L19,0 L19,48 L0,48 Z', '#B4F0CC'),
                                      bulat(24, 27, 6, '#FFF8EC'), bulat(24, 27, 3.4, '#F08C6C'),
                                      garis(busur_d(24, 27, 8.4, 2.6, 0, 360, -20), '#14706A', 1.4)),
      garis(_baju, '#0F5C58', 1.6))
tulis('kotak-piring', 40, 22, piring('f', 20, .6, 37))
tulis('kotak-sinar', 60, 56,
      sinar('z', 30, 0, 14, 56, 52, 1),
      garis('M23,1 L3,51 M37,1 L57,51', '#F8CF5C', 1.4, .85))

# ================= jalur: tabung pos pneumatik =================
tulis('jalur', 64, 31,
      ('', f'<path d="{kotak(4, 6, 57, 24, 12)}" fill="{TINTA}" opacity=".14"/>'),
      bentuk(kotak(3, 4, 58, 23, 4), '#FFF8EC', '#8C84AC', 1.2),
      garis('M12,7 L52,7', '#E6DCFB', 2, 1), garis('M12,24.6 L52,24.6', HANGAT, 1.2, .7),
      perak('a', 1, 2, 10, 27, 4), perak('c', 53, 2, 10, 27, 4),
      persegi(8, 3, 2.4, 25, '#14706A'), persegi(53.6, 3, 2.4, 25, '#14706A'),
      slice_='10 14 10 14')

# ================= pemisah: lampu landas =================
tulis('pemisah', 18, 14,
      elips(9, 9, 3.2, 1.6, '#8C84AC', .45), elips(9, 7.6, 2.4, 2.2, '#D9C7F0'), bulat(8.2, 8.2, .8, '#FFFFFF'),
      garis(elips_d(9, 7.6, 2.4, 2.2), '#8570BC', .9, .8))

# ================= lencana =================
tulis('lencana', 40, 28,
      ('', f'<path d="{kotak(3, 5, 36, 21, 10.5)}" fill="{TINTA}" opacity=".2"/>'),
      enamel('e', 2, 3, 36, 21, 10.5, 'koral'),
      slice_='10 13 10 13')

# ================= pesan: kartu kiriman + kapsul berparasut =================
for nama, muka, tepi in (('biasa', '#FFF8EC', '#A897B8'), ('masalah', '#FFF2EC', MASALAH)):
    tulis('pesan-' + nama, 56, 48,
          ('', f'<path d="{kotak(4, 5, 50, 42, 15)}" fill="{TINTA}" opacity=".13"/>'),
          bentuk(kotak(2, 2, 51, 43, 15), muka, tepi, 1.6 if nama == 'masalah' else 1.1),
          garis('M20,43 L36,43', HANGAT, 1.6, .7),
          slice_='20 22 20 22')
tulis('pesan-parasut', 36, 26,
      garis('M5,13 L17,25 M18,12 L18,25 M31,13 L19,25', '#6E668F', 1),
      bidang('a', [(0, '#FFB39A'), (1, '#E46F55')], 'M2,14 C3,6 9,2 18,2 C27,2 33,6 34,14 C30,11 27,11 23,13 C20,11 16,11 13,13 C9,11 6,11 2,14 Z', tepi='#8A3A2A'),
      isi_('M13,13 C13,7 15,3 18,2 C21,3 23,7 23,13 C20,11 16,11 13,13 Z', '#FFF8EC'))
tulis('pesan-kapsul', 24, 22,
      bidang('a', [(0, '#B4F0CC'), (1, '#5FBC8E')], kotak(3, 2, 18, 18, 8), tepi='#2E7658'),
      persegi(3.6, 9, 16.8, 4, '#FFF8EC'), bulat(12, 11, 2.4, '#14706A'), garis('M7,6 C8,4.6 10,4 11,4', '#FFFFFF', 1.4, .9))
tulis('pesan-segitiga', 22, 20,
      bentuk('M11,2 L20.5,18 L1.5,18 Z', MASALAH, MASALAH, 2), garis('M11,7.5 L11,12', '#FFF8EC', 2.4), bulat(11, 15.4, 1.4, '#FFF8EC'))

# ================= progres: rute halte ke planet =================
tulis('progres-kartu', 270, 112,
      ('', f'<path d="{kotak(10, 11, 254, 98, 18)}" fill="{TINTA}" opacity=".13"/>'),
      (lg('g', [(0, '#DCD0F7'), (1, '#FFE3CB')]), f'<path d="{kotak(8, 8, 254, 98, 18)}" fill="url(#g)"/>'),
      jepit('k', kotak(8, 8, 254, 98, 18),
            isi_('M8,90 C50,80 90,84 130,90 C180,97 220,82 262,86 L262,106 L8,106 Z', '#E9997A'),
            isi_('M8,99 C60,92 130,96 180,102 C220,106 240,98 262,99 L262,106 L8,106 Z', '#D9806C', .7)),
      garis(kotak(8.5, 8.5, 253, 97, 17.5), '#8570BC', 1, .65))
tulis('progres-rute', 12, 6, bentuk(kotak(1, 1.4, 7, 3.2, 1.6), '#6E668F', op=.75))
tulis('progres-isi', 8, 8, persegi(0, 1, 8, 6, '#14706A'), persegi(0, 1.6, 8, 1.4, '#8FE3B0', .8))
tulis('progres-halte', 34, 40,
      garis('M11,17 L11,37 M26,17 L26,37', '#6E668F', 4), garis('M11,17 L11,37 M26,17 L26,37', '#E3DEF2', 2),
      garis('M11,27 L26,27', '#6E668F', 2.4),
      bidang('a', [(0, '#FFFDF6'), (1, '#F3D9CF')], 'M1,4 C9,11 16,11 22,11 L30,11 C34,11 34,19 30,19 L16,19 C8,19 3,12 1,4 Z', tepi='#7A6AA8'),
      isi_('M6,13 C10,17 14,16.4 18,16.4 L31,16.4 L30,19 L16,19 C11,19 8,16 6,13 Z', '#14706A'),
      elips(18.5, 37, 13, 2.6, '#8C84AC'))
tulis('progres-planet', 44, 40, planet('p', 22, 20, 11.5, cincin=True))
tulis('progres-piring', 48, 28, piring('f', 24, 1, 44))
tulis('progres-peti', 16, 26,
      (lg('g', [(0, KUNING, .95), (1, KUNING, .2)]), '<path d="M6,0 L10,0 L15,24 L1,24 Z" fill="url(#g)"/>'),
      bidang('a', [(0, '#FFE2B6'), (1, '#E9A06C')], kotak(3, 9, 10, 9, 2.4), tepi='#8A4B3A'), persegi(6.6, 9.4, 2.8, 8.2, '#14706A'))
tulis('progres-selesai', 52, 26,
      garis(elips_d(26, 13, 21, 8), TEAL, 2.2, 1, '40 6'), garis(elips_d(26, 13, 12.5, 4.6), '#45A87C', 1.6),
      elips(26, 13, 4, 1.8, TEAL), elips(5, 13, 3, 1.6, TEAL), elips(47, 13, 3, 1.6, TEAL))

print('aset b-* selesai')

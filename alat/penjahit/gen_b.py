"""Aset Grup B tema "Meja Penjahit" (awalan b-): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.

    py -3.12 alat/penjahit/gen_b.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from umum import (BATA, KAPUR, KERTAS, KREM, SAGE, TINTA, bayangan, bayangan_bulat, benang, garis, isi_,
                  jahitan, jepit, kancing, kayu, kertas, kotak, kuningan, kuningan_bulat, label_woven, lg,
                  lingkar, n, rg, serat, simpan, susun, ubin_anyam, zigzag)


def tulis(nama, w, h, *bagian, slice_=None):
    d, i = susun(*bagian)
    simpan('b-' + nama, w, h, i, d, slice_=slice_)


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


def jatuh(d, op=.3, dx=1.6, dy=2.6, lembut=(5, 3, 1)):
    """bayangan lembut untuk bentuk bebas: isi + beberapa garis tepi tembus"""
    k = op / (len(lembut) + 1)
    out = f'<g transform="translate({n(dx)} {n(dy)})"><path d="{d}" fill="#2C1A0A" opacity="{n(k * 1.6)}"/>'
    for w in lembut:
        out += f'<path d="{d}" fill="none" stroke="#2C1A0A" stroke-width="{n(w)}" stroke-linejoin="round" opacity="{n(k * .7)}"/>'
    return '', out + '</g>'


# ================= latar =================
def ubin_linen():
    a = random.Random(5)
    isi = '<path d="M0,0 L96,0 L96,96 L0,96 Z" fill="#E6DCC8"/>'
    for y in range(0, 96, 3):
        w, op = a.choice((('#FFFFFF', .2), ('#8A7450', .085)))
        isi += f'<path d="M0,{y + 1} L96,{y + 1}" stroke="{w}" stroke-width="1" opacity="{op}" fill="none"/>'
    for x in range(0, 96, 3):
        w, op = a.choice((('#FFFFFF', .14), ('#8A7450', .065)))
        isi += f'<path d="M{x + 1},0 L{x + 1},96" stroke="{w}" stroke-width="1" opacity="{op}" fill="none"/>'
    for _ in range(46):
        x, y, p = a.uniform(2, 86), a.uniform(2, 94), a.uniform(3, 8)
        isi += f'<path d="M{n(x)},{n(y)} L{n(x + p)},{n(y)}" stroke="#7D6642" stroke-width="1" opacity=".13" fill="none"/>'
    return '', isi


tulis('latar-linen', 96, 96, ubin_linen())

# cahaya jendela pagi dari kiri atas, dengan bayangan kusen
tulis('latar-cahaya', 900, 600,
      ('<radialGradient id="c" cx=".3" cy=".22" r=".72"><stop offset="0" stop-color="#FFF6DC" stop-opacity=".75"/>'
       '<stop offset=".55" stop-color="#FFEFC9" stop-opacity=".3"/><stop offset="1" stop-color="#FFEFC9" stop-opacity="0"/></radialGradient>', ''),
      ('', '<path d="M0,0 L900,0 L900,600 L0,600 Z" fill="url(#c)"/>'),
      *[('', f'<path d="M{x},0 L{x + w},0 L{x + w - 330},600 L{x - 330},600 Z" fill="#6B4A20" opacity="{o}"/>')
        for x, w, o in ((330, 26, .028), (336, 14, .03), (590, 26, .028), (596, 14, .03))],
      ('', '<path d="M0,196 L900,60 L900,78 L0,214 Z" fill="#6B4A20" opacity=".03"/>'))

# alas potong: badan (9-irisan) + ubin kisi
tulis('latar-alas', 64, 64,
      bayangan('b', 6, 4, 50, 52, 12, .34, 4, 1.5, 3),
      ('', f'<path d="{kotak(6, 4, 52, 54, 12)}" fill="#5E7A68"/>'),
      ('', f'<path d="{kotak(6.8, 4.8, 50.4, 52.4, 11.4)}" fill="none" stroke="#A9C2B0" stroke-width="1.4" opacity=".55"/>'),
      ('', f'<path d="{kotak(6.4, 4.4, 51.2, 53.2, 11.8)}" fill="none" stroke="#263A2E" stroke-width=".9" opacity=".7"/>'),
      slice_='24 24 24 24')
tulis('latar-kisi', 40, 40,
      garis('M.5,0 L.5,40 M0,.5 L40,.5', '#E4EEDF', 1, .2),
      garis('M20.5,0 L20.5,40 M0,20.5 L40,20.5', '#E4EEDF', 1, .085))
# tanda ukur di tepi alas (tanpa angka)
tulis('latar-ukur', 40, 8,
      *[garis(f'M{x + .5},0 L{x + .5},{h}', '#EAF2E4', 1, .55) for x, h in ((0, 7), (8, 3.5), (16, 3.5), (24, 3.5), (32, 3.5))])

# penggaris kayu di tepi bawah
tulis('latar-penggaris', 100, 16,
      kayu('w', 0, 1, 100, 15, 0, 9, '#C79D6B', '#B68A58', '#9E7446'),
      *[garis(f'M{x + .5},1.5 L{x + .5},{h}', '#3A2410', 1, .7) for x, h in ((i * 5, 9 if i % 4 == 0 else 5.5) for i in range(20))],
      garis('M0,1.5 L100,1.5', '#FBE3BE', 1, .7))

# kertas pola di bawah pekerjaan, menyembul dari tepi atas
_pola = 'M6,0 L282,0 C274,26 290,50 262,66 C226,84 178,58 128,70 C86,80 56,92 24,74 C4,62 20,28 6,0 Z'
tulis('latar-pola', 300, 96,
      jatuh(_pola, .26, 2, 3),
      isi_(_pola, '#EFE3C6'),
      garis(_pola, '#8C7650', 1, .5),
      garis('M24,6 C36,26 24,48 38,60 C60,76 92,60 132,56 C180,50 222,68 250,52 C270,40 258,20 264,6', '#8C7650', 1, .55, '7 4'),
      garis('M40,6 C50,24 40,40 52,48 C74,60 98,44 134,42 C180,38 214,52 236,40 C250,30 242,16 246,6', '#8C7650', 1, .4, '2 4'),
      garis('M150,12 L150,36 M146,16 L150,11 L154,16 M146,32 L150,37 L154,32', '#8C7650', 1, .6))

# perca tempat Si Jarum menjahit
_perca = zigzag(8, 8, 208, 48, 7, 3, 'semua')
tulis('latar-perca', 228, 70,
      jatuh(_perca, .34),
      isi_(_perca, '#FAF4E4'),
      jepit('k', _perca, serat(8, 8, 208, 48, 4, 0, .07, .8),
            *[garis(f'M{x},8 L{x},56', '#8A7450', .7, .07) for x in range(12, 216, 4)]),
      garis(_perca, '#A8905F', .8, .65),
      garis('M24,22 C70,16 120,28 196,18', KAPUR, 1.2, .9, '5 4'))


def tusuk(x0, x1, y=12):
    d, x = '', x0
    while x + 9 <= x1 + .1:
        d += f'M{n(x)},{n(y)} L{n(x + 9)},{n(y)} '
        x += 15
    return d.strip()


# jelujur: tiap potongan digambar pada bidang 180x24 yang sama
for nama, (a, b) in {'a': (6, 66), 'b1': (66, 96), 'b2': (96, 126), 'b3': (126, 156)}.items():
    tulis('latar-jelujur-' + nama, 180, 24, benang(tusuk(a, b), BATA, 2.6, .28, .4),
          *[bulat(a + i * 15 + dx, 12, 1.2, '#5A1C10', .55) for i in range(int((b - a) // 15)) for dx in (0, 9)])
tulis('latar-simpul', 180, 24,
      benang('M160,12 C168,2 176,8 170,13 C164,19 162,8 170,9 C176,10 174,18 179,20', BATA, 2.4, .28, .4),
      bulat(168, 12, 3, BATA), bulat(167, 11, 1, '#F2B4A4', .9))

# gulungan benang kayu rebah
tulis('latar-gulungan', 68, 58,
      bayangan('b', 9, 8, 46, 40, 8, .4, 4, 3, 4),
      kayu('a', 6, 5, 13, 48, 5, 2, '#D9B488', '#C39768', '#A67C50'),
      kayu('c', 47, 5, 13, 48, 5, 3, '#D9B488', '#C39768', '#A67C50'),
      ('<linearGradient id="t" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#D4624A"/><stop offset=".3" stop-color="#C0442F"/>'
       '<stop offset=".75" stop-color="#9C3423"/><stop offset="1" stop-color="#6E2416"/></linearGradient>', f'<path d="{kotak(18, 9, 30, 40, 3)}" fill="url(#t)"/>'),
      *[garis(f'M18,{y} C26,{y + 2} 40,{y + 1} 48,{y - 1}', '#F6C3B3' if i % 2 else '#5C1B0E', .9, .5) for i, y in enumerate(range(12, 48, 3))],
      elips(12.5, 29, 3.2, 8, '#6D4A2B', .85), elips(12.5, 28.4, 1.6, 4.5, '#2E1C0E'))
# benang dari gulungan ke perca (diam)
tulis('latar-benang', 150, 46,
      benang('M4,12 C26,4 44,36 72,38 C96,40 100,16 122,18 C134,19 138,30 146,30', BATA, 1.8, .3, .4))

# kapur jahit segitiga
_kapur = 'M6,32 C4,30 5,28 7,25 L20,6 C22,3 26,3 28,6 L40,26 C42,30 40,33 35,34 L12,35 C9,35 7,34 6,32 Z'
tulis('latar-kapur', 50, 44,
      jatuh(_kapur, .36),
      isi_(_kapur, '#9DB6C9'),
      isi_('M7,25 L20,6 C22,3 26,3 28,6 L23,23 Z', '#C3D6E4'),
      isi_('M23,23 L28,6 L40,26 C42,30 40,33 35,34 Z', '#7F9AB0'),
      garis(_kapur, '#4F697E', .9, .7),
      garis('M13,29 L22,27', '#F1F6FA', 1.4, .7))

# bantalan jarum kecil polos (mustard, berlekuk) di cincin kayu
_kubah = ('M35,12 C41,9 49,12 51,18 C58,19 63,27 60,33 C64,39 60,49 53,50 C50,57 41,60 35,56 C29,60 20,57 17,50 '
          'C10,49 6,39 10,33 C7,27 12,19 19,18 C21,12 29,9 35,12 Z')
tulis('latar-bantalan', 74, 66,
      bayangan_bulat(35, 37, 27, .42, 4, 3, 4),
      ('<radialGradient id="r" cx=".35" cy=".3" r=".75"><stop offset="0" stop-color="#8E6645"/><stop offset="1" stop-color="#4A3020"/></radialGradient>',
       '<circle cx="35" cy="37" r="28" fill="url(#r)"/>'),
      ('<radialGradient id="m" cx=".38" cy=".3" r=".7"><stop offset="0" stop-color="#F6DC98"/><stop offset=".6" stop-color="#D9A846"/>'
       '<stop offset="1" stop-color="#9C6F22"/></radialGradient>', f'<path d="{_kubah}" fill="url(#m)"/>'),
      garis(_kubah, '#7E5716', 1, .8),
      garis('M35,34 C33,26 33,18 35,12 M35,34 C43,29 47,23 51,18 M35,34 C45,34 53,34 60,33 M35,34 C43,40 49,45 53,50 '
            'M35,34 C36,42 36,50 35,56 M35,34 C27,40 22,45 17,50 M35,34 C26,34 18,34 10,33 M35,34 C27,29 23,23 19,18', '#80581A', 1.3, .55),
      kancing('k', 35, 34, 5.4, 'bata', ((-1.6, 0), (1.6, 0)), 1),
      *[susun(garis(f'M{x0},{y0} L{x1},{y1}', '#2C1A0A', 1.8, .3), garis(f'M{x0},{y0 - 2} L{x1},{y1 - 2}', '#E9EBEF', 1.6),
              bulat(x0, y0 - 2, 4.2, c), bulat(x0 - 1.3, y0 - 3.3, 1.3, '#FFFFFF', .85))
        for x0, y0, x1, y1, c in ((12, 17, 23, 29, '#F6EFE0'), (60, 52, 49, 43, '#4F6F5C'), (14, 58, 24, 46, '#B5432F'))])


def mata_gunting(cx, cy):
    d = lingkar(cx, cy, 11)
    return susun(garis(d, '#22201E', 7.5), garis(d, '#4A4642', 5.5),
                 garis(f'M{cx - 10},{cy - 3} C{cx - 9},{cy - 9} {cx - 4},{cy - 11} {cx + 1},{cy - 11}', '#FFFFFF', 1.2, .4))


def bilah(d, p):
    return (lg(p, [(0, '#F4F5F6'), (.45, '#BFC3C9'), (1, '#80858E')], 0, 0, 1, .35),
            f'<path d="{d}" fill="url(#{p})"/><path d="{d}" fill="none" stroke="#4C5058" stroke-width=".8" opacity=".75"/>')


# gunting tertutup sedikit terbuka, menyerong
_g1 = 'M38,40 L43,36 L86,72 C88,75 87,77 84,76 L36,46 Z'
_g2 = 'M36,44 L38,38 L92,55 C94,57 93,59 90,59 L36,50 Z'
tulis('latar-gunting', 100, 88,
      geser(3, 4, jatuh(_g1, .3, 0, 0), jatuh(_g2, .3, 0, 0),
            garis(lingkar(18, 16, 11), '#2C1A0A', 8, .2), garis(lingkar(12, 44, 11), '#2C1A0A', 8, .2)),
      garis('M24,25 C30,32 34,36 40,42', '#3A3734', 7), garis('M22,44 C28,43 34,44 40,43', '#3A3734', 7),
      mata_gunting(18, 16), mata_gunting(12, 44),
      bilah(_g1, 'p'), bilah(_g2, 'q'), kuningan_bulat('u', 41, 43, 4.2))

# kancing dekat kamera, agak kabur, menyembul di pojok kanan atas
tulis('latar-kabur', 120, 120,
      *[bulat(64 + i * .6, 66 + i * .9, 46 + i * 2.2, '#2C1A0A', .05) for i in range(4, -1, -1)],
      *[bulat(60, 60, 46 + e, '#7A5134', o) for e, o in ((4, .16), (2, .3), (0, .55), (-2, .7))],
      bulat(57, 57, 34, '#8E6342', .7), bulat(61, 61, 30, '#664229', .55),
      *[bulat(x, y, r, '#2E1B0E', o) for x, y in ((48, 52), (70, 52), (48, 72), (70, 72)) for r, o in ((8, .25), (6, .55))],
      *[garis(f'M20,50 C24,30 40,18 60,17', '#F6DDBC', w, o) for w, o in ((9, .12), (5, .2), (2, .3))])

# jejak kapur dan kancing di celah linen
tulis('latar-kapurgaris', 12, 200,
      garis('M6,4 C3,50 9,96 6,140 C4,170 7,186 6,196', '#7D95A8', 1.6, .75, '7 6'))
tulis('latar-kancing', 24, 24, bayangan_bulat(11, 11, 8.5, .4, 2.4, 1.5, 2),
      kancing('c', 11, 11, 9, 'sage', ((-2.6, 0), (2.6, 0)), 1.3))
tulis('latar-jejak', 22, 240,
      benang('M10,0 C4,34 18,56 11,92 C5,124 4,146 13,170 C19,188 8,212 11,240', BATA, 1.5, .28, .35))


# ---------- Si Jarum: bidang 76x100, poros di ujung runcing (30,94) ----------
def jarum(nama, *bagian):
    tulis('jarum-' + nama, 76, 100, *bagian)


_badan = 'M17,18 C17,8 22,4 30,4 C38,4 43,8 43,18 L43,56 C43,68 35,82 30,95 C25,82 17,68 17,56 Z'
jarum('badan',
      geser(3, 2.5, jatuh(_badan, .28, 0, 0)),
      (lg('b', [(0, '#F9FAFB'), (.34, '#DDE1E6'), (.62, '#B4BAC3'), (1, '#7C828D')], 0, 0, 1, 0),
       f'<path d="{_badan}" fill="url(#b)"/>'),
      garis(_badan, '#474C56', 1.2, .95),
      garis('M21.5,15 C22,11 24,8.6 27,7.6 M21,22 L21,54', '#FFFFFF', 1.8, .95),
      isi_(kotak(26.5, 9, 7, 14, 3.5), '#3E424B'),
      garis('M28,21.6 L32,21.6', '#FFFFFF', 1, .6))
# benang menembus lubang lalu menjuntai ke kanan
jarum('benang',
      benang('M23,14 C25,19 30,18 34,14 C40,8 52,10 54,24 C56,42 46,56 54,70 C60,82 68,78 72,90', BATA, 2.2, .3, .45))
jarum('mata',
      *[susun(elips(x, 35, 5.6, 6.6, '#FFFFFF'), garis(lingkar(x, 35, 6), '#3A3D45', 1.1, .9)) for x in (23.8, 36.4)])
jarum('pupil', *[susun(bulat(x, 36, 3.6, '#22201E'), bulat(x - 1.3, 34.6, 1.3, '#FFFFFF')) for x in (24.6, 35.8)])
jarum('kelopak', *[susun(elips(x, 35, 6.2, 7, '#C9CED5'), garis(f'M{x - 5.4},36 C{x - 2},40 {x + 2},40 {x + 5.4},36', '#2A2723', 1.8)) for x in (23.8, 36.4)])
jarum('mata-senang', *[garis(f'M{x - 5},38 C{x - 4},30 {x + 4},30 {x + 5},38', '#22201E', 2.8) for x in (23.8, 36.4)])
jarum('mata-tidur', *[garis(f'M{x - 5},34 C{x - 3},39 {x + 3},39 {x + 5},34', '#22201E', 2.4) for x in (23.8, 36.4)])
jarum('pipi', elips(21, 45, 3.2, 2.2, '#E58B7B', .9), elips(39.4, 45, 3.2, 2.2, '#E58B7B', .9))
jarum('mulut', garis('M26,45.6 C28,49.6 32.6,49.6 34.6,45.6', '#22201E', 2.1))
jarum('mulut-kerja', garis('M26.5,46.5 L34,46.5', '#22201E', 2.1), elips(34, 48.6, 2.4, 2.6, '#C8503C'))
jarum('mulut-senang', isi_('M26,43 C27,51 34,51 35,43 Z', '#5A1C12'), isi_('M28,47 C29.6,45.6 32,45.8 33.2,47 C31.8,49.4 29.6,49.4 28,47 Z', '#E58B7B'))
jarum('mulut-kusut', garis('M26,47 C27.6,43 29,48 30.6,45 C32,43 33.4,47 35,44', '#22201E', 1.7),
      garis('M19,28 L27,30 M42,28 L34,30', '#22201E', 1.6))
jarum('mulut-tidur', elips(30.5, 45.5, 2, 2.3, '#22201E', .9))

_tancap = 'M17,18 C17,8 22,4 30,4 C38,4 43,8 43,18 L43,60 C43,67 38,70 30,70 C22,70 17,67 17,60 Z'
jarum('tancap',
      elips(30, 69, 14, 4, '#3A2408', .45),
      (lg('b', [(0, '#F9FAFB'), (.34, '#DDE1E6'), (.62, '#B4BAC3'), (1, '#7C828D')], 0, 0, 1, 0),
       f'<path d="{_tancap}" fill="url(#b)"/>'),
      garis(_tancap, '#474C56', 1.2, .95),
      garis('M21.5,15 C22,11 24,8.6 27,7.6 M21,22 L21,54', '#FFFFFF', 1.8, .95),
      isi_(kotak(26.5, 9, 7, 14, 3.5), '#3E424B'), garis('M28,21.6 L32,21.6', '#FFFFFF', 1, .6),
      garis('M17,68 C22,73 38,73 43,68', '#7A5515', 2, .8))
jarum('benang-tidur', benang('M23,14 C25,19 30,18 34,14 C40,8 50,12 50,26 C50,42 40,50 46,62 C50,70 60,70 62,82', BATA, 2.2, .3, .45))

tulis('latar-kusut', 90, 56,
      benang('M6,40 C20,10 50,4 46,26 C42,48 14,40 24,22 C34,6 66,16 58,36 C52,50 30,50 36,32 C42,14 76,30 62,44 C54,52 46,30 62,22 C72,18 78,30 86,26', BATA, 1.9, .3, .4))
# pendedel (seam ripper) untuk suasana masalah
tulis('latar-pendedel', 30, 70,
      geser(2.5, 3, garis('M10,26 L17,62', '#2C1A0A', 9, .22), garis('M7,8 L11,28', '#2C1A0A', 3, .2)),
      garis('M11,28 L17,62', '#8C2F20', 8.5), garis('M11,29 L16,60', '#D26A52', 3, .8),
      garis('M7,10 L11,28', '#9DA2AB', 3.4), garis('M7,10 C5,6 6,3 9,2 M7,11 C11,10 13,7 13,4', '#9DA2AB', 2.2),
      bulat(13.2, 4.2, 2.4, BATA))
# percik selesai dan "z" tidur
tulis('latar-kilau', 60, 40,
      *[isi_(f'M{x},{y - r} C{x + r * .18},{y - r * .18} {x + r * .18},{y - r * .18} {x + r},{y} C{x + r * .18},{y + r * .18} {x + r * .18},{y + r * .18} {x},{y + r} '
             f'C{x - r * .18},{y + r * .18} {x - r * .18},{y + r * .18} {x - r},{y} C{x - r * .18},{y - r * .18} {x - r * .18},{y - r * .18} {x},{y - r} Z', '#FFE9A8')
        for x, y, r in ((12, 24, 9), (44, 9, 7), (52, 30, 5))])
tulis('latar-z', 34, 34,
      *[susun(garis(d, '#22201E', w + 1.8, .35), garis(d, '#FFF9EA', w))
        for d, w in (('M4,22 L12,22 L4,30 L12,30', 2), ('M19,4 L30,4 L19,15 L30,15', 2.4))])

# ================= menu kiri =================
# papan walnut: ubin serat (menyambung) + tepi kanan
_a = random.Random(12)
_serat = ['<path d="M0,0 L230,0 L230,240 L0,240 Z" fill="#5C3F2C"/>']
for i in range(58):
    y = i * 240 / 58 + _a.uniform(-1.5, 1.5)
    g = _a.uniform(-2.4, 2.4)
    y = min(236, max(3, y))
    _serat.append(f'<path d="M0,{n(y)} C70,{n(y + g)} 160,{n(y - g)} 230,{n(y)}" fill="none" stroke="{_a.choice(("#2B190C", "#2B190C", "#A77B55"))}" '
                  f'stroke-width="{n(_a.uniform(.6, 1.5))}" opacity="{n(_a.uniform(.14, .3))}"/>')
tulis('menu-kayu', 230, 240, ('', ''.join(_serat)))
tulis('menu-tepi', 10, 8,
      isi_('M0,0 L1,0 L1,8 L0,8 Z', '#C99B72', .35), isi_('M1,0 L5,0 L5,8 L1,8 Z', '#8A6244', .55),
      isi_('M5,0 L10,0 L10,8 L5,8 Z', '#24140A', .55), isi_('M9,0 L10,0 L10,8 L9,8 Z', '#C99B72', .35))
tulis('menu-alur', 16, 4, isi_('M0,0 L16,0 L16,1.6 L0,1.6 Z', '#1E0F06', .6), isi_('M0,1.6 L16,1.6 L16,2.8 L0,2.8 Z', '#E3BC92', .3))

# butir menu 206x48 (muka 194x36 di x 3..197, y 3..39)
tulis('menu-tombol-sentuh', 206, 48,
      ('', f'<path d="{kotak(3, 3, 194, 36, 7)}" fill="#FFE7C4" opacity=".13"/>'),
      ('', f'<path d="{kotak(3.5, 3.5, 193, 35, 6.5)}" fill="none" stroke="#FFE7C4" stroke-width="1" opacity=".3"/>'))
tulis('menu-tombol-tekan', 206, 48,
      ('', f'<path d="{kotak(3, 4, 194, 35, 7)}" fill="#1E0F06" opacity=".34"/>'),
      garis('M8,39.6 L192,39.6', '#FFE7C4', 1, .3))


def label_aktif(x, w):
    d = zigzag(x, 4, w, 34, 4, 2.4)
    return susun(jatuh(d, .55, 1, 2.4), isi_(d, '#F5EEDC'),
                 jepit('k', d, serat(x, 4, w, 34, 3, .35, .06, .8)),
                 garis(d, '#A8905F', .8, .7),
                 garis(f'M{x + 6},7.4 L{x + w - 6},7.4 M{x + 6},34.6 L{x + w - 6},34.6', '#C4AE83', 1, .9, '4 3'))


tulis('menu-tombol-aktif', 206, 48, label_aktif(3, 194))
tulis('menu-tombol-fokus', 206, 48, jahitan(kotak(1.5, 1.5, 197, 39, 8), '#FFF3D6', 1.6, 5, 3.6, .5))
tulis('menu-ciutombol-sentuh', 56, 48,
      ('', f'<path d="{kotak(3, 3, 44, 36, 7)}" fill="#FFE7C4" opacity=".14"/>'),
      ('', f'<path d="{kotak(3.5, 3.5, 43, 35, 6.5)}" fill="none" stroke="#FFE7C4" stroke-width="1" opacity=".3"/>'))
tulis('menu-ciutombol-tekan', 56, 48, ('', f'<path d="{kotak(3, 4, 44, 35, 7)}" fill="#1E0F06" opacity=".34"/>'))
tulis('menu-ciutombol-aktif', 56, 48, label_aktif(3, 44))
tulis('menu-ciutombol-fokus', 56, 48, jahitan(kotak(1.5, 1.5, 47, 39, 8), '#FFF3D6', 1.6, 5, 3.6, .5))

# jarum pentul penanda, dengan ekor benang
tulis('menu-pentul', 34, 30,
      garis('M6,23 L24,11', '#2C1A0A', 2, .3),
      benang('M26,8 C34,12 27,17 30,22 C32,25 28,27 29,29', BATA, 1.3, .25, .3),
      garis('M3,22 L24,8', '#7C828D', 2.2), garis('M3.4,21.4 L23,8.4', '#F2F4F6', .9),
      bayangan_bulat(26, 7, 5.6, .5, 1.4, 1, 2),
      ('<radialGradient id="r" cx=".34" cy=".3" r=".75"><stop offset="0" stop-color="#F08A72"/><stop offset=".55" stop-color="#B5432F"/>'
       '<stop offset="1" stop-color="#77231A"/></radialGradient>', '<circle cx="26" cy="7" r="6" fill="url(#r)"/>'),
      bulat(24, 5, 1.6, '#FFFFFF', .85))

# tombol ciut: pelat kuningan
for nama, dy, terang in (('diam', 0, 0), ('sentuh', -1, .2), ('tekan', 1.4, 0)):
    tulis('menu-ciut-' + nama, 34, 36,
          bayangan('b', 3, 4, 27, 27, 7, .55, 1.6, 1, 2.2),
          geser(0, dy, kuningan('u', 3, 3, 28, 28, 7), ('', f'<path d="{kotak(3, 3, 28, 28, 7)}" fill="#FFFFFF" opacity="{terang}"/>'),
                garis('M16.5,11 L10.5,17 L16.5,23 M24,11 L18,17 L24,23', '#3B2708', 2.4)))
tulis('menu-ciut-fokus', 34, 36, jahitan(kotak(1.2, 1.2, 31.6, 31.6, 8.5), '#FFF3D6', 1.5, 4, 3, .5))
tulis('menu-logo', 16, 16, bayangan_bulat(7.5, 7.5, 6, .5, 1.2, 1, 1.6),
      kancing('c', 7.5, 7.5, 6.6, 'bata', ((-2, 0), (2, 0)), 1.2))


# ikon 22x22
def ikon(nama, *ds, titik=()):
    for suf, warna in (('terang', '#F7EBD3'), ('gelap', TINTA)):
        tulis(f'ikon-{nama}-{suf}', 22, 22, *[garis(d, warna, 1.8) for d in ds], *[bulat(x, y, r, warna) for x, y, r in titik])


ikon('beranda', 'M3,10.5 L11,3.5 L19,10.5', 'M5.5,9 L5.5,18.5 L16.5,18.5 L16.5,9', 'M9.5,18 L9.5,13 L12.5,13 L12.5,18')
ikon('antrian', kotak(3.5, 4, 15, 4.4, 1.4), kotak(3.5, 12.6, 15, 4.4, 1.4), 'M6,19.8 L16,19.8')
ikon('pola', 'M7,3.5 L3,7 L5.5,10 L6.5,9.2 L6.5,18.5 L15.5,18.5 L15.5,9.2 L16.5,10 L19,7 L15,3.5 C13.5,6.5 8.5,6.5 7,3.5 Z', 'M11,9 L11,15')
ikon('mockup', kotak(3, 4, 16, 14, 2), 'M4,16 L9,10.5 L12.5,14 L14.5,12 L18.5,16', titik=((14.5, 8, 1.6),))
ikon('po', 'M5,9 C7,3.5 15,3.5 17.5,8', 'M17.8,3.8 L17.6,8.4 L13,8', 'M17,13 C15,18.5 7,18.5 4.5,14', 'M4.2,18.2 L4.4,13.6 L9,14')
ikon('vector', 'M5,16 C5,9 10,6 16,6', kotak(3, 15, 4, 4, .8), kotak(15, 4, 4, 4, .8), 'M16,11 L19,14 L13,19 L12,16 Z')
ikon('upscale', 'M12,3.5 L18.5,3.5 L18.5,10', 'M18,4 L11.5,10.5', kotak(3.5, 11.5, 7, 7, 1.2), 'M3.5,8 L3.5,3.5 L8,3.5', 'M18.5,14 L18.5,18.5 L14,18.5')
ikon('konversi', 'M4,8 L17,8 L13.5,4.5', 'M18,14 L5,14 L8.5,17.5')
ikon('toko', 'M4,9 L4,18.5 L18,18.5 L18,9', 'M3,8.5 L5,3.5 L17,3.5 L19,8.5 C17,11 15,11 13.6,8.8 C12,11 10,11 8.4,8.8 C7,11 5,11 3,8.5 Z', 'M9,18 L9,13.5 L13,13.5 L13,18')
ikon('tampilan', lingkar(11, 11, 8), titik=((8.4, 8.4, 1.5), (13.6, 8.4, 1.5), (8.4, 13.6, 1.5), (13.6, 13.6, 1.5)))
ikon('lapor', 'M4,4.5 L18,4.5 C19,4.5 19.5,5 19.5,6 L19.5,14 C19.5,15 19,15.5 18,15.5 L10,15.5 L5.5,19 L6,15.5 L4,15.5 C3,15.5 2.5,15 2.5,14 L2.5,6 C2.5,5 3,4.5 4,4.5 Z', 'M7,8.5 L15,8.5 M7,11.8 L12,11.8')
ikon('tentang', lingkar(11, 11, 8), 'M11,10 L11,15', titik=((11, 6.8, 1.3),))


# ================= panel: kertas pola =================
def panel(nama, muka, tepi):
    tulis(nama, 96, 112,
          bayangan('b', 8, 8, 80, 94, 5, .36, 5, 1.5, 4),
          ('', f'<path d="{kotak(8, 8, 80, 96, 4)}" fill="{muka}"/>'),
          ('', f'<path d="{kotak(8.5, 8.5, 79, 95, 3.6)}" fill="none" stroke="{tepi}" stroke-width="1" opacity=".55"/>'),
          garis('M12,9.6 L84,9.6', '#FFFFFF', 1.2, .9),
          slice_='24 24 28 24')


panel('panel-kertas', KERTAS, '#B29C70')
panel('panel-layar', '#FDFCF9', '#A9A49A')
# takik (notch) di tepi atas kertas pola
tulis('panel-takik', 14, 11,
      isi_('M1,0 L13,0 L7,9.4 Z', '#7E6B47', .85), isi_('M3,0 L11,0 L7,6.4 Z', '#4F4026', .55),
      garis('M13,.6 L7,10', '#FFFFFF', 1, .9))
# deret titik roda rader
tulis('pemisah', 14, 14,
      *[susun(elips(x, 8, 1.7, 1.3, '#FFFFFF', .9), elips(x, 7.2, 1.7, 1.3, '#8C744C', .9)) for x in (3.5, 10.5)])

# ================= kotakGambar: simpai bordir persegi =================
for nama, t, d_, g in (('diam', '#C69A69', '#AD7F50', '#8A6038'), ('sentuh', '#D6AC7A', '#BE905F', '#966C42'), ('tekan', '#B48858', '#9A6F44', '#7A5330')):
    tulis('simpai-' + nama, 72, 72,
          bayangan('b', 4, 4, 62, 62, 20, .42 if nama != 'tekan' else .22, 3, 1.5, 3),
          (lg('w', [(0, t), (.5, d_), (1, g)], 0, 0, .7, 1), f'<path d="{kotak(3, 3, 64, 64, 20)}" fill="url(#w)"/>'),
          garis(kotak(4, 4, 62, 62, 19), '#FFE6C0', 1.2, .6),
          garis(kotak(7.6, 7.6, 54.8, 54.8, 15.6), '#4A2D14', 1.1, .65),
          garis(kotak(3.4, 3.4, 63.2, 63.2, 19.6), '#5C3A1C', .8, .7),
          ('', f'<path d="{kotak(8.6, 8.6, 52.8, 52.8, 14.6)}" fill="#F1E9D5"/>'),
          garis(kotak(9.8, 10, 50.4, 50.2, 13.6), '#6B4A28', 2, .2),
          slice_='26 26 26 26')
tulis('simpai-anyam', 6, 6, ubin_anyam(6, .5, .075))
tulis('simpai-sekrup', 30, 18,
      bayangan('b', 6, 5, 18, 9, 3, .4, 1.4, 1, 2),
      kuningan('a', 3, 6, 24, 6, 2.4), kuningan('c', 9, 2, 12, 14, 3),
      garis('M12,5 L12,13 M15,5 L15,13 M18,5 L18,13', '#5E4314', 1, .7))
_potong = 'M19,4 L4,13 L10,24 L14,22 L14,42 C20,45 28,45 34,42 L34,22 L38,24 L44,13 L29,4 C27,10 21,10 19,4 Z'
tulis('kotak-ikon', 48, 48,
      jatuh(_potong, .26, 1, 2, (3,)),
      isi_(_potong, '#EBD9B0'), garis(_potong, '#6B5430', 1.4),
      garis('M24,15 L24,37 M20.6,19 L24,14.6 L27.4,19', '#8C6F3E', 1.3),
      bulat(38, 38, 8.4, BATA), garis('M38,34 L38,42 M34,38 L42,38', KREM, 2.2))
tulis('kotak-jarum', 44, 20,
      garis('M3,18 L40,6', '#2C1A0A', 2.6, .22),
      garis('M3,15 L38,4', '#7C828D', 2.6), garis('M4,14.2 L36,4.2', '#F4F6F8', 1),
      benang('M37,4 C43,2 43,10 38,12 C34,14 37,18 42,17', BATA, 1.4, .2, .3))
tulis('kotak-bingkai', 40, 40,
      ('', f'<path d="{kotak(3, 3, 34, 34, 7)}" fill="#FBFAF7"/>'),
      garis(kotak(3, 3, 34, 34, 7), '#9B958A', 1.2), slice_='12 12 12 12')
tulis('kotak-fokus', 72, 72, jahitan(kotak(2, 2, 68, 68, 21), BATA, 2, 6, 4, .2), slice_='26 26 26 26')

# ================= jalur: tepi selvage =================
tulis('jalur', 64, 31,
      bayangan('b', 2, 3, 60, 25, 2, .26, 1.6, .8, 1.8),
      ('', f'<path d="{kotak(2, 2, 60, 26, 2)}" fill="#F0E6CE"/>'),
      garis('M2,2.6 L62,2.6', '#FFFFFF', 1, .8),
      ('', f'<path d="{kotak(2, 23.4, 60, 4.6, 1)}" fill="#D9C8A0"/>'),
      garis('M2,23.4 L62,23.4', '#8C744C', .8, .7), garis(kotak(2.4, 2.4, 59.2, 25.2, 2), '#9C855A', .8, .7),
      slice_='10 10 10 10')
tulis('jalur-cetak', 18, 3, bulat(3, 1.5, 1.2, BATA), bulat(9, 1.5, 1.2, SAGE), garis('M13,1.5 L16,1.5', '#6B5430', 1.4))

# ================= lencana: label woven kecil =================
_l = zigzag(3, 2, 40, 22, 4, 2)
tulis('lencana', 46, 28,
      jatuh(_l, .34, .6, 1.8, (3, 1)),
      (lg('m', [(0, '#C25039'), (.5, '#AC3D2A'), (1, '#98301F')]), f'<path d="{_l}" fill="url(#m)"/>'),
      jepit('k', _l, serat(3, 2, 40, 22, 3, .14, .14, .9)),
      garis('M7,5.4 L39,5.4 M7,20.6 L39,20.6', KREM, 1, .75, '3 2.4'),
      slice_='10 12 10 12')

# ================= pesan: contoh kain bertepi zigzag =================
for nama, muka, tepi, sisi_ in (('biasa', '#FCF8EC', '#A8905F', SAGE), ('masalah', '#FBEDE6', '#B5432F', BATA)):
    tulis('pesan-' + nama, 48, 48,
          ('', f'<path d="M4,6 L44,6 L44,48 L4,48 Z" fill="{muka}"/>'),
          garis('M4.5,48 L4.5,6.5 L43.5,6.5 L43.5,48', tepi, 1, .6),
          ('', f'<path d="M4,6 L9,6 L9,48 L4,48 Z" fill="{sisi_}"/>'),
          slice_='16 16 8 16')
    gigi = 'M0,0 ' + 'L0,0 ' + ' '.join(f'L{x + 4},6 L{x + 8},0' for x in range(0, 8, 8))
    tulis('pesan-gerigi-' + nama, 8, 9,
          isi_('M0,1.8 L4,7.8 L8,1.8 Z', '#3A2614', .18),
          isi_('M0,0 L4,6 L8,0 Z', muka), garis('M0,0 L4,6 L8,0', tepi, .9, .7))
tulis('pesan-kusut', 34, 30,
      benang('M3,22 C8,6 24,2 24,13 C24,24 8,22 12,12 C16,3 32,9 28,19 C25,27 14,26 18,16 C21,9 26,22 31,26', BATA, 1.5, .25, .3))

# ================= progres: ritsleting =================
tulis('progres-kain', 270, 112,
      bayangan('b', 9, 8, 252, 94, 12, .36, 5, 1.5, 4),
      (lg('m', [(0, '#6A8773'), (.5, '#5E7A68'), (1, '#4C6555')], 0, 0, .3, 1), f'<path d="{kotak(8, 8, 254, 96, 12)}" fill="url(#m)"/>'),
      jepit('k', kotak(8, 8, 254, 96, 12), serat(8, 8, 254, 96, 4, .08, .1, .8)),
      garis(kotak(9, 9, 252, 94, 11), '#C9DAC9', 1.2, .5),
      jahitan(kotak(15, 15, 240, 82, 8), '#EFE5CB', 1.3, 4.5, 3.4, .35),
      ('', '<path d="M16,40 L254,40 L254,74 L16,74 Z" fill="#2F4137"/>'),
      garis('M16,40.5 L254,40.5', '#1B2821', 1.4, .8), garis('M16,73.6 L254,73.6', '#A9C2B0', 1, .6))
# gigi terbuka: dua baris terpisah
tulis('progres-buka', 8, 34,
      *[susun(('', f'<path d="{kotak(1.2, y, 5.2, 7, 1.6)}" fill="#C7A055"/>'), garis(f'M2.6,{y + 1.4} L5,{y + 1.4}', '#FFF1BD', 1.2),
              garis(kotak(1.2, y, 5.2, 7, 1.6), '#6B4E18', .8, .8)) for y in (2, 25)],
      garis('M0,2 L8,2 M0,32 L8,32', '#8A6A28', 1.6))
# gigi tertutup: saling mengunci di tengah
tulis('progres-tutup', 8, 34,
      ('', '<path d="M0,0 L8,0 L8,34 L0,34 Z" fill="#566F60"/>'),
      garis('M0,8 L8,8 M0,26 L8,26', '#D9C48B', 1.4, .8, '3 2'),
      ('', f'<path d="{kotak(.3, 11, 3.6, 10.6, 1.4)}" fill="#E0BD70"/><path d="{kotak(4.3, 13, 3.6, 10.6, 1.4)}" fill="#B68C42"/>'),
      garis(kotak(.3, 11, 3.6, 10.6, 1.4), '#5E4314', .7, .9), garis(kotak(4.3, 13, 3.6, 10.6, 1.4), '#5E4314', .7, .9),
      garis('M1.4,12.6 L1.4,19 M5.4,14.6 L5.4,21', '#FFF3C6', 1, .9))
# mulut V tepat di depan kepala tarik
tulis('progres-mulut', 24, 34,
      isi_('M0,11 C8,10 14,5 24,2 L24,32 C14,29 8,24 0,23 Z', '#24332B'),
      *[susun(('', f'<path d="{kotak(x, y, 5, 6.4, 1.5)}" fill="#C7A055"/>'), garis(kotak(x, y, 5, 6.4, 1.5), '#6B4E18', .8, .8))
        for x, y in ((2, 7), (9, 4.6), (16, 2), (2, 21), (9, 23.4), (16, 25.6))])
tulis('progres-kepala', 30, 58,
      bayangan('b', 6, 8, 19, 24, 7, .46, 2, 1.5, 3),
      garis('M14,30 L14,38', '#6B4E18', 4), kuningan('a', 5, 7, 20, 26, 8), kuningan('c', 10, 12, 10, 14, 4),
      bayangan('d', 8, 37, 13, 17, 5, .4, 1.4, 1, 2),
      ('', f'<path d="{kotak(8, 34, 13, 20, 5)}" fill="#B5432F"/>'),
      garis(kotak(8.6, 34.6, 11.8, 18.8, 4.4), '#6F2417', 1, .9),
      ('', f'<path d="{kotak(11.5, 38, 6, 4, 2)}" fill="#6B4E18"/>'),
      garis('M11,48 L18,48 M11,51 L18,51', KREM, 1, .8, '2 1.6'))
tulis('progres-ujung', 12, 34, bayangan('b', 2, 9, 7, 17, 2, .4, 1.2, 1, 2), kuningan('a', 2, 8, 8, 18, 2))
# label gantung persen
_t = 'M14,6 L82,6 C85,6 86,7 86,10 L86,38 C86,41 85,42 82,42 L14,42 L3,28 L3,20 Z'
tulis('progres-label', 92, 50,
      jatuh(_t, .4, 1.2, 2.6), isi_(_t, KERTAS), garis(_t, '#9C855A', 1),
      garis('M20,10 L80,10 M20,38 L80,38', '#C4AE83', 1, .9, '4 3'),
      bulat(12, 24, 4, '#D9B667'), bulat(12, 24, 2, '#4A3418'))
tulis('progres-tali', 40, 44, benang('M32,6 C14,4 4,14 8,24 C11,32 20,32 24,42', BATA, 1.6, .25, .35))
tulis('progres-simpul', 34, 34,
      benang('M17,17 C6,4 2,18 17,17 C32,4 34,18 17,17 M17,17 C14,24 10,26 8,31 M17,17 C21,24 24,26 27,30', BATA, 2.2, .3, .4),
      bulat(17, 17, 3.4, BATA), bulat(16, 16, 1.2, '#F2B4A4'))

print('aset b-* selesai')

"""Aset grup A tema Saku (awalan a-). Jalankan: py -3.12 alat/saku/gen_a.py"""
from umum import *

L = lambda x1, y1, x2, y2: f'M{n(x1)},{n(y1)} L{n(x2)},{n(y2)}'


def garis(d, warna, tebal, op=1.0):
    return '', (f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" opacity="{n(op)}" '
                f'stroke-linecap="round" stroke-linejoin="round"/>')


def isi_(d, warna, op=1.0):
    return '', f'<path d="{d}" fill="{warna}" opacity="{n(op)}"/>'


def tulis(nama, w, h, *b, sl=None):
    d, i = susun(*b)
    simpan(nama, w, h, i, d, sl)


def muka(nama, w, h, r, bahan, sl=None, butir=.07, seed=11, terang=0.0, gelap=0.0, *extra):
    b = [pelat('m', 0, 0, w, h, r, bahan, butir, seed)]
    if terang:
        b.append(isi_(kotak(0, 0, w, h, r), '#FFFFFF', terang))
    if gelap:
        b.append(isi_(kotak(0, 0, w, h, r), '#1A0F14', gelap))
    tulis(nama, w, h, *b, *extra, sl=sl)


# ---------- LED dan cincin fokus ----------
for s, on in (('mati', False), ('nyala', True)):
    tulis(f'a-led-{s}', 22, 14, led('l', 11, 7, 12, 5, on))
    tulis(f'a-led-kecil-{s}', 16, 10, led('l', 8, 5, 8, 3.2, on))
tulis('a-fokus', 40, 40, cincin_fokus('f', 3, 3, 34, 34, 11), sl='16 16 16 16')

# ---------- tombol utama ----------
tulis('a-utama-ceruk', 60, 44, ceruk('c', 0, 0, 60, 44, 12), sl='15 15 15 15')
muka('a-utama-muka-diam', 110, 30, 9, 'oranye', '11 14 11 14')
muka('a-utama-muka-sentuh', 110, 30, 9, 'oranye', '11 14 11 14', terang=.1)
muka('a-utama-muka-tekan', 110, 30, 9, 'oranye', '11 14 11 14', gelap=.04)
muka('a-utama-muka-mati', 110, 30, 9, 'mati', '11 14 11 14')
tulis('a-utama-sisi', 110, 30, sisi('s', 0, 0, 110, 30, 9, 'oranye'), sl='11 14 11 14')
tulis('a-utama-sisi-mati', 110, 30, sisi('s', 0, 0, 110, 30, 9, 'mati'), sl='11 14 11 14')

# ---------- tombol kecil ----------
tulis('a-kecil-ceruk', 60, 32, ceruk('c', 0, 0, 60, 32, 10), sl='11 11 11 11')
for bahan in ('gading', 'ungu'):
    muka(f'a-kecil-muka-{bahan}-diam', 100, 23, 7, bahan, '9 11 9 11')
    muka(f'a-kecil-muka-{bahan}-sentuh', 100, 23, 7, bahan, '9 11 9 11', terang=.35)
    muka(f'a-kecil-muka-{bahan}-tekan', 100, 23, 7, bahan, '9 11 9 11', gelap=.05)
    tulis(f'a-kecil-sisi-{bahan}', 100, 23, sisi('s', 0, 0, 100, 23, 7, bahan), sl='9 11 9 11')
muka('a-kecil-muka-mati', 100, 23, 7, 'mati', '9 11 9 11')
tulis('a-kecil-sisi-mati', 100, 23, sisi('s', 0, 0, 100, 23, 7, 'mati'), sl='9 11 9 11')

# ---------- ukuran: tujuh tutup di satu ceruk ----------
tulis('a-ukuran-ceruk', 60, 40, ceruk('c', 0, 0, 60, 40, 11), sl='14 14 14 14')
for nama, bahan, t, g in (('diam', 'gading', 0, 0), ('sentuh', 'gading', .4, 0), ('tekan', 'gading', 0, .06),
                          ('aktif', 'oranye', 0, 0), ('banyak', 'ungu', 0, 0), ('mati', 'mati', 0, 0)):
    muka(f'a-chip-muka-{nama}', 32, 27, 7, bahan, butir=.08, terang=t, gelap=g)
for nama, bahan in (('gading', 'gading'), ('aktif', 'oranye'), ('banyak', 'ungu'), ('mati', 'mati')):
    tulis(f'a-chip-sisi-{nama}', 32, 27, sisi('s', 0, 0, 32, 27, 7, bahan))


# ---------- pilihan: sakelar geser ----------
def alur_genggam(w, h):
    """dua pasang alur genggam di tepi kenop (di luar bagian yang melar)"""
    b = []
    for x in (6, 9.5, w - 9.5, w - 6):
        b += [garis(L(x + .8, h * .32, x + .8, h * .68), '#FFFFFF', 1.1, .75), garis(L(x, h * .32, x, h * .68), '#3A2858', 1.1, .42)]
    return b


tulis('a-pilihan-ceruk', 60, 44, ceruk('c', 0, 0, 60, 44, 13), sl='15 15 15 15')
for nama, t, g in (('diam', 0, 0), ('sentuh', .18, 0)):
    muka(f'a-pilihan-muka-{nama}', 100, 31, 9, 'ungu', '11 14 11 14', .07, 11, t, g, *alur_genggam(100, 31))
tulis('a-pilihan-sisi', 100, 31, sisi('s', 0, 0, 100, 31, 9, 'ungu'), sl='11 14 11 14')
muka('a-pilihan-muka-mati', 100, 31, 9, 'mati', '11 14 11 14', .07, 11, 0, 0, *alur_genggam(100, 31))
tulis('a-pilihan-sisi-mati', 100, 31, sisi('s', 0, 0, 100, 31, 9, 'mati'), sl='11 14 11 14')

# ---------- centang: tombol kunci kotak ----------
tulis('a-centang-ceruk', 32, 34, ceruk('c', 1, 2, 30, 31, 9))
for nama, bahan, t in (('diam', 'gading', 0), ('sentuh', 'gading', .4), ('aktif', 'oranye', 0), ('mati', 'mati', 0)):
    muka(f'a-centang-muka-{nama}', 24, 23, 6, bahan, butir=.08, terang=t)
for nama, bahan in (('gading', 'gading'), ('aktif', 'oranye'), ('mati', 'mati')):
    tulis(f'a-centang-sisi-{nama}', 24, 23, sisi('s', 0, 0, 24, 23, 6, bahan))
for nama, w in (('a-centang-tanda', TINTA), ('a-centang-tanda-mati', REDUP)):
    tulis(nama, 24, 23, garis('M6.5,14.2 L10.4,18 L17.8,10.4', '#FFFFFF', 2.8, .45), garis('M6.5,13.3 L10.4,17.1 L17.8,9.5', w, 2.8))

# ---------- slider: fader bergaris ukur ----------
tulis('a-slider-alur', 40, 10, ceruk('c', 0, 0, 40, 10, 4.4), sl='4 6 5 6')
tulis('a-slider-isi', 16, 4, ('', f'<path d="{kotak(0, 0, 16, 4, 2)}" fill="{ORANYE}"/>'),
      isi_(kotak(1, .5, 14, 1.2, .6), '#FFFFFF', .45), sl='1 3 1 3')
tulis('a-slider-ukur', 40, 6, *[garis(L(x, .8, x, 5.2 if x == 5 else 3.4), TINTA, 1, .5) for x in (5, 15, 25, 35)])


def fader(nama, bahan, t=0.0, g=0.0, strip=ORANYE):
    b = [bayangan('b', 3, 3, 16, 23, 5, .5, 1.6, 1, 2.5), sisi('s', 3, 6, 16, 21, 5, bahan), pelat('m', 3, 2, 16, 21, 5, bahan, .1)]
    if t:
        b.append(isi_(kotak(3, 2, 16, 21, 5), '#FFFFFF', t))
    for y in (7, 18):
        b += [garis(L(6.5, y + .9, 15.5, y + .9), '#FFFFFF', 1, .8), garis(L(6.5, y, 15.5, y), '#2A2430', 1, .45)]
    b += [('', f'<path d="{kotak(5, 11, 12, 3, 1.5)}" fill="{strip}"/>'), isi_(kotak(5, 14, 12, 1, .5), '#FFFFFF', .7)]
    tulis(nama, 24, 30, *b)


fader('a-slider-cap-diam', 'gading')
fader('a-slider-cap-sentuh', 'gading', t=.45)
fader('a-slider-cap-mati', 'mati', strip='#8E8B86')
tulis('a-slider-fokus', 28, 34, cincin_fokus('f', 3, 3, 22, 28, 8))


# ---------- isian: slot kertas label di bingkai gelap ----------
def bingkai(nama, kertas_warna, terang=0.0):
    w, h = 80, 34
    b = [pelat('b', 0, 0, w, h, 9, 'gelap', 0, 23, .9)]
    if terang:
        b.append(isi_(kotak(0, 0, w, h, 9), '#FFFFFF', terang))
    d = f'<clipPath id="kk"><path d="{kotak(4, 4, w - 8, h - 8, 5)}"/></clipPath>'
    i = (f'<path d="{kotak(3.4, 3.6, w - 6.8, h - 6, 5.4)}" fill="#FFFFFF" opacity=".28"/>'
         f'<path d="{kotak(3.4, 3, w - 6.8, h - 7, 5.4)}" fill="#08060A"/>'
         f'<path d="{kotak(4, 4, w - 8, h - 8, 5)}" fill="{kertas_warna}"/>'
         f'<g clip-path="url(#kk)" fill="none" stroke="#1B1410"><path d="{kotak(3, 5, w - 6, h - 4, 6)}" stroke-width="2" opacity=".24"/>'
         f'<path d="{kotak(3, 6.4, w - 6, h - 4, 6)}" stroke-width="2" opacity=".1"/></g>')
    tulis(nama, w, h, *b, (d, i), sl='11 12 11 12')


bingkai('a-isian-diam', KERTAS)
bingkai('a-isian-sentuh', '#FFFDF7', .08)
bingkai('a-isian-mati', '#D9D6CE')
_n = kotak(3.2, 3.2, 73.6, 27.6, 5.6)
tulis('a-isian-nyala', 80, 34,
      ('', f'<path d="{_n}" fill="none" stroke="{LED}" stroke-width="4.6" opacity=".35"/>'
           f'<path d="{_n}" fill="none" stroke="{ORANYE}" stroke-width="1.8"/>'
           f'<path d="{kotak(1, 1, 78, 32, 8)}" fill="none" stroke="{LED}" stroke-width="1.6"/>'), sl='11 12 11 12')

# ---------- pilihanTurun: tombol di slot + struk ----------
for nama, bahan, t in (('diam', 'gading', 0), ('sentuh', 'gading', .45), ('aktif', 'oranye', 0), ('mati', 'mati', 0)):
    w = REDUP if nama == 'mati' else TINTA
    b = [sisi('s', 0, 3, 28, 22, 5, bahan), pelat('m', 0, 0, 28, 22, 5, bahan, .09)]
    if t:
        b.append(isi_(kotak(0, 0, 28, 22, 5), '#FFFFFF', t))
    tulis(f'a-turun-kunci-{nama}', 28, 26, *b)
    tulis(f'a-turun-panah-{nama}', 12, 12, garis('M2.5,4.5 L6,8 L9.5,4.5', w, 2.2))

# struk bergerigi (ruang bayangan 4 px kiri-kanan, 6 px bawah). tengah 64 = 8 gigi, diulang "round"
_d, _i = kertas('q', 4, 0, 80, 44, gigi_bawah=True, lebar_gigi=8, dalam=4)
_path = _i.split(' d="')[1].split('"')[0]
_bay = ''.join(f'<path d="{_path}" fill="#08060A" opacity=".13" transform="translate({x} {y})"/>' for x, y in ((-2.5, 2), (2.5, 2), (-1, 4), (1, 5)))
tulis('a-turun-struk', 88, 50, ('', _bay), (_d, _i), isi_(kotak(4, 0, 80, 4, 0), '#1A1420', .16), sl='8 12 12 12')
tulis('a-turun-mulut', 40, 10, pelat('m', 0, 0, 40, 10, 5, 'gelap', 0), ('', f'<path d="{kotak(5, 4, 30, 3, 1.5)}" fill="#050406"/>'), sl='4 9 5 9')
tulis('a-turun-sorot', 40, 28, ('', f'<path d="{kotak(1, 1, 38, 26, 7)}" fill="#E2D3FD"/><path d="{kotak(4, 6, 3.5, 16, 1.7)}" fill="#8F63D6"/>'), sl='10 12 10 12')
tulis('a-turun-tanda', 14, 14, garis('M3,7.4 L5.8,10.2 L11,4.4', TINTA, 2.2))


# ---------- angka: jendela balik + roda gerigi ----------
def jendela(nama, terang=0.0, op=1.0):
    b = [layar('y', 0, 0, 118, 34, 9, 3, kilap=False)]
    if terang:
        b.append(isi_(kotak(0, 0, 118, 34, 9), '#FFFFFF', terang))
    tulis(nama, 118, 34, *b)


jendela('a-angka-jendela-diam')
jendela('a-angka-jendela-sentuh', .1)
tulis('a-angka-jendela-mati', 118, 34, pelat('m', 0, 0, 118, 34, 9, 'mati', .08),
      ('', f'<path d="{kotak(3, 3, 112, 28, 6)}" fill="#9C9992"/>'))
tulis('a-angka-nyala', 118, 34, ('', f'<path d="{kotak(3, 3, 112, 28, 6)}" fill="none" stroke="{ORANYE}" stroke-width="1.6"/>'))
tulis('a-angka-fokus', 124, 40, cincin_fokus('f', 3, 3, 118, 34, 10))


def kartu(nama, atas, bawah):
    tulis(nama, 11, 24, (lg('k', [(0, atas), (.48, bawah), (.52, '#1D1C20'), (.56, atas), (1, '#2A292D')]),
                         f'<path d="{kotak(.4, 0, 10.2, 24, 2.4)}" fill="url(#k)"/>'),
          isi_(kotak(1.4, .5, 8.2, .9, .4), '#FFFFFF', .28))


kartu('a-angka-kartu', '#4A494E', '#37363B')
kartu('a-angka-kartu-mati', '#65626A', '#535058')

import math


def roda(nama, terang, dasar, gelap):
    pts = []
    gigi = 8
    for k in range(gigi):
        for f, r in ((0, 7.2), (.16, 9.6), (.46, 9.6), (.62, 7.2)):
            a = (k + f) / gigi * 2 * math.pi
            pts.append((10 + r * math.cos(a), 10 + r * math.sin(a)))
    d = 'M' + ' L'.join(f'{n(x)},{n(y)}' for x, y in pts) + ' Z'
    tulis(nama, 20, 20, (lg('r', [(0, terang), (.5, dasar), (1, gelap)], 0, 0, 1, 1), f'<path d="{d}" fill="url(#r)"/>'
                         f'<circle cx="10" cy="10" r="4.6" fill="{gelap}"/><circle cx="10" cy="10" r="3.4" fill="url(#r)"/>'
                         f'<circle cx="10" cy="10" r="1.3" fill="#151318"/>'),
          garis(L(10, 3.4, 10, 5.2), '#151318', 1.4, .6))


roda('a-angka-roda', '#CFCBC4', '#8F8B87', '#47434C')
roda('a-angka-roda-mati', '#C9C6BE', '#ACA9A2', '#8A8790')


# ---------- info: tombol bulat + balon layar kecil ----------
def koin(nama, bahan, t=0.0, huruf=TINTA, turun=0.0, nyala=False):
    y = 1 + turun
    b = []
    if nyala:
        b.append(cincin_fokus('f', 3, y + 1, 20, 20, 10))
    b += [bayangan('b', 3, 4, 20, 20, 10, .45, 1.3, .6, 1.5), sisi('s', 3, 5, 20, 20, 10, bahan),
          pelat('m', 3, y + (1 if nyala else 0), 20, 20, 10, bahan, .08)]
    if nyala:
        b.append(cincin_fokus('g', 3, y + 1, 20, 20, 10))
    if t:
        b.append(isi_(kotak(3, y, 20, 20, 10), '#FFFFFF', t))
    cy = y + (1 if nyala else 0)
    b += [('', f'<circle cx="13" cy="{n(cy + 5.8)}" r="1.9" fill="{huruf}"/>'),
          ('', f'<path d="{kotak(11.4, cy + 8.8, 3.2, 7.6, 1.2)}" fill="{huruf}"/>')]
    tulis(nama, 26, 28, *b)


koin('a-info-diam', 'gading')
koin('a-info-sentuh', 'gading', t=.5)
koin('a-info-tekan', 'gading', turun=2.4)
koin('a-info-aktif', 'oranye', turun=2)
koin('a-info-mati', 'mati', huruf=REDUP)
_b = layar('y', 4, 2, 80, 44, 11, 4, kilap=False)
tulis('a-info-balon', 88, 52, bayangan('b', 4, 2, 80, 44, 11, .5, 2.4, 0, 3), _b, sl='18 18 20 18')
tulis('a-info-ekor', 18, 10, isi_('M1,10 L9,1 L17,10 Z', GELAP), garis('M1,9.6 L9,1.4 L17,9.6', '#77747C', 1))
print('ok', len(list(ASET.glob('a-*.svg'))), 'aset')

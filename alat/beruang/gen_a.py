"""Aset grup A tema Beruang Hutan (awalan a-) + baju-beruang.svg. Jalankan: py -3.12 alat/beruang/gen_a.py"""
from umum import *

L = lambda x1, y1, x2, y2: poli([(x1, y1), (x2, y2)], False)


def tulis(nama, w, h, *b, sl=None):
    d, i = susun(*b)
    simpan(nama, w, h, i, d, sl)


def bulat(cx, cy, r, warna, op=1.0):
    return '', f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="{warna}" opacity="{n(op)}"/>'


def gradien(i, d, stops, x1=0, y1=0, x2=0, y2=1):
    return lg(i, stops, x1, y1, x2, y2), f'<path d="{d}" fill="url(#{i})"/>'


def cincin_fokus(d):
    """garis fokus: alas terang + garis madu tua"""
    return susun(garis(d, '#FFFDF4', 4, .95), garis(d, AKSEN, 2))


# ---------- fokus bersama ----------
tulis('a-fokus', 40, 40, cincin_fokus(kotak(2.5, 2.5, 35, 35, 11)), sl='14 14 14 14')
tulis('a-fokus-batu', 56, 50, cincin_fokus(kerikil(2.5, 2.5, 51, 45, (19, 22, 18, 21))), sl='23 26 23 26')
tulis('a-fokus-bulat', 40, 40, cincin_fokus(lingkar(20, 20, 17.5)))


# ---------- tombol utama: batu sungai madu ----------
SUDUT = (13, 19, 11, 17)


def batu_utama(nama, warna, t=0.0, gelap=0.0):
    b = [batu('s', 0, 0, 100, 36, warna, SUDUT, 3.6, 17)]
    muka = kerikil(0, 0, 100, 32.4, SUDUT)
    # bercak mineral khas batu sungai, hanya di kedua ujung (tidak ikut melar)
    tua = WARNA[warna][3]
    for cx, cy, rx, ry, op in ((5.5, 20, 2.6, 1.7, .5), (13, 25.5, 1.7, 1.2, .45), (17.5, 6.5, 1.2, .9, .4), (7, 11.5, 1, .8, .45),
                               (90, 23.5, 3, 1.9, .4), (82, 9, 1.3, 1, .4), (94.5, 14.5, 1.4, 1.1, .5), (78, 26, 1.1, .8, .45)):
        b.append(isi_(elips(cx, cy, rx, ry), tua, op))
        b.append(garis(f'M{n(cx - rx * .6)},{n(cy + ry + .3)} L{n(cx + rx * .6)},{n(cy + ry + .3)}', '#FFF6D8', .6, .7))
    if t:
        b.append(isi_(muka, '#FFF4D0', t))
    if gelap:
        b.append(isi_(muka, '#5A3300', gelap))
    tulis(f'a-utama-muka-{nama}', 100, 36, *b, sl='17 32 17 24')


batu_utama('diam', 'madu')
batu_utama('sentuh', 'madu_terang')
batu_utama('tekan', 'madu', gelap=.07)
batu_utama('mati', 'mati')


def lembut(bentuk, x, y, w, h, opasitas, kabur):
    """bayangan lembut mengikuti bentuk: lapisan mengembang tipis (tanpa tepi keras)"""
    return '', ''.join(f'<path d="{bentuk(x - e * kabur, y - e * kabur, w + 2 * e * kabur, h + 2 * e * kabur, e * kabur)}" fill="{BAYANG}" '
                       f'opacity="{n(opasitas / 5.4)}"/>' for e in (1, .66, .33, 0, -.3, -.6, -.9))


def _sudut_bayang(x, y, w, h, e):
    return kerikil(x, y, w, h, tuple(max(2, r + e) for r in SUDUT))


tulis('a-utama-bayang', 108, 46, lembut(_sudut_bayang, 3.8, 6.6, 100, 34, .46, 2.6), sl='19 36 19 28')
tulis('a-utama-bayang-rapat', 108, 46, lembut(_sudut_bayang, 4.4, 8.2, 99, 31.6, .44, 1.1), sl='19 36 19 28')
# riak air di bawah batu saat dilepas (dimelarkan penuh)
tulis('a-utama-riak', 160, 56,
      garis(elips(80, 28, 75, 23), '#4E8583', 2.6, .85), garis(elips(80, 29, 77.8, 26), '#FFFFFF', 1.8, 1),
      garis(elips(80, 27.5, 68, 19.5), '#4E8583', 1, .45))


# ---------- tombol kecil: lembar kulit birch dengan ujung tergulung ----------
def birch_kecil(nama, warna, t=0.0, gelap=0.0):
    b = [kulit_birch('k', 0, 0, 96, 24, 5, warna, 9.5, 5, 2)]
    muka = kerikil(0, 0, 96, 22, (5, 3.5, 5, 4))
    if t:
        b.append(isi_(muka, '#FFFFFF', t))
    if gelap:
        b.append(isi_(muka, '#4A3414', gelap))
    tulis(f'a-kecil-muka-{nama}', 96, 24, *b, sl='8 16 9 16')


birch_kecil('diam', 'birch')
birch_kecil('sentuh', 'birch', t=.75)
birch_kecil('tekan', 'birch', gelap=.08)
birch_kecil('mati', 'mati')
tulis('a-kecil-bayang', 102, 30, bayangan('b', 4, 2, 95, 22, 5, .32, 1.6, -1.2, 2), sl='9 17 11 17')
tulis('a-kecil-bayang-angkat', 102, 30, bayangan('b', 4, 2, 95, 22, 5, .3, 2, -1.8, 3.4), sl='9 17 11 17')
tulis('a-kecil-bayang-rata', 102, 30, bayangan('b', 4, 4, 95, 20.5, 5, .28, .6, -.4, .8), sl='9 17 11 17')


def gulung(nama, t, d, g, tua):
    """gulungan kulit birch di ujung kanan: sisi dalam jingga, penampang spiral di bawah"""
    badan = 'M2.2,2.4 C4.4,.6 9.4,.6 11.6,2.4 L11.8,18.6 C10,21.4 4,21.4 2,18.6 Z'
    tulis(f'a-kecil-gulung{nama}', 15, 24,
          bayangan_bentuk(badan, .34, 1, -1.8, 1.2),
          gradien('g', badan, [(0, d), (.45, t), (.72, t), (1, g)], 0, 0, 1, 0),
          garis(badan, tua, .9, .9),
          garis(L(9.2, 3.6, 9.3, 16), '#FFF4DC', 1.4, .75),
          isi_(elips(6.9, 18.6, 4.9, 2.7), '#F3EBD6'), garis(elips(6.9, 18.6, 4.9, 2.7), tua, .9),
          garis('M5,18.8 C5,17.4 9.2,17.2 9.2,18.8 C9.2,20 6.4,20 6.6,18.8', tua, .8),
          lentisel(3, 4, 6, 12, 3, 4, (2, 4), tua, .7, .9))


gulung('', '#E2AD78', '#B47C4C', '#C08A58', '#6E4322')
gulung('-mati', '#C4C8C0', '#A3A89F', '#ADB1A9', '#6E736A')


# ---------- ukuran: irisan kayu ----------
def chip(nama, warna, kulit='kulit', t=0.0, gelap=0.0):
    w = WARNA[warna]
    b = [irisan_kayu('i', 2.5, 1.5, 35, 36, 12.5, warna, kulit, 3, False, 6, 2.8),
         garis(kotak(6.6, 5.1, 26.8, 25.9, 9), w[3], .7, .3)]
    muka = kotak(5.5, 4.05, 29, 27.95, 9.5)
    if t:
        b.append(isi_(muka, '#FFFFFF', t))
    if gelap:
        b.append(isi_(muka, '#4A2E08', gelap))
    tulis(f'a-chip-muka-{nama}', 40, 40, *b)


chip('diam', 'kayu_pucat')
chip('sentuh', 'kayu_pucat', t=.4)
chip('tekan', 'kayu_pucat', gelap=.09)
chip('aktif', 'madu_terang')
chip('banyak', 'daun_muda')
chip('mati', 'mati', 'mati')
tulis('a-chip-bayang', 40, 40, bayangan('b', 3, 2.5, 34, 34, 12, .4, 1.8, -1, 2))
tulis('a-chip-bayang-rapat', 40, 40, bayangan('b', 3, 2.5, 34, 34, 12, .36, .8, -.4, .7))
tulis('a-chip-daun', 40, 40, bayangan_bentuk(elips(33, 7, 5.4, 3.6), .2, 1, -1, 1.2), daun('f', 28.5, 10, 12.5, -44, 'daun', .64))
tulis('a-chip-daun-mati', 40, 40, daun('f', 28.5, 10, 12.5, -44, 'mati', .64, '#FFFFFF'))
tulis('a-chip-cincin', 42, 42, cincin_fokus(kotak(2.2, 2, 37.6, 38.4, 14)))


# ---------- pilihan: dua papan tergantung pada satu dahan ----------
def papan_bersih(p, x, y, w, h, r, warna, tebal=2.6):
    """papan pinus dengan serat hanya di pinggir atas/bawah: tengahnya bersih untuk tulisan"""
    terang, dasar, teduh, tua = WARNA[warna]
    muka = kotak(x, y, w, h - tebal, r)
    b = [isi_(kotak(x, y + tebal, w, h - tebal, r), tua),
         gradien(p, muka, [(0, terang), (.55, dasar), (1, teduh)])]
    for yy, naik, op in ((y + 3.4, .8, .42), (y + h - tebal - 3.6, -.7, .48), (y + h - tebal - 1.8, .3, .32)):
        b.append(garis(f'M{n(x + .8)},{n(yy)} C{n(x + w * .3)},{n(yy + naik)} {n(x + w * .66)},{n(yy - naik)} {n(x + w - .8)},{n(yy + naik * .4)}', tua, .7, op))
    b += [garis(f'M{n(x + r)},{n(y + 1)} L{n(x + w - r)},{n(y + 1)} C{n(x + w - 1)},{n(y + 1)} {n(x + w - 1)},{n(y + 1)} {n(x + w - 1)},{n(y + r + 1)} L{n(x + w - 1)},{n(y + h - tebal - r)}', '#FFF8E4', 1.2, .85),
          garis(muka, tua, .9, .85)]
    return susun(*b)


# ---------- pilihan: dua potongan kulit birch berdampingan, penanda madu ----------
for nama, warna, t in (('diam', 'birch', 0), ('sentuh', 'birch', .75), ('aktif', 'madu_terang', 0), ('mati', 'mati', 0), ('mati-aktif', 'mati', 0)):
    b = [kulit_birch('k', 0, 0, 80, 36, 7, warna, 0, 14, 3)]
    if not nama.endswith('aktif'):
        # lentisel di pojok atas/bawah saja supaya tidak menyentuh tulisan
        for x, y, sd in ((3, 2.4, 3), (2, 26.4, 4), (67, 1.6, 5), (68, 26, 6)):
            b.append(lentisel(x, y, 11, 5.4, 2, sd, (3.5, 8), '#6E7268' if warna == 'mati' else '#4B4130', .85, 1.2))
    muka = kerikil(0, 0, 80, 33, (7, 4.9, 7, 5.6))
    if t:
        b.append(isi_(muka, '#FFFFFF', t))
    if nama == 'aktif':
        b.append(garis(kotak(1.8, 1.8, 76.4, 29.4, 4.6), WARNA['madu'][3], 1.3, .8))
    if nama == 'mati-aktif':
        b += [isi_(muka, '#4A5546', .14), garis(kotak(1.8, 1.8, 76.4, 29.4, 4.6), '#6E766C', 1.3, .9)]
    tulis(f'a-birch-{nama}', 80, 36, *b, sl='10 14 13 14')
tulis('a-birch-bayang', 88, 44, bayangan('b', 5, 2, 79, 35, 7, .34, 2, -1.4, 2.4), sl='13 14 15 14')


# ---------- centang: mata kayu berlubang + daun ----------
def lubang(nama, kulit, kayu, rongga, dalam, t=0.0):
    kt, kd, ke, ku = WARNA[kulit]
    at, ad, ae, au = WARNA[kayu]
    b = [bayangan_bulat(15.4, 14.6, 12.4, .36, 1.6, -1, 1.8),
         bulat(15, 16, 12.6, ku),
         (rg('k', [(0, kt), (.7, kd), (1, ke)], .7, .28, .8), '<circle cx="15" cy="14.8" r="12.6" fill="url(#k)"/>'),
         gradien('r', lingkar(15, 14.8, 9.8), [(0, at), (1, ae)], .8, 0, .2, 1),
         garis(lingkar(15, 14.8, 9.8), au, .8),
         gradien('h', elips(15, 15, 7.3, 7.6), [(0, rongga), (1, dalam)], .8, 0, .2, 1),
         garis('M8.6,15.4 C9,20 12,22.4 15.6,22.4', '#FFF1CE', 1.1, .75),
         garis('M19.6,4.4 C23,6 25.4,9 26,12.6', '#FFE6C0', 1.1, .7)]
    for x1, y1, x2, y2 in ((4.6, 10, 6.6, 11.4), (7, 23.4, 8.6, 21.8), (23.6, 22, 22, 20.6), (13, 2.8, 13.4, 4.6)):
        b.append(garis(L(x1, y1, x2, y2), ku, .9, .85))
    if t:
        b.append(isi_(lingkar(15, 14.8, 12.6), '#FFF1D0', t))
    tulis(f'a-lubang-{nama}', 30, 30, *b)


lubang('diam', 'kulit', 'kayu_pucat', '#2B1A0D', '#5A3A20')
lubang('sentuh', 'kulit', 'kayu_pucat', '#3A2412', '#76502C', .14)
lubang('mati', 'mati', 'mati', '#9AA197', '#B7BDB3')
for nama, warna, tulang, tepi in (('', 'daun_muda', '#F4F8DC', '#24432B'), ('-mati', 'mati', '#FFFFFF', '#59625A')):
    tulis(f'a-centang-daun{nama}', 30, 30, bayangan_bentuk(elips(17, 13, 10, 7), .26, 2, -1.4, 2),
          daun('f', 1.5, 27.5, 36, -43, warna, .6, tulang))
    d = 'M9.8,15.4 L13.6,19 L20.6,11'
    tulis(f'a-centang-tanda{nama}', 30, 30, garis(d, tepi, 5), garis(d, '#FFFDF2', 2.6))


# ---------- slider: dahan + runjung pinus ----------
tulis('a-slider-dahan', 40, 16, bayangan('b', 2, 5, 37, 8, 4, .32, 1.2, -.6, 1.6), dahan('d', 0, 3.5, 40, 9, ujung=True), sl='0 10 0 10')
tulis('a-slider-isi', 24, 8,
      gradien('m', kotak(0, .8, 24, 6, 3), [(0, '#FFD77C'), (.5, '#E9A93A'), (1, '#A96E18')]),
      garis(kotak(.4, 1.2, 23.2, 5.2, 2.6), '#7A4C0C', .8, .9), garis(L(3, 2.4, 21, 2.4), '#FFF4CC', .9, .7), sl='3 6 3 6')
tulis('a-slider-lilit', 7, 8, garis(L(1.6, 6, 4.4, 2), '#7A4C0C', 1, .7), garis(L(2.8, 6, 5.6, 2), '#FFE7AC', .8, .7))
tulis('a-runjung-bayang', 32, 32, lembut(lambda x, y, w, h, e: elips(x + w / 2, y + h / 2, w / 2, h / 2), 6, 7, 18, 22, .45, 2.6))


def sisik(p, x, y, w, h, t, d, tepi, ujung):
    """satu sisik runjung: perisai membulat dengan ujung terang di bawah"""
    path = (f'M{n(x - w / 2)},{n(y - h * .45)} C{n(x - w * .3)},{n(y - h * .7)} {n(x + w * .3)},{n(y - h * .7)} {n(x + w / 2)},{n(y - h * .45)} '
            f'C{n(x + w / 2)},{n(y + h * .15)} {n(x + w * .18)},{n(y + h * .5)} {n(x)},{n(y + h * .55)} '
            f'C{n(x - w * .18)},{n(y + h * .5)} {n(x - w / 2)},{n(y + h * .15)} {n(x - w / 2)},{n(y - h * .45)} Z')
    return susun(gradien(p, path, [(0, d), (.55, d), (1, t)]), garis(path, tepi, .8),
                 garis(f'M{n(x - w * .17)},{n(y + h * .27)} C{n(x - w * .05)},{n(y + h * .45)} {n(x + w * .05)},{n(y + h * .45)} {n(x + w * .17)},{n(y + h * .27)}', ujung, 1.1))


def runjung(nama, t, d, tepi, ujung, inti):
    b = [garis('M15,24 C15,26 14,27.6 12.6,28.6', tepi, 2.4),
         gradien('c', 'M15,1.4 C21.4,5 25.6,11 25,17.4 C24.4,23.4 20,26.6 15,26.6 C10,26.6 5.6,23.4 5,17.4 C4.4,11 8.6,5 15,1.4 Z',
                 [(0, inti), (1, tepi)], 1, 0, 0, 1)]
    i = 0
    for y, xs, w in ((4.8, (15,), 6), (8.4, (12, 18), 7), (12.4, (9.2, 15, 20.8), 7.4), (16.8, (8.4, 15, 21.6), 8),
                     (21, (10.6, 19.4), 8.6), (23.6, (15,), 8)):
        for x in xs:
            b.append(sisik(f's{i}', x, y, w, 6.4, t, d, tepi, ujung))
            i += 1
    b.append(garis('M19.8,6.4 C22.4,9 23.8,11.6 24.2,14', '#FFF0CE', 1.2, .8))
    tulis(f'a-runjung-{nama}', 30, 30, *b)


runjung('diam', '#C58B52', '#8A5830', '#3A210F', '#F0CB93', '#6E4526')
runjung('sentuh', '#DDA566', '#A36C3C', '#452712', '#FFE2AE', '#835630')
runjung('mati', '#D3D7CF', '#B3B9AF', '#767D73', '#EEF0EB', '#9CA298')


# ---------- isian: kertas peta beralas selembar birch ----------
def isian(nama, warna, tepi, birch='birch', t=0.0):
    b = [bayangan('b', 3, 2.5, 75, 31, 5, .22, 1.4, -.8, 1.6),
         kertas_peta('q', 1, .5, 78, 31, 5, warna, tepi)]
    if t:
        b.append(isi_(kotak(2, 1.5, 76, 27, 4.4), '#FFFFFF', t))
    b.append(kulit_birch('k', 1, 26.5, 78, 8, 3, birch, 11, 9, 1.6))
    tulis(f'a-isian-{nama}', 80, 36, *b, sl='10 14 12 14')


isian('diam', 'kertas', .65)
isian('sentuh', 'kertas', 1, t=.55)
isian('mati', 'mati', .5, 'mati')
for nama, warna, op in (('', '#4A4232', .7), ('-mati', '#6E7268', .6)):
    tulis(f'a-isian-lentisel{nama}', 48, 6, lentisel(2, .4, 9, 3.4, 1, 3, (9, 9), warna, 1, 1.9), lentisel(15, 2.6, 4, 3, 1, 4, (4, 4), warna, 1, 1.5),
          lentisel(23, .2, 7, 3.4, 1, 8, (7, 7), warna, .9, 1.6), lentisel(35, 2.4, 10, 3.2, 1, 6, (10, 10), warna, .9, 1.7))
tulis('a-isian-garis', 24, 6, gradien('m', kotak(0, 1, 24, 3.6, 1.8), [(0, '#F3BC52'), (.45, '#D08E1C'), (1, '#8A5A12')]),
      garis(L(3, 2.1, 21, 2.1), '#FFE7A8', .8, .9), sl='2 5 2 5')


# ---------- pilihanTurun: muka laci kayu + tombol irisan ranting ----------
def laci(nama, warna='kayu', t=0.0):
    tua = WARNA[warna][3]
    b = [bayangan('b', 3, 2, 96, 31, 5, .4, 1.8, -1, 2),
         papan_bersih('m', 1.5, 1, 97, 33, 5, warna, 3),
         garis(kotak(6, 5, 88, 21, 3), tua, 1.1, .62),
         garis('M7,26.8 L92,26.8 C94.6,26.8 95,25.4 95,23 L95,7', '#FFF6DE', 1, .85)]
    if t:
        b.append(isi_(kotak(1.5, 1, 97, 30, 5), '#FFFFFF', t))
    tulis(f'a-laci-{nama}', 100, 35, *b, sl='12 40 13 14')


laci('diam')
laci('sentuh', t=.28)
laci('aktif', 'kayu_pucat')
laci('mati', 'mati')
for nama, warna, kulit, huruf in (('', 'kayu_pucat', 'kulit', TINTA), ('-mati', 'mati', 'mati', '#4C564E')):
    tulis(f'a-knop{nama}', 28, 28,
          bayangan_bulat(14.4, 13.6, 11, .45, 1.4, -1.2, 2),
          bulat(14, 15.2, 11.2, WARNA[kulit][3]),
          (rg('k', [(0, WARNA[kulit][0]), (1, WARNA[kulit][2])]), '<circle cx="14" cy="13.8" r="11.2" fill="url(#k)"/>'),
          (rg('m', [(0, WARNA[warna][0]), (1, WARNA[warna][1])]), '<circle cx="14" cy="13.8" r="8.8" fill="url(#m)"/>'),
          garis(lingkar(14, 13.8, 8.8), WARNA[warna][3], .8),
          garis('M17,4.2 C20.4,5.2 22.8,7.8 23.8,11', '#FFE9C4', 1.1, .7),
          garis('M9.8,12 L14,16.2 L18.2,12', huruf, 2.4))
tulis('a-daftar', 80, 60,
      bayangan('b', 6, 3, 70, 50, 6, .38, 3, -1.4, 3),
      kertas_peta('q', 3, 2, 74, 54, 6, 'kertas', .9),
      papan_bersih('w', 2, 1, 76, 7, 3, 'kayu', 1.6), sl='14 10 16 10')
tulis('a-daftar-sorot', 40, 28, isi_(kotak(1, 1, 38, 26, 7), '#F6DFA6'), garis(kotak(1.5, 1.5, 37, 25, 6.6), '#C9973A', .9, .8),
      isi_(kotak(4, 6, 3, 16, 1.5), AKSEN), sl='10 10 10 10')
tulis('a-daftar-tanda', 16, 16, daun('f', 1.5, 13.5, 16, -42, 'daun', .66))


# ---------- angka: kotak kulit birch pucat ----------
def kotak_angka(nama, warna, t=0.0):
    b = [bayangan('b', 3, 2, 113, 30, 7, .32, 1.6, -1, 1.8),
         kulit_birch('k', 1, 1, 116, 32, 7, warna, 9, 21, 2.8)]
    if t:
        b.append(isi_(kerikil(1, 1, 116, 29.2, (7, 4.9, 7, 5.6)), '#FFFFFF', t))
    tulis(f'a-angka-kotak-{nama}', 118, 34, *b)


kotak_angka('diam', 'birch')
kotak_angka('sentuh', 'birch', .75)
kotak_angka('mati', 'mati')
for nama, w in (('', KULIT), ('-mati', '#767D73')):
    # takik panah ukiran: tanda bisa digeser
    tulis(f'a-angka-takik-kiri{nama}', 8, 14, garis('M6,2.6 L2,7 L6,11.4', '#FFF6DE', 1.8, .9), garis('M5.6,2 L1.6,6.4 L5.6,10.8', w, 1.6))
    tulis(f'a-angka-takik-kanan{nama}', 8, 14, garis('M2,2.6 L6,7 L2,11.4', '#FFF6DE', 1.8, .9), garis('M2.4,2 L6.4,6.4 L2.4,10.8', w, 1.6))
tulis('a-angka-nyala', 118, 34, garis(kotak(5.4, 5, 107.2, 20.8, 6), '#C9861A', 1.8))
tulis('a-angka-fokus', 126, 42, cincin_fokus(kotak(2.5, 2.5, 121, 37, 13)))

# ---------- info: daun bundar berhuruf i ----------
_DAUN = 'M13,4 C16,3.6 19.6,3.4 23.4,2.6 C22.8,6.4 22.6,9 23.2,13 C23.6,19.4 19,24 13,24 C7,24 2.6,19.6 2.6,14 C2.6,8.4 7,4.6 13,4 Z'


def info(nama, t, d, tg, tua, huruf='#FFFDF2', sorot=False):
    b = []
    if sorot:
        b.append(bulat(13, 14, 13, MADU, .5))
    b += [bayangan_bentuk(_DAUN, .34, 1.2, -1.2, 1.8),
          garis('M6.4,21 C4.6,23 3.2,24.8 1.8,26.4', tua, 1.8),
          gradien('m', _DAUN, [(0, t), (.6, d), (1, tg)], .85, 0, .15, 1),
          garis(_DAUN, tua, 1),
          garis('M17.6,7.6 C19.2,6.4 20.4,5.4 21.6,4.4', t, .9, .9),
          garis('M7,8.6 C5.6,10.4 4.9,12.2 4.9,14.4', '#FFFFFF', 1, .45),
          bulat(13, 9.3, 2.05, huruf), isi_(kotak(11.25, 12.6, 3.5, 8, 1.6), huruf)]
    tulis(f'a-info-{nama}', 26, 28, *b)


info('diam', '#5F8E4C', '#3F6E40', '#31582F', '#1C3521')
info('sentuh', '#76A95C', '#4E8248', '#3C6A38', '#1C3521')
info('tekan', '#4A7640', '#2F5833', '#254528', '#142818')
info('aktif', '#5F8E4C', '#3F6E40', '#31582F', '#1C3521', sorot=True)
info('mati', '#B9C0B5', '#A2AAA0', '#939B91', '#737B72')
# keterangan: catatan kertas peta disematkan ranting
tulis('a-tag', 80, 52, bayangan('b', 7, 5, 68, 40, 7, .36, 3, -1.6, 3),
      kertas_peta('q', 4, 3, 72, 44, 7, 'kertas', 1),
      garis(kotak(7.5, 6.5, 65, 37, 4.6), '#8FA597', .9, .7), sl='16 16 18 16')
tulis('a-tag-tali', 22, 18, garis('M3,13.4 C8,11 13,9.4 19,8.6', WARNA['kulit'][3], 2.8), garis('M3,13 C8,10.6 13,9 19,8.2', WARNA['kulit'][0], 1.3),
      daun('f1', 9, 10.8, 9.5, -108, 'daun', .66), daun('f2', 13, 9.6, 8.5, -44, 'daun_muda', .66))

# ---------- baju tema: kemeja pinus bermotif gunung, cemara, dan kepala beruang ----------
_BADAN = 'M24,9 L12,15 L4,33 L16,39 L19,33 L18,65 L54,65 L53,33 L56,39 L68,33 L60,15 L48,9 C42,15 30,15 24,9 Z'


def cemara(x, y, t, warna):
    return isi_(f'M{n(x)},{n(y - t)} L{n(x + t * .3)},{n(y - t * .58)} L{n(x + t * .17)},{n(y - t * .58)} L{n(x + t * .42)},{n(y - t * .14)} '
                f'L{n(x + t * .09)},{n(y - t * .14)} L{n(x + t * .09)},{n(y)} L{n(x - t * .09)},{n(y)} L{n(x - t * .09)},{n(y - t * .14)} '
                f'L{n(x - t * .42)},{n(y - t * .14)} L{n(x - t * .17)},{n(y - t * .58)} L{n(x - t * .3)},{n(y - t * .58)} Z', warna)


_motif = jepit('bj', _BADAN,
               isi_('M2,54 L18,40 L27,49 L39,36 L53,50 L62,43 L72,52 L72,70 L2,70 Z', '#7FA093'),
               isi_('M39,36 L44,41 L41,40.6 L39,43 L36.6,40.4 L34.4,41 Z M18,40 L22,44 L18.6,43.4 L17,45 L14,43.6 Z', '#EEF2E8'),
               isi_('M2,59 C20,55 46,62 72,57 L72,70 L2,70 Z', '#F1E7CC'),
               *[cemara(x, y, t, '#1C3228') for x, y, t in ((21, 62, 11), (27, 63, 15), (33.5, 62, 9), (44, 63.4, 12), (50, 62.4, 16))],
               *[cemara(x, y, t, '#D8E4D8') for x, y, t in ((9.5, 31, 7), (62.5, 31, 7), (24, 33, 7))],
               bulat(14, 23, 1.3, '#E9AF43'), bulat(58, 23, 1.3, '#E9AF43'), bulat(26.5, 22, 1.3, '#E9AF43'))
_beruang = susun(bulat(42, 23.6, 2.9, '#8A5A36'), bulat(52, 23.6, 2.9, '#8A5A36'), bulat(47, 29, 7, '#8A5A36'),
                 bulat(42, 23.6, 1.2, '#D9A875'), bulat(52, 23.6, 1.2, '#D9A875'),
                 isi_(elips(47, 31.6, 3.9, 3), '#E5BE8C'), isi_(elips(47, 30.2, 1.6, 1.1), '#2A180C'),
                 bulat(44, 27.6, .95, '#1C0F06'), bulat(50, 27.6, .95, '#1C0F06'),
                 garis('M45.4,33 C46.4,33.8 47.6,33.8 48.6,33', '#4A2A12', .8))
tulis('baju-beruang', 72, 72,
      bayangan_bentuk(_BADAN, .36, 2, -1.8, 3.4),
      gradien('m', _BADAN, [(0, '#4C705E'), (.55, '#34523F'), (1, '#263D31')], .8, 0, .2, 1),
      _motif,
      isi_('M19,33 L21.6,22 L20.8,65 L18,65 Z', '#0E1C15', .22),
      garis(_BADAN, '#14231C', 1.6),
      garis(L(36, 18, 36, 65), '#14231C', 1.1, .8), garis(L(37.4, 18, 37.4, 65), '#8FB09F', .8, .6),
      _beruang,
      gradien('k', 'M24,8 L36,17 L29.5,24 L20.5,11.4 Z', [(0, '#FDF8E8'), (1, '#DDD0AE')]),
      gradien('k2', 'M48,8 L36,17 L42.5,24 L51.5,11.4 Z', [(0, '#FFFCF0'), (1, '#E6DABA')]),
      garis('M24,8 L36,17 L29.5,24 L20.5,11.4 Z', '#6E5A36', 1.1), garis('M48,8 L36,17 L42.5,24 L51.5,11.4 Z', '#6E5A36', 1.1),
      *[bulat(36, y, 2.1, '#5A3A22') for y in (28, 37, 46, 55)], *[bulat(36.5, y - .6, .75, '#F3D3AE', .9) for y in (28, 37, 46, 55)])

print('ok', len(list(ASET.glob('a-*.svg'))), 'aset')

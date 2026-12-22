"""Aset grup A tema Stasiun Alien (awalan a-) + baju-alien.svg. Jalankan: py -3.12 alat/alien/gen_a.py"""
from umum import *

L = lambda x1, y1, x2, y2: f'M{n(x1)},{n(y1)} L{n(x2)},{n(y2)}'


def tulis(nama, w, h, *b, sl=None):
    d, i = susun(*b)
    simpan(nama, w, h, i, d, sl)


def grad(i, stops, d, x2=0, y2=1, op=1.0):
    return lg(i, stops, 0, 0, x2, y2), f'<path d="{d}" fill="url(#{i})" opacity="{n(op)}"/>'


# ---------- fokus bersama: cincin teal berhalo putih ----------
tulis('a-fokus', 48, 48, garis(kotak(2, 2, 44, 44, 15), '#FFFFFF', 3.8, .95), garis(kotak(2, 2, 44, 44, 15), TEAL, 2), sl='18 18 18 18')
tulis('a-fokus-bulat', 40, 40, garis(lingkar(20, 20, 18), '#FFFFFF', 3.8, .95), garis(lingkar(20, 20, 18), TEAL, 2))

# ---------- tombol utama: pelat pendaratan koral di dudukan perak, tiga lampu ----------
tulis('a-utama-bayang', 100, 22, bayangan('b', 2, 3, 93, 15, 7.5, .42, 2.2, 2.4, 1), sl='10 20 10 20')
tulis('a-utama-dudukan', 100, 17,
      perak('s', .5, .5, 99, 16, 8),
      isi_(kotak(7, 1.4, 86, 3.4, 1.7), '#4B3E73', .34),
      garis(L(9, 14.4, 91, 14.4), '#FFFFFF', 1, .5), sl='8 20 8 20')
tulis('a-utama-dudukan-mati', 100, 17, perak('s', .5, .5, 99, 16, 8, mati=True), sl='8 20 8 20')
for nama, warna in (('diam', 'koral'), ('sentuh', 'koral'), ('tekan', 'koral'), ('mati', 'mati')):
    b = [enamel('e', 0, 0, 100, 33, 13, warna)]
    if nama == 'sentuh':
        b.append(isi_(kotak(0, 0, 100, 33, 13), '#FF9C6A', .04))
        b.append(garis(kotak(2.2, 2.2, 95.6, 28.6, 11), KUNING, 1.4, .95))
    if nama == 'tekan':
        b.append(isi_(kotak(0, 0, 100, 33, 13), '#3A0C1C', .13))
    tulis(f'a-utama-muka-{nama}', 100, 33, *b, sl='16 18 16 18')
tulis('a-utama-cincin', 100, 44, garis(kotak(3, 3, 94, 38, 17), '#FFFFFF', 3.6, .9), garis(kotak(3, 3, 94, 38, 17), '#F08C4E', 1.8), sl='20 22 20 22')
for nama, nyala, warna in (('diam', False, 'kuning'), ('nyala', True, 'kuning'), ('mati', False, 'mati')):
    tulis(f'a-utama-lampu-{nama}', 44, 12, *[lampu(f'l{i}', 8 + 14 * i, 6, 2.7, warna, nyala) for i in range(3)])

# ---------- tombol kecil: pil enamel berbibir perak ----------
tulis('a-kecil-bayang', 64, 30, bayangan('b', 2, 4, 57, 22, 11, .3, 1.8, 2, 1), sl='14 18 14 18')
tulis('a-kecil-bibir', 64, 24, perak('s', .5, .5, 63, 23, 11.5), sl='11 16 11 16')
tulis('a-kecil-bibir-mati', 64, 24, perak('s', .5, .5, 63, 23, 11.5, mati=True), sl='11 16 11 16')
for nama, warna in (('diam', 'krem'), ('sentuh', 'putih'), ('tekan', 'krem'), ('mati', 'mati')):
    b = [enamel('e', 0, 0, 64, 24, 11.5, warna)]
    if nama == 'sentuh':
        b.append(garis(kotak(1.6, 1.6, 60.8, 20.8, 10), '#F5A06E', 1.2, .9))
    if nama == 'tekan':
        b.append(isi_(kotak(0, 0, 64, 24, 11.5), '#8A5A9A', .12))
    tulis(f'a-kecil-muka-{nama}', 64, 24, *b, sl='11 16 11 16')

# ---------- ukuran: batu bulan pada garis orbit ----------
tulis('a-orbit', 9, 4, garis(L(1.5, 2, 5, 2), '#5F4F94', 1.5, .9))
tulis('a-chip-bayang', 40, 40, bayangan('b', 3, 4, 34, 32, 13, .36, 1.8, 2, 1.2))
tulis('a-chip-bayang-rapat', 40, 40, bayangan('b', 3, 4, 34, 32, 13, .3, .7, .8, .5))
for nama, warna in (('diam', 'putih'), ('sentuh', 'kuning'), ('tekan', 'putih'), ('aktif', 'mint'), ('mati', 'mati')):
    b = [batu_bulan('m', 3, 3, 34, 33, 13, warna)]
    if nama == 'sentuh':
        b = [batu_bulan('m', 3, 3, 34, 33, 13, 'putih'), isi_(kotak(3, 3, 34, 33, 13), KUNING, .28)]
    if nama == 'tekan':
        b.append(isi_(kotak(3, 3, 34, 33, 13), '#8A5A9A', .12))
    if nama == 'aktif':
        b.append(garis(kotak(3.9, 3.9, 32.2, 31.2, 12.2), '#1E7A58', 1.7))
    tulis(f'a-chip-muka-{nama}', 40, 40, *b)
# cincin planet mengelilingi batu terpilih (hanya sisi depan dan ujungnya)
_cd = busur_d(20, 27.5, 19, 6.6, -12, 192, -11)
tulis('a-chip-cincin', 40, 40, garis(_cd, '#8A5E12', 3.6), garis(_cd, KUNING, 2.2), garis(busur_d(20, 27, 19, 6.6, 100, 160, -11), '#FFFFFF', .8, .9))
tulis('a-chip-satelit', 40, 40, bulat(32.6, 6.8, 5.2, '#FFFFFF'), bulat(32.6, 6.8, 4, TEAL), bulat(31.4, 8, 1.2, '#FFFFFF', .85))

# ---------- pilihan: dua peron di satu dasar, piring di atas peron terpilih ----------
tulis('a-dasar', 100, 18,
      bayangan('b', 2, 4, 94, 10, 5, .34, 1.6, 1.8, 1.2),
      pasir('g', 1, 3, 98, 12, 6, butir=False),
      garis(L(8, 5.4, 92, 5.4), '#FFFFFF', 1, .45), sl='8 12 8 12')
for nama, warna in (('diam', 'krem'), ('sentuh', 'putih'), ('aktif', 'teal'), ('mati', 'mati'), ('mati-aktif', 'mati')):
    b = [perak('s', 2, 20, 76, 10, 4.5, mati=nama.startswith('mati')), enamel('e', 0, 0, 80, 26, 10, warna)]
    if nama == 'sentuh':
        b.append(isi_(kotak(0, 0, 80, 26, 10), KUNING, .26))
    if nama == 'mati-aktif':
        b.append(isi_(kotak(0, 0, 80, 26, 10), '#5D5478', .2))
        b.append(garis(kotak(1.4, 1.4, 77.2, 23.2, 9), '#5D5478', 1.4, .8))
    tulis(f'a-peron-{nama}', 80, 31, *b, sl='12 14 12 14')
tulis('a-piring', 46, 25, piring('f', 23, 1.2, 41))
tulis('a-piring-mati', 46, 25, piring('f', 23, 1.2, 41, mati=True))


# ---------- centang: petak pasir + lingkaran tanaman ----------
def petak(nama, stops, tepi, butir=True):
    b = [bayangan('b', 2.5, 3, 24, 23, 8, .34, 1.4, 1.6, 1),
         grad('m', stops, kotak(2.5, 2.5, 25, 24, 8))]
    if butir:
        b.append(jepit('k', kotak(2.5, 2.5, 25, 24, 8), bintik('n', 2.5, 2.5, 25, 24, .05, 9, .9, .24, 1.1)))
    b += [garis(kotak(3, 3, 24, 23, 7.5), tepi, 1.3), garis(busur_d(10.5, 18.5, 5.4, 5.4, 95, 175), '#FFFFFF', 1.4, .95)]
    tulis(f'a-petak-{nama}', 30, 30, *b)


petak('diam', [(0, '#F6C3A8'), (.5, '#FBD6C0'), (1, '#FFE3D0')], '#B3654F')
petak('sentuh', [(0, '#FFD9A8'), (.5, '#FFE8B8'), (1, '#FFF2CC')], '#C0782F')
petak('mati', [(0, '#D6CFDD'), (1, '#E6E1EA')], '#9F97AE', False)
tulis('a-tanaman', 30, 30, lingkaran_tanaman(15, 14.5, 8.2, '#0F5C58', 2.3))
tulis('a-tanaman-mati', 30, 30, lingkaran_tanaman(15, 14.5, 8.2, '#6F6784', 2.3))

# ---------- slider: orbit putus-putus + planet bercincin ----------
tulis('a-lintasan', 40, 14,
      bayangan('b', 1, 2, 36, 9, 4.5, .26, 1, 1.4, .8),
      grad('m', [(0, '#D9D2EA'), (.35, '#F6F1FB'), (1, '#FFF8EC')], kotak(.5, 1.5, 39, 11, 5.5)),
      garis(kotak(1, 2, 38, 10, 5), '#8570BC', 1), sl='6 10 6 10')
tulis('a-isi', 24, 8, grad('m', [(0, '#2B968D'), (.5, TEAL), (1, '#0F5C58')], kotak(0, 0, 24, 8, 4)),
      isi_(kotak(3, 1.1, 18, 1.3, .65), '#FFFFFF', .4), sl='3 6 3 6')
tulis('a-putus', 11, 4, garis(L(2, 2, 6.4, 2), '#A99BD6', 1.8))
tulis('a-planet-bayang', 36, 36, bayangan_bulat(17, 17, 9.5, .42, 2, 2.4, 2))
_WARNA_PLANET = {
    'diam': (('#FFD3B4', '#F4946F', '#B65278'), KUNING, '#A06A18'),
    'sentuh': (('#FFE6CC', '#FFAA80', '#CC5E80'), '#FFF09C', '#B47C1E'),
    'mati': (('#E9E5EE', '#C9C3D4', '#9C94AD'), '#D8D2DF', '#8A829C'),
}
for nama, ((terang, dasar, teduh), cin, tepi) in _WARNA_PLANET.items():
    tulis(f'a-planet-{nama}', 36, 36,
          (rg('m', [(0, terang), (.5, dasar), (1, teduh)], .34, .68, .78), '<circle cx="18" cy="18" r="10" fill="url(#m)"/>'),
          garis(lingkar(18, 18, 9.6), '#7A3152' if nama != 'mati' else '#77708A', .9, .65))
    tulis(f'a-cincin-belakang-{nama}', 36, 36, cincin_planet(18, 18, 15.6, 5, 0, cin, 2.4, 'belakang', tepi))
    tulis(f'a-cincin-depan-{nama}', 36, 36, cincin_planet(18, 18, 15.6, 5, 0, cin, 2.4, 'depan', tepi))
# corak permukaan: ikut berputar di bawah kilap yang diam
tulis('a-corak', 36, 36, bulat(14.2, 13.6, 2.3, '#8E3A66', .34), bulat(22.6, 19, 1.7, '#8E3A66', .34),
      bulat(16.4, 23.4, 1.4, '#FFF1DE', .55), garis('M9.4,19.8 C13,17.4 17,17.2 20,14.4 C22,12.4 24,11.8 25.6,12.2', '#FFF1DE', 1.5, .6))
tulis('a-planet-kilap', 36, 36, garis(busur_d(18, 18, 7.2, 7.2, 112, 168), '#FFFFFF', 1.8, .95), bulat(21.6, 11.8, 1, '#FFFFFF', .8))


# ---------- isian: bidang krem polos, garis bawah perak ----------
def bidang(nama, warna, tepi, tepi_op=1.0, lebar=1.2):
    tulis(f'a-isian-{nama}', 80, 34,
          bayangan('b', 1.5, 2, 75, 29, 9, .2, 1.4, 1.4, .9),
          isi_(kotak(1, 1, 78, 31, 9.5), warna),
          garis(kotak(1.5, 1.5, 77, 30, 9), tepi, lebar, tepi_op),
          garis('M10,3 C14,2.8 60,2.8 70,3', '#D9CCFF', 1.4, .6), sl='14 16 14 16')


bidang('diam', '#FFF8EC', '#9D8FBE')
bidang('sentuh', '#FFFDF7', '#F0955E', 1, 1.6)
bidang('mati', '#E4DFE8', '#AFA8BD')
tulis('a-garis-perak', 40, 5, perak('s', .4, .4, 39.2, 4.2, 2.1), sl='2 6 2 6')
tulis('a-garis-teal', 40, 5, grad('m', [(0, '#2B968D'), (1, '#0F5C58')], kotak(0, 0, 40, 5, 2.5)), sl='2 6 2 6')
tulis('a-ujung-lampu', 10, 10, bulat(5, 5, 4.6, KUNING, .55), lampu('l', 5, 5, 2.8, 'kuning', True),
      garis(lingkar(5, 5, 2.9), '#8A5E12', .9))


# ---------- pilihanTurun: pintu palka berkenop bundar ----------
def palka(nama, warna, lapisan=None, mati=False):
    b = [bayangan('b', 1, 2, 95, 29, 12, .34, 1.6, 2, 1),
         perak('s', .5, .5, 98, 32, 12.5, mati=mati),
         enamel('e', 3, 3, 93, 27, 10, warna)]
    if lapisan:
        b.append(isi_(kotak(3, 3, 93, 27, 10), lapisan[0], lapisan[1]))
    tulis(f'a-palka-{nama}', 100, 35, *b, sl='16 40 16 18')


palka('diam', 'krem')
palka('sentuh', 'putih', (KUNING, .2))
palka('aktif', 'putih', ('#8FE3B0', .2))
palka('mati', 'mati', mati=True)
for nama, mati in (('', False), ('-mati', True)):
    b = [bayangan_bulat(14, 14, 11.4, .34, 1.2, 1.2, 1), perak_bulat('k', 14, 14, 12, mati)]
    b += [bulat(14 + dx, 14 + dy, 1.25, '#6E668F', .9) for dx, dy in ((0, -9.3), (9.3, 0), (-9.3, 0))]
    b += [(rg('t', [(0, '#38A89E'), (.6, TEAL), (1, '#0B4A47')] if not mati else [(0, '#C4BECF'), (1, '#8F879F')], .36, .66, .75),
           '<circle cx="14" cy="14" r="7.4" fill="url(#t)"/>'),
          garis(lingkar(14, 14, 7.4), '#0A403E' if not mati else '#6F6784', .9),
          garis('M10.8,12.6 L14,15.9 L17.2,12.6', '#FFFFFF', 2.3)]
    tulis(f'a-kenop{nama}', 30, 30, *b)
tulis('a-daftar', 80, 60, bayangan('b', 4, 2, 70, 50, 14, .34, 3, 2, 2.4),
      perak('s', 2, .5, 76, 56, 15),
      isi_(kotak(4.5, 3, 71, 51, 12.5), '#FFF8EC'),
      garis(kotak(4.5, 3, 71, 51, 12.5), '#8570BC', .9, .5), sl='18 18 18 18')
tulis('a-daftar-sorot', 40, 28, isi_(kotak(1, 1, 38, 26, 9), '#FFE9A0'), garis(kotak(1.5, 1.5, 37, 25, 8.5), '#D9A93C', 1),
      sl='10 12 10 12')
tulis('a-daftar-tanda', 14, 14, lingkaran_tanaman(7, 7.2, 4.8, TEAL, 1.6))


# ---------- angka: lensa kubah kaca di atas cincin perak ----------
def lensa(nama, kaca, t=None, mati=False):
    b = [bayangan('b', 1.5, 3, 112, 29, 14.5, .34, 1.8, 2.2, 1),
         perak('s', .5, .5, 116, 32.4, 16.2, mati=mati),
         isi_(kotak(3.6, 3.4, 110, 26.6, 13.3), '#5F5785', .55),
         grad('m', kaca, kotak(4.4, 4.2, 108.4, 25, 12.5))]
    if t:
        b.append(isi_(kotak(4.4, 4.2, 108.4, 25, 12.5), t[0], t[1]))
    if not mati:
        # lengkung kubah hanya di kedua ujung supaya bidang angka bersih
        b += [garis('M8,19 C9,23.6 12,26.2 17,26.8', '#FFFFFF', 2, .95),
              garis('M103,6.6 C106.4,7.6 108.6,9.6 109.6,12', '#FFFFFF', 1.5, .9),
              garis('M20,27.2 L32,27.4', '#FFFFFF', 1.4, .8)]
    tulis(f'a-lensa-{nama}', 118, 34, *b)


lensa('diam', [(0, '#E4F0FA'), (.3, '#FBFDFF'), (.8, '#FFF8EC'), (1, '#FCE6D6')])
lensa('sentuh', [(0, '#EEF6FF'), (.3, '#FFFFFF'), (.8, '#FFF6D0'), (1, '#FFE9A8')])
lensa('mati', [(0, '#DDD8E4'), (1, '#E8E4EE')], mati=True)
for nama, w in (('', '#6B5AA6'), ('-mati', '#8F879F')):
    tulis(f'a-panah-kiri{nama}', 10, 14, garis('M6.6,3.6 L3.2,7 L6.6,10.4', w, 1.8))
    tulis(f'a-panah-kanan{nama}', 10, 14, garis('M3.4,3.6 L6.8,7 L3.4,10.4', w, 1.8))
tulis('a-lensa-nyala', 118, 34, garis(kotak(5.4, 5.2, 106.4, 23, 11.5), TEAL, 1.8))
tulis('a-angka-fokus', 126, 42, garis(kotak(2, 2, 122, 38, 19), '#FFFFFF', 3.8, .95), garis(kotak(2, 2, 122, 38, 19), TEAL, 2))


# ---------- info: antena parabola berhuruf i ----------
def antena(nama, piringan, dalam, tepi, huruf, bola, sorot=False):
    b = []
    if sorot:
        b.append(bulat(12.5, 13, 13, '#2B968D', .26))
    b += [('', '<circle cx="14" cy="14.2" r="10.2" fill="#2B2147" opacity=".2"/>'),
          # tiang dan tatakan
          isi_('M10.4,20 L14.6,20 L15.4,25.4 L9.6,25.4 Z', tepi),
          isi_(kotak(5.5, 24.2, 14, 3.4, 1.7), tepi), garis(L(7.4, 25.2, 14, 25.2), '#FFFFFF', .9, .7),
          (lg('m', piringan, 0, 1, 1, 0), '<circle cx="12.5" cy="12.6" r="10.4" fill="url(#m)"/>'),
          garis(lingkar(12.5, 12.6, 10.2), tepi, 1.2),
          # cekungan bergeser ke kanan atas: bibir tebal di kiri bawah membuatnya terbaca sebagai mangkuk
          bulat(13.3, 11.8, 8.2, dalam),
          garis(busur_d(13.3, 11.8, 8.2, 8.2, 190, 320), tepi, 1.4, .5),
          # lengan penerima sinyal
          garis(L(18.6, 8.4, 22.4, 3.8), tepi, 1.7), bulat(22.6, 3.6, 2.8, bola), garis(lingkar(22.6, 3.6, 2.7), tepi, .9),
          bulat(13, 7.6, 1.75, huruf), isi_(kotak(11.4, 10.2, 3.2, 7.2, 1.4), huruf),
          garis(busur_d(12.5, 12.6, 9, 9, 112, 168), '#FFFFFF', 1.3, .95)]
    tulis(f'a-antena-{nama}', 26, 28, *b)


_P = [(0, '#E7B7AE'), (.3, '#A59EC6'), (.65, '#E3DEF2'), (1, '#FFFFFF')]
antena('diam', _P, '#FFF8EC', '#5F5785', TINTA, KUNING)
antena('sentuh', _P, '#FFF3BE', '#5F5785', TINTA, '#FF9C7A')
antena('tekan', _P, '#FFE27A', '#4C4470', TINTA, '#FF9C7A')
antena('aktif', _P, '#D6F7E4', TEAL, TINTA, '#8FE3B0', sorot=True)
antena('mati', [(0, '#BDB7C9'), (1, '#E9E6EE')], '#E4DFE8', '#9089A2', '#5D5478', '#C9C3D4')
# keterangan: balon sinyal polos
tulis('a-balon', 80, 48, bayangan('b', 5, 5, 69, 36, 14, .34, 3, 2, 2.4),
      isi_(kotak(4, 3, 72, 41, 15), '#FFF8EC'), garis(kotak(4.5, 3.5, 71, 40, 14.5), '#6B5AA6', 1.4), sl='18 20 20 20')
tulis('a-balon-sinyal', 18, 12, garis('M5,10.6 C6.6,8 11.4,8 13,10.6', TEAL, 2), garis('M2,6.4 C5.4,1.4 12.6,1.4 16,6.4', TEAL, 2))

# ---------- baju kemeja motif fajar dan piring terbang ----------
_BAJU = ('M25,10 L11,16 L4,33 L15.5,38 L19,32 L18,64 C27,66 45,66 54,64 L53,32 L56.5,38 L68,33 L61,16 L47,10 '
         'C41,15 31,15 25,10 Z')
_piring = piring('f', 36, 27, 24, nyala=False)
_pl = planet('o', 25.5, 56, 4.2, sudut=-22)
_bd, _bi = susun(
    ('', ''.join(f'<path d="{_BAJU}" transform="translate({x} {y})" fill="#2B2147" opacity=".1"/>' for x, y in ((1.4, .8), (2.6, 1.6), (3.6, 2.6)))),
    grad('m', [(0, '#B9A6EA'), (.55, '#DCC6EE'), (.82, '#FFD9BC'), (1, '#FFC4A0')], _BAJU),
    jepit('j', _BAJU,
          isi_('M0,61 C14,54 24,63 38,59 C50,56 60,62 72,57 L72,72 L0,72 Z', KORAL),
          sinar('z', 36, 41, 8, 22, 20, 1.0),
          _pl, _piring,
          lingkaran_tanaman(49, 55, 3.6, TEAL, 1.3),
          bulat(13, 27, 2, '#FFF8EC'), bulat(58, 24, 2.6, '#FFF8EC'), bulat(22, 24, 1.3, '#FFF8EC')),
    garis('M19,32 L20.5,22', '#6B5AA6', 1, .7), garis('M53,32 L51.5,22', '#6B5AA6', 1, .7),
    garis(_BAJU, '#3D2F66', 2),
    (lg('k', [(0, '#FFFDF6'), (1, '#8FE3B0')], 0, 0, .3, 1),
     '<path d="M25,10 L36,18 L29.5,25 L21.5,12 Z" fill="url(#k)"/><path d="M47,10 L36,18 L42.5,25 L50.5,12 Z" fill="url(#k)"/>'),
    garis('M25,10 L36,18 L29.5,25 L21.5,12 Z', '#3D2F66', 1.5), garis('M47,10 L36,18 L42.5,25 L50.5,12 Z', '#3D2F66', 1.5),
    bulat(36, 22.4, 1.5, '#3D2F66'))
simpan('baju-alien', 72, 72, _bi, _bd)

print('ok', len(list(ASET.glob('a-*.svg'))), 'aset')

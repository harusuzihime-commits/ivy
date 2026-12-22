"""Aset grup A tema Meja Penjahit (awalan a-) + baju-penjahit.svg. Jalankan: py -3.12 alat/penjahit/gen_a.py"""
from umum import *

L = lambda x1, y1, x2, y2: f'M{n(x1)},{n(y1)} L{n(x2)},{n(y2)}'


def tulis(nama, w, h, *b, sl=None):
    d, i = susun(*b)
    simpan(nama, w, h, i, d, sl)


def bulat(cx, cy, r, warna, op=1.0):
    return '', f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="{warna}" opacity="{n(op)}"/>'


# ---------- ubin dan jahitan bersama ----------
tulis('a-ubin-anyam', 6, 6, ubin_anyam(6, .14, .12))
tulis('a-ubin-anyam-halus', 6, 6, ubin_anyam(6, .2, .045))
tulis('a-ubin-twill', 8, 8, ubin_twill(8, .24, .08))
for nama, warna, bay in (('bata', BATA, .2), ('krem', KREM, .45)):
    tulis(f'a-jahit-{nama}-h', 8, 3, jahitan(L(1, 1.2, 5.4, 1.2), warna, 1.5, 9, 9, bay))
    tulis(f'a-jahit-{nama}-v', 3, 8, jahitan(L(1.2, 1, 1.2, 5.4), warna, 1.5, 9, 9, bay))
tulis('a-fokus-bulat', 40, 40, garis(lingkar(20, 20, 18.4), KERTAS, 3.4, .9), garis(lingkar(20, 20, 18.4), BATA, 1.5, 1, '4.2 3'))

# ---------- tombol utama: label woven tebal ----------
tulis('a-utama-bayang', 64, 44, bayangan('b', 1, 3, 60, 35, 6, .42, 2.4, 1, 2.2), sl='14 16 14 16')
tulis('a-utama-bayang-rapat', 64, 44, bayangan('b', 1, 5, 60, 34, 6, .4, 1, .4, .6), sl='14 16 14 16')
for nama, warna, t in (('diam', 'bata', 0), ('sentuh', 'bata', .09), ('tekan', 'bata', 0), ('mati', 'mati', 0)):
    b = [label_woven('l', 0, 0, 100, 36, 5, warna, 10)]
    if t:
        b.append(isi_(kotak(0, 0, 100, 36, 5), '#FFE9D0', t))
    if nama == 'tekan':
        b.append(isi_(kotak(0, 0, 100, 36, 5), '#2A0C04', .09))
    tulis(f'a-utama-muka-{nama}', 100, 36, *b, sl='10 16 10 16')

# ---------- tombol kecil: pita twill berujung zigzag ----------
def pita_bayang(nama, op, dy, kabur):
    lapis = ''.join(f'<path d="{zigzag(2 + x, 1 + y, 96, 24, 4, 2.6)}" fill="#3A2614" opacity="{n(op / 3)}"/>'
                    for x, y in ((.3, dy - kabur), (1, dy), (1.4, dy + kabur)))
    tulis(nama, 102, 30, ('', lapis), sl='5 10 7 10')


pita_bayang('a-kecil-bayang', .34, 1.8, .9)
pita_bayang('a-kecil-bayang-angkat', .34, 3, 1.4)
pita_bayang('a-kecil-bayang-rata', .3, .5, .2)
for nama, warna in (('diam', 'linen'), ('sentuh', 'pucat'), ('tekan', 'linen'), ('mati', 'mati')):
    b = [pita_twill('t', 0, 0, 96, 24, warna)]
    if nama == 'tekan':
        b.append(isi_(zigzag(0, 0, 96, 24, 4, 2.6), '#5A3A14', .08))
    tulis(f'a-kecil-muka-{nama}', 96, 24, *b, sl='5 8 5 8')

# ---------- ukuran: kancing pipih dua lubang ----------
LUBANG = ((-5.5, 10), (5.5, 10))
tulis('a-chip-bayang', 40, 40, bayangan_bulat(20, 19.5, 16, .4, 2, .9, 2))
tulis('a-chip-bayang-rapat', 40, 40, bayangan_bulat(20, 19.5, 16, .36, .8, .4, .7))
for nama, warna, t in (('diam', 'linen', 0), ('sentuh', 'pucat', 0), ('tekan', 'linen', -1), ('aktif', 'bata', 0),
                       ('banyak', 'sage', 0), ('mati', 'mati', 0)):
    b = [kancing('c', 20, 19, 16.5, warna, LUBANG, 1.7)]
    if t < 0:
        b.append(bulat(20, 19, 16.5, '#4A2E10', .08))
    tulis(f'a-chip-muka-{nama}', 40, 40, *b)
_b1 = 'M14.5,29 C17,26.2 22,25.8 25.5,29'
_b2 = 'M14.5,29 C18,32.2 23,31.6 25.5,29'
tulis('a-chip-benang', 40, 40, benang(_b2, '#EADBBA', 2, .35, .5), benang(_b1, KREM, 2.2, .35, .6),
      benang(L(14.5, 29, 25.5, 29), KREM, 1.8, .2, .5))

# ---------- pilihan: dua contoh kain pada rel kayu ----------
tulis('a-rel', 60, 48,
      bayangan('b', 3, 4, 54, 7, 3.5, .34, 1.6, .8, 2),
      kayu('w', 3, 3.5, 54, 8, 4, 9),
      kuningan('u1', 1, 2.5, 7, 10, 3), kuningan('u2', 52, 2.5, 7, 10, 3), sl='14 16 14 16')
tulis('a-kain-bayang', 80, 42, bayangan('b', 3, 3, 72, 33, 3, .34, 2, .9, 2), sl='9 12 9 12')
KAIN_PILIH = (('diam', 'linen'), ('sentuh', 'pucat'), ('aktif', 'sage'), ('mati', 'mati'), ('mati-aktif', 'mati'))
for nama, warna in KAIN_PILIH:
    terang, dasar, teduh, tua = KAIN[warna]
    if nama == 'mati-aktif':
        terang, dasar, teduh = '#C4BCAA', '#BBB29F', '#B2A995'
    d = 'M0,2 C0,.9 .9,0 2,0 L78,0 C79.1,0 80,.9 80,2 L80,30 L0,30 Z'
    tulis(f'a-kain-{nama}', 80, 30,
          (lg('m', [(0, terang), (.55, dasar), (1, teduh)]), f'<path d="{d}" fill="url(#m)"/>'),
          isi_(kotak(0, 0, 80, 5), '#2A1608', .1), isi_(kotak(0, 5, 80, .8), '#FFFFFF', .3),
          isi_(kotak(0, 0, .9, 30), '#FFFFFF', .35), isi_(kotak(79, 0, 1, 30), '#2A1608', .2), sl='8 8 4 8')
    tulis(f'a-gigi-{nama}', 8, 5, isi_('M0,0 L8,0 L8,.6 L4,4.6 L0,.6 Z', teduh))
# klip logam kuningan menjepit kain ke rel: dua bilah jepit + pegas baja
_BILAH_KI = 'M7,1.6 C8,.6 10.4,.8 10.8,2.4 L11.6,19.6 C11.6,21 8.6,21 8.4,19.6 Z'
_BILAH_KA = 'M17,1.6 C16,.6 13.6,.8 13.2,2.4 L12.4,19.6 C12.4,21 15.4,21 15.6,19.6 Z'
_jepit = lg('j', [(0, '#FBEBB6'), (.45, '#D9B667'), (1, '#8A6626')], 0, 0, 1, .4)
tulis('a-klip', 24, 22,
      ('', ''.join(f'<path d="{d}" transform="translate(1.4 1.6)" fill="#1E1004" opacity=".28"/>' for d in (_BILAH_KI, _BILAH_KA))),
      (_jepit, f'<path d="{_BILAH_KI}" fill="url(#j)"/><path d="{_BILAH_KA}" fill="url(#j)"/>'),
      garis(_BILAH_KI, '#5E4314', .9, .9), garis(_BILAH_KA, '#5E4314', .9, .9),
      garis(L(8.6, 3, 9.6, 8), '#FFF9E0', 1, .85),
      isi_(kotak(6.4, 9, 11.2, 4.2, 2.1), '#5F5A52'), isi_(kotak(7, 9.5, 10, 2.6, 1.3), '#C9C3B6'),
      garis(L(8.4, 10.4, 15.6, 10.4), '#FFFFFF', .8, .85))


# ---------- centang: kain aida + dua tusuk silang ----------
def aida(nama, warna, t=0):
    terang, dasar, teduh, tua = KAIN[warna]
    lubang = ''.join(f'<circle cx="{n(x + .25)}" cy="{n(y + .35)}" r=".8" fill="#FFFFFF" opacity=".7"/>'
                     f'<circle cx="{n(x)}" cy="{n(y)}" r=".75" fill="#5A4222" opacity=".3"/>'
                     for x in (7.5, 12, 16.5, 21) for y in (7.5, 12, 16.5, 21))
    b = [bayangan('b', 3, 3, 23, 23, 4, .36, 1.6, .8, 1.6),
         (lg('m', [(0, terang), (.55, dasar), (1, teduh)], 0, 0, .6, 1), f'<path d="{kotak(3, 3, 23, 23, 4)}" fill="url(#m)"/>'),
         ('', lubang), garis(kotak(3.5, 3.5, 22, 22, 3.6), tua, 1, .85), garis(L(5, 4.4, 24, 4.4), '#FFFFFF', 1, .7)]
    tulis(f'a-aida-{nama}', 30, 30, *b)


aida('diam', 'linen')
aida('sentuh', 'pucat')
aida('mati', 'mati')
for nama, warna, ujung in (('', '#3E6B54', BATA), ('-mati', '#8F877A', '#8F877A')):
    tulis(f'a-silang-1{nama}', 30, 30, benang(L(7, 15, 13, 21), warna, 3.2, .34, .35))
    tulis(f'a-silang-2{nama}', 30, 30, benang(L(13, 21, 22, 8), warna, 3.2, .34, .35))

# ---------- slider: pita meteran + bobin kayu ----------
tulis('a-meter', 40, 14, bayangan('b', 1, 1, 37, 10, 3, .34, 1, .5, 1.3),
      (lg('m', [(0, '#F8EBC0'), (.5, '#EEDCA2'), (1, '#DDC57F')]), f'<path d="{kotak(1, 1, 38, 11, 2.5)}" fill="url(#m)"/>'),
      isi_(kotak(1, 1.4, 38, .9, .4), '#FFFFFF', .6), isi_(kotak(1, 10.8, 38, 1, .4), '#8A6A28', .4),
      kuningan('u1', 0, .5, 4, 12, 1.2), kuningan('u2', 36, .5, 4, 12, 1.2), sl='3 6 3 6')
tulis('a-meter-garis', 20, 11, *[garis(L(x, 1.6, x, 6 if x == 2.5 else 4.2), '#5C4618', .9, .65) for x in (2.5, 7.5, 12.5, 17.5)])
tulis('a-benang-isi', 24, 7,
      ('', f'<path d="{kotak(.5, 2.2, 23, 4, 2)}" fill="#3A1408" opacity=".25"/>'),
      (lg('m', [(0, '#D7684F'), (.45, BATA), (1, '#7E2A1A')]), f'<path d="{kotak(0, 1, 24, 4.4, 2.2)}" fill="url(#m)"/>'),
      isi_(kotak(2, 1.9, 20, .9, .45), '#FFFFFF', .35), sl='2 5 2 5')
tulis('a-bobin-bayang', 32, 32, bayangan_bulat(15, 15, 12, .44, 1.8, 1.4, 2.4))


def bobin(nama, kayu_t, kayu_d, kayu_g, ulir, ulir_g):
    b = [bulat(15, 16.2, 12.5, kayu_g),
         (lg('m', [(0, kayu_t), (.55, kayu_d), (1, kayu_g)], .1, 0, .9, 1), '<circle cx="15" cy="15" r="12.5" fill="url(#m)"/>'),
         garis(lingkar(15, 15, 11.6), kayu_g, .8, .7),
         bulat(15, 15, 9.2, ulir_g), bulat(15, 15, 8.4, ulir)]
    for r in (7.6, 6.4, 5.3):
        b.append(garis(lingkar(15, 15, r), ulir_g, .6, .75))
    b += [bulat(15, 15, 4.4, kayu_d), garis(lingkar(15, 15, 4.4), kayu_g, .8), bulat(15, 15, 1.7, '#3B2614')]
    for dx, dy in ((0, -10.7), (9.3, 5.35), (-9.3, 5.35)):
        b.append(bulat(15 + dx, 15 + dy, 1.15, '#4A2E18', .8))
    tulis(f'a-bobin-{nama}', 30, 30, *b)


bobin('diam', '#EBCB9C', '#C99C66', '#8C6238', BATA, '#86291A')
bobin('sentuh', '#F8DFB6', '#DCB27C', '#9C7042', '#C8513A', '#97301F')
bobin('mati', '#DDD6C8', '#C3BBAA', '#968E7E', '#ADA594', '#918979')
tulis('a-bobin-kilap', 30, 30, garis('M5.6,13 C6.2,8.6 8.8,6 13,5.2', '#FFFFFF', 1.7, .75), garis('M18,24.6 C21.6,23.4 24,21 24.8,17.6', '#FFFFFF', 1, .3))


# ---------- isian: kertas kalkir bergaris kapur ----------
def kalkir(nama, warna, op, garis_op=.95, tepi=.34):
    b = [bayangan('b', 2, 2, 76, 29, 4, .2, 1.4, .6, 1.4),
         isi_(kotak(1, 1, 78, 31, 4), warna, op),
         garis(kotak(1.4, 1.4, 77.2, 30.2, 3.7), '#8A7452', .8, tepi),
         isi_(kotak(2, 2, 76, 1, .5), '#FFFFFF', .8),
         garis(L(10, 27.6, 70, 27.6), KAPUR, 1.7, garis_op), garis(L(11, 28.8, 68, 28.8), KAPUR, .7, garis_op * .45)]
    tulis(f'a-isian-{nama}', 80, 35, *b, sl='11 14 11 14')


kalkir('diam', '#FDF9EE', .94)
kalkir('sentuh', '#FFFDF6', 1, 1, .55)
kalkir('mati', '#DDD6C6', .92, .3)


# ---------- pilihanTurun: laci kayu berlabel kertas + kenop kuningan ----------
def laci(nama, t=0.0, mati=False):
    b = [bayangan('b', 1, 1, 96, 29, 5, .42, 1.8, .9, 2.2)]
    if mati:
        b.append(kayu('w', 1, 1, 98, 31, 5, 6, '#B5AC9C', '#A79E8E', '#958C7C'))
    else:
        b.append(kayu('w', 1, 1, 98, 31, 5, 6))
    if t:
        b.append(isi_(kotak(1, 1, 98, 31, 5), '#FFE2B8', t))
    b += [isi_(kotak(5.4, 5, 58.6, 22.6, 3), '#1E0E04', .5),
          kertas('q', 6, 6, 58, 21, 2.4, '#FFFCF4' if not mati else '#E4DDCD', KERTAS if not mati else '#DCD5C4',
                 '#F4ECDA' if not mati else '#D4CCBB'),
          isi_(kotak(6, 6, 58, 1.4, .6), '#3A2410', .12)]
    tulis(f'a-laci-{nama}', 100, 35, *b, sl='11 40 11 14')


laci('diam')
laci('sentuh', .14)
laci('aktif', .08)
laci('mati', mati=True)
for nama, mati in (('', False), ('-mati', True)):
    b = [bayangan_bulat(13, 12.5, 8.6, .5, 1.4, 1, 1.8)]
    if mati:
        b += [bulat(13, 13, 9, '#C3BBAA'), garis(lingkar(13, 13, 8.5), '#8F877A', .9)]
    else:
        b += [kuningan_bulat('k', 13, 13, 9), garis(lingkar(13, 13, 5.6), '#7A5A1E', .8, .7)]
    b += [garis('M9.6,12.6 L13,15.8 L16.4,12.6', '#FFF4CC', 2, .7), garis('M9.6,11.6 L13,14.8 L16.4,11.6', '#4E3610', 2.1, .95)]
    tulis(f'a-kenop{nama}', 28, 28, *b)
tulis('a-daftar', 80, 60, bayangan('b', 4, 2, 70, 50, 5, .4, 3, .8, 3), kertas('q', 3, 1, 74, 54, 5, tepi=.5), sl='10 14 14 14')
tulis('a-daftar-sorot', 40, 28, isi_(kotak(1, 1, 38, 26, 5), '#E9DCBF'), isi_(kotak(2, 2, 36, 1, .5), '#FFFFFF', .6),
      jahitan(L(5, 6, 5, 22), BATA, 1.5, 3.4, 2.6, .15), sl='10 10 10 10')
tulis('a-daftar-tanda', 14, 14, benang('M3,7.5 C4.2,8.6 5,9.4 5.8,10.4 C7.4,8 9,6 11.4,4', BATA, 2, .2, .3))


# ---------- angka: jendela kuningan pada pita meteran ----------
def meteran_angka(nama, t=0.0, mati=False):
    pita = [(0, '#E4DCC6'), (.5, '#D8D0BA'), (1, '#C6BDA6')] if mati else [(0, '#F8EBC0'), (.5, '#EBD89C'), (1, '#D6BD76')]
    b = [bayangan('b', 1, 5, 115, 24, 4, .32, 1.6, .7, 1.8),
         (lg('m', pita), f'<path d="{kotak(1, 5, 116, 24, 4)}" fill="url(#m)"/>'),
         isi_(kotak(2, 5.6, 114, 1, .5), '#FFFFFF', .65), isi_(kotak(2, 27.4, 114, 1.2, .6), '#7A5A20', .35),
         bayangan('c', 17, 1, 84, 30, 6, .42, 1.6, .8, 2)]
    if mati:
        b += [isi_(kotak(17, 1, 84, 31, 6), '#B0A896'), kertas('q', 20, 4, 78, 25, 3.5, '#E6E0D2', '#DED8C9', '#D6CFBF')]
    else:
        b += [kuningan('u', 17, 1, 84, 31, 6), isi_(kotak(19.6, 3.6, 78.8, 25.8, 4), '#4E3610', .7),
              kertas('q', 20.4, 4.4, 77.2, 24.2, 3.4), isi_(kotak(20.4, 4.4, 77.2, 2, 1), '#3A2410', .14)]
    if t:
        b.append(isi_(kotak(1, 1, 116, 31, 6), '#FFF8E0', t))
    tulis(f'a-angka-jendela-{nama}', 118, 34, *b)


meteran_angka('diam')
meteran_angka('sentuh', .2)
meteran_angka('mati', mati=True)
for nama, w in (('', '#5C4618'), ('-mati', '#8F877A')):
    tulis(f'a-angka-skala{nama}', 8, 22, *[garis(L(1 + 4 * k, 3, 1 + 4 * k, 12 if k == 0 else 8), w, 1, .7) for k in range(2)])
tulis('a-angka-nyala', 118, 34, jahitan(kotak(21.8, 5.8, 74.4, 21.4, 2.6), BATA, 1.3, 3.6, 2.8, 0))
tulis('a-angka-fokus', 126, 42, garis(kotak(2, 2, 122, 38, 9), KERTAS, 3.4, .9), garis(kotak(2, 2, 122, 38, 9), BATA, 1.5, 1, '4.2 3'))

# ---------- info: bidal kuningan berhuruf i ----------
_BIDAL = 'M6,22 L7.1,8 C7.5,4 9.6,2.6 13,2.6 C16.4,2.6 18.5,4 18.9,8 L20,22 Z'


def bidal(nama, t=0.0, gelap=0.0, mati=False, sorot=False):
    badan = ([(0, '#E3DDCF'), (.45, '#C9C1B0'), (1, '#9F9787')] if mati else
             [(0, '#FFF0C0'), (.4, '#DDBA6C'), (.75, '#B48A40'), (1, '#86621F')])
    tepi = '#857D6E' if mati else '#6E4F16'
    b = []
    if sorot:
        b.append(bulat(13, 13.5, 13, BATA, .16))
    b += [('', ''.join(f'<path d="{_BIDAL}" transform="translate({x} {y})" fill="#3A2614" opacity=".11"/>' for x, y in ((.6, 1.4), (1.4, 2.4), (2, 3)))),
          (lg('m', badan, 0, 0, 1, .35), f'<path d="{_BIDAL}" fill="url(#m)"/>'),
          garis(_BIDAL, tepi, .9, .85)]
    for y, xs in ((5.2, (10.6, 13, 15.4)), (7.6, (9.3, 11.8, 14.2, 16.7)), (10, (10.6, 13, 15.4))):
        for x in xs:
            b += [bulat(x, y, .8, tepi, .75), bulat(x + .35, y + .55, .42, '#FFFFFF', .75)]
    b += [(lg('r', badan, 0, 0, 1, .2), f'<path d="{kotak(5.3, 20.6, 15.4, 3.6, 1.4)}" fill="url(#r)"/>'),
          garis(kotak(5.3, 20.6, 15.4, 3.6, 1.4), tepi, .9, .85), garis(L(6.6, 21.6, 17, 21.6), '#FFFFFF', .7, .7)]
    huruf = '#5A5346' if mati else '#33220A'
    b += [bulat(13.35, 13.2, 1.45, '#FFF4CC', .8), isi_(kotak(12.2, 15.4, 2.4, 4.8, 1), '#FFF4CC', .8),
          bulat(13, 12.8, 1.45, huruf), isi_(kotak(11.85, 14.9, 2.4, 4.8, 1), huruf)]
    if t:
        b.append(isi_(_BIDAL, '#FFFFFF', t))
    if gelap:
        b.append(isi_(_BIDAL, '#3A2400', gelap))
    tulis(f'a-bidal-{nama}', 26, 28, *b)


bidal('diam')
bidal('sentuh', t=.18)
bidal('tekan', gelap=.14)
bidal('aktif', t=.1, sorot=True)
bidal('mati', mati=True)
# keterangan: label gantung dari kertas, berlubang cincin kuningan
tulis('a-tag', 80, 48, bayangan('b', 6, 5, 68, 36, 6, .42, 3, .8, 3), kertas('q', 5, 3, 70, 40, 6, tepi=.6),
      jahitan(kotak(9, 7, 62, 32, 3), '#C9B48C', 1, 3, 3, 0), sl='16 16 18 16')
tulis('a-tag-tali', 18, 18, benang('M9,11 C5,8 6,3 9,1 C12,3 13,8 9,11', BATA, 1.5, .25, .3),
      kuningan_bulat('k', 9, 12, 4), bulat(9, 12, 1.6, '#3B2A14'))

# ---------- ikon kemeja tema ----------
_KEMEJA = 'M22,9 L9,15 L3.5,31 L14,35.5 L17,29.5 L16,57 L48,57 L47,29.5 L50,35.5 L60.5,31 L55,15 L42,9 C36,14 28,14 22,9 Z'
_kd, _ki = susun(
    ('', ''.join(f'<path d="{_KEMEJA}" transform="translate({x} {y})" fill="#3A2614" opacity=".1"/>' for x, y in ((.8, 1.6), (1.6, 2.8), (2.4, 4)))),
    (lg('m', [(0, '#FFFCF3'), (.55, '#F3EAD3'), (1, '#DDCFAE')], 0, 0, .7, 1), f'<path d="{_KEMEJA}" fill="url(#m)"/>'),
    isi_('M17,29.5 L19.5,20 L18.6,57 L16,57 Z', '#8A7048', .22), isi_('M47,29.5 L44.5,20 L45.4,57 L48,57 Z', '#8A7048', .3),
    garis(_KEMEJA, '#5A4024', 1.8),
    garis(L(32, 17, 32, 57), '#B7A27A', 1.2),
    jahitan(L(29, 21, 29, 54), '#B7A27A', 1, 2.6, 2.2, 0),
    jahitan(L(18, 53.4, 46, 53.4), BATA, 1.3, 3, 2.4, 0),
    jahitan(L(6, 28.6, 14.6, 32.2), BATA, 1.2, 2.6, 2, 0), jahitan(L(58, 28.6, 49.4, 32.2), BATA, 1.2, 2.6, 2, 0),
    (lg('s', [(0, '#6E8B77'), (1, '#4A6353')]), f'<path d="M37,32 L45,32 L45,40.5 L41,43.5 L37,40.5 Z" fill="url(#s)"/>'),
    garis('M37,32 L45,32 L45,40.5 L41,43.5 L37,40.5 Z', '#33463A', 1.1),
    jahitan(L(38.2, 34.4, 43.8, 34.4), KREM, .9, 1.8, 1.4, 0),
    (lg('k', [(0, '#CB5A42'), (1, '#97321F')], 0, 0, .5, 1),
     '<path d="M22,8 L32,16.5 L26,24 L18.5,11 Z" fill="url(#k)"/><path d="M42,8 L32,16.5 L38,24 L45.5,11 Z" fill="url(#k)"/>'),
    garis('M22,8 L32,16.5 L26,24 L18.5,11 Z', '#6B2416', 1.3), garis('M42,8 L32,16.5 L38,24 L45.5,11 Z', '#6B2416', 1.3),
    garis(L(22.4, 9.6, 30.6, 16.6), '#FFFFFF', .9, .45),
    *[bulat(32, y, 2, WALNUT) for y in (27, 35.5, 44, 50)], *[bulat(31.5, y - .5, .7, '#F3D3AE', .9) for y in (27, 35.5, 44, 50)])
simpan('baju-penjahit', 64, 64, _ki, _kd)

print('ok', len(list(ASET.glob('a-*.svg'))), 'aset')

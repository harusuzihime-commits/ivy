"""Aset grup A tema Dasar Laut (awalan a-). Jalankan: py -3.12 alat/laut/gen_a.py"""
import math

from umum import *


def tulis(nama, w, h, *b, sl=None, regang=False):
    d, i = susun(*b)
    simpan(nama, w, h, i, d, sl, regang)


def dalam_klip(p, d, *b):
    """potong beberapa lapisan dengan bentuk d"""
    defs, isi = susun(*b)
    return f'<clipPath id="{p}"><path d="{d}"/></clipPath>' + defs, f'<g clip-path="url(#{p})">{isi}</g>'


def alih(dx, dy, b):
    return b[0], f'<g transform="translate({n(dx)},{n(dy)})">{b[1]}</g>'


def pudar(op, b):
    return b[0], f'<g opacity="{n(op)}">{b[1]}</g>'


# ====================================================================== tombol utama: kerang mutiara (140x44)
# tutup (muka) 140x40, mulut bawah di y=38; cangkang bawah 140x44 mulutnya di y=42.5
NACRE = {
    'diam': (('#FFFEFB', '#FBEDE7', '#D9D0E6'), '#8C7598'),
    'sentuh': (('#FFFFFF', '#FFF5EF', '#E1E2F2'), '#8C7598'),
    'tekan': (('#F8EFEA', '#EDDCDB', '#C6BCD6'), '#7C6689'),
    'mati': (('#E9EEEE', '#D3DCDE', '#BAC6CB'), '#8797A0'),
}
for nama, (nada, tepi) in NACRE.items():
    d, i = kerang('k', 70, 37, 137, 36.2, nada, rusuk=11, garis_tepi=tepi)
    b = [(d, i)]
    if nama == 'sentuh':
        b.append(dalam_klip('s', path_kerang(70, 37, 137, 36.2, 11), pendar('p', 112, 6, 44, 20, '#FFFFFF', .95)))
    # bibir bawah: garis mutiara tebal
    b.append(garis('M48,36.5 C60,38.1 80,38.1 92,36.5', tepi, 1.6, .7))
    tulis(f'a-utama-tutup-{nama}', 140, 40, *b, regang=True)

for nama, nada, tepi, dalam in (('a-utama-dasar', ('#E9DCEB', '#C3AFCB', '#8D7BA2'), '#5F4C72', PENDAR),
                                ('a-utama-dasar-mati', ('#C9D1D4', '#AEBABF', '#8D9BA2'), '#6F7F87', '#D5DEDE')):
    bentuk = path_kerang(70, 41, 136, 33, 11)
    tulis(nama, 140, 44,
          bayangan('b', bentuk, -1, 1.2, 2.2, .42),
          kerang('k', 70, 41, 136, 33, nada, rusuk=11, garis_tepi=tepi),
          dalam_klip('s', bentuk, pudar(.75, pendar('p', 70, 37, 46, 11, dalam, .9))),
          regang=True)

# mutiara di mulut kerang (18x14), pusat (9,7)
tulis('a-utama-mutiara', 18, 14, mutiara('m', 9, 7, 5.2))
tulis('a-utama-mutiara-mati', 18, 14, mutiara('m', 9, 7, 5.2, mati=True))


def bintang(cx, cy, r):
    k = r * .18
    return (f'M{n(cx)},{n(cy - r)} C{n(cx + k * .3)},{n(cy - k)} {n(cx + k)},{n(cy - k * .3)} {n(cx + r)},{n(cy)} '
            f'C{n(cx + k)},{n(cy + k * .3)} {n(cx + k * .3)},{n(cy + k)} {n(cx)},{n(cy + r)} '
            f'C{n(cx - k * .3)},{n(cy + k)} {n(cx - k)},{n(cy + k * .3)} {n(cx - r)},{n(cy)} '
            f'C{n(cx - k)},{n(cy - k * .3)} {n(cx - k * .3)},{n(cy - k)} {n(cx)},{n(cy - r)} Z')


tulis('a-utama-kilat', 22, 18, pendar('p', 11, 9, 11, 9, PENDAR, .95), isi_(bintang(11, 9, 8), '#FFFFFF'),
      isi_(bintang(18, 4, 3.2), '#FFFFFF', .9))
tulis('a-utama-fokus', 144, 46, cincin_fokus('f', path_kerang(72, 42.6, 140.5, 41, 11)), regang=True)
tulis('a-gelembung', 12, 12, gelembung('g', 6, 6, 4.6, PENDAR, .3))

# ====================================================================== tombol kecil: kerikil kaca laut (h 32)
# kerikil: muka 100x26 (irisan 12 18), dasar (tebal + bayangan) 106x32
PB = kerikil(.8, .8, 98.4, 24.4)


def batu(nama, nada, terang=0.0):
    b = [kaca_laut('k', PB, (.8, .8, 98.4, 24.4), nada, butir=.05, tebal=1.05, tepi=.85)]
    if terang:
        b.append(isi_(PB, '#FFFFFF', terang))
    tulis(f'a-kecil-muka-{nama}', 100, 26, *b, sl='12 20 12 20')


for nada in ('hijau', 'karang'):
    batu(f'{nada}-diam', nada)
    batu(f'{nada}-sentuh', nada, .22)
batu('mati', 'mati')
for nama, warna in (('hijau', '#4E9C97'), ('karang', '#C2604A'), ('mati', '#8A9AA1')):
    d = kerikil(3.8, 3.8, 98.4, 24.4)
    tulis(f'a-kecil-dasar-{nama}', 106, 32, bayangan('b', d, -.8, 1.4, 2, .36), isi_(d, warna),
          garis(d, BAYANG, .8, .25), sl='14 22 14 22')
tulis('a-kecil-kilap', 30, 10, kilau('a', 20, 4, 7.5, 2.4, 12, .95), kilau('z', 7, 5.4, 2.6, 1.3, 12, .8))
tulis('a-kecil-riak', 112, 34, ('', f'<path d="{kerikil(2, 2, 108, 30)}" fill="none" stroke="#2E8F8C" stroke-width="1.6" opacity=".85"/>'
                                    f'<path d="{kerikil(3.6, 3.6, 104.8, 26.8)}" fill="none" stroke="#FFFFFF" stroke-width="1.2" opacity=".9"/>'),
      sl='15 24 15 24')
tulis('a-kecil-fokus', 108, 34, cincin_fokus('f', kerikil(3, 3, 102, 28)), sl='15 24 15 24')

# ====================================================================== ukuran: pelampung kaca (36x34), pusat (18,18) r 14.6
BOLA = elips(18, 18.4, 14.6)


def ikatan(mati=False):
    a, b = ('#8A9AA1', '#D5DDDF') if mati else ('#3F7F86', '#CDEFE8')
    return susun(garis('M14.4,5 C14,1.4 22,1.4 21.6,5', a, 2), garis('M14.8,4.4 C15,2.2 21,2.2 21.2,4.4', b, .9),
                 ('', f'<path d="{kotak(13.4, 3.6, 9.2, 3, 1.5)}" fill="{a}"/><path d="{kotak(14.4, 4, 7.2, 1.1, .55)}" fill="{b}"/>'))


def pelampung(nama, nada, mati=False, inti=0.0, halo=0.0, terang=0.0, *extra):
    b = [bayangan('b', BOLA, -1, 1.8, 2, .34)]
    if halo:
        b.append(pendar('h', 18, 19, 18, 17, PENDAR, halo))
    b.append(kaca_laut('k', BOLA, (3.4, 3.8, 29.2, 29.2), nada, butir=.04 if not inti else 0, tebal=.95, tepi=.9))
    if inti:
        b.append(dalam_klip('s', BOLA, pendar('p', 17, 32, 17, 12, PENDAR, inti), pendar('q', 9, 28, 9, 9, '#D9FFF8', inti * .6)))
    if terang:
        b.append(isi_(BOLA, '#FFFFFF', terang))
    b += [kilau('a', 24.4, 10.4, 4.4, 2.6, 38, .95), kilau('z', 9.4, 26.6, 2.2, 1.2, 38, .6), ikatan(mati), *extra]
    tulis(f'a-chip-{nama}', 36, 34, *b)


pelampung('diam', 'pucat')
pelampung('sentuh', 'hijau', terang=.34)
pelampung('tekan', 'hijau', terang=.05)
pelampung('aktif', 'air', inti=.95, halo=.75)
pelampung('banyak', 'air', inti=.75)
pelampung('mati', 'mati', mati=True)
_d = elips(18, 18.4, 12.2)
pelampung('aktif-mati', 'mati', True, 0, 0, 0, garis(_d, '#5E727C', 2, .9))
tulis('a-chip-fokus', 36, 36, cincin_fokus('f', elips(18, 19, 15.6)))
tulis('a-ukuran-tali', 24, 8,
      garis('M0,4 C4,4 20,4 24,4', '#8FA9AC', 2.2, .8), garis('M0,3.4 C4,3.4 20,3.4 24,3.4', '#FFFFFF', .8, .9),
      garis('M4,5.4 L8,2.8 M16,5.4 L20,2.8', '#6F8D92', .8, .7))

# ====================================================================== pilihan: tabung air + gelembung
TB = kotak(1.5, 1.5, 77, 37, 18.5)
TD = kotak(5, 5, 70, 30, 15)
for nama, nada, air in (('a-pilihan-tabung', 'hijau', 'air'), ('a-pilihan-tabung-mati', 'mati', 'mati')):
    mati = air == 'mati'
    air_defs = lg('w', [(0, '#A9B8BD' if mati else '#0A3552'), (.55, '#B8C5C9' if mati else AIR), (1, '#C6D1D4' if mati else '#1B6C84')])
    tulis(nama, 80, 44,
          bayangan('b', TB, -1, 2.4, 2.8, .36),
          kaca_laut('k', TB, (1.5, 1.5, 77, 37), nada, butir=0, tebal=1.0),
          (air_defs, f'<path d="{TD}" fill="url(#w)"/>'),
          dalam_klip('s', TD, garis(kotak(4, 7.2, 72, 34, 16), '#04182B', 3.4, .0 if mati else .4)),
          garis('M17,37 C30,37.6 50,37.6 63,37', '#FFFFFF', 1.1, .75),
          garis('M52,3.6 L64,3.6 C69,4 72,5.4 74,7.6', '#FFFFFF', 1.6, .95),
          sl='20 24 22 24')

# gelembung penanda: 80x34 (bayangan di dalam kanvas), 9-slice
GB = kotak(2, 1.5, 76, 29.5, 14.75)


def balon_pil(nama, mati=False, terang=0.0):
    stops = ([(0, '#EDF1F2'), (.55, '#D3DCDE'), (1, '#BCC8CC')] if mati else
             [(0, '#FFFFFF'), (.5, '#EAFBF7'), (1, '#AEE6DC')])
    b = [bayangan('b', GB, -1, 1.8, 2.2, .5),
         (lg('m', stops, .9, 0, .45, 1), f'<path d="{GB}" fill="url(#m)"/>')]
    if not mati:
        b.append(dalam_klip('s', GB, garis(GB, PENDAR, 5, .75), garis(GB, '#FFFFFF', 2, .9)))
    if terang:
        b.append(isi_(GB, '#FFFFFF', terang))
    b += [garis(GB, '#2F8E8A' if not mati else '#7E8F96', .9, .9),
          garis('M57,4.4 L63,4.4 C68,4.8 71,6.8 72.8,9.6', '#FFFFFF', 2.2, 1),
          garis('M7.6,21 C9,24 11,25.8 13.6,27', '#FFFFFF', 1.5, .95)]
    tulis(nama, 80, 34, *b, sl='16 22 17 22')


balon_pil('a-pilihan-gelembung')
balon_pil('a-pilihan-gelembung-sentuh', terang=.55)
balon_pil('a-pilihan-gelembung-mati', mati=True)
_r = kotak(3, 2.5, 74, 27.5, 13.75)
tulis('a-pilihan-riak', 80, 34, isi_(_r, '#BFF8EE', .16), garis(_r, '#BFF8EE', 1.2, .8),
      garis('M58,5.4 C66,5.6 70,8 72,11', '#FFFFFF', 1.6, .8), sl='16 22 17 22')
tulis('a-pilihan-fokus', 80, 36, cincin_fokus('f', kotak(3, 3, 74, 30, 15)), sl='17 22 17 22')

# ====================================================================== centang: tiram persegi (32x34)
TIRAM = halus([(3.4, 8), (6.4, 4.2), (10.6, 4.6), (14, 2.6), (18.4, 4), (23, 3), (26, 5.8), (29.4, 8.6), (28.4, 13), (30.4, 17.4), (28.8, 21.6),
               (29.4, 26), (25.6, 28.6), (21.4, 31.2), (16.4, 30.4), (12, 31.8), (7.6, 29.6), (3.6, 28), (3, 22.6), (1.6, 17.4), (3.4, 13)], tegang=.85)
LEMBAH = kotak(6.4, 7.4, 19.4, 20, 7)


def tiram(nama, luar, dalam_, gurat, tepi, terang=0.0, mati=False):
    a, b_, c = luar
    b = [bayangan('b', TIRAM, -.8, 1.6, 2, .34),
         (lg('m', [(0, a), (.5, b_), (1, c)], .9, 0, .2, 1), f'<path d="{TIRAM}" fill="url(#m)"/>'),
         dalam_klip('s', TIRAM,
                    # alur tumbuh sepusat dari engsel di bawah: garis gelap dan tepian terang berpasangan
                    *[x for r in (27.5, 31) for x in (garis(elips(16, 34, r, r * .95), gurat, 1.3, .75),
                                                      garis(elips(16, 35.2, r, r * .95), '#FFFFFF', .9, .75))],
                    garis('M16,33 L4,9 M16,33 L16,3 M16,33 L28,9', gurat, 1, .35),
                    garis(TIRAM, '#FFFFFF', 2.4, .45)),
         garis(TIRAM, tepi, 1, 1),
         isi_(elips(16, 30.6, 4.6, 2.4), tepi, .9),
         isi_(kotak(5.6, 7.4, 21, 21.6, 7.6), '#FFFFFF', .8),
         (lg('w', [(0, dalam_[0]), (1, dalam_[1])], .9, 0, .3, 1), f'<path d="{LEMBAH}" fill="url(#w)"/>'),
         dalam_klip('t', LEMBAH, garis(kotak(4.8, 8.8, 22, 22, 7), '#0C3550', 2.6, .12 if mati else .3)),
         garis(LEMBAH, tepi, .8, .8)]
    if terang:
        b.append(isi_(TIRAM, '#FFFFFF', terang))
    tulis(f'a-centang-{nama}', 32, 34, *b)


LUAR = ('#D6E5E4', '#97B7BC', '#5E8692')
tiram('diam', LUAR, ('#F1F8F7', '#FFFFFF'), '#47707D', '#3E6876')
tiram('sentuh', LUAR, ('#D9FBF3', '#FFFFFF'), '#47707D', '#2E8F8C', terang=.3)
tiram('aktif', ('#B9DCDD', '#4E8C9A', '#1D5570'), ('#0A3450', '#17657D'), '#0B2E44', '#0B3247')
tiram('mati', ('#E3E9E9', '#C5CFD2', '#A7B5BA'), ('#D5DDDF', '#E6EBEC'), '#8A9AA1', '#83939B', mati=True)
tulis('a-centang-mutiara', 24, 24, pendar('p', 12, 12, 12, 12, PENDAR, .85), mutiara('m', 12, 12, 7.2))
tulis('a-centang-mutiara-mati', 24, 24, mutiara('m', 12, 12, 7.2, mati=True))
tulis('a-centang-kilat', 16, 16, isi_(bintang(8, 8, 7), '#FFFFFF'))
tulis('a-centang-fokus', 40, 42, cincin_fokus('f', kotak(4, 5, 32, 32, 11)))

# ====================================================================== slider: tali ukur kedalaman + pemberat kuningan
# tali: pusat di y=4 dari ubin 12x8


def ubin_tali(nama, dasar, urat, garis_tepi, benang=None):
    b = [('', f'<path d="M0,1.6 L12,1.6 L12,6.4 L0,6.4 Z" fill="{dasar}"/>'),
         ('', f'<path d="M1.6,6.4 L5.6,1.6 L8,1.6 L4,6.4 Z M7.6,6.4 L11.6,1.6 L12,1.6 L12,4 L10,6.4 Z M0,3.2 L1.3,1.6 L2,1.6 L0,4 Z" fill="{urat}"/>'),
         ('', f'<path d="M0,1.6 L12,1.6 L12,2.5 L0,2.5 Z" fill="#FFFFFF" opacity=".45"/><path d="M0,5.4 L12,5.4 L12,6.4 L0,6.4 Z" fill="{garis_tepi}" opacity=".55"/>')]
    if benang:
        b.append(('', f'<path d="M0,3.3 L12,3.3 L12,4.9 L0,4.9 Z" fill="{benang}"/>'))
    tulis(nama, 12, 8, *b)


ubin_tali('a-slider-tali', '#D5C39B', '#B7A070', '#6E5A36')
ubin_tali('a-slider-isi', AIR, '#1C6B86', '#04182B', PENDAR)
ubin_tali('a-slider-tali-mati', '#CBD3D5', '#B3BFC3', '#7E8F96')
# tanda kedalaman: tiap 10 px, panjang tiap 50
tulis('a-slider-tanda', 50, 8, *[garis(f'M{x},1 L{x},{7 if x == 5 else 4}', REDUP, 1.1, .75 if x == 5 else .5) for x in (5, 15, 25, 35, 45)])
# tali melengkung saat diseret (100x12, ikut melar): kiri turun menuju pemberat, kanan naik dari pemberat
for sisi_, d in (('kiri', 'M0,4 C30,6.4 68,8.6 100,8.6'), ('kanan', 'M0,8.6 C32,8.6 70,6.4 100,4')):
    for nama, warna, benang in (('isi', AIR, PENDAR), ('tali', '#C3AE83', '#E6D7B4')):
        if (sisi_ == 'kiri') != (nama == 'isi'):
            continue
        tulis(f'a-slider-lengkung-{sisi_}', 100, 12,
              ('', f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="4.8"/><path d="{d}" fill="none" stroke="{benang}" stroke-width="1.6"/>'),
              regang=True)
# simpul ujung tali (tali diikat, bukan logam: kuningan hanya untuk pemberat)
for nama, tua, muda in (('a-slider-simpul', '#8E7648', '#DCCBA2'), ('a-slider-simpul-mati', '#7E8F96', '#CBD3D5')):
    tulis(nama, 10, 10, isi_(elips(5, 5, 4), muda), garis(elips(5, 5, 4), tua, 1),
          garis('M2,3.6 C4,5.6 6.4,6.4 8.6,6', tua, 1.1, .8), garis('M3.4,2 C5,3.6 6.8,4 8.4,3.6', '#FFFFFF', .9, .9),
          garis('M2,6.6 C3.4,7.8 4.8,8.2 6.4,8', tua, .9, .6))


def pemberat(nama, mati=False, terang=0.0):
    bola = elips(12, 19.4, 9.4)
    a, b_ = ('#6F7C81', '#C5CFD2') if mati else ('#6B5229', '#E3C888')
    b = [bayangan('b', bola, -1, 1.8, 2, .4),
         garis(elips(12, 9, 3.6, 3.8), a, 2.6), garis('M9.4,7 C10.4,5.2 13.6,5.2 14.8,7.2', b_, 1.1),
         kuningan('k', 12, 19.4, 9.4, mati),
         ('', f'<path d="{kotak(9, 9.6, 6, 3.2, 1.4)}" fill="{a}"/><path d="{kotak(10, 10, 4.4, 1.1, .5)}" fill="{b_}"/>'),
         garis('M5,22 C9,24.4 15,24.4 19,22', a, .9, .6)]
    if terang:
        b.append(isi_(bola, '#FFF6DC', terang))
    tulis(nama, 24, 32, *b)


pemberat('a-slider-pemberat-diam')
pemberat('a-slider-pemberat-sentuh', terang=.3)
pemberat('a-slider-pemberat-mati', mati=True)
tulis('a-slider-fokus', 28, 34, cincin_fokus('f', elips(14, 20.4, 12)))

# ====================================================================== isian: bidang pucat cekung (80x34, irisan 12 14)
IL = kotak(1.5, 1.5, 77, 30, 11)


def cekung(nama, isi_warna, tepi, tebal=1.1, mati=False):
    b = [isi_(kotak(.8, 2.6, 77.6, 30.6, 12), '#FFFFFF', .95),
         (lg('m', [(0, isi_warna[0]), (1, isi_warna[1])], .2, 0, 0, 1), f'<path d="{IL}" fill="url(#m)"/>'),
         dalam_klip('s', IL, garis(kotak(-2.6, 3.4, 79.5, 34, 12), '#0E4560', 3, .08 if mati else .17),
                    garis(kotak(-1.2, 2.3, 79.3, 34, 12), '#0E4560', 1.8, .06 if mati else .14)),
         garis(IL, tepi, tebal, 1)]
    tulis(nama, 80, 34, *b, sl='14 16 14 16')


cekung('a-isian-diam', ('#F4FBFA', '#FFFFFF'), '#88AEB6')
cekung('a-isian-sentuh', ('#FAFFFE', '#FFFFFF'), '#2E8F8C', 1.5)
cekung('a-isian-mati', ('#D9E1E2', '#E4EAEB'), '#9BAAB0', mati=True)
_n = kotak(1.9, 1.9, 76.2, 29.2, 10.6)
tulis('a-isian-nyala', 80, 34, garis(_n, TINTA, 2.6), garis(kotak(3.6, 3.6, 72.8, 25.8, 9), PENDAR, 1.8), sl='14 16 14 16')
tulis('a-isian-susur', 46, 8, pendar('p', 23, 4, 23, 4, PENDAR, 1), isi_(kotak(12, 3, 22, 2, 1), '#FFFFFF', .95))

# ====================================================================== pilihanTurun: laci kaca, penutup sisik
TK = kotak(1, 1, 78, 30, 11)
for nama, nada, t in (('a-turun-kotak', 'pucat', 0), ('a-turun-kotak-sentuh', 'pucat', .45), ('a-turun-kotak-mati', 'mati', 0)):
    b = [bayangan('b', TK, -.8, 1.8, 2, .3), kaca_laut('k', TK, (1, 1, 78, 30), nada, butir=.04, tebal=.85, tepi=1)]
    if t:
        b.append(isi_(TK, '#FFFFFF', t))
    tulis(nama, 80, 34, *b, sl='14 16 16 16')


def sisik(cx, cy, r):
    return (f'M{n(cx - r)},{n(cy)} C{n(cx - r)},{n(cy + r * 1.25)} {n(cx + r)},{n(cy + r * 1.25)} {n(cx + r)},{n(cy)} Z')


def penutup(nama, nada, warna_sisik, panah, mati=False):
    bentuk = kotak(1, 1, 26, 23, (8, 10, 9, 8))
    skl = []
    for baris, (y, xs) in enumerate(((5.4, (3.5, 10.5, 17.5, 24.5)), (1.8, (0, 7, 14, 21, 28)))):
        for x in xs:
            skl += [isi_(sisik(x, y, 3.5), warna_sisik[baris]), garis(sisik(x, y, 3.5), '#FFFFFF', .8, .75)]
    tulis(f'a-turun-kunci-{nama}', 28, 26,
          bayangan('b', bentuk, -.6, 1.2, 1.6, .32),
          kaca_laut('k', bentuk, (1, 1, 26, 23), nada, butir=0, tebal=.9, tepi=1),
          dalam_klip('s', bentuk, *skl))
    tulis(f'a-turun-panah-{nama}', 14, 12, garis('M2.6,3.6 L7,8.2 L11.4,3.6', panah, 2.4))


penutup('diam', 'hijau', ('#7FC8BC', '#5AAEA8'), TINTA)
penutup('sentuh', 'pendar', ('#48C9BC', '#2FA8A2'), TINTA)
penutup('aktif', 'air', ('#1F6E86', '#2C8A98'), PENDAR)
penutup('mati', 'mati', ('#B7C4C8', '#A6B5BA'), '#4C626E', mati=True)

LC = kotak(5, 1, 78, 44, (8, 8, 14, 14))
tulis('a-turun-laci', 88, 52, bayangan('b', LC, -1.4, 3.4, 3.4, .42),
      (lg('m', [(0, '#FFFFFF'), (1, '#E6F4F1')], 1, 0, .4, 1), f'<path d="{LC}" fill="url(#m)"/>'),
      dalam_klip('s', LC, garis(LC, '#8FD8CC', 4, .55), garis(LC, '#FFFFFF', 1.8, 1)),
      garis(LC, '#4F8B94', .9, .9), sl='12 16 18 16')
tulis('a-turun-sisik', 12, 9, isi_('M0,0 L12,0 L12,3 C11,9.6 1,9.6 0,3 Z', '#A5DCD2'),
      garis('M0,3 C1,9.6 11,9.6 12,3', '#3F8A86', .9, .9), garis('M2,3.6 C3.4,7 8.6,7 10,3.6', '#FFFFFF', 1, .9))
SR = kotak(1, 1, 38, 26, 10)
tulis('a-turun-sorot', 40, 28, (lg('m', [(0, '#D5FBF2'), (1, '#A9E7DC')], 1, 0, .5, 1), f'<path d="{SR}" fill="url(#m)"/>'),
      garis(kotak(2.2, 2.2, 35.6, 23.6, 9), '#FFFFFF', 1.3, .9), garis(SR, '#4FA9A2', .9, .9), sl='12 13 12 13')
tulis('a-turun-tanda', 16, 16, mutiara('m', 8, 8, 5.4), garis(elips(8, 8, 5.9), '#4F6D86', .9, .8))
tulis('a-turun-fokus', 80, 38, cincin_fokus('f', kotak(3, 3, 74, 32, 13)), sl='16 18 18 18')

# ====================================================================== angka: cakram pengukur pucat (118x34)
AK = kotak(1, 1, 116, 30, 15)
for nama, nada, t in (('a-angka-cakram-diam', 'pucat', 0), ('a-angka-cakram-sentuh', 'hijau', .4), ('a-angka-cakram-mati', 'mati', 0)):
    muka = kotak(19, 4, 80, 24, 8)
    b = [bayangan('b', AK, -.8, 1.8, 2, .3), kaca_laut('k', AK, (1, 1, 116, 30), nada, butir=.035, tebal=.85, tepi=1),
         (lg('m', [(0, '#D7DFE0' if nama.endswith('mati') else '#EEF8F6'), (1, '#E3E9EA' if nama.endswith('mati') else '#FFFFFF')]),
          f'<path d="{muka}" fill="url(#m)"/>'),
         dalam_klip('s', muka, garis(kotak(16, 5.6, 82, 28, 9), '#0E4560', 2.4, .14)),
         garis(muka, '#88AEB6', .8, .8)]
    if t:
        b.append(isi_(AK, '#FFFFFF', t))
    tulis(nama, 118, 34, *b)


tulis('a-angka-nyala', 118, 34, garis(kotak(19, 4, 80, 24, 8), TINTA, 2.4), garis(kotak(20.6, 5.6, 76.8, 20.8, 6.6), PENDAR, 1.6))
tulis('a-angka-fokus', 124, 40, cincin_fokus('f', kotak(2.6, 2.6, 118.8, 33, 16.5)))


# ====================================================================== info: gelembung 22 px (kanvas 26x28, pusat 13,12)
def huruf_i(warna, turun=0.0):
    return ('', f'<circle cx="13" cy="{n(7.4 + turun)}" r="1.9" fill="{warna}"/>'
                f'<path d="{kotak(11.4, 10.4 + turun, 3.2, 7.4, 1.5)}" fill="{warna}"/>')


def info(nama, nada, huruf=TINTA, turun=0.0, halo=0.0, terang=0.0):
    bola = elips(13, 12 + turun, 10.6)
    b = [bayangan('b', bola, -.7, 1.8 - turun * .6, 1.8, .36)]
    if halo:
        b.append(pendar('h', 13, 13, 13, 13, PENDAR, halo))
    b.append(kaca_laut('k', bola, (2.4, 1.4 + turun, 21.2, 21.2), nada, butir=0, tebal=1, tepi=1))
    if terang:
        b.append(isi_(bola, '#FFFFFF', terang))
    b += [kilau('a', 18, 6.4 + turun, 3, 1.8, 40, .95), huruf_i(huruf, turun)]
    tulis(nama, 26, 28, *b)


info('a-info-diam', 'pucat')
info('a-info-sentuh', 'pendar', terang=.2)
info('a-info-tekan', 'hijau', turun=1.6)
info('a-info-aktif', 'air', huruf=PENDAR, halo=.7)
info('a-info-mati', 'mati', huruf=REDUP)
tulis('a-info-fokus', 30, 30, cincin_fokus('f', elips(15, 15, 12.8)))
BL = kotak(6, 4, 76, 40, 19)
tulis('a-info-balon', 88, 54, bayangan('b', BL, -1.4, 3.6, 3.6, .45),
      (lg('m', [(0, '#FFFFFF'), (.6, '#F0FAF8'), (1, '#D6EFEB')], 1, 0, .4, 1), f'<path d="{BL}" fill="url(#m)"/>'),
      dalam_klip('s', BL, garis(BL, '#86D8CC', 5, .6), garis(BL, '#FFFFFF', 2, 1)),
      garis(BL, '#3F8A86', 1, .9), garis('M63,7.6 C70,8 75,11 77.4,16', '#FFFFFF', 2.4, 1), sl='23 25 27 25')
tulis('a-info-ekor', 14, 12, gelembung('g', 8, 7.6, 3.9, PENDAR, .5), gelembung('h', 3.6, 2.8, 2.2, PENDAR, .6))
print('ok', len(list(ASET.glob('a-*.svg'))), 'aset')

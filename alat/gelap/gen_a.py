"""Aset grup A tema Gelap Gulita (awalan a-) + baju-gelap.svg. Jalankan: py -3.12 alat/gelap/gen_a.py"""
from umum import *

L = lambda x1, y1, x2, y2: poli([(x1, y1), (x2, y2)], False)


def tulis(nama, w, h, *b, sl=None):
    d, i = susun(*b)
    simpan(nama, w, h, i, d, sl)


def cincin_fokus(d):
    """garis fokus: alas gelap + garis kuning lilin"""
    return susun(garis(d, DINDING, 3.8, .9), garis(d, '#F2BC68', 1.8))


def pelat_takik(x, y, w, h, t):
    """pelat bersudut cekung (papan nama kuningan zaman dulu)"""
    k = t * .5523
    return (f'M{n(x + t)},{n(y)} L{n(x + w - t)},{n(y)} C{n(x + w - t)},{n(y + k)} {n(x + w - k)},{n(y + t)} {n(x + w)},{n(y + t)} '
            f'L{n(x + w)},{n(y + h - t)} C{n(x + w - k)},{n(y + h - t)} {n(x + w - t)},{n(y + h - k)} {n(x + w - t)},{n(y + h)} '
            f'L{n(x + t)},{n(y + h)} C{n(x + t)},{n(y + h - k)} {n(x + k)},{n(y + h - t)} {n(x)},{n(y + h - t)} '
            f'L{n(x)},{n(y + t)} C{n(x + k)},{n(y + t)} {n(x + t)},{n(y + k)} {n(x + t)},{n(y)} Z')


# ---------- fokus bersama ----------
tulis('a-fokus', 40, 40, cincin_fokus(kotak(2.5, 2.5, 35, 35, 8)), sl='14 14 14 14')
tulis('a-fokus-bulat', 40, 40, cincin_fokus(lingkar(20, 20, 17.5)))


# ---------- tombol utama: pelat kuningan sewarna nyala lilin, bersudut cekung, dua sekrup ----------
def utama(nama, t, d, td, tepi, sisi, garis_ukir, kilap, noda=True, sek='kuningan'):
    badan = pelat_takik(.6, .6, 98.8, 34.8, 6.5)
    muka = pelat_takik(.6, .6, 98.8, 31.4, 6.5)
    b = [isi_(badan, sisi),
         gradien('m', muka, [(0, t), (.5, d), (1, td)], .6, 0, .4, 1),
         garis(muka, tepi, .9),
         garis(pelat_takik(4.2, 3.6, 91.6, 25.4, 4.6), garis_ukir, .9, .75),
         garis(pelat_takik(4.2, 4.6, 91.6, 25.4, 4.6), '#FFF0C8', .7, kilap),
         garis('M8,2 L92,2', '#FFF3CF', 1.1, kilap)]
    if noda:
        # patina di ujung saja (tidak ikut melar)
        for cx, cy, rx, ry, op in ((6, 25, 4, 2.6, .2), (12, 7, 2.2, 1.4, .14), (93, 24, 4.4, 2.8, .16), (86, 28, 2.6, 1.2, .2)):
            b.append(isi_(elips(cx, cy, rx, ry), '#6A3F12', op))
        b.append(bintik('n', 3, 4, 16, 24, .06, 5, .4, .25, .8))
        b.append(bintik('o', 80, 4, 17, 24, .06, 9, .4, .25, .8))
        b += [garis('M13,23 L18,20.5', '#7A4C18', .6, .45), garis('M83,9 L87,8', '#FFF3CF', .7, .5)]
    b += [sekrup(10.2, 16.2, 2.7, 35, sek), sekrup(89.8, 16.2, 2.7, -55, sek)]
    tulis(f'a-utama-muka-{nama}', 100, 36, *b, sl='17 32 17 24')


utama('diam', '#F2C678', '#E0A857', '#CD9344', '#6E4516', '#7A5124', '#8A5A20', .8)
utama('sentuh', '#FFD990', '#EEB964', '#DBA04C', '#7A4C18', '#855A2A', '#96651F', .95)
utama('tekan', '#D9A255', '#CF9444', '#C58A3C', '#5E3A10', '#6A451C', '#754A16', .4)
utama('mati', '#40332F', '#382C28', '#332825', '#6E5A4C', '#1D1412', '#5C4B40', .12, False, 'mati')
tulis('a-utama-bayang', 108, 46, bayangan_bentuk(pelat_takik(4.2, 6, 99, 34.4, 6.5), .65, 1.8, -.8, 1), sl='19 36 19 28')
tulis('a-utama-bayang-rapat', 108, 46, bayangan_bentuk(pelat_takik(4.4, 8.2, 99, 32, 6.5), .7, .8, -.4, .4), sl='19 36 19 28')
# kolam cahaya lilin yang menyala sekali di bawah pelat saat dilepas
tulis('a-utama-cahaya', 160, 56, cahaya(80, 30, 79, 26, .55, '#E0A857', 10))


# ---------- tombol kecil: bilah kayu cokelat berlis, dua paku payung ----------
def kecil(nama, t, d, td, tepi, kilap, pk='kuningan', serat_op=.45):
    muka = kotak(.6, .6, 94.8, 21.4, 4)
    b = [isi_(kotak(.6, 2.6, 94.8, 20.8, 4), '#140C0A'),
         gradien('m', muka, [(0, t), (.5, d), (1, td)], .65, 0, .35, 1),
         jepit('k', muka, serat(.6, 2, 94.8, 4.5, 2.2, .14, serat_op, 8), serat(.6, 17, 94.8, 4.5, 2.2, .1, serat_op, 11),
               garis('M2,2 L94,2', '#E8C79A', 1, kilap)),
         garis(muka, tepi, 1.2),
         paku(7.6, 11.4, 2.3, pk), paku(88.4, 11.4, 2.3, pk)]
    tulis(f'a-kecil-muka-{nama}', 96, 24, *b, sl='8 16 9 16')


kecil('diam', '#553E36', '#4A362F', '#412F29', LIS, .28)
kecil('sentuh', '#6A4D3F', '#5A4137', '#4F392F', '#C4A078', .55)
kecil('tekan', '#3E2D27', '#3A2A24', '#35261F', '#8A6E5A', .08)
kecil('mati', '#382D29', '#342A27', '#302623', '#5E4C41', .06, 'mati', .2)
tulis('a-kecil-bayang', 102, 30, bayangan('b', 3.6, 3.4, 95, 22, 5, .65, 1.8, -1.2, 1.6), sl='9 17 11 17')
tulis('a-kecil-bayang-angkat', 102, 30, bayangan('b', 3.4, 3.4, 95, 22, 5, .55, 2.2, -1.8, 3), sl='9 17 11 17')
tulis('a-kecil-bayang-rata', 102, 30, bayangan('b', 4, 4, 95, 20.5, 5, .55, .6, -.4, .6), sl='9 17 11 17')


# ---------- ukuran: pelat enamel nomor kamar (puncak lengkung, satu sekrup) ----------
def chip(nama, warna, tepi, sek='kuningan', kilap=.3, t=0.0, lapis_warna='#FFE9C4', inti=None):
    d = lengkung(3.8, 7.6, 32.4, 29.4, 5.6, 5)
    b = [enamel('e', d, warna, tepi, 1.6)]
    if t:
        b.append(isi_(d, lapis_warna, t))
    if inti:
        b.append(garis(lengkung(6.8, 12.4, 26.4, 21.8, 3, 3), inti, .8, .75))
    b += [garis(f'M27,6.6 C31,7.4 33.4,8.8 33.8,11.4 L33.8,22', '#FFF0D2', 1.1, kilap),
          sekrup(20, 8.8, 2.1, 20, sek)]
    tulis(f'a-chip-muka-{nama}', 40, 40, *b)


chip('diam', 'enamel', 'kuningan_kusam', inti='#6A523F')
chip('sentuh', 'enamel', 'kuningan', kilap=.55, t=.1, inti='#A8865A')
chip('tekan', 'enamel', 'kuningan_kusam', kilap=.12, t=.3, lapis_warna=BAYANG, inti='#6A523F')
chip('aktif', 'lilin', 'kuningan', kilap=.85, inti='#8A5A20')
chip('banyak', 'anggur', 'kuningan', kilap=.45, inti='#C9A066')
chip('mati', 'mati', 'mati_lis', 'mati', .08)
chip('mati-aktif', 'kayu_sorot', 'mati_lis', 'mati', .15, inti='#A29383')
tulis('a-chip-bayang', 40, 40, bayangan_bentuk(lengkung(3.8, 7.6, 32.4, 29.4, 5.6, 5), .65, 1.4, -1.2, 2))
tulis('a-chip-bayang-rapat', 40, 40, bayangan_bentuk(lengkung(3.8, 7.6, 32.4, 29.4, 5.6, 5), .65, .6, -.4, .7))
tulis('a-chip-cincin', 42, 42, cincin_fokus(lengkung(2.4, 6.6, 35.2, 32, 6.2, 6.6)))


# ---------- pilihan: dua papan nama tergantung pada satu batang kuningan ----------
def papan(nama, warna, tepi, kilap=.3, t=0.0, ukir=None):
    d = kotak(1.4, 1.2, 77.2, 32.6, 5)
    b = [enamel('e', d, warna, tepi, 1.6)]
    if t:
        b.append(isi_(d, '#FFE9C4', t))
    if ukir:
        b.append(garis(pelat_takik(4.6, 4.4, 70.8, 26.2, 3.6), ukir, .8, .7))
    b += [garis('M12,2.8 L72,2.8 C75.6,2.8 76.8,4.4 76.8,8 L76.8,22', '#FFF0D2', 1.1, kilap),
          ]
    tulis(f'a-papan-{nama}', 80, 36, *b, sl='10 14 13 14')


papan('diam', 'enamel', 'kuningan_kusam', ukir='#8A6E5A')
papan('sentuh', 'enamel', 'kuningan', kilap=.55, t=.09, ukir='#C4A078')
papan('aktif', 'lilin', 'kuningan', kilap=.85, ukir='#8A5A20')
papan('mati', 'mati', 'mati_lis', .08)
papan('mati-aktif', 'kayu_sorot', 'mati_lis', .12, ukir='#A29383')
tulis('a-papan-bayang', 88, 44, bayangan('b', 5, 4, 78, 33, 6, .65, 2, -1.4, 2.2), sl='13 14 15 14')
# batang gantung: batang kuningan bulat dengan pentol di ujung
tulis('a-rel', 60, 12,
      bayangan('b', 5, 5, 49, 4, 2, .6, 1.2, -.6, 1.4),
      gradien('m', kotak(6, 3.4, 48, 4.6, 2.3), [(0, '#D9BC82'), (.5, '#96764E'), (1, '#4E3820')]),
      gradien('k', lingkar(5.4, 5.7, 4.4), [(0, '#E6CB92'), (1, '#5A4126')], 1, 0, 0, 1),
      gradien('k2', lingkar(54.6, 5.7, 4.4), [(0, '#E6CB92'), (1, '#5A4126')], 1, 0, 0, 1),
      garis(lingkar(5.4, 5.7, 4.4), '#2E2117', .8), garis(lingkar(54.6, 5.7, 4.4), '#2E2117', .8), sl='0 12 0 12')
# cincin gantung (dua per papan)
tulis('a-gantung', 8, 12, garis(elips(4, 5.6, 2.4, 4.6), '#2E2117', 2.8), garis(elips(4, 5.6, 2.4, 4.6), '#C9A870', 1.4))


# ---------- centang: ceruk kayu berlis + segel lilin anggur ----------
def ceruk(nama, tepi, dalam, dalam2, t=0.0, kilap=.35):
    luar = kotak(3, 3, 24, 24, 5)
    b = [bayangan('b', 3, 3, 24, 24, 5, .6, 1.4, -1, 1.6),
         gradien('m', luar, [(0, '#5A3E30'), (1, '#33221D')], .8, 0, .2, 1),
         gradien('h', kotak(6, 6, 18, 18, 3), [(0, dalam), (1, dalam2)], .2, 1, .8, 0),
         garis(kotak(6, 6, 18, 18, 3), '#0E0807', .9),
         garis('M7.6,24.2 L21,24.2 C23,24.2 24.2,23 24.2,21 L24.2,8', '#D9AE7E', .9, kilap),
         garis(luar, tepi, 1.4)]
    if t:
        b.append(isi_(luar, '#FFE4B8', t))
    tulis(f'a-ceruk-{nama}', 30, 30, *b)


ceruk('diam', '#A8876C', '#241815', '#160E0C')
ceruk('sentuh', '#E0BC8C', '#3A271F', '#241815', .07, .6)
ceruk('mati', '#66534A', '#382D29', '#2F2522', 0, .1)
_CENTANG = 'M9.6,15.6 L13.6,19.6 L21,11'
tulis('a-segel', 30, 30, segel('s', 15, 15, 12.4, 4, 'anggur', True))
tulis('a-segel-mati', 30, 30, segel('s', 15, 15, 12.4, 4, 'mati', True))
for nama, warna, alas in (('', '#F6E6C4', '#2C0E11'), ('-mati', '#C3B3A2', '#1D1614')):
    tulis(f'a-segel-tanda{nama}', 30, 30, garis(_CENTANG, alas, 5), garis(_CENTANG, warna, 2.6))


# ---------- slider: bilah kayu beralur + anak kunci kuningan ----------
tulis('a-slider-rel', 40, 16,
      bayangan('b', 1.6, 4.5, 37, 9, 4, .6, 1.2, -.6, 1.2),
      gradien('m', kotak(1, 3.6, 38, 9, 4), [(0, '#5C4032'), (.5, '#3C2922'), (1, '#2A1C18')]),
      garis(kotak(3, 6, 34, 4.2, 2.1), '#0E0807', 1),
      isi_(kotak(3, 6, 34, 4.2, 2.1), '#170F0D'),
      garis(kotak(1, 3.6, 38, 9, 4), LIS, 1.1), sl='0 10 0 10')
tulis('a-slider-isi', 24, 8,
      gradien('m', kotak(0, 1.4, 24, 5.2, 2.6), [(0, '#FAD28A'), (.5, '#E0A857'), (1, '#A8702C')]),
      garis(L(3, 3, 21, 3), '#FFF0C8', .8, .8), sl='3 6 3 6')


def kunci(nama, t, d, g, tepi, kilap):
    """anak kunci tua: kepala cincin bertiga lubang di atas, batang bubut, gigi di bawah"""
    kepala = lingkar(15, 8.6, 7.4)
    lubang = lingkar(15, 8.6, 3.1)
    batang = 'M13.4,15 L16.6,15 L16.6,17 L17.6,17.4 L17.6,18.8 L16.6,19.2 L16.6,22.6 L21.8,22.6 L21.8,25.2 L19.4,25.2 L19.4,26.6 L22.4,26.6 L22.4,29.2 L13.4,29.2 L13.4,19.2 L12.4,18.8 L12.4,17.4 L13.4,17 Z'
    b = [bayangan_bentuk(kepala, .6, .8, -1, 1.6), bayangan_bentuk(batang, .6, .6, -1, 1.4),
         gradien('b', batang, [(0, g), (.6, t), (1, d)], 0, 0, 1, 0), garis(batang, tepi, .9),
         gradien('m', kepala, [(0, t), (.5, d), (1, g)], .85, 0, .15, 1), garis(kepala, tepi, 1),
         (rg('h', [(0, '#0C0706'), (1, '#24160F')]), f'<path d="{lubang}" fill="url(#h)"/>'), garis(lubang, tepi, .9),
         garis('M16.8,2.8 C19.2,3.6 20.8,5.6 21,8', kilap, 1.2, .95),
         garis('M9.8,10.4 C10.6,13 13,14.6 15.4,14.4', kilap, .7, .5),
         garis(L(14.6, 19.4, 14.6, 27.6), kilap, .8, .7)]
    tulis(f'a-kunci-{nama}', 30, 30, *b)


kunci('diam', '#EBD29A', '#BC9A62', '#82653C', '#2E1F0E', '#FFF1CC')
kunci('sentuh', '#FFEAB6', '#D9B274', '#9C7A48', '#3A2812', '#FFFBE6')
kunci('mati', '#8A7B70', '#6E6058', '#544842', '#1D1614', '#B5A591')


# ---------- isian: bidang beludru tua berlis, sudut berpenjepit kuningan ----------
def isian(nama, atas, bawah, tepi, penjepit, t=0.0):
    bentuk = kotak(1, 1, 78, 33, 4)
    b = [bayangan('b', 1.6, 2, 77, 32.6, 4, .5, 1.2, -.6, 1.2),
         gradien('m', bentuk, [(0, atas), (1, bawah)]),
         garis(L(3, 2.8, 77, 2.8), '#120B09', 1.6, .55)]
    if t:
        b.append(isi_(bentuk, '#FFE4B8', t))
    b.append(garis(bentuk, tepi, 1.3))
    if penjepit:
        a, c, d = penjepit
        for x, sx in ((1, 1), (79, -1)):
            for y, sy in ((1, 1), (34, -1)):
                s = poli([(x, y), (x + sx * 9, y), (x + sx * 7, y + sy * 2.6), (x + sx * 2.6, y + sy * 2.6), (x + sx * 2.6, y + sy * 7), (x, y + sy * 9)])
                b += [isi_(s, a), garis(s, d, .7), bulat(x + sx * 2.4, y + sy * 2.4, .9, c)]
    tulis(f'a-isian-{nama}', 80, 36, *b, sl='12 14 12 14')


isian('diam', '#392925', '#3F2F2A', LIS, ('#A8865A', '#F0D8A4', '#3E2C18'))
isian('sentuh', '#392925', '#3F2F2A', '#C4A078', ('#D0AC74', '#FFF1CC', '#4A3418'), .045)
isian('mati', '#352A27', '#372C29', '#5E4C41', ('#5A4C44', '#8A7B70', '#1D1614'))
tulis('a-isian-garis', 24, 6, gradien('m', kotak(0, 1, 24, 3.4, 1.7), [(0, '#FAD28A'), (.5, '#E0A857'), (1, '#A8702C')]), sl='2 5 2 5')


# ---------- pilihanTurun: muka laci kayu berlis + kenop kuningan; isi laci kartu arsip ----------
def laci(nama, warna, tepi, t=0.0, kilap=.5):
    b = [bayangan('b', 2.4, 2, 96, 31.6, 4, .65, 1.6, -1, 1.6),
         kayu('k', 1, 1, 98, 33, 4, warna, 7, 2.6, tepi),
         garis(kotak(5.6, 5, 88.8, 22.6, 2.6), '#120A09', 1.1, .85),
         garis('M7,28.8 L92,28.8 C94.6,28.8 95.6,27.6 95.6,25 L95.6,7', '#D9AE7E', .8, kilap)]
    if t:
        b.append(isi_(kotak(1, 1, 98, 30.4, 4), '#FFE4B8', t))
    tulis(f'a-laci-{nama}', 100, 35, *b, sl='12 40 13 14')


laci('diam', 'kayu', LIS)
laci('sentuh', 'kayu', '#C4A078', .06, .75)
laci('aktif', 'kayu_tua', '#E0A857', 0, .35)
laci('mati', 'mati', '#5E4C41', 0, .12)
for nama, warna, huruf, kilap in (('', 'kuningan', '#2E1F0E', .9), ('-mati', 'mati', '#B5A591', .15)):
    t, d, g, tua = WARNA[warna]
    tulis(f'a-knop{nama}', 28, 28,
          bayangan_bulat(14, 14, 11.4, .7, 1.4, -1.2, 2),
          gradien('r', lingkar(14, 14, 11.6), [(0, d), (1, tua)], .8, 0, .2, 1),
          garis(lingkar(14, 14, 11.6), tua, .9),
          (rg('m', [(0, t), (.65, d), (1, g)], .66, .3, .72), f'<path d="{lingkar(14, 14, 9)}" fill="url(#m)"/>'),
          garis(lingkar(14, 14, 9), tua, .7, .8),
          garis('M17,6.6 C19.2,7.4 20.8,9.2 21.4,11.2', '#FFF3D0', 1.3, kilap),
          garis('M9.8,12.4 L14,16.6 L18.2,12.4', huruf, 2.3))
tulis('a-daftar', 80, 60,
      bayangan('b', 5, 3, 72, 52, 5, .75, 3, -1.4, 3),
      kertas('q', 3, 2, 74, 54, 4, 'kertas', 3, False),
      gradien('w', kotak(1.6, 1, 76.8, 7, 2.4), [(0, '#5A3E30'), (1, '#2A1A16')]), garis(kotak(1.6, 1, 76.8, 7, 2.4), LIS, 1),
      garis(kotak(3, 2, 74, 54, 4), '#8A6E5A', 1.3), sl='14 10 16 10')
tulis('a-daftar-sorot', 40, 28, isi_(kotak(1.4, 1, 37.2, 26, 4), '#AD9872', .55), garis(kotak(1.9, 1.5, 36.2, 25, 3.6), '#7C6443', .9),
      isi_(kotak(3.6, 6, 2.8, 16, 1.4), ANGGUR), sl='10 10 10 10')
tulis('a-daftar-tanda', 16, 16, segel('s', 8, 8, 6.4, 9, 'anggur', False), bulat(8, 8, 2, '#F0DDB4', .9))


# ---------- angka: muka jam kecil pucat tanpa jarum, bingkai kuningan ----------
def jam(nama, muka_t, muka_d, bingkai, tik, t=0.0):
    luar = kotak(1, 1, 116, 31.4, 15.7)
    dalam = kotak(4.4, 4, 109.2, 25.4, 12.7)
    b = [bayangan('b', 2, 2, 114, 30.6, 15, .65, 1.6, -1, 1.6),
         kuningan('g', luar, bingkai, .9),
         gradien('f', dalam, [(0, muka_d), (.3, muka_t), (1, muka_d)]),
         garis(dalam, WARNA[bingkai][3], 1.1)]
    # takik menit di tepi atas dan bawah (di luar daerah angka)
    for i in range(13):
        x = 30 + i * 58 / 12
        p = 2.6 if i % 3 == 0 else 1.4
        b += [garis(L(x, 5.2, x, 5.2 + p), tik, .7, .8), garis(L(x, 28.2 - p, x, 28.2), tik, .7, .8)]
    if t:
        b.append(isi_(dalam, '#FFF6DC', t))
    b.append(garis('M94,2.8 C103,3.6 110,7 113,12', '#FFF3D0', 1.1, .75 if nama != 'mati' else .12))
    tulis(f'a-angka-muka-{nama}', 118, 34, *b)


jam('diam', '#DCCDAC', '#C4B28E', 'kuningan_kusam', '#6E5C40')
jam('sentuh', '#EBDEBE', '#D4C39F', 'kuningan', '#6E5C40')
jam('mati', '#40342F', '#382D29', 'mati', '#6E5E54')
for nama, w, op in (('', TINTA, 1), ('-mati', MATI, .7)):
    # takik = ujung jarum jam: tanda bisa digeser
    for arah, titik, ekor in (('kiri', [(1, 7), (6.6, 2.4), (5, 7), (6.6, 11.6)], 0), ('kanan', [(7, 7), (1.4, 2.4), (3, 7), (1.4, 11.6)], 0)):
        tulis(f'a-angka-takik-{arah}{nama}', 8, 14, isi_(poli(titik), w, op), garis(poli(titik), w, .8, op))
tulis('a-angka-nyala', 118, 34, garis(kotak(4.4, 4, 109.2, 25.4, 12.7), '#B06F1C', 2))
tulis('a-angka-fokus', 126, 42, cincin_fokus(kotak(2.6, 2.6, 120.8, 36.4, 18.2)))


# ---------- info: tingkap lubang kunci kuningan; lubangnya membentuk huruf i ----------
def info(nama, warna, lubang, huruf, lampu=False):
    t, d, g, tua = WARNA[warna]
    b = [bayangan_bulat(13, 14, 11.4, .6, 1, -.9, 1.5),
         gradien('m', lingkar(13, 14, 11.6), [(0, t), (.55, d), (1, g)], .85, 0, .15, 1),
         garis(lingkar(13, 14, 11.6), tua, .9),
         garis(lingkar(13, 14, 10), tua, .6, .55),
         lubang_kunci(13, 10.2, 14.8, lubang)]
    if lampu:
        b.append(lubang_kunci(13, 10.2, 14.8, '#F2B45E'))
    b += [bulat(13, 9.6, 1.7, huruf), isi_(kotak(11.6, 13, 2.8, 8.2, 1.2), huruf),
          garis('M17,4.8 C19.8,6 21.8,8.2 22.6,10.8', '#FFF3D0', 1.1, .85 if warna != 'mati' else .15)]
    tulis(f'a-info-{nama}', 26, 28, *b)


info('diam', 'kuningan', '#140C09', '#F4E6C6')
info('sentuh', 'gading', '#140C09', '#FFF4D8')
info('tekan', 'kuningan_kusam', '#0C0605', '#E3D5BC')
info('aktif', 'kuningan', '#3A1F0C', '#2A1608', True)
info('mati', 'mati', '#221A18', '#A29383')
# keterangan: secarik kertas arsip, digantung benang pada paku
tulis('a-tag', 80, 52, bayangan('b', 6, 5, 70, 42, 3, .8, 3, -1.6, 3),
      kertas('q', 3.5, 3, 73, 44, 2.5, 'kertas', 5, False),
      garis(kotak(3.5, 3, 73, 44, 2.5), '#8A6E5A', 1.4),
      garis(kotak(7, 6.5, 66, 37, 1), '#8A7452', .7, .7), sl='16 16 18 16')
tulis('a-tag-tali', 22, 18, garis('M5,19 C7,13 9.6,9 11,6 C12.4,9 15,13 17,19', '#C9B692', 1.1),
      paku(11, 6, 3.2), bulat(5, 17.4, 1.2, '#6E5C40'), bulat(17, 17.4, 1.2, '#6E5C40'))


# ---------- baju tema: kemeja anggur bermotif damask, lilin di dada, kancing kuningan ----------
_BADAN = 'M24,9 L12,15 L4,33 L16,39 L19,33 L18,65 L54,65 L53,33 L56,39 L68,33 L60,15 L48,9 C42,15 30,15 24,9 Z'
_motif = jepit('bj', _BADAN,
               *[damask(x, y, 13, '#A2555A', .55) for x, y in ((13, 24), (26, 40), (46, 40), (59, 24), (26, 61), (46, 61), (13, 47), (59, 47), (36, 50))],
               isi_('M2,60 L72,60 L72,70 L2,70 Z', '#2C0E11', .8),
               garis('M19,60.4 L53,60.4', '#C9A066', 1.2),
               garis('M5.4,30.4 L17.4,36.6', '#C9A066', 1.6), garis('M66.6,30.4 L54.6,36.6', '#C9A066', 1.6))
tulis('baju-gelap', 72, 72,
      cahaya(46, 30, 20, 20, .2),
      bayangan_bentuk(_BADAN, .7, 1.6, -1.8, 2.6),
      gradien('m', _BADAN, [(0, '#8A3A3E'), (.55, '#6B292E'), (1, '#4A1C20')], .8, 0, .2, 1),
      _motif,
      isi_('M19,33 L21.6,22 L20.8,65 L18,65 Z', BAYANG, .28),
      garis(_BADAN, '#C9A870', 1.5),
      garis(L(36, 18, 36, 65), '#2C0E11', 1.2), garis(L(37.3, 18, 37.3, 65), '#C9777A', .7, .6),
      # lilin di dada kiri pemakai
      isi_(elips(47, 45.4, 8, 2.4), '#3E2C18'), isi_(elips(47, 44.6, 7.2, 2), '#D9BC82'),
      lilin_batang('w', 43.8, 30.6, 6.4, 14),
      api('a', 47.8, 28.6, 10.5),
      gradien('k', 'M24,8 L36,17 L29.5,24 L20.5,11.4 Z', [(0, '#F4E8CC'), (1, '#CDBB96')]),
      gradien('k2', 'M48,8 L36,17 L42.5,24 L51.5,11.4 Z', [(0, '#FBF1D8'), (1, '#DCCAA4')]),
      garis('M24,8 L36,17 L29.5,24 L20.5,11.4 Z', '#6E5A36', 1), garis('M48,8 L36,17 L42.5,24 L51.5,11.4 Z', '#6E5A36', 1),
      *[paku(36, y, 2.1) for y in (28, 37, 46, 55)])

print('ok', len(list(ASET.glob('a-*.svg'))), 'aset')

"""Aset Grup B tema "Pinguin Liburan" (awalan b-): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.

    py -3.12 alat/liburan/gen_b.py
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from umum import (ABU, ABU_MUDA, HIJAU, HITAM, JINGGA, KARTU, KUNING, LANGIT, LAUT, LAUT_TUA, MERAH, PASIR, PINK, PUTIH,
                  TINTA, bayang, bentuk, centang_garis, cincin_fokus, elips, garis, geser, isi_, kotak, lingkar, n,
                  papan_selancar, pesawat, pinguin, simpan, susun)


def tulis(nama, w, h, *bagian, sl=None):
    d, i = susun(*bagian)
    simpan('b-' + nama, w, h, i, d, sl)


def persegi(x, y, w, h, warna):
    return isi_(kotak(x, y, w, h), warna)


# ====================================================================== menu kiri: papan jadwal hitam
tulis('menu-papan', 16, 16, persegi(0, 0, 16, 16, HITAM))
# garis sobek tiket + takik putih di tepi (dipakai di atas kaki menu)
tulis('menu-sobek', 12, 16, garis('M2,8 L8,8', '#454858', 1.6))
tulis('menu-takik-kiri', 9, 16, isi_('M0,0 C4.4,0 8,3.6 8,8 C8,12.4 4.4,16 0,16 Z', PUTIH))
tulis('menu-takik-kanan', 9, 16, isi_('M9,0 C4.6,0 1,3.6 1,8 C1,12.4 4.6,16 9,16 Z', PUTIH))

for nama, w, kw in (('', 206, 194), ('ciut', 56, 44)):
    tulis(f'menu-{nama}sentuh', w, 48, isi_(kotak(3, 3, kw, 36, 18), '#2A2C38'))
    tulis(f'menu-{nama}tekan', w, 48, isi_(kotak(4, 4, kw - 2, 35, 17.5), '#353848'))
    tulis(f'menu-{nama}fokus', w, 48, garis(kotak(1.4, 1.4, kw + 3.2, 39.2, 19.6), KUNING, 2))
tulis('menu-penanda', 206, 48, isi_(kotak(3, 3, 194, 36, 18), KUNING))
tulis('menu-penanda-ciut', 56, 48, isi_(kotak(3, 3, 44, 36, 18), KUNING))

# judul grup: keping papan jadwal kecil (lipatan tipis di tengah)
tulis('menu-grup', 48, 24, isi_(kotak(0, 0, 48, 24, 5), '#262834'), isi_('M0,5 C0,2 2,0 5,0 L43,0 C46,0 48,2 48,5 L48,11.5 L0,11.5 Z', '#2E3040'),
      persegi(0, 11.4, 8, 1.2, '#0B0C10'), persegi(40, 11.4, 8, 1.2, '#0B0C10'), persegi(0, 9, 2.6, 6, '#6B6F82'), persegi(45.4, 9, 2.6, 6, '#6B6F82'),
      sl='11 16 11 16')
# logo: pesawat jingga mungil
tulis('menu-logo', 26, 22, pesawat(13, 11, .4, -28, JINGGA, dy=None, tepi_=False))
for nama, isi in (('diam', None), ('sentuh', '#2A2C38'), ('tekan', KUNING)):
    warna = HITAM if nama == 'tekan' else PUTIH
    tulis('menu-ciutbtn-' + nama, 34, 36, *([isi_(lingkar(17, 18, 14), isi)] if isi else []),
          garis(lingkar(17, 18, 14), '#4A4D5E' if nama == 'diam' else warna if nama != 'tekan' else KUNING, 1.6),
          garis('M17,12.5 L11.5,18 L17,23.5 M23,12.5 L17.5,18 L23,23.5', warna, 2.2))
tulis('menu-ciutbtn-fokus', 34, 36, garis(lingkar(17, 18, 16), KUNING, 1.8))


def ikon(nama, *ds, titik=()):
    for suf, warna in (('terang', PUTIH), ('gelap', TINTA)):
        tulis(f'ikon-{nama}-{suf}', 22, 22, *[garis(d, warna, 2) for d in ds], *[isi_(lingkar(x, y, r), warna) for x, y, r in titik])


ikon('beranda', 'M3,10.5 L11,3.5 L19,10.5', 'M5.5,9.5 L5.5,18.5 L16.5,18.5 L16.5,9.5', 'M9.5,18 L9.5,13 L12.5,13 L12.5,18')
ikon('antrian', kotak(3.5, 4, 15, 5, 2), kotak(3.5, 12.6, 15, 5, 2))
ikon('pola', 'M7.5,3.5 L3,7 L5.5,10.4 L6.5,9.6 L6.5,18.5 L15.5,18.5 L15.5,9.6 L16.5,10.4 L19,7 L14.5,3.5 C13,6.5 9,6.5 7.5,3.5 Z')
ikon('mockup', kotak(3, 4, 16, 14, 3), 'M4,16 L9,10.5 L12.5,14 L14.5,12 L18.5,16', titik=((14.5, 8.2, 1.7),))
ikon('po', 'M5,9 C7,3.5 15,3.5 17.5,8', 'M17.8,3.8 L17.6,8.4 L13,8', 'M17,13 C15,18.5 7,18.5 4.5,14', 'M4.2,18.2 L4.4,13.6 L9,14')
ikon('vector', 'M5,15 C5,9 10,6 15,6', kotak(3, 15, 4, 4, 1), kotak(15, 4, 4, 4, 1), 'M15.5,11 L19,14.5 L13,19 L12,15 Z')
ikon('upscale', kotak(3.5, 11.5, 7, 7, 1.6), 'M12,3.5 L18.5,3.5 L18.5,10', 'M18,4 L11.5,10.5', 'M3.5,8 L3.5,3.5 L8,3.5', 'M18.5,14 L18.5,18.5 L14,18.5')
ikon('konversi', 'M4,8 L17,8 L13.5,4.5', 'M18,14 L5,14 L8.5,17.5')
ikon('toko', 'M3,8.5 L5,3.5 L17,3.5 L19,8.5 C17,11 15,11 13.6,8.8 C12,11 10,11 8.4,8.8 C7,11 5,11 3,8.5 Z', 'M4.5,10.5 L4.5,18.5 L17.5,18.5 L17.5,10.5', 'M9,18 L9,13.5 L13,13.5 L13,18')
ikon('tampilan', lingkar(11, 11, 4.2), 'M11,2.5 L11,4', 'M11,18 L11,19.5', 'M2.5,11 L4,11', 'M18,11 L19.5,11', 'M5,5 L6,6', 'M16,16 L17,17', 'M17,5 L16,6', 'M6,16 L5,17')
ikon('lapor', 'M5,4 L17,4 C18.5,4 19.5,5 19.5,6.5 L19.5,13 C19.5,14.5 18.5,15.5 17,15.5 L10,15.5 L6,19 L6,15.5 L5,15.5 C3.5,15.5 2.5,14.5 2.5,13 L2.5,6.5 C2.5,5 3.5,4 5,4 Z', 'M7,8.5 L15,8.5', 'M7,11.5 L12,11.5')
ikon('tentang', lingkar(11, 11, 8), 'M11,10.5 L11,15', titik=((11, 7, 1.3),))

# ====================================================================== panel: kartu rata + stempel paspor pudar
tulis('panel-muka', 48, 48, isi_(kotak(0, 0, 48, 48, 16), KARTU), sl='18 18 18 18')
tulis('panel-cap', 46, 46, garis(lingkar(23, 23, 20), '#C3C6D6', 2), garis(lingkar(23, 23, 15), '#C3C6D6', 1.2, 1, '3 3'),
      geser(pesawat(0, 0, .38, 0, '#C3C6D6', dy=None, tepi_=False), 23, 23, 1, -30))

# ====================================================================== kotakGambar: kamera polaroid
for nama, warna, tepi_, putus in (('diam', PUTIH, '#B4B8C9', '6 5'), ('sentuh', '#EAF6FE', LAUT, '6 5'),
                                  ('tekan', '#D8EEFD', LAUT_TUA, None), ('mati', '#E7E8EE', '#C9CBD6', '6 5')):
    # bingkai putus-putus diregangkan 9 irisan: sudutnya utuh, sisi lurus polos
    tulis('kotak-' + nama, 56, 56, isi_(kotak(1, 1, 54, 54, 14), warna),
          garis(kotak(1, 1, 54, 54, 14), tepi_, 2), sl='18 18 18 18')
_PINK_MATI = '#C9CBD6'
for nama, badan, lensa in (('', PINK, LAUT), ('-mati', _PINK_MATI, '#9A9DAC')):
    bd = kotak(8, 10, 64, 40, 11)
    tulis('kotak-kamera' + nama, 80, 80,
          bayang(bd, 3), bentuk(kotak(16, 4, 20, 10, 3), HITAM, 2.4), bentuk(bd, badan, 6, PUTIH), bentuk(bd, badan, 2.4),
          persegi(9.4, 17, 61.2, 5, PUTIH), bentuk(kotak(56, 13, 11, 8, 2.4), KUNING if not nama else ABU_MUDA, 2),
          bentuk(lingkar(40, 30, 14), PUTIH, 2.4), bentuk(lingkar(40, 30, 9.4), lensa, 2.4), isi_(lingkar(43, 27, 2.8), PUTIH),
          isi_(lingkar(18.5, 33, 2.4), TINTA), isi_(lingkar(61.5, 33, 2.4), TINTA),
          isi_(elips(17, 39.5, 3.4, 2.2), '#FFFFFF', .65), isi_(elips(63, 39.5, 3.4, 2.2), '#FFFFFF', .65),
          garis('M22,38.5 C23.5,41.5 27,41.5 28.5,38.5', TINTA, 2), persegi(24, 45.6, 32, 3.2, TINTA))


def foto(x, y, w, h, langit=LANGIT, laut=LAUT, sinar=KUNING):
    """cetakan polaroid bergambar pantai"""
    a, b, c, d = x + 4, y + 4, w - 8, h - 12
    return susun(bayang(kotak(x, y, w, h, 3), 2.5, 2.4), bentuk(kotak(x, y, w, h, 3), PUTIH, 2.2),
                 persegi(a, b, c, d, langit), isi_(lingkar(a + c * .76, b + d * .3, d * .15), sinar),
                 isi_(f'M{n(a)},{n(b + d * .62)} C{n(a + c * .25)},{n(b + d * .42)} {n(a + c * .45)},{n(b + d * .8)} {n(a + c * .66)},{n(b + d * .62)} '
                      f'C{n(a + c * .8)},{n(b + d * .52)} {n(a + c * .9)},{n(b + d * .56)} {n(a + c)},{n(b + d * .62)} L{n(a + c)},{n(b + d)} L{n(a)},{n(b + d)} Z', laut))


tulis('kotak-foto', 48, 44, foto(5, 2, 38, 37))
tulis('kotak-foto-mati', 48, 44, foto(5, 2, 38, 37, ABU_MUDA, ABU, PUTIH))
tulis('kotak-kecil', 52, 50, geser(foto(0, 0, 36, 39), 8, 5, 1, -6))
tulis('kotak-kecil-mati', 52, 50, geser(foto(0, 0, 36, 39, ABU_MUDA, ABU, PUTIH), 8, 5, 1, -6))
tulis('kotak-bingkai', 40, 40, isi_(kotak(1, 1, 38, 38, 8), PUTIH), garis(kotak(1, 1, 38, 38, 8), TINTA, 2), sl='12 14 14 12')
tulis('kotak-fokus', 56, 56, cincin_fokus(kotak(3, 3, 50, 50, 14)), sl='18 18 18 18')

# ====================================================================== jalur: label koper
_TAG = ('M14,1.5 L56,1.5 C60,1.5 62.5,4 62.5,8 L62.5,23 C62.5,27 60,29.5 56,29.5 L14,29.5 '
        'L2,19 C.8,18 .8,13 2,12 Z')
tulis('jalur', 64, 31, bentuk(_TAG, PUTIH, 2), persegi(19, 2.5, 4, 26, JINGGA), bentuk(lingkar(11, 15.5, 3.4), KARTU, 2),
      sl='10 14 10 26')

# ====================================================================== pemisah, lencana
tulis('pemisah', 12, 14, garis('M2,7 L8,7', '#C3C6D6', 2))
_CAP = kotak(1.5, 1.5, 31, 25, 8)
tulis('lencana', 34, 28, isi_(_CAP, PUTIH), garis(_CAP, JINGGA, 2.2), garis(kotak(4.6, 4.6, 24.8, 18.8, 5), JINGGA, 1),
      sl='10 14 10 12')

# ====================================================================== pesan: halaman paspor berstempel
for nama, warna, punggung in (('biasa', PUTIH, HIJAU), ('masalah', '#FFF1EE', MERAH)):
    k = kotak(1, 1, 46, 45, 10)
    tulis('pesan-' + nama, 48, 48, isi_(kotak(2, 3, 44, 44, 10), TINTA, .07), bentuk(k, warna, 2),
          isi_('M2,11 C2,6 6,2 11,2 L11,45 C6,45 2,41 2,36 Z', punggung), sl='14 16 16 16')
tulis('pesan-pita', 18, 24, bentuk('M2,2 L16,2 L16,22 L9,16.5 L2,22 Z', JINGGA, 2))
tulis('pesan-cap', 44, 44, bentuk(lingkar(22, 22, 19.5), '#E3F7EC', 2.4, '#1D8A50'), garis(lingkar(22, 22, 14.6), '#1D8A50', 1.4, 1, '3.5 3'),
      centang_garis(13, 13, 18, '#146B3D', 3.6))
tulis('pesan-lepas', 44, 44, bentuk(lingkar(22, 22, 19.5), '#FFE1DC', 2.4, MERAH), garis(lingkar(22, 22, 14.6), MERAH, 1.4, 1, '3.5 3'),
      garis('M16,16 L28,28 M28,16 L16,28', '#B02A1C', 3.6))

# ====================================================================== progres: berselancar, laut terisi dari kiri
LANGIT_P = kotak(1, 1, 46, 46, 16)
tulis('progres-langit', 48, 48, isi_(LANGIT_P, LANGIT), sl='18 18 18 18')
tulis('progres-bingkai', 48, 48, garis(LANGIT_P, TINTA, 2), sl='18 18 18 18')
tulis('progres-langit-mati', 48, 48, isi_(LANGIT_P, '#E4E5EC'), sl='18 18 18 18')


def badan_air(nama, atas, bawah):
    """badan laut: dua lapis warna, sudut bawah membulat mengikuti kartu"""
    tulis(nama, 48, 52,
          isi_('M0,0 L48,0 L48,38 C48,46 42,52 34,52 L14,52 C6,52 0,46 0,38 Z', atas),
          isi_('M0,27 L48,27 L48,38 C48,46 42,52 34,52 L14,52 C6,52 0,46 0,38 Z', bawah),
          garis('M47,0 L47,38 C47,45 41,51 34,51', TINTA, 2), sl='2 16 26 16')


def puncak(nama, warna, garis_=TINTA):
    d = 'M-8,9 C-4,13 2,13 8,9 C13,4 19,4 24,9 C30,13 36,13 40,9'
    tulis(nama, 32, 16, isi_(d + ' L40,16 L-8,16 Z', warna), garis(d, garis_, 2))


badan_air('progres-air', LAUT, LAUT_TUA)
badan_air('progres-air-mati', '#B9BCCA', '#A4A7B7')
puncak('progres-puncak', LAUT)
puncak('progres-puncak-mati', '#B9BCCA', '#7C7F8E')
_busa = 'M0,6 C6,2 10,2 16,6 C22,10 26,10 32,6'
tulis('progres-arus', 32, 12, garis(_busa, PUTIH, 2.2))
tulis('progres-jejak', 32, 12, garis('M3,6 C8,3 12,3 16,6 M22,8 L27,7', PUTIH, 2.2))
tulis('progres-label', 74, 32, isi_(kotak(1, 2, 72, 29, 8), TINTA, .12), isi_(kotak(1, 0, 72, 30, 8), HITAM),
      isi_('M1,8 C1,3 4,0 9,0 L65,0 C70,0 73,3 73,8 L73,15 L1,15 Z', '#262834'), persegi(1, 14.5, 72, 1.2, '#000000'),
      persegi(1, 11, 3.4, 8, '#8B8FA3'), persegi(69.6, 11, 3.4, 8, '#8B8FA3'))
_awan = ('M10,22 C3,22 2,13 9,12 C9,4 21,2 24,9 C28,5 36,7 35,13 C43,13 43,22 36,22 Z')
tulis('progres-awan', 46, 26, isi_(_awan, PUTIH))


def matahari(cx, cy, r, sinar=True):
    b = []
    if sinar:
        import math
        for i in range(10):
            a = i / 10 * 2 * math.pi
            x1, y1 = cx + math.cos(a) * r * 1.32, cy + math.sin(a) * r * 1.32
            x2, y2 = cx + math.cos(a) * r * 1.62, cy + math.sin(a) * r * 1.62
            d = f'M{n(x1)},{n(y1)} L{n(x2)},{n(y2)}'
            b += [garis(d, '#F79A1F', max(2.4, r * .2))]
    b += [bentuk(lingkar(cx, cy, r), KUNING, 2), garis(f'M{n(cx - r * .55)},{n(cy)} C{n(cx - r * .55)},{n(cy - r * .35)} {n(cx - r * .35)},{n(cy - r * .55)} {n(cx)},{n(cy - r * .55)}', PUTIH, max(1.4, r * .14))]
    return susun(*b)


tulis('progres-matahari', 34, 34, matahari(17, 17, 8.6))
# bendera pantai di ujung: tiang + kain jingga bergaris
_kain = 'M7,6 C16,3 24,6 29,10 C24,14 16,19 7,18 Z'
tulis('progres-bendera', 32, 100, garis('M7,6 L7,97', PUTIH, 6), garis('M7,6 L7,97', TINTA, 2.6), bentuk(_kain, JINGGA, 2.4),
      garis('M13,7.4 L13,16.6', PUTIH, 3), bentuk(lingkar(7, 5, 3), KUNING, 2))
# peselancar: papan di y 76, pinguin berdiri di atasnya
tulis('progres-surf', 84, 92, papan_selancar(42, 77, 72, putar=-4), pinguin(42, 75, .54, 'selancar', pid='ps', putar=-5))
tulis('progres-hore', 84, 92, papan_selancar(42, 77, 72, putar=-4), pinguin(42, 75, .54, 'angkat', pid='ph'))
tulis('progres-diam', 84, 92, papan_selancar(42, 77, 72, ABU), pinguin(42, 75, .54, 'berdiri', mata='tutup', pid='pd'))
tulis('progres-buih', 34, 24, *[bentuk(lingkar(x, y, r), PUTIH, 1.8, LAUT_TUA) for x, y, r in ((25, 17, 6), (15, 14, 4.4), (7, 18, 3.4), (20, 6, 2.6))])
tulis('progres-cap', 40, 40, geser(susun(bentuk(lingkar(20, 20, 17), '#E3F7EC', 2.4, '#1D8A50'), centang_garis(11, 11, 18, '#146B3D', 3.6)), 0, 0))

# ====================================================================== latar: jendela langit 290 x 80
JW, JH = 290, 80
tulis('latar-putih', 16, 16, persegi(0, 0, 16, 16, PUTIH))
_j = kotak(8, 8, JW, JH, 18)
tulis('latar-bayang', JW + 16, JH + 16, bayang(_j, 3, 4))
# bingkai: sudut putih menutup laut di luar lengkung, lalu garis tinta
_r, _k = 18, 18 * .4477
_sudut = (f'M8,8 L26,8 C{n(8 + _k)},8 8,{n(8 + _k)} 8,26 Z',
          f'M298,8 L280,8 C{n(298 - _k)},8 298,{n(8 + _k)} 298,26 Z',
          f'M8,88 L26,88 C{n(8 + _k)},88 8,{n(88 - _k)} 8,70 Z',
          f'M298,88 L280,88 C{n(298 - _k)},88 298,{n(88 - _k)} 298,70 Z')
tulis('latar-bingkai', JW + 16, JH + 16, *[isi_(d, PUTIH) for d in _sudut], garis(_j, TINTA, 2.6))


def awan(x, y, s=1.0, warna=PUTIH):
    return geser(isi_(_awan, warna), x, y, s)


def langit(nama, warna, *isi):
    tulis('latar-langit-' + nama, JW, JH, isi_(kotak(0, 0, JW, JH, 18), warna), *isi)


langit('santai', LANGIT, awan(20, 8, .9), awan(232, 14, 1.1), awan(112, 0, .6))
langit('kerja', '#86CBF7', *[garis(f'M{x},{y} L{x + w},{y}', PUTIH, 2.6) for x, y, w in ((14, 16, 44), (30, 27, 26), (108, 11, 30), (232, 20, 40), (250, 31, 22))])
langit('selesai', '#FFE29A', awan(236, 20, .9), *[geser(isi_(kotak(-3, -1.6, 6, 3.2, 1), w), x, y, 1, a) for x, y, w, a in
                                                   ((100, 14, JINGGA, 30), (124, 30, PINK, -40), (262, 14, LAUT, 55), (246, 44, JINGGA, -20), (86, 36, HIJAU, 15), (150, 10, PINK, 70))])
langit('masalah', '#C9D0DF', awan(12, 2, 1.35, '#8E97AE'), awan(96, -6, 1.1, '#A3ABC0'), awan(214, 0, 1.5, '#8E97AE'))


def bintang(x, y, r):
    q = r * .28
    return isi_(f'M{n(x)},{n(y - r)} C{n(x + q)},{n(y - q)} {n(x + q)},{n(y - q)} {n(x + r)},{n(y)} C{n(x + q)},{n(y + q)} {n(x + q)},{n(y + q)} {n(x)},{n(y + r)} '
                f'C{n(x - q)},{n(y + q)} {n(x - q)},{n(y + q)} {n(x - r)},{n(y)} C{n(x - q)},{n(y - q)} {n(x - q)},{n(y - q)} {n(x)},{n(y - r)} Z', '#FFF3C4')


langit('sepi', '#232B52', *[bintang(x, y, r) for x, y, r in ((84, 14, 4), (112, 32, 3), (146, 10, 3.4), (250, 34, 3.4), (272, 14, 4), (22, 40, 2.8), (228, 8, 2.6))],
       bentuk(lingkar(46, 24, 13), '#FFE9A8', 0), isi_(lingkar(52, 20, 11), '#232B52'))

tulis('latar-matahari-kecil', 40, 40, matahari(20, 20, 10))
tulis('latar-matahari-besar', 76, 76, matahari(38, 38, 21),
      isi_(lingkar(31, 37, 2.4), TINTA), isi_(lingkar(45, 37, 2.4), TINTA), garis('M32,44 C35,49 41,49 44,44', TINTA, 2.4))


def ombak(dasar, tinggi, panjang, fase=0.0, w=330, h=76):
    """garis puncak ombak; dasar = y rata-rata, tinggi = amplitudo"""
    d = f'M{n(-panjang + fase)},{n(dasar)}'
    x = -panjang + fase
    while x < w + 4:
        d += (f' C{n(x + panjang * .2)},{n(dasar - tinggi)} {n(x + panjang * .38)},{n(dasar - tinggi)} {n(x + panjang * .5)},{n(dasar)}'
              f' C{n(x + panjang * .66)},{n(dasar + tinggi * .7)} {n(x + panjang * .84)},{n(dasar + tinggi * .7)} {n(x + panjang)},{n(dasar)}')
        x += panjang
    return d, d + f' L{n(x)},{h + 4} L{n(-panjang + fase)},{h + 4} Z'


for nama, blk, dpn, muda, tua, tinggi_b, tinggi_d, pj in (
        ('santai', 46, 60, LAUT, LAUT_TUA, 4, 4.4, 76), ('kerja', 38, 58, LAUT, LAUT_TUA, 14, 11, 104),
        ('masalah', 45, 60, '#6F93BC', '#46699A', 8, 6, 62), ('sepi', 50, 64, '#2E4A86', '#1B2F62', 2.4, 2.4, 92)):
    gb, pb = ombak(blk, tinggi_b, pj)
    gd, pd = ombak(dpn, tinggi_d, pj, pj * .45)
    buih = []
    if nama == 'kerja':
        buih = [isi_(lingkar(x, y, r), PUTIH) for x, y, r in ((44, 27, 2.6), (54, 23, 1.8), (150, 25, 2.8), (160, 29, 1.8), (252, 26, 2.4))]
    tulis('latar-ombak-' + nama + '-blk', 330, 76, isi_(pb, muda), garis(gb, PUTIH, 2.6), *buih)
    tulis('latar-ombak-' + nama + '-dpn', 330, 76, isi_(pd, tua), garis(gd, PUTIH, 2.6))

# peselancar di jendela: papan di y 78
tulis('latar-surf', 104, 96, papan_selancar(52, 79, 76, putar=-5), pinguin(52, 77, .48, 'selancar', pid='ls', putar=-6))
tulis('latar-gesit', 104, 96, papan_selancar(52, 77, 80, putar=-15), pinguin(54, 74, .48, 'selancar', pid='lg', putar=-18))
tulis('latar-hore', 104, 96, papan_selancar(52, 79, 76, KUNING, -4), pinguin(52, 77, .5, 'angkat', pid='lh'))
tulis('latar-payung', 104, 96, papan_selancar(52, 79, 76), pinguin(44, 77, .41, 'payung', pid='lp'))
# pelampung: ban bergaris, pinguin tidur di dalamnya (bagian depan menutup kaki)
_ban_blk = elips(52, 74, 36, 12)
_ban_dpn = 'M16,74 C16,93 88,93 88,74 C88,81 72,84 52,84 C32,84 16,81 16,74 Z'
tulis('latar-tidur', 104, 96, bentuk(_ban_blk, JINGGA, 2.6), isi_(elips(52, 73, 24, 6.4), '#8E2F12'),
      geser(pinguin(0, 0, .46, 'tidur', pid='lt', dy=None), 50, 80, 1, -9),
      bentuk(_ban_dpn, JINGGA, 2.6), isi_('M32,82.4 L44,83.8 L44,88.6 L33,87 Z', PUTIH), isi_('M62,83.6 L74,82 L73,86.8 L62,88.4 Z', PUTIH),
      garis(_ban_dpn, TINTA, 2.4))
tulis('latar-hujan', 286, 76, *[garis(f'M{x},{y} L{x - 4},{y + 11}', '#FFFFFF', 2.2) for i, x in enumerate(range(18, 290, 27))
                                  for y in ((8 + i * 13 % 22), (44 + i * 7 % 18))])
tulis('latar-z', 34, 30, *[susun(garis(d, TINTA, w + 2.4), garis(d, PUTIH, w)) for d, w in
                            (('M4,17 L12,17 L4,26 L12,26', 2.4), ('M19,4 L30,4 L19,15 L30,15', 2.8))])
tulis('latar-pesawat', 56, 52, pesawat(28, 26, .82, -8, JINGGA))
tulis('latar-jejak', 100, 46, garis('M3,39 C24,42 40,36 52,24 C62,13 80,10 97,13', '#9CA0B4', 2.2, 1, '5 6'))

print('aset b-* selesai')

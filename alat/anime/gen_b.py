"""Aset ruang tema Anime (awalan b-): menu kulit hitam, panel, kotak gambar, pesan, progres bola voli, latar pantai bawaan.
    py -3.12 alat/anime/gen_b.py"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from umum import *
from umum import n

HIJAU, UNGU, JINGGA, KUNING, KORAL, LIMAU = TOSKA, LANGIT, EMAS, EMAS, ROSA, PASIR
PINK, PINK_PEKAT = ROSA, MERAH


def tulis(nama, w, h, isi_, slice_=None):
    simpan('b-' + nama, w, h, isi_, slice_=slice_)


ISI = dict(putih=0, garis=2.2, turun=2.0)
IK = dict(putih=0, garis=1.5, turun=.6)
MINI = dict(putih=0, garis=1.6, turun=1.2)


def alas(bagian, u):
    """bayangan + tepi putih untuk gabungan semua bagian"""
    ds = [d for d, _ in bagian]
    return bayang(ds, **u) + "".join(jalur(d, TINTA, TINTA, u["garis"] * 2) for d in ds)


def muka_(bagian, u):
    """isi + garis tinta, satu per satu (garis antarbagian tetap ada)"""
    return ''.join(tinta_isi(d, w, garis=u['garis']) for d, w in bagian)


def potong(bagian, u):
    return alas(bagian, u) + muka_(bagian, u)


def tali(d, warna, tebal, u):
    """garis tebal berwarna yang juga stiker (kait, gagang)"""
    g, p, t = u['garis'], u['putih'], u['turun']
    luar = tebal + 2 * g
    return garis(d, TINTA, luar + 1)


def tali_isi(d, warna, tebal, u):
    return garis(d, TINTA, tebal + 2 * u['garis']) + garis(d, warna, tebal)


def titik(cx, cy, r, warna, op=1.0):
    return isi(lingkar(cx, cy, r), warna, op)


# ====================================================================== PROGRES: smes bola voli
s = isi(kotak(1, 6, 58, 38, 9), TINTA, .16) + jalur(kotak(1.5, 3, 57, 37, 9), PASIR, TINTA, 2.2) + isi(kotak(3, 5, 54, 5, 2.5), '#FFF4E0')
tulis('progres-pita', 60, 50, s, slice_='20 22 22 22')
tulis('progres-garis', 40, 12, isi('M0,2 L40,2 L40,7 L0,7 Z', BIRU) + isi('M0,2 L40,2 L40,3.6 L0,3.6 Z', LANGIT)
      + ''.join(isi(elips(x, 10, 1.6, .8), '#CDB38C') for x in (9, 27)))
JEJAK = ((36, 9, ROSA), (45, 11, LANGIT), (56, 9, BIRU), (65, 7, EMAS))
tulis('jejak-badan', 24, 100, ''.join(isi(kotak(0, y, 24, h), w) for y, h, w in JEJAK) + ''.join(garis(f'M-4,{y} L28,{y}', TINTA, 2, ujung='butt') for y in (36, 72))
      + ''.join(garis(f'M-4,{y} L28,{y}', TINTA, 1, .55, ujung='butt') for y in (45, 56, 65)))
e = ''
for (y, h, w), x in zip(JEJAK, (10, 22, 4, 16)):
    e += isi(f'M44,{y} L{x + 9},{y} L{x},{y + h / 2} L{x + 9},{y + h} L44,{y + h} Z', w) + garis(f'M44,{y} L{x + 9},{y} L{x},{y + h / 2} L{x + 9},{y + h} L44,{y + h}', TINTA, 1.8)
tulis('jejak-ekor', 62, 100, e + isi(kotak(50, 30, 12, 50), PUTIH, .01) + percik(12, 24, 7, EMAS, TINTA, 1.2))
tulis('bola', 86, 100, bola(38, 54, 27, 2.6) )
tulis('bola-senang', 86, 100, ''.join(garis(f'M{38 + 32 * c},{54 + 32 * q} L{38 + 41 * c},{54 + 41 * q}', EMAS, 4) + '' for c, q in ((.1, -1), (.75, -.66), (1, 0), (.75, .66)))
      + bola(38, 54, 27, 2.6) + percik(68, 22, 11, PUTIH, TINTA, 1.6) + percik(76, 78, 7, EMAS, TINTA, 1.4))
s = isi(kotak(6, 7, 84, 30, 8), TINTA, .16) + jalur(kotak(6, 4, 84, 30, 8), KULIT, TINTA, 2.2) + isi(kotak(10, 6.4, 76, 4, 2), KULIT_T) + isi(kotak(9, 29.6, 78, 3, 1.5), MERAH)
tulis('progres-papan', 96, 40, s + paku(14, 19, 2.8) + paku(82, 19, 2.8))
tulis('progres-bintang', 48, 48, percik(24, 24, 20, EMAS, TINTA, 2.2) + percik(24, 24, 10, PUTIH))


# ====================================================================== IKON MENU (30x30, isi 5..25)
def ikon(nama, isi_):
    tulis('ikon-' + nama, 30, 30, isi_)


def senyum(cx, cy, s=.55):
    return ''


# rumah
rmh = [(kotak(8, 13, 14, 11, 2), KUNING), ('M5,15 L15,6 L25,15 L22,16 L8,16 Z', KORAL)]
ikon('beranda', potong(rmh, IK) + tinta_isi(kotak(13, 18, 4.4, 6, 1.6), MERAH, garis=1.1))
# antrean kertas
ktr = [(kotak(10, 5, 14, 16, 2.5), BIRU), (kotak(6, 9, 14, 16, 2.5), PUTIH)]
ikon('antrian', potong(ktr, IK) + ''.join(garis(f'M9,{y} L17,{y}', TINTA, 1.4) for y in (13.5, 17)) + garis('M9,20.5 L14,20.5', PINK_PEKAT, 1.6))
# kaos pola
KAOS = 'M11,6 C12,9 18,9 19,6 L26,10 L23,15 L21,14 L21,24 L9,24 L9,14 L7,15 L4,10 Z'
ikon('pola', potong([(KAOS, HIJAU)], IK) + garis('M11.5,13 L18.5,13 L18.5,21.5 L11.5,21.5 L11.5,13', TINTA, 1.1, putus='2 1.8', ujung='butt'))
# gantungan baju
kait = 'M15,13 L15,11 C19,10 19,5 15,5 C13,5 12,6 12,8'
gtg = 'M15,11.5 L25,19 C27,21 26,23 24,23 L6,23 C4,23 3,21 5,19 Z'
ikon('mockup', tali(kait, TINTA, 1.4, dict(putih=1.8, garis=0, turun=1)) + alas([(gtg, JINGGA)], IK)
     + garis(kait, TINTA, 2) + muka_([(gtg, JINGGA)], IK) + tinta_isi('M15,15.5 L21,20 L9,20 Z', PUTIH, garis=1.2))
# kalender PO
kal = [(kotak(5, 7, 20, 18, 3.5), PUTIH)]
ikon('po', potong(kal, IK) + tinta_isi('M5,13 L5,10.5 C5,8.6 6.6,7 8.5,7 L21.5,7 C23.4,7 25,8.6 25,10.5 L25,13 Z', KORAL, garis=1.4)
     + ''.join(tinta_isi(kotak(x, 4.5, 2.6, 5, 1.3), PUTIH, garis=1.2) for x in (9, 18.4))
     + ''.join(titik(x, y, 1.4, TINTA) for x in (10, 15, 20) for y in (16.8, 21) if (x, y) != (20, 21))
     + titik(20, 21, 2, PINK_PEKAT))
# pena vector
nib = 'M6,24 L9,13 L17,8 L22,13 L17,21 Z'
tutup_ = 'M17,8 L20,5 L25,10 L22,13 Z'
ikon('vector', potong([(nib, UNGU), (tutup_, KUNING)], IK) + garis('M7,23 L13.5,16.5', TINTA, 1.4) + tinta_isi(lingkar(14.5, 15.5, 2), PUTIH, garis=1.3))
# kaca pembesar
gagang = 'M17,17 L23,23'
ikon('upscale', tali(gagang, TINTA, 3.4, IK) + alas([(lingkar(13, 13, 8), BIRU)], IK) + tali_isi(gagang, JINGGA, 3, IK)
     + tinta_isi(lingkar(13, 13, 8), BIRU, garis=1.7) + garis('M13,9.5 L13,16.5 M9.5,13 L16.5,13', TINTA, 1.8))
# map (konversi & nama)
mp = [('M5,9 C5,7.5 6,7 7,7 L12,7 L15,10 L23,10 C24.5,10 25,11 25,12 L25,22 C25,23.5 24,24 23,24 L7,24 C5.8,24 5,23.2 5,22 Z', JINGGA),
      (kotak(5, 13, 20, 11, 2.5), KUNING)]
ikon('konversi', potong(mp, IK) + senyum(15, 17.5, .6))
# toko
tk = [(kotak(7, 12, 16, 12.5, 2), HIJAU), ('M7,6 L23,6 L26,12 C26,16 20.5,16 20.5,12.5 C20.5,16 15,16 15,12.5 C15,16 9.5,16 9.5,12.5 C9.5,16 4,16 4,12 Z', PINK)]
ikon('toko', potong(tk, IK) + isi('M11.5,7 L13,7 L12,12 L9.8,12 Z', PUTIH) + isi('M17,7 L18.5,7 L20.2,12 L18,12 Z', PUTIH)
     + tinta_isi(kotak(12.5, 18, 5, 6.5, 1.4), PUTIH, garis=1.2))
# palet
pal = 'M15,5 C21,5 26,9 26,14 C26,19 22,18 20,19 C17,20.5 21,25 15,25 C9,25 4,21 4,15 C4,9 9,5 15,5 Z'
ikon('tampilan', potong([(pal, UNGU)], IK) + ''.join(tinta_isi(lingkar(x, y, 2.2), w, garis=1)
     for x, y, w in ((10, 11.5, KUNING), (16.5, 9.5, KORAL), (21, 13, BIRU), (9.5, 18.5, LIMAU))))
# surat
amp = [(kotak(4, 8, 22, 16, 3), PUTIH)]
hati = 'M15,19 C9,15.5 10.5,11 15,13.5 C19.5,11 21,15.5 15,19 Z'
ikon('lapor', potong(amp, IK) + garis('M5,10 L15,16 L25,10', TINTA, 1.4) + tinta_isi(hati, KORAL, garis=1.2))
# awan update
AWAN_K = 'M8,23 C3,23 3,15 8,15 C7,8 17,6 19,12 C27,10 29,23 22,23 Z'
ikon('tentang', potong([(AWAN_K, BIRU)], IK) + garis('M15,20.5 L15,13.5 M11.8,16.5 L15,13.2 L18.2,16.5', TINTA, 2.1))


# ====================================================================== MENU KIRI: jaket kulit
s = jalur(kotak(1.5, 1.5, 57, 57, 14), MERAH, TINTA, 2.4) + isi(kotak(2.7, 2.7, 51, 54.6, 12.6), KULIT) + isi(kotak(14, 5, 32, 2, 1), KULIT_T)
s += paku(12, 12, 2.4)
tulis('menu-papan', 60, 60, s, slice_='22 22 24 22')
for nama, w, h, x, y, r, warna in (('penanda', 206, 48, 3, 3, 9, ROSA), ('penanda-ciut', 56, 48, 3, 3, 9, ROSA),
                                   ('sentuh', 206, 48, 3, 3, 9, '#3D4054'), ('tekan', 206, 48, 3, 4.5, 9, KULIT_G),
                                   ('ciutsentuh', 56, 48, 3, 3, 9, '#3D4054'), ('ciuttekan', 56, 48, 3, 4.5, 9, KULIT_G)):
    lebar = 194 if w == 206 else 44
    d = kotak(x, y, lebar, 36, r)
    if 'penanda' in nama:
        s = jalur(d, MERAH, TINTA, 2) + isi(kotak(x + 1, y + 1, lebar - 2, 30.5, r - 1), ROSA) + isi(kotak(x + 5, y + 3, lebar - 10, 4, 2), '#FCC0D0')
        if w == 206:
            s += bola(181, 20, 10, 1.5)
    else:
        s = isi(d, warna)
    tulis('menu-' + nama, w, h, s)
for nama, w, lebar in (('fokus', 206, 194), ('ciutfokus', 56, 44)):
    tulis('menu-' + nama, w, 48, garis(kotak(2, 2, lebar + 2, 38, 10), LANGIT, 2.6))
s = jalur(kotak(1, 2, 58, 20, 5), MERAH, TINTA, 1.6) + isi(kotak(6, 4, 48, 2.6, 1.3), '#D2486B')
tulis('menu-grup', 60, 25, s, slice_='10 16 10 16')
chev = 'M20,12 L14,17 L20,22'
for nama, warna, dy in (('diam', KULIT_T, 0), ('sentuh', MERAH, -1), ('tekan', KULIT_G, 1)):
    d = kotak(6, 6 + dy, 22, 22, 6)
    tulis('menu-ciutbtn-' + nama, 34, 36, garis(d, TINTA, 4.4) + jalur(d, warna, EMAS, 2) + f'<g transform="translate(0,{dy})">{garis(chev, PUTIH, 2.5)}</g>')
tulis('menu-ciutbtn-fokus', 34, 36, garis(kotak(2.5, 2.5, 29, 29, 8), LANGIT, 2.4))
# sapuan merah di belakang nama, dikalungi rantai emas
s = jalur('M9,12 L84,6 L90,12 L82,41 L14,46 L4,38 Z', MERAH, TINTA, 2.2) + isi('M12,14.5 L80,9 L79,13 L11,18.5 Z', '#D2486B')
for i in range(8):
    x = 12 + i * 10
    s += garis(elips(x, 47.5 - i * .7 + (2.6 if 1 < i < 6 else 0), 3.6, 2.3), TINTA, 3) + garis(elips(x, 47.5 - i * .7 + (2.6 if 1 < i < 6 else 0), 3.6, 2.3), EMAS, 1.5)
tulis('menu-logo', 94, 56, s + percik(86, 9, 7, PUTIH, TINTA, 1.2))


# ====================================================================== PANEL: kertas bertepi kulit, lapisan merah di bawah
s = jalur(kotak(1.3, 1.3, 57.4, 57.4, 10), MERAH, TINTA, 2.4) + isi(kotak(2.5, 2.5, 55, 52.2, 8.6), KERTAS)
simpan('a-panel-muka-0', 60, 60, s, slice_='20 20 20 20')
# liontin rantai
s = ''.join(garis(d, w, t) for w, t in ((TINTA, 4), (EMAS, 2)) for d in ('M4,3 C6,11 11,15 17,16', 'M30,3 C28,11 23,15 17,16'))
s += jalur('M17,15 L23,21 L17,32 L11,21 Z', MERAH, TINTA, 1.8) + isi('M17,17 L20.6,21 L17,21 Z', ROSA) + isi('M13,21 L17,21 L17,29 Z', '#D2486B')
tulis('panel-stiker', 34, 36, s)


# ====================================================================== KOTAK GAMBAR
def bidang(warna, tepi):
    """kotak rata + busur di keempat sudut; garis putus sisi-sisinya ubin terpisah supaya tidak melar"""
    s = isi(kotak(1, 1, 58, 58, 9), warna)
    for d in ('M6,17 C6,11 11,6 17,6', 'M43,6 C49,6 54,11 54,17', 'M54,43 C54,49 49,54 43,54', 'M17,54 C11,54 6,49 6,43'):
        s += garis(d, tepi, 2)
    return s


for nama, warna, tepi in (('diam', KERTAS, '#8C8A9C'), ('sentuh', ROSA_M, PINK_PEKAT), ('tekan', '#FBC3D2', PINK_PEKAT),
                          ('mati', '#EDEDF2', '#C4C3D0')):
    tulis('kotak-' + nama, 60, 60, bidang(warna, tepi), slice_='20 20 20 20')
for nama, tepi in (('abu', '#8C8A9C'), ('pink', PINK_PEKAT), ('mati', '#C4C3D0')):
    tulis('kotak-garis-x-' + nama, 11, 2, isi(kotak(2, 0, 7, 2, 1), tepi))
    tulis('kotak-garis-y-' + nama, 2, 11, isi(kotak(0, 2, 2, 7, 1), tepi))
# garis putus-putus tidak boleh melar: tepinya titik-titik per sisi di slice; bingkai isi = kartu putih
tulis('kotak-bingkai', 60, 60, isi(kotak(1, 3, 58, 57, 14), TINTA, .10) + jalur(kotak(2, 2, 56, 55, 8), PUTIH, TINTA, 1.6), slice_='18 18 20 18')
tulis('kotak-fokus', 60, 60, garis(kotak(2, 2, 56, 56, 10), BIRU, 2.6), slice_='20 20 20 20')

kaos = 'M26,13 C29,20 43,20 46,13 L63,22 L56,36 L50,33 L50,60 C50,62 49,63 47,63 L25,63 C23,63 22,62 22,60 L22,33 L16,36 L9,22 Z'
for nama, m in (('kaos', False), ('kaos-mati', True)):
    t = ABU_GARIS if m else TINTA
    s = (bayang(kaos, 1, 2.2, 2, 1.4) if not m else '') + jalur(kaos, ABU if m else KULIT, t, 2.4)
    s += isi('M27,15.4 C30,22 42,22 45,15.4 L46.6,16 C44,25 28,25 25.4,16 Z', '#C6C4D0' if m else MERAH) + bola(36, 41, 11, 1.6, mati=m)
    tulis('kotak-' + nama, 72, 72, s + ('' if m else percik(58, 13, 7, EMAS, TINTA, 1.3)))


# ====================================================================== JALUR, PEMISAH, LENCANA, PESAN
tulis('jalur', 60, 31, jalur(kotak(1.2, 1.2, 57.6, 27.6, 7), MERAH, TINTA, 2) + isi(kotak(2.2, 2.2, 55.6, 23.6, 6), KULIT), slice_='14 16 15 16')
tulis('pemisah', 14, 14, garis(elips(7, 7, 4.6, 2.6), TINTA, 3) + garis(elips(7, 7, 4.6, 2.6), EMAS, 1.4))
tulis('lencana', 60, 28, jalur(kotak(3, 3, 54, 20, 6), EMAS, TINTA, 1.7) + isi(kotak(8, 4.6, 44, 3, 1.5), '#F8D891'), slice_='13 16 13 16')
for nama, dasar, bawah in (('biasa', '#DDF1F0', TOSKA), ('masalah', '#FFDADF', MERAH)):
    tulis('pesan-' + nama, 60, 60, jalur(kotak(1.2, 1.2, 57.6, 57.6, 9), bawah, TINTA, 2) + isi(kotak(2.2, 2.2, 55.6, 53, 7.8), dasar), slice_='20 20 20 20')
tulis('pesan-bintang', 48, 48, bola(22, 25, 15, 2) + percik(38, 11, 8, EMAS, TINTA, 1.4))
# bola kempis
s = jalur('M8,33 C5,24 12,14 24,14 C36,14 45,24 42,33 C40,39 10,39 8,33 Z', LANGIT, TINTA, 2.2) + isi('M20,15 C14,22 14,31 18,36 L27,37 C22,30 23,21 28,14.6 Z', PUTIH)
s += isi('M34,18 C40,22 43,28 41,33 L33,35 C35,29 35,23 34,18 Z', EMAS) + garis('M17,27 L23,24 M19,30 L26,30', TINTA, 1.8)
tulis('pesan-awan', 50, 46, s + ''.join(garis(d, TINTA, 2) for d in ('M37,11 L41,6', 'M30,9 L31,3')))


# ====================================================================== LATAR BAWAAN: pantai siang (dipakai sebelum ada gambar pilihan)
tulis('latar-polos', 24, 24, isi(kotak(-1, -1, 26, 26), '#2A62B2'))
A = lambda x, y, k: f'M{n(x)},{n(y)} C{n(x - 26 * k)},{n(y)} {n(x - 26 * k)},{n(y - 24 * k)} {n(x - 4 * k)},{n(y - 24 * k)} C{n(x + 4 * k)},{n(y - 58 * k)} {n(x + 52 * k)},{n(y - 58 * k)} {n(x + 60 * k)},{n(y - 30 * k)} C{n(x + 92 * k)},{n(y - 38 * k)} {n(x + 100 * k)},{n(y)} {n(x + 74 * k)},{n(y)} Z'
W, H = 1200, 300
s = isi(f'M0,60 L{W},60 L{W},130 L0,130 Z', '#3A78C8') + isi(f'M0,112 L{W},112 L{W},170 L0,170 Z', '#5597DD')
for x, y, k in ((110, 150, 1.5), (330, 156, .9), (690, 150, 1.2), (900, 152, 1.9), (1080, 156, .8)):
    s += isi(A(x, y, k), '#F4FAFF') + isi(A(x + 8 * k, y + 3, k * .72), '#CFE4F8')
s += isi(f'M0,150 L{W},150 L{W},232 L0,232 Z', '#1D8FB4') + isi(f'M0,176 L{W},176 L{W},232 L0,232 Z', TOSKA)
for i in range(24):
    x = (i * 137) % 1120
    s += garis(f'M{x},{160 + i * 23 % 44} L{x + 30 + i % 4 * 12},{160 + i * 23 % 44}', '#D9FAF6', 2, .7)
ombak = f'M0,214 C100,196 200,226 300,212 C400,198 500,226 600,212 C700,198 800,226 900,212 C1000,198 1100,226 {W},214 L{W},{H} L0,{H} Z'
s += jalur(ombak, '#FFFFFF', '#FFFFFF', 5) + f'<g transform="translate(0,7)">{isi(ombak, PASIR)}</g>' + isi(f'M0,262 C200,250 400,272 600,260 C800,250 1000,272 {W},262 L{W},{H} L0,{H} Z', '#E3CBA4')
for i in range(40):
    x, y = (i * 211) % 1190 + 4, 236 + (i * 37) % 58
    s += isi(elips(x, y, 2.4, 1.2), '#C9AB7C', .8)
tulis('latar-pantai', W, H, s)
j = garis('M4,8 L4,120 M396,8 L396,120', TINTA, 6) + garis('M4,8 L4,120 M396,8 L396,120', KULIT_T, 3)
j += ''.join(garis(f'M{x},24 L{x},78', TINTA, 1.4, .75) for x in range(18, 396, 14)) + ''.join(garis(f'M4,{y} L396,{y}', TINTA, 1.4, .75) for y in (36, 48, 60))
j += jalur(kotak(4, 12, 392, 12), PUTIH, TINTA, 1.8) + isi(kotak(5, 15.5, 390, 5), BIRU) + garis('M4,78 L396,78', TINTA, 3)
tulis('latar-net', 400, 124, j)
tulis('latar-bola', 80, 80, bola(40, 40, 33, 2.8))
tulis('latar-percik', 40, 40, percik(20, 20, 17))
tulis('latar-kempis', 80, 60, f'<g transform="scale(1.5)">{jalur("M8,33 C5,24 12,14 24,14 C36,14 45,24 42,33 C40,39 10,39 8,33 Z", LANGIT, TINTA, 2.2)}{isi("M20,15 C14,22 14,31 18,36 L27,37 C22,30 23,21 28,14.6 Z", PUTIH)}</g>')
print('aset b-:', len(list(ASET.glob('b-*.svg'))))

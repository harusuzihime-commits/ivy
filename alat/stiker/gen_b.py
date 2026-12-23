"""Aset Grup B tema "Lembar Stiker": menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.

    py -3.12 alat/stiker/gen_b.py
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from umum import (ABU, ABU_GARIS, BIRU, EMAS, HIJAU, JINGGA, KERTAS, KORAL, KUNING, LATAR, LIMAU, PERMEN, PINK, PINK_PEKAT, PIPI,
                  PUTIH, SUSU, TINTA, UNGU, bayang, bintang, elips, garis, isi, jalur, kilau, kotak, lingkar, n, poli,
                  simpan, tepi_putih, tinta_isi, wajah)


def tulis(nama, w, h, isi_, slice_=None):
    simpan('b-' + nama, w, h, isi_, slice_=slice_)


ANJING = dict(putih=4.0, garis=2.6, turun=2.6)
ISI = dict(putih=3.2, garis=2.0, turun=2.0)
IK = dict(putih=1.8, garis=1.4, turun=1.0)
MINI = dict(putih=2.4, garis=1.6, turun=1.4)


def alas(bagian, u):
    """bayangan + tepi putih untuk gabungan semua bagian"""
    ds = [d for d, _ in bagian]
    return bayang(ds, **u) + tepi_putih(ds, **u)


def muka_(bagian, u):
    """isi + garis tinta, satu per satu (garis antarbagian tetap ada)"""
    return ''.join(tinta_isi(d, w, garis=u['garis']) for d, w in bagian)


def potong(bagian, u):
    return alas(bagian, u) + muka_(bagian, u)


def tali(d, warna, tebal, u):
    """garis tebal berwarna yang juga stiker (kait, gagang)"""
    g, p, t = u['garis'], u['putih'], u['turun']
    luar = tebal + 2 * g
    return (f'<g transform="translate(0,{n(t)})">{garis(d, TINTA, luar + 2 * p + 1, .13)}</g>'
            + garis(d, '#C9C8D6', luar + 2 * p + .9) + garis(d, PUTIH, luar + 2 * p))


def tali_isi(d, warna, tebal, u):
    return garis(d, TINTA, tebal + 2 * u['garis']) + garis(d, warna, tebal)


def titik(cx, cy, r, warna, op=1.0):
    return isi(lingkar(cx, cy, r), warna, op)


# ====================================================================== PROGRES: dachshund di atas pita ukur
COKLAT, TELINGA, JAUH = '#C07A45', '#8A4E2B', '#9C5F33'
SWEATER, KRIM = '#4BBFE6', '#FFF3D8'


def kaki(x, warna):
    return (f'M{x},60 L{x + 11},60 L{x + 11},81 C{x + 16},81 {x + 18},84 {x + 18},87 C{x + 18},89 {x + 17},90 {x + 15},90 '
            f'L{x + 3},90 C{x + 1},90 {x},88 {x},86 Z', warna)


ekor = ('M24,45 C19,41 16,33 16,24 C16,18 9,18 9,24 C9,35 13,46 22,52 Z', COKLAT)
pinggul = (kotak(15, 39, 35, 31, 14), COKLAT)
belakang = [kaki(27, JAUH), ekor, pinggul, kaki(16, COKLAT)]
tulis('anjing-ekor-alas', 62, 100, alas(belakang, ANJING))
tulis('anjing-ekor', 62, 100, muka_(belakang, ANJING))

leher = ('M5,40 L27,40 C33,37 34,26 39,19 L58,34 C58,50 55,66 42,71 L5,71 Z', COKLAT)
kepala = (elips(48, 27, 17, 17), COKLAT)
moncong = ('M55,19 C64,21 73,23 75,30 C76,38 71,42 64,42 C58,43 50,45 45,42 L45,26 Z', COKLAT)
kepalanya = [kaki(40, JAUH), leher, kepala, moncong, kaki(28, COKLAT)]
hidung = elips(73, 28.5, 4.6, 4)
tulis('anjing-kepala-alas', 86, 100, alas(kepalanya + [(hidung, TINTA)], ANJING))


def wajah_anjing(senang):
    telinga = 'M40,13 C49,11 51,21 49,33 C48,44 39,47 35,40 C31,31 32,16 40,13 Z'
    mata = (garis('M53,24 C55,20.5 58,20.5 60,24', TINTA, 2.2) if senang
            else isi(elips(56.5, 23, 2.3, 2.7), TINTA) + titik(55.8, 22, .9, PUTIH))
    lidah = jalur('M62,37 C61,45 69,46 69,37 Z', PIPI, TINTA, 1.6) if senang else ''
    return (tinta_isi(telinga, TELINGA, garis=2.6) + mata + isi(elips(56, 32.5, 3.6, 2.6), PIPI, .9)
            + lidah + garis('M61,35.5 C64,39 69,38.5 71,35', TINTA, 1.9) + isi(hidung, TINTA) + titik(72, 27, 1.2, PUTIH, .8))


def manset(x):
    return (tinta_isi(kotak(x, 37, 10, 35, 4), SWEATER, garis=2.6)
            + ''.join(garis(f'M{x + 3},{y} L{x + 7},{y}', KRIM, 2.2) for y in (44, 51, 58, 65)))


def kepala_svg(senang):
    badan = ''
    for d, w in [kaki(40, JAUH), leher, kepala, moncong]:
        badan += tinta_isi(d, w, garis=2.6)
    # sambungan kepala-leher-moncong tanpa garis dalam
    badan += isi(elips(48, 28, 14.6, 14.6), COKLAT) + isi('M54,23 C62,23 72,26 72,32 C72,39 66,40 58,40 L50,40 Z', COKLAT)
    badan += isi('M14,43 L30,43 C38,40 40,34 42,30 L52,40 C52,52 48,62 38,66 L14,66 Z', COKLAT)
    return badan + tinta_isi(*kaki(28, COKLAT), garis=2.6) + wajah_anjing(senang) + manset(3) + kilau(45, 16, 4, .7)


tulis('anjing-kepala', 86, 100, kepala_svg(False))
tulis('anjing-kepala-senang', 86, 100, kepala_svg(True))
tulis('anjing-manset', 16, 100, manset(3))

# badan sweater: ubin 24 px yang diulang mendatar
rata = kotak(-30, 38, 90, 32, 0)
# tanpa garis abu tepi: di sambungan dengan kepala dan ekor garis itu terlihat menyeberang
tulis('anjing-badan-alas', 24, 100, bayang(rata, **ANJING) + jalur(rata, PUTIH, PUTIH, ANJING['putih'] * 2 + ANJING['garis']))
tulis('anjing-badan', 24, 100, isi(kotak(0, 38, 24, 32), SWEATER) + isi(kotak(12, 38, 12, 32), KRIM)
      + garis('M-4,38 L28,38', TINTA, 2.6, ujung='butt') + garis('M-4,70 L28,70', TINTA, 2.6, ujung='butt'))

pita = kotak(6, 7, 48, 32, 8)
U_PITA = dict(putih=3.5, garis=2.4, turun=2.4)
tulis('progres-pita', 60, 50, potong([(pita, '#FBE268')], U_PITA), slice_='20 22 22 22')
tulis('progres-garis', 40, 12, garis('M2,3 L2,11', TINTA, 2) + ''.join(garis(f'M{x},7 L{x},11', TINTA, 1.4) for x in (10, 18, 26, 34)))

tulang = ('M20,8 C17,0 4,2 7,12 C0,15 1,25 9,25 C7,34 20,37 23,31 L73,31 C76,37 89,34 87,25 '
          'C95,25 96,15 89,12 C92,2 79,0 76,8 Z')
tulang_b = [(tulang, KERTAS)]
tulis('progres-tulang', 96, 40, f'<g transform="translate(0,1)">{potong(tulang_b, dict(putih=2.8, garis=2.0, turun=1.8))}</g>')

b = bintang(24, 24, 15, .56)
tulis('progres-bintang', 48, 48, potong([(b, EMAS)], ISI) + wajah(24, 25, .85, 'lebar', 'senang') + kilau(20, 17, 3))


# ====================================================================== IKON MENU (30x30, isi 5..25)
def ikon(nama, isi_):
    tulis('ikon-' + nama, 30, 30, isi_)


def senyum(cx, cy, s=.55):
    return wajah(cx, cy, s, pipi=True)


# rumah
rmh = [(kotak(8, 13, 14, 11, 2), KUNING), ('M5,15 L15,6 L25,15 L22,16 L8,16 Z', KORAL)]
ikon('beranda', potong(rmh, IK) + tinta_isi(kotak(13, 18, 4.4, 6, 1.6), '#C97B3C', garis=1.1))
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


# ====================================================================== MENU KIRI
tulis('menu-papan', 60, 60, isi(kotak(1, 3, 58, 57, 20), TINTA, .06) + isi(kotak(1, 1, 58, 57, 20), KERTAS), slice_='22 22 24 22')
for nama, w, h, x, y, r, warna in (('penanda', 206, 48, 3, 3, 18, TINTA), ('penanda-ciut', 56, 48, 3, 3, 16, TINTA),
                                   ('sentuh', 206, 48, 3, 3, 18, SUSU), ('tekan', 206, 48, 3, 4.5, 18, '#E3E3EC'),
                                   ('ciutsentuh', 56, 48, 3, 3, 16, SUSU), ('ciuttekan', 56, 48, 3, 4.5, 16, '#E3E3EC')):
    lebar = 194 if w == 206 else 44
    s = isi(kotak(x, y, lebar, 36, r), warna)
    if nama == 'penanda':
        st = bintang(182, 21, 7.5, .55)
        s += potong([(st, EMAS)], dict(putih=1.8, garis=1.3, turun=.8))
    tulis('menu-' + nama, w, h, s)
for nama, w, lebar in (('fokus', 206, 194), ('ciutfokus', 56, 44)):
    tulis('menu-' + nama, w, 48, garis(kotak(2, 2, lebar + 2, 38, 19 if w == 206 else 17) , '#3A6FE0', 2.4))

tulis('menu-grup', 60, 25, isi(kotak(1, 2, 58, 21, 10.5), '#EDEDF3'), slice_='10 16 10 16')

chev = 'M20,12 L14,17 L20,22'
for nama, warna, turun, dy in (('diam', PUTIH, 1.4, 0), ('sentuh', KUNING, 2.4, -1), ('tekan', KUNING, 0, 1)):
    u = dict(putih=2.2, garis=1.5, turun=turun)
    d = lingkar(17, 17 + dy, 11)
    s = (bayang([d], **u) if turun else '') + tepi_putih(d, **u) + tinta_isi(d, warna, garis=1.5)
    tulis('menu-ciutbtn-' + nama, 34, 36, s + f'<g transform="translate(0,{dy})">{garis(chev, TINTA, 2.4)}</g>')
tulis('menu-ciutbtn-fokus', 34, 36, garis(lingkar(17, 17, 15.6), '#3A6FE0', 2.2))

blob = 'M12,12 C26,5 60,6 76,11 C88,15 86,37 74,41 C56,46 26,46 13,40 C3,34 3,17 12,12 Z'
s = potong([(blob, KUNING)], dict(putih=3.2, garis=2.0, turun=2.0))
s += potong([(bintang(80, 10, 7.5, .52), PINK)], dict(putih=1.8, garis=1.4, turun=1.0)) + kilau(15, 17, 4)
tulis('menu-logo', 94, 54, s)


# ====================================================================== PANEL
for i, warna in enumerate([KERTAS] + PERMEN):
    simpan(f's-panel-muka-{i}', 60, 60, isi(kotak(0, 0, 60, 60, 18), warna), slice_='20 20 20 20')

kcg = lingkar(17, 17, 10)
s = potong([(kcg, PINK)], MINI) + garis(lingkar(17, 17, 6.4), TINTA, 1) + ''.join(titik(x, y, 1.5, TINTA) for x in (14.8, 19.2) for y in (14.8, 19.2))
s += garis('M14.8,14.8 L19.2,19.2 M19.2,14.8 L14.8,19.2', PUTIH, 1.3)
tulis('panel-stiker', 34, 36, s)


# ====================================================================== KOTAK GAMBAR
def bidang(warna, tepi):
    """kotak rata + busur di keempat sudut; garis putus sisi-sisinya ubin terpisah supaya tidak melar"""
    s = isi(kotak(1, 1, 58, 58, 14), warna)
    for d in ('M6,17 C6,11 11,6 17,6', 'M43,6 C49,6 54,11 54,17', 'M54,43 C54,49 49,54 43,54', 'M17,54 C11,54 6,49 6,43'):
        s += garis(d, tepi, 2)
    return s


for nama, warna, tepi in (('diam', PUTIH, '#A9A7BC'), ('sentuh', '#FFF4FA', PINK_PEKAT), ('tekan', '#FFE7F3', PINK_PEKAT),
                          ('mati', '#EDEDF2', '#C4C3D0')):
    tulis('kotak-' + nama, 60, 60, bidang(warna, tepi), slice_='20 20 20 20')
for nama, tepi in (('abu', '#A9A7BC'), ('pink', PINK_PEKAT), ('mati', '#C4C3D0')):
    tulis('kotak-garis-x-' + nama, 11, 2, isi(kotak(2, 0, 7, 2, 1), tepi))
    tulis('kotak-garis-y-' + nama, 2, 11, isi(kotak(0, 2, 2, 7, 1), tepi))
# garis putus-putus tidak boleh melar: tepinya titik-titik per sisi di slice; bingkai isi = kartu putih
tulis('kotak-bingkai', 60, 60, isi(kotak(1, 3, 58, 57, 14), TINTA, .10) + jalur(kotak(2, 2, 56, 55, 13), PUTIH, TINTA, 1.6), slice_='18 18 20 18')
tulis('kotak-fokus', 60, 60, garis(kotak(2, 2, 56, 56, 15), '#3A6FE0', 2.6), slice_='20 20 20 20')

kaos = 'M26,13 C29,20 43,20 46,13 L63,22 L56,36 L50,33 L50,60 C50,62 49,63 47,63 L25,63 C23,63 22,62 22,60 L22,33 L16,36 L9,22 Z'
for nama, warna, w in (('kaos', BIRU, TINTA), ('kaos-mati', ABU, ABU_GARIS)):
    s = potong([(kaos, warna)], ISI) if nama == 'kaos' else alas([(kaos, warna)], ISI) + tinta_isi(kaos, warna, garis=2, tinta=w)
    s += wajah(36, 38, 1.25, warna=w) + (kilau(19, 24, 4) if nama == 'kaos' else '')
    tulis('kotak-' + nama, 72, 72, s)


# ====================================================================== JALUR, PEMISAH, LENCANA, PESAN
tulis('jalur', 60, 31, isi(kotak(1, 3, 58, 27, 12), TINTA, .12) + isi(kotak(1, 1, 58, 27, 12), PUTIH) + isi(kotak(3.5, 3.5, 53, 22, 9.5), TINTA),
      slice_='14 16 15 16')
tulis('pemisah', 12, 14, titik(6, 7, 2.4, TINTA, .28))
pil = kotak(5, 4, 50, 18, 9)
tulis('lencana', 60, 28, potong([(pil, LIMAU)], dict(putih=2.0, garis=1.4, turun=1.0)), slice_='13 16 13 16')
tulis('pesan-biasa', 60, 60, isi(kotak(0, 0, 60, 60, 16), '#D2F8E0'), slice_='20 20 20 20')
tulis('pesan-masalah', 60, 60, isi(kotak(0, 0, 60, 60, 16), '#FFCCCC'), slice_='20 20 20 20')
s = potong([(bintang(24, 24, 16, .56), EMAS)], ISI) + wajah(24, 25, .9, 'lebar', 'senang') + kilau(20, 17, 3)
tulis('pesan-bintang', 48, 48, s)
AWAN_P = 'M13,35 C3,35 3,21 13,21 C11,8 30,4 34,17 C47,14 50,35 38,35 Z'
s = potong([(AWAN_P, PUTIH)], ISI) + wajah(24, 24, .95, 'sedih', 'tutup')
for x in (17, 31):
    s += jalur(f'M{x},28 C{x - 4},33 {x - 4},40 {x},40 C{x + 4},40 {x + 4},33 {x},28 Z', BIRU, TINTA, 1.4)
tulis('pesan-awan', 50, 46, s)


# ====================================================================== LATAR
tulis('latar-polos', 24, 24, isi(kotak(-1, -1, 26, 26), LATAR))
# tepi bawah: jahitan dan kancing kecil
s = garis('M0,8 L160,8', '#B7B6C8', 1.6, putus='7 9', ujung='round')
s += titik(80, 8, 5.4, PUTIH) + jalur(lingkar(80, 8, 4), '#D5D4E2', '#8F8DA6', 1.1) + titik(78.6, 8, .9, '#6E6C86') + titik(81.4, 8, .9, '#6E6C86')
tulis('latar-lantai', 160, 16, s)

AWAN = 'M22,58 C6,58 4,35 22,34 C18,14 46,3 56,22 C68,10 90,20 84,36 C100,36 99,58 82,58 Z'


def awan(nama, warna, bayang_warna):
    s = potong([(AWAN, warna)], ISI) + garis('M20,51.5 C40,54 68,54 84,51', bayang_warna, 4) + kilau(29, 26, 6)
    tulis('latar-' + nama, 104, 70, s)


awan('awan', PUTIH, '#D6E9FA')
awan('awan-gelap', '#A9A6C4', '#8E8BAD')
awan('awan-tidur', '#E9E2FF', '#CFC3F5')
for nama, mata, mulut in (('muka', 'titik', 'senyum'), ('muka-kedip', 'tutup', 'senyum'), ('muka-cemas', 'titik', 'sedih'),
                          ('muka-tidur', 'tutup', 'o')):
    tulis('latar-' + nama, 40, 24, wajah(20, 9, 1.35, mulut, mata))

sinar = bintang(28, 28, 22, .7, 9, lunak=.3)
tulis('latar-matahari', 56, 58, potong([(sinar, JINGGA)], ISI) + tinta_isi(lingkar(28, 28, 12.5), KUNING, garis=1.8) + wajah(28, 27, .85))

# gunting
mata_g = [('M12,30 L40,9 C43,7 45,9 43,12 L20,36 Z', '#D9DCE8'), ('M12,18 L20,12 L43,36 C45,39 43,41 40,39 Z', '#EEF0F7')]
s = alas(mata_g + [(lingkar(11, 14, 8), PINK), (lingkar(11, 36, 8), PINK)], MINI)
s += muka_(mata_g, MINI)
for cy in (14, 36):
    s += tinta_isi(lingkar(11, cy, 8), PINK, garis=1.6) + tinta_isi(lingkar(11, cy, 3.6), LATAR, garis=1.4)
s += titik(25, 25, 2.2, TINTA)
tulis('latar-gunting', 52, 52, s)

# gulungan kain
gul = [(kotak(9, 14, 30, 44, 5), UNGU), (elips(24, 14, 15, 6), '#D9C9FF')]
s = alas(gul, ISI) + muka_(gul, ISI) + tinta_isi(elips(24, 14, 5, 2.4), '#B98A5A', garis=1.4)
s += ''.join(garis(f'M11,{y} C18,{y + 4} 30,{y + 4} 37,{y}', KERTAS, 3) for y in (27, 47))
tulis('latar-gulungan', 48, 68, s + wajah(24, 37, .9) + kilau(16, 28, 3))

# mesin jahit kecil
badan = 'M10,20 C10,12 16,9 24,9 L70,9 C82,9 88,16 88,26 L88,54 L68,54 L68,32 L36,32 L36,40 L14,40 C11,40 10,38 10,35 Z'
dasar = kotak(6, 53, 88, 14, 6)
s = potong([(badan, HIJAU), (dasar, KUNING)], ISI) + wajah(52, 19, 1.0) + kilau(20, 18, 5) + titik(78, 42, 3, KERTAS)
s += tinta_isi(kotak(52, 2, 8, 8, 2), PINK, garis=1.6)
tulis('latar-mesin', 102, 76, s)
tulis('latar-jarum', 14, 22, tinta_isi(kotak(3, 1, 8, 7, 2), '#D9DCE8', garis=1.6) + garis('M7,8 L7,20', TINTA, 2))
roda = lingkar(16, 16, 10)
s = potong([(roda, KORAL)], MINI) + tinta_isi(lingkar(16, 16, 3), KERTAS, garis=1.4) + garis('M16,7 L16,12 M16,20 L16,25 M7,16 L12,16 M20,16 L25,16', TINTA, 1.6)
tulis('latar-roda', 32, 34, s)
kn = 'M4,6 C16,2 24,10 36,6 C48,2 56,10 68,6 L68,14 C56,18 48,10 36,14 C24,18 16,10 4,14 Z'
tulis('latar-kain', 74, 22, potong([(kn, PINK)], MINI) + garis('M9,10 C18,7 25,13 36,10 C47,7 54,13 63,10', KERTAS, 1.4, putus='3 4'))

# selesai
s = potong([(bintang(40, 41, 29, .56), EMAS)], ISI) + wajah(40, 43, 1.5, 'lebar', 'senang') + kilau(33, 30, 5)
tulis('latar-bintang', 80, 80, s)
KONF = [('a', bintang(10, 10, 6, .5), PINK), ('b', kotak(6, 4, 8, 12, 3), BIRU), ('c', lingkar(10, 10, 5), LIMAU), ('d', 'M10,4 L16,15 L4,15 Z', UNGU)]
for k, d, w in KONF:
    tulis('latar-konfeti-' + k, 20, 22, potong([(d, w)], dict(putih=1.8, garis=1.3, turun=1.0)))

tetes = 'M9,3 C6,9 2,13 2,17 C2,21 5,24 9,24 C13,24 16,21 16,17 C16,13 12,9 9,3 Z'
tulis('latar-tetes', 20, 30, f'<g transform="translate(1,0)">{potong([(tetes, BIRU)], dict(putih=1.8, garis=1.4, turun=1.0))}</g>' + kilau(7, 16, 2.4))

bulan = 'M34,7 C20,8 11,17 11,29 C11,42 23,50 36,47 C42,46 46,42 48,38 C36,41 26,33 26,23 C26,16 29,11 34,7 Z'
tulis('latar-bulan', 58, 58, potong([(bulan, KUNING)], ISI) + wajah(20, 29, .6, 'o', 'tutup', False) + kilau(19, 18, 3))
z1, z2 = 'M4,14 L14,14 L4,26 L14,26', 'M20,4 L27,4 L20,12 L27,12'
tulis('latar-z', 34, 34, tali(z1, TINTA, 2.6, dict(putih=2, garis=0, turun=1)) + tali(z2, TINTA, 2, dict(putih=2, garis=0, turun=1))
      + garis(z1, TINTA, 2.8) + garis(z2, TINTA, 2.2))

print('aset b-:', len(list((Path(__file__).resolve().parents[2] / 'desain-tema/stiker/aset').glob('b-*.svg'))))

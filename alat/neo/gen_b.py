"""Aset Grup B tema "Neo Brutalism" (awalan b-): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.

    py -3.12 alat/neo/gen_b.py
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from umum import (BIRU, GARIS, GARIS_KECIL, KERTAS, LUBANG, MASALAH, MENU, MERAH_MUDA, PAPAN, PUTIH, STABILO,
                  TINTA, UNGU, UNGU_TUA, balok, bentuk, cincin_fokus, elips, garis, isi_, jepit, kilap, kotak,
                  lingkar, lubang_pasak, muka, n, paku, pasak, penjepit, poli, simpan, sisi, sisi_lingkar,
                  susun, ubin_pasak)


def tulis(nama, w, h, *bagian, slice_=None):
    d, i = susun(*bagian)
    simpan('b-' + nama, w, h, i, d, slice_=slice_)


def bulat(cx, cy, r, warna):
    return '', f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="{warna}"/>'


def putar(sudut, cx, cy, *bagian):
    d, i = susun(*bagian)
    return d, f'<g transform="rotate({n(sudut)} {n(cx)} {n(cy)})">{i}</g>'


def geser(dx, dy, *bagian):
    d, i = susun(*bagian)
    return d, f'<g transform="translate({n(dx)} {n(dy)})">{i}</g>'


def ekstrusi(buat, tebal, warna=TINTA, g=GARIS):
    """sisi balok untuk bentuk bebas: buat(geser) -> path"""
    langkah = int(tebal / .5)
    return susun(*[bentuk(buat(tebal * i / langkah), warna, g) for i in range(langkah + 1)])


# ====================================================================== latar
for nama, warna, lubang, bibir in (('biasa', PAPAN, LUBANG, '#FAF5E8'), ('masalah', '#EFDDD2', '#D2B7A3', '#F9EEE7'),
                                   ('sepi', '#D9CFB8', '#B7A986', '#E8E0CB')):
    tulis('latar-papan-' + nama, 28, 28, ubin_pasak(28, 2.6, warna, lubang))

# tali gantung: pasak hitam di ujung atas
for nama, h in (('pendek', 52), ('panjang', 66)):
    tulis('latar-tali-' + nama, 14, h, garis(f'M7,6 L7,{h - 2}', TINTA, 2.4), pasak(6, 6, 5, 'hitam', 2))
tulis('latar-tali-putus', 22, 40, garis('M7,6 C7,16 6,20 10,25 C14,30 18,28 16,23', TINTA, 2.4), pasak(6, 6, 5, 'hitam', 2),
      garis('M15,23 L19,20 M15,23 L20,25', TINTA, 1.4))

# bola ungu (pendulum) 66
tulis('latar-bulan', 76, 76,
      sisi_lingkar(34.5, 34.5, 33, 6, TINTA, 3),
      bentuk(lingkar(34.5, 34.5, 31.5), UNGU, 3),
      garis('M9,32 C10,19 18,11 30,9', '#D9C2FF', 3.4),
      garis('M9.4,39.5 L9.8,41', '#D9C2FF', 3.4),
      lubang_pasak(34.5, 9.5, 3.4, TINTA, '#D9C2FF'))


def _kubah(o, x=1.5, y=1.5, w=100, h=50):
    """setengah lingkaran dengan sisi rata di atas"""
    x, y = x + o, y + o
    return (f'M{n(x)},{n(y)} L{n(x + w)},{n(y)} C{n(x + w)},{n(y + h * .56)} {n(x + w * .78)},{n(y + h)} {n(x + w / 2)},{n(y + h)} '
            f'C{n(x + w * .22)},{n(y + h)} {n(x)},{n(y + h * .56)} {n(x)},{n(y)} Z')


tulis('latar-kubah', 110, 60, ekstrusi(_kubah, 6, TINTA, 3), bentuk(_kubah(0), STABILO, 3),
      garis('M10,8 C12,23 20,34 31,40', '#F4FFC2', 3.4), kilap(26, 7.5, 50, '#F4FFC2', 2.2),
      lubang_pasak(15, 8, 3.2, TINTA, PUTIH), lubang_pasak(88, 8, 3.2, TINTA, PUTIH))


def _tumpu(o):
    """setengah lingkaran kubah ke atas (tumpuan jungkat-jungkit)"""
    x, y, w, h = 1.5 + o, 1.5 + o, 72, 34
    return (f'M{n(x)},{n(y + h)} C{n(x)},{n(y + h * .44)} {n(x + w * .22)},{n(y)} {n(x + w / 2)},{n(y)} '
            f'C{n(x + w * .78)},{n(y)} {n(x + w)},{n(y + h * .44)} {n(x + w)},{n(y + h)} Z')


tulis('latar-tumpu', 80, 42, ekstrusi(_tumpu, 4, TINTA, 3), bentuk(_tumpu(0), STABILO, 3),
      garis('M9,30 C11,17 19,9 30,7', '#F4FFC2', 3))

tulis('latar-batang', 28, 76, sisi(0, 0, 20, 68, 6, 6, TINTA, 3), muka(0, 0, 20, 68, MERAH_MUDA, 6, 3, False),
      garis('M6.5,9 L6.5,44', '#FFD3E7', 2.6), lubang_pasak(10, 9, 3, TINTA, '#FFD3E7'), lubang_pasak(10, 58, 3, TINTA, '#FFD3E7'))
tulis('latar-papanjungkit', 116, 20, sisi(0, 0, 110, 14, 4, 5, TINTA, 3), muka(0, 0, 110, 14, MERAH_MUDA, 5, 3, False),
      kilap(8, 4.6, 58, '#FFD3E7', 2), lubang_pasak(55, 7, 2.4, TINTA, '#FFD3E7'))

# rak tempat Stabi berdiri + dua pasak penyangga di bawahnya
tulis('latar-rak', 98, 18, pasak(16, 10, 5, 'hitam', 2), pasak(74, 10, 5, 'hitam', 2),
      balok(0, 0, 92, 9, 4, PUTIH, 3, 2.5, kilat=False), kilap(7, 3.4, 40, '#E9E3D3', 1.6))
# ban berjalan (suasana kerja): sabuk hitam + dua roda, garis-garis di atasnya bergeser
tulis('latar-ban', 210, 20,
      sisi(0, 0, 204, 14, 4, 7, TINTA, 2.5), muka(0, 0, 204, 14, '#4A4555', 7, 2.5, False),
      *[susun(bulat(x, 7, 4.6, '#C9C5D1'), bulat(x, 7, 1.8, TINTA)) for x in (7.5, 196.5)])
tulis('latar-ban-garis', 16, 6, isi_('M2,0 L8,0 L4,6 L-2,6 Z', '#C9C5D1'), isi_('M18,0 L24,0 L20,6 L14,6 Z', '#C9C5D1'))

tulis('latar-kotak', 22, 20, balok(0, 0, 18, 16, 3, BIRU, 3, 2.5, kilat=False), kilap(4.5, 4.4, 8, '#CFF2FF', 1.8))
tulis('latar-jatuh', 30, 28, putar(19, 13, 13, balok(3, 4, 20, 16, 4, BIRU, 3, 2.5, kilat=False), kilap(7.5, 8.4, 9, '#CFF2FF', 1.8)))
tulis('latar-duduk', 66, 24, balok(0, 0, 60, 16, 5, BIRU, 4, 3, kilat=False), kilap(7, 5, 30, '#CFF2FF', 2),
      lubang_pasak(50, 8, 2.6, TINTA, '#CFF2FF'))
# menara selesai + bendera
tulis('latar-menara', 54, 38,
      balok(0, 22, 48, 12, 3, UNGU, 3, 2.5, kilat=False), balok(7, 11, 34, 11, 3, MERAH_MUDA, 3, 2.5, kilat=False),
      balok(14, 0, 20, 11, 3, BIRU, 3, 2.5, kilat=False), kilap(5, 25.6, 24, '#D9C2FF', 1.6), kilap(12, 14.4, 16, '#FFD3E7', 1.6))
tulis('latar-bendera', 26, 30, garis('M3,28 L3,3', TINTA, 2.6),
      bentuk('M4,3 L23,8.5 L4,15 Z', MERAH_MUDA, 2.2))
tulis('latar-sapuan', 190, 16,
      isi_('M4,7 C48,2 122,1 184,3 C188,3 188,6 185,7 L187,10 C130,9 60,11 7,14 C3,14 2,12 5,10 C1,10 1,7 4,7 Z', STABILO))
# lantai tipis di tepi bawah
tulis('latar-lantai', 24, 12, isi_('M0,3 L24,3 L24,12 L0,12 Z', '#E0D4B8'), isi_('M0,1 L24,1 L24,3.6 L0,3.6 Z', TINTA))
tulis('latar-z', 30, 30,
      *[susun(garis(d, PUTIH, w + 3), garis(d, TINTA, w)) for d, w in (('M4,18 L11,18 L4,26 L11,26', 2.2), ('M17,4 L27,4 L17,15 L27,15', 2.6))])
tulis('latar-kilau', 28, 28,
      bentuk('M14,2 C15,9 19,13 26,14 C19,15 15,19 14,26 C13,19 9,15 2,14 C9,13 13,9 14,2 Z', STABILO, 2))


# ====================================================================== Si Stabi (kanvas 88 x 100, badan x 24..66)
def stabi(nama, *bagian):
    tulis('stabi-' + nama, 88, 100, *bagian)


stabi('badan',
      sisi(22, 31, 40, 52, 6, 13, TINTA, 3), muka(22, 31, 40, 52, STABILO, 13, 3, False),
      # pita ungu di pantat + leher hitam
      jepit('p', kotak(23.5, 32.5, 37, 49, 11.5), isi_('M20,71 L66,71 L66,86 L20,86 Z', UNGU),
            garis('M20,71 L66,71', TINTA, 2.6), garis('M28,76.5 L40,76.5', '#D9C2FF', 2.4)),
      garis(kotak(23.5, 32.5, 37, 49, 11.5), TINTA, 3),
      garis('M28,43 L28,64', '#F7FFD0', 3.4), garis('M28,37.6 L28,38.4', '#F7FFD0', 3.4),
      sisi(26, 26, 32, 8, 3, 3, TINTA, 2.5), muka(26, 26, 32, 8, '#3A3547', 3, 2.5, False))
stabi('tutup',
      sisi(23, 4, 38, 27, 5, 10, TINTA, 3), muka(23, 4, 38, 27, UNGU, 10, 3, False),
      garis('M29,11 C30,9 32,8.4 34,8.4 L42,8.4', '#D9C2FF', 2.8), garis('M28.6,16 L28.6,23', '#D9C2FF', 2.8),
      balok(54, 9, 8, 25, 2, UNGU_TUA, 4, 2.4, kilat=False))
_ujung = 'M32,27 L32,17 C32,14 33,13 36,12 L48,5 C51,4 52,5 52,8 L52,27 Z'
stabi('ujung',
      ekstrusi(lambda o: f'M{32 + o},{27} L{32 + o},{17 + o} C{32 + o},{14 + o} {33 + o},{13 + o} {36 + o},{12 + o} L{48 + o},{5 + o} '
                         f'C{51 + o},{4 + o} {52 + o},{5 + o} {52 + o},{8 + o} L{52 + o},{27} Z', 3, TINTA, 2.6),
      bentuk(_ujung, '#A9CC00', 2.8), garis('M36.6,17 L36.6,23', '#E9FF8A', 2.4))
# tutup terbalik dipakai sebagai topi miring di ujung
stabi('topi', putar(-13, 42, 12,
      sisi(24, 2, 36, 17, 4, 7, TINTA, 2.8), muka(24, 2, 36, 17, UNGU, 7, 2.8, False),
      sisi(21, 15, 42, 7, 3, 3, TINTA, 2.6), muka(21, 15, 42, 7, UNGU_TUA, 3, 2.6, False),
      garis('M30,8 L40,8', '#D9C2FF', 2.6)))

MATA = (33, 51)
stabi('mata', *[bentuk(elips(x, 47, 7.2, 8.6), PUTIH, 2.4) for x in MATA])
stabi('pupil', *[susun(bulat(x, 48.6, 4.4, TINTA), bulat(x - 1.5, 46.8, 1.6, PUTIH)) for x in (34, 50.4)])
stabi('kelopak', *[susun(bentuk(elips(x, 47, 7.4, 8.8), STABILO, 1.6), garis(f'M{x - 6},49 C{x - 3},52.4 {x + 3},52.4 {x + 6},49', TINTA, 2.6))
                   for x in MATA])
stabi('mata-senang', *[garis(f'M{x - 6},50 C{x - 4},41 {x + 4},41 {x + 6},50', TINTA, 3.4) for x in MATA])
stabi('mata-tidur', *[garis(f'M{x - 6},47 C{x - 3},52 {x + 3},52 {x + 6},47', TINTA, 3) for x in MATA])
stabi('alis-kerja', garis('M27,35.6 L37,38.4 M57,35.6 L47,38.4', TINTA, 2.8))
stabi('alis-cemas', garis('M26.6,38.6 L36,35 M57.4,38.6 L48,35', TINTA, 2.8))
stabi('pipi', bulat(28.4, 60, 3.4, MERAH_MUDA), bulat(55.6, 60, 3.4, MERAH_MUDA))
stabi('mulut', garis('M36,60 C39,65.6 45,65.6 48,60', TINTA, 2.8))
stabi('mulut-kerja', garis('M36,61 L47,60', TINTA, 2.8), bentuk('M41,61 C41,68 48.6,67 47.4,60 Z', MERAH_MUDA, 2))
stabi('mulut-senang', bentuk('M34,58 C35,72 49,72 50,58 Z', '#4A1130', 2.6), isi_('M38,66.4 C40,63.6 44,63.6 46,66.4 C44,69.4 40,69.4 38,66.4 Z', MERAH_MUDA))
stabi('mulut-cemas', bentuk(elips(42, 64, 4, 4.8), '#4A1130', 2.4))
stabi('mulut-tidur', bentuk(elips(43, 62.4, 2.6, 2.8), '#4A1130', 2))


def sarung(x, y):
    return bentuk(lingkar(x, y, 5), PUTIH, 2.6)


def lengan(d, *tangan):
    return susun(garis(d, TINTA, 4.6), *[sarung(x, y) for x, y in tangan])


# santai: satu tangan di pinggang, satu melambai kecil
stabi('lengan-santai', lengan('M23,60 C11,60 9,70 21,72 M66,58 C74,58 78,52 77,45', (22, 72), (77, 42)))
# kerja: satu memegang tutup, satu mengepal ke depan
stabi('lengan-kerja', balok(1, 46, 16, 20, 3, UNGU, 6, 2.6, kilat=False), balok(3, 63, 12, 4, 2, UNGU_TUA, 2, 2, kilat=False),
      lengan('M23,62 C18,64 14,64 11,60 M65,60 C72,62 76,60 77,53', (11, 59), (77, 50)))
stabi('lengan-selesai', lengan('M23,56 C13,52 9,44 10,34 M66,56 C76,52 80,44 79,34', (10, 31), (79, 31)))
stabi('lengan-masalah', lengan('M23,72 C9,75 9,61 21,60 M65,72 C79,75 79,61 66,60', (23, 60), (64, 60)))
stabi('lengan-sepi', lengan('M23,62 C15,66 20,77 34,76 M65,62 C73,66 68,77 54,76', (35, 76), (52, 76)))


def kaki(*pasangan):
    out = []
    for x0, y0, x1, y1, sx in pasangan:
        out.append(garis(f'M{x0},{y0} L{x1},{y1}', TINTA, 5))
        out.append(bentuk(elips(x1 + sx, y1 + 2, 7.4, 4.4), '#3A3547', 2.6))
        out.append(garis(f'M{x1 + sx - 3},{y1 + .4} L{x1 + sx},{y1 + .2}', '#8E8898', 1.6))
    return susun(*out)


stabi('kaki-berdiri', kaki((34, 84, 33, 91, -2), (51, 84, 52, 91, 2)))
# santai: satu kaki mengetuk, ujung sepatunya terangkat
stabi('kaki-silang', kaki((34, 84, 33, 91, -2)),
      garis('M51,84 L55,90', TINTA, 5), putar(-27, 59, 91, bentuk(elips(59, 91, 7.6, 4.4), '#3A3547', 2.6)))
stabi('kaki-duduk', kaki((33, 83, 27, 93, -2), (52, 83, 58, 93, 2)))

# ====================================================================== menu kiri
tulis('menu-papan', 56, 56, isi_('M0,0 L56,0 L56,56 L0,56 Z', MENU),
      *[susun(bulat(x + .8, y + 1, 2.4, '#342C47'), bulat(x, y, 2.4, '#17121F')) for x, y in ((14, 14), (42, 14), (14, 42), (42, 42))])
tulis('menu-tepi', 10, 16, isi_('M1,0 L7,0 L7,16 L1,16 Z', UNGU), isi_('M0,0 L2,0 L2,16 L0,16 Z', TINTA),
      isi_('M6,0 L10,0 L10,16 L6,16 Z', TINTA))
tulis('menu-garis', 16, 4, isi_('M0,0 L16,0 L16,2.5 L0,2.5 Z', TINTA), isi_('M0,2.5 L16,2.5 L16,4 L0,4 Z', '#4A405E'))


def _penanda(w):
    """balok stabilo bersisi ungu; muka x 3..3+w, y 3..39"""
    return susun(sisi(3, 3, w, 35, 5, 7, UNGU, 2.5), muka(3, 3, w, 35, STABILO, 7, 2.5, False),
                 kilap(10, 7.2, w - 14, '#F4FFC2', 1.8))


tulis('menu-penanda', 206, 48, _penanda(193))
tulis('menu-penanda-ciut', 56, 48, _penanda(43))
for nama, w, kw in (('', 206, 193), ('ciut', 56, 43)):
    tulis(f'menu-{nama}sentuh', w, 48, isi_(kotak(3, 3, kw, 36, 7), '#372F4A'), garis(kotak(4, 4, kw - 2, 34, 6), '#6E6292', 2))
    tulis(f'menu-{nama}tekan', w, 48, isi_(kotak(3, 4, kw, 35, 7), '#130F1C'), garis(f'M9,38.4 L{kw - 3},38.4', '#4A405E', 1.4))
    tulis(f'menu-{nama}fokus', w, 48, garis(kotak(1.6, 1.6, w - 8, 39.4, 9), STABILO, 2.4))
# pelat enamel judul grup berpaku dua
tulis('menu-grup', 48, 25, sisi(0, 0, 45, 21, 3, 5, TINTA, 2), muka(0, 0, 45, 21, UNGU_TUA, 5, 2, False),
      kilap(12, 4.4, 21, '#A878F5', 1.3), paku(7, 10.6, 2.4), paku(38, 10.6, 2.4), slice_='10 16 10 16')
tulis('menu-logo', 18, 18, pasak(8, 8, 7.6, UNGU, 2))
for nama, dx, warna in (('diam', 0, PUTIH), ('sentuh', -1, STABILO), ('tekan', 3, STABILO)):
    tulis('menu-ciutbtn-' + nama, 34, 36, sisi(2, 3, 27, 27, 3, 7, '#000000', 2),
          geser(dx, dx, muka(2, 3, 27, 27, warna, 7, 2, False),
                garis('M15,11.6 L10,16.5 L15,21.4 M22,11.6 L17,16.5 L22,21.4', TINTA, 2.8)))
tulis('menu-ciutbtn-fokus', 34, 36, garis(kotak(1.2, 1.4, 31.6, 33.2, 9), STABILO, 2))


# ikon 22x22: garis 2 px + satu isian. terang = di menu gelap, gelap = di stabilo
def ikon(nama, isian, *ds, titik=()):
    for suf, warna, isi in (('terang', '#FFFDF5', UNGU), ('gelap', TINTA, UNGU)):
        tulis(f'ikon-{nama}-{suf}', 22, 22, *([isi_(isian, isi)] if isian else []),
              *[garis(d, warna, 2) for d in ds], *[bulat(x, y, r, warna) for x, y, r in titik])


ikon('beranda', 'M5.5,9.4 L11,4.8 L16.5,9.4 L16.5,18.5 L5.5,18.5 Z',
     'M3,10.5 L11,3.5 L19,10.5', 'M5.5,9 L5.5,18.5 L16.5,18.5 L16.5,9', 'M9.5,18 L9.5,13 L12.5,13 L12.5,18')
ikon('antrian', kotak(3.5, 4, 15, 5, 1.4), kotak(3.5, 4, 15, 5, 1.4), kotak(3.5, 12.6, 15, 5, 1.4), 'M6,20 L16,20')
_baju = 'M7,3.5 L3,7 L5.5,10.4 L6.5,9.6 L6.5,18.5 L15.5,18.5 L15.5,9.6 L16.5,10.4 L19,7 L15,3.5 C13.5,6.5 8.5,6.5 7,3.5 Z'
ikon('pola', _baju, _baju)
ikon('mockup', 'M4,17 L9,11 L12.5,14.5 L14.5,12.5 L18,16.5 L18,17 Z', kotak(3, 4, 16, 14, 2), 'M4,16 L9,10.5 L12.5,14 L14.5,12 L18.5,16', titik=((14.5, 8, 1.7),))
ikon('po', lingkar(11, 11, 3.6), 'M5,9 C7,3.5 15,3.5 17.5,8', 'M17.8,3.8 L17.6,8.4 L13,8', 'M17,13 C15,18.5 7,18.5 4.5,14', 'M4.2,18.2 L4.4,13.6 L9,14')
ikon('vector', 'M16,11 L19,14 L13,19 L12,16 Z', 'M5,16 C5,9 10,6 16,6', kotak(3, 15, 4, 4, .8), kotak(15, 4, 4, 4, .8), 'M16,11 L19,14 L13,19 L12,16 Z')
ikon('upscale', kotak(3.5, 11.5, 7, 7, 1.2), 'M12,3.5 L18.5,3.5 L18.5,10', 'M18,4 L11.5,10.5', kotak(3.5, 11.5, 7, 7, 1.2), 'M3.5,8 L3.5,3.5 L8,3.5', 'M18.5,14 L18.5,18.5 L14,18.5')
ikon('konversi', 'M13.5,4.5 L18,8 L13.5,11.5 Z M8.5,10.5 L4,14 L8.5,17.5 Z', 'M4,8 L17,8 L13.5,4.5', 'M18,14 L5,14 L8.5,17.5')
_awning = 'M3,8.5 L5,3.5 L17,3.5 L19,8.5 C17,11 15,11 13.6,8.8 C12,11 10,11 8.4,8.8 C7,11 5,11 3,8.5 Z'
ikon('toko', _awning, 'M4,10 L4,18.5 L18,18.5 L18,10', _awning, 'M9,18 L9,13.5 L13,13.5 L13,18')
ikon('tampilan', 'M11,3 C6.6,3 3,6.6 3,11 C3,15.4 6.6,19 11,19 Z', lingkar(11, 11, 8), 'M11,3 L11,19')
_lapor = 'M4,4.5 L18,4.5 C19,4.5 19.5,5 19.5,6 L19.5,14 C19.5,15 19,15.5 18,15.5 L10,15.5 L5.5,19 L6,15.5 L4,15.5 C3,15.5 2.5,15 2.5,14 L2.5,6 C2.5,5 3,4.5 4,4.5 Z'
ikon('lapor', _lapor, _lapor, 'M7,8.5 L15,8.5 M7,11.8 L12,11.8')
ikon('tentang', lingkar(11, 11, 8), lingkar(11, 11, 8), 'M11,10 L11,15', titik=((11, 6.8, 1.4),))

# ====================================================================== panel: papan kertas tergantung di dua pasak
for nama, warna in (('biasa', KERTAS), ('layar', '#FBFBF9')):
    tulis('panel-' + nama, 72, 72, sisi(0, 0, 66, 66, 6, 9, TINTA, 3), muka(0, 0, 66, 66, warna, 9, 3, False), slice_='22 24 24 22')
tulis('panel-pasak', 24, 24, pasak(11, 11, 10, 'hitam', 3), bulat(11, 11, 3.2, '#C9C5D1'))

# ====================================================================== kotakGambar: cetakan baju + empat pasak
for nama, warna, turun in (('diam', '#F6F0DF', 0), ('sentuh', '#F4FFC2', 0), ('tekan', '#EFFFA8', 3), ('mati', '#E8E5DE', 0)):
    tulis('kotak-' + nama, 56, 56,
          sisi(0, 0, 51, 51, 4, 9, TINTA if nama != 'mati' else '#8A867D', 2.5),
          muka(turun * .9, turun * .9, 51, 51, warna, 9, 2.5, False), slice_='16 18 18 16')
_cetak = ('M17,5 L4,14 L10,25 L15,22.6 L15,44 C15,45 16,46 17,46 L39,46 C40,46 41,45 41,44 L41,22.6 L46,25 L52,14 L39,5 '
          'C36,12 20,12 17,5 Z')
tulis('kotak-cetak', 56, 52,
      isi_(_cetak, TINTA), jepit('c', _cetak, geser(3.5, 4, isi_(_cetak, '#D8CBA8'))), garis(_cetak, TINTA, 2.5))
tulis('kotak-balok', 24, 24, balok(0, 0, 19, 19, 4, STABILO, 5, 2.5, kilat=False),
      garis('M9.5,5 L9.5,14 M5,9.5 L14,9.5', TINTA, 3))
tulis('kotak-pasak', 18, 18, pasak(8, 8, 7, UNGU, 2))
tulis('kotak-bingkai', 40, 40, sisi(0, 0, 36, 36, 4, 8, TINTA, 2), muka(0, 0, 36, 36, PUTIH, 8, 2, False), slice_='12 14 14 12')
tulis('kotak-fokus', 56, 56, cincin_fokus(kotak(3, 3, 50, 50, 12)), slice_='18 18 18 18')

# ====================================================================== jalur: pita label timbul
_pita = 'M1,1 L63,1 L57,8 L63,15.5 L57,23 L63,30 L1,30 L7,23 L1,15.5 L7,8 Z'
tulis('jalur', 64, 31, bentuk(_pita, '#26232D', 1.6, TINTA), garis('M9,4.4 L55,4.4', '#57515F', 1.4), slice_='10 14 10 14')

# ====================================================================== pemisah, lencana
tulis('pemisah', 14, 14, lubang_pasak(7, 6.6, 2.8, '#B9A97F', '#EFE6D2'))
tulis('lencana', 34, 28, sisi(0, 0, 30, 24, 3, 6, TINTA, 2), muka(0, 0, 30, 24, STABILO, 6, 2, False), slice_='10 14 10 12')

# ====================================================================== pesan: kartu berpenjepit + stempel
for nama, warna in (('biasa', PUTIH), ('masalah', '#FFF0EC')):
    b = [sisi(0, 0, 44, 44, 4, 7, TINTA, 2.5), muka(0, 0, 44, 44, warna, 7, 2.5, False)]
    if nama == 'masalah':
        b.append(jepit('g', kotak(1.25, 1.25, 41.5, 41.5, 5.75), isi_('M0,0 L9,0 L9,48 L0,48 Z', MASALAH)))
        b.append(garis(kotak(1.25, 1.25, 41.5, 41.5, 5.75), TINTA, 2.5))
    tulis('pesan-' + nama, 48, 48, *b, slice_='14 16 16 16')
tulis('pesan-penjepit', 32, 28, penjepit(1, 1, 29, 'hitam'))
tulis('pesan-cap', 40, 40, bentuk(lingkar(20, 20, 17.5), UNGU, 2.5), garis(lingkar(20, 20, 12.6), '#D9C2FF', 1.6, 1, '4 3'),
      garis('M12.5,20.5 L18,26 L28,14.5', TINTA, 4))
tulis('pesan-lepas', 22, 22, pasak(10, 10, 9, 'masalah', 2), garis('M6.6,6.6 L13.4,13.4 M13.4,6.6 L6.6,13.4', PUTIH, 2.4))

# ====================================================================== progres: balok jatuh mengisi rak
tulis('progres-rak', 60, 60,
      sisi(0, 0, 54, 54, 6, 9, TINTA, 3), muka(0, 0, 54, 54, '#E9DFC7', 9, 3, False), slice_='16 20 20 16')
tulis('progres-sekat', 20, 8, balok(0, 0, 18, 6, 1, '#26232D', 2, 1.6, kilat=False), slice_='3 6 3 6')
for nama, warna, kil in (('stabilo', STABILO, '#F4FFC2'), ('ungu', UNGU, '#D9C2FF'), ('pink', MERAH_MUDA, '#FFD3E7'),
                         ('biru', BIRU, '#CFF2FF'), ('mati', '#CBC7BD', '#E4E1D9')):
    tulis('progres-balok-' + nama, 44, 36, sisi(0, 0, 40, 32, 4, 6, TINTA, 2.5), muka(0, 0, 40, 32, warna, 6, 2.5, False),
          garis('M8,7 L22,7', kil, 2.2), slice_='11 15 15 11')
tulis('progres-label', 92, 48, sisi(0, 0, 86, 42, 5, 8, '#000000', 2.5), muka(0, 0, 86, 42, '#26232D', 8, 2.5, False),
      garis('M3,21 L83,21', TINTA, 1.6), garis('M3,22.6 L83,22.6', '#57515F', 1),
      bentuk(kotak(.2, 17.6, 4, 7.4, 1), '#8E8898', 1.2), bentuk(kotak(81.8, 17.6, 4, 7.4, 1), '#8E8898', 1.2))
tulis('progres-pasak', 18, 18, pasak(8, 8, 7, 'hitam', 2))

print('aset b-* selesai')

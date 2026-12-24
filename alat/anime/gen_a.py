"""Aset kontrol tema Anime (awalan a-): kulit hitam berlapis merah, gesper dan paku emas, bola voli.
    py -3.12 alat/anime/gen_a.py [font]"""
import math
import shutil
import sys
from pathlib import Path

from umum import *

AKAR = Path(__file__).resolve().parents[2]
TEPI = '#8C8A9C'


def lunak(d, turun=1.6, pekat=1.0):
    return ''.join(jalur(d, TINTA, TINTA, l, op=o * pekat, dy=turun * k) for k, l, o in ((1.6, 2.4, .05), (1.1, 1.0, .07), (.7, 0, .10)))


def utama():
    x, y, w, h = 4, 3.5, 72, 34
    iris = '20 32 20 34'
    luar = kotak(x, y, w, h, 9)
    def muka(nama, dasar, terang, lidah, teks_mati=False):
        t = ABU_GARIS if teks_mati else TINTA
        s = jalur(luar, lidah, t, 2)                                  # lapisan merah mengintip di bawah
        s += isi(kotak(x + 1, y + 1, w - 2, h - 6, 8), dasar)
        s += isi(kotak(x + 4, y + 2.6, w - 8, 6, 3), terang)
        s += gesper(63.5, 18.5, 11, 16, teks_mati)
        simpan(nama, 80, 44, s, slice_=iris)
    muka('a-utama-muka-diam', KULIT, KULIT_T, MERAH)
    muka('a-utama-muka-sentuh', MERAH, '#D2486B', ROSA)
    muka('a-utama-muka-tekan', MERAH_G, MERAH, KULIT_G)
    muka('a-utama-muka-mati', ABU, '#E8E6EC', '#C4C2CE', True)
    simpan('a-utama-bayang', 80, 44, lunak(luar, 1.8), slice_=iris)
    simpan('a-utama-bayang-rapat', 80, 44, lunak(luar, 2.2, 1.1), slice_=iris)
    simpan('a-utama-cincin', 22, 22, bola(11, 11, 9.4, 1.4))
    simpan('a-utama-cincin-mati', 22, 22, bola(11, 11, 9.4, 1.4, mati=True))
    simpan('a-utama-tudung-diam', 22, 22, isi(lingkar(11, 11, 1), PUTIH, .01))
    simpan('a-utama-tudung-sentuh', 22, 22, percik(18, 4.5, 4))
    simpan('a-utama-tudung-mati', 22, 22, isi(lingkar(11, 11, 1), PUTIH, .01))


def kecil():
    d = kotak(2, 2, 56, 26, 8)
    for nama, w, bawah, t in (('diam', KERTAS, ROSA, TINTA), ('sentuh', ROSA_M, MERAH, TINTA), ('tekan', ROSA, MERAH, TINTA), ('mati', '#ECEAF0', '#D3D1DB', ABU_GARIS)):
        s = jalur(d, bawah, t, 1.7) + isi(kotak(2.85, 2.85, 54.3, 21.2, 6.6), w)
        simpan(f'a-kecil-muka-{nama}', 60, 32, s, slice_='15 16 16 16')
    simpan('a-kecil-bayang', 60, 32, lunak(d, 1.2), slice_='15 16 16 16')


def fokus():
    c = lambda d: garis(d, PUTIH, 5) + garis(d, BIRU, 2.4)
    simpan('a-fokus', 42, 42, c(kotak(3, 3, 36, 36, 12)), slice_='19 19 19 19')
    simpan('a-fokus-bulat', 36, 36, c(lingkar(18, 18, 15)))
    simpan('a-chip-cincin', 44, 40, c(kotak(3, 1.5, 38, 36, 11)))
    simpan('a-angka-fokus', 126, 42, c(kotak(2.5, 2.5, 121, 37, 11)))


def chip():
    d = kotak(1.8, 1.8, 32.4, 26.4, 7)
    def muka(nama, w, bawah, t=TINTA, bay=True, terang=None, p=False, mati=False):
        s = (lunak(d, 1.2) if bay else '') + jalur(d, bawah, t, 1.7) + isi(kotak(2.65, 2.65, 30.7, 22, 5.6), w)
        if terang:
            s += isi(kotak(5, 3.6, 26, 3.6, 1.8), terang)
        if p:
            s += paku(31, 5, 2.6, mati)
        simpan(nama, 36, 32, s)
    muka('a-chip-muka-diam', KERTAS, '#DDD8E0')
    muka('a-chip-muka-sentuh', ROSA_M, ROSA)
    muka('a-chip-muka-tekan', ROSA, MERAH, bay=False)
    muka('a-chip-muka-aktif', KULIT, MERAH, terang=KULIT_T, p=True)
    muka('a-chip-muka-banyak', KULIT, MERAH, terang=KULIT_T, p=True)
    muka('a-chip-muka-mati', '#ECEAF0', '#D3D1DB', ABU_GARIS, bay=False)
    muka('a-chip-muka-mati-aktif', REDUP, REDUP, REDUP, bay=False, p=True, mati=True)
    simpan('a-rak', 60, 40, isi(kotak(0, 0, 60, 36, 10), TINTA, .08), slice_='19 20 20 20')
    simpan('a-rak-mati', 60, 40, isi(kotak(0, 0, 60, 36, 10), TINTA, .04), slice_='19 20 20 20')


def pilihan():
    s = jalur(kotak(1, 1, 46, 38, 10), KULIT, TINTA, 2) + garis('M12,3.6 L36,3.6', KULIT_T, 1.4)
    simpan('a-pilihan-rel', 48, 40, s, slice_='19 20 19 20')
    simpan('a-pilihan-rel-mati', 48, 40, jalur(kotak(1, 1, 46, 38, 10), '#E4E2E9', ABU_GARIS, 1.6), slice_='19 20 19 20')
    d = kotak(1, 1, 38, 28, 7)
    simpan('a-pilihan-balok', 40, 32, jalur(d, MERAH_G, TINTA, 1.6) + isi(kotak(1.8, 1.8, 36.4, 23.6, 6), MERAH) + isi(kotak(5, 3.4, 30, 3.6, 1.8), '#D2486B')
           + paku(6, 21.5, 1.9) + paku(34, 21.5, 1.9), slice_='15 17 16 17')
    simpan('a-pilihan-balok-mati', 40, 32, jalur(d, REDUP, REDUP, 1), slice_='15 17 16 17')
    simpan('a-pilihan-hantu', 40, 32, isi(d, KULIT_T), slice_='15 17 16 17')
    simpan('a-pilihan-hantu-tekan', 40, 32, isi(d, KULIT_G), slice_='15 17 16 17')


def centang():
    for nama, w, t, dalam in (('diam', KERTAS, TINTA, '#E4DFE7'), ('sentuh', ROSA_M, MERAH, ROSA), ('mati', '#ECEAF0', ABU_GARIS, ABU)):
        simpan(f'a-lubang-{nama}', 30, 30, jalur(lingkar(15, 15, 11.4), w, t, 2) + garis('M7.5,12 C9,8.4 12,6.6 15.5,6.8', dalam, 2.2))
    simpan('a-centang-pasak', 36, 36, bola(18, 18, 12.6, 1.9) + percik(29.5, 7, 5.4, EMAS, TINTA, 1))
    simpan('a-centang-pasak-mati', 36, 36, bola(18, 18, 12.6, 1.9, mati=True))


def slider():
    simpan('a-slider-rel', 30, 16, jalur(kotak(1, 1, 28, 14, 5), KULIT, TINTA, 1.8), slice_='6 9 6 9')
    simpan('a-slider-rel-mati', 30, 16, jalur(kotak(1, 1, 28, 14, 5), '#D3D1DB', ABU_GARIS, 1.6), slice_='6 9 6 9')
    simpan('a-slider-isi', 20, 8, isi(kotak(0, 0, 20, 8, 3), ROSA), slice_='3 6 3 6')
    simpan('a-slider-takik', 12, 9, isi(lingkar(6, 4.5, 1.7), EMAS_G) + isi(lingkar(5.7, 4.1, 1.2), EMAS))
    simpan('a-knop-bayang', 34, 36, bayang(lingkar(17, 17, 11.6), 1, 1.6, 1.8, 1.6))
    for nama, w, t in (('diam', KERTAS, TINTA), ('sentuh', ROSA, TINTA), ('mati', '#ECEAF0', ABU_GARIS)):
        simpan(f'a-knop-{nama}', 30, 30, jalur(lingkar(15, 15, 13), w, t, 1.8))
    simpan('a-knop-tanda', 30, 30, bola(15, 15, 10, 1.3))
    simpan('a-knop-tanda-mati', 30, 30, bola(15, 15, 10, 1.3, mati=True))


def isian():
    d = kotak(1, 1, 46, 32, 7)
    for nama, w, t, tb in (('diam', KERTAS, TEPI, 1.6), ('sentuh', PUTIH, TINTA, 1.9), ('mati', '#ECEAF0', '#C6C4D0', 1.5)):
        simpan(f'a-isian-{nama}', 48, 34, jalur(d, w, t, tb), slice_='14 16 14 16')
    simpan('a-isian-garis', 24, 8, garis('M3,3.5 L21,3.5', MERAH, 2.8), slice_='3 6 3 6')
    simpan('a-isian-pasak', 16, 16, percik(8, 8, 7, EMAS, TINTA, 1.1))


def turun():
    d = kotak(1, 1, 58, 29, 7)
    for nama, w, t, tb in (('diam', KERTAS, TEPI, 1.6), ('sentuh', PUTIH, TINTA, 1.9), ('aktif', PUTIH, TINTA, 2.3), ('mati', '#ECEAF0', '#C6C4D0', 1.5)):
        simpan(f'a-laci-muka-{nama}', 60, 34, jalur(d, w, t, tb), slice_='15 18 16 18')
    simpan('a-laci-bayang', 60, 34, lunak(d, 1.2), slice_='15 18 16 18')
    for nama, w, t, c, buka in (('', KULIT, EMAS, PUTIH, False), ('-aktif', MERAH, EMAS, PUTIH, True), ('-mati', ABU, ABU_GARIS, REDUP, False)):
        p = 'M10,9.5 L14,13.6 L18,9.5' if not buka else 'M10,13.4 L14,9.2 L18,13.4'
        k = kotak(4.5, 2, 19, 19, 5)
        luar = TINTA if nama != '-mati' else ABU_GARIS
        simpan(f'a-gagang{nama}', 28, 24, garis(k, luar, 3.6) + jalur(k, w, t, 1.7) + garis(p, c, 2.3))
    k = kotak(5, 4, 38, 37, 9)
    simpan('a-daftar', 48, 48, bayang(k, 1.5, 2, 1.7, 1.3) + jalur(k, KERTAS, TINTA, 2.4), slice_='18 20 20 20')
    simpan('a-daftar-sorot', 30, 30, isi(kotak(0, 0, 30, 28, 6), ROSA_M), slice_='11 11 11 11')
    simpan('a-daftar-tanda', 16, 16, bola(8, 8, 6.6, 1.1))


def angka():
    d = kotak(1, 1, 116, 31, 7)
    for nama, w, t, tb in (('diam', KERTAS, TEPI, 1.6), ('sentuh', PUTIH, TINTA, 1.9), ('mati', '#ECEAF0', '#C6C4D0', 1.5)):
        simpan(f'a-angka-{nama}', 118, 34, jalur(d, w, t, tb))
    simpan('a-angka-nyala', 118, 34, garis(d, MERAH, 2.4))
    simpan('a-angka-daun', 118, 34, isi(kotak(31, 4, 56, 25, 4), KERTAS))
    for sisi, plus, dasar, terang in (('kiri', False, KULIT, KULIT_T), ('kanan', True, MERAH, '#D2486B')):
        for ak, w, tr, t, c in (('', dasar, terang, TINTA, PUTIH), ('-mati', '#D3D1DB', '#E4E2E9', ABU_GARIS, REDUP)):
            s = jalur(kotak(3, 3, 21, 21, 5), w, t, 1.5) + isi(kotak(5, 4.6, 17, 3.4, 1.7), tr) + garis('M9.4,14 L17.6,14', c, 2.4)
            simpan(f'a-angka-takik-{sisi}{ak}', 28, 28, s + (garis('M13.5,9.9 L13.5,18.1', c, 2.4) if plus else ''))


def info():
    # gelembung ucapan komik
    g = ('M12,2.6 C17.6,2.6 21.4,6.2 21.4,11 C21.4,15.8 17.6,19.4 12,19.4 C11,19.4 10,19.3 9.1,19 L3.6,21.6 L5.4,16.9 C3.6,15.4 2.6,13.3 2.6,11 C2.6,6.2 6.4,2.6 12,2.6 Z')
    for nama, w, t, c in (('diam', ROSA, TINTA, TINTA), ('sentuh', EMAS, TINTA, TINTA), ('tekan', MERAH, TINTA, PUTIH), ('aktif', KULIT, TINTA, PUTIH), ('mati', ABU, ABU_GARIS, REDUP)):
        simpan(f'a-info-{nama}', 24, 24, jalur(g, w, t, 1.6) + isi(lingkar(12, 6.9, 1.55), c) + garis('M12,10.8 L12,15', c, 2.6))
    k = kotak(5, 5, 38, 35, 9)
    simpan('a-tag', 48, 48, bayang(k, 1.6, 2, 2.1, 1.3) + jalur(k, KERTAS, TINTA, 2.4), slice_='19 21 21 19')
    simpan('a-tag-tali', 22, 18, isi('M3,18 L13,5 L19,18 Z', KERTAS) + garis('M3,17 L13,5 L19,17', TINTA, 2.4))


def baju():
    kaos = 'M26,13 C28,19 44,19 46,13 L58,18 C62,22 64,27 65,31 L55,36 L52,31 L52,58 C52,60 51,61 49,61 L23,61 C21,61 20,60 20,58 L20,31 L17,36 L7,31 C8,27 10,22 14,18 Z'
    s = bayang(kaos, 1, 2.4, 2.4, 1.4) + jalur(kaos, KULIT, TINTA, 2.6) + isi('M9.4,29.8 L16.6,33.6 L19.6,28 L19.6,20 L14.8,19.6 C12.4,22.4 10.6,26 9.4,29.8 Z', KULIT_T)
    s += isi('M26.6,15 C29,20.6 43,20.6 45.4,15 L46.4,14.6 C44,23.6 28,23.6 25.6,14.6 Z', MERAH) + isi(kotak(21.2, 55.4, 29.6, 4.4, 1), MERAH)
    s += bola(36, 39, 10.5, 1.6) + paku(24.5, 50.5) + paku(47.5, 50.5) + percik(57, 13, 6, EMAS, TINTA, 1.2)
    simpan('baju-anime', 72, 72, s, folder=ASET.parent)
    shutil.copy(ASET.parent / 'baju-anime.svg', AKAR / 'assets/tema/baju-anime.svg')


def font():
    """IvyAnime: huruf judul miring bertenaga, ujung terpotong seperti tulisan sampul komik"""
    sys.path.insert(0, str(AKAR / 'alat'))
    import mesin_font as M
    import numpy as np
    import cv2

    def kuas(im, huruf, goresan, ox, oy, acak):
        r = 74 if huruf.isdigit() else 70 if not huruf.isalpha() else 82
        # pena pipih miring: goresan tegak tebal, mendatar sedikit lebih tipis, ujung tajam
        pena = np.array([(-r, r * .62), (-r * .55, -r * .8), (r, -r * .62), (r * .55, r * .8)])
        for s in goresan:
            p = [(x + (700 - y) * .17, y) for x, y in M.urai(s, 5)]
            for a, b in zip(p, p[1:] or p):
                q = np.concatenate([pena + a, pena + b]) + (ox, oy)
                cv2.fillConvexPoly(im, cv2.convexHull(q.astype(np.int32)), 255)
        return M.halus(im, 3)

    M.KUAS['IvyAnime'] = (kuas, 82, 34)
    for f in (AKAR / 'desain-tema/font', AKAR / 'assets/tema'):
        j = M.buat('IvyAnime', f)
    print('font', j.stat().st_size // 1024, 'KB')


if __name__ == '__main__':
    for f in (utama, kecil, fokus, chip, pilihan, centang, slider, isian, turun, angka, info, baju):
        f()
    if 'font' in sys.argv:
        font()
    print('a-*:', len(list(ASET.glob('a-*.svg'))), 'dari', len(list((AKAR / 'desain-tema/stiker/aset').glob('a-*.svg'))))

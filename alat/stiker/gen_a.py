"""Aset grup A tema Stiker (awalan a-), baju-stiker.svg, dan font IvyStiker.
    py -3.12 alat/stiker/gen_a.py          (aset + baju)
    py -3.12 alat/stiker/gen_a.py font     (juga membuat ulang IvyStiker.ttf saja)
"""
import random
import shutil
import sys
from pathlib import Path

from umum import *

AKAR = Path(__file__).resolve().parents[2]
GARIS_HALUS = '#C4C3D4'     # tepi kontrol diam (terbaca di putih dan permen)
TIPIS = dict(putih=2.2, garis=1.5, turun=1.4)


def lunak(d, turun=1.6, pekat=1.0):
    """bayangan lembut tanpa tepi putih (untuk pil datar)"""
    return ''.join(jalur(d, TINTA, TINTA, lebar, op=op * pekat, dy=turun * k)
                   for k, lebar, op in ((1.6, 2.4, .035), (1.1, 1.0, .05), (.7, 0, .07)))


def pil(x, y, w, h, isi_=PUTIH, tepi=GARIS_HALUS, tebal=1.5, r=None):
    r = h / 2 if r is None else r
    return jalur(kotak(x, y, w, h, r), isi_, tepi, tebal)


# ---------------- tombol utama: stiker pink 80x44 (9-slice) ----------------
UX, UY, UW, UH = 5.5, 4.5, 69, 32
IRIS = '21 27 22 24'              # badan + bayangan harus muat di 80x44


def utama_muka(nama, warna, tinta, lipat=False, mati=False, gelap=False):
    r = UH / 2
    if not lipat:
        d = kotak(UX, UY, UW, UH, r)
    else:
        a, b, c, e = UX, UY, UX + UW, UY + UH
        k = r * .4477
        d = (f'M{a + r},{b} L{c - r},{b} C{c - k},{b} {c},{b + k} {c},{b + r} '        # kanan atas
             f'C{c},{b + r + 2} {c - .5},{b + r + 4} {c - 1.5},{b + r + 5} '
             f'L{c - 16},{e - .5} C{c - 17},{e} {c - 18},{e} {c - 20},{e} '
             f'L{a + r},{e} C{a + k},{e} {a},{e - k} {a},{e - r} C{a},{b + k} {a + k},{b} {a + r},{b} Z')
    s = tepi_putih(d, 2.8, 1.8) + jalur(d, warna, tinta, 1.8)
    if not mati:
        s += garis(f'M{UX + 6},{UY + 14} C{UX + 7},{UY + 8} {UX + 11},{UY + 5} {UX + 17},{UY + 4.6}', PUTIH, 2.6, .8)
    if lipat:
        c, e = UX + UW, UY + UH
        lid = f'M{c - 1.5},{e - 11.5} C{c - 8},{e - 14} {c - 14},{e - 13} {c - 17},{e - 14} C{c - 15.5},{e - 10} {c - 17},{e - 5} {c - 16},{e - .5} Z'
        s += jalur(lid, TINTA, TINTA, 3, op=.16, dy=1.6)
        s += jalur(lid, '#FDE3EF', TINTA, 1.5)
    simpan(nama, 80, 44, s, slice_=IRIS)


def utama():
    utama_muka('a-utama-muka-diam', PINK_PEKAT, TINTA)
    utama_muka('a-utama-muka-sentuh', PINK_PEKAT, TINTA, lipat=True)
    utama_muka('a-utama-muka-tekan', '#B81F69', TINTA)
    utama_muka('a-utama-muka-mati', ABU, ABU_GARIS, mati=True)
    d = kotak(UX, UY, UW, UH, UH / 2)
    simpan('a-utama-bayang', 80, 44, bayang(d, 2.8, 1.8, 1.2, 1.1), slice_=IRIS)
    simpan('a-utama-bayang-rapat', 80, 44, bayang(d, 2.8, 1.8, 1.5), slice_=IRIS)
    # bintang kecil di kiri tulisan (badan = cincin, muka = tudung), kanvas 22
    b = bintang(11, 11.6, 9.6, .6)
    simpan('a-utama-cincin', 22, 22, tepi_putih(b, 1.2, 1.3) + jalur(b, KUNING, TINTA, 1.3))
    simpan('a-utama-cincin-mati', 22, 22, tepi_putih(b, 1.2, 1.3) + jalur(b, '#C9C8D4', ABU_GARIS, 1.3))
    simpan('a-utama-tudung-diam', 22, 22, wajah(11, 11.4, .72))
    simpan('a-utama-tudung-sentuh', 22, 22, wajah(11, 11.2, .72, mulut='lebar', mata='senang'))
    simpan('a-utama-tudung-mati', 22, 22, wajah(11, 11.4, .72, mulut='datar', mata='tutup', pipi=False, warna=REDUP))


# ---------------- tombol kecil: pil putih 60x32 ----------------
def kecil():
    d = kotak(2, 2, 56, 26, 13)
    for nama, w, t, tb in (('diam', PUTIH, GARIS_HALUS, 1.5), ('sentuh', PUTIH, TINTA, 1.8),
                           ('tekan', '#E4E3EE', TINTA, 1.8), ('mati', '#E9E9EF', '#C9C8D4', 1.5)):
        simpan(f'a-kecil-muka-{nama}', 60, 32, jalur(d, w, t, tb), slice_='15 16 16 16')
    simpan('a-kecil-bayang', 60, 32, lunak(d), slice_='15 16 16 16')


# ---------------- cincin fokus ----------------
def fokus():
    def cincin(w, h, d):
        return garis(d, PUTIH, 5) + garis(d, TINTA, 2.2)
    d = kotak(3, 3, 36, 36, 17)
    simpan('a-fokus', 42, 42, cincin(42, 42, d), slice_='19 19 19 19')
    simpan('a-fokus-bulat', 36, 36, cincin(36, 36, lingkar(18, 18, 15)))
    simpan('a-chip-cincin', 44, 40, cincin(44, 40, kotak(3, 1.5, 38, 36, 17)))
    simpan('a-angka-fokus', 126, 42, cincin(126, 42, kotak(2.5, 2.5, 121, 37, 15)))


# ---------------- chip ukuran 36x32 ----------------
def chip():
    d = kotak(1.5, 1.5, 33, 27, 13.5)
    def muka(nama, w, t, tb=1.5, bay=True, kil=False):
        s = (lunak(d, 1.4) if bay else '') + jalur(d, w, t, tb)
        if kil:
            s += kilau(8, 8, 3.4, .75)
        simpan(nama, 36, 32, s)
    muka('a-chip-muka-diam', PUTIH, GARIS_HALUS)
    muka('a-chip-muka-sentuh', PUTIH, TINTA, 1.8)
    muka('a-chip-muka-tekan', '#E4E3EE', TINTA, 1.8, bay=False)
    muka('a-chip-muka-aktif', TINTA, TINTA, kil=True)
    muka('a-chip-muka-banyak', TINTA, TINTA, kil=True)
    muka('a-chip-muka-mati', '#E9E9EF', '#C9C8D4', bay=False)
    muka('a-chip-muka-mati-aktif', REDUP, REDUP, bay=False)
    simpan('a-rak', 60, 40, isi(kotak(0, 0, 60, 36, 18), TINTA, .07), slice_='19 20 20 20')
    simpan('a-rak-mati', 60, 40, isi(kotak(0, 0, 60, 36, 18), TINTA, .04), slice_='19 20 20 20')


# ---------------- pilihan: rak susu + pil tinta ----------------
def pilihan():
    for nama, w, t in (('rel', SUSU, GARIS_HALUS), ('rel-mati', '#ECECF1', '#D3D2DE')):
        simpan(f'a-pilihan-{nama}', 48, 40, jalur(kotak(.8, .8, 46.4, 38.4, 19.2), w, t, 1.5), slice_='19 20 19 20')
    d = kotak(.5, .5, 39, 29, 14.5)
    simpan('a-pilihan-balok', 40, 32, lunak(d, 1, 1.4) + jalur(d, TINTA, TINTA, 1) + kilau(8, 7.5, 3.4, .7), slice_='15 17 16 17')
    simpan('a-pilihan-balok-mati', 40, 32, jalur(d, REDUP, REDUP, 1), slice_='15 17 16 17')
    simpan('a-pilihan-hantu', 40, 32, jalur(kotak(1, 1, 38, 28, 14), PUTIH, GARIS_HALUS, 1.5), slice_='15 17 16 17')
    simpan('a-pilihan-hantu-tekan', 40, 32, jalur(kotak(1, 1, 38, 28, 14), '#DEDDE9', TINTA, 1.5), slice_='15 17 16 17')


# ---------------- centang: tempat stiker + bintang emas ----------------
def centang():
    def tempat(nama, w, t, hantu=False):
        s = isi(lingkar(15, 15, 13), w) + garis(lingkar(15, 15, 12.4), t, 1.8, putus='4.2 3.6')
        if hantu:
            s += isi(bintang(15, 15.6, 8.4, .6), EMAS, .4)
        simpan(nama, 30, 30, s)
    tempat('a-lubang-diam', PUTIH, '#8B89A0')
    tempat('a-lubang-sentuh', PUTIH, TINTA, hantu=True)
    tempat('a-lubang-mati', '#E9E9EF', '#B5B4C3')
    b = bintang(18, 18.3, 14.2, .6)
    simpan('a-centang-pasak', 36, 36, stiker(b, EMAS, putih=2.2, garis=1.6, turun=1.3) + kilau(14.5, 14, 2.6) + wajah(18, 18.6, .88))
    simpan('a-centang-pasak-mati', 36, 36, stiker(b, '#C9C8D4', putih=2.2, garis=1.6, turun=1.3, tinta=ABU_GARIS) + wajah(18, 18.6, .88, mata='tutup', mulut='datar', pipi=False, warna=REDUP))


# ---------------- slider: pita ukur + kancing ----------------
def slider():
    for nama, w, t in (('rel', KUNING, TINTA), ('rel-mati', ABU, ABU_GARIS)):
        simpan(f'a-slider-{nama}', 30, 16, jalur(kotak(.8, .8, 28.4, 14.4, 5), w, t, 1.6), slice_='6 9 6 9')
    simpan('a-slider-isi', 20, 6, isi(kotak(0, 0, 20, 6, 3), PINK), slice_='3 6 3 6')
    simpan('a-slider-takik', 12, 9, garis('M1,.5 L1,6.5', TINTA, 1.3) + garis('M7,.5 L7,3.8', TINTA, 1.1))
    d = lingkar(15, 15, 11.6)
    simpan('a-knop-bayang', 34, 36, bayang(lingkar(17, 17, 11.6), 2.2, 1.6, 1.8, 1.3))
    for nama, w, t in (('diam', BIRU, TINTA), ('sentuh', PINK, TINTA), ('mati', '#C9C8D4', ABU_GARIS)):
        simpan(f'a-knop-{nama}', 30, 30, tepi_putih(d, 2.2, 1.6) + jalur(d, w, t, 1.6)
               + garis(lingkar(15, 15, 8.9), PUTIH, 1.1, .75) + kilau(8.8, 9, 2.6))
    lubang = lambda w: isi(lingkar(12.4, 9.6, 1.25), w) + isi(lingkar(17.6, 9.6, 1.25), w) + garis('M12.4,9.6 L17.6,9.6', w, 1)
    simpan('a-knop-tanda', 30, 30, lubang(TINTA) + wajah(15, 14.8, .9))
    simpan('a-knop-tanda-mati', 30, 30, lubang(REDUP) + wajah(15, 14.8, .9, mata='tutup', mulut='datar', pipi=False, warna=REDUP))


# ---------------- isian ----------------
def isian():
    d = kotak(1, 1, 46, 32, 12)
    for nama, w, t, tb in (('diam', PUTIH, GARIS_HALUS, 1.5), ('sentuh', PUTIH, TINTA, 1.8), ('mati', '#E9E9EF', '#C9C8D4', 1.5)):
        simpan(f'a-isian-{nama}', 48, 34, jalur(d, w, t, tb), slice_='14 16 14 16')
    # jahitan jelujur pink di dasar saat fokus, di atas garis tinta
    simpan('a-isian-garis', 24, 8, garis('M3,3.5 L21,3.5', PINK_PEKAT, 2.6), slice_='3 6 3 6')
    b = bintang(8, 8.3, 6.4, .62)
    simpan('a-isian-pasak', 16, 16, tepi_putih(b, 1.1, 1.3) + jalur(b, EMAS, TINTA, 1.3))


# ---------------- pilihan turun ----------------
def turun():
    d = kotak(1, 1, 58, 29, 12)
    for nama, w, t, tb in (('diam', PUTIH, GARIS_HALUS, 1.5), ('sentuh', PUTIH, TINTA, 1.8),
                           ('aktif', PUTIH, TINTA, 2.2), ('mati', '#E9E9EF', '#C9C8D4', 1.5)):
        simpan(f'a-laci-muka-{nama}', 60, 34, jalur(d, w, t, tb), slice_='15 18 16 18')
    simpan('a-laci-bayang', 60, 34, lunak(d), slice_='15 18 16 18')
    for nama, w, t, buka in (('', LIMAU, TINTA, False), ('-aktif', PINK, TINTA, True), ('-mati', ABU, ABU_GARIS, False)):
        c = 'M9.5,9.5 L14,14 L18.5,9.5' if not buka else 'M9.5,13 L14,8.5 L18.5,13'
        simpan(f'a-gagang{nama}', 28, 24, jalur(lingkar(14, 11.4, 9.4), w, t, 1.5) + garis(c, t, 2.2))
    k = kotak(5, 4, 38, 37, 14)
    simpan('a-daftar', 48, 48, bayang(k, 1.5, 2, 1.7, 1.2) + tepi_putih(k, 1.8, 2) + jalur(k, PUTIH, TINTA, 2), slice_='18 20 20 20')
    simpan('a-daftar-sorot', 30, 30, isi(kotak(0, 0, 30, 28, 10), '#E2F9B5'), slice_='11 11 11 11')
    b = bintang(8, 8.4, 6.6, .62)
    simpan('a-daftar-tanda', 16, 16, jalur(b, EMAS, TINTA, 1.3))


# ---------------- angka 118x34 ----------------
def angka():
    d = kotak(1, 1, 116, 31, 12)
    def tombol(cx, plus, w, t):
        s = jalur(lingkar(cx, 16.5, 11), w, w, 1) + garis(f'M{cx - 4.5},16.5 L{cx + 4.5},16.5', t, 2.4)
        if plus:
            s += garis(f'M{cx},12 L{cx},21', t, 2.4)
        return s
    for nama, w, t, tb in (('diam', PUTIH, GARIS_HALUS, 1.5), ('sentuh', PUTIH, TINTA, 1.8), ('mati', '#E9E9EF', '#C9C8D4', 1.5)):
        simpan(f'a-angka-{nama}', 118, 34, jalur(d, w, t, tb))
    simpan('a-angka-nyala', 118, 34, garis(d, TINTA, 2.2))
    simpan('a-angka-daun', 118, 34, isi(kotak(31, 4, 56, 25, 4), PUTIH))
    for sisi, plus, warna in (('kiri', False, '#FFD7E9'), ('kanan', True, '#D5F8C1')):
        cx = 14
        def satu(w, t):
            s = isi(lingkar(14, 14, 11.5), w) + garis('M9.5,14 L18.5,14', t, 2.4)
            return s + (garis('M14,9.5 L14,18.5', t, 2.4) if plus else '')
        simpan(f'a-angka-takik-{sisi}', 28, 28, satu(warna, TINTA))
        simpan(f'a-angka-takik-{sisi}-mati', 28, 28, satu('#DADAE3', REDUP))


# ---------------- info: gelembung stiker "i" ----------------
def info():
    g = ('M12,3.4 C17.2,3.4 20.8,6.8 20.8,11.4 C20.8,16 17.2,19.4 12,19.4 C10.8,19.4 9.7,19.2 8.7,18.9 '
         'C7.4,20.2 5.6,21 3.9,20.8 C5,19.6 5.4,18.2 5.3,16.8 C3.9,15.4 3.2,13.5 3.2,11.4 C3.2,6.8 6.8,3.4 12,3.4 Z')
    for nama, w, t, hrf in (('diam', KUNING, TINTA, TINTA), ('sentuh', BIRU, TINTA, TINTA), ('tekan', UNGU, TINTA, TINTA),
                            ('aktif', TINTA, TINTA, PUTIH), ('mati', ABU, ABU_GARIS, REDUP)):
        simpan(f'a-info-{nama}', 24, 24, stiker(g, w, putih=1.5, garis=1.4, turun=.4, tinta=t)
               + isi(lingkar(12, 7.6, 1.55), hrf) + garis('M12,11.2 L12,15.2', hrf, 2.6))
    k = kotak(5, 5, 38, 35, 13)
    simpan('a-tag', 48, 48, bayang(k, 1.6, 2, 2.1, 1.2) + tepi_putih(k, 2, 2) + jalur(k, PUTIH, TINTA, 2), slice_='19 21 21 19')
    ekor = 'M2,18 C6,15 9,10 11,7 C13,10 16,15 20,18 Z'
    simpan('a-tag-tali', 22, 18, isi(ekor, PUTIH) + garis('M2,17.2 C6,15 9,10 11,7 C13,10 16,15 20,17.2', TINTA, 2))


# ---------------- baju: stiker kaos bergaris bermuka 72x72 ----------------
def baju():
    kaos = ('M26,13 C28,19 44,19 46,13 L58,18 C62,22 64,27 65,31 L55,36 L52,31 L52,56 C52,59 50,60 47,60 '
            'L25,60 C22,60 20,59 20,56 L20,31 L17,36 L7,31 C8,27 10,22 14,18 Z')
    s = stiker(kaos, BIRU, putih=4, garis=2.4, turun=2.4)
    for y in (25, 49):
        s += isi(kotak(21.2, y, 29.6, 5.4), PUTIH)
    s += garis('M26,13 C28,19 44,19 46,13', TINTA, 2.4) + garis('M20,31 L20,23', TINTA, 2) + garis('M52,31 L52,23', TINTA, 2)
    s += kilau(15, 26, 4) + wajah(36, 38, 1.55)
    simpan('baju-stiker', 72, 72, s, folder=ASET.parent)
    shutil.copy(ASET.parent / 'baju-stiker.svg', AKAR / 'assets/tema/baju-stiker.svg')


# ---------------- font IvyStiker: huruf balon gembul ----------------
def font():
    sys.path.insert(0, str(AKAR / 'alat'))
    import mesin_font as M

    def kuas_stiker(im, huruf, goresan, ox, oy, acak):
        angka_ = not huruf.isalpha()
        r = 76 if huruf in '0123456789' else 70 if angka_ else 90
        for s in goresan:
            pts = M.urai(s, 5)
            for x, y in pts:
                # sedikit lebih gembul di bawah, seperti balon berisi
                M.bulat(im, x + ox, y + oy, r + (8 * max(0, min(1, y / 700)) if not angka_ else 0))
        return M.halus(im, 7)

    M.KUAS['IvyStiker'] = (kuas_stiker, 90, 26)
    for folder in (AKAR / 'desain-tema/font', AKAR / 'assets/tema'):
        j = M.buat('IvyStiker', folder)
    print('font', j.stat().st_size // 1024, 'KB')


if __name__ == '__main__':
    for f in (utama, kecil, fokus, chip, pilihan, centang, slider, isian, turun, angka, info, baju):
        f()
    if 'font' in sys.argv:
        font()
    print('a-*:', len(list(ASET.glob('a-*.svg'))), 'aset')

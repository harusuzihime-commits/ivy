"""Aset grup A tema Pinguin Liburan (awalan a-) + baju-liburan.svg. Jalankan: py -3.12 alat/liburan/gen_a.py"""
import shutil
from pathlib import Path
from umum import *
from umum import ASET

AKAR = Path(__file__).resolve().parents[2]
PUDAR = '#8B8E9C'          # garis benda mati


def L(*titik):
    return poli(list(titik), False)


def lembut(d, dy=2.5, lebar=3, kuat=1.0):
    """bayangan lembut ukuran kontrol (lebih rapat daripada benda besar)"""
    out = ''
    for tambah, op in ((5, .03), (2.5, .045), (0, .075)):
        out += (f'<g transform="translate(0,{n(dy)})"><path d="{d}" fill="{TINTA}" stroke="{TINTA}" stroke-width="{n(lebar + tambah)}" '
                f'stroke-linejoin="round" opacity="{n(op * kuat)}"/></g>')
    return '', out


def keping(d, warna, g=2.2, t=1.5, dy=2.5, garis_=TINTA, kuat=1.0):
    """benda ukuran kontrol: bayangan + tepi putih + garis tinta + isi"""
    b = []
    if dy is not None:
        b.append(lembut(d, dy, g + 2 * t - 1, kuat))
    if t:
        b.append(tepi(d, g + 2 * t))
    b.append(bentuk(d, warna, g, garis_))
    return susun(*b)


# ---------- fokus ----------
tulis('a-fokus', 40, 40, cincin_fokus(kotak(3, 3, 34, 34, 11)), sl='14 14 14 14')
tulis('a-fokus-bulat', 36, 36, cincin_fokus(lingkar(18, 18, 15)))


# ---------- tombol utama: boarding pass ----------
def tiket_badan(y=3, h=32):
    """badan tiket 48 x 40 (9-slice): kiri membulat bertakik, kanan lurus (sambungan sobek)"""
    a, b, m = 3, y + h, y + h / 2
    tepi_kiri = (f'L{n(a + 8)},{n(b)} C{n(a + 3)},{n(b)} {a},{n(b - 3)} {a},{n(b - 8)} L{a},{n(m + 5)} '
                 f'C{n(a + 3)},{n(m + 5)} {n(a + 5.5)},{n(m + 3)} {n(a + 5.5)},{n(m)} C{n(a + 5.5)},{n(m - 3)} {n(a + 3)},{n(m - 5)} {a},{n(m - 5)} '
                 f'L{a},{n(y + 8)} C{a},{n(y + 3)} {n(a + 3)},{n(y)} {n(a + 8)},{n(y)}')
    buka = f'M48,{n(b)} {tepi_kiri} L48,{n(y)}'
    return buka, buka + ' Z'


def stub(y=3, h=32):
    """potongan kanan 32 x 40: kiri lurus, kanan membulat bertakik"""
    b, m, c = y + h, y + h / 2, 29
    return (f'M1,{n(y)} L{n(c - 8)},{n(y)} C{n(c - 3)},{n(y)} {c},{n(y + 3)} {c},{n(y + 8)} L{c},{n(m - 5)} '
            f'C{n(c - 3)},{n(m - 5)} {n(c - 5.5)},{n(m - 3)} {n(c - 5.5)},{n(m)} C{n(c - 5.5)},{n(m + 3)} {n(c - 3)},{n(m + 5)} {c},{n(m + 5)} '
            f'L{c},{n(b - 8)} C{c},{n(b - 3)} {n(c - 3)},{n(b)} {n(c - 8)},{n(b)} L1,{n(b)} Z')


buka, tutup = tiket_badan()
for nama, warna, g_ in (('diam', JINGGA, TINTA), ('sentuh', '#FF7440', TINTA), ('tekan', '#E2541F', TINTA), ('mati', ABU, PUDAR)):
    b = [tepi(tutup, 5.6), isi_(tutup, warna), garis(buka, g_, 2.4, ujung='butt')]
    if nama != 'mati':
        b.append(garis('M12,7 L48,7', PUTIH, 1.4, .4, ujung='butt'))
    b.append(garis('M46.9,6 L46.9,34', g_, 2.2, putus='3 3.2', ujung='butt'))   # tepi sobekan
    tulis(f'a-utama-muka-{nama}', 48, 40, *b, sl='14 14 14 14')
    s = stub()
    batang, x = [], 8.0
    for i, lb in enumerate((2.2, 1, 1, 2.8, 1, 1.8)):
        batang.append(isi_(kotak(x, 10, lb, 18), TINTA if nama != 'mati' else PUDAR))
        x += lb + 1.35
    tulis(f'a-utama-stub-{nama}', 32, 40, lembut(s, 2.5, 3, .8), tepi(s, 5.6), bentuk(s, warna, 2.4, g_),
          garis('M1,5 L1,33', warna, 2.8, ujung='butt'), garis('M1,6 L1,33', g_, 2.2, putus='3 3.2', ujung='butt'), *batang)
for nama, dy, kuat in (('', 3.5, 1.1), ('-rapat', 1, .9), ('-mati', 1.5, .5)):
    tulis(f'a-utama-bayang{nama}', 48, 44, lembut(kotak(3, 3, 42, 32, 8), dy, 3, kuat), sl='16 16 16 16')

# ---------- tombol kecil: pil putih ----------
for nama, warna, g_ in (('diam', PUTIH, TINTA), ('sentuh', '#E3F3FE', TINTA), ('tekan', KUNING, TINTA), ('mati', ABU_MUDA, PUDAR)):
    d = kotak(2.5, 2.5, 35, 24, 12)
    tulis(f'a-kecil-muka-{nama}', 40, 30, tepi(d, 4.6), bentuk(d, warna, 2, g_), sl='14 16 14 16')
tulis('a-kecil-bayang', 40, 32, lembut(kotak(2.5, 2.5, 35, 24, 12), 3, 3), sl='15 18 15 18')
tulis('a-kecil-bayang-mati', 40, 32, lembut(kotak(2.5, 2.5, 35, 24, 12), 1.5, 3, .5), sl='15 18 15 18')


# ---------- ukuran: kursi pesawat dilihat dari atas ----------
def kursi(warna, lengan, sandaran, g_=TINTA, dy=1.8):
    tangan = [kotak(1.8, 12, 6, 16, 3), kotak(28.2, 12, 6, 16, 3)]
    badan = ('M5.5,9 C5.5,4 9,2 13,2 L23,2 C27,2 30.5,4 30.5,9 L30.5,25 C30.5,28.5 28,30.5 24.5,30.5 '
             'L11.5,30.5 C8,30.5 5.5,28.5 5.5,25 Z')
    return susun(lembut(badan, dy, 2.5), *[bentuk(t, lengan, 1.8, g_) for t in tangan], bentuk(badan, warna, 2, g_),
                 bentuk(kotak(10, 4.2, 16, 4.6, 2.3), sandaran, 1.3, g_))


for nama, a in (('diam', (LANGIT, '#8FCDF3', PUTIH)), ('sentuh', ('#D9EFFD', LAUT, PUTIH)), ('tekan', ('#8FCDF3', LAUT, PUTIH)),
                ('aktif', (JINGGA, JINGGA_TUA, KUNING)), ('banyak', (KUNING, '#E3A916', PUTIH))):
    tulis(f'a-chip-muka-{nama}', 36, 34, kursi(*a))
tulis('a-chip-muka-mati', 36, 34, kursi(ABU_MUDA, ABU, PUTIH, PUDAR, 1))
tulis('a-chip-muka-mati-aktif', 36, 34, kursi('#B9BBC7', '#9A9DAB', PUTIH, PUDAR, 1))
tulis('a-chip-cincin', 44, 40, cincin_fokus(kotak(2.5, 2.5, 39, 35, 11)))
tulis('a-rak', 40, 8, isi_(kotak(0, 3, 40, 3.5, 1.75), '#D5D8E3'), sl='3 8 3 8')
tulis('a-rak-mati', 40, 8, isi_(kotak(0, 3, 40, 3.5, 1.75), ABU_MUDA), sl='3 8 3 8')

# ---------- pilihan: rak abu mode terbang + pil hitam berpesawat ----------
for nama, warna, g_ in (('', '#E2E4ED', '#CDD0DC'), ('-mati', '#ECEDF2', '#DDDFE7')):
    tulis(f'a-pilihan-rel{nama}', 60, 40, bentuk(kotak(.75, .75, 58.5, 38.5, 19.25), warna, 1.5, g_), sl='19 20 19 20')


def pil(warna, pesawat_, dy=2, t=1.6):
    d = kotak(3, 2, 56, 28, 14)
    b = [lembut(d, dy, 2.5)]
    if t:
        b.append(tepi(d, 2 * t + 1))
    b.append(isi_(d, warna))
    if pesawat_:
        b.append(pesawat(49.5, 16, .27, 0, pesawat_, dy=None, tepi_=False))
    return susun(*b)


tulis('a-pilihan-balok', 62, 34, pil(HITAM, JINGGA), sl='14 24 16 18')
tulis('a-pilihan-balok-mati', 62, 34, pil('#B9BBC7', ABU_MUDA, 1, 1), sl='14 24 16 18')
tulis('a-pilihan-hantu', 62, 34, isi_(kotak(3, 2, 56, 28, 14), PUTIH, .85), sl='14 24 16 18')
tulis('a-pilihan-hantu-tekan', 62, 34, isi_(kotak(3, 2, 56, 28, 14), '#C9CCDA'), sl='14 24 16 18')

# ---------- centang: lingkaran putih -> jingga bertanda ----------
bulat = lingkar(15, 14.5, 11)
for nama, warna, g_ in (('diam', PUTIH, TINTA), ('sentuh', '#FFF0C4', TINTA), ('mati', ABU_MUDA, PUDAR)):
    tulis(f'a-lubang-{nama}', 30, 30, keping(bulat, warna, 2.2, 1.4, 1.8, g_))
for nama, warna, g_, tanda in (('', JINGGA, TINTA, PUTIH), ('-mati', '#B9BBC7', PUDAR, PUTIH)):
    tulis(f'a-centang-pasak{nama}', 30, 30, bentuk(bulat, warna, 2.2, g_),
          centang_garis(7, 6.5, 16, TINTA if not nama else PUDAR, 5.2), centang_garis(7, 6.5, 16, tanda, 2.6))

# ---------- slider: rel hitam di atas putih, knop muka ----------
tulis('a-slider-rel', 40, 14, bentuk(kotak(1.1, 1.1, 37.8, 11.8, 5.9), PUTIH, 2.2), sl='6 8 6 8')
tulis('a-slider-rel-mati', 40, 14, bentuk(kotak(1.1, 1.1, 37.8, 11.8, 5.9), ABU_MUDA, 2.2, PUDAR), sl='6 8 6 8')
tulis('a-slider-isi', 20, 9, isi_(kotak(0, 0, 20, 9, 4.5), HITAM), sl='4 6 4 6')
tulis('a-slider-takik', 24, 9, isi_(lingkar(12, 4.5, 1.3), '#C3C6D3'))
muka_d = lingkar(15, 14.5, 12)
tulis('a-knop-bayang', 30, 32, lembut(muka_d, 2.5, 3.5))
for nama, warna, g_ in (('diam', KUNING, TINTA), ('sentuh', '#FFDC6B', TINTA), ('mati', ABU_MUDA, PUDAR)):
    tulis(f'a-knop-{nama}', 30, 30, tepi(muka_d, 5), bentuk(muka_d, warna, 2.3, g_))
MULUT = {0: 'M10.6,20.4 C12.4,16.6 17.6,16.6 19.4,20.4', 25: 'M10.8,19.6 C13,17.8 17,17.8 19.2,19.6',
         50: 'M11,18.8 L19,18.8', 75: 'M10.6,17.6 C12.4,21 17.6,21 19.4,17.6'}
for nama, c in (('', TINTA), ('-mati', PUDAR)):
    for v in (0, 25, 50, 75, 100):
        b = [isi_(elips(11.3, 11.8, 1.6, 2), c), isi_(elips(18.7, 11.8, 1.6, 2), c)]
        if v == 100:
            b = [garis('M9.4,12.6 C10.2,10 12.4,10 13.2,12.6', c, 1.8), garis('M16.8,12.6 C17.6,10 19.8,10 20.6,12.6', c, 1.8),
                 bentuk('M9.6,16 C10.4,24 19.6,24 20.4,16 Z', c, 1.6, c),
                 isi_('M12.4,20.6 C14,19 16,19 17.6,20.6 C16.2,22.3 13.8,22.3 12.4,20.6 Z', PINK if not nama else ABU)]
        else:
            b.append(garis(MULUT[v], c, 1.9))
        if v >= 75 and not nama:
            b += [isi_(elips(7.6, 16, 1.9, 1.3), JINGGA, .55), isi_(elips(22.4, 16, 1.9, 1.3), JINGGA, .55)]
        tulis(f'a-muka-n{v}{nama}', 30, 30, *b)

# ---------- isian: kartu putih bergaris tipis ----------
for nama, warna, g_, t in (('diam', PUTIH, '#C4C7D6', 1.4), ('sentuh', PUTIH, TINTA, 1.6), ('mati', ABU_MUDA, '#C4C7D6', 1.4)):
    d = kotak(1.5, 1.5, 37, 30, 10)
    b = [bentuk(d, warna, t, g_)]
    if nama != 'mati':
        b.insert(0, lembut(d, 1.2, 1, .6))
    tulis(f'a-isian-{nama}', 40, 34, *b, sl='12 12 12 12')
tulis('a-isian-garis', 20, 8, isi_(kotak(0, 2.5, 20, 3, 1.5), JINGGA), sl='3 6 3 6')
tulis('a-isian-pasak', 18, 18, pesawat(9, 9, .29, 0, JINGGA, dy=None))

# ---------- pilihan turun: baris papan jadwal ----------
for nama, warna in (('diam', HITAM), ('sentuh', '#2C2E3A'), ('aktif', HITAM), ('mati', '#B9BBC7')):
    d = kotak(1.5, 1.5, 57, 27, 8)
    b = [bentuk(d, warna, 1.5, warna if nama != 'aktif' else KUNING),
         garis('M2,15 L58,15', PUTIH if nama != 'mati' else HITAM, 1, .10, ujung='butt')]
    tulis(f'a-laci-muka-{nama}', 60, 30, *b, sl='12 12 12 12')
tulis('a-laci-bayang', 64, 34, lembut(kotak(1.5, 1.5, 57, 27, 8), 2.5, 2.5, 1.3), sl='12 16 16 12')
tulis('a-laci-bayang-mati', 64, 34, lembut(kotak(1.5, 1.5, 57, 27, 8), 1, 2, .5), sl='12 16 16 12')
for nama, dasar, panah, titik in (('', '#2C2E3A', KUNING, ((9, 9), (14, 14), (19, 9))),
                                  ('-aktif', KUNING, TINTA, ((9, 13.5), (14, 8.5), (19, 13.5))),
                                  ('-mati', ABU_MUDA, PUDAR, ((9, 9), (14, 14), (19, 9)))):
    tulis(f'a-gagang{nama}', 28, 22, isi_(kotak(3, 1, 22, 20, 6), dasar), garis(L(*titik), panah, 3))
d = kotak(3, 3, 42, 40, 10)
tulis('a-daftar', 48, 48, lembut(d, 2.5, 4, 1.4), tepi(d, 5), bentuk(d, HITAM, 1.5, HITAM), sl='14 18 18 14')
tulis('a-daftar-sorot', 32, 28, isi_(kotak(0, 0, 32, 28, 6), KUNING), sl='10 10 10 10')
tulis('a-daftar-tanda', 18, 18, pesawat(9, 9, .29, 0, JINGGA, dy=None, tepi_=False))

# ---------- angka: pil putih, tombol bulat - (putih) dan + (hitam) ----------
pil_ = kotak(2, 2, 114, 28, 14)
for nama, warna, g_ in (('diam', PUTIH, '#C4C7D6'), ('sentuh', PUTIH, TINTA), ('mati', ABU_MUDA, '#C4C7D6')):
    tulis(f'a-angka-{nama}', 118, 34, lembut(pil_, 2, 2, .9 if nama != 'mati' else .4), bentuk(pil_, warna, 1.6, g_))
tulis('a-angka-daun', 118, 34, isi_(kotak(31, 5, 56, 22, 5), '#E2E4ED'), garis('M32,16 L86,16', PUDAR, 1))
tulis('a-angka-nyala', 118, 34, isi_(kotak(47, 25, 24, 3, 1.5), JINGGA))
for mati_ in ('', '-mati'):
    kurang = [bentuk(lingkar(12, 12, 9.5), PUTIH if not mati_ else ABU_MUDA, 1.8, TINTA if not mati_ else PUDAR),
              garis('M8,12 L16,12', TINTA if not mati_ else PUDAR, 2.4)]
    tambah = [isi_(lingkar(12, 12, 10.4), HITAM if not mati_ else '#A9ACBA'),
              garis('M8,12 L16,12', PUTIH, 2.4), garis('M12,8 L12,16', PUTIH, 2.4)]
    tulis(f'a-angka-takik-kiri{mati_}', 24, 24, *kurang)
    tulis(f'a-angka-takik-kanan{mati_}', 24, 24, *tambah)
tulis('a-angka-fokus', 126, 42, cincin_fokus(kotak(3, 3, 120, 36, 18)))

# ---------- info: pin peta ----------
PIN = 'M12,22 C9,18 3.5,14.5 3.5,9.6 C3.5,4.9 7.3,2 12,2 C16.7,2 20.5,4.9 20.5,9.6 C20.5,14.5 15,18 12,22 Z'
for nama, warna, g_, huruf in (('diam', JINGGA, TINTA, PUTIH), ('sentuh', KUNING, TINTA, TINTA), ('tekan', KUNING, TINTA, TINTA),
                               ('aktif', LAUT_TUA, TINTA, PUTIH), ('mati', ABU, PUDAR, PUTIH)):
    b = [keping(PIN, warna, 1.8, 1.2, None if nama == 'tekan' else 1.5, g_),
         isi_(lingkar(12, 6.3, 1.7), huruf), garis('M12,10 L12,14.4', huruf, 2.8)]
    tulis(f'a-info-{nama}', 24, 26, *b)

# label koper untuk balon keterangan
d = kotak(3, 3, 42, 40, 11)
tulis('a-tag', 48, 48, lembut(d, 2.5, 4, 1.3), tepi(d, 5), bentuk(d, PUTIH, 2), sl='16 18 18 16')
tulis('a-tag-tali', 22, 18, garis('M11,5 C6,8 5,12 7,17 M11,5 C16,8 17,12 15,17', TINTA, 1.6),
      bentuk(lingkar(11, 5, 3.4), JINGGA, 1.8))

# ---------- baju motif tema: kemeja pantai jingga bermotif daun ----------
badan = ('M25,8 C28,7 30,6 31,5 C33,9 39,9 41,5 C42,6 44,7 47,8 L62,16 C65,18 66,20 65,22 L59,33 L52,30 L53,62 '
         'C53,64 52,65 50,65 L22,65 C20,65 19,64 19,62 L20,30 L13,33 L7,22 C6,20 7,18 10,16 Z')


def daun(x, y, s, putar, warna):
    lembar = f'M0,{n(-9 * s)} C{n(6 * s)},{n(-5 * s)} {n(6 * s)},{n(4 * s)} 0,{n(9 * s)} C{n(-6 * s)},{n(4 * s)} {n(-6 * s)},{n(-5 * s)} 0,{n(-9 * s)} Z'
    return geser(susun(isi_(lembar, warna), garis(f'M0,{n(-6 * s)} L0,{n(10 * s)}', JINGGA_TUA, 1.1)), x, y, 1, putar)


tulis('baju-liburan', 72, 72, lembut(badan, 3, 5, 1.3), tepi(badan, 7), isi_(badan, JINGGA),
      jepit('bj', badan, daun(25, 22, 1, -35, KUNING), daun(48, 25, 1.1, 40, PUTIH), daun(27, 45, 1.1, 25, PUTIH),
            daun(46, 49, 1, -30, KUNING), daun(29, 62, .9, -40, KUNING), daun(50, 64, .9, 35, PUTIH),
            daun(11, 22, .7, 60, KUNING), daun(61, 23, .7, -60, KUNING), daun(38, 33, .7, -55, '#FF9A6B')),
      garis(badan, TINTA, 2.8),
      bentuk('M31,5 L36,14 L29,17 L25,8 Z', PUTIH, 2.2), bentuk('M41,5 L36,14 L43,17 L47,8 Z', PUTIH, 2.2),
      garis('M36,14 L36,65', TINTA, 1.8), isi_(lingkar(39.5, 24, 1.6), TINTA), isi_(lingkar(39.5, 36, 1.6), TINTA),
      isi_(lingkar(39.5, 48, 1.6), TINTA))
shutil.copy(ASET / 'baju-liburan.svg', AKAR / 'assets' / 'tema' / 'baju-liburan.svg')

print('ok')

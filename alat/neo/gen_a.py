"""Aset grup A tema Neo Brutalism (awalan a-) + baju-neo.svg. Jalankan: py -3.12 alat/neo/gen_a.py"""
from umum import *


def tulis(nama, w, h, *b, sl=None):
    d, i = susun(*b)
    simpan(nama, w, h, i, d, sl)


def L(*titik):
    return poli(list(titik), False)


def cekung(x, y, w, h, r, dasar, dalam=3.5, g=GARIS):
    """lubang/rel cekung: bayangan keras di DALAM atas-kiri, lalu dasar, lalu garis tepi"""
    i = g / 2
    luar = kotak(x + i, y + i, w - g, h - g, max(0, r - i))
    lantai = kotak(x + g + dalam, y + g + dalam, w - g, h - g, max(0, r - g))
    return susun(isi_(luar, TINTA), jepit(f'c{int(w)}{int(h)}', luar, isi_(lantai, dasar)), garis(luar, TINTA, g))


# ---------- fokus bersama ----------
tulis('a-fokus', 40, 40, cincin_fokus(kotak(2.5, 2.5, 35, 35, 9)), sl='14 14 14 14')
tulis('a-fokus-bulat', 36, 36, cincin_fokus(lingkar(18, 18, 15.5)))

# ---------- tombol utama: balok stabilo 6 px + tombol arcade ----------
for nama, warna in (('diam', 'stabilo'), ('sentuh', 'stabilo'), ('tekan', 'stabilo'), ('mati', 'mati')):
    b = [muka(0, 0, 48, 38, warna, 8, GARIS)]
    if nama == 'sentuh':  # kilap melebar menjadi dua garis
        b.append(kilap(8, 7.6, 32, '#FFFFFF', 1.2))
    if nama == 'tekan':
        b.append(isi_(kotak(2.5, 2.5, 43, 33, 6), TINTA, .07))
    tulis(f'a-utama-muka-{nama}', 48, 38, *b, sl='14 14 14 14')
tulis('a-utama-bayang', 54, 44, sisi(0, 0, 48, 38, 6, 8), sl='16 16 16 16')
tulis('a-utama-bayang-rapat', 54, 44, sisi(4, 4, 48, 38, 2, 8), sl='16 16 16 16')
tulis('a-utama-bayang-mati', 54, 44, sisi(4, 4, 48, 38, 2, 8, '#7D7970'), sl='16 16 16 16')
tulis('a-utama-cincin', 22, 22, bentuk(lingkar(11, 11, 9.8), '#26232D', 2))
tulis('a-utama-cincin-mati', 22, 22, bentuk(lingkar(11, 11, 9.8), '#8F8B82', 2))
for nama, warna in (('diam', 'putih'), ('sentuh', 'ungu'), ('mati', 'mati')):
    m, teduh, k = WARNA[warna]
    tulis(f'a-utama-tudung-{nama}', 22, 22, isi_(lingkar(11, 11.4, 7.2), teduh), isi_(lingkar(11, 9.8, 7), m),
          garis('M6.6,9.6 C6.6,7.2 8.6,5.2 11,5.2', '#FFFFFF' if warna != 'putih' else '#D9D3C4', 1.6))

# ---------- tombol kecil: ubin putih 4 px ----------
for nama, warna in (('diam', 'putih'), ('sentuh', 'stabilo_pucat'), ('tekan', 'stabilo_pucat'), ('mati', 'mati')):
    tulis(f'a-kecil-muka-{nama}', 40, 28, muka(0, 0, 40, 28, warna, 6, GARIS_KECIL), sl='10 12 10 12')
tulis('a-kecil-bayang', 44, 32, sisi(0, 0, 40, 28, 4, 6, TINTA, GARIS_KECIL), sl='12 14 12 14')
tulis('a-kecil-bayang-mati', 44, 32, sisi(2, 2, 40, 28, 2, 6, '#7D7970', GARIS_KECIL), sl='12 14 12 14')

# ---------- ukuran: balok huruf cetak di atas rak ----------
WARNA['lavender'] = ('#CBADFF', UNGU_TUA, '#EBDFFF')
for nama, warna in (('diam', 'putih'), ('sentuh', 'stabilo_pucat'), ('tekan', 'stabilo_pucat'), ('aktif', 'ungu'),
                    ('banyak', 'lavender'), ('mati', 'mati')):
    tulis(f'a-chip-muka-{nama}', 36, 32, balok(0, 0, 34, 30, 2, warna, 5, GARIS_KECIL))
tulis('a-chip-muka-mati-aktif', 36, 32, balok(0, 0, 34, 30, 2, '#BFBBB1', 5, GARIS_KECIL, kilat=False))
tulis('a-chip-cincin', 44, 40, cincin_fokus(kotak(2.5, 2.5, 39, 35, 8)))
tulis('a-rak', 40, 8, balok(0, 0, 38, 6, 2, 'hitam', 2, GARIS_KECIL, kilat=False), kilap(6, 2.4, 26, '#6A6474', 1.2), sl='3 8 4 8')
tulis('a-rak-mati', 40, 8, balok(0, 0, 38, 6, 2, '#A9A59B', 2, GARIS_KECIL, warna_sisi='mati', kilat=False), sl='3 8 4 8')

# ---------- pilihan: rel cekung + satu balok geser ----------
tulis('a-pilihan-rel', 60, 40, cekung(0, 0, 60, 40, 9, '#E9DFC7'), sl='14 14 14 14')
tulis('a-pilihan-rel-mati', 60, 40, bentuk(kotak(1.25, 1.25, 57.5, 37.5, 8), '#E8E5DE', GARIS, '#8A867D'), sl='14 14 14 14')
tulis('a-pilihan-balok', 60, 32, balok(0, 0, 56, 28, 4, 'stabilo', 6), sl='12 14 14 12')
tulis('a-pilihan-balok-mati', 60, 32, balok(0, 0, 56, 28, 4, 'mati', 6, warna_sisi='#7D7970'), sl='12 14 14 12')
tulis('a-pilihan-hantu', 60, 32, muka(0, 0, 56, 28, 'putih', 6, GARIS_KECIL, False), sl='12 14 14 12')
tulis('a-pilihan-hantu-tekan', 60, 32, muka(4, 4, 56, 28, 'stabilo_pucat', 6, GARIS_KECIL, False), sl='12 14 14 12')

# ---------- centang: lubang persegi + pasak ungu ----------
for nama, dasar in (('diam', PAPAN), ('sentuh', '#F1FFB0')):
    tulis(f'a-lubang-{nama}', 30, 30, cekung(3, 3, 24, 24, 6, dasar, 2.5, GARIS))
tulis('a-lubang-mati', 30, 30, bentuk(kotak(4.25, 4.25, 21.5, 21.5, 5), '#DEDBD3', GARIS, '#8A867D'))
for nama, warna, tinta in (('', 'ungu', TINTA), ('-mati', '#BFBBB1', TINTA)):
    tulis(f'a-centang-pasak{nama}', 30, 30, balok(2, 2, 23, 23, 4, warna, 7, GARIS, kilat=False),
          kilap(8, 6, 11, '#D9C2FF' if not nama else '#DEDBD3', 1.5),
          centang_garis(5, 5.5, 17, tinta, 3.4))

# ---------- slider: rel bertakik + pasak bertudung ----------
tulis('a-slider-rel', 40, 14, bentuk(kotak(1.25, 1.25, 37.5, 11.5, 5), '#26232D', GARIS), sl='5 8 5 8')
tulis('a-slider-rel-mati', 40, 14, bentuk(kotak(1.25, 1.25, 37.5, 11.5, 5), '#C8C5BD', GARIS, '#8A867D'), sl='5 8 5 8')
tulis('a-slider-isi', 20, 9, isi_(kotak(0, 0, 20, 9, 3), STABILO), kilap(4, 2.2, 12, '#F4FFC2', 1.4), sl='3 6 3 6')
tulis('a-slider-takik', 12, 9, garis('M6,5 L6,9', '#77717F', 1.5, ujung='butt'))
tulis('a-knop-bayang', 30, 30, sisi_lingkar(13, 13, 12, 4))
for nama, warna in (('diam', 'ungu'), ('sentuh', 'ungu'), ('mati', 'mati')):
    m, _, k = WARNA[warna]
    b = [bentuk(lingkar(13, 13, 10.75), m, GARIS)]
    if nama == 'sentuh':
        b.append(garis(lingkar(13, 13, 8), '#E6D8FF', 1.4))
    else:
        b.append(garis('M5.6,13 C5.6,9 9,5.6 13,5.6', k, 1.6))
    tulis(f'a-knop-{nama}', 30, 30, *b)
tulis('a-knop-tanda', 30, 30, garis('M13,6.2 L13,12', TINTA, 3.4), bentuk(lingkar(13, 13, 2.4), TINTA, 0))
tulis('a-knop-tanda-mati', 30, 30, garis('M13,6.2 L13,12', '#77736A', 3.4), bentuk(lingkar(13, 13, 2.4), '#77736A', 0))

# ---------- isian: celah putih cekung ----------
for nama, dasar in (('diam', PUTIH), ('sentuh', '#FDFFEB')):
    tulis(f'a-isian-{nama}', 40, 34, cekung(0, 0, 40, 34, 6, dasar, 3), sl='12 12 12 12')
tulis('a-isian-mati', 40, 34, bentuk(kotak(1.25, 1.25, 37.5, 31.5, 5), '#E8E5DE', GARIS, '#8A867D'), sl='12 12 12 12')
tulis('a-isian-garis', 20, 8, bentuk(kotak(.75, .75, 18.5, 6.5, 2), STABILO, 1.5), sl='3 6 3 6')
tulis('a-isian-pasak', 16, 16, pasak(7, 7, 7, 'ungu', 2))

# ---------- pilihan turun: laci balok ----------
for nama, warna in (('diam', 'putih'), ('sentuh', 'stabilo_pucat'), ('aktif', 'stabilo'), ('mati', 'mati')):
    tulis(f'a-laci-muka-{nama}', 60, 30, muka(0, 0, 60, 30, warna, 6, GARIS_KECIL), sl='12 12 12 12')
tulis('a-laci-bayang', 64, 34, sisi(0, 0, 60, 30, 4, 6, TINTA, GARIS_KECIL), sl='12 16 16 12')
tulis('a-laci-bayang-mati', 64, 34, sisi(2, 2, 60, 30, 2, 6, '#7D7970', GARIS_KECIL), sl='12 16 16 12')
MANGKUK = 'M2.5,4 L25.5,4 L25.5,9 C25.5,15.5 20.5,19.5 14,19.5 C7.5,19.5 2.5,15.5 2.5,9 Z'
for nama, c, panah in (('', '#26232D', '#FFFDF5'), ('-aktif', UNGU, TINTA), ('-mati', '#BFBBB1', '#55505C')):
    tepi = TINTA if nama != '-mati' else '#8A867D'
    tulis(f'a-gagang{nama}', 28, 22, bentuk(MANGKUK, c, 2, tepi),
          garis('M5,6.4 L23,6.4', '#8E8898' if nama == '' else '#FFFFFF', 1.3),
          garis(L((9.5, 10), (14, 14.5), (18.5, 10)), panah, 2.8))
tulis('a-daftar', 48, 48, balok(0, 0, 44, 44, 4, 'putih', 7, GARIS, kilat=False), sl='14 18 18 14')
tulis('a-daftar-sorot', 32, 28, muka(0, 0, 32, 28, 'stabilo', 5, GARIS_KECIL, False), sl='10 10 10 10')
tulis('a-daftar-tanda', 16, 16, pasak(7, 7, 7, 'ungu', 2))

# ---------- angka: papan split-flap ----------
for nama, warna in (('diam', 'hitam'), ('sentuh', 'hitam'), ('mati', 'mati')):
    b = [sisi(0, 0, 116, 32, 2, 6, TINTA if nama != 'mati' else '#7D7970', GARIS_KECIL),
         daun_flap(0, 0, 116, 32, warna, 6)]
    if nama == 'sentuh':
        b.append(garis(kotak(3, 3, 110, 26, 4), STABILO, 1.4))
    tulis(f'a-angka-{nama}', 118, 34, *b)
tulis('a-angka-daun', 118, 34, daun_flap(18, 0, 80, 32, '#3B3645', 4, GARIS_KECIL, 'atas'))
tulis('a-angka-nyala', 118, 34, bentuk(kotak(36, 26.5, 44, 4.5, 2), STABILO, 1.2))
for arah, titik in (('kiri', ((6, 2), (2, 7), (6, 12))), ('kanan', ((2, 2), (6, 7), (2, 12)))):
    tulis(f'a-angka-takik-{arah}', 8, 14, garis(L(*titik), '#FFFDF5', 2.2))
    tulis(f'a-angka-takik-{arah}-mati', 8, 14, garis(L(*titik), '#77736A', 2.2))
tulis('a-angka-fokus', 126, 42, cincin_fokus(kotak(2.5, 2.5, 120, 36, 9)))


# ---------- info: paku payung ungu berhuruf i ----------
def info(nama, warna, t=0):
    b = []
    if not t:
        b.append(sisi_lingkar(11, 11, 10, 2, TINTA if warna != 'mati' else '#7D7970', GARIS_KECIL))
    b.append(bentuk(lingkar(11 + t, 11 + t, 9), WARNA[warna][0], GARIS_KECIL))
    b.append(garis(f'M{4.6 + t},{11 + t} C{4.6 + t},{7.5 + t} {7.5 + t},{4.6 + t} {11 + t},{4.6 + t}', WARNA[warna][2], 1.3))
    b.append(bentuk(lingkar(11.4 + t, 7.2 + t, 1.8), TINTA, 0))
    b.append(garis(f'M{11.4 + t},{10.6 + t} L{11.4 + t},{15.4 + t}', TINTA, 3.2))
    tulis(f'a-info-{nama}', 24, 24, *b)


info('diam', 'ungu')
info('sentuh', 'stabilo')
info('tekan', 'stabilo', 2)
info('aktif', 'stabilo')
info('mati', 'mati')

# label gantung: kartu putih, tali hitam dengan pasak kecil
tulis('a-tag', 48, 48, balok(0, 0, 44, 44, 4, 'putih', 7, GARIS, kilat=False), sl='16 18 18 16')
tulis('a-tag-tali', 22, 18, garis('M11,4 C6,7 5,12 6,17 M11,4 C16,7 17,12 16,17', TINTA, 1.8), pasak(10, 4.5, 4, 'stabilo', 2, 1.6))

# ---------- baju motif tema ----------
badan = ('M22,7 L29,5 C31,9 39,9 41,5 L48,7 L66,19 L58,31 L52,27 L52,62 C52,64 51,65 49,65 L21,65 C19,65 18,64 18,62 '
         'L18,27 L12,31 L4,19 Z')
tulis('baju-neo', 72, 72,
      ('', f'<path d="{badan}" transform="translate(4,4)" fill="{TINTA}" stroke="{TINTA}" stroke-width="3" stroke-linejoin="round"/>'),
      isi_(badan, KERTAS),
      jepit('bj', badan,
            isi_(kotak(0, 45, 72, 26), STABILO), garis('M0,45 L72,45', TINTA, 2.5),
            isi_(lingkar(47, 30, 8.5), UNGU), garis(lingkar(47, 30, 8.5), TINTA, 2.2),
            bentuk(kotak(23, 50, 13, 9, 1.5), MERAH_MUDA, 2.2),
            isi_(lingkar(23, 29, 1.9), TINTA), isi_(lingkar(23, 37, 1.9), TINTA), isi_(lingkar(31, 29, 1.9), TINTA),
            isi_(lingkar(31, 37, 1.9), TINTA)),
      garis(badan, TINTA, 3),
      bentuk('M29,5 L35,14 L27,16 L24,9 Z', PUTIH, 2.2), bentuk('M41,5 L35,14 L43,16 L46,9 Z', PUTIH, 2.2),
      garis('M35,14 L35,45', TINTA, 2), garis('M18,27 L19,18', TINTA, 2), garis('M52,27 L51,18', TINTA, 2))

print('ok')

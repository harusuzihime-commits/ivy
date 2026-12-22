"""Aset Grup B tema "Saku" (awalan b-): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.

    py -3.12 alat/saku/gen_b.py
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from umum import (GADING, ORANYE, TINTA, bayangan, butiran, ceruk, cincin_fokus, kertas, kotak,
                  led, lg, n, pelat, rg, sekrup, simpan, sisi, susun, tutup)


def tulis(nama, w, h, *bagian, slice_=None):
    d, i = susun(*bagian)
    simpan('b-' + nama, w, h, i, d, slice_=slice_)


def bentuk(d, **a):
    return '', f'<path d="{d}" ' + ' '.join(f'{k.replace("_", "-")}="{v}"' for k, v in a.items()) + '/>'


def lingkar(cx, cy, r, **a):
    return '', f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" ' + ' '.join(f'{k.replace("_", "-")}="{v}"' for k, v in a.items()) + '/>'


def kisi(x0, y0, kolom, baris):
    d = ''.join(f'M{x0 + 4 * x + 2},{y0 + 4 * y + 2} L{n(x0 + 4 * x + 2.1)},{y0 + 4 * y + 2} ' for x in range(kolom) for y in range(baris))
    return f'<path d="{d.strip()}" fill="none" stroke="#2F2B36" stroke-width="3" stroke-linecap="round"/>'


# ---------- butiran (ubin) ----------
tulis('butir', 96, 96, butiran('g', 0, 0, 96, 96, 0, .075, 41, .42, .13, .8))


# ---------- soket, steker, LED ----------
def soket(p, cx, cy, r, redup=1.0):
    d = (lg(f'{p}l', [(0, '#E4E0D9'), (.5, '#77747C'), (1, '#35333A')], 0, 0, .8, 1))
    i = (f'<g opacity="{n(redup)}"><circle cx="{n(cx)}" cy="{n(cy + .8)}" r="{n(r + .5)}" fill="#000000" opacity=".5"/>'
         f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="url(#{p}l)"/></g>'
         f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r * .56)}" fill="#08070A"/>'
         f'<circle cx="{n(cx)}" cy="{n(cy + .5)}" r="{n(r * .56)}" fill="none" stroke="#FFFFFF" stroke-width=".6" opacity=".18"/>')
    return d, i


tulis('soket', 12, 12, soket('s', 6, 6, 5, .62))
tulis('steker-pangkal', 14, 14, soket('s', 7, 7, 6.2), lingkar(7, 7, 2.6, fill='#C64A10'))
def kabel(d):
    return [bentuk(d, fill='none', stroke=w, stroke_width=t, stroke_linecap='butt') for w, t in (('#8E3306', '5'), ('#FF6825', '3.6'))]


tulis('steker', 18, 16,
      *kabel('M2.5,0 L2.5,4 C2.5,8 5,10 9,10'),
      bentuk(kotak(13, 7.8, 4.6, 4.4, 1.3), fill='#C9C5CC'),
      ('<linearGradient id="b" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFB184"/><stop offset=".35" stop-color="#FF6825"/>'
       '<stop offset="1" stop-color="#A93B10"/></linearGradient>', f'<path d="{kotak(6, 5.6, 8.4, 8.8, 2.6)}" fill="url(#b)"/>'),
      bentuk('M9.4,6.8 L9.4,13.2 M11.6,6.8 L11.6,13.2', fill='none', stroke='#7C2A08', stroke_width='.9', opacity='.7'))
tulis('kabel', 5, 8, bentuk('M0,0 L5,0 L5,8 L0,8 Z', fill='#8E3306'), bentuk('M.7,0 L4.3,0 L4.3,8 L.7,8 Z', fill='#FF6825'),
      bentuk('M1.3,0 L2.3,0 L2.3,8 L1.3,8 Z', fill='#FFC09A', opacity='.85'))
tulis('led-mati', 16, 12, led('l', 8, 6, 9, 5, False),
      bentuk(kotak(2.6, 2.6, 10.8, 6.8, 3.4), fill='none', stroke='#8F8A99', stroke_width='1.1'),
      bentuk(kotak(4.5, 4.4, 7, 3.2, 1.6), fill='#6A6573'))
tulis('led-nyala', 16, 12, led('l', 8, 6, 9, 5, True))


# ---------- menu kiri ----------
tulis('menu-badan', 64, 64, pelat('p', -14, 0, 78, 64, 14, 'gelap', 0, tepi=.8),
      bentuk('M63.4,12 L63.4,52', fill='none', stroke='#000000', stroke_width='1.2', opacity='.5'), slice_='18 18 18 4')
tulis('menu-alur', 8, 4, bentuk('M0,1 L8,1', fill='none', stroke='#000000', stroke_width='1.4', opacity='.62'),
      bentuk('M0,2.4 L8,2.4', fill='none', stroke='#FFFFFF', stroke_width='1', opacity='.1'))


def tombol_menu(nama, lebar):
    W = lebar + 12
    # tombol = kotak (3,3,lebar,36) di dalam kanvas
    tulis(f'menu-{nama}-aktif', W, 48,
          ceruk('c', 1.5, 1, lebar + 3, 41, 10, False),
          sisi('s', 4, 8, lebar - 2, 31, 8, 'gading'),
          pelat('m', 4, 4.6, lebar - 2, 31, 8, 'gading', .07, seed=3))
    tulis(f'menu-{nama}-sentuh', W, 48,
          bayangan('b', 4, 5, lebar - 2, 31, 8, .5, 1.8, .5, 2),
          sisi('s', 4, 6, lebar - 2, 31, 8, 'gelap'),
          pelat('m', 4, 3, lebar - 2, 31, 8, 'gelap', .05, seed=5, tepi=.8))
    tulis(f'menu-{nama}-tekan', W, 48,
          ceruk('c', 2, 2, lebar + 2, 39, 10, False),
          pelat('m', 4, 5, lebar - 2, 32, 8, 'gelap', .05, seed=5, tepi=.45))
    tulis(f'menu-{nama}-fokus', W, 48, cincin_fokus('f', 3, 3, lebar, 36, 9))


tombol_menu('tombol', 194)
tombol_menu('ciutombol', 44)

panah = 'M17,12 L11,17 L17,22 M24,12 L18,17 L24,22'
for keadaan, turun in (('diam', 0), ('sentuh', -.6), ('tekan', 2.2)):
    bag = [ceruk('c', 0, 1, 34, 35, 9, False)]
    if turun < 2:
        bag.append(sisi('s', 2.5, 7, 29, 25, 7, 'gelap'))
    bag.append(pelat('m', 2.5, 4 + turun, 29, 26, 7, 'gelap', .08, seed=9))
    bag.append(bentuk(panah.replace(',12', f',{n(12 + turun)}').replace(',17', f',{n(17 + turun)}').replace(',22', f',{n(22 + turun)}'),
                      fill='none', stroke=GADING if keadaan == 'diam' else '#FFFFFF', stroke_width='2.2',
                      stroke_linecap='round', stroke_linejoin='round'))
    tulis(f'menu-ciut-{keadaan}', 34, 36, *bag)
tulis('menu-ciut-fokus', 34, 36, cincin_fokus('f', 2.5, 3, 29, 30, 8))
tulis('menu-tutup', 16, 16, sisi('s', 1, 4, 14, 11, 4, 'oranye'), pelat('m', 1, 1, 14, 11, 4, 'oranye', .06))

# ikon garis 22x22, terang (diam) dan gelap (aktif)
IKON = {
    'beranda': ['M3.5,10.5 L11,4 L18.5,10.5', 'M5.5,9.5 L5.5,18 L16.5,18 L16.5,9.5', 'M9.3,18 L9.3,13 L12.7,13 L12.7,18'],
    'antrian': ['M4,6 L18,6', 'M4,11 L18,11', 'M4,16 L12,16'],
    'pola': ['M8,4 L4,6.5 L2.8,10.5 L6,11.5 L6,18 L16,18 L16,11.5 L19.2,10.5 L18,6.5 L14,4 C13,7 9,7 8,4 Z'],
    'mockup': [kotak(3.5, 4.5, 15, 13, 2.5), 'M5.5,15 L9.5,11 L12,13.5 L14,11.5 L16.8,15'],
    'po': ['M17.5,9 C16.3,5.5 12.3,3.8 9,4.9 C7.4,5.4 6,6.6 5.2,8', 'M4.5,13 C5.7,16.5 9.7,18.2 13,17.1 C14.6,16.6 16,15.4 16.8,14',
           'M5,4.5 L5,8.5 L9,8.5', 'M17,17.5 L17,13.5 L13,13.5'],
    'vector': ['M5,16 C6,8 16,14 17,6', kotak(2.8, 14, 4.4, 4.4, 1), kotak(14.8, 3.6, 4.4, 4.4, 1)],
    'upscale': ['M12,4 L18,4 L18,10', 'M18,4 L11,11', kotak(4, 11, 7, 7, 1.5), 'M4,8 L4,4 L8,4'],
    'konversi': ['M4,8 L17,8 L13.5,4.5', 'M18,14 L5,14 L8.5,17.5'],
    'toko': ['M4,9 L5.5,4 L16.5,4 L18,9 L4,9 Z', 'M5,9 L5,18 L17,18 L17,9', 'M9,18 L9,13 L13,13 L13,18'],
    'tampilan': ['M11,3.5 C4,3.5 2,12 6,16 C8,18.5 11,19 11.5,17 C12,15 10.5,14 12,13 C14,11.8 18.5,14 18.5,10.5 C18.5,6.5 15,3.5 11,3.5 Z',
                 'M7.4,9 L7.5,9', 'M11.4,7 L11.5,7', 'M15,9 L15.1,9'],
    'lapor': ['M4,5 L18,5 L18,14.5 L10,14.5 L6,18 L6,14.5 L4,14.5 Z', 'M11,7.6 L11,10.4', 'M11,12.3 L11,12.4'],
    'tentang': ['M11,3.5 C15.1,3.5 18.5,6.9 18.5,11 C18.5,15.1 15.1,18.5 11,18.5 C6.9,18.5 3.5,15.1 3.5,11 C3.5,6.9 6.9,3.5 11,3.5 Z',
                'M11,10 L11,14.5', 'M11,7.2 L11,7.3'],
}
for nama, daftar in IKON.items():
    for warna, kode in (('terang', GADING), ('gelap', TINTA)):
        tulis(f'ikon-{nama}-{warna}', 22, 22, *[bentuk(d, fill='none', stroke=kode, stroke_width='1.9',
                                                        stroke_linecap='round', stroke_linejoin='round') for d in daftar])


# ---------- panel ----------
# kanvas 200x200; muka pelat = (8,8)-(192,178), tebal sampai y 184, sisanya bayangan
def badan_panel(bahan):
    return [bayangan('b', 9, 12, 182, 172, 17, .6, 3.6, 1, 3),
            tutup('t', 8, 8, 184, 170, 6, 17, bahan, 0)]


tulis('panel-gading', 200, 200, *badan_panel('gading'), slice_='34 34 42 34')
# layar: bingkai gelap, bidang isi netral rata supaya warna motif tidak menipu
SX, SY, SW, SH = 20, 54, 158, 114
tulis('panel-layar', 200, 200, *badan_panel('gelap'),
      bentuk(kotak(SX - 3, SY - 3, SW + 6, SH + 7, 13), fill='#FFFFFF', opacity='.2'),
      bentuk(kotak(SX - 3, SY - 3.6, SW + 6, SH + 6, 13), fill='#09080B'),
      bentuk(kotak(SX, SY, SW, SH, 10), fill='#E4E4E4'),
      (f'<clipPath id="k"><path d="{kotak(SX, SY, SW, SH, 10)}"/></clipPath>',
       '<g clip-path="url(#k)" fill="none" stroke="#000000">'
       + ''.join(f'<path d="{kotak(SX - 2, SY + dy, SW + 4, SH + 8, 11)}" stroke-width="{w}" opacity="{o}"/>'
                 for dy, w, o in ((.2, 3, .2), (1.2, 2.6, .14), (2.4, 2.4, .07)))
       + '</g>'),
      slice_='66 36 46 34')
tulis('panel-kilau', 260, 260, (rg('r', [(0, '#FFFFFF', .55), (.45, '#FFFFFF', .2), (1, '#FFFFFF', 0)], .5, .5, .5),
                                '<circle cx="130" cy="130" r="130" fill="url(#r)"/>'))
tulis('sekrup', 14, 14, sekrup('k', 7, 7, 4.8))


# ---------- kotakGambar ----------
def slot(nama, garis, gelap=0):
    bag = [ceruk('c', 1, 1, 62, 63, 13, True)]
    if garis:
        bag.append(bentuk(kotak(4, 4.5, 56, 54, 10), fill='none', stroke=garis, stroke_width='1.4', opacity='.55'))
    if gelap:
        bag.append(bentuk(kotak(2, 2, 60, 59, 12), fill='#000000', opacity=gelap))
    tulis(nama, 64, 65, *bag, slice_='20 20 20 20')


slot('kotak-diam', None)
slot('kotak-sentuh', '#C7A9F9')
slot('kotak-tekan', '#C7A9F9', .45)
tulis('kotak-fokus', 64, 65, cincin_fokus('f', 2.8, 2.8, 58.4, 58.4, 12), slice_='20 20 20 20')
# kartrid kosong (ikon di dalam slot)
tulis('kotak-ikon', 48, 44,
      bentuk('M9,40 L9,7 C9,5 10,4 12,4 L30,4 L39,13 L39,40 Z', fill='#2D2B32', stroke='#B9B4C0', stroke_width='2',
             stroke_linejoin='round', stroke_dasharray='4.5 3.5'),
      bentuk('M24,17 L24,31 M17,24 L31,24', fill='none', stroke=GADING, stroke_width='3', stroke_linecap='round'))
# kartrid ungu: gerigi pegangan di atas, jendela label putih
tulis('kotak-kartrid', 64, 64,
      bayangan('b', 3, 3, 58, 58, 8, .7, 1.6, .5, 2),
      tutup('t', 2, 2, 60, 57, 4, 8, 'ungu', 0),
      bentuk('M20,6 L44,6 M20,9.4 L44,9.4', fill='none', stroke='#6C4C93', stroke_width='1.6', stroke_linecap='round'),
      bentuk(kotak(7, 13, 50, 41, 4), fill='#4A3566'),
      bentuk(kotak(7.8, 13.8, 48.4, 40, 3.4), fill='#FBFAF6'),
      slice_='18 14 14 14')
for nama, nyala in (('mulut', False), ('mulut-nyala', True)):
    bag = [bentuk(kotak(2, 2, 44, 10, 5), fill='#4A4750'),
           bentuk(kotak(3, 3, 42, 7.4, 3.6), fill='#050406'),
           bentuk('M7,11.6 L41,11.6', fill='none', stroke='#FFFFFF', stroke_width='.9', opacity='.3')]
    if nyala:
        bag += [bentuk('M10,6.7 L38,6.7', fill='none', stroke=ORANYE, stroke_width=w, stroke_linecap='round', opacity=o)
                for w, o in ((5.4, '.22'), (3.6, '.45'), (2.2, '1'))]
        bag.append(bentuk('M11,6.7 L37,6.7', fill='none', stroke='#FFD2B4', stroke_width='1', stroke_linecap='round'))
    tulis(f'kotak-{nama}', 48, 14, *bag, slice_='6 12 6 12')


# ---------- jalur: pita label cetak ----------
def gerigi(x0, x1, y0, y1):
    h = (y1 - y0) / 4
    d = f'M{n(x0)},{n(y0)} L{n(x1)},{n(y0)} '
    d += ' '.join(f'L{n(x1 - (2.4 if j % 2 else 0))},{n(y0 + h * j / 2)}' for j in range(1, 9))
    d += f' L{n(x0)},{n(y1)} '
    d += ' '.join(f'L{n(x0 + (2.4 if j % 2 else 0))},{n(y1 - h * j / 2)}' for j in range(1, 8))
    return d + ' Z'


tulis('jalur', 48, 31,
      *[bentuk(gerigi(3, 46, y, y + 23), fill='#100C14', opacity='.12') for y in (4.6, 5.6, 6.6)],
      (lg('g', [(0, '#4B4952'), (.16, '#302F35'), (1, '#232227')]), f'<path d="{gerigi(2, 45, 3, 27)}" fill="url(#g)"/>'),
      bentuk('M5,4.2 L42,4.2', fill='none', stroke='#FFFFFF', stroke_width='1', opacity='.35'),
      slice_='8 12 8 12')

# ---------- pemisah, lencana ----------
tulis('pemisah', 8, 14, bentuk('M0,6.2 L8,6.2', fill='none', stroke='#6B665C', stroke_width='1.6', opacity='.55'),
      bentuk('M0,7.8 L8,7.8', fill='none', stroke='#FFFFFF', stroke_width='1.4', opacity='.95'))
tulis('lencana', 40, 27, bayangan('b', 2, 3, 36, 21, 8, .35, 1.4, .5, 1.5), tutup('t', 2, 2, 36, 20, 3, 8, 'ungu', 0),
      slice_='10 12 10 12')

# ---------- pesan: struk dari slot ----------
tulis('pesan-slot', 48, 16,
      tutup('t', 1, 1, 46, 11, 2.4, 6, 'gelap', 0),
      bentuk(kotak(6, 5.4, 36, 3.6, 1.8), fill='#050406'),
      slice_='7 12 7 12')
tulis('pesan-struk', 32, 32,
      (lg('m', [(0, '#FFFDF7'), (1, '#FBF8F0')]), '<path d="M0,0 L32,0 L32,32 L0,32 Z" fill="url(#m)"/>'),
      (lg('a', [(0, '#1A1420', .3), (1, '#1A1420', 0)]), '<path d="M0,0 L32,0 L32,7 L0,7 Z" fill="url(#a)"/>'),
      slice_='8 8 8 8')
tulis('pesan-gerigi', 8, 8,
      bentuk('M0,0 L8,0 L8,3.4 L4,7.4 L0,3.4 Z', fill='#1A1420', opacity='.25'),
      bentuk('M0,0 L8,0 L8,2 L4,6 L0,2 Z', fill='#FBF8F0'))
tulis('pesan-tanda', 8, 40, bentuk(kotak(1.5, 2, 5, 36, 2.5), fill='#C8460C'), bentuk(kotak(2, 2, 3, 35, 1.5), fill=ORANYE),
      slice_='6 2 6 2')

# ---------- progres ----------
tulis('progres-badan', 270, 172,
      bayangan('b', 5, 7, 260, 160, 16, .5, 3, 1, 3),
      tutup('t', 4, 3, 262, 158, 6, 16, 'gelap', .05),
      ceruk('c', 11, 10, 154, 101, 11, True),
      ceruk('d', 171, 28, 90, 48, 9, True),
      sekrup('k', 254, 148, 4.2, 25),
      ('', kisi(16, 16, 36, 22)))
tulis('progres-jendela', 78, 40,
      (lg('g', [(0, '#535157'), (.49, '#38373C'), (.5, '#27262B'), (1, '#3C3B40')]), f'<path d="{kotak(1, 1, 76, 38, 4)}" fill="url(#g)"/>'),
      bentuk('M1,20 L77,20', fill='none', stroke='#0B0A0D', stroke_width='1.2'),
      bentuk('M4,2 L74,2', fill='none', stroke='#FFFFFF', stroke_width='.8', opacity='.3'))
tulis('progres-colok', 20, 20, soket('s', 10, 10, 8.4), lingkar(10, 10, 3.4, fill='#504C58'))

# ---------- latar ----------
tulis('latar-lampu', 1100, 800,
      (rg('r', [(0, '#FFE6C4', .13), (.4, '#FFDDB4', .065), (.75, '#FFD6A8', .018), (1, '#FFD6A8', 0)], .5, .5, .5),
       '<path d="M0,0 L1100,0 L1100,800 L0,800 Z" fill="url(#r)"/>'))
tulis('latar-layar', 300, 88,
      bayangan('b', 3, 5, 294, 80, 18, .65, 3.2, 1, 3),
      tutup('t', 2, 1, 296, 79, 5, 18, 'gelap', .06),
      ceruk('c', 6.5, 5.5, 287, 74, 13, True),
      bentuk('M12,9 L150,9 L12,44 Z', fill='#FFFFFF', opacity='.028'),
      ('', kisi(10, 8, 70, 17)))

# ---------- titik menyala: wajah dan progres ----------
KUNING, LEMBUT, JINGGA = '#FFE98A', '#C7A9F9', '#FF6825'


def pola(baris, x, y, warna):
    return [(x + i, y + j, warna) for j, s in enumerate(baris) for i, c in enumerate(s) if c != '.']


def titik(nama, kolom, baris, piksel):
    cahaya = ''.join(f'<circle cx="{4 * x + 2}" cy="{4 * y + 2}" r="3.4" fill="{w}" opacity=".16"/>' for x, y, w in piksel)
    inti = ''.join(f'<path d="{kotak(4 * x + .35, 4 * y + .35, 3.3, 3.3, .8)}" fill="{w}"/>' for x, y, w in piksel)
    tulis(nama, kolom * 4, baris * 4, ('', cahaya + inti))


CINCIN = ['..#####..', '.#.....#.', '#.......#', '#.......#', '#.......#', '#.......#', '#.......#', '.#.....#.', '..#####..']
SAYU = ['.........', '#########', '#########', '#.......#', '#.......#', '#.......#', '#.......#', '.#.....#.', '..#####..']
PUPIL = ['.##.', '####', '####', '.##.']
TUTUP = ['#.......#', '.##...##.', '...###...']
SENANG = ['...###...', '.##...##.', '#.......#']
ZET = ['####', '..#.', '.#..', '####']
BINTANG = ['.#.', '###', '.#.']
SENYUM = ['#.......#', '.#######.']
LEBAR = ['###########', '.#.......#.', '..##...##..', '....###....']
KI, KA = 20, 41


def wajah(nama, piksel):
    titik(f'wajah-{nama}', 70, 17, piksel)


dua = lambda bentuk_, y, w: pola(bentuk_, KI, y, w) + pola(bentuk_, KA, y, w)
wajah('santai-mata', dua(CINCIN, 3, KUNING))
wajah('santai-pupil', pola(PUPIL, KI + 3, 6, KUNING) + pola(PUPIL, KA + 3, 6, KUNING))
wajah('santai-kedip', dua(['#########'], 8, KUNING))
wajah('santai-mulut', pola(SENYUM, 31, 12, LEMBUT))
wajah('ketik-mulut', pola(['.##.', '#..#', '.##.'], 33, 12, LEMBUT))
wajah('kerja-mata', dua(SAYU, 3, KUNING))
wajah('kerja-pupil', pola(PUPIL, KI + 3, 7, KUNING) + pola(PUPIL, KA + 3, 7, KUNING))
wajah('kerja-mulut', pola(['#######'], 32, 13, LEMBUT))
for i in range(3):
    wajah(f'kerja-tanda{i + 1}', pola(['##', '##'], 56 + i * 4, 7, JINGGA))
wajah('selesai-mata', dua(SENANG, 5, KUNING))
wajah('selesai-mulut', pola(LEBAR, 30, 10, LEMBUT))
wajah('selesai-pipi', pola(['.##.', '####'], 13, 9, JINGGA) + pola(['.##.', '####'], 54, 9, JINGGA))
wajah('selesai-tanda', pola(BINTANG, 7, 3, KUNING) + pola(BINTANG, 62, 4, KUNING))
wajah('masalah-mata', pola(CINCIN, KI, 3, KUNING) + pola(['#########'], KA, 6, KUNING) + pola(['.....#...', '#########'], KA, 8, KUNING))
wajah('masalah-pupil', pola(PUPIL, KI + 3, 6, KUNING))
wajah('masalah-mulut', pola(['.##...##...', '#..#.#..#.#', '....#....#.'], 30, 12, JINGGA))
wajah('masalah-tanda', pola(['###', '..#', '.##', '...', '.#.'], 57, 2, JINGGA))
wajah('sepi-mata', dua(TUTUP, 7, KUNING))
wajah('sepi-mulut', pola(['#...#', '.###.'], 33, 12, LEMBUT))
wajah('sepi-tanda', pola(ZET, 12, 8, LEMBUT) + pola(ZET, 6, 2, LEMBUT))

titik('progres-rel', 36, 22, [(x, y, LEMBUT) for x in range(3, 33) for y in (6, 15)])
titik('progres-isi', 1, 6, [(0, y, JINGGA) for y in range(6)])
titik('progres-kepala', 1, 6, [(0, y, KUNING) for y in (0, 3)])
titik('progres-senyum', 36, 22, pola(['..###..', '.#...#.', '#.....#'], 6, 6, KUNING) + pola(['..###..', '.#...#.', '#.....#'], 20, 6, KUNING)
      + pola(LEBAR, 11, 12, LEMBUT) + pola(['##', '##'], 3, 11, JINGGA) + pola(['##', '##'], 31, 11, JINGGA))

# kabel progres: turun dari layar, lurus mendatar, naik ke soket
jalur_kabel = 'M88,118 L88,128 C88,134 94,138 100,138 L204,138 C216,138 228,126 228,104'
tulis('progres-kabel', 270, 172,
      *[bentuk(jalur_kabel, fill='none', stroke=w, stroke_width=t, stroke_opacity=a, stroke_linecap='round', transform=g_)
        for w, t, a, g_ in (('#000000', '9', '.4', 'translate(2,4)'), ('#19181C', '8.4', '1', 'translate(0,0)'),
                            ('#56525E', '6', '1', 'translate(-.3,-.6)'), ('#A39EAC', '1.4', '.9', 'translate(-1,-1.8)'))])
tulis('progres-denyut', 18, 18, *[lingkar(9, 9, r, fill=w, opacity=a) for r, w, a in ((8, '#FFE98A', '.3'), (4.6, '#FFE98A', '.8'), (2.2, '#FFF6D0', '1'))])
tulis('latar-alas', 16, 16, bentuk('M0,0 L16,0 L16,16 L0,16 Z', fill='#19191A'))

print('selesai:', len(list((Path(__file__).resolve().parents[2] / 'desain-tema' / 'saku' / 'aset').glob('b-*.svg'))), 'aset b-')

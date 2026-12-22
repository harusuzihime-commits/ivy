# aset grup "isi": kotakGambar, angka, info, jalur, pemisah, lencana, pesan
import math, random, re
from umum import *
from kucing import kepala, defs_kucing

TINTA = '#2B2233'

_simpan = simpan


def lunak(m, sd):
    """bayangan/cahaya lembut tanpa filter: bentuk yang sama ditumpuk makin lebar dan makin tipis"""
    tag, attr = m.group(1), m.group(2)
    r = sd.get(m.group(3), 1.5)
    ambil = lambda n, d=None: (re.search(rf'(?<![\w-]){n}="([^"]*)"', attr) or [None, d])[1]
    op = float(ambil('opacity', '1'))
    bersih = re.sub(r'\s(opacity|stroke|stroke-width)="[^"]*"', '', attr) if ambil('fill') != 'none' else re.sub(r'\s(opacity|stroke-width)="[^"]*"', '', attr)
    o = ''
    if ambil('fill') == 'none':
        w = float(ambil('stroke-width', '1'))
        for lebar, k in ((w + 1.6 * r, .28), (w + .6 * r, .36), (max(w - .6 * r, .6), .5)):
            o += f'<{tag}{bersih} stroke-width="{lebar:.2f}" opacity="{op*k:.3f}"/>'
    else:
        warna = ambil('fill', '#000')
        for lebar, k in ((2.2 * r, .22), (1.1 * r, .3), (0, .55)):
            tepi = f' stroke="{warna}" stroke-width="{lebar:.2f}" stroke-linejoin="round"' if lebar else ''
            o += f'<{tag}{bersih}{tepi} opacity="{op*k:.3f}"/>'
    return o


def simpan(nama, w, h, isi, defs='', slice_=None):
    sd = {i: float(v) for i, v in re.findall(r'<filter id="(\w+)"[^>]*><feGaussianBlur stdDeviation="([\d.]+)"/></filter>', defs)}
    isi = re.sub(r'<(path|rect|circle|ellipse)((?:(?!/>).)*?)\s?filter="url\(#(\w+)\)"\s?/>',
                 lambda m: lunak(m, sd), isi)
    # filter di tengah atribut
    isi = re.sub(r'<(path|rect|circle|ellipse)([^>]*?)\sfilter="url\(#(\w+)\)"([^>]*)/>',
                 lambda m: lunak(re.match(r'<(\w+)(.*)\x00(\w+)', f'<{m[1]}{m[2]}{m[4]}\x00{m[3]}'), sd), isi)
    defs = re.sub(r'<filter id="\w+"[^>]*><feGaussianBlur[^>]*/></filter>', '', defs)
    assert 'filter' not in isi + defs, nama
    _simpan(nama, w, h, isi, defs, slice_)



def bintik(w, h, x0, y0, x1, y1, n, seed, warna=('#6f431a', '#fbe3bc', '#8e5a27'), op=.55):
    r = random.Random(seed)
    o = ''
    for _ in range(n):
        x, y, a = r.uniform(x0, x1), r.uniform(y0, y1), r.uniform(0, 3.14)
        o += (f'<path d="M{x:.1f} {y:.1f}l{math.cos(a)*2.2:.1f} {math.sin(a)*2.2:.1f}" stroke="{r.choice(warna)}" '
              f'stroke-width=".8" stroke-linecap="round" opacity="{op}"/>')
    return o


def butir(x0, y0, x1, y1, n, seed, gelap='#7a4a1c', terang='#fff2d6', op=.3):
    """serat vektor (tanpa noise filter, supaya murah digambar)"""
    r = random.Random(seed)
    jalur = {gelap: '', terang: ''}
    for k in range(n):
        x, y = r.uniform(x0, x1), r.uniform(y0, y1)
        jalur[gelap if k % 2 else terang] += f'M{x:.1f} {y:.1f}h{r.uniform(.5,1.6):.1f}'
    return ''.join(f'<path d="{d}" stroke="{c}" stroke-width=".8" stroke-linecap="round" opacity="{op}" fill="none"/>' for c, d in jalur.items())


# ================= kotakGambar =================
# serat kardus: ubin 96x96 (tidak ikut dilar)
W = H = 96
d = lg('a', [(0, '#8a5a28', 0), (.5, '#8a5a28', .12), (1, '#8a5a28', 0)], 0, 0, 1, 0) 
i = ''.join(f'<rect x="{x}" y="0" width="7" height="{H}" fill="url(#a)"/>' for x in range(0, W, 12))
i += butir(1, 1, 94, 95, 620, 9, op=.34) + bintik(W, H, 3, 3, 92, 92, 30, 5)
simpan('isi-kotak-serat', W, H, i, d)

# tutup belakang + dinding dalam (9-slice 16)
d = (lg('a', [(0, '#EBC08A'), (.5, '#CB945A'), (1, '#8a5a2c')], 0, 0, 0, 1) + blur('b', 2.4) + blur('b1', 1)
     + lg('s', [(0, '#fff2d0', .9), (1, '#fff2d0', 0)], 0, 0, 1, 0))
i = ('<path d="M9 8 H58 L63 60 H4 Z" fill="#3a2410" opacity=".4" filter="url(#b)"/>'
     '<path d="M7 3 H55 Q58 3 58.4 6 L61 58 H1 L3.6 6 Q4 3 7 3 Z" fill="url(#a)"/>'
     '<path d="M3.2 40 L4.6 7 Q5 4.4 7.6 4.4 H54.4" fill="none" stroke="#ffe6bc" stroke-width="1.7"/>'
     '<path d="M55 4.4 Q57 4.6 57.2 7 L59.6 56" fill="none" stroke="#8a5a2c" stroke-width="2" opacity=".75"/>'
     '<path d="M4 5 L11 11 V58 H1 Z" fill="#fff0cf" opacity=".34"/>'
     '<path d="M58 5 L51 11 V58 H61 Z" fill="#5a3410" opacity=".26"/>'
     '<path d="M4 5 11 11H51L58 5" fill="none" stroke="#8a5a2c" stroke-width=".8" opacity=".5"/>'
     '<path d="M11 11V58M51 11V58" fill="none" stroke="#8a5a2c" stroke-width=".8" opacity=".35"/>')
simpan('isi-kotak-dalam', 62, 60, i, d, '16 16 16 16')

# muka depan kardus (9-slice 16), bibir bergelombang dipasang terpisah
def muka(nama, a, b, c):
    d = (lg('a', [(0, a), (.45, b), (1, c)], 0, 0, 1, 1) + blur('b', 2.6) + blur('b1', 1)
         + '<clipPath id="c"><rect x="4" y="2" width="54" height="50" rx="5"/></clipPath>')
    i = ('<rect x="8" y="10" width="55" height="49" rx="7" fill="#2a1806" opacity=".3" filter="url(#b)"/>'
         '<rect x="4.6" y="7" width="54" height="51" rx="5.5" fill="#8a5c2c"/>'
         '<rect x="4" y="2" width="54" height="50" rx="5" fill="url(#a)"/>'
         '<g clip-path="url(#c)">'
         '<path d="M4.6 52V2.6H58" fill="none" stroke="#fde6bb" stroke-width="3" filter="url(#b1)"/>'
         '<path d="M4 52H58V2" fill="none" stroke="#90602c" stroke-width="3.6" opacity=".8" filter="url(#b1)"/></g>')
    simpan(nama, 66, 62, i, d, '16 16 16 16')

muka('isi-kotak-muka', '#EBC08A', '#D8A468', '#C8925A')
muka('isi-kotak-muka-sentuh', '#F8D4A0', '#E5B276', '#D29C62')

# bibir: potongan gelombang kardus (ubin mendatar)
def gelombang(n, y0, y1, per):
    p = f'M0 {y1}'
    for k in range(n):
        x = k * per
        p += f' C{x+per*.25} {y1} {x+per*.25} {y0} {x+per*.5} {y0} C{x+per*.75} {y0} {x+per*.75} {y1} {x+per} {y1}'
    return p

g = gelombang(4, 2.6, 6.6, 8)
i = ('<rect width="32" height="9" fill="#8a5c2c"/>' f'<path d="{g} V7.4 H0Z" fill="#6b4420"/>'
     f'<path d="{g}" fill="none" stroke="#f0c790" stroke-width="1.4"/>'
     '<rect width="32" height="1.8" fill="#F5D3A0"/><rect y="7.2" width="32" height="1.8" fill="#C38B50"/>')
simpan('isi-kotak-bibir', 32, 9, i)

# daun tutup samping: bidang miring, engsel tegak di sisi dalam (x=19)
def tutup(nama, cermin):
    B = 'M19 43 L19.500 13 L4.500 1.500 Q3.500 1 3.200 2.200 L.800 28 Q.700 29.200 1.700 30 Z'
    d = lg('a', [(0, '#F6D5A4'), (.6, '#D8A468'), (1, '#A9743C')], 0, 0, 1, .6) + blur('b', 1.2)
    i = (f'<path d="{B}" transform="translate(1.4 2)" fill="#2a1806" opacity=".3" filter="url(#b)"/>'
         f'<path d="{B}" transform="translate(.9 1.5)" fill="#8a5c2c"/>'
         f'<path d="{B}" fill="url(#a)"/>'
         '<path d="M1.700 27 4 2.600 18.400 13.700" fill="none" stroke="#fde6bb" stroke-width="1.3" stroke-linejoin="round"/>'
         '<path d="M1.800 30 19 43" fill="none" stroke="#8a5c2c" stroke-width="1.2"/>'
         '<path d="M6 9 4.500 29M11 13 10 33" stroke="#8a5c2c" stroke-width=".9" opacity=".32"/>'
         '<path d="M15.500 16 15 38" stroke="#fff0d2" stroke-width="1" opacity=".55" stroke-dasharray="3 2.500"/>')
    if cermin:
        i = f'<g transform="translate(22 0) scale(-1 1)">{i}</g>'
    simpan(nama, 22, 46, i, d)

tutup('isi-kotak-tutup-kiri', False)
tutup('isi-kotak-tutup-kanan', True)

# bayang di dasar rongga + lipatan dinding belakang (ubin tegak 8px)
simpan('isi-kotak-bayang', 8, 40, '<rect width="8" height="40" fill="url(#a)"/>',
       lg('a', [(0, '#3a2008', 0), (.6, '#3a2008', .22), (1, '#3a2008', .62)], 0, 0, 0, 1))
simpan('isi-kotak-lipat', 8, 6, '<rect width="8" height="2.400" fill="#8a5a2c" opacity=".42"/><rect y="2.400" width="8" height="1.400" fill="#ffe3b6" opacity=".85"/>'
       '<rect y="3.800" width="8" height="2" fill="#8a5a2c" opacity=".1"/>')

# kertas tisu pembungkus: gulungan lembut yang menyembul
T = ('M2 40 C2 30 6 20 14 19 C20 18 22 26 29 24 C35 22 36 13 45 14 C53 15 55 24 65 24 C74 24 78 14 87 15 '
     'C95 16 95 25 103 24 C110 23 112 17 119 19 C126 21 128 31 128 40 Z')
d = lg('a', [(0, '#FFF9F1'), (1, '#F4C4CB')], 0, 0, 0, 1) + blur('b', 1.6) + blur('b1', 1.4) + f'<clipPath id="c"><path d="{T}"/></clipPath>'
i = (f'<path d="{T}" transform="translate(1.5 -1.5)" fill="#4a2a0c" opacity=".3" filter="url(#b)"/>'
     f'<path d="{T}" fill="url(#a)"/><g clip-path="url(#c)">'
     '<path d="M29 24Q27 32 20 40M65 24Q60 33 62 40M103 24Q98 31 100 40" stroke="#dc8d9d" stroke-width="3.400" fill="none" opacity=".55" filter="url(#b1)"/>'
     '<path d="M14 20Q17 28 12 40M45 15Q42 27 46 40M87 16Q84 28 86 40M119 20Q116 30 118 40" stroke="#fff" stroke-width="3" fill="none" filter="url(#b1)"/>'
     + ''.join(f'<circle cx="{x}" cy="{y}" r="1.500" fill="#E2483D" opacity=".3"/>' for x, y in ((9,31),(22,30),(36,24),(53,31),(76,28),(94,33),(110,29),(31,36),(70,36),(122,35)))
     + '</g>')
simpan('isi-kotak-tisu', 130, 40, i, d)

# cap tinta di tutup belakang: panah "sisi atas" dan jejak kaki
simpan('isi-kotak-cap', 46, 18, '<g fill="#7a4a1c" opacity=".55"><path d="M3 9 8 2l5 7h-3v6H6V9ZM15 9l5-7 5 7h-3v6h-4V9Z"/><rect x="3" y="16" width="22" height="1.600" rx=".8"/>'
       '<ellipse cx="37" cy="12" rx="4" ry="3.400"/><circle cx="32.400" cy="7.800" r="1.8"/><circle cx="35.400" cy="5" r="1.9"/><circle cx="39.400" cy="5" r="1.900"/><circle cx="42.200" cy="7.800" r="1.800"/></g>')

# tutup rapat (9-slice 8 10), dipakai saat "hap" dan mati; lakban di sambungan tengah
d = lg('a', [(0, '#F6D5A4'), (.55, '#DDAD72'), (1, '#BE884F')], 0, 0, 0, 1) + blur('b', 1.4)
i = ('<rect x="3" y="5" width="56" height="22" rx="4" fill="#2a1806" opacity=".34" filter="url(#b)"/>'
     '<rect x="1" y="3" width="58" height="22" rx="3.500" fill="#8a5c2c"/>'
     '<rect x="1" y="1" width="58" height="22" rx="3.500" fill="url(#a)"/>'
     '<path d="M2.400 20V4.500Q2.400 2.400 4.500 2.400H56" fill="none" stroke="#fde6bb" stroke-width="1.400"/>'
     '<path d="M4 21.600H56" stroke="#8a5c2c" stroke-width="1.200" opacity=".55"/>')
simpan('isi-kotak-rapat', 60, 28, i, d, '8 10 8 10')
simpan('isi-kotak-lakban', 30, 30, '<path d="M3 1 7 3 11 1 15 3 19 1 23 3 27 1V29L23 27 19 29 15 27 11 29 7 27 3 29Z" fill="#f1dca6" opacity=".9"/>'
       '<path d="M15 2V28" stroke="#8a5c2c" stroke-width="1" opacity=".6"/><path d="M7 4V26M22 4V26" stroke="#fffdf0" stroke-width="1.600" opacity=".7"/>')

# label kertas pada muka kotak (9-slice 10)
d = lg('a', [(0, '#FFFDF5'), (1, '#F8EBCE')], 0, 0, 0, 1) + blur('b', 1.4)
i = ('<rect x="5" y="6" width="37" height="36" rx="5" fill="#4d2d0d" opacity=".38" filter="url(#b)"/>'
     '<rect x="3" y="4" width="37" height="36" rx="5" fill="#c9ad7c"/>'
     '<rect x="3" y="3" width="37" height="35.4" rx="5" fill="url(#a)"/>'
     '<path d="M4 34V8Q4 4 8 4H36" fill="none" stroke="#fff" stroke-width="1.3"/>')
simpan('isi-kotak-label', 44, 44, i, d, '10 10 10 10')

# selotip kecil
def selotip(nama, warna_a, warna_b, seed, W=46, H=18):
    r = random.Random(seed)
    ki = [(3 + r.uniform(-1.8, 1.8), 2.5 + k * (H-5) / 4) for k in range(5)]
    ka = [(W-4 + r.uniform(-1.8, 1.8), H-2.5 - k * (H-5) / 4) for k in range(5)]
    p = 'M' + ' L'.join(f'{x:.1f} {y:.1f}' for x, y in ki + ka) + 'Z'
    d = lg('a', [(0, warna_a, .9), (1, warna_b, .82)], 0, 0, 0, 1) + f'<clipPath id="c"><path d="{p}"/></clipPath>' + blur('b', .9)
    i = (f'<path d="{p}" transform="translate(.9 1.4)" fill="#4a2a0c" opacity=".26" filter="url(#b)"/>'
         f'<path d="{p}" fill="url(#a)"/><g clip-path="url(#c)">'
         + butir(2, 2, W-2, H-2, 46, seed, '#8a6a3a', '#ffffff', .42) +
         f'<path d="M0 4.5C14 3.6 30 5.6 {W} 4" stroke="#fff" stroke-width="1.8" opacity=".6" fill="none"/></g>')
    simpan(nama, W, H, i, d)

selotip('isi-kotak-selotip', '#fff3c8', '#e3c27c', 8)

# baju: kaus kain dengan cap kaki, lipatan, jahitan
BAJU = 'M24 7 L8 15 Q6 16 6.5 18 L11 30 Q12 32 14 31 L19 28.5 V59 Q19 62 22 62 H50 Q53 62 53 59 V28.5 L58 31 Q60 32 61 30 L65.500 18 Q66 16 64 15 L48 7 Q44 13 36 13 Q28 13 24 7 Z'
d = (lg('k', [(0, '#FFC27A'), (.5, '#F2913D'), (1, '#C86A22')], 0, 0, 1, 1) + blur('b', 2) + blur('b1', 1.2)
     + f'<clipPath id="c"><path d="{BAJU}"/></clipPath>')
i = (f'<path d="{BAJU}" transform="translate(2 3)" fill="#2a1806" opacity=".35" filter="url(#b)"/>'
     f'<path d="{BAJU}" fill="url(#k)"/><g clip-path="url(#c)">'
     + butir(8, 8, 64, 62, 200, 12, '#8a3f10', '#ffe0b4', .24) +
     '<path d="M19 30Q24 38 21 62M53 30Q49 42 51 62" stroke="#a9521a" stroke-width="3" fill="none" opacity=".55" filter="url(#b1)"/>'
     '<path d="M24 34Q27 44 25 56" stroke="#ffd49c" stroke-width="3.4" fill="none" opacity=".7" filter="url(#b1)"/>'
     f'<path d="{BAJU}" fill="none" stroke="#ffe0b4" stroke-width="3.2" filter="url(#b1)" transform="translate(1 1.4)"/>'
     '</g>'
     '<path d="M24 7Q28 13 36 13Q44 13 48 7L45 6.200Q42 10 36 10Q30 10 27 6.200Z" fill="#B85F1C"/>'
     '<path d="M25 8.500Q29 14.500 36 14.500Q43 14.500 47 8.500" fill="none" stroke="#FFF6EA" stroke-width="1.8"/>'
     '<path d="M22 57.500H50M9.500 27.500 17 23.800M62.500 27.500 55 23.800" stroke="#FFF6EA" stroke-width="1" stroke-dasharray="2.600 2" fill="none" opacity=".85"/>'
     '<g transform="translate(36 36)" fill="#FFF6EA"><path d="M0-1C5-1 9.500 5 8 8.500C6.500 11.500 2.500 8.500 0 8.500S-6.500 11.500-8 8.500C-9.500 5-5-1 0-1Z"/>'
     '<ellipse cx="-9.500" cy="-1.500" rx="2.800" ry="3.500" transform="rotate(-24 -9.500 -1.500)"/><ellipse cx="-3.600" cy="-7" rx="3" ry="3.900"/>'
     '<ellipse cx="3.600" cy="-7" rx="3" ry="3.900"/><ellipse cx="9.500" cy="-1.500" rx="2.800" ry="3.500" transform="rotate(24 9.500 -1.500)"/></g>')
simpan('isi-kotak-baju', 72, 68, i, d)

# lencana tambah dari kuningan
d = rg('g', [(0, '#FFE08A'), (.55, '#E9B43C'), (1, '#A8741A')]) + blur('b', 1.3)
i = ('<circle cx="14" cy="15.500" r="10.500" fill="#2a1806" opacity=".4" filter="url(#b)"/>'
     '<circle cx="13" cy="13.600" r="11" fill="#8a5c10"/><circle cx="13" cy="12.600" r="11" fill="url(#g)"/>'
     '<circle cx="13" cy="12.600" r="8.400" fill="none" stroke="#fff0bd" stroke-width=".9" opacity=".8"/>'
     '<path d="M13 8V17.200M8.400 12.600H17.600" stroke="#3a2410" stroke-width="2.800" stroke-linecap="round"/>')
simpan('isi-kotak-tambah', 28, 28, i, d)

# kucing yang muncul dari dalam kotak
simpan('isi-kotak-kucing', 100, 92, kepala('oranye'), defs_kucing('oranye'))

# bingkai foto (9-slice 10)
d = lg('a', [(0, '#FFFFFF'), (1, '#F3E6CC')]) + blur('b', 1.6)
i = ('<rect x="5" y="6" width="36" height="36" rx="3" fill="#2a1806" opacity=".45" filter="url(#b)"/>'
     '<rect x="3" y="3" width="37" height="37" rx="3" fill="url(#a)"/>'
     '<rect x="7" y="7" width="29" height="29" rx="1" fill="#EAF2EF"/>'
     '<rect x="7" y="7" width="29" height="2" fill="#6b5a3a" opacity=".22"/>')
simpan('isi-kotak-foto', 44, 44, i, d, '10 10 10 10')

# cincin fokus benang (dipakai kotak)
i = ('<rect x="3" y="3" width="42" height="42" rx="10" fill="none" stroke="#FFF9EE" stroke-width="4.600"/>'
     '<rect x="3" y="3" width="42" height="42" rx="10" fill="none" stroke="#E2483D" stroke-width="2.600"/>')
simpan('isi-kotak-fokus', 48, 48, i, '', '14 14 14 14')

# ================= angka: kaleng makanan (9-slice 8 18) =================
# kanvas 112x34
def kaleng(nama, rim, label, jendela, garis, mati=False, cincin=None, dy=0):
    a, b, c = rim
    d = (lg('r', [(0, c), (.22, a), (.45, b), (.8, c), (1, '#4d3a22' if not mati else '#6d676c')], 0, 0, 0, 1)
         + lg('l', [(0, label[0]), (.3, label[1]), (1, label[2])], 0, 0, 0, 1) + blur('b', 1.5))
    i = '<rect x="4" y="6" width="106" height="27" rx="7" fill="#2a1806" opacity=".34" filter="url(#b)"/>'
    i += f'<g transform="translate(0 {dy})">'
    # badan berlabel
    i += '<rect x="10" y="3" width="92" height="27" rx="2" fill="url(#l)"/>'
    i += f'<rect x="10" y="3" width="92" height="3.200" fill="{garis}"/><rect x="10" y="26.800" width="92" height="3.200" fill="{garis}"/>'
    i += '<rect x="10" y="3.600" width="92" height="1" fill="#fff" opacity=".6"/><rect x="10" y="29" width="92" height="1" fill="#000" opacity=".22"/>'
    # jendela angka cekung
    i += (f'<rect x="19" y="6.800" width="74" height="19.400" rx="4" fill="{jendela}"/>'
          '<path d="M19 11Q19 6.800 23 6.800H89Q93 6.800 93 11" fill="none" stroke="#5a3a14" stroke-width="1.6" opacity=".38"/>'
          '<path d="M20 23Q21 26.200 24 26.200H88Q92 26.200 92.600 23" fill="none" stroke="#fff" stroke-width="1.2" opacity=".9"/>')
    # bibir kaleng kiri & kanan
    for x in (1, 96):
        i += (f'<rect x="{x}" y="1" width="15" height="31" rx="5" fill="url(#r)"/>'
              f'<rect x="{x+2.600}" y="2.500" width="1.6" height="28" rx=".8" fill="#fff" opacity=".55"/>'
              f'<rect x="{x+11}" y="2.500" width="1.4" height="28" rx=".7" fill="#3a2a10" opacity=".3"/>')
    garis_rusuk = '#6d676c' if mati else '#8a5c10'
    for x in (1, 96):
        for y in (9, 14.5, 20):
            i += (f'<rect x="{x+4.6}" y="{y}" width="5.6" height="2.4" rx="1.2" fill="{garis_rusuk}" opacity=".75"/>'
                  f'<rect x="{x+4.8}" y="{y+2.5}" width="5.2" height=".9" rx=".4" fill="#fff" opacity=".6"/>')
    i += '</g>'
    if cincin:
        i += f'<rect x="1.200" y="1.200" width="109.600" height="31" rx="7" fill="none" stroke="{cincin}" stroke-width="2.200"/>'
    simpan(nama, 112, 34, i, d, '10 20 10 20')

KUNING = ('#FFE08A', '#E9B43C', '#A8741A')
kaleng('isi-angka-diam', KUNING, ('#F9B9C3', '#F29AA8', '#D96F84'), '#FFF9EE', '#C4637A')
kaleng('isi-angka-sentuh', ('#FFF0B8', '#F7C851', '#B98420'), ('#FFCBD4', '#F7A9B6', '#E07D91'), '#FFFDF6', '#C4637A')
kaleng('isi-angka-tekan', KUNING, ('#F5A9B5', '#E88998', '#C4637A'), '#FFF6E4', '#A94D66', dy=1.4)
kaleng('isi-angka-aktif', KUNING, ('#F9B9C3', '#F29AA8', '#D96F84'), '#FFFFFF', '#C4637A', cincin='#245A58')
kaleng('isi-angka-mati', ('#e4e0e3', '#bcb6ba', '#8e878c'), ('#dbd4d7', '#c9c1c5', '#aca4a9'), '#efebe6', '#9d959a', mati=True)

# gerigi roda di bawah jendela (ubin, digeser saat diseret)
i = '<rect width="6" height="3" fill="#8a5a14" opacity=".28"/><rect x="1" width="2" height="3" rx="1" fill="#6b4410"/><rect x="3" width="1" height="3" fill="#ffe9a8"/>'
simpan('isi-angka-roda', 6, 3, i)

# ================= info: koin lonceng kuningan 22px (kanvas 26x28) =================
def koin(nama, a, b, c, ikon=TINTA, dy=0, cincin=False):
    d = rg('g', [(0, a), (.55, b), (1, c)], .34, .3, .8) + blur('b', 1.1)
    i = ('<circle cx="14.200" cy="17.400" r="10" fill="#2a1806" opacity=".38" filter="url(#b)"/>'
         f'<g transform="translate(0 {dy})">'
         f'<circle cx="13" cy="4.400" r="2.800" fill="none" stroke="{c}" stroke-width="1.8"/>'
         f'<circle cx="13" cy="16.600" r="10.600" fill="{c}"/><circle cx="13" cy="15.800" r="10.600" fill="url(#g)"/>'
         '<circle cx="13" cy="15.800" r="8.600" fill="none" stroke="#fff4c8" stroke-width=".8" opacity=".75"/>'
         '<path d="M5.400 12.400Q8 6.800 14 6.800" fill="none" stroke="#fff" stroke-width="1.5" stroke-linecap="round" opacity=".85"/>'
         f'<circle cx="13" cy="10.900" r="1.900" fill="{ikon}"/>'
         f'<path d="M10.800 14.200H14.100V20H15.600V21.800H10.600V20H11.900V16H10.800Z" fill="{ikon}" stroke="{ikon}" stroke-width=".5" stroke-linejoin="round"/>'
         '</g>')
    if cincin:
        i += '<circle cx="13" cy="15.800" r="11.900" fill="none" stroke="#FFF9EE" stroke-width="2.200"/><circle cx="13" cy="15.800" r="12.400" fill="none" stroke="#245A58" stroke-width="1.100"/>'
    simpan(nama, 26, 29, i, d)

koin('isi-info-diam', '#FFE9A0', '#E9B43C', '#A8741A')
koin('isi-info-sentuh', '#FFF6C8', '#F9CB52', '#B98420')
koin('isi-info-tekan', '#F5D674', '#D89F2C', '#8F6012', dy=1)
koin('isi-info-aktif', '#FFF6C8', '#F9CB52', '#B98420', cincin=True)
koin('isi-info-mati', '#e9e6e8', '#c2bcc0', '#8e878c', ikon='#6A5F72')

# balon kertas (9-slice 14) dan ekornya
d = lg('a', [(0, '#FFFDF6'), (1, '#FFF1D6')], 0, 0, 0, 1) + blur('b', 2.6)
i = ('<rect x="8" y="10" width="47" height="46" rx="9" fill="#1d1208" opacity=".4" filter="url(#b)"/>'
     '<rect x="6" y="7" width="48" height="48" rx="9" fill="#c9ad7c"/>'
     '<rect x="6" y="5" width="48" height="48" rx="9" fill="url(#a)"/>'
     '<rect x="9.500" y="8.500" width="41" height="41" rx="6" fill="none" stroke="#C4637A" stroke-width="1" opacity=".35"/>')
simpan('isi-info-balon', 62, 62, i, d, '16 16 16 16')
simpan('isi-info-ekor', 18, 11, '<path d="M1 11 8 2Q9 .8 10 2L17 11Z" fill="#FFFDF6"/><path d="M1 11 8 2Q9 .8 10 2L17 11" fill="none" stroke="#c9ad7c" stroke-width="1"/>')

# ================= jalur: label kiriman kardus (9-slice 8 12 8 30), kanvas 96x30 =================
d = (lg('k', [(0, '#EBC08A'), (.5, '#D8A468'), (1, '#BE884F')], 0, 0, 0, 1) + blur('b', 1.4)
     + rg('g', [(0, '#FFE08A'), (.6, '#E9B43C'), (1, '#A8741A')]) + lg('p', [(0, '#FFFDF6'), (1, '#FBF0D8')], 0, 0, 0, 1))
BENTUK = 'M11 1.500H90Q93 1.500 93 4.500V24Q93 27 90 27H11L2 17.500Q.6 14.300 2 11Z'
i = (f'<path d="{BENTUK}" transform="translate(2 2.800)" fill="#2a1806" opacity=".34" filter="url(#b)"/>'
     f'<path d="{BENTUK}" transform="translate(0 1.800)" fill="#8a5c2c"/>'
     f'<path d="{BENTUK}" fill="url(#k)"/>'
     '<path d="M2.600 13 11.400 2.600H90" fill="none" stroke="#fde6bb" stroke-width="1.4"/>'
     '<circle cx="13" cy="14.300" r="5.400" fill="url(#g)"/><circle cx="13" cy="14.300" r="2.500" fill="#3a2410"/>'
     '<path d="M13 14Q8 9 3 8Q0 7.400 .6 4" fill="none" stroke="#98251F" stroke-width="1.700" stroke-linecap="round"/>'
     '<path d="M13 14Q8 9 3 8Q0 7.400 .6 4" fill="none" stroke="#FA9F95" stroke-width=".6" stroke-dasharray="2 2" stroke-linecap="round"/>'
     '<rect x="23" y="4.500" width="66" height="19.500" rx="3" fill="url(#p)"/>'
     '<path d="M23.500 21V7.500Q23.500 5 26 5H87" fill="none" stroke="#8a5a2c" stroke-width="1" opacity=".3"/>')
simpan('isi-jalur-label', 96, 31, i, d, '8 12 8 30')

# ================= pemisah: benang wol (ubin 48x14) + simpul =================
def benang():
    pts = [(x, 6.4 + 1.3 * math.sin(2 * math.pi * x / 48)) for x in range(-6, 55, 2)]
    p = 'M' + ' L'.join(f'{x} {y:.2f}' for x, y in pts)
    o = (f'<path d="{p}" transform="translate(.8 2)" fill="none" stroke="#3e1e0e" stroke-width="2.600" opacity=".2"/>'
         f'<path d="{p}" fill="none" stroke="#98251F" stroke-width="3.400"/>'
         f'<path d="{p}" transform="translate(-.2 -.4)" fill="none" stroke="#E2483D" stroke-width="2.300"/>')
    for x in range(-4, 52, 4):
        y = 6.4 + 1.3 * math.sin(2 * math.pi * x / 48)
        o += (f'<path d="M{x-1.3} {y-1.5:.2f} q2 .6 2.4 3" fill="none" stroke="#98251F" stroke-width=".8"/>'
              f'<path d="M{x-.3} {y-1.4:.2f} l1.2 .9" fill="none" stroke="#FA9F95" stroke-width=".8" stroke-linecap="round"/>')
    for x, s in ((9, -1), (31, 1)):
        y = 6.4 + 1.3 * math.sin(2 * math.pi * x / 48)
        o += f'<path d="M{x} {y+s*1.4:.2f} q1.5 {s*2} 3.5 {s*2.2}" fill="none" stroke="#E2483D" stroke-width=".5"/>'
    return o
simpan('isi-pemisah-benang', 48, 14, benang())

d = rg('g', [(0, '#FF8A7E'), (.55, '#E2483D'), (1, '#8d211c')]) + blur('b', 1)
i = ('<ellipse cx="16" cy="11" rx="6" ry="4.500" fill="#3e1e0e" opacity=".32" filter="url(#b)"/>'
     '<g fill="none" stroke-linecap="round"><path d="M14 9Q9 15 4 13.500M17 9Q20 15 26 14" stroke="#98251F" stroke-width="2.600"/>'
     '<path d="M14 8.600Q9 14.600 4 13.100M17 8.600Q20 14.600 26 13.600" stroke="#E2483D" stroke-width="1.400"/></g>'
     '<ellipse cx="15" cy="7.400" rx="5.600" ry="5" fill="url(#g)"/>'
     '<path d="M10.500 6Q15 4 19 9.400M11 9.600Q14.500 6 19.800 5.800" fill="none" stroke="#98251F" stroke-width="1.100"/>'
     '<path d="M11.800 4.800Q14 3 16.800 3.600" fill="none" stroke="#ffc0b8" stroke-width="1" stroke-linecap="round"/>')
simpan('isi-pemisah-simpul', 30, 17, i, d)

# ================= lencana: washi tape (9-slice 4 10) =================
r = random.Random(31)
ki = [(3.6 + r.uniform(-2.4, 1.4), 2 + k * 4.0) for k in range(6)]
ka = [(44 + r.uniform(-1.4, 2.4), 22 - k * 4.0) for k in range(6)]
p = 'M' + ' L'.join(f'{x:.1f} {y:.1f}' for x, y in ki + ka) + 'Z'
d = lg('a', [(0, '#FFD1D8'), (.5, '#F9B4BF'), (1, '#EE96A6')], 0, 0, 0, 1) + blur('b', 1) + f'<clipPath id="c"><path d="{p}"/></clipPath>'
i = (f'<path d="{p}" transform="translate(1 1.700)" fill="#4a2a0c" opacity=".3" filter="url(#b)"/>'
     f'<path d="{p}" fill="url(#a)"/><g clip-path="url(#c)"><rect y="3.400" width="48" height="1.2" fill="#fff" opacity=".8"/>'
     '<rect y="19.400" width="48" height="1.2" fill="#fff" opacity=".8"/><rect y="21" width="48" height="1" fill="#C4637A" opacity=".5"/></g>')
i = i.replace('</g>', '</g><path d="M9 6.800H39M9 17H39" stroke="#fff" stroke-width="1" stroke-dasharray="2.500 2" opacity=".95" fill="none"/>')
simpan('isi-lencana-tape', 48, 25, i, d, '6 12 6 12')
# cap jejak kaki di ujung pita (terang di bawah, tinta di atas)
def jejak(warna, dx=0, dy=0):
    return (f'<g transform="translate({9.5+dx} {11+dy}) rotate(-12)" fill="{warna}"><path d="M0 0C3.200 0 6 3.400 5 5.800C4 7.800 1.6 6 0 6S-4 7.800-5 5.800C-6 3.400-3.200 0 0 0Z"/>'
            '<circle cx="-6" cy="-1" r="2"/><circle cx="-2.300" cy="-4.800" r="2.200"/><circle cx="2.600" cy="-4.800" r="2.200"/><circle cx="6.200" cy="-1" r="2"/></g>')
simpan('isi-lencana-motif', 19, 20, jejak('#fff', .6, .9) + jejak('#A8445F'))

# ================= pesan: kertas tempel (9-slice 16) =================
def catatan(nama, a, b, tepi, garis):
    d = lg('a', [(0, a), (1, b)], 0, 0, .4, 1) + blur('b', 2.6)
    KERTAS = 'M7 4H64Q66 4 66 6V57L57 66H7Q5 66 5 64V6Q5 4 7 4Z'
    i = ('<path d="M10 11H68V59L58 69H10Z" fill="#2a1806" opacity=".34" filter="url(#b)"/>'
         f'<path d="{KERTAS}" transform="translate(0 1.300)" fill="{tepi}"/>'
         f'<path d="{KERTAS}" fill="url(#a)"/>'
         '<path d="M6 62V6Q6 5 8 5H63" fill="none" stroke="#fff" stroke-width="1.3" opacity=".85"/>'
         f'<path d="M57 66 66 57 66 59Q66 59 59 68Z" fill="{tepi}" opacity=".3"/>'
         f'<path d="M57 66C58.500 62 58 59.500 57.500 57.500C60 58 63 58 66 57Z" fill="{garis}"/>'
         '<path d="M57 66C58.500 62 58 59.500 57.500 57.500C60 58 63 58 66 57Z" fill="#fff" opacity=".35"/>')
    simpan(nama, 72, 72, i, d, '16 16 16 16')

catatan('isi-pesan-biasa', '#FFF7C9', '#FBE79C', '#D5B65A', '#EBCF73')
catatan('isi-pesan-masalah', '#FFE7E4', '#FBC9C4', '#C4637A', '#EE9FA6')
selotip('isi-pesan-selotip', '#d5efe8', '#8ec4ba', 17, 56, 20)
selotip('isi-pesan-selotip-masalah', '#ffb0a8', '#E2483D', 19, 56, 20)

simpan('isi-pesan-serat', 72, 72, butir(1, 1, 70, 71, 110, 6, '#7a5320', '#ffffff', .17)
       + bintik(72, 72, 3, 3, 69, 69, 16, 12, ('#8a6a3a', '#ffffff'), .25))

# bekas cakar: tiga sayatan menembus kertas
i = ''
for k, (x, y, s) in enumerate(((5, 7, .86), (14, 3, 1), (23, 6, .9))):
    p = f'M{x+9} {y} C{x+6} {y+12*s} {x+3} {y+21*s} {x-3} {y+31*s} C{x+4} {y+22*s} {x+9} {y+13*s} {x+11.500} {y+1.400}Z'
    i += (f'<path d="{p}" transform="translate(1 .7)" fill="#fff" opacity=".9"/>'
          f'<path d="{p}" fill="#B93A36"/>')
simpan('isi-pesan-cakar', 38, 40, i)
print('beres')

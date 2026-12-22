"""Resep bahan bersama tema "Stasiun Alien" (Halte Jemput Fajar), gaya Googie 1960.
Cahaya dari KIRI BAWAH (matahari di cakrawala): pinggir bawah-kiri hangat persik, pinggir atas lilac,
kilap putih di kiri bawah, bayangan jatuh ke KANAN (sedikit ke bawah) berwarna nila.

Dipakai gen_a.py (awalan a-) dan gen_b.py (awalan b-).
Semua resep mengembalikan pasangan (defs, isi) berupa teks SVG. `p` = awalan id, harus unik dalam satu berkas.
Gabungkan dengan susun(), tulis dengan simpan():

    d, i = susun(bayangan('b', 2, 2, 80, 30, 8), enamel('e', 2, 2, 80, 30, 8, 'krem'))
    simpan('b-contoh', 86, 36, i, d, slice_='12 14 12 14')

Hanya gradient, clipPath, dan bentuk vektor. TANPA filter/blur/pattern/teks: bayangan lembut = lapisan tipis bertumpuk.
Semua path memakai M/L/C/Z absolut dengan koma.

Tentang 9-slice: bagian tengah DIMELARKAN. Lengkung dan kilap harus berada di daerah sudut; yang boleh melar
hanya pita lurus. Pola dua arah (butir pasir) pakai ubin_pasir() sebagai background-repeat.
"""
import math
import random
import re
from pathlib import Path

ASET = Path(__file__).resolve().parents[2] / 'desain-tema' / 'alien' / 'aset'

# ---------- palet ----------
LANGIT = '#CDBDF2'         # langit atas
FAJAR = '#FFD9BC'          # langit bawah / persik
KORAL = '#E9997A'          # tanah pasir
KERTAS = '#FFF8EC'         # enamel krem (panel)
TINTA = '#2B2147'          # tinta nila
REDUP = '#5D5478'          # tinta pudar
NILA = '#3D2F66'           # badan menu
TEAL = '#14706A'           # aktif, fokus
BATA = '#B8432F'           # koral tua (tombol utama)
MINT = '#8FE3B0'           # chip terpilih
KUNING = '#FFE57A'         # kuning sinar
MASALAH = '#A32C2C'
PERAK = '#CFCBE0'
HANGAT = '#FFB98A'         # pantulan matahari di tepi bawah-kiri
BAYANG = '#2B2147'         # warna bayangan

# nama warna enamel / batu -> (terang, dasar, teduh, tepi)
WARNA = {
    'krem': ('#FFFDF6', '#FFF8EC', '#F5E9DC', '#A897B8'),
    'putih': ('#FFFFFF', '#FFFCF6', '#F6EEF4', '#B4A6CC'),
    'koral': ('#C24C36', '#B8432F', '#A53A29', '#74261F'),
    'pasir': ('#F6B597', '#EDA283', '#DF8C70', '#B3654F'),
    'mint': ('#B4F0CC', '#8FE3B0', '#72CB9A', '#3F9470'),
    'teal': ('#1B7F77', '#14706A', '#0F5C58', '#0A403E'),
    'kuning': ('#FFF2B4', '#FFE57A', '#F8CF5C', '#C0912F'),
    'nila': ('#53427F', '#3D2F66', '#32264F', '#1E1638'),
    'lilac': ('#E6DCFB', '#CDBDF2', '#B5A2E4', '#8570BC'),
    'merah': ('#BC3A36', '#A32C2C', '#8C2327', '#641A1F'),
    'mati': ('#E4DFE8', '#D8D2DF', '#CBC4D5', '#9F97AE'),
}


# ---------- dasar ----------
def n(v):
    """angka ringkas untuk atribut SVG"""
    s = f'{v:.2f}'.rstrip('0').rstrip('.')
    return '0' if s in ('', '-0') else s


def simpan(nama, w, h, isi, defs='', slice_=None):
    """Tulis desain-tema/alien/aset/<nama>.svg. slice_ = 'atas kanan bawah kiri' untuk 9-slice."""
    s = f' data-slice="{slice_}"' if slice_ else ''
    out = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{n(w)}" height="{n(h)}" viewBox="0 0 {n(w)} {n(h)}"{s}>'
           + (f'<defs>{defs}</defs>' if defs else '') + isi + '</svg>\n')
    for terlarang in ('feTurbulence', '<filter', '<pattern', '<mask', '<text', '<style', '<image', 'foreignObject'):
        assert terlarang not in out, f'{nama}: {terlarang} dilarang'
    for d in re.findall(r'\sd="([^"]*)"', out):
        assert re.fullmatch(r'[MLCZ0-9 ,.\-]*', d), f'{nama}: path harus M/L/C/Z absolut: {d[:60]}'
    ASET.mkdir(parents=True, exist_ok=True)
    (ASET / f'{nama}.svg').write_text(out, encoding='utf-8', newline='\n')


def susun(*bagian):
    """gabungkan beberapa (defs, isi) menjadi satu; urutan isi = urutan gambar"""
    return ''.join(b[0] for b in bagian), ''.join(b[1] for b in bagian)


def stp(stops):
    """stops: [(offset, warna[, opasitas]), ...]"""
    return ''.join(f'<stop offset="{s[0]}" stop-color="{s[1]}"'
                   + (f' stop-opacity="{s[2]}"' if len(s) > 2 else '') + '/>' for s in stops)


def lg(i, stops, x1=0, y1=0, x2=0, y2=1, user=False):
    u = ' gradientUnits="userSpaceOnUse"' if user else ''
    return f'<linearGradient id="{i}" x1="{n(x1)}" y1="{n(y1)}" x2="{n(x2)}" y2="{n(y2)}"{u}>{stp(stops)}</linearGradient>'


def rg(i, stops, cx=.35, cy=.3, r=.75, user=False):
    u = ' gradientUnits="userSpaceOnUse"' if user else ''
    return f'<radialGradient id="{i}" cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}"{u}>{stp(stops)}</radialGradient>'


def kotak(x, y, w, h, r=0):
    """path persegi sudut bulat (kurva eksplisit)"""
    r = max(0, min(r, w / 2, h / 2))
    k = r * .4477
    a, b, c, d = n(x), n(y), n(x + w), n(y + h)
    if r == 0:
        return f'M{a},{b} L{c},{b} L{c},{d} L{a},{d} Z'
    return (f'M{n(x + r)},{b} L{n(x + w - r)},{b} C{n(x + w - k)},{b} {c},{n(y + k)} {c},{n(y + r)} '
            f'L{c},{n(y + h - r)} C{c},{n(y + h - k)} {n(x + w - k)},{d} {n(x + w - r)},{d} '
            f'L{n(x + r)},{d} C{n(x + k)},{d} {a},{n(y + h - k)} {a},{n(y + h - r)} '
            f'L{a},{n(y + r)} C{a},{n(y + k)} {n(x + k)},{b} {n(x + r)},{b} Z')


def lingkar(cx, cy, r):
    """path lingkaran"""
    return kotak(cx - r, cy - r, 2 * r, 2 * r, r)


def garis(d, warna, tebal, op=1.0, putus=None):
    """garis berujung bulat; putus = 'panjang sela' untuk putus-putus"""
    p = f' stroke-dasharray="{putus}"' if putus else ''
    return '', (f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" opacity="{n(op)}" '
                f'stroke-linecap="round" stroke-linejoin="round"{p}/>')


def isi_(d, warna, op=1.0):
    return '', f'<path d="{d}" fill="{warna}" opacity="{n(op)}"/>'


def jepit(p, d, *bagian):
    """potong isi beberapa resep di dalam path d"""
    defs, isi = susun(*bagian)
    return defs + f'<clipPath id="{p}"><path d="{d}"/></clipPath>', f'<g clip-path="url(#{p})">{isi}</g>'


# ---------- cahaya dan bayangan ----------
def bayangan(p='b', x=0, y=0, w=10, h=10, r=6, opasitas=.26, kabur=2.2, dx=2.0, dy=1.4):
    """bayangan jatuh lembut ke kanan (matahari rendah di kiri). Sisakan ruang kabur+dx/dy di kanvas."""
    lapis = ''.join(f'<path d="{kotak(x + dx - e, y + dy - e, w + 2 * e, h + 2 * e, max(0, r + e))}" fill="{BAYANG}" opacity="{n(opasitas / 5.2)}"/>'
                    for e in (kabur, kabur * .66, kabur * .33, 0, -kabur * .28, -kabur * .55))
    return '', lapis


def bayangan_bulat(cx, cy, r, opasitas=.28, kabur=1.8, dx=1.8, dy=1.4):
    lapis = ''.join(f'<circle cx="{n(cx + dx)}" cy="{n(cy + dy)}" r="{n(r + e)}" fill="{BAYANG}" opacity="{n(opasitas / 5.2)}"/>'
                    for e in (kabur, kabur * .66, kabur * .33, 0, -kabur * .28, -kabur * .55))
    return '', lapis


def bintik(p='n', x=0, y=0, w=10, h=10, kerapatan=.05, seed=7, terang=.4, gelap=.1, tebal=.8):
    """butir bahan (pasir, batu); untuk bagian yang tidak dimelarkan"""
    a = random.Random(seed)
    jml = int(w * h * kerapatan)
    lapis = ''
    for warna, op in (('#FFFFFF', terang), ('#6A3550', gelap)):
        d = ' '.join(f'M{n(px)},{n(py)} L{n(px + .2)},{n(py)}'
                     for px, py in ((x + a.uniform(0, w), y + a.uniform(0, h)) for _ in range(jml)))
        if d and op:
            lapis += f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" stroke-linecap="round" opacity="{n(op)}"/>'
    return '', lapis


def serat(x, y, w, h, jarak=2.4, terang=.13, gelap=.1, tebal=.7, seed=3):
    """garis sikat mendatar searah (logam sikat): aman dimelarkan ke samping"""
    a = random.Random(seed)
    lapis, yy, i = '', y + jarak / 2, 0
    while yy < y + h:
        warna, op = ('#FFFFFF', terang) if i % 2 == 0 else (BAYANG, gelap)
        lapis += (f'<path d="M{n(x)},{n(yy)} L{n(x + w)},{n(yy)}" fill="none" stroke="{warna}" '
                  f'stroke-width="{n(tebal)}" opacity="{n(op * a.uniform(.55, 1))}"/>')
        yy += jarak / 2
        i += 1
    return '', lapis


# ---------- bentuk bantu ----------
def bulat(cx, cy, r, warna, op=1.0):
    return '', f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="{warna}" opacity="{n(op)}"/>'


def busur_d(cx, cy, rx, ry, dari=0, sampai=360, sudut=0, mulai=True):
    """path busur elips (kurva C). dari/sampai dalam derajat: 0 = kanan, 90 = bawah. sudut = kemiringan elips."""
    c, s = math.cos(math.radians(sudut)), math.sin(math.radians(sudut))

    def t(x, y):
        return f'{n(cx + x * c - y * s)},{n(cy + x * s + y * c)}'
    bagi = max(1, math.ceil(abs(sampai - dari) / 90 - 1e-6))
    step = math.radians((sampai - dari) / bagi)
    k = 4 / 3 * math.tan(step / 4)
    a = math.radians(dari)
    d = f'M{t(rx * math.cos(a), ry * math.sin(a))}' if mulai else ''
    for _ in range(bagi):
        b = a + step
        d += (f' C{t(rx * (math.cos(a) - k * math.sin(a)), ry * (math.sin(a) + k * math.cos(a)))} '
              f'{t(rx * (math.cos(b) + k * math.sin(b)), ry * (math.sin(b) - k * math.cos(b)))} '
              f'{t(rx * math.cos(b), ry * math.sin(b))}')
        a = b
    return d


def elips_d(cx, cy, rx, ry, sudut=0):
    return busur_d(cx, cy, rx, ry, 0, 360, sudut) + ' Z'


def elips(cx, cy, rx, ry, warna, op=1.0, sudut=0):
    return isi_(elips_d(cx, cy, rx, ry, sudut), warna, op)


def putar(sudut, cx, cy, *bagian):
    d, i = susun(*bagian)
    return d, f'<g transform="rotate({n(sudut)} {n(cx)} {n(cy)})">{i}</g>'


def ubin_pasir(s=16, seed=5, terang=.5, gelap=.16):
    """ubin butir pasir s x s (menyambung: butir tidak menyentuh tepi)"""
    a = random.Random(seed)
    isi = ''
    for i in range(int(s * s / 14)):
        x, y = a.uniform(1, s - 1), a.uniform(1, s - 1)
        warna, op = ('#FFFFFF', terang) if i % 2 else ('#8A3F4A', gelap)
        isi += f'<circle cx="{n(x)}" cy="{n(y)}" r="{n(a.uniform(.4, .8))}" fill="{warna}" opacity="{n(op)}"/>'
    return '', isi


# ---------- bahan ----------
def enamel(p='e', x=0, y=0, w=80, h=30, r=8, warna='krem', kilap=True):
    """enamel mengilap: badan bergradasi halus, garis tepi, pantulan lilac di atas, pantulan hangat
    di bawah-kiri, dan kilap putih pendek di sudut kiri bawah (tetap di daerah sudut: aman 9-slice)."""
    terang, dasar, teduh, tepi = WARNA[warna]
    bentuk = kotak(x, y, w, h, r)
    defs = (lg(f'{p}m', [(0, terang), (.45, dasar), (1, teduh)])
            + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>')
    isi = (f'<path d="{bentuk}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)" fill="none">'
           f'<path d="{kotak(x, y + 1.9, w, h, r)}" stroke="#D9CCFF" stroke-width="1.6" opacity=".55"/>'
           f'<path d="{kotak(x + .6, y - 2.2, w, h, r)}" stroke="{HANGAT}" stroke-width="2.4" opacity=".75"/></g>'
           f'<path d="{kotak(x + .45, y + .45, w - .9, h - .9, r - .4)}" fill="none" stroke="{tepi}" stroke-width=".9" opacity=".8"/>')
    if kilap and r >= 4:
        q = min(r, h / 2)
        isi += (f'<path d="M{n(x + 2.6)},{n(y + h - q * 1.05)} C{n(x + 2.8)},{n(y + h - q * .45)} {n(x + q * .5)},{n(y + h - 2.8)} {n(x + q * 1.05)},{n(y + h - 2.6)}" '
                f'fill="none" stroke="#FFFFFF" stroke-width="1.7" stroke-linecap="round" opacity=".85"/>'
                f'<circle cx="{n(x + q * 1.55)}" cy="{n(y + h - 2.6)}" r=".85" fill="#FFFFFF" opacity=".8"/>')
    return defs, isi


_PERAK = [(0, '#E9E4FA'), (.24, '#FFFFFF'), (.46, '#C3BEDB'), (.66, '#A9A4C6'), (.86, '#F0D8D4'), (1, '#C79C9A')]


def perak(p='s', x=0, y=0, w=40, h=10, r=4, mati=False):
    """logam perak pastel: lilac di atas, kilat putih, pantulan persik di bawah. Pita mendatar: aman dimelarkan."""
    st = [(0, '#E7E3EC'), (.5, '#CCC7D6'), (1, '#B2ACBF')] if mati else _PERAK
    bentuk = kotak(x, y, w, h, r)
    defs = lg(f'{p}m', st)
    isi = (f'<path d="{bentuk}" fill="url(#{p}m)"/>'
           f'<path d="{kotak(x + .4, y + .4, w - .8, h - .8, r - .3)}" fill="none" stroke="#6E668F" stroke-width=".8" opacity=".75"/>')
    return defs, isi


def perak_bulat(p='s', cx=10, cy=10, r=6, mati=False):
    """kenop / baut / cincin perak bundar"""
    st = [(0, '#F0EDF3'), (.6, '#C9C4D3'), (1, '#A8A2B6')] if mati else [(0, '#FFFFFF'), (.42, '#E3DEF2'), (.75, '#ADA7C9'), (1, '#8C84AC')]
    defs = rg(f'{p}m', st, .36, .66, .78)
    isi = (f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="url(#{p}m)"/>'
           f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r - .4)}" fill="none" stroke="#6E668F" stroke-width=".8" opacity=".75"/>'
           f'<circle cx="{n(cx - r * .36)}" cy="{n(cy + r * .36)}" r="{n(r * .18)}" fill="#FFFFFF" opacity=".9"/>')
    return defs, isi


def lampu(p='l', cx=5, cy=5, r=3, warna='kuning', nyala=False):
    """lampu bibir piring: redup = kaca berwarna kusam; nyala = terang dengan cincin datar di sekelilingnya"""
    terang, dasar, teduh, tepi = WARNA[warna]
    st = [(0, '#FFFFFF'), (.4, terang), (1, dasar)] if nyala else [(0, terang), (.55, teduh), (1, tepi)]
    defs = rg(f'{p}m', st, .36, .66, .75)
    isi = ''
    if nyala:
        isi += f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r * 1.8)}" fill="{KUNING}" opacity=".45"/>'
    isi += (f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="url(#{p}m)"/>'
            f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r - .3)}" fill="none" stroke="#7A5A33" stroke-width=".6" opacity=".55"/>'
            f'<circle cx="{n(cx - r * .32)}" cy="{n(cy + r * .3)}" r="{n(r * .26)}" fill="#FFFFFF" opacity=".95"/>')
    return defs, isi


def kubah(p='k', cx=20, cy=20, r=14, warna='#BFE6F4', op=.55, setengah=False):
    """kaca kubah / lensa. setengah=True: setengah bola di atas garis cy (kubah piring)."""
    d = busur_d(cx, cy, r, r, 180, 360) + ' Z' if setengah else elips_d(cx, cy, r, r)
    defs = rg(f'{p}m', [(0, '#FFFFFF', op), (.6, warna, op), (1, '#8C7CC4', min(1, op + .3))], .4, .62, .72)
    isi = (f'<path d="{d}" fill="url(#{p}m)"/>'
           f'<path d="{d}" fill="none" stroke="#6E668F" stroke-width=".9" opacity=".7"/>')
    a, b = (182, 244) if setengah else (112, 178)
    isi += (f'<path d="{busur_d(cx, cy, r * .74, r * .74, a, b)}" fill="none" stroke="#FFFFFF" stroke-width="{n(max(1.1, r * .13))}" stroke-linecap="round" opacity=".95"/>'
            f'<circle cx="{n(cx + r * .4)}" cy="{n(cy - r * .48)}" r="{n(r * .09)}" fill="#FFFFFF" opacity=".85"/>')
    return defs, isi


def batu_bulan(p='m', x=0, y=0, w=34, h=34, r=13, warna='putih', kawah=((.74, .26, .1), (.2, .34, .065), (.7, .76, .06))):
    """batu bulan licin bundar-persegi dengan kawah dangkal. kawah = (fx, fy, fr) relatif ukuran."""
    terang, dasar, teduh, tepi = WARNA[warna]
    bentuk = kotak(x, y, w, h, r)
    defs = (rg(f'{p}m', [(0, terang), (.55, dasar), (1, teduh)], .34, .66, .8)
            + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>')
    isi = f'<path d="{bentuk}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)">'
    for fx, fy, fr in kawah:
        cx, cy, rr = x + w * fx, y + h * fy, min(w, h) * fr
        isi += (f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(rr)}" fill="{tepi}" opacity=".22"/>'
                f'<path d="{busur_d(cx, cy, rr, rr, -70, 40)}" fill="none" stroke="#FFFFFF" stroke-width=".9" stroke-linecap="round" opacity=".9"/>')
    isi += (f'<path d="{kotak(x + .8, y - 2.4, w, h, r)}" fill="none" stroke="{HANGAT}" stroke-width="2.8" opacity=".7"/>'
            f'<path d="{kotak(x, y + 2, w, h, r)}" fill="none" stroke="#D9CCFF" stroke-width="1.6" opacity=".6"/></g>'
            f'<path d="{kotak(x + .45, y + .45, w - .9, h - .9, r - .4)}" fill="none" stroke="{tepi}" stroke-width=".9" opacity=".85"/>')
    return defs, isi


def pasir(p='g', x=0, y=0, w=80, h=30, r=8, butir=True, warna='pasir', seed=4):
    """hamparan pasir koral. butir=True hanya untuk bidang yang tidak dimelarkan (selain itu pakai ubin_pasir)."""
    terang, dasar, teduh, tepi = WARNA[warna]
    bentuk = kotak(x, y, w, h, r)
    defs = lg(f'{p}m', [(0, teduh), (.45, dasar), (1, terang)], 0, 0, 0, 1) + f'<clipPath id="{p}k"><path d="{bentuk}"/></clipPath>'
    isi = f'<path d="{bentuk}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)">'
    if butir:
        isi += bintik(p, x, y, w, h, .07, seed, .7, .3, 1)[1]
    isi += f'</g><path d="{kotak(x + .45, y + .45, w - .9, h - .9, r - .4)}" fill="none" stroke="{tepi}" stroke-width=".9" opacity=".8"/>'
    return defs, isi


def cincin_planet(cx, cy, rx, ry, sudut=-20, warna='#FFE57A', tebal=2.6, bagian='depan', tepi='#B5832F'):
    """setengah cincin planet. bagian = 'belakang' (digambar sebelum bola) atau 'depan' (sesudah bola)."""
    a, b = (180, 360) if bagian == 'belakang' else (0, 180)
    d = busur_d(cx, cy, rx, ry, a, b, sudut)
    return '', (f'<path d="{d}" fill="none" stroke="{tepi}" stroke-width="{n(tebal + 1.2)}" stroke-linecap="round"/>'
                f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" stroke-linecap="round"/>')


def planet(p='o', cx=20, cy=20, r=10, warna=('#FFC9A8', '#F08C6C', '#B9557A'), cincin=True, sudut=-20,
           warna_cincin='#FFE57A'):
    """planet bercincin bervolume. warna = (terang, dasar, teduh). Ruang kanvas: rx cincin = r*1.62."""
    terang, dasar, teduh = warna
    defs = rg(f'{p}m', [(0, terang), (.5, dasar), (1, teduh)], .34, .68, .78) + f'<clipPath id="{p}k"><path d="{elips_d(cx, cy, r, r)}"/></clipPath>'
    isi = cincin_planet(cx, cy, r * 1.62, r * .5, sudut, warna_cincin, r * .22, 'belakang')[1] if cincin else ''
    isi += (f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="url(#{p}m)"/><g clip-path="url(#{p}k)" fill="none">'
            f'<path d="{busur_d(cx, cy - r * .9, r * 1.5, r * .8, 20, 160, sudut)}" stroke="#FFF1DE" stroke-width="{n(r * .18)}" opacity=".6"/>'
            f'<path d="{busur_d(cx, cy - r * .35, r * 1.5, r * .8, 20, 160, sudut)}" stroke="{teduh}" stroke-width="{n(r * .14)}" opacity=".5"/></g>'
            f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r - .4)}" fill="none" stroke="#7A3152" stroke-width=".8" opacity=".55"/>'
            f'<path d="{busur_d(cx, cy, r * .72, r * .72, 112, 165)}" fill="none" stroke="#FFFFFF" stroke-width="{n(r * .15)}" stroke-linecap="round" opacity=".9"/>')
    if cincin:
        isi += cincin_planet(cx, cy, r * 1.62, r * .5, sudut, warna_cincin, r * .22, 'depan')[1]
    return defs, isi


def lingkaran_tanaman(cx, cy, r, warna=TEAL, tebal=2.2, op=1.0):
    """tanda selesai: lingkaran tanaman (cincin terbuka + pusat + dua bulatan satelit)"""
    s = math.cos(math.radians(45))
    return '', (f'<g opacity="{n(op)}"><path d="{busur_d(cx, cy, r, r, -20, 290)}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" stroke-linecap="round"/>'
                f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r * .38)}" fill="{warna}"/>'
                f'<circle cx="{n(cx + r * s * 1.04)}" cy="{n(cy - r * s * 1.04)}" r="{n(r * .24)}" fill="{warna}"/>'
                f'<circle cx="{n(cx - r * .2)}" cy="{n(cy + r * .66)}" r="{n(r * .13)}" fill="{warna}"/></g>')


def sinar(p='z', cx=20, y=0, atas=8, bawah=30, tinggi=24, op=.6):
    """kerucut sinar datar krem-kuning (piring terbang)"""
    d = f'M{n(cx - atas / 2)},{n(y)} L{n(cx + atas / 2)},{n(y)} L{n(cx + bawah / 2)},{n(y + tinggi)} L{n(cx - bawah / 2)},{n(y + tinggi)} Z'
    defs = lg(f'{p}m', [(0, KUNING, op), (1, KUNING, op * .25)])
    return defs, f'<path d="{d}" fill="url(#{p}m)"/>'


def piring(p='f', cx=30, y=2, w=40, mati=False, nyala=False):
    """piring terbang tiga bagian: kubah kaca, bibir perak, lampu. y = puncak kubah; tinggi = w * .56"""
    u = w / 40
    lantai = y + 13.5 * u
    k = kubah(p + 'k', cx, lantai, 9.5 * u, '#B9C0CC' if mati else '#BFEBF0', .85 if not mati else .7, setengah=True)
    st = [(0, '#EDEAF1'), (.5, '#CBC6D5'), (1, '#A9A3B8')] if mati else [(0, '#FFFFFF'), (.45, '#D6D0EC'), (.75, '#A59EC6'), (1, '#E7B7AE')]
    badan = (f'M{n(cx - 9 * u)},{n(lantai - .5 * u)} C{n(cx - 15 * u)},{n(lantai)} {n(cx - 20 * u)},{n(lantai + 2.4 * u)} {n(cx - 20 * u)},{n(lantai + 3.6 * u)} '
             f'C{n(cx - 20 * u)},{n(lantai + 6.2 * u)} {n(cx - 11 * u)},{n(lantai + 8 * u)} {n(cx)},{n(lantai + 8 * u)} '
             f'C{n(cx + 11 * u)},{n(lantai + 8 * u)} {n(cx + 20 * u)},{n(lantai + 6.2 * u)} {n(cx + 20 * u)},{n(lantai + 3.6 * u)} '
             f'C{n(cx + 20 * u)},{n(lantai + 2.4 * u)} {n(cx + 15 * u)},{n(lantai)} {n(cx + 9 * u)},{n(lantai - .5 * u)} Z')
    defs = k[0] + lg(f'{p}m', st)
    isi = k[1] + (f'<path d="{badan}" fill="url(#{p}m)"/>'
                  f'<path d="{badan}" fill="none" stroke="#5F5785" stroke-width="{n(max(.7, .9 * u))}" stroke-linejoin="round"/>'
                  f'<path d="{busur_d(cx, lantai + 2.4 * u, 15.5 * u, 2.6 * u, 20, 160)}" fill="none" stroke="#FFFFFF" stroke-width="{n(.9 * u)}" stroke-linecap="round" opacity=".85"/>')
    for i, (dx, dy) in enumerate(((-13.5, 4.6), (-5, 5.9), (5, 5.9), (13.5, 4.6))):
        warna = '#AFA9BC' if mati else ('#FFFDF0' if nyala else ('#FFE57A', '#FF9C7A')[i % 2])
        if nyala:
            isi += f'<circle cx="{n(cx + dx * u)}" cy="{n(lantai + dy * u)}" r="{n(2.8 * u)}" fill="{KUNING}" opacity=".6"/>'
        isi += f'<circle cx="{n(cx + dx * u)}" cy="{n(lantai + dy * u)}" r="{n(1.6 * u)}" fill="{warna}" stroke="#5F5785" stroke-width="{n(.5 * u)}"/>'
    return defs, isi

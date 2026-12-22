"""Resep bahan bersama tema "Neo Brutalism" (Dinding Pasak). Warna DATAR, garis hitam tegas, tanpa gradasi,
tanpa bayangan lembut. Bayangan keras = SISI balok yang tebal ke KANAN BAWAH.

Dipakai gen_a.py (awalan a-) dan gen_b.py (awalan b-).
Semua resep mengembalikan pasangan (defs, isi) berupa teks SVG. Gabungkan dengan susun(), tulis dengan simpan():

    d, i = susun(balok(1, 1, 60, 30, 4, 'stabilo'), pasak(12, 16, 6))
    simpan('b-contoh', 67, 37, i, d, slice_='10 16 10 16')

UKURAN BALOK: x, y, w, h = tepi LUAR muka (garis sudah di dalamnya). Sisi menjulur sejauh `tebal` ke kanan dan
ke bawah, jadi kanvas minimal x+w+tebal kali y+h+tebal.
TEBAL hanya tiga tingkat: 2, 4, 6. GARIS 2-3 px (GARIS = 2.5 bawaan, GARIS_KECIL = 2).
Bayangan yang diam = lapisan sisi() tersendiri; muka() lapisan lain di atasnya dan boleh digeser (tekan).

DASAR : n, simpan, susun, kotak, lingkar, elips, poli, garis, isi_, bentuk, jepit
BALOK : balok, muka, sisi, kilap, sisi_lingkar
BENDA : pasak (tudung bundar), lubang_pasak, papan_pasak, ubin_pasak, daun_flap, penjepit, cincin_arcade, paku, centang_garis
LAIN  : cincin_fokus (garis fokus keyboard)

Semua path memakai M/L/C/Z absolut dengan koma. Tanpa filter/mask/pattern/teks.
"""
import re
from pathlib import Path

ASET = Path(__file__).resolve().parents[2] / 'desain-tema' / 'neo' / 'aset'

# ---------- palet (REFERENSI.md bagian 6) ----------
TINTA = '#111014'          # teks, garis, bayangan
REDUP = '#55505C'          # teks redup
KERTAS = '#FFFDF5'
PAPAN = '#EFE6D2'          # papan pasak
LUBANG = '#CDBF9F'
MENU = '#221C2E'
TEKS_MENU = '#FFFDF5'
MENU_REDUP = '#BDB4CC'
STABILO = '#D4FF1E'        # jangan jadi warna teks / garis tipis di kertas
UNGU = '#9B5CFF'           # hanya teks TINTA di atasnya, jangan putih
UNGU_TUA = '#6D31D9'       # boleh teks putih
MERAH_MUDA = '#FF8FC2'
BIRU = '#6FD8FF'
MASALAH = '#B3261E'
PUTIH = '#FFFFFF'

GARIS = 2.5
GARIS_KECIL = 2.0

# nama bahan -> (muka, sisi_warna (bila sisi tidak hitam), kilap)
WARNA = {
    'stabilo': (STABILO, '#94B500', '#F4FFC2'),
    'stabilo_pucat': ('#EFFFA8', '#94B500', PUTIH),
    'ungu': (UNGU, UNGU_TUA, '#D9C2FF'),
    'ungu_tua': (UNGU_TUA, '#46199A', '#A878F5'),
    'putih': (PUTIH, '#CFC9BC', '#E9E3D3'),
    'kertas': (KERTAS, '#CFC7B0', '#EDE6D3'),
    'papan': (PAPAN, '#C3B694', '#FAF5E8'),
    'merah_muda': (MERAH_MUDA, '#C9558A', '#FFD3E7'),
    'biru': (BIRU, '#2F97C2', '#CFF2FF'),
    'masalah': (MASALAH, '#7A150F', '#E0675F'),
    'hitam': ('#26232D', '#111014', '#57515F'),
    'menu': (MENU, '#120E1A', '#4A405E'),
    'mati': ('#DEDBD3', '#A9A59B', '#EFEDE8'),
}


# ---------- dasar ----------
def n(v):
    """angka ringkas untuk atribut SVG"""
    s = f'{v:.2f}'.rstrip('0').rstrip('.')
    return '0' if s in ('', '-0') else s


def simpan(nama, w, h, isi, defs='', slice_=None):
    """Tulis desain-tema/neo/aset/<nama>.svg. slice_ = 'atas kanan bawah kiri' untuk 9-slice."""
    s = f' data-slice="{slice_}"' if slice_ else ''
    out = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{n(w)}" height="{n(h)}" viewBox="0 0 {n(w)} {n(h)}"{s}>'
           + (f'<defs>{defs}</defs>' if defs else '') + isi + '</svg>\n')
    for terlarang in ('feTurbulence', '<filter', '<pattern', '<mask', '<text', '<style', '<image', 'foreignObject', 'Gradient'):
        assert terlarang not in out, f'{nama}: {terlarang} dilarang'
    for d in re.findall(r'\sd="([^"]*)"', out):
        assert re.fullmatch(r'[MLCZ0-9 ,.\-]*', d), f'{nama}: path harus M/L/C/Z absolut: {d[:60]}'
    ASET.mkdir(parents=True, exist_ok=True)
    (ASET / f'{nama}.svg').write_text(out, encoding='utf-8', newline='\n')


def susun(*bagian):
    """gabungkan beberapa (defs, isi) menjadi satu; urutan isi = urutan gambar"""
    return ''.join(b[0] for b in bagian), ''.join(b[1] for b in bagian)


def kotak(x, y, w, h, r=0):
    """path persegi sudut bulat (kurva eksplisit)"""
    r = max(0, min(r, w / 2, h / 2))
    a, b, c, d = n(x), n(y), n(x + w), n(y + h)
    if r == 0:
        return f'M{a},{b} L{c},{b} L{c},{d} L{a},{d} Z'
    k = r * .4477
    return (f'M{n(x + r)},{b} L{n(x + w - r)},{b} C{n(x + w - k)},{b} {c},{n(y + k)} {c},{n(y + r)} '
            f'L{c},{n(y + h - r)} C{c},{n(y + h - k)} {n(x + w - k)},{d} {n(x + w - r)},{d} '
            f'L{n(x + r)},{d} C{n(x + k)},{d} {a},{n(y + h - k)} {a},{n(y + h - r)} '
            f'L{a},{n(y + r)} C{a},{n(y + k)} {n(x + k)},{b} {n(x + r)},{b} Z')


def lingkar(cx, cy, r):
    """path lingkaran"""
    return elips(cx, cy, r, r)


def elips(cx, cy, rx, ry):
    """path elips"""
    k, l = rx * .5523, ry * .5523
    return (f'M{n(cx)},{n(cy - ry)} C{n(cx + k)},{n(cy - ry)} {n(cx + rx)},{n(cy - l)} {n(cx + rx)},{n(cy)} '
            f'C{n(cx + rx)},{n(cy + l)} {n(cx + k)},{n(cy + ry)} {n(cx)},{n(cy + ry)} '
            f'C{n(cx - k)},{n(cy + ry)} {n(cx - rx)},{n(cy + l)} {n(cx - rx)},{n(cy)} '
            f'C{n(cx - rx)},{n(cy - l)} {n(cx - k)},{n(cy - ry)} {n(cx)},{n(cy - ry)} Z')


def poli(titik, tutup=True):
    """path garis lurus dari [(x, y), ...]"""
    d = 'M' + ' L'.join(f'{n(x)},{n(y)}' for x, y in titik)
    return d + (' Z' if tutup else '')


def garis(d, warna=TINTA, tebal=GARIS, op=1.0, putus=None, ujung='round'):
    """garis; ujung 'round' | 'butt' | 'square'; putus = 'panjang sela'"""
    p = f' stroke-dasharray="{putus}"' if putus else ''
    o = f' opacity="{n(op)}"' if op != 1 else ''
    return '', (f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{n(tebal)}" '
                f'stroke-linecap="{ujung}" stroke-linejoin="round"{o}{p}/>')


def isi_(d, warna, op=1.0):
    o = f' opacity="{n(op)}"' if op != 1 else ''
    return '', f'<path d="{d}" fill="{warna}"{o}/>'


def bentuk(d, warna, tebal=GARIS, tepi=TINTA):
    """isian datar + garis tepi (garis berpusat pada path)"""
    s = f' stroke="{tepi}" stroke-width="{n(tebal)}" stroke-linejoin="round"' if tebal else ''
    return '', f'<path d="{d}" fill="{warna}"{s}/>'


def jepit(p, d, *bagian):
    """potong isi beberapa resep di dalam path d"""
    defs, isi = susun(*bagian)
    return defs + f'<clipPath id="{p}"><path d="{d}"/></clipPath>', f'<g clip-path="url(#{p})">{isi}</g>'


def _warna(w):
    return WARNA.get(w, (w, TINTA, PUTIH))


# ---------- balok ----------
def _susun_sisi(buat_d, tebal, warna, g):
    """ekstrusi: salinan bergeser serong dari 0 ke tebal. buat_d(geser) -> path tengah garis."""
    langkah = max(1, int(tebal / .5))
    ds = [buat_d(tebal * i / langkah) for i in range(langkah + 1)]
    isi = ''.join(f'<path d="{d}" fill="{warna}" stroke="{TINTA}" stroke-width="{n(g)}" stroke-linejoin="round"/>' for d in ds)
    if warna != TINTA:  # warnai bagian dalam lagi supaya garis hanya tersisa di tepi luar
        isi += ''.join(f'<path d="{d}" fill="{warna}"/>' for d in ds)
    return '', isi


def sisi(x, y, w, h, tebal=4, r=4, warna=TINTA, g=GARIS):
    """badan/sisi balok saja (lapisan bayangan keras yang diam)"""
    warna = WARNA[warna][1] if warna in WARNA else warna
    h_ = g / 2
    return _susun_sisi(lambda t: kotak(x + t + h_, y + t + h_, w - g, h - g, max(0, r - h_)), tebal, warna, g)


def sisi_lingkar(cx, cy, r, tebal=4, warna=TINTA, g=GARIS):
    """sisi silinder untuk benda bundar; r = jari-jari luar muka"""
    warna = WARNA[warna][1] if warna in WARNA else warna
    return _susun_sisi(lambda t: lingkar(cx + t, cy + t, r - g / 2), tebal, warna, g)


def kilap(x, y, w, warna=PUTIH, tebal=2, op=1.0):
    """garis kilap tipis mendatar"""
    return garis(f'M{n(x)},{n(y)} L{n(x + w)},{n(y)}', warna, tebal, op)


def muka(x, y, w, h, warna='putih', r=4, g=GARIS, kilat=True):
    """muka datar bergaris hitam dengan satu garis kilap. x, y, w, h = tepi luar.
    Pada warna terang kilap jatuh di bawah (garis teduh), pada warna pekat di atas."""
    m, _, k = _warna(warna)
    h_ = g / 2
    b = [bentuk(kotak(x + h_, y + h_, w - g, h - g, max(0, r - h_)), m, g)]
    if kilat and w > 16 and h > 12:
        tepi = max(r * .7, 3.5) + g / 2
        bawah = warna in ('putih', 'kertas', 'mati')
        yk = y + h - g - 1.6 if bawah else y + g + 1.6
        b.append(kilap(x + tepi, yk, w - 2 * tepi, k, 1.6))
    return susun(*b)


def balok(x, y, w, h, tebal=4, warna='putih', r=4, g=GARIS, warna_sisi=TINTA, kilat=True):
    """balok lengkap: sisi + muka. warna_sisi = TINTA (bayangan keras) atau nama bahan (sisi bercat)."""
    b = [muka(x, y, w, h, warna, r, g, kilat)]
    if tebal:
        b.insert(0, sisi(x, y, w, h, tebal, r, warna_sisi, g))
    return susun(*b)


# ---------- benda ----------
def pasak(cx, cy, r=8, warna='ungu', tebal=2, g=GARIS_KECIL):
    """pasak bertudung bundar dilihat dari depan: sisi silinder, tudung datar, lengkung kilap"""
    m, _, k = _warna(warna)
    b = []
    if tebal:
        b.append(sisi_lingkar(cx, cy, r, tebal, TINTA, g))
    b.append(bentuk(lingkar(cx, cy, r - g / 2), m, g))
    if r >= 5:
        a = r - g - 1.4
        b.append(garis(f'M{n(cx - a)},{n(cy)} C{n(cx - a)},{n(cy - a * .55)} {n(cx - a * .55)},{n(cy - a)} {n(cx)},{n(cy - a)}', k, max(1.4, r * .17)))
    return susun(*b)


def lubang_pasak(cx, cy, r=3, warna='#2B2518', bibir=PUTIH):
    """lubang pada papan: bibir terang di kanan bawah, lubang gelap"""
    return susun(('', f'<circle cx="{n(cx + .8)}" cy="{n(cy + 1)}" r="{n(r)}" fill="{bibir}"/>'),
                 ('', f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="{warna}"/>'))


def papan_pasak(x, y, w, h, jarak=24, r=3, warna=PAPAN, lubang=LUBANG, bibir='#FAF5E8'):
    """bidang papan pasak polos dengan kisi lubang pucat (lubang di tengah tiap sel jarak x jarak)"""
    b = [isi_(kotak(x, y, w, h), warna)]
    yy = y + jarak / 2
    while yy + r <= y + h:
        xx = x + jarak / 2
        while xx + r <= x + w:
            b.append(lubang_pasak(xx, yy, r, lubang, bibir))
            xx += jarak
        yy += jarak
    return susun(*b)


def ubin_pasak(jarak=24, r=3, warna=PAPAN, lubang=LUBANG):
    """satu ubin papan pasak (untuk background-repeat); kanvas = jarak x jarak"""
    return papan_pasak(0, 0, jarak, jarak, jarak, r, warna, lubang)


def daun_flap(x, y, w, h, warna='hitam', r=4, g=GARIS_KECIL, bagian='penuh'):
    """daun split-flap: dua belah dengan celah tengah dan dua engsel. bagian = 'penuh' | 'atas' (belah atas saja)."""
    m, _, k = _warna(warna)
    tengah = y + h / 2
    if bagian == 'atas':
        return susun(bentuk(kotak(x + g / 2, y + g / 2, w - g, h / 2 - g / 2, r - 1), m, g),
                     kilap(x + r + 1, y + g + 1.3, w - 2 * r - 2, k, 1.4))
    # belah atas sedikit lebih terang: celah terbaca tanpa garis yang mencoret angka
    atas = {'hitam': '#38333F', 'mati': '#EAE8E2'}.get(warna, m)
    d = kotak(x + g, y + g, w - 2 * g, h / 2 - g, max(0, r - g))
    return susun(muka(x, y, w, h, warna, r, g, False), isi_(d, atas),
                 kilap(x + r + 1, y + g + 1.3, w - 2 * r - 2, k, 1.4),
                 bentuk(kotak(x - .2, tengah - 2.6, 3.4, 5.2, 1), '#8E8898', 1),
                 bentuk(kotak(x + w - 3.2, tengah - 2.6, 3.4, 5.2, 1), '#8E8898', 1))


def penjepit(x, y, w=28, warna='hitam', g=GARIS_KECIL):
    """penjepit kertas (binder clip) tampak depan; tinggi = w * .82. (x, y) = pojok kiri atas."""
    m, _, k = _warna(warna)
    h = w * .82
    atas, bawah = y + h * .48, y + h - g / 2
    kawat = (f'M{n(x + w * .32)},{n(atas + 1)} C{n(x + w * .1)},{n(y + h * .18)} {n(x + w * .2)},{n(y + g / 2)} {n(x + w * .5)},{n(y + g / 2)} '
             f'C{n(x + w * .8)},{n(y + g / 2)} {n(x + w * .9)},{n(y + h * .18)} {n(x + w * .68)},{n(atas + 1)}')
    badan = (f'M{n(x + w * .14)},{n(atas)} L{n(x + w * .86)},{n(atas)} L{n(x + w - g / 2)},{n(bawah)} '
             f'L{n(x + g / 2)},{n(bawah)} Z')
    return susun(garis(kawat, TINTA, g + 1.6), garis(kawat, '#C9C5D1', g - .6),
                 bentuk(badan, m, g), kilap(x + w * .22, atas + g + .8, w * .56, k, 1.4))


def cincin_arcade(cx, cy, r=10, warna='putih', cincin='hitam', g=GARIS_KECIL):
    """tombol arcade kecil: cincin dudukan lalu tudung cekung. r = jari-jari cincin luar."""
    m, _, k = _warna(warna)
    c = _warna(cincin)[0]
    a = r * .62
    t = a - g - .8
    b = [bentuk(lingkar(cx, cy, r - g / 2), c, g),
         bentuk(lingkar(cx, cy, a), m, g)]
    if t > 2:
        b.append(garis(f'M{n(cx + t)},{n(cy)} C{n(cx + t)},{n(cy + t * .55)} {n(cx + t * .55)},{n(cy + t)} {n(cx)},{n(cy + t)}', k, 1.5))
    return susun(*b)


def paku(cx, cy, r=2.6, warna='#C9C5D1'):
    """kepala paku/sekrup kecil untuk pelat"""
    return susun(bentuk(lingkar(cx, cy, r), warna, 1.4),
                 garis(f'M{n(cx - r * .45)},{n(cy + r * .45)} L{n(cx + r * .45)},{n(cy - r * .45)}', TINTA, 1.1))


def centang_garis(x, y, s=16, warna=TINTA, tebal=3):
    """tanda centang dalam kotak s x s"""
    return garis(poli([(x + s * .16, y + s * .54), (x + s * .40, y + s * .77), (x + s * .85, y + s * .25)], False), warna, tebal)


def cincin_fokus(d):
    """garis fokus keyboard: hitam tebal berinti ungu"""
    return susun(garis(d, TINTA, 4.4), garis(d, UNGU, 2))

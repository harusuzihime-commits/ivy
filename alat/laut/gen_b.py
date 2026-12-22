"""Aset Grup B tema "Dasar Laut" (awalan b-): latar + penghuni, menuKiri, panel, kotakGambar, jalur, pemisah,
lencana, pesan, progres.   py -3.12 alat/laut/gen_b.py

Hanya gradient dan bentuk vektor (tanpa filter, mask, teks). Cahaya dari kanan atas.
"""
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import umum
from umum import AIR, ASET, KACA, KARANG, PALUNG, PENDAR, REDUP, TINTA, n


class Gambar:
    """satu berkas SVG; g.lg / g.rg mengembalikan url(#id) dengan id unik"""
    def __init__(self, w, h):
        self.w, self.h, self.defs, self.isi = w, h, [], []

    def _stops(self, stops):
        return ''.join(f'<stop offset="{n(s[0])}" stop-color="{s[1]}"'
                       + (f' stop-opacity="{n(s[2])}"' if len(s) > 2 else '') + '/>' for s in stops)

    def lg(self, stops, x1=0, y1=0, x2=0, y2=1, user=False):
        i = f'g{len(self.defs)}'
        u = ' gradientUnits="userSpaceOnUse"' if user else ''
        self.defs.append(f'<linearGradient id="{i}" x1="{n(x1)}" y1="{n(y1)}" x2="{n(x2)}" y2="{n(y2)}"{u}>{self._stops(stops)}</linearGradient>')
        return f'url(#{i})'

    def rg(self, stops, cx=.5, cy=.5, r=.5, user=False):
        i = f'g{len(self.defs)}'
        u = ' gradientUnits="userSpaceOnUse"' if user else ''
        self.defs.append(f'<radialGradient id="{i}" cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}"{u}>{self._stops(stops)}</radialGradient>')
        return f'url(#{i})'

    def p(self, d, fill='none', stroke=None, sw=1, op=1, cap='round'):
        a = f' fill="{fill}"'
        if stroke:
            a += f' stroke="{stroke}" stroke-width="{n(sw)}" stroke-linecap="{cap}" stroke-linejoin="round"'
        if op < 1:
            a += f' opacity="{n(op)}"'
        self.isi.append(f'<path d="{d}"{a}/>')

    def c(self, cx, cy, r, fill, op=1, ry=None, stroke=None, sw=1):
        a = f' fill="{fill}"' + (f' opacity="{n(op)}"' if op < 1 else '')
        if stroke:
            a += f' stroke="{stroke}" stroke-width="{n(sw)}"'
        if ry is None:
            self.isi.append(f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}"{a}/>')
        else:
            self.isi.append(f'<ellipse cx="{n(cx)}" cy="{n(cy)}" rx="{n(r)}" ry="{n(ry)}"{a}/>')

    def halo(self, cx, cy, r, warna, op=1, ry=None):
        self.c(cx, cy, r, self.rg([(0, warna, op), (.35, warna, op * .5), (.7, warna, op * .13), (1, warna, 0)]), ry=ry)

    def klip(self, d):
        i = f'k{len(self.defs)}'
        self.defs.append(f'<clipPath id="{i}"><path d="{d}"/></clipPath>')
        return i

    def tambah(self, *bagian):
        """masukkan resep umum.py (pasangan defs, isi)"""
        for d, i in bagian:
            self.defs.append(d)
            self.isi.append(i)

    def simpan(self, nama, slice_=None, rentang=False):
        umum.simpan('b-' + nama, self.w, self.h, ''.join(self.isi), ''.join(self.defs), slice_=slice_, regang=rentang)


# ---------- bentuk ----------
def pts(daftar, tutup=True):
    return 'M' + ' L'.join(f'{n(x)},{n(y)}' for x, y in daftar) + (' Z' if tutup else '')


def bez(p0, p1, p2, p3, t):
    u = 1 - t
    return tuple(u * u * u * a + 3 * u * u * t * b + 3 * u * t * t * c + t * t * t * d for a, b, c, d in zip(p0, p1, p2, p3))


def lengkung(ruas, per=16):
    """ruas = [(p0,p1,p2,p3), ...] -> titik-titik"""
    out = []
    for i, r in enumerate(ruas):
        out += [bez(*r, k / per) for k in range(0 if i == 0 else 1, per + 1)]
    return out


def pita(titik, w0, w1, pangkat=1.0):
    """garis tebal meruncing sebagai satu path tertutup; mengembalikan (d, sisi_a, sisi_b)"""
    a, b = [], []
    N = len(titik) - 1
    for i, (x, y) in enumerate(titik):
        x0, y0 = titik[max(0, i - 1)]
        x1, y1 = titik[min(N, i + 1)]
        dx, dy = x1 - x0, y1 - y0
        l = math.hypot(dx, dy) or 1
        w = (w1 + (w0 - w1) * (1 - i / N) ** pangkat) / 2
        a.append((x - dy / l * w, y + dx / l * w))
        b.append((x + dy / l * w, y - dx / l * w))
    ujung = titik[-1]
    return pts(a + [ujung] + b[::-1]), a, b


# =====================================================================
#  LATAR
# =====================================================================
def latar():
    # ---- air: gradasi + pendar kanan atas; direntang penuh ----
    g = Gambar(1280, 800)
    g.p('M0,0 L1280,0 L1280,800 L0,800 Z', g.lg([(0, '#0B2B45'), (.16, '#0D3654'), (.45, '#0A2A46'), (.78, '#081F37'), (1, PALUNG)]))
    g.p('M0,0 L1280,0 L1280,800 L0,800 Z', g.rg([(0, '#1C7A8E', .62), (.35, '#14607C', .3), (.7, '#0F4C6B', .08), (1, '#0F4C6B', 0)], 1190, -90, 700, True))
    g.p('M0,0 L1280,0 L1280,800 L0,800 Z', g.lg([(0, PALUNG, .5), (.45, PALUNG, .1), (.7, PALUNG, 0)], 0, 0, 1, 0))
    g.simpan('l-air', rentang=True)

    # ---- sinar lembut dari kanan atas: tiap berkas = beberapa lapis supaya tepinya tidak keras ----
    g = Gambar(640, 560)
    for x0, lebar, jatuh, op in ((560, 34, 380, .05), (500, 16, 260, .06), (620, 60, 420, .035), (430, 24, 330, .03)):
        for k, f in enumerate((2.2, 1.6, 1.1, .7, .35)):
            a, b = x0 - lebar * f / 2, x0 + lebar * f / 2
            g.p(pts([(a, -10), (b, -10), (b - jatuh + lebar * f * 1.4, 560), (a - jatuh - lebar * f * 1.4, 560)]),
                g.lg([(0, '#BDF3EC', op * .85), (.3, '#7FDCE0', op * .5), (1, '#59E3D0', 0)]))
    g.simpan('l-sinar')

    # ---- tebing jauh (pudar) dan tebing tengah ----
    for nama, warna, op, seed, dasar, tinggi in (('l-tebing-jauh', '#10415E', .5, 4, 150, 150), ('l-tebing-dekat', '#08253E', .92, 9, 195, 88)):
        g = Gambar(1280, 240)
        a = random.Random(seed)
        t = [(0, 240)]
        x = 0
        while x <= 1280:
            tepi = abs(x - 640) / 640                      # tengah rendah, pinggir tinggi
            t.append((x, dasar - tinggi * (tepi ** 2.2) * .85 - a.uniform(0, 26) - 8 * math.sin(x / 47 + seed)))
            x += a.uniform(16, 34)
        t += [(1280, dasar - tinggi), (1280, 240)]
        g.p(pts(t), g.lg([(0, warna, op), (.6, warna, op), (1, PALUNG, op)]))
        g.p(pts(t[1:-1], False), stroke='#5BC8CC', sw=1, op=.10)
        g.simpan(nama, rentang=True)

    # ---- dasar pasir gelap ----
    g = Gambar(1280, 70)
    d = 'M0,48 C120,30 230,56 380,50 C520,44 600,62 760,56 C900,50 990,38 1100,46 C1180,52 1230,36 1280,38'
    g.p(d + ' L1280,70 L0,70 Z', g.lg([(0, '#12455C'), (.4, '#0A2A40'), (1, '#051422')], 0, 24, 0, 70, True))
    g.p(d, stroke='#7ADBD2', sw=1.1, op=.28)
    a = random.Random(3)
    for _ in range(150):
        x, y = a.uniform(0, 1280), a.uniform(52, 69)
        g.c(x, y, a.uniform(.5, 1.6), a.choice(['#2C6A78', '#1A4B60', '#8FD8D0']), a.uniform(.25, .6))
    g.simpan('l-dasar', rentang=True)


def jauh_atas():
    """siluet samar di pita atas kanan: punggung karang + bangkai kapal (kiri memudar)"""
    g = Gambar(640, 112)
    for warna, op, seed, naik in (('#1A5670', .42, 7, 46), ('#0E3854', .72, 21, 24)):
        a = random.Random(seed)
        t, x = [(0, 112)], 0
        while x < 640:
            k = x / 640
            t.append((x, 108 - naik * k ** 1.6 * 1.25 - a.uniform(0, 11) * k - 5 * k * math.sin(x / 31 + seed)))
            x += a.uniform(12, 24)
        t += [(640, 108 - naik * 1.3), (640, 112)]
        g.p(pts(t), g.lg([(0, warna, 0), (.35, warna, op), (1, warna, op)], 0, 0, 640, 0, True))
    # bangkai kapal miring
    g.isi.append('<g transform="translate(120,30) rotate(-7 80 50)" opacity=".55">')
    k = '#0B2F4A'
    g.p('M6,58 C34,76 76,86 128,82 C156,80 174,70 188,46 C168,52 154,50 140,52 L96,48 L92,55 L50,52 C32,54 18,52 6,58 Z', k)
    for x0, y0, x1, y1 in ((60, 52, 48, 6), (112, 50, 122, 12), (146, 51, 160, 28)):
        g.p(f'M{x0},{y0} L{x1},{y1}', stroke=k, sw=2.6)
    for d in ('M49,14 C66,20 78,16 86,24', 'M48,6 C70,26 88,40 96,48', 'M122,12 C114,28 104,40 96,48', 'M160,28 C172,36 180,42 188,46'):
        g.p(d, stroke=k, sw=1)
    for i in range(5):
        g.c(70 + i * 15, 67 + (i % 2), 2, '#1D6074', .9)
    g.p('M8,58 C34,51 64,52 92,55 L96,48 L140,52 C154,50 170,52 186,47', stroke='#6FCBD0', sw=1, op=.45)
    g.isi.append('</g>')
    g.simpan('l-jauh')


def cabang(g, x, y, sudut, panjang, tebal, dalam, a, warna, ujung):
    x1, y1 = x + math.sin(sudut) * panjang, y - math.cos(sudut) * panjang
    cx, cy = x + math.sin(sudut * .4) * panjang * .55, y - math.cos(sudut * .4) * panjang * .55
    g.p(f'M{n(x)},{n(y)} C{n(cx)},{n(cy)} {n(cx)},{n(cy)} {n(x1)},{n(y1)}', stroke=warna, sw=tebal)
    if dalam:
        for s in (-1, 1):
            cabang(g, x1, y1, sudut + s * a.uniform(.28, .7), panjang * a.uniform(.62, .82), tebal * .72, dalam - 1, a, warna, ujung)
    else:
        g.c(x1, y1, tebal * .75, ujung)
        g.halo(x1, y1, tebal * 2.6, ujung, .35)


def karang():
    for nama, seed, cermin in (('l-karang-ki', 11, False), ('l-karang-ka', 27, True)):
        g = Gambar(170, 130)
        a = random.Random(seed)
        # kipas belakang (teal gelap), lalu karang hangat kecil, lalu batu
        for x, s in ((40, -.35), (70, .25)):
            cabang(g, x, 118, s, 30, 6, 3, a, '#155A6E', '#3AAFAE')
        cabang(g, 30 if not cermin else 52, 120, -.1 if not cermin else .2, 22, 6.5, 2, a, '#B55F63', '#FFB39A')
        for x, y, rx, ry in ((18, 124, 34, 20), (70, 130, 40, 16), (118, 132, 34, 12)):
            g.c(x, y, rx, g.rg([(0, '#1C5066'), (.7, '#0C2C43'), (1, '#071B2D')], .62, .22, .8), ry=ry)
        for _ in range(40):
            g.c(a.uniform(4, 130), a.uniform(112, 128), a.uniform(.6, 1.5), '#8FE6DA', a.uniform(.15, .5))
        if cermin:
            g.isi = ['<g transform="translate(170,0) scale(-1,1)">'] + g.isi + ['</g>']
        g.simpan(nama)


def kelp():
    for nama, seed, h, warna, terang in (('l-kelp-1', 2, 330, '#155F63', '#48B9A4'), ('l-kelp-2', 8, 250, '#104A5A', '#369C98'),
                                         ('l-kelp-3', 15, 190, '#0E3E52', '#2F8890')):
        g = Gambar(54, h)
        a = random.Random(seed)
        t = [(27 + math.sin(i / 46 * (1 + seed % 3 * .12) * 3 + seed) * 7 * (1 - i / h * .3), h - i) for i in range(0, h - 14, 6)]
        for i in range(3, len(t) - 2, 4):
            x, y = t[i]
            s = 1 if (i // 4) % 2 else -1
            L = a.uniform(15, 24) * (1 - i / len(t) * .35)
            daun = (f'M{n(x)},{n(y)} C{n(x + s * L * .2)},{n(y - L * .75)} {n(x + s * L * .85)},{n(y - L * .75)} {n(x + s * L * .9)},{n(y - L * 1.35)} '
                    f'C{n(x + s * L * 1.05)},{n(y - L * .55)} {n(x + s * L * .55)},{n(y - L * .05)} {n(x)},{n(y)} Z')
            g.p(daun, g.lg([(0, warna, .95), (1, terang, .75)], x, y, x + s * L, y - L, True))
            g.p(f'M{n(x)},{n(y)} C{n(x + s * L * .4)},{n(y - L * .4)} {n(x + s * L * .7)},{n(y - L * .65)} {n(x + s * L * .85)},{n(y - L * 1.15)}',
                stroke='#9BE8D5', sw=.7, op=.35)
        d, _, _ = pita(t, 5.5, 1.5)
        g.p(d, warna)
        g.simpan(nama)


def batu():
    """tonjolan basal di kanan atas, tempat gurita duduk; bawahnya tertutup panel"""
    g = Gambar(260, 66)
    atas = [(0, 62), (14, 50), (40, 45), (62, 34), (96, 31), (122, 36), (150, 30), (184, 33), (206, 24), (232, 22), (260, 12)]
    g.p(pts(atas + [(260, 66), (12, 66)]), g.lg([(0, '#1B4A61'), (.35, '#0F3049'), (1, '#081E33')], 0, 10, 0, 66, True))
    for poli in ([(40, 45), (62, 34), (74, 52), (52, 66), (30, 60)], [(150, 30), (184, 33), (170, 55), (140, 58)], [(232, 22), (260, 12), (260, 46), (226, 40)]):
        g.p(pts(poli), '#2A6A80', op=.22)
    g.p(pts(atas, False), stroke='#86E8DD', sw=1.3, op=.55)
    a = random.Random(5)
    for _ in range(70):
        x = a.uniform(16, 256)
        g.c(x, a.uniform(42, 64), a.uniform(.5, 1.3), a.choice(['#3E8796', '#051522']), .7)
    g.simpan('l-batu')


# ---------- ubur-ubur lentera (kanvas 80x108, semua lapisan selaras) ----------
def ubur():
    W, H = 80, 108
    g = Gambar(130, 130)
    g.halo(65, 65, 64, PENDAR, .42)
    g.simpan('l-ubur-halo')

    lonceng = 'M9,42 C9,17 23,6 40,6 C57,6 71,17 71,42 C71,46 68,48 65,46 C62,50 56,50 52,47 C49,51 43,51 40,48 C37,51 31,51 28,47 C24,50 18,50 15,46 C12,48 9,46 9,42 Z'
    g = Gambar(W, H)
    g.p(lonceng, g.rg([(0, '#2FC4C0', .10), (.55, '#59E3D0', .22), (.85, '#8FF0E4', .5), (1, '#D9FFFA', .72)], 40, 34, 34, True))
    g.p(lonceng, g.lg([(0, '#FFFFFF', .28), (.45, '#FFFFFF', 0), (1, '#1B6F86', .3)], 68, 4, 20, 50, True))
    for x, c1 in ((14, 18), (27, 29), (40, 40), (53, 51), (66, 62)):       # saluran radial
        g.p(f'M40,10 C{c1},14 {x},28 {x},45', stroke='#CFFFF8', sw=.8, op=.3)
    g.p('M11,40 C12,20 24,7.5 40,7.5 C56,7.5 68,20 69,40', stroke='#E9FFFC', sw=1.1, op=.75)
    g.p('M47,11 C57,14 64,22 65,32', stroke='#FFFFFF', sw=3, op=.75)
    g.c(66, 38, 1.3, '#FFFFFF', .8)
    g.p('M9,42 C9,46 12,48 15,46 C18,50 24,50 28,47 C31,51 37,51 40,48 C43,51 49,51 52,47 C56,50 62,50 65,46 C68,48 71,46 71,42', stroke='#B8FFF4', sw=1.4, op=.9)
    for x in (15, 28, 40, 52, 65):
        g.c(x, 47, 1.5, '#E8FFFB')
        g.halo(x, 47, 5, PENDAR, .6)
    g.simpan('l-ubur-lonceng')

    # lentera di dalam lonceng: inti hangat
    g = Gambar(W, H)
    g.halo(40, 30, 21, '#FFC39A', .85, ry=18)
    g.p('M31,33 C31,23 35,19 40,19 C45,19 49,23 49,33 C46,37 43,34 40,37 C37,34 34,37 31,33 Z',
        g.rg([(0, '#FFF6E2'), (.45, '#FFC091', .95), (1, '#FF8A6B', .5)], 41, 27, 12, True))
    for dx, dy, r in ((-9, 2, 3.4), (9, 2, 3.4), (0, -12, 2.4)):
        g.c(40 + dx, 29 + dy, r, '#FF9C7C', .4)
    g.c(42, 25, 2, '#FFFFFF', .9)
    g.simpan('l-ubur-lentera')

    # lengan mulut: dua pita berombak
    g = Gambar(W, H)
    for x, s, pj in ((35, -1, 40), (45, 1, 46), (40, .3, 34)):
        t = [(x + math.sin(i / 7 + x) * 3.6 * (i / pj) + s * i * .06, 44 + i) for i in range(0, pj, 2)]
        d, a, _ = pita(t, 7, .5)
        g.p(d, g.lg([(0, '#A9F5EA', .7), (1, '#FF9F86', .25)], 0, 44, 0, 44 + pj, True))
        g.p(pts(a, False), stroke='#E9FFFB', sw=.7, op=.55)
    g.simpan('l-ubur-lengan')

    # tentakel halus, dua kelompok dengan fase berbeda
    for nama, daftar in (('l-ubur-tentakel-a', ((13, -1, 56, 0), (28, -.4, 62, 2.2), (65, 1, 52, 4))),
                         ('l-ubur-tentakel-b', ((19, -.7, 46, 1.2), (52, .5, 60, 3.1), (59, .8, 40, 5)))):
        g = Gambar(W, H)
        for x, s, pj, f in daftar:
            t = [(x + math.sin(i / 8.5 + f) * 3.2 * min(1, i / 18) + s * i * .11, 46 + i) for i in range(0, pj + 1, 2)]
            d, _, _ = pita(t, 1.7, .4)
            g.p(d, g.lg([(0, '#D2FFF8', .95), (1, '#59E3D0', .12)], 0, 46, 0, 46 + pj, True))
            for k in range(6, len(t) - 2, 9):
                g.c(*t[k], 1.1, '#CFFFF6', .85)
            g.c(*t[-1], 1.4, '#9FF5E8', .8)
        g.simpan(nama)


# ---------- gurita kecil (kanvas 120x84) ----------
GW, GH = 120, 84
KULIT = ('#FFC7AC', '#F4866F', '#B14D60')


def lengan(g, ruas, w0=13, depan=True):
    t = lengkung(ruas, 14)
    d, a, b = pita(t, w0, 1.4, .9)
    x0, y0 = t[0]
    x1, y1 = t[-1]
    g.p(d, g.lg([(0, KULIT[1] if depan else '#C9646A', .82), (1, KULIT[2] if depan else '#8E4058', .9)], x0, y0 - 8, x1, y1 + 8, True))
    g.p(pts(a, False), stroke=KULIT[0], sw=.9, op=.8 if depan else .35)
    g.p(pts(b, False), stroke='#8FF5E6', sw=.8, op=.5 if depan else .25)
    if depan:
        for k in range(5, len(t) - 6, 5):           # pengisap di sisi bawah
            (bx, by), (cx, cy) = b[k], t[k]
            px, py = bx * .72 + cx * .28, by * .72 + cy * .28
            r = max(.7, 2.1 * (1 - k / len(t)))
            g.c(px, py, r, '#FFDCC8', .85)
            g.c(px, py, r * .42, '#B9586A', .8)


def gurita():
    # lengan belakang (diam)
    g = Gambar(GW, GH)
    lengan(g, [((48, 52), (30, 54), (22, 68), (12, 64)), ((12, 64), (5, 61), (8, 52), (15, 55))], 10, False)
    lengan(g, [((70, 52), (88, 50), (96, 66), (108, 62)), ((108, 62), (115, 59), (112, 50), (106, 53))], 10, False)
    g.simpan('l-gurita-belakang')
    # dua lengan depan terpisah supaya bisa berayun
    g = Gambar(GW, GH)
    lengan(g, [((52, 54), (44, 70), (28, 76), (20, 72)), ((20, 72), (13, 68), (18, 60), (24, 65))])
    g.simpan('l-gurita-lengan-ki')
    g = Gambar(GW, GH)
    lengan(g, [((68, 54), (76, 70), (90, 77), (99, 73)), ((99, 73), (106, 69), (101, 62), (95, 66))])
    g.simpan('l-gurita-lengan-ka')

    # badan: mantel bulat miring ke kanan + pangkal lengan
    g = Gambar(GW, GH)
    lengan(g, [((55, 55), (52, 66), (52, 74), (43, 77)), ((43, 77), (38, 78), (37, 73), (41, 72))], 12)
    lengan(g, [((65, 55), (68, 66), (66, 73), (76, 77)), ((76, 77), (81, 78), (83, 73), (79, 72))], 12)
    mantel = 'M42,54 C35,47 36,38 41,33 C39,17 50,5 66,6 C83,7 92,20 87,33 C84,40 81,41 81,45 C82,54 76,60 69,59 C64,62 56,62 52,59 C48,60 44,58 42,54 Z'
    g.halo(62, 34, 42, PENDAR, .22, ry=38)
    # kaca tiup: tengah tembus, tepi pekat, pendar di dalam
    g.p(mantel, g.rg([(0, '#FFD9C4', .62), (.4, '#F79A84', .7), (.78, '#DE6C72', .88), (1, '#C25470', .96)], 66, 27, 40, True))
    k = g.klip(mantel)
    g.isi.append(f'<g clip-path="url(#{k})">')
    g.halo(61, 25, 15, '#FFF0D0', .55, ry=13)
    g.p(mantel, stroke=g.lg([(0, '#FFFFFF', .95), (.4, '#C9FFF6', .5), (.62, '#59E3D0', .08), (1, '#59E3D0', .95)], 90, 4, 36, 62, True), sw=4.6)
    g.p('M55,8 C50,18 50,28 55,36 M66,6.5 C68,16 68,26 66,33 M78,10 C80,18 80,26 76,35', stroke='#FFE9DC', sw=.8, op=.34)
    g.isi.append('</g>')
    g.p(mantel, stroke='#FFC9B6', sw=.6, op=.7)
    g.p('M70,9.5 C79,12 85,20 84,29', stroke='#FFFFFF', sw=2.6, op=.85)
    g.c(83.4, 33.4, 1.4, '#FFFFFF', .8)
    g.c(46, 46, 2.4, '#FFFFFF', .28, ry=1.4)
    g.simpan('l-gurita-badan')

    MATA = ((53, 44.5, 3.9), (69.5, 43.5, 4.3))

    def mata(g, dx=0, dy=0):
        for x, y, r in MATA:
            g.c(x, y, r + 1, '#FFD9C8', .6)
            g.c(x, y, r, '#0C1C33')
            g.c(x + dx + 1.2, y + dy - .7, r * .3, '#FFFFFF')
            g.c(x + dx - 1.3, y + dy + 1.6, r * .16, '#9FF5E8', .95)
            # kelopak atas setengah turun: tenang, bukan melotot
            g.p(f'M{n(x - r - 1.2)},{n(y - .4)} C{n(x - r - .6)},{n(y - r - 2.4)} {n(x + r + .6)},{n(y - r - 2.4)} {n(x + r + 1.2)},{n(y - .4)} '
                f'C{n(x + r * .4)},{n(y - r * .66)} {n(x - r * .4)},{n(y - r * .66)} {n(x - r - 1.2)},{n(y - .4)} Z', '#E9837A')
            g.p(f'M{n(x - r - .6)},{n(y - .7)} C{n(x - r * .4)},{n(y - r * .72)} {n(x + r * .4)},{n(y - r * .72)} {n(x + r + .6)},{n(y - .7)}', stroke='#7A2F4C', sw=.9, op=.8)
    g = Gambar(GW, GH)
    mata(g)
    g.simpan('l-gurita-mata')
    g = Gambar(GW, GH)                                   # melirik ke kiri bawah (suasana masalah)
    mata(g, -2.4, 2.2)
    for (x, y, r), s in zip(MATA, (1, -1)):                  # alis miring
        g.p(f'M{n(x - r)},{n(y - r - 2.4 + s * 1.5)} L{n(x + r)},{n(y - r - 2.4 - s * 1.5)}', stroke='#8E3552', sw=1.4)
    g.simpan('l-gurita-cemas')
    for nama, kelopak in (('l-gurita-kedip', True), ('l-gurita-tidur', True), ('l-gurita-senang', False)):
        g = Gambar(GW, GH)
        for x, y, r in MATA:
            g.c(x, y, r + 1.4, '#EE8A7C')
            if kelopak:
                g.p(f'M{n(x - r)},{n(y)} C{n(x - r * .4)},{n(y + r * .6)} {n(x + r * .4)},{n(y + r * .6)} {n(x + r)},{n(y)}', stroke='#5A2440', sw=1.6)
            else:
                g.p(f'M{n(x - r)},{n(y + 1.5)} C{n(x - r * .4)},{n(y - r * .8)} {n(x + r * .4)},{n(y - r * .8)} {n(x + r)},{n(y + 1.5)}', stroke='#5A2440', sw=1.8)
        g.simpan(nama)


# ---------- ikan ----------
def ikan():
    for nama, op, punggung, perut in (('l-ikan', 1, '#2A8E9C', '#D8FBF4'), ('l-ikan-jauh', .6, '#1E6E85', '#8CCFD2')):
        g = Gambar(34, 18)
        g.isi.append(f'<g opacity="{n(op)}">')
        g.p('M24,9 C28,7 30,4 33,2.5 C31.5,6 31.5,12 33,15.5 C30,14 28,11 24,9 Z', g.lg([(0, '#59E3D0', .85), (1, '#59E3D0', .35)], 24, 0, 33, 0, True))
        badan = 'M1,9.4 C5,3.6 12,2.4 18,4.6 C22,6 24,7.8 26,9 C23,11 20,13 15,14 C9,15 4,13 1,9.4 Z'
        g.p(badan, g.lg([(0, punggung), (.48, '#4FB8BE'), (1, perut)], 0, 3, 0, 15, True))
        g.p('M5,9.6 C11,8.6 18,8.8 24,9.2', stroke='#B9FFF2', sw=1.2, op=.95)
        g.p('M11,4 C13,1.6 17,1.8 19,4.8', stroke='#3FA9B0', sw=1.1, op=.8)
        g.p('M11,10.5 C13,11 15,12.6 15.4,15.4 C13,14.6 11.6,13 11,10.5 Z', '#8FE9DD', op=.6)
        g.p('M9,6 C10,8.4 10,10.6 8.6,12.6', stroke='#146070', sw=.8, op=.6)
        g.c(5.6, 8.2, 1.7, '#F2FFFC')
        g.c(5.3, 8.3, 1.05, '#06182A')
        g.isi.append('</g>')
        g.simpan(nama)


# ---------- butiran kecil ----------
def serba():
    for nama, seed in (('l-plankton-a', 6), ('l-plankton-b', 14)):
        g = Gambar(300, 200)
        a = random.Random(seed)
        for _ in range(38):
            x, y, r = a.uniform(6, 294), a.uniform(6, 194), a.choice([.6, .6, .8, 1, 1.5])
            if r > 1:
                g.halo(x, y, 5, PENDAR, .5)
            g.c(x, y, r, a.choice(['#BFF6EE', '#7FD9D4', '#E9FFFC']), a.uniform(.3, .8))
        g.simpan(nama)
    g = Gambar(12, 12)
    g.c(6, 6, 5, g.rg([(0, '#E6F4F1', .04), (.75, '#BFF6EE', .18), (1, '#E6F4F1', .7)]))
    g.p('M6.5,2.6 C8.2,3 9.2,4.2 9.4,5.6', stroke='#FFFFFF', sw=1.1, op=.95)
    g.c(4, 8.2, .8, '#FFFFFF', .7)
    g.simpan('l-gelembung')
    g = Gambar(16, 16)
    g.p('M4,3 L11,3 C10,4 8,6.5 6,9 L5,12 C6,11.6 9,11 11,10', stroke='#E6F4F1', sw=1.3, op=.8)
    g.simpan('l-zzz')
    g = Gambar(32, 32)
    g.p('M0,0 L32,0 L32,32 L0,32 Z', '#030D19')
    g.simpan('l-redup', rentang=True)


# =====================================================================
#  KOMPONEN
# =====================================================================
def tulis(nama, w, h, *bagian, slice_=None, regang=False):
    d, i = umum.susun(*bagian)
    umum.simpan('b-' + nama, w, h, i, d, slice_=slice_, regang=regang)


def E(cx, cy, rx, ry=None):
    return umum.elips(cx, cy, rx, ry)


IKON = {   # kisi 22x22, garis saja
    'beranda': ['M3,10.5 L11,3.5 L19,10.5', 'M5.5,9.5 L5.5,18.5 L16.5,18.5 L16.5,9.5', 'M9.5,18.5 L9.5,13.5 L12.5,13.5 L12.5,18.5'],
    'antrian': [umum.kotak(3.5, 4, 15, 4, 1.6), umum.kotak(3.5, 10, 15, 4, 1.6), 'M5,17.5 L17,17.5'],
    'pola': ['M8,3.5 L3,6.5 L4.8,10.5 L6.5,9.8 L6.5,18.5 L15.5,18.5 L15.5,9.8 L17.2,10.5 L19,6.5 L14,3.5 C13,6 9,6 8,3.5 Z'],
    'mockup': [umum.kotak(3, 4, 16, 14, 2.5), 'M3.5,16 L9,10.5 L13,14.5 L15.5,12 L18.5,15', E(14.5, 8.2, 1.5)],
    'po': ['M17.5,9 C16.5,5.5 13,3.5 9.5,4.3 C7,4.9 5.3,6.5 4.5,8.8', 'M4,4.5 L4.5,9 L9,8.6', 'M4.5,13 C5.5,16.5 9,18.5 12.5,17.7 C15,17.1 16.7,15.5 17.5,13.2', 'M18,17.5 L17.5,13 L13,13.4'],
    'vector': ['M5,16 C5,9 10,5 17,5', E(5, 17, 2), E(17.5, 5, 2), E(8, 7.6, 1.2), 'M9.2,7 L13,5.4'],
    'upscale': [umum.kotak(3.5, 10.5, 8, 8, 1.6), 'M11,3.5 L18.5,3.5 L18.5,11', 'M18,4 L12,10'],
    'konversi': ['M4,8 L17,8', 'M13.5,4.5 L17,8 L13.5,11.5', 'M18,14.5 L5,14.5', 'M8.5,11 L5,14.5 L8.5,18'],
    'toko': ['M3.5,9 L5,4 L17,4 L18.5,9 C18.5,12 13.5,12 13.5,9 C13.5,12 8.5,12 8.5,9 C8.5,12 3.5,12 3.5,9 Z', 'M5,12.5 L5,18.5 L17,18.5 L17,12.5'],
    'tampilan': ['M2.5,11 C6,4 16,4 19.5,11 C16,18 6,18 2.5,11 Z', E(11, 11, 3)],
    'lapor': ['M4,4.5 L18,4.5 L18,14.5 L11,14.5 L6.5,18.5 L6.5,14.5 L4,14.5 Z', 'M11,7 L11,10.2', 'M11,12 L11,12.2'],
    'tentang': [E(11, 11, 8), 'M11,10 L11,15.5', 'M11,6.8 L11,7'],
}


def ikon():
    for nama, ds in IKON.items():
        for rupa, warna, isi in (('terang', '#BFE3E0', PENDAR), ('gelap', TINTA, '#2F9C93')):
            tulis(f'ikon-{nama}-{rupa}', 22, 22, umum.isi_(ds[0], isi, .16),
                  *[umum.garis(d, warna, 1.7) for d in ds])


def menu():
    # badan: dinding basal dengan garis kedalaman; 9-irisan 16 18 16 8
    g = Gambar(230, 400)
    g.p('M0,0 L230,0 L230,400 L0,400 Z', g.lg([(0, '#06131F'), (.62, '#0A1D2F'), (1, '#12293F')], 0, 0, 1, 0))
    a = random.Random(31)
    for i in range(9):
        y = 30 + i * 43 + a.uniform(-7, 7)
        d = f'M8,{n(y)} C60,{n(y - 7)} 92,{n(y + 8)} 140,{n(y + 1)} C176,{n(y - 5)} 196,{n(y + 3)} 213,{n(y - 2)}'
        g.p(d, stroke='#4C93A4', sw=.8, op=.13)
        g.p(d.replace(f'M8,{n(y)}', f'M8,{n(y + 1.6)}'), stroke='#000000', sw=.8, op=.16)
    g.p('M213,0 L230,0 L230,400 L213,400 Z', g.lg([(0, '#1C4A60', 0), (1, '#2D7282', .5)], 213, 0, 230, 0, True))
    g.p('M229,0 L229,400', stroke='#7FE0D6', sw=1.6, op=.45)
    g.simpan('menu-alas', slice_='16 18 16 8')

    # kapsul kaca laut (penanda menu aktif) dan alas sentuh/tekan
    for awal, w in (('menu', 206), ('menu-ciut', 56)):
        k = umum.kotak(6, 6, w - 12, 36, 18)
        tulis(f'{awal}-penanda', w, 48,
              umum.pendar('o', w / 2, 24, w / 2, 24, PENDAR, .55),
              umum.kaca_laut('k', k, (6, 6, w - 12, 36), 'pucat', butir=0))
        tulis(f'{awal}-sentuh', w, 48, umum.isi_(k, '#59E3D0', .13), umum.garis(k, '#7FEBDA', 1, .45))
        tulis(f'{awal}-tekan', w, 48, umum.isi_(k, '#020B14', .5), umum.garis(k, '#7FEBDA', 1, .3))
        tulis(f'{awal}-fokus', w, 48, umum.cincin_fokus('f', umum.kotak(4, 4, w - 8, 40, 20)))
    # titik lentera yang meluncur
    g = Gambar(20, 20)
    g.halo(10, 10, 10, PENDAR, .95)
    g.c(10, 10, 4, g.rg([(0, '#FFF6E2'), (.6, '#FFC091'), (1, '#FF8A6B')], 11, 9, 4.5, True))
    g.c(11.3, 8.7, 1.2, '#FFFFFF')
    g.simpan('menu-lentera')
    g = Gambar(96, 4)
    g.p('M0,2 L96,2', stroke=g.lg([(0, '#4C93A4', .55), (1, '#4C93A4', 0)], 0, 0, 96, 0, True), sw=1)
    g.simpan('menu-alur', rentang=True)
    g = Gambar(230, 8)
    g.p('M10,3 C50,0 80,6 120,3 C160,0 190,6 220,3', stroke='#4C93A4', sw=1, op=.45)
    g.simpan('menu-garis', rentang=True)
    tulis('menu-titik', 16, 16, umum.mutiara('m', 8, 8, 6))
    for nama, nada, warna, op in (('diam', 'basal', '#BFE3E0', 1), ('sentuh', 'air', '#E9FFFC', 1), ('tekan', 'basal', PENDAR, 1)):
        k = umum.kotak(3, 3, 28, 30, 11)
        tulis(f'menu-ciutbtn-{nama}', 34, 36, umum.kaca_laut('k', k, (3, 3, 28, 30), nada, butir=0, kilap=.35),
              umum.garis('M17,12 L11.5,18 L17,24', warna, 2.2, op), umum.garis('M23,12 L17.5,18 L23,24', warna, 2.2, op))
    tulis('menu-ciutbtn-fokus', 34, 36, umum.cincin_fokus('f', umum.kotak(3, 3, 28, 30, 11)))
    k = umum.kotak(1, 1, 192, 32, 12)
    tulis('menu-pilih', 194, 34, umum.kaca_laut('k', k, (1, 1, 192, 32), 'pucat', butir=0),
          umum.garis('M172,14 L177,20 L182,14', TINTA, 2))


def panel():
    for nama, nada in (('panel', 'pucat'), ('panel-layar', 'pucat')):
        k = umum.kotak(10, 8, 76, 76, 16)
        bagian = [umum.bayangan('s', k, dx=-1.5, dy=4, kabur=4.2, opasitas=.55),
                  umum.kaca_laut('k', k, (10, 8, 76, 76), nada, butir=0, tebal=.8, tepi=.5)]
        if nama == 'panel-layar':                         # isi pratinjau: netral terang, warna motif tidak menipu
            bagian.append(umum.isi_(umum.kotak(14, 12, 68, 68, 12), '#F6F8F8', .88))
        bagian.append(umum.garis('M30,9.6 C46,9.2 58,9.2 70,9.6', '#FFFFFF', 1.6, .95))
        tulis(nama, 96, 96, *bagian, slice_='32 32 32 32')


def pemisah():
    g = Gambar(48, 14)
    g.p('M0,7 C8,4.5 16,4.5 24,7 C32,9.5 40,9.5 48,7', stroke='#6FA8AE', sw=1.1, op=.62, cap='butt')
    g.p('M0,8.6 C8,6.1 16,6.1 24,8.6 C32,11.1 40,11.1 48,8.6', stroke='#FFFFFF', sw=1, op=.9, cap='butt')
    g.simpan('pemisah')


def jalur_lencana():
    k = umum.kotak(1, 1, 62, 29, 9)
    tulis('jalur', 64, 31, umum.kaca_laut('k', k, (1, 1, 62, 29), 'basal', butir=0, kilap=.3),
          umum.garis('M14,28.4 L50,28.4', PENDAR, 1.2, .55), slice_='10 12 10 12')
    k = umum.kotak(1, 1, 46, 25, 12.5)
    tulis('lencana', 48, 27, umum.kaca_laut('k', k, (1, 1, 46, 25), 'air', butir=0, kilap=.55), slice_='12 14 12 14')


def pesan():
    for nama, garis_, warna in (('pesan', '#7FB4B8', None), ('pesan-masalah', '#E0684A', KARANG)):
        k = umum.kotak(5, 4, 54, 50, 12)
        bagian = [umum.bayangan('s', k, dx=-1, dy=2.6, kabur=2.4, opasitas=.3),
                  umum.kaca_laut('k', k, (5, 4, 54, 50), 'pucat', butir=0, tebal=.6),
                  umum.garis(k, garis_, 1 if warna is None else 1.8, .9)]
        tulis(nama, 64, 60, *bagian, slice_='20 20 20 20')
    # botol pesan kecil
    g = Gambar(34, 40)
    g.halo(17, 24, 17, PENDAR, .2, ry=19)
    g.isi.append('<g transform="rotate(24 17 22)">')
    badan = 'M13.5,10 C13.5,14 9,15 9,20 L9,33 C9,36 11,37.5 17,37.5 C23,37.5 25,36 25,33 L25,20 C25,15 20.5,14 20.5,10 Z'
    g.p(badan, g.lg([(0, '#DDFCF6', .85), (.55, '#86D8CD', .6), (1, '#3C9A98', .8)], 25, 12, 9, 36, True), stroke='#2C7780', sw=1.1)
    g.p(umum.kotak(12, 19, 10, 14, 2), '#FFF3DC')
    g.p('M14,23 L20,23 M14,26 L20,26 M14,29 L18,29', stroke='#B4533F', sw=.9)
    g.p(umum.kotak(13, 5, 8, 6, 1.6), '#B98A58', stroke='#7A5630', sw=.8)
    g.p('M22,18 L22.6,32', stroke='#FFFFFF', sw=1.8, op=.85)
    g.isi.append('</g>')
    g.simpan('pesan-botol')
    g = Gambar(34, 40)                                    # panji sinyal
    g.p('M9,4 L9,37', stroke=TINTA, sw=2.2)
    g.p('M10,6 C17,3 21,10 29,8 L26,14.5 L29,21 C21,23 17,16 10,19 Z', g.lg([(0, '#FFB49C'), (1, '#F0694A')], 1, 0, 0, 1), stroke='#A8432C', sw=.9)
    g.c(9, 4, 2, '#B39256')
    g.p('M13,10 L22,13', stroke='#FFFFFF', sw=1.6, op=.6)
    g.simpan('pesan-panji')


def kotak_gambar():
    k = umum.kotak(2, 2, 92, 92, 18)
    dalam = umum.kotak(7, 7, 82, 82, 13)
    for nama, atas, bawah, tepi, pendar_ in (('diam', '#14627A', '#0A2D47', '#7FB4B8', .2), ('sentuh', '#1A7A8C', '#0D3957', PENDAR, .42),
                                             ('tekan', '#0B3D57', '#072036', PENDAR, .2)):
        tulis(f'kotak-{nama}', 96, 96,
              umum.kaca_laut('k', k, (2, 2, 92, 92), 'pucat', butir=0, tebal=.7),
              (umum.lg('a', [(0, atas), (1, bawah)], .7, 0, .3, 1), f'<path d="{dalam}" fill="url(#a)"/>'),
              umum.garis(umum.kotak(9, 9, 78, 78, 11), tepi, 1.4, pendar_ + .15),
              umum.garis(umum.kotak(8, 8, 80, 80, 12), '#03121F', 1.4, .45),
              slice_='24 24 24 24')
    tulis('kotak-fokus', 96, 96, umum.cincin_fokus('f', umum.kotak(3, 3, 90, 90, 18)), slice_='24 24 24 24')
    tulis('kotak-foto', 32, 32, umum.isi_(umum.kotak(0, 0, 32, 32, 9), '#F3F7F7'), slice_='10 10 10 10')
    # ikon: jendela bundar kecil dengan tanda tambah berpendar
    g = Gambar(48, 48)
    g.halo(24, 24, 24, PENDAR, .42)
    g.tambah(umum.kaca_tiup('b', E(24, 24, 15), (9, 9, 30, 30), PENDAR, .24))
    g.p('M24,17 L24,31 M17,24 L31,24', stroke='#E9FFFC', sw=3)
    g.simpan('kotak-ikon')
    g = Gambar(96, 48)                                    # riak saat file diseret
    for rx, op in ((44, .35), (31, .55), (18, .8)):
        g.c(48, 24, rx, 'none', ry=rx * .42, stroke='#9FF5E8', sw=1.6)
        g.isi[-1] = g.isi[-1].replace('fill="none"', f'fill="none" opacity="{n(op)}"')
    g.simpan('kotak-riak', rentang=True)
    g = Gambar(46, 40)                                    # karang halus di sudut kiri bawah
    a = random.Random(3)
    for x, s, pj in ((11, -.45, 11), (15, .3, 9), (24, .65, 6)):
        cabang(g, x, 36, s, pj, 3.6, 1, a, '#C9606A', '#FFB39A')
    for x, y, rx in ((10, 36, 9), (22, 37, 8), (33, 38, 5)):
        g.c(x, y, rx, g.rg([(0, '#3E8C93'), (1, '#12455C')], x + rx * .4, y - 4, rx * 1.3, True), ry=rx * .45)
    g.simpan('kotak-karang')
    g = Gambar(74, 56)                                    # lengan gurita yang menjulur dari kanan bawah
    lengan(g, [((74, 46), (56, 50), (44, 44), (34, 30)), ((34, 30), (27, 19), (14, 14), (10, 22)), ((10, 22), (7, 28), (15, 31), (18, 26))], 15)
    g.simpan('kotak-lengan')


def progres():
    k = umum.kotak(1, 1, 62, 26, 13)
    tulis('progres-tabung', 64, 28,
          umum.kaca_laut('k', k, (1, 1, 62, 26), 'pucat', butir=0, tebal=.6),
          umum.isi_(umum.kotak(4, 4, 56, 20, 10), '#0B2A40'),
          umum.garis(umum.kotak(4.5, 4.5, 55, 19, 9.5), '#04172B', 1.4, .7), slice_='13 16 13 16')
    g = Gambar(40, 18)
    g.p(umum.kotak(0, 0, 40, 18, 9), g.lg([(0, '#2FA7AE'), (.45, '#16748C'), (1, '#0F4C6B')]))
    g.p('M9,3.4 L31,3.4', stroke='#BFFFF4', sw=1.6, op=.75)
    g.simpan('progres-air', slice_='9 10 9 10')
    g = Gambar(10, 18)                                    # permukaan air (ujung kanan)
    g.p('M2,0 C9,3 9,6 6,9 C3,12 4,15 2,18', stroke='#BFFFF4', sw=1.8, op=.95)
    g.simpan('progres-muka')
    for nama, kuat in (('progres-titik', .9), ('progres-titik-mati', 0)):
        g = Gambar(14, 14)
        if kuat:
            g.halo(7, 7, 7, PENDAR, kuat)
            g.c(7, 7, 2.6, '#E9FFFC')
        else:
            g.c(7, 7, 2, '#4C93A4', .55)
        g.simpan(nama)
    g = Gambar(44, 48)                                    # ubur-ubur sisir: menyala sekali saat selesai
    g.halo(22, 22, 22, PENDAR, .75)
    bentuk = E(22, 21, 11, 15)
    g.p(bentuk, '#0F4C6B', op=.75)
    g.tambah(umum.kaca_tiup('b', bentuk, (11, 6, 22, 30), PENDAR, .45))
    for dx, w in ((-6, '#FF9C7C'), (-2, '#FFE39A'), (2, '#9FF5E8'), (6, '#A9C8FF')):
        for j in range(5):
            g.c(22 + dx * (1 - abs(j - 2) * .17), 13 + j * 4.2, 1.1, w)
    g.p('M18,35 C16,40 19,42 16,46 M26,35 C28,40 25,42 28,46', stroke='#BFFFF4', sw=.9, op=.8)
    g.simpan('progres-sisir')


if __name__ == '__main__':
    latar(); jauh_atas(); karang(); kelp(); batu(); ubur(); gurita(); ikan(); serba()
    ikon(); menu(); panel(); pemisah(); jalur_lencana(); pesan(); kotak_gambar(); progres()
    print(len(list(ASET.glob('b-*.svg'))), 'aset b-')

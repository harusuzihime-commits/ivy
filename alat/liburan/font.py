"""IvyLiburan.ttf: huruf papan jadwal bandara (split-flap). Tiap glif = keping persegi membulat selebar tetap,
huruf kapital tebal DILUBANGI di tengahnya, garis lipatan tipis di tengah keping. Jalankan: py -3.12 alat/liburan/font.py"""
import shutil, sys
from pathlib import Path
import cv2
import numpy as np

AKAR = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(AKAR / 'alat'))
from mesin_font import KERANGKA, E, T, petakan, tulis_ttf, urai, jalur, isi

# keping: x 0..W, y -110..790 (y ke bawah, 700 = garis dasar) -> di font -90..810
W, ATAS, BAWAH, MAJU = 640, -110, 790, 700
TEBAL = 100                      # tebal goresan lubang
TINGGI, LEBAR = 500, 350         # kotak garis tengah huruf
TAMBAH = {
    "'": [[(0, 0), (0, 140)]], '"': [[(0, 0), (0, 140)], [(170, 0), (170, 140)]],
    ';': [[(30, 250), (30, 255)], [(30, 680), (0, 800)]], '=': [[(0, 270), (300, 270)], [(0, 450), (300, 450)]],
    '_': [[(0, 700), (380, 700)]], '*': [[(150, 110), (150, 430)], [(12, 190), (288, 350)], [(288, 190), (12, 350)]],
    '#': [[(140, 60), (80, 640)], [(340, 60), (280, 640)], [(30, 250), (410, 250)], [(10, 470), (390, 470)]],
    '°': [E(100, 100, 100, 100, 0, 360)], '×': [[(0, 210), (300, 510)], [(300, 210), (0, 510)]],
}
# huruf yang rapat kalau sekadar dipersempit digambar ulang
KHUSUS = {
    'M': [[(0, 700), (0, 0), (210, 360), (420, 0), (420, 700)]],
    'W': [[(0, 0), (60, 700), (220, 300), (380, 700), (440, 0)]],
}


def persegi(im, x0, y0, x1, y1, r, ox, oy):
    k = [(x1 - r, y0 + r, -90, 0), (x1 - r, y1 - r, 0, 90), (x0 + r, y1 - r, 90, 180), (x0 + r, y0 + r, 180, 270)]
    pts = [p for cx, cy, a, b in k for p in E(cx, cy, r, r, a, b)]
    isi(im, [(x + ox, y + oy) for x, y in pts])


def glif(goresan):
    ox, oy = 40, 160
    im = np.zeros((T + 340, W + 80), np.uint8)
    persegi(im, 0, ATAS, W, BAWAH, 84, ox, oy)
    xs = [p[0] for s in goresan for p in s]
    lebar = max(xs) - min(xs)
    kx = min(TINGGI / T, LEBAR / lebar if lebar else 1)
    kiri = (W - lebar * kx) / 2
    atas = 340 - TINGGI / 2
    lubang = np.zeros_like(im)
    for s in goresan:
        q = [(kiri + (x - min(xs)) * kx + ox, atas + y * TINGGI / T + oy) for x, y in s]
        jalur(lubang, urai(q, 4), TEBAL / 2)
    im[lubang > 127] = 0
    # lipatan: celah tipis mendatar, hanya di keping (lubang tetap utuh)
    im[oy + 332:oy + 347, :] = 0
    return petakan(im, ox, oy)


def main():
    huruf = {' ': ([], 420)}
    for c, g in {**KERANGKA, **TAMBAH, **KHUSUS}.items():
        huruf[c] = (glif(g), MAJU)
    # geser supaya ada jarak kiri antar keping
    huruf = {c: ([[(x + (MAJU - W) // 2, y) for x, y in k] for k in z], w) for c, (z, w) in huruf.items()}
    j = AKAR / 'desain-tema' / 'font' / 'IvyLiburan.ttf'
    tulis_ttf(j, 'IvyLiburan', huruf)
    shutil.copy(j, AKAR / 'assets' / 'tema' / j.name)
    print(j, j.stat().st_size // 1024, 'KB', len(huruf), 'glif')


if __name__ == '__main__':
    main()

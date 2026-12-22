"""Mesin font Ivy: kerangka huruf -> digambar dengan kuas tema -> tepi dipetakan -> file TTF.
Pakai:  py -3.12 alat/mesin_font.py [folder keluar]
Tema baru = satu fungsi kuas baru di KUAS. Tidak perlu pustaka font."""
import math, random, struct, sys
from pathlib import Path
import cv2
import numpy as np

T = 700  # tinggi huruf besar (satuan font, 1000 per em)


def E(cx, cy, rx, ry, a0, a1):
    n = max(6, int(abs(a1 - a0) / 7))
    return [(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + ry * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


O_ = E(240, 350, 240, 350, 0, 360)
P_ = [[(0, 700), (0, 0)], [(0, 0), (220, 0)] + E(220, 195, 200, 195, -90, 90) + [(0, 390)]]
ENAM = [E(210, 480, 210, 220, 0, 360), [(340, 0), (170, 150), (60, 310), (0, 480)]]
# y ke bawah, 0 = puncak huruf, 700 = garis dasar
KERANGKA = {
    'A': [[(0, 700), (225, 0), (450, 700)], [(85, 470), (365, 470)]],
    'B': [[(0, 0), (0, 700)], [(0, 0), (220, 0)] + E(220, 170, 175, 170, -90, 90) + [(0, 340)], [(0, 340), (225, 340)] + E(225, 520, 205, 180, -90, 90) + [(0, 700)]],
    'C': [E(240, 350, 240, 350, -45, -315)],
    'D': [[(0, 0), (0, 700)], [(0, 0), (180, 0)] + E(180, 350, 260, 350, -90, 90) + [(0, 700)]],
    'E': [[(370, 0), (0, 0), (0, 700), (370, 700)], [(0, 345), (310, 345)]],
    'F': [[(370, 0), (0, 0), (0, 700)], [(0, 350), (310, 350)]],
    'G': [E(240, 350, 240, 350, -45, -350) + [(480, 380), (290, 380)]],
    'H': [[(0, 0), (0, 700)], [(430, 0), (430, 700)], [(0, 350), (430, 350)]],
    'I': [[(0, 0), (0, 700)]],
    'J': [[(330, 0), (330, 510)] + E(165, 510, 165, 190, 0, 165)],
    'K': [[(0, 0), (0, 700)], [(410, 0), (0, 410)], [(150, 270), (430, 700)]],
    'L': [[(0, 0), (0, 700), (350, 700)]],
    'M': [[(0, 700), (30, 0), (290, 480), (550, 0), (580, 700)]],
    'N': [[(0, 700), (0, 0), (440, 700), (440, 0)]],
    'O': [O_], 'P': P_, 'Q': [O_, [(300, 500), (480, 730)]],
    'R': P_ + [[(200, 390), (430, 700)]],
    'S': [E(205, 175, 195, 175, -35, -270) + E(205, 525, 205, 175, -90, 150)],
    'T': [[(0, 0), (440, 0)], [(220, 0), (220, 700)]],
    'U': [[(0, 0), (0, 460)] + E(215, 460, 215, 240, 180, 0) + [(430, 0)]],
    'V': [[(0, 0), (225, 700), (450, 0)]],
    'W': [[(0, 0), (150, 700), (320, 180), (490, 700), (640, 0)]],
    'X': [[(0, 0), (430, 700)], [(430, 0), (0, 700)]],
    'Y': [[(0, 0), (220, 370), (440, 0)], [(220, 370), (220, 700)]],
    'Z': [[(0, 0), (420, 0), (0, 700), (420, 700)]],
    '0': [E(215, 350, 215, 350, 0, 360)],
    '1': [[(0, 150), (150, 0), (150, 700)]],
    '2': [E(205, 195, 200, 195, -170, 45) + [(0, 700), (410, 700)]],
    '3': [E(195, 175, 185, 175, -150, 90) + E(195, 525, 205, 175, -90, 150)],
    '4': [[(320, 700), (320, 0), (0, 480), (440, 480)]],
    '5': [[(370, 0), (50, 0), (30, 310)] + E(195, 480, 210, 220, -130, 145)],
    '6': ENAM, '9': [[(420 - x, 700 - y) for x, y in s] for s in ENAM],
    '7': [[(0, 0), (410, 0), (140, 700)]],
    '8': [E(205, 170, 175, 170, 0, 360), E(205, 520, 205, 180, 0, 360)],
    '.': [[(0, 695), (0, 700)]], ',': [[(30, 680), (0, 800)]], ':': [[(0, 250), (0, 255)], [(0, 695), (0, 700)]],
    '-': [[(0, 380), (220, 380)]], '+': [[(0, 380), (320, 380)], [(160, 220), (160, 540)]],
    '!': [[(0, 0), (0, 440)], [(0, 695), (0, 700)]], '?': [E(180, 180, 180, 180, -170, 70) + [(180, 460)], [(180, 695), (180, 700)]],
    '/': [[(280, 0), (0, 700)]], '(': [E(260, 350, 220, 430, -125, -235)], ')': [E(-130, 350, 220, 430, -55, 55)],
    '%': [E(90, 140, 90, 140, 0, 360), E(430, 560, 90, 140, 0, 360), [(430, 0), (90, 700)]],
    '&': [[(450, 700), (110, 230)] + E(200, 140, 120, 140, 145, 400) + [(60, 430)] + E(170, 530, 165, 170, -150, -330) + [(430, 420)]],
}


def urai(s, langkah):
    """Titik berjarak sama sepanjang goresan; sudut asli tetap ada."""
    out = [s[0]]
    for a, b in zip(s, s[1:]):
        n = max(1, round(math.dist(a, b) / langkah))
        out += [(a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n) for i in range(1, n + 1)]
    return out


def isi(im, pts, v=255):
    cv2.fillPoly(im, [np.round(np.array(pts) * 16).astype(np.int32)], v, cv2.LINE_AA, 4)


def bulat(im, x, y, r, v=255):
    cv2.circle(im, (round(x * 16), round(y * 16)), max(1, round(r * 16)), v, -1, cv2.LINE_AA, 4)


def halus(im, r):
    return cv2.GaussianBlur(im, (0, 0), r) if r else im


def oval(im, x, y, rx, ry, v=255, sudut=0):
    cv2.ellipse(im, (round(x * 16), round(y * 16)), (round(rx * 16), round(ry * 16)), sudut, 0, 360, v, -1, cv2.LINE_AA, 4)


def jalur(im, pts, r, v=255):
    for x, y in pts:
        bulat(im, x, y, r, v)


def badan_o(im, huruf, ox, oy, rx, ry=350):
    """Huruf O/Q sebagai ikon: badan pejal, isinya dilubangi pemanggil. Kembali: titik pusat."""
    c, d = ox + 240, oy + 350
    oval(im, c, d, rx, ry)
    if huruf == 'Q':
        jalur(im, urai([(c + 120, d + 180), (c + 270, d + 370)], 6), 52)
    return c, d


def kuas_kucing(im, huruf, goresan, ox, oy, acak):
    """Gembul seperti badan kucing; O = kepala kucing, ujung goresan = telapak berkuku."""
    if huruf in 'OQ':
        c, d = badan_o(im, huruf, ox, oy, 325, 320)
        for t in (-1, 1):
            isi(im, [(c + t * 318, d - 40), (c + t * 300, d - 470), (c + t * 60, d - 290)])
        im = halus(im, 7)
        for t in (-1, 1):
            oval(im, c + t * 125, d - 40, 66, 84, 0)
            oval(im, c + t * 118, d - 30, 26, 58)
            for k in (-1, 1):
                cv2.line(im, (int(c + t * 175), int(d + 118 + k * 18)), (int(c + t * 330), int(d + 110 + k * 52)), 0, 20, cv2.LINE_AA)
        isi(im, [(c - 42, d + 78), (c + 42, d + 78), (c, d + 128)], 0)
        for t in (-1, 1):
            cv2.ellipse(im, (int(c + t * 42), int(d + 140)), (42, 38), 0, 0, 180, 0, 20, cv2.LINE_AA)
        return im
    for s in goresan:
        jalur(im, [(x + ox, y + oy) for x, y in urai(s, 6)], 96)
    im = halus(im, 9)
    if huruf.isalpha():
        for s in goresan:
            for x, y in ujung(s):
                if y > 540:  # sela jari di telapak
                    for t in (-1, 1):
                        cv2.line(im, (int(x + ox + t * 32), int(y + oy + 34)), (int(x + ox + t * 36), int(y + oy + 110)), 0, 20, cv2.LINE_AA)
    return im


def kuas_beruang(im, huruf, goresan, ox, oy, acak):
    """Batang kayu: serat di tengah, lingkar tahun di ujung potongan; O = kepala beruang."""
    if huruf in 'OQ':
        c, d = badan_o(im, huruf, ox, oy + 20, 335, 325)
        for t in (-1, 1):
            bulat(im, c + t * 235, d - 262, 118)
        im = halus(im, 5)
        for t in (-1, 1):
            bulat(im, c + t * 240, d - 268, 52, 0)
            bulat(im, c + t * 125, d - 70, 40, 0)
        oval(im, c, d + 115, 150, 118, 0)
        oval(im, c, d + 62, 62, 42)
        jalur(im, urai([(c, d + 80), (c, d + 145)], 5), 13)
        for t in (-1, 1):
            cv2.ellipse(im, (int(c + t * 40), int(d + 145)), (40, 32), 0, 0, 180, 255, 24, cv2.LINE_AA)
        return im
    for s in goresan:
        pts = urai(s, 60)
        tutup = math.dist(s[0], s[-1]) < 2
        q = [(x + ox + acak.uniform(-7, 7), y + oy + acak.uniform(-7, 7)) for x, y in pts]
        if tutup:
            q[-1] = q[0]
        jalur(im, urai(q, 6), 88)
    im = halus(im, 3)
    for s in goresan:
        if math.dist(s[0], s[-1]) > 200:
            pts = urai(s, 5)
            if huruf.isalpha():  # serat kayu terputus-putus
                for i, (x, y) in enumerate(pts):
                    if 26 < i < len(pts) - 26 and i % 46 < 30:
                        bulat(im, x + ox + 26, y + oy + 10, 9, 0)
            for x, y in ujung(s)[:1]:
                bulat(im, x + ox, y + oy, 100)
                bulat(im, x + ox, y + oy, 68, 0)
                bulat(im, x + ox, y + oy, 46)
                bulat(im, x + ox, y + oy, 17, 0)
    return im


def kuas_gelap(im, huruf, goresan, ox, oy, acak):
    """Cakaran: tebal di tengah, meruncing jadi duri di kedua ujung; O = mata yang mengintip."""
    if huruf in 'OQ':
        c, d = ox + 240, oy + 350
        lk = [(c + 330 * t / 20, d - 235 * math.cos(t / 20 * math.pi / 2) ** .9) for t in range(-20, 21)]
        bw = [(x, 2 * d - y) for x, y in reversed(lk)]
        isi(im, lk + bw)
        isi(im, [(c + (x - c) * .80, d + (y - d) * .72) for x, y in lk + bw], 0)
        isi(im, [(c, d - 205), (c + 62, d), (c, d + 205), (c - 62, d)])
        for t in (-1, 0, 1):  # bulu mata duri
            isi(im, [(c + t * 150 - 34, d - 190 + abs(t) * 40), (c + t * 215, d - 360 + abs(t) * 40), (c + t * 150 + 34, d - 190 + abs(t) * 40)])
        if huruf == 'Q':
            isi(im, [(c + 90, d + 150), (c + 150, d + 110), (c + 290, d + 380)])
        return im
    for s in goresan:
        tutup = math.dist(s[0], s[-1]) < 2
        pjg = sum(math.dist(a, b) for a, b in zip(s, s[1:]))
        if pjg < 30:
            isi(im, [(s[0][0] + ox + dx, s[0][1] + oy - 20 + dy) for dx, dy in ((0, -60), (38, 0), (0, 60), (-38, 0))])
            continue
        if not tutup:
            def ulur(a, b, k=88):
                d = math.dist(a, b) or 1
                return (a[0] + (a[0] - b[0]) / d * k, a[1] + (a[1] - b[1]) / d * k)
            s = [ulur(s[0], s[1])] + list(s) + [ulur(s[-1], s[-2])]
        pts = urai(s, 4)
        n = len(pts) - 1
        for i, (x, y) in enumerate(pts):
            t = i / n
            w = 38 + 26 * math.sin(2 * math.pi * t - 1) if tutup else 2 + 62 * min(1, math.sin(math.pi * t) * 1.5) ** .8
            bulat(im, x + ox, y + oy, w)
        if pjg > 600 and huruf.isalpha():  # satu duri menyamping
            i = int(n * acak.choice((.3, .68)))
            (x, y), (x2, y2) = pts[i], pts[min(n, i + 6)]
            d = math.dist((x, y), (x2, y2)) or 1
            ux, uy = (x2 - x) / d, (y2 - y) / d
            isi(im, [(x + ox - ux * 42, y + oy - uy * 42), (x + ox + ux * 42, y + oy + uy * 42), (x + ox + uy * 150 + ux * 50, y + oy - ux * 150 + uy * 50)])
    return halus(im, 2)


def ujung(s):
    return [] if math.dist(s[0], s[-1]) < 2 else [s[0], s[-1]]


def kuas_hujan(im, huruf, goresan, ox, oy, acak):
    """Garis air di kaca: menebal ke bawah lalu menetes; O = tetes air berkilau."""
    if huruf in 'OQ':
        c, d = ox + 240, oy + 430
        k = [(c + 262 * math.cos(math.radians(a)), d + 262 * math.sin(math.radians(a))) for a in range(-28, 209, 6)]
        isi(im, k + [(c - 60, d - 330), (c, d - 470), (c + 60, d - 330)])
        im = halus(im, 12)
        isi(im, [(c + (x - c) * .70, d + (y - d) * .74) for x, y in k + [(c - 40, d - 300), (c, d - 400), (c + 40, d - 300)]], 0)
        cv2.ellipse(im, (int(c), int(d)), (118, 118), 0, 100, 170, 255, 40, cv2.LINE_AA)
        if huruf == 'Q':
            jalur(im, urai([(c + 130, d + 130), (c + 260, d + 270)], 5), 40)
        return im
    for s in goresan:
        for x, y in urai(s, 5):
            bulat(im, x + ox, y + oy, 34 + 20 * max(0, y) / 700)
        for x, y in ujung(s):
            if y > 560 and huruf.isalpha():
                l = acak.uniform(40, 120)
                jalur(im, urai([(x + ox, y + oy), (x + ox, y + oy + l)], 5), 20)
                bulat(im, x + ox, y + oy + l, 46)
    return halus(im, 9)


def kuas_warung(im, huruf, goresan, ox, oy, acak):
    """Kuas cat spanduk: miring, tebal-tipis, berbayang timbul."""
    for s in goresan:
        for x, y in urai(s, 5):
            x += (350 - y) * .16
            cv2.ellipse(im, (int(x + ox), int(y + oy)), (92, 48), -32, 0, 360, 255, -1, cv2.LINE_AA)
    im = halus(im, 3)
    # bayangan timbul papan warung, dipisah celah tipis dari hurufnya
    bay = np.zeros_like(im)
    for g in range(24, 66, 3):
        bay = np.maximum(bay, cv2.warpAffine(im, np.float32([[1, 0, g], [0, 1, g]]), im.shape[::-1]))
    bay[cv2.dilate(im, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (37, 37))) > 90] = 0
    return np.maximum(im, bay)


def kuas_laut(im, huruf, goresan, ox, oy, acak):
    """Badan gurita: gemuk meliuk dengan pengisap; O = ikan buntal."""
    if huruf in 'OQ':
        c, d = badan_o(im, huruf, ox, oy, 290, 285)
        for k in range(12):
            a = math.radians(k * 30 + 15)
            isi(im, [(c + 270 * math.cos(a - .13), d + 270 * math.sin(a - .13)), (c + 372 * math.cos(a), d + 372 * math.sin(a)), (c + 270 * math.cos(a + .13), d + 270 * math.sin(a + .13))])
        im = halus(im, 5)
        for t in (-1, 1):
            bulat(im, c + t * 120, d - 65, 82, 0)
            bulat(im, c + t * 108, d - 58, 40)
        oval(im, c, d + 118, 74, 48, 0)
        oval(im, c, d + 118, 34, 16)
        return im
    for s in goresan:
        for i, (x, y) in enumerate(urai(s, 5)):
            bulat(im, x + ox + 20 * math.sin(y / 62), y + oy + 10 * math.sin(x / 55), 80 + 9 * math.sin(i / 11))
    im = halus(im, 5)
    if huruf.isalpha():
        for s in goresan:
            pts = urai(s, 125)
            for i, (x, y) in enumerate(pts):
                if len(pts) > 2:
                    bulat(im, x + ox + 20 * math.sin(y / 62) + 16, y + oy + 10 * math.sin(x / 55), 27 if i % 2 else 18, 0)
    return im


# huruf piksel 5x7, satu angka hex per baris (bit kiri = 16)
PIKSEL = {c: [int(b, 32) for b in v] for c, v in {
    'A': 'ehhvhhh', 'B': 'uhhuhhu', 'C': 'ehggghe', 'D': 'uhhhhhu', 'E': 'vgguggv', 'F': 'vgguggg', 'G': 'ehgnhhe', 'H': 'hhhvhhh',
    'I': 'e44444e', 'J': '71111h' + 'e', 'K': 'hikokih', 'L': 'ggggggv', 'M': 'hrllhhh', 'N': 'hhpljhh', 'O': 'evlvhve', 'P': 'uhhuggg',
    'Q': 'ehhhlid', 'R': 'uhhukih', 'S': 'fgge11u', 'T': 'v444444', 'U': 'hhhhhhe', 'V': 'hhhhha4', 'W': 'hhhllra', 'X': 'hha4ahh',
    'Y': 'hha4444', 'Z': 'v1248gv', '0': 'ehjlphe', '1': '4c4444e', '2': 'eh1248v', '3': 'v2421he', '4': '26aiv22', '5': 'vgu11he',
    '6': '68guhhe', '7': 'v124888', '8': 'ehhehhe', '9': 'ehhf12c', '%': 'op248j3', '&': 'cik8lid', '?': 'eh12404'}.items()}


def kuas_dingdong(im, huruf, goresan, ox, oy, acak):
    """Piksel mesin dingdong 5x7."""
    u = 100
    kecil = np.zeros((12, 12), np.uint8)
    for s in goresan:
        q = [(max(0, round(x / 108)), max(0, round((y - 42) / 102))) for x, y in s]
        for a, b in zip(q, q[1:]):
            cv2.line(kecil, a, b, 255, 1)
    if huruf in PIKSEL:
        kecil[:] = 0
        for y, b in enumerate(PIKSEL[huruf]):
            for x in range(5):
                kecil[y, x] = b >> (4 - x) & 1
    for y, x in zip(*np.nonzero(kecil)):
        x0, y0 = int(ox) - 50 + int(x) * u, int(oy) - 5 + int(y) * u
        im[y0:y0 + u + 1, x0:x0 + u + 1] = 255
    return im


def kuas_penjahit(im, huruf, goresan, ox, oy, acak):
    """Kain perca: potongan gemuk dengan jahitan jelujur di tengah; O = kancing empat lubang."""
    if huruf in 'OQ':
        c, d = badan_o(im, huruf, ox, oy, 335, 335)
        bulat(im, c, d, 262, 0)
        bulat(im, c, d, 232)
        for a in (-1, 1):
            for b in (-1, 1):
                bulat(im, c + a * 82, d + b * 82, 48, 0)
        return im
    for s in goresan:
        q = [(x + ox, y + oy) for x, y in urai(s, 6)]
        jalur(im, q, 92)
    im = halus(im, 3)
    for s in goresan:
        pts = urai(s, 4)
        if len(pts) > 20 and huruf.isalpha():
            for i, (x, y) in enumerate(pts):
                if i % 27 < 15:
                    bulat(im, x + ox, y + oy, 14, 0)
    return im


def kuas_jamur(im, huruf, goresan, ox, oy, acak):
    """Batang jamur melebar ke bawah, ujung atas bertopi bintik; O = rumah siput."""
    if huruf in 'OQ':
        c, d = badan_o(im, huruf, ox, oy, 315, 330)
        im = halus(im, 6)
        n = 260
        for i in range(n):
            t = i / n
            a, r = t * 4.6 * math.pi + .4, 28 + 215 * t
            bulat(im, c + r * math.cos(a), d + r * 1.04 * math.sin(a), 22, 0)
        return im
    for s in goresan:
        pts = urai(s, 5)
        for (x, y), (x2, y2) in zip(pts, pts[1:]):
            m = abs(y2 - y) / (math.dist((x, y), (x2, y2)) or 1)
            bulat(im, x + ox, y + oy, 44 + m * (18 + 26 * max(0, y / 700) ** 3))
    im = halus(im, 8)
    if huruf.isalpha():
        topi = [(x, y) for s in goresan for x, y in ujung(s) if y < 130]
        if huruf == 'T':
            topi = [(220, topi[0][1])]
        pakai = []
        for x, y in topi:
            if all(abs(x - q) > 60 for q in pakai):
                pakai.append(x)
                l = 300 if huruf == 'T' else 150
                a, b = x + ox, y + oy + 62
                p = [(a + l * math.cos(math.radians(g)), b + 165 * math.sin(math.radians(g))) for g in range(180, 361, 8)]
                isi(im, p + [(a + l * .8, b + 34), (a - l * .8, b + 34)])
                for dx, dy, r in ((-.46, -44, 25), (.04, -92, 31), (.5, -40, 22)):
                    bulat(im, a + dx * l, b + dy, r, 0)
    return im


def kuas_alien(im, huruf, goresan, ox, oy, acak):
    """Lendir gemuk yang menetes; O = bola mata, A = kaki bermata, E tanpa tulang punggung."""
    if huruf in 'OQ':
        c, d = badan_o(im, huruf, ox, oy, 310, 330)
        for dx, l in ((-150, 90), (60, 130)):
            jalur(im, urai([(c + dx, d + 250), (c + dx, d + 300 + l)], 5), 34)
        im = halus(im, 6)
        bulat(im, c, d - 10, 215, 0)
        bulat(im, c + 30, d + 5, 122)
        bulat(im, c + 72, d - 45, 38, 0)
        return im
    if huruf == 'A':  # tanpa palang: satu mata melayang di dalamnya
        a = goresan[0]
        jalur(im, [(x + ox, y + oy) for x, y in urai([a[0], (165, a[1][1] + 40), (285, a[1][1] + 40), a[2]], 6)], 80)
        im = halus(im, 9)
        bulat(im, ox + 225, oy + 505, 92)
        bulat(im, ox + 225, oy + 505, 54, 0)
        bulat(im, ox + 238, oy + 498, 28)
        return im
    if huruf == 'E':
        a, b = goresan[0][0][1], goresan[0][2][1]
        goresan = [[(0, a), (370, a)], [(0, (a + b) / 2), (310, (a + b) / 2)], [(0, b), (370, b)]]
    for s in goresan:
        jalur(im, [(x + ox, y + oy) for x, y in urai(s, 6)], 80)
    if huruf.isalpha():
        bawah = sorted({round(x) for s in goresan for x, y in urai(s, 6) if y > 520})
        for x in (bawah[len(bawah) // 5], bawah[-1 - len(bawah) // 4]) if bawah else ():
            y = max(q for s in goresan for w, q in urai(s, 6) if abs(w - x) < 8)
            l = acak.uniform(90, 170)
            isi(im, [(x + ox - 52, y + oy + 30), (x + ox + 52, y + oy + 30), (x + ox + 20, y + oy + 60 + l), (x + ox - 20, y + oy + 60 + l)])
            bulat(im, x + ox, y + oy + 60 + l, 34)
    return halus(im, 9)


# nama font: (kuas, setengah tebal, jarak antar huruf)
KUAS = {
    'IvyKucing': (kuas_kucing, 96, 22), 'IvyBeruang': (kuas_beruang, 98, 20), 'IvyGelap': (kuas_gelap, 58, 46),
    'IvyHujan': (kuas_hujan, 50, 46), 'IvyWarung': (kuas_warung, 82, 30), 'IvyLaut': (kuas_laut, 88, 26),
    'IvyDingdong': (kuas_dingdong, 50, 50), 'IvyPenjahit': (kuas_penjahit, 92, 24), 'IvyJamur': (kuas_jamur, 80, 40),
    'IvyAlien': (kuas_alien, 80, 28),
}


def petakan(im, ox, oy):
    """Tepi gambar -> kontur (koordinat font, y ke atas): luar searah jarum jam, lubang sebaliknya."""
    _, b = cv2.threshold(im, 127, 255, cv2.THRESH_BINARY)
    kontur, silsilah = cv2.findContours(b, cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)
    out = []
    for i, k in enumerate(kontur):
        if abs(cv2.contourArea(k)) < 150:
            continue
        p = [(int(x - ox), int(T - (y - oy))) for x, y in cv2.approxPolyDP(k, 1.1, True)[:, 0]]
        luas = sum(a[0] * c[1] - c[0] * a[1] for a, c in zip(p, p[1:] + p[:1]))
        if (luas < 0) == (silsilah[0][i][3] >= 0):  # luar harus negatif, lubang positif
            p.reverse()
        out.append(p)
    return out


def glyf(kontur):
    if not kontur:
        return b''
    p = [q for k in kontur for q in k]
    xs, ys = [q[0] for q in p], [q[1] for q in p]
    b = struct.pack('>hhhhh', len(kontur), min(xs), min(ys), max(xs), max(ys))
    n = -1
    for k in kontur:
        n += len(k)
        b += struct.pack('>H', n)
    b += struct.pack('>H', 0) + b'\x01' * len(p)
    for v in (xs, ys):
        b += struct.pack(f'>{len(v)}h', *[a - c for a, c in zip(v, [0] + v[:-1])])
    return b + b'\0' * (-len(b) % 4)


def tulis_ttf(jalur, nama, huruf):
    """huruf: {karakter: (kontur, lebar)}"""
    urut = sorted(huruf)
    kotak = [[(60, 0), (60, 700), (400, 700), (400, 0)]]
    isi_g = [(kotak, 460)] + [huruf[c] for c in urut]
    data = [glyf(k) for k, _ in isi_g]
    loca, o = [0], 0
    for d in data:
        o += len(d)
        loca.append(o)
    semua = [q for k, _ in isi_g for z in k for q in z]
    x0, y0, x1, y1 = min(q[0] for q in semua), min(q[1] for q in semua), max(q[0] for q in semua), max(q[1] for q in semua)
    peta = {ord(c): i + 1 for i, c in enumerate(urut)}
    peta.update({ord(c.lower()): peta[ord(c)] for c in urut if c.isalpha()})
    for a, b in (('–', '-'), ('—', '-')):
        peta[ord(a)] = peta[ord(b)]
    kode = sorted(peta)
    n = len(kode) + 1
    k2 = 2 ** int(math.log2(n))
    akhir, delta = kode + [0xFFFF], [(peta[c] - c) & 0xFFFF for c in kode] + [1]
    sub = struct.pack('>HHHHHHH', 4, 16 + 8 * n, 0, 2 * n, 2 * k2, int(math.log2(k2)), 2 * n - 2 * k2)
    sub += struct.pack(f'>{n}H', *akhir) + b'\0\0' + struct.pack(f'>{n}H', *akhir) + struct.pack(f'>{n}H', *delta) + b'\0\0' * n
    teks = {0: 'Dibuat untuk Ivy', 1: nama, 2: 'Regular', 3: nama + ' 1.0', 4: nama, 5: 'Version 1.0', 6: nama}
    rek, isi_n = b'', b''
    for i, t in teks.items():
        e = t.encode('utf-16-be')
        rek += struct.pack('>HHHHHH', 3, 1, 0x409, i, len(e), len(isi_n))
        isi_n += e
    naik, turun = 900, -200
    lebar = [w for _, w in isi_g]
    tabel = {
        b'OS/2': struct.pack('>HhHHH', 4, sum(lebar) // len(lebar), 700, 5, 0) + struct.pack('>10h', 650, 600, 0, 75, 650, 600, 0, 350, 50, 300) + struct.pack('>h', 0) + b'\0' * 10 + struct.pack('>4I', 1, 0, 0, 0) + b'IVY ' + struct.pack('>HHH', 0x40, kode[0], kode[-1]) + struct.pack('>hhhHH', naik, turun, 0, max(naik, y1), max(200, -y0)) + struct.pack('>II', 1, 0) + struct.pack('>hhHHH', 700, 700, 0, 32, 1),
        b'cmap': struct.pack('>HHHHI', 0, 1, 3, 1, 12) + sub,
        b'glyf': b''.join(data),
        b'head': struct.pack('>IIIIHHQQhhhhHHhhh', 0x10000, 0x10000, 0, 0x5F0F3CF5, 3, 1000, 0, 0, x0, y0, x1, y1, 0, 8, 2, 1, 0),
        b'hhea': struct.pack('>IhhhHhhhhhhhhhhhH', 0x10000, naik, turun, 0, max(lebar), x0, 0, x1, 1, 0, 0, 0, 0, 0, 0, 0, len(isi_g)),
        b'hmtx': b''.join(struct.pack('>Hh', w, min((q[0] for z in k for q in z), default=0)) for k, w in isi_g),
        b'loca': struct.pack(f'>{len(loca)}I', *loca),
        b'maxp': struct.pack('>I14H', 0x10000, len(isi_g), max(sum(map(len, k)) for k, _ in isi_g), max(len(k) for k, _ in isi_g), 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0),
        b'name': struct.pack('>HHH', 0, len(teks), 6 + 12 * len(teks)) + rek + isi_n,
        b'post': struct.pack('>IIhhIIIII', 0x30000, 0, -100, 50, 0, 0, 0, 0, 0),
    }
    def cek(b):
        b += b'\0' * (-len(b) % 4)
        return sum(struct.unpack(f'>{len(b) // 4}I', b)) & 0xFFFFFFFF
    m = len(tabel)
    k = 2 ** int(math.log2(m))
    kepala, badan, o = struct.pack('>IHHHH', 0x10000, m, 16 * k, int(math.log2(k)), 16 * (m - k)), b'', 12 + 16 * m
    for t in sorted(tabel):
        d = tabel[t]
        kepala += t + struct.pack('>III', cek(d), o + len(badan), len(d))
        badan += d + b'\0' * (-len(d) % 4)
    f = bytearray(kepala + badan)
    h = f.index(b'\x5F\x0F\x3C\xF5') - 4
    f[h:h + 4] = struct.pack('>I', (0xB1B0AFBA - cek(bytes(f))) & 0xFFFFFFFF)
    Path(jalur).write_bytes(f)


def buat(nama, folder):
    kuas, tebal, jarak = KUAS[nama]
    huruf = {' ': ([], 270)}
    for c, goresan in KERANGKA.items():
        xs = [p[0] for s in goresan for p in s]
        ox, oy = 200 - min(xs), 260
        im = np.zeros((T + 560, int(max(xs) - min(xs)) + 700), np.uint8)
        # huruf dipendekkan sedikit supaya tebal kuas tetap di dalam tinggi huruf
        k = (T - 1.7 * tebal) / T
        g = [[(x, y * k + tebal * .85) for x, y in s] for s in goresan]
        im = kuas(im, c, g, ox, oy, random.Random(ord(c) * 7))
        z = petakan(im, 200 - tebal - jarak, oy)
        lebar = 400 if kuas is kuas_dingdong and c in PIKSEL else max(xs) - min(xs)
        huruf[c] = (z, int(lebar + 2 * tebal + 2 * jarak))
    jalur = Path(folder) / f'{nama}.ttf'
    tulis_ttf(jalur, nama, huruf)
    return jalur


if __name__ == '__main__':
    out = Path(sys.argv[1] if len(sys.argv) > 1 else 'desain-tema/font')
    out.mkdir(parents=True, exist_ok=True)
    for n in KUAS:
        j = buat(n, out)
        print(j, j.stat().st_size // 1024, 'KB')

"""Buat pola 4XL dari selisih 3XL - 2XL (tiap titik pola), susunan ikut 3XL lalu direnggangkan sampai tidak bertumpuk."""
import json, math, sys, copy
from PIL import Image, ImageDraw

set_dir = sys.argv[1]
j2 = json.load(open(f"{set_dir}/2XL.json", encoding="utf-8"))
j3 = json.load(open(f"{set_dir}/3XL.json", encoding="utf-8"))


def rot(p, c, deg, sgn):
    a = math.radians(deg) * sgn
    x, y = p[0] - c[0], p[1] - c[1]
    return [x * math.cos(a) - y * math.sin(a), x * math.sin(a) + y * math.cos(a)]


def lokal(sh, sgn):
    c = (sh["cx"], sh["cy"])
    return [[g[0]] + [rot(p, c, -sh["rotation"], sgn) for p in g[1:]] for g in sh["segs"]]


def dunia(segs, c, deg, sgn):
    return [[g[0]] + [[q[0] + c[0], q[1] + c[1]] for q in (rot(p, (0, 0), deg, sgn) for p in g[1:])] for g in segs]


def titik(segs):
    return [p for g in segs for p in g[1:]]


def galat(a, b):
    return sum(math.dist(p, q) for p, q in zip(titik(a), titik(b))) / max(1, len(titik(a)))


potong = lambda js: [s for s in js["shapes"] if s.get("segs") and s["name"].startswith("<")]
p2, p3 = potong(j2), potong(j3)

# arah putar: pilih yang membuat bentuk 2XL & 3XL paling mirip
best = None
for sgn in (1, -1):
    e = 0
    for s3 in p3:
        e += min(galat(lokal(s3, sgn), lokal(s2, sgn)) for s2 in p2 if s2["name"] == s3["name"])
    if best is None or e < best[0]:
        best = (e, sgn)
sgn = best[1]
print("arah putar", sgn, "galat rata", round(best[0] / len(p3), 2))

baru = []
for s3 in p3:
    l3 = lokal(s3, sgn)
    l2 = min((lokal(s2, sgn) for s2 in p2 if s2["name"] == s3["name"]), key=lambda l: galat(l3, l))
    l4 = [[g3[0]] + [[2 * a[0] - b[0], 2 * a[1] - b[1]] for a, b in zip(g3[1:], g2[1:])] for g3, g2 in zip(l3, l2)]
    baru.append((s3, l4))


def poligon(segs):
    pts = []
    for g in segs:
        if g[0] == "c" and len(g) == 5:
            p0, c1, c2, p1 = g[1:]
            for i in range(1, 13):
                t = i / 12
                pts.append([
                    (1 - t) ** 3 * p0[k] + 3 * (1 - t) ** 2 * t * c1[k] + 3 * (1 - t) * t * t * c2[k] + t ** 3 * p1[k]
                    for k in range(2)
                ])
        else:
            pts += g[1:]
    return pts


def susun(kx, ky):
    out = []
    for s3, l4 in baru:
        c = (s3["cx"] * kx, s3["cy"] * ky)
        out.append((s3, c, dunia(l4, c, s3["rotation"], sgn)))
    return out


def bertumpuk(sus, skala=4):
    W = int(j3["page_w"] * skala * 1.3) + 40
    H = int(j3["page_h"] * skala * 1.4) + 40
    hit = None
    import numpy as np
    for s3, c, segs in sus:
        im = Image.new("L", (W, H), 0)
        ImageDraw.Draw(im).polygon([(p[0] * skala + 20, p[1] * skala + 20) for p in poligon(segs)], fill=1)
        a = np.array(im, dtype=np.uint8)
        hit = a if hit is None else hit + a
    return int((hit > 1).sum()), hit


maks_x = j3["page_w"]
# tumpukan bawaan 3XL (pola hemat memang saling menempel)
dasar_sus = [(s3, (s3["cx"], s3["cy"]), s3["segs"]) for s3, _ in baru]
dasar, _ = bertumpuk(dasar_sus)
print("tumpuk bawaan 3XL", dasar)
pilih = None
for ky in [1 + i * 0.005 for i in range(0, 81)]:
    for kx in [1 + i * 0.005 for i in range(0, 21)]:
        sus = susun(kx, ky)
        xs = [p[0] for _, _, segs in sus for p in poligon(segs)]
        if min(xs) < 0.2 or max(xs) > maks_x - 0.2:
            continue
        n, _ = bertumpuk(sus)
        if n <= dasar * 1.05 + 4:
            pilih = (kx, ky, sus)
            break
    if pilih:
        break
if not pilih:
    # coba: tiap potongan menempel ke tepi kain terdekat (tumbuh ke arah tengah), lalu renggangkan ke bawah
    def susun_tepi(ky):
        out = []
        for s3, l4 in baru:
            p3pts = poligon(s3["segs"])
            x0, x1 = min(p[0] for p in p3pts), max(p[0] for p in p3pts)
            c = (s3["cx"], s3["cy"] * ky)
            segs = dunia(l4, c, s3["rotation"], sgn)
            pts = poligon(segs)
            n0, n1 = min(p[0] for p in pts), max(p[0] for p in pts)
            dx = (x0 - n0) if (x0 + x1) / 2 < maks_x / 2 else (x1 - n1)
            c = (c[0] + dx, c[1])
            out.append((s3, c, dunia(l4, c, s3["rotation"], sgn)))
        return out
    for ky in [1 + i * 0.0025 for i in range(0, 121)]:
        sus = susun_tepi(ky)
        xs = [p[0] for _, _, segs in sus for p in poligon(segs)]
        if ky == 1:
            print("tepi: x", round(min(xs), 2), round(max(xs), 2), "tumpuk", bertumpuk(sus)[0])
        if min(xs) < 0 or max(xs) > maks_x:
            break
        if bertumpuk(sus)[0] <= dasar * 1.05 + 4:
            pilih = (1, ky, sus)
            break
if not pilih:
    # susun ulang satu per satu: tiap potongan cari tempat kosong terdekat dari posisi 3XL-nya (segala arah)
    import numpy as np
    SK = 4
    ORG = 8
    W, H = int(maks_x * SK) + 2 * ORG, int(j3["page_h"] * SK * 1.6)
    isi = np.zeros((H, W), dtype=bool)
    luas = lambda i: -(baru[i][0]["w"] * baru[i][0]["h"])
    urut = sorted(range(len(baru)), key=luas)  # yang besar dulu
    hasil = [None] * len(baru)
    for i in urut:
        s3, l4 = baru[i]
        c0 = (s3["cx"], s3["cy"])
        # tempel ke tepi kain terdekat (sisi yang sama dengan di 3XL), tumbuh ke arah tengah
        p3pts = poligon(s3["segs"])
        x0, x1 = min(p[0] for p in p3pts), max(p[0] for p in p3pts)
        n = poligon(dunia(l4, c0, s3["rotation"], sgn))
        n0, n1 = min(p[0] for p in n), max(p[0] for p in n)
        kanan_tepi = (maks_x - 0.6) if x1 > maks_x - 6 else x1
        c0 = (c0[0] + ((x0 - n0) if (x0 + x1) / 2 < maks_x / 2 else (kanan_tepi - n1)), c0[1])
        segs0 = dunia(l4, c0, s3["rotation"], sgn)
        pts = poligon(segs0)
        bx0, by0 = min(p[0] for p in pts), min(p[1] for p in pts)
        bx1, by1 = max(p[0] for p in pts), max(p[1] for p in pts)
        mw, mh = int((bx1 - bx0) * SK) + 4, int((by1 - by0) * SK) + 4
        im = Image.new("L", (mw, mh), 0)
        ImageDraw.Draw(im).polygon([((p[0] - bx0) * SK + 2, (p[1] - by0) * SK + 2) for p in pts], fill=1, outline=1)
        m = np.array(im, dtype=bool)
        g = m.copy()
        for oy in (-1, 0, 1):
            for ox in (-1, 0, 1):
                g |= np.roll(np.roll(m, oy, 0), ox, 1)
        ox0, oy0 = int(round(bx0 * SK)) - 2 + ORG, int(round(by0 * SK)) - 2 + ORG
        cand = []
        for dyp in range(-160, 400, 1):
            for dxp in range(-280, 281, 1):
                cand.append((dxp * dxp + dyp * dyp, dxp, dyp))
        cand.sort()
        ketemu = None
        for _, dxp, dyp in cand:
            x0, y0 = ox0 + dxp, oy0 + dyp
            # isi potongan harus di 0.15 .. lebar-0.15 cm
            if x0 + 2 < ORG + 0.6 or y0 + 2 < ORG + 1 or x0 + mw - 2 > W - ORG - 0.6 or y0 + mh > H:
                continue
            if not (isi[y0:y0 + mh, x0:x0 + mw] & g).any():
                ketemu = (dxp, dyp, x0, y0)
                break
        if not ketemu:
            sys.exit("GAGAL: " + s3["name"])
        dxp, dyp, x0, y0 = ketemu
        isi[y0:y0 + mh, x0:x0 + mw] |= m
        c = (c0[0] + dxp / SK, c0[1] + dyp / SK)
        hasil[i] = (s3, c, dunia(l4, c, s3["rotation"], sgn))
    pilih = (1, 1, hasil)
kx, ky, sus = pilih
print("renggang x", round(kx, 3), "y", round(ky, 3))

j4 = copy.deepcopy(j3)
geser = {}
idx = 0
for i, s in enumerate(j4["shapes"]):
    if s.get("segs") and s["name"].startswith("<"):
        s3, c, segs = sus[idx]
        idx += 1
        geser[i] = (c[0] - s["cx"], c[1] - s["cy"])
        xs, ys = [p[0] for p in poligon(segs)], [p[1] for p in poligon(segs)]
        s["segs"] = segs
        s["cx"], s["cy"] = c
        # ukuran kotak mengikuti bentuk baru (arah halaman)
        s["w"], s["h"] = max(xs) - min(xs), max(ys) - min(ys)
        if abs(math.sin(math.radians(s["rotation"]))) > 0.5:
            s["w"], s["h"] = s["h"], s["w"]


def pindah(o, dx, dy):
    o["cx"] += dx
    o["cy"] += dy
    if o.get("segs"):
        o["segs"] = [[g[0]] + [[p[0] + dx, p[1] + dy] for p in g[1:]] for g in o["segs"]]
    for ch in o.get("children", []):
        pindah(ch, dx, dy)


# benda lain (label, kode, tanda) ikut potongan terdekat
pusat = [(i, j4["shapes"][i]["cx"] - geser[i][0], j4["shapes"][i]["cy"] - geser[i][1]) for i in geser]
for i, s in enumerate(j4["shapes"]):
    if i in geser:
        continue
    k = min(pusat, key=lambda t: math.dist((t[1], t[2]), (s["cx"], s["cy"])))[0]
    pindah(s, *geser[k])


def ganti_teks(o):
    if isinstance(o.get("text"), str):
        o["text"] = o["text"].replace("3XL", "4XL")
    for ch in o.get("children", []):
        ganti_teks(ch)


for s in j4["shapes"]:
    ganti_teks(s)
ys = [p[1] for _, _, segs in sus for p in poligon(segs)]
y3 = max(p[1] for s in p3 for p in poligon(s["segs"]))
j4["page_h"] = round(max(ys) + (j3["page_h"] - y3), 3)
j4["source"] = "dibuat Ivy dari 3XL + (3XL - 2XL)"
from rapikan_kotak import rapikan  # w/h ikut kotak segs, sama seperti file Corel
rapikan(j4["shapes"], [0])
json.dump(j4, open(f"{set_dir}/4XL.json", "w", encoding="utf-8"), ensure_ascii=False)
print("OK", set_dir, "page", j4["page_w"], "x", j4["page_h"])

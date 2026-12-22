"""Ikon kemeja per tema -> assets/tema/baju-<id>.svg (64x64). Pakai: py -3.12 alat/baju_tema.py"""
from pathlib import Path
OUT = Path(__file__).resolve().parent.parent / 'assets' / 'tema'
BADAN = 'M21 8 8 15 2 32l11 5 3-6v27h32V31l3 6 11-5-6-17-13-7q-11 9-22 0Z'
def baju(badan, tepi, kerah, kancing, motif='', luar='', saku=True, garis=2.6):
    s = f'<path d="M36.500 34h8v7l-4 3-4-3Z" fill="{kerah}" stroke="{tepi}" stroke-width="1.500" stroke-linejoin="round"/>' if saku else ''
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><defs><clipPath id="b"><path d="{BADAN}"/></clipPath></defs>'
            f'<path d="{BADAN}" fill="{badan}"/><g clip-path="url(#b)">{motif}</g>'
            f'<path d="{BADAN}" fill="none" stroke="{tepi}" stroke-width="{garis}" stroke-linejoin="round"/>'
            f'<path d="M16 31V24M48 31V24M32 18V58" fill="none" stroke="{tepi}" stroke-width="1.700" stroke-linecap="round"/>{s}'
            f'<path d="M21 7 32 18l-7 7-8-14ZM43 7 32 18l7 7 8-14Z" fill="{kerah}" stroke="{tepi}" stroke-width="2.200" stroke-linejoin="round"/>'
            + ''.join(f'<circle cx="32" cy="{y}" r="1.900" fill="{kancing}" stroke="{tepi}" stroke-width=".8"/>' for y in (29, 38, 47, 55)) + luar + '</svg>')
bintik = lambda w, r, t: ''.join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{w}"/>' for x, y in t)
SEBAR = [(10, 22), (22, 34), (25, 50), (43, 28), (54, 24), (41, 51), (19, 44), (46, 42)]
tetes = lambda x, y, w: f'<path d="M{x} {y}q-4 6 0 8 4-2 0-8Z" fill="{w}"/>'
telapak = lambda x, y, w: f'<ellipse cx="{x}" cy="{y}" rx="3.200" ry="2.600" fill="{w}"/>' + bintik(w, 1.2, [(x - 3, y - 3), (x, y - 4.4), (x + 3, y - 3)])
def piksel():
    p = ['0011000000001100', '0111110000111110', '1111111111111111', '1111211111121111', '1101111221111011', '1101111111111011', '0001111111111000', '0001113113111000', '0001133333311000', '0001133333311000', '0001113333111000', '0001111331111000', '0001111111111000', '0001111111111000']
    w = {'1': '#ffd23f', '2': '#ffffff', '3': '#ff2e4c'}
    t = lambda dx, dy, f: ''.join(f'<rect x="{x * 4 + dx}" y="{y * 4 + 4 + dy}" width="4.100" height="4.100" fill="{f(c)}" shape-rendering="crispEdges"/>' for y, b in enumerate(p) for x, c in enumerate(b) if c != '0')
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1 0 66 64">' + ''.join(t(a, b, lambda c: '#0a0628') for a, b in ((-1.5, 0), (1.5, 0), (0, -1.5), (0, 1.5), (2, 2))) + t(0, 0, w.get) + '</svg>'
BAJU = {
    'neo': baju('#ffffff', '#0a0a0a', '#ffa6cf', '#d4ff1e', '<path d="M0 60 40 0h9L9 60ZM30 60 70 0h9L39 60Z" fill="#9b5cff"/>'),
    'kucing': baju('#ffffff', '#2b2233', '#ff9a4d', '#ffd23f', ''.join(telapak(x, y, '#ff9a4d') for x, y in ((10, 27), (23, 35), (24, 52), (54, 27), (42, 53))),
                   '<path d="M17 11 13 0l10 6ZM47 11 51 0 41 6Z" fill="#ff9a4d" stroke="#2b2233" stroke-width="2" stroke-linejoin="round"/>'),
    'beruang': baju('#c9402a', '#3a1f0d', '#8a5128', '#ffe9c4', ''.join(f'<path d="M{x} 0V64" stroke="#5b1a10" stroke-opacity=".55" stroke-width="5"/>' for x in (7, 21, 43, 57)) + ''.join(f'<path d="M0 {y}H64" stroke="#5b1a10" stroke-opacity=".55" stroke-width="5"/>' for y in (22, 36, 50)) + '<path d="M14 0V64M50 0V64M0 29H64M0 43H64" stroke="#ffcf6b" stroke-width="1.200"/>'),
    'gelap': baju('#17131c', '#a59dae', '#2a2233', '#ff3b2e', '<path d="M12 64l5-13 4 9 5-12 5 11 6-13 5 12 6-10 4 16Z" fill="#050406"/>',
                  '<path d="M18 38q5-5 10 0-5 4-10 0ZM36 38q5-5 10 0-5 4-10 0Z" fill="#ff3b2e"/><path d="M23 35.500v5M41 35.500v5" stroke="#000" stroke-width="1.600"/>', saku=False, garis=1.8),
    'hujan': baju('#ffd23f', '#26305e', '#ffe58a', '#ffffff', ''.join(tetes(x, y, '#5fb4ff') for x, y in ((10, 19), (22, 30), (25, 46), (42, 24), (55, 20), (42, 47), (20, 40)))),
    'warung': baju('#d01a26', '#17234d', '#ffe14a', '#ffffff', ''.join(f'<path d="M{x} {y}q-6-8 0-13 0 4 3 5 4 4-3 8Z" fill="#ffb01f"/>' for x, y in ((9, 33), (24, 41), (24, 58), (55, 33), (43, 57)))),
    'laut': baju('#19a7b8', '#07304e', '#ff9f8a', '#ffffff', ''.join(f'<path d="M{x} {y}q5-5 9 0l3.500-3v6l-3.500-3q-4 5-9 0Z" fill="{w}"/><circle cx="{x + 3}" cy="{y - .8}" r=".9" fill="#07304e"/>' for x, y, w in ((6, 24, '#ffd76b'), (18, 38, '#ff9f8a'), (18, 52, '#ffd76b'), (47, 26, '#ff9f8a'), (36, 53, '#ffd76b'))) + bintik('#c9f7fb', 1.3, [(25, 30), (28, 45), (44, 46), (12, 17), (55, 17)])),
    'penjahit': baju('#dbe4fa', '#22304e', '#f7c64a', '#e2475b', '<path d="M4 31l9 4M60 31l-9 4M18 54h28" stroke="#e2475b" stroke-width="1.800" stroke-dasharray="3 2.200"/><rect x="19" y="37" width="10" height="10" fill="#f9b8c2" stroke="#e2475b" stroke-width="1.400" stroke-dasharray="2.400 1.600"/>',
                     '<path d="M61 44Q50 40 40 50" fill="none" stroke="#e2475b" stroke-width="1.800"/><path d="M60 45 45 61" stroke="#22304e" stroke-width="4" stroke-linecap="round"/><path d="M60 45 45 61" stroke="#e8eefc" stroke-width="1.800" stroke-linecap="round"/>'),
    'jamur': baju('#d8324a', '#2f1b4a', '#f6ead2', '#ffe9a8', bintik('#ffffff', 3.8, SEBAR[:3] + SEBAR[4:6]) + bintik('#ffffff', 2, [(14, 32), (27, 41), (46, 24), (38, 26), (45, 47), (20, 26)])),
    'alien': baju('#6b4fc4', '#140b38', '#9be84f', '#ffffff', '<path d="M0 0H64V27q-3 9-6 0-2-5-5 0-2 14-6 1-2-6-5 0-3 10-6 0-2-5-5 0-3 17-7 1-2-6-5 0-3 9-6 0-2-5-5 0-4 9-8 0Z" fill="#9be84f"/>',
                  '<circle cx="41" cy="46" r="7" fill="#fff" stroke="#140b38" stroke-width="2"/><circle cx="42.500" cy="46.500" r="3.200" fill="#140b38"/><circle cx="43.600" cy="45.300" r="1.100" fill="#fff"/>', saku=False),
}
BAJU['dingdong'] = piksel()
for n, s in BAJU.items():
    (OUT / f'baju-{n}.svg').write_text(s, 'utf-8')

"""Aset Grup B tema "Gelap Gulita" (awalan b-): menuKiri, panel, kotakGambar, jalur, pemisah, lencana, pesan, progres, latar.

    py -3.12 alat/gelap/gen_b.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from umum import (ANGGUR, BAYANG, COKELAT, DINDING, ISIAN, KERTAS, LILIN, LIS, MENU, PANEL, TINTA, TULANG,
                  api, bayangan, bayangan_bentuk, bayangan_bulat, beludru, bulat, cahaya, damask, elips, enamel,
                  garis, geser, gradien, isi_, jepit, kayu, kertas, kotak, kuningan, lengkung, lg, lilin_batang,
                  lingkar, lis, lubang_kunci, n, paku, poli, rg, segel, serat, simpan, susun, ubin_damask)


def tulis(nama, w, h, *bagian, slice_=None):
    d, i = susun(*bagian)
    simpan('b-' + nama, w, h, i, d, slice_=slice_)


def rata(x, y, w, h, warna, op=1.0, r=0):
    return isi_(kotak(x, y, w, h, r), warna, op)


def tepi(x, y, w, h, r, warna=LIS, t=1.0, op=1.0):
    return garis(kotak(x, y, w, h, r), warna, t, op)


# ============================== latar ==============================
def latar():
    tulis('latar-dinding', 72, 96, rata(0, 0, 72, 96, DINDING), ubin_damask(72, 96, '#201615'))
    # lis dinding di dasar pita atas: rak sempit tempat benda berdiri
    tulis('latar-rel', 40, 14, rata(0, 0, 40, 9, '#2E1F1A'), rata(0, 0, 40, 1.4, LIS, .85), rata(0, 1.4, 40, 1.4, '#B9966F', .28),
          rata(0, 6, 40, 3, '#1A100E'), rata(0, 9, 40, 2, '#4A362F', .7), rata(0, 11, 40, 3, BAYANG, .55))
    # lambri: papan bawah berpanel
    tulis('latar-lambri', 156, 112,
          rata(0, 0, 156, 112, '#1B110F'), rata(0, 0, 156, 3, '#5A4133'), rata(0, 3, 156, 5, '#2B1C18'), rata(0, 8, 156, 2, BAYANG, .7),
          rata(18, 24, 120, 70, '#140C0B'), tepi(18, 24, 120, 70, 2, '#4A352B', 1.4), rata(24, 30, 108, 58, '#1E1311'),
          garis('M24,88 L24,30 L132,30', BAYANG, 2, .6), garis('M24,88 L132,88 L132,30', '#6A4C3A', 1, .5),
          serat(24, 32, 108, 54, 7, .06, .35, 11), rata(0, 101, 156, 2, '#4A352B'), rata(0, 103, 156, 9, '#160E0C'))
    a = random.Random(3)
    papan = [rata(0, 0, 240, 34, '#34231C'), rata(0, 0, 240, 1.6, '#80604A'), rata(0, 1.6, 240, 3, BAYANG, .55)]
    for y in (14, 24):
        papan.append(rata(0, y, 240, 1.2, BAYANG, .75))
    for y0, y1 in ((4, 14), (15, 24), (25, 34)):
        x = a.uniform(20, 220)
        papan += [rata(x, y0, 1.4, y1 - y0, BAYANG, .7), serat(0, y0, 240, y1 - y0, 3.4, .07, .3, y0)]
    tulis('latar-lantai', 240, 34, *papan)

    # bekas pigura yang pernah digantung: persegi sedikit lebih terang, pakunya tertinggal
    tulis('latar-bekas', 64, 82, isi_(elips(32, 46, 28, 34), '#E3D5BC', .045), garis(elips(32, 46, 28, 34), '#000000', 1.6, .35),
          garis('M20,15 L32,5 L44,15', '#8A6E5A', .8, .55), paku(32, 5, 2.2, 'kuningan_kusam'))

    # kursi menghadap dinding: kosong
    k, t = '#54392D', '#2E1E14'
    tulis('latar-kursi', 80, 124,
          isi_(elips(40, 119, 36, 4.5), BAYANG, .65),
          garis('M22,70 L19,104', t, 4.4), garis('M58,70 L61,104', t, 4.4),
          garis('M16,66 L11,118', k, 5.4), garis('M64,66 L69,118', k, 5.4),
          garis('M13,98 L67,98', t, 3),
          gradien('ks', kotak(12, 62, 56, 9, 3), [(0, '#5E4233'), (1, t)]),
          garis('M18,64 L17,10', k, 5.4), garis('M62,64 L63,10', k, 5.4),
          gradien('kp', 'M13,12 C26,0 54,0 67,12 L66,22 C52,14 28,14 14,22 Z', [(0, '#6E4D3B'), (1, k)]),
          garis('M31,18 L32,62', k, 4), garis('M49,18 L48,62', k, 4), garis('M40,16 L40,62', t, 5),
          garis('M17,44 L63,44', t, 3.4), garis('M15,12 C28,2 52,2 65,12', LIS, .9, .8), garis('M63,12 L63,60', LIS, .8, .5))

    # dua pigura kecil
    def pigura_kecil(x, y, w, h, orang):
        b = [bayangan(x=x, y=y, w=w, h=h, r=2, opasitas=.7, kabur=1.6, dx=-2.5, dy=2.5),
             kuningan(f'pk{int(x)}', kotak(x, y, w, h, 2), 'kuningan_kusam'),
             rata(x + 3, y + 3, w - 6, h - 6, '#8F8064'), tepi(x + 3, y + 3, w - 6, h - 6, 0, '#2E2117', 1)]
        cx = x + w / 2
        if orang:
            b += [isi_(elips(cx, y + h * .42, w * .15, h * .15), '#2B1E17'),
                  isi_(f'M{n(x + 5)},{n(y + h - 3.5)} C{n(x + 6)},{n(y + h * .56)} {n(x + w - 6)},{n(y + h * .56)} {n(x + w - 5)},{n(y + h - 3.5)} Z', '#2B1E17')]
        return susun(*b)

    tulis('latar-pigura', 66, 56, pigura_kecil(4, 14, 28, 36, True), pigura_kecil(39, 6, 23, 29, True),
          paku(18, 9, 1.6), garis('M10,15 L18,9 L26,15', '#6A523F', .8))

    tulis('latar-cahaya', 360, 300, cahaya(180, 150, 176, 146, .2, '#C4651F', 18), cahaya(180, 150, 62, 56, .08, '#E8973E', 9))

    # potret oval (72x88): bingkai, isi (badan, kepala menyamping / menghadap depan), kaca
    luar, dalam = elips(36, 46, 33, 40), elips(36, 46, 25.5, 32.5)
    tulis('latar-potret', 72, 88,
          paku(36, 3.6, 2.4), isi_(elips(33, 49, 33, 40), BAYANG, .6),
          kuningan('po', luar, 'kuningan'), garis(elips(36, 46, 29.5, 36.5), '#3E2C18', 1.4, .85),
          garis(elips(36, 46, 30.8, 37.8), '#E9CD93', .7, .7),
          *[bulat(36 + 31 * x, 46 + 38 * y, 2.6, '#D9BC82') for x, y in ((0, -1), (0, 1), (-1, 0), (1, 0))],
          gradien('pd', dalam, [(0, '#C9B994'), (.55, '#A8966F'), (1, '#6E5C40')], .8, 0, .2, 1), garis(dalam, '#2E2117', 1.6))
    bayang = '#221712'
    pot = lambda *b: jepit('pc', dalam, *b)
    # badan (diam): bahu dan kerah
    tulis('latar-badan', 72, 88, pot(
        isi_('M13,80 C13,62 22,55 31,53 C34,55 39,55 42,53 C52,56 60,63 60,80 Z', bayang),
        isi_('M31,53 C33,57 35,60 36,64 C37,60 40,57 42,53 C39,55 34,55 31,53 Z', '#E3D5BC', .85),
        bulat(36, 67, 1.6, '#D9BC82')))
    # kepala menyamping (siluet guntingan, menghadap kiri)
    tulis('latar-kepala', 72, 88, pot(
        isi_('M33,55 C33,51 32.5,49 31,48 C28,48.6 26.2,47.4 27,45.4 C25.6,44.8 25.8,43.4 26.8,42.8 C25.4,42 23.6,41.4 24.6,40.2 '
             'C26.4,38.4 27,37 27.4,35 C27,27 32,22.5 38,22.5 C45,22.5 49.6,28 49,35.5 C48.8,40 47,43.4 44.6,45.4 C43.4,48 43.2,52 44,56 Z', bayang),
        isi_(elips(49.5, 35, 6, 5.6), bayang), garis('M45,31 C47,29 50,29 52,30', '#6E5C40', 1, .8)))
    # menghadap depan: wajah pucat, rambut disanggul, mata dua titik yang menatap lurus
    tulis('latar-depan', 72, 88, pot(
        isi_('M13,80 C13,62 22,55 31,53 C34,55 39,55 42,53 C52,56 60,63 60,80 Z', bayang),
        isi_('M31,53 C33,57 35,60 36,64 C37,60 40,57 42,53 C39,55 34,55 31,53 Z', '#E3D5BC', .85),
        bulat(36, 23, 5.4, bayang), isi_(elips(36, 38, 12.5, 14.5), bayang),
        isi_('M32,48 L40,48 L40.5,55 L31.5,55 Z', '#BFAE88'),
        isi_(elips(36, 40, 8.6, 11.4), '#D9CBA6'), isi_('M27,37 C28,28 34,27 36,30 C38,27 44,28 45,37 C41,33 39,32 36,32.6 C33,32 31,33 27,37 Z', bayang),
        isi_(elips(32.6, 39.4, 1.5, 1.2), bayang), isi_(elips(39.4, 39.4, 1.5, 1.2), bayang),
        garis('M33.8,46.4 C35.2,45.8 36.8,45.8 38.2,46.4', '#5E4A36', .9)))
    tulis('latar-kaca', 72, 88, garis('M46,18.5 C53,23 58,31 59,40', '#FFF2CF', 1.8, .34), garis('M17,62 C19,66 21,69 24,72', '#FFF2CF', 1.2, .18))

    # pintu jauh (64x92): bukaan x 10..54, y 10..86
    O = kotak(10, 10, 44, 78, 1)

    def daun(x0, x1, naik):
        d = poli([(x0, 10), (x1, 10 + naik), (x1, 88 - naik), (x0, 88)])
        b = [gradien('dn', d, [(0, '#4E3529'), (1, '#2E1F19')], 0, 0, 1, 0), garis(d, '#160D0A', 1)]
        w = x1 - x0
        for y0, y1 in ((17, 40), (46, 78)):
            p = poli([(x0 + w * .18, y0), (x1 - w * .18, y0 + naik * .5), (x1 - w * .18, y1 - naik * .5), (x0 + w * .18, y1)])
            b += [isi_(p, '#241713'), garis(p, '#6E4D3B', .8, .8)]
        b += [bulat(x1 - w * .12, 50, 2.3, '#D9BC82'), bulat(x1 - w * .12 - .5, 49.3, .8, '#FBE9BC')]
        return susun(*b)

    tulis('latar-pintu-rapat', 64, 92, rata(10, 10, 44, 78, '#050302'), daun(10, 45, 2),
          garis('M46.2,14 L46.2,84', '#E0A857', 1, .34), rata(46, 86, 8, 2, '#E0A857', .22))
    tulis('latar-pintu-terang', 64, 92,
          gradien('lr', O, [(0, '#8A5A2C'), (.6, '#D69A4C'), (1, '#F0C274')], 0, 0, 0, 1),
          isi_('M24,22 L42,22 L42,66 L24,66 Z', '#B8782F'), isi_('M29,30 L37,30 L37,66 L29,66 Z', '#F6CD84'),
          isi_('M10,88 L24,66 L42,66 L54,88 Z', '#6B4324'), garis('M10,88 L24,66 L24,22 L10,10', '#5A3A20', 1),
          garis('M54,88 L42,66 L42,22 L54,10', '#5A3A20', 1), daun(10, 19, 5))
    tulis('latar-pintu-lebar', 64, 92, rata(10, 10, 44, 78, '#050302'),
          isi_('M20,88 L32,72 L48,72 L54,88 Z', '#2A1B14'), rata(32, 24, 16, 48, '#140C09'), daun(10, 23, 4))
    # mantel tergantung di celah: sekilas seperti orang berdiri (poros ayun di gantungan atas)
    m = 'M33,32 C37,31 40,33 41,36 C46,38 49,42 49.6,50 L52,78 C47,81 44,79 41,80.5 C37,82 33,79 26,80.5 L28.4,50 C28.8,42 30,38 33,36 Z'
    tulis('latar-mantel', 64, 92,
          garis('M37,20 L37,25', '#8A6E5A', 1.2), isi_(elips(37, 27.5, 8.6, 3), '#4C3A34'),
          isi_('M32,27 C32,19.5 42,19.5 42,27 Z', '#4C3A34'), garis('M29,28.4 C33,31 42,31 45.4,28.4', '#8A6E5A', .9, .8),
          gradien('mt', m, [(0, '#2C201D'), (.6, '#453430'), (1, '#5A453D')], 0, 0, 1, 0),
          garis('M48.6,46 L51.6,77', '#A8865A', 1, .75), garis('M36,37 L39,79', '#1A100E', 1.2),
          garis('M33,36 L37,45 L41,36', '#8A6E5A', .9, .8), bulat(40, 52, 1, '#B89B78'), bulat(40.6, 61, 1, '#B89B78'))
    tulis('latar-kusen', 64, 92,
          garis(poli([(6, 92), (6, 6), (58, 6), (58, 92)], False), BAYANG, 9, .5),
          gradien('ka', 'M3,92 L3,3 L61,3 L61,92 L54,92 L54,10 L10,10 L10,92 Z', [(0, '#3A2721'), (1, '#5A3E30')], 0, 1, 1, 0),
          garis('M3,92 L3,3 L61,3 L61,92', LIS, 1.2), garis('M10,88 L10,10 L54,10 L54,88', '#120A09', 1.4),
          rata(1, 0, 62, 3.4, '#4A352B'), garis('M1,.6 L63,.6', LIS, 1), rata(3, 88, 58, 4, '#3A2721'), garis('M4,88.5 L60,88.5', LIS, .8, .7))

    # jam lemari (34x92) tanpa bandul
    tulis('latar-jam', 34, 92,
          isi_(elips(15, 90, 17, 2.4), BAYANG, .6),
          gradien('jb', lengkung(4, 4, 26, 26, 5), [(0, '#2E1F19'), (1, '#5A3E30')], 0, 1, 1, 0),
          garis(lengkung(4, 4, 26, 26, 5), LIS, 1), bulat(17, 18, 9.4, '#3E2C18'), bulat(17, 18, 8.2, '#D9CBA6'),
          *[bulat(17 + 6.4 * x, 18 + 6.4 * y, .7, '#3A2A1C') for x, y in ((0, -1), (1, 0), (0, 1), (-1, 0))],
          garis('M17,18 L17,13', '#231A16', 1.1), garis('M17,18 L20.6,20', '#231A16', 1.3), bulat(17, 18, 1.2, '#231A16'),
          gradien('jt', kotak(7, 30, 20, 46, 1), [(0, '#2E1F19'), (1, '#4E3529')], 0, 1, 1, 0), tepi(7, 30, 20, 46, 1, '#6A523F', 1),
          rata(11, 36, 12, 36, '#0D0807', 1, 5), tepi(11, 36, 12, 36, 5, LIS, .9),
          gradien('jk', kotak(3, 76, 28, 14, 1.4), [(0, '#3A2721'), (1, '#5A3E30')], 0, 1, 1, 0), tepi(3, 76, 28, 14, 1.4, LIS, .9),
          paku(17, 2.6, 2))
    tulis('latar-bandul', 34, 92, garis('M17,38 L17,62', '#B89B78', 1), bulat(17, 64.5, 4, '#A8865A'), bulat(18.2, 63.4, 1.4, '#F0D9A8'))

    # jendela lengkung dengan bulan gading (suasana sepi)
    j = lengkung(5, 8, 38, 54, 10, 1)
    tulis('latar-jendela', 48, 68,
          gradien('jl', j, [(0, '#3A2E24'), (1, '#1E1612')]), jepit('jc', j, bulat(28, 24, 14, '#E3D5BC', .08), bulat(28, 24, 11, '#E3D5BC', .1),
                                                                    bulat(28, 24, 8.4, '#EFE2C4'), bulat(25.6, 22, 2, '#CBBB97'), bulat(30.6, 27, 1.4, '#CBBB97'),
                                                                    garis('M2,46 C14,40 20,44 24,34 M15,42 C16,36 12,33 13,28', '#0D0807', 1.6)),
          garis('M24,4 L24,62 M5,38 L43,38', '#4A352B', 2.6), garis(j, '#5A3E30', 4), garis(j, LIS, 1.2),
          rata(1, 61, 46, 5, '#4A352B', 1, 1), garis('M2,61.5 L46,61.5', LIS, 1))

    # lilin dengan tempat kuningan (40x64); ujung sumbu di (21,20)
    piring = 'M5,56 C5,52.6 35,52.6 35,56 C35,62 28,63.4 20,63.4 C12,63.4 5,62 5,56 Z'
    batang = 'M15,56 C18,52 18,50 17,48 C15,46 15,44 17,43 L23,43 C25,44 25,46 23,48 C22,50 22,52 25,56 Z'
    tulis('latar-lilin', 40, 64,
          isi_(elips(16, 61, 17, 3), BAYANG, .6),
          garis('M33,55 C41,52 40,62 31,60', '#A8865A', 2.2),
          kuningan('lp', piring), garis('M7,55 C12,57.6 28,57.6 33,55', '#F0D9A8', .9, .85),
          kuningan('lb', batang), kuningan('lm', elips(20, 43, 8, 2.4)),
          lilin_batang('lw', 15, 22, 10, 21))
    tulis('latar-api', 12, 20, api('ap', 6, 19, 17))
    tulis('latar-halo', 30, 30, cahaya(15, 15, 14, 14, .5, '#F6CD84', 8))
    tulis('latar-asap', 20, 40, garis('M10,38 C4,30 16,26 10,18 C6,12 13,8 11,2', '#B5A591', 2.4, .22),
          garis('M10,38 C4,30 16,26 10,18 C6,12 13,8 11,2', '#E3D5BC', 1, .4))
    sayap = 'M14,5 C11,6 7,7 1,13 C4,15 8,15 11,13 C11,16 13,17 14,17 C15,17 17,16 17,13 C20,15 24,15 27,13 C21,7 17,6 14,5 Z'
    tulis('latar-ngengat', 28, 20,
          isi_(sayap, '#7C6852'), garis(sayap, '#B59C7A', .6, .7), garis('M13,7 L5,12.6 M15,7 L23,12.6 M13,9 L9,13 M15,9 L19,13', '#3A2A1C', .8, .9),
          isi_(elips(14, 10.6, 1.8, 5.6), '#2F2218'), garis('M13,5.6 C11,3 10,2.4 8.6,2.2 M15,5.6 C17,3 18,2.4 19.4,2.2', '#CBBB9B', .7))

    tulis('latar-redup', 16, 16, rata(0, 0, 16, 16, '#050302'))
    tulis('latar-hangat', 16, 16, rata(0, 0, 16, 16, '#D9782E'))


# ============================== menu kiri ==============================
def bentuk_ikon(nama, w, aksen):
    g = lambda d, t=1.7: garis(d, w, t)
    o = lambda cx, cy, r, t=1.7: garis(lingkar(cx, cy, r), w, t)
    K = lambda x, y, a, b, r=1.5: g(kotak(x, y, a, b, r))
    return {
        'beranda': [g('M3,10.5 L11,3.5 L19,10.5'), g('M5.5,9 L5.5,18.5 L16.5,18.5 L16.5,9'), g('M9.5,18 L9.5,13 L12.5,13 L12.5,18')],
        'antrian': [g('M7,5 L19,5'), g('M7,11 L19,11'), g('M7,17 L19,17'), *[bulat(3.2, y, 1.5, aksen) for y in (5, 11, 17)]],
        'pola': [g('M8,3.5 C9,6 13,6 14,3.5 L19,6 L17.5,10 L15.5,9.4 L15.5,18.5 L6.5,18.5 L6.5,9.4 L4.5,10 L3,6 Z')],
        'mockup': [K(3, 4, 16, 14, 2), o(8, 9, 1.6, 1.4), g('M4,17 L10,12 L13,15 L15.5,12.5 L19,16', 1.4)],
        'po': [K(3.5, 5, 15, 13.5), g('M3.5,9.5 L18.5,9.5'), g('M7.5,3 L7.5,6.5 M14.5,3 L14.5,6.5'), g('M8,14 L10.3,16 L14,12', 1.5)],
        'vector': [g('M4.5,17 C6,8 12,5 17.5,5', 1.5), K(2.5, 15.5, 4, 4, .5), K(15.5, 3, 4, 4, .5), o(8.6, 9, 1.4, 1.3)],
        'upscale': [K(3, 9, 10, 10), g('M11,3.5 L18.5,3.5 L18.5,11'), g('M18,4 L12,10')],
        'konversi': [g('M4,8 L17,8 L13.5,4.5'), g('M18,14 L5,14 L8.5,17.5')],
        'toko': [g('M4,9.5 L4,18.5 L18,18.5 L18,9.5'), g('M3,8.5 L5,3.5 L17,3.5 L19,8.5 C17,11 15,11 13.7,8.8 C12.4,11 9.6,11 8.3,8.8 C7,11 5,11 3,8.5 Z', 1.5), g('M9,18 L9,13.5 L13,13.5 L13,18', 1.5)],
        'tampilan': [o(11, 11, 4), g('M11,2.5 L11,4.5 M11,17.5 L11,19.5 M2.5,11 L4.5,11 M17.5,11 L19.5,11 M5,5 L6.4,6.4 M15.6,15.6 L17,17 M17,5 L15.6,6.4 M6.4,15.6 L5,17', 1.5)],
        'lapor': [g('M3.5,5.5 C3.5,4 4.5,3.5 6,3.5 L16,3.5 C17.5,3.5 18.5,4 18.5,5.5 L18.5,12.5 C18.5,14 17.5,14.5 16,14.5 L10,14.5 L6,18.5 L6.5,14.5 L6,14.5 C4.5,14.5 3.5,14 3.5,12.5 Z'), g('M7.5,7.5 L14.5,7.5 M7.5,10.5 L12,10.5', 1.4)],
        'tentang': [o(11, 11, 8), g('M11,10 L11,15'), bulat(11, 7, 1.2, aksen)],
    }[nama]


def butir(nama, x, w, isi, pinggir, op=1.0, tebal=1.0, kilau=0, kolam=0):
    """plat butir menu 206x48 / ciut 56x48; badan y 3..39"""
    b = []
    if isi:
        b.append(rata(x, 3, w, 36, isi, op, 6))
    if kolam:
        b.append(jepit(nama.replace('-', ''), kotak(x, 3, w, 36, 6), cahaya(x + w * .78, 21, w * .8, 34, kolam, LILIN, 9)))
    if kilau:
        b.append(garis(f'M{n(x + 7)},4.6 L{n(x + w - 7)},4.6', '#E9CD93', 1, kilau))
    if pinggir:
        b.append(tepi(x, 3, w, 36, 6, pinggir, tebal))
    tulis(nama, x * 2 + w, 48, *b)


def menu():
    for nama in ('beranda', 'antrian', 'pola', 'mockup', 'po', 'vector', 'upscale', 'konversi', 'toko', 'tampilan', 'lapor', 'tentang'):
        tulis(f'ikon-{nama}-terang', 22, 22, *bentuk_ikon(nama, TULANG, '#CDB48C'))
        tulis(f'ikon-{nama}-gelap', 22, 22, *bentuk_ikon(nama, LILIN, '#F6CD84'))
    a = random.Random(9)
    k = [rata(0, 0, 232, 96, MENU), serat(0, 0, 232, 96, 9, .035, .2, 5)]
    for x in (7, 224):
        k += [rata(x, 0, 1.2, 96, BAYANG, .6), rata(x + 1.2, 0, 1, 96, '#C99C74', .07)]
    tulis('menu-kayu', 232, 96, *k)
    tulis('menu-tepi', 10, 32, rata(0, 0, 4, 32, BAYANG, .35), rata(4, 0, 4, 32, '#3A2821'), rata(4, 0, 1.2, 32, LIS), rata(8, 0, 2, 32, BAYANG, .8))
    tulis('menu-alur', 24, 4, rata(0, .6, 24, 1.2, BAYANG, .8), rata(0, 2, 24, 1, LIS, .75))
    for nama, isi, ln, pinggir in (('diam', None, TULANG, LIS), ('sentuh', COKELAT, '#FBE9BC', LILIN), ('tekan', '#140C0B', TULANG, LILIN), ('fokus', None, None, None)):
        if nama == 'fokus':
            tulis('menu-ciut-fokus', 34, 36, tepi(1.2, 2.2, 31.6, 31.6, 8, LILIN, 1.8))
            continue
        dy = 1 if nama == 'tekan' else 0
        tulis(f'menu-ciut-{nama}', 34, 36, rata(3, 4 + dy, 28, 28, isi or '#2A1C18', 1, 6), tepi(3, 4 + dy, 28, 28, 6, pinggir, 1),
              garis(f'M17.5,{12 + dy} L12,{18 + dy} L17.5,{24 + dy} M23.5,{12 + dy} L18,{18 + dy} L23.5,{24 + dy}', ln, 2))
    for awal, x, w in (('menu-tombol', 3, 200), ('menu-ciutombol', 3, 50)):
        butir(awal + '-sentuh', x, w, '#2F201B', '#4A362F', kolam=.14)
        butir(awal + '-tekan', x, w, '#150D0B', '#6A523F', kolam=.07)
        butir(awal + '-aktif', x, w, '#3D2A23', LIS, kilau=.35, kolam=.16, tebal=1.2)
        butir(awal + '-fokus', x, w, None, LILIN, tebal=2)
    # lilin penanda (34x30): tempat lilin kuningan berpuntung; ujung sumbu di (17,15)
    piring = 'M6,25 C6,22.6 28,22.6 28,25 C28,28.6 23,29.4 17,29.4 C11,29.4 6,28.6 6,25 Z'
    tulis('menu-tatakan', 34, 30, isi_(elips(15, 28, 13, 2), BAYANG, .6), garis('M26,24.6 C32,22 33,29 25,27.6', '#A8865A', 1.6),
          kuningan('tk', piring), garis('M8,24.6 C12,26.4 22,26.4 26,24.6', '#F0D9A8', .7, .9), lilin_batang('tw', 13, 16.6, 8, 8))
    tulis('menu-api', 12, 16, api('ma', 6, 15, 13.5))
    tulis('menu-logo', 16, 16, kuningan('lg', kotak(1, 1, 14, 14, 3)), lubang_kunci(8, 6, 8.6))
    tulis('menu-papan', 40, 18, kuningan('pp', kotak(1, 1, 38, 15.4, 3), 'kuningan'), tepi(2.6, 2.6, 34.8, 12.2, 2, '#3E2C18', .7, .7),
          bulat(5.4, 8.7, 1.1, '#3E2C18'), bulat(34.6, 8.7, 1.1, '#3E2C18'), slice_='6 10 6 10')


# ============================== panel ==============================
def panel():
    """72x76, badan x 8..64 y 8..66; irisan 24 24 28 24"""
    def rangka(pid):
        return [bayangan(x=8, y=8, w=56, h=58, r=8, opasitas=.62, kabur=2.6, dx=-2, dy=4),
                rata(8, 8, 56, 58, PANEL, 1, 8)]

    def sudut():
        return [b for x, y in ((14.5, 14.5), (57.5, 14.5), (14.5, 59.5), (57.5, 59.5)) for b in (paku(x, y, 1.9, 'kuningan_kusam'),)]

    lis_luar = [tepi(8, 8, 56, 58, 8, LIS, 1.3), garis('M17,9.6 L55,9.6', '#D9BC82', .9, .3)]
    tulis('panel-kayu', 72, 76, *rangka('a'), *lis_luar, tepi(11.5, 11.5, 49, 51, 5, '#4F3A32', 1), *sudut(), slice_='24 24 28 24')
    tulis('panel-layar', 72, 76, *rangka('b'), rata(13, 13, 46, 48, '#2F2C2A', 1, 4), tepi(13, 13, 46, 48, 4, '#55463D', 1), *lis_luar,
          paku(12, 37, 0.01), slice_='24 24 28 24')
    # hiasan puncak panel: pelat kuningan kecil berpaku dua
    tulis('panel-takik', 22, 10, bayangan(x=2, y=2, w=18, h=5, r=2, opasitas=.5, kabur=1, dx=-.8, dy=1.2),
          kuningan('tk', kotak(1.5, 1.5, 19, 6, 2)), bulat(5, 4.5, 1, '#3E2C18'), bulat(17, 4.5, 1, '#3E2C18'))
    tulis('pemisah', 40, 14, rata(0, 5.6, 40, 1.2, BAYANG, .75), rata(0, 7, 40, 1.2, LIS, .85))
    tulis('pemisah-paku', 14, 14, paku(7, 7, 3.2))


# ============================== kotak gambar ==============================
def kotak_gambar():
    for nama, ln, isi, kayu_, dy in (('diam', LIS, '#4E2025', '#3A2721', 0), ('sentuh', '#D9BC82', '#62272D', '#4A342A', 0),
                                     ('tekan', '#A8865A', '#3C181C', '#2A1B17', 1)):
        tulis(f'simpai-{nama}', 64, 64,
              bayangan(x=2, y=2, w=60, h=58, r=8, opasitas=.5, kabur=1.2, dx=-1, dy=2),
              rata(2, 2 + dy, 60, 58, kayu_, 1, 8), tepi(2, 2 + dy, 60, 58, 8, ln, 1.4),
              rata(8, 8 + dy, 48, 46, isi, 1, 4), tepi(8, 8 + dy, 48, 46, 4, '#1A0A0C', 1.6), tepi(9.4, 9.4 + dy, 45.2, 43.2, 3, '#8A3A3E', .8, .8),
              *[paku(x, y + dy, 1.5, 'kuningan') for x, y in ((5.2, 5.2), (58.8, 5.2), (5.2, 56.8), (58.8, 56.8))],
              slice_='26 26 26 26')
    a = random.Random(2)
    bulu = []
    for _ in range(150):
        x, y = a.uniform(1, 47), a.uniform(1, 47)
        warna, op = a.choice((('#C9777A', .13), (BAYANG, .28)))
        bulu.append(garis(f'M{n(x)},{n(y)} L{n(x + .9)},{n(y - .7)}', warna, .8, op))
    tulis('simpai-anyam', 48, 48, *bulu)
    tulis('simpai-sekrup', 30, 18, bayangan(x=7, y=3, w=16, h=11, r=3, opasitas=.55, kabur=1, dx=-1, dy=1.6),
          kuningan('gs', kotak(7, 2, 16, 11, 3)), bulat(15, 7.5, 3, '#3E2C18'), bulat(15, 7.5, 1.6, '#D9BC82'),
          garis('M12,13 L12,15.5 M18,13 L18,15.5', '#A8865A', 2))
    # sesudah terisi: bingkai netral abu, tanpa warna tema yang menipu
    tulis('kotak-bingkai', 40, 40, rata(1, 1, 38, 38, '#2F2C2A', 1, 6), tepi(1, 1, 38, 38, 6, LIS, 1.3), slice_='12 12 12 12')
    tulis('kotak-fokus', 64, 64, tepi(1.2, 1.2, 61.6, 61.6, 10, LILIN, 2.2), slice_='26 26 26 26')
    # ikon: potret oval kosong bertanda tambah
    tulis('kotak-ikon', 60, 60,
          paku(30, 3.4, 2), isi_(elips(28.5, 34, 22, 26), BAYANG, .45),
          kuningan('ki', elips(30, 32, 22, 26)), gradien('kd', elips(30, 32, 16.5, 20.5), [(0, '#2A1114'), (1, '#4E2025')]),
          garis(elips(30, 32, 16.5, 20.5), '#3E2C18', 1.2), garis(elips(30, 32, 19.6, 23.6), '#F0D9A8', .7, .7),
          garis('M30,23 L30,41 M21,32 L39,32', TULANG, 3.4))
    tulis('kotak-jarum', 44, 20, *[b for x, t in ((8, 12), (22, 17), (36, 12)) for b in (cahaya(x, 11, 9, 9, .3, '#F6CD84', 5), api(f'ja{x}', x, 18, t))])


# ============================== jalur, lencana, pesan ==============================
def lain():
    tulis('jalur', 36, 31, rata(1, 2, 34, 27, ISIAN, 1, 4), tepi(1, 2, 34, 27, 4, LIS, 1.2),
          rata(2, 3, 8, 25, '#2A1C18', 1, 3), bulat(6, 15.5, 2.4, '#D9BC82'), bulat(6, 15.5, 1, '#3E2C18'), slice_='10 10 10 10')
    tulis('jalur-cetak', 12, 3, rata(0, 1, 6, 1, LIS, .55))
    tulis('lencana', 40, 28, kuningan('ln', 'M7,3 L33,3 L39,14 L33,25 L7,25 L1,14 Z'),
          garis('M8,5.4 L32,5.4 L36.4,14 L32,22.6 L8,22.6 L3.6,14 Z', '#3E2C18', .8, .7),
          rata(9, 6.4, 22, 15.2, '#D9BC82', .75), slice_='10 12 10 12')
    for nama, ln, garis_atas in (('biasa', LIS, '#4A362F'), ('masalah', '#E2968A', '#6B292E')):
        tulis(f'pesan-{nama}', 48, 48, rata(1, 1, 46, 46, ISIAN, 1, 7), tepi(1, 1, 46, 46, 7, ln, 1.3),
              tepi(4, 4, 40, 40, 4, garis_atas, 1), slice_='16 16 8 16')
        tulis(f'pesan-gerigi-{nama}', 14, 9, rata(0, 3, 14, 3, BAYANG, .22))
    tulis('pesan-segel', 34, 30, segel('sg', 17, 15, 11.5), lubang_kunci(17, 12.6, 8, '#2C0E11'))
    tulis('pesan-kusut', 34, 30, segel('sr', 17, 15, 12.5),
          garis('M19,2 L15,10 L20,15 L14,21 L17,28', '#140708', 3), garis('M19,2 L15,10 L20,15 L14,21 L17,28', '#E2968A', .9, .9))
    tulis('pesan-remah', 14, 32, *[isi_(poli(t), '#8A3A3E') for t in ([(4, 8), (8, 6), (9, 10), (5, 12)], [(7, 18), (11, 19), (9, 23)], [(2, 24), (5, 26), (3, 29), (1, 27)])])


# ============================== progres ==============================
def progres():
    tulis('progres-papan', 270, 34,
          bayangan(x=8, y=4, w=254, h=18, r=5, opasitas=.55, kabur=2, dx=-1.5, dy=3),
          kayu('pp', 8, 4, 254, 20, 5, 'kayu', 6, 4, LIS),
          paku(17, 12, 2.4), paku(253, 12, 2.4))
    for i, h in enumerate((56, 68, 50, 62), 1):
        y = 90 - h
        piring = 'M3,92 C3,89 33,89 33,92 C33,97 27,98.6 18,98.6 C9,98.6 3,97 3,92 Z'
        tulis(f'progres-batang-{i}', 36, 100, isi_(elips(16, 97, 16, 2.4), BAYANG, .65),
              kuningan(f'pr{i}', piring), garis('M5,91.4 C10,94 26,94 31,91.4', '#F0D9A8', .8, .85),
              lilin_batang(f'pw{i}', 11.5, y, 13, h + 1))
    tulis('progres-halo', 70, 70, cahaya(35, 35, 34, 34, .28, '#D9842F', 16))


if __name__ == '__main__':
    latar(); menu(); panel(); kotak_gambar(); lain(); progres()
    print('ok', len(list((Path(__file__).resolve().parents[2] / 'desain-tema/gelap/aset').glob('b-*.svg'))), 'aset b-*')

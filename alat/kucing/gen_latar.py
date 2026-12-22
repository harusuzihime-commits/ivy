# -*- coding: utf-8 -*-
"""Aset latar "Rumah Kucing": aset/latar-*.svg (ruangan berlapis + geng kucing).
Kepala dan mata memakai bentuk keluarga dari kucing.py. Jalankan: py -3.12 gen_latar.py"""
import sys, math, random
sys.dont_write_bytecode = True
import kucing as K
from umum import simpan as _simpan, rg as _rg, lg as _lg, blur
R = random.Random(7)

def lg(i, stops, x1=0, y1=0, x2=0, y2=1, user=False):   # bawaan: tegak
    return _lg(i, stops, x1, y1, x2, y2, 'gradientUnits="userSpaceOnUse"' if user else '')
def rg(i, stops, cx=.36, cy=.3, r=.75, user=False):
    return _rg(i, stops, cx, cy, r, 'gradientUnits="userSpaceOnUse"' if user else '')
def bintik(x0, y0, w, h, warna, n, p, l, op, sd, lengkung=0):
    """butiran/serat vektor: ribuan goresan pendek dalam satu path (ringan, tanpa feTurbulence)"""
    r = random.Random(sd); d = ''
    for _ in range(n):
        u = r.uniform(.4, 1)
        d += f'M{r.uniform(x0, x0+w-p):.0f},{r.uniform(y0, y0+h):.1f}q{p*u/2:.1f},{r.uniform(-lengkung, lengkung):.1f} {p*u:.1f},0'
    return f'<path d="{d}" fill="none" stroke="{warna}" stroke-width="{l}" stroke-linecap="round" opacity="{op}"/>'
MELAR = ('dinding', 'cahaya', 'lantai', 'permadani', 'daun', 'tirai-kiri', 'tirai-kanan')   # dilar mengikuti jendela
def save(n, w, h, defs, body):
    _simpan('latar-' + n, w, h, body, defs)
    if n in MELAR:
        f = K.ASET + 'latar-' + n + '.svg'; s = open(f, encoding='utf-8').read()
        open(f, 'w', encoding='utf-8', newline='\n').write(s.replace('<svg ', '<svg preserveAspectRatio="none" ', 1))
def P(p): return 'M' + 'L'.join(f'{x:.1f},{y:.1f}' for x, y in p) + 'Z'
def el(cx, cy, rx, ry, fill, extra=''): return f'<ellipse cx="{cx:.1f}" cy="{cy:.1f}" rx="{rx:.1f}" ry="{ry:.1f}" fill="{fill}" {extra}/>'
def path(d, fill, extra=''): return f'<path d="{d}" fill="{fill}" {extra}/>'
def line(d, c, w, extra=''): return f'<path d="{d}" fill="none" stroke="{c}" stroke-width="{w:.2f}" stroke-linecap="round" {extra}/>'
def daun(x, y, l, a, fill, extra=''):
    return (f'<g transform="translate({x:.1f} {y:.1f}) rotate({a:.0f})">'
            + path(f'M0,0C{l*.28},{-l*.3} {l*.75},{-l*.26} {l},0C{l*.75},{l*.26} {l*.28},{l*.3} 0,0Z', fill, extra) + '</g>')
def bez(p, t):
    u = 1 - t
    return [sum(c * p[j][q] for j, c in enumerate((u**3, 3*u*u*t, 3*u*t*t, t**3))) for q in (0, 1)]
def bola(x, y, r, c0, c1, c2, i):
    g = rg(f'bg{i}', [(0, c0), (.55, c1), (1, c2)]) + f'<clipPath id="bc{i}">{el(x, y, r, r, "#000")}</clipPath>'
    b = el(x+r*.35, y+r*.9, r*1.15, r*.26, '#1A0B10', 'opacity=".4" filter="url(#s2)"') + el(x, y, r, r, f'url(#bg{i})') + f'<g clip-path="url(#bc{i})">'
    for k in range(-6, 7):
        o = k*r*.3
        b += line(f'M{x-r},{y+o*.9:.1f}Q{x},{y+o+r*.55:.1f} {x+r},{y+o*.6-r*.3:.1f}', c0 if k % 2 else c2, max(1, r*.09), 'opacity=".75"')
    b += el(x+r*.45, y+r*.45, r, r*.8, '#2b0a12', 'opacity=".28" filter="url(#s2)"') + '</g>' + el(x-r*.4, y-r*.45, r*.3, r*.2, '#fff', 'opacity=".4" filter="url(#s2)"')
    return g, b

# =============== ruangan ===============
def ruang():
    d = lg('w', [(0,'#1C4A4B'),(.14,'#245A58'),(.42,'#357A76'),(.75,'#3F8781'),(1,'#2F6E6B')])
    d += rg('hangat', [(0,'#C9B57A',.42),(.55,'#8FA87C',.16),(1,'#3C8580',0)], 330, 430, 720, True)
    d += rg('gelap', [(0,'#0F2D33',.55),(1,'#0F2D33',0)], 420, 0, 620, True)
    d += lg('kanan', [(0,'#0F3236',0),(1,'#0F3236',.45)], 900, 0, 1600, 0, True)
    d += lg('sisi', [(0,'#163F42',.7),(1,'#163F42',.25)], 0, 0, 1, 0)
    d += (rg('bt', [(0,'#9FD0C4',1),(.5,'#9FD0C4',.6),(1,'#9FD0C4',0)], .5,.5,.5) + rg('bg', [(0,'#0E3A3D',1),(.5,'#0E3A3D',.6),(1,'#0E3A3D',0)], .5,.5,.5)
          + lg('kaki', [(0,'#0B2528',0),(.45,'#0B2528',.4),(1,'#0B2528',.4)]) + lg('sudut', [(0,'#0D2E31',0),(.5,'#0D2E31',.4),(.62,'#9ED2C6',.3),(1,'#9ED2C6',0)], 0,0,1,0))
    b = '<rect width="1600" height="1000" fill="url(#w)"/><rect width="1600" height="1000" fill="url(#hangat)"/>'
    for i in range(90):    # belang plester: gumpalan terang-gelap buram
        b += el(R.uniform(0,1600), R.uniform(60,720), R.uniform(45,140), R.uniform(24,66), R.choice(['url(#bt)','url(#bg)']), f'opacity="{R.uniform(.07,.15):.2f}"')
    b += bintik(0,0,1600,760,'#CDEBDD',4200,2,1.7,.13,31) + bintik(0,0,1600,760,'#0E3A3D',4200,2,1.9,.16,32)
    for i in range(150):   # sapuan sendok plester
        x, y, l, k = R.uniform(0,1600), R.uniform(110,740), R.uniform(18,60), R.uniform(-14,14)
        b += line(f'M{x:.0f},{y:.0f}q{l/2:.0f},{-abs(k):.0f} {l:.0f},{k/3:.0f}', '#BFE3D6', R.uniform(1.2,2.6), f'opacity="{R.uniform(.05,.12):.2f}"')
        b += line(f'M{x:.0f},{y+2.5:.0f}q{l/2:.0f},{-abs(k):.0f} {l:.0f},{k/3:.0f}', '#0F3A3D', 1.4, f'opacity="{R.uniform(.05,.11):.2f}"')
    b += '<rect width="1600" height="780" fill="url(#gelap)"/><rect width="1600" height="780" fill="url(#kanan)"/>'
    b += path('M0,0H92V760H0Z','url(#sisi)') + '<rect x="78" y="0" width="24" height="750" fill="url(#sudut)"/>'
    b += '<rect y="680" width="1600" height="100" fill="url(#kaki)"/>'
    save('dinding', 1600, 1000, d, b)

    d = blur('s',5) + blur('s2',26) + lg('c', [(0,'#FFF1BE',.64),(.55,'#F6E3A6',.54),(1,'#F2D592',.48)], 430,190,1000,750, True)
    d += lg('sh', [(0,'#FFE7A8',.2),(1,'#FFE7A8',.02)], 0,100,900,700, True)
    panes = [[(430,190),(524,190),(706,375),(706,628),(430,348)], [(556,190),(642,190),(1012,566),(1012,686),(736,406),(736,373)],
             [(430,382),(706,662),(706,752),(668,752),(430,510)], [(736,436),(1012,716),(1012,752),(736,752)]]
    b = ''.join(path(f'M0,{40+i*11}L640,{190+i*5}L{1012-i*7},{570+i*3}L{800-i*13},{752-i*6}L0,{460-i*17}Z','url(#sh)','opacity=".15"') for i in range(8))
    b += '<g filter="url(#s2)" opacity=".3">' + ''.join(path(P(p),'#FBE6A6') for p in panes) + '</g>'
    b += '<g filter="url(#s)">' + ''.join(path(P(p),'url(#c)') for p in panes) + '</g>'
    b += '<clipPath id="pn">' + ''.join(f'<path d="{P(p)}"/>' for p in panes) + '</clipPath><g clip-path="url(#pn)">' + bintik(430,190,590,565,'#FFFDF0',1500,2.5,2,.35,41) + bintik(430,190,590,565,'#C9A86A',900,2,1.8,.18,42) + '</g>'
    save('cahaya', 1600, 1000, d, b)

    # bayangan daun: warna dinding, jadi hanya terbaca sebagai bayangan di dalam sinar
    d = blur('s',3.2); b = '<g filter="url(#s)" opacity=".62">'
    for br in ([(20,30),(90,80),(170,108),(240,150)], [(40,10),(130,30),(200,52),(285,62)], [(10,80),(50,150),(100,200),(120,262)]):
        b += line(f'M{br[0][0]},{br[0][1]}C{br[1][0]},{br[1][1]} {br[2][0]},{br[2][1]} {br[3][0]},{br[3][1]}','#43847A',4)
        for i in range(11):
            x, y = bez(br, i/11+.08)
            b += daun(x, y, R.uniform(26,44), R.uniform(-30,110)+(120 if i % 2 else 0), '#43847A')
    save('daun', 320, 300, d, b+'</g>')

    F, VX, VY = 745, 800, 230
    d = lg('dasar', [(0,'#6B3420'),(.4,'#7D4026'),(1,'#4A2417')], 0,F,0,1000, True) + lg('sinar', [(0,'#FFD9A0',.82),(.6,'#FFC585',.62),(1,'#FFB877',.42)], 0,F,0,1000, True)
    d += rg('vin', [(0,'#1A0B08',0),(.6,'#1A0B08',.08),(1,'#1A0B08',.6)], 720,840,900, True) + lg('skirt', [(0,'#E6B87C'),(.3,'#B77F49'),(1,'#70452A')])
    d += blur('s',3.5)
    fx = lambda xb, y: VX + (xb-VX)*(y-VY)/(1000-VY)
    b = f'<rect y="{F}" width="1600" height="{1000-F}" fill="url(#dasar)"/>'
    xs = list(range(-900, 2600, 82))
    for x0, x1 in zip(xs, xs[1:]):
        y = F
        while y < 1000:
            y2 = min(1000, y+R.uniform(50,190))
            q = [(fx(x0,y),y), (fx(x1,y),y), (fx(x1,y2),y2), (fx(x0,y2),y2)]
            b += path(P(q), R.choice(['#8E4A2B','#7A3D24','#9A5531','#6C331F','#85442A','#A25D36']))
            b += line(f'M{q[0][0]:.1f},{y:.1f}L{q[1][0]:.1f},{y:.1f}','#2E140C',1.6,'opacity=".75"') + line(f'M{q[0][0]+1:.1f},{y+1.8:.1f}L{q[1][0]-1:.1f},{y+1.8:.1f}','#E0A070',1,'opacity=".3"')
            y = y2
        b += line(f'M{fx(x0,F):.1f},{F}L{fx(x0,1000):.1f},1000','#2E140C',2,'opacity=".8"') + line(f'M{fx(x0,F)+2:.1f},{F}L{fx(x0,1000)+3:.1f},1000','#E7A876',1.1,'opacity=".34"')
    b += bintik(0,F,1600,1000-F,'#E9B07C',1500,34,1,.16,51,2) + bintik(0,F,1600,1000-F,'#2E140C',1300,28,1,.2,52,2)
    for q in ([(650,F),(800,F),(520,1000),(300,1000)], [(832,F),(1036,F),(770,1000),(560,1000)]):
        b += path(P(q),'url(#sinar)','filter="url(#s)"')
    b += path('M560,834L1000,824L988,842L540,854Z','#5A2A18','opacity=".45" filter="url(#s)"')
    for x0 in xs: b += line(f'M{fx(x0,F):.1f},{F}L{fx(x0,1000):.1f},1000','#3A190E',1.2,'opacity=".35"')
    b += f'<rect y="{F}" width="1600" height="{1000-F}" fill="url(#vin)"/><rect x="-10" y="{F}" width="1620" height="10" fill="#1A0B08" opacity=".5" filter="url(#s)"/>'
    b += f'<rect x="0" y="{F-20}" width="1600" height="22" fill="url(#skirt)"/>' + line(f'M0,{F-19}H1600','#FFE0AE',2,'opacity=".7"') + line(f'M0,{F-12}H1600','#6A4024',1.5,'opacity=".6"')
    save('lantai', 1600, 1000, d, b)

    d = blur('s',7) + blur('s2',2) + rg('rug', [(0,'#FFF0DA'),(.6,'#F3D9BE'),(1,'#D9AE93')], .34,.3,.85)
    b = el(838,906,452,76,'#1A0B08','opacity=".48" filter="url(#s)"') + el(820,897,446,76,'#B65A6C') + el(820,892,446,76,'url(#rug)')
    for rx, ry, c, w in ((420,69,'#C4637A',11),(385,62,'#F29AA8',6),(330,52,'#3C8580',8),(300,46,'#E9B43C',3),(190,28,'#F29AA8',9)):
        b += el(820,892,rx,ry,'none',f'stroke="{c}" stroke-width="{w}" opacity=".85"') + el(820,892,rx,ry,'none','stroke="#fff6ea" stroke-width="1.4" stroke-dasharray="3 7" opacity=".7"')
    for k in range(90):
        a = k/90*2*math.pi; x = 820+446*math.cos(a); y = 892+76*math.sin(a)
        b += line(f'M{x:.1f},{y:.1f}l{math.cos(a)*13:.1f},{math.sin(a)*7+3:.1f}','#EFD3B8',2.4)
    b += '<clipPath id="wl"><ellipse cx="820" cy="892" rx="446" ry="76"/></clipPath><g clip-path="url(#wl)">' + bintik(374,816,892,152,'#8a5238',2600,3,1.3,.22,61) + bintik(374,816,892,152,'#FFFDF5',1800,3,1.3,.35,62) + '</g>'
    b += el(560,880,190,34,'#FFE7A8','opacity=".35" filter="url(#s)"')
    dd, bb = bola(1330,880,34,'#FF8A72','#E2483D','#9C241E',1); d += dd
    b += line('M1314,904C1270,931 1215,891 1170,924S1090,946 1050,922','#E2483D',3.6) + bb
    d += lg('mk', [(0,'#FFFDF6'),(.45,'#E9B43C'),(1,'#A8741A')], 0,0,1,1)
    b += el(1452,915,66,13,'#1A0B08','opacity=".45" filter="url(#s2)"') + path('M1388,878C1392,908 1408,916 1444,916S1496,908 1500,878Z','url(#mk)') + el(1444,878,56,13,'#FFE6A8') + el(1444,880,47,9,'#8a5a14')
    for k in range(34): b += el(1444+R.uniform(-36,36), 879+R.uniform(-4,4), 7, 4.5, R.choice(['#B9743A','#9A5B28','#D08E4C']))
    save('permadani', 1600, 1000, d, b)
    benda()

def benda():
    kayu = lambda i: lg(f'kayu{i}', [(0,'#F3D29C'),(.35,'#E0B377'),(1,'#B07A43')])
    tanah = lg('tanah', [(0,'#F09A6E'),(.5,'#D2693F'),(1,'#8E3B21')], 0,0,1,.4)
    emas = lg('emas', [(0,'#FFE39A'),(.45,'#E9B43C'),(1,'#A8741A')], 0,0,1,1)
    hijau = lg('hj', [(0,'#A9D66E'),(.5,'#5E9E48'),(1,'#2F6436')], 0,0,1,1)
    def papan(x0, x1, y, i, br):
        s = path(f'M{x0+22},{y+14}L{x1+10},{y+16}L{x1+22},{y+42}L{x0+36},{y+40}Z','#08232A','opacity=".38" filter="url(#s)"')
        for bx in br:
            s += path(f'M{bx},{y+12}h9v28q-9,-3 -9,-13Z','#9A6433') + path(f'M{bx+9},{y+12}q18,3 21,1q-4,19 -21,27Z','#B98048') + line(f'M{bx+1},{y+14}v14','#F6D9A8',1.4,'opacity=".7"')
        s += f'<rect x="{x0}" y="{y}" width="{x1-x0}" height="15" rx="4" fill="url(#kayu{i})"/>'
        for k in range(int((x1-x0)/14)):
            x = x0+8+R.uniform(0,x1-x0-60)
            s += line(f'M{x:.0f},{y+R.uniform(4,12):.0f}q18,{R.uniform(-2,2):.0f} {R.uniform(20,46):.0f},0','#9C6A38',.9,'opacity=".55"')
        return s + line(f'M{x0+4},{y+1.3}H{x1-4}','#FFF0CF',2,'opacity=".85"') + line(f'M{x0+4},{y+14}H{x1-4}','#7A4A22',1.8,'opacity=".8"')
    # rak panjang pita atas; permukaan di y=8
    save('rak-atas', 600, 56, blur('s',5)+kayu(1), papan(8,590,8,1,(96,300,520)))
    # rak bawah untuk halaman lowong
    def bingkai(x, y, w, h, rot):
        s = (f'<g transform="rotate({rot} {x+w/2} {y+h})"><rect x="{x+7}" y="{y+6}" width="{w}" height="{h}" rx="5" fill="#08232A" opacity=".4" filter="url(#s2)"/>'
             f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="5" fill="url(#emas)"/><rect x="{x+7}" y="{y+7}" width="{w-14}" height="{h-14}" fill="#FFF9EE"/>')
        cx, cy = x+w/2, y+h/2
        s += path(f'M{cx-15},{cy}C{cx-6},{cy-13} {cx+8},{cy-10} {cx+12},{cy}C{cx+8},{cy+10} {cx-6},{cy+13} {cx-15},{cy}Z','#F2913D') + path(f'M{cx+10},{cy}l11,-9v18Z','#B85F1C') + el(cx-7,cy-2,2,2,'#2B2233')
        return s + line(f'M{x+2},{y+h-4}V{y+3}H{x+w-4}','#FFF0B8',1.6) + '</g>'
    d = blur('s',6) + blur('s2',2.4) + kayu(2) + emas + lg('ky', [(0,'#D9A366'),(1,'#8A5A2E')], 0,0,1,1)
    b = papan(20,380,170,2,(56,320))
    x = 44
    for w, h, c, c2 in ((18,74,'#C4637A','#F29AA8'),(22,86,'#2F6E6B','#5AA59C'),(16,66,'#B85F1C','#F2913D'),(20,78,'#A8741A','#E9B43C')):
        b += (f'<rect x="{x+5}" y="{174-h}" width="{w}" height="{h-4}" fill="#08232A" opacity=".35" filter="url(#s2)"/><rect x="{x}" y="{170-h}" width="{w}" height="{h}" rx="3" fill="{c}"/>'
              f'<rect x="{x}" y="{170-h}" width="{w*.45}" height="{h}" rx="3" fill="{c2}"/><rect x="{x}" y="{184-h}" width="{w}" height="4" fill="#FFF6EA" opacity=".75"/>')
        x += w+2
    b += bingkai(148,88,66,82,-3)
    for i, (bx, by, r, c) in enumerate(((268,118,20,('#FFD9DF','#F29AA8','#B4566C')),(308,112,23,('#9FD8CC','#3C8580','#1F4F4D')),(344,122,18,('#FFC17A','#F2913D','#B85F1C')))):
        dd, bb = bola(bx,by,r,*c,10+i); d += dd; b += bb
    b += path('M236,126H376L362,170H250Z','url(#ky)')
    for k in range(5):
        for j in range(11):
            x = 242+k*2.4+j*(126-k*5)/11
            b += f'<rect x="{x:.1f}" y="{132+k*7.6:.1f}" width="10" height="6" rx="3" fill="{"#E8BC7E" if (j+k)%2 else "#B07A43"}"/>'
    b += '<rect x="232" y="122" width="148" height="10" rx="5" fill="url(#ky)"/>' + line('M238,124H372','#FFE5B8',2)
    save('rak-bawah', 400, 260, d, b)

    d = tanah + hijau
    def lembar(x, y, l, a): return daun(x,y,l,a,'url(#hj)') + f'<g transform="translate({x:.1f} {y:.1f}) rotate({a:.0f})">' + line(f'M2,0H{l*.75:.0f}','#CBEA9A',.8,'opacity=".6"') + '</g>'
    b = ''
    for x1 in (36,60,84): b += line(f'M60,-4L{x1},74','#E8CFA4',2.4) + line(f'M60,-4L{x1},74','#8a6a42',.7,'stroke-dasharray="2 4"')
    b += el(60,8,4.5,4.5,'#E9B43C')
    for a, l in ((-150,30),(-118,40),(-92,34),(-62,42),(-32,30)): b += lembar(60,76,l,a)
    b += path('M32,76C32,104 46,114 60,114S88,104 88,76Z','url(#tanah)') + '<rect x="29" y="71" width="62" height="10" rx="5" fill="url(#tanah)"/>' + line('M33,73H84','#FFD0B0',1.8,'opacity=".85"') + line('M38,86q3,16 14,22','#FFD0B0',2.4,'opacity=".5"')
    for pts in (((34,78),(16,92),(20,120),(12,146)), ((46,80),(36,104),(46,122),(36,140)), ((84,78),(104,90),(98,124),(108,152)), ((74,80),(84,100),(74,112),(82,128))):
        b += line(f'M{pts[0][0]},{pts[0][1]}C{pts[1][0]},{pts[1][1]} {pts[2][0]},{pts[2][1]} {pts[3][0]},{pts[3][1]}','#4F7F3A',1.8)
        for i in range(6):
            x, y = bez(pts, (i+1)/6)
            b += lembar(x, y, R.uniform(10,15), R.uniform(20,60) if i % 2 else R.uniform(120,170))
    save('tanaman', 120, 170, d, b)

    d = rg('p', [(0,'#FFD6DC'),(.55,'#F29AA8'),(1,'#B4566C')]) + lg('b1', [(0,'#FFC17A'),(1,'#B85F1C')]) + lg('b2', [(0,'#FFFDF6'),(1,'#D9C4A8')]) + lg('b3', [(0,'#8FD0C4'),(1,'#2F6E6B')]) + rg('k', [(0,'#FFE39A'),(.6,'#E9B43C'),(1,'#8A5E10')])
    b = line('M32,-4C30,24 34,48 32,70','#EFE2C8',1.4)
    for a, g, l in ((-30,'b3',44),(28,'b1',46),(2,'b2',50)):
        b += (f'<g transform="translate(32 80) rotate({a})">' + path(f'M0,0C12,10 11,{l*.75} 0,{l}C-11,{l*.75} -12,10 0,0Z',f'url(#{g})') + line(f'M0,2V{l-3}','#7a4a3a',1,'opacity=".6"')
              + ''.join(line(f'M0,{y}l-7,7M0,{y}l7,7','#FFF6EA',.7,'opacity=".55"') for y in range(10,l-12,7)) + '</g>')
    b += el(32,76,10,10,'url(#p)') + el(32,66,4,4,'url(#k)')
    save('mainan', 64, 130, d, b)

    def tirai(n, kiri):
        d = lg('t', [(0,'#FFF3DC',.9),(.2,'#E9CFAE',.66),(.36,'#FFF3DC',.85),(.55,'#DDBF9F',.55),(.74,'#FFEFD4',.7),(1,'#CBA98C',.35)], 0,0,1,0) + blur('s',2.6) + blur('s2',9) + lg('tali', [(0,'#F29AA8'),(1,'#9C3F58')])
        shape = 'M-20,-10H150C142,200 108,420 60,620C92,730 128,860 142,1010H-20Z'
        b = path(shape,'#08232A','opacity=".3" transform="translate(16 8)" filter="url(#s2)"') + '<g filter="url(#s)">' + path(shape,'url(#t)')
        for x0, x1, x2 in ((18,14,8),(58,40,52),(96,62,88),(128,58,122)):
            b += line(f'M{x0},0C{x0-4},250 {x1+22},430 {x1-6},622C{x1+6},730 {x2},860 {x2+6},1000','#9C7358',7,'opacity=".38"') + line(f'M{x0+11},0C{x0+7},250 {x1+33},430 {x1+2},622C{x1+17},730 {x2+13},860 {x2+19},1000','#FFFBEF',4,'opacity=".75"')
        b += '</g>' + path('M-10,600C20,606 52,608 68,600L70,636C50,648 16,646 -10,638Z','url(#tali)') + line('M-8,608C20,614 50,614 66,608','#FFD6DC',2.5,'opacity=".8"')
        if not kiri: b = f'<g transform="translate(230 0) scale(-1 1)">{b}</g>'
        save(n, 230, 1000, d, b)
    tirai('tirai-kiri', True); tirai('tirai-kanan', False)
    d = blur('s',5.5) + lg('hj', [(0,'#6FA356'),(.55,'#2F6436'),(1,'#123524')], 0,0,1,1) + lg('pt', [(0,'#C9784E'),(1,'#4E1F12')], 0,0,1,1)
    b = '<g filter="url(#s)">'
    for a, l in ((-175,150),(-150,190),(-128,170),(-112,215),(-92,160),(-72,120),(-40,90),(-162,110),(-100,120)):
        b += daun(250,230,l,a,'url(#hj)') + f'<g transform="translate(250 230) rotate({a})">' + line(f'M10,0H{l*.8:.0f}','#A9D66E',2.4,'opacity=".5"') + '</g>'
    b += path('M196,224H320L306,320H212Z','url(#pt)') + '</g>'
    save('daun-depan', 340, 300, d, b)
    save('debu', 32, 32, rg('d', [(0,'#FFFDEB',1),(.25,'#FFEFB4',.75),(1,'#FFE08A',0)], .5,.5,.5), el(16,16,16,16,'url(#d)') + path('M16,6L17.3,14.7L26,16L17.3,17.3L16,26L14.7,17.3L6,16L14.7,14.7Z','#fff','opacity=".7"'))
    save('zzz', 40, 40, '', ''.join(line(f'M{x+1},{y+1.5}h{s}l{-s},{s}h{s}','#163F42',w+1.4) + line(f'M{x},{y}h{s}l{-s},{s}h{s}','#FFF9EE',w) for x,y,s,w in ((4,26,8,2.4),(16,14,10,2.8),(28,3,8,2.2))))
    save('bintang', 24, 24, rg('g', [(0,'#FFF6C8'),(.6,'#FFD25A'),(1,'#E9A31C')], .4,.35,.7), path('M12,1L15,8.6L23,9.3L17,14.6L18.8,22.6L12,18.3L5.2,22.6L7,14.6L1,9.3L9,8.6Z','url(#g)'))
    save('hati', 24, 24, rg('g', [(0,'#FFD6DC'),(.6,'#F27F95'),(1,'#C4486A')], .35,.3,.75), path('M12,21C2,14 1,9 3,5.6C5.4,2 10,2.4 12,6.4C14,2.4 18.6,2 21,5.6C23,9 22,14 12,21Z','url(#g)'))

# =============== geng ===============
# kotak tiap kucing 120x130, alas di y=122. Kepala = ruang keluarga 100x92 dikecilkan .66
W, H = 120, 130
K.WARNA['putih'] = dict(a='#FFFFFF', b='#FFF1E0', c='#D9BDA4', tepi='#ffffff', moncong='#FFFDF9', belang=None, kumis='#ffffff', dalam='#F29AA8')
K.WARNA['abu'] = dict(a='#D6D1E0', b='#A39DB4', c='#6F6983', tepi='#f1ecff', moncong='#F6F2FA', belang='#736c88', kumis='#ffffff', dalam='#F29AA8')
# pusat = posisi titik (50,51) ruang kepala di dalam kotak; sx/ey = gemuk/tinggi telinga; kelopak = warna kulit mata
GENG = dict(
    mochi=dict(w='putih', pusat=(46,68), sx=1.1, ey=.86, kelopak='#F0DCC6', garis='#8a5238'),
    belang=dict(w='putih', pusat=(60,51), sx=1.0, ey=1.0, kelopak=None, garis='#8a3f10'),
    kecil=dict(w='abu', pusat=(60,60), sx=.95, ey=1.1, kelopak='#8F89A0', garis='#4a4460'),
    oyen=dict(w='oranye', pusat=(60,50), sx=1.0, ey=1.0, kelopak='#E58A38', garis='#8a3f10'),
)
EX, EY = (31.5, 68.5), 49

def defs(n):
    w = GENG[n]['w']
    return (K.defs_kucing(w) + rg('org', [(0,'#FFC581'),(.6,'#F59A45'),(1,'#C76A22')]) + rg('htm', [(0,'#54465f'),(.6,'#2B2233'),(1,'#1a1421')])
            + blur('bk2',3) + blur('b1',.7))
def tulis(n, nama, isi, extra=''): save(f'{n}-{nama}', W, H, defs(n)+extra, isi)
def di_kepala(n, s):
    c = GENG[n]; x, y = c['pusat']; k = .66
    return f'<g transform="translate({x-50*k*c["sx"]:.2f} {y-51*k:.2f}) scale({k*c["sx"]:.4f} {k})">{s}</g>'
def bulu_halus(cx, cy, rx, ry, warna, n, l, sd):
    r = random.Random(sd); s = ''
    for _ in range(n):
        a = r.uniform(0,6.28); q = math.sqrt(r.random()); x = cx+rx*q*math.cos(a); y = cy+ry*q*math.sin(a)
        s += line(f'M{x:.1f},{y:.1f}q{(x-cx)/rx*l*.5:.1f},{l*.3:.1f} {(x-cx)/rx*l:.1f},{l*.8:.1f}', warna, .55, f'opacity="{r.uniform(.2,.45):.2f}"')
    return s

def kepala(n):
    c = GENG[n]; w = K.WARNA[c['w']]
    s = path(K.KEPALA,'url(#bulu)') + '<g clip-path="url(#kp)">'
    if w['belang']:
        s += (f'<g fill="{w["belang"]}" opacity=".85"><path d="M50 15l4 0-3 17q-1 2-2 0l-3-17z"/><path d="M36 17l5-1 2 13q-1 2-2.5 0z"/><path d="M64 17l-5-1-2 13q1 2 2.5 0z"/>'
              '<path d="M5 52l15 2q2 1 0 2l-14 1z"/><path d="M95 52l-15 2q-2 1 0 2l14 1z"/></g>')
    if n == 'belang':   # calico: tambalan oranye kiri, hitam kanan
        s += path('M0,10H47C50,26 44,34 44,44C43,57 33,66 19,63C9,62 4,58 0,52Z','url(#org)') + path('M60,10H100V56C90,63 74,60 67,48C62,38 64,28 60,10Z','url(#htm)')
    s += bulu_halus(50,50,44,36,w['tepi'],80,4,3)
    s += el(50,74,27,17,w['moncong'],'opacity=".55" filter="url(#bk)"') + el(33,27,19,9,'#fff','opacity=".2" filter="url(#bk2)" transform="rotate(-28 33 27)"')
    s += line(K.KEPALA,'url(#tepi)',5,'filter="url(#bk)"') + '</g>'
    tulis(n, 'kepala', di_kepala(n, s))

def telinga(n):
    c = GENG[n]; ey = c['ey']
    for sisi, luar, dalam in (('ki',K.TELINGA_KI,K.DALAM_KI), ('ka',K.TELINGA_KA,K.DALAM_KA)):
        o = 'url(#bulu)'
        if n == 'belang': o = 'url(#org)' if sisi == 'ki' else 'url(#htm)'
        s = path(luar,o) + line(luar,'url(#tepi)',1.8) + path(dalam,'url(#dlm)','opacity=".92"')
        tulis(n, f'telinga-{sisi}', di_kepala(n, f'<g transform="translate(50 40) scale(1 {ey}) translate(-50 -40)">{s}</g>'))

def mata(n):
    c = GENG[n]; w = c['w']
    # mata = persis K.mata('buka'), dipecah: rongga+iris diam, pupil+kilau bergerak
    tulis(n, 'mata', di_kepala(n, ''.join(el(x,EY,11.4,12.2,'#120d18') + el(x,EY+.4,9.8,10.6,'url(#mata)') for x in EX)))
    rx, ry = {'kecil':(6.6,9.2)}.get(n, (4.9,8.6))
    tulis(n, 'pupil', di_kepala(n, ''.join(el(x,EY+.6,rx,ry,'#17101d') + f'<circle cx="{x-3.6}" cy="{EY-4}" r="3.3" fill="#fff"/><circle cx="{x+3.6}" cy="{EY+4.6}" r="1.5" fill="#fff" opacity=".8"/>' for x in EX)))
    tulis(n, 'tutup', di_kepala(n, ''.join(K.mata(x,EY,'tutup',w) for x in EX)))
    tulis(n, 'senang', di_kepala(n, ''.join(K.mata(x,EY,'senang',w) for x in EX) + el(21,64,7,4,'#ff7f93','opacity=".6"') + el(79,64,7,4,'#ff7f93','opacity=".6"')))
    if n == 'mochi':   # satu mata terbuka: kanan melek, kiri terpejam (tukar gambar, tanpa potong CSS)
        x = EX[1]
        tulis(n, 'mata-ka', di_kepala(n, el(x,EY,11.4,12.2,'#120d18') + el(x,EY+.4,9.8,10.6,'url(#mata)')))
        tulis(n, 'pupil-ka', di_kepala(n, el(x,EY+.6,rx,ry,'#17101d') + f'<circle cx="{x-3.6}" cy="{EY-4}" r="3.3" fill="#fff"/><circle cx="{x+3.6}" cy="{EY+4.6}" r="1.5" fill="#fff" opacity=".8"/>'))
        tulis(n, 'tutup-ki', di_kepala(n, K.mata(EX[0],EY,'tutup',w)))
    s = ''       # kelopak setengah: mengantuk / cemberut
    for i, x in enumerate(EX):
        m = 1 if i == 0 else -1
        warna = c['kelopak'] or ('#F59A45' if i == 0 else '#2B2233')
        s += path(f'M{x-11.6},{EY-1-m*1.6}C{x-11},{EY-17} {x+11},{EY-17} {x+11.6},{EY-1+m*1.6}Q{x},{EY-4} {x-11.6},{EY-1-m*1.6}Z', warna)
        s += line(f'M{x-11.4},{EY-1-m*1.6}Q{x},{EY-4} {x+11.4},{EY-1+m*1.6}', '#120d18', 2.2, 'opacity=".8"')
    tulis(n, 'kelopak', di_kepala(n, s))

def muka(n):
    c = GENG[n]; w = K.WARNA[c['w']]
    s = el(42.5,69,10.5,8.5,w['moncong']) + el(57.5,69,10.5,8.5,w['moncong'])
    s += path('M45 62.5Q50 60 55 62.5Q53 67.5 50 68Q47 67.5 45 62.5Z','#F29AA8') + el(47.8,63,2,1.1,'#ffd3da')
    mulut = {'mochi':'M50 68v3M50 71Q46 75 43 71.6M50 71Q54 75 57 71.6', 'kecil':'M50 68v3M46.5 73.5Q50 71 53.5 73.5'}.get(n, 'M50 68v3.4M50 71.4Q46 76 42 72.5M50 71.4Q54 76 58 72.5')
    s += line(mulut, c['garis'], 1.6)
    if n == 'oyen': s += path('M55,73.4l2,4.6l1.8,-5.4Z','#fff')
    s += (f'<g fill="none" stroke="{w["kumis"]}" stroke-width=".9" stroke-linecap="round" opacity=".85"><path d="M33 67Q18 63 1 68M33 71Q19 71 4 79"/><path d="M67 67Q82 63 99 68M67 71Q81 71 96 79"/></g>')
    s += el(20,64,6.5,4,'#ff7f93','opacity=".35" filter="url(#bk)"') + el(80,64,6.5,4,'#ff7f93','opacity=".35" filter="url(#bk)"')
    extra = ''
    if n == 'belang':  # kacamata kuningan bundar
        extra = lg('km', [(0,'#FFE7A6'),(.5,'#E9B43C'),(1,'#8A5E10')], 0,0,1,1)
        for x in EX:
            s += el(x,EY+1,14.6,14,'#CFEFF2','opacity=".12"') + el(x,EY+1,14.6,14,'none','stroke="url(#km)" stroke-width="2.8"') + line(f'M{x-10},{EY-5}q3,-5 9,-6','#fff',1.6,'opacity=".8"')
        s += line('M46,48Q50,45 54,48','#E9B43C',2.4)
    tulis(n, 'muka', di_kepala(n, s), extra)

def bayang(cx, y, rx): return el(cx+5,y,rx,4.6,'#1a0906','opacity=".42" filter="url(#bk2)"')
def gumpal(d, isi='url(#bulu)', dalam=''):
    return path(d,isi) + f'<clipPath id="cb"><path d="{d}"/></clipPath><g clip-path="url(#cb)">{dalam}' + line(d,'url(#tepi)',6,'filter="url(#bk)"') + '</g>'
def kaki(x, y, warna, rw=9, isi=None):
    w = K.WARNA[warna]
    return (el(x+1.5,y+2,rw,4.6,'#1a0906','opacity=".3" filter="url(#bk)"') + el(x,y,rw,5.5,isi or w['moncong'])
            + el(x-2,y-2,rw*.5,2,'#fff','opacity=".45" filter="url(#b1)"') + line(f'M{x-3},{y-1}v5M{x+3},{y-1}v5','#c9a58c',1.2))
def badan_duduk(n, top, lebar):
    c = GENG[n]; w = K.WARNA[c['w']]; X = lambda x: 60+(x-60)*lebar
    d = f'M{X(44)},{top}C{X(36)},{top+10} {X(27)},{top+30} {X(29)},{top+46}C{X(30)},{top+56} {X(44)},{top+56} {X(60)},{top+56}S{X(90)},{top+56} {X(91)},{top+46}C{X(93)},{top+30} {X(84)},{top+10} {X(76)},{top}Z'
    dalam = ''
    if w['belang']: dalam += ''.join(line(f'M{X(a)},{top+b}q{8 if a<60 else -8},3 {13 if a<60 else -13},9', w['belang'], 4.4, 'opacity=".8"') for a,b in ((28,22),(27,33),(92,22),(93,33)))
    if n == 'belang': dalam += el(X(83),top+28,17,24,'url(#htm)') + el(X(33),top+40,14,15,'url(#org)')
    dalam += bulu_halus(60,top+30,30*lebar,28,w['tepi'],50,5,8)
    dalam += path(f'M{X(45)},{top+2}Q{X(60)},{top+9} {X(75)},{top+2}Q{X(78)},{top+22} {X(68)},{top+30}L{X(64)},{top+27} {X(61)},{top+34} {X(57)},{top+27} {X(52)},{top+30}Q{X(42)},{top+20} {X(45)},{top+2}Z', '#FFF6EA', 'filter="url(#b1)"')
    dalam += el(60,top+3,24,7,'#1a0906','opacity=".3" filter="url(#bk2)"')
    s = bayang(60,top+55,36*lebar) + gumpal(d, dalam=dalam)
    for x, a in ((36,1),(84,-1)):   # paha
        s += line(f'M{X(x-6*a)},{top+53}C{X(x-6*a)},{top+33} {X(x+10*a)},{top+29} {X(x+14*a)},{top+43}','#1a0906',2,'opacity=".2" filter="url(#b1)"') + line(f'M{X(x-5*a)},{top+51}C{X(x-5*a)},{top+34} {X(x+9*a)},{top+30} {X(x+13*a)},{top+42}',w['tepi'],1.5,'opacity=".65"')
    for x in (51,69):
        s += line(f'M{X(x)},{top+30}V{top+51}','#1a0906',11,'opacity=".16" filter="url(#bk)"') + line(f'M{X(x)-1},{top+30}V{top+50}',w['b'],9) + line(f'M{X(x)-3.5},{top+32}V{top+47}',w['tepi'],1.3,'opacity=".7"') + kaki(X(x),top+52,c['w'],8.4)
    return s
def kalung(y, warna):
    return (line(f'M42,{y-3}Q60,{y+9} 78,{y-3}',warna,4.6) + line(f'M43,{y-4}Q60,{y+7} 77,{y-4}','#fff',1,'opacity=".45"')
            + el(60,y+8,5,5,'url(#km2)') + line(f'M57,{y+9}h6','#6a4708',1) + el(58.4,y+6,1.4,1.1,'#fff'))
KM2 = rg('km2', [(0,'#FFEDB0'),(.55,'#E9B43C'),(1,'#8A5E10')])
def ekor(n, d, ujung, lebar=12):
    w = K.WARNA[GENG[n]['w']]
    s = (line(d,'#1a0906',lebar,'opacity=".28" transform="translate(4 3)" filter="url(#bk2)"') + line(d,w['c'],lebar) + line(d,w['b'],lebar*.72,'transform="translate(-.8 -.9)"')
         + line(d,w['tepi'],lebar*.16,'transform="translate(-2.2 -2.6)" opacity=".6" filter="url(#b1)"'))
    if w['belang']: s += line(d,w['belang'],lebar*.9,'stroke-dasharray="4 10" opacity=".75"')
    if n == 'belang': s += line(d,'#2B2233',lebar*.9,'stroke-dasharray="14 60" stroke-dashoffset="-14"') + line(d,'#F2913D',lebar*.9,'stroke-dasharray="14 60" stroke-dashoffset="-36"')
    if ujung: s += el(ujung[0],ujung[1],lebar*.46,lebar*.46,'#FFF6EA')
    tulis(n, 'ekor', s)
def buku(x, y, w, h, c, c2):
    return (el(x+w/2+5,y+h,w*.55,3.4,'#1a0906','opacity=".4" filter="url(#bk)"') + f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2.5" fill="{c}"/>'
            + f'<rect x="{x+w-9}" y="{y+2.2}" width="9" height="{h-4.4}" fill="#FFF4DE"/>' + line(f'M{x+w-8},{y+h*.42}h8M{x+w-8},{y+h*.66}h8','#C9AE8A',.6)
            + line(f'M{x+2},{y+1}H{x+w-2}',c2,1.8) + f'<rect x="{x+9}" y="{y+1}" width="3" height="{h-2}" fill="#E9B43C"/><rect x="{x+15}" y="{y+1}" width="1.4" height="{h-2}" fill="#E9B43C"/>')

def geng():
    for n in GENG:
        kepala(n); telinga(n); mata(n); muka(n)
    # Mochi: rebah di tumpukan buku
    d = 'M22,93C14,74 40,60 68,62C94,64 110,78 108,90C106,99 98,101 86,101L40,101C28,101 23,98 22,93Z'
    dalam = bulu_halus(66,82,42,20,'#C9A88C',70,5,5) + el(46,86,28,14,'#8a5a3a','opacity=".25" filter="url(#bk2)"') + el(84,70,22,10,'#fff','opacity=".7" filter="url(#bk2)"')
    tulis('mochi','alas', buku(12,111,100,11,'#2F6E6B','#7CC3B9') + buku(17,100,92,11.4,'#C4637A','#FFB8C4'))
    tulis('mochi','badan', el(68,101,44,4,'#1a0906','opacity=".35" filter="url(#bk)"') + gumpal(d,dalam=dalam)
          + line('M70,99C66,82 88,74 102,86','#8a5a3a',2.4,'opacity=".3" filter="url(#b1)"') + line('M72,97C70,83 88,76 100,85','#ffffff',1.6,'opacity=".8"') + kaki(34,99,'putih',10) + kaki(58,99.6,'putih',9.4))
    ekor('mochi','M98,92C116,96 114,113 98,113C88,113 80,107 66,108', None, 12)
    # Belang: membaca di balik buku
    tulis('belang','badan', badan_duduk('belang',66,.96), KM2)
    ekor('belang','M84,116C104,116 110,102 104,90C100,82 106,76 112,80', None, 11)
    hal = lg('hal', [(0,'#FFFDF5'),(.8,'#FFF1D8'),(1,'#D9C29C')], 0,0,1,0) + lg('hal2', [(0,'#E3CCA6'),(.2,'#FFF6E2'),(1,'#F0DDBC')], 0,0,1,0)
    buka = (path('M18,93C33,87 49,89 60,96C71,89 87,87 102,93L106,120C90,115 72,116 60,122C48,116 30,115 14,120Z','#2F6E6B')
            + line('M14,120C30,115 48,116 60,122C72,116 90,115 106,120','#1F4F4D',2.6) + line('M19,93C33,88 49,90 60,96C71,90 87,88 101,93','#8FD0C4',1.4)
            + path('M21,89C36,83 50,86 60,93L60,117C48,111 33,111 18,115Z','url(#hal)') + path('M99,89C84,83 70,86 60,93L60,117C72,111 87,111 102,115Z','url(#hal2)') + line('M60,93V117','#9A7B55',1.4,'opacity=".7"')
            + ''.join(line(f'M{25-k*.6},{94+k*4.6}Q40,{90+k*4.6} 55,{97+k*4.6}M65,{97+k*4.6}Q80,{90+k*4.6} {95+k*.6},{94+k*4.6}','#8b7a86',1,'opacity=".55"') for k in range(4))
            + path('M74,112v12l3,-3l3,3v-13Z','#E2483D'))
    tulis('belang','depan', el(65,121,50,4,'#1a0906','opacity=".4" filter="url(#bk)"') + buka + kaki(19,108,'oranye',8,'url(#org)') + kaki(101,108,'putih',8,'url(#htm)'), hal)
    tulis('belang','halaman', path('M60,93C70,85 84,83 99,88L101,112C87,109 72,110 60,117Z','#FFF9EA') + line('M60,93C70,85 84,83 99,88','#C9AE8A',1) + ''.join(line(f'M66,{97+k*4.6}Q80,{90+k*4.6} 94,{93+k*4.6}','#8b7a86',1,'opacity=".5"') for k in range(4)))
    # Kecil: mengintip dari kardus (kardus sebahan dengan panel)
    kd = lg('kd', [(0,'#EBC08A'),(.45,'#D8A468'),(1,'#A9743C')], 0,0,.6,1) + lg('kd2', [(0,'#8A5A2E'),(1,'#4E3018')])
    tulis('kecil','alas', path('M26,86L36,74H86L96,86Z','url(#kd2)') + path('M36,74L32,61L82,63L86,74Z','#B98550') + line('M33,62L81,64','#EBC08A',1.4), kd)
    badanK = 'M26,86H96L93,119Q93,122 89,122H33Q29,122 29,119Z'
    b = el(65,121,42,4,'#1a0906','opacity=".42" filter="url(#bk)"') + path(badanK,'url(#kd)') + bintik(32,94,58,27,'#7a4a1e',150,1.2,.8,.4,71) + bintik(32,94,58,27,'#FFE2B6',110,1.2,.8,.45,72)
    b += ''.join(line(f'M{x},96V119','#B9854A',1,'opacity=".35"') for x in range(33,94,5))
    b += '<rect x="27" y="86" width="68" height="7" fill="#8A5A2E"/>' + line('M28,89.5' + ''.join('q2,-3.4 4,0t4,0' for _ in range(8)), '#EBC08A', 1.3)
    b += path('M26,86L9,95L17,103L34,87Z','#EBC08A') + line('M10,95.6L17,102','#A9743C',1.4) + path('M96,86L111,92L105,101L88,87Z','#C8935A') + line('M27,86H95','#FFE2B6',2)
    b += '<rect x="55" y="93" width="13" height="29" fill="#FFF3D6" opacity=".55"/>' + line('M55,94v27M68,94v27','#fff',.7,'opacity=".6"')
    b += el(42,110,4.4,3.6,'#8A5A2E') + ''.join(el(42+a,110+y,1.8,2,'#8A5A2E') for a,y in ((-5,-4),(-1.7,-6.6),(2,-6.6),(5.2,-4)))
    tulis('kecil','depan', b, kd)
    tulis('kecil','cakar', kaki(42,88,'abu',8) + kaki(80,88,'abu',8))
    # Oyen: kemunculan kecil, menepuk kursor
    tulis('oyen','badan', badan_duduk('oyen',66,.96) + kalung(72,'#2F6E6B'), KM2)
    ekor('oyen','M82,115C100,118 112,106 106,92C102,82 108,74 114,76', (114,76), 12)
    tulis('oyen','cakar', line('M46,98C36,96 26,90 20,82','#B9601A',13) + line('M45,97C36,95 27,89 21,82','#F59A45',9.6) + el(19,79,9,9,'url(#bulu)') + el(19,81,3.8,3.2,'#F29AA8') + ''.join(el(19+a,75+b,2,2.2,'#F29AA8') for a,b in ((-4.6,1.4),(-1.6,-1.6),(2,-1.6),(5,1))))

if __name__ == '__main__':
    ruang(); geng()

from umum import *
import random, math

# ---------- badan kardus, 9-slice ----------
# kanvas 96x96, muka kardus di 8..84 ; ruang bayangan di luar
d = (lg('m', [(0,'#EBC08A'),(.35,'#D8A468'),(1,'#D09A5E')], 0,0,1,1) + blur('b',3.2) + blur('b1',1.2)
     + '<clipPath id="c"><rect x="8" y="6" width="78" height="76" rx="7"/></clipPath>')
i = ('<rect x="12" y="14" width="78" height="76" rx="9" fill="#132f2e" opacity=".42" filter="url(#b)"/>'
     '<rect x="9" y="11" width="79" height="77" rx="7" fill="#8a5c2c"/>'
     '<rect x="8" y="6" width="78" height="76" rx="7" fill="url(#m)"/>'
     '<g clip-path="url(#c)">'
     '<path d="M8 82V6H86" fill="none" stroke="#fbe0b3" stroke-width="3.4" opacity=".95" filter="url(#b1)"/>'
     '<path d="M8 82H86V6" fill="none" stroke="#9a6630" stroke-width="4" opacity=".7" filter="url(#b1)"/>'
     '</g>')
simpan('panel-badan', 96, 96, i, d, '24 24 24 24')

# ---------- serat muka kardus: garis gelombang samar + bintik ----------
W, H = 96, 96
d = lg('a', [(0,'#8a5a28',0),(.5,'#8a5a28',.13),(1,'#8a5a28',0)],0,0,1,0) + lg('t',[(0,'#fff0d2',0),(.5,'#fff0d2',.16),(1,'#fff0d2',0)],0,0,1,0) + serat('s',W,H,.55,.55,7) + serat('s2',W,H,.04,.5,2)
i = ''.join(f'<rect x="{x}" y="0" width="6" height="{H}" fill="url(#a)"/><rect x="{x+6}" y="0" width="5" height="{H}" fill="url(#t)"/>' for x in range(0,W,12))
i += f'<rect width="{W}" height="{H}" fill="#7a4a1c" opacity=".34" mask="url(#s)"/><rect width="{W}" height="{H}" fill="#fff2d6" opacity=".2" mask="url(#s2)"/>'
r = random.Random(4)
for _ in range(34):
    x, y, a = r.uniform(3,92), r.uniform(3,92), r.uniform(0,3.14)
    c = r.choice(['#6f431a','#fbe3bc','#8e5a27'])
    i += f'<path d="M{x:.1f} {y:.1f}l{math.cos(a)*2.4:.1f} {math.sin(a)*2.4:.1f}" stroke="{c}" stroke-width=".8" stroke-linecap="round" opacity=".55"/>'
simpan('panel-serat', W, H, i, d)

# ---------- tebal kardus bergelombang (potongan) ----------
def gelombang(n, y0, y1, per=11):
    mid=(y0+y1)/2; a=(y1-y0)/2
    p=f'M0 {y1}'
    for k in range(n):
        x=k*per
        p+=f' C{x+per*.25} {y1} {x+per*.25} {y0} {x+per*.5} {y0} C{x+per*.75} {y0} {x+per*.75} {y1} {x+per} {y1}'
    return p
n=4; W=44; H=13
g = gelombang(n, 2.8, 10)
d = lg('a',[(0,'#A9743C'),(1,'#83572a')],0,0,0,1)
i = (f'<rect width="{W}" height="{H}" fill="url(#a)"/>'
     f'<path d="{g} V10 H0Z" fill="#6b4420"/>'
     f'<path d="{g}" fill="none" stroke="#e8bd84" stroke-width="2.1"/>'
     f'<path d="{g}" fill="none" stroke="#fbdcac" stroke-width=".7" transform="translate(-.6 -.6)" opacity=".8"/>'
     f'<rect width="{W}" height="2.6" fill="#EBC08A"/><rect y="2.6" width="{W}" height=".8" fill="#6b4420" opacity=".55"/>'
     f'<rect y="10.4" width="{W}" height="2.6" fill="#B98049"/><rect y="10.4" width="{W}" height=".8" fill="#f2c993" opacity=".7"/>')
simpan('panel-gelombang-bawah', W, H, i, d)
# kanan: diputar (x jadi y)
simpan('panel-gelombang-kanan', H, W, f'<g transform="matrix(0 1 1 0 0 0)">{i}</g>', d)

# ---------- lipatan penutup atas ----------
d = lg('a',[(0,'#8c5a27',0),(.5,'#8c5a27',.55),(1,'#8c5a27',0)],0,0,0,1)
i = ('<rect y="0" width="40" height="5" fill="url(#a)"/><rect y="4" width="40" height="1.3" fill="#ffe3b6" opacity=".9"/>'
     '<rect y="5.3" width="40" height="3" fill="#fff0cf" opacity=".22"/>')
simpan('panel-lipatan', 40, 9, i, d)

# ---------- selotip agak tembus ----------
def selotip(nama, seed):
    r=random.Random(seed); W,H=62,24
    kiri=[(4+r.uniform(-2.5,2.5), 3+k*3) for k in range(7)]
    kanan=[(58+r.uniform(-2.5,2.5), 21-k*3) for k in range(7)]
    p='M'+' L'.join(f'{x:.1f} {y}' for x,y in kiri+kanan)+'Z'
    d = lg('a',[(0,'#fff8dc',.72),(.45,'#f5e2ac',.55),(1,'#d9bd7c',.62)],0,0,0,1) + f'<clipPath id="c"><path d="{p}"/></clipPath>' + serat('s',W,H,.02,.6,seed) + blur('b',1)
    i = (f'<path d="{p}" transform="translate(1.2 1.6)" fill="#5a3a12" opacity=".22" filter="url(#b)"/>'
         f'<path d="{p}" fill="url(#a)"/><g clip-path="url(#c)">'
         f'<rect width="{W}" height="{H}" fill="#fffdf0" opacity=".5" mask="url(#s)"/>'
         f'<path d="M0 6.5C20 5 40 8 62 6" stroke="#fff" stroke-width="2.6" opacity=".55" fill="none"/>'
         f'<path d="M24 3 14 21M29 3 19 21" stroke="#fff" stroke-width="1.6" opacity=".25"/></g>')
    simpan(nama,W,H,i,d)
selotip('panel-selotip-kiri', 11); selotip('panel-selotip-kanan', 23)

# ---------- kertas area baca, 9-slice ----------
d = lg('a',[(0,'#FFFDF6'),(1,'#FFF6E6')]) + blur('b',2) + serat('s',64,64,.7,.7,5)
i = ('<rect x="6" y="7" width="55" height="54" rx="4" fill="#5b3812" opacity=".38" filter="url(#b)"/>'
     '<rect x="4" y="4" width="56" height="55" rx="4" fill="#d9c7a4"/>'
     '<rect x="4" y="3" width="55.4" height="54.6" rx="3.6" fill="#FFF9EE"/>'
     '<rect x="4.6" y="3.6" width="54.2" height="53.4" rx="3" fill="none" stroke="#fff" stroke-width="1.2" opacity=".9"/>')
simpan('panel-kertas', 64, 64, i, d, '16 16 16 16')

# ---------- label judul, 9-slice mendatar ----------
d = lg('a',[(0,'#FFFDF5'),(1,'#F4E6C8')],0,0,0,1) + blur('b',1.6)
i = ('<rect x="5" y="7" width="52" height="27" rx="6" fill="#4d2d0d" opacity=".4" filter="url(#b)"/>'
     '<rect x="3" y="5" width="52" height="28" rx="6" fill="#c9ad7c"/>'
     '<rect x="3" y="3" width="52" height="28" rx="6" fill="url(#a)"/>'
     '<rect x="5.5" y="5.5" width="47" height="23" rx="4" fill="none" stroke="#E2483D" stroke-width="1.2" stroke-dasharray="3.5 2.5" opacity=".75"/>')
simpan('panel-label', 60, 36, i, d, '12 14 12 14')

# cap tinta "sisi atas" + jejak kaki pada kardus
def jejak(x,y,s,rot):
    return (f'<g transform="translate({x} {y}) rotate({rot}) scale({s})"><ellipse cy="4" rx="5.5" ry="4.6"/><circle cx="-6.5" cy="-2" r="2.5"/>'
            '<circle cx="-2.4" cy="-6" r="2.7"/><circle cx="3" cy="-6" r="2.7"/><circle cx="7" cy="-2" r="2.5"/></g>')
simpan('panel-cap',92,30,'<g fill="#7a4a1c" opacity=".55">'+jejak(12,18,.75,-18)+jejak(30,12,.75,10)+
  '<path d="M52 13 58 5l6 8h-3.500v9h-5v-9ZM68 13 74 5l6 8h-3.500v9h-5v-9Z"/><rect x="52" y="24" width="28" height="2.400" rx="1"/></g>')
# sudut kertas terlipat
simpan('panel-sudut',26,26,'<path d="M3 24 24 3 24 24Z" fill="#D8A468"/><path d="M3 24 24 3C20 10 19 17 19.500 19.500C16 20 10 21 3 24Z" transform="translate(-1.5 -1.5)" fill="#4d2d0d" opacity=".35" filter="url(#b)"/>'
  '<path d="M3 24 24 3C20 10 19 17 19.500 19.500C16 20 10 21 3 24Z" fill="url(#a)"/>', lg('a',[(0,'#fffdf4'),(1,'#d9c59c')])+blur('b',1.2))

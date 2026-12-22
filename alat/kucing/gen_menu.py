from umum import *
from kucing import *
import random, math

# ---------- pengintip panel ----------
# lubang 60x30 di kardus
d = rg('g',[(0,'#0d0910'),(.75,'#1a121c'),(1,'#3a2413')],.5,.55,.62) + blur('b',1)
i = ('<ellipse cx="30" cy="15.8" rx="28" ry="13.4" fill="#ffe2b4" opacity=".95"/>'
     '<ellipse cx="29.4" cy="14" rx="28" ry="13" fill="#8a5a2b"/>'
     '<ellipse cx="30.2" cy="15.2" rx="26.4" ry="11.9" fill="url(#g)"/>'
     '<path d="M5 17C8 6 20 3.6 31 3.8C44 4 53 8 55.5 14" fill="none" stroke="#000" stroke-width="3" opacity=".55" filter="url(#b)"/>')
simpan('panel-lubang',60,30,i,d)
dm = rg('mata', [(0,'#FFF0A0'),(.55,'#F3BE35'),(1,'#A86E0E')], .4,.35,.65)
def mata_kecil(cx):
    return f'<ellipse cx="{cx}" cy="15.5" rx="7" ry="7.4" fill="url(#mata)"/>'
simpan('panel-intip-mata',60,30, mata_kecil(20)+mata_kecil(40), dm)
pup = ''.join(f'<ellipse cx="{c}" cy="15.8" rx="2.7" ry="5.2" fill="#17101d"/><circle cx="{c-2.1}" cy="13" r="2" fill="#fff"/><circle cx="{c+2}" cy="18.4" r=".9" fill="#fff" opacity=".8"/>' for c in (20,40))
simpan('panel-intip-pupil',60,30,pup)
simpan('panel-intip-tutup',60,30,''.join(f'<path d="M{c-6} 15.5Q{c} 20.5 {c+6} 15.5" fill="none" stroke="#d9c8e6" stroke-width="2" stroke-linecap="round"/>' for c in (20,40)))
# telinga + dahi yang muncul di balik panel
simpan('panel-intip-telinga',70,34, f'<g transform="translate(5 1) scale(.6)">{kepala("hitam")}</g>', defs_kucing('hitam'))

# ---------- kucing hitam di menu ----------
def badan_duduk(gaya):
    d = defs_kucing('hitam') + rg('bd',[(0,'#4d405a'),(.6,'#2B2233'),(1,'#1a1421')],.32,.25,.8) + blur('by',1.8)
    i = ('<ellipse cx="33" cy="66" rx="23" ry="4" fill="#3b2207" opacity=".45" filter="url(#by)"/>'
         # badan
         '<path d="M19 36C13 44 8 52 9 60C10 66 17 67 24 66L44 66C52 67 57 63 56 57C55 48 50 41 44 36Z" fill="url(#bd)"/>'
         '<path d="M19 37C13 45 9 52 9.6 59" fill="none" stroke="#a996bd" stroke-width="1.3" opacity=".75" stroke-linecap="round"/>'
         # paha
         '<path d="M11 62C10 52 18 49 23 55C26 59 25 64 22 66" fill="#332940"/><path d="M55 62C56 52 48 49 43 55C40 59 41 64 44 66" fill="#241c2d"/>'
         # dada putih kecil
         '<path d="M27 42Q33 45 39 42Q37 50 33 53Q29 50 27 42Z" fill="#FFF6EA" opacity=".93"/>'
         # kaki depan
         '<path d="M22 55q0-5 5-5t5 5v8q0 4-5 4t-5-4Z" fill="url(#bd)"/><path d="M34 55q0-5 5-5t5 5v8q0 4-5 4t-5-4Z" fill="url(#bd)"/>'
         '<ellipse cx="27" cy="63.4" rx="5.4" ry="3.6" fill="#FFF6EA"/><ellipse cx="39" cy="63.4" rx="5.4" ry="3.6" fill="#f1e2d3"/>'
         '<path d="M25.4 63v3M28.6 63v3M37.4 63v3M40.6 63v3" stroke="#b39c92" stroke-width=".8" stroke-linecap="round"/>')
    i += f'<g transform="translate(8 -2) scale(.5)">{kepala("hitam", gaya)}</g>'
    return d, i
for n,g in (('duduk','buka'),('kedip','tutup')):
    d,i = badan_duduk(g); simpan('menu-kucing-'+n, 66, 70, i, d)
# ekor menggantung: pangkal lebar tertanam di badan
d = lg('e',[(0,'#2f2539'),(.6,'#3d3149'),(1,'#1f1828')],0,0,1,0)
i = ('<path d="M0 1C9 -1 19 2 23 9C26 15 24 22 20 26C18 29 19 31 22 33L17 38C11 34 11 28 15 22C18 17 17 13 12 12C8 11 4 13 0 15Z" fill="url(#e)"/>'
     '<path d="M9 2C17 3 23 8 23 15C23 20 20 24 18 27" fill="none" stroke="#a996bd" stroke-width="1" opacity=".55" stroke-linecap="round"/>'
     '<circle cx="19.500" cy="35" r="4.200" fill="#FFF6EA"/>')
simpan('menu-kucing-ekor',28,42,i,d)
# pose lompat (meregang)
d = defs_kucing('hitam') + rg('bd',[(0,'#4d405a'),(.6,'#2B2233'),(1,'#1a1421')],.32,.25,.8)
i = ('<path d="M15 39C3 38-1 24 6 15Q10 10 13 13Q15 16 11 19C7 26 9 31 18 31Z" fill="#2B2233"/><path d="M5 19C3 27 7 35 13 37" fill="none" stroke="#a996bd" stroke-width="1" opacity=".6" stroke-linecap="round"/>'
     '<path d="M13 41C10 48 6 53 3 57Q5 64 11 62C15 57 20 53 23 46Z" fill="#241c2d"/><path d="M22 44C21 51 18 57 15 62Q18 68 24 65C27 58 30 53 31 46Z" fill="#2f2539"/>'
     '<ellipse cx="6.500" cy="60" rx="5" ry="3.600" transform="rotate(-42 6.500 60)" fill="#f1e2d3"/><ellipse cx="19.500" cy="63.500" rx="5" ry="3.600" transform="rotate(-32 19.500 63.500)" fill="#FFF6EA"/>'
     '<path d="M11 40C13 29 30 27 44 31C55 34 56 46 46 50C34 54 9 52 11 40Z" fill="url(#bd)"/>'
     '<path d="M14 35C20 29 32 28 42 31" fill="none" stroke="#a996bd" stroke-width="1.3" opacity=".75" stroke-linecap="round"/>'
     '<path d="M40 40C47 45 54 50 61 54Q62 62 55 61C49 57 43 53 37 50Z" fill="#241c2d"/><path d="M33 43C38 50 43 56 49 62Q46 69 40 65C36 59 31 54 27 49Z" fill="#332940"/>'
     '<ellipse cx="58" cy="58" rx="5" ry="3.600" transform="rotate(38 58 58)" fill="#f1e2d3"/><ellipse cx="45" cy="64" rx="5" ry="3.600" transform="rotate(40 45 64)" fill="#FFF6EA"/>'
     f'<g transform="translate(27 4) rotate(8 25 25) scale(.46)">{kepala("hitam")}</g>')
simpan('menu-kucing-lompat',76,70,i,d)

# ---------- dinding, tiang sisal, rak ----------
def cap(x,y,s,o=.13,f='#bfe4dc'):
    return (f'<g transform="translate({x} {y}) scale({s})" fill="{f}" opacity="{o}"><ellipse cy="4" rx="5.5" ry="4.6"/>'
            '<circle cx="-6.5" cy="-2" r="2.5"/><circle cx="-2.4" cy="-6" r="2.7"/><circle cx="3" cy="-6" r="2.7"/><circle cx="7" cy="-2" r="2.5"/></g>')
W=H=92
d = serat('s',W,H,.8,.8,9)
i = f'<rect width="{W}" height="{H}" fill="#3C8580"/>'
i += ''.join(f'<rect x="{x}" width="11" height="{H}" fill="#245A58" opacity=".17"/>' for x in (0,23,46,69))
i += cap(17,22,.9) + cap(63,68,.9)
i += f'<rect width="{W}" height="{H}" fill="#123b39" opacity=".35" mask="url(#s)"/>'
simpan('menu-dinding',W,H,i,d)
# bayangan cahaya kiri atas di atas dinding (dilar)
d = lg('a',[(0,'#ffe2b0',.2),(.4,'#ffe2b0',0),(.65,'#0c2827',0),(1,'#0c2827',.45)],0,0,1,1)
simpan('menu-cahaya',230,800,'<rect width="230" height="800" fill="url(#a)"/>',d)
# tiang sisal (ulang vertikal, tinggi 18)
d = lg('t',[(0,'#6a4a22',.0),(.55,'#5a3a15',.12),(1,'#3d2408',.68)],0,0,1,0) + lg('k',[(0,'#f6dca6'),(.5,'#d9b272'),(1,'#a5793f')],0,0,0,1) + serat('s',22,18,.5,.9,4)
i = '<rect width="22" height="18" fill="#8d6634"/>'
for y in (-9,0,9,18):
    i += f'<path d="M-1 {y+3}C6 {y+1.6} 14 {y-1.4} 23 {y-2.8}L23 {y+4.6}C14 {y+6} 6 {y+9} -1 {y+10.4}Z" fill="url(#k)"/>'
i += '<rect width="22" height="18" fill="#5a3812" opacity=".3" mask="url(#s)"/><rect width="22" height="18" fill="url(#t)"/>'
simpan('menu-tiang',22,18,i,d)
# mainan bola wol bergantung
d = rg('a',[(0,'#ff8a7d'),(.55,'#E2483D'),(1,'#98231c')]) + blur('b',1.2) + '<clipPath id="c"><circle cx="17" cy="52" r="13"/></clipPath>'
i = ('<path d="M17 0C15 14 19 26 17 40" fill="none" stroke="#FFF6EA" stroke-width="1.3"/>'
     '<circle cx="19" cy="55" r="13" fill="#0c2827" opacity=".35" filter="url(#b)"/><circle cx="17" cy="52" r="13" fill="url(#a)"/>'
     '<g clip-path="url(#c)" fill="none" stroke="#ffb0a6" stroke-width="1.3" opacity=".8"><path d="M2 46C12 40 24 46 32 58M3 54C12 47 22 55 28 66M10 37C20 42 28 46 33 47"/><path d="M8 66C8 54 14 42 26 38" stroke="#a5271f"/><path d="M2 58C6 50 14 40 20 37" stroke="#a5271f"/></g>')
simpan('menu-mainan',36,68,i,d)

# papan nama grup (label kertas digantung)
d = lg('a',[(0,'#FFFBF0'),(1,'#F0E0BC')],0,0,0,1) + blur('b',1.4)
i = ('<path d="M18 9 25 1M86 9 79 1" stroke="#e8d9b8" stroke-width="1.2"/>'
     '<path d="M14 10H90Q94 10 96 14L99 18Q100 20 99 22L96 27Q94 30 90 30H14Q10 30 8 27L5 22Q4 20 5 18L8 14Q10 10 14 10Z" transform="translate(2 2.6)" fill="#0c2827" opacity=".4" filter="url(#b)"/>'
     '<path d="M14 7H90Q94 7 96 11L99 16Q100 18 99 20L96 25Q94 28 90 28H14Q10 28 8 25L5 20Q4 18 5 16L8 11Q10 7 14 7Z" fill="url(#a)"/>'
     '<circle cx="12" cy="17.6" r="2.4" fill="#245A58"/><circle cx="92" cy="17.6" r="2.4" fill="#245A58"/>'
     '<circle cx="12" cy="17.6" r="3.2" fill="none" stroke="#E9B43C" stroke-width="1.4"/><circle cx="92" cy="17.6" r="3.2" fill="none" stroke="#E9B43C" stroke-width="1.4"/>')
simpan('menu-papan',104,34,i,d)
_p=ASET+'menu-papan.svg'; _s=open(_p,encoding='utf-8').read().replace('<svg ','<svg preserveAspectRatio="none" ',1); open(_p,'w',encoding='utf-8',newline='\n').write(_s)  # papan melar mengikuti teks

# rak kayu birch: muka di x3 y3, tinggi 30 (tombol 36)
def rak(nama, atas, tengah, bawah, tebal, turun, byo, byb, pita=False, cap_kaki=False, w=194):
    W,H=w+12,48
    x,y,h = 3, 3+turun, 30
    d = (lg('a',[(0,atas),(.45,tengah),(1,bawah)],0,0,.25,1) + lg('g',[(0,'#fff',.0),(1,'#6a4418',.22)],0,0,1,0)
         + blur('b',byb) + serat('s',W,H,.012,.34,12) + f'<clipPath id="c"><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="7"/></clipPath>')
    i = f'<rect x="{x+4}" y="{y+6}" width="{w}" height="{h+tebal-4}" rx="8" fill="#0b2a29" opacity="{byo}" filter="url(#b)"/>'
    i += f'<rect x="{x}" y="{y+tebal}" width="{w}" height="{h}" rx="7" fill="#a9743c"/>'
    i += f'<path d="M{x+2} {y+h+tebal*.34}H{x+w-2}" stroke="#eccb94" stroke-width="{max(tebal*.22,.7)}"/>'
    i += f'<path d="M{x+4} {y+h+tebal*.72}H{x+w-4}" stroke="#7c522a" stroke-width="{max(tebal*.16,.6)}"/>'
    i += f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="7" fill="url(#a)"/><g clip-path="url(#c)">'
    i += f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#9c6b2e" opacity=".2" mask="url(#s)"/>'
    i += (f'<g fill="none" stroke="#a97838" stroke-width=".8" opacity=".35"><path d="M{x} {y+6}C{x+w*.22} {y+4} {x+w*.4} {y+9} {x+w*.62} {y+6}S{x+w*.9} {y+4} {x+w} {y+7}"/>'
          f'<path d="M{x} {y+24}C{x+w*.16} {y+27} {x+w*.45} {y+22} {x+w*.68} {y+25}S{x+w*.93} {y+26} {x+w} {y+23}"/></g>')
    if w>100: i += f'<ellipse cx="{x+w-24}" cy="{y+8}" rx="4.6" ry="2" fill="#b4823f" opacity=".45"/>'
    i += f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="url(#g)"/></g>'
    i += f'<path d="M{x+1} {y+h-7}V{y+7}Q{x+1} {y+1} {x+8} {y+1}H{x+w-9}" fill="none" stroke="#fff6dd" stroke-width="1.6" stroke-linecap="round"/>'
    if w>100:
        if cap_kaki: i += cap(x+w-26, y+h/2+1, .72, .5, '#9c6426')
        sx=x+w-9
        i += f'<circle cx="{sx}" cy="{y+h-8}" r="2.6" fill="#A8741A"/><circle cx="{sx-.5}" cy="{y+h-8.6}" r="1.9" fill="#f3cd6a"/><path d="M{sx-1.6} {y+h-7.6}l2.6-2" stroke="#8a5d10" stroke-width=".8"/>'
    if pita:
        i += f'<path d="M{x} {y+4}h5.5v{h-8}h-5.5Z" fill="#F29AA8"/><path d="M{x+2.8} {y+6}v{h-12}" stroke="#fff1f3" stroke-width=".9" stroke-dasharray="2.5 2.5"/>'
    simpan(nama,W,H,i,d)
for awalan,w in (('menu-rak',194),('menu-rakciut',44)):
    rak(awalan+'-diam',   '#EED3A6','#E0BD87','#D1A86B', 6, 0, .5, 2.2, w=w)
    rak(awalan+'-sentuh', '#FFF4DC','#FCE4B6','#EFCB8E', 7, -1, .55, 3, cap_kaki=True, w=w)
    rak(awalan+'-tekan',  '#E9CF9F','#DDB97F','#CFA466', 2, 3, .45, 1, w=w)
    rak(awalan+'-aktif',  '#FFF8E4','#FFE9BA','#F7D18A', 7, -1, .62, 3, pita=True, w=w)
    simpan(awalan+'-fokus',w+12,48,f'<rect x="1.4" y="1.4" width="{w+3.2}" height="33.2" rx="9" fill="none" stroke="#FFF9EE" stroke-width="2.4"/><rect x="3.4" y="3.4" width="{w-.8}" height="29.2" rx="7" fill="none" stroke="#2B2233" stroke-width="1.4"/>')

# ---------- ikon menu 24x24 ----------
T='#2B2233'; P='#F29AA8'; O='#F2913D'; K='#FFF9EE'; H='#3C8580'
GR={T:('#62526f','#2B2233','#1d1524'),P:('#ffc0ca','#F29AA8','#cc6c80'),O:('#ffb768','#F2913D','#c4641f'),K:('#ffffff','#FFF9EE','#e6d5b4'),H:('#62b3ac','#3C8580','#245A58')}
def ik(n, isi):
    d=''.join(f'<linearGradient id="g{j}" gradientUnits="userSpaceOnUse" x1="3" y1="2" x2="21" y2="22">'+stp([(0,v[0]),(.5,v[1]),(1,v[2])])+'</linearGradient>' for j,v in enumerate(GR.values()))
    sisi=isi; atas=isi
    for j,w in enumerate(GR):
        sisi=sisi.replace(f'"{w}"','"#6d431c"'); atas=atas.replace(f'"{w}"',f'"url(#g{j})"')
    simpan('menu-ikon-'+n, 24,24, f'<g transform="translate(.8 1.3)" opacity=".5">{sisi}</g>{atas}', d)
ik('beranda', f'<path d="M3 11 12 3.4 21 11V20q0 1.6-1.6 1.6H4.6Q3 21.600 3 20Z" fill="{O}"/><path d="M2 11.6 4.600 3.600 9.600 6.200ZM22 11.600 19.4 3.600 14.4 6.200Z" fill="{T}"/><path d="M2.400 11.600 12 3.400 21.600 11.600" fill="none" stroke="{T}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/><path d="M9.200 21.600v-5.400a2.800 2.800 0 0 1 5.600 0v5.400Z" fill="{T}"/>')
ik('antrian', f'<rect x="7" y="2.6" width="14" height="11" rx="2.400" fill="{H}"/><rect x="5" y="6.400" width="14" height="11" rx="2.400" fill="{P}"/><rect x="3" y="10.200" width="14" height="11.200" rx="2.400" fill="{T}"/><path d="M6 14.200h8M6 17.600h5" stroke="{K}" stroke-width="1.8" stroke-linecap="round"/>')
ik('pola', f'<path d="M7 3h3q2 3 4 0h3l4 5-3.200 2.600V20q0 1-1 1H7.200q-1 0-1-1v-9.400L3 8Z" fill="{H}"/><path d="M8.800 10v8.400h6.400V10" fill="none" stroke="{K}" stroke-width="1.400" stroke-dasharray="2.200 1.700"/><path d="M4.800 7.600 7.600 4.400h1.800" fill="none" stroke="#bfe9e2" stroke-width="1" stroke-linecap="round"/>')
ik('mockup', f'<path d="M7.400 3.400 2.200 7.400l3 4.200 2-1.200V21q0 .8.8.8h8q.8 0 .8-.8V10.400l2 1.200 3-4.200-5.2-4Q14.800 6 12 6T7.400 3.400Z" fill="{T}"/><circle cx="12" cy="14.800" r="2.8" fill="{P}"/><circle cx="9" cy="11.400" r="1.200" fill="{P}"/><circle cx="12" cy="10.200" r="1.200" fill="{P}"/><circle cx="15" cy="11.400" r="1.200" fill="{P}"/>')
ik('po', f'<path d="M20 10A8.400 8.400 0 0 0 5 7.600" fill="none" stroke="{T}" stroke-width="2.6" stroke-linecap="round"/><path d="M4 14a8.400 8.400 0 0 0 15 2.400" fill="none" stroke="{O}" stroke-width="2.6" stroke-linecap="round"/><path d="M2.600 3.800 8.600 9 2.800 10.600Z" fill="{T}"/><path d="M21.400 20.200 15.400 15l5.800-1.600Z" fill="{O}"/>')
ik('vector', f'<path d="M4 19C6 8 18 16 20 5" fill="none" stroke="{T}" stroke-width="2.2" stroke-linecap="round"/><path d="M5 7H19" stroke="{H}" stroke-width="1.2"/><circle cx="5" cy="7" r="2" fill="{P}"/><circle cx="19" cy="7" r="0" fill="{P}"/><rect x="1.600" y="16.600" width="5.200" height="5.200" rx="1.200" fill="{O}"/><rect x="17.200" y="2.200" width="5.200" height="5.200" rx="1.200" fill="{O}"/>')
ik('upscale', f'<rect x="2.6" y="11" width="10.400" height="10.400" rx="2.400" fill="{P}"/><path d="M11 3.400h9.600V13" fill="none" stroke="{H}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/><path d="M11.400 12.600 19 5" stroke="{T}" stroke-width="2.6" stroke-linecap="round"/><path d="M13.400 4.200h6.400v6.400Z" fill="{T}"/>')
ik('konversi', f'<rect x="2" y="2.600" width="11" height="13" rx="2.400" fill="{T}"/><rect x="10" y="9" width="12" height="12.600" rx="2.400" fill="{O}"/><path d="M13.400 15.400h5M16.400 12.800l2.600 2.600-2.600 2.600" fill="none" stroke="{K}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M5 7h5M5 10.400h3" stroke="{K}" stroke-width="1.6" stroke-linecap="round"/>')

# rak dinding kecil berisi rumput kucing + bingkai foto ikan (hiasan tengah)
d = (lg('kayu',[(0,'#F0D4A4'),(1,'#BE8F52')],0,0,0,1) + lg('pot',[(0,'#f8a66b'),(.45,'#d9703a'),(1,'#96421c')],0,0,1,0)
     + lg('emas',[(0,'#f8d67a'),(.5,'#E9B43C'),(1,'#A8741A')]) + lg('daun',[(0,'#c4e58a'),(1,'#4f8c3a')],0,0,0,1) + blur('s',2.6))
i = ('<g fill="#0b2a29" opacity=".45" filter="url(#s)"><rect x="24" y="14" width="66" height="54" rx="7"/><rect x="110" y="80" width="80" height="12" rx="4"/><path d="M128 60h34l-5 26h-24Z"/></g>'
     # bingkai
     '<path d="M36 10 54 0 72 10" fill="none" stroke="#e8d9b8" stroke-width="1.2"/><circle cx="54" cy="1.600" r="2" fill="#E9B43C"/>'
     '<rect x="20" y="8" width="66" height="54" rx="7" fill="url(#emas)"/><rect x="26" y="14" width="54" height="42" rx="3" fill="#FFF6EA"/>'
     '<path d="M22 58V13Q22 10 25 10H82" fill="none" stroke="#fff0bd" stroke-width="1.6"/>'
     '<path d="M32 35C40 24 56 24 66 35C56 46 40 46 32 35Z" fill="#F2913D"/><path d="M63 35 76 26Q72 35 76 44Z" fill="#F2913D"/>'
     '<path d="M36 32C42 28 52 27 58 31" fill="none" stroke="#ffc27e" stroke-width="2" stroke-linecap="round"/><circle cx="41" cy="33" r="2.4" fill="#2B2233"/><circle cx="40.300" cy="32.300" r=".8" fill="#fff"/>'
     # rak + pot rumput
     '<g stroke="url(#daun)" stroke-width="3.200" fill="none" stroke-linecap="round"><path d="M143 56C141 42 134 34 128 31M146 56C146 38 142 26 139 20M149 56C150 38 156 28 161 23M152 56C155 46 162 42 168 41M147 56C148 44 150 36 149 30"/></g>'
     '<path d="M126 52h40l-2 8h-36Z" fill="#e8895a"/><path d="M128 60h36l-5 18q-1 2-3 2h-20q-2 0-3-2Z" fill="url(#pot)"/><path d="M128 53h36" stroke="#ffc09a" stroke-width="1.6"/>'
     '<circle cx="146" cy="69" r="4" fill="#FFF6EA"/><circle cx="141" cy="64" r="1.6" fill="#FFF6EA"/><circle cx="146" cy="62.500" r="1.6" fill="#FFF6EA"/><circle cx="151" cy="64" r="1.6" fill="#FFF6EA"/>'
     '<rect x="108" y="80" width="78" height="10" rx="3" fill="url(#kayu)"/><path d="M110 81.500H184" stroke="#fff0cf" stroke-width="1.4"/><path d="M110 88H184" stroke="#8a5e2e" stroke-width="1"/>'
     '<path d="M120 90v10l10-10ZM174 90v10l-10-10Z" fill="#A8741A"/>')
simpan('menu-hiasan',196,104,i,d)

# ---------- kepala menu, tombol ciut, pemisah, strip versi ----------
d = lg('a',[(0,'#2f6e6b'),(1,'#1f4e4c')],0,0,0,1) + blur('b',3) + serat('s',218,166,.7,.7,14)
i = ('<rect x="5" y="7" width="210" height="156" rx="12" fill="#081f1e" opacity=".55" filter="url(#b)"/>'
     '<rect x="2" y="2" width="212" height="158" rx="12" fill="url(#a)"/>'
     '<rect x="2" y="2" width="212" height="158" rx="12" fill="#06201f" opacity=".3" mask="url(#s)"/>'
     '<path d="M4 146V14Q4 4 14 4H200" fill="none" stroke="#8fc9c2" stroke-width="1.4" opacity=".6" stroke-linecap="round"/>'
     '<rect x="7" y="7" width="202" height="148" rx="9" fill="none" stroke="#bfe4dc" stroke-width="1" stroke-dasharray="4 4" opacity=".35"/>')
simpan('menu-kepala',218,166,i,d)
simpan('menu-titik',12,12,'<rect x="1" y="1.600" width="10" height="10" rx="1.500" fill="#B85F1C"/><rect x=".5" y=".5" width="10" height="10" rx="1.500" fill="url(#a)"/>',lg('a',[(0,'#ffb768'),(.5,'#F2913D'),(1,'#d9741f')]))
def ciut(nama, atas, bawah, turun, tebal, fokus=False):
    d = lg('a',[(0,atas),(1,bawah)]) + blur('b',1.4)
    y=1+turun
    i = f'<rect x="4" y="{y+4}" width="28" height="28" rx="8" fill="#06201f" opacity=".5" filter="url(#b)"/>'
    i += f'<rect x="2" y="{y+tebal}" width="28" height="28" rx="8" fill="#8a5e14"/><rect x="2" y="{y}" width="28" height="28" rx="8" fill="url(#a)"/>'
    i += f'<path d="M3.500 {y+20}V{y+8}Q3.500 {y+1.500} 10 {y+1.500}H24" fill="none" stroke="#fff3c4" stroke-width="1.400" stroke-linecap="round"/>'
    i += f'<g fill="none" stroke="#2B2233" stroke-width="2.400" stroke-linecap="round" stroke-linejoin="round"><path d="M15 {y+8}l-6 6 6 6M23 {y+8}l-6 6 6 6"/></g>'
    if fokus: i = '<rect x="1" y="1" width="30" height="33" rx="9" fill="none" stroke="#FFF9EE" stroke-width="2"/>'
    simpan('menu-ciut-'+nama,34,36,i,d)
ciut('diam','#f6d478','#c8942a',0,4); ciut('sentuh','#ffe7a3','#dcaa3c',-1,5); ciut('tekan','#e6c064','#b7851f',3,1); ciut('fokus','#000','#000',0,0,True)
simpan('menu-pemisah',40,12,'<path d="M2 6H13M27 6H38" stroke="#bfe4dc" stroke-width="1.400" stroke-linecap="round" opacity=".7"/>'+cap(20,6,.55,.9))
simpan('menu-bawah',236,36,'<rect width="236" height="36" fill="#1f4e4c"/><rect width="236" height="1.400" fill="#8fc9c2" opacity=".6"/><path d="M0 5H236" stroke="#bfe4dc" stroke-width="1" stroke-dasharray="4 4" opacity=".3"/>')

# ikon grup PENGATURAN (ada di Ivy asli)
ik('toko', f'<path d="M4 10h16v10q0 1-1 1H5q-1 0-1-1Z" fill="{K}"/><path d="M3 4h18l1.500 5q0 2.500-3 2.500t-3-2q0 2-3.500 2t-3.500-2q0 2-3 2t-3-2.500Z" fill="{O}"/><path d="M9 21v-6h6v6Z" fill="{T}"/>')
ik('tampilan', f'<path d="M12 2.500a9.500 9.500 0 0 0 0 19c2.500 0 2-2 1.500-3s0-2.500 2-2.500H18q3.500 0 3.500-4C21.500 6.500 17 2.500 12 2.500Z" fill="{K}"/><circle cx="7.500" cy="11" r="2" fill="{O}"/><circle cx="11" cy="7" r="2" fill="{P}"/><circle cx="16" cy="8" r="2" fill="{H}"/><circle cx="8.500" cy="16" r="2" fill="{T}"/>')
ik('lapor', f'<path d="M3 5q0-2 2-2h14q2 0 2 2v10q0 2-2 2h-8l-5 4.500V17H5q-2 0-2-2Z" fill="{P}"/><path d="M12 6.500v5" stroke="{T}" stroke-width="2.600" stroke-linecap="round"/><circle cx="12" cy="14.300" r="1.500" fill="{T}"/>')
ik('tentang', f'<circle cx="12" cy="12" r="9.500" fill="{H}"/><path d="M12 11v6" stroke="{K}" stroke-width="2.800" stroke-linecap="round"/><circle cx="12" cy="7.200" r="1.700" fill="{K}"/>')

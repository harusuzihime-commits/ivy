import math,random
A="D:/Ivy Personal asisten Marketing/ivy/desain-tema/kucing/aset/"
def svg(name,w,h,body,extra=""):
    open(A+name+".svg","w",encoding="utf-8").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"{extra}>{body}</svg>\n')
def lg(i,*c,h=False):
    d='x1="0" y1="0" x2="1" y2="0"' if h else 'x1="0" y1="0" x2="0" y2="1"'
    return f'<linearGradient id="{i}" {d}>'+''.join(f'<stop offset="{o}" stop-color="{k}"/>' for o,k in c)+'</linearGradient>'

# ---------------- isian: papan garukan sisal ----------------
def isian(name,rope,dark,light,fibre,wood,woodd,paper,garis=None):
    random.seed(11)
    g=f'<defs>{lg("w",(0,wood),(1,woodd))}<clipPath id="rel"><rect x="11" y="0" width="98" height="34"/></clipPath></defs>'
    g+=f'<rect x="3" y="4" width="116" height="30" rx="6" fill="#4a2a14" opacity=".24"/>'
    g+=f'<rect x="1" y="1" width="117" height="31" rx="6" fill="url(#w)"/><rect x="1" y="30" width="117" height="2" rx="1" fill="{woodd}"/>'
    g+=f'<rect x="13" y="6" width="94" height="22" rx="2" fill="{paper}"/>'
    g+='<rect x="13" y="6" width="94" height="1.6" fill="#8a5a2c" opacity=".34"/><rect x="13" y="7.6" width="94" height="1.2" fill="#8a5a2c" opacity=".13"/><rect x="16" y="8" width="1.4" height="18" fill="#8a5a2c" opacity=".1"/>'
    # rel tali atas-bawah, periode 8 px
    g+='<g clip-path="url(#rel)" fill="none" stroke-linecap="round">'
    for cy in (3.6,29.6):
        g+=f'<path d="M0 {cy}H120" stroke="{dark}" stroke-width="5.6"/>'
        for x in range(-8,128,4):
            g+=(f'<path d="M{x} {cy+2}C{x+1.6} {cy+1.6} {x+2.4} {cy-1.6} {x+4} {cy-2}" stroke="{rope}" stroke-width="2.7"/>'
                f'<path d="M{x+.7} {cy+.5}C{x+1.6} {cy-.6} {x+2.2} {cy-1.5} {x+3.2} {cy-1.9}" stroke="{light}" stroke-width=".9"/>')
    g+='</g>'
    if garis: g+=f'<rect x="13.8" y="6.8" width="92.4" height="20.4" rx="2" fill="none" stroke="{garis}" stroke-width="1.6"/>'
    # gulungan tali di kedua ujung
    for x0 in (0,104):
        g+=f'<rect x="{x0+1.5}" y="2" width="14" height="31" rx="5" fill="#4a2a14" opacity=".28"/>'
        g+=f'<rect x="{x0+1}" y="1" width="14" height="31" rx="4" fill="{dark}"/>'
        for i in range(8):
            y=2.6+i*3.85
            j=random.random()*.5-.25
            d=f'M{x0+2.1} {y+1.5+j}C{x0+6} {y+2.1} {x0+10} {y+.4} {x0+13.9} {y-.3+j}'
            g+=(f'<g fill="none" stroke-linecap="round"><path d="{d}" stroke="{dark}" stroke-width="4.4"/><path d="{d}" stroke="{rope}" stroke-width="3.3"/>'
                f'<path d="M{x0+2.6} {y+.7+j}C{x0+5} {y+.9} {x0+7} {y+.3} {x0+9.4} {y-.3}" stroke="{light}" stroke-width="1.1"/>')
            for k in range(4):
                px=x0+3.6+k*2.9+random.random(); g+=f'<path d="M{px:.1f} {y+2.3-k*.55:.1f}l1.5 -2.2" stroke="{dark}" stroke-width=".55" opacity=".7"/>'
            g+='</g>'
        g+=f'<rect x="{x0+11.5}" y="1.5" width="3.5" height="30" fill="#4a2a14" opacity=".16"/>'
        # serabut lepas
        for i in range(12):
            y=3+random.random()*28; kiri=i%2==0
            px=x0+(1.6 if kiri else 14.4); dx=(-1 if kiri else 1)*(1+random.random()*1.3)
            if 0<px+dx<120: g+=f'<path d="M{px:.1f} {y:.1f}q{dx*.6:.1f} {-.2:.1f} {dx:.1f} {-1.8+random.random()*3:.1f}" stroke="{fibre}" stroke-width=".55" fill="none"/>'
    svg(name,120,34,g,' data-slice="9 16 9 16"')
isian("isian-diam","#D9B377","#8F6633","#F6DFAE","#A9813F","#EBC08A","#A9743C","#FFF9EE")
isian("isian-sentuh","#E6C389","#9A6E38","#FFEDC2","#B38A47","#F4CD98","#AF7A41","#FFF9EE")
isian("isian-aktif","#EBC281","#8F5F28","#FFEFC0","#A9813F","#F4CD98","#A9743C","#FFF9EE","#3C8580")
isian("isian-mati","#C9C1BA","#837B7E","#E4DFDB","#97908F","#D6CFC9","#9A9296","#E9E5E1")
for suf,w in (("","#FFF9EE"),("-mati","#E9E5E1")):
    svg("isian-kertas"+suf,40,22,f'<rect width="40" height="22" fill="{w}"/>',' preserveAspectRatio="none"')
# satu bekas cakar
svg("isian-cakar",12,30,'<path d="M10.2 1C8 9 5.4 18 1.8 29C6.4 20.5 10 11 10.2 1Z" fill="#FFF0C8" transform="translate(1.3 .6)"/><path d="M10 .6C7 8 4 18 1.4 29.4C7 21 11.2 11 10 .6Z" fill="#53301A" stroke="#53301A" stroke-width=".8" stroke-linejoin="round"/><path d="M9.2 4C7.6 10 5.6 17 3.4 23" stroke="#2f180a" stroke-width=".9" fill="none" stroke-linecap="round"/><path d="M7 13l2.800 -.800M4.400 21l-2.400 -.900" stroke="#FFE7B4" stroke-width=".8" stroke-linecap="round" fill="none"/>')

# ---------------- centang ----------------
def kotak(name,rimA,rimB,side,paper,ring=None,off=0):
    g=(f'<defs>{lg("r",(0,rimA),(1,rimB))}<filter id="b" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="1.4"/></filter></defs>'
       f'<rect x="4" y="{6+off}" width="27" height="{26-off}" rx="7" fill="#4a2a14" opacity=".34" filter="url(#b)"/>'
       f'<rect x="1.5" y="{3+off}" width="29" height="{28-off}" rx="7" fill="{side}"/>'
       f'<rect x="1.5" y="{1+off}" width="29" height="27" rx="7" fill="url(#r)"/>'
       f'<path d="M3.4 {18+off}V{8+off}Q3.4 {2.9+off} 8.4 {2.9+off}H22" fill="none" stroke="#FFF1CF" stroke-width="1.2" stroke-linecap="round"/>'
       f'<rect x="5" y="{4.5+off}" width="22" height="20" rx="4" fill="{side}"/>'
       f'<rect x="6" y="{5.8+off}" width="21" height="18.7" rx="3.2" fill="{paper}"/>')
    if ring: g+=f'<rect x="5" y="{4.5+off}" width="22" height="20" rx="4" fill="none" stroke="{ring}" stroke-width="1.4"/>'
    svg(name,32,34,g)
kotak("centang-kotak-diam","#E3AE6C","#B27B40","#7A4C20","#FFF9EE")
kotak("centang-kotak-sentuh","#F0BE7E","#C2894C","#855526","#FFFFFF","#3C8580")
kotak("centang-kotak-tekan","#CF9A5A","#A46F36","#6E431B","#F4EAD6",None,1.6)
kotak("centang-kotak-mati","#DED7D1","#C3BBB6","#948C90","#E9E5E1")
def cap(name,ink,op):
    g=(f'<defs><filter id="n" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".55" numOctaves="2" seed="5"/></filter>'
       f'<mask id="m" maskUnits="userSpaceOnUse" x="0" y="0" width="32" height="32"><rect width="32" height="32" fill="#fff"/><rect width="32" height="32" filter="url(#n)" opacity=".42"/></mask></defs>'
       f'<g mask="url(#m)" opacity="{op}"><g transform="rotate(-13 16 17)" fill="{ink}">'
       '<path d="M16 16.2C20.2 16 24.4 21 24 24.6C23.6 28 20.4 27.4 18.6 26.4C16.9 25.6 15.2 25.6 13.5 26.4C11.600 27.400 8.400 28 8 24.600C7.600 21 11.800 16.400 16 16.200Z"/>'
       '<ellipse cx="6.4" cy="16.4" rx="3.1" ry="4" transform="rotate(-28 6.4 16.4)"/><ellipse cx="12.2" cy="9.4" rx="3.2" ry="4.3" transform="rotate(-9 12.2 9.4)"/><ellipse cx="20" cy="9.4" rx="3.2" ry="4.3" transform="rotate(9 20 9.4)"/><ellipse cx="25.8" cy="16.4" rx="3.1" ry="4" transform="rotate(28 25.8 16.4)"/>'
       '</g></g>')
    svg(name,32,32,g)
cap("centang-cap-tinta","#2B2233",".96")
cap("centang-cap-tinta-mati","#6A5F72",".8")
def kaki():
    # satu siluet: lengan yang melebar jadi telapak, empat jari bergerombol di ujungnya
    badan="M76 -2C62 2 48 12 38 19C32 22 24 21 18 25C12 29 9 33 9 37C4 39 4 47 10 49C10 55 18 58 23 54C25 60 36 60 38 54C43 57 50 53 47 46C51 42 51 38 50 35C56 28 66 20 80 14Z"
    g=(f'<defs><linearGradient id="f" gradientUnits="userSpaceOnUse" x1="34" y1="10" x2="56" y2="40"><stop offset="0" stop-color="#FFC274"/><stop offset=".5" stop-color="#F2913D"/><stop offset="1" stop-color="#B85F1C"/></linearGradient>'
       f'<radialGradient id="k" gradientUnits="userSpaceOnUse" cx="23" cy="47" r="25"><stop offset="0" stop-color="#FFF6EA"/><stop offset=".72" stop-color="#FFF6EA"/><stop offset=".9" stop-color="#FFF6EA" stop-opacity=".85"/><stop offset="1" stop-color="#FFF6EA" stop-opacity="0"/></radialGradient>'
       f'<clipPath id="c"><path d="{badan}"/></clipPath><filter id="b" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="2.200"/></filter>'
       f'<filter id="h" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="1.700"/></filter></defs>'
       f'<path d="{badan}" transform="translate(3 6)" fill="#3a1f0c" opacity=".3" filter="url(#b)"/>'
       f'<path d="{badan}" fill="url(#f)"/><g clip-path="url(#c)">'
       '<g fill="none" stroke="#B85F1C" stroke-width="4" stroke-linecap="round" opacity=".85"><path d="M44 9q9 4 12 14"/><path d="M55 2q9 4 12 14"/><path d="M36 17q7 3 9 10"/></g>'
       '<circle cx="23" cy="47" r="25" fill="url(#k)"/>'
       # bayang tepi kanan bawah dan terang kiri atas
       f'<path d="M80 14C66 20 56 28 50 35C51 38 51 42 47 46C50 53 43 57 38 54C36 60 25 60 23 54" fill="none" stroke="#7a3d10" stroke-width="7" opacity=".4" filter="url(#h)"/>'
       '<path d="M10 38C11 30 20 24 30 22C42 19 54 6 70 0" fill="none" stroke="#FFF3DC" stroke-width="4" opacity=".9" filter="url(#h)"/></g>'
       # sela jari
       '<g fill="none" stroke="#B48C62" stroke-width="1.700" stroke-linecap="round"><path d="M10 49C12 45 15 43 18 42"/><path d="M23 54C23 50 24 47 26 45"/><path d="M38 54C37 50 37 47 37 44"/></g>'
       '<g fill="none" stroke="#fff" stroke-width="1.500" stroke-linecap="round" opacity=".9"><path d="M8 42q1 -3.500 4.500 -4"/><path d="M13 49.500q2 -3 5.500 -2.500"/><path d="M27 50q2.500 -2.500 6 -1"/><path d="M40 47q3 -1.500 4.500 .500"/></g>')
    svg("centang-kaki",72,62,g)
kaki()
svg("centang-fokus",40,42,'<rect x="3" y="3" width="34" height="36" rx="10" fill="none" stroke="#FFF9EE" stroke-width="5"/><rect x="3" y="3" width="34" height="36" rx="10" fill="none" stroke="#245A58" stroke-width="2.4" stroke-dasharray="6 3.6"/>')

# ---------------- pilihan turun: kotak kardus ----------------
def pt(suf,a,b,side,edge,flute,hole):
    g=(f'<defs>{lg("f",(0,a),(1,b))}</defs>'
       '<rect x="3" y="8" width="84" height="28" rx="4" fill="#3a1f0c" opacity=".34"/>'
       f'<rect x="1" y="6" width="84" height="28" rx="3" fill="{side}"/>'
       f'<rect x="1" y="6" width="84" height="25" rx="3" fill="url(#f)"/>'
       f'<path d="M2.2 29V9" stroke="{edge}" stroke-width="1.2" stroke-linecap="round"/><path d="M84 9V30" stroke="{side}" stroke-width="2"/>'
       f'<path d="M7 7V31M79 7V31" stroke="{side}" stroke-width=".8" opacity=".55"/><path d="M8 7V31M80 7V31" stroke="{edge}" stroke-width=".7" opacity=".6"/>'
       f'<rect x="1" y="6" width="84" height="5" fill="#3a1f0c" opacity=".2"/>')
    svg("pilihan-turun-kotak"+suf,88,36,g,' data-slice="10 12 10 12"')
    # tutup: lembar atas, lalu irisan kardus bergelombang (periode 4 px)
    w=f'M6 9.6'
    for x in range(6,84,4): w+=f'q1 -2 2 0q1 2 2 0'
    g=(f'<defs>{lg("t",(0,edge),(.5,a),(1,b))}</defs>'
       '<rect x="3" y="4" width="87" height="11" rx="2" fill="#3a1f0c" opacity=".32"/>'
       f'<rect x="0" y="0" width="90" height="12.5" rx="2" fill="{side}"/>'
       f'<rect x="1" y="7.6" width="88" height="4" fill="{flute}"/>'
       f'<path d="{w}" fill="none" stroke="{edge}" stroke-width="1.1"/>'
       f'<rect x="0" y="0" width="90" height="7.6" rx="2" fill="url(#t)"/>'
       f'<path d="M2 .8H88" stroke="{edge}" stroke-width="1" stroke-linecap="round"/>')
    svg("pilihan-turun-tutup"+suf,90,16,g,' data-slice="6 7 6 7"')
    svg("pilihan-turun-lubang"+suf,88,16,f'<defs>{lg("h",(0,hole),(1,side))}</defs><rect x="2" y="1" width="82" height="13" rx="2" fill="url(#h)"/><path d="M2 2L11 6V14H2Z" fill="{b}"/><path d="M84 2L75 6V14H84Z" fill="{side}"/>',' data-slice="6 12 6 12"')
pt("","#D59A58","#BE8041","#85561F","#F6CF98","#8F5F2E","#3d2210")
pt("-mati","#CFC8C2","#B9B1AC","#857D81","#EEEAE6","#8d868a","#5a5256")
for suf,c in (("","#F4E2B0"),("-mati","#E6E2DF")):
    z="M2 1L30 2L28.5 4L30.5 6L29 8L30 11L2 12L3.5 9L1.5 7L3 5L1.5 3Z"
    svg("pilihan-turun-selotip"+suf,32,14,f'<path d="{z}" transform="translate(1 1.4)" fill="#3a1f0c" opacity=".22"/><path d="{z}" fill="{c}" opacity=".88"/><path d="M4 3.2H28" stroke="#fff" stroke-width="1.2" opacity=".65"/><path d="M5 9.5C12 8.6 20 10.4 27 9" stroke="#b89a5a" stroke-width=".6" fill="none" opacity=".6"/>')
def label(suf,p,s):
    svg("pilihan-turun-label"+suf,40,22,f'<rect x="1.5" y="2" width="38" height="20" rx="3" fill="#6b4019" opacity=".25"/><rect x="0" y="0" width="38.5" height="20.5" rx="3" fill="{p}"/><path d="M2 19.800H36" stroke="{s}" stroke-width="1"/>',' data-slice="5 6 5 6"')
label("","#FFF9EE","#DCC8A6");label("-mati","#ECE8E5","#C6BEBA")
def panah(suf,k):
    svg("pilihan-turun-panah"+suf,18,18,f'<circle cx="9.800" cy="10.200" r="7.600" fill="#4a2a14" opacity=".28"/><circle cx="9" cy="9" r="7.800" fill="{k[0]}"/><circle cx="9" cy="8.400" r="6.800" fill="{k[1]}"/><path d="M5.600 7.200L9 10.800L12.400 7.200" fill="none" stroke="#FFF9EE" stroke-width="2.200" stroke-linecap="round" stroke-linejoin="round"/>')
panah("",("#245A58","#3C8580"));panah("-mati",("#7d767a","#9d969a"))
g=(f'<defs>{lg("s",(0,"#EBC08A"),(1,"#C58E52"))}</defs>'
   '<rect x="3" y="4" width="84" height="56" rx="9" fill="#3a1f0c" opacity=".28"/>'
   '<rect x="0" y="0" width="86" height="57" rx="8" fill="#9C6832"/><rect x="0" y="0" width="86" height="54" rx="8" fill="url(#s)"/>'
   '<path d="M2 40V9Q2 2 9 2H74" fill="none" stroke="#FFE7BD" stroke-width="1.300" stroke-linecap="round"/>'
   '<rect x="4" y="5" width="78" height="46" rx="5" fill="#8F5E2C"/><rect x="5" y="6.500" width="77" height="44.500" rx="4" fill="#FFF9EE"/>')
svg("pilihan-turun-daftar",90,62,g,' data-slice="12 12 14 12"')
g=(f'<defs>{lg("p",(0,"#FBB4BF"),(1,"#F29AA8"))}</defs><rect x="0" y="1" width="60" height="27" rx="9" fill="#C4637A"/><rect x="0" y="0" width="60" height="25.500" rx="9" fill="url(#p)"/>'
   '<path d="M7 2H53" stroke="#FFD9DF" stroke-width="1.200" stroke-linecap="round"/>'
   '<path d="M12 4.500H48M12 21.500H48" stroke="#FFF6EA" stroke-width="1" stroke-dasharray="3 3" fill="none"/>')
svg("pilihan-turun-sorot",60,28,g,' data-slice="10 12 10 12"')
s=open(A+"centang-cap-tinta.svg").read().replace('id="n"','id="n2"').replace('url(#n)','url(#n2)')
open(A+"pilihan-turun-tanda.svg","w").write(s)
svg("pilihan-turun-fokus",48,44,'<rect x="3" y="3" width="42" height="38" rx="10" fill="none" stroke="#FFF9EE" stroke-width="5"/><rect x="3" y="3" width="42" height="38" rx="10" fill="none" stroke="#245A58" stroke-width="2.400"/>',' data-slice="14 14 14 14"')

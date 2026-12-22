from umum import *
from kucing import *
import random, math

# ---------- tikar ----------
d = lg('a',[(0,'#5aa39d'),(1,'#2d6a67')],0,0,0,1) + blur('b',3) + serat('s',260,60,.5,.9,8)
i = ('<ellipse cx="136" cy="38" rx="122" ry="20" fill="#3a2408" opacity=".35" filter="url(#b)"/>'
     '<ellipse cx="130" cy="34" rx="124" ry="22" fill="#245A58"/><ellipse cx="130" cy="30" rx="124" ry="22" fill="url(#a)"/>'
     '<ellipse cx="130" cy="30" rx="124" ry="22" fill="#10302f" opacity=".4" mask="url(#s)"/>'
     '<ellipse cx="130" cy="30" rx="114" ry="17.500" fill="none" stroke="#bfe4dc" stroke-width="1.4" stroke-dasharray="5 4" opacity=".75"/>')
simpan('progres-tikar',260,60,i,d)

# ---------- mangkuk enamel 140x82 ; bibir: elips pusat (70,30) rx 62 ry 17 ----------
d = lg('in',[(0,'#c9b894'),(.5,'#f4e8cd'),(1,'#fffaee')],0,0,0,1) + blur('b',2.4)
i = ('<ellipse cx="70" cy="30" rx="65" ry="19" fill="url(#in)"/>'
     '<path d="M11 31C16 18 45 15 70 15C97 15 124 19 129 31C116 22 95 21 70 21C45 21 24 23 11 31Z" fill="#8d7750" opacity=".45" filter="url(#b)"/>'
     '<path d="M5 30C5 6 135 6 135 30" fill="none" stroke="#FFF9EE" stroke-width="4.2"/>'
     '<path d="M5 29C6 8 134 8 135 29" fill="none" stroke="#2f4a78" stroke-width="1.4"/>')
simpan('progres-mangkuk-belakang',140,82,i,d)
d = (lg('a',[(0,'#ff8175'),(.4,'#E2483D'),(1,'#96221b')],0,0,1,.35) + blur('b',2) + blur('b1',.8))
badan = 'M5 30C5 53 135 53 135 30C133 48 126 66 114 73C96 82 44 82 26 73C14 66 7 48 5 30Z'
i = (f'<path d="{badan}" fill="url(#a)"/>'
     '<path d="M26 72C46 80 94 80 114 72L112 75C94 84 46 84 28 75Z" fill="#7d1c17"/>'
     '<path d="M14 47C18 60 25 68 34 71" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round" opacity=".55" filter="url(#b)"/>'
     '<path d="M13 43C14 47 15 49 16 51" fill="none" stroke="#fff" stroke-width="2.600" stroke-linecap="round" opacity=".95"/>'
     '<path d="M122 52C118 63 112 69 104 72" fill="none" stroke="#ff9d90" stroke-width="2" stroke-linecap="round" opacity=".6" filter="url(#b1)"/>'
     # lukisan ikan
     '<g fill="#FFF9EE"><path d="M52 62C60 52 76 52 84 62C76 72 60 72 52 62Z"/><path d="M82 62 94 54Q91 62 94 70Z"/><circle cx="61" cy="59.600" r="2.200" fill="#96221b"/><path d="M68 56q4 6 0 12" fill="none" stroke="#e59a90" stroke-width="1.4"/></g>'
     # bibir depan
     '<path d="M5 30C5 54 135 54 135 30" fill="none" stroke="#FFF9EE" stroke-width="5.400"/>'
     '<path d="M4 32C9 55 131 55 136 32" fill="none" stroke="#2f4a78" stroke-width="1.6"/>'
     '<path d="M9 36C20 48 46 49 60 49.400" fill="none" stroke="#fff" stroke-width="1.6" stroke-linecap="round"/>')
simpan('progres-mangkuk-depan',140,82,i,d)

# ---------- kibble ----------
def kib(x,y,s,rot,jenis,warna):
    terang,dasar,gelap = warna
    if jenis==0: b='M-6 0C-6-4.500-3-6 0-6S6-4.500 6 0 3 5.500 0 5.500-6 4.500-6 0Z'
    elif jenis==1: b='M0-6.500C2-6.500 7 2.500 5.500 4.500S-5.500 6.500-5.500 4.500-2-6.500 0-6.500Z'
    else: b='M-7 0C-4-5 2-5 4-1L7-4Q6 0 7 4L4 1C2 5-4 5-7 0Z'
    return (f'<path d="{b}" fill="#4b2708" opacity=".55" transform="translate({x+1:.1f} {y+1.8:.1f}) rotate({rot:.0f}) scale({s*.96})"/>'
            f'<g transform="translate({x:.1f} {y:.1f}) rotate({rot:.0f}) scale({s})">'
            f'<path d="{b}" fill="{gelap}"/><path d="{b}" fill="{dasar}" transform="translate(-.500 -.900) scale(.88)"/>'
            f'<ellipse cx="-1.800" cy="-2.200" rx="2.200" ry="1.300" fill="{terang}"/></g>')
WARNA_K=[('#ffd08a','#d18a3e','#80471a'),('#eeb071','#b56b30','#643410'),('#ffe0a6','#e8a853','#94591f')]
r = random.Random(8)
# tumpukan: gundukan, lebar 118, puncak y=4, dasar y=62
i = '<path d="M15 38C28 24 44 17 62 17S96 24 109 38C110 55 90 64 62 64S14 55 15 38Z" fill="#8a541f"/>'
titik=[]
for _ in range(36):
    x=r.uniform(19,105); u=(x-62)/52; atas=13+25*u*u
    y=r.uniform(atas,54)
    titik.append((y,x))
for y,x in sorted(titik):
    i+=kib(x,y,r.uniform(1.85,2.1),r.uniform(0,360),r.choice([0,0,1,2]),r.choice(WARNA_K))
simpan('progres-kibble-tumpukan',124,70,i)
for n,(j,w) in enumerate(((0,0),(1,1),(2,2)),1):
    simpan(f'progres-kibble-{n}',18,18,kib(8.500,8.500,1.1,(n*47),j,WARNA_K[w]))
simpan('progres-kibble-sisa',44,16, kib(8,9,.8,20,0,WARNA_K[0])+kib(27,6,.7,200,1,WARNA_K[1])+kib(36,10,.75,90,2,WARNA_K[2]))

# ---------- kucing oranye ----------
bd = rg('bd',[(0,'#ffbe70'),(.55,'#F2913D'),(1,'#b0581a')],.3,.22,.85) + blur('by',2.4)
i = ('<ellipse cx="62" cy="103" rx="48" ry="6" fill="#2d1a04" opacity=".4" filter="url(#by)"/>'
     '<path d="M38 44C24 56 18 76 22 92C24 102 36 103 48 102L84 102C102 102 108 90 104 76C99 58 84 44 66 40Z" fill="url(#bd)"/>'
     '<path d="M37 46C26 57 21 72 22 88" fill="none" stroke="#ffe0b4" stroke-width="2" stroke-linecap="round" opacity=".8"/>'
     '<g fill="#c96a1f" opacity=".85"><path d="M104 74q-12-2-17 4 8 0 17 2Z"/><path d="M100 62q-11 0-15 7 7-2 16-1Z"/><path d="M92 51q-10 2-12 9 6-4 14-5Z"/></g>'
     '<path d="M68 101C62 80 78 68 92 74C104 80 104 96 96 101Z" fill="url(#bd)"/><path d="M69 90C70 78 82 71 92 75" fill="none" stroke="#ffe0b4" stroke-width="1.600" opacity=".7" stroke-linecap="round"/>'
     # kaki depan: pangkal memudar ke badan
     '<path d="M50 70C54 82 53 94 52 100" fill="none" stroke="#a75014" stroke-width="3" opacity=".55" stroke-linecap="round" filter="url(#bl)"/>'
     '<path d="M31 66C30 78 31 92 32 99Q33 103 40 103T47 98C48 88 49 76 47 66Z" fill="url(#kk)"/>'
     '<path d="M50 66C49 78 50 90 51 99Q52 103 59 103T66 98C67 88 68 76 66 66Z" fill="url(#kk)"/>'
     '<path d="M32 72C31 82 32 90 33 96M51 72C50 82 51 90 52 96" fill="none" stroke="#ffe0b4" stroke-width="1.3" opacity=".75" stroke-linecap="round"/>'
     '<ellipse cx="44" cy="50" rx="20" ry="7" fill="#8c3f0d" opacity=".35" filter="url(#by)"/>'
     '<path d="M35 50C44 57 58 57 65 50C68 62 63 74 55 80L52 76 49 84 45 77 41 79C35 70 33 60 35 50Z" fill="#FFF6EA" filter="url(#b05)"/>'
     '<ellipse cx="39" cy="99" rx="9" ry="5.500" fill="#FFF6EA"/><ellipse cx="58.500" cy="99" rx="9" ry="5.500" fill="#f6e6d4"/>'
     '<path d="M36 98v5M42 98v5M55.500 98v5M61.500 98v5" stroke="#c9a58c" stroke-width="1.2" stroke-linecap="round"/>')
bd += blur('b05',.7) + blur('bl',2.2) + lg('kk',[(0,'#f49a44',0),(.35,'#F9A552'),(1,'#d9731f')],0,0,0,1)
simpan('progres-kucing-badan',116,112,i,bd)
for n,g,m in (('kepala','buka','diam'),('kepala-kedip','tutup','diam'),('kepala-makan','tutup','buka'),('kepala-kenyang','senang','diam')):
    simpan('progres-kucing-'+n, 74, 68, f'<g transform="translate(1 0) scale(.72)">{kepala("oranye",g,m)}</g>', defs_kucing('oranye'))
d = lg('e',[(0,'#ffb05e'),(1,'#c2661f')],0,0,0,1)
i = ('<path d="M6 42C26 46 42 36 38 20C36 10 40 6 45 7" fill="none" stroke="url(#e)" stroke-width="11" stroke-linecap="round"/>'
     '<path d="M6 42C26 46 42 36 38 20C36 10 40 6 45 7" fill="none" stroke="#c06a1f" stroke-width="11" stroke-dasharray="4 9" stroke-dashoffset="-12" opacity=".75"/>'
     '<path d="M42.500 7.500 45 7" stroke="#FFF6EA" stroke-width="10" stroke-linecap="round"/>')
simpan('progres-kucing-ekor',54,52,i,d)

# label angka
d = lg('a',[(0,'#FFFDF5'),(1,'#F3E3C0')],0,0,0,1)+blur('b',1.400)
i = ('<rect x="6" y="7" width="66" height="28" rx="8" fill="#3b2408" opacity=".4" filter="url(#b)"/><rect x="4" y="4" width="66" height="29" rx="8" fill="#b99a66"/>'
     '<rect x="4" y="2" width="66" height="28" rx="8" fill="url(#a)"/><circle cx="11" cy="16" r="3" fill="#A8741A"/><circle cx="10.500" cy="15.500" r="2" fill="#4a3205"/>')
simpan('progres-label',76,38,i,d)

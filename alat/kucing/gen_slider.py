import math,random
A="D:/Ivy Personal asisten Marketing/ivy/desain-tema/kucing/aset/"
def svg(name,w,h,body,extra=""):
    open(A+name+".svg","w",encoding="utf-8").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"{extra}>{body}</svg>\n')
def norm(v):
    l=math.sqrt(sum(c*c for c in v));return [c/l for c in v]
def cross(a,b):return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
R=27;C=32
def arc(n,d):
    n=norm(n);u=norm(cross(n,[0.3,0.9,0.2] if abs(n[1])<.9 else [1,0,0]));v=cross(n,u)
    r=math.sqrt(1-d*d);pts=[]
    for i in range(145):
        t=i/144*2*math.pi
        p=[d*n[k]+r*(math.cos(t)*u[k]+math.sin(t)*v[k]) for k in range(3)]
        pts.append(p)
    # satu busur depan yang menerus
    start=next((i for i in range(144) if pts[i][2]<0),0)
    seg=[]
    for i in range(start,start+145):
        p=pts[i%144]
        if p[2]>=-0.04: seg.append((C+R*p[0],C+R*p[1]))
    return "M"+" L".join(f"{x:.1f} {y:.1f}" for x,y in seg) if len(seg)>2 else None
def strand(d,dark,mid,light,w=4.6):
    return (f'<path d="{d}" stroke="{dark}" stroke-width="{w+1.5}"/>'
            f'<path d="{d}" stroke="{mid}" stroke-width="{w-.3}"/>'
            f'<path d="{d}" stroke="{light}" stroke-width="1.5" stroke-dasharray="2.6 2.4" transform="translate(-.5 -.5)"/>')
def ball(name,base,dark,mid,light):
    random.seed(7)
    g=f'<defs><clipPath id="c"><circle cx="32" cy="32" r="{R+1.2}"/></clipPath></defs><circle cx="32" cy="32" r="{R+.6}" fill="{base}"/><g clip-path="url(#c)" fill="none" stroke-linecap="round">'
    bands=[([1,.2,.3],[-.75,-.5,-.25,0,.25,.5,.75]),
           ([-.3,1,.25],[-.72,-.5,-.28,.45,.68]),
           ([.75,.65,.2],[-.36,-.14,.08,.30]),
           ([.6,-.75,.45],[-.62,-.42,-.22]),
           ([-.15,.45,.9],[.55,.76]),
           ([.9,-.2,-.5],[.12,.34])]
    for n,ds in bands:
        for d in ds:
            p=arc(n,d)
            if p:g+=strand(p,dark,mid,light)
    g+='</g>'
    # serabut halus di tepi
    g+=f'<g fill="none" stroke="{mid}" stroke-width=".9" stroke-linecap="round" opacity=".85">'
    for i in range(26):
        a=random.random()*6.283;l=2+random.random()*2.4;k=random.random()*1.6-.8
        x,y=C+(R)*math.cos(a),C+R*math.sin(a)
        g+=f'<path d="M{x:.1f} {y:.1f}q{l*math.cos(a+k):.1f} {l*math.sin(a+k):.1f} {l*math.cos(a+k*2.2):.1f} {l*math.sin(a+k*2.2):.1f}"/>'
    g+='</g>'
    # satu helai lepas melintang (penanda putaran)
    g+=f'<g fill="none" stroke-linecap="round"><path d="M9 25C22 12 30 45 52 40" stroke="{dark}" stroke-width="5"/><path d="M9 25C22 12 30 45 52 40" stroke="{mid}" stroke-width="3.2"/><path d="M9 25C22 12 30 45 52 40" stroke="{light}" stroke-width="1.2" stroke-dasharray="2.4 2.6"/></g>'
    svg(name,64,64,g)
ball("slider-bola-helai","#B9332B","#9C2823","#E2483D","#F8968C")
ball("slider-bola-helai-mati","#8C8489","#756C73","#ABA3A7","#CDC6C9")
svg("slider-bola-cahaya",64,64,'<defs><radialGradient id="s" cx=".38" cy=".34" r=".68"><stop offset=".45" stop-color="#4a0d14" stop-opacity="0"/><stop offset=".8" stop-color="#4a0d14" stop-opacity=".22"/><stop offset="1" stop-color="#3a0812" stop-opacity=".58"/></radialGradient><radialGradient id="h" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#fff3dc" stop-opacity=".62"/><stop offset="1" stop-color="#fff3dc" stop-opacity="0"/></radialGradient></defs><circle cx="32" cy="32" r="28.2" fill="url(#s)"/><ellipse cx="23" cy="20" rx="15" ry="11" transform="rotate(-35 23 20)" fill="url(#h)"/>')
svg("slider-bola-bayang",64,64,'<defs><filter id="b" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3.2"/></filter></defs><ellipse cx="37" cy="51" rx="23" ry="8.5" fill="#4a2a14" opacity=".42" filter="url(#b)"/>')
svg("slider-fokus",72,72,'<circle cx="36" cy="36" r="33" fill="none" stroke="#FFF9EE" stroke-width="5"/><circle cx="36" cy="36" r="33" fill="none" stroke="#245A58" stroke-width="2.6" stroke-dasharray="7 4.4"/>')
# alur kayu birch, 9-slice
def alur(name,top,mid,groove1,groove2,lip,grain):
    g=(f'<defs><linearGradient id="w" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{mid}"/></linearGradient>'
       f'<linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{groove1}"/><stop offset="1" stop-color="{groove2}"/></linearGradient></defs>'
       f'<rect x="1.5" y="2.5" width="46" height="13" rx="6.5" fill="#5a3416" opacity=".18"/>'
       f'<rect x="0" y="0" width="47" height="14.5" rx="7" fill="{lip}"/>'
       f'<rect x="0" y="0" width="47" height="12.5" rx="6.2" fill="url(#w)"/>'
       f'<path d="M5 1.1H42" stroke="#fff4d8" stroke-width="1" stroke-linecap="round" opacity=".85"/>'
       f'<rect x="3.5" y="3.2" width="40" height="6.6" rx="3.3" fill="url(#g)"/>'
       f'<path d="M6 10.2H41" stroke="#ffe9bd" stroke-width=".9" stroke-linecap="round" opacity=".8"/>'
       f'<g fill="none" stroke="{grain}" stroke-width=".55" opacity=".6"><path d="M2 2.3C12 1.6 18 3 28 2.2S42 2.6 46 2"/><path d="M1 11.2C10 12 20 10.6 30 11.4S42 10.8 47 11.6"/><path d="M3 5.4q2 1.4 0 2.8M44 4.6q-2 1.8 0 3.6"/></g>')
    svg(name,48,16,g,' data-slice="7 10 8 10"')
alur("slider-alur","#F0CE97","#D8A468","#7E5128","#B98048","#A9743C","#A9743C")
alur("slider-alur-mati","#DDD6D0","#C3BBB6","#8C8488","#ABA4A6","#9A9296","#9A9296")
# pasak kayu tegak dengan lilitan benang (bukan bentuk tombol)
def pasak(nama,a,b,c,side,y0,y1,y2,bayang):
    body=(f'<defs><linearGradient id="p" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="{a}"/><stop offset=".45" stop-color="{b}"/><stop offset="1" stop-color="{c}"/></linearGradient></defs>'
          f'<ellipse cx="12.5" cy="17.5" rx="6" ry="2.6" fill="{bayang}" opacity=".36"/>'
          f'<path d="M6.6 4.2V15.6Q10 18.6 13.4 15.6V4.2Z" fill="url(#p)"/>'
          f'<ellipse cx="10" cy="4.2" rx="4.4" ry="2.9" fill="{side}"/><ellipse cx="9.7" cy="3.6" rx="3.9" ry="2.4" fill="{a}"/><ellipse cx="9.8" cy="3.7" rx="1.9" ry="1.1" fill="none" stroke="{side}" stroke-width=".6"/>')
    for y in (7.4,9.8,12.2):
        d=f'M5.6 {y+.6}Q10 {y+3} 14.4 {y-1}'
        body+=(f'<g fill="none" stroke-linecap="round"><path d="{d}" stroke="{y0}" stroke-width="2.8"/><path d="{d}" stroke="{y1}" stroke-width="1.9"/>'
               f'<path d="M6.4 {y+.7}Q8.6 {y+1.7} 10.6 {y+1}" stroke="{y2}" stroke-width=".7"/></g>')
    svg(nama,20,20,body)
pasak("slider-pasak","#FFE4B5","#D8A468","#8A5A2C","#A9743C","#98251F","#E2483D","#FA9F95","#4a2a14")
pasak("slider-pasak-mati","#F1ECE8","#C3BBB6","#857D81","#948C90","#756C73","#ABA3A7","#D6D0D3","#4a3a34")

# ---------- benang (ubin 60x14 untuk repeat-x, dan ekor di bawah bola) ----------
def benang_svg(pts, tebal, w, tandai):
    def d(dx, dy): return "M" + " L".join(f"{x+dx:.2f},{y+dy:.2f}" for x, y in pts)
    def garis(dx, dy, warna, l, a=1):
        return f'<path d="{d(dx,dy)}" stroke="{warna}" stroke-width="{l:.2f}" opacity="{a}"/>'
    s = garis(1.6, 2.6, "#3E1E0E", tebal+2.4, .16) + garis(1.2, 2.2, "#3E1E0E", tebal, .26) + garis(0, 0, w[0], tebal) + garis(-.2, -.3, w[1], tebal-1.1)
    for x, y, tx, ty, n in tandai:
        nx, ny, h = -ty, tx, tebal/2 - .25
        s += f'<path d="M{x-nx*h-tx*1.4:.2f},{y-ny*h-ty*1.4:.2f} Q{x+tx*.5:.2f},{y+ty*.5:.2f} {x+nx*h+tx*1.4:.2f},{y+ny*h+ty*1.4:.2f}" stroke="{w[0]}" stroke-width=".95"/>'
        s += f'<path d="M{x-nx*h*.65+tx*.4:.2f},{y-ny*h*.65+ty*.4:.2f} L{x+tx*1.9:.2f},{y+ty*1.9:.2f}" stroke="{w[2]}" stroke-width=".8"/>'
        if n % 4 == 0:
            k = 1 if n % 8 == 0 else -1
            s += f'<path d="M{x+nx*h*k:.2f},{y+ny*h*k:.2f} Q{x+nx*(h+1.6)*k+tx:.2f},{y+ny*(h+1.6)*k+ty:.2f} {x+nx*(h+1.8)*k+tx*2.6:.2f},{y+ny*(h+1.8)*k+ty*2.6:.2f}" stroke="{w[1]}" stroke-width=".45"/>'
    return f'<g fill="none" stroke-linecap="round" stroke-linejoin="round">{s}</g>'
def gelombang(x): return 7 + math.sin(2*math.pi*x/60)*1.5 + math.sin(4*math.pi*x/60)*.35
for akhiran, warna in (("", ("#98251F", "#E2483D", "#FA9F95")), ("-mati", ("#756C73", "#ABA3A7", "#D6D0D3"))):
    pts = [(x, gelombang(x)) for x in range(-12, 73, 2)]
    tanda = []
    for x in range(-12, 73, 3):
        ty = (gelombang(x+.5) - gelombang(x-.5)); l = math.hypot(1, ty)
        tanda.append((x, gelombang(x), 1/l, ty/l, (x % 60)//3))       # berulang tiap 60 px
    svg("slider-benang"+akhiran, 60, 14, benang_svg(pts, 4.6, warna, tanda))
    sudut, x, y = .3, 6.0, 8.0; ekor = [(x, y)]; tanda = []
    for i, beda in enumerate([0, .15, .1, -.05, -.3, -.45, -.55, -.55, -.5]):
        sudut += beda; x += math.cos(sudut)*2.6; y += math.sin(sudut)*2.6; ekor.append((x, y))
        tanda.append((x, y, math.cos(sudut), math.sin(sudut), i+1))
    svg("slider-benang-ekor"+akhiran, 36, 30, benang_svg(ekor, 3.5, warna, tanda))

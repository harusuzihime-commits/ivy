# Pembangkit aset SVG grup tombol (hanya filter yang didukung SPEC: blur, turbulence, composite)
import random, sys
from pathlib import Path
OUT = Path(r"D:\Ivy Personal asisten Marketing\ivy\desain-tema\kucing\aset")
T = "#2B2233"

def stop(o, c, a=1):
    return f'<stop offset="{o}" stop-color="{c}" stop-opacity="{a}"/>'
def lg(i, stops, x1=0, y1=0, x2=0, y2=1, user=False):
    u = ' gradientUnits="userSpaceOnUse"' if user else ''
    return f'<linearGradient id="{i}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"{u}>' + ''.join(stop(*s) for s in stops) + '</linearGradient>'
def rg(i, stops, cx, cy, r, user=False):
    u = ' gradientUnits="userSpaceOnUse"' if user else ''
    return f'<radialGradient id="{i}" cx="{cx}" cy="{cy}" r="{r}"{u}>' + ''.join(stop(*s) for s in stops) + '</radialGradient>'
def blur(i, s):
    return f'<filter id="{i}" filterUnits="userSpaceOnUse" x="-20" y="-20" width="300" height="100" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="{s}"/></filter>'
def clip(i, d):
    return f'<clipPath id="{i}"><path d="{d}"/></clipPath>'
def grain(i, seed, f=0.85, k=3.2, o=-1.45):
    return (f'<filter id="{i}" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB">'
            f'<feTurbulence type="fractalNoise" baseFrequency="{f}" numOctaves="2" seed="{seed}" result="n"/>'
            f'<feComposite in="SourceGraphic" in2="n" operator="in" result="m"/>'
            f'<feComposite in="m" in2="m" operator="arithmetic" k1="0" k2="{k}" k3="0" k4="{o}"/></filter>')
def svg(nama, w, h, defs, body, slice_=None):
    s = f' data-slice="{slice_}"' if slice_ else ''
    (OUT / f"{nama}.svg").write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"{s}>\n<defs>{defs}</defs>\n{body}\n</svg>\n', encoding="utf-8")

def serat(w, h, n, seed, terang, gelap, op=.35):
    r = random.Random(seed); out = []
    for i in range(n):
        x, y = r.uniform(0, w), r.uniform(0, h); dx, dy = r.uniform(-2.2, 2.2), r.uniform(-1.4, 1.4)
        c = terang if i % 2 else gelap
        out.append(f'<path d="M{x:.1f},{y:.1f}q{dx/2+r.uniform(-.8,.8):.1f},{dy/2-.7:.1f} {dx:.1f},{dy:.1f}" stroke="{c}" stroke-width=".45" stroke-linecap="round" opacity="{op}" fill="none"/>')
    return ''.join(out)

def bintik(w, h, n, seed, warna, op, tebal):
    r = random.Random(seed)
    d = "".join(f"M{r.uniform(0,w):.1f} {r.uniform(0,h):.1f}h.1" for _ in range(n))
    return f'<path d="{d}" stroke="{warna}" stroke-width="{tebal}" stroke-linecap="round" opacity="{op}" fill="none"/>'
def bahan(w, h, clipid="c", seed=7, serat_n=0, terang="#fff", gelap="#000", op=.3):
    """butiran felt terang + gelap (vektor, ringan dirender), dibatasi bentuk"""
    n = int(w*h*.11)
    return (f'<g clip-path="url(#{clipid})">{bintik(w,h,n,seed+1,"#fff",.2,.8)}{bintik(w,h,n,seed+2,"#3a1c08",.13,.8)}'
            f'{serat(w,h,serat_n,seed,terang,gelap,op)}</g>')
GR = lambda: ""

def tepi(d, terang, gelap, ot=.85, og=.7, wt=2.4, wg=3.6):
    """tepi terang kiri-atas dan tepi gelap kanan-bawah"""
    return (f'<g clip-path="url(#c)"><g transform="translate(.9 1.3)"><path d="{d}" fill="none" stroke="{terang}" stroke-width="{wt}" opacity="{ot}" filter="url(#b1)"/></g>'
            f'<g transform="translate(-1 -1.9)"><path d="{d}" fill="none" stroke="{gelap}" stroke-width="{wg}" opacity="{og}" filter="url(#b2)"/></g></g>')

def jahit(d, benang="#FFE6C4", alur="#8A3F0C", dash="3.6 2.8"):
    return (f'<g fill="none" stroke-linecap="round" stroke-dasharray="{dash}">'
            f'<g transform="translate(.6 .9)"><path d="{d}" stroke="{alur}" stroke-width="1.5" opacity=".55"/></g>'
            f'<path d="{d}" stroke="{benang}" stroke-width="1.15"/></g>')

def bayang(nama, w, h, d, sl, o=.42, s=2.6, tx=0, ty=0):
    svg(nama, w, h, blur("b", s), f'<g transform="translate({tx} {ty})"><path d="{d}" fill="#140c18" opacity="{o}" filter="url(#b)"/></g>', sl)

def sisi(nama, d, w, h, c0, c1, c2, sl):
    defs = lg("s", [(0, c0), (.035, c1), (.1, c2), (.88, c2), (1, c0)], x2=1, y2=0) + lg("v", [(0, "#000", 0), (.72, "#000", 0), (1, "#000", .38)]) + clip("c", d) + GR() + blur("b1", .6)
    body = (f'<path d="{d}" fill="url(#s)"/>{bahan(w,h)}<path d="{d}" fill="url(#v)"/>'
            f'<g clip-path="url(#c)"><g transform="translate(0 -1.4)"><path d="{d}" fill="none" stroke="#fff" stroke-width="1" opacity=".3" filter="url(#b1)"/></g></g>')
    svg(nama, w, h, defs, body, sl)

# ---------------- TOMBOL UTAMA ----------------
W, H = 240, 28
DU = "M22,.5H218C228,.5 232.6,3.6 235.4,9C239.8,14 240.4,21.6 235.6,25.4C231.6,28.4 225,28 218,26.6H22C15,28 8.4,28.4 4.4,25.4C-.4,21.6 .2,14 4.6,9C7.4,3.6 12,.5 22,.5Z"
DUj = "M22,3.8H218C225.6,3.8 229.4,6 232,10.6C235.6,15 236,20 233,22.6C230,24.8 225,24 218,23.2H22C15,24 10,24.8 7,22.6C4,20 4.4,15 8,10.6C10.6,6 14.4,3.8 22,3.8Z"
PAL = {  # atas, tengah, bawah, terang, gelap, benang, alur
 "diam":  ("#FFB467", "#F7983F", "#E9822D", "#FFE9C9", "#A24E12", "#FFE8C8", "#8A3F0C"),
 "sentuh":("#FFC27A", "#FFA649", "#F28D33", "#FFF3DA", "#AC5513", "#FFF3DE", "#8A3F0C"),
 "tekan": ("#E8852F", "#F19139", "#F59E48", "#FFD9A8", "#8C400C", "#FFDDB4", "#76340A"),
 "mati":  ("#DAD4DD", "#C6BFCA", "#B5ADBB", "#F6F3F7", "#7A7182", "#EFEBF1", "#736A7B")}
for st, (a, m, b, te, ge, bn, al) in PAL.items():
    tk = st == "tekan"
    defs = (lg("f", [(0, a), (.55, m), (1, b)]) + rg("kiri", [(0, "#fff", .1 if tk else .34), (1, "#fff", 0)], 8, 2, 28, True)
            + rg("kanan", [(0, ge, .5), (1, ge, 0)], 238, 28, 30, True)
            + lg("cek", [(0, ge, .28), (.4, ge, 0)]) + lg("pantul", [(.75, "#FFD9A0", 0), (1, "#FFD9A0", .45)])
            + clip("c", DU) + GR() + blur("b1", .7) + blur("b2", 1.5))
    body = f'<path d="{DU}" fill="url(#f)"/><path d="{DU}" fill="url(#kiri)"/><path d="{DU}" fill="url(#kanan)"/>'
    body += bahan(W, H, seed=5, serat_n=190, terang=te, gelap=ge, op=.3)
    if tk: body += f'<path d="{DU}" fill="url(#cek)"/>'
    else: body += f'<path d="{DU}" fill="url(#pantul)"/>'
    body += tepi(DU, te, ge, .45 if tk else .95, .45 if tk else .75)
    body += jahit(DUj, bn, al)
    svg(f"tombol-utama-bantal-{st}", W, H, defs, body, "13 24 13 24")
sisi("tombol-utama-sisi-diam", DU, W, H, "#7A350A", "#D97726", "#B85F1C", "13 24 13 24")
sisi("tombol-utama-sisi-mati", DU, W, H, "#5E5666", "#A49CAB", "#8A8192", "13 24 13 24")
bayang("tombol-utama-bayang", 256, 44, "M22,9H234C243,9 248,15 248,22C248,30 242,35 232,35H24C14,35 8,30 8,22C8,15 13,9 22,9Z", "20 34 20 34")

# jari: kubah felt + bantalan pink
def jari(nama, f0, f1, f2, s_, p0, p1, p2):
    d = "M11,1C16.4,1 20,6 20,11.4C20,16.6 16.4,19.6 11,19.6C5.6,19.6 2,16.6 2,11.4C2,6 5.6,1 11,1Z"
    pk = "M11,3.8C14.6,3.8 16.6,7.6 16.6,11.2C16.6,14.8 14.2,16.4 11,16.4C7.8,16.4 5.4,14.8 5.4,11.2C5.4,7.6 7.4,3.8 11,3.8Z"
    defs = (rg("f", [(0, f0), (.55, f1), (1, f2)], ".36", ".28", ".8") + rg("p", [(0, p0), (.6, p1), (1, p2)], ".38", ".3", ".75")
            + clip("c", d) + GR() + blur("b1", .55) + blur("b2", .9) + blur("by", 1.2))
    body = (f'<g transform="translate(1.2 3.4)"><path d="{d}" fill="#1c0f10" opacity=".4" filter="url(#by)"/></g>'
            f'<g transform="translate(0 2.6)"><path d="{d}" fill="{s_}"/></g><path d="{d}" fill="url(#f)"/>'
            + bahan(22, 22, serat_n=44, seed=9, terang=f0, gelap=s_, op=.45)
            + tepi(d, "#fff", s_, .75, .6, 1.8, 2.6)
            + f'<g transform="translate(.6 1.1)"><path d="{pk}" fill="{s_}" opacity=".75" filter="url(#b1)"/></g><path d="{pk}" fill="url(#p)"/>'
            + f'<ellipse cx="9" cy="6.8" rx="2.6" ry="1.5" transform="rotate(-28 9 6.8)" fill="#fff" opacity=".75" filter="url(#b1)"/>')
    svg(nama, 24, 24, defs, body)
jari("tombol-utama-jari-diam", "#FFC27C", "#F7983F", "#D8721F", "#A9521A", "#FFD0D8", "#F29AA8", "#D5707F")
jari("tombol-utama-jari-mati", "#E6E1E9", "#C6BFCA", "#A79FAE", "#80778A", "#EDE8EF", "#D5CDD9", "#B3AAB9")

cl = "M2.2,12C1.6,7.6 2.6,2.8 6.4,.8C7,.5 7.5,1 7.2,1.6C5.8,4.6 6.2,8 6.6,12Z"
svg("tombol-utama-cakar", 9, 13, lg("k", [(0, "#FFFFFF"), (.5, "#FFF1DC"), (1, "#C9A98C")], x2=1, y2=1) + blur("by", .6),
    f'<g transform="translate(.7 .9)"><path d="{cl}" fill="#2B2233" opacity=".4" filter="url(#by)"/></g><path d="{cl}" fill="url(#k)"/>'
    f'<path d="M3.3,9C3.2,6 4,3.6 5.6,2.2" stroke="#fff" stroke-width=".8" fill="none" stroke-linecap="round"/>')

def fokus(nama, w, h, d, sl):
    svg(nama, w, h, "", f'<g fill="none" stroke-linejoin="round"><path d="{d}" stroke="{T}" stroke-width="4"/><path d="{d}" stroke="#FFF9EE" stroke-width="2"/></g>', sl)
def rr(x, y, w, h, r):
    return f"M{x+r},{y}H{x+w-r}Q{x+w},{y} {x+w},{y+r}V{y+h-r}Q{x+w},{y+h} {x+w-r},{y+h}H{x+r}Q{x},{y+h} {x},{y+h-r}V{y+r}Q{x},{y} {x+r},{y}Z"
fokus("tombol-utama-fokus", 240, 40, rr(2.5, 2.5, 235, 35, 17), "19 24 19 24")

# ---------------- TOMBOL KECIL: pouch camilan felt ----------------
def pouch():
    d = "M3,1.6 L13,2.6 C40,.2 80,.4 120,.4 C160,.4 200,.2 227,2.6 L237,1.6"
    y = 1.6
    for i in range(6):
        d += f" L239.8,{y+2.1:.1f} L237,{y+4.2:.1f}"; y += 4.2
    d += " L227,25.6 C200,27.8 160,27.6 120,27.6 C80,27.6 40,27.8 13,25.6 L3,26.8"
    y = 26.8
    for i in range(6):
        d += f" L.2,{y-2.1:.1f} L3,{y-4.2:.1f}"; y -= 4.2
    return d + "Z"
DK = pouch()
DKj = "M17,4.4C60,3.4 180,3.4 223,4.4C226,9 226,19 223,23.6C180,24.6 60,24.6 17,23.6C14,19 14,9 17,4.4Z"
PK = {
 "diam":  ("#FBB6C1", "#F29AA8", "#E5818F", "#FFE3E7", "#9C3E55", "#FFF3EC", "#983B52"),
 "sentuh":("#FFC6CF", "#F8A9B6", "#EC8E9C", "#FFF0F2", "#A4435A", "#FFFAF4", "#983B52"),
 "tekan": ("#E98D9B", "#F29EAB", "#F7ABB6", "#FFD3DA", "#86304A", "#FFE9E2", "#7E2C44"),
 "mati":  ("#DAD4DD", "#C6BFCA", "#B5ADBB", "#F6F3F7", "#7A7182", "#F4F1F5", "#736A7B")}
for st, (a, m, b, te, ge, bn, al) in PK.items():
    tk = st == "tekan"
    defs = (lg("f", [(0, a), (.5, m), (1, b)]) + lg("cek", [(0, ge, .24), (.45, ge, 0)])
            + rg("kiri", [(0, "#fff", .38), (1, "#fff", 0)], 14, 3, 26, True) + rg("kanan", [(0, ge, .45), (1, ge, 0)], 228, 27, 30, True)
            + clip("c", DK) + GR() + blur("b1", .65) + blur("b2", 1.3))
    body = f'<path d="{DK}" fill="url(#f)"/><path d="{DK}" fill="url(#kiri)"/><path d="{DK}" fill="url(#kanan)"/>'
    body += bahan(240, 28, seed=13, serat_n=170, terang=te, gelap=ge, op=.3)
    # sirip segel kiri-kanan: rusuk timbul dan lipatan
    g = '<g clip-path="url(#c)" fill="none" stroke-linecap="round">'
    for x in (4.2, 7.2, 10.2, 229.8, 232.8, 235.8):
        g += f'<path d="M{x},3.5V24.5" stroke="{ge}" stroke-width="1.1" opacity=".42"/><path d="M{x-1},3.5V24.5" stroke="{te}" stroke-width=".9" opacity=".75"/>'
    for x, s in ((12.6, 1), (227.4, -1)):
        g += f'<path d="M{x},1Q{x+1.6*s},14 {x},27" stroke="{al}" stroke-width="1.6" opacity=".55" filter="url(#b1)"/><path d="M{x+1.4*s},1Q{x+3*s},14 {x+1.4*s},27" stroke="#fff" stroke-width="1.1" opacity=".55" filter="url(#b1)"/>'
    body += g + '</g>'
    if tk: body += f'<path d="{DK}" fill="url(#cek)"/>'
    body += tepi(DK, te, ge, .5 if tk else .95, .4 if tk else .7)
    body += jahit(DKj, bn, al, "3.2 2.6")
    svg(f"tombol-kecil-kantong-{st}", 240, 28, defs, body, "13 22 13 22")
sisi("tombol-kecil-sisi-diam", DK, 240, 28, "#86304A", "#D97487", "#C4637A", "13 22 13 22")
sisi("tombol-kecil-sisi-mati", DK, 240, 28, "#5E5666", "#A49CAB", "#8A8192", "13 22 13 22")
bayang("tombol-kecil-bayang", 256, 40, rr(10, 9, 236, 24, 9), "18 30 18 30", .4, 2.3)
svg("tombol-kecil-penyok", 46, 22,
    rg("d", [(0, "#6d1f36", .2), (.6, "#6d1f36", .1), (1, "#6d1f36", 0)], ".5", ".42", ".5") + blur("b", .8),
    '<ellipse cx="23" cy="10" rx="21" ry="9" fill="url(#d)"/><path d="M7,14Q23,23 39,14" stroke="#fff" stroke-width="1.6" fill="none" opacity=".7" stroke-linecap="round" filter="url(#b)"/>'
    '<path d="M3,5L10,8M43,5L36,8M4,17L10,14.5M42,17L36,14.5" stroke="#7b2a42" stroke-width=".9" opacity=".55" stroke-linecap="round" filter="url(#b)"/>')
# tambalan ikan felt: penanda camilan
di = "M2.4,8C5,3.4 10,2.4 13.6,5.4C14.6,6.2 15.2,6.6 16,6.6L20,3C20.8,6 20.8,10 20,13L16,9.4C15.2,9.4 14.6,9.8 13.6,10.6C10,13.6 5,12.6 2.4,8Z"
svg("tombol-kecil-ikan", 23, 17, lg("f", [(0, "#8FD0CA"), (.55, "#4FA29C"), (1, "#2F7873")]) + clip("c", di) + GR() + blur("b1", .5) + blur("b2", .9) + blur("by", .9),
    f'<g transform="translate(1 2.2)"><path d="{di}" fill="#3a0f1e" opacity=".45" filter="url(#by)"/></g><g transform="translate(0 1.1)"><path d="{di}" fill="#245A58"/></g><path d="{di}" fill="url(#f)"/>'
    + bahan(23, 17, serat_n=26, seed=2, terang="#D6FFF9", gelap="#1f5551", op=.45) + tepi(di, "#E4FFFB", "#1f5551", .9, .7, 1.4, 2)
    + '<circle cx="6.6" cy="7" r="1.35" fill="#2B2233"/><circle cx="6.2" cy="6.6" r=".45" fill="#fff"/><path d="M10,5.4Q11.8,8 10,10.6" stroke="#E4FFFB" stroke-width=".8" stroke-dasharray="1.6 1.2" fill="none"/>')
fokus("tombol-kecil-fokus", 240, 38, rr(2.5, 2.5, 235, 33, 11), "14 22 14 22")

# ---------------- UKURAN: liontin kalung + lonceng ----------------
# tali kalung merah berjahit
dt = rr(.4, .4, 239.2, 8.2, 4)
svg("ukuran-tali", 240, 11,
    lg("f", [(0, "#FF7A6B"), (.45, "#E2483D"), (1, "#A92B28")]) + clip("c", dt) + GR() + blur("b1", .5) + blur("b2", 1.2) + blur("by", 1),
    f'<g transform="translate(1 2)"><path d="{dt}" fill="#140c18" opacity=".4" filter="url(#by)"/></g><path d="{dt}" fill="url(#f)"/>'
    + bahan(240, 9, seed=4, serat_n=90, terang="#FFC0B0", gelap="#7a1512", op=.35) + '<path d="M5,5.2H235" stroke="#7a1512" stroke-width=".9" stroke-dasharray="2.4 2.6" opacity=".55" fill="none"/><path d="M5,4.4H235" stroke="#FFDCCB" stroke-width=".7" stroke-dasharray="2.4 2.6" fill="none"/>', "5 10 5 10")
br = lg("k", [(0, "#FFF0B4"), (.3, "#F4C552"), (.65, "#D99F2C"), (1, "#8E5F12")], x2=1, y2=1)
svg("ukuran-gesper", 18, 17, br + blur("b", .9),
    '<g transform="translate(1 1.8)"><path d="M3,2H13Q15,2 15,4V11Q15,13 13,13H3Q1,13 1,11V4Q1,2 3,2Z" fill="#140c18" opacity=".4" filter="url(#b)"/></g>'
    '<path fill="url(#k)" fill-rule="evenodd" d="M3.5,1.5H12.5Q15,1.5 15,4V11Q15,13.5 12.5,13.5H3.5Q1,13.5 1,11V4Q1,1.5 3.5,1.5ZM4.5,4.5V10.5H11.5V4.5Z"/>'
    '<path d="M7,6.3H15.4Q16.8,7.5 15.4,8.7H7Z" fill="url(#k)"/><path d="M7.4,6.8H15" stroke="#FFF6CF" stroke-width=".6" fill="none"/><path d="M2.3,10V4Q2.3,2.8 4,2.8H10" stroke="#fff" stroke-width=".9" fill="none" opacity=".85"/>')
du = "M0,.4H12C17,.8 20.6,2.6 21.4,4.5C20.6,6.4 17,8.2 12,8.6H0Z"
svg("ukuran-ujung", 23, 11, lg("f", [(0, "#FF7A6B"), (.45, "#E2483D"), (1, "#A92B28")]) + blur("by", 1),
    f'<g transform="translate(1 2)"><path d="{du}" fill="#140c18" opacity=".4" filter="url(#by)"/></g><path d="{du}" fill="url(#f)"/>'
    '<path d="M0,1.3H12C15.6,1.6 18.6,2.8 20,4" stroke="#FFC0B0" stroke-width=".8" fill="none" opacity=".8"/>'
    '<g fill="#6b1210"><circle cx="5" cy="4.6" r="1.2"/><circle cx="11" cy="4.6" r="1.2"/></g><g stroke="#FFC0B0" stroke-width=".6" fill="none"><path d="M3.9,5.6q1.1,1 2.2,0M9.9,5.6q1.1,1 2.2,0"/></g>')
def cincin(nama):
    svg(nama, 12, 13, br + blur("b", .5),
        f'<ellipse cx="6" cy="6.4" rx="3.4" ry="4.8" fill="none" stroke="#6b4508" stroke-width="2.6" opacity=".55"/>'
        f'<ellipse cx="5.7" cy="6" rx="3.4" ry="4.8" fill="none" stroke="url(#k)" stroke-width="2"/>'
        f'<path d="M3.2,4.6C3.6,2.8 4.6,1.8 5.8,1.6" stroke="#fff" stroke-width=".8" fill="none" stroke-linecap="round"/>')
cincin("ukuran-cincin")
# liontin (badan tag bulat-telur), 34x29
dg = "M17,1.2C26.6,1.2 32.6,6.4 32.6,13.2C32.6,21 26,26 17,26C8,26 1.4,21 1.4,13.2C1.4,6.4 7.4,1.2 17,1.2Z"
TG = {"diam": ("#FFFEFA", "#FFF9EE", "#EFE2C8", "#FFE9A6", "#D9A033", "#8E5F12"),
      "sentuh": ("#FFFFFF", "#FFFDF7", "#F8EEDA", "#FFF3C0", "#EDB440", "#9C6B17"),
      "tekan": ("#E9DCC2", "#F8EFDC", "#FFF9EE", "#D9A84A", "#C08A28", "#7A4E0C")}
dg2 = "M17,3.6C25,3.6 30,7.8 30,13.3C30,19.6 24.6,23.6 17,23.6C9.4,23.6 4,19.6 4,13.3C4,7.8 9,3.6 17,3.6Z"
for st, (a, b, c, k0, k1, k2) in TG.items():
    defs = (lg("f", [(0, a), (.55, b), (1, c)], x1=.2, x2=.75) + lg("k", [(0, k0), (.5, k1), (1, k2)], x1=.1, x2=.85)
            + lg("ki", [(0, k2), (1, k0)], x1=.1, x2=.85) + clip("c", dg2) + blur("b1", .6) + blur("b2", 1.1) + blur("by", 1.2))
    body = (f'<g transform="translate(1.2 3.6)"><path d="{dg}" fill="#140c18" opacity=".36" filter="url(#by)"/></g>'
            f'<g transform="translate(0 2.4)"><path d="{dg}" fill="{k2}"/></g><path d="{dg}" fill="url(#k)"/>'
            f'<path d="{dg2}" fill="none" stroke="url(#ki)" stroke-width="1.4"/><path d="{dg2}" fill="url(#f)"/>'
            f'<g clip-path="url(#c)"><g transform="translate(.7 1.2)"><path d="{dg2}" fill="none" stroke="#8a6a3a" stroke-width="1.6" opacity=".55" filter="url(#b1)"/></g>'
            f'<path d="M6,12C7,8 11,5.6 17,5.4" stroke="#fff" stroke-width="2.2" fill="none" stroke-linecap="round" filter="url(#b1)"/></g>'
            f'<path d="M3.6,10.6C5,6.4 9.4,3 15,2.4" stroke="#FFFBE8" stroke-width=".9" fill="none" stroke-linecap="round"/>'
            f'<circle cx="17" cy="5" r="2.5" fill="url(#ki)"/><circle cx="17" cy="5.2" r="1.3" fill="#4a3016"/>')
    svg(f"ukuran-liontin-{st}", 36, 31, defs, body)
# lonceng kuningan 38x36
dl = "M19,4.5C27.5,4.5 31.8,11 32.4,18C32.8,22.6 33.6,25 35.8,26.8C36.8,27.8 36.2,29.6 34.4,29.8C29,30.6 24,31 19,31C14,31 9,30.6 3.6,29.8C1.8,29.6 1.2,27.8 2.2,26.8C4.4,25 5.2,22.6 5.6,18C6.2,11 10.5,4.5 19,4.5Z"
bibir = "M2.6,26.6C8,28.4 13,29 19,29C25,29 30,28.4 35.4,26.6C36.8,27.8 36.2,29.6 34.4,29.8C29,30.6 24,31 19,31C14,31 9,30.6 3.6,29.8C1.8,29.6 1.2,27.8 2.6,26.6Z"
def lonceng(nama, a, b, c, d_, g, hl):
    defs = (lg("f", [(0, a), (.34, b), (.7, c), (1, d_)], x1=.1, x2=.95, y2=.85)
            + rg("h", [(0, "#fff", hl), (1, "#fff", 0)], 12, 11, 10, True) + lg("l", [(0, a), (.5, c), (1, g)], x2=1, y2=0)
            + clip("c", dl) + blur("b1", .7) + blur("b2", 1.4) + blur("by", 1.3))
    body = (f'<g transform="translate(1.4 2.6)"><path d="{dl}" fill="#140c18" opacity=".4" filter="url(#by)"/></g>'
            f'<ellipse cx="19" cy="29.8" rx="12.5" ry="2.7" fill="#5a3806"/><rect x="17.9" y="28.5" width="2.2" height="3" fill="#8E5F12"/><circle cx="19" cy="31.8" r="3.4" fill="url(#f)"/><circle cx="17.8" cy="31.4" r="1" fill="#fff" opacity=".8"/>'
            f'<circle cx="19" cy="4.6" r="3.2" fill="none" stroke="url(#l)" stroke-width="2.2"/>'
            f'<path d="{dl}" fill="url(#f)"/><path d="{dl}" fill="url(#h)"/>'
            + tepi(dl, hl and "#FFF7D2", g, .95, .7, 2, 3.4)
            + f'<g clip-path="url(#c)"><path d="M29,10C31,17 30.5,22 33,26" stroke="#FFE9A8" stroke-width="1.3" fill="none" opacity=".75" filter="url(#b1)"/></g>'
            + f'<path d="{bibir}" fill="url(#l)"/><path d="M4,26.9C9,28.5 13,29 19,29C25,29 29,28.5 34,26.9" stroke="{g}" stroke-width=".9" fill="none" opacity=".75"/>'
            + f'<path d="M6,28.2C11,29.5 15,29.8 20,29.8" stroke="#fff" stroke-width=".8" fill="none" opacity=".7" stroke-linecap="round"/>'
            + f'<ellipse cx="10.6" cy="12" rx="1.7" ry="4" transform="rotate(30 10.6 12)" fill="#fff" opacity=".8" filter="url(#b1)"/>')
    svg(nama, 38, 36, defs, body)
lonceng("ukuran-lonceng-aktif", "#FFF3B8", "#F6C750", "#E2A62F", "#9A6614", "#7A4E0C", .75)
lonceng("ukuran-lonceng-sentuh", "#FFF9D4", "#FFD564", "#EDB33B", "#A87318", "#80530E", .9)
fokus("ukuran-fokus", 40, 40, rr(2.5, 2.5, 35, 35, 14), "19 19 19 19")

# ---------------- PILIHAN: rak birch, bantal, kucing ----------------
dr = rr(.4, .4, 239.2, 8, 3.5)
dr2 = rr(.4, 3.4, 239.2, 9, 3.8)
def urat():
    r = random.Random(31); o = ''
    for i in range(7):
        y = 1.6 + i*.95; o += f'<path d="M{r.uniform(2,30):.0f},{y:.1f}C70,{y+r.uniform(-1.4,1.4):.1f} 150,{y+r.uniform(-1.4,1.4):.1f} {r.uniform(200,238):.0f},{y:.1f}" stroke="#B98550" stroke-width=".5" opacity="{r.uniform(.3,.6):.2f}" fill="none"/>'
    return o
svg("pilihan-rak", 240, 14,
    lg("a", [(0, "#FBE3B8"), (1, "#E6BC84")]) + lg("s", [(0, "#C68F55"), (.6, "#A9743C"), (1, "#7C5027")]) + clip("c", dr) + GR() + blur("b1", .5),
    f'<path d="{dr2}" fill="url(#s)"/><path d="{dr}" fill="url(#a)"/><g clip-path="url(#c)">{urat()}<rect x="2" y=".6" width="236" height="1.2" fill="#fff" opacity=".85" filter="url(#b1)"/><rect x="2" y="7.4" width="236" height="1.2" fill="#B57F45" opacity=".6" filter="url(#b1)"/></g>'
    + bahan(240, 9, seed=8) + '<g fill="#7C5027"><circle cx="6.5" cy="4.5" r="1.7"/><circle cx="233.5" cy="4.5" r="1.7"/></g><g fill="#F4C552"><circle cx="6.1" cy="4.1" r="1.2"/><circle cx="233.1" cy="4.1" r="1.2"/></g>', "6 14 6 14")
bayang("pilihan-rak-bayang", 256, 26, rr(12, 8, 232, 9, 4), "12 24 12 24", .42, 3)
db = "M16,1.4C50,3.4 80,3.6 120,3.6C160,3.6 190,3.4 224,1.4C234,.6 239,4.6 237.6,9C236.4,13 236.4,17 237.6,20.6C239,25 234,28.8 224,28C190,26.2 160,26.4 120,26.4C80,26.4 50,26.2 16,28C6,28.8 1,25 2.4,20.6C3.6,17 3.6,13 2.4,9C1,4.6 6,.6 16,1.4Z"
dbj = "M19,5.6C60,7.2 180,7.2 221,5.6C230,4.8 233.4,7 232.4,10C231.6,13 231.6,17 232.4,19.6C233.4,22.8 230,24.8 221,24C180,22.4 60,22.4 19,24C10,24.8 6.6,22.8 7.6,19.6C8.4,17 8.4,13 7.6,10C6.6,7 10,4.8 19,5.6Z"
BT = {"diam": ("#FFF6E6", "#F6E4C6", "#E5CBA2", "#FFFFFF", "#A9743C", "#B9803F", "#fff", "#B48C5C"),
      "sentuh": ("#FFFCF4", "#FDEFD6", "#EFD8B2", "#FFFFFF", "#B17C43", "#C08A48", "#fff", "#BC9464"),
      "tekan": ("#E3CBA3", "#EFDCBB", "#F7E8CC", "#FFF8EA", "#8E5F2E", "#A87238", "#FFF4E0", "#A57C4C"),
      "aktif": ("#FBB6C1", "#F29AA8", "#E17E8D", "#FFE3E7", "#9C3E55", "#FFF0EA", "#983B52", "#C4637A")}
for st, (a, m, b, te, ge, bn, al, s) in BT.items():
    defs = (lg("f", [(0, a), (.55, m), (1, b)]) + rg("kiri", [(0, "#fff", .4), (1, "#fff", 0)], 14, 3, 26, True) + rg("kanan", [(0, ge, .4), (1, ge, 0)], 232, 27, 28, True)
            + clip("c", db) + GR() + blur("b1", .7) + blur("b2", 1.5) + blur("by", 1.2))
    body = (f'<g transform="translate(0 3.6)"><path d="{db}" fill="#140c18" opacity=".3" filter="url(#by)"/></g><g transform="translate(0 2.6)"><path d="{db}" fill="{s}"/></g>'
            f'<path d="{db}" fill="url(#f)"/><path d="{db}" fill="url(#kiri)"/><path d="{db}" fill="url(#kanan)"/>'
            + bahan(240, 30, seed=17, serat_n=150, terang=te, gelap=ge, op=.25) + tepi(db, te, ge, .5 if st == "tekan" else .95, .55)
            + jahit(dbj, bn, al if al != "#fff" else "#8d6b42", "3.2 2.6"))
    svg(f"pilihan-bantal-{st}", 240, 34, defs, body, "15 22 15 22")
fokus("pilihan-fokus", 240, 38, rr(2.5, 2.5, 235, 33, 12), "15 22 15 22")

# ---- kucing kecil oranye ----
def bulu_defs(mirror=False):
    x1, x2 = (".85", ".15") if not mirror else (".15", ".85")
    return (lg("o", [(0, "#FFC17A"), (.45, "#F2913D"), (1, "#B85F1C")], x1=.2 if not mirror else .8, x2=.75 if not mirror else .25)
            + rg("kp", [(0, "#FFC581"), (.55, "#F59A45"), (1, "#C76A22")], ".36" if not mirror else ".64", ".3", ".75")
            + lg("w", [(0, "#FFFFFF"), (1, "#F1DCC6")]) + blur("b1", .6) + blur("b2", 1.2) + blur("by", 1.3))
def telinga(x, y, rot):
    return (f'<g transform="translate({x} {y}) rotate({rot})"><path d="M-4.6,3.4C-4,-1 -2,-4.6 -.4,-5.4C.4,-5.8 1.2,-5 2,-3.8C3.4,-1.8 4.4,1 4.8,3.4Z" fill="url(#kp)"/>'
            f'<path d="M-2.4,2.2C-2,-.4 -1.1,-2.4 -.2,-3.2C1,-2 2,0 2.5,2.2Z" fill="#F29AA8"/></g>')
def kepala(cx, cy, tidur=True):
    o = telinga(cx-5.6, cy-6.2, -22) + telinga(cx+5.6, cy-6.6, 18)
    d = f"M{cx},{cy-8.4}C{cx+6},{cy-8.4} {cx+10},{cy-4.4} {cx+10},{cy+.6}C{cx+10},{cy+5.6} {cx+5.4},{cy+8} {cx},{cy+8}C{cx-5.4},{cy+8} {cx-10},{cy+5.6} {cx-10},{cy+.6}C{cx-10},{cy-4.4} {cx-6},{cy-8.4} {cx},{cy-8.4}Z"
    o += f'<g transform="translate(.8 1.2)"><path d="{d}" fill="#7a3a0c" opacity=".5" filter="url(#b2)"/></g><path d="{d}" fill="url(#kp)"/>'
    o += (f'<g stroke="#BF631D" stroke-width="1.3" stroke-linecap="round" fill="none" opacity=".85"><path d="M{cx},{cy-7.4}v3.2"/><path d="M{cx-3.2},{cy-6.8}l.7,2.6"/><path d="M{cx+3.2},{cy-6.8}l-.7,2.6"/></g>')
    o += f'<path d="M{cx},{cy+.8}C{cx+3},{cy+.6} {cx+6},{cy+2.6} {cx+5.4},{cy+4.6}C{cx+4},{cy+7.4} {cx-4},{cy+7.4} {cx-5.4},{cy+4.6}C{cx-6},{cy+2.6} {cx-3},{cy+.6} {cx},{cy+.8}Z" fill="url(#w)"/>'
    if tidur:
        o += f'<g stroke="#4a2410" stroke-width="1.05" stroke-linecap="round" fill="none"><path d="M{cx-6.6},{cy-.6}q2,1.9 4,0"/><path d="M{cx+2.6},{cy-.6}q2,1.9 4,0"/></g>'
    else:
        for ex in (cx-4, cx+4):
            o += f'<ellipse cx="{ex}" cy="{cy-.6}" rx="1.45" ry="1.9" fill="#2B2233"/><circle cx="{ex-.5}" cy="{cy-1.3}" r=".55" fill="#fff"/>'
    o += f'<path d="M{cx-1.4},{cy+2.2}h2.8l-1.4,1.5Z" fill="#E2687C"/><path d="M{cx},{cy+3.7}q-.7,1.3 -2,.8M{cx},{cy+3.7}q.7,1.3 2,.8" stroke="#8a5238" stroke-width=".6" fill="none" stroke-linecap="round"/>'
    o += f'<g stroke="#FFF6EA" stroke-width=".45" stroke-linecap="round" opacity=".95"><path d="M{cx-6},{cy+3}l-5,-.8M{cx-6},{cy+4.4}l-4.6,.8M{cx+6},{cy+3}l5,-.8M{cx+6},{cy+4.4}l4.6,.8"/></g>'
    o += f'<ellipse cx="{cx-6.6}" cy="{cy+2.4}" rx="2" ry="1.2" fill="#F27F7F" opacity=".45" filter="url(#b1)"/><ellipse cx="{cx+6.6}" cy="{cy+2.4}" rx="2" ry="1.2" fill="#F27F7F" opacity=".45" filter="url(#b1)"/>'
    return o
# tidur: 52x32, alas di y=29
badan = "M9,28C6,21 9,12 19,8.6C28,5.4 40,7 45.4,13.6C50,19.4 49.4,26 44,28.4C36,30.4 17,30.4 9,28Z"
b = (f'<ellipse cx="28" cy="29" rx="23" ry="2.8" fill="#3a1420" opacity=".34" filter="url(#by)"/>'
     f'<path d="{badan}" fill="url(#o)"/>'
     f'<g clip-path="url(#c)"><g stroke="#B85A18" stroke-width="2.6" stroke-linecap="round" fill="none" opacity=".75"><path d="M29,6q-1,5 1,9"/><path d="M36,7.6q-.6,5 2.2,8.4"/><path d="M42.4,11.6q-1,4 2,7"/></g>'
     f'<g transform="translate(.8 1.4)"><path d="{badan}" fill="none" stroke="#FFE2B8" stroke-width="2" opacity=".9" filter="url(#b1)"/></g>'
     f'<g transform="translate(-1.2 -1.8)"><path d="{badan}" fill="none" stroke="#8f430e" stroke-width="3" opacity=".6" filter="url(#b2)"/></g></g>'
     + kepala(16.5, 18.6)
     + '<ellipse cx="25.6" cy="27.2" rx="4.4" ry="2.6" fill="url(#w)"/><path d="M24.4,26.4v2M26.8,26.4v2" stroke="#c9a98c" stroke-width=".5"/>')
svg("pilihan-kucing-tidur", 52, 32, bulu_defs() + clip("c", badan), b)
ekor = "M46,17C51,22 49,28.6 41,29.2C37,29.4 33.4,29 31.6,28"
svg("pilihan-kucing-ekor", 52, 32, bulu_defs(),
    f'<g transform="translate(.5 1)"><path d="{ekor}" stroke="#7a3a0c" stroke-width="5.4" fill="none" stroke-linecap="round" opacity=".5" filter="url(#b1)"/></g>'
    f'<path d="{ekor}" stroke="#E5812F" stroke-width="5" fill="none" stroke-linecap="round"/><path d="M46.2,16.6C50,20.6 49.8,25 46.4,27.2" stroke="#FFB56A" stroke-width="1.6" fill="none" stroke-linecap="round" filter="url(#b1)"/>'
    f'<path d="M34.4,28.6C33,28.4 32.4,28.2 31.6,28" stroke="#FFF6EA" stroke-width="4.4" fill="none" stroke-linecap="round"/>')
# lompat (menghadap kanan; versi kiri = geometri dicermin, cahaya tetap kiri-atas)
def anggota(p0, p1, p2, w0, w1, warna, ujung=True):
    """kaki/ekor bervolume: bentuk meruncing + bayang bawah + cahaya atas + kaus kaki putih"""
    atas, bawah, tengah = [], [], []
    for i in range(11):
        t = i/10
        x = (1-t)**2*p0[0] + 2*(1-t)*t*p1[0] + t*t*p2[0]; y = (1-t)**2*p0[1] + 2*(1-t)*t*p1[1] + t*t*p2[1]
        dx = 2*(1-t)*(p1[0]-p0[0]) + 2*t*(p2[0]-p1[0]); dy = 2*(1-t)*(p1[1]-p0[1]) + 2*t*(p2[1]-p1[1])
        n = (dx*dx+dy*dy)**.5 or 1; nx, ny = -dy/n, dx/n
        if ny > 0: nx, ny = -nx, -ny
        w = (w0 + (w1-w0)*t)/2
        atas.append((x+nx*w, y+ny*w)); bawah.append((x-nx*w, y-ny*w)); tengah.append((x, y))
    d = "M" + " L".join(f"{x:.2f},{y:.2f}" for x, y in atas) + " L" + " L".join(f"{x:.2f},{y:.2f}" for x, y in bawah[::-1]) + "Z"
    garis = lambda q: "M" + " L".join(f"{x:.2f},{y:.2f}" for x, y in q)
    r = w1/2
    o = f'<g transform="translate(.5 1)"><path d="{d}" fill="#7a3a0c" opacity=".45" filter="url(#b1)"/></g><path d="{d}" fill="{warna}"/><circle cx="{p2[0]}" cy="{p2[1]}" r="{r}" fill="{warna}"/>'
    o += f'<path d="{garis([(x, y-.2) for x, y in bawah[2:]])}" stroke="#9c4c12" stroke-width="1.3" fill="none" opacity=".55" filter="url(#b1)"/>'
    o += f'<path d="{garis([(x, y+.9) for x, y in atas[1:]])}" stroke="#FFD29C" stroke-width="1.1" fill="none" opacity=".9" filter="url(#b1)"/>'
    if ujung:
        o += f'<ellipse cx="{p2[0]}" cy="{p2[1]}" rx="{r+.5}" ry="{r+.2}" fill="url(#w)"/>'
    return o
def lompat(nama, mirror):
    tb = "M12,15C16,8 28,6.6 38,9C44,10.6 45,17 40,20C31,23.6 20,23 14,21.6C10.6,20.6 10,18 12,15Z"
    inner = (anggota((18,17), (11,23), (4.8,23.6), 7.4, 4.4, "#D2752A") + anggota((36,16), (43,20.6), (50,19.4), 6.6, 4.2, "#D2752A")
      + anggota((15,14), (3.6,13), (7.6,4), 6.4, 4, "url(#o)")
      + f'<path d="{tb}" fill="url(#o)"/>'
      + f'<g clip-path="url(#c)"><g transform="translate(.6 1.3)"><path d="{tb}" fill="none" stroke="#FFE2B8" stroke-width="1.8" filter="url(#b1)" opacity=".9"/></g><g transform="translate(-.8 -1.8)"><path d="{tb}" fill="none" stroke="#8f430e" stroke-width="3" opacity=".55" filter="url(#b2)"/></g></g>'
      + '<g stroke="#B85A18" stroke-width="2.3" stroke-linecap="round" fill="none" opacity=".75"><path d="M21,9q-.6,4 1,7"/><path d="M27,7.8q-.6,4 1.4,7.4"/></g>'
      + anggota((19,17), (15,26), (9,27.4), 8.4, 4.6, "url(#o)") + anggota((35,17), (39,25), (46.6,25.6), 7.6, 4.6, "url(#o)"))
    t = ' transform="matrix(-1 0 0 1 56 0)"' if mirror else ''
    body = f'<g{t}>{inner}</g>' + kepala(14 if mirror else 42, 11, False)
    d = bulu_defs() + clip("c", tb)
    if mirror: d = d.replace('x1="0.2" y1="0" x2="0.75"', 'x1="0.8" y1="0" x2="0.25"')
    svg(nama, 56, 32, d, body)
lompat("pilihan-kucing-lompat-kanan", False)
lompat("pilihan-kucing-lompat-kiri", True)
print("ok", len(list(OUT.glob("tombol*.svg")) + list(OUT.glob("ukuran*.svg")) + list(OUT.glob("pilihan*.svg"))))

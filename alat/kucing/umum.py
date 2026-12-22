# pustaka kecil pembuat SVG (cahaya dari kiri atas)
import random
ASET = 'D:/Ivy Personal asisten Marketing/ivy/desain-tema/kucing/aset/'

def simpan(nama, w, h, isi, defs='', slice_=None):
    s = f' data-slice="{slice_}"' if slice_ else ''
    out = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"{s}>'
           + (f'<defs>{defs}</defs>' if defs else '') + isi + '</svg>')
    open(ASET + nama + '.svg', 'w', encoding='utf-8', newline='\n').write(out)

def lg(i, stops, x1=0, y1=0, x2=1, y2=1, extra=''):
    return f'<linearGradient id="{i}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" {extra}>' + stp(stops) + '</linearGradient>'

def rg(i, stops, cx=.35, cy=.3, r=.75, extra=''):
    return f'<radialGradient id="{i}" cx="{cx}" cy="{cy}" r="{r}" {extra}>' + stp(stops) + '</radialGradient>'

def stp(stops):
    o = ''
    for s in stops:
        a = f' stop-opacity="{s[2]}"' if len(s) > 2 else ''
        o += f'<stop offset="{s[0]}" stop-color="{s[1]}"{a}/>'
    return o

def blur(i, sd):
    return f'<filter id="{i}" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="{sd}"/></filter>'

def serat(i, w, h, fx, fy, seed=3):
    """mask butiran: putih-berbintik dari feTurbulence, dipakai untuk mewarnai tekstur satu warna"""
    return (f'<filter id="{i}f" x="0" y="0" width="100%" height="100%" filterUnits="objectBoundingBox">'
            f'<feTurbulence type="fractalNoise" baseFrequency="{fx} {fy}" numOctaves="2" seed="{seed}" stitchTiles="stitch"/></filter>'
            f'<mask id="{i}" maskUnits="userSpaceOnUse" x="0" y="0" width="{w}" height="{h}">'
            f'<rect x="0" y="0" width="{w}" height="{h}" filter="url(#{i}f)"/></mask>')

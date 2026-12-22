# satu konstruksi kepala untuk semua kucing (ruang 100 x 92, cahaya kiri atas)
from umum import *

TELINGA_KI = 'M11 44 C9 28 11 10 17 5 C22 2 38 12 47 21 Z'
TELINGA_KA = 'M89 44 C91 28 89 10 83 5 C78 2 62 12 53 21 Z'
DALAM_KI = 'M17 35 C16 24 16 15 19 12 C23 11 32 17 37 23 Z'
DALAM_KA = 'M83 35 C84 24 84 15 81 12 C77 11 68 17 63 23 Z'
KEPALA = ('M50 15 C77 15 91 32 92 50 C92 54 94 57 98 61 C94 63 91 63 89 63 C84 79 68 87 50 87 '
          'C32 87 16 79 11 63 C9 63 6 63 2 61 C6 57 8 54 8 50 C9 32 23 15 50 15 Z')

WARNA = {
 'hitam': dict(a='#54465f', b='#2B2233', c='#1a1421', tepi='#a996bd', moncong='#453852', belang=None, kumis='#e9ddf2', dalam='#c9708a'),
 'oranye': dict(a='#FFB867', b='#F2913D', c='#B85F1C', tepi='#ffe0b4', moncong='#FFF6EA', belang='#c96a1f', kumis='#fff6ea', dalam='#F29AA8'),
}

def defs_kucing(w):
    k = WARNA[w]
    return (rg('bulu', [(0,k['a']),(.55,k['b']),(1,k['c'])], .34,.3,.78)
            + lg('tepi', [(0,k['tepi'],.95),(.5,k['tepi'],0),(1,'#000',.35)])
            + rg('mata', [(0,'#FFF0A0'),(.55,'#F3BE35'),(1,'#A86E0E')], .4,.35,.65)
            + lg('dlm', [(0,'#ffc3cd'),(1,k['dalam'])])
            + f'<clipPath id="kp"><path d="{KEPALA}"/></clipPath>' + blur('bk',1.6))

def telinga(w):
    k = WARNA[w]
    o = ''
    for luar, dalam in ((TELINGA_KI, DALAM_KI), (TELINGA_KA, DALAM_KA)):
        o += (f'<path d="{luar}" fill="url(#bulu)"/><path d="{luar}" fill="none" stroke="url(#tepi)" stroke-width="1.8"/>'
              f'<path d="{dalam}" fill="url(#dlm)" opacity=".92"/>')
    return o

def mata(cx, cy, gaya, w, pupil=(0,0)):
    k = WARNA[w]
    if gaya == 'buka':
        px, py = cx+pupil[0], cy+pupil[1]
        return (f'<ellipse cx="{cx}" cy="{cy}" rx="11.4" ry="12.2" fill="#120d18"/>'
                f'<ellipse cx="{cx}" cy="{cy+.4}" rx="9.8" ry="10.6" fill="url(#mata)"/>'
                f'<ellipse cx="{px}" cy="{py+.6}" rx="4.9" ry="8.6" fill="#17101d"/>'
                f'<circle cx="{cx-3.6}" cy="{cy-4}" r="3.3" fill="#fff"/><circle cx="{cx+3.6}" cy="{cy+4.6}" r="1.5" fill="#fff" opacity=".8"/>')
    gelap = '#d9c8e6' if w == 'hitam' else '#6b3208'
    if gaya == 'tutup':
        return f'<path d="M{cx-10} {cy} Q{cx} {cy+7} {cx+10} {cy}" fill="none" stroke="{gelap}" stroke-width="3" stroke-linecap="round"/>'
    return f'<path d="M{cx-10} {cy+4} Q{cx} {cy-9} {cx+10} {cy+4}" fill="none" stroke="{gelap}" stroke-width="3.4" stroke-linecap="round"/>'

def kepala(w, gaya='buka', mulut='diam', kuping=True):
    k = WARNA[w]
    o = telinga(w) if kuping else ''
    o += f'<path d="{KEPALA}" fill="url(#bulu)"/><g clip-path="url(#kp)">'
    if k['belang']:
        o += (f'<g fill="{k["belang"]}" opacity=".85"><path d="M50 15l4 0-3 17q-1 2-2 0l-3-17z"/><path d="M36 17l5-1 2 13q-1 2-2.5 0z"/><path d="M64 17l-5-1-2 13q1 2 2.5 0z"/>'
              '<path d="M5 52l15 2q2 1 0 2l-14 1z"/><path d="M95 52l-15 2q-2 1 0 2l14 1z"/></g>'
              '<ellipse cx="50" cy="74" rx="27" ry="17" fill="#FFF6EA" opacity=".55" filter="url(#bk)"/>')
    o += (f'<path d="{KEPALA}" fill="none" stroke="url(#tepi)" stroke-width="5" filter="url(#bk)"/></g>'
          f'<ellipse cx="42.5" cy="69" rx="10.5" ry="8.5" fill="{k["moncong"]}"/><ellipse cx="57.5" cy="69" rx="10.5" ry="8.5" fill="{k["moncong"]}"/>')
    o += mata(31.5, 49, gaya, w) + mata(68.5, 49, gaya, w)
    o += ('<path d="M45 62.5Q50 60 55 62.5Q53 67.5 50 68Q47 67.5 45 62.5Z" fill="#F29AA8"/>'
          '<ellipse cx="47.8" cy="63" rx="2" ry="1.1" fill="#ffd3da"/>')
    garis = '#c9a9d6' if w == 'hitam' else '#8a3f10'
    if mulut == 'buka':
        o += f'<path d="M50 68v3" stroke="{garis}" stroke-width="1.6"/><ellipse cx="50" cy="76" rx="5" ry="5" fill="#5a1f33"/><ellipse cx="50" cy="78.5" rx="3.4" ry="2.4" fill="#F29AA8"/>'
    else:
        o += f'<path d="M50 68v3.4M50 71.4Q46 76 42 72.5M50 71.4Q54 76 58 72.5" fill="none" stroke="{garis}" stroke-width="1.6" stroke-linecap="round"/>'
    if gaya == 'senang':
        o += '<ellipse cx="21" cy="64" rx="7" ry="4" fill="#ff7f93" opacity=".6"/><ellipse cx="79" cy="64" rx="7" ry="4" fill="#ff7f93" opacity=".6"/>'
    o += (f'<g fill="none" stroke="{k["kumis"]}" stroke-width=".9" stroke-linecap="round" opacity=".85">'
          '<path d="M33 67Q18 63 1 68M33 71Q19 71 4 79"/><path d="M67 67Q82 63 99 68M67 71Q81 71 96 79"/></g>')
    return o

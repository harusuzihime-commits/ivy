from umum import *
from kucing import *
# rumah kardus kecil di kaki tiang (hiasan), 168x132
d = (lg('a',[(0,'#EBC08A'),(.4,'#D8A468'),(1,'#c08e52')]) + lg('b',[(0,'#c4904f'),(1,'#9a6a33')])
     + lg('atap',[(0,'#ff9f55'),(.4,'#F2913D'),(1,'#B85F1C')]) + rg('g',[(0,'#120c14'),(1,'#3a2415')],.5,.6,.7)
     + blur('s',4) + blur('s1',1.3) + serat('s2',168,132,.6,.6,3) + defs_kucing('hitam'))
i = ('<ellipse cx="92" cy="121" rx="72" ry="9" fill="#0b2625" opacity=".5" filter="url(#s)"/>'
     '<path d="M126 52 152 44V106L126 122Z" fill="url(#b)"/>'
     '<path d="M22 52 74 16 126 52V122H22Z" fill="url(#a)"/>'
     '<path d="M22 52 74 16 126 52V122H22Z" fill="#6a4118" opacity=".22" mask="url(#s2)"/>'
     '<path d="M24 120V53L74 18" fill="none" stroke="#fbe0b3" stroke-width="2.4" opacity=".9"/>'
     # atap bertebal
     '<path d="M74 16 102 6 156 44 126 52Z" fill="url(#atap)"/>'
     '<path d="M12 56 74 12 136 56 128 62 74 24 20 62Z" fill="url(#atap)"/>'
     '<path d="M12 56 20 62 74 24 128 62 136 56V61L128 68 74 30 20 68 12 61Z" fill="#8f4712"/>'
     '<path d="M14 55 74 13" stroke="#ffd2a0" stroke-width="1.8" fill="none"/>'
     '<path d="M24 56 74 20 124 56" stroke="#FFF6EA" stroke-width="1.2" stroke-dasharray="4 4" fill="none" opacity=".8"/>'
     # pintu lengkung dengan potongan kardus
     '<path d="M49 122V86C49 70 60 62 74 62S99 70 99 86V122Z" fill="#8a5a2b"/>'
     '<path d="M52 122V86C52 73 62 66 74 66S96 73 96 86V122Z" fill="url(#g)"/>'
     '<path d="M50 120V86C50 71 61 63 74 63" fill="none" stroke="#ffe2b4" stroke-width="1.6" opacity=".8"/>'
     # anak kucing mengintip dari pintu
     f'<g transform="translate(52 82) scale(.44)">{kepala("hitam","senang")}</g>'
     '<ellipse cx="63" cy="120" rx="8" ry="5" fill="#FFF6EA"/><ellipse cx="85" cy="120" rx="8" ry="5" fill="#f1e2d3"/>'
     # label ikan
     '<g transform="rotate(-5 74 45)"><rect x="59" y="37" width="30" height="17" rx="3" fill="#FFF9EE"/><path d="M63 45.500C68 39 77 39 81 45.500C77 52 68 52 63 45.500Z" fill="#245A58"/><path d="M80 45.500 86 41Q84 45.500 86 50Z" fill="#245A58"/><circle cx="67.500" cy="44" r="1.3" fill="#FFF9EE"/></g>'
     '<path d="M133 66 146 62M133 74 146 70" stroke="#7a5026" stroke-width="3" stroke-linecap="round"/>')
simpan('menu-rumah',168,132,i,d)

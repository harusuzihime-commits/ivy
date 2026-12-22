"""Aset tema dari desain-tema/contoh-tema.html -> assets/tema/*.svg + src/tema_aset.rs.
Bagian yang bergerak (goyang, ngapung, lewat, ayun) dan mata dipisah supaya bisa dianimasikan Ivy."""
import json
from pathlib import Path
from playwright.sync_api import sync_playwright

AKAR = Path(__file__).resolve().parent.parent
OUT = AKAR / 'assets' / 'tema'
JS = r'''() => {
 const st=document.createElement('style');st.textContent='*{animation:none!important;transition:none!important}';document.head.append(st);
 const NS='http://www.w3.org/2000/svg',hasil={};
 const hex=(c,o)=>{const m=getComputedStyle(document.body);const k=document.createElement('canvas').getContext('2d');k.fillStyle=c;let h=k.fillStyle;return h.slice(1)+Math.round(o*255).toString(16).padStart(2,'0')};
 const olah=(isi,w,h)=>{const s=document.createElementNS(NS,'svg');s.setAttribute('viewBox',`0 0 ${w} ${h}`);s.setAttribute('width',w);s.setAttribute('height',h);s.style.cssText='position:absolute;left:0;top:0';s.innerHTML=isi;document.body.append(s);
  const inv=()=>s.getScreenCTM().inverse(),mat=e=>inv().multiply(e.getScreenCTM());const pt=(m,x,y)=>[m.a*x+m.c*y+m.e,m.b*x+m.d*y+m.f];
  const mata=[...s.querySelectorAll('.kedip')].map(g=>{const [a,b]=g.children,m=mat(g),k=Math.hypot(m.a,m.b),n=(e,q)=>+(e.getAttribute(q)||0);let o=1;for(let p=g.parentNode;p&&p!=s;p=p.parentNode)o*=+(p.getAttribute('opacity')||1);
   const c=pt(m,n(a,'cx'),n(a,'cy')),r=[(n(a,'rx')||n(a,'r'))*k,(n(a,'ry')||n(a,'r'))*k],q=[(n(b,'rx')||n(b,'r'))*k,(n(b,'ry')||n(b,'r'))*k];const v={x:c[0],y:c[1],rx:r[0],ry:r[1],w:hex(a.getAttribute('fill'),o),bx:q[0],by:q[1],bw:hex(b.getAttribute('fill')||'#000',o),g:n(b,'data-r')*k};return v});
  s.querySelectorAll('.kedip').forEach(e=>e.remove());
  const gerak=[];for(const e of [...s.querySelectorAll('.goyang,.ngapung,.ayun,[style*="lewat"]')]){const lewat=(e.getAttribute('style')||'').includes('lewat'),b=e.getBBox(),m=mat(e),P=8,q=[[b.x,b.y],[b.x+b.width,b.y],[b.x,b.y+b.height],[b.x+b.width,b.y+b.height]].map(p=>pt(m,...p)),x0=Math.min(...q.map(p=>p[0]))-P,y0=Math.min(...q.map(p=>p[1]))-P,x1=Math.max(...q.map(p=>p[0]))+P,y1=Math.max(...q.map(p=>p[1]))+P;
   const pm=mat(e.parentNode),d=Math.abs(parseFloat((e.getAttribute('style')||'').match(/delay:-?([\d.]+)/)?.[1]||0)),dur=parseFloat((e.getAttribute('style')||'').match(/lewat ([\d.]+)/)?.[1]||0),o=(e.getAttribute('style')||'').match(/origin:(\S+) ([^;]+)/);
   e.removeAttribute('style');gerak.push({k:lewat?'Lewat':e.classList.contains('ngapung')?'Ngapung':e.classList.contains('ayun')?'Ayun':'Goyang',d,dur,ox:o?parseFloat(o[1])/100:.5,oy:o?parseFloat(o[2])/100:.5,x:x0,y:y0,w:x1-x0,h:y1-y0,svg:`<svg xmlns="${NS}" viewBox="${x0} ${y0} ${x1-x0} ${y1-y0}"><g transform="matrix(${pm.a} ${pm.b} ${pm.c} ${pm.d} ${pm.e} ${pm.f})">${e.outerHTML}</g></svg>`});e.remove()}
  s.querySelectorAll('text').forEach(e=>e.remove());const svg=`<svg xmlns="${NS}" viewBox="0 0 ${w} ${h}">${s.innerHTML}</svg>`;s.remove();return{svg,mata,gerak}};
 const sp=(x,y,w,h,isi)=>`<svg xmlns="${NS}" viewBox="${x} ${y} ${w} ${h}">${isi}</svg>`;
 for(const [n,T] of Object.entries(TEMA)){acakN=7;const e=document.createElement('div');e.className=n;hasil[n]={latar:olah(T.latar(),1280,800),hias:olah(T.hias,150,96),ikon:sp(0,0,26,26,T.ikon)}}
 const S0={kucing:sp(-44,-46,88,80,kpKucing('#ff9a4d',0,0)),beruang:sp(-36,-34,72,64,kpBeruang('#8a5128',0,0)),
 lebah:sp(-18,-22,36,36,'<ellipse cx="-3" cy="-10" rx="7" ry="9" fill="#fff" fill-opacity=".85" stroke="#5b3216"/><ellipse rx="14" ry="10" fill="#ffcf33" stroke="#3a1f0d" stroke-width="2"/><path d="M-5-9V9M2-10V10" stroke="#3a1f0d" stroke-width="4"/><circle cx="9" cy="-2" r="2"/>'),
 awan:sp(-32,-26,64,38,'<path d="M-22 8a10 10 0 0 1 4-19 14 14 0 0 1 26-2A11 11 0 0 1 20 8Z" fill="#fff"/>'),
 sate:sp(-26,-19,52,38,'<rect x="-24" y="-17" width="48" height="34" rx="13" fill="#8a3f16"/><path d="M-14-13-5 13M2-14 11 13" stroke="#4d1f08" stroke-width="4"/>'),
 ubur:sp(-28,-28,56,42,'<path d="M-24 8Q-24-24 0-24T24 8q-6 5-12 0-6 5-12 0-6 5-12 0-6 5-12 0Z" fill="#ff9cc4"/><circle cx="-7" cy="-5" r="3"/><circle cx="7" cy="-5" r="3"/>'),
 kancing:sp(0,0,34,34,TEMA.penjahit.d.replace(/<\/?svg[^>]*>/g,'')),
 jarum:sp(-8,-6,56,12,'<path d="M0-3.500 46 0 0 3.500Q-9 0 0-3.500Z" fill="#8c99b5" stroke="#22304e"/><path d="M0 0h9" stroke="#fff" stroke-width="2"/>'),
 siput:sp(-40,8,92,62,'<path d="M-34 67H36q12-6 6-22h-9q0 10-12 11Z" fill="#e8c48f"/><path d="M34 47V30M40 47l4-15" stroke="#e8c48f" stroke-width="4" stroke-linecap="round"/><circle cx="34" cy="29" r="4"/><circle cx="45" cy="31" r="4"/><circle cx="-3" cy="38" r="25" fill="#d8324a"/><path d="M-3 38q8-8 11 2t-10 14-19-12 14-22 25 14" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round"/>'),
 jamur:sp(-50,-90,100,92,jamurr(0,0,1)),ufo:sp(-48,-34,96,50,ufo(0,0,1)),
 berkas:sp(-14,-15,28,28,'<rect x="-13" y="-14" width="26" height="24" rx="3" fill="#ff9be4"/><path d="M-13 4l8-8 6 6 4-4 8 8v4H-13Z" fill="#7a2a80"/>'),
 hati:sp(0,0,42,36,px(HATI,6,'#ff2e4c')),kaos:sp(0,0,42,42,px(KAOS,5,'#ffd23f',1,0)+px(['.##.'],5,'#fff',11,30)),
 mukakucing:sp(-6,12,48,16,'<path d="M15.500 16h5L18 19Z" fill="#d6336c"/><path d="M18 19q-3 5-6 2M18 19q3 5 6 2M4 18-3 16M4 21l-7 2M32 18l7-2M32 21l7 2" fill="none" stroke="#2b2233" stroke-width="1.700" stroke-linecap="round"/>')};
 return [hasil,S0]}'''
# dibuang dari Ivy di 1.3.2 (contoh-tema.html masih menyimpannya sebagai arsip)
BUANG = {'hujan', 'warung', 'dingdong', 'jamur', 'awan', 'sate', 'siput', 'hati', 'kaos'}
ARGB = lambda h: f'0x{h}'
with sync_playwright() as p:
    try:
        b = p.chromium.launch()
    except Exception:
        b = p.chromium.launch(channel='chrome')
    g = b.new_page(viewport={'width': 1280, 'height': 900})
    g.goto((AKAR / 'desain-tema/contoh-tema.html').as_uri())
    hasil, sprit = g.evaluate(JS)
    hasil, sprit = ({k: v for k, v in d.items() if k not in BUANG} for d in (hasil, sprit))
    b.close()
for f in OUT.glob('*.svg'):
    if not f.name.startswith('baju-'):  # milik alat/baju_tema.py
        f.unlink()
rs = ['// Dibuat otomatis oleh alat/ekspor_tema.py. Jangan diubah manual.', 'use crate::tema::{Gerak, Jenis, Mata, Pemandangan};', '']
def tulis(nama, svg):
    (OUT / f'{nama}.svg').write_text(svg, 'utf-8')
    return f'include_str!("../assets/tema/{nama}.svg")'
def adegan(n, bagian, d):
    m = ', '.join(f"Mata {{ x: {e['x']:.1f}, y: {e['y']:.1f}, rx: {e['rx']:.1f}, ry: {e['ry']:.1f}, warna: 0x{e['w']}, bx: {e['bx']:.1f}, by: {e['by']:.1f}, biji: 0x{e['bw']}, gerak: {e['g']:.1f} }}" for e in d['mata'])
    k = ', '.join(f"Gerak {{ jenis: Jenis::{e['k']}, tunda: {e['d']:.1f}, lama: {e['dur']:.1f}, poros: ({e['ox']:.2f}, {e['oy']:.2f}), x: {e['x']:.1f}, y: {e['y']:.1f}, w: {e['w']:.1f}, h: {e['h']:.1f}, svg: {tulis(f'{n}-{bagian}-{i}', e['svg'])} }}" for i, e in enumerate(d['gerak']))
    return f"Pemandangan {{ svg: {tulis(f'{n}-{bagian}', d['svg'])}, mata: &[{m}], gerak: &[{k}] }}"
for n, d in hasil.items():
    rs.append(f"pub const {n.upper()}_LATAR: Pemandangan = {adegan(n, 'latar', d['latar'])};")
    rs.append(f"pub const {n.upper()}_HIAS: Pemandangan = {adegan(n, 'hias', d['hias'])};")
    rs.append(f"pub const {n.upper()}_IKON: &str = {tulis(n + '-ikon', d['ikon'])};")
for n, s in sprit.items():
    rs.append(f"pub const S_{n.upper()}: &str = {tulis('s-' + n, s)};")
(AKAR / 'src/tema_aset.rs').write_text('\n'.join(rs) + '\n', 'utf-8', newline='\n')
print(len(list(OUT.glob('*.svg'))), 'svg', sum(f.stat().st_size for f in OUT.glob('*.svg')) // 1024, 'KB')

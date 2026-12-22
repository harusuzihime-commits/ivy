"""Bungkus halaman contoh jadi satu file HTML mandiri: py -3.12 desain-tema/bungkus.py <id> <Nama> -> <id>/<Nama>.html"""
import re, base64, json, sys
from pathlib import Path
A=Path(__file__).parent/sys.argv[1]; M={'.svg':'image/svg+xml','.png':'image/png','.jpg':'image/jpeg','.ttf':'font/ttf'}
data=lambda p:f'data:{M[p.suffix]};base64,'+base64.b64encode(p.read_bytes()).decode()
def css(p):
    def g(m):
        f=(p.parent/m[1]).resolve()
        return f'url("{data(f)}")' if f.exists() else m[0]
    return re.sub(r'''url\(['"]?([^'")]+\.(?:svg|png|jpg|ttf))['"]?\)''',g,p.read_text('utf-8'))
s=(A/'index.html').read_text('utf-8')
s=re.sub(r'<link rel="stylesheet" href="([^"]+)">',lambda m:'<style>'+css(A/m[1])+'</style>',s)
s=re.sub(r'<script src="([^"]+)"></script>',lambda m:'<script>'+(A/m[1]).read_text('utf-8').replace('</script','<\\/script')+'</script>',s)
s=re.sub(r'\.\./\.\./assets/tema/([\w-]+\.(?:svg|ttf))',lambda m:data(A.parent.parent/'assets/tema'/m[1]),s)
s=s.replace('../font/nunito/Nunito[wght].ttf',data(A.parent/'font/nunito/Nunito[wght].ttf'))
aset={p.name:data(p) for p in (A/'aset').iterdir() if p.suffix in M}
shim='''<script>(()=>{const D=%s,k=v=>{const m=/(?:^|\\/)aset\\/([^?#]+)$/.exec(String(v));return m&&D[m[1]]||v},P=HTMLImageElement.prototype,d=Object.getOwnPropertyDescriptor(P,'src');
Object.defineProperty(P,'src',{...d,set(v){d.set.call(this,k(v))}});const a=Element.prototype.setAttribute;Element.prototype.setAttribute=function(n,v){a.call(this,n,n==='src'||n==='href'?k(v):v)}})()</script>'''%json.dumps(aset)
# gambar yang dipasang lewat borderImageSource
s=s.replace('b.style.borderImageSource = `url("aset/b-progres-balok-${mati ? \'mati\' : w}.svg")`','b.style.borderImageSource = `url("${'+json.dumps({k[16:-4]:v for k,v in aset.items() if k.startswith('b-progres-balok-')})+'[mati ? \'mati\' : w]}")`')
s=re.sub(r'src="aset/([\w-]+\.\w+)"',lambda m:f'src="{aset[m[1]]}"' if m[1] in aset else m[0],s)
s=s.replace('<body>','<body>'+shim,1)
(A/f'{sys.argv[2]}.html').write_text(s,'utf-8',newline='\n'); print(round(len(s)/1e6,1),'MB')

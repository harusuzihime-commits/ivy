"""Samakan w/h/cx/cy tiap bentuk dengan kotak titik segs-nya (konvensi file pola hasil Corel)."""
import json, sys

def kotak(s):
    xs, ys = [], []
    for g in s.get('segs', []):
        for p in g[1:]:
            xs.append(p[0]); ys.append(p[1])
    return (min(xs), min(ys), max(xs), max(ys)) if xs else None

def rapikan(lst, n):
    for s in lst:
        k = kotak(s)
        if k and s.get('type') != 6:
            w, h = k[2] - k[0], k[3] - k[1]
            if abs(w - s['w']) > 0.5 or abs(h - s['h']) > 0.5:
                n[0] += 1
            s['w'], s['h'], s['cx'], s['cy'] = w, h, (k[0] + k[2]) / 2, (k[1] + k[3]) / 2
        rapikan(s.get('children', []), n)

if __name__ == '__main__':
  for f in sys.argv[1:]:
    j = json.load(open(f, encoding='utf-8'))
    n = [0]
    rapikan(j['shapes'], n)
    json.dump(j, open(f, 'w', encoding='utf-8'), ensure_ascii=False)
    print(f, 'diperbaiki', n[0])

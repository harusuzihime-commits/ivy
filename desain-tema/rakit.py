"""Gabung templat + font jadi satu file contoh: py -3.12 desain-tema/rakit.py"""
import base64
from pathlib import Path
d = Path(__file__).parent
css = ''.join(f'@font-face{{font-family:"{f.stem}";src:url(data:font/ttf;base64,{base64.b64encode(f.read_bytes()).decode()})}}\n' for f in sorted((d / 'font').glob('*.ttf')))
(d / 'contoh-tema.html').write_text((d / 'templat.html').read_text('utf-8').replace('/*FONT*/', css), 'utf-8')

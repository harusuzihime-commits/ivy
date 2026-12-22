"""py -3.12 alat/kartu_tema.py kucing saku ...  -> assets/kulit/<id>.jpg, gambar kartu pilihan tema dari halaman contohnya."""
import io, sys
from pathlib import Path
from PIL import Image
from playwright.sync_api import sync_playwright
A = Path(__file__).resolve().parent.parent
with sync_playwright() as p:
    b = p.chromium.launch(channel='chrome')
    for i in sys.argv[1:]:
        g = b.new_page(viewport={'width': 1280, 'height': 720}); g.goto((A / f'desain-tema/{i}/index.html').as_uri()); g.wait_for_timeout(1200)
        im = Image.open(io.BytesIO(g.screenshot())).convert('RGB').resize((640, 360), Image.LANCZOS); im.save(A / f'assets/kulit/{i}.jpg', quality=86); g.close(); print(i, im.size)
    b.close()

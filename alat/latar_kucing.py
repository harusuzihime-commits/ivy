"""Latar tema Geng Kucing: foto ruang kosong (lihat desain-tema/kucing/latar/SUMBER.md) dicerminkan, dinding diwarnai teal."""
from pathlib import Path
import cv2
import numpy as np

D = Path(__file__).resolve().parent.parent / 'desain-tema/kucing/latar'
im = cv2.imdecode(np.fromfile(D / 'kandidat/pexels-18707513.jpg', np.uint8), 1)[0:1350, 80:2480]
im = cv2.resize(im[:, ::-1], (1920, 1080), interpolation=cv2.INTER_AREA).astype(np.float32) / 255
h, w = im.shape[:2]
# batas dinding-lantai: datar di tengah, menurun ke tepi kiri dan kanan
y = np.interp(np.arange(w), [0, 95, 1705, 1919], [835, 814, 808, 850])
lantai = np.clip((np.arange(h)[:, None] - y[None]) / 3 + .5, 0, 1)[..., None].astype(np.float32)
lum = im @ np.float32([.114, .587, .299])
# dinding: gelap -> teal tua, terang -> cahaya matahari hangat
titik = [0, .35, .58, .72, .84, 1]
bgr = np.float32([[40, 38, 16], [84, 82, 34], [133, 135, 62], [146, 176, 132], [160, 208, 208], [184, 226, 236]]) / 255
dinding = np.stack([np.interp(lum, titik, bgr[:, k]) for k in range(3)], -1).astype(np.float32)
kayu = np.clip(im * np.float32([.82, 1.05, 1.32]) * 1.12, 0, 1)
hasil = dinding * (1 - lantai) + kayu * lantai
hasil = cv2.imencode('.jpg', (np.clip(hasil, 0, 1) * 255).astype(np.uint8), [1, 88])[1]
hasil.tofile(D / 'ruang.jpg')

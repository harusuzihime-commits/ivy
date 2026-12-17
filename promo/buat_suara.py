"""Buat voiceover promo Ivy dengan Gemini TTS.

Kunci dibaca dari variabel lingkungan GEMINI_API_KEY (tidak dicetak, tidak disimpan).
Hasil: video/public/suara/01.wav ... 08.wav dan video/src/durasi.json
Jalankan:  python buat_suara.py
"""
import base64, json, os, sys, time, urllib.request, urllib.error, wave
from pathlib import Path

BARIS = [
    "Masih bikin layout baju satu per satu di Corel? Capek, kan?",
    "Kenalin, Ivy! Asisten marketing buat tim baju kamu.",
    "Semua alat kerja ada di satu layar. Rapi, cepat, dan enak dipakai.",
    "Masukkan banyak folder job sekaligus, klik Proses semua. Layout semua ukuran dan mockup jadi sendiri.",
    "Mentahan, mockup depan, mockup belakang? Ivy memetakan polanya otomatis. Zoom halus sampai ke detail.",
    "Gambar mentahan kecil? Perbesar pakai AI, langsung di komputer kamu.",
    "Butuh vector? Ubah PNG jadi SVG, warnanya bisa kamu ganti.",
    "Ivy. Kerja tim marketing jadi lebih ringan!",
]
MODEL = ["gemini-2.5-flash-preview-tts", "gemini-2.5-pro-preview-tts"]
SUARA = os.environ.get("IVY_SUARA", "Puck")
GAYA = "Bacakan dalam bahasa Indonesia dengan nada semangat, ceria, dan ramah seperti iklan produk anak muda, tempo agak cepat: "

def minta(model: str, teks: str, kunci: str) -> bytes:
    url = f"https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"
    isi = {
        "contents": [{"parts": [{"text": GAYA + teks}]}],
        "generationConfig": {
            "responseModalities": ["AUDIO"],
            "speechConfig": {"voiceConfig": {"prebuiltVoiceConfig": {"voiceName": SUARA}}},
        },
    }
    req = urllib.request.Request(url, data=json.dumps(isi).encode(), headers={"Content-Type": "application/json", "x-goog-api-key": kunci})
    with urllib.request.urlopen(req, timeout=120) as r:
        j = json.load(r)
    d = j["candidates"][0]["content"]["parts"][0]["inlineData"]
    rate = 24000
    for bag in d.get("mimeType", "").split(";"):
        if bag.strip().startswith("rate="):
            rate = int(bag.split("=")[1])
    return base64.b64decode(d["data"]), rate

def cari_model(kunci: str):
    req = urllib.request.Request("https://generativelanguage.googleapis.com/v1beta/models?pageSize=200", headers={"x-goog-api-key": kunci})
    with urllib.request.urlopen(req, timeout=60) as r:
        nama = [m["name"].split("/")[-1] for m in json.load(r).get("models", []) if "tts" in m["name"]]
    print("Model TTS yang tersedia:", ", ".join(nama), file=sys.stderr)
    for n in nama:
        if n not in MODEL:
            MODEL.append(n)

def main():
    kunci = os.environ.get("GEMINI_API_KEY", "").strip()
    if not kunci and os.name == "nt":
        # variabel yang baru diisi lewat setx belum terbawa ke proses lama: baca dari registri pengguna
        import winreg
        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, "Environment") as k:
                kunci = str(winreg.QueryValueEx(k, "GEMINI_API_KEY")[0]).strip()
        except OSError:
            pass
    if not kunci:
        sys.exit("GEMINI_API_KEY belum diisi.")
    keluar = Path(__file__).parent / "video" / "public" / "suara"
    keluar.mkdir(parents=True, exist_ok=True)
    durasi = []
    for i, teks in enumerate(BARIS, 1):
        pcm = None
        for model in MODEL:
            for coba in range(3):
                try:
                    pcm, rate = minta(model, teks, kunci)
                    break
                except urllib.error.HTTPError as e:
                    print(f"  {i:02d} {model}: HTTP {e.code}", file=sys.stderr)
                    if e.code == 404 and coba == 0 and model == MODEL[-1]:
                        cari_model(kunci)
                    if e.code in (429, 500, 503):
                        time.sleep(8 * (coba + 1))
                        continue
                    break
            if pcm:
                break
        if not pcm:
            sys.exit(f"Gagal membuat suara baris {i}.")
        f = keluar / f"{i:02d}.wav"
        with wave.open(str(f), "wb") as w:
            w.setnchannels(1); w.setsampwidth(2); w.setframerate(rate); w.writeframes(pcm)
        d = len(pcm) / 2 / rate
        durasi.append(round(d, 3))
        print(f"{i:02d}  {d:5.2f} dtk  {teks}")
    (Path(__file__).parent / "video" / "src" / "durasi.json").write_text(json.dumps(durasi))
    print("selesai")

if __name__ == "__main__":
    main()

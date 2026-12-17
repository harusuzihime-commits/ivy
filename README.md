# Ivy

Asisten tim marketing: layout pola baju tanpa Corel, ganti PO / non-PO massal untuk Shopee dan TikTok,
upscale AI, vector, konversi dan ganti nama file. Aplikasi native Windows (Rust + egui), ringan, jalan offline.

## Fitur
- **Layout pola**: gambar mentahan jadi layout semua ukuran, JPG CMYK 300 DPI (Japan Color 2001 Coated).
  Atur posisi motif sekali (mis. di ukuran L), ukuran lain ikut walau panel di pola diputar.
  Geser motif seamless (gambar diulang kanan-kiri-atas-bawah).
- **Ganti PO**: ubah PO / tidak PO di file mass update Shopee dan TikTok, massal atau dari laporan penjualan.
- **Upscale AI**: Real-ESRGAN (ncnn-vulkan) di komputer sendiri, tanpa internet.
- **Mockup dari PSD/PSB**: motif dipasang ke smart object mockup toko; tekstur, lipatan dan bayangan dari PSD tetap dipakai (blend Multiply/Screen/Overlay + Levels dihitung ulang, tanpa Photoshop). Dibuat otomatis setelah ekspor layout.
- **Vector, konversi & ganti nama**.
- **Profil per toko**: set pola, folder hasil, mockup.

## Build (Windows, toolchain GNU)
```powershell
. .\env.ps1
cargo build --release
```
Mesin upscale AI (`ai/realesrgan-ncnn-vulkan.exe` + `ai/models`) tidak disimpan di git;
unduh dari rilis [Real-ESRGAN v0.2.5.0](https://github.com/xinntao/Real-ESRGAN/releases/tag/v0.2.5.0).

## Pihak ketiga
- Real-ESRGAN / realesrgan-ncnn-vulkan (xinntao) dipanggil sebagai program terpisah.
- Profil warna Japan Color 2001 Coated (Adobe).

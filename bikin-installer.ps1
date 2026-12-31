# Membuat dist\Ivy-Setup.exe: build rilis Ivy, kemas (ivy.exe + data + ai), lalu build installer.
# Pakai:  .\bikin-installer.ps1
$ErrorActionPreference = 'Continue'  # cargo menulis progres ke stderr; kegagalan dicek lewat $LASTEXITCODE
Set-Location $PSScriptRoot
. .\env.ps1
$target = 'D:\Rust\target-ivy'
# kunci laporan (GitHub Issues) dari variabel lingkungan user; tidak dicetak
if (-not $env:IVY_TOKEN_LAPOR) { $env:IVY_TOKEN_LAPOR = [Environment]::GetEnvironmentVariable('IVY_TOKEN_LAPOR', 'User') }
if (-not $env:IVY_TOKEN_LAPOR) { Write-Warning 'IVY_TOKEN_LAPOR kosong: tombol Kirim laporan akan membuka browser GitHub' }
if (-not $env:IVY_TOKEN_FOTO) { $env:IVY_TOKEN_FOTO = [Environment]::GetEnvironmentVariable('IVY_TOKEN_FOTO', 'User') }
if (-not $env:IVY_TOKEN_FOTO) { Write-Warning 'IVY_TOKEN_FOTO kosong: laporan tidak bisa melampirkan foto' }

Write-Host '1/4 build Ivy (rilis)...'
cargo build --release -j 4 2>&1 | Out-Host
if ($LASTEXITCODE -ne 0) { throw 'build Ivy gagal' }

Write-Host '2/4 kemas isi...'
$isi = Join-Path $target 'payload'
if (Test-Path $isi) { Remove-Item -Recurse -Force $isi }
New-Item -ItemType Directory -Force $isi | Out-Null
Copy-Item (Join-Path $target 'release\ivy.exe') $isi
Copy-Item -Recurse data (Join-Path $isi 'data')
Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $isi 'data\setelan.json')
Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $isi 'data\rencana*.json*')  # catatan pribadi pembuat
Remove-Item -Recurse -Force -ErrorAction SilentlyContinue (Join-Path $isi 'data\log')
Remove-Item -Recurse -Force -ErrorAction SilentlyContinue (Join-Path $isi 'data\suara')
Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $isi 'data\ivypet.json*')
# lisensi huruf Nunito wajib ikut dibagikan
Copy-Item desain-tema\font\nunito\OFL.txt (Join-Path $isi 'data\Nunito-OFL.txt')
if (Test-Path ai) { Copy-Item -Recurse ai (Join-Path $isi 'ai') } else { Write-Warning 'folder ai tidak ada: installer tanpa upscale AI' }

Write-Host '3/4 zip...'
$zip = Join-Path $target 'payload.zip'
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path (Join-Path $isi '*') -DestinationPath $zip -CompressionLevel Optimal

Write-Host '4/4 build installer...'
$env:IVY_PAYLOAD = $zip
cargo build --release -j 4 --manifest-path installer\Cargo.toml 2>&1 | Out-Host
if ($LASTEXITCODE -ne 0) { throw 'build installer gagal' }
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item -Force (Join-Path $target 'release\ivy-setup.exe') dist\Ivy-Setup.exe
$mb = [math]::Round((Get-Item dist\Ivy-Setup.exe).Length / 1MB, 1)
Write-Host "Selesai: dist\Ivy-Setup.exe ($mb MB)"

Write-Host 'Ivy Pet: kemas dan build installer...'
# program yang sama dengan nama IvyPet.exe, isinya hanya gambar kucing (tanpa pola, toko, dan mesin AI)
$pet = Join-Path $target 'payload-pet'
if (Test-Path $pet) { Remove-Item -Recurse -Force $pet }
New-Item -ItemType Directory -Force (Join-Path $pet 'data') | Out-Null
Copy-Item (Join-Path $target 'release\ivy.exe') (Join-Path $pet 'IvyPet.exe')
Copy-Item -Recurse data\pet (Join-Path $pet 'data\pet')
Copy-Item assets\ivypet.ico (Join-Path $pet 'data')
Copy-Item desain-tema\font\nunito\OFL.txt (Join-Path $pet 'data\Nunito-OFL.txt')
$zip = Join-Path $target 'payload-pet.zip'
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path (Join-Path $pet '*') -DestinationPath $zip -CompressionLevel Optimal
$env:IVY_PAYLOAD = $zip
$env:IVY_PRODUK = 'pet'
cargo build --release -j 4 --manifest-path installer\Cargo.toml 2>&1 | Out-Host
$gagal = $LASTEXITCODE -ne 0
Remove-Item Env:IVY_PRODUK
if ($gagal) { throw 'build installer Ivy Pet gagal' }
Copy-Item -Force (Join-Path $target 'release\ivy-setup.exe') dist\Ivy-Pet-Setup.exe
$mb = [math]::Round((Get-Item dist\Ivy-Pet-Setup.exe).Length / 1MB, 1)
Write-Host "Selesai: dist\Ivy-Pet-Setup.exe ($mb MB)"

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

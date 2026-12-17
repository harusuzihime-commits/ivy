# Muat lingkungan Rust GNU (dipasang di D:\Rust). Pakai:  . .\env.ps1 ; cargo build
$env:RUSTUP_HOME = 'D:\Rust\rustup'
$env:CARGO_HOME = 'D:\Rust\cargo'
$sc = 'D:\Rust\rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained'
$env:Path = "D:\Rust\cargo\bin;$sc;$env:Path"

# dlltool GNU gagal kalau jalur ada spasi, jadi hasil build ditaruh di luar folder proyek
$env:CARGO_TARGET_DIR = 'D:\Rust\target-ivy'

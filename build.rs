// Tempel ikon Ivy (assets/ivy.res, dibuat dengan `ivy --ikon assets`) ke ivy.exe.
// Linker rust-lld (mode MinGW) menerima file .res langsung, jadi tidak perlu windres/rc.
fn main() {
    // kunci laporan GitHub Issues: dari lingkungan saat build, disamarkan, tidak pernah ada di kode sumber
    // IVY_TOKEN_FOTO: kunci terpisah, hanya untuk repo foto laporan yang privat
    for (nama, berkas) in [("IVY_TOKEN_LAPOR", "token_lapor.bin"), ("IVY_TOKEN_FOTO", "token_foto.bin")] {
        println!("cargo:rerun-if-env-changed={nama}");
        let tok = std::env::var(nama).unwrap_or_default();
        let kunci = b"ivy-lapor-samar";
        let samar: Vec<u8> = tok.trim().bytes().enumerate().map(|(i, b)| b ^ kunci[i % kunci.len()]).collect();
        let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join(berkas);
        std::fs::write(out, samar).unwrap();
    }

    let res = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join("ivy.res");
    println!("cargo:rerun-if-changed={}", res.display());
    if res.exists() {
        println!("cargo:rustc-link-arg-bins={}", res.display().to_string().replace('\\', "/"));
    }
}

// Tempel ikon Ivy (assets/ivy.res, dibuat dengan `ivy --ikon assets`) ke ivy.exe.
// Linker rust-lld (mode MinGW) menerima file .res langsung, jadi tidak perlu windres/rc.
fn main() {
    // kunci laporan GitHub Issues: dari lingkungan saat build, disamarkan, tidak pernah ada di kode sumber
    println!("cargo:rerun-if-env-changed=IVY_TOKEN_LAPOR");
    let tok = std::env::var("IVY_TOKEN_LAPOR").unwrap_or_default();
    let kunci = b"ivy-lapor-samar";
    let samar: Vec<u8> = tok.trim().bytes().enumerate().map(|(i, b)| b ^ kunci[i % kunci.len()]).collect();
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("token_lapor.bin");
    std::fs::write(out, samar).unwrap();

    let res = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join("ivy.res");
    println!("cargo:rerun-if-changed={}", res.display());
    if res.exists() {
        println!("cargo:rustc-link-arg-bins={}", res.display().to_string().replace('\\', "/"));
    }
}

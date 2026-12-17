// Tempel ikon Ivy (assets/ivy.res, dibuat dengan `ivy --ikon assets`) ke ivy.exe.
// Linker rust-lld (mode MinGW) menerima file .res langsung, jadi tidak perlu windres/rc.
fn main() {
    let res = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join("ivy.res");
    println!("cargo:rerun-if-changed={}", res.display());
    if res.exists() {
        println!("cargo:rustc-link-arg-bins={}", res.display().to_string().replace('\\', "/"));
    }
}

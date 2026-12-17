// Muat isi installer (payload.zip) dan ikon. Jalankan lewat bikin-installer.ps1.
fn main() {
    let akar = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let payload = std::env::var("IVY_PAYLOAD").unwrap_or_else(|_| akar.join("payload.zip").display().to_string());
    println!("cargo:rerun-if-env-changed=IVY_PAYLOAD");
    println!("cargo:rerun-if-changed={payload}");
    println!("cargo:rustc-env=IVY_PAYLOAD_PATH={}", payload.replace('\\', "/"));
    // versi installer = versi Ivy (Cargo.toml induk)
    let induk = std::fs::read_to_string(akar.join("..").join("Cargo.toml")).unwrap_or_default();
    let versi = induk
        .lines()
        .find(|l| l.trim_start().starts_with("version"))
        .and_then(|l| l.split('"').nth(1))
        .unwrap_or("0.0.0");
    println!("cargo:rerun-if-changed=../Cargo.toml");
    println!("cargo:rustc-env=IVY_VERSI={versi}");
    let res = akar.join("..").join("assets").join("ivy.res");
    if res.exists() {
        println!("cargo:rustc-link-arg-bins={}", res.display().to_string().replace('\\', "/"));
    }
}

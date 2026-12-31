// Muat isi installer (payload.zip) dan ikon. Jalankan lewat bikin-installer.ps1.
fn main() {
    let akar = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let payload = std::env::var("IVY_PAYLOAD").unwrap_or_else(|_| akar.join("payload.zip").display().to_string());
    println!("cargo:rerun-if-env-changed=IVY_PAYLOAD");
    println!("cargo:rerun-if-changed={payload}");
    println!("cargo:rustc-env=IVY_PAYLOAD_PATH={}", payload.replace('\\', "/"));
    // IVY_PRODUK=pet: pemasang Ivy Pet, selain itu pemasang Ivy
    println!("cargo:rerun-if-env-changed=IVY_PRODUK");
    println!("cargo:rustc-check-cfg=cfg(pet)");
    if std::env::var("IVY_PRODUK").is_ok_and(|p| p == "pet") { println!("cargo:rustc-cfg=pet") }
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
    if let Ok(mut isi) = std::fs::read(&res) {
        // manifest: pemasang berjalan tanpa admin, jadi Windows tidak menebak-nebak dari namanya ("Setup")
        let m = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo><compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility></assembly>"#;
        for v in [m.len() as u32, 32] {
            isi.extend_from_slice(&v.to_le_bytes());
        }
        for v in [0xFFFFu16, 24, 0xFFFF, 1, 0, 0, 0x1030, 0x0409, 0, 0, 0, 0] {
            isi.extend_from_slice(&v.to_le_bytes());
        }
        isi.extend_from_slice(m);
        while isi.len() % 4 != 0 {
            isi.push(0);
        }
        let res = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("pemasang.res");
        std::fs::write(&res, isi).unwrap();
        println!("cargo:rustc-link-arg-bins={}", res.display().to_string().replace('\\', "/"));
    }
}

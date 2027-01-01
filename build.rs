fn main() {
    println!("cargo:rerun-if-changed=assets/lanavyn.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || !std::path::Path::new("assets/lanavyn.ico").exists() {
        return;
    }
    let mut r = winresource::WindowsResource::new();
    r.set_icon("assets/lanavyn.ico").set("ProductName", "LanaVyn").set("FileDescription", "LanaVyn - editor video").set("CompanyName", "Rakha Andrian Maulana").set("LegalCopyright", "© 2026 Rakha Andrian Maulana - GPL-3.0").set_language(0x0421);
    // Tanpa Windows SDK program tetap jadi, hanya tanpa ikon di file exe.
    if let Err(e) = r.compile() {
        println!("cargo:warning=ikon exe dilewati: {e}");
    }
}

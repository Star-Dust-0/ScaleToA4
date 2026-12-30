fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winres::WindowsResource::new();
    resource.set_icon("../../assets/icon.ico");
    resource.set("ProductName", "ScaleToA4");
    resource.set("FileDescription", "ScaleToA4");
    resource.set("LegalCopyright", "MIT License");
    let _ = resource.compile();
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
}

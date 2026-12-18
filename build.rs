fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/icon.ico");
    resource.set("ProductName", "Custom Discord RPC");
    resource.set("FileDescription", "Custom Discord RPC");
    resource.set("ProductVersion", &version);
    resource.set("FileVersion", &version);
    resource.set("LegalCopyright", "Custom Discord RPC");

    if let Err(err) = resource.compile() {
        panic!("Failed to compile Windows resources: {err}");
    }
}

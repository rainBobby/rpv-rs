// Embeds a Windows icon + version metadata into the exe IF icon.ico is present.
// Safe to build without an icon (skips silently).
fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=icon.ico");
        if std::path::Path::new("icon.ico").exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon("icon.ico");
            res.set("ProductName", "rpv-rs");
            res.set("FileDescription", "rpv-rs residential VPN client");
            res.set("LegalCopyright", "MIT License");
            res.set("FileVersion", "1.0.0");
            res.set("ProductVersion", "1.0.0");
            if let Err(e) = res.compile() {
                eprintln!("cargo:warning=winres compile failed: {}", e);
            }
        }
    }
}
